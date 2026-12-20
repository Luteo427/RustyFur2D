# Записи 672001–673000

[По модулям](README.md) · [Предыдущий том](symbols-0672.md) · [Следующий том](symbols-0674.md)

<a id="sym-672001"></a>

## USpaceCurveDeformationMechanic::UpdateCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 405 · function

```
void USpaceCurveDeformationMechanic::UpdateCurve(const TArray<FFrame3d> & NewPositions)
```

AST · строки 405–414

```
407 Записывает в CurvePoints значение NewPositions
409 Записывает в bSpatialValid значение false
410 Записывает в bRenderGeometryValid значение false
412 Вызывает UpdateGizmoLocation()
413 Вызывает OnPointsChanged.Broadcast()
```

<a id="sym-672002"></a>

## USpaceCurveDeformationMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 419 · function

```
bool USpaceCurveDeformationMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

AST · строки 419–428

```
421 Объявляет — FGeometrySet3::FNearest Nearest;
422 Если (GeometrySet.FindNearestPointToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
424   Записывает в ResultOut значение FInputRayHit(Nearest.RayParam)
425   Возвращает true
427 Возвращает false
```

<a id="sym-672003"></a>

## USpaceCurveDeformationMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 430 · function

```
FInputRayHit USpaceCurveDeformationMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 430–435

```
432 Объявляет — FInputRayHit Result;
433 Вызывает HitTest(ClickPos, Result)
434 Возвращает Result
```

<a id="sym-672004"></a>

## USpaceCurveDeformationMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 437 · function

```
void USpaceCurveDeformationMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 437–449

```
439 Объявляет — FGeometrySet3::FNearest Nearest;
441 Если (GeometrySet.FindNearestPointToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
443   Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(SpaceCurvePointSelectionTransactionText)
445   Вызывает ChangeSelection(Nearest.ID, bAddToSelectionToggle)
447   Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-672005"></a>

## USpaceCurveDeformationMechanic::ChangeSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 451 · function

```
void USpaceCurveDeformationMechanic::ChangeSelection(int32 NewPointID,bool bAddToSelection)
```

AST · строки 451–492

```
453 Объявляет — TArray<int32> InitialSelection = SelectedPointIDs;
456 Если (!bAddToSelection && SelectedPointIDs.Num() > 0)
458   Перебор — for (int32 PointID : SelectedPointIDs)
462     Если (RenderPoints->IsPointValid(PointID))
464       Вызывает RenderPoints->SetPointColor(PointID, CurrentPointsColor)
468   Вызывает SelectedPointIDs.Empty()
473 Если (NewPointID >= 0)
475   Если (bAddToSelection && DeselectPoint(NewPointID))
478   Иначе
480     Вызывает SelectPoint(NewPointID)
484 Если (SelectedPointIDs != InitialSelection)
486   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FSpaceCurveDeformationMechanicSelectionChange>(InitialSelection, SelectedPointIDs), SpaceCurvePointSelectionTransactionText)
491 Вызывает UpdateGizmoLocation()
```

<a id="sym-672006"></a>

## USpaceCurveDeformationMechanic::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 496 · function

```
void USpaceCurveDeformationMechanic::UpdateSelection(const TArray<int32> & NewSelection)
```

AST · строки 496–507

```
498 Записывает в SelectedPointIDs значение NewSelection
500 Цикл — for (int32 k = 0; k < CurvePoints.Num(); ++k)
502   Объявляет — bool bSelected = SelectedPointIDs.Contains(k);
503   Вызывает RenderPoints->SetPointColor(k, (bSelected) ? SelectedColor : CurrentPointsColor)
506 Вызывает UpdateGizmoLocation()
```

<a id="sym-672007"></a>

## USpaceCurveDeformationMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 511 · function

```
void USpaceCurveDeformationMechanic::UpdateGizmoLocation()
```

AST · строки 511–554

```
513 Если (!PointTransformGizmo)
515   Завершает вызов без значения
518 Объявляет — int32 NumSelectedPoints = SelectedPointIDs.Num();
519 Если (NumSelectedPoints == 0 || CurvePoints.Num() == 0)
521   Вызывает PointTransformGizmo->SetVisibility(false)
523 Иначе
525   Объявляет — FFrame3d NewGizmoFrame = CurvePoints[SelectedPointIDs[0]];
526   Если (TransformProperties->TransformOrigin == ESpaceCurveControlPointOriginMode::Last)
528     Записывает в NewGizmoFrame значение CurvePoints[SelectedPointIDs[NumSelectedPoints-1]]
530   Иначе
530     Если (TransformProperties->TransformOrigin == ESpaceCurveControlPointOriginMode::Shared && TransformProperties->TransformMode == ESpaceCurveControlPointTransformMode::Shared)
533       Объявляет — FVector3d SharedOrigin = FVector3d::Zero();
534       Перебор — for (int32 PointID : SelectedPointIDs)
536         Обновляет SharedOrigin операцией += с CurvePoints[PointID].Origin
538       Записывает в NewGizmoFrame значение FFrame3d(SharedOrigin / (double)SelectedPointIDs.Num())
551   Вызывает PointTransformGizmo->ReinitializeGizmoTransform(NewGizmoFrame.ToFTransform())
552   Вызывает PointTransformGizmo->SetVisibility(true)
```

<a id="sym-672008"></a>

## USpaceCurveDeformationMechanic::DeselectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 557 · function

```
bool USpaceCurveDeformationMechanic::DeselectPoint(int32 PointID)
```

AST · строки 557–570

```
559 Объявляет — bool PointFound = false;
560 Объявляет — int32 IndexInSelection;
561 Если (SelectedPointIDs.Find(PointID, IndexInSelection))
563   Вызывает SelectedPointIDs.RemoveAt(IndexInSelection)
564   Вызывает RenderPoints->SetPointColor(PointID, CurrentPointsColor)
566   Записывает в PointFound значение true
569 Возвращает PointFound
```

<a id="sym-672009"></a>

## USpaceCurveDeformationMechanic::SelectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 572 · function

```
void USpaceCurveDeformationMechanic::SelectPoint(int32 PointID)
```

AST · строки 572–576

```
574 Вызывает SelectedPointIDs.Add(PointID)
575 Вызывает RenderPoints->SetPointColor(PointID, SelectedColor)
```

<a id="sym-672010"></a>

## USpaceCurveDeformationMechanic::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 578 · function

```
void USpaceCurveDeformationMechanic::ClearSelection()
```

Передаёт управление ChangeSelection с аргументами -1, false. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает ChangeSelection(-1, false)
```

<a id="sym-672011"></a>

## USpaceCurveDeformationMechanic::SelectionClear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 584 · function

```
void USpaceCurveDeformationMechanic::SelectionClear()
```

AST · строки 584–592

```
586 Если (CurvePoints.Num() == 0 || SelectedPointIDs.Num() == 0 )
586   Завершает вызов без значения
587 Объявляет — TArray<int32> NewSelection;
588 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FSpaceCurveDeformationMechanicSelectionChange>(SelectedPointIDs, NewSelection), SpaceCurvePointSelectionTransactionText)
591 Вызывает UpdateSelection(NewSelection)
```

<a id="sym-672012"></a>

## USpaceCurveDeformationMechanic::SelectionFill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 595 · function

```
void USpaceCurveDeformationMechanic::SelectionFill()
```

AST · строки 595–634

```
597 Если (CurvePoints.Num() == 0)
597   Завершает вызов без значения
599 Объявляет — TArray<int32> NewSelection = SelectedPointIDs;
600 Если (NewSelection.Num() <= 1)
602   Вызывает SelectionGrowToEnd()
603   Завершает вызов без значения
606 Объявляет — FInterval1i ValueRange = FInterval1i::Empty();
607 Перебор — for (int32 idx : NewSelection)
609   Вызывает ValueRange.Contain(idx)
611 Объявляет — bool bAddAtStart = (TransformProperties->TransformOrigin == ESpaceCurveControlPointOriginMode::Last);
612 Цикл — for (int32 k = ValueRange.Min; k < ValueRange.Max; ++k)
614   Если (bAddAtStart)
616     Если (NewSelection.Contains(k) == false)
618       Вызывает NewSelection.Insert(k, 0)
621   Иначе
623     Вызывает NewSelection.AddUnique(k)
627 Если (NewSelection != SelectedPointIDs)
629   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FSpaceCurveDeformationMechanicSelectionChange>(SelectedPointIDs, NewSelection), SpaceCurvePointSelectionTransactionText)
632   Вызывает UpdateSelection(NewSelection)
```

<a id="sym-672013"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToNext

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 637 · function

```
void USpaceCurveDeformationMechanic::SelectionGrowToNext()
```

AST · строки 637–658

```
639 Если (CurvePoints.Num() == 0)
639   Завершает вызов без значения
640 Объявляет — TArray<int32> NewSelection = SelectedPointIDs;
642 Вызывает NewSelection.Sort()
643 Объявляет — int32 Next = 0;
644 Если (NewSelection.Num() > 0)
646   Записывает в Next значение FMath::Min(NewSelection.Last() + 1, CurvePoints.Num() - 1)
647   Если (NewSelection.Contains(Next))
649     Завершает вызов без значения
652 Вызывает NewSelection.Add(Next)
654 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FSpaceCurveDeformationMechanicSelectionChange>(SelectedPointIDs, NewSelection), SpaceCurvePointSelectionTransactionText)
657 Вызывает UpdateSelection(NewSelection)
```

<a id="sym-672014"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToPrev

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 661 · function

```
void USpaceCurveDeformationMechanic::SelectionGrowToPrev()
```

AST · строки 661–682

```
663 Если (CurvePoints.Num() == 0)
663   Завершает вызов без значения
664 Объявляет — TArray<int32> NewSelection = SelectedPointIDs;
666 Вызывает NewSelection.Sort()
667 Объявляет — int32 Prev = CurvePoints.Num()-1;
668 Если (NewSelection.Num() > 0)
670   Записывает в Prev значение FMath::Max(NewSelection[0] - 1, 0)
671   Если (NewSelection.Contains(Prev))
673     Завершает вызов без значения
676 Вызывает NewSelection.Add(Prev)
678 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FSpaceCurveDeformationMechanicSelectionChange>(SelectedPointIDs, NewSelection), SpaceCurvePointSelectionTransactionText)
681 Вызывает UpdateSelection(NewSelection)
```

<a id="sym-672015"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToEnd

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 685 · function

```
void USpaceCurveDeformationMechanic::SelectionGrowToEnd()
```

AST · строки 685–724

```
687 Если (CurvePoints.Num() == 0)
687   Завершает вызов без значения
688 Объявляет — TArray<int32> NewSelection = SelectedPointIDs;
690 Если (NewSelection.Num() == CurvePoints.Num())
693   Если (NewSelection[0] == 0)
695     Завершает вызов без значения
697   Вызывает Algo::Reverse(NewSelection)
699 Иначе
701   Вызывает NewSelection.Sort()
702   Объявляет — int32 Next = 0;
703   Если (NewSelection.Num() > 0)
705     Записывает в Next значение FMath::Min(NewSelection.Last() + 1, CurvePoints.Num() - 1)
708   Цикл — for (int32 k = Next; k < CurvePoints.Num(); ++k)
710     Если (NewSelection.Contains(k) == false)
712       Вызывает NewSelection.Add(k)
717 Если (NewSelection != SelectedPointIDs)
719   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FSpaceCurveDeformationMechanicSelectionChange>(SelectedPointIDs, NewSelection), SpaceCurvePointSelectionTransactionText)
722   Вызывает UpdateSelection(NewSelection)
```

<a id="sym-672016"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToStart

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 727 · function

```
void USpaceCurveDeformationMechanic::SelectionGrowToStart()
```

AST · строки 727–766

```
729 Если (CurvePoints.Num() == 0)
729   Завершает вызов без значения
730 Объявляет — TArray<int32> NewSelection = SelectedPointIDs;
732 Если (NewSelection.Num() == CurvePoints.Num())
735   Если (NewSelection[0] == CurvePoints.Num()-1)
737     Завершает вызов без значения
739   Вызывает Algo::Reverse(NewSelection)
741 Иначе
743   Вызывает NewSelection.Sort()
744   Объявляет — int32 Prev = CurvePoints.Num() - 1;
745   Если (NewSelection.Num() > 0)
747     Записывает в Prev значение FMath::Max(NewSelection[0] - 1, 0)
750   Цикл — for (int32 k = Prev; k >= 0; --k)
752     Если (NewSelection.Contains(k) == false)
754       Вызывает NewSelection.Add(k)
759 Если (NewSelection != SelectedPointIDs)
761   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FSpaceCurveDeformationMechanicSelectionChange>(SelectedPointIDs, NewSelection), SpaceCurvePointSelectionTransactionText)
764   Вызывает UpdateSelection(NewSelection)
```

<a id="sym-672017"></a>

## USpaceCurveDeformationMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 770 · function

```
FInputRayHit USpaceCurveDeformationMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 770–776

```
772 Объявляет — FInputRayHit Result;
773 Вызывает HitTest(PressPos, Result)
774 Записывает в Result.HitDepth значение 0
775 Возвращает Result
```

<a id="sym-672018"></a>

## USpaceCurveDeformationMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 778 · function

```
void USpaceCurveDeformationMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnUpdateHover с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 778–781

```
780 Вызывает OnUpdateHover(DevicePos)
```

<a id="sym-672019"></a>

## USpaceCurveDeformationMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 783 · function

```
void USpaceCurveDeformationMechanic::ClearHover()
```

Выполняет присваивание HoveredPointID из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 783–786

```
785 Записывает в HoveredPointID значение -1
```

<a id="sym-672020"></a>

## USpaceCurveDeformationMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 789 · function

```
bool USpaceCurveDeformationMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 789–801

```
791 Объявляет — FGeometrySet3::FNearest Nearest;
792 Если (GeometrySet.FindNearestPointToRay((FRay3d)DevicePos.WorldRay, Nearest, GeometrySetToleranceTest))
794   Записывает в HoveredPointID значение Nearest.ID
795   Возвращает true
797 Иначе
799   Возвращает false
```

<a id="sym-672021"></a>

## USpaceCurveDeformationMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 803 · function

```
void USpaceCurveDeformationMechanic::OnEndHover()
```

Передаёт управление ClearHover без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает ClearHover()
```

<a id="sym-672022"></a>

## USpaceCurveDeformationMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 809 · function

```
void USpaceCurveDeformationMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 809–819

```
811 Если (ModifierID == ShiftModifierId)
813   Записывает в bAddToSelectionToggle значение bIsOn
815 Иначе
815   Если (ModifierID == CtrlModifierId)
```

<a id="sym-672023"></a>

## USpaceCurveDeformationMechanic::UpdateSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 825 · function

```
void USpaceCurveDeformationMechanic::UpdateSpatial()
```

AST · строки 825–838

```
827 Если (bSpatialValid)
827   Завершает вызов без значения
829 Вызывает GeometrySet.Reset(true, true)
831 Объявляет — int32 NumPoints = CurveSource->GetPointCount();
832 Цикл — for (int32 k = 0; k < NumPoints; ++k)
834   Вызывает GeometrySet.AddPoint(k, CurveSource->GetPoint(k).Origin)
837 Записывает в bSpatialValid значение true
```

<a id="sym-672024"></a>

## USpaceCurveDeformationMechanic::UpdateRenderGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 842 · function

```
void USpaceCurveDeformationMechanic::UpdateRenderGeometry()
```

AST · строки 842–872

```
844 Если (bRenderGeometryValid)
844   Завершает вызов без значения
846 Объявляет — int32 NumPoints = CurveSource->GetPointCount();
848 Вызывает RenderPoints->Clear()
849 Вызывает RenderSegments->Clear()
851 Если (NumPoints > 0)
853   Цикл — for (int32 k = 0; k < NumPoints; ++k)
855     Объявляет — FFrame3d Point = CurveSource->GetPoint(k);
856     Объявляет — bool bSelected = SelectedPointIDs.Contains(k);
857     Вызывает RenderPoints->AddPoint(FRenderablePoint((FVector)Point.Origin, (bSelected) ? SelectedColor : CurrentPointsColor, PointsSize, DepthBias))
861   Объявляет — int32 StopIndex = CurveSource->IsLoop() ? NumPoints : (NumPoints-1);
862   Цикл — for (int32 k = 0; k < StopIndex; ++k)
864     Объявляет — FFrame3d PointA = CurveSource->GetPoint(k);
865     Объявляет — FFrame3d PointB = CurveSource->GetPoint((k + 1) % NumPoints);
866     Вызывает RenderSegments->AddLine( FRenderableLine((FVector)PointA.Origin, (FVector)PointB.Origin, NormalCurveColor, SegmentsThickness, DepthBias))
871 Записывает в bRenderGeometryValid значение true
```

<a id="sym-672025"></a>

## FSpaceCurveDeformationMechanicSelectionChange::FSpaceCurveDeformationMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 878 · function

```
FSpaceCurveDeformationMechanicSelectionChange::FSpaceCurveDeformationMechanicSelectionChange(const TArray<int32> & FromIDs,const TArray<int32> & ToIDs)
```

AST · строки 878–882

```
880 Записывает в From значение FromIDs
881 Записывает в To значение ToIDs
```

<a id="sym-672026"></a>

## FSpaceCurveDeformationMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 884 · function

```
void FSpaceCurveDeformationMechanicSelectionChange::Apply(UObject * Object)
```

AST · строки 884–887

```
886 Вызывает Cast<USpaceCurveDeformationMechanic>(Object)->UpdateSelection(To)
```

<a id="sym-672027"></a>

## FSpaceCurveDeformationMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 889 · function

```
void FSpaceCurveDeformationMechanicSelectionChange::Revert(UObject * Object)
```

AST · строки 889–892

```
891 Вызывает Cast<USpaceCurveDeformationMechanic>(Object)->UpdateSelection(From)
```

<a id="sym-672028"></a>

## FSpaceCurveDeformationMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 894 · function

```
FString FSpaceCurveDeformationMechanicSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FSpaceCurveDeformationMechanicSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает TEXT("FSpaceCurveDeformationMechanicSelectionChange")
```

<a id="sym-672029"></a>

## FSpaceCurveDeformationMechanicMovementChange::FSpaceCurveDeformationMechanicMovementChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 902 · function

```
FSpaceCurveDeformationMechanicMovementChange::FSpaceCurveDeformationMechanicMovementChange(const TArray<FFrame3d> & FromPositions,const TArray<FFrame3d> & ToPositions)
```

AST · строки 902–906

```
904 Записывает в From значение FromPositions
905 Записывает в To значение ToPositions
```

<a id="sym-672030"></a>

## FSpaceCurveDeformationMechanicMovementChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 908 · function

```
void FSpaceCurveDeformationMechanicMovementChange::Apply(UObject * Object)
```

AST · строки 908–911

```
910 Вызывает Cast<USpaceCurveDeformationMechanic>(Object)->UpdateCurve(To)
```

<a id="sym-672031"></a>

## FSpaceCurveDeformationMechanicMovementChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 913 · function

```
void FSpaceCurveDeformationMechanicMovementChange::Revert(UObject * Object)
```

AST · строки 913–916

```
915 Вызывает Cast<USpaceCurveDeformationMechanic>(Object)->UpdateCurve(From)
```

<a id="sym-672032"></a>

## FSpaceCurveDeformationMechanicMovementChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 918 · function

```
FString FSpaceCurveDeformationMechanicMovementChange::ToString() const
```

Возвращает результат TEXT с аргументами "FSpaceCurveDeformationMechanicMovementChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–921

```
920 Возвращает TEXT("FSpaceCurveDeformationMechanicMovementChange")
```

<a id="sym-672033"></a>

## USpatialCurveDistanceMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpatialCurveDistanceMechanic.cpp, строка 13 · function

```
void USpatialCurveDistanceMechanic::Setup(UInteractiveTool * ParentToolIn)
```

Передаёт управление UInteractionMechanic::Setup с аргументами ParentToolIn. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает UInteractionMechanic::Setup(ParentToolIn)
```

<a id="sym-672034"></a>

## USpatialCurveDistanceMechanic::InitializePolyCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpatialCurveDistanceMechanic.cpp, строка 19 · function

```
void USpatialCurveDistanceMechanic::InitializePolyCurve(const TArray<FVector3d> & CurvePoints,const FTransform3d & TransformIn)
```

AST · строки 19–27

```
21 Записывает в Curve значение CurvePoints
22 Записывает в Transform значение TransformIn
23 Цикл — for (int32 k = 0; k < Curve.Num(); ++k)
25   Записывает в Curve[k] значение TransformIn.TransformPosition(Curve[k])
```

<a id="sym-672035"></a>

## USpatialCurveDistanceMechanic::InitializePolyLoop

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpatialCurveDistanceMechanic.cpp, строка 30 · function

```
void USpatialCurveDistanceMechanic::InitializePolyLoop(const TArray<FVector3d> & CurvePoints,const FTransform3d & TransformIn)
```

AST · строки 30–34

```
32 Вызывает InitializePolyCurve(CurvePoints, TransformIn)
33 Вызывает Curve.Add(CurvePoints[0])
```

<a id="sym-672036"></a>

## USpatialCurveDistanceMechanic::UpdateCurrentDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpatialCurveDistanceMechanic.cpp, строка 37 · function

```
void USpatialCurveDistanceMechanic::UpdateCurrentDistance(const FRay & WorldRay)
```

AST · строки 37–60

```
39 Объявляет — FVector3d RayNearest = FVector3d::ZeroVector;
40 Объявляет — FVector3d CurveNearest = FVector3d::ZeroVector;
42 Объявляет — FRay3d Ray(WorldRay);
43 Объявляет — int NumV = Curve.Num() - 1;
44 Объявляет — double MinDistSqr = TNumericLimits<double>::Max();
45 Цикл — for (int k = 0; k < NumV; ++k)
47   Объявляет — FDistRay3Segment3d Distance(Ray, FSegment3d(Curve[k], Curve[k + 1]));
48   Объявляет — double DistSqr = Distance.GetSquared();
49   Если (DistSqr < MinDistSqr)
51     Записывает в MinDistSqr значение DistSqr
52     Записывает в RayNearest значение Distance.RayClosestPoint
53     Записывает в CurveNearest значение Distance.SegmentClosestPoint
57 Записывает в CurrentDistance значение FMathd::Sqrt(MinDistSqr)
58 Записывает в CurrentCurvePoint значение CurveNearest
59 Записывает в CurrentSpacePoint значение RayNearest
```

<a id="sym-672037"></a>

## USpatialCurveDistanceMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpatialCurveDistanceMechanic.cpp, строка 64 · function

```
void USpatialCurveDistanceMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 64–74

```
66 Объявляет — FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
67 Объявляет — float PDIScale = RenderCameraState.GetPDIScalingFactor();
68 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
70 Объявляет — FColor AxisColor(128, 128, 0);
71 Вызывает PDI->DrawLine( (FVector)CurrentCurvePoint, (FVector)CurrentSpacePoint, AxisColor, 1, 1.0f*PDIScale, 0.0f, true)
```

<a id="sym-672038"></a>

## UE::Private::MeshOpPreviewLocal::DisplayCriticalWarningMessage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 18 · function

```
void UE::Private::MeshOpPreviewLocal::DisplayCriticalWarningMessage(const FText & InMessage,float ExpireDuration=5.0f)
```

AST · строки 18–27

```
20 Ветка препроцессора — #if WITH_EDITOR
21   Объявляет — FNotificationInfo Info(InMessage);
22   Записывает в Info.ExpireDuration значение ExpireDuration
23   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
26 Вызывает UE_LOGF(LogGeometry, Warning, "%ls", *InMessage.ToString())
```

<a id="sym-672039"></a>

## UE::Private::MeshOpPreviewLocal::MaxActiveBackgroundTasksWithOverride

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 33 · function

```
int32 UE::Private::MeshOpPreviewLocal::MaxActiveBackgroundTasksWithOverride(int32 MaxWithoutOverride)
```

AST · строки 33–37

```
35 Объявляет — int32 Override = CVarOverrideMaxBackgroundTasks.GetValueOnAnyThread();
36 Возвращает Override > 0 ? Override : MaxWithoutOverride
```

<a id="sym-672040"></a>

## UMeshOpPreviewWithBackgroundCompute::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 43 · function

```
void UMeshOpPreviewWithBackgroundCompute::Setup(UWorld * InWorld)
```

AST · строки 43–50

```
45 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this, TEXT("PreviewMesh"))
46 Вызывает PreviewMesh->CreateInWorld(InWorld, FTransform::Identity)
47 Записывает в PreviewWorld значение InWorld
48 Записывает в bResultValid значение false
49 Записывает в bMeshInitialized значение false
```

<a id="sym-672041"></a>

## UMeshOpPreviewWithBackgroundCompute::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 52 · function

```
void UMeshOpPreviewWithBackgroundCompute::Setup(UWorld * InWorld,IDynamicMeshOperatorFactory * OpGenerator)
```

AST · строки 52–57

```
54 Вызывает Setup(InWorld)
55 Записывает в BackgroundCompute значение MakeUnique<FBackgroundDynamicMeshComputeSource>(OpGenerator)
56 Записывает в BackgroundCompute->MaxActiveTaskCount значение UE::Private::MeshOpPreviewLocal::MaxActiveBackgroundTasksWithOverride(MaxActiveBackgroundTasks)
```

<a id="sym-672042"></a>

## UMeshOpPreviewWithBackgroundCompute::ChangeOpFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 59 · function

```
void UMeshOpPreviewWithBackgroundCompute::ChangeOpFactory(IDynamicMeshOperatorFactory * OpGenerator)
```

AST · строки 59–66

```
61 Вызывает CancelCompute()
62 Записывает в BackgroundCompute значение MakeUnique<FBackgroundDynamicMeshComputeSource>(OpGenerator)
63 Записывает в BackgroundCompute->MaxActiveTaskCount значение UE::Private::MeshOpPreviewLocal::MaxActiveBackgroundTasksWithOverride(MaxActiveBackgroundTasks)
64 Записывает в bResultValid значение false
65 Записывает в bMeshInitialized значение false
```

<a id="sym-672043"></a>

## UMeshOpPreviewWithBackgroundCompute::ClearOpFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 68 · function

```
void UMeshOpPreviewWithBackgroundCompute::ClearOpFactory()
```

AST · строки 68–74

```
70 Вызывает CancelCompute()
71 Записывает в BackgroundCompute значение nullptr
72 Записывает в bResultValid значение false
73 Записывает в bMeshInitialized значение false
```

<a id="sym-672044"></a>

## UMeshOpPreviewWithBackgroundCompute::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 77 · function

```
FDynamicMeshOpResult UMeshOpPreviewWithBackgroundCompute::Shutdown()
```

AST · строки 77–92

```
79 Вызывает CancelCompute()
81 Объявляет — FDynamicMeshOpResult Result;
82 Записывает в Result.Mesh значение PreviewMesh->ExtractPreviewMesh()
83 Записывает в Result.Transform значение FTransformSRT3d(PreviewMesh->GetTransform())
85 Вызывает PreviewMesh->SetVisible(false)
86 Вызывает PreviewMesh->Disconnect()
87 Записывает в PreviewMesh значение nullptr
89 Записывает в PreviewWorld значение nullptr
91 Возвращает Result
```

<a id="sym-672045"></a>

## UMeshOpPreviewWithBackgroundCompute::CancelCompute

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 95 · function

```
void UMeshOpPreviewWithBackgroundCompute::CancelCompute()
```

AST · строки 95–101

```
97 Если (BackgroundCompute)
99   Вызывает BackgroundCompute->CancelActiveCompute()
```

<a id="sym-672046"></a>

## UMeshOpPreviewWithBackgroundCompute::Cancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 103 · function

```
void UMeshOpPreviewWithBackgroundCompute::Cancel()
```

AST · строки 103–110

```
105 Вызывает CancelCompute()
107 Вызывает PreviewMesh->SetVisible(false)
108 Вызывает PreviewMesh->Disconnect()
109 Записывает в PreviewMesh значение nullptr
```

<a id="sym-672047"></a>

## UMeshOpPreviewWithBackgroundCompute::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 113 · function

```
void UMeshOpPreviewWithBackgroundCompute::Tick(float DeltaTime)
```

AST · строки 113–146

```
115 Если (BackgroundCompute)
117   Вызывает BackgroundCompute->Tick(DeltaTime)
118   Вызывает UpdateResults()
121 Если (!IsUsingWorkingMaterial())
123   Если (OverrideMaterial != nullptr)
125     Вызывает PreviewMesh->SetOverrideRenderMaterial(OverrideMaterial)
127   Иначе
129     Вызывает PreviewMesh->ClearOverrideRenderMaterial()
132   Если (SecondaryMaterial != nullptr)
134     Вызывает PreviewMesh->SetSecondaryRenderMaterial(SecondaryMaterial)
136   Иначе
138     Вызывает PreviewMesh->ClearSecondaryRenderMaterial()
141 Иначе
143   Вызывает PreviewMesh->SetOverrideRenderMaterial(WorkingMaterial)
144   Вызывает PreviewMesh->ClearSecondaryRenderMaterial()
```

<a id="sym-672048"></a>

## UMeshOpPreviewWithBackgroundCompute::SetMaxActiveBackgroundTasks

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 149 · function

```
void UMeshOpPreviewWithBackgroundCompute::SetMaxActiveBackgroundTasks(int32 InMaxActiveBackgroundTasks)
```

AST · строки 149–156

```
151 Записывает в MaxActiveBackgroundTasks значение InMaxActiveBackgroundTasks
152 Если (BackgroundCompute)
154   Записывает в BackgroundCompute->MaxActiveTaskCount значение UE::Private::MeshOpPreviewLocal::MaxActiveBackgroundTasksWithOverride(MaxActiveBackgroundTasks)
```

<a id="sym-672049"></a>

## UMeshOpPreviewWithBackgroundCompute::UpdateResults

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 159 · function

```
void UMeshOpPreviewWithBackgroundCompute::UpdateResults()
```

AST · строки 159–206

```
161 Если (BackgroundCompute == nullptr)
163   Записывает в LastComputeStatus значение EBackgroundComputeTaskStatus::NotComputing
164   Завершает вызов без значения
167 Объявляет — FBackgroundDynamicMeshComputeSource::FStatus Status = BackgroundCompute->CheckStatus();
168 Записывает в LastComputeStatus значение Status.TaskStatus
170 Если (LastComputeStatus == EBackgroundComputeTaskStatus::ValidResultAvailable || (bAllowDirtyResultUpdates && LastComputeStatus == EBackgroundComputeTaskStatus::DirtyResultAvailable))
173   Объявляет — TUniquePtr<FDynamicMeshOperator> MeshOp = BackgroundCompute->ExtractResult();
174   Вызывает OnOpCompleted.Broadcast(MeshOp.Get())
176   Объявляет — TUniquePtr<FDynamicMesh3> ResultMesh = MeshOp->ExtractResult();
177   Вызывает PreviewMesh->SetTransform((FTransform)MeshOp->GetResultTransform())
179   Объявляет — UPreviewMesh::ERenderUpdateMode UpdateType = (bMeshTopologyIsConstant && bMeshInitialized) ? UPreviewMesh::ERenderUpdateMode::FastUpdate : UPreviewMesh::ERenderUpdateMode::FullUpdate;
183   Вызывает PreviewMesh->UpdatePreview(MoveTemp(*ResultMesh), UpdateType, ChangingAttributeFlags)
184   Записывает в bMeshInitialized значение true
186   Вызывает PreviewMesh->SetVisible(bVisible)
187   Записывает в bResultValid значение (LastComputeStatus == EBackgroundComputeTaskStatus::ValidResultAvailable)
188   Записывает в ValidResultComputeTimeSeconds значение Status.ElapsedTime
190   Вызывает OnMeshUpdated.Broadcast(this)
192   Записывает в bWaitingForBackgroundTasks значение false
194 Иначе
194   Если (int WaitingTaskCount; BackgroundCompute->IsWaitingForBackgroundTasks(WaitingTaskCount))
196     Если (!bWaitingForBackgroundTasks)
198       Вызывает UE::Private::MeshOpPreviewLocal::DisplayCriticalWarningMessage(LOCTEXT("TooManyBackgroundTasks", "Too many background tasks: Cancelling earlier tasks before generating new preview."))
199       Записывает в bWaitingForBackgroundTasks значение true
202   Иначе
204     Записывает в bWaitingForBackgroundTasks значение false
```

<a id="sym-672050"></a>

## UMeshOpPreviewWithBackgroundCompute::InvalidateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 209 · function

```
void UMeshOpPreviewWithBackgroundCompute::InvalidateResult()
```

AST · строки 209–216

```
211 Если (BackgroundCompute)
213   Вызывает BackgroundCompute->NotifyActiveComputeInvalidated()
215 Записывает в bResultValid значение false
```

<a id="sym-672051"></a>

## UMeshOpPreviewWithBackgroundCompute::GetCurrentResultCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 219 · function

```
bool UMeshOpPreviewWithBackgroundCompute::GetCurrentResultCopy(FDynamicMesh3 & MeshOut,bool bOnlyIfValid)
```

AST · строки 219–230

```
221 Если ( HaveValidResult() || bOnlyIfValid == false)
223   Вызывает PreviewMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { MeshOut = ReadMesh; })
227   Возвращает true
229 Возвращает false
```

<a id="sym-672052"></a>

## UMeshOpPreviewWithBackgroundCompute::GetCurrentResultCopy::__anon0f6423de0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 224 · function

```
UMeshOpPreviewWithBackgroundCompute::GetCurrentResultCopy::__anon0f6423de0102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&]
225 Записывает в MeshOut значение ReadMesh
```

<a id="sym-672053"></a>

## UMeshOpPreviewWithBackgroundCompute::ProcessCurrentMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 232 · function

```
bool UMeshOpPreviewWithBackgroundCompute::ProcessCurrentMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc,bool bOnlyIfValid)
```

AST · строки 232–240

```
234 Если (HaveValidResult() || bOnlyIfValid == false)
236   Вызывает PreviewMesh->ProcessMesh(ProcessFunc)
237   Возвращает true
239 Возвращает false
```

<a id="sym-672054"></a>

## UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 243 · function

```
void UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials(UMaterialInterface * StandardMaterialIn,UMaterialInterface * WorkingMaterialIn)
```

AST · строки 243–248

```
245 Объявляет — TArray<UMaterialInterface*> Materials;
246 Вызывает Materials.Add(StandardMaterialIn)
247 Вызывает ConfigureMaterials(Materials, WorkingMaterialIn)
```

<a id="sym-672055"></a>

## UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 251 · function

```
void UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials(TArray<UMaterialInterface * > StandardMaterialsIn,UMaterialInterface * WorkingMaterialIn,UMaterialInterface * SecondaryMaterialIn)
```

AST · строки 251–264

```
256 Записывает в this->StandardMaterials значение StandardMaterialsIn
257 Записывает в this->WorkingMaterial значение WorkingMaterialIn
258 Записывает в this->SecondaryMaterial значение SecondaryMaterialIn
260 Если (PreviewMesh != nullptr)
262   Вызывает PreviewMesh->SetMaterials(this->StandardMaterials)
```

<a id="sym-672056"></a>

## UMeshOpPreviewWithBackgroundCompute::ConfigurePreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 266 · function

```
void UMeshOpPreviewWithBackgroundCompute::ConfigurePreviewMaterials(UMaterialInterface * InProgressMaterialIn,UMaterialInterface * SecondaryMaterialIn)
```

AST · строки 266–272

```
270 Записывает в this->WorkingMaterial значение InProgressMaterialIn
271 Записывает в this->SecondaryMaterial значение SecondaryMaterialIn
```

<a id="sym-672057"></a>

## UMeshOpPreviewWithBackgroundCompute::DisablePreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 274 · function

```
void UMeshOpPreviewWithBackgroundCompute::DisablePreviewMaterials()
```

AST · строки 274–278

```
276 Записывает в this->WorkingMaterial значение nullptr
277 Записывает в this->SecondaryMaterial значение nullptr
```

<a id="sym-672058"></a>

## UMeshOpPreviewWithBackgroundCompute::SetVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 280 · function

```
void UMeshOpPreviewWithBackgroundCompute::SetVisibility(bool bVisibleIn)
```

AST · строки 280–284

```
282 Записывает в bVisible значение bVisibleIn
283 Вызывает PreviewMesh->SetVisible(bVisible)
```

<a id="sym-672059"></a>

## UMeshOpPreviewWithBackgroundCompute::SetIsMeshTopologyConstant

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 286 · function

```
void UMeshOpPreviewWithBackgroundCompute::SetIsMeshTopologyConstant(bool bOn,EMeshRenderAttributeFlags ChangingAttributesIn)
```

AST · строки 286–290

```
288 Записывает в bMeshTopologyIsConstant значение bOn
289 Записывает в ChangingAttributeFlags значение ChangingAttributesIn
```

<a id="sym-672060"></a>

## UMeshOpPreviewWithBackgroundCompute::IsUsingWorkingMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/MeshOpPreviewHelpers.cpp, строка 293 · function

```
bool UMeshOpPreviewWithBackgroundCompute::IsUsingWorkingMaterial()
```

AST · строки 293–298

```
295 Возвращает WorkingMaterial && BackgroundCompute && LastComputeStatus == EBackgroundComputeTaskStatus::InProgress && BackgroundCompute->GetElapsedComputeTime() > SecondsBeforeWorkingMaterial
```

<a id="sym-672061"></a>

## FModelingComponentsModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsModule.cpp, строка 11 · function

```
void FModelingComponentsModule::StartupModule()
```

AST · строки 11–17

```
13 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FModelingComponentsModule::OnPostEngineInit)
16 Вызывает FModuleManager::Get().LoadModule(TEXT("GeometryFramework"))
```

<a id="sym-672062"></a>

## FModelingComponentsModule::OnPostEngineInit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsModule.cpp, строка 19 · function

```
void FModelingComponentsModule::OnPostEngineInit()
```

AST · строки 19–32

```
21 Если (AllowDebugViewmodes())
26   Объявляет — UMaterial* VertexColorMaterial = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolset/Materials/M_DynamicMeshComponentVtxColor"));
27   Если (ensure(VertexColorMaterial))
29     Вызывает UBaseDynamicMeshComponent::SetDefaultVertexColorMaterial(VertexColorMaterial)
```

<a id="sym-672063"></a>

## FModelingComponentsModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsModule.cpp, строка 34 · function

```
void FModelingComponentsModule::ShutdownModule()
```

AST · строки 34–37

```
36 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-672064"></a>

## UModelingComponentsSettings::GetSectionText

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsSettings.cpp, строка 12 · function

```
FText UModelingComponentsSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "ModelingComponentsProjectSettingsName", "Modeling Mode Tools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("ModelingComponentsProjectSettingsName", "Modeling Mode Tools")
```

<a id="sym-672065"></a>

## UModelingComponentsSettings::GetSectionDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsSettings.cpp, строка 17 · function

```
FText UModelingComponentsSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "ModelingComponentsProjectSettingsDescription", "Configure Tool-level Settings for the Modeling Tools Editor Mode plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("ModelingComponentsProjectSettingsDescription", "Configure Tool-level Settings for the Modeling Tools Editor Mode plugin")
```

<a id="sym-672066"></a>

## UModelingComponentsEditorSettings::GetSectionText

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsSettings.cpp, строка 22 · function

```
FText UModelingComponentsEditorSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "ModelingComponentsEditorSettingsName", "Modeling Mode Tools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("ModelingComponentsEditorSettingsName", "Modeling Mode Tools")
```

<a id="sym-672067"></a>

## UModelingComponentsEditorSettings::GetSectionDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsSettings.cpp, строка 27 · function

```
FText UModelingComponentsEditorSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "ModelingComponentsEditorSettingsDescription", "Configure Tool-level Settings for the Modeling Tools Editor Mode plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ModelingComponentsEditorSettingsDescription", "Configure Tool-level Settings for the Modeling Tools Editor Mode plugin")
```

<a id="sym-672068"></a>

## UModelingComponentsSettings::ApplyDefaultsToCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingComponentsSettings.cpp, строка 34 · function

```
void UModelingComponentsSettings::ApplyDefaultsToCreateMeshObjectParams(FCreateMeshObjectParams & Params)
```

AST · строки 34–44

```
36 Объявляет — const UModelingComponentsSettings* Settings = GetDefault<UModelingComponentsSettings>();
37 Если (Settings)
39   Записывает в Params.bEnableCollision значение Settings->bEnableCollision
40   Записывает в Params.CollisionMode значение Settings->CollisionMode
41   Записывает в Params.bGenerateLightmapUVs значение Settings->bGenerateLightmapUVs
42   Записывает в Params.bEnableRaytracingSupport значение Settings->bEnableRayTracing
```

<a id="sym-672069"></a>

## FCreateMeshObjectParams::FCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 22 · function

```
FCreateMeshObjectParams::FCreateMeshObjectParams(bool bConstructWithDefaultModelingComponentSettings)
```

AST · строки 22–29

```
24 Если (bConstructWithDefaultModelingComponentSettings && !CVarConstructMeshObjectsWithoutModelingComponentSettings.GetValueOnGameThread())
27   Вызывает UModelingComponentsSettings::ApplyDefaultsToCreateMeshObjectParams(*this)
```

<a id="sym-672070"></a>

## FCreateMeshObjectParams::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 31 · function

```
void FCreateMeshObjectParams::SetMesh(FMeshDescription && MeshDescriptionIn)
```

AST · строки 31–35

```
33 Записывает в MeshDescription значение MoveTemp(MeshDescriptionIn)
34 Записывает в MeshType значение ECreateMeshObjectSourceMeshType::MeshDescription
```

<a id="sym-672071"></a>

## FCreateMeshObjectParams::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 37 · function

```
void FCreateMeshObjectParams::SetMesh(const UE::Geometry::FDynamicMesh3 * DynamicMeshIn)
```

AST · строки 37–45

```
39 Записывает в DynamicMesh значение *DynamicMeshIn
40 Записывает в MeshType значение ECreateMeshObjectSourceMeshType::DynamicMesh
41 Если (DynamicMesh)
43   Вызывает UE::Geometry::FNonManifoldMappingSupport::RemoveAllNonManifoldMappingData(*DynamicMesh)
```

<a id="sym-672072"></a>

## FCreateMeshObjectParams::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 47 · function

```
void FCreateMeshObjectParams::SetMesh(UE::Geometry::FDynamicMesh3 && DynamicMeshIn)
```

AST · строки 47–55

```
49 Записывает в DynamicMesh значение MoveTemp(DynamicMeshIn)
50 Записывает в MeshType значение ECreateMeshObjectSourceMeshType::DynamicMesh
51 Если (DynamicMesh)
53   Вызывает UE::Geometry::FNonManifoldMappingSupport::RemoveAllNonManifoldMappingData(*DynamicMesh)
```

<a id="sym-672073"></a>

## UE::Modeling::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 63 · function

```
FCreateMeshObjectResult UE::Modeling::CreateMeshObject(UInteractiveToolManager * ToolManager,FCreateMeshObjectParams && CreateMeshParams)
```

Границы Ctags · строки 63–81

```
65 Если (ensure(ToolManager))
67   Объявляет — UModelingObjectsCreationAPI* UseAPI = ToolManager->GetContextObjectStore()->FindContext<UModelingObjectsCreationAPI>();
68   Если (UseAPI)
70     Если (UseAPI->HasMoveVariants())
72       Возвращает UseAPI->CreateMeshObject(MoveTemp(CreateMeshParams))
74     Иначе
76       Возвращает UseAPI->CreateMeshObject(CreateMeshParams)
80 Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_NoAPIFound }
```

<a id="sym-672074"></a>

## UE::Modeling::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 87 · function

```
FCreateTextureObjectResult UE::Modeling::CreateTextureObject(UInteractiveToolManager * ToolManager,FCreateTextureObjectParams && CreateTexParams)
```

Границы Ctags · строки 87–105

```
89 Если (ensure(ToolManager))
91   Объявляет — UModelingObjectsCreationAPI* UseAPI = ToolManager->GetContextObjectStore()->FindContext<UModelingObjectsCreationAPI>();
92   Если (UseAPI)
94     Если (UseAPI->HasMoveVariants())
96       Возвращает UseAPI->CreateTextureObject(MoveTemp(CreateTexParams))
98     Иначе
100       Возвращает UseAPI->CreateTextureObject(CreateTexParams)
104 Возвращает FCreateTextureObjectResult{ ECreateModelingObjectResult::Failed_NoAPIFound }
```

<a id="sym-672075"></a>

## UE::Modeling::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 111 · function

```
FCreateMaterialObjectResult UE::Modeling::CreateMaterialObject(UInteractiveToolManager * ToolManager,FCreateMaterialObjectParams && CreateMaterialParams)
```

Границы Ctags · строки 111–129

```
113 Если (ensure(ToolManager))
115   Объявляет — UModelingObjectsCreationAPI* UseAPI = ToolManager->GetContextObjectStore()->FindContext<UModelingObjectsCreationAPI>();
116   Если (UseAPI)
118     Если (UseAPI->HasMoveVariants())
120       Возвращает UseAPI->CreateMaterialObject(MoveTemp(CreateMaterialParams))
122     Иначе
124       Возвращает UseAPI->CreateMaterialObject(CreateMaterialParams)
128 Возвращает FCreateMaterialObjectResult{ ECreateModelingObjectResult::Failed_NoAPIFound }
```

<a id="sym-672076"></a>

## UE::Modeling::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 135 · function

```
FCreateActorResult UE::Modeling::CreateNewActor(UInteractiveToolManager * ToolManager,FCreateActorParams && CreateActorParams)
```

Границы Ctags · строки 135–153

```
137 Если (ensure(ToolManager))
139   Объявляет — UModelingObjectsCreationAPI* UseAPI = ToolManager->GetContextObjectStore()->FindContext<UModelingObjectsCreationAPI>();
140   Если (UseAPI)
142     Если (UseAPI->HasMoveVariants())
144       Возвращает UseAPI->CreateNewActor(MoveTemp(CreateActorParams))
146     Иначе
148       Возвращает UseAPI->CreateNewActor(CreateActorParams)
152 Возвращает FCreateActorResult{ ECreateModelingObjectResult::Failed_NoAPIFound }
```

<a id="sym-672077"></a>

## UE::Modeling::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 157 · function

```
FCreateComponentResult UE::Modeling::CreateNewComponentOnActor(UInteractiveToolManager * ToolManager,FCreateComponentParams && CreateComponentParams)
```

Границы Ctags · строки 157–175

```
159 Если (ensure(ToolManager))
161   Объявляет — UModelingObjectsCreationAPI* UseAPI = ToolManager->GetContextObjectStore()->FindContext<UModelingObjectsCreationAPI>();
162   Если (UseAPI)
164     Если (UseAPI->HasMoveVariants())
166       Возвращает UseAPI->CreateNewComponentOnActor(MoveTemp(CreateComponentParams))
168     Иначе
170       Возвращает UseAPI->CreateNewComponentOnActor(CreateComponentParams)
174 Возвращает FCreateComponentResult{ ECreateModelingObjectResult::Failed_NoAPIFound }
```

<a id="sym-672078"></a>

## UE::Modeling::GetComponentAssetBaseName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 180 · function

```
FString UE::Modeling::GetComponentAssetBaseName(UActorComponent * Component,bool bRemoveAutoGeneratedSuffixes)
```

Границы Ctags · строки 180–208

```
182 Если (!ensure(Component != nullptr))
184   Возвращает TEXT("InvalidComponent")
188 Объявляет — FString ResultName = (Component->GetOwner()->GetRootComponent() == Component) ? Component->GetOwner()->GetActorNameOrLabel() : Component->GetName();
190 Если (bRemoveAutoGeneratedSuffixes)
192   Записывает в ResultName значение UE::Modeling::StripGeneratedAssetSuffixFromName(ResultName)
196 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
197 Если (StaticMeshComponent != nullptr)
199   Объявляет — UStaticMesh* SourceMesh = StaticMeshComponent->GetStaticMesh();
200   Если (SourceMesh)
202     Объявляет — FString AssetName = FPaths::GetBaseFilename(SourceMesh->GetName());
203     Записывает в ResultName значение (bRemoveAutoGeneratedSuffixes) ? UE::Modeling::StripGeneratedAssetSuffixFromName(AssetName) : AssetName
207 Возвращает ResultName
```

<a id="sym-672079"></a>

## UE::Modeling::StripGeneratedAssetSuffixFromName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 213 · function

```
FString UE::Modeling::StripGeneratedAssetSuffixFromName(FString InputName)
```

Границы Ctags · строки 213–247

```
216 Объявляет — int32 Index;
217 Если (!InputName.FindLastChar('_', Index))
219   Возвращает InputName
222 Объявляет — int32 Len = InputName.Len();
223 Объявляет — int32 Count = 0, Letters = 0, Numbers = 0;
224 Цикл — for (int32 k = Index + 1; k < Len; ++k)
226   Если (FChar::IsHexDigit(InputName[k]) == false)
228     Возвращает InputName
230   Операция — Count++
231   Если (FChar::IsDigit(InputName[k]))
233     Операция — Numbers++
235   Иначе
237     Операция — Letters++
241 Если (Numbers == 0 || Letters == 0 || Count < 8)
243   Возвращает InputName
246 Возвращает InputName.Left(Index)
```

<a id="sym-672080"></a>

## UE::Modeling::GenerateRandomShortHexString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingObjectsCreationAPI.cpp, строка 253 · function

```
FString UE::Modeling::GenerateRandomShortHexString(int32 NumChars)
```

Границы Ctags · строки 253–288

```
255 Объявляет — int32 FailCount = 0;
256 Цикл с условием — while (FailCount++ < 10)
258   Объявляет — FGuid Guid = FGuid::NewGuid();
259   Объявляет — FString GuidString = Guid.ToString(EGuidFormats::UniqueObjectGuid).ToUpper();
260   Объявляет — FString Result;
261   Объявляет — int32 Digits = 0, Letters = 0;
262   Цикл — for (int32 k = 0; k < GuidString.Len(); ++k)
264     Объявляет — TCHAR Character = GuidString[k];
265     Если (FChar::IsHexDigit(Character))
267       Вызывает Result.AppendChar(Character)
268       Если (FChar::IsDigit(Character))
270         Операция — Digits++
272       Иначе
274         Операция — Letters++
277     Если (Result.Len() == NumChars)
279       Если (Digits > 0 && Letters > 0)
281         Возвращает Result
283       Выходит из ближайшего цикла или switch — break;
287 Возвращает TEXT("BADGUID1")
```

<a id="sym-672081"></a>

## UE::ToolTarget::GetTargetActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 56 · function

```
AActor * UE::ToolTarget::GetTargetActor(UToolTarget * Target)
```

Границы Ctags · строки 56–65

```
58 Объявляет — ISceneComponentBackedTarget* TargetComponent = Cast<ISceneComponentBackedTarget>(Target);
59 Если (TargetComponent)
61   Возвращает TargetComponent->GetOwnerActor()
63 Вызывает ensure(false)
64 Возвращает nullptr
```

<a id="sym-672082"></a>

## UE::ToolTarget::SafeDeleteActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 67 · function

```
void UE::ToolTarget::SafeDeleteActor(AActor * Actor)
```

Границы Ctags с фрагментами · строки 67–89

```
69 Если (!Actor)
72   Завершает вызов без значения
74 Если (UWorld* ActorWorld = Actor->GetWorld())
76   Ветка препроцессора — #if WITH_EDITOR
78     Если (GIsEditor && GUnrealEd)
80       Вызывает GUnrealEd->DeleteActors(TArray{ Actor }, ActorWorld, GUnrealEd->GetSelectedActors()->GetElementSelectionSet())
82     Фрагмент с неоднозначным синтаксисом — else
86   Вызывает ActorWorld->DestroyActor(Actor)
```

<a id="sym-672083"></a>

## UE::ToolTarget::GetTargetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 91 · function

```
UPrimitiveComponent * UE::ToolTarget::GetTargetComponent(UToolTarget * Target)
```

Границы Ctags · строки 91–99

```
93 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
94 Если (TargetComponent)
96   Возвращает TargetComponent->GetOwnerComponent()
98 Возвращает nullptr
```

<a id="sym-672084"></a>

## UE::ToolTarget::GetTargetSceneComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 101 · function

```
USceneComponent * UE::ToolTarget::GetTargetSceneComponent(UToolTarget * Target)
```

Границы Ctags · строки 101–109

```
103 Объявляет — ISceneComponentBackedTarget* TargetComponent = Cast<ISceneComponentBackedTarget>(Target);
104 Если (TargetComponent)
106   Возвращает TargetComponent->GetOwnerSceneComponent()
108 Возвращает nullptr
```

<a id="sym-672085"></a>

## UE::ToolTarget::GetHumanReadableName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 111 · function

```
FString UE::ToolTarget::GetHumanReadableName(UToolTarget * Target)
```

Границы Ctags · строки 111–126

```
113 Объявляет — IAssetBackedTarget* TargetAsset = Cast<IAssetBackedTarget>(Target);
114 Если (TargetAsset)
116   Возвращает TargetAsset->GetSourceData()->GetName()
119 Объявляет — ISceneComponentBackedTarget* TargetComponent = Cast<ISceneComponentBackedTarget>(Target);
120 Если (TargetComponent)
122   Возвращает TargetComponent->GetOwnerSceneComponent()->GetFullGroupName(false)
125 Возвращает FString("")
```

<a id="sym-672086"></a>

## UE::ToolTarget::HideSourceObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 128 · function

```
bool UE::ToolTarget::HideSourceObject(UToolTarget * Target)
```

Границы Ctags · строки 128–138

```
130 Объявляет — ISceneComponentBackedTarget* TargetComponent = Cast<ISceneComponentBackedTarget>(Target);
131 Если (TargetComponent)
133   Вызывает TargetComponent->SetOwnerVisibility(false)
134   Возвращает true
136 Вызывает ensure(false)
137 Возвращает false
```

<a id="sym-672087"></a>

## UE::ToolTarget::ShowSourceObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 140 · function

```
bool UE::ToolTarget::ShowSourceObject(UToolTarget * Target)
```

Границы Ctags · строки 140–150

```
142 Объявляет — ISceneComponentBackedTarget* TargetComponent = Cast<ISceneComponentBackedTarget>(Target);
143 Если (TargetComponent)
145   Вызывает TargetComponent->SetOwnerVisibility(true)
146   Возвращает true
148 Вызывает ensure(false)
149 Возвращает false
```

<a id="sym-672088"></a>

## UE::ToolTarget::SetSourceObjectVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 153 · function

```
bool UE::ToolTarget::SetSourceObjectVisible(UToolTarget * Target,bool bVisible)
```

Границы Ctags · строки 153–163

```
155 Если (bVisible)
157   Возвращает ShowSourceObject(Target)
159 Иначе
161   Возвращает HideSourceObject(Target)
```

<a id="sym-672089"></a>

## UE::ToolTarget::GetLocalToWorldTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 166 · function

```
FTransform3d UE::ToolTarget::GetLocalToWorldTransform(UToolTarget * Target)
```

Границы Ctags · строки 166–174

```
168 Объявляет — ISceneComponentBackedTarget* TargetComponent = Cast<ISceneComponentBackedTarget>(Target);
169 Если (TargetComponent)
171   Возвращает (FTransform3d)TargetComponent->GetWorldTransform()
173 Возвращает FTransform3d()
```

<a id="sym-672090"></a>

## UE::ToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 176 · function

```
FComponentMaterialSet UE::ToolTarget::GetMaterialSet(UToolTarget * Target,bool bPreferAssetMaterials)
```

Границы Ctags · строки 176–185

```
178 Объявляет — FComponentMaterialSet MaterialSet;
179 Объявляет — IMaterialProvider* MaterialProvider = Cast<IMaterialProvider>(Target);
180 Если (ensure(MaterialProvider))
182   Вызывает MaterialProvider->GetMaterialSet(MaterialSet, bPreferAssetMaterials)
184 Возвращает MaterialSet
```

<a id="sym-672091"></a>

## UE::ToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 188 · function

```
bool UE::ToolTarget::CommitMaterialSetUpdate(UToolTarget * Target,const FComponentMaterialSet & UpdatedMaterials,bool bApplyToAsset)
```

Границы Ctags · строки 188–199

```
193 Объявляет — IMaterialProvider* MaterialProvider = Cast<IMaterialProvider>(Target);
194 Если (MaterialProvider)
196   Возвращает MaterialProvider->CommitMaterialSetUpdate(UpdatedMaterials, bApplyToAsset)
198 Возвращает false
```

<a id="sym-672092"></a>

## UE::ToolTarget::GetMeshDescriptionLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 202 · function

```
TArray<EMeshLODIdentifier> UE::ToolTarget::GetMeshDescriptionLODs(UToolTarget * Target,bool & bOutTargetSupportsLODs,bool bOnlyReturnDefaultLOD,bool bExcludeAutoGeneratedLODs)
```

Границы Ctags · строки 202–215

```
204 Если (!bOnlyReturnDefaultLOD)
206   Если (IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target))
208     Записывает в bOutTargetSupportsLODs значение MeshDescriptionProvider->SupportsLODs()
209     Возвращает MeshDescriptionProvider->GetAvailableLODs(bExcludeAutoGeneratedLODs)
212 Записывает в bOutTargetSupportsLODs значение false
213 Объявляет — TArray<EMeshLODIdentifier> DefaultArray{ EMeshLODIdentifier::Default };
214 Возвращает DefaultArray
```

<a id="sym-672093"></a>

## UE::ToolTarget::GetTargetMeshDescriptionLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 218 · function

```
EMeshLODIdentifier UE::ToolTarget::GetTargetMeshDescriptionLOD(UToolTarget * Target,bool & bOutTargetSupportsLODs)
```

Границы Ctags · строки 218–230

```
222 Если (IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target))
224   Записывает в bOutTargetSupportsLODs значение MeshDescriptionProvider->SupportsLODs()
225   Возвращает MeshDescriptionProvider->GetMeshDescriptionLOD()
228 Записывает в bOutTargetSupportsLODs значение false
229 Возвращает EMeshLODIdentifier::Default
```

<a id="sym-672094"></a>

## UE::ToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 232 · function

```
const FMeshDescription * UE::ToolTarget::GetMeshDescription(UToolTarget * Target,const FGetMeshParameters & GetMeshParams)
```

Границы Ctags · строки 232–243

```
234 Объявляет — static FMeshDescription EmptyMeshDescription;
236 Объявляет — IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target);
237 Если (MeshDescriptionProvider)
239   Возвращает MeshDescriptionProvider->GetMeshDescription(GetMeshParams)
241 Вызывает ensure(false)
242 Возвращает &EmptyMeshDescription
```

<a id="sym-672095"></a>

## UE::ToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 245 · function

```
FMeshDescription UE::ToolTarget::GetEmptyMeshDescription(UToolTarget * Target)
```

Границы Ctags · строки 245–256

```
247 Объявляет — static FMeshDescription EmptyMeshDescription;
249 Объявляет — IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target);
250 Если (MeshDescriptionProvider)
252   Возвращает MeshDescriptionProvider->GetEmptyMeshDescription()
254 Вызывает ensure(false)
255 Возвращает EmptyMeshDescription
```

<a id="sym-672096"></a>

## UE::ToolTarget::GetMeshDescriptionCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 258 · function

```
FMeshDescription UE::ToolTarget::GetMeshDescriptionCopy(UToolTarget * Target,const FGetMeshParameters & GetMeshParams)
```

Границы Ctags · строки 258–267

```
260 Объявляет — IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target);
261 Если (MeshDescriptionProvider)
263   Возвращает MeshDescriptionProvider->GetMeshDescriptionCopy(GetMeshParams)
265 Вызывает ensure(false)
266 Возвращает FMeshDescription()
```

<a id="sym-672097"></a>

## UE::ToolTarget::GetDynamicMeshCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 269 · function

```
FDynamicMesh3 UE::ToolTarget::GetDynamicMeshCopy(UToolTarget * Target,bool bWantMeshTangents)
```

Границы Ctags · строки 269–274

```
271 Объявляет — FGetMeshParameters GetMeshParams;
272 Записывает в GetMeshParams.bWantMeshTangents значение bWantMeshTangents
273 Возвращает GetDynamicMeshCopy(Target, GetMeshParams)
```

<a id="sym-672098"></a>

## UE::ToolTarget::GetTriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 276 · function

```
int32 UE::ToolTarget::GetTriangleCount(UToolTarget * Target)
```

Границы Ctags · строки 276–300

```
278 Объявляет — IPersistentDynamicMeshSource* DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target);
279 Если (DynamicMeshSource)
281   Объявляет — UDynamicMesh* DynamicMesh = DynamicMeshSource->GetDynamicMeshContainer();
282   Если (DynamicMesh == nullptr)
284     Возвращает 0
287   Возвращает DynamicMesh->GetTriangleCount()
290 Объявляет — IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target);
291 Если (MeshDescriptionProvider)
293   Если (const FMeshDescription* MeshDescription = MeshDescriptionProvider->GetMeshDescription())
295     Возвращает MeshDescription->Triangles().Num()
299 Возвращает 0
```

<a id="sym-672099"></a>

## UE::ToolTarget::GetDynamicMeshCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 302 · function

```
FDynamicMesh3 UE::ToolTarget::GetDynamicMeshCopy(UToolTarget * Target,const FGetMeshParameters & InGetMeshParams)
```

Границы Ctags · строки 302–348

```
304 Объявляет — IPersistentDynamicMeshSource* DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target);
305 Если (DynamicMeshSource)
307   Объявляет — UDynamicMesh* DynamicMesh = DynamicMeshSource->GetDynamicMeshContainer();
308   Объявляет — FDynamicMesh3 Mesh;
309   Если (DynamicMesh == nullptr)
311     Возвращает Mesh
314   Вызывает DynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { Mesh = ReadMesh; })
315   Возвращает Mesh
318 Объявляет — IDynamicMeshProvider* DynamicMeshProvider = Cast<IDynamicMeshProvider>(Target);
319 Если (DynamicMeshProvider)
321   Возвращает DynamicMeshProvider->GetDynamicMesh(InGetMeshParams)
324 Объявляет — IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Target);
325 Объявляет — FDynamicMesh3 Mesh(EMeshComponents::FaceGroups);
326 Вызывает Mesh.EnableAttributes()
327 Если (MeshDescriptionProvider)
329   Объявляет — FMeshDescriptionToDynamicMesh Converter;
330   Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение true
331   Записывает в Converter.bUseCompactedPolygonGroupIDValues значение true
332   Вызывает Converter.SetPolygonGroupToMaterialIndexMap(MeshDescriptionProvider->GetPolygonGroupToMaterialIndexMap())
333   Если (InGetMeshParams.bWantMeshTangents)
335     Объявляет — const FMeshDescription MeshDescriptionCopy = MeshDescriptionProvider->GetMeshDescriptionCopy(InGetMeshParams);
336     Вызывает Converter.Convert(&MeshDescriptionCopy, Mesh, InGetMeshParams.bWantMeshTangents)
338   Иначе
340     Вызывает Converter.Convert(MeshDescriptionProvider->GetMeshDescription(InGetMeshParams), Mesh)
343   Возвращает Mesh
346 Вызывает ensure(false)
347 Возвращает Mesh
```

<a id="sym-672100"></a>

## UE::ToolTarget::GetDynamicMeshCopy::__anon024bb6ef0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 314 · function

```
UE::ToolTarget::GetDynamicMeshCopy::__anon024bb6ef0102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [&]
314 Записывает в Mesh значение ReadMesh
```

<a id="sym-672101"></a>

## UE::ToolTarget::CommitMeshDescriptionUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 351 · function

```
UE::ToolTarget::EDynamicMeshUpdateResult UE::ToolTarget::CommitMeshDescriptionUpdate(UToolTarget * Target,const FMeshDescription * UpdatedMesh,const FComponentMaterialSet * UpdatedMaterials,const FCommitMeshParameters & CommitParams)
```

Границы Ctags · строки 351–371

```
353 Если (!ensure(UpdatedMesh != nullptr))
355   Возвращает EDynamicMeshUpdateResult::Failed
358 Объявляет — IMeshDescriptionCommitter* MeshDescriptionCommitter = Cast<IMeshDescriptionCommitter>(Target);
359 Если (!ensure(MeshDescriptionCommitter))
361   Возвращает EDynamicMeshUpdateResult::Failed
364 Если (UpdatedMaterials != nullptr)
366   Вызывает CommitMaterialSetUpdate(Target, *UpdatedMaterials, true)
369 Объявляет — bool bOK = MeshDescriptionCommitter->CommitMeshDescription(*UpdatedMesh, CommitParams);
370 Возвращает (bOK) ? EDynamicMeshUpdateResult::Ok : EDynamicMeshUpdateResult::Failed
```

<a id="sym-672102"></a>

## UE::ToolTarget::CommitMeshDescriptionUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 374 · function

```
UE::ToolTarget::EDynamicMeshUpdateResult UE::ToolTarget::CommitMeshDescriptionUpdate(UToolTarget * Target,FMeshDescription && UpdatedMesh,const FCommitMeshParameters & CommitParams)
```

Границы Ctags · строки 374–382

```
376 Если (IMeshDescriptionCommitter* MeshDescriptionCommitter = Cast<IMeshDescriptionCommitter>(Target))
378   Объявляет — bool bOK = MeshDescriptionCommitter->CommitMeshDescription(MoveTemp(UpdatedMesh), CommitParams);
379   Возвращает (bOK) ? EDynamicMeshUpdateResult::Ok : EDynamicMeshUpdateResult::Failed
381 Возвращает EDynamicMeshUpdateResult::Failed
```

<a id="sym-672103"></a>

## UE::ToolTarget::CommitMeshDescriptionUpdateViaDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 385 · function

```
UE::ToolTarget::EDynamicMeshUpdateResult UE::ToolTarget::CommitMeshDescriptionUpdateViaDynamicMesh(UToolTarget * Target,const UE::Geometry::FDynamicMesh3 & UpdatedMesh,bool bHaveModifiedTopology,const FCommitMeshParameters & CommitParams)
```

Границы Ctags · строки 385–419

```
391 Объявляет — IMeshDescriptionCommitter* MeshDescriptionCommitter = Cast<IMeshDescriptionCommitter>(Target);
392 Если (!ensure(MeshDescriptionCommitter))
394   Возвращает EDynamicMeshUpdateResult::Failed
397 Объявляет — FDynamicMeshToMeshDescription Converter;
398 Вызывает Converter.SetMaterialIDMapFromInverseMap(MeshDescriptionCommitter->GetPolygonGroupToMaterialIndexMap())
399 Объявляет — FMeshDescription ConvertedMesh;
400 Если (bHaveModifiedTopology)
402   Записывает в ConvertedMesh значение UE::ToolTarget::GetEmptyMeshDescription(Target)
403   Вызывает Converter.Convert(&UpdatedMesh, ConvertedMesh)
405 Иначе
412   Записывает в ConvertedMesh значение UE::ToolTarget::GetMeshDescriptionCopy(Target, FGetMeshParameters())
413   Вызывает Converter.Update(&UpdatedMesh, ConvertedMesh)
417 Объявляет — bool bOK = MeshDescriptionCommitter->CommitMeshDescription(MoveTemp(ConvertedMesh), CommitParams);
418 Возвращает (bOK) ? EDynamicMeshUpdateResult::Ok : EDynamicMeshUpdateResult::Failed
```

<a id="sym-672104"></a>

## UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 423 · function

```
void UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource(IPersistentDynamicMeshSource & DynamicMeshSource,const FDynamicMesh3 & UpdatedMesh,bool bHaveModifiedTopology)
```

Границы Ctags · строки 423–451

```
427 Объявляет — UDynamicMesh* DynamicMesh = DynamicMeshSource.GetDynamicMeshContainer();
428 Если (!ensureMsgf(DynamicMesh, TEXT("Unable to commit mesh, perhaps the Component backing the " "ToolTarget was destroyed while the tool was active?")))
431   Завершает вызов без значения
434 Объявляет — TUniquePtr<FDynamicMesh3> CurrentMesh = DynamicMesh->ExtractMesh();
435 Объявляет — TSharedPtr<FDynamicMesh3> CurrentMeshShared(CurrentMesh.Release());
437 Вызывает DynamicMesh->EditMesh([&](FDynamicMesh3& EditMesh) { EditMesh.CompactCopy(UpdatedMesh); FNonManifoldMappingSupport::RemoveAllNonManifoldMappingData(EditMesh); })
443 Объявляет — TSharedPtr<FDynamicMesh3> NewMeshShared = MakeShared<FDynamicMesh3>();
444 Вызывает DynamicMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { *NewMeshShared = ReadMesh; })
446 Объявляет — TUniquePtr<FMeshReplacementChange> ReplaceChange = MakeUnique<FMeshReplacementChange>(CurrentMeshShared, NewMeshShared);
448 Вызывает DynamicMeshSource.CommitDynamicMeshChange(MoveTemp(ReplaceChange), LOCTEXT("CommitDynamicMeshUpdate_MeshSource", "Update Mesh"))
```

<a id="sym-672105"></a>

## UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource::__anon024bb6ef0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 438 · function

```
UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource::__anon024bb6ef0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 438–441

```
437 Захват лямбды — [&]
439 Вызывает EditMesh.CompactCopy(UpdatedMesh)
440 Вызывает FNonManifoldMappingSupport::RemoveAllNonManifoldMappingData(EditMesh)
```

<a id="sym-672106"></a>

## UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource::__anon024bb6ef0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 444 · function

```
UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource::__anon024bb6ef0302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [&]
444 Записывает в *NewMeshShared значение ReadMesh
```

<a id="sym-672107"></a>

## UE::ToolTarget::CommitDynamicMeshUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 453 · function

```
UE::ToolTarget::EDynamicMeshUpdateResult UE::ToolTarget::CommitDynamicMeshUpdate(UToolTarget * Target,const FDynamicMesh3 & UpdatedMesh,bool bHaveModifiedTopology,const FConversionToMeshDescriptionOptions & ConversionOptions,const FComponentMaterialSet * UpdatedMaterials)
```

Границы Ctags · строки 453–512

```
459 Если (UpdatedMaterials != nullptr)
461   Вызывает CommitMaterialSetUpdate(Target, *UpdatedMaterials, true)
464 Объявляет — IPersistentDynamicMeshSource* DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target);
465 Если (DynamicMeshSource)
467   Вызывает Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource( *DynamicMeshSource, UpdatedMesh, bHaveModifiedTopology)
470   Возвращает EDynamicMeshUpdateResult::Ok
473 Объявляет — IDynamicMeshCommitter* DynamicMeshCommitter = Cast<IDynamicMeshCommitter>(Target);
474 Если (DynamicMeshCommitter)
476   Объявляет — IDynamicMeshCommitter::FDynamicMeshCommitInfo CommitInfo;
477   Записывает в CommitInfo.bTopologyChanged значение bHaveModifiedTopology
478   Записывает в CommitInfo.bPolygroupsChanged значение ConversionOptions.bSetPolyGroups
479   Записывает в CommitInfo.bPositionsChanged значение ConversionOptions.bUpdatePositions
480   Записывает в CommitInfo.bNormalsChanged значение ConversionOptions.bUpdateNormals
481   Записывает в CommitInfo.bTangentsChanged значение ConversionOptions.bUpdateTangents
482   Записывает в CommitInfo.bUVsChanged значение ConversionOptions.bUpdateUVs
483   Записывает в CommitInfo.bVertexColorsChanged значение ConversionOptions.bUpdateVtxColors
484   Записывает в CommitInfo.bTransformVertexColorsSRGBToLinear значение ConversionOptions.bTransformVtxColorsSRGBToLinear
486   Вызывает DynamicMeshCommitter->CommitDynamicMesh(UpdatedMesh, CommitInfo)
488   Возвращает EDynamicMeshUpdateResult::Ok
491 Объявляет — IMeshDescriptionCommitter* MeshDescriptionCommitter = Cast<IMeshDescriptionCommitter>(Target);
492 Если (MeshDescriptionCommitter)
494   Объявляет — FMeshDescription ConvertedMesh;
495   Объявляет — FDynamicMeshToMeshDescription Converter(ConversionOptions);
496   Вызывает Converter.SetMaterialIDMapFromInverseMap(MeshDescriptionCommitter->GetPolygonGroupToMaterialIndexMap())
497   Если (!bHaveModifiedTopology)
499     Вызывает Converter.UpdateUsingConversionOptions(&UpdatedMesh, ConvertedMesh)
501   Иначе
503     Вызывает Converter.Convert(&UpdatedMesh, ConvertedMesh)
506   Объявляет — bool bOK = MeshDescriptionCommitter->CommitMeshDescription(MoveTemp(ConvertedMesh));
507   Возвращает (bOK) ? EDynamicMeshUpdateResult::Ok : EDynamicMeshUpdateResult::Failed
510 Вызывает ensure(false)
511 Возвращает EDynamicMeshUpdateResult::Failed
```

<a id="sym-672108"></a>

## UE::ToolTarget::CommitDynamicMeshUVUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 518 · function

```
UE::ToolTarget::EDynamicMeshUpdateResult UE::ToolTarget::CommitDynamicMeshUVUpdate(UToolTarget * Target,const UE::Geometry::FDynamicMesh3 * UpdatedMesh)
```

Границы Ctags · строки 518–562

```
520 Объявляет — IPersistentDynamicMeshSource* DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target);
521 Если (DynamicMeshSource)
525   Возвращает CommitDynamicMeshUpdate(Target, *UpdatedMesh, true)
528 Объявляет — IDynamicMeshCommitter* DynamicMeshCommitter = Cast<IDynamicMeshCommitter>(Target);
529 Если (DynamicMeshCommitter)
531   Объявляет — IDynamicMeshCommitter::FDynamicMeshCommitInfo CommitInfo(false);
532   Записывает в CommitInfo.bUVsChanged значение true
534   Вызывает DynamicMeshCommitter->CommitDynamicMesh(*UpdatedMesh, CommitInfo)
536   Возвращает EDynamicMeshUpdateResult::Ok
539 Объявляет — IMeshDescriptionCommitter* MeshDescriptionCommitter = Cast<IMeshDescriptionCommitter>(Target);
540 Если (!ensure(MeshDescriptionCommitter))
542   Возвращает EDynamicMeshUpdateResult::Failed
545 Объявляет — FMeshDescription NewMeshDescription = UE::ToolTarget::GetMeshDescriptionCopy(Target);
546 Объявляет — bool bVerticesOnly = false;
547 Объявляет — bool bAttributesOnly = true;
548 Объявляет — FDynamicMeshToMeshDescription Converter;
549 Вызывает Converter.SetMaterialIDMapFromInverseMap(MeshDescriptionCommitter->GetPolygonGroupToMaterialIndexMap())
550 Если (FDynamicMeshToMeshDescription::HaveMatchingElementCounts(UpdatedMesh, &NewMeshDescription, bVerticesOnly, bAttributesOnly))
552   Вызывает Converter.UpdateAttributes(UpdatedMesh, NewMeshDescription, false, false, true/*update uvs*/)
554 Иначе
557   Вызывает Converter.Convert(UpdatedMesh, NewMeshDescription)
560 Объявляет — bool bOK = MeshDescriptionCommitter->CommitMeshDescription(MoveTemp(NewMeshDescription));
561 Возвращает (bOK) ? EDynamicMeshUpdateResult::Ok : EDynamicMeshUpdateResult::Failed
```

<a id="sym-672109"></a>

## UE::ToolTarget::CommitDynamicMeshNormalsUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 568 · function

```
UE::ToolTarget::EDynamicMeshUpdateResult UE::ToolTarget::CommitDynamicMeshNormalsUpdate(UToolTarget * Target,const UE::Geometry::FDynamicMesh3 * UpdatedMesh,bool bUpdateTangents)
```

Границы Ctags · строки 568–613

```
573 Объявляет — IPersistentDynamicMeshSource* DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target);
574 Если (DynamicMeshSource)
577   Возвращает CommitDynamicMeshUpdate(Target, *UpdatedMesh, true)
580 Объявляет — IDynamicMeshCommitter* DynamicMeshCommitter = Cast<IDynamicMeshCommitter>(Target);
581 Если (DynamicMeshCommitter)
583   Объявляет — IDynamicMeshCommitter::FDynamicMeshCommitInfo CommitInfo(false);
584   Записывает в CommitInfo.bNormalsChanged значение true
585   Записывает в CommitInfo.bTangentsChanged значение bUpdateTangents
586   Вызывает DynamicMeshCommitter->CommitDynamicMesh(*UpdatedMesh, CommitInfo)
587   Возвращает EDynamicMeshUpdateResult::Ok
590 Объявляет — IMeshDescriptionCommitter* MeshDescriptionCommitter = Cast<IMeshDescriptionCommitter>(Target);
591 Если (!ensure(MeshDescriptionCommitter))
593   Возвращает EDynamicMeshUpdateResult::Failed
596 Объявляет — FMeshDescription NewMeshDescription = UE::ToolTarget::GetMeshDescriptionCopy(Target);
597 Объявляет — bool bVerticesOnly = false;
598 Объявляет — bool bAttributesOnly = true;
599 Объявляет — FDynamicMeshToMeshDescription Converter;
600 Вызывает Converter.SetMaterialIDMapFromInverseMap(MeshDescriptionCommitter->GetPolygonGroupToMaterialIndexMap())
601 Если (FDynamicMeshToMeshDescription::HaveMatchingElementCounts(UpdatedMesh, &NewMeshDescription, bVerticesOnly, bAttributesOnly))
603   Вызывает Converter.UpdateAttributes(UpdatedMesh, NewMeshDescription, true, bUpdateTangents, false)
605 Иначе
608   Вызывает Converter.Convert(UpdatedMesh, NewMeshDescription)
611 Объявляет — bool bOK = MeshDescriptionCommitter->CommitMeshDescription(MoveTemp(NewMeshDescription));
612 Возвращает (bOK) ? EDynamicMeshUpdateResult::Ok : EDynamicMeshUpdateResult::Failed
```

<a id="sym-672110"></a>

## UE::ToolTarget::SupportsIncrementalMeshChanges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 617 · function

```
bool UE::ToolTarget::SupportsIncrementalMeshChanges(UToolTarget * Target)
```

Границы Ctags · строки 617–625

```
619 Объявляет — IPersistentDynamicMeshSource* DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target);
620 Если (DynamicMeshSource)
622   Возвращает DynamicMeshSource->HasDynamicMeshComponent()
624 Возвращает false
```

<a id="sym-672111"></a>

## UE::ToolTarget::ApplyIncrementalMeshEditChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 628 · function

```
bool UE::ToolTarget::ApplyIncrementalMeshEditChange(UToolTarget * Target,TFunctionRef<bool (FDynamicMesh3 & EditMesh,UObject * TransactionTarget)> MeshEditChangeFunc)
```

Границы Ctags · строки 628–644

```
632 Объявляет — IPersistentDynamicMeshSource* DynamicMeshSource = Cast<IPersistentDynamicMeshSource>(Target);
633 Если (DynamicMeshSource && DynamicMeshSource->HasDynamicMeshComponent())
635   Объявляет — bool bOK;
636   Объявляет — UDynamicMeshComponent* Component = DynamicMeshSource->GetDynamicMeshComponent();
637   Вызывает Component->EditMesh([&](FDynamicMesh3& EditMesh) { bOK = MeshEditChangeFunc(EditMesh, Component); })
641   Возвращает bOK
643 Возвращает false
```

<a id="sym-672112"></a>

## UE::ToolTarget::ApplyIncrementalMeshEditChange::__anon024bb6ef0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 638 · function

```
UE::ToolTarget::ApplyIncrementalMeshEditChange::__anon024bb6ef0402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [&]
639 Записывает в bOK значение MeshEditChangeFunc(EditMesh, Component)
```

<a id="sym-672113"></a>

## UE::ToolTarget::ConfigureCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 647 · function

```
bool UE::ToolTarget::ConfigureCreateMeshObjectParams(UToolTarget * SourceTarget,FCreateMeshObjectParams & DerivedParamsOut)
```

Границы Ctags · строки 647–673

```
649 Объявляет — ISceneComponentBackedTarget* ComponentTarget = Cast<ISceneComponentBackedTarget>(SourceTarget);
650 Если (ComponentTarget)
652   Если (Cast<UStaticMeshComponent>(ComponentTarget->GetOwnerSceneComponent()) != nullptr)
654     Записывает в DerivedParamsOut.TypeHint значение ECreateObjectTypeHint::StaticMesh
655     Возвращает true
658   Если (Cast<UDynamicMeshComponent>(ComponentTarget->GetOwnerSceneComponent()) != nullptr)
660     Записывает в DerivedParamsOut.TypeHint значение ECreateObjectTypeHint::DynamicMeshActor
661     Возвращает true
664   Объявляет — AVolume* VolumeActor = Cast<AVolume>(ComponentTarget->GetOwnerActor());
665   Если (VolumeActor != nullptr)
667     Записывает в DerivedParamsOut.TypeHint значение ECreateObjectTypeHint::Volume
668     Записывает в DerivedParamsOut.TypeHintClass значение VolumeActor->GetClass()
669     Возвращает true
672 Возвращает false
```

<a id="sym-672114"></a>

## UE::ToolTarget::GetPhysicsBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 676 · function

```
UBodySetup * UE::ToolTarget::GetPhysicsBodySetup(UToolTarget * Target)
```

Границы Ctags · строки 676–683

```
678 Если (IPhysicsDataSource* PhysicsSource = Cast<IPhysicsDataSource>(Target))
680   Возвращает PhysicsSource->GetBodySetup()
682 Возвращает nullptr
```

<a id="sym-672115"></a>

## UE::ToolTarget::GetPhysicsCollisionDataProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 685 · function

```
IInterface_CollisionDataProvider * UE::ToolTarget::GetPhysicsCollisionDataProvider(UToolTarget * Target)
```

Границы Ctags · строки 685–692

```
687 Если (IPhysicsDataSource* PhysicsSource = Cast<IPhysicsDataSource>(Target))
689   Возвращает PhysicsSource->GetComplexCollisionProvider()
691 Возвращает nullptr
```

<a id="sym-672116"></a>

## UE::ToolTarget::GetStaticMeshFromTargetIfAvailable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 694 · function

```
UStaticMesh * UE::ToolTarget::GetStaticMeshFromTargetIfAvailable(UToolTarget * Target)
```

Границы Ctags · строки 694–699

```
696 Объявляет — IStaticMeshBackedTarget* TargetStaticMeshTarget = Cast<IStaticMeshBackedTarget>(Target);
697 Объявляет — UStaticMesh* TargetStaticMesh = TargetStaticMeshTarget ? TargetStaticMeshTarget->GetStaticMesh() : nullptr;
698 Возвращает TargetStaticMesh
```

<a id="sym-672117"></a>

## UE::ToolTarget::GetSkeletalMeshFromTargetIfAvailable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 701 · function

```
USkeletalMesh * UE::ToolTarget::GetSkeletalMeshFromTargetIfAvailable(UToolTarget * Target)
```

Границы Ctags · строки 701–706

```
703 Объявляет — ISkeletalMeshBackedTarget* TargetSkeletalMeshTarget = Cast<ISkeletalMeshBackedTarget>(Target);
704 Объявляет — USkeletalMesh* TargetSkeletalMesh = TargetSkeletalMeshTarget ? TargetSkeletalMeshTarget->GetSkeletalMesh() : nullptr;
705 Возвращает TargetSkeletalMesh
```

<a id="sym-672118"></a>

## UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 709 · function

```
void UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo(UObject * Object)
```

Границы Ctags · строки 709–733

```
711 Если (CVarCapturePostEditChangeInTransactions->GetBool() && !bSuppressPostEditChangeCapture)
713   Вызывает Object->PostEditChange()
715 Иначе
717   Объявляет — TGuardValue<ITransaction*> SuppressTransaction(GUndo, nullptr);
718   Вызывает Object->PostEditChange()
724   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
726     Вызывает FStaticMeshCompilingManager::Get().FinishCompilation({StaticMesh})
728   Иначе
728     Если (USkinnedAsset* SkinnedAsset = Cast<USkinnedAsset>(Object))
730       Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({SkinnedAsset})
```

<a id="sym-672119"></a>

## UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::FScopedSuppressPostEditChangeCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 735 · function

```
UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::FScopedSuppressPostEditChangeCapture()
```

Выполняет присваивание bSuppressPostEditChangeCapture из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 735–739

```
738 Записывает в bSuppressPostEditChangeCapture значение true
```

<a id="sym-672120"></a>

## UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::~FScopedSuppressPostEditChangeCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ModelingToolTargetUtil.cpp, строка 741 · function

```
UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::~FScopedSuppressPostEditChangeCapture()
```

Выполняет присваивание bSuppressPostEditChangeCapture из bSavedValue. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 741–744

```
743 Записывает в bSuppressPostEditChangeCapture значение bSavedValue
```

<a id="sym-672121"></a>

## UE::Geometry::ComponentTypeSupportsCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 33 · function

```
bool UE::Geometry::ComponentTypeSupportsCollision(const UPrimitiveComponent * Component,EComponentCollisionSupportLevel SupportLevel)
```

Границы Ctags · строки 33–50

```
37 Если (Cast<UStaticMeshComponent>(Component) != nullptr)
39   Возвращает true
41 Если (Cast<UDynamicMeshComponent>(Component) != nullptr)
43   Возвращает true
45 Если (Cast<UBrushComponent>(Component) != nullptr)
47   Возвращает SupportLevel == EComponentCollisionSupportLevel::ReadOnly
49 Возвращает false
```

<a id="sym-672122"></a>

## UE::Geometry::GetCollisionSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 53 · function

```
FComponentCollisionSettings UE::Geometry::GetCollisionSettings(const UPrimitiveComponent * Component)
```

Границы Ctags · строки 53–77

```
55 Объявляет — FComponentCollisionSettings Settings;
57 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component) )
59   Если (const UBodySetup* BodySetup = GetBodySetup(Component))
61     Записывает в Settings.CollisionTypeFlag значение (int32)BodySetup->CollisionTraceFlag
64 Иначе
64   Если (const UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
66     Записывает в Settings.CollisionTypeFlag значение DynamicMeshComponent->CollisionType
68   Иначе
68     Если (const UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
70       Если (BrushComponent->BrushBodySetup)
72         Записывает в Settings.CollisionTypeFlag значение (int32)BrushComponent->BrushBodySetup->CollisionTraceFlag
76 Возвращает Settings
```

<a id="sym-672123"></a>

## UE::Geometry::GetCollisionShapes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 80 · function

```
bool UE::Geometry::GetCollisionShapes(const UPrimitiveComponent * Component,FKAggregateGeom & AggGeom)
```

Границы Ctags · строки 80–105

```
82 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
84   Если (const UBodySetup* BodySetup = GetBodySetup(Component))
86     Записывает в AggGeom значение BodySetup->AggGeom
87     Возвращает true
90 Иначе
90   Если (const UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
92     Записывает в AggGeom значение DynamicMeshComponent->GetSimpleCollisionShapes()
93     Возвращает true
95   Иначе
95     Если (const UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
97       Если (BrushComponent->BrushBodySetup)
99         Записывает в AggGeom значение BrushComponent->BrushBodySetup->AggGeom
100         Возвращает true
104 Возвращает false
```

<a id="sym-672124"></a>

## UE::Geometry::GetCollisionShapes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 107 · function

```
bool UE::Geometry::GetCollisionShapes(const UPrimitiveComponent * Component,FSimpleShapeSet3d & ShapeSet)
```

Границы Ctags · строки 107–117

```
109 Объявляет — FKAggregateGeom AggGeom;
110 Если (UE::Geometry::GetCollisionShapes(Component, AggGeom))
112   Вызывает UE::Geometry::GetShapeSet(AggGeom, ShapeSet)
113   Возвращает true
116 Возвращает false
```

<a id="sym-672125"></a>

## UE::Geometry::UpdateSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 124 · function

```
void UE::Geometry::UpdateSimpleCollision(UBodySetup * BodySetup,const FKAggregateGeom * NewGeometry,UStaticMesh * StaticMesh,FComponentCollisionSettings CollisionSettings)
```

Границы Ctags · строки 124–167

```
130 Вызывает BodySetup->Modify()
131 Вызывает BodySetup->RemoveSimpleCollision()
134 Записывает в BodySetup->AggGeom значение *NewGeometry
137 Записывает в BodySetup->CollisionTraceFlag значение (ECollisionTraceFlag)CollisionSettings.CollisionTypeFlag
140 Вызывает BodySetup->CreatePhysicsMeshes()
142 Если (StaticMesh != nullptr)
144   Вызывает StaticMesh->RecreateNavCollision()
147   Цикл — for (FThreadSafeObjectIterator Iter(UStaticMeshComponent::StaticClass()); Iter; ++Iter)
149     Объявляет — UStaticMeshComponent* SMComponent = Cast<UStaticMeshComponent>(*Iter);
150     Если (SMComponent->GetStaticMesh() == StaticMesh)
152       Если (SMComponent->IsPhysicsStateCreated())
154         Вызывает SMComponent->RecreatePhysicsState()
160   Объявляет — [[maybe_unused]] bool MarkedDirty = StaticMesh->MarkPackageDirty();
162   Ветка препроцессора — #if WITH_EDITORONLY_DATA
164     Вызывает StaticMesh->SetCustomizedCollision(CollisionSettings.bIsGeneratedCollision)
```

<a id="sym-672126"></a>

## UE::Geometry::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 172 · function

```
const UBodySetup * UE::Geometry::GetBodySetup(const UPrimitiveComponent * Component)
```

Границы Ctags · строки 172–191

```
174 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
176   Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
178     Возвращает StaticMesh->GetBodySetup()
181 Иначе
181   Если (const UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
183     Возвращает BrushComponent->BrushBodySetup
185   Иначе
185     Если (const UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
187       Возвращает DynamicMeshComponent->GetBodySetup()
190 Возвращает nullptr
```

<a id="sym-672127"></a>

## UE::Geometry::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 193 · function

```
UBodySetup * UE::Geometry::GetBodySetup(UPrimitiveComponent * Component)
```

Границы Ctags · строки 193–212

```
195 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
197   Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
199     Возвращает StaticMesh->GetBodySetup()
202 Иначе
202   Если (UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
204     Возвращает BrushComponent->BrushBodySetup
206   Иначе
206     Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
208       Возвращает DynamicMeshComponent->GetBodySetup()
211 Возвращает nullptr
```

<a id="sym-672128"></a>

## UE::Geometry::SetSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 216 · function

```
bool UE::Geometry::SetSimpleCollision(UPrimitiveComponent * Component,const FSimpleShapeSet3d * ShapeSet,FComponentCollisionSettings CollisionSettings)
```

Границы Ctags · строки 216–253

```
221 Объявляет — FPhysicsDataCollection PhysicsData;
222 Вызывает PhysicsData.InitializeFromComponent(Component, false)
223 Если (ensure(PhysicsData.SourceComponent.IsValid()) == false || ensure(ShapeSet != nullptr) == false )
225   Возвращает false
228 Записывает в PhysicsData.Geometry значение *ShapeSet
229 Вызывает PhysicsData.CopyGeometryToAggregate()
231 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
233   Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
235     Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
237       Вызывает UpdateSimpleCollision(BodySetup, &PhysicsData.AggGeom, StaticMesh, CollisionSettings)
238       Возвращает true
242 Иначе
242   Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
244     Вызывает DynamicMeshComponent->Modify()
245     Объявляет — UBodySetup* BodySetup = DynamicMeshComponent->GetBodySetup();
246     Вызывает BodySetup->Modify()
247     Записывает в DynamicMeshComponent->CollisionType значение (ECollisionTraceFlag)CollisionSettings.CollisionTypeFlag
248     Вызывает DynamicMeshComponent->SetSimpleCollisionShapes(PhysicsData.AggGeom, true)
249     Возвращает true
252 Возвращает false
```

<a id="sym-672129"></a>

## UE::Geometry::TransformSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 257 · function

```
bool UE::Geometry::TransformSimpleCollision(UPrimitiveComponent * Component,const FTransform3d & Transform)
```

Границы Ctags · строки 257–294

```
261 Объявляет — FPhysicsDataCollection PhysicsData;
262 Вызывает PhysicsData.InitializeFromComponent(Component, true)
263 Если ( ensure(PhysicsData.SourceComponent.IsValid()) == false)
265   Возвращает false
268 Вызывает PhysicsData.Geometry.ApplyTransform(Transform)
269 Вызывает PhysicsData.ClearAggregate()
270 Вызывает PhysicsData.CopyGeometryToAggregate()
272 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
274   Объявляет — FComponentCollisionSettings Settings = GetCollisionSettings(Component);
275   Записывает в Settings.bIsGeneratedCollision значение false
276   Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
278     Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
280       Вызывает UpdateSimpleCollision(BodySetup, &PhysicsData.AggGeom, StaticMesh, Settings)
281       Возвращает true
285 Иначе
285   Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
287     Вызывает DynamicMeshComponent->Modify()
288     Объявляет — UBodySetup* BodySetup = DynamicMeshComponent->GetBodySetup();
289     Вызывает BodySetup->Modify()
290     Вызывает DynamicMeshComponent->SetSimpleCollisionShapes(PhysicsData.AggGeom, true)
291     Возвращает true
293 Возвращает false
```

<a id="sym-672130"></a>

## UE::Geometry::AppendSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 299 · function

```
bool UE::Geometry::AppendSimpleCollision(const UPrimitiveComponent * Component,FSimpleShapeSet3d * ShapeSetOut,const FTransform3d & Transform)
```

Границы Ctags · строки 299–313

```
304 Объявляет — FPhysicsDataCollection PhysicsData;
305 Вызывает PhysicsData.InitializeFromComponent(Component, true)
306 Если (ensure(PhysicsData.SourceComponent.IsValid()) == false || ensure(ShapeSetOut != nullptr) == false)
308   Возвращает false
311 Вызывает ShapeSetOut->Append(PhysicsData.Geometry, Transform)
312 Возвращает true
```

<a id="sym-672131"></a>

## UE::Geometry::AppendSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 316 · function

```
bool UE::Geometry::AppendSimpleCollision(const UPrimitiveComponent * Component,FSimpleShapeSet3d * ShapeSetOut,const TArray<FTransform3d> & TransformSeqeuence)
```

Границы Ctags · строки 316–331

```
321 Объявляет — FPhysicsDataCollection PhysicsData;
322 Вызывает PhysicsData.InitializeFromComponent(Component, true)
323 Если (ensure(PhysicsData.SourceComponent.IsValid()) == false || ensure(ShapeSetOut != nullptr) == false)
325   Возвращает false
328 Вызывает ShapeSetOut->Append(PhysicsData.Geometry, TransformSeqeuence)
330 Возвращает true
```

<a id="sym-672132"></a>

## UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 335 · function

```
void UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper(const FKAggregateGeom & AggGeom,FVector ExternalScale,const FSimpleCollisionTriangulationSettings & TriangulationSettings,const FSimpleCollisionToMeshAttributeSettings & MeshAttributeSettings,TFunctionRef<void (int32 Index,const FKShapeElem & ShapeElem,FDynamicMesh3 &)> DynamicMeshCallback,TFunctionRef<bool (const FKShapeElem &)> IncludeElement)
```

AST · строки 335–590

```
343 Объявляет — bool bInitializeConvexAndLevelSetUVs = MeshAttributeSettings.bEnableAttributes && MeshAttributeSettings.bInitializeConvexAndLevelSetUVs;
344 Объявляет — bool bSetToPerTriangleNormals = MeshAttributeSettings.bEnableAttributes && MeshAttributeSettings.bSetToPerTriangleNormals;
347 Объявляет — auto TransformVerts = [](FTransform Transform, TArrayView<FVector3d> Vertices, TArrayView<FVector3f> Normals = TArrayView<FVector3f>()) { for (FVector3d& V : Vertices) { V = Transform.TransformPosition(V); } for (FVector3f& N : Normals) { N = (FVector3f)VectorUtil::TransformNormal<double>(Transform, (FVector3d)N); } };
358 Объявляет — auto TranslateVerts = [](FVector3d Offset, TArrayView<FVector3d> Vertices) { for (FVector3d& V : Vertices) { V += Offset; } };
365 Объявляет — auto InvertTris = [](TArrayView<FIndex3i> Tris) { for (FIndex3i& Tri : Tris) { Swap(Tri.B, Tri.C); } };
373 Объявляет — auto RunCallbacks = [&MeshAttributeSettings, &DynamicMeshCallback, bSetToPerTriangleNormals] (int32 Index, const FKShapeElem& ShapeElem, FMeshShapeGenerator& Gen) { if (!MeshAttributeSettings.bEnableAttributes) { Gen.ResetAttributes(true); } FDynamicMesh3 ShapeMesh(&Gen); if (bSetToPerTriangleNormals) { FMeshNormals::InitializeMeshToPerTriangleNormals(&ShapeMesh); } // otherwise allow the generator's normals to pass through DynamicMeshCallback(Index, ShapeElem, ShapeMesh); };
389 Объявляет — int32 ShapeIndex = 0;
390 Перебор — for (const FKSphereElem& Sphere : AggGeom.SphereElems)
392   Если (!IncludeElement(Sphere))
394     Переходит к следующей итерации — continue;
396   Объявляет — FVector Center = Sphere.Center * ExternalScale;
397   Объявляет — double Radius = FMath::Max(FMathf::ZeroTolerance, Sphere.Radius) * ExternalScale.GetAbsMin();
398   Если (TriangulationSettings.bUseBoxSphere)
400     Объявляет — FBoxSphereGenerator BoxSphereGen;
401     Записывает в BoxSphereGen.Box.Frame.Origin значение Center
402     Записывает в BoxSphereGen.Radius значение Radius
403     Объявляет — int32 StepsPerSide = FMath::Max(1, TriangulationSettings.BoxSphereStepsPerSide);
404     Записывает в BoxSphereGen.EdgeVertices значение FIndex3i(StepsPerSide, StepsPerSide, StepsPerSide)
405     Вызывает BoxSphereGen.Generate()
406     Вызывает RunCallbacks(ShapeIndex++, Sphere, BoxSphereGen)
408   Иначе
410     Объявляет — FSphereGenerator LatLongSphereGen;
411     Записывает в LatLongSphereGen.Radius значение Radius
412     Записывает в LatLongSphereGen.NumPhi значение LatLongSphereGen.NumTheta = FMath::Max(1, TriangulationSettings.LatLongSphereSteps)
413     Записывает в LatLongSphereGen.bPolygroupPerQuad значение false
414     Вызывает LatLongSphereGen.Generate()
415     Вызывает TranslateVerts(FVector3d(Center), LatLongSphereGen.Vertices)
416     Вызывает RunCallbacks(ShapeIndex++, Sphere, LatLongSphereGen)
420 Перебор — for (const FKBoxElem& Box : AggGeom.BoxElems)
422   Если (!IncludeElement(Box))
424     Переходит к следующей итерации — continue;
426   Объявляет — FMinimalBoxMeshGenerator BoxGen;
427   Записывает в BoxGen.Box значение UE::Geometry::FOrientedBox3d( FFrame3d(FVector3d(Box.Center * ExternalScale), FQuaterniond(Box.Rotation.Quaternion())), 0.5 * FVector3d(Box.X, Box.Y, Box.Z) * ExternalScale)
430   Вызывает BoxGen.Generate()
431   Вызывает RunCallbacks(ShapeIndex++, Box, BoxGen)
434 Перебор — for (const FKSphylElem& Capsule : AggGeom.SphylElems)
436   Если (!IncludeElement(Capsule))
438     Переходит к следующей итерации — continue;
440   Объявляет — FCapsuleGenerator CapsuleGen;
441   Записывает в CapsuleGen.Radius значение (double)Capsule.GetScaledRadius(ExternalScale)
442   Записывает в CapsuleGen.SegmentLength значение (double)Capsule.GetScaledCylinderLength(ExternalScale)
443   Записывает в CapsuleGen.NumHemisphereArcSteps значение TriangulationSettings.CapsuleHemisphereSteps
444   Записывает в CapsuleGen.NumCircleSteps значение TriangulationSettings.CapsuleCircleSteps
445   Записывает в CapsuleGen.bPolygroupPerQuad значение false
446   Вызывает CapsuleGen.Generate()
447   Вызывает TranslateVerts(FVector3d(0, 0, -0.5 * CapsuleGen.SegmentLength), CapsuleGen.Vertices)
448   Объявляет — FTransform Transform = Capsule.GetTransform();
449   Вызывает Transform.ScaleTranslation(ExternalScale)
451   Вызывает TransformVerts(Transform, CapsuleGen.Vertices, CapsuleGen.Normals)
452   Вызывает RunCallbacks(ShapeIndex++, Capsule, CapsuleGen)
455 Перебор — for (const FKConvexElem& Convex : AggGeom.ConvexElems)
457   Если (!IncludeElement(Convex))
459     Переходит к следующей итерации — continue;
461   Объявляет — FTransform ElemTransform = Convex.GetTransform();
462   Вызывает ElemTransform.ScaleTranslation(ExternalScale)
463   Вызывает ElemTransform.MultiplyScale3D(ExternalScale)
464   Объявляет — const int32 NumVertices = Convex.VertexData.Num();
465   Объявляет — const int32 NumTris = Convex.IndexData.Num() / 3;
466   Объявляет — bool bInvert = ElemTransform.GetDeterminant() < 0;
470   Объявляет — FDynamicMesh3 ConvexMesh(EMeshComponents::None);
471   Цикл — for (int32 k = 0; k < NumVertices; ++k)
473     Вызывает ConvexMesh.AppendVertex(ElemTransform.TransformPosition(FVector3d(Convex.VertexData[k])))
475   Объявляет — int32 NumTriangles = Convex.IndexData.Num() / 3;
476   Цикл — for (int32 k = 0; k < NumTriangles; ++k)
479     Вызывает ConvexMesh.AppendTriangle(Convex.IndexData[3 * k], Convex.IndexData[3 * k + 2], Convex.IndexData[3 * k + 1])
481   Если (bInvert)
483     Вызывает ConvexMesh.ReverseOrientation(false /*bFlipNormals*/)
486   Если (MeshAttributeSettings.bEnableAttributes)
488     Вызывает ConvexMesh.EnableTriangleGroups(0)
489     Вызывает ConvexMesh.EnableAttributes()
490     Если (bSetToPerTriangleNormals)
492       Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&ConvexMesh)
494     Иначе
496       Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(ConvexMesh.Attributes()->PrimaryNormals(), false)
498     Если (bInitializeConvexAndLevelSetUVs)
500       Объявляет — FDynamicMeshUVEditor UVEditor(&ConvexMesh, 0, true);
502       Вызывает UVEditor.SetPerTriangleUVs()
505   Вызывает DynamicMeshCallback(ShapeIndex, Convex, ConvexMesh)
507   Операция — ShapeIndex++
510 Объявляет — TArray<FVector3f> LevelSetVerts;
511 Объявляет — TArray<FIntVector> LevelSetTris;
512 Перебор — for (const FKLevelSetElem& LevelSet : AggGeom.LevelSetElems)
514   Если (!IncludeElement(LevelSet))
516     Переходит к следующей итерации — continue;
518   Объявляет — FTransform ElemTransform = LevelSet.GetTransform();
519   Вызывает ElemTransform.ScaleTranslation(ExternalScale)
520   Вызывает ElemTransform.MultiplyScale3D(ExternalScale)
521   Объявляет — bool bInvert = ElemTransform.GetDeterminant() < 0;
523   Объявляет — FDynamicMesh3 LevelSetMesh(EMeshComponents::None);
525   Если (!TriangulationSettings.bApproximateLevelSetWithCubes)
527     Объявляет — FMarchingCubes MarchingCubes;
528     Записывает в MarchingCubes.CubeSize значение LevelSet.GetLevelSet()->GetGrid().Dx().GetMin() * .5
529     Записывает в MarchingCubes.IsoValue значение 0.0f
530     Объявляет — Chaos::FAABB3 Box = LevelSet.GetLevelSet()->BoundingBox();
531     Записывает в MarchingCubes.Bounds значение FAxisAlignedBox3d(Box.Min(), Box.Max())
532     Вызывает MarchingCubes.Bounds.Expand(UE_DOUBLE_KINDA_SMALL_NUMBER)
533     Записывает в MarchingCubes.RootMode значение ERootfindingModes::SingleLerp
535     Записывает в MarchingCubes.Implicit значение [&LevelSet](const FVector3d& Pt) { return -LevelSet.GetLevelSet()->SignedDistance(Pt); }
536     Вызывает MarchingCubes.Generate()
538     Если (!MeshAttributeSettings.bEnableAttributes)
540       Вызывает MarchingCubes.ResetAttributes(true)
542     Вызывает TransformVerts(ElemTransform, MarchingCubes.Vertices, MarchingCubes.Normals)
544     Вызывает LevelSetMesh.Copy(&MarchingCubes)
546   Иначе
548     Вызывает LevelSetVerts.Reset()
549     Вызывает LevelSetTris.Reset()
550     Вызывает LevelSet.GetZeroIsosurfaceGridCellFaces(LevelSetVerts, LevelSetTris)
552     Цикл — for (int32 Idx = 0; Idx < LevelSetVerts.Num(); ++Idx)
554       Вызывает LevelSetMesh.AppendVertex(ElemTransform.TransformPosition(FVector3d(LevelSetVerts[Idx])))
556     Цикл — for (int32 Idx = 0; Idx < LevelSetTris.Num(); ++Idx)
558       Объявляет — FIntVector Tri = LevelSetTris[Idx];
559       Вызывает LevelSetMesh.AppendTriangle(Tri.X, Tri.Y, Tri.Z)
563   Если (bInvert)
565     Вызывает LevelSetMesh.ReverseOrientation(false /*bFlipNormals*/)
568   Если (MeshAttributeSettings.bEnableAttributes)
570     Вызывает LevelSetMesh.EnableTriangleGroups(0)
571     Вызывает LevelSetMesh.EnableAttributes()
572     Если (bSetToPerTriangleNormals)
574       Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&LevelSetMesh)
576     Иначе
578       Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(LevelSetMesh.Attributes()->PrimaryNormals(), false)
580     Если (bInitializeConvexAndLevelSetUVs)
582       Объявляет — FDynamicMeshUVEditor UVEditor(&LevelSetMesh, 0, true);
583       Вызывает UVEditor.SetPerTriangleUVs()
586   Вызывает DynamicMeshCallback(ShapeIndex, LevelSet, LevelSetMesh)
588   Операция — ShapeIndex++
```

<a id="sym-672133"></a>

## UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 348 · function

```
UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0102(FTransform Transform, TArrayView<FVector3d> Vertices, TArrayView<FVector3f> Normals = TArrayView<FVector3f>())
```

Лямбда AST · строки 348–357

```
347 Захват лямбды — []
349 Перебор — for (FVector3d& V : Vertices)
351   Записывает в V значение Transform.TransformPosition(V)
353 Перебор — for (FVector3f& N : Normals)
355   Записывает в N значение (FVector3f)VectorUtil::TransformNormal<double>(Transform, (FVector3d)N)
```

<a id="sym-672134"></a>

## UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 359 · function

```
UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0202(FVector3d Offset, TArrayView<FVector3d> Vertices)
```

Лямбда AST · строки 359–364

```
358 Захват лямбды — []
360 Перебор — for (FVector3d& V : Vertices)
362   Обновляет V операцией += с Offset
```

<a id="sym-672135"></a>

## UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 366 · function

```
UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0302(TArrayView<FIndex3i> Tris)
```

Лямбда AST · строки 366–371

```
365 Захват лямбды — []
367 Перебор — for (FIndex3i& Tri : Tris)
369   Вызывает Swap(Tri.B, Tri.C)
```

<a id="sym-672136"></a>

## UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 376 · function

```
UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0402(int32 Index, const FKShapeElem& ShapeElem, FMeshShapeGenerator& Gen)
```

Лямбда AST · строки 376–387

```
374 Захват лямбды — [&MeshAttributeSettings, &DynamicMeshCallback, bSetToPerTriangleNormals]
377 Если (!MeshAttributeSettings.bEnableAttributes)
379   Вызывает Gen.ResetAttributes(true)
381 Объявляет — FDynamicMesh3 ShapeMesh(&Gen);
382 Если (bSetToPerTriangleNormals)
384   Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&ShapeMesh)
386 Вызывает DynamicMeshCallback(Index, ShapeElem, ShapeMesh)
```

<a id="sym-672137"></a>

## UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 535 · function

```
UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper::__anon05153c0c0502(const FVector3d& Pt)
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [&LevelSet]
535 Возвращает -LevelSet.GetLevelSet()->SignedDistance(Pt)
```

<a id="sym-672138"></a>

## UE::Geometry::ConvertSimpleCollisionToDynamicMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 593 · function

```
void UE::Geometry::ConvertSimpleCollisionToDynamicMeshes(const FKAggregateGeom & AggGeom,FVector ExternalScale,TFunctionRef<void (int32,const FKShapeElem &,FDynamicMesh3 &)> PerElementMeshCallback,const FSimpleCollisionTriangulationSettings & TriangulationSettings,const FSimpleCollisionToMeshAttributeSettings & MeshAttributeSettings)
```

Границы Ctags · строки 593–605

```
599 Вызывает UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper( AggGeom, ExternalScale, TriangulationSettings, MeshAttributeSettings, PerElementMeshCallback, [](const FKShapeElem&)->bool { return true; })
```

<a id="sym-672139"></a>

## UE::Geometry::ConvertSimpleCollisionToDynamicMeshes::__anon05153c0c0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 604 · function

```
bool UE::Geometry::ConvertSimpleCollisionToDynamicMeshes::__anon05153c0c0602(const FKShapeElem&)
```

Лямбда AST · строки 604–604

```
604 Захват лямбды — []
604 Возвращает true
```

<a id="sym-672140"></a>

## UE::Geometry::ConvertSimpleCollisionToDynamicMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 607 · function

```
void UE::Geometry::ConvertSimpleCollisionToDynamicMeshes(const FKAggregateGeom & AggGeom,FVector ExternalScale,TFunctionRef<void (int32,const FKShapeElem &,FDynamicMesh3 &)> PerElementMeshCallback,TFunctionRef<bool (const FKShapeElem &)> IncludeElement,const FSimpleCollisionTriangulationSettings & TriangulationSettings,const FSimpleCollisionToMeshAttributeSettings & MeshAttributeSettings)
```

Передаёт управление UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper с аргументами  AggGeom, ExternalScale, TriangulationSettings, MeshAttributeSettings, PerElementMeshCallback, IncludeElement. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 607–620

```
614 Вызывает UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper( AggGeom, ExternalScale, TriangulationSettings, MeshAttributeSettings, PerElementMeshCallback, IncludeElement)
```

<a id="sym-672141"></a>

## UE::Geometry::ConvertSimpleCollisionToMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 623 · function

```
void UE::Geometry::ConvertSimpleCollisionToMeshes(const FKAggregateGeom & AggGeom,FDynamicMesh3 & MeshOut,const FTransformSequence3d & TransformSequence,int32 SphereResolution,bool bSetToPerTriangleNormals,bool bInitializeConvexAndLevelSetUVs,TFunction<void (int,const FDynamicMesh3 &)> PerElementMeshCallback,bool bApproximateLevelSetWithCubes,FVector ExternalScale)
```

Границы Ctags · строки 623–669

```
634 Объявляет — FDynamicMeshEditor Editor(&MeshOut);
636 Объявляет — bool bTransformInverts = TransformSequence.WillInvert();
638 Объявляет — FSimpleCollisionTriangulationSettings TriangulationSettings;
639 Вызывает TriangulationSettings.InitFromSphereResolution(SphereResolution)
640 Записывает в TriangulationSettings.bApproximateLevelSetWithCubes значение bApproximateLevelSetWithCubes
642 Объявляет — FSimpleCollisionToMeshAttributeSettings MeshAttributeSettings;
643 Записывает в MeshAttributeSettings.bEnableAttributes значение true
644 Записывает в MeshAttributeSettings.bSetToPerTriangleNormals значение bSetToPerTriangleNormals
645 Записывает в MeshAttributeSettings.bInitializeConvexAndLevelSetUVs значение bInitializeConvexAndLevelSetUVs
647 Объявляет — FMeshIndexMappings Mappings;
648 Вызывает UE::Private::ConvertCollisionInternal::ConvertSimpleCollisionToMeshesHelper( AggGeom, ExternalScale, TriangulationSettings, MeshAttributeSettings, [&](int32 Index, const FKShapeElem& Elem, const UE::Geometry::FDynamicMesh3& Mesh) { if (PerElementMeshCallback) { PerElementMeshCallback((int)Elem.GetShapeType(), Mesh); } Mappings.Reset(); Editor.AppendMesh(&Mesh, Mappings, [&TransformSequence](int32 vid, const FVector3d& P) { return TransformSequence.TransformPosition(P); }, [&TransformSequence](int32 vid, const FVector3d& N) { return TransformSequence.TransformNormal(N); }); }, [](const FKShapeElem& Elem) { return true; } )
665 Если (bTransformInverts)
667   Вызывает MeshOut.ReverseOrientation(false)
```

<a id="sym-672142"></a>

## UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 653 · function

```
UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0702(int32 Index, const FKShapeElem& Elem, const UE::Geometry::FDynamicMesh3& Mesh)
```

Лямбда AST · строки 653–662

```
652 Захват лямбды — [&]
654 Если (PerElementMeshCallback)
656   Вызывает PerElementMeshCallback((int)Elem.GetShapeType(), Mesh)
658 Вызывает Mappings.Reset()
659 Вызывает Editor.AppendMesh(&Mesh, Mappings, [&TransformSequence](int32 vid, const FVector3d& P) { return TransformSequence.TransformPosition(P); }, [&TransformSequence](int32 vid, const FVector3d& N) { return TransformSequence.TransformNormal(N); })
```

<a id="sym-672143"></a>

## UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0702::__anon05153c0c0802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 660 · function

```
UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0702::__anon05153c0c0802(int32 vid, const FVector3d& P)
```

Лямбда AST · строки 660–660

```
660 Захват лямбды — [&TransformSequence]
660 Возвращает TransformSequence.TransformPosition(P)
```

<a id="sym-672144"></a>

## UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0702::__anon05153c0c0902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 661 · function

```
UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0702::__anon05153c0c0902(int32 vid, const FVector3d& N)
```

Лямбда AST · строки 661–661

```
661 Захват лямбды — [&TransformSequence]
661 Возвращает TransformSequence.TransformNormal(N)
```

<a id="sym-672145"></a>

## UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 663 · function

```
UE::Geometry::ConvertSimpleCollisionToMeshes::__anon05153c0c0a02(const FKShapeElem& Elem)
```

Лямбда AST · строки 663–663

```
663 Захват лямбды — []
663 Возвращает true
```

<a id="sym-672146"></a>

## UE::Geometry::ConvertComplexCollisionToMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/ComponentCollisionUtil.cpp, строка 673 · function

```
bool UE::Geometry::ConvertComplexCollisionToMeshes(IInterface_CollisionDataProvider * CollisionProvider,UE::Geometry::FDynamicMesh3 & MeshOut,const FTransformSequence3d & TransformSeqeuence,bool & bFoundMeshErrorsOut,bool bWeldEdges,bool bSetToPerTriangleNormals)
```

Границы Ctags · строки 673–738

```
681 Записывает в bFoundMeshErrorsOut значение false
682 Если (CollisionProvider && CollisionProvider->ContainsPhysicsTriMeshData(true))
684   Объявляет — FTriMeshCollisionData CollisionData;
685   Если (CollisionProvider->GetPhysicsTriMeshData(&CollisionData, true))
687     Объявляет — bool bWillInvert = TransformSeqeuence.WillInvert();
688     Объявляет — TArray<int32> VertexIDMap;
689     Цикл — for (int32 k = 0; k < CollisionData.Vertices.Num(); ++k)
691       Объявляет — int32 VertexID = MeshOut.AppendVertex(TransformSeqeuence.TransformPosition((FVector)CollisionData.Vertices[k]));
692       Вызывает VertexIDMap.Add(VertexID)
694     Перебор — for (const FTriIndices& TriIndices : CollisionData.Indices)
696       Объявляет — FIndex3i Triangle(TriIndices.v0, TriIndices.v1, TriIndices.v2);
697       Объявляет — int32 TriangleID = MeshOut.AppendTriangle(Triangle);
698       Если (TriangleID < 0)
700         Записывает в bFoundMeshErrorsOut значение true
702         Объявляет — int32 A = MeshOut.AppendVertex(TransformSeqeuence.TransformPosition(MeshOut.GetVertex(TriIndices.v0)));
703         Объявляет — int32 B = MeshOut.AppendVertex(TransformSeqeuence.TransformPosition(MeshOut.GetVertex(TriIndices.v1)));
704         Объявляет — int32 C = MeshOut.AppendVertex(TransformSeqeuence.TransformPosition(MeshOut.GetVertex(TriIndices.v2)));
705         Вызывает MeshOut.AppendTriangle(FIndex3i(A,B,C))
709     Если (bWeldEdges)
711       Объявляет — FMergeCoincidentMeshEdges Weld(&MeshOut);
712       Записывает в Weld.OnlyUniquePairs значение true
713       Вызывает Weld.Apply()
714       Записывает в Weld.OnlyUniquePairs значение false
715       Вызывает Weld.Apply()
718     Если (!CollisionData.bFlipNormals != bWillInvert)
720       Вызывает MeshOut.ReverseOrientation(false)
725 Если (MeshOut.HasAttributes() && MeshOut.Attributes()->PrimaryNormals() != nullptr)
727   Если (bSetToPerTriangleNormals)
729     Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&MeshOut)
731   Иначе
733     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(MeshOut.Attributes()->PrimaryNormals(), false)
737 Возвращает (MeshOut.TriangleCount() > 0)
```

<a id="sym-672147"></a>

## FPhysicsDataCollection::InitializeFromComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/PhysicsDataCollection.cpp, строка 14 · function

```
void FPhysicsDataCollection::InitializeFromComponent(const UActorComponent * Component,bool bInitializeAggGeom)
```

AST · строки 14–43

```
16 Записывает в SourceComponent значение Component
17 Записывает в BodySetup значение nullptr
19 Если ( const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component) )
21   Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
23     Записывает в SourceStaticMesh значение StaticMesh
24     Записывает в BodySetup значение StaticMesh->GetBodySetup()
27 Иначе
27   Если (const UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
29     Записывает в BodySetup значение BrushComponent->BrushBodySetup
31   Иначе
31     Если (const UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
33       Записывает в BodySetup значение DynamicMeshComponent->GetBodySetup()
36 Записывает в ExternalScale3D значение FVector(1.f, 1.f, 1.f)
38 Если (bInitializeAggGeom && BodySetup != nullptr)
40   Записывает в AggGeom значение BodySetup->AggGeom
41   Вызывает UE::Geometry::GetShapeSet(AggGeom, Geometry)
```

<a id="sym-672148"></a>

## FPhysicsDataCollection::InitializeFromStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/PhysicsDataCollection.cpp, строка 46 · function

```
void FPhysicsDataCollection::InitializeFromStaticMesh(const UStaticMesh * StaticMesh,bool bInitializeAggGeom)
```

AST · строки 46–61

```
48 Если (ensure(StaticMesh))
50   Записывает в SourceStaticMesh значение StaticMesh
51   Записывает в BodySetup значение StaticMesh->GetBodySetup()
53   Записывает в ExternalScale3D значение FVector(1.f, 1.f, 1.f)
55   Если (bInitializeAggGeom)
57     Записывает в AggGeom значение BodySetup->AggGeom
58     Вызывает UE::Geometry::GetShapeSet(AggGeom, Geometry)
```

<a id="sym-672149"></a>

## FPhysicsDataCollection::InitializeFromExisting

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/PhysicsDataCollection.cpp, строка 64 · function

```
void FPhysicsDataCollection::InitializeFromExisting(const FPhysicsDataCollection & Other)
```

AST · строки 64–71

```
66 Записывает в SourceComponent значение Other.SourceComponent
67 Записывает в SourceStaticMesh значение Other.SourceStaticMesh
68 Записывает в BodySetup значение Other.BodySetup
70 Записывает в ExternalScale3D значение Other.ExternalScale3D
```

<a id="sym-672150"></a>

## FPhysicsDataCollection::CopyGeometryFromExisting

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/PhysicsDataCollection.cpp, строка 75 · function

```
void FPhysicsDataCollection::CopyGeometryFromExisting(const FPhysicsDataCollection & Other)
```

AST · строки 75–79

```
77 Записывает в Geometry значение Other.Geometry
78 Записывает в AggGeom значение Other.AggGeom
```

<a id="sym-672151"></a>

## FPhysicsDataCollection::ClearAggregate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/PhysicsDataCollection.cpp, строка 82 · function

```
void FPhysicsDataCollection::ClearAggregate()
```

AST · строки 82–85

```
84 Записывает в AggGeom значение FKAggregateGeom()
```

<a id="sym-672152"></a>

## FPhysicsDataCollection::CopyGeometryToAggregate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Physics/PhysicsDataCollection.cpp, строка 87 · function

```
void FPhysicsDataCollection::CopyGeometryToAggregate()
```

AST · строки 87–127

```
89 Вызывает ClearAggregate()
91 Перебор — for (FBoxShape3d& BoxGeom : Geometry.Boxes)
93   Объявляет — FKBoxElem Element;
94   Вызывает UE::Geometry::GetFKElement(BoxGeom.Box, Element)
95   Вызывает AggGeom.BoxElems.Add(Element)
98 Перебор — for (FSphereShape3d& SphereGeom : Geometry.Spheres)
100   Объявляет — FKSphereElem Element;
101   Вызывает UE::Geometry::GetFKElement(SphereGeom.Sphere, Element)
102   Вызывает AggGeom.SphereElems.Add(Element)
105 Перебор — for (UE::Geometry::FCapsuleShape3d& CapsuleGeom : Geometry.Capsules)
107   Объявляет — FKSphylElem Element;
108   Вызывает UE::Geometry::GetFKElement(CapsuleGeom.Capsule, Element)
109   Вызывает AggGeom.SphylElems.Add(Element)
112 Перебор — for (FConvexShape3d& ConvexGeom : Geometry.Convexes)
114   Объявляет — FKConvexElem Element;
115   Вызывает UE::Geometry::GetFKElement(ConvexGeom.Mesh, Element)
117   Вызывает AggGeom.ConvexElems.Add(Element)
120 Перебор — for (UE::Geometry::FLevelSetShape3d& LevelSetGeom : Geometry.LevelSets)
122   Объявляет — FKLevelSetElem Element;
123   Вызывает UE::Geometry::GetFKElement(LevelSetGeom.GridTransform, LevelSetGeom.Grid, LevelSetGeom.CellSize, Element)
124   Вызывает AggGeom.LevelSetElems.Emplace(MoveTemp(Element))
```

<a id="sym-672153"></a>

## APreviewMeshActor::APreviewMeshActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 16 · function

```
APreviewMeshActor::APreviewMeshActor()
```

AST · строки 16–22

```
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-672154"></a>

## UPreviewMesh::UPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 25 · function

```
UPreviewMesh::UPreviewMesh()
```

Выполняет присваивание bBuildSpatialDataStructure из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в bBuildSpatialDataStructure значение false
```

<a id="sym-672155"></a>

## UPreviewMesh::~UPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 30 · function

```
UPreviewMesh::~UPreviewMesh()
```

AST · строки 30–34

```
32 Вызывает checkf(DynamicMeshComponent == nullptr, TEXT("You must explicitly Disconnect() PreviewMesh before it is GCd"))
33 Вызывает checkf(TemporaryParentActor == nullptr, TEXT("You must explicitly Disconnect() PreviewMesh before it is GCd"))
```

<a id="sym-672156"></a>

## UPreviewMesh::CreateInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 37 · function

```
void UPreviewMesh::CreateInWorld(UWorld * World,const FTransform & WithTransform)
```

AST · строки 37–62

```
39 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
40 Объявляет — FActorSpawnParameters SpawnInfo;
41 Записывает в TemporaryParentActor значение World->SpawnActor<APreviewMeshActor>(FVector::ZeroVector, Rotation, SpawnInfo)
43 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(TemporaryParentActor)
50 Вызывает DynamicMeshComponent->SetSceneProxyVerifyUsedMaterials(false)
52 Вызывает TemporaryParentActor->SetRootComponent(DynamicMeshComponent)
54 Вызывает DynamicMeshComponent->RegisterComponent()
56 Вызывает TemporaryParentActor->SetActorTransform(WithTransform)
61 Вызывает DynamicMeshComponent->SetViewModeOverridesEnabled(false)
```

<a id="sym-672157"></a>

## UPreviewMesh::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 65 · function

```
void UPreviewMesh::Disconnect()
```

AST · строки 65–79

```
67 Если (DynamicMeshComponent != nullptr)
69   Вызывает DynamicMeshComponent->UnregisterComponent()
70   Вызывает DynamicMeshComponent->DestroyComponent()
71   Записывает в DynamicMeshComponent значение nullptr
74 Если (TemporaryParentActor != nullptr)
76   Вызывает TemporaryParentActor->Destroy()
77   Записывает в TemporaryParentActor значение nullptr
```

<a id="sym-672158"></a>

## UPreviewMesh::SetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 82 · function

```
void UPreviewMesh::SetMaterial(UMaterialInterface * Material)
```

Передаёт управление SetMaterial с аргументами 0, Material. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает SetMaterial(0, Material)
```

<a id="sym-672159"></a>

## UPreviewMesh::SetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 87 · function

```
void UPreviewMesh::SetMaterial(int MaterialIndex,UMaterialInterface * Material)
```

AST · строки 87–100

```
89 Вызывает check(DynamicMeshComponent)
90 Вызывает DynamicMeshComponent->SetMaterial(MaterialIndex, Material)
93 Вызывает DynamicMeshComponent->NotifyMeshUpdated()
96 Если (bDecompositionEnabled)
98   Вызывает UpdateRenderMeshDecomposition()
```

<a id="sym-672160"></a>

## UPreviewMesh::SetMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 102 · function

```
void UPreviewMesh::SetMaterials(const TArray<UMaterialInterface * > & Materials)
```

AST · строки 102–118

```
104 Вызывает check(DynamicMeshComponent)
105 Цикл — for (int k = 0; k < Materials.Num(); ++k)
107   Вызывает DynamicMeshComponent->SetMaterial(k, Materials[k])
111 Вызывает DynamicMeshComponent->NotifyMeshUpdated()
114 Если (bDecompositionEnabled)
116   Вызывает UpdateRenderMeshDecomposition()
```

<a id="sym-672161"></a>

## UPreviewMesh::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 120 · function

```
int32 UPreviewMesh::GetNumMaterials() const
```

AST · строки 120–124

```
122 Вызывает check(DynamicMeshComponent)
123 Возвращает DynamicMeshComponent->GetNumMaterials()
```

<a id="sym-672162"></a>

## UPreviewMesh::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 126 · function

```
UMaterialInterface * UPreviewMesh::GetMaterial(int MaterialIndex) const
```

AST · строки 126–130

```
128 Вызывает check(DynamicMeshComponent)
129 Возвращает DynamicMeshComponent->GetMaterial(MaterialIndex)
```

<a id="sym-672163"></a>

## UPreviewMesh::GetMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 132 · function

```
void UPreviewMesh::GetMaterials(TArray<UMaterialInterface * > & OutMaterials) const
```

AST · строки 132–139

```
134 Вызывает check(DynamicMeshComponent)
135 Цикл — for (int32 i = 0; i < DynamicMeshComponent->GetNumMaterials(); ++i)
137   Вызывает OutMaterials.Add(DynamicMeshComponent->GetMaterial(i))
```

<a id="sym-672164"></a>

## UPreviewMesh::SetOverrideRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 141 · function

```
void UPreviewMesh::SetOverrideRenderMaterial(UMaterialInterface * Material)
```

AST · строки 141–145

```
143 Вызывает check(DynamicMeshComponent)
144 Возвращает DynamicMeshComponent->SetOverrideRenderMaterial(Material)
```

<a id="sym-672165"></a>

## UPreviewMesh::ClearOverrideRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 147 · function

```
void UPreviewMesh::ClearOverrideRenderMaterial()
```

AST · строки 147–151

```
149 Вызывает check(DynamicMeshComponent)
150 Возвращает DynamicMeshComponent->ClearOverrideRenderMaterial()
```

<a id="sym-672166"></a>

## UPreviewMesh::GetActiveMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 154 · function

```
UMaterialInterface * UPreviewMesh::GetActiveMaterial(int MaterialIndex) const
```

AST · строки 154–158

```
156 Возвращает DynamicMeshComponent->HasOverrideRenderMaterial(MaterialIndex) ? DynamicMeshComponent->GetOverrideRenderMaterial(MaterialIndex) : GetMaterial(MaterialIndex)
```

<a id="sym-672167"></a>

## UPreviewMesh::SetSecondaryRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 162 · function

```
void UPreviewMesh::SetSecondaryRenderMaterial(UMaterialInterface * Material)
```

AST · строки 162–166

```
164 Вызывает check(DynamicMeshComponent)
165 Возвращает DynamicMeshComponent->SetSecondaryRenderMaterial(Material)
```

<a id="sym-672168"></a>

## UPreviewMesh::ClearSecondaryRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 168 · function

```
void UPreviewMesh::ClearSecondaryRenderMaterial()
```

AST · строки 168–172

```
170 Вызывает check(DynamicMeshComponent)
171 Возвращает DynamicMeshComponent->ClearSecondaryRenderMaterial()
```

<a id="sym-672169"></a>

## UPreviewMesh::SetOverrideWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 174 · function

```
void UPreviewMesh::SetOverrideWireframeRenderMaterial(UMaterialInterface * Material)
```

AST · строки 174–178

```
176 Вызывает check(DynamicMeshComponent)
177 Возвращает DynamicMeshComponent->SetOverrideWireframeRenderMaterial(Material)
```

<a id="sym-672170"></a>

## UPreviewMesh::ClearOverrideWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 180 · function

```
void UPreviewMesh::ClearOverrideWireframeRenderMaterial()
```

AST · строки 180–184

```
182 Вызывает check(DynamicMeshComponent)
183 Возвращает DynamicMeshComponent->ClearOverrideWireframeRenderMaterial()
```

<a id="sym-672171"></a>

## UPreviewMesh::SetOverrideSecondaryWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 186 · function

```
void UPreviewMesh::SetOverrideSecondaryWireframeRenderMaterial(UMaterialInterface * Material)
```

AST · строки 186–190

```
188 Вызывает check(DynamicMeshComponent)
189 Возвращает DynamicMeshComponent->SetOverrideSecondaryWireframeRenderMaterial(Material)
```

<a id="sym-672172"></a>

## UPreviewMesh::ClearOverrideSecondaryWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 192 · function

```
void UPreviewMesh::ClearOverrideSecondaryWireframeRenderMaterial()
```

AST · строки 192–196

```
194 Вызывает check(DynamicMeshComponent)
195 Возвращает DynamicMeshComponent->ClearOverrideSecondaryWireframeRenderMaterial()
```

<a id="sym-672173"></a>

## UPreviewMesh::EnableSecondaryTriangleBuffers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 198 · function

```
void UPreviewMesh::EnableSecondaryTriangleBuffers(TUniqueFunction<bool (const FDynamicMesh3 *,int32)> TriangleFilterFunc)
```

AST · строки 198–202

```
200 Вызывает check(DynamicMeshComponent)
201 Вызывает DynamicMeshComponent->EnableSecondaryTriangleBuffers(MoveTemp(TriangleFilterFunc))
```

<a id="sym-672174"></a>

## UPreviewMesh::DisableSecondaryTriangleBuffers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 204 · function

```
void UPreviewMesh::DisableSecondaryTriangleBuffers()
```

AST · строки 204–208

```
206 Вызывает check(DynamicMeshComponent)
207 Вызывает DynamicMeshComponent->DisableSecondaryTriangleBuffers()
```

<a id="sym-672175"></a>

## UPreviewMesh::SetSecondaryBuffersVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 210 · function

```
void UPreviewMesh::SetSecondaryBuffersVisibility(bool bSecondaryVisibility)
```

AST · строки 210–214

```
212 Вызывает check(DynamicMeshComponent)
213 Вызывает DynamicMeshComponent->SetSecondaryBuffersVisibility(bSecondaryVisibility)
```

<a id="sym-672176"></a>

## UPreviewMesh::FastNotifySecondaryTrianglesChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 216 · function

```
void UPreviewMesh::FastNotifySecondaryTrianglesChanged()
```

AST · строки 216–220

```
218 Вызывает check(DynamicMeshComponent)
219 Вызывает DynamicMeshComponent->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-672177"></a>

## UPreviewMesh::SetTangentsMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 222 · function

```
void UPreviewMesh::SetTangentsMode(EDynamicMeshComponentTangentsMode TangentsType)
```

AST · строки 222–226

```
224 Вызывает check(DynamicMeshComponent)
225 Вызывает DynamicMeshComponent->SetTangentsType(TangentsType)
```

<a id="sym-672178"></a>

## UPreviewMesh::CalculateTangents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 228 · function

```
bool UPreviewMesh::CalculateTangents()
```

AST · строки 228–290

```
230 Вызывает check(DynamicMeshComponent)
232 Объявляет — UDynamicMesh *const DynamicMesh = DynamicMeshComponent->GetDynamicMesh();
233 Объявляет — FDynamicMesh3 *const Mesh = DynamicMesh ? DynamicMesh->GetMeshPtr() : nullptr;
235 Если (Mesh)
238   Объявляет — FMeshTangentsf TempTangents;
240   Объявляет — const FMeshTangentsf* Tangents = [this, Mesh, &TempTangents]() -> const FMeshTangentsf* { if (DynamicMeshComponent->GetTangentsType() == EDynamicMeshComponentTangentsMode::AutoCalculated) { if (const FMeshTangentsf* AutoCalculatedTangents = DynamicMeshComponent->GetAutoCalculatedTangents()) { return AutoCalculatedTangents; } } const FDynamicMeshNormalOverlay* NormalOverlay = nullptr; const FDynamicMeshUVOverlay* UVOverlay = nullptr; if (const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes()) { if (Attributes->NumNormalLayers() > 0) { NormalOverlay = Attributes->GetNormalLayer(0); } if (Attributes->NumUVLayers() > 0) { UVOverlay = Attributes->GetUVLayer(0); } } if (NormalOverlay && UVOverlay) { TempTangents.ComputeTriVertexTangents(NormalOverlay, UVOverlay, {}); return &TempTangents; } return nullptr; }();
276   Если (Tangents)
278     Вызывает Mesh->Attributes()->EnableTangents()
279     Если (Tangents->CopyToOverlays(*Mesh))
281       Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(true, false, false)
282       Вызывает NotifyWorldPathTracedOutputInvalidated()
284       Возвращает true
289 Возвращает false
```

<a id="sym-672179"></a>

## UPreviewMesh::CalculateTangents::__anoneae0a24c0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 241 · function

```
const FMeshTangentsf * UPreviewMesh::CalculateTangents::__anoneae0a24c0102()
```

Лямбда AST · строки 241–274

```
240 Захват лямбды — [this, Mesh, &TempTangents]
242 Если (DynamicMeshComponent->GetTangentsType() == EDynamicMeshComponentTangentsMode::AutoCalculated)
244   Если (const FMeshTangentsf* AutoCalculatedTangents = DynamicMeshComponent->GetAutoCalculatedTangents())
246     Возвращает AutoCalculatedTangents
250 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
251 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = nullptr;
253 Если (const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
255   Если (Attributes->NumNormalLayers() > 0)
257     Записывает в NormalOverlay значение Attributes->GetNormalLayer(0)
260   Если (Attributes->NumUVLayers() > 0)
262     Записывает в UVOverlay значение Attributes->GetUVLayer(0)
266 Если (NormalOverlay && UVOverlay)
268   Вызывает TempTangents.ComputeTriVertexTangents(NormalOverlay, UVOverlay, {})
270   Возвращает &TempTangents
273 Возвращает nullptr
```

<a id="sym-672180"></a>

## UPreviewMesh::EnableWireframe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 292 · function

```
void UPreviewMesh::EnableWireframe(bool bEnable)
```

AST · строки 292–296

```
294 Вызывает check(DynamicMeshComponent)
295 Записывает в DynamicMeshComponent->bExplicitShowWireframe значение bEnable
```

<a id="sym-672181"></a>

## UPreviewMesh::SetShadowsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 298 · function

```
void UPreviewMesh::SetShadowsEnabled(bool bEnable)
```

AST · строки 298–302

```
300 Вызывает check(DynamicMeshComponent)
301 Вызывает DynamicMeshComponent->SetShadowsEnabled(bEnable)
```

<a id="sym-672182"></a>

## UPreviewMesh::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 305 · function

```
FTransform UPreviewMesh::GetTransform() const
```

AST · строки 305–312

```
307 Если (TemporaryParentActor != nullptr)
309   Возвращает TemporaryParentActor->GetTransform()
311 Возвращает FTransform()
```

<a id="sym-672183"></a>

## UPreviewMesh::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 314 · function

```
void UPreviewMesh::SetTransform(const FTransform & UseTransform)
```

AST · строки 314–324

```
316 Если (TemporaryParentActor != nullptr)
318   Если (!TemporaryParentActor->GetActorTransform().Equals(UseTransform))
320     Вызывает TemporaryParentActor->SetActorTransform(UseTransform)
321     Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672184"></a>

## UPreviewMesh::SetVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 326 · function

```
void UPreviewMesh::SetVisible(bool bVisible)
```

AST · строки 326–333

```
328 Если (DynamicMeshComponent != nullptr && IsVisible() != bVisible )
330   Вызывает DynamicMeshComponent->SetVisibility(bVisible, true)
331   Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672185"></a>

## UPreviewMesh::IsVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 336 · function

```
bool UPreviewMesh::IsVisible() const
```

AST · строки 336–343

```
338 Если (DynamicMeshComponent != nullptr)
340   Возвращает DynamicMeshComponent->IsVisible()
342 Возвращает false
```

<a id="sym-672186"></a>

## UPreviewMesh::ClearPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 347 · function

```
void UPreviewMesh::ClearPreview()
```

AST · строки 347–356

```
349 Объявляет — FDynamicMesh3 Empty;
350 Вызывает UpdatePreview(&Empty)
352 Если (bBuildSpatialDataStructure)
354   Вызывает MeshAABBTree.SetMesh(&Empty, true)
```

<a id="sym-672187"></a>

## UPreviewMesh::UpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 359 · function

```
void UPreviewMesh::UpdatePreview(const FDynamicMesh3 * Mesh,ERenderUpdateMode UpdateMode,EMeshRenderAttributeFlags ModifiedAttribs)
```

AST · строки 359–365

```
362 Вызывает DynamicMeshComponent->GetMesh()->Copy(*Mesh)
364 Вызывает NotifyDeferredEditCompleted(UpdateMode, ModifiedAttribs, bBuildSpatialDataStructure)
```

<a id="sym-672188"></a>

## UPreviewMesh::UpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 367 · function

```
void UPreviewMesh::UpdatePreview(FDynamicMesh3 && Mesh,ERenderUpdateMode UpdateMode,EMeshRenderAttributeFlags ModifiedAttribs)
```

AST · строки 367–373

```
370 Записывает в *(DynamicMeshComponent->GetMesh()) значение MoveTemp(Mesh)
372 Вызывает NotifyDeferredEditCompleted(UpdateMode, ModifiedAttribs, bBuildSpatialDataStructure)
```

<a id="sym-672189"></a>

## UPreviewMesh::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 376 · function

```
const FDynamicMesh3 * UPreviewMesh::GetMesh() const
```

AST · строки 376–383

```
378 Если (DynamicMeshComponent != nullptr)
380   Возвращает DynamicMeshComponent->GetMesh()
382 Возвращает nullptr
```

<a id="sym-672190"></a>

## UPreviewMesh::ProcessMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 386 · function

```
void UPreviewMesh::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

AST · строки 386–392

```
388 Если (ensure(DynamicMeshComponent))
390   Вызывает DynamicMeshComponent->ProcessMesh(ProcessFunc)
```

<a id="sym-672191"></a>

## UPreviewMesh::GetSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 396 · function

```
FDynamicMeshAABBTree3 * UPreviewMesh::GetSpatial()
```

AST · строки 396–406

```
398 Если (DynamicMeshComponent != nullptr && bBuildSpatialDataStructure)
400   Если (MeshAABBTree.IsValid(false))
402     Возвращает &MeshAABBTree
405 Возвращает nullptr
```

<a id="sym-672192"></a>

## UPreviewMesh::ExtractPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 411 · function

```
TUniquePtr<FDynamicMesh3> UPreviewMesh::ExtractPreviewMesh() const
```

AST · строки 411–418

```
413 Если (DynamicMeshComponent != nullptr)
415   Возвращает DynamicMeshComponent->GetDynamicMesh()->ExtractMesh()
417 Возвращает nullptr
```

<a id="sym-672193"></a>

## UPreviewMesh::TestRayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 422 · function

```
bool UPreviewMesh::TestRayIntersection(const FRay3d & WorldRay,TFunction<bool (int32 Tid)> TriangleFilterF)
```

AST · строки 422–439

```
424 Если (IsVisible() && TemporaryParentActor != nullptr && bBuildSpatialDataStructure)
426   Объявляет — FFrame3d TransformFrame(TemporaryParentActor->GetActorTransform());
427   Объявляет — FRay3d LocalRay = TransformFrame.ToFrame(WorldRay);
429   Объявляет — UE::Geometry::IMeshSpatial::FQueryOptions QueryOptions;
430   Записывает в QueryOptions.TriangleFilterF значение TriangleFilterF
432   Объявляет — int HitTriID = MeshAABBTree.FindNearestHitTriangle(LocalRay, QueryOptions);
433   Если (HitTriID != FDynamicMesh3::InvalidID)
435     Возвращает true
438 Возвращает false
```

<a id="sym-672194"></a>

## UPreviewMesh::FindRayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 443 · function

```
bool UPreviewMesh::FindRayIntersection(const FRay3d & WorldRay,FHitResult & HitOut,TFunction<bool (int32)> TriangleFilterF)
```

AST · строки 443–473

```
445 Если (IsVisible() && TemporaryParentActor != nullptr && bBuildSpatialDataStructure)
447   Объявляет — FTransformSRT3d Transform(TemporaryParentActor->GetActorTransform());
448   Объявляет — FRay3d LocalRay(Transform.InverseTransformPosition(WorldRay.Origin), Transform.InverseTransformVector(WorldRay.Direction));
450   Вызывает UE::Geometry::Normalize(LocalRay.Direction)
452   Объявляет — UE::Geometry::IMeshSpatial::FQueryOptions QueryOptions;
453   Записывает в QueryOptions.TriangleFilterF значение TriangleFilterF
455   Объявляет — int HitTriID = MeshAABBTree.FindNearestHitTriangle(LocalRay, QueryOptions);
456   Если (HitTriID != FDynamicMesh3::InvalidID)
458     Объявляет — const FDynamicMesh3* UseMesh = GetPreviewDynamicMesh();
459     Объявляет — FTriangle3d Triangle;
460     Вызывает UseMesh->GetTriVertices(HitTriID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
461     Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
462     Вызывает Query.Find()
464     Записывает в HitOut.FaceIndex значение HitTriID
465     Записывает в HitOut.Distance значение Query.RayParameter
466     Записывает в HitOut.Normal значение (FVector)Transform.TransformNormal(Triangle.Normal())
467     Записывает в HitOut.ImpactNormal значение HitOut.Normal
468     Записывает в HitOut.ImpactPoint значение (FVector)Transform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
469     Возвращает true
472 Возвращает false
```

<a id="sym-672195"></a>

## UPreviewMesh::FindNearestPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 476 · function

```
FVector3d UPreviewMesh::FindNearestPoint(const FVector3d & WorldPoint,bool bLinearSearch)
```

AST · строки 476–488

```
478 Объявляет — const FDynamicMesh3* UseMesh = GetMesh();
479 Если (bLinearSearch)
481   Возвращает TMeshQueries<FDynamicMesh3>::FindNearestPoint_LinearSearch(*UseMesh, WorldPoint)
483 Если (bBuildSpatialDataStructure)
485   Возвращает MeshAABBTree.FindNearestPoint(WorldPoint)
487 Возвращает WorldPoint
```

<a id="sym-672196"></a>

## UPreviewMesh::ReplaceMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 492 · function

```
void UPreviewMesh::ReplaceMesh(const FDynamicMesh3 & NewMesh)
```

AST · строки 492–495

```
494 Вызывает ReplaceMesh(FDynamicMesh3(NewMesh))
```

<a id="sym-672197"></a>

## UPreviewMesh::ReplaceMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 497 · function

```
void UPreviewMesh::ReplaceMesh(FDynamicMesh3 && NewMesh)
```

AST · строки 497–511

```
499 Вызывает DynamicMeshComponent->SetMesh(MoveTemp(NewMesh))
501 Если (bBuildSpatialDataStructure)
503   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
505 Если (bDecompositionEnabled)
507   Вызывает UpdateRenderMeshDecomposition()
510 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672198"></a>

## UPreviewMesh::EditMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 514 · function

```
void UPreviewMesh::EditMesh(TFunctionRef<void (FDynamicMesh3 &)> EditFunc)
```

AST · строки 514–531

```
516 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
517 Вызывает EditFunc(*Mesh)
519 Вызывает DynamicMeshComponent->NotifyMeshUpdated()
521 Если (bBuildSpatialDataStructure)
523   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
525 Если (bDecompositionEnabled)
527   Вызывает UpdateRenderMeshDecomposition()
530 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672199"></a>

## UPreviewMesh::DeferredEditMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 534 · function

```
void UPreviewMesh::DeferredEditMesh(TFunctionRef<void (FDynamicMesh3 &)> EditFunc,bool bRebuildSpatial)
```

AST · строки 534–543

```
536 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
537 Вызывает EditFunc(*Mesh)
539 Если (bBuildSpatialDataStructure && bRebuildSpatial)
541   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
```

<a id="sym-672200"></a>

## UPreviewMesh::ForceRebuildSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 546 · function

```
void UPreviewMesh::ForceRebuildSpatial()
```

AST · строки 546–552

```
548 Если (bBuildSpatialDataStructure)
550   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
```

<a id="sym-672201"></a>

## UPreviewMesh::NotifyDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 555 · function

```
void UPreviewMesh::NotifyDeferredEditCompleted(ERenderUpdateMode UpdateMode,EMeshRenderAttributeFlags ModifiedAttribs,bool bRebuildSpatial)
```

AST · строки 555–587

```
557 Если (bBuildSpatialDataStructure && bRebuildSpatial)
559   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
562 Если (UpdateMode == ERenderUpdateMode::FullUpdate)
564   Вызывает DynamicMeshComponent->NotifyMeshUpdated()
565   Если (bDecompositionEnabled)
567     Вызывает UpdateRenderMeshDecomposition()
570 Иначе
570   Если (UpdateMode == ERenderUpdateMode::FastUpdate)
572     Объявляет — bool bPositions = (ModifiedAttribs & EMeshRenderAttributeFlags::Positions) != EMeshRenderAttributeFlags::None;
573     Объявляет — bool bNormals = (ModifiedAttribs & EMeshRenderAttributeFlags::VertexNormals) != EMeshRenderAttributeFlags::None;
574     Объявляет — bool bColors = (ModifiedAttribs & EMeshRenderAttributeFlags::VertexColors) != EMeshRenderAttributeFlags::None;
575     Объявляет — bool bUVs = (ModifiedAttribs & EMeshRenderAttributeFlags::VertexUVs) != EMeshRenderAttributeFlags::None;
576     Если (bPositions)
578       Вызывает DynamicMeshComponent->FastNotifyPositionsUpdated(bNormals, bColors, bUVs)
580     Иначе
582       Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(bNormals, bColors, bUVs)
586 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672202"></a>

## UPreviewMesh::TrackedEditMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 590 · function

```
TUniquePtr<FMeshChange> UPreviewMesh::TrackedEditMesh(TFunctionRef<void (FDynamicMesh3 &,FDynamicMeshChangeTracker &)> EditFunc)
```

AST · строки 590–612

```
592 Объявляет — FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
594 Объявляет — FDynamicMeshChangeTracker ChangeTracker(Mesh);
595 Вызывает ChangeTracker.BeginChange()
596 Вызывает EditFunc(*Mesh, ChangeTracker)
597 Объявляет — TUniquePtr<FMeshChange> Change = MakeUnique<FMeshChange>(ChangeTracker.EndChange());
599 Вызывает DynamicMeshComponent->NotifyMeshUpdated()
600 Если (bBuildSpatialDataStructure)
602   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
604 Если (bDecompositionEnabled)
606   Вызывает UpdateRenderMeshDecomposition()
609 Вызывает NotifyWorldPathTracedOutputInvalidated()
611 Возвращает MoveTemp(Change)
```

<a id="sym-672203"></a>

## UPreviewMesh::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 615 · function

```
void UPreviewMesh::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

AST · строки 615–624

```
617 Вызывает check(DynamicMeshComponent != nullptr)
618 Вызывает DynamicMeshComponent->ApplyChange(Change, bRevert)
619 Если (bBuildSpatialDataStructure)
621   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
```

<a id="sym-672204"></a>

## UPreviewMesh::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 625 · function

```
void UPreviewMesh::ApplyChange(const FMeshChange * Change,bool bRevert)
```

AST · строки 625–639

```
627 Вызывает check(DynamicMeshComponent != nullptr)
628 Вызывает DynamicMeshComponent->ApplyChange(Change, bRevert)
629 Если (bBuildSpatialDataStructure)
631   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
633 Если (bDecompositionEnabled)
635   Вызывает UpdateRenderMeshDecomposition()
638 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672205"></a>

## UPreviewMesh::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 640 · function

```
void UPreviewMesh::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

AST · строки 640–654

```
642 Вызывает check(DynamicMeshComponent != nullptr)
643 Вызывает DynamicMeshComponent->ApplyChange(Change, bRevert)
644 Если (bBuildSpatialDataStructure)
646   Вызывает MeshAABBTree.SetMesh(DynamicMeshComponent->GetMesh(), true)
648 Если (bDecompositionEnabled)
650   Вызывает UpdateRenderMeshDecomposition()
653 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672206"></a>

## UPreviewMesh::GetOnMeshChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 656 · function

```
FSimpleMulticastDelegate & UPreviewMesh::GetOnMeshChanged()
```

Границы Ctags · строки 656–660

```
658 Вызывает check(DynamicMeshComponent != nullptr)
659 Возвращает DynamicMeshComponent->OnMeshChanged
```

<a id="sym-672207"></a>

## UPreviewMesh::SetTriangleColorFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 664 · function

```
void UPreviewMesh::SetTriangleColorFunction(TFunction<FColor (const FDynamicMesh3 *,int)> TriangleColorFunc,ERenderUpdateMode UpdateMode)
```

AST · строки 664–667

```
666 Вызывает DynamicMeshComponent->SetTriangleColorFunction(TriangleColorFunc, (EDynamicMeshComponentRenderUpdateMode)(int32)UpdateMode )
```

<a id="sym-672208"></a>

## UPreviewMesh::ClearTriangleColorFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 669 · function

```
void UPreviewMesh::ClearTriangleColorFunction(ERenderUpdateMode UpdateMode)
```

AST · строки 669–672

```
671 Вызывает DynamicMeshComponent->ClearTriangleColorFunction((EDynamicMeshComponentRenderUpdateMode)(int32)UpdateMode)
```

<a id="sym-672209"></a>

## UPreviewMesh::SetEnableRenderMeshDecomposition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 675 · function

```
void UPreviewMesh::SetEnableRenderMeshDecomposition(bool bEnable)
```

AST · строки 675–690

```
677 Если (bDecompositionEnabled != bEnable)
679   Записывает в bDecompositionEnabled значение bEnable
681   Если (bDecompositionEnabled)
683     Вызывает UpdateRenderMeshDecomposition()
685   Иначе
687     Вызывает DynamicMeshComponent->SetExternalDecomposition(nullptr)
```

<a id="sym-672210"></a>

## UPreviewMesh::UpdateRenderMeshDecomposition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 693 · function

```
void UPreviewMesh::UpdateRenderMeshDecomposition()
```

AST · строки 693–705

```
695 Вызывает check(bDecompositionEnabled)
697 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
698 Объявляет — FComponentMaterialSet MaterialSet;
699 Вызывает GetMaterials(MaterialSet.Materials)
701 Объявляет — TUniquePtr<FMeshRenderDecomposition> Decomp = MakeUnique<FMeshRenderDecomposition>();
702 Вызывает FMeshRenderDecomposition::BuildChunkedDecomposition(Mesh, &MaterialSet, *Decomp)
703 Вызывает Decomp->BuildAssociations(Mesh)
704 Вызывает DynamicMeshComponent->SetExternalDecomposition(MoveTemp(Decomp))
```

<a id="sym-672211"></a>

## UPreviewMesh::NotifyRegionDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 708 · function

```
void UPreviewMesh::NotifyRegionDeferredEditCompleted(const TArray<int32> & Triangles,EMeshRenderAttributeFlags ModifiedAttribs)
```

AST · строки 708–712

```
710 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(Triangles, ModifiedAttribs)
711 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672212"></a>

## UPreviewMesh::NotifyRegionDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 714 · function

```
void UPreviewMesh::NotifyRegionDeferredEditCompleted(const TSet<int32> & Triangles,EMeshRenderAttributeFlags ModifiedAttribs)
```

AST · строки 714–718

```
716 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(Triangles, ModifiedAttribs)
717 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672213"></a>

## UPreviewMesh::NotifyVertexRegionDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 720 · function

```
void UPreviewMesh::NotifyVertexRegionDeferredEditCompleted(const TArray<int32> & Vertices,EMeshRenderAttributeFlags ModifiedAttribs)
```

AST · строки 720–724

```
722 Вызывает DynamicMeshComponent->FastNotifyVerticesUpdated(Vertices, ModifiedAttribs)
723 Вызывает NotifyWorldPathTracedOutputInvalidated()
```

<a id="sym-672214"></a>

## UPreviewMesh::NotifyWorldPathTracedOutputInvalidated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PreviewMesh.cpp, строка 727 · function

```
void UPreviewMesh::NotifyWorldPathTracedOutputInvalidated()
```

AST · строки 727–737

```
729 Если (TemporaryParentActor != nullptr)
731   Объявляет — UWorld* World = TemporaryParentActor->GetWorld();
732   Если (World && World->Scene && FApp::CanEverRender())
734     Вызывает World->Scene->InvalidatePathTracedOutput()
```

<a id="sym-672215"></a>

## UCreateMeshObjectTypeProperties::InitializeDefault

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 19 · function

```
void UCreateMeshObjectTypeProperties::InitializeDefault()
```

AST · строки 19–31

```
21 Объявляет — bool bStaticMeshes = true;
22 Объявляет — bool bDynamicMeshes = true;
24 Ветка препроцессора — #if WITH_EDITOR
25   Объявляет — bool bVolumes = true;
26   Ветка препроцессора — #else
27     Объявляет — bool bVolumes = false;
30 Вызывает Initialize(bStaticMeshes, bVolumes, bDynamicMeshes)
```

<a id="sym-672216"></a>

## UCreateMeshObjectTypeProperties::InitializeDefaultWithAuto

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 33 · function

```
void UCreateMeshObjectTypeProperties::InitializeDefaultWithAuto()
```

AST · строки 33–37

```
35 Вызывает InitializeDefault()
36 Вызывает OutputTypeNamesList.Add(AutoIdentifier)
```

<a id="sym-672217"></a>

## UCreateMeshObjectTypeProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 39 · function

```
void UCreateMeshObjectTypeProperties::Initialize(bool bEnableStaticMeshes,bool bEnableVolumes,bool bEnableDynamicMeshActor)
```

AST · строки 39–70

```
41 Если (bEnableStaticMeshes)
43   Вызывает OutputTypeNamesList.Add(StaticMeshIdentifier)
45 Если (bEnableVolumes)
47   Вызывает OutputTypeNamesList.Add(VolumeIdentifier)
49 Если (bEnableDynamicMeshActor && bEnableDynamicMeshActorSupport)
51   Вызывает OutputTypeNamesList.Add(DynamicMeshActorIdentifier)
54 Если (OutputTypeNamesList.Num() == 0)
56   Завершает вызов без значения
59 Если ((OutputType.Len() == 0) || (OutputType.Len() > 0 && OutputTypeNamesList.Contains(OutputType) == false))
61   Если (OutputTypeNamesList.Contains(DefaultObjectTypeIdentifier))
63     Записывает в OutputType значение DefaultObjectTypeIdentifier
65   Иначе
67     Записывает в OutputType значение OutputTypeNamesList[0]
```

<a id="sym-672218"></a>

## UCreateMeshObjectTypeProperties::GetOutputTypeNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 72 · function

```
const TArray<FString> & UCreateMeshObjectTypeProperties::GetOutputTypeNamesFunc()
```

Границы Ctags · строки 72–75

```
74 Возвращает OutputTypeNamesList
```

<a id="sym-672219"></a>

## UCreateMeshObjectTypeProperties::ShouldShowPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 79 · function

```
bool UCreateMeshObjectTypeProperties::ShouldShowPropertySet() const
```

AST · строки 79–83

```
81 Возвращает (OutputTypeNamesList.Num() > 1) || OutputTypeNamesList.Contains(VolumeIdentifier)
```

<a id="sym-672220"></a>

## UCreateMeshObjectTypeProperties::GetCurrentCreateMeshType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 85 · function

```
ECreateObjectTypeHint UCreateMeshObjectTypeProperties::GetCurrentCreateMeshType() const
```

AST · строки 85–100

```
87 Если (OutputType == StaticMeshIdentifier)
89   Возвращает ECreateObjectTypeHint::StaticMesh
91 Иначе
91   Если (OutputType == VolumeIdentifier)
93     Возвращает ECreateObjectTypeHint::Volume
95   Иначе
95     Если (OutputType == DynamicMeshActorIdentifier)
97       Возвращает ECreateObjectTypeHint::DynamicMeshActor
99 Возвращает ECreateObjectTypeHint::Undefined
```

<a id="sym-672221"></a>

## UCreateMeshObjectTypeProperties::UpdatePropertyVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 102 · function

```
void UCreateMeshObjectTypeProperties::UpdatePropertyVisibility()
```

AST · строки 102–105

```
104 Записывает в bShowVolumeList значение (OutputType == VolumeIdentifier)
```

<a id="sym-672222"></a>

## UCreateMeshObjectTypeProperties::ConfigureCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/CreateMeshObjectTypeProperties.cpp, строка 108 · function

```
bool UCreateMeshObjectTypeProperties::ConfigureCreateMeshObjectParams(FCreateMeshObjectParams & ParamsOut) const
```

AST · строки 108–130

```
111 Вызывает ensure(OutputType != AutoIdentifier)
113 Если (OutputType == StaticMeshIdentifier)
115   Записывает в ParamsOut.TypeHint значение ECreateObjectTypeHint::StaticMesh
116   Возвращает true
118 Иначе
118   Если (OutputType == VolumeIdentifier)
120     Записывает в ParamsOut.TypeHint значение ECreateObjectTypeHint::Volume
121     Записывает в ParamsOut.TypeHintClass значение VolumeType.Get()
122     Возвращает true
124   Иначе
124     Если (OutputType == DynamicMeshActorIdentifier)
126       Записывает в ParamsOut.TypeHint значение ECreateObjectTypeHint::DynamicMeshActor
127       Возвращает true
129 Возвращает false
```

<a id="sym-672223"></a>

## UGeometrySelectionVisualizationProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 10 · function

```
void UGeometrySelectionVisualizationProperties::Initialize(UInteractiveTool * Tool)
```

AST · строки 10–41

```
12 Вызывает WatchProperty(bShowSelection, [this](bool bNewValue) { bVisualizationDirty = true; })
13 Вызывает WatchProperty(bShowTriangleROIBorder, [this](bool bNewValue) { bVisualizationDirty = true; })
14 Вызывает WatchProperty(bShowHidden, [this](bool bNewValue) { bVisualizationDirty = true; })
15 Вызывает WatchProperty(bShowEdgeSelectionVertices, [this](bool bNewValue) { bVisualizationDirty = true; })
16 Вызывает WatchProperty(LineThickness, [this](float NewValue) { bVisualizationDirty = true; })
17 Вызывает WatchProperty(PointSize, [this](float NewValue) { bVisualizationDirty = true; })
18 Вызывает WatchProperty(DepthBias, [this](float NewValue) { bVisualizationDirty = true; })
19 Вызывает WatchProperty(FaceColor, [this](FColor NewValue) { bVisualizationDirty = true; })
20 Вызывает WatchProperty(LineColor, [this](FColor NewValue) { bVisualizationDirty = true; })
21 Вызывает WatchProperty(PointColor, [this](FColor NewValue) { bVisualizationDirty = true; })
22 Вызывает WatchProperty(TriangleROIBorderColor, [this](FColor NewValue) { bVisualizationDirty = true; })
24 Объявляет — const float Opacity = .3f;
25 Объявляет — const float PercentDepthOffset = .05f;
29 Записывает в PointMaterial значение ToolSetupUtil::GetDefaultPointComponentMaterial(Tool->GetToolManager(), true)
30 Записывает в PointMaterialShowingHidden значение ToolSetupUtil::GetDefaultPointComponentMaterial(Tool->GetToolManager(), false)
33 Записывает в LineMaterial значение ToolSetupUtil::GetDefaultLineComponentMaterial(Tool->GetToolManager(), true)
34 Записывает в LineMaterialShowingHidden значение ToolSetupUtil::GetDefaultLineComponentMaterial(Tool->GetToolManager(), false)
39 Записывает в TriangleMaterial значение ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(Tool->GetToolManager(), FaceColor, PercentDepthOffset, Opacity)
40 Записывает в TriangleMaterialShowingHidden значение GEngine->ConstraintLimitMaterialX->GetRenderProxy()->GetMaterialInterface()
```

<a id="sym-672224"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 12 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10102(bool bNewValue)
```

Лямбда AST · строки 12–12

```
12 Захват лямбды — [this]
12 Записывает в bVisualizationDirty значение true
```

<a id="sym-672225"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 13 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10202(bool bNewValue)
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — [this]
13 Записывает в bVisualizationDirty значение true
```

<a id="sym-672226"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 14 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10302(bool bNewValue)
```

Лямбда AST · строки 14–14

```
14 Захват лямбды — [this]
14 Записывает в bVisualizationDirty значение true
```

<a id="sym-672227"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 15 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10402(bool bNewValue)
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [this]
15 Записывает в bVisualizationDirty значение true
```

<a id="sym-672228"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 16 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10502(float NewValue)
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — [this]
16 Записывает в bVisualizationDirty значение true
```

<a id="sym-672229"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 17 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10602(float NewValue)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [this]
17 Записывает в bVisualizationDirty значение true
```

<a id="sym-672230"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 18 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10702(float NewValue)
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — [this]
18 Записывает в bVisualizationDirty значение true
```

<a id="sym-672231"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 19 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10802(FColor NewValue)
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — [this]
19 Записывает в bVisualizationDirty значение true
```

<a id="sym-672232"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 20 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10902(FColor NewValue)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [this]
20 Записывает в bVisualizationDirty значение true
```

<a id="sym-672233"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 21 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10a02(FColor NewValue)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [this]
21 Записывает в bVisualizationDirty значение true
```

<a id="sym-672234"></a>

## UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 22 · function

```
UGeometrySelectionVisualizationProperties::Initialize::__anonf37387a10b02(FColor NewValue)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [this]
22 Записывает в bVisualizationDirty значение true
```

<a id="sym-672235"></a>

## UGeometrySelectionVisualizationProperties::GetPointMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 46 · function

```
UMaterialInterface * UGeometrySelectionVisualizationProperties::GetPointMaterial() const
```

AST · строки 46–51

```
48 Вызывает ensure(PointMaterial)
49 Вызывает ensure(PointMaterialShowingHidden)
50 Возвращает bShowHidden ? PointMaterialShowingHidden : PointMaterial
```

<a id="sym-672236"></a>

## UGeometrySelectionVisualizationProperties::GetLineMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 53 · function

```
UMaterialInterface * UGeometrySelectionVisualizationProperties::GetLineMaterial() const
```

AST · строки 53–58

```
55 Вызывает ensure(LineMaterial)
56 Вызывает ensure(LineMaterialShowingHidden)
57 Возвращает bShowHidden ? LineMaterialShowingHidden : LineMaterial
```

<a id="sym-672237"></a>

## UGeometrySelectionVisualizationProperties::GetFaceMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 60 · function

```
UMaterialInterface * UGeometrySelectionVisualizationProperties::GetFaceMaterial() const
```

AST · строки 60–65

```
62 Вызывает ensure(TriangleMaterial)
63 Вызывает ensure(TriangleMaterialShowingHidden)
64 Возвращает bShowHidden ? TriangleMaterialShowingHidden : TriangleMaterial
```

<a id="sym-672238"></a>

## UGeometrySelectionVisualizationProperties::ShowVertexSelectionPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 70 · function

```
bool UGeometrySelectionVisualizationProperties::ShowVertexSelectionPointSet() const
```

AST · строки 70–83

```
72 Если (bShowSelection == false)
74   Возвращает false
77 Если (SelectionElementType != EGeometrySelectionElementType::Vertex)
79   Возвращает false
82 Возвращает true
```

<a id="sym-672239"></a>

## UGeometrySelectionVisualizationProperties::ShowEdgeSelectionLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 85 · function

```
bool UGeometrySelectionVisualizationProperties::ShowEdgeSelectionLineSet() const
```

AST · строки 85–103

```
87 Если (bShowSelection == false)
89   Возвращает false
92 Если (SelectionElementType != EGeometrySelectionElementType::Edge)
94   Возвращает false
97 Если (bEnableShowEdgeSelectionVertices)
99   Возвращает !bShowEdgeSelectionVertices
102 Возвращает true
```

<a id="sym-672240"></a>

## UGeometrySelectionVisualizationProperties::ShowFaceSelectionTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 105 · function

```
bool UGeometrySelectionVisualizationProperties::ShowFaceSelectionTriangleSet() const
```

AST · строки 105–118

```
107 Если (bShowSelection == false)
109   Возвращает false
112 Если (SelectionElementType != EGeometrySelectionElementType::Face)
114   Возвращает false
117 Возвращает true
```

<a id="sym-672241"></a>

## UGeometrySelectionVisualizationProperties::ShowEdgeSelectionVerticesPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 120 · function

```
bool UGeometrySelectionVisualizationProperties::ShowEdgeSelectionVerticesPointSet() const
```

AST · строки 120–138

```
122 Если (bShowSelection == false)
124   Возвращает false
127 Если (SelectionElementType != EGeometrySelectionElementType::Edge)
129   Возвращает false
132 Если (bEnableShowEdgeSelectionVertices)
134   Возвращает bShowEdgeSelectionVertices
137 Возвращает true
```

<a id="sym-672242"></a>

## UGeometrySelectionVisualizationProperties::ShowTriangleROIBorderLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/GeometrySelectionVisualizationProperties.cpp, строка 140 · function

```
bool UGeometrySelectionVisualizationProperties::ShowTriangleROIBorderLineSet() const
```

AST · строки 140–154

```
148 Если (bEnableShowTriangleROIBorder == false)
150   Возвращает false
153 Возвращает bShowTriangleROIBorder
```

<a id="sym-672243"></a>

## UOnAcceptHandleSourcesPropertiesBase::ApplyMethod

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/OnAcceptProperties.cpp, строка 16 · function

```
void UOnAcceptHandleSourcesPropertiesBase::ApplyMethod(const TArray<AActor * > & Actors,UInteractiveToolManager * ToolManager,const AActor * MustKeepActor)
```

AST · строки 16–80

```
18 Объявляет — const EHandleSourcesMethod HandleInputs = GetHandleInputs();
21 Объявляет — bool bKeepSources = HandleInputs == EHandleSourcesMethod::KeepSources;
22 Если (Actors.Num() == 1 && (HandleInputs == EHandleSourcesMethod::KeepFirstSource || HandleInputs == EHandleSourcesMethod::KeepLastSource))
25   Записывает в bKeepSources значение true
27 Если (!bKeepSources)
29   Объявляет — bool bDelete = HandleInputs == EHandleSourcesMethod::DeleteSources || HandleInputs == EHandleSourcesMethod::KeepFirstSource || HandleInputs == EHandleSourcesMethod::KeepLastSource;
32   Если (bDelete)
34     Вызывает ToolManager->BeginUndoTransaction(LOCTEXT("RemoveSources", "Remove Inputs"))
36   Иначе
38     Ветка препроцессора — #if WITH_EDITOR
39       Вызывает ToolManager->BeginUndoTransaction(LOCTEXT("HideSources", "Hide Inputs"))
43   Объявляет — const int32 ActorIdxBegin = HandleInputs == EHandleSourcesMethod::KeepFirstSource ? 1 : 0;
44   Объявляет — const int32 ActorIdxEnd = HandleInputs == EHandleSourcesMethod::KeepLastSource ? Actors.Num() - 1 : Actors.Num();
46   Цикл — for (int32 ActorIdx = ActorIdxBegin; ActorIdx < ActorIdxEnd; ActorIdx++)
48     Объявляет — AActor* Actor = Actors[ActorIdx];
49     Если (Actor == MustKeepActor)
51       Переходит к следующей итерации — continue;
54     Если (bDelete)
56       Вызывает UE::ToolTarget::SafeDeleteActor(Actor)
58     Иначе
60       Ветка препроцессора — #if WITH_EDITOR
64         Вызывает SaveToTransactionBuffer(Actor, false)
65         Вызывает Actor->SetIsTemporarilyHiddenInEditor(true)
69   Если (bDelete)
71     Вызывает ToolManager->EndUndoTransaction()
73   Иначе
75     Ветка препроцессора — #if WITH_EDITOR
76       Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-672244"></a>

## UPolygroupLayersProperties::InitializeGroupLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/PolygroupLayersProperties.cpp, строка 12 · function

```
void UPolygroupLayersProperties::InitializeGroupLayers(const FDynamicMesh3 * Mesh)
```

AST · строки 12–38

```
14 Вызывает GroupLayersList.Reset()
15 Вызывает GroupLayersList.Add(TEXT("Default"))
17 Если (const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
19   Цикл — for (int32 k = 0; k < Attributes->NumPolygroupLayers(); k++)
21     Объявляет — FName Name = Attributes->GetPolygroupLayer(k)->GetName();
22     Вызывает GroupLayersList.Add(Name.ToString())
25   Если (bSupportLabels)
27     Перебор — for (const auto& [AttrName, TriangleLabelAttr]: Attributes->GetTriangleLabelAttributes())
29       Вызывает GroupLayersList.Add(AttrName.ToString())
34 Если (GroupLayersList.Contains(ActiveGroupLayer.ToString()) == false)
36   Записывает в ActiveGroupLayer значение FName(GroupLayersList[0])
```

<a id="sym-672245"></a>

## UPolygroupLayersProperties::InitializeGroupLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/PolygroupLayersProperties.cpp, строка 40 · function

```
void UPolygroupLayersProperties::InitializeGroupLayers(const TSet<FName> & LayerNames)
```

AST · строки 40–53

```
42 Вызывает GroupLayersList.Reset()
43 Вызывает GroupLayersList.Add(TEXT("Default"))
44 Перебор — for (const FName& Name : LayerNames)
46   Вызывает GroupLayersList.Add(Name.ToString())
49 Если (GroupLayersList.Contains(ActiveGroupLayer.ToString()) == false)
51   Записывает в ActiveGroupLayer значение FName(GroupLayersList[0])
```

<a id="sym-672246"></a>

## UPolygroupLayersProperties::HasSelectedPolygroup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/PolygroupLayersProperties.cpp, строка 56 · function

```
bool UPolygroupLayersProperties::HasSelectedPolygroup() const
```

AST · строки 56–59

```
58 Возвращает ActiveGroupLayer != FName(GroupLayersList[0])
```

<a id="sym-672247"></a>

## UPolygroupLayersProperties::SetSelectedFromPolygroupIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/PolygroupLayersProperties.cpp, строка 62 · function

```
void UPolygroupLayersProperties::SetSelectedFromPolygroupIndex(int32 Index)
```

AST · строки 62–72

```
64 Если (Index < 0)
66   Записывает в ActiveGroupLayer значение FName(GroupLayersList[0])
68 Иначе
70   Записывает в ActiveGroupLayer значение FName(GroupLayersList[Index+1])
```

<a id="sym-672248"></a>

## UPolygroupLayersProperties::GetSelectedLayer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/PolygroupLayersProperties.cpp, строка 75 · function

```
UE::Geometry::FPolygroupLayer UPolygroupLayersProperties::GetSelectedLayer(const FDynamicMesh3 & FromMesh)
```

AST · строки 75–86

```
77 Если (HasSelectedPolygroup() == false)
79   Возвращает FPolygroupLayer::Default()
81 Иначе
83   Объявляет — int32 Index = UE::Geometry::FindPolygroupLayerIndexByName(FromMesh, ActiveGroupLayer);
84   Возвращает (Index >= 0) ? FPolygroupLayer::Layer(Index) : FPolygroupLayer::Default()
```

<a id="sym-672249"></a>

## UWeightMapSetProperties::InitializeWeightMaps

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/WeightMapSetProperties.cpp, строка 9 · function

```
void UWeightMapSetProperties::InitializeWeightMaps(const TArray<FName> & WeightMapNames)
```

AST · строки 9–21

```
12 Вызывает WeightMapsList.Add(TEXT("None"))
13 Перебор — for (FName Name : WeightMapNames)
15   Вызывает WeightMapsList.Add(Name.ToString())
17 Если (WeightMapNames.Contains(WeightMap) == false)
19   Записывает в WeightMap значение FName(WeightMapsList[0])
```

<a id="sym-672250"></a>

## UWeightMapSetProperties::InitializeFromMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/WeightMapSetProperties.cpp, строка 24 · function

```
void UWeightMapSetProperties::InitializeFromMesh(const FMeshDescription * Mesh)
```

AST · строки 24–29

```
26 Объявляет — TArray<FName> TargetWeightMaps;
27 Вызывает UE::WeightMaps::FindVertexWeightMaps(Mesh, TargetWeightMaps)
28 Вызывает InitializeWeightMaps(TargetWeightMaps)
```

<a id="sym-672251"></a>

## UWeightMapSetProperties::HasSelectedWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/WeightMapSetProperties.cpp, строка 31 · function

```
bool UWeightMapSetProperties::HasSelectedWeightMap() const
```

AST · строки 31–34

```
33 Возвращает WeightMap != FName(WeightMapsList[0])
```

<a id="sym-672252"></a>

## UWeightMapSetProperties::GetWeightMapsFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/WeightMapSetProperties.cpp, строка 37 · function

```
TArray<FString> UWeightMapSetProperties::GetWeightMapsFunc()
```

AST · строки 37–40

```
39 Возвращает WeightMapsList
```

<a id="sym-672253"></a>

## UWeightMapSetProperties::SetSelectedFromWeightMapIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/PropertySets/WeightMapSetProperties.cpp, строка 42 · function

```
void UWeightMapSetProperties::SetSelectedFromWeightMapIndex(int32 Index)
```

AST · строки 42–52

```
44 Если (Index < 0)
46   Записывает в WeightMap значение FName(WeightMapsList[0])
48 Иначе
50   Записывает в WeightMap значение FName(WeightMapsList[Index+1])
```

<a id="sym-672254"></a>

## UE::Geometry::GetTransformedVertexBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 55 · function

```
FAxisAlignedBox3d UE::Geometry::GetTransformedVertexBounds(const MeshType & Mesh,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc)
```

AST · строки 55–67

```
57 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
58 Объявляет — int32 NumVertices = Mesh.VertexCount();
59 Цикл — for (int32 k = 0; k < NumVertices; ++k)
61   Если (Mesh.IsVertex(k))
63     Вызывает Bounds.Contain(TransformFunc(Mesh.GetVertex(k)))
66 Возвращает Bounds
```

<a id="sym-672255"></a>

## UE::Geometry::CollectSeedPointsFromMeshVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 77 · function

```
void UE::Geometry::CollectSeedPointsFromMeshVertices(const MeshType & Mesh,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc,TArray<FVector3d> & AccumPointsInOut,int32 MaxPoints=500)
```

AST · строки 77–91

```
82 Объявляет — int32 NumVertices = Mesh.VertexCount();
83 Объявляет — int32 LogNumVertices = FMath::Max(1, (int32)FMathd::Ceil(FMathd::Log(NumVertices)));
84 Объявляет — int32 SeedPointCount = (int)(10 * LogNumVertices);
85 Записывает в SeedPointCount значение FMath::Min(SeedPointCount, MaxPoints)
86 Объявляет — int32 Skip = FMath::Max(NumVertices / SeedPointCount, 2);
87 Цикл — for (int32 k = 0; k < NumVertices; k += Skip)
89   Вызывает AccumPointsInOut.Add(TransformFunc(Mesh.GetVertex(k)))
```

<a id="sym-672256"></a>

## UE::Geometry::CollectSeedPointsFromMeshVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 92 · function

```
void UE::Geometry::CollectSeedPointsFromMeshVertices(const FDynamicMesh3 & Mesh,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc,TArray<FVector3d> & AccumPointsInOut,double NormalOffset=0,int32 MaxPoints=500)
```

AST · строки 92–114

```
98 Объявляет — int32 NumVertices = Mesh.VertexCount();
99 Объявляет — int32 LogNumVertices = FMath::Max(1, (int32)FMathd::Ceil(FMathd::Log(NumVertices)));
100 Объявляет — int32 SeedPointCount = (int)(10 * LogNumVertices);
101 Записывает в SeedPointCount значение FMath::Min(SeedPointCount, MaxPoints)
102 Объявляет — int32 Skip = FMath::Max(NumVertices / SeedPointCount, 2);
103 Цикл — for (int32 k = 0; k < NumVertices; k += Skip)
105   Объявляет — FVector3d Pos = Mesh.GetVertex(k);
106   Если (NormalOffset > 0)
108     Объявляет — int32 tid = *Mesh.VtxTrianglesItr(k).begin();
109     Объявляет — FVector3d TriNormal = Mesh.GetTriNormal(tid);
110     Обновляет Pos операцией += с NormalOffset * TriNormal
112   Вызывает AccumPointsInOut.Add(TransformFunc(Pos))
```

<a id="sym-672257"></a>

## UE::Geometry::MeasureThickness

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 121 · function

```
double UE::Geometry::MeasureThickness(const MeshType & Mesh,const FFrame3d & Plane)
```

AST · строки 121–134

```
123 Объявляет — FAxisAlignedBox3d PlaneExtents = FAxisAlignedBox3d::Empty();
124 Объявляет — int32 VertexCount = Mesh.VertexCount();
125 Цикл — for (int32 k = 0; k < VertexCount; ++k)
127   Если (Mesh.IsVertex(k))
129     Вызывает PlaneExtents.Contain(Plane.ToFramePoint(Mesh.GetVertex(k)))
133 Возвращает PlaneExtents.Depth()
```

<a id="sym-672258"></a>

## UE::Geometry::IsThinPlanarSubMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 146 · function

```
bool UE::Geometry::IsThinPlanarSubMesh(const MeshType & Mesh,const TArray<int32> & Triangles,FTransformSequence3d & Transform,double ThinTolerance,FFrame3d & ThinPlaneOut)
```

AST · строки 146–223

```
152 Объявляет — FVector3d Scale = Transform.GetAccumulatedScale();
153 Объявляет — int32 TriCount = Triangles.Num();
154 Объявляет — FAxisAlignedBox3d MeshBounds = FAxisAlignedBox3d::Empty();
158 Объявляет — double MaxArea = 0;
159 Объявляет — FVector3d MaxAreaNormal;
160 Объявляет — FVector3d MaxAreaPoint;
161 Цикл — for (int32 i = 0; i < TriCount; ++i)
163   Объявляет — int32 tid = Triangles[i];
164   Если (Mesh.IsTriangle(tid))
166     Объявляет — FVector3d A, B, C;
167     Вызывает Mesh.GetTriVertices(tid, A, B, C)
168     Обновляет A операцией *= с Scale
168     Обновляет B операцией *= с Scale
168     Обновляет C операцией *= с Scale
169     Вызывает MeshBounds.Contain(A)
170     Вызывает MeshBounds.Contain(B)
171     Вызывает MeshBounds.Contain(C)
172     Объявляет — double TriArea;
173     Объявляет — FVector3d TriNormal = VectorUtil::NormalArea(A, B, C, TriArea);
174     Если (TriArea > MaxArea)
176       Записывает в MaxArea значение TriArea
177       Записывает в MaxAreaNormal значение TriNormal
178       Записывает в MaxAreaPoint значение A
184 Объявляет — FVector3d BoundsDimensions = MeshBounds.Diagonal();
185 Если (BoundsDimensions.GetAbsMin() < ThinTolerance)
187   Объявляет — int32 Index = UE::Geometry::MinAbsElementIndex(BoundsDimensions);
188   Объявляет — FVector3d BoxNormal = FVector3d::Zero();
189   Записывает в BoxNormal[Index] значение 1.0
190   Записывает в ThinPlaneOut значение FFrame3d(MeshBounds.Center(), BoxNormal)
191   Возвращает true
195 Записывает в ThinPlaneOut значение FFrame3d(MaxAreaPoint, MaxAreaNormal)
196 Объявляет — FAxisAlignedBox3d PlaneExtents = FAxisAlignedBox3d::Empty();
197 Цикл — for (int32 i = 0; i < TriCount; ++i)
199   Объявляет — int32 tid = Triangles[i];
200   Если (Mesh.IsTriangle(tid))
202     Объявляет — FVector3d TriVerts[3];
203     Вызывает Mesh.GetTriVertices(tid, TriVerts[0], TriVerts[1], TriVerts[2])
204     Цикл — for (int32 j = 0; j < 3; ++j)
206       Записывает в TriVerts[j] значение ThinPlaneOut.ToFramePoint(Scale * TriVerts[j])
207       Вызывает PlaneExtents.Contain(TriVerts[j])
212   Если (PlaneExtents.Depth() > ThinTolerance)
214     Возвращает false
219 Объявляет — FVector3d Center = PlaneExtents.Center();
220 Обновляет ThinPlaneOut.Origin операцией += с Center.X*ThinPlaneOut.X() + Center.Y*ThinPlaneOut.Y() + Center.Z*ThinPlaneOut.Z()
222 Возвращает true
```

<a id="sym-672259"></a>

## UE::Geometry::IsClosedRegion

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 231 · function

```
bool UE::Geometry::IsClosedRegion(const FDynamicMesh3 & Mesh,const TArray<int32> & Triangles)
```

AST · строки 231–244

```
233 Перебор — for (int32 tid : Triangles)
235   Объявляет — FIndex3i TriEdges = Mesh.GetTriEdges(tid);
236   Если (Mesh.IsBoundaryEdge(TriEdges.A) || Mesh.IsBoundaryEdge(TriEdges.B) || Mesh.IsBoundaryEdge(TriEdges.C))
240     Возвращает false
243 Возвращает true
```

<a id="sym-672260"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::FDynamicMeshSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 282 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::FDynamicMeshSpatialWrapper()
```

AST · строки 282–284

```
283 Пустое тело функции.
```

<a id="sym-672261"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::FDynamicMeshSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 286 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::FDynamicMeshSpatialWrapper(FDynamicMesh3 && SourceMesh)
```

AST · строки 286–289

```
288 Записывает в Mesh значение MoveTemp(SourceMesh)
```

<a id="sym-672262"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 291 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::Build(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 291–309

```
293 Вызывает ensure(Mesh.TriangleCount() > 0)
294 Если (BuildOptions.bBuildSpatialDataStructures)
297   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_WrapperBuild_DMesh_AABBTree)
298   Записывает в AABBTree значение MakeUnique<TMeshAABBTree3<FDynamicMesh3>>(&Mesh, true)
300   Если (bUseDistanceShellForWinding == false || bRequiresWindingQueryFallback)
303     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_WrapperBuild_DMesh_FWNTree)
304     Записывает в FWNTree значение MakeUnique<TFastWindingTree<FDynamicMesh3>>(AABBTree.Get(), true)
308 Возвращает true
```

<a id="sym-672263"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::GetTriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 311 · function

```
int32 UE::Geometry::FDynamicMeshSpatialWrapper::GetTriangleCount() const
```

Возвращает результат Mesh.TriangleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает Mesh.TriangleCount()
```

<a id="sym-672264"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::IsTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 316 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::IsTriangle(int32 TriId) const
```

Возвращает результат Mesh.IsTriangle с аргументами TriId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает Mesh.IsTriangle(TriId)
```

<a id="sym-672265"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::GetTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 321 · function

```
FIndex3i UE::Geometry::FDynamicMeshSpatialWrapper::GetTriangle(int32 TriId) const
```

Возвращает результат Mesh.GetTriangle с аргументами TriId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает Mesh.GetTriangle(TriId)
```

<a id="sym-672266"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::HasNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 326 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::HasNormals() const
```

AST · строки 326–329

```
328 Возвращает Mesh.HasAttributes() && Mesh.Attributes()->PrimaryNormals()
```

<a id="sym-672267"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::HasUVs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 331 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::HasUVs(const int UVLayer=0) const
```

AST · строки 331–334

```
333 Возвращает Mesh.HasAttributes() && Mesh.Attributes()->GetUVLayer(UVLayer)
```

<a id="sym-672268"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::TriBaryInterpolatePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 336 · function

```
FVector3d UE::Geometry::FDynamicMeshSpatialWrapper::TriBaryInterpolatePoint(int32 TriId,const FVector3d & BaryCoords) const
```

Возвращает результат Mesh.GetTriBaryPoint с аргументами TriId, BaryCoords.X, BaryCoords.Y, BaryCoords.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает Mesh.GetTriBaryPoint(TriId, BaryCoords.X, BaryCoords.Y, BaryCoords.Z)
```

<a id="sym-672269"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::TriBaryInterpolateNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 341 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::TriBaryInterpolateNormal(int32 TriId,const FVector3d & BaryCoords,FVector3f & NormalOut) const
```

AST · строки 341–355

```
343 Если (Mesh.HasAttributes())
345   Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = Mesh.Attributes()->PrimaryNormals();
346   Если (NormalOverlay)
348     Объявляет — FVector3d Normal;
349     Вызывает NormalOverlay->GetTriBaryInterpolate(TriId, &BaryCoords.X, &Normal.X)
350     Записывает в NormalOut значение FVector3f(Normal)
351     Возвращает true
354 Возвращает false
```

<a id="sym-672270"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::TriBaryInterpolateUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 357 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::TriBaryInterpolateUV(const int32 TriId,const FVector3d & BaryCoords,const int UVLayer,FVector2f & UVOut) const
```

AST · строки 357–371

```
359 Если (Mesh.HasAttributes())
361   Объявляет — const FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(UVLayer);
362   Если (UVOverlay)
364     Объявляет — FVector2d UV;
365     Вызывает UVOverlay->GetTriBaryInterpolate(TriId, &BaryCoords.X, &UV.X)
366     Записывает в UVOut значение FVector2f(UV)
367     Возвращает true
370 Возвращает false
```

<a id="sym-672271"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 373 · function

```
FAxisAlignedBox3d UE::Geometry::FDynamicMeshSpatialWrapper::GetWorldBounds(TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 373–383

```
375 Объявляет — FAxisAlignedBox3d Bounds = bHasBakedTransform ? GetTransformedVertexBounds<FDynamicMesh3>(Mesh, [&](const FVector3d& P) {return P;}) : GetTransformedVertexBounds<FDynamicMesh3>(Mesh, LocalToWorldFunc);
378 Если (bUseDistanceShellForWinding)
380   Вызывает Bounds.Expand(WindingShellThickness)
382 Возвращает Bounds
```

<a id="sym-672272"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::GetWorldBounds::__anon577c8bf60102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 376 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::GetWorldBounds::__anon577c8bf60102(const FVector3d& P)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [&]
376 Возвращает P
```

<a id="sym-672273"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::CollectSeedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 385 · function

```
void UE::Geometry::FDynamicMeshSpatialWrapper::CollectSeedPoints(TArray<FVector3d> & WorldPoints,TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 385–390

```
387 Возвращает bHasBakedTransform ? CollectSeedPointsFromMeshVertices(Mesh, [&](const FVector3d& P) {return P;}, WorldPoints, WindingShellThickness) : CollectSeedPointsFromMeshVertices(Mesh, LocalToWorldFunc, WorldPoints, WindingShellThickness)
```

<a id="sym-672274"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::CollectSeedPoints::__anon577c8bf60202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 388 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::CollectSeedPoints::__anon577c8bf60202(const FVector3d& P)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [&]
388 Возвращает P
```

<a id="sym-672275"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::FastWindingNumber

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 392 · function

```
double UE::Geometry::FDynamicMeshSpatialWrapper::FastWindingNumber(const FVector3d & P,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 392–435

```
394 Если (bUseDistanceShellForWinding)
396   Если (bRequiresWindingQueryFallback)
398     Объявляет — double WindingNumber = bHasBakedTransform ? FWNTree->FastWindingNumber(P) : FWNTree->FastWindingNumber(LocalToWorldTransform.InverseTransformPosition(P));
401     Если (WindingNumber > 0.99)
403       Возвращает 1.0
407   Если (bHasBakedTransform || bHasBakedScale)
409     Объявляет — FVector3d UseP = (bHasBakedTransform) ? P : LocalToWorldTransform.InverseTransformPosition(P);
410     Объявляет — double NearestDistSqr;
411     Объявляет — int32 NearTriID = AABBTree->FindNearestTriangle(UseP, NearestDistSqr, IMeshSpatial::FQueryOptions(WindingShellThickness));
412     Если (NearTriID != IndexConstants::InvalidID)
416       Объявляет — FDistPoint3Triangle3d Query = TMeshQueries<FDynamicMesh3>::TriangleDistance(Mesh, NearTriID, UseP);
417       Если (Query.GetSquared() < WindingShellThickness * WindingShellThickness)
419         Возвращает 1.0
423   Иначе
425     Вызывает ensure(false)
427   Возвращает 0.0
429 Иначе
431   Возвращает bHasBakedTransform ? FWNTree->FastWindingNumber(P) : FWNTree->FastWindingNumber(LocalToWorldTransform.InverseTransformPosition(P))
```

<a id="sym-672276"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::RayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 438 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::RayIntersection(const FRay3d & WorldRay,const FTransformSequence3d & LocalToWorldTransform,FMeshSceneRayHit & WorldHitResultOut)
```

AST · строки 438–466

```
440 Объявляет — FRay3d UseRay = WorldRay;
441 Если (bHasBakedTransform == false)
443   Объявляет — FVector3d LocalOrigin = LocalToWorldTransform.InverseTransformPosition(WorldRay.Origin);
444   Объявляет — FVector3d LocalDir = Normalized(LocalToWorldTransform.InverseTransformPosition(WorldRay.PointAt(1.0)) - LocalOrigin);
445   Записывает в UseRay значение FRay3d(LocalOrigin, LocalDir)
448 Объявляет — double RayHitT;
448 Объявляет — int32 HitTID;
448 Объявляет — FVector3d HitBaryCoords;
449 Если (AABBTree->FindNearestHitTriangle(UseRay, RayHitT, HitTID, HitBaryCoords))
451   Записывает в WorldHitResultOut.HitMeshTriIndex значение HitTID
452   Записывает в WorldHitResultOut.HitMeshSpatialWrapper значение this
453   Если (bHasBakedTransform)
455     Записывает в WorldHitResultOut.RayDistance значение RayHitT
457   Иначе
459     Объявляет — FVector3d WorldPos = LocalToWorldTransform.TransformPosition(UseRay.PointAt(RayHitT));
460     Записывает в WorldHitResultOut.RayDistance значение WorldRay.GetParameter(WorldPos)
462   Записывает в WorldHitResultOut.HitMeshBaryCoords значение HitBaryCoords
463   Возвращает true
465 Возвращает false
```

<a id="sym-672277"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::ProcessVerticesInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 469 · function

```
bool UE::Geometry::FDynamicMeshSpatialWrapper::ProcessVerticesInWorld(TFunctionRef<bool (const FVector3d &)> ProcessFunc,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 469–495

```
471 Объявляет — bool bContinue = true;
472 Если (bHasBakedTransform)
474   Перебор — for (FVector3d P : Mesh.VerticesItr())
476     Записывает в bContinue значение ProcessFunc(P)
477     Если (!bContinue)
479       Выходит из ближайшего цикла или switch — break;
483 Иначе
485   Перебор — for (FVector3d P : Mesh.VerticesItr())
487     Записывает в bContinue значение ProcessFunc(LocalToWorldTransform.TransformPosition(P))
488     Если (!bContinue)
490       Выходит из ближайшего цикла или switch — break;
494 Возвращает bContinue
```

<a id="sym-672278"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 498 · function

```
void UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh(FDynamicMesh3 & AppendTo,const FTransformSequence3d & TransformSeq)
```

AST · строки 498–514

```
500 Объявляет — FDynamicMeshEditor Editor(&AppendTo);
501 Объявляет — FMeshIndexMappings Mappings;
502 Если (bHasBakedTransform)
504   Вызывает Editor.AppendMesh(&Mesh, Mappings, [&](int, const FVector3d& Pos) { return Pos; }, [&](int, const FVector3d& Normal) { return Normal; })
508 Иначе
510   Вызывает Editor.AppendMesh(&Mesh, Mappings, [&](int, const FVector3d& Pos) { return TransformSeq.TransformPosition(Pos); }, [&](int, const FVector3d& Normal) { return TransformSeq.TransformNormal(Normal); })
```

<a id="sym-672279"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 505 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60302(int, const FVector3d& Pos)
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — [&]
505 Возвращает Pos
```

<a id="sym-672280"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 506 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60402(int, const FVector3d& Normal)
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — [&]
506 Возвращает Normal
```

<a id="sym-672281"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 511 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60502(int, const FVector3d& Pos)
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [&]
511 Возвращает TransformSeq.TransformPosition(Pos)
```

<a id="sym-672282"></a>

## UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 512 · function

```
UE::Geometry::FDynamicMeshSpatialWrapper::AppendMesh::__anon577c8bf60602(int, const FVector3d& Normal)
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — [&]
512 Возвращает TransformSeq.TransformNormal(Normal)
```

<a id="sym-672283"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::FCompressedMeshSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 545 · function

```
UE::Geometry::FCompressedMeshSpatialWrapper::FCompressedMeshSpatialWrapper()
```

AST · строки 545–547

```
546 Пустое тело функции.
```

<a id="sym-672284"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::FCompressedMeshSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 549 · function

```
UE::Geometry::FCompressedMeshSpatialWrapper::FCompressedMeshSpatialWrapper(FDynamicMesh3 && SourceMesh)
```

AST · строки 549–552

```
551 Записывает в BuildInputMesh значение MoveTemp(SourceMesh)
```

<a id="sym-672285"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 555 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::Build(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 555–575

```
557 Вызывает ensure(BuildOptions.bEnableUVQueries == false && BuildOptions.bEnableNormalsQueries == false)
558 Вызывает ensure(BuildInputMesh.TriangleCount() > 0)
560 Объявляет — FColliderMesh::FBuildOptions ColliderBuildOptions;
561 Записывает в ColliderBuildOptions.bBuildAABBTree значение BuildOptions.bBuildSpatialDataStructures
562 Вызывает ColliderMesh.Initialize(BuildInputMesh)
563 Записывает в BuildInputMesh значение FDynamicMesh3()
565 Если (BuildOptions.bBuildSpatialDataStructures)
567   Если (bUseDistanceShellForWinding == false || bRequiresWindingQueryFallback)
569     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_WrapperBuild_DMesh_FWNTree)
570     Вызывает check( ColliderMesh.GetRawAABBTreeUnsafe() != nullptr )
571     Записывает в FWNTree значение MakeUnique<TFastWindingTree<FColliderMesh>>(ColliderMesh.GetRawAABBTreeUnsafe(), true)
574 Возвращает true
```

<a id="sym-672286"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::GetTriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 577 · function

```
int32 UE::Geometry::FCompressedMeshSpatialWrapper::GetTriangleCount() const
```

Возвращает результат ColliderMesh.TriangleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает ColliderMesh.TriangleCount()
```

<a id="sym-672287"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::IsTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 582 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::IsTriangle(int32 TriId) const
```

Возвращает результат ColliderMesh.IsTriangle с аргументами TriId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает ColliderMesh.IsTriangle(TriId)
```

<a id="sym-672288"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::GetTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 587 · function

```
FIndex3i UE::Geometry::FCompressedMeshSpatialWrapper::GetTriangle(int32 TriId) const
```

Возвращает результат ColliderMesh.GetTriangle с аргументами TriId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает ColliderMesh.GetTriangle(TriId)
```

<a id="sym-672289"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::HasNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 592 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::HasNormals() const
```

AST · строки 592–596

```
594 Вызывает check(false)
595 Возвращает false
```

<a id="sym-672290"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::HasUVs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 597 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::HasUVs(const int UVLayer=0) const
```

AST · строки 597–601

```
599 Вызывает check(false)
600 Возвращает false
```

<a id="sym-672291"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::TriBaryInterpolatePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 603 · function

```
FVector3d UE::Geometry::FCompressedMeshSpatialWrapper::TriBaryInterpolatePoint(int32 TriId,const FVector3d & BaryCoords) const
```

AST · строки 603–607

```
605 Вызывает check(false)
606 Возвращает FVector3d::Zero()
```

<a id="sym-672292"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::TriBaryInterpolateNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 608 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::TriBaryInterpolateNormal(int32 TriId,const FVector3d & BaryCoords,FVector3f & NormalOut) const
```

AST · строки 608–612

```
610 Вызывает check(false)
611 Возвращает false
```

<a id="sym-672293"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::TriBaryInterpolateUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 613 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::TriBaryInterpolateUV(const int32 TriId,const FVector3d & BaryCoords,const int UVLayer,FVector2f & UVOut) const
```

AST · строки 613–617

```
615 Вызывает check(false)
616 Возвращает false
```

<a id="sym-672294"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 619 · function

```
FAxisAlignedBox3d UE::Geometry::FCompressedMeshSpatialWrapper::GetWorldBounds(TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 619–629

```
621 Объявляет — FAxisAlignedBox3d Bounds = bHasBakedTransform ? GetTransformedVertexBounds<FColliderMesh>(ColliderMesh, [](const FVector3d& P) { return P;}) : GetTransformedVertexBounds<FColliderMesh>(ColliderMesh, LocalToWorldFunc);
624 Если (bUseDistanceShellForWinding)
626   Вызывает Bounds.Expand(WindingShellThickness)
628 Возвращает Bounds
```

<a id="sym-672295"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::GetWorldBounds::__anon577c8bf60702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 622 · function

```
UE::Geometry::FCompressedMeshSpatialWrapper::GetWorldBounds::__anon577c8bf60702(const FVector3d& P)
```

Лямбда AST · строки 622–622

```
622 Захват лямбды — []
622 Возвращает P
```

<a id="sym-672296"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::CollectSeedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 631 · function

```
void UE::Geometry::FCompressedMeshSpatialWrapper::CollectSeedPoints(TArray<FVector3d> & WorldPoints,TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 631–636

```
633 Возвращает bHasBakedTransform ? CollectSeedPointsFromMeshVertices<FColliderMesh>(ColliderMesh, [](const FVector3d& P) {return P;}, WorldPoints) : CollectSeedPointsFromMeshVertices<FColliderMesh>(ColliderMesh, LocalToWorldFunc, WorldPoints)
```

<a id="sym-672297"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::CollectSeedPoints::__anon577c8bf60802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 634 · function

```
UE::Geometry::FCompressedMeshSpatialWrapper::CollectSeedPoints::__anon577c8bf60802(const FVector3d& P)
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — []
634 Возвращает P
```

<a id="sym-672298"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::FastWindingNumber

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 638 · function

```
double UE::Geometry::FCompressedMeshSpatialWrapper::FastWindingNumber(const FVector3d & P,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 638–681

```
640 Если (bUseDistanceShellForWinding)
642   Если (bRequiresWindingQueryFallback)
644     Объявляет — double WindingNumber = bHasBakedTransform ? FWNTree->FastWindingNumber(P) : FWNTree->FastWindingNumber(LocalToWorldTransform.InverseTransformPosition(P));
647     Если (WindingNumber > 0.99)
649       Возвращает 1.0
653   Если (bHasBakedTransform || bHasBakedScale)
655     Объявляет — FVector3d UseP = (bHasBakedTransform) ? P : LocalToWorldTransform.InverseTransformPosition(P);
656     Объявляет — double NearestDistSqr;
657     Объявляет — int32 NearTriID = ColliderMesh.FindNearestTriangle(UseP, NearestDistSqr, IMeshSpatial::FQueryOptions(WindingShellThickness));
658     Если (NearTriID != IndexConstants::InvalidID)
662       Объявляет — FDistPoint3Triangle3d Query = TMeshQueries<FColliderMesh>::TriangleDistance(ColliderMesh, NearTriID, UseP);
663       Если (Query.GetSquared() < WindingShellThickness * WindingShellThickness)
665         Возвращает 1.0
669   Иначе
671     Вызывает ensure(false)
673   Возвращает 0.0
675 Иначе
677   Возвращает bHasBakedTransform ? FWNTree->FastWindingNumber(P) : FWNTree->FastWindingNumber(LocalToWorldTransform.InverseTransformPosition(P))
```

<a id="sym-672299"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::RayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 684 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::RayIntersection(const FRay3d & WorldRay,const FTransformSequence3d & LocalToWorldTransform,FMeshSceneRayHit & WorldHitResultOut)
```

AST · строки 684–712

```
686 Объявляет — FRay3d UseRay = WorldRay;
687 Если (bHasBakedTransform == false)
689   Объявляет — FVector3d LocalOrigin = LocalToWorldTransform.InverseTransformPosition(WorldRay.Origin);
690   Объявляет — FVector3d LocalDir = Normalized(LocalToWorldTransform.InverseTransformPosition(WorldRay.PointAt(1.0)) - LocalOrigin);
691   Записывает в UseRay значение FRay3d(LocalOrigin, LocalDir)
694 Объявляет — double RayHitT;
694 Объявляет — int32 HitTID;
694 Объявляет — FVector3d HitBaryCoords;
695 Если (ColliderMesh.FindNearestHitTriangle(UseRay, RayHitT, HitTID, HitBaryCoords))
697   Записывает в WorldHitResultOut.HitMeshTriIndex значение HitTID
698   Записывает в WorldHitResultOut.HitMeshSpatialWrapper значение this
699   Если (bHasBakedTransform)
701     Записывает в WorldHitResultOut.RayDistance значение RayHitT
703   Иначе
705     Объявляет — FVector3d WorldPos = LocalToWorldTransform.TransformPosition(UseRay.PointAt(RayHitT));
706     Записывает в WorldHitResultOut.RayDistance значение WorldRay.GetParameter(WorldPos)
708   Записывает в WorldHitResultOut.HitMeshBaryCoords значение HitBaryCoords
709   Возвращает true
711 Возвращает false
```

<a id="sym-672300"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::ProcessVerticesInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 715 · function

```
bool UE::Geometry::FCompressedMeshSpatialWrapper::ProcessVerticesInWorld(TFunctionRef<bool (const FVector3d &)> ProcessFunc,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 715–741

```
717 Объявляет — bool bContinue = true;
718 Если (bHasBakedTransform)
720   Цикл — for ( int32 k = 0; k < ColliderMesh.VertexCount(); ++k)
722     Записывает в bContinue значение ProcessFunc(ColliderMesh.GetVertex(k))
723     Если (!bContinue)
725       Выходит из ближайшего цикла или switch — break;
729 Иначе
731   Цикл — for ( int32 k = 0; k < ColliderMesh.VertexCount(); ++k )
733     Записывает в bContinue значение ProcessFunc( LocalToWorldTransform.TransformPosition(ColliderMesh.GetVertex(k)) )
734     Если (!bContinue)
736       Выходит из ближайшего цикла или switch — break;
740 Возвращает bContinue
```

<a id="sym-672301"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::AppendMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 744 · function

```
void UE::Geometry::FCompressedMeshSpatialWrapper::AppendMesh(FDynamicMesh3 & AppendTo,const FTransformSequence3d & TransformSeq)
```

AST · строки 744–761

```
747 Объявляет — TMeshWrapperAdapterd<FColliderMesh> AdapterWrapper(&ColliderMesh);
749 Объявляет — FDynamicMeshEditor Editor(&AppendTo);
750 Объявляет — FMeshIndexMappings Mappings;
751 Если (bHasBakedTransform)
753   Вызывает Editor.AppendMesh(&AdapterWrapper, Mappings, [](int, const FVector3d& Pos) { return Pos; })
756 Иначе
758   Вызывает Editor.AppendMesh(&AdapterWrapper, Mappings, [&](int, const FVector3d& Pos) { return TransformSeq.TransformPosition(Pos); })
```

<a id="sym-672302"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::AppendMesh::__anon577c8bf60902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 754 · function

```
UE::Geometry::FCompressedMeshSpatialWrapper::AppendMesh::__anon577c8bf60902(int, const FVector3d& Pos)
```

Лямбда AST · строки 754–754

```
754 Захват лямбды — []
754 Возвращает Pos
```

<a id="sym-672303"></a>

## UE::Geometry::FCompressedMeshSpatialWrapper::AppendMesh::__anon577c8bf60a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 759 · function

```
UE::Geometry::FCompressedMeshSpatialWrapper::AppendMesh::__anon577c8bf60a02(int, const FVector3d& Pos)
```

Лямбда AST · строки 759–759

```
759 Захват лямбды — [&]
759 Возвращает TransformSeq.TransformPosition(Pos)
```

<a id="sym-672304"></a>

## UE::Geometry::GetStaticMeshMaterialIndexFromSlotName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 773 · function

```
int32 UE::Geometry::GetStaticMeshMaterialIndexFromSlotName(UStaticMesh * StaticMesh,FName MaterialSlotName,bool bFallbackToSlot0OnFailure)
```

AST · строки 773–799

```
775 Объявляет — const TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
776 Объявляет — int32 NumMaterials = StaticMaterials.Num();
779 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
781   Объявляет — const FStaticMaterial& StaticMaterial = StaticMaterials[MaterialIndex];
782   Если (StaticMaterial.MaterialSlotName == MaterialSlotName)
784     Возвращает MaterialIndex
789 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
791   Объявляет — const FStaticMaterial& StaticMaterial = StaticMaterials[MaterialIndex];
792   Если (StaticMaterial.ImportedMaterialSlotName == MaterialSlotName)
794     Возвращает MaterialIndex
798 Возвращает (bFallbackToSlot0OnFailure && NumMaterials > 0) ? 0 : INDEX_NONE
```

<a id="sym-672305"></a>

## UE::Geometry::GetStaticMeshMaterialFromSlotName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 803 · function

```
UMaterialInterface * UE::Geometry::GetStaticMeshMaterialFromSlotName(UStaticMesh * StaticMesh,FName MaterialSlotName,bool bFallbackToSlot0OnFailure)
```

AST · строки 803–815

```
805 Объявляет — int32 MaterialIndex = GetStaticMeshMaterialIndexFromSlotName(StaticMesh, MaterialSlotName, bFallbackToSlot0OnFailure);
806 Если (MaterialIndex > INDEX_NONE)
808   Объявляет — UMaterialInterface* MaterialInterface = StaticMesh->GetMaterial(MaterialIndex);
809   Возвращает (MaterialInterface != nullptr) ? MaterialInterface : UMaterial::GetDefaultMaterial(MD_Surface)
811 Иначе
813   Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-672306"></a>

## UE::Geometry::FMeshDescriptionTriangleMeshSurfaceAdapter::FMeshDescriptionTriangleMeshSurfaceAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 827 · function

```
UE::Geometry::FMeshDescriptionTriangleMeshSurfaceAdapter::FMeshDescriptionTriangleMeshSurfaceAdapter(const FMeshDescription * MeshIn,UStaticMesh * StaticMeshIn,bool bOnlySurfaceMaterials)
```

AST · строки 827–859

```
828 Инициализирует — : FMeshDescriptionTriangleMeshAdapter(MeshIn) , NumValidTriangles(0) , bHasInvalidPolyGroup(false)
832 Объявляет — FStaticMeshConstAttributes MeshDescriptionAttributes(*MeshIn);
833 Объявляет — TPolygonGroupAttributesConstRef<FName> MaterialSlotNames = MeshDescriptionAttributes.GetPolygonGroupMaterialSlotNames();
835 Если (bOnlySurfaceMaterials)
837   Перебор — for (FPolygonGroupID PolygonGroupID : MeshIn->PolygonGroups().GetElementIDs())
841     Объявляет — FName MaterialSlotName = MaterialSlotNames[PolygonGroupID];
842     Объявляет — int32 MaterialIndex = GetStaticMeshMaterialIndexFromSlotName(StaticMeshIn, MaterialSlotName, true);
844     Объявляет — UMaterialInterface* MaterialInterface = GetStaticMeshMaterialFromSlotName(StaticMeshIn, MaterialSlotName, true);
845     Объявляет — const UMaterial* Material = MaterialInterface != nullptr ? MaterialInterface->GetMaterial_Concurrent() : nullptr;
847     Объявляет — bool bValidPolyGroup = Material != nullptr && Material->MaterialDomain == EMaterialDomain::MD_Surface;
848     Если (bValidPolyGroup)
850       Вызывает ValidPolyGroups.Add(PolygonGroupID)
851       Обновляет NumValidTriangles операцией += с MeshIn->GetNumPolygonGroupTriangles(PolygonGroupID)
853     Иначе
855       Записывает в bHasInvalidPolyGroup значение true
```

<a id="sym-672307"></a>

## UE::Geometry::FMeshDescriptionTriangleMeshSurfaceAdapter::IsTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 861 · function

```
bool UE::Geometry::FMeshDescriptionTriangleMeshSurfaceAdapter::IsTriangle(int32 TID) const
```

AST · строки 861–864

```
863 Возвращает bHasInvalidPolyGroup ? ValidPolyGroups.Contains(Mesh->GetTrianglePolygonGroup(TID)) : FMeshDescriptionTriangleMeshAdapter::IsTriangle(TID)
```

<a id="sym-672308"></a>

## UE::Geometry::FMeshDescriptionTriangleMeshSurfaceAdapter::TriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 866 · function

```
int32 UE::Geometry::FMeshDescriptionTriangleMeshSurfaceAdapter::TriangleCount() const
```

AST · строки 866–869

```
868 Возвращает bHasInvalidPolyGroup ? NumValidTriangles : FMeshDescriptionTriangleMeshAdapter::TriangleCount()
```

<a id="sym-672309"></a>

## UE::Geometry::FStaticMeshLODResourcesMeshSurfaceAdapter::FStaticMeshLODResourcesMeshSurfaceAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 883 · function

```
UE::Geometry::FStaticMeshLODResourcesMeshSurfaceAdapter::FStaticMeshLODResourcesMeshSurfaceAdapter(const FStaticMeshLODResources * MeshIn,UStaticMesh * StaticMeshIn,bool bOnlySurfaceMaterials)
```

AST · строки 883–911

```
885 Записывает в this->Mesh значение MeshIn
886 Записывает в this->NumTriangles значение 0
888 Вызывает TriangleOffsetArray.Reserve(MeshIn->Sections.Num() + 1)
889 Вызывает ValidSections.Reserve(MeshIn->Sections.Num())
891 Перебор — for (const FStaticMeshSection& Section : MeshIn->Sections)
893   Объявляет — auto IsValidMaterial = [StaticMeshIn, Section]() { UMaterialInterface* MaterialInterface = StaticMeshIn->GetMaterial(Section.MaterialIndex); const UMaterial* Material = MaterialInterface != nullptr ? MaterialInterface->GetMaterial_Concurrent() : nullptr; return Material != nullptr && Material->MaterialDomain == EMaterialDomain::MD_Surface; };
901   Объявляет — bool bIsValidMaterial = bOnlySurfaceMaterials ? IsValidMaterial() : true;
902   Если (bIsValidMaterial)
904     Вызывает TriangleOffsetArray.Add(NumTriangles)
905     Обновляет NumTriangles операцией += с Section.NumTriangles
906     Вызывает ValidSections.Add(&Section)
910 Вызывает TriangleOffsetArray.Add(NumTriangles)
```

<a id="sym-672310"></a>

## UE::Geometry::FStaticMeshLODResourcesMeshSurfaceAdapter::FStaticMeshLODResourcesMeshSurfaceAdapter::__anon577c8bf60b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 894 · function

```
UE::Geometry::FStaticMeshLODResourcesMeshSurfaceAdapter::FStaticMeshLODResourcesMeshSurfaceAdapter::__anon577c8bf60b02()
```

Лямбда AST · строки 894–899

```
893 Захват лямбды — [StaticMeshIn, Section]
895 Объявляет — UMaterialInterface* MaterialInterface = StaticMeshIn->GetMaterial(Section.MaterialIndex);
896 Объявляет — const UMaterial* Material = MaterialInterface != nullptr ? MaterialInterface->GetMaterial_Concurrent() : nullptr;
898 Возвращает Material != nullptr && Material->MaterialDomain == EMaterialDomain::MD_Surface
```

<a id="sym-672311"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::MakeMeshAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 938 · prototype

```
TUniquePtr<MeshAdapterType> UE::Geometry::TStaticMeshSpatialWrapperBase::MakeMeshAdapter(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

Явное объявление · строки 938–938

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-672312"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 940 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::Build(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 940–963

```
942 Вызывает check(StaticMesh)
944 Записывает в Adapter значение MakeMeshAdapter(BuildOptions)
945 Если (!Adapter)
947   Возвращает false
950 Если (BuildOptions.bBuildSpatialDataStructures)
953   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_WrapperBuild_StaticMesh_AABBTree)
954   Записывает в AABBTree значение MakeUnique<TMeshAABBTree3<MeshAdapterType>>(Adapter.Get(), true)
957   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_WrapperBuild_StaticMesh_FWNTree)
958   Записывает в FWNTree значение MakeUnique<TFastWindingTree<MeshAdapterType>>(AABBTree.Get(), true)
962 Возвращает true
```

<a id="sym-672313"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::GetTriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 965 · function

```
int32 UE::Geometry::TStaticMeshSpatialWrapperBase::GetTriangleCount() const
```

AST · строки 965–968

```
967 Возвращает Adapter ? Adapter->TriangleCount() : 0
```

<a id="sym-672314"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::IsTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 970 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::IsTriangle(int32 TriId) const
```

AST · строки 970–973

```
972 Возвращает Adapter ? Adapter->IsTriangle(TriId) : false
```

<a id="sym-672315"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::GetTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 975 · function

```
FIndex3i UE::Geometry::TStaticMeshSpatialWrapperBase::GetTriangle(int32 TriId) const
```

AST · строки 975–978

```
977 Возвращает Adapter ? Adapter->GetTriangle(TriId) : FIndex3i::Invalid()
```

<a id="sym-672316"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::HasNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 980 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::HasNormals() const
```

AST · строки 980–983

```
982 Возвращает Adapter ? Adapter->HasNormals() : false
```

<a id="sym-672317"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::HasUVs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 985 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::HasUVs(const int UVLayer=0) const
```

AST · строки 985–988

```
987 Возвращает Adapter ? Adapter->HasUVs(UVLayer) : false
```

<a id="sym-672318"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::TriBaryInterpolatePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 990 · function

```
FVector3d UE::Geometry::TStaticMeshSpatialWrapperBase::TriBaryInterpolatePoint(int32 TriId,const FVector3d & BaryCoords) const
```

AST · строки 990–999

```
992 Если (Adapter)
994   Объявляет — FVector3d P0, P1, P2;
995   Вызывает Adapter->GetTriVertices(TriId, P0, P1, P2)
996   Возвращает BaryCoords[0] * P0 + BaryCoords[1] * P1 + BaryCoords[2] * P2
998 Возвращает FVector3d::Zero()
```

<a id="sym-672319"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::TriBaryInterpolateNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1001 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::TriBaryInterpolateNormal(int32 TriId,const FVector3d & BaryCoords,FVector3f & NormalOut) const
```

AST · строки 1001–1013

```
1003 Если (Adapter && Adapter->HasNormals())
1005   Объявляет — FIndex3i VertIds = Adapter->GetTriangle(TriId);
1007   Объявляет — FVector3f N0, N1, N2;
1008   Вызывает Adapter->GetTriNormals(TriId, N0, N1, N2)
1009   Записывает в NormalOut значение (float) BaryCoords[0] * N0 + (float) BaryCoords[1] * N1 + (float) BaryCoords[2] * N2
1010   Возвращает true
1012 Возвращает false
```

<a id="sym-672320"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::TriBaryInterpolateUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1015 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::TriBaryInterpolateUV(const int32 TriId,const FVector3d & BaryCoords,const int UVLayer,FVector2f & UVOut) const
```

AST · строки 1015–1025

```
1017 Если (Adapter && Adapter->HasUVs(UVLayer))
1019   Объявляет — FVector2f UV0, UV1, UV2;
1020   Вызывает Adapter->GetTriUVs(TriId, UVLayer, UV0, UV1, UV2)
1021   Записывает в UVOut значение (float) BaryCoords[0] * UV0 + (float) BaryCoords[1] * UV1 + (float) BaryCoords[2] * UV2
1022   Возвращает true
1024 Возвращает false
```

<a id="sym-672321"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1027 · function

```
FAxisAlignedBox3d UE::Geometry::TStaticMeshSpatialWrapperBase::GetWorldBounds(TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 1027–1031

```
1029 Если (!Adapter)
1029   Возвращает FAxisAlignedBox3d::Empty()
1030 Возвращает GetTransformedVertexBounds<MeshAdapterType>(*Adapter, LocalToWorldFunc)
```

<a id="sym-672322"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::CollectSeedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1033 · function

```
void UE::Geometry::TStaticMeshSpatialWrapperBase::CollectSeedPoints(TArray<FVector3d> & WorldPoints,TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 1033–1037

```
1035 Если (!Adapter)
1035   Завершает вызов без значения
1036 Вызывает CollectSeedPointsFromMeshVertices<MeshAdapterType>(*Adapter, LocalToWorldFunc, WorldPoints)
```

<a id="sym-672323"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::FastWindingNumber

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1039 · function

```
double UE::Geometry::TStaticMeshSpatialWrapperBase::FastWindingNumber(const FVector3d & P,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 1039–1042

```
1041 Возвращает (Adapter) ? FWNTree->FastWindingNumber(LocalToWorldTransform.InverseTransformPosition(P)) : 0.0
```

<a id="sym-672324"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::RayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1044 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::RayIntersection(const FRay3d & WorldRay,const FTransformSequence3d & LocalToWorldTransform,FMeshSceneRayHit & WorldHitResultOut)
```

AST · строки 1044–1061

```
1046 Объявляет — FVector3d LocalOrigin = LocalToWorldTransform.InverseTransformPosition(WorldRay.Origin);
1047 Объявляет — FVector3d LocalDir = Normalized(LocalToWorldTransform.InverseTransformPosition(WorldRay.PointAt(1.0)) - LocalOrigin);
1048 Объявляет — FRay3d LocalRay(LocalOrigin, LocalDir);
1050 Объявляет — double LocalHitT;
1050 Объявляет — int32 HitTID;
1050 Объявляет — FVector3d HitBaryCoords;
1051 Если (AABBTree->FindNearestHitTriangle(LocalRay, LocalHitT, HitTID, HitBaryCoords))
1053   Записывает в WorldHitResultOut.HitMeshTriIndex значение HitTID
1054   Записывает в WorldHitResultOut.HitMeshSpatialWrapper значение this
1055   Объявляет — FVector3d WorldPos = LocalToWorldTransform.TransformPosition(LocalRay.PointAt(LocalHitT));
1056   Записывает в WorldHitResultOut.RayDistance значение WorldRay.GetParameter(WorldPos)
1057   Записывает в WorldHitResultOut.HitMeshBaryCoords значение HitBaryCoords
1058   Возвращает true
1060 Возвращает false
```

<a id="sym-672325"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::ProcessVerticesInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1064 · function

```
bool UE::Geometry::TStaticMeshSpatialWrapperBase::ProcessVerticesInWorld(TFunctionRef<bool (const FVector3d &)> ProcessFunc,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 1064–1076

```
1066 Объявляет — bool bContinue = true;
1067 Объявляет — int32 NumVertices = (Adapter) ? Adapter->VertexCount() : 0;
1068 Цикл — for (int32 vi = 0; vi < NumVertices && bContinue; ++vi)
1070   Если (Adapter->IsVertex(vi))
1072     Записывает в bContinue значение ProcessFunc(LocalToWorldTransform.TransformPosition(Adapter->GetVertex(vi)))
1075 Возвращает bContinue
```

<a id="sym-672326"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::AppendMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1078 · function

```
void UE::Geometry::TStaticMeshSpatialWrapperBase::AppendMesh(FDynamicMesh3 & AppendTo,const FTransformSequence3d & TransformSeq)
```

AST · строки 1078–1106

```
1080 Если (!Adapter)
1080   Завершает вызов без значения
1100 Объявляет — FDynamicMeshEditor Editor(&AppendTo);
1101 Объявляет — FMeshIndexMappings Mappings;
1103 Объявляет — TMeshWrapperAdapterd<MeshAdapterType> AdapterWrapper(Adapter.Get());
1104 Вызывает Editor.AppendMesh(&AdapterWrapper, Mappings, [&](int, const FVector3d& Pos) { return TransformSeq.TransformPosition(Pos); })
```

<a id="sym-672327"></a>

## UE::Geometry::TStaticMeshSpatialWrapperBase::AppendMesh::__anon577c8bf60c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1105 · function

```
UE::Geometry::TStaticMeshSpatialWrapperBase::AppendMesh::__anon577c8bf60c02(int, const FVector3d& Pos)
```

Лямбда AST · строки 1105–1105

```
1105 Захват лямбды — [&]
1105 Возвращает TransformSeq.TransformPosition(Pos)
```

<a id="sym-672328"></a>

## UE::Geometry::FStaticMeshSourceDataSpatialWrapper::~FStaticMeshSourceDataSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1117 · function

```
UE::Geometry::FStaticMeshSourceDataSpatialWrapper::~FStaticMeshSourceDataSpatialWrapper()
```

AST · строки 1117–1127

```
1119 Ветка препроцессора — #if WITH_EDITOR
1121   Если (CachedSourceMeshDescription != nullptr)
1123     Записывает в CachedSourceMeshDescription значение nullptr
1124     Вызывает StaticMesh->ClearMeshDescriptions()
```

<a id="sym-672329"></a>

## UE::Geometry::FStaticMeshSourceDataSpatialWrapper::MakeMeshAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1130 · function

```
TUniquePtr<FMeshDescriptionTriangleMeshSurfaceAdapter> UE::Geometry::FStaticMeshSourceDataSpatialWrapper::MakeMeshAdapter(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 1130–1144

```
1132 Ветка препроцессора — #if WITH_EDITOR
1133   Записывает в CachedSourceMeshDescription значение StaticMesh->GetMeshDescription(LODIndex)
1134   Объявляет — TUniquePtr<FMeshDescriptionTriangleMeshSurfaceAdapter> SurfaceAdapter = MakeUnique<FMeshDescriptionTriangleMeshSurfaceAdapter>(CachedSourceMeshDescription, StaticMesh, BuildOptions.bOnlySurfaceMaterials);
1135   Объявляет — const FMeshBuildSettings& LODBuildSettings = StaticMesh->GetSourceModel(LODIndex).BuildSettings;
1136   Вызывает SurfaceAdapter->SetBuildScale(LODBuildSettings.BuildScale3D, false)
1137   Возвращает SurfaceAdapter
1138   Ветка препроцессора — #else
1141     Вызывает check(false)
1142     Возвращает nullptr
```

<a id="sym-672330"></a>

## UE::Geometry::FStaticMeshRenderDataSpatialWrapper::MakeMeshAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1152 · function

```
TUniquePtr<FStaticMeshLODResourcesMeshSurfaceAdapter> UE::Geometry::FStaticMeshRenderDataSpatialWrapper::MakeMeshAdapter(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 1152–1155

```
1154 Возвращает MakeUnique<FStaticMeshLODResourcesMeshSurfaceAdapter>(StaticMesh->GetRenderData()->GetCurrentFirstLOD(0), StaticMesh, BuildOptions.bOnlySurfaceMaterials)
```

<a id="sym-672331"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetIntermediateWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1176 · function

```
TUniquePtr<TStaticMeshSpatialWrapperBase<FMeshDescriptionTriangleMeshSurfaceAdapter>> UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetIntermediateWrapper()
```

AST · строки 1176–1182

```
1178 Объявляет — TUniquePtr<FStaticMeshSourceDataSpatialWrapper> TempWrapper = MakeUnique<FStaticMeshSourceDataSpatialWrapper>();
1179 Записывает в TempWrapper->SourceContainer значение SourceContainer
1180 Записывает в TempWrapper->StaticMesh значение StaticMesh
1181 Возвращает TempWrapper
```

<a id="sym-672332"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1184 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::Build(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 1184–1221

```
1187 Если (ColliderMesh.TriangleCount() == 0)
1189   Объявляет — TUniquePtr<TStaticMeshSpatialWrapperBase<FMeshDescriptionTriangleMeshSurfaceAdapter>> TempWrapper = GetIntermediateWrapper();
1191   Объявляет — FMeshSceneAdapterBuildOptions TempBuildOptions;
1192   Записывает в TempBuildOptions.bBuildSpatialDataStructures значение false
1193   Вызывает TempWrapper->Build(TempBuildOptions)
1195   Объявляет — FDynamicMesh3 TempMesh(EMeshComponents::None);
1196   Вызывает TempWrapper->AppendMesh(TempMesh, FTransformSequence3d())
1198   Ветка препроцессора — #if WITH_EDITOR
1200     Вызывает StaticMesh->ClearMeshDescriptions()
1203   Объявляет — FColliderMesh::FBuildOptions ColliderBuildOptions;
1204   Записывает в ColliderBuildOptions.bBuildAABBTree значение false
1205   Вызывает ColliderMesh.Initialize(TempMesh, ColliderBuildOptions)
1208 Если (BuildOptions.bBuildSpatialDataStructures)
1211   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_WrapperBuild_StaticMeshCompressed_AABBTree)
1212   Записывает в AABBTree значение MakeUnique<TMeshAABBTree3<FColliderMesh>>(&ColliderMesh, true)
1215   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_WrapperBuild_StaticMeshCompressed_FWNTree)
1216   Записывает в FWNTree значение MakeUnique<TFastWindingTree<FColliderMesh>>(AABBTree.Get(), true)
1220 Возвращает true
```

<a id="sym-672333"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetTriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1223 · function

```
int32 UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetTriangleCount() const
```

Возвращает результат ColliderMesh.TriangleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1223–1226

```
1225 Возвращает ColliderMesh.TriangleCount()
```

<a id="sym-672334"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::IsTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1228 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::IsTriangle(int32 TriId) const
```

Возвращает результат ColliderMesh.IsTriangle с аргументами TriId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1231

```
1230 Возвращает ColliderMesh.IsTriangle(TriId)
```

<a id="sym-672335"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1233 · function

```
FIndex3i UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetTriangle(int32 TriId) const
```

Возвращает результат ColliderMesh.GetTriangle с аргументами TriId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1236

```
1235 Возвращает ColliderMesh.GetTriangle(TriId)
```

<a id="sym-672336"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::HasNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1238 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::HasNormals() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1238–1238

```
1238 Возвращает false
```

<a id="sym-672337"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::HasUVs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1239 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::HasUVs(const int UVLayer=0) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1239–1239

```
1239 Возвращает false
```

<a id="sym-672338"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::TriBaryInterpolatePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1240 · function

```
FVector3d UE::Geometry::FCompressedStaticMeshSpatialWrapper::TriBaryInterpolatePoint(int32 TriId,const FVector3d & BaryCoords) const
```

AST · строки 1240–1240

```
1240 Вызывает check(false)
1240 Возвращает FVector3d::Zero()
```

<a id="sym-672339"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::TriBaryInterpolateNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1241 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::TriBaryInterpolateNormal(int32 TriId,const FVector3d & BaryCoords,FVector3f & NormalOut) const
```

AST · строки 1241–1241

```
1241 Вызывает check(false)
1241 Возвращает false
```

<a id="sym-672340"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::TriBaryInterpolateUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1242 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::TriBaryInterpolateUV(const int32 TriId,const FVector3d & BaryCoords,const int UVLayer,FVector2f & UVOut) const
```

AST · строки 1242–1242

```
1242 Вызывает check(false)
1242 Возвращает false
```

<a id="sym-672341"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1244 · function

```
FAxisAlignedBox3d UE::Geometry::FCompressedStaticMeshSpatialWrapper::GetWorldBounds(TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 1244–1247

```
1246 Возвращает GetTransformedVertexBounds<FColliderMesh>(ColliderMesh, LocalToWorldFunc)
```

<a id="sym-672342"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::CollectSeedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1249 · function

```
void UE::Geometry::FCompressedStaticMeshSpatialWrapper::CollectSeedPoints(TArray<FVector3d> & WorldPoints,TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

AST · строки 1249–1252

```
1251 Вызывает CollectSeedPointsFromMeshVertices<FColliderMesh>(ColliderMesh, LocalToWorldFunc, WorldPoints)
```

<a id="sym-672343"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::FastWindingNumber

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1254 · function

```
double UE::Geometry::FCompressedStaticMeshSpatialWrapper::FastWindingNumber(const FVector3d & P,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 1254–1257

```
1256 Возвращает FWNTree->FastWindingNumber(LocalToWorldTransform.InverseTransformPosition(P))
```

<a id="sym-672344"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::RayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1259 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::RayIntersection(const FRay3d & WorldRay,const FTransformSequence3d & LocalToWorldTransform,FMeshSceneRayHit & WorldHitResultOut)
```

AST · строки 1259–1276

```
1261 Объявляет — FVector3d LocalOrigin = LocalToWorldTransform.InverseTransformPosition(WorldRay.Origin);
1262 Объявляет — FVector3d LocalDir = Normalized(LocalToWorldTransform.InverseTransformPosition(WorldRay.PointAt(1.0)) - LocalOrigin);
1263 Объявляет — FRay3d LocalRay(LocalOrigin, LocalDir);
1265 Объявляет — double LocalHitT;
1265 Объявляет — int32 HitTID;
1265 Объявляет — FVector3d HitBaryCoords;
1266 Если (AABBTree->FindNearestHitTriangle(LocalRay, LocalHitT, HitTID, HitBaryCoords))
1268   Записывает в WorldHitResultOut.HitMeshTriIndex значение HitTID
1269   Записывает в WorldHitResultOut.HitMeshSpatialWrapper значение this
1270   Объявляет — FVector3d WorldPos = LocalToWorldTransform.TransformPosition(LocalRay.PointAt(LocalHitT));
1271   Записывает в WorldHitResultOut.RayDistance значение WorldRay.GetParameter(WorldPos)
1272   Записывает в WorldHitResultOut.HitMeshBaryCoords значение HitBaryCoords
1273   Возвращает true
1275 Возвращает false
```

<a id="sym-672345"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::ProcessVerticesInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1279 · function

```
bool UE::Geometry::FCompressedStaticMeshSpatialWrapper::ProcessVerticesInWorld(TFunctionRef<bool (const FVector3d &)> ProcessFunc,const FTransformSequence3d & LocalToWorldTransform)
```

AST · строки 1279–1291

```
1281 Объявляет — bool bContinue = true;
1282 Объявляет — int32 NumVertices = ColliderMesh.VertexCount();
1283 Цикл — for (int32 vi = 0; vi < NumVertices && bContinue; ++vi)
1285   Если (ColliderMesh.IsVertex(vi))
1287     Записывает в bContinue значение ProcessFunc(LocalToWorldTransform.TransformPosition(ColliderMesh.GetVertex(vi)))
1290 Возвращает bContinue
```

<a id="sym-672346"></a>

## UE::Geometry::FCompressedStaticMeshSpatialWrapper::AppendMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1293 · function

```
void UE::Geometry::FCompressedStaticMeshSpatialWrapper::AppendMesh(FDynamicMesh3 & AppendTo,const FTransformSequence3d & TransformSeq)
```

AST · строки 1293–1306

```
1295 Объявляет — TArray<int32> NewVertIDs;
1296 Вызывает NewVertIDs.SetNum(ColliderMesh.VertexCount())
1297 Цикл — for (int32 k = 0; k < ColliderMesh.VertexCount(); ++k)
1299   Записывает в NewVertIDs[k] значение AppendTo.AppendVertex(ColliderMesh.GetVertex(k))
1301 Цикл — for (int32 k = 0; k < ColliderMesh.TriangleCount(); ++k)
1303   Объявляет — FIndex3i Tri = ColliderMesh.GetTriangle(k);
1304   Вызывает AppendTo.AppendTriangle(NewVertIDs[Tri.A], NewVertIDs[Tri.B], NewVertIDs[Tri.C])
```

<a id="sym-672347"></a>

## UE::Geometry::FSplineStaticMeshSpatialWrapperBase::InitializeSourceMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1317 · prototype

```
void UE::Geometry::FSplineStaticMeshSpatialWrapperBase::InitializeSourceMeshDescription()
```

Явное объявление · строки 1317–1317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-672348"></a>

## UE::Geometry::FSplineStaticMeshSpatialWrapperBase::MakeMeshAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1319 · function

```
TUniquePtr<FMeshDescriptionTriangleMeshSurfaceAdapter> UE::Geometry::FSplineStaticMeshSpatialWrapperBase::MakeMeshAdapter(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 1319–1335

```
1321 Ветка препроцессора — #if WITH_EDITOR
1322   Вызывает InitializeSourceMeshDescription()
1323   Вызывает SplineMeshComponent->PropagateSplineDeformationToMesh(DeformedSourceMeshDescription)
1325   Объявляет — TUniquePtr<FMeshDescriptionTriangleMeshSurfaceAdapter> SurfaceAdapter = MakeUnique<FMeshDescriptionTriangleMeshSurfaceAdapter>(&DeformedSourceMeshDescription, StaticMesh, BuildOptions.bOnlySurfaceMaterials);
1326   Объявляет — const FMeshBuildSettings& LODBuildSettings = StaticMesh->GetSourceModel(LODIndex).BuildSettings;
1327   Вызывает SurfaceAdapter->SetBuildScale(LODBuildSettings.BuildScale3D, false)
1328   Возвращает SurfaceAdapter
1329   Ветка препроцессора — #else
1332     Вызывает check(false)
1333     Возвращает nullptr
```

<a id="sym-672349"></a>

## UE::Geometry::FSplineStaticMeshSourceDataSpatialWrapper::InitializeSourceMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1341 · function

```
void UE::Geometry::FSplineStaticMeshSourceDataSpatialWrapper::InitializeSourceMeshDescription()
```

AST · строки 1341–1346

```
1343 Ветка препроцессора — #if WITH_EDITOR
1344   Вызывает StaticMesh->CloneMeshDescription(LODIndex, DeformedSourceMeshDescription)
```

<a id="sym-672350"></a>

## UE::Geometry::FSplineStaticMeshRenderDataSpatialWrapper::InitializeSourceMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1352 · function

```
void UE::Geometry::FSplineStaticMeshRenderDataSpatialWrapper::InitializeSourceMeshDescription()
```

AST · строки 1352–1360

```
1354 Ветка препроцессора — #if WITH_EDITOR
1355   Если (const FStaticMeshLODResources* LODResource = StaticMesh->GetRenderData()->GetCurrentFirstLOD(0))
1357     Вызывает StaticMesh->ExportStaticMeshLOD(*LODResource, DeformedSourceMeshDescription)
```

<a id="sym-672351"></a>

## UE::Geometry::FCompressedSplineStaticMeshSpatialWrapper::GetIntermediateWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1369 · function

```
TUniquePtr<TStaticMeshSpatialWrapperBase<FMeshDescriptionTriangleMeshSurfaceAdapter>> UE::Geometry::FCompressedSplineStaticMeshSpatialWrapper::GetIntermediateWrapper()
```

AST · строки 1369–1376

```
1371 Объявляет — TUniquePtr<FSplineStaticMeshSourceDataSpatialWrapper> TempWrapper = MakeUnique<FSplineStaticMeshSourceDataSpatialWrapper>();
1372 Записывает в TempWrapper->SourceContainer значение SourceContainer
1373 Записывает в TempWrapper->StaticMesh значение StaticMesh
1374 Записывает в TempWrapper->SplineMeshComponent значение SplineMeshComponent
1375 Возвращает TempWrapper
```

<a id="sym-672352"></a>

## UE::Geometry::SpatialWrapperFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1380 · function

```
TUniquePtr<IMeshSpatialWrapper> UE::Geometry::SpatialWrapperFactory(const FMeshTypeContainer & MeshContainer,const TArray<FActorChildMesh * > & ParentMeshes,const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST · строки 1380–1449

```
1382 Если (MeshContainer.MeshType == ESceneMeshType::StaticMeshAsset)
1384   Объявляет — UStaticMesh* StaticMesh = MeshContainer.GetStaticMesh();
1385   Если (ensure(StaticMesh != nullptr))
1387     Ветка препроцессора — #if WITH_EDITOR
1388       Объявляет — bool bUseRenderMeshes = BuildOptions.bIgnoreStaticMeshSourceData || StaticMesh->GetOutermost()->bIsCookedForEditor;
1389       Обновляет bUseRenderMeshes операцией &= с StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->GetCurrentFirstLOD(0)
1390       Ветка препроцессора — #else
1391         Объявляет — bool bUseRenderMeshes = true;
1393     Объявляет — const bool bIsSplineMesh = (ParentMeshes.Num() == 1 && ParentMeshes[0]->ComponentType == EActorMeshComponentType::SplineStaticMesh);
1394     Если (bIsSplineMesh)
1396       Если (bUseRenderMeshes)
1398         Объявляет — TUniquePtr<FSplineStaticMeshRenderDataSpatialWrapper> SplineSMWrapper = MakeUnique<FSplineStaticMeshRenderDataSpatialWrapper>();
1399         Записывает в SplineSMWrapper->SourceContainer значение MeshContainer
1400         Записывает в SplineSMWrapper->StaticMesh значение StaticMesh
1401         Записывает в SplineSMWrapper->SplineMeshComponent значение Cast<USplineMeshComponent>(ParentMeshes[0]->SourceComponent)
1402         Возвращает SplineSMWrapper
1404       Иначе
1404         Если (BuildOptions.bEnableUVQueries == false && BuildOptions.bEnableNormalsQueries == false)
1406           Объявляет — TUniquePtr<FCompressedSplineStaticMeshSpatialWrapper> SplineSMWrapper = MakeUnique<FCompressedSplineStaticMeshSpatialWrapper>();
1407           Записывает в SplineSMWrapper->SourceContainer значение MeshContainer
1408           Записывает в SplineSMWrapper->StaticMesh значение StaticMesh
1409           Записывает в SplineSMWrapper->SplineMeshComponent значение Cast<USplineMeshComponent>(ParentMeshes[0]->SourceComponent)
1410           Возвращает SplineSMWrapper
1412         Иначе
1414           Объявляет — TUniquePtr<FSplineStaticMeshSourceDataSpatialWrapper> SplineSMWrapper = MakeUnique<FSplineStaticMeshSourceDataSpatialWrapper>();
1415           Записывает в SplineSMWrapper->SourceContainer значение MeshContainer
1416           Записывает в SplineSMWrapper->StaticMesh значение StaticMesh
1417           Записывает в SplineSMWrapper->SplineMeshComponent значение Cast<USplineMeshComponent>(ParentMeshes[0]->SourceComponent)
1418           Возвращает SplineSMWrapper
1421     Иначе
1423       Если (bUseRenderMeshes)
1425         Объявляет — TUniquePtr<FStaticMeshRenderDataSpatialWrapper> SMWrapper = MakeUnique<FStaticMeshRenderDataSpatialWrapper>();
1426         Записывает в SMWrapper->SourceContainer значение MeshContainer
1427         Записывает в SMWrapper->StaticMesh значение StaticMesh
1428         Возвращает SMWrapper
1430       Иначе
1430         Если (BuildOptions.bEnableUVQueries == false && BuildOptions.bEnableNormalsQueries == false)
1432           Объявляет — TUniquePtr<FCompressedStaticMeshSpatialWrapper> SMWrapper = MakeUnique<FCompressedStaticMeshSpatialWrapper>();
1433           Записывает в SMWrapper->SourceContainer значение MeshContainer
1434           Записывает в SMWrapper->StaticMesh значение StaticMesh
1435           Возвращает SMWrapper
1437         Иначе
1439           Объявляет — TUniquePtr<FStaticMeshSourceDataSpatialWrapper> SMWrapper = MakeUnique<FStaticMeshSourceDataSpatialWrapper>();
1440           Записывает в SMWrapper->SourceContainer значение MeshContainer
1441           Записывает в SMWrapper->StaticMesh значение StaticMesh
1442           Возвращает SMWrapper
1448 Возвращает TUniquePtr<IMeshSpatialWrapper>()
```

<a id="sym-672353"></a>

## UE::Geometry::CollectComponentChildMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1454 · function

```
void UE::Geometry::CollectComponentChildMeshes(UActorComponent * Component,FActorAdapter & Adapter)
```

AST · строки 1454–1514

```
1456 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component);
1457 Если (StaticMeshComponent != nullptr)
1459   Объявляет — UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh();
1460   Если (Mesh != nullptr)
1462     Объявляет — TUniquePtr<FActorChildMesh> ChildMesh = MakeUnique<FActorChildMesh>();
1463     Записывает в ChildMesh->SourceComponent значение Component
1464     Записывает в ChildMesh->MeshContainer значение FMeshTypeContainer{ Mesh, ESceneMeshType::StaticMeshAsset }
1466     Объявляет — UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent);
1467     Если (ISMComponent != nullptr)
1471       Записывает в ChildMesh->ComponentType значение EActorMeshComponentType::InstancedStaticMesh
1473       Объявляет — int32 NumInstances = ISMComponent->GetInstanceCount();
1474       Цикл — for (int32 i = 0; i < NumInstances; ++i)
1476         Если (ISMComponent->IsValidInstance(i))
1478           Объявляет — FTransform InstanceTransform;
1479           Если (ensure(ISMComponent->GetInstanceTransform(i, InstanceTransform, true)))
1481             Объявляет — TUniquePtr<FActorChildMesh> InstanceChild = MakeUnique<FActorChildMesh>();
1482             Записывает в InstanceChild->SourceComponent значение ChildMesh->SourceComponent
1483             Записывает в InstanceChild->MeshContainer значение ChildMesh->MeshContainer
1484             Записывает в InstanceChild->ComponentType значение ChildMesh->ComponentType
1485             Записывает в InstanceChild->ComponentIndex значение i
1486             Вызывает InstanceChild->WorldTransform.Append(InstanceTransform)
1487             Записывает в InstanceChild->bIsNonUniformScaled значение InstanceChild->WorldTransform.HasNonUniformScale()
1488             Вызывает Adapter.ChildMeshes.Add(MoveTemp(InstanceChild))
1494     Иначе
1497       Если (StaticMeshComponent->IsA<USplineMeshComponent>())
1499         Записывает в ChildMesh->ComponentType значение EActorMeshComponentType::SplineStaticMesh
1501       Иначе
1503         Записывает в ChildMesh->ComponentType значение EActorMeshComponentType::StaticMesh
1505       Записывает в ChildMesh->ComponentIndex значение 0
1506       Вызывает ChildMesh->WorldTransform.Append(StaticMeshComponent->GetComponentTransform())
1507       Записывает в ChildMesh->bIsNonUniformScaled значение ChildMesh->WorldTransform.HasNonUniformScale()
1508       Вызывает Adapter.ChildMeshes.Add(MoveTemp(ChildMesh))
```

<a id="sym-672354"></a>

## FMeshSceneAdapter::AddActors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1522 · function

```
void FMeshSceneAdapter::AddActors(const TArray<AActor * > & ActorsSetIn)
```

AST · строки 1522–1555

```
1524 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_AddActors)
1528 Объявляет — TArray<AActor*> ChildActors;
1529 Объявляет — TArray<FActorAdapter*> NewActorAdapters;
1530 Перебор — for (AActor* Actor : ActorsSetIn)
1532   Объявляет — TUniquePtr<FActorAdapter> Adapter = MakeUnique<FActorAdapter>();
1533   Записывает в Adapter->SourceActor значение Actor
1535   Перебор — for (UActorComponent* Component : Actor->GetComponents())
1537     Вызывает CollectComponentChildMeshes(Component, *Adapter)
1540   Вызывает ChildActors.Reset()
1541   Вызывает Actor->GetAllChildActors(ChildActors, true)
1542   Перебор — for (AActor* ChildActor : ChildActors)
1544     Перебор — for (UActorComponent* Component : ChildActor->GetComponents())
1546       Вызывает CollectComponentChildMeshes(Component, *Adapter)
1550   Вызывает NewActorAdapters.Add(Adapter.Get())
1551   Вызывает SceneActors.Add(MoveTemp(Adapter))
1554 Вызывает InitializeSpatialWrappers(NewActorAdapters)
```

<a id="sym-672355"></a>

## FMeshSceneAdapter::AddComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1559 · function

```
void FMeshSceneAdapter::AddComponents(const TArray<UActorComponent * > & ComponentSetIn)
```

AST · строки 1559–1582

```
1563 Объявляет — TArray<FActorAdapter*> NewActorAdapters;
1564 Перебор — for (UActorComponent* Component : ComponentSetIn)
1566   Если (Component == nullptr)
1568     Переходит к следующей итерации — continue;
1571   Объявляет — TUniquePtr<FActorAdapter> Adapter = MakeUnique<FActorAdapter>();
1572   Записывает в Adapter->SourceActor значение Component->GetOwner()
1573   Вызывает CollectComponentChildMeshes(Component, *Adapter)
1574   Если (Adapter->ChildMeshes.Num() > 0)
1576     Вызывает NewActorAdapters.Add(Adapter.Get())
1577     Вызывает SceneActors.Add(MoveTemp(Adapter))
1581 Вызывает InitializeSpatialWrappers(NewActorAdapters)
```

<a id="sym-672356"></a>

## FMeshSceneAdapter::InitializeSpatialWrappers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1586 · function

```
void FMeshSceneAdapter::InitializeSpatialWrappers(const TArray<FActorAdapter * > & NewItemsToProcess)
```

AST · строки 1586–1633

```
1588 Объявляет — auto CreateNewWrapperInfo = [](TUniquePtr<FActorChildMesh>& ChildMesh) { TSharedPtr<FSpatialWrapperInfo> NewWrapperInfo = MakeShared<FSpatialWrapperInfo>(); NewWrapperInfo->SourceContainer = ChildMesh->MeshContainer; NewWrapperInfo->SpatialWrapper = nullptr; // these are now initialized at beginning of Build() function return NewWrapperInfo; };
1598 Перебор — for (FActorAdapter* Actor : NewItemsToProcess)
1600   Перебор — for (TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
1602     Объявляет — FSpatialWrapperInfo* MeshInfo;
1603     Если (ChildMesh->ComponentType == EActorMeshComponentType::SplineStaticMesh)
1605       Объявляет — TSharedPtr<FSpatialWrapperInfo> NewWrapperInfo = CreateNewWrapperInfo(ChildMesh);
1606       Вызывает SplineMeshSpatialAdapters.Add(NewWrapperInfo)
1607       Записывает в MeshInfo значение NewWrapperInfo.Get()
1609     Иначе
1611       Объявляет — void* MeshKey = ChildMesh->MeshContainer.GetMeshKey();
1612       Объявляет — TSharedPtr<FSpatialWrapperInfo>* Found = SpatialAdapters.Find(MeshKey);
1613       Если (Found == nullptr)
1615         Объявляет — TSharedPtr<FSpatialWrapperInfo> NewWrapperInfo = CreateNewWrapperInfo(ChildMesh);
1616         Вызывает SpatialAdapters.Add(MeshKey, NewWrapperInfo)
1617         Записывает в MeshInfo значение NewWrapperInfo.Get()
1619       Иначе
1621         Записывает в MeshInfo значение (*Found).Get()
1625     Вызывает MeshInfo->ParentMeshes.Add(ChildMesh.Get())
1626     Если (ChildMesh->bIsNonUniformScaled)
1628       Операция — MeshInfo->NonUniformScaleCount++
1630     Записывает в ChildMesh->MeshSpatial значение nullptr
```

<a id="sym-672357"></a>

## FMeshSceneAdapter::InitializeSpatialWrappers::__anon577c8bf60d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1589 · function

```
FMeshSceneAdapter::InitializeSpatialWrappers::__anon577c8bf60d02(TUniquePtr<FActorChildMesh>& ChildMesh)
```

Лямбда AST · строки 1589–1594

```
1588 Захват лямбды — []
1590 Объявляет — TSharedPtr<FSpatialWrapperInfo> NewWrapperInfo = MakeShared<FSpatialWrapperInfo>();
1591 Записывает в NewWrapperInfo->SourceContainer значение ChildMesh->MeshContainer
1592 Записывает в NewWrapperInfo->SpatialWrapper значение nullptr
1593 Возвращает NewWrapperInfo
```

<a id="sym-672358"></a>

## FMeshSceneAdapter::ForEachSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1635 · function

```
void FMeshSceneAdapter::ForEachSpatialWrapper(TFunctionRef<void (TSharedPtr<FSpatialWrapperInfo>)> Func) const
```

AST · строки 1635–1646

```
1637 Перебор — for (TPair<void*, TSharedPtr<FSpatialWrapperInfo>> Pair : SpatialAdapters)
1639   Вызывает Func(Pair.Value)
1642 Перебор — for (TSharedPtr<FSpatialWrapperInfo> Adapter : SplineMeshSpatialAdapters)
1644   Вызывает Func(Adapter)
```

<a id="sym-672359"></a>

## FMeshSceneAdapter::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1648 · function

```
bool FMeshSceneAdapter::IsValid() const
```

AST · строки 1648–1651

```
1650 Возвращает !SpatialAdapters.IsEmpty() || !SplineMeshSpatialAdapters.IsEmpty()
```

<a id="sym-672360"></a>

## FMeshSceneAdapter::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1653 · function

```
void FMeshSceneAdapter::Build(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST с фрагментами · строки 1653–1713

```
1655 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build)
1658 Вызывает ForEachSpatialWrapper([&BuildOptions](TSharedPtr<FSpatialWrapperInfo> Adapter) { Adapter->SpatialWrapper = SpatialWrapperFactory(Adapter->SourceContainer, Adapter->ParentMeshes, BuildOptions); // populate the MeshSpatial members of the FActorChildMeshes for (FActorChildMesh* ParentMesh : Adapter->ParentMeshes) { ParentMesh->MeshSpatial = Adapter->SpatialWrapper.Get(); } })
1668 Если (BuildOptions.bThickenThinMeshes)
1670   Вызывает Build_FullDecompose(BuildOptions)
1672 Иначе
1674   Объявляет — TArray<FSpatialWrapperInfo*> ToBuild;
1675   Вызывает ForEachSpatialWrapper([&ToBuild](TSharedPtr<FSpatialWrapperInfo> Adapter) { ToBuild.Add(Adapter.Get()); })
1680   Объявляет — FCriticalSection ListsLock;
1682   Объявляет — std::atomic<int32> DecomposedSourceMeshCount;
1683   Записывает в DecomposedSourceMeshCount значение 0
1684   Объявляет — std::atomic<int32> DecomposedMeshesCount;
1685   Записывает в DecomposedMeshesCount значение 0
1686   Объявляет — int32 AddedTrisCount = 0;
1689   Вызывает ParallelFor(ToBuild.Num(), [&](int32 i) { FSpatialWrapperInfo* WrapperInfo = ToBuild[i]; TUniquePtr<IMeshSpatialWrapper>& Wrapper = WrapperInfo->SpatialWrapper; bool bOK = Wrapper->Build(BuildOptions); ensure(bOK); // assumption is that the wrapper will handle failure gracefully })
1697   Если (BuildOptions.bPrintDebugMessages)
1699     Вызывает UE_LOGF(LogGeometry, Warning, "[FMeshSceneAdapter] decomposed %d source meshes into %d unique meshes containing %d triangles", DecomposedSourceMeshCount.load(), DecomposedMeshesCount.load(), AddedTrisCount)
1707 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ActorBounds)
1708 Вызывает ParallelFor(SceneActors.Num(), [&](int32 i) { UpdateActorBounds(*SceneActors[i]); })
```

<a id="sym-672361"></a>

## FMeshSceneAdapter::Build::__anon577c8bf60e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1659 · function

```
FMeshSceneAdapter::Build::__anon577c8bf60e02(TSharedPtr<FSpatialWrapperInfo> Adapter)
```

Лямбда AST · строки 1659–1666

```
1658 Захват лямбды — [&BuildOptions]
1660 Записывает в Adapter->SpatialWrapper значение SpatialWrapperFactory(Adapter->SourceContainer, Adapter->ParentMeshes, BuildOptions)
1662 Перебор — for (FActorChildMesh* ParentMesh : Adapter->ParentMeshes)
1664   Записывает в ParentMesh->MeshSpatial значение Adapter->SpatialWrapper.Get()
```

<a id="sym-672362"></a>

## FMeshSceneAdapter::Build::__anon577c8bf60f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1676 · function

```
FMeshSceneAdapter::Build::__anon577c8bf60f02(TSharedPtr<FSpatialWrapperInfo> Adapter)
```

Лямбда AST · строки 1676–1678

```
1675 Захват лямбды — [&ToBuild]
1677 Вызывает ToBuild.Add(Adapter.Get())
```

<a id="sym-672363"></a>

## FMeshSceneAdapter::Build::__anon577c8bf61002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1690 · function

```
FMeshSceneAdapter::Build::__anon577c8bf61002(int32 i)
```

Лямбда AST · строки 1690–1695

```
1689 Захват лямбды — [&]
1691 Объявляет — FSpatialWrapperInfo* WrapperInfo = ToBuild[i];
1692 Объявляет — TUniquePtr<IMeshSpatialWrapper>& Wrapper = WrapperInfo->SpatialWrapper;
1693 Объявляет — bool bOK = Wrapper->Build(BuildOptions);
1694 Вызывает ensure(bOK)
```

<a id="sym-672364"></a>

## FMeshSceneAdapter::Build::__anon577c8bf61102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1709 · function

```
FMeshSceneAdapter::Build::__anon577c8bf61102(int32 i)
```

Лямбда AST · строки 1709–1711

```
1708 Захват лямбды — [&]
1710 Вызывает UpdateActorBounds(*SceneActors[i])
```

<a id="sym-672365"></a>

## FMeshSceneAdapter::UpdateActorBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1716 · function

```
void FMeshSceneAdapter::UpdateActorBounds(FActorAdapter & Actor)
```

AST · строки 1716–1736

```
1718 Объявляет — int32 NumChildren = Actor.ChildMeshes.Num();
1719 Объявляет — TArray<FAxisAlignedBox3d> ChildBounds;
1720 Вызывает ChildBounds.Init(FAxisAlignedBox3d::Empty(), NumChildren)
1721 Вызывает ParallelFor(NumChildren, [&](int32 k) { const TUniquePtr<FActorChildMesh>& ChildMesh = Actor.ChildMeshes[k]; if (ChildMesh->MeshSpatial != nullptr) { ChildBounds[k] = ChildMesh->MeshSpatial->GetWorldBounds( [&](const FVector3d& P) { return ChildMesh->WorldTransform.TransformPosition(P); }); } })
1731 Записывает в Actor.WorldBounds значение FAxisAlignedBox3d::Empty()
1732 Перебор — for (FAxisAlignedBox3d ChildBound : ChildBounds)
1734   Вызывает Actor.WorldBounds.Contain(ChildBound)
```

<a id="sym-672366"></a>

## FMeshSceneAdapter::UpdateActorBounds::__anon577c8bf61202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1722 · function

```
FMeshSceneAdapter::UpdateActorBounds::__anon577c8bf61202(int32 k)
```

Лямбда AST · строки 1722–1729

```
1721 Захват лямбды — [&]
1723 Объявляет — const TUniquePtr<FActorChildMesh>& ChildMesh = Actor.ChildMeshes[k];
1724 Если (ChildMesh->MeshSpatial != nullptr)
1726   Записывает в ChildBounds[k] значение ChildMesh->MeshSpatial->GetWorldBounds( [&](const FVector3d& P) { return ChildMesh->WorldTransform.TransformPosition(P); })
```

<a id="sym-672367"></a>

## FMeshSceneAdapter::UpdateActorBounds::__anon577c8bf61202::__anon577c8bf61302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1727 · function

```
FMeshSceneAdapter::UpdateActorBounds::__anon577c8bf61202::__anon577c8bf61302(const FVector3d& P)
```

Лямбда AST · строки 1727–1727

```
1727 Захват лямбды — [&]
1727 Возвращает ChildMesh->WorldTransform.TransformPosition(P)
```

<a id="sym-672368"></a>

## ConstructUniqueScalesMapping

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1749 · function

```
void ConstructUniqueScalesMapping(const TArray<FTransformSequence3d> & TransformSet,TArray<TArray<int32>> & UniqueScaleSetsOut,TArray<FTransformSequence3d> & UniqueScaleTransformsOut,double ScaleComponentTolerance=0.01)
```

AST · строки 1749–1796

```
1756 Объявляет — auto CompareScales = [ScaleComponentTolerance](const FTransformSRT3d& T1, const FTransformSRT3d& T2) { return (T1.GetScale() - T2.GetScale()).GetAbsMax() < ScaleComponentTolerance; };
1761 Вызывает UniqueScaleTransformsOut.Reset()
1762 Объявляет — int32 N = TransformSet.Num();
1763 Объявляет — TArray<int32> UniqueScaleMap;
1764 Вызывает UniqueScaleMap.SetNum(N)
1765 Цикл — for (int32 k = 0; k < N; ++k)
1767   Объявляет — FTransformSequence3d CurTransform = TransformSet[k];
1768   Объявляет — int32 FoundIndex = -1;
1769   Цикл — for (int32 j = 0; j < UniqueScaleTransformsOut.Num(); ++j)
1771     Если (CurTransform.IsEquivalent(UniqueScaleTransformsOut[j], CompareScales))
1773       Записывает в FoundIndex значение j
1774       Выходит из ближайшего цикла или switch — break;
1777   Если (FoundIndex >= 0)
1779     Записывает в UniqueScaleMap[k] значение FoundIndex
1781   Иначе
1783     Записывает в UniqueScaleMap[k] значение UniqueScaleTransformsOut.Num()
1784     Вызывает UniqueScaleTransformsOut.Add(CurTransform)
1789 Объявляет — int32 NumUniqueScales = UniqueScaleTransformsOut.Num();
1790 Вызывает UniqueScaleSetsOut.SetNum(NumUniqueScales)
1791 Цикл — for (int32 k = 0; k < N; ++k)
1793   Вызывает UniqueScaleSetsOut[UniqueScaleMap[k]].Add(k)
```

<a id="sym-672369"></a>

## ConstructUniqueScalesMapping::__anon577c8bf61402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1757 · function

```
ConstructUniqueScalesMapping::__anon577c8bf61402(const FTransformSRT3d& T1, const FTransformSRT3d& T2)
```

Лямбда AST · строки 1757–1759

```
1756 Захват лямбды — [ScaleComponentTolerance]
1758 Возвращает (T1.GetScale() - T2.GetScale()).GetAbsMax() < ScaleComponentTolerance
```

<a id="sym-672370"></a>

## FMeshSceneAdapter::Build_FullDecompose

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1799 · function

```
void FMeshSceneAdapter::Build_FullDecompose(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

AST с фрагментами · строки 1799–2274

```
1801 Объявляет — EParallelForFlags ParallelFlags = (CVarMeshSceneAdapterDisableMultiThreading.GetValueOnAnyThread() != 0) ? EParallelForFlags::ForceSingleThread : EParallelForFlags::Unbalanced;
1804 Объявляет — bool bCanUseCompressedMeshes = (BuildOptions.bEnableUVQueries == false && BuildOptions.bEnableNormalsQueries == false);
1807 Объявляет — TArray<FSpatialWrapperInfo*> ToBuild;
1808 Вызывает ForEachSpatialWrapper([&ToBuild](TSharedPtr<FSpatialWrapperInfo> Adapter) { ToBuild.Add(Adapter.Get()); })
1814 Объявляет — FMeshSceneAdapterBuildOptions TempBuildOptions = BuildOptions;
1815 Записывает в TempBuildOptions.bBuildSpatialDataStructures значение false
1816 Вызывает ParallelFor(ToBuild.Num(), [&](int32 i) { FSpatialWrapperInfo* WrapperInfo = ToBuild[i]; WrapperInfo->SpatialWrapper->Build(TempBuildOptions); }, ParallelFlags)
1823 Вызывает ToBuild.Sort([&](const FSpatialWrapperInfo& A, const FSpatialWrapperInfo& B) { return const_cast<FSpatialWrapperInfo&>(A).SpatialWrapper->GetTriangleCount() < const_cast<FSpatialWrapperInfo&>(B).SpatialWrapper->GetTriangleCount(); })
1829 Объявляет — int32 NumInitialSources = ToBuild.Num();
1830 Объявляет — int32 NumSourceUniqueTris = 0;
1831 Объявляет — std::atomic<int32> DecomposedSourceMeshCount = 0;
1832 Объявляет — std::atomic<int32> SourceInstancesCount = 0;
1833 Объявляет — std::atomic<int32> NewInstancesCount = 0;
1834 Объявляет — std::atomic<int32> NewUniqueMeshesCount = 0;
1835 Объявляет — std::atomic<int32> SkippedDecompositionCount = 0;
1836 Объявляет — std::atomic<int32> SingleTriangleMeshes = 0;
1837 Объявляет — std::atomic<int32> NumFinalUniqueTris = 0;
1838 Объявляет — int32 AddedUniqueTrisCount = 0;
1839 Объявляет — int32 InstancedTrisCount = 0;
1841 Операция — struct FProcessedSourceMeshStats { FString AssetName; int32 SourceTriangles = 0; int32 SourceInstances = 0; int32 SourceComponents = 0; int32 UniqueInstanceScales = 0; int32 NumOpen = 0; int32 NumThin = 0; int32 InstancedSubmeshComponents = 0; int32 InstancedSubmeshTris = 0; // number of source tris used directly, ie copied to a single mesh for original instances TArray<FVector2i> SubmeshSizeCount; int32 NewUniqueTris = 0; int32 NewInstances = 0; int32 TotalNumUniqueTris = 0; }
1857 Объявляет — TArray<FProcessedSourceMeshStats> Stats;
1858 Вызывает Stats.SetNum(NumInitialSources)
1861 Объявляет — FCriticalSection ToBuildQueueLock;
1862 Объявляет — FCriticalSection InternalListsLock;
1867 Операция — struct FBuildJob { int TriangleCount; IMeshSpatialWrapper* BuildWrapper; }
1872 Объявляет — TArray<FBuildJob> PendingBuildJobs;
1873 Объявляет — FCriticalSection PendingBuildsLock;
1875 Объявляет — auto AddBuildJob = [&PendingBuildJobs, &PendingBuildsLock](IMeshSpatialWrapper* ToBuild, int TriangleCount) { PendingBuildsLock.Lock(); PendingBuildJobs.Add(FBuildJob{ TriangleCount, ToBuild }); PendingBuildsLock.Unlock(); };
1882 Объявляет — std::atomic<int32> NumTinyComponents = 0;
1883 Объявляет — std::atomic<int32> NumTinyInstances = 0;
1884 Объявляет — std::atomic<int32> TinyInstanceTotalTriangles = 0;
1891 Вызывает ParallelFor(ToBuild.Num(), [&](int32 i) { TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh); // ParallelFor will not respect the sorting by triangle-count we did above, so we have to treat the list as a queue and pop from the back ToBuildQueueLock.Lock(); check(ToBuild.Num() > 0); FProcessedSourceMeshStats& ItemStats = Stats[ToBuild.Num() - 1]; FSpatialWrapperInfo* WrapperInfo = ToBuild.Pop(EAllowShrinking::No); NumSourceUniqueTris += WrapperInfo->SpatialWrapper->GetTriangleCount(); ToBuildQueueLock.Unlock(); // get name for debugging purposes ItemStats.AssetName = WrapperInfo->SourceContainer.GetStaticMesh() ? WrapperInfo->SourceContainer.GetStaticMesh()->GetName() : TEXT("Unknown"); // convert this mesh to a dynamicmesh for processing FDynamicMesh3 LocalMesh; { TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_1Copy); WrapperInfo->SpatialWrapper->AppendMesh(LocalMesh, FTransformSequence3d()); } ItemStats.SourceTriangles = LocalMesh.TriangleCount(); // construct list of per-instance transforms that reference this mesh TArray<FActorChildMesh*> MeshesToDecompose = WrapperInfo->ParentMeshes; TArray<FTransformSequence3d> ParentTransforms; for (FActorChildMesh* MeshInstance : MeshesToDecompose) { ParentTransforms.Add(MeshInstance->WorldTransform); SourceInstancesCount++; } ItemStats.SourceInstances = SourceInstancesCount; // Decompose the per-instance transforms into subsets that share the same total scaling ("unique scale"). // If we apply these different scales to copies of the mesh, we can generate new instances for the copies, // which can avoid uniquing a lot of geometry TArray<TArray<int32>> UniqueScaleTransformSets; TArray<FTransformSequence3d> UniqueScaleTransforms; ConstructUniqueScalesMapping(ParentTransforms, UniqueScaleTransformSets, UniqueScaleTransforms); int32 NumUniqueScales = UniqueScaleTransformSets.Num(); ItemStats.UniqueInstanceScales = NumUniqueScales; // if mesh is not too huge, try to weld edges if (LocalMesh.TriangleCount() < 100000) { FMergeCoincidentMeshEdges WeldEdges(&LocalMesh); WeldEdges.Apply(); } // find separate submeshes of the mesh FMeshConnectedComponents Components(&LocalMesh); { TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_2Components); Components.FindConnectedTriangles(); } int32 NumComponents = Components.Num(); ItemStats.SourceComponents = NumComponents; // for each submesh/component, determine if it is closed, and if it is 'thin' TArray<bool> IsClosed, IsThin; IsClosed.Init(false, NumComponents); IsThin.Init(false, NumComponents); std::atomic<int32> NumNonClosed = 0; TArray<TArray<FFrame3d>> BestFitPlanes; BestFitPlanes.SetNum(NumComponents); std::atomic<int32> NumThin = 0; { TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_3Closed); ParallelFor(NumComponents, [&](int32 ci) { const FMeshConnectedComponents::FComponent& Component = Components[ci]; const TArray<int32>& Triangles = Component.Indices; IsClosed[ci] = IsClosedRegion(LocalMesh, Triangles); if (IsClosed[ci] == false) { NumNonClosed++; } BestFitPlanes[ci].SetNum(NumUniqueScales); for (int32 k = 0; k < NumUniqueScales; ++k) { bool bIsThinUnderTransform = IsThinPlanarSubMesh<FDynamicMesh3>(LocalMesh, Triangles, UniqueScaleTransforms[k], BuildOptions.DesiredMinThickness, BestFitPlanes[ci][k]); IsThin[ci] = IsThin[ci] || bIsThinUnderTransform; } if (IsThin[ci]) { NumThin++; } }, ParallelFlags); } ItemStats.NumOpen = NumNonClosed.load(); ItemStats.NumThin = NumThin.load(); // if we have no open meshes and no thin meshes, we can just use the SpatialWrapper we already have, // but we have to rebuild it because we did not do a full build above // note: possibly some other cases where we can do this, if the StaticMesh wrapper supported unsigned/offset mode if (NumNonClosed == 0 && NumThin == 0) { AddBuildJob(WrapperInfo->SpatialWrapper.Get(), LocalMesh.TriangleCount()); return; } // Accumulate submesh/components that do *not* need further processing here, that accumulated mesh // (if non-empty) can be shared among all the original FActorChildMesh instances FDynamicMesh3 LocalSpaceParts; FDynamicMeshEditor LocalSpaceAccumulator(&LocalSpaceParts); // a new copy of one of the submeshes that has been scaled/processed such that it can only be // represented with some of the original instance transforms (NewTransforms). struct FInstancedSubmesh { TSharedPtr<FDynamicMesh3> Mesh; TArray<FTransformSequence3d> NewTransforms; double ComputedThickness = 0; }; TArray<FInstancedSubmesh> NewSubmeshes; // Split all the submeshes/components into the LocalSpaceParts mesh (for closed and non-thin) and // a set of new FInstancedSubmesh's
		{
			FMeshIndexMappings Mappings;		// these are re-used between calls
			FDynamicMeshEditResult EditResult;

			TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_4Accumulate);
			for (int32 ci = 0; ci < NumComponents; ++ci)
			{
				const TArray<int32>& Triangles = Components[ci].Indices;

				int32 NewUniqueTriangles = Triangles.Num() * NumUniqueScales;

				// We will make unscaled copies of a mesh if (1) it is "thin" and (2) it has a moderate number of triangles *or* a single usage
				// TODO: should we always unique a mesh with a single usage? We can just make it unsigned...
				bool bIsClosed = IsClosed[ci];
				if (IsThin[ci] == false || (NewUniqueTriangles > 1000000) )
				{
					Mappings.Reset(); EditResult.Reset();
					LocalSpaceAccumulator.AppendTriangles(&LocalMesh, Triangles, Mappings, EditResult, false);
					ItemStats.InstancedSubmeshComponents++;
					continue;
				}

				// if we go this far, we need to unique this mesh once for each "unique scale", and then
				// make a new set of instance transforms for it
				for (int32 k = 0; k < NumUniqueScales; ++k)
				{
					FInstancedSubmesh NewSubmesh;
					const TArray<int32>& InstanceIndices = UniqueScaleTransformSets[k];
					// make unique copy of submesh
					NewSubmesh.Mesh = MakeShared<FDynamicMesh3>();
					FDynamicMeshEditor Editor(NewSubmesh.Mesh.Get());
					Mappings.Reset(); EditResult.Reset();
					Editor.AppendTriangles(&LocalMesh, Triangles, Mappings, EditResult, false);
					// bake in the scaling
					FVector3d Scale = ParentTransforms[InstanceIndices[0]].GetAccumulatedScale();
					FAxisAlignedBox3d ScaledBounds = FAxisAlignedBox3d::Empty();
					for (int32 vid : EditResult.NewVertices)
					{
						FVector3d LocalPos = NewSubmesh.Mesh->GetVertex(vid);
						LocalPos *= Scale;
						NewSubmesh.Mesh->SetVertex(vid, LocalPos);
						ScaledBounds.Contain(LocalPos);
					}

					// if this is a tiny submesh we will skip it
					if (BuildOptions.bFilterTinyObjects && ScaledBounds.MaxDim() < BuildOptions.TinyObjectBoxMaxDimension)
					{
						NumTinyComponents++;
						NumTinyInstances += InstanceIndices.Num();
						TinyInstanceTotalTriangles += InstanceIndices.Num() * Triangles.Num();
						continue;
					}

					// Recompute thickness of scaled mesh and store it. Note that after scaling we might fail to 
					// be considered "thin" anymore, in that case we will fall back to using winding number
					// for this mesh (So, it was a waste to do this separation, but messy to turn back now)
					if (bIsClosed == false)
					{
						NewSubmesh.ComputedThickness = 0;
					}
					else
					{
						double NewThickness = MeasureThickness<FDynamicMesh3>(*NewSubmesh.Mesh, BestFitPlanes[ci][k]);
						NewSubmesh.ComputedThickness = FMathd::Min(NewThickness, BuildOptions.DesiredMinThickness);
					}

					// make new set of instances
					for (int32 j : InstanceIndices)
					{
						FTransformSequence3d InstanceTransform = ParentTransforms[j];
						InstanceTransform.ClearScales();
						NewSubmesh.NewTransforms.Add(InstanceTransform);
					}
					NewSubmeshes.Add(MoveTemp(NewSubmesh));
				}
			}
		}
		// At this point we have processed all the Submeshes/Components. Now we generate new MeshSpatialWrapper's // and any necessary new FActorAdapter's/FActorChildMesh's ItemStats.InstancedSubmeshTris = LocalSpaceParts.TriangleCount(); ItemStats.TotalNumUniqueTris += ItemStats.InstancedSubmeshTris; // First handle the LocalSpaceParts mesh, which can still be shared between the original FActorChildMesh instances int32 LocalSpacePartsTriangleCount = LocalSpaceParts.TriangleCount(); if (LocalSpacePartsTriangleCount > 0) { if (bCanUseCompressedMeshes) { WrapperInfo->SpatialWrapper = MakeUnique<FCompressedMeshSpatialWrapper>(MoveTemp(LocalSpaceParts)); } else { WrapperInfo->SpatialWrapper = MakeUnique<FDynamicMeshSpatialWrapper>(MoveTemp(LocalSpaceParts)); } AddBuildJob(WrapperInfo->SpatialWrapper.Get(), LocalSpacePartsTriangleCount); for (FActorChildMesh* MeshInstance : MeshesToDecompose) { MeshInstance->MeshSpatial = WrapperInfo->SpatialWrapper.Get(); } InternalListsLock.Lock(); InstancedTrisCount += LocalSpacePartsTriangleCount * ParentTransforms.Num(); InternalListsLock.Unlock(); } else { // disconnect parent meshes from this spatialwrapper as it is now invalid for (FActorChildMesh* MeshInstance : MeshesToDecompose) { MeshInstance->MeshSpatial = nullptr; } WrapperInfo->ParentMeshes.Reset(); } // Exit if we don't have any more work to do. This happens if we ended up skipping all the possible decompositions
		// Note: in this case we could just re-use the existing actor and skip the LocalSpaceParts mesh entirely?
		if (NewSubmeshes.Num() == 0)
		{
			SkippedDecompositionCount++;
			return;
		}

		// definitely decomposing this mesh
		DecomposedSourceMeshCount++;

		// Now we create a new FActorAdapter for each new InstancedSubmesh, and then an FActorChildMesh
		// for each Instance (ie rotate/translate transform of that instance). This is somewhat arbitrary,
		// eg it could all be done in a single Actor, or split up further. At evaluation time we will have
		// pulled these back out of the Actor so it doesn't really matter. for (FInstancedSubmesh& Submesh : NewSubmeshes) { NewUniqueMeshesCount++; TUniquePtr<FActorAdapter> NewActor = MakeUnique<FActorAdapter>(); NewActor->SourceActor = nullptr; // not a "real" actor int32 SubmeshTriangleCount = Submesh.Mesh->TriangleCount(); ensure(SubmeshTriangleCount > 0); // make new spatialwrapper for this instanced mesh TUniquePtr<FBaseMeshSpatialWrapper> NewSpatialWrapper; if (bCanUseCompressedMeshes) { NewSpatialWrapper = MakeUnique<FCompressedMeshSpatialWrapper>(MoveTemp(*Submesh.Mesh)); } else { NewSpatialWrapper = MakeUnique<FDynamicMeshSpatialWrapper>(MoveTemp(*Submesh.Mesh)); } // configure flags NewSpatialWrapper->bHasBakedTransform = false; NewSpatialWrapper->bHasBakedScale = true; // if mesh is too thin, configure the extra shell offset based on 'missing' thickness if (Submesh.ComputedThickness < BuildOptions.DesiredMinThickness) { NewSpatialWrapper->bUseDistanceShellForWinding = true; NewSpatialWrapper->WindingShellThickness = 0.5 * (BuildOptions.DesiredMinThickness - Submesh.ComputedThickness); NewSpatialWrapper->bRequiresWindingQueryFallback = (NewSpatialWrapper->WindingShellThickness < 0.6*BuildOptions.DesiredMinThickness); } TSharedPtr<FSpatialWrapperInfo> NewWrapperInfo = MakeShared<FSpatialWrapperInfo>(); NewWrapperInfo->SpatialWrapper = MoveTemp(NewSpatialWrapper); // queue up build job AddBuildJob(NewWrapperInfo->SpatialWrapper.Get(), SubmeshTriangleCount); // add to internal lists InternalListsLock.Lock(); AddedUniqueTrisCount += SubmeshTriangleCount; InstancedTrisCount += SubmeshTriangleCount * Submesh.NewTransforms.Num(); void* UseKey = (void*)NewWrapperInfo->SpatialWrapper.Get(); SpatialAdapters.Add(UseKey, NewWrapperInfo); InternalListsLock.Unlock(); // create the new transform instances for (FTransformSequence3d InstanceTransform : Submesh.NewTransforms) { TUniquePtr<FActorChildMesh> ChildMesh = MakeUnique<FActorChildMesh>(); ChildMesh->SourceComponent = nullptr; ChildMesh->ComponentType = EActorMeshComponentType::InternallyGeneratedComponent; ChildMesh->ComponentIndex = 0; ChildMesh->WorldTransform = InstanceTransform; ChildMesh->bIsNonUniformScaled = false; NewWrapperInfo->ParentMeshes.Add(ChildMesh.Get()); ChildMesh->MeshSpatial = NewWrapperInfo->SpatialWrapper.Get(); NewActor->ChildMeshes.Add(MoveTemp(ChildMesh)); NewInstancesCount++; } ItemStats.SubmeshSizeCount.Add(FVector2i(SubmeshTriangleCount, Submesh.NewTransforms.Num())); ItemStats.NewInstances += Submesh.NewTransforms.Num(); ItemStats.NewUniqueTris += SubmeshTriangleCount; ItemStats.TotalNumUniqueTris += SubmeshTriangleCount; // add actor our actor set InternalListsLock.Lock(); SceneActors.Add(MoveTemp(NewActor)); InternalListsLock.Unlock(); } NumFinalUniqueTris += ItemStats.TotalNumUniqueTris; }, ParallelFlags)
2217 Вызывает check(ToBuild.Num() == 0)
2222 Вызывает PendingBuildJobs.Sort([](const FBuildJob& A, const FBuildJob& B) { return A.TriangleCount < B.TriangleCount; })
2226 Вызывает ParallelFor(PendingBuildJobs.Num(), [&](int32 i) { // ParallelFor will not respect our sort order if we just use the index directly (because it splits into chunks internally), so // we have to treat the list like a queue to get it to be processed in our desired order ToBuildQueueLock.Lock(); check(PendingBuildJobs.Num() > 0); FBuildJob BuildJob = PendingBuildJobs.Pop(EAllowShrinking::No); ToBuildQueueLock.Unlock(); BuildJob.BuildWrapper->Build(BuildOptions); if (BuildJob.BuildWrapper->GetTriangleCount() == 1) { SingleTriangleMeshes++; } }, ParallelFlags)
2240 Вызывает check(PendingBuildJobs.Num() == 0)
2243 Записывает в bSceneIsAllSolids значение true
2245 Если (BuildOptions.bPrintDebugMessages)
2247   Вызывает UE_LOGF(LogGeometry, Warning, "[FMeshSceneAdapter] decomposed %d source meshes used in %d instances (of %d total source meshes with %ld unique triangles), into %d new part meshes used in %d new instances containing %ld unique triangles. Scene has %ld total unique and %ld total instanced. Skipped %d decompositions. Skipped %d tiny components (%d instances, %d total triangles). %d 1-triangle meshes.", DecomposedSourceMeshCount.load(), SourceInstancesCount.load(), NumInitialSources, NumSourceUniqueTris, NewUniqueMeshesCount.load(), NewInstancesCount.load(), AddedUniqueTrisCount, NumFinalUniqueTris.load(), InstancedTrisCount, SkippedDecompositionCount.load(), NumTinyComponents.load(), NumTinyInstances.load(), TinyInstanceTotalTriangles.load(), SingleTriangleMeshes.load()) Stats.Sort([](const FProcessedSourceMeshStats& A, const FProcessedSourceMeshStats& B) { return A.NewUniqueTris > B.NewUniqueTris; })
2260   Цикл — for (int32 k = 0; k < FMath::Min(Stats.Num(), 20); ++k)
2262     Объявляет — const FProcessedSourceMeshStats& Stat = Stats[k];
2263     Объявляет — FString NewSubmeshesStats;
2264     Перебор — for (FVector2i V : Stat.SubmeshSizeCount)
2266       Обновляет NewSubmeshesStats операцией += с FString::Printf(TEXT(" (%d,%d)"), V.X, V.Y)
2268     Вызывает UE_LOGF(LogTemp, Warning, "  %ls : SourceTris %d Inst %d ResultTris %d Inst %d | UniqueScales %d Components %d | KeptTris %d NewUniqueTris %d | (Tri,Inst) %ls", *Stat.AssetName, Stat.SourceTriangles, Stat.SourceInstances, Stat.TotalNumUniqueTris, (Stat.NewInstances + Stat.SourceInstances), Stat.UniqueInstanceScales, Stat.SourceComponents, Stat.InstancedSubmeshTris, Stat.NewUniqueTris, *NewSubmeshesStats)
```

<a id="sym-672371"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1809 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61502(TSharedPtr<FSpatialWrapperInfo> Adapter)
```

Лямбда AST · строки 1809–1811

```
1808 Захват лямбды — [&ToBuild]
1810 Вызывает ToBuild.Add(Adapter.Get())
```

<a id="sym-672372"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1817 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61602(int32 i)
```

Лямбда AST · строки 1817–1820

```
1816 Захват лямбды — [&]
1818 Объявляет — FSpatialWrapperInfo* WrapperInfo = ToBuild[i];
1819 Вызывает WrapperInfo->SpatialWrapper->Build(TempBuildOptions)
```

<a id="sym-672373"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1824 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61702(const FSpatialWrapperInfo& A, const FSpatialWrapperInfo& B)
```

Лямбда AST · строки 1824–1826

```
1823 Захват лямбды — [&]
1825 Возвращает const_cast<FSpatialWrapperInfo&>(A).SpatialWrapper->GetTriangleCount() < const_cast<FSpatialWrapperInfo&>(B).SpatialWrapper->GetTriangleCount()
```

<a id="sym-672374"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1876 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61802(IMeshSpatialWrapper* ToBuild, int TriangleCount)
```

Лямбда AST · строки 1876–1880

```
1875 Захват лямбды — [&PendingBuildJobs, &PendingBuildsLock]
1877 Вызывает PendingBuildsLock.Lock()
1878 Вызывает PendingBuildJobs.Add(FBuildJob{ TriangleCount, ToBuild })
1879 Вызывает PendingBuildsLock.Unlock()
```

<a id="sym-672375"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1892 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61902(int32 i)
```

Лямбда AST · строки 1892–2215

```
1891 Захват лямбды — [&]
1893 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh)
1896 Вызывает ToBuildQueueLock.Lock()
1897 Вызывает check(ToBuild.Num() > 0)
1898 Объявляет — FProcessedSourceMeshStats& ItemStats = Stats[ToBuild.Num() - 1];
1899 Объявляет — FSpatialWrapperInfo* WrapperInfo = ToBuild.Pop(EAllowShrinking::No);
1900 Обновляет NumSourceUniqueTris операцией += с WrapperInfo->SpatialWrapper->GetTriangleCount()
1901 Вызывает ToBuildQueueLock.Unlock()
1904 Записывает в ItemStats.AssetName значение WrapperInfo->SourceContainer.GetStaticMesh() ? WrapperInfo->SourceContainer.GetStaticMesh()->GetName() : TEXT("Unknown")
1907 Объявляет — FDynamicMesh3 LocalMesh;
1909 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_1Copy)
1910 Вызывает WrapperInfo->SpatialWrapper->AppendMesh(LocalMesh, FTransformSequence3d())
1912 Записывает в ItemStats.SourceTriangles значение LocalMesh.TriangleCount()
1915 Объявляет — TArray<FActorChildMesh*> MeshesToDecompose = WrapperInfo->ParentMeshes;
1916 Объявляет — TArray<FTransformSequence3d> ParentTransforms;
1917 Перебор — for (FActorChildMesh* MeshInstance : MeshesToDecompose)
1919   Вызывает ParentTransforms.Add(MeshInstance->WorldTransform)
1920   Операция — SourceInstancesCount++
1922 Записывает в ItemStats.SourceInstances значение SourceInstancesCount
1927 Объявляет — TArray<TArray<int32>> UniqueScaleTransformSets;
1928 Объявляет — TArray<FTransformSequence3d> UniqueScaleTransforms;
1929 Вызывает ConstructUniqueScalesMapping(ParentTransforms, UniqueScaleTransformSets, UniqueScaleTransforms)
1930 Объявляет — int32 NumUniqueScales = UniqueScaleTransformSets.Num();
1931 Записывает в ItemStats.UniqueInstanceScales значение NumUniqueScales
1934 Если (LocalMesh.TriangleCount() < 100000)
1936   Объявляет — FMergeCoincidentMeshEdges WeldEdges(&LocalMesh);
1937   Вызывает WeldEdges.Apply()
1941 Объявляет — FMeshConnectedComponents Components(&LocalMesh);
1943 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_2Components)
1944 Вызывает Components.FindConnectedTriangles()
1946 Объявляет — int32 NumComponents = Components.Num();
1947 Записывает в ItemStats.SourceComponents значение NumComponents
1950 Объявляет — TArray<bool> IsClosed, IsThin;
1951 Вызывает IsClosed.Init(false, NumComponents)
1952 Вызывает IsThin.Init(false, NumComponents)
1953 Объявляет — std::atomic<int32> NumNonClosed = 0;
1954 Объявляет — TArray<TArray<FFrame3d>> BestFitPlanes;
1955 Вызывает BestFitPlanes.SetNum(NumComponents)
1956 Объявляет — std::atomic<int32> NumThin = 0;
1958 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_3Closed)
1959 Вызывает ParallelFor(NumComponents, [&](int32 ci) { const FMeshConnectedComponents::FComponent& Component = Components[ci]; const TArray<int32>& Triangles = Component.Indices; IsClosed[ci] = IsClosedRegion(LocalMesh, Triangles); if (IsClosed[ci] == false) { NumNonClosed++; } BestFitPlanes[ci].SetNum(NumUniqueScales); for (int32 k = 0; k < NumUniqueScales; ++k) { bool bIsThinUnderTransform = IsThinPlanarSubMesh<FDynamicMesh3>(LocalMesh, Triangles, UniqueScaleTransforms[k], BuildOptions.DesiredMinThickness, BestFitPlanes[ci][k]); IsThin[ci] = IsThin[ci] || bIsThinUnderTransform; } if (IsThin[ci]) { NumThin++; } }, ParallelFlags)
1981 Записывает в ItemStats.NumOpen значение NumNonClosed.load()
1982 Записывает в ItemStats.NumThin значение NumThin.load()
1987 Если (NumNonClosed == 0 && NumThin == 0)
1989   Вызывает AddBuildJob(WrapperInfo->SpatialWrapper.Get(), LocalMesh.TriangleCount())
1990   Завершает вызов без значения
1995 Объявляет — FDynamicMesh3 LocalSpaceParts;
1996 Объявляет — FDynamicMeshEditor LocalSpaceAccumulator(&LocalSpaceParts);
2000 Операция — struct FInstancedSubmesh { TSharedPtr<FDynamicMesh3> Mesh; TArray<FTransformSequence3d> NewTransforms; double ComputedThickness = 0; }
2006 Объявляет — TArray<FInstancedSubmesh> NewSubmeshes;
2011 Объявляет — FMeshIndexMappings Mappings;
2012 Объявляет — FDynamicMeshEditResult EditResult;
2014 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_Build_ProcessMesh_4Accumulate)
2015 Цикл — for (int32 ci = 0; ci < NumComponents; ++ci)
2017   Объявляет — const TArray<int32>& Triangles = Components[ci].Indices;
2019   Объявляет — int32 NewUniqueTriangles = Triangles.Num() * NumUniqueScales;
2023   Объявляет — bool bIsClosed = IsClosed[ci];
2024   Если (IsThin[ci] == false || (NewUniqueTriangles > 1000000) )
2026     Вызывает Mappings.Reset()
2026     Вызывает EditResult.Reset()
2027     Вызывает LocalSpaceAccumulator.AppendTriangles(&LocalMesh, Triangles, Mappings, EditResult, false)
2028     Операция — ItemStats.InstancedSubmeshComponents++
2029     Переходит к следующей итерации — continue;
2034   Цикл — for (int32 k = 0; k < NumUniqueScales; ++k)
2036     Объявляет — FInstancedSubmesh NewSubmesh;
2037     Объявляет — const TArray<int32>& InstanceIndices = UniqueScaleTransformSets[k];
2039     Записывает в NewSubmesh.Mesh значение MakeShared<FDynamicMesh3>()
2040     Объявляет — FDynamicMeshEditor Editor(NewSubmesh.Mesh.Get());
2041     Вызывает Mappings.Reset()
2041     Вызывает EditResult.Reset()
2042     Вызывает Editor.AppendTriangles(&LocalMesh, Triangles, Mappings, EditResult, false)
2044     Объявляет — FVector3d Scale = ParentTransforms[InstanceIndices[0]].GetAccumulatedScale();
2045     Объявляет — FAxisAlignedBox3d ScaledBounds = FAxisAlignedBox3d::Empty();
2046     Перебор — for (int32 vid : EditResult.NewVertices)
2048       Объявляет — FVector3d LocalPos = NewSubmesh.Mesh->GetVertex(vid);
2049       Обновляет LocalPos операцией *= с Scale
2050       Вызывает NewSubmesh.Mesh->SetVertex(vid, LocalPos)
2051       Вызывает ScaledBounds.Contain(LocalPos)
2055     Если (BuildOptions.bFilterTinyObjects && ScaledBounds.MaxDim() < BuildOptions.TinyObjectBoxMaxDimension)
2057       Операция — NumTinyComponents++
2058       Обновляет NumTinyInstances операцией += с InstanceIndices.Num()
2059       Обновляет TinyInstanceTotalTriangles операцией += с InstanceIndices.Num() * Triangles.Num()
2060       Переходит к следующей итерации — continue;
2066     Если (bIsClosed == false)
2068       Записывает в NewSubmesh.ComputedThickness значение 0
2070     Иначе
2072       Объявляет — double NewThickness = MeasureThickness<FDynamicMesh3>(*NewSubmesh.Mesh, BestFitPlanes[ci][k]);
2073       Записывает в NewSubmesh.ComputedThickness значение FMathd::Min(NewThickness, BuildOptions.DesiredMinThickness)
2077     Перебор — for (int32 j : InstanceIndices)
2079       Объявляет — FTransformSequence3d InstanceTransform = ParentTransforms[j];
2080       Вызывает InstanceTransform.ClearScales()
2081       Вызывает NewSubmesh.NewTransforms.Add(InstanceTransform)
2083     Вызывает NewSubmeshes.Add(MoveTemp(NewSubmesh))
2090 Записывает в ItemStats.InstancedSubmeshTris значение LocalSpaceParts.TriangleCount()
2091 Обновляет ItemStats.TotalNumUniqueTris операцией += с ItemStats.InstancedSubmeshTris
2094 Объявляет — int32 LocalSpacePartsTriangleCount = LocalSpaceParts.TriangleCount();
2095 Если (LocalSpacePartsTriangleCount > 0)
2097   Если (bCanUseCompressedMeshes)
2099     Записывает в WrapperInfo->SpatialWrapper значение MakeUnique<FCompressedMeshSpatialWrapper>(MoveTemp(LocalSpaceParts))
2101   Иначе
2103     Записывает в WrapperInfo->SpatialWrapper значение MakeUnique<FDynamicMeshSpatialWrapper>(MoveTemp(LocalSpaceParts))
2106   Вызывает AddBuildJob(WrapperInfo->SpatialWrapper.Get(), LocalSpacePartsTriangleCount)
2107   Перебор — for (FActorChildMesh* MeshInstance : MeshesToDecompose)
2109     Записывает в MeshInstance->MeshSpatial значение WrapperInfo->SpatialWrapper.Get()
2111   Вызывает InternalListsLock.Lock()
2112   Обновляет InstancedTrisCount операцией += с LocalSpacePartsTriangleCount * ParentTransforms.Num()
2113   Вызывает InternalListsLock.Unlock()
2115 Иначе
2118   Перебор — for (FActorChildMesh* MeshInstance : MeshesToDecompose)
2120     Записывает в MeshInstance->MeshSpatial значение nullptr
2122   Вызывает WrapperInfo->ParentMeshes.Reset()
2127 Если (NewSubmeshes.Num() == 0)
2129   Операция — SkippedDecompositionCount++
2130   Завершает вызов без значения
2134 Операция — DecomposedSourceMeshCount++
2140 Перебор — for (FInstancedSubmesh& Submesh : NewSubmeshes)
2142   Операция — NewUniqueMeshesCount++
2143   Объявляет — TUniquePtr<FActorAdapter> NewActor = MakeUnique<FActorAdapter>();
2144   Записывает в NewActor->SourceActor значение nullptr
2146   Объявляет — int32 SubmeshTriangleCount = Submesh.Mesh->TriangleCount();
2147   Вызывает ensure(SubmeshTriangleCount > 0)
2150   Объявляет — TUniquePtr<FBaseMeshSpatialWrapper> NewSpatialWrapper;
2151   Если (bCanUseCompressedMeshes)
2153     Записывает в NewSpatialWrapper значение MakeUnique<FCompressedMeshSpatialWrapper>(MoveTemp(*Submesh.Mesh))
2155   Иначе
2157     Записывает в NewSpatialWrapper значение MakeUnique<FDynamicMeshSpatialWrapper>(MoveTemp(*Submesh.Mesh))
2161   Записывает в NewSpatialWrapper->bHasBakedTransform значение false
2162   Записывает в NewSpatialWrapper->bHasBakedScale значение true
2164   Если (Submesh.ComputedThickness < BuildOptions.DesiredMinThickness)
2166     Записывает в NewSpatialWrapper->bUseDistanceShellForWinding значение true
2167     Записывает в NewSpatialWrapper->WindingShellThickness значение 0.5 * (BuildOptions.DesiredMinThickness - Submesh.ComputedThickness)
2168     Записывает в NewSpatialWrapper->bRequiresWindingQueryFallback значение (NewSpatialWrapper->WindingShellThickness < 0.6*BuildOptions.DesiredMinThickness)
2171   Объявляет — TSharedPtr<FSpatialWrapperInfo> NewWrapperInfo = MakeShared<FSpatialWrapperInfo>();
2172   Записывает в NewWrapperInfo->SpatialWrapper значение MoveTemp(NewSpatialWrapper)
2175   Вызывает AddBuildJob(NewWrapperInfo->SpatialWrapper.Get(), SubmeshTriangleCount)
2178   Вызывает InternalListsLock.Lock()
2179   Обновляет AddedUniqueTrisCount операцией += с SubmeshTriangleCount
2180   Обновляет InstancedTrisCount операцией += с SubmeshTriangleCount * Submesh.NewTransforms.Num()
2181   Объявляет — void* UseKey = (void*)NewWrapperInfo->SpatialWrapper.Get();
2182   Вызывает SpatialAdapters.Add(UseKey, NewWrapperInfo)
2183   Вызывает InternalListsLock.Unlock()
2186   Перебор — for (FTransformSequence3d InstanceTransform : Submesh.NewTransforms)
2188     Объявляет — TUniquePtr<FActorChildMesh> ChildMesh = MakeUnique<FActorChildMesh>();
2189     Записывает в ChildMesh->SourceComponent значение nullptr
2190     Записывает в ChildMesh->ComponentType значение EActorMeshComponentType::InternallyGeneratedComponent
2191     Записывает в ChildMesh->ComponentIndex значение 0
2192     Записывает в ChildMesh->WorldTransform значение InstanceTransform
2193     Записывает в ChildMesh->bIsNonUniformScaled значение false
2195     Вызывает NewWrapperInfo->ParentMeshes.Add(ChildMesh.Get())
2196     Записывает в ChildMesh->MeshSpatial значение NewWrapperInfo->SpatialWrapper.Get()
2198     Вызывает NewActor->ChildMeshes.Add(MoveTemp(ChildMesh))
2199     Операция — NewInstancesCount++
2202   Вызывает ItemStats.SubmeshSizeCount.Add(FVector2i(SubmeshTriangleCount, Submesh.NewTransforms.Num()))
2203   Обновляет ItemStats.NewInstances операцией += с Submesh.NewTransforms.Num()
2204   Обновляет ItemStats.NewUniqueTris операцией += с SubmeshTriangleCount
2205   Обновляет ItemStats.TotalNumUniqueTris операцией += с SubmeshTriangleCount
2208   Вызывает InternalListsLock.Lock()
2209   Вызывает SceneActors.Add(MoveTemp(NewActor))
2210   Вызывает InternalListsLock.Unlock()
2213 Обновляет NumFinalUniqueTris операцией += с ItemStats.TotalNumUniqueTris
```

<a id="sym-672376"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61902::__anon577c8bf61a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 1960 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61902::__anon577c8bf61a02(int32 ci)
```

Лямбда AST · строки 1960–1979

```
1959 Захват лямбды — [&]
1961 Объявляет — const FMeshConnectedComponents::FComponent& Component = Components[ci];
1962 Объявляет — const TArray<int32>& Triangles = Component.Indices;
1963 Записывает в IsClosed[ci] значение IsClosedRegion(LocalMesh, Triangles)
1964 Если (IsClosed[ci] == false)
1966   Операция — NumNonClosed++
1969 Вызывает BestFitPlanes[ci].SetNum(NumUniqueScales)
1970 Цикл — for (int32 k = 0; k < NumUniqueScales; ++k)
1972   Объявляет — bool bIsThinUnderTransform = IsThinPlanarSubMesh<FDynamicMesh3>(LocalMesh, Triangles, UniqueScaleTransforms[k], BuildOptions.DesiredMinThickness, BestFitPlanes[ci][k]);
1973   Записывает в IsThin[ci] значение IsThin[ci] || bIsThinUnderTransform
1975 Если (IsThin[ci])
1977   Операция — NumThin++
```

<a id="sym-672377"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2223 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61b02(const FBuildJob& A, const FBuildJob& B)
```

Лямбда AST · строки 2223–2225

```
2222 Захват лямбды — []
2224 Возвращает A.TriangleCount < B.TriangleCount
```

<a id="sym-672378"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2227 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61c02(int32 i)
```

Лямбда AST · строки 2227–2239

```
2226 Захват лямбды — [&]
2230 Вызывает ToBuildQueueLock.Lock()
2231 Вызывает check(PendingBuildJobs.Num() > 0)
2232 Объявляет — FBuildJob BuildJob = PendingBuildJobs.Pop(EAllowShrinking::No);
2233 Вызывает ToBuildQueueLock.Unlock()
2234 Вызывает BuildJob.BuildWrapper->Build(BuildOptions)
2235 Если (BuildJob.BuildWrapper->GetTriangleCount() == 1)
2237   Операция — SingleTriangleMeshes++
```

<a id="sym-672379"></a>

## FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2257 · function

```
FMeshSceneAdapter::Build_FullDecompose::__anon577c8bf61d02(const FProcessedSourceMeshStats& A, const FProcessedSourceMeshStats& B)
```

Лямбда AST · строки 2257–2259

```
2256 Захват лямбды — []
2258 Возвращает A.NewUniqueTris > B.NewUniqueTris
```

<a id="sym-672380"></a>

## FMeshSceneAdapter::GetGeometryStatistics

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2278 · function

```
void FMeshSceneAdapter::GetGeometryStatistics(FStatistics & StatsOut)
```

AST · строки 2278–2301

```
2280 Записывает в StatsOut.UniqueMeshCount значение 0
2281 Записывает в StatsOut.UniqueMeshTriangleCount значение 0
2282 Вызывает ForEachSpatialWrapper([&StatsOut](TSharedPtr<FSpatialWrapperInfo> Adapter) { StatsOut.UniqueMeshCount++; StatsOut.UniqueMeshTriangleCount += (int64)Adapter->SpatialWrapper->GetTriangleCount(); })
2288 Записывает в StatsOut.InstanceMeshCount значение 0
2289 Записывает в StatsOut.InstanceMeshTriangleCount значение 0
2290 Перебор — for (const TUniquePtr<FActorAdapter>& Actor : SceneActors)
2292   Перебор — for (const TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2294     Операция — StatsOut.InstanceMeshCount++
2295     Если (ChildMesh->MeshSpatial != nullptr)
2297       Обновляет StatsOut.InstanceMeshTriangleCount операцией += с (int64)ChildMesh->MeshSpatial->GetTriangleCount()
```

<a id="sym-672381"></a>

## FMeshSceneAdapter::GetGeometryStatistics::__anon577c8bf61e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2283 · function

```
FMeshSceneAdapter::GetGeometryStatistics::__anon577c8bf61e02(TSharedPtr<FSpatialWrapperInfo> Adapter)
```

Лямбда AST · строки 2283–2286

```
2282 Захват лямбды — [&StatsOut]
2284 Операция — StatsOut.UniqueMeshCount++
2285 Обновляет StatsOut.UniqueMeshTriangleCount операцией += с (int64)Adapter->SpatialWrapper->GetTriangleCount()
```

<a id="sym-672382"></a>

## FMeshSceneAdapter::GetBoundingBox

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2304 · function

```
FAxisAlignedBox3d FMeshSceneAdapter::GetBoundingBox()
```

AST · строки 2304–2328

```
2306 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_GetBoundingBox)
2308 Если (bHaveSpatialEvaluationCache)
2310   Возвращает CachedWorldBounds
2314 Объявляет — FAxisAlignedBox3d SceneBounds = FAxisAlignedBox3d::Empty();
2315 Перебор — for (const TUniquePtr<FActorAdapter>& Actor : SceneActors)
2317   Перебор — for (const TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2319     Если (ChildMesh->MeshSpatial != nullptr)
2321       Объявляет — FAxisAlignedBox3d ChildBounds = ChildMesh->MeshSpatial->GetWorldBounds( [&](const FVector3d& P) { return ChildMesh->WorldTransform.TransformPosition(P); });
2323       Вызывает SceneBounds.Contain(ChildBounds)
2327 Возвращает SceneBounds
```

<a id="sym-672383"></a>

## FMeshSceneAdapter::GetBoundingBox::__anon577c8bf61f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2322 · function

```
FMeshSceneAdapter::GetBoundingBox::__anon577c8bf61f02(const FVector3d& P)
```

Лямбда AST · строки 2322–2322

```
2322 Захват лямбды — [&]
2322 Возвращает ChildMesh->WorldTransform.TransformPosition(P)
```

<a id="sym-672384"></a>

## FMeshSceneAdapter::CollectMeshSeedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2331 · function

```
void FMeshSceneAdapter::CollectMeshSeedPoints(TArray<FVector3d> & Points)
```

AST · строки 2331–2346

```
2333 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_CollectMeshSeedPoints)
2335 Перебор — for (const TUniquePtr<FActorAdapter>& Actor : SceneActors)
2337   Перебор — for (const TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2339     Если (ChildMesh->MeshSpatial != nullptr)
2341       Вызывает ChildMesh->MeshSpatial->CollectSeedPoints(Points, [&](const FVector3d& P) { return ChildMesh->WorldTransform.TransformPosition(P); } )
```

<a id="sym-672385"></a>

## FMeshSceneAdapter::CollectMeshSeedPoints::__anon577c8bf62002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2342 · function

```
FMeshSceneAdapter::CollectMeshSeedPoints::__anon577c8bf62002(const FVector3d& P)
```

Лямбда AST · строки 2342–2342

```
2342 Захват лямбды — [&]
2342 Возвращает ChildMesh->WorldTransform.TransformPosition(P)
```

<a id="sym-672386"></a>

## FMeshSceneAdapter::FastWindingNumber

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2348 · function

```
double FMeshSceneAdapter::FastWindingNumber(const FVector3d & P,bool bFastEarlyOutIfPossible)
```

AST · строки 2348–2386

```
2350 Вызывает check(bHaveSpatialEvaluationCache)
2352 Объявляет — double SumWinding = 0.0;
2356 Если (bSceneIsAllSolids)
2358   Если (bFastEarlyOutIfPossible)
2360     Вызывает Octree->ContainmentQueryCancellable(P, [&](int32 k) { double WindingNumber = SortedSpatials[k].Spatial->FastWindingNumber(P, SortedSpatials[k].ChildMesh->WorldTransform); SumWinding += WindingNumber; return (FMath::Abs(WindingNumber) < 0.99); // if we see an "inside" winding number we can just exit })
2367   Иначе
2369     Вызывает Octree->ContainmentQuery(P, [&](int32 k) { double WindingNumber = SortedSpatials[k].Spatial->FastWindingNumber(P, SortedSpatials[k].ChildMesh->WorldTransform); SumWinding += WindingNumber; })
2376 Иначе
2378   Перебор — for (const FSpatialCacheInfo& SpatialInfo : SortedSpatials)
2380     Объявляет — double WindingNumber = SpatialInfo.Spatial->FastWindingNumber(P, SpatialInfo.ChildMesh->WorldTransform);
2381     Обновляет SumWinding операцией += с WindingNumber
2385 Возвращает SumWinding
```

<a id="sym-672387"></a>

## FMeshSceneAdapter::FastWindingNumber::__anon577c8bf62102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2361 · function

```
FMeshSceneAdapter::FastWindingNumber::__anon577c8bf62102(int32 k)
```

Лямбда AST · строки 2361–2365

```
2360 Захват лямбды — [&]
2362 Объявляет — double WindingNumber = SortedSpatials[k].Spatial->FastWindingNumber(P, SortedSpatials[k].ChildMesh->WorldTransform);
2363 Обновляет SumWinding операцией += с WindingNumber
2364 Возвращает (FMath::Abs(WindingNumber) < 0.99)
```

<a id="sym-672388"></a>

## FMeshSceneAdapter::FastWindingNumber::__anon577c8bf62202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2370 · function

```
FMeshSceneAdapter::FastWindingNumber::__anon577c8bf62202(int32 k)
```

Лямбда AST · строки 2370–2373

```
2369 Захват лямбды — [&]
2371 Объявляет — double WindingNumber = SortedSpatials[k].Spatial->FastWindingNumber(P, SortedSpatials[k].ChildMesh->WorldTransform);
2372 Обновляет SumWinding операцией += с WindingNumber
```

<a id="sym-672389"></a>

## FMeshSceneAdapter::BuildSpatialEvaluationCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2390 · function

```
void FMeshSceneAdapter::BuildSpatialEvaluationCache()
```

AST · строки 2390–2461

```
2392 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_BuildSpatialEvaluationCache)
2395 Вызывает ForEachSpatialWrapper([](TSharedPtr<FSpatialWrapperInfo> Adapter) { FSpatialWrapperInfo& WrapperInfo = *Adapter; IMeshSpatialWrapper* SpatialWrapper = WrapperInfo.SpatialWrapper.Get(); for (FActorChildMesh* MeshInstance : WrapperInfo.ParentMeshes) { if (ensure(MeshInstance->MeshSpatial == SpatialWrapper) == false) { UE_LOGF(LogGeometry, Warning, "FMeshSceneAdapter::BuildSpatialEvaluationCache: broken MeshSpatial link found!"); } } })
2409 Вызывает SortedSpatials.Reset()
2410 Перебор — for (const TUniquePtr<FActorAdapter>& Actor : SceneActors)
2412   Перебор — for (const TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2414     Если (ChildMesh->MeshSpatial != nullptr)
2416       Объявляет — FSpatialCacheInfo Cache;
2417       Записывает в Cache.Actor значение Actor.Get()
2418       Записывает в Cache.ChildMesh значение ChildMesh.Get()
2419       Записывает в Cache.Spatial значение ChildMesh->MeshSpatial
2420       Вызывает SortedSpatials.Add(Cache)
2426 Вызывает SortedSpatials.Sort([&](const FSpatialCacheInfo& A, const FSpatialCacheInfo& B) { return A.Spatial < B.Spatial; })
2431 Объявляет — int32 NumSpatials = SortedSpatials.Num();
2432 Записывает в CachedWorldBounds значение FAxisAlignedBox3d::Empty()
2434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_BuildSpatialEvaluationCache_Bounds)
2435 Вызывает ParallelFor(SortedSpatials.Num(), [&](int32 k) { SortedSpatials[k].Bounds = SortedSpatials[k].Spatial->GetWorldBounds( [&](const FVector3d& P) { return SortedSpatials[k].ChildMesh->WorldTransform.TransformPosition(P); }); })
2441 Перебор — for (const FSpatialCacheInfo& Cache : SortedSpatials)
2443   Вызывает CachedWorldBounds.Contain(Cache.Bounds)
2449 Записывает в Octree значение MakeShared<FSparseDynamicOctree3>()
2450 Записывает в Octree->RootDimension значение CachedWorldBounds.MaxDim() / 4.0
2451 Вызывает Octree->SetMaxTreeDepth(5)
2453 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_BuildSpatialEvaluationCache_OctreeInserts)
2454 Цикл — for (int32 k = 0; k < NumSpatials; ++k)
2456   Вызывает Octree->InsertObject(k, SortedSpatials[k].Bounds)
2460 Записывает в bHaveSpatialEvaluationCache значение true
```

<a id="sym-672390"></a>

## FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2396 · function

```
FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62302(TSharedPtr<FSpatialWrapperInfo> Adapter)
```

Лямбда AST · строки 2396–2406

```
2395 Захват лямбды — []
2397 Объявляет — FSpatialWrapperInfo& WrapperInfo = *Adapter;
2398 Объявляет — IMeshSpatialWrapper* SpatialWrapper = WrapperInfo.SpatialWrapper.Get();
2399 Перебор — for (FActorChildMesh* MeshInstance : WrapperInfo.ParentMeshes)
2401   Если (ensure(MeshInstance->MeshSpatial == SpatialWrapper) == false)
2403     Вызывает UE_LOGF(LogGeometry, Warning, "FMeshSceneAdapter::BuildSpatialEvaluationCache: broken MeshSpatial link found!")
```

<a id="sym-672391"></a>

## FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2427 · function

```
FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62402(const FSpatialCacheInfo& A, const FSpatialCacheInfo& B)
```

Лямбда AST · строки 2427–2429

```
2426 Захват лямбды — [&]
2428 Возвращает A.Spatial < B.Spatial
```

<a id="sym-672392"></a>

## FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2436 · function

```
FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62502(int32 k)
```

Лямбда AST · строки 2436–2439

```
2435 Захват лямбды — [&]
2437 Записывает в SortedSpatials[k].Bounds значение SortedSpatials[k].Spatial->GetWorldBounds( [&](const FVector3d& P) { return SortedSpatials[k].ChildMesh->WorldTransform.TransformPosition(P); })
```

<a id="sym-672393"></a>

## FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62502::__anon577c8bf62602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2438 · function

```
FMeshSceneAdapter::BuildSpatialEvaluationCache::__anon577c8bf62502::__anon577c8bf62602(const FVector3d& P)
```

Лямбда AST · строки 2438–2438

```
2438 Захват лямбды — [&]
2438 Возвращает SortedSpatials[k].ChildMesh->WorldTransform.TransformPosition(P)
```

<a id="sym-672394"></a>

## FMeshSceneAdapter::FindNearestRayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2465 · function

```
bool FMeshSceneAdapter::FindNearestRayIntersection(const FRay3d & WorldRay,FMeshSceneRayHit & HitResultOut)
```

AST · строки 2465–2497

```
2467 Вызывает check(bHaveSpatialEvaluationCache)
2469 Объявляет — int32 HitObjectID = Octree->FindNearestHitObject(WorldRay, [&](int32 idx) { return SortedSpatials[idx].Bounds; }, [&](int idx, const FRay3d& Ray) { FMeshSceneRayHit LocalHitResult; FSpatialCacheInfo& CacheInfo = SortedSpatials[idx]; if (CacheInfo.Spatial->RayIntersection(Ray, CacheInfo.ChildMesh->WorldTransform, LocalHitResult)) { return LocalHitResult.RayDistance; } return TNumericLimits<double>::Max(); });
2481 Если (HitObjectID >= 0)
2483   Объявляет — FSpatialCacheInfo& CacheInfo = SortedSpatials[HitObjectID];
2484   Объявляет — bool bHit = CacheInfo.Spatial->RayIntersection(WorldRay, CacheInfo.ChildMesh->WorldTransform, HitResultOut);
2485   Если (ensure(bHit))
2487     Записывает в HitResultOut.HitActor значение CacheInfo.Actor->SourceActor
2488     Записывает в HitResultOut.HitComponent значение CacheInfo.ChildMesh->SourceComponent
2489     Записывает в HitResultOut.HitComponentElementIndex значение CacheInfo.ChildMesh->ComponentIndex
2490     Записывает в HitResultOut.Ray значение WorldRay
2491     Записывает в HitResultOut.LocalToWorld значение CacheInfo.ChildMesh->WorldTransform
2492     Возвращает true
2496 Возвращает false
```

<a id="sym-672395"></a>

## FMeshSceneAdapter::FindNearestRayIntersection::__anon577c8bf62702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2470 · function

```
FMeshSceneAdapter::FindNearestRayIntersection::__anon577c8bf62702(int32 idx)
```

Лямбда AST · строки 2470–2470

```
2470 Захват лямбды — [&]
2470 Возвращает SortedSpatials[idx].Bounds
```

<a id="sym-672396"></a>

## FMeshSceneAdapter::FindNearestRayIntersection::__anon577c8bf62802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2471 · function

```
FMeshSceneAdapter::FindNearestRayIntersection::__anon577c8bf62802(int idx, const FRay3d& Ray)
```

Лямбда AST · строки 2471–2479

```
2471 Захват лямбды — [&]
2472 Объявляет — FMeshSceneRayHit LocalHitResult;
2473 Объявляет — FSpatialCacheInfo& CacheInfo = SortedSpatials[idx];
2474 Если (CacheInfo.Spatial->RayIntersection(Ray, CacheInfo.ChildMesh->WorldTransform, LocalHitResult))
2476   Возвращает LocalHitResult.RayDistance
2478 Возвращает TNumericLimits<double>::Max()
```

<a id="sym-672397"></a>

## FMeshSceneAdapter::FastUpdateTransforms

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2501 · function

```
void FMeshSceneAdapter::FastUpdateTransforms(bool bRebuildSpatialCache)
```

AST · строки 2501–2548

```
2503 Перебор — for (TUniquePtr<FActorAdapter>& Actor : SceneActors)
2505   Перебор — for (TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2507     Записывает в ChildMesh->WorldTransform значение FTransformSequence3d()
2509     Если ((ChildMesh->ComponentType == EActorMeshComponentType::InstancedStaticMesh) || (ChildMesh->ComponentType == EActorMeshComponentType::HierarchicalInstancedStaticMesh))
2512       Объявляет — UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(ChildMesh->SourceComponent);
2513       Если (ISMComponent->IsValidInstance(ChildMesh->ComponentIndex))
2515         Объявляет — FTransform InstanceTransform;
2516         Вызывает ISMComponent->GetInstanceTransform(ChildMesh->ComponentIndex, InstanceTransform, true)
2517         Вызывает ChildMesh->WorldTransform.Append(InstanceTransform)
2518         Записывает в ChildMesh->bIsNonUniformScaled значение ChildMesh->WorldTransform.HasNonUniformScale()
2521     Иначе
2521       Если ((ChildMesh->ComponentType == EActorMeshComponentType::StaticMesh) || (ChildMesh->ComponentType == EActorMeshComponentType::SplineStaticMesh))
2524         Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ChildMesh->SourceComponent);
2525         Вызывает ChildMesh->WorldTransform.Append(StaticMeshComponent->GetComponentTransform())
2526         Записывает в ChildMesh->bIsNonUniformScaled значение ChildMesh->WorldTransform.HasNonUniformScale()
2532 Записывает в bHaveSpatialEvaluationCache значение false
2536 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshScene_FastUpdateTransforms_ActorBounds)
2537 Вызывает ParallelFor(SceneActors.Num(), [&](int32 i) { UpdateActorBounds(*SceneActors[i]); })
2543 Если (bRebuildSpatialCache)
2545   Вызывает BuildSpatialEvaluationCache()
```

<a id="sym-672398"></a>

## FMeshSceneAdapter::FastUpdateTransforms::__anon577c8bf62902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2538 · function

```
FMeshSceneAdapter::FastUpdateTransforms::__anon577c8bf62902(int32 i)
```

Лямбда AST · строки 2538–2540

```
2537 Захват лямбды — [&]
2539 Вызывает UpdateActorBounds(*SceneActors[i])
```

<a id="sym-672399"></a>

## FMeshSceneAdapter::GetMeshBoundingBoxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2552 · function

```
void FMeshSceneAdapter::GetMeshBoundingBoxes(TArray<FAxisAlignedBox3d> & Bounds)
```

AST · строки 2552–2576

```
2554 Если (bHaveSpatialEvaluationCache)
2556   Перебор — for (FSpatialCacheInfo& CacheInfo : SortedSpatials)
2558     Вызывает Bounds.Add(CacheInfo.Bounds)
2561 Иначе
2563   Перебор — for (const TUniquePtr<FActorAdapter>& Actor : SceneActors)
2565     Перебор — for (const TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2567       Если (ChildMesh->MeshSpatial != nullptr)
2569         Объявляет — FAxisAlignedBox3d ChildBounds = ChildMesh->MeshSpatial->GetWorldBounds( [&](const FVector3d& P) { return ChildMesh->WorldTransform.TransformPosition(P); });
2571         Вызывает Bounds.Add(ChildBounds)
```

<a id="sym-672400"></a>

## FMeshSceneAdapter::GetMeshBoundingBoxes::__anon577c8bf62a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2570 · function

```
FMeshSceneAdapter::GetMeshBoundingBoxes::__anon577c8bf62a02(const FVector3d& P)
```

Лямбда AST · строки 2570–2570

```
2570 Захват лямбды — [&]
2570 Возвращает ChildMesh->WorldTransform.TransformPosition(P)
```

<a id="sym-672401"></a>

## FMeshSceneAdapter::GetMeshBoundingBox

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2579 · function

```
FAxisAlignedBox3d FMeshSceneAdapter::GetMeshBoundingBox(UActorComponent * Component,int32 ComponentIndex)
```

AST · строки 2579–2596

```
2582 Вызывает check(bHaveSpatialEvaluationCache)
2584 Перебор — for (FSpatialCacheInfo& CacheInfo : SortedSpatials)
2586   Если (CacheInfo.ChildMesh->SourceComponent == Component)
2588     Если (ComponentIndex == -1 || ComponentIndex == CacheInfo.ChildMesh->ComponentIndex )
2590       Возвращает CacheInfo.Bounds
2595 Возвращает FAxisAlignedBox3d(FVector3d::Zero(), 1.0)
```

<a id="sym-672402"></a>

## FMeshSceneAdapter::GetAccumulatedMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2600 · function

```
void FMeshSceneAdapter::GetAccumulatedMesh(FDynamicMesh3 & AccumMesh)
```

AST · строки 2600–2612

```
2602 Перебор — for (const TUniquePtr<FActorAdapter>& Actor : SceneActors)
2604   Перебор — for (const TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2606     Если (ChildMesh->MeshSpatial != nullptr)
2608       Вызывает ChildMesh->MeshSpatial->AppendMesh(AccumMesh, ChildMesh->WorldTransform)
```

<a id="sym-672403"></a>

## FMeshSceneAdapter::GenerateBaseClosingMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2617 · function

```
void FMeshSceneAdapter::GenerateBaseClosingMesh(double BaseHeight,double ExtrudeHeight)
```

AST · строки 2617–2739

```
2619 Объявляет — FAxisAlignedBox3d WorldBounds = GetBoundingBox();
2620 Объявляет — FInterval1d ZRange(WorldBounds.Min.Z, WorldBounds.Min.Z + BaseHeight);
2622 Объявляет — TArray<FActorChildMesh*> AllChildMeshes;
2623 Перебор — for (TUniquePtr<FActorAdapter>& Actor : SceneActors)
2625   Перебор — for (TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2627     Если (ChildMesh->MeshSpatial != nullptr)
2629       Вызывает AllChildMeshes.Add(ChildMesh.Get())
2634 Объявляет — TArray<FVector2d> WorldHullPoints;
2635 Объявляет — FCriticalSection WorldHullPointsLock;
2637 Объявляет — int32 NumChildren = AllChildMeshes.Num();
2638 Вызывает ParallelFor(NumChildren, [&](int32 ci) { FActorChildMesh* ChildMesh = AllChildMeshes[ci]; TArray<FVector2d> LocalHullPoints; ChildMesh->MeshSpatial->ProcessVerticesInWorld([&](const FVector3d& WorldPos) { if (ZRange.Contains(WorldPos.Z)) { LocalHullPoints.Add(FVector2d(WorldPos.X, WorldPos.Y)); } return true; }, ChildMesh->WorldTransform); if (LocalHullPoints.Num() > 0) { FConvexHull2d HullSolver; if (HullSolver.Solve(LocalHullPoints)) { WorldHullPointsLock.Lock(); for (int32 idx : HullSolver.GetPolygonIndices()) { WorldHullPoints.Add(LocalHullPoints[idx]); } WorldHullPointsLock.Unlock(); } } })
2666 Объявляет — FConvexHull2d FinalHullSolver;
2667 Объявляет — bool bOK = FinalHullSolver.Solve(WorldHullPoints);
2668 Если (bOK == false)
2670   Вызывает UE_LOGF(LogTemp, Warning, "[FMeshSceneAdapter::GenerateBaseClosingMesh] failed to solve convex hull")
2671   Завершает вызов без значения
2673 Объявляет — FPolygon2d ConvexHullPoly;
2674 Перебор — for (int32 idx : FinalHullSolver.GetPolygonIndices())
2676   Вызывает ConvexHullPoly.AppendVertex(WorldHullPoints[idx])
2678 Если (ConvexHullPoly.VertexCount() < 2)
2680   Вызывает UE_LOGF(LogTemp, Warning, "[FMeshSceneAdapter::GenerateBaseClosingMesh] convex hull is degenerate")
2681   Завершает вызов без значения
2684 Объявляет — FPlanarPolygonMeshGenerator MeshGen;
2685 Записывает в MeshGen.Polygon значение ConvexHullPoly
2686 Объявляет — FDynamicMesh3 BasePolygonMesh(&MeshGen.Generate());
2687 Вызывает MeshTransforms::Translate(BasePolygonMesh, ZRange.Min * FVector3d::UnitZ())
2689 Если (ExtrudeHeight == 0)
2691   Вызывает BasePolygonMesh.ReverseOrientation()
2692   Записывает в bSceneIsAllSolids значение false
2694 Иначе
2696   Объявляет — FOffsetMeshRegion Offset(&BasePolygonMesh);
2697   Перебор — for (int32 tid : BasePolygonMesh.TriangleIndicesItr())
2699     Вызывает Offset.Triangles.Add(tid)
2701   Записывает в Offset.ExtrusionVectorType значение FOffsetMeshRegion::EVertexExtrusionVectorType::SelectionTriNormalsAngleWeightedAverage
2702   Записывает в Offset.DefaultOffsetDistance значение ExtrudeHeight
2703   Записывает в Offset.bIsPositiveOffset значение (ExtrudeHeight > 0)
2704   Вызывает Offset.Apply()
2711 Объявляет — TUniquePtr<FActorAdapter> ActorAdapter = MakeUnique<FActorAdapter>();
2712 Записывает в ActorAdapter->SourceActor значение nullptr
2714 Объявляет — TUniquePtr<FActorChildMesh> ChildMesh = MakeUnique<FActorChildMesh>();
2715 Записывает в ChildMesh->SourceComponent значение nullptr
2717 Записывает в ChildMesh->ComponentType значение EActorMeshComponentType::InternallyGeneratedComponent
2718 Записывает в ChildMesh->ComponentIndex значение 0
2720 Записывает в ChildMesh->bIsNonUniformScaled значение false
2722 Объявляет — TSharedPtr<FSpatialWrapperInfo> NewWrapperInfo = MakeShared<FSpatialWrapperInfo>();
2723 Вызывает SpatialAdapters.Add(ChildMesh.Get(), NewWrapperInfo)
2724 Объявляет — TUniquePtr<FDynamicMeshSpatialWrapper> DynamicMeshWrapper = MakeUnique<FDynamicMeshSpatialWrapper>();
2726 Записывает в DynamicMeshWrapper->Mesh значение MoveTemp(BasePolygonMesh)
2727 Записывает в DynamicMeshWrapper->bHasBakedTransform значение DynamicMeshWrapper->bHasBakedScale = true
2728 Объявляет — FMeshSceneAdapterBuildOptions UseBuildOptions;
2729 Вызывает DynamicMeshWrapper->Build(UseBuildOptions)
2732 Записывает в NewWrapperInfo->SpatialWrapper значение MoveTemp(DynamicMeshWrapper)
2733 Вызывает NewWrapperInfo->ParentMeshes.Add(ChildMesh.Get())
2734 Записывает в ChildMesh->MeshSpatial значение NewWrapperInfo->SpatialWrapper.Get()
2735 Вызывает ActorAdapter->ChildMeshes.Add(MoveTemp(ChildMesh))
2736 Вызывает UpdateActorBounds(*ActorAdapter)
2737 Вызывает SceneActors.Add(MoveTemp(ActorAdapter))
```

<a id="sym-672404"></a>

## FMeshSceneAdapter::GenerateBaseClosingMesh::__anon577c8bf62b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2639 · function

```
FMeshSceneAdapter::GenerateBaseClosingMesh::__anon577c8bf62b02(int32 ci)
```

Лямбда AST · строки 2639–2664

```
2638 Захват лямбды — [&]
2640 Объявляет — FActorChildMesh* ChildMesh = AllChildMeshes[ci];
2641 Объявляет — TArray<FVector2d> LocalHullPoints;
2642 Вызывает ChildMesh->MeshSpatial->ProcessVerticesInWorld([&](const FVector3d& WorldPos) { if (ZRange.Contains(WorldPos.Z)) { LocalHullPoints.Add(FVector2d(WorldPos.X, WorldPos.Y)); } return true; }, ChildMesh->WorldTransform)
2651 Если (LocalHullPoints.Num() > 0)
2653   Объявляет — FConvexHull2d HullSolver;
2654   Если (HullSolver.Solve(LocalHullPoints))
2656     Вызывает WorldHullPointsLock.Lock()
2657     Перебор — for (int32 idx : HullSolver.GetPolygonIndices())
2659       Вызывает WorldHullPoints.Add(LocalHullPoints[idx])
2661     Вызывает WorldHullPointsLock.Unlock()
```

<a id="sym-672405"></a>

## FMeshSceneAdapter::GenerateBaseClosingMesh::__anon577c8bf62b02::__anon577c8bf62c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2643 · function

```
FMeshSceneAdapter::GenerateBaseClosingMesh::__anon577c8bf62b02::__anon577c8bf62c02(const FVector3d& WorldPos)
```

Лямбда AST · строки 2643–2649

```
2642 Захват лямбды — [&]
2644 Если (ZRange.Contains(WorldPos.Z))
2646   Вызывает LocalHullPoints.Add(FVector2d(WorldPos.X, WorldPos.Y))
2648 Возвращает true
```

<a id="sym-672406"></a>

## FMeshSceneAdapter::ParallelMeshVertexEnumeration

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2743 · function

```
void FMeshSceneAdapter::ParallelMeshVertexEnumeration(TFunctionRef<bool (int32 NumMeshes)> InitializeFunc,TFunctionRef<bool (int32 MeshIndex,AActor * SourceActor,const FActorChildMesh * ChildMeshInfo,const FAxisAlignedBox3d & WorldBounds)> MeshFilterFunc,TFunctionRef<bool (int32 MeshIndex,AActor * SourceActor,const FActorChildMesh * ChildMeshInfo,const FVector3d & WorldPos)> PerVertexFunc,bool bForceSingleThreaded)
```

AST · строки 2743–2777

```
2749 Объявляет — int32 N = SortedSpatials.Num();
2750 Если (InitializeFunc(N) == false)
2752   Завершает вызов без значения
2755 Объявляет — bool bSingleThread = bForceSingleThreaded || (CVarMeshSceneAdapterDisableMultiThreading.GetValueOnAnyThread() != 0);
2757 Вызывает ParallelFor(N, [&](int32 Index) { const FSpatialCacheInfo& CacheInfo = SortedSpatials[Index]; bool bContinue = MeshFilterFunc(Index, CacheInfo.Actor->SourceActor, CacheInfo.ChildMesh, CacheInfo.Bounds); if (!bContinue) { return; } FTransformSequence3d WorldTransform = CacheInfo.ChildMesh->WorldTransform; CacheInfo.Spatial->ProcessVerticesInWorld([&](const FVector3d& WorldPos) { bContinue = PerVertexFunc(Index, CacheInfo.Actor->SourceActor, CacheInfo.ChildMesh, WorldPos); return bContinue; }, WorldTransform); }, bSingleThread ? EParallelForFlags::ForceSingleThread : EParallelForFlags::Unbalanced )
```

<a id="sym-672407"></a>

## FMeshSceneAdapter::ParallelMeshVertexEnumeration::__anon577c8bf62d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2758 · function

```
FMeshSceneAdapter::ParallelMeshVertexEnumeration::__anon577c8bf62d02(int32 Index)
```

Лямбда AST · строки 2758–2774

```
2757 Захват лямбды — [&]
2759 Объявляет — const FSpatialCacheInfo& CacheInfo = SortedSpatials[Index];
2761 Объявляет — bool bContinue = MeshFilterFunc(Index, CacheInfo.Actor->SourceActor, CacheInfo.ChildMesh, CacheInfo.Bounds);
2762 Если (!bContinue)
2764   Завершает вызов без значения
2767 Объявляет — FTransformSequence3d WorldTransform = CacheInfo.ChildMesh->WorldTransform;
2768 Вызывает CacheInfo.Spatial->ProcessVerticesInWorld([&](const FVector3d& WorldPos) { bContinue = PerVertexFunc(Index, CacheInfo.Actor->SourceActor, CacheInfo.ChildMesh, WorldPos); return bContinue; }, WorldTransform)
```

<a id="sym-672408"></a>

## FMeshSceneAdapter::ParallelMeshVertexEnumeration::__anon577c8bf62d02::__anon577c8bf62e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2769 · function

```
FMeshSceneAdapter::ParallelMeshVertexEnumeration::__anon577c8bf62d02::__anon577c8bf62e02(const FVector3d& WorldPos)
```

Лямбда AST · строки 2769–2772

```
2768 Захват лямбды — [&]
2770 Записывает в bContinue значение PerVertexFunc(Index, CacheInfo.Actor->SourceActor, CacheInfo.ChildMesh, WorldPos)
2771 Возвращает bContinue
```

<a id="sym-672409"></a>

## FMeshSceneAdapter::ProcessActorChildMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/MeshSceneAdapter.cpp, строка 2779 · function

```
void FMeshSceneAdapter::ProcessActorChildMeshes(TFunctionRef<void (const FActorAdapter * ActorAdapter,const FActorChildMesh * ChildMesh)> ProcessFunc)
```

AST · строки 2779–2794

```
2781 Перебор — for (const TUniquePtr<FActorAdapter>& Actor : SceneActors)
2783   Если (Actor)
2785     Перебор — for (const TUniquePtr<FActorChildMesh>& ChildMesh : Actor->ChildMeshes)
2787       Если (ChildMesh)
2789         Вызывает ProcessFunc(Actor.Get(), ChildMesh.Get())
```

<a id="sym-672410"></a>

## FSceneCapturePhotoSet::FSceneCapturePhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 11 · function

```
FSceneCapturePhotoSet::FSceneCapturePhotoSet()
```

AST · строки 11–25

```
14 Вызывает ForEachCaptureType([this](ERenderCaptureType CaptureType) { bool bIsDisabled = ( CaptureType == ERenderCaptureType::DeviceDepth || CaptureType == ERenderCaptureType::Roughness || CaptureType == ERenderCaptureType::Specular || CaptureType == ERenderCaptureType::Metallic); PhotoSetStatus[CaptureType] = bIsDisabled ? ECaptureTypeStatus::Disabled : ECaptureTypeStatus::Pending; RenderCaptureConfig[CaptureType] = GetDefaultRenderCaptureConfig(CaptureType); })
```

<a id="sym-672411"></a>

## FSceneCapturePhotoSet::FSceneCapturePhotoSet::__anon53f7a7120102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 15 · function

```
FSceneCapturePhotoSet::FSceneCapturePhotoSet::__anon53f7a7120102(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 15–24

```
14 Захват лямбды — [this]
16 Объявляет — bool bIsDisabled = ( CaptureType == ERenderCaptureType::DeviceDepth || CaptureType == ERenderCaptureType::Roughness || CaptureType == ERenderCaptureType::Specular || CaptureType == ERenderCaptureType::Metallic);
21 Записывает в PhotoSetStatus[CaptureType] значение bIsDisabled ? ECaptureTypeStatus::Disabled : ECaptureTypeStatus::Pending
23 Записывает в RenderCaptureConfig[CaptureType] значение GetDefaultRenderCaptureConfig(CaptureType)
```

<a id="sym-672412"></a>

## FSceneCapturePhotoSet::SetCaptureSceneActors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 27 · function

```
void FSceneCapturePhotoSet::SetCaptureSceneActors(UWorld * World,const TArray<AActor * > & Actors)
```

Передаёт управление SetCaptureSceneActorsAndComponents с аргументами World, Actors, {}. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает SetCaptureSceneActorsAndComponents(World, Actors, {})
```

<a id="sym-672413"></a>

## FSceneCapturePhotoSet::SetCaptureSceneComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 32 · function

```
void FSceneCapturePhotoSet::SetCaptureSceneComponents(UWorld * World,const TArray<UActorComponent * > & Components)
```

Передаёт управление SetCaptureSceneActorsAndComponents с аргументами World, {}, Components. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает SetCaptureSceneActorsAndComponents(World, {}, Components)
```

<a id="sym-672414"></a>

## FSceneCapturePhotoSet::SetCaptureSceneActorsAndComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 37 · function

```
void FSceneCapturePhotoSet::SetCaptureSceneActorsAndComponents(UWorld * World,const TArray<AActor * > & Actors,const TArray<UActorComponent * > & Components)
```

AST · строки 37–58

```
39 Если (this->TargetWorld != World || this->VisibleActors != Actors || this->VisibleComponents != Components)
41   Вызывает ForEachCaptureType([this](ERenderCaptureType CaptureType) { if (PhotoSetStatus[CaptureType] != ECaptureTypeStatus::Disabled) { PhotoSetStatus[CaptureType] = ECaptureTypeStatus::Pending; } })
50   Вызывает EmptyAllPhotoSets()
53   Вызывает PhotoSetParams.Empty()
55 Записывает в this->TargetWorld значение World
56 Записывает в this->VisibleActors значение Actors
57 Записывает в this->VisibleComponents значение Components
```

<a id="sym-672415"></a>

## FSceneCapturePhotoSet::SetCaptureSceneActorsAndComponents::__anon53f7a7120202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 42 · function

```
FSceneCapturePhotoSet::SetCaptureSceneActorsAndComponents::__anon53f7a7120202(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — [this]
43 Если (PhotoSetStatus[CaptureType] != ECaptureTypeStatus::Disabled)
45   Записывает в PhotoSetStatus[CaptureType] значение ECaptureTypeStatus::Pending
```

<a id="sym-672416"></a>

## FSceneCapturePhotoSet::GetCaptureTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 60 · function

```
UWorld * FSceneCapturePhotoSet::GetCaptureTargetWorld()
```

AST · строки 60–63

```
62 Возвращает TargetWorld
```

<a id="sym-672417"></a>

## FSceneCapturePhotoSet::SetSpatialPhotoParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 65 · function

```
void FSceneCapturePhotoSet::SetSpatialPhotoParams(const TArray<FSpatialPhotoParams> & SpatialParams)
```

AST · строки 65–81

```
68 Если (PhotoSetParams != SpatialParams)
70   Вызывает ForEachCaptureType([this](ERenderCaptureType CaptureType) { if (PhotoSetStatus[CaptureType] != ECaptureTypeStatus::Disabled) { PhotoSetStatus[CaptureType] = ECaptureTypeStatus::Pending; } })
78   Вызывает EmptyAllPhotoSets()
79   Записывает в PhotoSetParams значение SpatialParams
```

<a id="sym-672418"></a>

## FSceneCapturePhotoSet::SetSpatialPhotoParams::__anon53f7a7120302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 71 · function

```
FSceneCapturePhotoSet::SetSpatialPhotoParams::__anon53f7a7120302(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [this]
72 Если (PhotoSetStatus[CaptureType] != ECaptureTypeStatus::Disabled)
74   Записывает в PhotoSetStatus[CaptureType] значение ECaptureTypeStatus::Pending
```

<a id="sym-672419"></a>

## FSceneCapturePhotoSet::GetSpatialPhotoParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 83 · function

```
const TArray<FSpatialPhotoParams> & FSceneCapturePhotoSet::GetSpatialPhotoParams() const
```

Границы Ctags · строки 83–86

```
85 Возвращает PhotoSetParams
```

<a id="sym-672420"></a>

## FSceneCapturePhotoSet::SetCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 89 · function

```
void FSceneCapturePhotoSet::SetCaptureConfig(ERenderCaptureType CaptureType,const FRenderCaptureConfig & NewConfig)
```

AST · строки 89–101

```
91 Если (RenderCaptureConfig[CaptureType] != NewConfig)
93   Если (PhotoSetStatus[CaptureType] != ECaptureTypeStatus::Disabled)
95     Записывает в PhotoSetStatus[CaptureType] значение ECaptureTypeStatus::Pending
98   Вызывает EmptyPhotoSet(CaptureType)
99   Записывает в RenderCaptureConfig[CaptureType] значение NewConfig
```

<a id="sym-672421"></a>

## FSceneCapturePhotoSet::GetCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 103 · function

```
FRenderCaptureConfig FSceneCapturePhotoSet::GetCaptureConfig(ERenderCaptureType CaptureType) const
```

Возвращает результат индексирования RenderCaptureConfig значением CaptureType. Проверка допустимости индекса внутри оператора [] зависит от типа RenderCaptureConfig.

AST · строки 103–106

```
105 Возвращает RenderCaptureConfig[CaptureType]
```

<a id="sym-672422"></a>

## FSceneCapturePhotoSet::DisableAllCaptureTypes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 108 · function

```
void FSceneCapturePhotoSet::DisableAllCaptureTypes()
```

AST · строки 108–114

```
110 Вызывает ForEachCaptureType([this](ERenderCaptureType CaptureType) { SetCaptureTypeEnabled(CaptureType, false); })
```

<a id="sym-672423"></a>

## FSceneCapturePhotoSet::DisableAllCaptureTypes::__anon53f7a7120402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 111 · function

```
FSceneCapturePhotoSet::DisableAllCaptureTypes::__anon53f7a7120402(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this]
112 Вызывает SetCaptureTypeEnabled(CaptureType, false)
```

<a id="sym-672424"></a>

## FSceneCapturePhotoSet::SetCaptureTypeEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 117 · function

```
void FSceneCapturePhotoSet::SetCaptureTypeEnabled(ERenderCaptureType CaptureType,bool bEnable)
```

AST · строки 117–131

```
119 Если (bEnable)
121   Если (PhotoSetStatus[CaptureType] == ECaptureTypeStatus::Disabled)
123     Записывает в PhotoSetStatus[CaptureType] значение ECaptureTypeStatus::Pending
126 Иначе
128   Записывает в PhotoSetStatus[CaptureType] значение ECaptureTypeStatus::Disabled
129   Вызывает EmptyPhotoSet(CaptureType)
```

<a id="sym-672425"></a>

## FSceneCapturePhotoSet::GetCaptureTypeStatus

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 133 · function

```
FSceneCapturePhotoSet::ECaptureTypeStatus FSceneCapturePhotoSet::GetCaptureTypeStatus(ERenderCaptureType CaptureType) const
```

Возвращает результат индексирования PhotoSetStatus значением CaptureType. Проверка допустимости индекса внутри оператора [] зависит от типа PhotoSetStatus.

AST · строки 133–136

```
135 Возвращает PhotoSetStatus[CaptureType]
```

<a id="sym-672426"></a>

## FSceneCapturePhotoSet::GetSceneCaptureStatus

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 138 · function

```
FSceneCapturePhotoSet::FStatus FSceneCapturePhotoSet::GetSceneCaptureStatus() const
```

AST · строки 138–141

```
140 Возвращает PhotoSetStatus
```

<a id="sym-672427"></a>

## FSceneCapturePhotoSet::Compute

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 143 · function

```
void FSceneCapturePhotoSet::Compute()
```

AST с фрагментами · строки 143–307

```
145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SceneCapturePhotoSet::Compute)
147 Записывает в bWasCancelled значение false
149 Объявляет — int NumPending = 0;
150 Вызывает ForEachCaptureType([this, &NumPending](ERenderCaptureType CaptureType) { NumPending += static_cast<int>(PhotoSetStatus[CaptureType] == ECaptureTypeStatus::Pending); })
155 Если (NumPending == 0)
157   Завершает вызов без значения
160 Объявляет — FScopedSlowTask Progress(static_cast<float>(NumPending), LOCTEXT("CapturingScene", "Capturing Scene..."));
161 Вызывает Progress.MakeDialog(bAllowCancel)
163 Вызывает check(this->TargetWorld != nullptr)
166 Объявляет — TSet<AActor*> VisibleActorsSet(VisibleActors);
167 Объявляет — TArray<AActor*> ActorsToRegister;
168 Если (bEnforceVisibilityViaUnregister)
170   Цикл — for (TActorIterator<AActor> Actor(TargetWorld); Actor; ++Actor)
172     Если (!VisibleActorsSet.Contains(*Actor))
174       Вызывает Actor->UnregisterAllComponents()
175       Вызывает ActorsToRegister.Add(*Actor)
180 Операция — ON_SCOPE_EXIT { // Workaround for Nanite scene proxies visibility // Reregister all components we previously unregistered for (AActor* Actor : ActorsToRegister) { Actor->RegisterAllComponents(); } }
190 Объявляет — FWorldRenderCapture RenderCapture;
191 Вызывает RenderCapture.SetWorld(TargetWorld)
192 Вызывает RenderCapture.SetVisibleActorsAndComponents(VisibleActors, VisibleComponents)
193 Вызывает RenderCapture.SetEnableWriteDebugImage(bWriteDebugImages, 0, DebugImagesFolderName)
195 Объявляет — auto CapturePhoto3f = [this, &RenderCapture](ERenderCaptureType CaptureType, const FSpatialPhotoParams& Params) { FSpatialPhoto3f NewPhoto; NewPhoto.Frame = Params.Frame; NewPhoto.NearPlaneDist = Params.NearPlaneDist; NewPhoto.HorzFOVDegrees = Params.HorzFOVDegrees; NewPhoto.Dimensions = Params.Dimensions; // TODO Do something with the success boolean returned by RenderCapture.CaptureFromPosition FImageAdapter Image(&NewPhoto.Image); FRenderCaptureConfig Config = GetCaptureConfig(CaptureType); RenderCapture.SetDimensions(Params.Dimensions); RenderCapture.CaptureFromPosition(CaptureType, NewPhoto.Frame, NewPhoto.HorzFOVDegrees, NewPhoto.NearPlaneDist, Image, Config); GetPhotoSet3f(CaptureType).Add(MoveTemp(NewPhoto)); };
211 Объявляет — auto CapturePhoto1f = [this, &RenderCapture](ERenderCaptureType CaptureType, const FSpatialPhotoParams& Params) { FSpatialPhoto1f NewPhoto; NewPhoto.Frame = Params.Frame; NewPhoto.NearPlaneDist = Params.NearPlaneDist; NewPhoto.HorzFOVDegrees = Params.HorzFOVDegrees; NewPhoto.Dimensions = Params.Dimensions; // TODO Do something with the success boolean returned by RenderCapture.CaptureFromPosition FImageAdapter Image(&NewPhoto.Image); FRenderCaptureConfig Config = GetCaptureConfig(CaptureType); RenderCapture.SetDimensions(Params.Dimensions); RenderCapture.CaptureFromPosition(CaptureType, NewPhoto.Frame, NewPhoto.HorzFOVDegrees, NewPhoto.NearPlaneDist, Image, Config); GetPhotoSet1f(CaptureType).Add(MoveTemp(NewPhoto)); };
229 Объявляет — auto CapturePhotoSet = [this, &Progress]( TFunctionRef<void(ERenderCaptureType, const FSpatialPhotoParams&)> CapturePhoto, ERenderCaptureType CaptureType, const FText& TaskMessage) { if (PhotoSetStatus[CaptureType] == ECaptureTypeStatus::Pending) { Progress.EnterProgressFrame(1.f); FScopedSlowTask PhotoSetProgress(PhotoSetParams.Num(), TaskMessage); EmptyPhotoSet(CaptureType); for (const FSpatialPhotoParams& Params : PhotoSetParams) { if (Progress.ShouldCancel()) { UE_LOGF(LogGeometry, Display, "FSceneCapturePhotoSet: The pending '%ls' step was cancelled", *TaskMessage.ToString()); bWasCancelled = true; return; } PhotoSetProgress.EnterProgressFrame(1.f); CapturePhoto(CaptureType, Params); Progress.TickProgress(); } PhotoSetStatus[CaptureType] = ECaptureTypeStatus::Computed; } };
259 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_DeviceDepth)
260 Вызывает CapturePhotoSet(CapturePhoto1f, ERenderCaptureType::DeviceDepth, LOCTEXT("CapturingScene_DeviceDepth", "Capturing Device Depth"))
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_BaseColor)
265 Вызывает CapturePhotoSet(CapturePhoto3f, ERenderCaptureType::BaseColor, LOCTEXT("CapturingScene_BaseColor", "Capturing Base Color"))
269 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_WorldNormal)
270 Вызывает CapturePhotoSet(CapturePhoto3f, ERenderCaptureType::WorldNormal, LOCTEXT("CapturingScene_WorldNormal", "Capturing World Normal"))
274 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_CombinedMRS)
275 Вызывает CapturePhotoSet(CapturePhoto3f, ERenderCaptureType::CombinedMRS, LOCTEXT("CapturingScene_CombinedMRS", "Capturing Packed MRS"))
279 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_Metallic)
280 Вызывает CapturePhotoSet(CapturePhoto1f, ERenderCaptureType::Metallic, LOCTEXT("CapturingScene_Metallic", "Capturing Metallic"))
284 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_Roughness)
285 Вызывает CapturePhotoSet(CapturePhoto1f, ERenderCaptureType::Roughness, LOCTEXT("CapturingScene_Roughness", "Capturing Roughness"))
289 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_Specular)
290 Вызывает CapturePhotoSet(CapturePhoto1f, ERenderCaptureType::Specular, LOCTEXT("CapturingScene_Specular", "Capturing Specular"))
294 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_Emissive)
295 Вызывает CapturePhotoSet(CapturePhoto3f, ERenderCaptureType::Emissive, LOCTEXT("CapturingScene_Emissive", "Capturing Emissive"))
299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_Opacity)
300 Вызывает CapturePhotoSet(CapturePhoto1f, ERenderCaptureType::Opacity, LOCTEXT("CapturingScene_Opacity", "Capturing Opacity"))
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneCapturePhotoSet::Compute_SubsurfaceColor)
305 Вызывает CapturePhotoSet(CapturePhoto3f, ERenderCaptureType::SubsurfaceColor, LOCTEXT("CapturingScene_SubsurfaceColor", "Capturing Subsurface Color"))
```

<a id="sym-672428"></a>

## FSceneCapturePhotoSet::Compute::__anon53f7a7120502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 151 · function

```
FSceneCapturePhotoSet::Compute::__anon53f7a7120502(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [this, &NumPending]
152 Обновляет NumPending операцией += с static_cast<int>(PhotoSetStatus[CaptureType] == ECaptureTypeStatus::Pending)
```

<a id="sym-672429"></a>

## FSceneCapturePhotoSet::Compute::__anon53f7a7120602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 196 · function

```
FSceneCapturePhotoSet::Compute::__anon53f7a7120602(ERenderCaptureType CaptureType, const FSpatialPhotoParams& Params)
```

Лямбда AST · строки 196–209

```
195 Захват лямбды — [this, &RenderCapture]
197 Объявляет — FSpatialPhoto3f NewPhoto;
198 Записывает в NewPhoto.Frame значение Params.Frame
199 Записывает в NewPhoto.NearPlaneDist значение Params.NearPlaneDist
200 Записывает в NewPhoto.HorzFOVDegrees значение Params.HorzFOVDegrees
201 Записывает в NewPhoto.Dimensions значение Params.Dimensions
204 Объявляет — FImageAdapter Image(&NewPhoto.Image);
205 Объявляет — FRenderCaptureConfig Config = GetCaptureConfig(CaptureType);
206 Вызывает RenderCapture.SetDimensions(Params.Dimensions)
207 Вызывает RenderCapture.CaptureFromPosition(CaptureType, NewPhoto.Frame, NewPhoto.HorzFOVDegrees, NewPhoto.NearPlaneDist, Image, Config)
208 Вызывает GetPhotoSet3f(CaptureType).Add(MoveTemp(NewPhoto))
```

<a id="sym-672430"></a>

## FSceneCapturePhotoSet::Compute::__anon53f7a7120702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 212 · function

```
FSceneCapturePhotoSet::Compute::__anon53f7a7120702(ERenderCaptureType CaptureType, const FSpatialPhotoParams& Params)
```

Лямбда AST · строки 212–225

```
211 Захват лямбды — [this, &RenderCapture]
213 Объявляет — FSpatialPhoto1f NewPhoto;
214 Записывает в NewPhoto.Frame значение Params.Frame
215 Записывает в NewPhoto.NearPlaneDist значение Params.NearPlaneDist
216 Записывает в NewPhoto.HorzFOVDegrees значение Params.HorzFOVDegrees
217 Записывает в NewPhoto.Dimensions значение Params.Dimensions
220 Объявляет — FImageAdapter Image(&NewPhoto.Image);
221 Объявляет — FRenderCaptureConfig Config = GetCaptureConfig(CaptureType);
222 Вызывает RenderCapture.SetDimensions(Params.Dimensions)
223 Вызывает RenderCapture.CaptureFromPosition(CaptureType, NewPhoto.Frame, NewPhoto.HorzFOVDegrees, NewPhoto.NearPlaneDist, Image, Config)
224 Вызывает GetPhotoSet1f(CaptureType).Add(MoveTemp(NewPhoto))
```

<a id="sym-672431"></a>

## FSceneCapturePhotoSet::Compute::__anon53f7a7120802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 233 · function

```
FSceneCapturePhotoSet::Compute::__anon53f7a7120802( TFunctionRef<void(ERenderCaptureType, const FSpatialPhotoParams&)> CapturePhoto, ERenderCaptureType CaptureType, const FText& TaskMessage)
```

Лямбда AST · строки 233–256

```
229 Захват лямбды — [this, &Progress]
234 Если (PhotoSetStatus[CaptureType] == ECaptureTypeStatus::Pending)
236   Вызывает Progress.EnterProgressFrame(1.f)
237   Объявляет — FScopedSlowTask PhotoSetProgress(PhotoSetParams.Num(), TaskMessage);
239   Вызывает EmptyPhotoSet(CaptureType)
240   Перебор — for (const FSpatialPhotoParams& Params : PhotoSetParams)
242     Если (Progress.ShouldCancel())
244       Вызывает UE_LOGF(LogGeometry, Display, "FSceneCapturePhotoSet: The pending '%ls' step was cancelled", *TaskMessage.ToString())
245       Записывает в bWasCancelled значение true
246       Завершает вызов без значения
249     Вызывает PhotoSetProgress.EnterProgressFrame(1.f)
250     Вызывает CapturePhoto(CaptureType, Params)
251     Вызывает Progress.TickProgress()
254   Записывает в PhotoSetStatus[CaptureType] значение ECaptureTypeStatus::Computed
```

<a id="sym-672432"></a>

## FSceneCapturePhotoSet::OptimizePhotoSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 311 · function

```
void FSceneCapturePhotoSet::OptimizePhotoSets()
```

AST · строки 311–317

```
312 Пустое тело функции.
```

<a id="sym-672433"></a>

## FSceneCapturePhotoSet::FSceneSample::FSceneSample

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 321 · function

```
FSceneCapturePhotoSet::FSceneSample::FSceneSample()
```

Границы Ctags · строки 321–333

```
323 Записывает в HaveValues значение FRenderCaptureTypeFlags::None()
324 Записывает в BaseColor значение FVector3f(0, 0, 0)
325 Записывает в Roughness значение 0.0f
326 Записывает в Specular значение 0.0f
327 Записывает в Metallic значение 0.0f
328 Записывает в Emissive значение FVector3f(0, 0, 0)
329 Записывает в Opacity значение 0.0f
330 Записывает в SubsurfaceColor значение FVector3f(0, 0, 0)
331 Записывает в WorldNormal значение FVector3f(0, 0, 1)
332 Записывает в DeviceDepth значение 0.0f
```

<a id="sym-672434"></a>

## FSceneCapturePhotoSet::FSceneSample::GetValue3f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 335 · function

```
FVector3f FSceneCapturePhotoSet::FSceneSample::GetValue3f(ERenderCaptureType CaptureType) const
```

Границы Ctags · строки 335–361

```
337 Выбор ветви — switch (CaptureType)
339   Ветка ERenderCaptureType::BaseColor
340     Возвращает BaseColor
341   Ветка ERenderCaptureType::WorldNormal
342     Возвращает WorldNormal
343   Ветка ERenderCaptureType::Roughness
344     Возвращает Roughness * FVector3f::One()
345   Ветка ERenderCaptureType::Metallic
346     Возвращает Metallic * FVector3f::One()
347   Ветка ERenderCaptureType::Specular
348     Возвращает Specular * FVector3f::One()
349   Ветка ERenderCaptureType::Emissive
350     Возвращает Emissive
351   Ветка ERenderCaptureType::Opacity
352     Возвращает Opacity * FVector3f::One()
353   Ветка ERenderCaptureType::SubsurfaceColor
354     Возвращает SubsurfaceColor
355   Ветка ERenderCaptureType::DeviceDepth
356     Возвращает DeviceDepth * FVector3f::One()
357   Ветка default
358     Вызывает ensure(false)
360 Возвращает FVector3f::Zero()
```

<a id="sym-672435"></a>

## FSceneCapturePhotoSet::FSceneSample::GetValue4f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 363 · function

```
FVector4f FSceneCapturePhotoSet::FSceneSample::GetValue4f(ERenderCaptureType CaptureType) const
```

Границы Ctags · строки 363–391

```
365 Выбор ветви — switch (CaptureType)
367   Ветка ERenderCaptureType::BaseColor
368     Возвращает FVector4f(BaseColor.X, BaseColor.Y, BaseColor.Z, 1.0f)
369   Ветка ERenderCaptureType::WorldNormal
370     Возвращает FVector4f(WorldNormal.X, WorldNormal.Y, WorldNormal.Z, 1.0f)
371   Ветка ERenderCaptureType::Roughness
372     Возвращает FVector4f(Roughness, Roughness, Roughness, 1.0f)
373   Ветка ERenderCaptureType::Metallic
374     Возвращает FVector4f(Metallic, Metallic, Metallic, 1.0f)
375   Ветка ERenderCaptureType::Specular
376     Возвращает FVector4f(Specular, Specular, Specular, 1.0f)
377   Ветка ERenderCaptureType::CombinedMRS
378     Возвращает FVector4f(Metallic, Roughness, Specular, 1.0f)
379   Ветка ERenderCaptureType::Emissive
380     Возвращает FVector4f(Emissive.X, Emissive.Y, Emissive.Z, 1.0f)
381   Ветка ERenderCaptureType::Opacity
382     Возвращает FVector4f(Opacity, Opacity, Opacity, 1.0f)
383   Ветка ERenderCaptureType::SubsurfaceColor
384     Возвращает FVector4f(SubsurfaceColor.X, SubsurfaceColor.Y, SubsurfaceColor.Z, 1.0f)
385   Ветка ERenderCaptureType::DeviceDepth
386     Возвращает FVector4f(DeviceDepth, DeviceDepth, DeviceDepth, 1.0f)
387   Ветка default
388     Вызывает ensure(false)
390 Возвращает FVector4f::Zero()
```

<a id="sym-672436"></a>

## FSceneCapturePhotoSet::ComputeSampleLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 393 · function

```
bool FSceneCapturePhotoSet::ComputeSampleLocation(const FVector3d & Position,const FVector3d & Normal,const float ValidSampleDepthThreshold,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,int & PhotoIndex,FVector2d & PhotoCoords) const
```

AST · строки 393–499

```
401 Объявляет — double DotTolerance = -0.1;
403 Если (ValidSampleDepthThreshold > 0)
405   Вызывает check(DeviceDepthPhotoSet.Num() == PhotoSetParams.Num())
408 Записывает в PhotoIndex значение IndexConstants::InvalidID
409 Записывает в PhotoCoords значение FVector2d(0., 0.)
411 Объявляет — double MinDot = 1.0;
413 Объявляет — int32 NumPhotos = PhotoSetParams.Num();
414 Цикл — for (int32 Index = 0; Index < NumPhotos; ++Index)
416   Объявляет — const FSpatialPhotoParams& Params = PhotoSetParams[Index];
417   Вызывает check(Params.Dimensions.IsSquare())
419   Объявляет — const FViewMatrices ViewMatrices = GetRenderCaptureViewMatrices(Params.Frame, Params.HorzFOVDegrees, Params.NearPlaneDist, Params.Dimensions);
421   Объявляет — FFrame3d RenderFrame(Params.Frame.Origin, Params.Frame.Y(), Params.Frame.Z(), Params.Frame.X());
423   Объявляет — FVector3d ViewDirection = RenderFrame.Z();
424   Объявляет — double ViewDot = ViewDirection.Dot(Normal);
425   Если (ViewDot > DotTolerance || ViewDot > MinDot)
428     Переходит к следующей итерации — continue;
431   Объявляет — FFrame3d ViewPlane = RenderFrame;
432   Обновляет ViewPlane.Origin операцией += с Params.NearPlaneDist * ViewDirection
434   Объявляет — double ViewPlaneWidthWorld = Params.NearPlaneDist * FMathd::Tan(Params.HorzFOVDegrees * 0.5 * FMathd::DegToRad);
435   Объявляет — double ViewPlaneHeightWorld = ViewPlaneWidthWorld;
438   Объявляет — constexpr int NormalAxisIndex = 2;
439   Объявляет — FVector3d RayOrigin = RenderFrame.Origin;
440   Объявляет — FVector3d RayDir = Normalized(Position - RayOrigin);
441   Объявляет — FVector3d HitPoint;
442   Объявляет — bool bHit = ViewPlane.RayPlaneIntersection(RayOrigin, RayDir, NormalAxisIndex, HitPoint);
443   Если (bHit)
445     Объявляет — FVector2d DeviceXY;
446     Записывает в DeviceXY.X значение (HitPoint - ViewPlane.Origin).Dot(ViewPlane.X()) / ViewPlaneWidthWorld
447     Записывает в DeviceXY.Y значение (HitPoint - ViewPlane.Origin).Dot(ViewPlane.Y()) / ViewPlaneHeightWorld
448     Если (FMathd::Abs(DeviceXY.X) < 1 && FMathd::Abs(DeviceXY.Y) < 1)
451       Объявляет — bool bVisible = VisibilityFunction(Position, RayOrigin);
452       Если (bVisible)
454         Объявляет — FVector2d UVCoords = FRenderCaptureCoordinateConverter2D::DeviceToUV(DeviceXY);
455         Если (ValidSampleDepthThreshold > 0)
461           Объявляет — float DeviceZ = DeviceDepthPhotoSet.Get(Index).Image.NearestSampleUV(UVCoords);
462           Если (DeviceZ > 0)
465             Объявляет — FVector3d PixelPositionDevice{DeviceXY, DeviceZ};
466             Объявляет — FVector4d PixelPositionWorld = ViewMatrices.GetClipToWorld().TransformPosition(PixelPositionDevice);
467             Обновляет PixelPositionWorld операцией /= с PixelPositionWorld.W
475             Объявляет — float PixelDepth = (RayOrigin - FVector3d(PixelPositionWorld)).Length();
476             Объявляет — float SampleDepth = (RayOrigin - Position).Length();
477             Если (FMath::Abs(PixelDepth - SampleDepth) < ValidSampleDepthThreshold)
479               Записывает в PhotoCoords.X значение UVCoords.X * (double)Params.Dimensions.GetWidth()
480               Записывает в PhotoCoords.Y значение UVCoords.Y * (double)Params.Dimensions.GetHeight()
481               Записывает в PhotoIndex значение Index
482               Записывает в MinDot значение ViewDot
486         Иначе
488           Записывает в PhotoCoords.X значение UVCoords.X * (double)Params.Dimensions.GetWidth()
489           Записывает в PhotoCoords.Y значение UVCoords.Y * (double)Params.Dimensions.GetHeight()
490           Записывает в PhotoIndex значение Index
491           Записывает в MinDot значение ViewDot
498 Возвращает PhotoIndex != IndexConstants::InvalidID
```

<a id="sym-672437"></a>

## FSceneCapturePhotoSet::ComputeSample

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 501 · function

```
bool FSceneCapturePhotoSet::ComputeSample(const FRenderCaptureTypeFlags & SampleChannels,const FVector3d & Position,const FVector3d & Normal,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,FSceneSample & DefaultsInResultsOut) const
```

AST · строки 501–573

```
512 Если (SampleChannels.bBaseColor)
514   Записывает в DefaultsInResultsOut.BaseColor значение BaseColorPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.BaseColor)
516   Записывает в DefaultsInResultsOut.HaveValues.bBaseColor значение true
518 Если (SampleChannels.bRoughness)
520   Записывает в DefaultsInResultsOut.Roughness значение RoughnessPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.Roughness)
522   Записывает в DefaultsInResultsOut.HaveValues.bRoughness значение true
524 Если (SampleChannels.bSpecular)
526   Записывает в DefaultsInResultsOut.Specular значение SpecularPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.Specular)
528   Записывает в DefaultsInResultsOut.HaveValues.bSpecular значение true
530 Если (SampleChannels.bMetallic)
532   Записывает в DefaultsInResultsOut.Metallic значение MetallicPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.Metallic)
534   Записывает в DefaultsInResultsOut.HaveValues.bMetallic значение true
536 Если (SampleChannels.bCombinedMRS)
538   Объявляет — FVector3f MRSValue(DefaultsInResultsOut.Metallic, DefaultsInResultsOut.Roughness, DefaultsInResultsOut.Specular);
539   Записывает в MRSValue значение PackedMRSPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, MRSValue)
540   Записывает в DefaultsInResultsOut.Metallic значение MRSValue.X
541   Записывает в DefaultsInResultsOut.Roughness значение MRSValue.Y
542   Записывает в DefaultsInResultsOut.Specular значение MRSValue.Z
543   Записывает в DefaultsInResultsOut.HaveValues.bMetallic значение true
544   Записывает в DefaultsInResultsOut.HaveValues.bRoughness значение true
545   Записывает в DefaultsInResultsOut.HaveValues.bSpecular значение true
547 Если (SampleChannels.bEmissive)
549   Записывает в DefaultsInResultsOut.Emissive значение EmissivePhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.Emissive)
551   Записывает в DefaultsInResultsOut.HaveValues.bEmissive значение true
553 Если (SampleChannels.bOpacity)
555   Записывает в DefaultsInResultsOut.Opacity значение OpacityPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.Opacity)
557   Записывает в DefaultsInResultsOut.HaveValues.bOpacity значение true
559 Если (SampleChannels.bSubsurfaceColor)
561   Записывает в DefaultsInResultsOut.SubsurfaceColor значение SubsurfaceColorPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.SubsurfaceColor)
563   Записывает в DefaultsInResultsOut.HaveValues.bSubsurfaceColor значение true
565 Если (SampleChannels.bWorldNormal)
567   Записывает в DefaultsInResultsOut.WorldNormal значение WorldNormalPhotoSet.ComputeSample(Position, Normal, VisibilityFunction, DefaultsInResultsOut.WorldNormal)
569   Записывает в DefaultsInResultsOut.HaveValues.bWorldNormal значение true
572 Возвращает true
```

<a id="sym-672438"></a>

## FSceneCapturePhotoSet::GetSceneSamples

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 575 · function

```
void FSceneCapturePhotoSet::GetSceneSamples(FSceneSamples & OutSamples)
```

AST · строки 575–694

```
577 Если (!ensure(PhotoSetStatus.DeviceDepth == ECaptureTypeStatus::Computed))
579   Завершает вызов без значения
582 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SceneCapturePhotoSet::GetSceneSamples)
584 Цикл — for (int32 PhotoIndex = 0; PhotoIndex < GetSpatialPhotoParams().Num(); ++PhotoIndex)
586   Объявляет — const FSpatialPhotoParams& Params = GetSpatialPhotoParams()[PhotoIndex];
588   Объявляет — const FViewMatrices ViewMatrices = GetRenderCaptureViewMatrices(Params.Frame, Params.HorzFOVDegrees, Params.NearPlaneDist, Params.Dimensions);
590   Цикл — for (int64 PixelLinearIndex = 0; PixelLinearIndex < Params.Dimensions.Num(); ++PixelLinearIndex)
592     Объявляет — const FSpatialPhoto1f& DeviceDepthPhoto = GetDeviceDepthPhotoSet().Get(PhotoIndex);
594     Объявляет — const float DeviceZ = DeviceDepthPhoto.Image.GetPixel(PixelLinearIndex);
595     Объявляет — const bool bValidDeviceZ = (DeviceZ > 0) && (DeviceZ < 1);
596     Если (bValidDeviceZ)
598       Объявляет — bool bComputePointWorld = OutSamples.WorldPoint != nullptr;
599       Объявляет — bool bComputeNormalWorld = false;
600       Если (PhotoSetStatus.WorldNormal == ECaptureTypeStatus::Computed)
602         Записывает в bComputePointWorld значение bComputePointWorld || (OutSamples.WorldOrientedPoints != nullptr)
603         Записывает в bComputeNormalWorld значение (OutSamples.WorldNormal != nullptr) || (OutSamples.WorldOrientedPoints != nullptr)
606       Объявляет — FVector3f PointWorld;
607       Если (bComputePointWorld)
610         Объявляет — FVector2d DeviceXY = FRenderCaptureCoordinateConverter2D::PixelToDevice( Params.Dimensions.GetCoords(PixelLinearIndex), Params.Dimensions.GetWidth(), Params.Dimensions.GetHeight());
616         Объявляет — FVector3d PointDevice(DeviceXY, DeviceZ);
617         Объявляет — const FVector4d PointWorld4 = ViewMatrices.GetClipToWorld().TransformPosition(PointDevice);
620         Записывает в PointWorld.X значение static_cast<float>(PointWorld4.X / PointWorld4.W)
621         Записывает в PointWorld.Y значение static_cast<float>(PointWorld4.Y / PointWorld4.W)
622         Записывает в PointWorld.Z значение static_cast<float>(PointWorld4.Z / PointWorld4.W)
625       Объявляет — FVector3f NormalWorld;
626       Если (bComputeNormalWorld)
629         Объявляет — const FSpatialPhoto3f& NormalPhoto = GetWorldNormalPhotoSet().Get(PhotoIndex);
630         Объявляет — const FVector4f NormalColor = NormalPhoto.Image.GetPixel(PixelLinearIndex);
631         Записывает в NormalWorld значение 2.f * (FVector3f(NormalColor) - FVector3f(.5f))
634       Если (OutSamples.WorldPoint)
636         Вызывает OutSamples.WorldPoint->Add(PointWorld)
639       Если (PhotoSetStatus.WorldNormal == ECaptureTypeStatus::Computed)
641         Если (OutSamples.WorldNormal)
643           Вызывает OutSamples.WorldNormal->Add(NormalWorld)
646         Если (OutSamples.WorldOrientedPoints)
648           Вызывает OutSamples.WorldOrientedPoints->Add(FFrame3f(PointWorld, NormalWorld))
652       Если (PhotoSetStatus.Metallic == ECaptureTypeStatus::Computed && OutSamples.Metallic)
654         Вызывает OutSamples.Metallic->Add(GetMetallicPhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
657       Если (PhotoSetStatus.Roughness == ECaptureTypeStatus::Computed && OutSamples.Roughness)
659         Вызывает OutSamples.Roughness->Add(GetRoughnessPhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
662       Если (PhotoSetStatus.Specular == ECaptureTypeStatus::Computed && OutSamples.Specular)
664         Вызывает OutSamples.Specular->Add(GetSpecularPhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
667       Если (PhotoSetStatus.CombinedMRS == ECaptureTypeStatus::Computed && OutSamples.PackedMRS)
669         Вызывает OutSamples.PackedMRS->Add(GetPackedMRSPhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
672       Если (PhotoSetStatus.Emissive == ECaptureTypeStatus::Computed && OutSamples.Emissive)
674         Вызывает OutSamples.Emissive->Add(GetEmissivePhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
677       Если (PhotoSetStatus.BaseColor == ECaptureTypeStatus::Computed && OutSamples.BaseColor)
679         Вызывает OutSamples.BaseColor->Add(GetBaseColorPhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
682       Если (PhotoSetStatus.SubsurfaceColor == ECaptureTypeStatus::Computed && OutSamples.SubsurfaceColor)
684         Вызывает OutSamples.SubsurfaceColor->Add(GetSubsurfaceColorPhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
687       Если (PhotoSetStatus.Opacity == ECaptureTypeStatus::Computed && OutSamples.Opacity)
689         Вызывает OutSamples.Opacity->Add(GetOpacityPhotoSet().Get(PhotoIndex).Image.GetPixel(PixelLinearIndex))
```

<a id="sym-672439"></a>

## FSceneCapturePhotoSet::SetEnableVisibilityByUnregisterMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 697 · function

```
void FSceneCapturePhotoSet::SetEnableVisibilityByUnregisterMode(bool bEnable)
```

Выполняет присваивание bEnforceVisibilityViaUnregister из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 697–700

```
699 Записывает в bEnforceVisibilityViaUnregister значение bEnable
```

<a id="sym-672440"></a>

## FSceneCapturePhotoSet::EmptyAllPhotoSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 702 · function

```
void FSceneCapturePhotoSet::EmptyAllPhotoSets()
```

AST · строки 702–708

```
704 Вызывает ForEachCaptureType([this](ERenderCaptureType CaptureType) { EmptyPhotoSet(CaptureType); })
```

<a id="sym-672441"></a>

## FSceneCapturePhotoSet::EmptyAllPhotoSets::__anon53f7a7120902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 705 · function

```
FSceneCapturePhotoSet::EmptyAllPhotoSets::__anon53f7a7120902(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 705–707

```
704 Захват лямбды — [this]
706 Вызывает EmptyPhotoSet(CaptureType)
```

<a id="sym-672442"></a>

## FSceneCapturePhotoSet::SetEnableWriteDebugImages

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 710 · function

```
void FSceneCapturePhotoSet::SetEnableWriteDebugImages(bool bEnable,FString FolderName)
```

AST · строки 710–717

```
712 Записывает в bWriteDebugImages значение bEnable
713 Если (FolderName.Len() > 0)
715   Записывает в DebugImagesFolderName значение FolderName
```

<a id="sym-672443"></a>

## FSceneCapturePhotoSet::GetPhotoSet1f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 719 · function

```
FSpatialPhotoSet1f & FSceneCapturePhotoSet::GetPhotoSet1f(ERenderCaptureType CaptureType)
```

Границы Ctags · строки 719–737

```
721 Выбор ветви — switch (CaptureType)
723   Ветка ERenderCaptureType::Roughness
724     Возвращает RoughnessPhotoSet
725   Ветка ERenderCaptureType::Metallic
726     Возвращает MetallicPhotoSet
727   Ветка ERenderCaptureType::Specular
728     Возвращает SpecularPhotoSet
729   Ветка ERenderCaptureType::Opacity
730     Возвращает OpacityPhotoSet
731   Ветка ERenderCaptureType::DeviceDepth
732     Возвращает DeviceDepthPhotoSet
733   Ветка default
734     Вызывает ensure(false)
736 Возвращает RoughnessPhotoSet
```

<a id="sym-672444"></a>

## FSceneCapturePhotoSet::GetPhotoSet3f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 739 · function

```
FSpatialPhotoSet3f & FSceneCapturePhotoSet::GetPhotoSet3f(ERenderCaptureType CaptureType)
```

Границы Ctags · строки 739–757

```
741 Выбор ветви — switch (CaptureType)
743   Ветка ERenderCaptureType::BaseColor
744     Возвращает BaseColorPhotoSet
745   Ветка ERenderCaptureType::CombinedMRS
746     Возвращает PackedMRSPhotoSet
747   Ветка ERenderCaptureType::WorldNormal
748     Возвращает WorldNormalPhotoSet
749   Ветка ERenderCaptureType::Emissive
750     Возвращает EmissivePhotoSet
751   Ветка ERenderCaptureType::SubsurfaceColor
752     Возвращает SubsurfaceColorPhotoSet
753   Ветка default
754     Вызывает ensure(false)
756 Возвращает BaseColorPhotoSet
```

<a id="sym-672445"></a>

## FSceneCapturePhotoSet::EmptyPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 760 · function

```
void FSceneCapturePhotoSet::EmptyPhotoSet(ERenderCaptureType CaptureType)
```

AST · строки 760–798

```
763 Выбор ветви — switch (CaptureType)
765   Ветка ERenderCaptureType::BaseColor
766     Вызывает BaseColorPhotoSet.Empty()
767     Выходит из ближайшего цикла или switch — break;
768   Ветка ERenderCaptureType::WorldNormal
769     Вызывает WorldNormalPhotoSet.Empty()
770     Выходит из ближайшего цикла или switch — break;
771   Ветка ERenderCaptureType::Roughness
772     Вызывает RoughnessPhotoSet.Empty()
773     Выходит из ближайшего цикла или switch — break;
774   Ветка ERenderCaptureType::Metallic
775     Вызывает MetallicPhotoSet.Empty()
776     Выходит из ближайшего цикла или switch — break;
777   Ветка ERenderCaptureType::Specular
778     Вызывает SpecularPhotoSet.Empty()
779     Выходит из ближайшего цикла или switch — break;
780   Ветка ERenderCaptureType::Emissive
781     Вызывает EmissivePhotoSet.Empty()
782     Выходит из ближайшего цикла или switch — break;
783   Ветка ERenderCaptureType::CombinedMRS
784     Вызывает PackedMRSPhotoSet.Empty()
785     Выходит из ближайшего цикла или switch — break;
786   Ветка ERenderCaptureType::Opacity
787     Вызывает OpacityPhotoSet.Empty()
788     Выходит из ближайшего цикла или switch — break;
789   Ветка ERenderCaptureType::SubsurfaceColor
790     Вызывает SubsurfaceColorPhotoSet.Empty()
791     Выходит из ближайшего цикла или switch — break;
792   Ветка ERenderCaptureType::DeviceDepth
793     Вызывает DeviceDepthPhotoSet.Empty()
794     Выходит из ближайшего цикла или switch — break;
795   Ветка default
796     Вызывает ensure(false)
```

<a id="sym-672446"></a>

## UE::Geometry::ComputeStandardExteriorSpatialPhotoParameters

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneCapturePhotoSet.cpp, строка 801 · function

```
TArray<FSpatialPhotoParams> UE::Geometry::ComputeStandardExteriorSpatialPhotoParameters(UWorld * Unused,const TArray<AActor * > & Actors,const TArray<UActorComponent * > & Components,FImageDimensions PhotoDimensions,double HorizontalFOVDegrees,double NearPlaneDist,bool bFaces,bool bUpperCorners,bool bLowerCorners,bool bUpperEdges,bool bSideEdges)
```

Границы Ctags · строки 801–890

```
814 Если (Actors.IsEmpty() && Components.IsEmpty())
816   Возвращает {}
819 Объявляет — TArray<FVector3d> Directions;
820 Если (bFaces)
822   Вызывает Directions.Add(FVector3d::UnitX())
823   Вызывает Directions.Add(-FVector3d::UnitX())
824   Вызывает Directions.Add(FVector3d::UnitY())
825   Вызывает Directions.Add(-FVector3d::UnitY())
826   Вызывает Directions.Add(FVector3d::UnitZ())
827   Вызывает Directions.Add(-FVector3d::UnitZ())
829 Если (bUpperCorners)
831   Вызывает Directions.Add(Normalized(FVector3d(1, 1, -1)))
832   Вызывает Directions.Add(Normalized(FVector3d(-1, 1, -1)))
833   Вызывает Directions.Add(Normalized(FVector3d(1, -1, -1)))
834   Вызывает Directions.Add(Normalized(FVector3d(-1, -1, -1)))
836 Если (bLowerCorners)
838   Вызывает Directions.Add(Normalized(FVector3d(1, 1, 1)))
839   Вызывает Directions.Add(Normalized(FVector3d(-1, 1, 1)))
840   Вызывает Directions.Add(Normalized(FVector3d(1, -1, 1)))
841   Вызывает Directions.Add(Normalized(FVector3d(-1, -1, 1)))
843 Если (bUpperEdges)
845   Вызывает Directions.Add(Normalized(FVector3d(-1, 0, -1)))
846   Вызывает Directions.Add(Normalized(FVector3d(1, 0, -1)))
847   Вызывает Directions.Add(Normalized(FVector3d(0, -1, -1)))
848   Вызывает Directions.Add(Normalized(FVector3d(0, 1, -1)))
851 Если (bSideEdges)
853   Вызывает Directions.Add(Normalized(FVector3d(1, 1, 0)))
854   Вызывает Directions.Add(Normalized(FVector3d(-1, 1, 0)))
855   Вызывает Directions.Add(Normalized(FVector3d(1, -1, 0)))
856   Вызывает Directions.Add(Normalized(FVector3d(-1, -1, 0)))
861 Объявляет — FSphere RenderSphere;
863 Объявляет — FWorldRenderCapture RenderCapture;
864 Вызывает RenderCapture.SetVisibleActorsAndComponents(Actors, Components)
865 Записывает в RenderSphere значение RenderCapture.ComputeContainingRenderSphere(HorizontalFOVDegrees)
868 Объявляет — TArray<FSpatialPhotoParams> Result;
870 Объявляет — int32 NumDirections = Directions.Num();
871 Цикл — for (int32 di = 0; di < NumDirections; ++di)
873   Объявляет — FVector3d ViewDirection = Directions[di];
874   Вызывает ViewDirection.Normalize()
876   Объявляет — FSpatialPhotoParams Params;
877   Записывает в Params.NearPlaneDist значение NearPlaneDist
878   Записывает в Params.HorzFOVDegrees значение HorizontalFOVDegrees
879   Записывает в Params.Dimensions значение PhotoDimensions
881   Вызывает Params.Frame.AlignAxis(0, ViewDirection)
882   Вызывает Params.Frame.ConstrainedAlignAxis(2, FVector3d::UnitZ(), Params.Frame.X())
883   Записывает в Params.Frame.Origin значение RenderSphere.Center
884   Обновляет Params.Frame.Origin операцией -= с RenderSphere.W * Params.Frame.X()
886   Вызывает Result.Add(Params)
889 Возвращает Result
```

<a id="sym-672447"></a>

## UE::Local::IsHiddenComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 26 · function

```
bool UE::Local::IsHiddenComponent(UPrimitiveComponent * Component)
```

AST · строки 26–33

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Возвращает (Component != nullptr) && ( (Component->IsVisible() == false) || (Component->IsVisibleInEditor() == false) )
30   Ветка препроцессора — #else
31     Возвращает (Component != nullptr) && (Component->IsVisible() == false)
```

<a id="sym-672448"></a>

## ISceneGeometrySpatial::ISceneGeometrySpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 41 · function

```
ISceneGeometrySpatial::ISceneGeometrySpatial()
```

AST · строки 41–44

```
43 Записывает в SpatialID значение UniqueIDGenerator++
```

<a id="sym-672449"></a>

## FSceneVolumeSpatial::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 52 · prototype

```
void FSceneVolumeSpatial::Initialize(UBrushComponent * Component)
```

[Разбор связанной реализации](symbols-0673.md#sym-672458)

<a id="sym-672450"></a>

## FSceneVolumeSpatial::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 54 · prototype

```
bool FSceneVolumeSpatial::IsValid()
```

[Разбор связанной реализации](symbols-0673.md#sym-672459)

<a id="sym-672451"></a>

## FSceneVolumeSpatial::IsVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 55 · prototype

```
bool FSceneVolumeSpatial::IsVisible()
```

[Разбор связанной реализации](symbols-0673.md#sym-672460)

<a id="sym-672452"></a>

## FSceneVolumeSpatial::GetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 57 · prototype

```
UPrimitiveComponent * FSceneVolumeSpatial::GetComponent()
```

[Разбор связанной реализации](symbols-0673.md#sym-672461)

<a id="sym-672453"></a>

## FSceneVolumeSpatial::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 58 · prototype

```
FAxisAlignedBox3d FSceneVolumeSpatial::GetWorldBounds()
```

[Разбор связанной реализации](symbols-0673.md#sym-672462)

<a id="sym-672454"></a>

## FSceneVolumeSpatial::FindNearestHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 60 · prototype

```
bool FSceneVolumeSpatial::FindNearestHit(const FRay3d & WorldRay,FSceneGeometryPoint & HitResultOut,double MaxDistance=TNumericLimits<double>::Max ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672463)

<a id="sym-672455"></a>

## FSceneVolumeSpatial::GetGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 64 · prototype

```
bool FSceneVolumeSpatial::GetGeometry(EGeometryPointType GeometryType,int32 GeometryIndex,bool bWorldSpace,FVector3d & A,FVector3d & B,FVector3d & C)
```

[Разбор связанной реализации](symbols-0673.md#sym-672464)

<a id="sym-672456"></a>

## FSceneVolumeSpatial::OnGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 66 · prototype

```
void FSceneVolumeSpatial::OnGeometryModified(bool bDeferSpatialRebuild)
```

[Разбор связанной реализации](symbols-0673.md#sym-672465)

<a id="sym-672457"></a>

## FSceneVolumeSpatial::OnTransformModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 67 · prototype

```
void FSceneVolumeSpatial::OnTransformModified()
```

[Разбор связанной реализации](symbols-0673.md#sym-672466)

<a id="sym-672458"></a>

## FSceneVolumeSpatial::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 81 · function

```
void FSceneVolumeSpatial::Initialize(UBrushComponent * ComponentIn)
```

AST · строки 81–85

```
83 Записывает в this->Component значение ComponentIn
84 Записывает в bDeferredRebuildPending значение true
```

<a id="sym-672459"></a>

## FSceneVolumeSpatial::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 87 · function

```
bool FSceneVolumeSpatial::IsValid()
```

Возвращает результат Component.IsValid с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Component.IsValid(false)
```

<a id="sym-672460"></a>

## FSceneVolumeSpatial::IsVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 92 · function

```
bool FSceneVolumeSpatial::IsVisible()
```

AST · строки 92–95

```
94 Возвращает IsValid() && UE::Local::IsHiddenComponent(Component.Get()) == false
```

<a id="sym-672461"></a>

## FSceneVolumeSpatial::GetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 97 · function

```
UPrimitiveComponent * FSceneVolumeSpatial::GetComponent()
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Component.Get()
```

<a id="sym-672462"></a>

## FSceneVolumeSpatial::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 102 · function

```
FAxisAlignedBox3d FSceneVolumeSpatial::GetWorldBounds()
```

Возвращает результат FAxisAlignedBox3d с аргументами LocalBounds, Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FAxisAlignedBox3d(LocalBounds, Transform)
```

<a id="sym-672463"></a>

## FSceneVolumeSpatial::FindNearestHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 107 · function

```
bool FSceneVolumeSpatial::FindNearestHit(const FRay3d & WorldRay,FSceneGeometryPoint & HitResultOut,double MaxDistance)
```

AST · строки 107–139

```
112 Если (IsValid() == false)
114   Возвращает false
117 Если (bDeferredRebuildPending)
119   Вызывает OnGeometryModified(false)
120   Вызывает ensure(bDeferredRebuildPending == false)
123 Объявляет — FRay3d LocalRay = Transform.InverseTransformRay(WorldRay);
124 Объявляет — double RayHitT;
124 Объявляет — int32 HitTID;
124 Объявляет — FVector3d HitBaryCoords;
125 Если ( ColliderMesh.FindNearestHitTriangle(LocalRay, RayHitT, HitTID, HitBaryCoords) )
127   Записывает в HitResultOut.Component значение Component.Get()
128   Записывает в HitResultOut.Actor значение HitResultOut.Component->GetOwner()
129   Записывает в HitResultOut.GeometryIndex значение HitTID
130   Записывает в HitResultOut.GeometryType значение EGeometryPointType::Triangle
131   Записывает в HitResultOut.PointBaryCoords значение HitBaryCoords
132   Записывает в HitResultOut.LocalPoint значение LocalRay.PointAt(RayHitT)
133   Записывает в HitResultOut.WorldPoint значение Transform.TransformPosition(HitResultOut.LocalPoint)
134   Записывает в HitResultOut.Ray значение WorldRay
135   Записывает в HitResultOut.RayDistance значение WorldRay.GetParameter(HitResultOut.WorldPoint)
136   Возвращает true
138 Возвращает false
```

<a id="sym-672464"></a>

## FSceneVolumeSpatial::GetGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 142 · function

```
bool FSceneVolumeSpatial::GetGeometry(EGeometryPointType GeometryType,int32 GeometryIndex,bool bWorldSpace,FVector3d & A,FVector3d & B,FVector3d & C)
```

AST · строки 142–159

```
144 Если (GeometryType == EGeometryPointType::Triangle)
146   Если (ColliderMesh.IsTriangle(GeometryIndex))
148     Вызывает ColliderMesh.GetTriVertices(GeometryIndex, A, B, C)
149     Если (bWorldSpace)
151       Записывает в A значение Transform.TransformPosition(A)
152       Записывает в B значение Transform.TransformPosition(B)
153       Записывает в C значение Transform.TransformPosition(C)
155     Возвращает true
158 Возвращает false
```

<a id="sym-672465"></a>

## FSceneVolumeSpatial::OnGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 162 · function

```
void FSceneVolumeSpatial::OnGeometryModified(bool bDeferSpatialRebuild)
```

AST · строки 162–193

```
164 Вызывает ColliderMesh.Reset(EAllowShrinking::No)
165 Если (IsValid() == false)
167   Завершает вызов без значения
170 Записывает в Transform значение (FTransformSRT3d)Component->GetComponentTransform()
171 Записывает в LocalBounds значение FAxisAlignedBox3d( Component->CalcBounds(FTransform::Identity).GetBox() )
173 Если (bDeferSpatialRebuild)
175   Записывает в bDeferredRebuildPending значение true
176   Завершает вызов без значения
179 Объявляет — AVolume* Volume = Cast<AVolume>(Component->GetOwner());
180 Если (Volume)
182   Объявляет — UE::Conversion::FVolumeToMeshOptions Options;
183   Записывает в Options.bSetGroups значение false
184   Записывает в Options.bMergeVertices значение false
185   Записывает в Options.bAutoRepairMesh значение false
186   Записывает в Options.bOptimizeMesh значение false
187   Объявляет — FDynamicMesh3 TmpMesh;
188   Вызывает UE::Conversion::VolumeToDynamicMesh(Volume, TmpMesh, Options)
189   Вызывает ColliderMesh.Initialize(TmpMesh)
192 Записывает в bDeferredRebuildPending значение false
```

<a id="sym-672466"></a>

## FSceneVolumeSpatial::OnTransformModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 196 · function

```
void FSceneVolumeSpatial::OnTransformModified()
```

AST · строки 196–202

```
198 Если (IsValid())
200   Записывает в Transform значение (FTransformSRT3d)Component->GetComponentTransform()
```

<a id="sym-672467"></a>

## FSceneDynamicMeshSpatial::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 212 · prototype

```
void FSceneDynamicMeshSpatial::Initialize(UDynamicMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0673.md#sym-672476)

<a id="sym-672468"></a>

## FSceneDynamicMeshSpatial::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 214 · prototype

```
bool FSceneDynamicMeshSpatial::IsValid()
```

[Разбор связанной реализации](symbols-0673.md#sym-672477)

<a id="sym-672469"></a>

## FSceneDynamicMeshSpatial::IsVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 215 · prototype

```
bool FSceneDynamicMeshSpatial::IsVisible()
```

[Разбор связанной реализации](symbols-0673.md#sym-672478)

<a id="sym-672470"></a>

## FSceneDynamicMeshSpatial::GetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 217 · prototype

```
UPrimitiveComponent * FSceneDynamicMeshSpatial::GetComponent()
```

[Разбор связанной реализации](symbols-0673.md#sym-672479)

<a id="sym-672471"></a>

## FSceneDynamicMeshSpatial::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 218 · prototype

```
FAxisAlignedBox3d FSceneDynamicMeshSpatial::GetWorldBounds()
```

[Разбор связанной реализации](symbols-0673.md#sym-672480)

<a id="sym-672472"></a>

## FSceneDynamicMeshSpatial::FindNearestHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 220 · prototype

```
bool FSceneDynamicMeshSpatial::FindNearestHit(const FRay3d & WorldRay,FSceneGeometryPoint & HitResultOut,double MaxDistance=TNumericLimits<double>::Max ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672481)

<a id="sym-672473"></a>

## FSceneDynamicMeshSpatial::GetGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 224 · prototype

```
bool FSceneDynamicMeshSpatial::GetGeometry(EGeometryPointType GeometryType,int32 GeometryIndex,bool bWorldSpace,FVector3d & A,FVector3d & B,FVector3d & C)
```

[Разбор связанной реализации](symbols-0673.md#sym-672482)

<a id="sym-672474"></a>

## FSceneDynamicMeshSpatial::OnGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 226 · prototype

```
void FSceneDynamicMeshSpatial::OnGeometryModified(bool bDeferSpatialRebuild)
```

[Разбор связанной реализации](symbols-0673.md#sym-672484)

<a id="sym-672475"></a>

## FSceneDynamicMeshSpatial::OnTransformModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 227 · prototype

```
void FSceneDynamicMeshSpatial::OnTransformModified()
```

[Разбор связанной реализации](symbols-0673.md#sym-672487)

<a id="sym-672476"></a>

## FSceneDynamicMeshSpatial::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 239 · function

```
void FSceneDynamicMeshSpatial::Initialize(UDynamicMeshComponent * ComponentIn)
```

AST · строки 239–243

```
241 Записывает в this->Component значение ComponentIn
242 Записывает в bDeferredRebuildPending значение true
```

<a id="sym-672477"></a>

## FSceneDynamicMeshSpatial::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 245 · function

```
bool FSceneDynamicMeshSpatial::IsValid()
```

Возвращает результат Component.IsValid с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает Component.IsValid(false)
```

<a id="sym-672478"></a>

## FSceneDynamicMeshSpatial::IsVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 250 · function

```
bool FSceneDynamicMeshSpatial::IsVisible()
```

AST · строки 250–253

```
252 Возвращает IsValid() && UE::Local::IsHiddenComponent(Component.Get()) == false
```

<a id="sym-672479"></a>

## FSceneDynamicMeshSpatial::GetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 255 · function

```
UPrimitiveComponent * FSceneDynamicMeshSpatial::GetComponent()
```

Возвращает результат Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает Component.Get()
```

<a id="sym-672480"></a>

## FSceneDynamicMeshSpatial::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 260 · function

```
FAxisAlignedBox3d FSceneDynamicMeshSpatial::GetWorldBounds()
```

Возвращает результат FAxisAlignedBox3d с аргументами LocalBounds, Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает FAxisAlignedBox3d(LocalBounds, Transform)
```

<a id="sym-672481"></a>

## FSceneDynamicMeshSpatial::FindNearestHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 265 · function

```
bool FSceneDynamicMeshSpatial::FindNearestHit(const FRay3d & WorldRay,FSceneGeometryPoint & HitResultOut,double MaxDistance)
```

AST · строки 265–297

```
270 Если (IsValid() == false)
272   Возвращает false
275 Если (bDeferredRebuildPending)
277   Вызывает OnGeometryModified(false)
278   Вызывает ensure(bDeferredRebuildPending == false)
281 Объявляет — FRay3d LocalRay = Transform.InverseTransformRay(WorldRay);
282 Объявляет — double RayHitT;
282 Объявляет — int32 HitTID;
282 Объявляет — FVector3d HitBaryCoords;
283 Если (AABBTree.FindNearestHitTriangle(LocalRay, RayHitT, HitTID, HitBaryCoords))
285   Записывает в HitResultOut.Component значение Component.Get()
286   Записывает в HitResultOut.Actor значение HitResultOut.Component->GetOwner()
287   Записывает в HitResultOut.GeometryIndex значение HitTID
288   Записывает в HitResultOut.GeometryType значение EGeometryPointType::Triangle
289   Записывает в HitResultOut.PointBaryCoords значение HitBaryCoords
290   Записывает в HitResultOut.LocalPoint значение LocalRay.PointAt(RayHitT)
291   Записывает в HitResultOut.WorldPoint значение Transform.TransformPosition(HitResultOut.LocalPoint)
292   Записывает в HitResultOut.Ray значение WorldRay
293   Записывает в HitResultOut.RayDistance значение WorldRay.GetParameter(HitResultOut.WorldPoint)
294   Возвращает true
296 Возвращает false
```

<a id="sym-672482"></a>

## FSceneDynamicMeshSpatial::GetGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 300 · function

```
bool FSceneDynamicMeshSpatial::GetGeometry(EGeometryPointType GeometryType,int32 GeometryIndex,bool bWorldSpace,FVector3d & A,FVector3d & B,FVector3d & C)
```

AST · строки 300–325

```
302 Объявляет — bool bFound = false;
303 Если (GeometryType == EGeometryPointType::Triangle)
305   Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Component.Get();
306   Если (DynamicMeshComponent)
308     Вызывает DynamicMeshComponent->ProcessMesh([&](const FDynamicMesh3& Mesh) { if (Mesh.IsTriangle(GeometryIndex)) { Mesh.GetTriVertices(GeometryIndex, A, B, C); if (bWorldSpace) { A = Transform.TransformPosition(A); B = Transform.TransformPosition(B); C = Transform.TransformPosition(C); } bFound = true; } })
324 Возвращает bFound
```

<a id="sym-672483"></a>

## FSceneDynamicMeshSpatial::GetGeometry::__anon9647a4f60102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 309 · function

```
FSceneDynamicMeshSpatial::GetGeometry::__anon9647a4f60102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 309–321

```
308 Захват лямбды — [&]
310 Если (Mesh.IsTriangle(GeometryIndex))
312   Вызывает Mesh.GetTriVertices(GeometryIndex, A, B, C)
313   Если (bWorldSpace)
315     Записывает в A значение Transform.TransformPosition(A)
316     Записывает в B значение Transform.TransformPosition(B)
317     Записывает в C значение Transform.TransformPosition(C)
319   Записывает в bFound значение true
```

<a id="sym-672484"></a>

## FSceneDynamicMeshSpatial::OnGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 328 · function

```
void FSceneDynamicMeshSpatial::OnGeometryModified(bool bDeferSpatialRebuild)
```

AST · строки 328–359

```
330 Если (IsValid() == false)
332   Завершает вызов без значения
334 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = Component.Get();
335 Если (!DynamicMeshComponent)
337   Завершает вызов без значения
340 Записывает в Transform значение (FTransformSRT3d)DynamicMeshComponent->GetComponentTransform()
342 Вызывает DynamicMeshComponent->ProcessMesh([&](const FDynamicMesh3& Mesh) { LocalBounds = Mesh.GetBounds(true); })
347 Если (bDeferSpatialRebuild)
349   Записывает в bDeferredRebuildPending значение true
350   Завершает вызов без значения
353 Вызывает DynamicMeshComponent->ProcessMesh([&](const FDynamicMesh3& Mesh) { AABBTree.SetMesh(&Mesh, true); })
358 Записывает в bDeferredRebuildPending значение false
```

<a id="sym-672485"></a>

## FSceneDynamicMeshSpatial::OnGeometryModified::__anon9647a4f60202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 343 · function

```
FSceneDynamicMeshSpatial::OnGeometryModified::__anon9647a4f60202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [&]
344 Записывает в LocalBounds значение Mesh.GetBounds(true)
```

<a id="sym-672486"></a>

## FSceneDynamicMeshSpatial::OnGeometryModified::__anon9647a4f60302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 354 · function

```
FSceneDynamicMeshSpatial::OnGeometryModified::__anon9647a4f60302(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [&]
355 Вызывает AABBTree.SetMesh(&Mesh, true)
```

<a id="sym-672487"></a>

## FSceneDynamicMeshSpatial::OnTransformModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 362 · function

```
void FSceneDynamicMeshSpatial::OnTransformModified()
```

AST · строки 362–368

```
364 Если (IsValid())
366   Записывает в Transform значение (FTransformSRT3d)Component->GetComponentTransform()
```

<a id="sym-672488"></a>

## FSceneGeometrySpatialCache::FSceneGeometrySpatialCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 375 · function

```
FSceneGeometrySpatialCache::FSceneGeometrySpatialCache()
```

AST · строки 375–379

```
377 Записывает в BoundsOctree.RootDimension значение 100000
378 Вызывает BoundsOctree.SetMaxTreeDepth(7)
```

<a id="sym-672489"></a>

## FSceneGeometrySpatialCache::~FSceneGeometrySpatialCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 381 · function

```
FSceneGeometrySpatialCache::~FSceneGeometrySpatialCache()
```

AST · строки 381–383

```
382 Пустое тело функции.
```

<a id="sym-672490"></a>

## FSceneGeometrySpatialCache::EnableComponentTracking

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 386 · function

```
bool FSceneGeometrySpatialCache::EnableComponentTracking(UPrimitiveComponent * Component,FSceneGeometryID & IdentifierOut)
```

AST · строки 386–428

```
388 Если (ComponentMap.Contains(Component))
390   Записывает в IdentifierOut значение ComponentMap[Component]
391   Возвращает true
394 Объявляет — bool bEnableVolumes = CVarEnableModelingVolumeSnapping.GetValueOnAnyThread();
396 Объявляет — TSharedPtr<ISceneGeometrySpatial> NewSpatial;
397 Если (bEnableVolumes && Cast<UBrushComponent>(Component) != nullptr)
399   Записывает в IdentifierOut значение FSceneGeometryID{ UniqueIDGenerator++ }
401   Объявляет — TSharedPtr<FSceneVolumeSpatial> Spatial = MakeShared<FSceneVolumeSpatial>();
402   Вызывает Spatial->Initialize(Cast<UBrushComponent>(Component))
403   Записывает в NewSpatial значение Spatial
405 Иначе
405   Если (Cast<UDynamicMeshComponent>(Component) != nullptr)
407     Записывает в IdentifierOut значение FSceneGeometryID{ UniqueIDGenerator++ }
409     Объявляет — TSharedPtr<FSceneDynamicMeshSpatial> Spatial = MakeShared<FSceneDynamicMeshSpatial>();
410     Вызывает Spatial->Initialize(Cast<UDynamicMeshComponent>(Component))
411     Записывает в NewSpatial значение Spatial
414 Если (NewSpatial != nullptr)
416   Вызывает ComponentMap.Add(Component, IdentifierOut)
417   Вызывает Spatials.Add(IdentifierOut, NewSpatial)
420   Вызывает NewSpatial->OnGeometryModified(true)
422   Вызывает BoundsOctree.InsertObject(IdentifierOut.UniqueID, NewSpatial->GetWorldBounds())
424   Возвращает true
427 Возвращает false
```

<a id="sym-672491"></a>

## FSceneGeometrySpatialCache::DisableComponentTracking

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 432 · function

```
void FSceneGeometrySpatialCache::DisableComponentTracking(UPrimitiveComponent * Component)
```

AST · строки 432–440

```
434 Если (ComponentMap.Contains(Component))
436   Объявляет — FSceneGeometryID Identifier = ComponentMap[Component];
437   Вызывает ComponentMap.Remove(Component)
438   Вызывает DisableGeometryTracking(Identifier)
```

<a id="sym-672492"></a>

## FSceneGeometrySpatialCache::DisableGeometryTracking

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 443 · function

```
void FSceneGeometrySpatialCache::DisableGeometryTracking(FSceneGeometryID & Identifier)
```

AST · строки 443–451

```
445 Если (Spatials.Contains(Identifier))
447   Вызывает BoundsOctree.RemoveObject(Identifier.UniqueID)
449   Вызывает Spatials.Remove(Identifier)
```

<a id="sym-672493"></a>

## FSceneGeometrySpatialCache::FindNearestHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 455 · function

```
bool FSceneGeometrySpatialCache::FindNearestHit(const FRay3d & WorldRay,FSceneGeometryPoint & HitResultOut,FSceneGeometryID & HitIdentifier,const FSceneQueryVisibilityFilter * VisibilityFilter,double MaxDistance)
```

AST · строки 455–504

```
463 Записывает в HitResultOut значение FSceneGeometryPoint()
464 Объявляет — bool bFoundAnyHit = false;
471 Объявляет — int32 HitSpatialID = BoundsOctree.FindNearestHitObject(WorldRay, [&](int32 Identifier) { return Spatials[FSceneGeometryID(Identifier)]->GetWorldBounds(); }, [&](int Identifier, const FRay3d& Ray) { TSharedPtr<ISceneGeometrySpatial> Spatial = Spatials[FSceneGeometryID(Identifier)]; if (VisibilityFilter != nullptr && VisibilityFilter->IsVisible(Spatial->GetComponent()) == false) { return TNumericLimits<double>::Max(); } FSceneGeometryPoint Hit; if (Spatial->FindNearestHit(WorldRay, Hit, MaxDistance)) { return Hit.RayDistance; } return TNumericLimits<double>::Max(); });
490 Если (HitSpatialID >= 0)
492   Объявляет — TSharedPtr<ISceneGeometrySpatial> Spatial = Spatials[FSceneGeometryID(HitSpatialID)];
493   Объявляет — FSceneGeometryPoint Hit;
494   Объявляет — bool bHit = Spatial->FindNearestHit(WorldRay, Hit, MaxDistance);
495   Если (ensure(bHit))
497     Записывает в HitResultOut значение Hit
498     Записывает в HitIdentifier значение FSceneGeometryID(HitSpatialID)
499     Возвращает true
503 Возвращает false
```

<a id="sym-672494"></a>

## FSceneGeometrySpatialCache::FindNearestHit::__anon9647a4f60402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 472 · function

```
FSceneGeometrySpatialCache::FindNearestHit::__anon9647a4f60402(int32 Identifier)
```

Лямбда AST · строки 472–474

```
472 Захват лямбды — [&]
473 Возвращает Spatials[FSceneGeometryID(Identifier)]->GetWorldBounds()
```

<a id="sym-672495"></a>

## FSceneGeometrySpatialCache::FindNearestHit::__anon9647a4f60502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 475 · function

```
FSceneGeometrySpatialCache::FindNearestHit::__anon9647a4f60502(int Identifier, const FRay3d& Ray)
```

Лямбда AST · строки 475–487

```
475 Захват лямбды — [&]
476 Объявляет — TSharedPtr<ISceneGeometrySpatial> Spatial = Spatials[FSceneGeometryID(Identifier)];
477 Если (VisibilityFilter != nullptr && VisibilityFilter->IsVisible(Spatial->GetComponent()) == false)
479   Возвращает TNumericLimits<double>::Max()
481 Объявляет — FSceneGeometryPoint Hit;
482 Если (Spatial->FindNearestHit(WorldRay, Hit, MaxDistance))
484   Возвращает Hit.RayDistance
486 Возвращает TNumericLimits<double>::Max()
```

<a id="sym-672496"></a>

## FSceneGeometrySpatialCache::GetGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 507 · function

```
bool FSceneGeometrySpatialCache::GetGeometry(FSceneGeometryID Identifier,EGeometryPointType GeometryType,int32 GeometryIndex,bool bWorldSpace,FVector3d & A,FVector3d & B,FVector3d & C)
```

AST · строки 507–515

```
509 Объявляет — TSharedPtr<ISceneGeometrySpatial>* Found = Spatials.Find(Identifier);
510 Если (Found != nullptr)
512   Возвращает (*Found)->GetGeometry(GeometryType, GeometryIndex, bWorldSpace, A, B, C)
514 Возвращает false
```

<a id="sym-672497"></a>

## FSceneGeometrySpatialCache::HaveCacheForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 518 · function

```
bool FSceneGeometrySpatialCache::HaveCacheForComponent(UPrimitiveComponent * Component)
```

AST · строки 518–527

```
520 Объявляет — const FSceneGeometryID* FoundID = ComponentMap.Find(Component);
521 Если (FoundID != nullptr)
523   Объявляет — TSharedPtr<ISceneGeometrySpatial> Spatial = Spatials[*FoundID];
524   Возвращает Spatial->IsValid()
526 Возвращает false
```

<a id="sym-672498"></a>

## FSceneGeometrySpatialCache::NotifyTransformUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 530 · function

```
bool FSceneGeometrySpatialCache::NotifyTransformUpdate(UPrimitiveComponent * Component)
```

AST · строки 530–543

```
532 Объявляет — const FSceneGeometryID* FoundID = ComponentMap.Find(Component);
533 Если (FoundID != nullptr)
535   Объявляет — TSharedPtr<ISceneGeometrySpatial> Spatial = Spatials[*FoundID];
536   Вызывает Spatial->OnTransformModified()
538   Вызывает BoundsOctree.ReinsertObject(FoundID->UniqueID, Spatial->GetWorldBounds())
540   Возвращает true
542 Возвращает false
```

<a id="sym-672499"></a>

## FSceneGeometrySpatialCache::NotifyGeometryUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/SceneGeometrySpatialCache.cpp, строка 545 · function

```
bool FSceneGeometrySpatialCache::NotifyGeometryUpdate(UPrimitiveComponent * Component,bool bDeferRebuild)
```

AST · строки 545–558

```
547 Объявляет — const FSceneGeometryID* FoundID = ComponentMap.Find(Component);
548 Если (FoundID != nullptr)
550   Объявляет — TSharedPtr<ISceneGeometrySpatial> Spatial = Spatials[*FoundID];
551   Вызывает Spatial->OnGeometryModified(bDeferRebuild)
553   Вызывает BoundsOctree.ReinsertObject(FoundID->UniqueID, Spatial->GetWorldBounds())
555   Возвращает true
557 Возвращает false
```

<a id="sym-672500"></a>

## FRenderCaptureTypeFlags::All

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 43 · function

```
FRenderCaptureTypeFlags FRenderCaptureTypeFlags::All(bool bCombinedMRS)
```

AST · строки 43–52

```
45 Объявляет — FRenderCaptureTypeFlags Result;
46 Вызывает ForEachCaptureType([&Result](ERenderCaptureType CaptureType) { Result[CaptureType] = true; })
50 Записывает в Result.bCombinedMRS значение bCombinedMRS
51 Возвращает Result
```

<a id="sym-672501"></a>

## FRenderCaptureTypeFlags::All::__anon1db648960102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 47 · function

```
FRenderCaptureTypeFlags::All::__anon1db648960102(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [&Result]
48 Записывает в Result[CaptureType] значение true
```

<a id="sym-672502"></a>

## FRenderCaptureTypeFlags::None

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 54 · function

```
FRenderCaptureTypeFlags FRenderCaptureTypeFlags::None()
```

AST · строки 54–57

```
56 Возвращает FRenderCaptureTypeFlags{}
```

<a id="sym-672503"></a>

## FRenderCaptureTypeFlags::BaseColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 59 · function

```
FRenderCaptureTypeFlags FRenderCaptureTypeFlags::BaseColor()
```

Возвращает результат Single с аргументами ERenderCaptureType::BaseColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Single(ERenderCaptureType::BaseColor)
```

<a id="sym-672504"></a>

## FRenderCaptureTypeFlags::WorldNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 64 · function

```
FRenderCaptureTypeFlags FRenderCaptureTypeFlags::WorldNormal()
```

Возвращает результат Single с аргументами ERenderCaptureType::WorldNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Single(ERenderCaptureType::WorldNormal)
```

<a id="sym-672505"></a>

## FRenderCaptureTypeFlags::Single

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 69 · function

```
FRenderCaptureTypeFlags FRenderCaptureTypeFlags::Single(ERenderCaptureType CaptureType)
```

AST · строки 69–74

```
71 Объявляет — FRenderCaptureTypeFlags Flags = None();
72 Вызывает Flags.SetEnabled(CaptureType, true)
73 Возвращает Flags
```

<a id="sym-672506"></a>

## FRenderCaptureTypeFlags::SetEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 76 · function

```
void FRenderCaptureTypeFlags::SetEnabled(ERenderCaptureType CaptureType,bool bEnabled)
```

AST с фрагментами · строки 76–79

```
78 Записывает в this->operator[](CaptureType) значение bEnabled
```

<a id="sym-672507"></a>

## FRenderCaptureTypeFlags::operator []

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 82 · function

```
bool & FRenderCaptureTypeFlags::operator [](ERenderCaptureType CaptureType)
```

Границы Ctags · строки 82–110

```
84 Выбор ветви — switch (CaptureType)
86   Ветка ERenderCaptureType::BaseColor
87     Возвращает bBaseColor
88   Ветка ERenderCaptureType::WorldNormal
89     Возвращает bWorldNormal
90   Ветка ERenderCaptureType::Roughness
91     Возвращает bRoughness
92   Ветка ERenderCaptureType::Metallic
93     Возвращает bMetallic
94   Ветка ERenderCaptureType::Specular
95     Возвращает bSpecular
96   Ветка ERenderCaptureType::Emissive
97     Возвращает bEmissive
98   Ветка ERenderCaptureType::CombinedMRS
99     Возвращает bCombinedMRS
100   Ветка ERenderCaptureType::Opacity
101     Возвращает bOpacity
102   Ветка ERenderCaptureType::SubsurfaceColor
103     Возвращает bSubsurfaceColor
104   Ветка ERenderCaptureType::DeviceDepth
105     Возвращает bDeviceDepth
106   Ветка default
107     Вызывает ensure(false)
109 Возвращает bBaseColor
```

<a id="sym-672508"></a>

## FRenderCaptureTypeFlags::operator []

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 113 · function

```
const bool & FRenderCaptureTypeFlags::operator [](ERenderCaptureType CaptureType) const
```

Границы Ctags с фрагментами · строки 113–116

```
115 Возвращает const_cast<FRenderCaptureTypeFlags*>(this)->operator[](CaptureType)
```

<a id="sym-672509"></a>

## FRenderCaptureTypeFlags::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 119 · function

```
bool FRenderCaptureTypeFlags::operator ==(const FRenderCaptureTypeFlags & Other) const
```

AST с фрагментами · строки 119–127

```
121 Объявляет — bool bEqual = true;
122 Вызывает ForEachCaptureType([this, &Other, &bEqual](ERenderCaptureType CaptureType) { bEqual = bEqual && (this->operator[](CaptureType) == Other[CaptureType]); })
126 Возвращает bEqual
```

<a id="sym-672510"></a>

## FRenderCaptureTypeFlags::operator ==::__anon1db648960202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 123 · function

```
FRenderCaptureTypeFlags::operator ==::__anon1db648960202(ERenderCaptureType CaptureType)
```

Лямбда AST с фрагментами · строки 123–125

```
122 Захват лямбды — [this, &Other, &bEqual]
124 Записывает в bEqual значение bEqual && (this->operator[](CaptureType) == Other[CaptureType])
```

<a id="sym-672511"></a>

## FRenderCaptureTypeFlags::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 129 · function

```
bool FRenderCaptureTypeFlags::operator !=(const FRenderCaptureTypeFlags & Other) const
```

AST с фрагментами · строки 129–132

```
131 Возвращает !this->operator==(Other)
```

<a id="sym-672512"></a>

## UE::Geometry::GetDefaultRenderCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 140 · function

```
FRenderCaptureConfig UE::Geometry::GetDefaultRenderCaptureConfig(ERenderCaptureType CaptureType)
```

AST · строки 140–148

```
142 Объявляет — FRenderCaptureConfig Config;
145 Записывает в Config.bAntiAliasing значение (CaptureType != ERenderCaptureType::DeviceDepth)
147 Возвращает Config
```

<a id="sym-672513"></a>

## UE::Internal::FlushRHIThreadToUpdateTextureRenderTargetReference

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 155 · function

```
void UE::Internal::FlushRHIThreadToUpdateTextureRenderTargetReference()
```

AST · строки 155–168

```
163 Вызывает ENQUEUE_RENDER_COMMAND(FlushRHIThreadToUpdateTextureRenderTargetReference)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); })
```

<a id="sym-672514"></a>

## UE::Internal::FlushRHIThreadToUpdateTextureRenderTargetReference::__anon1db648960302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 165 · function

```
UE::Internal::FlushRHIThreadToUpdateTextureRenderTargetReference::__anon1db648960302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — []
166 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-672515"></a>

## FWorldRenderCapture::~FWorldRenderCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 177 · function

```
FWorldRenderCapture::~FWorldRenderCapture()
```

Передаёт управление RestoreComponentsMaxDrawDistance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает RestoreComponentsMaxDrawDistance()
```

<a id="sym-672516"></a>

## FWorldRenderCapture::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 182 · function

```
void FWorldRenderCapture::SetWorld(UWorld * WorldIn)
```

Выполняет присваивание this->World из WorldIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в this->World значение WorldIn
```

<a id="sym-672517"></a>

## FWorldRenderCapture::SetVisibleActors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 187 · function

```
void FWorldRenderCapture::SetVisibleActors(const TArray<AActor * > & Actors)
```

Передаёт управление SetVisibleActorsAndComponents с аргументами Actors, {}. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает SetVisibleActorsAndComponents(Actors, {})
```

<a id="sym-672518"></a>

## FWorldRenderCapture::SetVisibleComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 192 · function

```
void FWorldRenderCapture::SetVisibleComponents(const TArray<UActorComponent * > & Components)
```

Передаёт управление SetVisibleActorsAndComponents с аргументами {}, Components. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает SetVisibleActorsAndComponents({}, Components)
```

<a id="sym-672519"></a>

## FWorldRenderCapture::RestoreComponentsMaxDrawDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 197 · function

```
void FWorldRenderCapture::RestoreComponentsMaxDrawDistance()
```

AST · строки 197–205

```
199 Перебор — for (UPrimitiveComponent* PrimitiveComponent : ComponentsRestoreMaxDrawDistance)
201   Вызывает PrimitiveComponent->SetCachedMaxDrawDistance(PrimitiveComponent->LDMaxDrawDistance)
204 Вызывает ComponentsRestoreMaxDrawDistance.Reset()
```

<a id="sym-672520"></a>

## FWorldRenderCapture::SetVisibleActorsAndComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 207 · function

```
void FWorldRenderCapture::SetVisibleActorsAndComponents(const TArray<AActor * > & Actors,const TArray<UActorComponent * > & Components)
```

AST · строки 207–268

```
209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldRenderCapture::SetVisibleActorsAndComponents)
211 Вызывает VisiblePrimitives.Reset()
213 Вызывает RestoreComponentsMaxDrawDistance()
215 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
220 Объявляет — auto AddComponent = [&](UActorComponent* Component) { auto AddComponentImpl = [&](UActorComponent* Component, auto& AddComponentRef) -> void { if (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component)) { VisiblePrimitives.Add(PrimitiveComponent->GetPrimitiveSceneId()); if (!PrimitiveComponent->bNeverDistanceCull) { ComponentsRestoreMaxDrawDistance.Add(PrimitiveComponent); PrimitiveComponent->SetCachedMaxDrawDistance(0.0f); } // Append bounds of visible components only BoundsBuilder += PrimitiveComponent->Bounds; } else if (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(Component)) { if (AActor* ChildActor = ChildActorComponent->GetChildActor()) { for (UActorComponent* SubComponent : ChildActor->GetComponents()) { AddComponentRef(SubComponent, AddComponentRef); } } } }; AddComponentImpl(Component, AddComponentImpl); };
253 Перебор — for (AActor* Actor : Actors)
255   Перебор — for (UActorComponent* Component : Actor->GetComponents())
257     Вызывает AddComponent(Component)
262 Перебор — for (UActorComponent* Component : Components)
264   Вызывает AddComponent(Component)
267 Записывает в VisibleBounds значение BoundsBuilder
```

<a id="sym-672521"></a>

## FWorldRenderCapture::SetVisibleActorsAndComponents::__anon1db648960402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 221 · function

```
FWorldRenderCapture::SetVisibleActorsAndComponents::__anon1db648960402(UActorComponent* Component)
```

Лямбда AST · строки 221–250

```
220 Захват лямбды — [&]
222 Объявляет — auto AddComponentImpl = [&](UActorComponent* Component, auto& AddComponentRef) -> void { if (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component)) { VisiblePrimitives.Add(PrimitiveComponent->GetPrimitiveSceneId()); if (!PrimitiveComponent->bNeverDistanceCull) { ComponentsRestoreMaxDrawDistance.Add(PrimitiveComponent); PrimitiveComponent->SetCachedMaxDrawDistance(0.0f); } // Append bounds of visible components only BoundsBuilder += PrimitiveComponent->Bounds; } else if (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(Component)) { if (AActor* ChildActor = ChildActorComponent->GetChildActor()) { for (UActorComponent* SubComponent : ChildActor->GetComponents()) { AddComponentRef(SubComponent, AddComponentRef); } } } };
249 Вызывает AddComponentImpl(Component, AddComponentImpl)
```

<a id="sym-672522"></a>

## FWorldRenderCapture::SetVisibleActorsAndComponents::__anon1db648960402::__anon1db648960502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 223 · function

```
void FWorldRenderCapture::SetVisibleActorsAndComponents::__anon1db648960402::__anon1db648960502(UActorComponent* Component, auto& AddComponentRef)
```

Лямбда AST · строки 223–247

```
222 Захват лямбды — [&]
224 Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
226   Вызывает VisiblePrimitives.Add(PrimitiveComponent->GetPrimitiveSceneId())
228   Если (!PrimitiveComponent->bNeverDistanceCull)
230     Вызывает ComponentsRestoreMaxDrawDistance.Add(PrimitiveComponent)
231     Вызывает PrimitiveComponent->SetCachedMaxDrawDistance(0.0f)
235   Обновляет BoundsBuilder операцией += с PrimitiveComponent->Bounds
237 Иначе
237   Если (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(Component))
239     Если (AActor* ChildActor = ChildActorComponent->GetChildActor())
241       Перебор — for (UActorComponent* SubComponent : ChildActor->GetComponents())
243         Вызывает AddComponentRef(SubComponent, AddComponentRef)
```

<a id="sym-672523"></a>

## FWorldRenderCapture::SetDimensions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 271 · function

```
void FWorldRenderCapture::SetDimensions(const FImageDimensions & DimensionsIn)
```

Выполняет присваивание this->Dimensions из DimensionsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в this->Dimensions значение DimensionsIn
```

<a id="sym-672524"></a>

## FWorldRenderCapture::ComputeContainingRenderSphere

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 277 · function

```
FSphere FWorldRenderCapture::ComputeContainingRenderSphere(float HorzFOVDegrees,float SafetyBoundsScale) const
```

AST · строки 277–291

```
279 Если (VisiblePrimitives.Num() == 0)
281   Вызывает ensure(false)
282   Возвращает FSphere(FVector(0,0,0), 1000.0f)
287 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(HorzFOVDegrees) * 0.5f;
288 Объявляет — const float HalfMeshSize = VisibleBounds.SphereRadius * SafetyBoundsScale;
289 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
290 Возвращает FSphere(VisibleBounds.Origin, TargetDistance)
```

<a id="sym-672525"></a>

## FWorldRenderCapture::GetRenderTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 293 · function

```
UTextureRenderTarget2D * FWorldRenderCapture::GetRenderTexture()
```

AST · строки 293–325

```
295 Если (RenderTextureDimensions != this->Dimensions)
297   Записывает в LinearRenderTexture значение nullptr
300 Если (LinearRenderTexture != nullptr)
302   Вызывает LinearRenderTexture->UpdateResourceImmediate(true)
304   Вызывает UE::Internal::FlushRHIThreadToUpdateTextureRenderTargetReference()
306   Возвращает LinearRenderTexture
309 Записывает в RenderTextureDimensions значение Dimensions
310 Объявляет — int32 Width = Dimensions.GetWidth();
311 Объявляет — int32 Height = Dimensions.GetHeight();
313 Записывает в LinearRenderTexture значение NewObject<UTextureRenderTarget2D>()
314 Если (ensure(LinearRenderTexture))
316   Записывает в LinearRenderTexture->ClearColor значение FLinearColor::Transparent
317   Записывает в LinearRenderTexture->TargetGamma значение 1.0f
318   Вызывает LinearRenderTexture->InitCustomFormat(Width, Height, PF_FloatRGBA, false)
319   Вызывает LinearRenderTexture->UpdateResourceImmediate(true)
321   Вызывает UE::Internal::FlushRHIThreadToUpdateTextureRenderTargetReference()
324 Возвращает LinearRenderTexture
```

<a id="sym-672526"></a>

## FWorldRenderCapture::GetDepthRenderTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 328 · function

```
UTextureRenderTarget2D * FWorldRenderCapture::GetDepthRenderTexture()
```

AST · строки 328–356

```
330 Если (RenderTextureDimensions != this->Dimensions)
332   Записывает в DepthRenderTexture значение nullptr
335 Если (DepthRenderTexture != nullptr)
337   Возвращает DepthRenderTexture
340 Записывает в RenderTextureDimensions значение Dimensions
341 Объявляет — int32 Width = Dimensions.GetWidth();
342 Объявляет — int32 Height = Dimensions.GetHeight();
344 Записывает в DepthRenderTexture значение NewObject<UTextureRenderTarget2D>()
345 Если (ensure(DepthRenderTexture))
347   Записывает в DepthRenderTexture->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RGBA32f
348   Записывает в DepthRenderTexture->ClearColor значение FLinearColor::Black
349   Вызывает DepthRenderTexture->InitAutoFormat(Width, Height)
350   Вызывает DepthRenderTexture->UpdateResourceImmediate(true)
352   Вызывает UE::Internal::FlushRHIThreadToUpdateTextureRenderTargetReference()
355 Возвращает DepthRenderTexture
```

<a id="sym-672527"></a>

## UE::Internal::RequestRuntimeVirtualTexturePreload

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 369 · function

```
void UE::Internal::RequestRuntimeVirtualTexturePreload(UWorld * World,const FBox & WorldBounds,double CaptureTexelWorldSize)
```

AST · строки 369–400

```
371 Объявляет — const FVector BoundsSize = WorldBounds.GetSize();
372 Если (World == nullptr || CaptureTexelWorldSize <= 0.0 || BoundsSize.X <= 0.0 || BoundsSize.Y <= 0.0)
374   Завершает вызов без значения
377 Объявляет — const FBoxSphereBounds RequestBounds(WorldBounds);
379 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It; It; ++It)
381   Объявляет — URuntimeVirtualTextureComponent* Component = *It;
382   Объявляет — URuntimeVirtualTexture* VirtualTexture = Component->GetVirtualTexture();
383   Если (Component->GetWorld() != World || !Component->IsRegistered() || VirtualTexture == nullptr || !Component->Bounds.GetBox().IntersectXY(WorldBounds))
385     Переходит к следующей итерации — continue;
388   Объявляет — const FVector Scale = Component->GetComponentTransform().GetScale3D();
389   Объявляет — const double TexelWorldSize = FMath::Min(Scale.X, Scale.Y) / VirtualTexture->GetSize();
390   Если (TexelWorldSize <= 0.0)
392     Переходит к следующей итерации — continue;
396   Объявляет — const int32 MaxLevel = FMath::CeilLogTwo(VirtualTexture->GetTileCount());
397   Объявляет — const int32 Level = FMath::Clamp(FMath::FloorToInt32(FMath::Log2(CaptureTexelWorldSize / TexelWorldSize)), 0, MaxLevel);
398   Вызывает Component->RequestPreload(RequestBounds, Level)
```

<a id="sym-672528"></a>

## UE::Internal::ComputeCaptureTexelWorldSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 403 · function

```
double UE::Internal::ComputeCaptureTexelWorldSize(const FFrame3d & ViewFrame,double HorzFOVDegrees,const FBoxSphereBounds & CaptureBounds,const FImageDimensions & Dimensions)
```

AST · строки 403–408

```
405 Объявляет — const double Distance = FVector::Distance(ViewFrame.Origin, CaptureBounds.Origin);
406 Объявляет — const double ViewWidth = 2.0 * Distance * FMath::Tan(FMath::DegreesToRadians(HorzFOVDegrees) * 0.5);
407 Возвращает Dimensions.GetWidth() > 0 ? ViewWidth / Dimensions.GetWidth() : 0.0
```

<a id="sym-672529"></a>

## UE::Internal::PerformSceneRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 414 · function

```
void UE::Internal::PerformSceneRender(FCanvas * Canvas,FSceneViewFamily * ViewFamily,const FBox & CaptureWorldBounds,double CaptureTexelWorldSize)
```

AST · строки 414–466

```
416 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Internal::PerformSceneRender)
418 Объявляет — bool bCompiledAssets = false;
420 Тело цикла — do
422   Объявляет — int32 NumRender = 1 + CVarModelingWorldRenderCaptureWarmupFrames.GetValueOnGameThread();
423   Цикл — for (int32 i = 0; i < NumRender; i++)
427     Вызывает RequestRuntimeVirtualTexturePreload(ViewFamily->Scene->GetWorld(), CaptureWorldBounds, CaptureTexelWorldSize)
429     Вызывает GetRendererModule().BeginRenderingViewFamily(Canvas, ViewFamily)
431     Если (i + 1 < NumRender)
436       Вызывает ENQUEUE_RENDER_COMMAND(WaitForWarmupFrame)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.SubmitAndBlockUntilGPUIdle(); })
440       Вызывает FlushRenderingCommands()
445   Вызывает FlushRenderingCommands()
448   Записывает в bCompiledAssets значение FAssetCompilingManager::Get().GetNumRemainingAssets() > 0
449   Если (bCompiledAssets)
451     Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
454     Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
459     Если (UWorld* World = ViewFamily->Scene->GetWorld())
461       Вызывает World->SendAllEndOfFrameUpdates()
463     Вызывает GetRendererModule().FlushVirtualTextureCache()
420 Условие продолжения — (bCompiledAssets)
```

<a id="sym-672530"></a>

## UE::Internal::PerformSceneRender::__anon1db648960602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 437 · function

```
UE::Internal::PerformSceneRender::__anon1db648960602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — []
438 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-672531"></a>

## UE::Internal::ParallelLoop

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 470 · function

```
void UE::Internal::ParallelLoop(const TCHAR * DebugName,int32 NumJobs,int64 TexelsPerJob,int64 NumTexels,const Lambda & Func)
```

AST · строки 470–481

```
472 Вызывает ParallelFor(DebugName, NumJobs, 1, [=](int64 JobIndex) { const int64 StartIndex = JobIndex * TexelsPerJob; const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels); for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex) { Func(TexelIndex); } }, EParallelForFlags::Unbalanced)
```

<a id="sym-672532"></a>

## UE::Internal::ParallelLoop::__anon1db648960702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 473 · function

```
UE::Internal::ParallelLoop::__anon1db648960702(int64 JobIndex)
```

Лямбда AST · строки 473–480

```
472 Захват лямбды — [=]
474 Объявляет — const int64 StartIndex = JobIndex * TexelsPerJob;
475 Объявляет — const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels);
476 Цикл — for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex)
478   Вызывает Func(TexelIndex)
```

<a id="sym-672533"></a>

## UE::Internal::__anon1db648960802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 488 · function

```
UE::Internal::__anon1db648960802(const FLinearColor Color)
```

Лямбда AST · строки 488–488

```
488 Захват лямбды — []
488 Возвращает Color
```

<a id="sym-672534"></a>

## UE::Internal::CopyCaptureDataToOutputImageFormat

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 485 · function

```
void UE::Internal::CopyCaptureDataToOutputImageFormat(const FImageView & CaptureData,FImageAdapter & OutputImage,const TFunctionRef<FLinearColor (const FLinearColor &)> & Transform=[](const FLinearColor Color){})
```

AST · строки 485–507

```
490 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CopyCaptureDataToOutputImageFormat)
492 Объявляет — const FImageDimensions Dims(CaptureData.GetWidth(), CaptureData.GetHeight());
493 Вызывает OutputImage.SetDimensions(Dims)
495 Объявляет — const int64 NumTexels = CaptureData.GetNumPixels();
496 Объявляет — int64 TexelsPerJob;
497 Объявляет — const int32 NumJobs = ImageParallelForComputeNumJobsForPixels(TexelsPerJob, NumTexels);
498 Вызывает ParallelLoop(TEXT("PF.CopyCaptureDataToOutputImageFormat"), NumJobs, TexelsPerJob, NumTexels, [&CaptureData, &OutputImage, &Transform, Dims](int64 TexelIndex) { const FVector2i Coords = Dims.GetCoords(TexelIndex); const FLinearColor Color = CaptureData.GetOnePixelLinear(Coords.X, Coords.Y); // This call will store a subset of the components of the (transformed) color, depending on OutputImage.ImageType OutputImage.SetPixel(Coords, Transform(Color)); })
```

<a id="sym-672535"></a>

## UE::Internal::CopyCaptureDataToOutputImageFormat::__anon1db648960902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 500 · function

```
UE::Internal::CopyCaptureDataToOutputImageFormat::__anon1db648960902(int64 TexelIndex)
```

Лямбда AST · строки 500–506

```
499 Захват лямбды — [&CaptureData, &OutputImage, &Transform, Dims]
501 Объявляет — const FVector2i Coords = Dims.GetCoords(TexelIndex);
502 Объявляет — const FLinearColor Color = CaptureData.GetOnePixelLinear(Coords.X, Coords.Y);
505 Вызывает OutputImage.SetPixel(Coords, Transform(Color))
```

<a id="sym-672536"></a>

## UE::Internal::MakeSceneViewInitOptions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 512 · function

```
FSceneViewInitOptions UE::Internal::MakeSceneViewInitOptions(const FFrame3d & Frame,const FImageDimensions & Dimensions,double HorzFOVDegrees,double NearPlaneDist,const TSet<FPrimitiveComponentId> & VisiblePrimitives,const TSet<FPrimitiveComponentId> & HiddenPrimitives={} )
```

AST · строки 512–545

```
521 Объявляет — int32 Width = Dimensions.GetWidth();
522 Объявляет — int32 Height = Dimensions.GetHeight();
525 Объявляет — FFrame3d RenderFrame(Frame.Origin, Frame.Y(), Frame.Z(), Frame.X());
527 Объявляет — FVector ViewOrigin = RenderFrame.Origin;
528 Объявляет — FMatrix ViewRotationMatrix = FRotationMatrix::Make((FQuat)RenderFrame.Rotation.Inverse());
530 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(HorzFOVDegrees) * 0.5f;
531 Объявляет — FMatrix ProjectionMatrix = FReversedZPerspectiveMatrix(HalfFOVRadians, 1.0f, 1.0f, (float)NearPlaneDist);
533 Объявляет — FSceneViewInitOptions ViewInitOptions;
534 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(0, 0, Width, Height))
535 Если (VisiblePrimitives.Num() > 0)
537   Записывает в ViewInitOptions.ShowOnlyPrimitives значение VisiblePrimitives
539 Записывает в ViewInitOptions.HiddenPrimitives значение HiddenPrimitives
540 Записывает в ViewInitOptions.ViewOrigin значение ViewOrigin
541 Записывает в ViewInitOptions.ViewRotationMatrix значение ViewRotationMatrix
542 Записывает в ViewInitOptions.ProjectionMatrix значение ProjectionMatrix
544 Возвращает ViewInitOptions
```

<a id="sym-672537"></a>

## UE::Internal::SetCommonShowFlags

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 547 · function

```
void UE::Internal::SetCommonShowFlags(FEngineShowFlags & ShowFlags,bool bAntiAliasing)
```

AST · строки 547–578

```
549 Вызывает ShowFlags.SetAntiAliasing(bAntiAliasing)
552 Вызывает ShowFlags.DisableAdvancedFeatures()
555 Вызывает ShowFlags.SetAtmosphere(false)
556 Вызывает ShowFlags.SetBloom(false)
557 Вызывает ShowFlags.SetCapsuleShadows(false)
558 Вызывает ShowFlags.SetContactShadows(false)
559 Вызывает ShowFlags.SetDiffuse(false)
560 Вызывает ShowFlags.SetDirectionalLights(false)
561 Вызывает ShowFlags.SetDynamicShadows(false)
562 Вызывает ShowFlags.SetFog(false)
563 Вызывает ShowFlags.SetGlobalIllumination(false)
564 Вызывает ShowFlags.SetLighting(false)
565 Вызывает ShowFlags.SetMotionBlur(false)
566 Вызывает ShowFlags.SetPointLights(false)
567 Вызывает ShowFlags.SetPostProcessing(false)
568 Вызывает ShowFlags.SetRectLights(false)
569 Вызывает ShowFlags.SetReflectionEnvironment(false)
570 Вызывает ShowFlags.SetRefraction(false)
571 Вызывает ShowFlags.SetSceneColorFringe(false)
572 Вызывает ShowFlags.SetSkyLighting(false)
573 Вызывает ShowFlags.SetSpecular(false)
574 Вызывает ShowFlags.SetSpotLights(false)
575 Вызывает ShowFlags.SetTonemapper(false)
576 Вызывает ShowFlags.SetToneCurve(false)
577 Вызывает ShowFlags.SetTranslucency(false)
```

<a id="sym-672538"></a>

## UE::Internal::GetBufferVisualizationModeName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 580 · function

```
FName UE::Internal::GetBufferVisualizationModeName(ERenderCaptureType CaptureType)
```

AST · строки 580–606

```
582 Выбор ветви — switch (CaptureType)
584   Ветка ERenderCaptureType::BaseColor
585     Возвращает FName("BaseColor")
586   Ветка ERenderCaptureType::Roughness
587     Возвращает FName("Roughness")
588   Ветка ERenderCaptureType::Metallic
589     Возвращает FName("Metallic")
590   Ветка ERenderCaptureType::Specular
591     Возвращает FName("Specular")
592   Ветка ERenderCaptureType::WorldNormal
593     Возвращает FName("WorldNormal")
594   Ветка ERenderCaptureType::DeviceDepth
595     Возвращает FName("DeviceDepth")
596   Ветка ERenderCaptureType::Opacity
597     Возвращает FName("Opacity")
598   Ветка ERenderCaptureType::SubsurfaceColor
599     Возвращает FName("SubsurfaceColor")
600   Ветка ERenderCaptureType::Emissive
601     Возвращает FName("PreTonemapHDRColor")
602   Ветка default
603     Вызывает ensure(false)
605 Возвращает FName("BaseColor")
```

<a id="sym-672539"></a>

## FWorldRenderCapture::CaptureUsingPostProcessMaterialPipe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 614 · function

```
bool FWorldRenderCapture::CaptureUsingPostProcessMaterialPipe(UMaterialInterface * PostProcessMaterial,const FFrame3d & ViewFrame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config,bool bEnableLighting,const TCHAR * DebugImageName)
```

AST с фрагментами · строки 614–728

```
624 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FWorldRenderCapture_%s"), DebugImageName))
626 Если (!ensure(PostProcessMaterial))
628   Возвращает false
631 Вызывает check(this->World)
632 Объявляет — FSceneInterface* Scene = this->World->Scene;
634 Объявляет — UTextureRenderTarget2D* RenderTargetTexture = GetRenderTexture();
635 Если (!ensure(RenderTargetTexture))
637   Возвращает false
639 Объявляет — FRenderTarget* RenderTargetResource = RenderTargetTexture->GameThread_GetRenderTargetResource();
641 Объявляет — FEngineShowFlags ShowFlags(ESFIM_Game);
642 Вызывает ApplyViewMode(VMI_Unlit, true, ShowFlags)
643 Вызывает Internal::SetCommonShowFlags(ShowFlags, Config.bAntiAliasing)
644 Вызывает ShowFlags.SetLighting(bEnableLighting)
645 Если (bEnableLighting)
648   Вызывает ShowFlags.SetPostProcessing(true)
649   Вызывает ShowFlags.SetPostProcessMaterial(true)
652 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( RenderTargetResource, Scene, ShowFlags) .SetTime(FGameTime()) .SetRealtimeUpdate(false) );
660 Записывает в ViewFamily.bOverrideVirtualTextureThrottle значение true
662 Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(ViewFamily, 1.f))
664 Объявляет — FSceneViewInitOptions ViewInitOptions = Internal::MakeSceneViewInitOptions( ViewFrame, Dimensions, HorzFOVDegrees, NearPlaneDist, VisiblePrimitives);
670 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
671 Записывает в ViewInitOptions.FOV значение HorzFOVDegrees
673 Объявляет — FSceneView* NewView = new FSceneView(ViewInitOptions);
674 Вызывает ViewFamily.Views.Add(NewView)
676 Вызывает NewView->StartFinalPostprocessSettings(ViewInitOptions.ViewOrigin)
682 Объявляет — TUniquePtr<FImagePixelData> PostProcessPassPixelData;
685 Вызывает NewView->FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Empty()
686 Вызывает NewView->FinalPostProcessSettings.BufferVisualizationOverviewMaterials.Add(PostProcessMaterial)
689 Вызывает NewView->FinalPostProcessSettings.BufferVisualizationPipes.Empty()
690 Объявляет — TSharedPtr<FImagePixelPipe, ESPMode::ThreadSafe> ImagePixelPipe = MakeShared<FImagePixelPipe, ESPMode::ThreadSafe>();
691 Записывает в ImagePixelPipe->bIsExpecting32BitPixelData значение true
692 Вызывает ImagePixelPipe->AddEndpoint([&PostProcessPassPixelData](TUniquePtr<FImagePixelData>&& Data) { PostProcessPassPixelData = MoveTemp(Data); })
695 Вызывает NewView->FinalPostProcessSettings.BufferVisualizationPipes.Add(PostProcessMaterial->GetFName(), ImagePixelPipe)
698 Записывает в NewView->FinalPostProcessSettings.bBufferVisualizationDumpRequired значение true
699 Вызывает NewView->EndFinalPostprocessSettings(ViewInitOptions)
702 Записывает в NewView->FinalPostProcessSettings.AutoExposureMethod значение EAutoExposureMethod::AEM_Manual
705 Объявляет — FCanvas Canvas = FCanvas(RenderTargetResource, nullptr, this->World, ERHIFeatureLevel::SM5, FCanvas::CDM_DeferDrawing, 1.0f);
706 Вызывает Canvas.Clear(FLinearColor::Transparent)
708 Вызывает UE::Internal::PerformSceneRender(&Canvas, &ViewFamily, VisibleBounds.GetBox(), UE::Internal::ComputeCaptureTexelWorldSize(ViewFrame, HorzFOVDegrees, VisibleBounds, Dimensions))
711 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LastCaptureViewMatrices = NewView->ViewMatrices;
713 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ensure(PostProcessPassPixelData.IsValid()) == false)
717 Возвращает false
720 Вызывает UE::Internal::CopyCaptureDataToOutputImageFormat(PostProcessPassPixelData->GetImageView(), ResultImageOut)
722 Если (bWriteDebugImage)
724   Вызывает WriteDebugImage(ResultImageOut, DebugImageName)
727 Возвращает true
```

<a id="sym-672540"></a>

## FWorldRenderCapture::CaptureUsingPostProcessMaterialPipe::__anon1db648960a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 692 · function

```
FWorldRenderCapture::CaptureUsingPostProcessMaterialPipe::__anon1db648960a02(TUniquePtr<FImagePixelData>&& Data)
```

Лямбда AST · строки 692–694

```
692 Захват лямбды — [&PostProcessPassPixelData]
693 Записывает в PostProcessPassPixelData значение MoveTemp(Data)
```

<a id="sym-672541"></a>

## FWorldRenderCapture::CaptureMRSFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 731 · function

```
bool FWorldRenderCapture::CaptureMRSFromPosition(const FFrame3d & ViewFrame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config)
```

AST · строки 731–747

```
738 Объявляет — TSoftObjectPtr<UMaterialInterface> PostProcessMaterialPtr = TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(MRSPostProcessMaterialAssetPath));
739 Объявляет — UMaterialInterface* PostProcessMaterial = PostProcessMaterialPtr.LoadSynchronous();
740 Если (!ensure(PostProcessMaterial))
742   Возвращает false
745 Объявляет — const bool bEnableLighting = false;
746 Возвращает CaptureUsingPostProcessMaterialPipe(PostProcessMaterial, ViewFrame, HorzFOVDegrees, NearPlaneDist, ResultImageOut, Config, bEnableLighting, TEXT("CombinedMRS"))
```

<a id="sym-672542"></a>

## FWorldRenderCapture::CaptureDeviceDepthFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 750 · function

```
bool FWorldRenderCapture::CaptureDeviceDepthFromPosition(const FFrame3d & Frame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config)
```

AST с фрагментами · строки 750–858

```
757 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldRenderCapture_DeviceDepth)
759 Записывает в DepthRenderTexture значение GetDepthRenderTexture()
760 Если (ensure(DepthRenderTexture) == false)
762   Возвращает false
764 Объявляет — FTextureRenderTargetResource* RenderTargetResource = DepthRenderTexture->GameThread_GetRenderTargetResource();
766 Объявляет — FEngineShowFlags ShowFlags(ESFIM_Game);
767 Вызывает Internal::SetCommonShowFlags(ShowFlags, false)
769 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTargetResource, World->Scene, ShowFlags) .SetTime(FGameTime()) .SetRealtimeUpdate(false) .SetResolveScene(false) );
781 Записывает в ViewFamily.bOverrideVirtualTextureThrottle значение true
784 Записывает в ViewFamily.SceneCaptureSource значение ESceneCaptureSource::SCS_DeviceDepth
786 Объявляет — FSceneViewInitOptions ViewInitOptions = Internal::MakeSceneViewInitOptions( Frame, Dimensions, HorzFOVDegrees, NearPlaneDist, VisiblePrimitives);
792 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
793 Записывает в ViewInitOptions.OverrideFarClippingPlaneDistance значение -1.f
794 Если (ViewFamily.Scene->GetWorld() != nullptr && ViewFamily.Scene->GetWorld()->GetWorldSettings() != nullptr)
796   Записывает в ViewInitOptions.WorldToMetersScale значение ViewFamily.Scene->GetWorld()->GetWorldSettings()->WorldToMeters
799 Объявляет — FSceneView* NewView = new FSceneView(ViewInitOptions);
800 Вызывает ViewFamily.Views.Add(NewView)
802 Записывает в NewView->AntiAliasingMethod значение EAntiAliasingMethod::AAM_None
803 Вызывает NewView->SetupAntiAliasingMethod()
805 Вызывает NewView->StartFinalPostprocessSettings(ViewInitOptions.ViewOrigin)
806 Вызывает NewView->EndFinalPostprocessSettings(ViewInitOptions)
807 Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(ViewFamily, 1.f))
809 Записывает в ViewFamily.ViewExtensions значение GEngine->ViewExtensions->GatherActiveExtensions(FSceneViewExtensionContext(World->Scene))
810 Перебор — for (const FSceneViewExtensionRef& Extension : ViewFamily.ViewExtensions)
812   Вызывает Extension->SetupViewFamily(ViewFamily)
813   Вызывает Extension->SetupView(ViewFamily, *NewView)
816 Объявляет — FCanvas Canvas(RenderTargetResource, nullptr, FGameTime(), NewView->GetFeatureLevel());
817 Вызывает Canvas.Clear(FLinearColor::Transparent)
820 Вызывает UE::Internal::PerformSceneRender(&Canvas, &ViewFamily, VisibleBounds.GetBox(), UE::Internal::ComputeCaptureTexelWorldSize(Frame, HorzFOVDegrees, VisibleBounds, Dimensions))
823 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LastCaptureViewMatrices = NewView->ViewMatrices;
825 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Copy the contents of the remote texture to system memory ReadImageBuffer.Reset();
829 Вызывает ReadImageBuffer.SetNumUninitialized(Dimensions.Num())
830 Объявляет — FReadSurfaceDataFlags ReadSurfaceDataFlags(RCM_MinMax);
831 Вызывает ReadSurfaceDataFlags.SetLinearToGamma(false)
832 Вызывает RenderTargetResource->ReadLinearColorPixels(ReadImageBuffer, ReadSurfaceDataFlags, FIntRect(0, 0, Dimensions.GetWidth(), Dimensions.GetHeight()))
834 Объявляет — FImageView CaptureData(ReadImageBuffer.GetData(), Dimensions.GetWidth(), Dimensions.GetHeight());
835 Вызывает UE::Internal::CopyCaptureDataToOutputImageFormat(CaptureData, ResultImageOut, [](const FLinearColor& Color) { // Reverse the float encoding used for the Depth value in SceneCapturePixelShader.usf (one minus the device // z is encoded in the RGB components). See DecodeFloatRGB in WaterInfoMerge.usf and, for a reference on the // method, see https://aras-p.info/blog/2009/07/30/encoding-floats-to-rgba-the-final/ FVector3f EncodedDepth(Color.R, Color.G, Color.B); float Depth = FVector3f::DotProduct(EncodedDepth, FVector3f(1.0, 1 / 255.0f, 1 / 65025.0f)); // Reverse the expression used to compute the Depth to recover the DeviceZ aka normalized device coordinate z float DeviceZ = -(Depth - 1); ensure(DeviceZ >= 0. && DeviceZ <= 1.); // Points on the near plane have Z=1, points on the far plane have Z=0 return FLinearColor(DeviceZ, 0., 0., 0.); })
850 Если (bWriteDebugImage)
854   Вызывает WriteDebugImage(ResultImageOut, TEXT("DeviceDepth"))
857 Возвращает true
```

<a id="sym-672543"></a>

## FWorldRenderCapture::CaptureDeviceDepthFromPosition::__anon1db648960b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 836 · function

```
FWorldRenderCapture::CaptureDeviceDepthFromPosition::__anon1db648960b02(const FLinearColor& Color)
```

Лямбда AST · строки 836–848

```
835 Захват лямбды — []
840 Объявляет — FVector3f EncodedDepth(Color.R, Color.G, Color.B);
841 Объявляет — float Depth = FVector3f::DotProduct(EncodedDepth, FVector3f(1.0, 1 / 255.0f, 1 / 65025.0f));
844 Объявляет — float DeviceZ = -(Depth - 1);
845 Вызывает ensure(DeviceZ >= 0. && DeviceZ <= 1.)
847 Возвращает FLinearColor(DeviceZ, 0., 0., 0.)
```

<a id="sym-672544"></a>

## FWorldRenderCapture::CaptureBufferVisualizationFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 862 · function

```
bool FWorldRenderCapture::CaptureBufferVisualizationFromPosition(const FName & VisualizationMode,const FFrame3d & Frame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config)
```

AST · строки 862–883

```
870 Если (!GetBufferVisualizationData().IsInitialized())
872   Возвращает false
875 Объявляет — UMaterialInterface* VisMaterial = GetBufferVisualizationData().GetMaterial(VisualizationMode);
876 Если (!ensure(VisMaterial))
878   Возвращает false
881 Объявляет — const bool bEnableLighting = (VisualizationMode == Internal::GetBufferVisualizationModeName(ERenderCaptureType::Emissive));
882 Возвращает CaptureUsingPostProcessMaterialPipe(VisMaterial, Frame, HorzFOVDegrees, NearPlaneDist, ResultImageOut, Config, bEnableLighting, *VisualizationMode.ToString())
```

<a id="sym-672545"></a>

## FWorldRenderCapture::CaptureFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 894 · function

```
bool FWorldRenderCapture::CaptureFromPosition(ERenderCaptureType CaptureType,const FFrame3d & ViewFrame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config)
```

AST · строки 894–936

```
902 Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(RenderCaptureDraws > 0, TEXT("RenderCaptureFromPosition"));
903 Операция — RenderCaptureDraws--
905 Если (CaptureType == ERenderCaptureType::DeviceDepth)
907   Возвращает CaptureDeviceDepthFromPosition(ViewFrame, HorzFOVDegrees, NearPlaneDist, ResultImageOut, Config)
910 Объявляет — UMaterialInterface* Material = nullptr;
911 Объявляет — FString DebugName;
913 Если (CaptureType == ERenderCaptureType::CombinedMRS)
915   Объявляет — TSoftObjectPtr<UMaterialInterface> PostProcessMaterialPtr = TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(MRSPostProcessMaterialAssetPath));
916   Записывает в Material значение PostProcessMaterialPtr.LoadSynchronous()
917   Записывает в DebugName значение TEXT("CombinedMRS")
919 Иначе
921   Объявляет — const FName BufferVisualizationMode = UE::Internal::GetBufferVisualizationModeName(CaptureType);
922   Если (GetBufferVisualizationData().IsInitialized())
924     Записывает в Material значение GetBufferVisualizationData().GetMaterial(BufferVisualizationMode)
926   Записывает в DebugName значение BufferVisualizationMode.ToString()
929 Если (!ensure(Material))
931   Возвращает false
934 Объявляет — const bool bEnableLighting = (CaptureType == ERenderCaptureType::Emissive);
935 Возвращает CaptureUsingPostProcessMaterialPipe(Material, ViewFrame, HorzFOVDegrees, NearPlaneDist, ResultImageOut, Config, bEnableLighting, *DebugName)
```

<a id="sym-672546"></a>

## FWorldRenderCapture::SetEnableWriteDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 939 · function

```
void FWorldRenderCapture::SetEnableWriteDebugImage(bool bEnable,int32 ImageCounter,FString FolderName)
```

AST · строки 939–950

```
941 Записывает в bWriteDebugImage значение bEnable
942 Если (ImageCounter > 0)
944   Записывает в DebugImageCounter значение ImageCounter
946 Если (FolderName.Len() > 0)
948   Записывает в DebugImageFolderName значение FolderName
```

<a id="sym-672547"></a>

## FWorldRenderCapture::WriteDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 952 · function

```
void FWorldRenderCapture::WriteDebugImage(const FImageAdapter & ResultImageOut,const FString & ImageTypeName)
```

AST · строки 952–957

```
954 Объявляет — static int32 CaptureIndex = 0;
955 Объявляет — int32 UseCounter = (DebugImageCounter >= 0) ? DebugImageCounter : CaptureIndex++;
956 Вызывает UE::AssetUtils::SaveDebugImage(ResultImageOut, false, DebugImageFolderName, *ImageTypeName, UseCounter)
```

<a id="sym-672548"></a>

## UE::Geometry::GetRenderCaptureViewMatrices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 960 · function

```
FViewMatrices UE::Geometry::GetRenderCaptureViewMatrices(const FFrame3d & ViewFrame,double HorzFOVDegrees,double NearPlaneDist,FImageDimensions ViewRect)
```

Границы Ctags · строки 960–970

```
962 Объявляет — const FSceneViewInitOptions ViewInitOptions = UE::Internal::MakeSceneViewInitOptions( ViewFrame, ViewRect, HorzFOVDegrees, NearPlaneDist, {});
969 Возвращает FViewMatrices(ViewInitOptions)
```

<a id="sym-672549"></a>

## FWorldRenderCapture::AddReferencedObjects

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 972 · function

```
void FWorldRenderCapture::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 972–977

```
974 Вызывает Collector.AddReferencedObjects(ComponentsRestoreMaxDrawDistance)
975 Вызывает Collector.AddReferencedObject(LinearRenderTexture)
976 Вызывает Collector.AddReferencedObject(DepthRenderTexture)
```

<a id="sym-672550"></a>

## FWorldRenderCapture::GetReferencerName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Scene/WorldRenderCapture.cpp, строка 979 · function

```
FString FWorldRenderCapture::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWorldRenderCapture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает TEXT("FWorldRenderCapture")
```

<a id="sym-672551"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FEdgeSpanTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 19 · prototype

```
EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FEdgeSpanTopologyProvider(const FMeshBoundaryLoops * BoundaryLoops)
```

[Разбор связанной реализации](symbols-0673.md#sym-672569)

<a id="sym-672552"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::~FEdgeSpanTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 21 · prototype

```
EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::~FEdgeSpanTopologyProvider()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-672553"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 24 · prototype

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumEdges() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672570)

Комментарий исходника

```
FTopologyProvider
```

<a id="sym-672554"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetEdgePolyline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 25 · prototype

```
void EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetEdgePolyline(int EdgeID,FPolyline3d & OutPolyline) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672571)

<a id="sym-672555"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FindGroupEdgeID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 26 · prototype

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FindGroupEdgeID(int MeshEdgeID) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672572)

<a id="sym-672556"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 27 · prototype

```
const TArray<int> & EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeEdges(int GroupEdgeID) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672573)

<a id="sym-672557"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 28 · prototype

```
const TArray<int> & EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeVertices(int GroupEdgeID) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672574)

<a id="sym-672558"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::ForGroupSetEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 29 · prototype

```
void EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::ForGroupSetEdges(const TSet<int32> & GroupIDs,const TFunction<void (int EdgeID)> & EdgeFunc) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672575)

<a id="sym-672559"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 30 · prototype

```
FAxisAlignedBox3d EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionBounds(const FGroupTopologySelection & Selection,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672585)

<a id="sym-672560"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 31 · prototype

```
FFrame3d EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionFrame(const FGroupTopologySelection & Selection,FFrame3d * InitialLocalFrame) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672584)

<a id="sym-672561"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 33 · prototype

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumCorners() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672576)

<a id="sym-672562"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetCornerVertexID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 34 · prototype

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetCornerVertexID(int CornerID) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672577)

<a id="sym-672563"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 35 · prototype

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumGroups() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672578)

<a id="sym-672564"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 36 · prototype

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDAt(int GroupIndex) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672579)

<a id="sym-672565"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDForTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 37 · prototype

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDForTriangle(int TriangleID) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672580)

<a id="sym-672566"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 41 · prototype

```
bool EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanTangent(int SpanID,FVector3d & TangentOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672581)

<a id="sym-672567"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanMidpoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 42 · prototype

```
FVector3d EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanMidpoint(int32 SpanID,double * ArcLengthOut=nullptr,TArray<double> * PerVertexLengthsOut=nullptr) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672583)

<a id="sym-672568"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanArcLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 43 · prototype

```
double EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanArcLength(int32 SpanID,TArray<double> * PerVertexLengthsOut=nullptr) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672582)

<a id="sym-672569"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FEdgeSpanTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 50 · function

```
EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FEdgeSpanTopologyProvider(const FMeshBoundaryLoops * BoundaryLoops)
```

AST · строки 50–61

```
51 Инициализирует — : BoundaryLoops(BoundaryLoops)
54 Объявляет — TSet<int32> Corners;
55 Перебор — for (const FEdgeSpan& Span : BoundaryLoops->Spans)
57   Вызывает Corners.Add(Span.Vertices[0])
58   Вызывает Corners.Add(Span.Vertices.Last())
60 Записывает в CornerVertexIndices значение Corners.Array()
```

<a id="sym-672570"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 64 · function

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumEdges() const
```

Возвращает результат BoundaryLoops->Spans.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает BoundaryLoops->Spans.Num()
```

<a id="sym-672571"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetEdgePolyline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 69 · function

```
void EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetEdgePolyline(int EdgeID,FPolyline3d & OutPolyline) const
```

AST · строки 69–77

```
71 Вызывает OutPolyline.Clear()
72 Объявляет — const TArray<int>& Vertices = BoundaryLoops->Spans[EdgeID].Vertices;
73 Цикл — for (int i = 0; i < Vertices.Num(); ++i)
75   Вызывает OutPolyline.AppendVertex(BoundaryLoops->Mesh->GetVertex(Vertices[i]))
```

<a id="sym-672572"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FindGroupEdgeID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 79 · function

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::FindGroupEdgeID(int MeshEdgeID) const
```

Возвращает результат BoundaryLoops->FindSpanContainingEdge с аргументами MeshEdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает BoundaryLoops->FindSpanContainingEdge(MeshEdgeID)
```

<a id="sym-672573"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 84 · function

```
const TArray<int> & EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeEdges(int GroupEdgeID) const
```

Границы Ctags · строки 84–87

```
86 Возвращает BoundaryLoops->Spans[GroupEdgeID].Edges
```

<a id="sym-672574"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 89 · function

```
const TArray<int> & EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupEdgeVertices(int GroupEdgeID) const
```

Границы Ctags · строки 89–92

```
91 Возвращает BoundaryLoops->Spans[GroupEdgeID].Vertices
```

<a id="sym-672575"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::ForGroupSetEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 94 · function

```
void EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::ForGroupSetEdges(const TSet<int32> & GroupIDs,const TFunction<void (int EdgeID)> & EdgeFunc) const
```

AST · строки 94–108

```
97 Вызывает check(GroupIDs.Num() < 2)
98 Перебор — for (int32 GroupID : GroupIDs)
100   Перебор — for (const FEdgeSpan& Span : BoundaryLoops->Spans)
102     Перебор — for (const int32 EdgeID : Span.Edges)
104       Вызывает EdgeFunc(EdgeID)
```

<a id="sym-672576"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 110 · function

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumCorners() const
```

Возвращает результат CornerVertexIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает CornerVertexIndices.Num()
```

<a id="sym-672577"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetCornerVertexID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 115 · function

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetCornerVertexID(int CornerID) const
```

Возвращает результат индексирования CornerVertexIndices значением CornerID. Проверка допустимости индекса внутри оператора [] зависит от типа CornerVertexIndices.

AST · строки 115–118

```
117 Возвращает CornerVertexIndices[CornerID]
```

<a id="sym-672578"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 120 · function

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetNumGroups() const
```

AST · строки 120–123

```
122 Возвращает 1
```

<a id="sym-672579"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 125 · function

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDAt(int GroupIndex) const
```

AST · строки 125–128

```
127 Возвращает 0
```

<a id="sym-672580"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDForTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 130 · function

```
int EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetGroupIDForTriangle(int TriangleID) const
```

AST · строки 130–133

```
132 Возвращает 0
```

<a id="sym-672581"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 136 · function

```
bool EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanTangent(int SpanID,FVector3d & TangentOut) const
```

AST · строки 136–156

```
138 Вызывает check(SpanID >= 0 && SpanID < BoundaryLoops->Spans.Num())
140 Объявляет — const FEdgeSpan& Span = BoundaryLoops->Spans[SpanID];
141 Объявляет — const FVector3d StartPos = BoundaryLoops->Mesh->GetVertex(Span.Vertices[0]);
142 Объявляет — const FVector3d EndPos = BoundaryLoops->Mesh->GetVertex(Span.Vertices.Last());
144 Записывает в TangentOut значение EndPos - StartPos
145 Объявляет — const bool bNormalized = TangentOut.Normalize(100 * FMathd::ZeroTolerance);
147 Если (bNormalized)
149   Возвращает true
151 Иначе
153   Записывает в TangentOut значение FVector3d::UnitX()
154   Возвращает false
```

<a id="sym-672582"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanArcLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 158 · function

```
double EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanArcLength(int32 SpanID,TArray<double> * PerVertexLengthsOut) const
```

AST · строки 158–182

```
160 Вызывает check(BoundaryLoops)
161 Вызывает check(SpanID >= 0 && SpanID < BoundaryLoops->Spans.Num())
162 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
163 Вызывает check(Mesh)
165 Объявляет — const TArray<int32>& Vertices = GetGroupEdgeVertices(SpanID);
166 Объявляет — const int32 NumV = Vertices.Num();
167 Если (PerVertexLengthsOut != nullptr)
169   Вызывает PerVertexLengthsOut->SetNum(NumV)
170   Записывает в (*PerVertexLengthsOut)[0] значение 0.0
172 Объявляет — double AccumLength = 0;
173 Цикл — for (int32 VertexIndex = 1; VertexIndex < NumV; ++VertexIndex)
175   Обновляет AccumLength операцией += с Distance(Mesh->GetVertex(Vertices[VertexIndex]), Mesh->GetVertex(Vertices[VertexIndex - 1]))
176   Если (PerVertexLengthsOut != nullptr)
178     Записывает в (*PerVertexLengthsOut)[VertexIndex] значение AccumLength
181 Возвращает AccumLength
```

<a id="sym-672583"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanMidpoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 185 · function

```
FVector3d EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSpanMidpoint(int32 SpanID,double * ArcLengthOut,TArray<double> * PerVertexLengthsOut) const
```

AST · строки 185–259

```
187 Вызывает check(BoundaryLoops)
188 Вызывает check(SpanID >= 0 && SpanID < BoundaryLoops->Spans.Num())
189 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
190 Вызывает check(Mesh)
192 Объявляет — const TArray<int32>& Vertices = GetGroupEdgeVertices(SpanID);
193 Объявляет — const int32 NumV = Vertices.Num();
196 Если (NumV == 2)
198   Объявляет — const FVector3d A(Mesh->GetVertex(Vertices[0]));
199   Объявляет — const FVector3d B(Mesh->GetVertex(Vertices[1]));
200   Если (ArcLengthOut)
202     Записывает в *ArcLengthOut значение Distance(A, B)
204   Если (PerVertexLengthsOut)
206     Вызывает (*PerVertexLengthsOut).SetNum(2)
207     Записывает в (*PerVertexLengthsOut)[0] значение 0
208     Записывает в (*PerVertexLengthsOut)[1] значение Distance(A, B)
210   Возвращает (A + B) * 0.5
214 Если (PerVertexLengthsOut)
216   Объявляет — const double TotalArcLength = GetSpanArcLength(SpanID, PerVertexLengthsOut);
217   Если (ArcLengthOut)
219     Записывает в *ArcLengthOut значение TotalArcLength
222   Объявляет — int32 VertexIndex = 0;
223   Цикл с условием — while ((*PerVertexLengthsOut)[VertexIndex] < TotalArcLength)
225     Операция — VertexIndex++
227   Объявляет — const int32 PreviousVertexIndex = VertexIndex - 1;
228   Объявляет — const double ArcLengthA = (*PerVertexLengthsOut)[PreviousVertexIndex];
229   Объявляет — const double ArcLengthB = (*PerVertexLengthsOut)[VertexIndex];
230   Объявляет — double InterpT = (0.5 * TotalArcLength - ArcLengthA) / (ArcLengthB - ArcLengthA);
231   Объявляет — const FVector3d VertexA(Mesh->GetVertex(Vertices[PreviousVertexIndex]));
232   Объявляет — const FVector3d VertexB(Mesh->GetVertex(Vertices[VertexIndex]));
233   Возвращает Lerp(VertexA, VertexB, InterpT)
237 Объявляет — const double TotalArcLength = GetSpanArcLength(SpanID);
238 Если (ArcLengthOut)
240   Записывает в *ArcLengthOut значение TotalArcLength
243 Объявляет — double AccumLength = 0;
244 Цикл — for (int32 VertexIndex = 1; VertexIndex < NumV; ++VertexIndex)
246   Объявляет — double NewLen = AccumLength + Distance(Mesh->GetVertex(Vertices[VertexIndex]), Mesh->GetVertex(Vertices[VertexIndex - 1]));
247   Если (NewLen > 0.5 * TotalArcLength)
249     Объявляет — const double InterpT = (0.5 * TotalArcLength - AccumLength) / (NewLen - AccumLength);
250     Объявляет — const FVector3d VertexA(Mesh->GetVertex(Vertices[VertexIndex - 1]));
251     Объявляет — const FVector3d VertexB(Mesh->GetVertex(Vertices[VertexIndex]));
252     Возвращает Lerp(VertexA, VertexB, InterpT)
254   Записывает в AccumLength значение NewLen
258 Возвращает (Mesh->GetVertex(Vertices[0]) + Mesh->GetVertex(Vertices[NumV - 1])) * 0.5
```

<a id="sym-672584"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 263 · function

```
FFrame3d EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionFrame(const FGroupTopologySelection & Selection,FFrame3d * InitialLocalFrame) const
```

AST · строки 263–318

```
265 Вызывает check(BoundaryLoops)
266 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
267 Вызывает check(Mesh)
270 Объявляет — int32 NumSpans = Selection.SelectedEdgeIDs.Num();
271 Объявляет — FFrame3d StartFrame = (InitialLocalFrame) ? (*InitialLocalFrame) : FFrame3d();
273 Если (NumSpans == 1)
275   Объявляет — const int32 SpanID = Selection.GetASelectedEdgeID();
276   Объявляет — const int32 MeshEdgeID = BoundaryLoops->Spans[SpanID].Edges[0];
279   Объявляет — const FIndex2i EdgeTris = Mesh->GetEdgeT(MeshEdgeID);
280   Объявляет — const int32 UseFace = (EdgeTris.B != IndexConstants::InvalidID) ? FMath::Min(EdgeTris.A, EdgeTris.B) : EdgeTris.A;
281   Объявляет — const FVector3d FaceNormal = Mesh->GetTriNormal(UseFace);
282   Если (FaceNormal.Length() > 0.1)
284     Вызывает StartFrame.AlignAxis(2, FaceNormal)
288   Объявляет — FVector3d Tangent;
289   Если (GetSpanTangent(SpanID, Tangent))
291     Вызывает StartFrame.ConstrainedAlignAxis(0, Tangent, StartFrame.Z())
294   Записывает в StartFrame.Origin значение GetSpanMidpoint(SpanID)
295   Возвращает StartFrame
300 Объявляет — const int NumSelectedSpans = Selection.SelectedEdgeIDs.Num();
302 Объявляет — FVector3d AccumulatedOrigin = FVector3d::Zero();
303 Перебор — for (int32 SpanID : Selection.SelectedEdgeIDs)
305   Объявляет — const FEdgeSpan& Span = BoundaryLoops->Spans[SpanID];
306   Объявляет — const FVector3d StartPos = Mesh->GetVertex(Span.Vertices[0]);
307   Объявляет — const FVector3d EndPos = Mesh->GetVertex(Span.Vertices[Span.Vertices.Num() - 1]);
308   Обновляет AccumulatedOrigin операцией += с 0.5 * (StartPos + EndPos)
311 Вызывает check(NumSelectedSpans > 1)
313 Объявляет — FFrame3d AccumulatedFrame;
314 Обновляет AccumulatedOrigin операцией /= с (double)NumSelectedSpans
315 Записывает в AccumulatedFrame значение FFrame3d(AccumulatedOrigin, FQuaterniond::Identity())
317 Возвращает AccumulatedFrame
```

<a id="sym-672585"></a>

## EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 320 · function

```
FAxisAlignedBox3d EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider::GetSelectionBounds(const FGroupTopologySelection & Selection,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc) const
```

AST · строки 320–344

```
324 Вызывает check(BoundaryLoops)
325 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
326 Вызывает check(Mesh)
328 Если (ensure(!Selection.IsEmpty()) == false)
330   Возвращает Mesh->GetBounds()
333 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
334 Перебор — for (int32 EdgeID : Selection.SelectedEdgeIDs)
336   Объявляет — const FEdgeSpan& Span = BoundaryLoops->Spans[EdgeID];
337   Перебор — for (int32 SpanVertexID : Span.Vertices)
339     Вызывает Bounds.Contain(TransformFunc(Mesh->GetVertex(SpanVertexID)))
343 Возвращает Bounds
```

<a id="sym-672586"></a>

## FBoundaryEdgeSpanSelector::FBoundaryEdgeSpanSelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 348 · function

```
FBoundaryEdgeSpanSelector::FBoundaryEdgeSpanSelector(const FDynamicMesh3 * MeshIn,const FMeshBoundaryLoops * BoundaryLoopsIn)
```

AST · строки 348–355

```
348 Инициализирует — : FMeshTopologySelector()
351 Записывает в Mesh значение MeshIn
352 Записывает в TopologyProvider значение MakeUnique<EdgeSpanSelectorHelpers::FEdgeSpanTopologyProvider>(BoundaryLoopsIn)
353 Записывает в bGeometryInitialized значение false
354 Записывает в bGeometryUpToDate значение false
```

<a id="sym-672587"></a>

## FBoundaryEdgeSpanSelector::DrawSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundaryEdgeSpanSelector.cpp, строка 357 · function

```
void FBoundaryEdgeSpanSelector::DrawSelection(const FGroupTopologySelection & Selection,FToolDataVisualizer * Renderer,const FViewCameraState * CameraState,ECornerDrawStyle CornerDrawStyle)
```

AST · строки 357–386

```
359 Объявляет — const FLinearColor UseColor = Renderer->LineColor;
360 Объявляет — const float LineWidth = Renderer->LineThickness;
362 Перебор — for (const int EdgeID : Selection.SelectedEdgeIDs)
364   Объявляет — const TArray<int>& Vertices = TopologyProvider->GetGroupEdgeVertices(EdgeID);
365   Объявляет — const int NV = Vertices.Num() - 1;
368   Объявляет — FVector VertexA = (FVector)Mesh->GetVertex(Vertices[0]);
369   Если (CameraState->bIsOrthographic)
371     Вызывает Renderer->DrawPoint(VertexA, UseColor, 10, false)
374   Цикл — for (int VertexIndex = 0; VertexIndex < NV; ++VertexIndex)
376     Объявляет — const FVector VertexB = (FVector)Mesh->GetVertex(Vertices[VertexIndex + 1]);
377     Вызывает Renderer->DrawLine(VertexA, VertexB, UseColor, LineWidth, false)
378     Записывает в VertexA значение VertexB
381   Если (CameraState->bIsOrthographic)
383     Вызывает Renderer->DrawPoint(VertexA, UseColor, LineWidth, false)
```

<a id="sym-672588"></a>

## UBoundarySelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelectionMechanic.cpp, строка 15 · function

```
void UBoundarySelectionMechanic::Initialize(const FDynamicMesh3 * MeshIn,FTransform3d TargetTransformIn,UWorld * WorldIn,const UE::Geometry::FMeshBoundaryLoops * BoundaryLoopsIn,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFuncIn,EBoundarySelectionType SelectionType)
```

AST · строки 15–33

```
23 Если (SelectionType == EBoundarySelectionType::Loops)
25   Записывает в TopoSelector значение MakeShared<FBoundarySelector>(MeshIn, BoundaryLoopsIn)
27 Иначе
29   Записывает в TopoSelector значение MakeShared<FBoundaryEdgeSpanSelector>(MeshIn, BoundaryLoopsIn)
32 Вызывает UMeshTopologySelectionMechanic::Initialize(MeshIn, TargetTransformIn, WorldIn, GetSpatialSourceFuncIn)
```

<a id="sym-672589"></a>

## UBoundarySelectionMechanic::UpdateHighlight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelectionMechanic.cpp, строка 35 · function

```
bool UBoundarySelectionMechanic::UpdateHighlight(const FRay & WorldRay)
```

AST · строки 35–55

```
37 Вызывает checkf(DrawnTriangleSetComponent != nullptr, TEXT("Initialize() not called on UMeshTopologySelectionMechanic."))
39 Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
41 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
43 Вызывает HilightSelection.Clear()
44 Объявляет — FVector3d LocalPosition, LocalNormal;
45 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings(CameraState.bIsOrthographic);
46 Объявляет — bool bHit = TopoSelector->FindSelectedElement(TopoSelectorSettings, LocalRay, HilightSelection, LocalPosition, LocalNormal);
49 Если (PersistentSelection.Contains(HilightSelection))
51   Вызывает HilightSelection.Clear()
54 Возвращает bHit
```

<a id="sym-672590"></a>

## UBoundarySelectionMechanic::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelectionMechanic.cpp, строка 58 · function

```
bool UBoundarySelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

AST · строки 58–103

```
60 Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
62 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
64 Объявляет — const FGroupTopologySelection PreviousSelection = PersistentSelection;
66 Объявляет — FVector3d LocalPosition, LocalNormal;
67 Объявляет — FGroupTopologySelection Selection;
68 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings(CameraState.bIsOrthographic);
69 Если (TopoSelector->FindSelectedElement(TopoSelectorSettings, LocalRay, Selection, LocalPosition, LocalNormal))
71   Записывает в LocalHitPositionOut значение LocalPosition
72   Записывает в LocalHitNormalOut значение LocalNormal
75 Если (ShouldAddToSelectionFunc())
77   Если (ShouldRemoveFromSelectionFunc())
79     Вызывает PersistentSelection.Toggle(Selection)
81   Иначе
83     Вызывает PersistentSelection.Append(Selection)
86 Иначе
86   Если (ShouldRemoveFromSelectionFunc())
88     Вызывает PersistentSelection.Remove(Selection)
90   Иначе
92     Записывает в PersistentSelection значение Selection
95 Если (PersistentSelection != PreviousSelection)
97   Операция — SelectionTimestamp++
98   Вызывает OnSelectionChanged.Broadcast()
99   Возвращает true
102 Возвращает false
```

<a id="sym-672591"></a>

## FBoundaryTopologyProvider::GetLoopTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelector.cpp, строка 13 · function

```
bool FBoundaryTopologyProvider::GetLoopTangent(int LoopID,FVector3d & TangentOut) const
```

AST · строки 13–33

```
15 Вызывает check(LoopID >= 0 && LoopID < BoundaryLoops->Loops.Num())
17 Объявляет — const FEdgeLoop& Loop = BoundaryLoops->Loops[LoopID];
18 Объявляет — FVector3d StartPos = BoundaryLoops->Mesh->GetVertex(Loop.Vertices[0]);
19 Объявляет — FVector3d EndPos = BoundaryLoops->Mesh->GetVertex(Loop.Vertices[Loop.Vertices.Num() - 1]);
21 Записывает в TangentOut значение EndPos - StartPos
22 Объявляет — const bool bNormalized = TangentOut.Normalize(100 * FMathd::ZeroTolerance);
24 Если (bNormalized)
26   Возвращает true
28 Иначе
30   Записывает в TangentOut значение FVector3d::UnitX()
31   Возвращает false
```

<a id="sym-672592"></a>

## FBoundaryTopologyProvider::GetLoopArcLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelector.cpp, строка 35 · function

```
double FBoundaryTopologyProvider::GetLoopArcLength(int32 LoopID,TArray<double> * PerVertexLengthsOut) const
```

AST · строки 35–59

```
37 Вызывает check(BoundaryLoops)
38 Вызывает check(LoopID >= 0 && LoopID < BoundaryLoops->Loops.Num())
39 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
40 Вызывает check(Mesh)
42 Объявляет — const TArray<int32>& Vertices = GetGroupEdgeVertices(LoopID);
43 Объявляет — int32 NumV = Vertices.Num();
44 Если (PerVertexLengthsOut != nullptr)
46   Вызывает PerVertexLengthsOut->SetNum(NumV)
47   Записывает в (*PerVertexLengthsOut)[0] значение 0.0
49 Объявляет — double AccumLength = 0;
50 Цикл — for (int32 k = 1; k < NumV; ++k)
52   Обновляет AccumLength операцией += с Distance(Mesh->GetVertex(Vertices[k]), Mesh->GetVertex(Vertices[k - 1]))
53   Если (PerVertexLengthsOut != nullptr)
55     Записывает в (*PerVertexLengthsOut)[k] значение AccumLength
58 Возвращает AccumLength
```

<a id="sym-672593"></a>

## FBoundaryTopologyProvider::GetLoopMidpoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelector.cpp, строка 62 · function

```
FVector3d FBoundaryTopologyProvider::GetLoopMidpoint(int32 LoopID,double * ArcLengthOut,TArray<double> * PerVertexLengthsOut) const
```

AST · строки 62–132

```
64 Вызывает check(BoundaryLoops)
65 Вызывает check(LoopID >= 0 && LoopID < BoundaryLoops->Loops.Num())
66 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
67 Вызывает check(Mesh)
69 Объявляет — const TArray<int32>& Vertices = GetGroupEdgeVertices(LoopID);
70 Объявляет — int32 NumV = Vertices.Num();
73 Если (NumV == 2)
75   Объявляет — FVector3d A(Mesh->GetVertex(Vertices[0])), B(Mesh->GetVertex(Vertices[1]));
76   Если (ArcLengthOut)
78     Записывает в *ArcLengthOut значение Distance(A, B)
80   Если (PerVertexLengthsOut)
82     Вызывает (*PerVertexLengthsOut).SetNum(2)
83     Записывает в (*PerVertexLengthsOut)[0] значение 0
84     Записывает в (*PerVertexLengthsOut)[1] значение Distance(A, B)
86   Возвращает (A + B) * 0.5
90 Если (PerVertexLengthsOut)
92   Объявляет — double Len = GetLoopArcLength(LoopID, PerVertexLengthsOut);
93   Если (ArcLengthOut)
95     Записывает в *ArcLengthOut значение Len
97   Обновляет Len операцией /= с 2
98   Объявляет — int32 k = 0;
99   Цикл с условием — while ((*PerVertexLengthsOut)[k] < Len)
101     Операция — k++
103   Объявляет — int32 kprev = k - 1;
104   Объявляет — double a = (*PerVertexLengthsOut)[k - 1], b = (*PerVertexLengthsOut)[k];
105   Объявляет — double t = (Len - a) / (b - a);
106   Объявляет — FVector3d A(Mesh->GetVertex(Vertices[k - 1])), B(Mesh->GetVertex(Vertices[k]));
107   Возвращает Lerp(A, B, t)
111 Объявляет — double Len = GetLoopArcLength(LoopID);
112 Если (ArcLengthOut)
114   Записывает в *ArcLengthOut значение Len
116 Обновляет Len операцией /= с 2
117 Объявляет — double AccumLength = 0;
118 Цикл — for (int32 k = 1; k < NumV; ++k)
120   Объявляет — double NewLen = AccumLength + Distance(Mesh->GetVertex(Vertices[k]), Mesh->GetVertex(Vertices[k - 1]));
121   Если (NewLen > Len)
123     Объявляет — double t = (Len - AccumLength) / (NewLen - AccumLength);
124     Объявляет — FVector3d A(Mesh->GetVertex(Vertices[k - 1])), B(Mesh->GetVertex(Vertices[k]));
125     Возвращает Lerp(A, B, t)
127   Записывает в AccumLength значение NewLen
131 Возвращает (Mesh->GetVertex(Vertices[0]) + Mesh->GetVertex(Vertices[NumV - 1])) * 0.5
```

<a id="sym-672594"></a>

## FBoundaryTopologyProvider::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelector.cpp, строка 136 · function

```
FFrame3d FBoundaryTopologyProvider::GetSelectionFrame(const FGroupTopologySelection & Selection,FFrame3d * InitialLocalFrame) const
```

AST · строки 136–192

```
138 Вызывает check(BoundaryLoops)
139 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
140 Вызывает check(Mesh)
143 Объявляет — int32 NumLoops = Selection.SelectedEdgeIDs.Num();
144 Объявляет — FFrame3d StartFrame = (InitialLocalFrame) ? (*InitialLocalFrame) : FFrame3d();
146 Если (NumLoops == 1)
148   Объявляет — int32 LoopID = Selection.GetASelectedEdgeID();
149   Объявляет — int32 MeshEdgeID = BoundaryLoops->Loops[LoopID].Edges[0];
152   Объявляет — FIndex2i EdgeTris = Mesh->GetEdgeT(MeshEdgeID);
153   Объявляет — int32 UseFace = (EdgeTris.B != IndexConstants::InvalidID) ? FMath::Min(EdgeTris.A, EdgeTris.B) : EdgeTris.A;
155   Объявляет — FVector3d FaceNormal = Mesh->GetTriNormal(UseFace);
156   Если (FaceNormal.Length() > 0.1)
158     Вызывает StartFrame.AlignAxis(2, FaceNormal)
162   Объявляет — FVector3d Tangent;
163   Если (GetLoopTangent(LoopID, Tangent))
165     Вызывает StartFrame.ConstrainedAlignAxis(0, Tangent, StartFrame.Z())
168   Записывает в StartFrame.Origin значение GetLoopMidpoint(LoopID)
169   Возвращает StartFrame
174 Объявляет — const int NumSelectedLoops = Selection.SelectedEdgeIDs.Num();
176 Объявляет — FVector3d AccumulatedOrigin = FVector3d::Zero();
177 Перебор — for (int32 LoopID : Selection.SelectedEdgeIDs)
179   Объявляет — const FEdgeLoop& Loop = BoundaryLoops->Loops[LoopID];
180   Объявляет — FVector3d StartPos = Mesh->GetVertex(Loop.Vertices[0]);
181   Объявляет — FVector3d EndPos = Mesh->GetVertex(Loop.Vertices[Loop.Vertices.Num() - 1]);
182   Обновляет AccumulatedOrigin операцией += с 0.5 * (StartPos + EndPos)
185 Вызывает check(NumSelectedLoops > 1)
187 Объявляет — FFrame3d AccumulatedFrame;
188 Обновляет AccumulatedOrigin операцией /= с (double)NumSelectedLoops
189 Записывает в AccumulatedFrame значение FFrame3d(AccumulatedOrigin, FQuaterniond::Identity())
191 Возвращает AccumulatedFrame
```

<a id="sym-672595"></a>

## FBoundaryTopologyProvider::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelector.cpp, строка 194 · function

```
FAxisAlignedBox3d FBoundaryTopologyProvider::GetSelectionBounds(const FGroupTopologySelection & Selection,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc) const
```

AST · строки 194–218

```
198 Вызывает check(BoundaryLoops)
199 Объявляет — const FDynamicMesh3* Mesh = BoundaryLoops->Mesh;
200 Вызывает check(Mesh)
202 Если (ensure(!Selection.IsEmpty()) == false)
204   Возвращает Mesh->GetBounds()
207 Объявляет — FAxisAlignedBox3d Bounds = FAxisAlignedBox3d::Empty();
208 Перебор — for (int32 EdgeID : Selection.SelectedEdgeIDs)
210   Объявляет — const FEdgeLoop& Loop = BoundaryLoops->Loops[EdgeID];
211   Перебор — for (int32 vid : Loop.Vertices)
213     Вызывает Bounds.Contain(TransformFunc(Mesh->GetVertex(vid)))
217 Возвращает Bounds
```

<a id="sym-672596"></a>

## FBoundarySelector::FBoundarySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelector.cpp, строка 221 · function

```
FBoundarySelector::FBoundarySelector(const FDynamicMesh3 * MeshIn,const FMeshBoundaryLoops * BoundaryLoopsIn)
```

AST · строки 221–228

```
221 Инициализирует — : FMeshTopologySelector()
224 Записывает в Mesh значение MeshIn
225 Записывает в TopologyProvider значение MakeUnique<FBoundaryTopologyProvider>(BoundaryLoopsIn)
226 Записывает в bGeometryInitialized значение false
227 Записывает в bGeometryUpToDate значение false
```

<a id="sym-672597"></a>

## FBoundarySelector::DrawSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/BoundarySelector.cpp, строка 230 · function

```
void FBoundarySelector::DrawSelection(const FGroupTopologySelection & Selection,FToolDataVisualizer * Renderer,const FViewCameraState * CameraState,ECornerDrawStyle CornerDrawStyle)
```

AST · строки 230–261

```
232 Объявляет — FLinearColor UseColor = Renderer->LineColor;
233 Объявляет — float LineWidth = Renderer->LineThickness;
235 Перебор — for (int EdgeID : Selection.SelectedEdgeIDs)
237   Объявляет — const TArray<int>& Vertices = TopologyProvider->GetGroupEdgeVertices(EdgeID);
238   Объявляет — int NV = Vertices.Num() - 1;
241   Объявляет — FVector A = (FVector)Mesh->GetVertex(Vertices[0]);
242   Если (CameraState->bIsOrthographic)
244     Вызывает Renderer->DrawPoint(A, UseColor, 10, false)
247   Цикл — for (int k = 0; k < NV; ++k)
249     Объявляет — FVector B = (FVector)Mesh->GetVertex(Vertices[k + 1]);
250     Вызывает Renderer->DrawLine(A, B, UseColor, LineWidth, false)
251     Записывает в A значение B
253   Объявляет — FVector B = (FVector)Mesh->GetVertex(Vertices[0]);
254   Вызывает Renderer->DrawLine(A, B, UseColor, LineWidth, false)
256   Если (CameraState->bIsOrthographic)
258     Вызывает Renderer->DrawPoint(A, UseColor, LineWidth, false)
```

<a id="sym-672598"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 19 · function

```
void FDynamicMeshPolygroupTransformer::BeginTransform(const UE::Geometry::FGeometrySelection & Selection)
```

AST · строки 19–96

```
21 Если (!ensure(Selection.TopologyType == EGeometryTopologyType::Polygroup))
23   Записывает в bFallbackToSimpleTransform значение true
24   Вызывает FBasicDynamicMeshSelectionTransformer::BeginTransform(Selection)
25   Завершает вызов без значения
28 Объявляет — const FGroupTopology* UseTopology = Selector->GetGroupTopology();
30 Записывает в LinearDeformer значение MakePimpl<FGroupTopologyDeformer>()
32 Объявляет — TSet<int32> VertexIDs;
33 Вызывает Selector->GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { // danger! this currently holds onto SourceMesh pointer... // Also this is expensive, would be nice if we could save it across multiple transforms... LinearDeformer->Initialize(&SourceMesh, UseTopology); LinearDeformer->SetActiveHandleFromSelection(Selection); // get set of selected vertex IDs, and then vector (only converting to vector for VertexToTriangleOneRing...) UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, UseTopology, FTransform::Identity, [&](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } ); NumSelectedMeshVertices = VertexIDs.Num(); MeshVertices = VertexIDs.Array(); int32 NumWeightedMeshVertices = NumSelectedMeshVertices + Selection.SoftSelectedVertices.Num(); MeshVertices.Reserve(NumWeightedMeshVertices); SoftSelectedVertexWeights.Reserve(Selection.SoftSelectedVertices.Num()); for (const TPair<uint64, double>& WeightedVertex : Selection.SoftSelectedVertices) { MeshVertices.Add(FGeoSelectionID(WeightedVertex.Key).GeometryID); SoftSelectedVertexWeights.Add(WeightedVertex.Value); } int32 NumVertices = MeshVertices.Num(); InitialPositions.SetNum(NumVertices); for (int32 k = 0; k < NumVertices; ++k) { InitialPositions[k] = SourceMesh.GetVertex(MeshVertices[k]); ROIMap.Add(MeshVertices[k], k); } UpdatedPositions = InitialPositions; OverlayNormalsArray = LinearDeformer->GetModifiedOverlayNormals().Array(); ActiveSelectionEdges.Reset(); ActiveSelectionVertices.Reset(); UE::Geometry::EnumeratePolygroupSelectionElements( Selection, SourceMesh, UseTopology, [&](int32 VertexID, FVector3d Position) { ActiveSelectionVertices.Add(VertexID); }, [&](int32 EdgeID, const FSegment3d&) { ActiveSelectionEdges.Add(SourceMesh.GetEdgeV(EdgeID)); }, [&](int32 TriangleID, const FTriangle3d&) {}, /*ApplyTransform*/nullptr, /*bMapFacesToEdgeLoops*/true); ActiveROIEdges.Reset(); LinearDeformer->EnumerateROIEdges([&](const FEdgeSpan& Span) { for (int32 EdgeID : Span.Edges) { ActiveROIEdges.Add(SourceMesh.GetEdgeV(EdgeID)); } }); })
88 Записывает в ActiveVertexChange значение MakePimpl<FMeshVertexChangeBuilder>(EMeshVertexChangeComponents::VertexPositions | EMeshVertexChangeComponents::OverlayNormals)
91 Вызывает Selector->GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { ActiveVertexChange->SaveVertices(&SourceMesh, LinearDeformer->GetModifiedVertices(), true); ActiveVertexChange->SaveOverlayNormals(&SourceMesh, LinearDeformer->GetModifiedOverlayNormals(), true); })
```

<a id="sym-672599"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 34 · function

```
FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 34–86

```
33 Захват лямбды — [&]
37 Вызывает LinearDeformer->Initialize(&SourceMesh, UseTopology)
39 Вызывает LinearDeformer->SetActiveHandleFromSelection(Selection)
42 Вызывает UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, UseTopology, FTransform::Identity, [&](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } )
46 Записывает в NumSelectedMeshVertices значение VertexIDs.Num()
47 Записывает в MeshVertices значение VertexIDs.Array()
49 Объявляет — int32 NumWeightedMeshVertices = NumSelectedMeshVertices + Selection.SoftSelectedVertices.Num();
50 Вызывает MeshVertices.Reserve(NumWeightedMeshVertices)
51 Вызывает SoftSelectedVertexWeights.Reserve(Selection.SoftSelectedVertices.Num())
53 Перебор — for (const TPair<uint64, double>& WeightedVertex : Selection.SoftSelectedVertices)
55   Вызывает MeshVertices.Add(FGeoSelectionID(WeightedVertex.Key).GeometryID)
56   Вызывает SoftSelectedVertexWeights.Add(WeightedVertex.Value)
59 Объявляет — int32 NumVertices = MeshVertices.Num();
60 Вызывает InitialPositions.SetNum(NumVertices)
61 Цикл — for (int32 k = 0; k < NumVertices; ++k)
63   Записывает в InitialPositions[k] значение SourceMesh.GetVertex(MeshVertices[k])
64   Вызывает ROIMap.Add(MeshVertices[k], k)
67 Записывает в UpdatedPositions значение InitialPositions
69 Записывает в OverlayNormalsArray значение LinearDeformer->GetModifiedOverlayNormals().Array()
71 Вызывает ActiveSelectionEdges.Reset()
72 Вызывает ActiveSelectionVertices.Reset()
73 Вызывает UE::Geometry::EnumeratePolygroupSelectionElements( Selection, SourceMesh, UseTopology, [&](int32 VertexID, FVector3d Position) { ActiveSelectionVertices.Add(VertexID); }, [&](int32 EdgeID, const FSegment3d&) { ActiveSelectionEdges.Add(SourceMesh.GetEdgeV(EdgeID)); }, [&](int32 TriangleID, const FTriangle3d&) {}, /*ApplyTransform*/nullptr, /*bMapFacesToEdgeLoops*/true)
79 Вызывает ActiveROIEdges.Reset()
80 Вызывает LinearDeformer->EnumerateROIEdges([&](const FEdgeSpan& Span) { for (int32 EdgeID : Span.Edges) { ActiveROIEdges.Add(SourceMesh.GetEdgeV(EdgeID)); } })
```

<a id="sym-672600"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 43 · function

```
FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880202(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [&]
43 Вызывает VertexIDs.Add((int32)VertexID)
```

<a id="sym-672601"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 74 · function

```
FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880302(int32 VertexID, FVector3d Position)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [&]
74 Вызывает ActiveSelectionVertices.Add(VertexID)
```

<a id="sym-672602"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 75 · function

```
FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880402(int32 EdgeID, const FSegment3d&)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [&]
75 Вызывает ActiveSelectionEdges.Add(SourceMesh.GetEdgeV(EdgeID))
```

<a id="sym-672603"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 76 · function

```
FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880502(int32 TriangleID, const FTriangle3d&)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [&]
76 Пустое тело функции.
```

<a id="sym-672604"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 80 · function

```
FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880102::__anon5bf900880602(const FEdgeSpan& Span)
```

Лямбда AST · строки 80–85

```
80 Захват лямбды — [&]
81 Перебор — for (int32 EdgeID : Span.Edges)
83   Вызывает ActiveROIEdges.Add(SourceMesh.GetEdgeV(EdgeID))
```

<a id="sym-672605"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 92 · function

```
FDynamicMeshPolygroupTransformer::BeginTransform::__anon5bf900880702(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [&]
93 Вызывает ActiveVertexChange->SaveVertices(&SourceMesh, LinearDeformer->GetModifiedVertices(), true)
94 Вызывает ActiveVertexChange->SaveOverlayNormals(&SourceMesh, LinearDeformer->GetModifiedOverlayNormals(), true)
```

<a id="sym-672606"></a>

## FDynamicMeshPolygroupTransformer::UpdateTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 98 · function

```
void FDynamicMeshPolygroupTransformer::UpdateTransform(TFunctionRef<FVector3d (int32 VertexID,double Weight,const FVector3d & InitialPosition,const FTransform & WorldTransform)> PositionTransformFunc)
```

AST · строки 98–147

```
101 Если (bFallbackToSimpleTransform)
103   Вызывает FBasicDynamicMeshSelectionTransformer::UpdateTransform(PositionTransformFunc)
104   Завершает вызов без значения
108 Объявляет — int32 N = MeshVertices.Num();
109 Объявляет — FTransform WorldTransform = Selector->GetLocalToWorldTransform();
111 Цикл — for (int32 k = 0; k < N; ++k)
113   Объявляет — double Weight = 1.0f;
114   Если (k >= NumSelectedMeshVertices)
116     Записывает в Weight значение SoftSelectedVertexWeights[(k - NumSelectedMeshVertices)]
118   Записывает в UpdatedPositions[k] значение PositionTransformFunc(MeshVertices[k], Weight, InitialPositions[k], WorldTransform)
121 Вызывает Selector->GetDynamicMesh()->EditMesh([&](FDynamicMesh3& EditMesh) { // UEditMeshPolygonsTool::ComputeUpdate_Gizmo() calls ClearSolution if the transform was zero... LinearDeformer->UpdateSolution(&EditMesh, [&](FDynamicMesh3* TargetMesh, int VertIdx) { if ( int32* ArrayIndex = ROIMap.Find(VertIdx) ) { double Weight = 1.0f; if (*ArrayIndex >= NumSelectedMeshVertices) { Weight = SoftSelectedVertexWeights[(*ArrayIndex - NumSelectedMeshVertices)]; } return PositionTransformFunc( VertIdx, Weight, InitialPositions[*ArrayIndex], WorldTransform ); } else { return TargetMesh->GetVertex(VertIdx); } }); FMeshNormals::RecomputeOverlayElementNormals(EditMesh, OverlayNormalsArray); }, EDynamicMeshChangeType::DeformationEdit, EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents, false)
```

<a id="sym-672607"></a>

## FDynamicMeshPolygroupTransformer::UpdateTransform::__anon5bf900880802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 122 · function

```
FDynamicMeshPolygroupTransformer::UpdateTransform::__anon5bf900880802(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 122–145

```
121 Захват лямбды — [&]
126 Вызывает LinearDeformer->UpdateSolution(&EditMesh, [&](FDynamicMesh3* TargetMesh, int VertIdx) { if ( int32* ArrayIndex = ROIMap.Find(VertIdx) ) { double Weight = 1.0f; if (*ArrayIndex >= NumSelectedMeshVertices) { Weight = SoftSelectedVertexWeights[(*ArrayIndex - NumSelectedMeshVertices)]; } return PositionTransformFunc( VertIdx, Weight, InitialPositions[*ArrayIndex], WorldTransform ); } else { return TargetMesh->GetVertex(VertIdx); } })
143 Вызывает FMeshNormals::RecomputeOverlayElementNormals(EditMesh, OverlayNormalsArray)
```

<a id="sym-672608"></a>

## FDynamicMeshPolygroupTransformer::UpdateTransform::__anon5bf900880802::__anon5bf900880902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 127 · function

```
FDynamicMeshPolygroupTransformer::UpdateTransform::__anon5bf900880802::__anon5bf900880902(FDynamicMesh3* TargetMesh, int VertIdx)
```

Лямбда AST · строки 127–141

```
126 Захват лямбды — [&]
128 Если ( int32* ArrayIndex = ROIMap.Find(VertIdx) )
130   Объявляет — double Weight = 1.0f;
131   Если (*ArrayIndex >= NumSelectedMeshVertices)
133     Записывает в Weight значение SoftSelectedVertexWeights[(*ArrayIndex - NumSelectedMeshVertices)]
135   Возвращает PositionTransformFunc( VertIdx, Weight, InitialPositions[*ArrayIndex], WorldTransform )
137 Иначе
139   Возвращает TargetMesh->GetVertex(VertIdx)
```

<a id="sym-672609"></a>

## FDynamicMeshPolygroupTransformer::EndTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 150 · function

```
void FDynamicMeshPolygroupTransformer::EndTransform(IToolsContextTransactionsAPI * TransactionsAPI)
```

AST · строки 150–177

```
152 Если (bFallbackToSimpleTransform)
154   Вызывает FBasicDynamicMeshSelectionTransformer::EndTransform(TransactionsAPI)
155   Завершает вызов без значения
159 Вызывает Selector->GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { ActiveVertexChange->SaveVertices(&SourceMesh, LinearDeformer->GetModifiedVertices(), false); ActiveVertexChange->SaveOverlayNormals(&SourceMesh, LinearDeformer->GetModifiedOverlayNormals(), false); })
165 Если (TransactionsAPI != nullptr)
167   Объявляет — TUniquePtr<FToolCommandChange> Result = MoveTemp(ActiveVertexChange->Change);
168   Вызывает TransactionsAPI->AppendChange(Selector->GetDynamicMesh(), MoveTemp(Result), LOCTEXT("DynamicMeshTransformChange", "Transform"))
171 Вызывает ActiveVertexChange.Reset()
173 Если (OnEndTransformFunc)
175   Вызывает OnEndTransformFunc(TransactionsAPI)
```

<a id="sym-672610"></a>

## FDynamicMeshPolygroupTransformer::EndTransform::__anon5bf900880a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 160 · function

```
FDynamicMeshPolygroupTransformer::EndTransform::__anon5bf900880a02(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — [&]
161 Вызывает ActiveVertexChange->SaveVertices(&SourceMesh, LinearDeformer->GetModifiedVertices(), false)
162 Вызывает ActiveVertexChange->SaveOverlayNormals(&SourceMesh, LinearDeformer->GetModifiedOverlayNormals(), false)
```

<a id="sym-672611"></a>

## FDynamicMeshPolygroupTransformer::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshPolygroupTransformer.cpp, строка 181 · function

```
void FDynamicMeshPolygroupTransformer::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 181–217

```
183 Если (bFallbackToSimpleTransform)
185   Вызывает FBasicDynamicMeshSelectionTransformer::PreviewRender(RenderAPI)
186   Завершает вызов без значения
188 Если (!bEnableSelectionTransformDrawing)
188   Завершает вызов без значения
189 Если (!LinearDeformer.IsValid())
189   Завершает вызов без значения
191 Объявляет — FToolDataVisualizer Visualizer;
192 Записывает в Visualizer.bDepthTested значение false
193 Вызывает Visualizer.BeginFrame(RenderAPI)
195 Вызывает Visualizer.PushTransform(Selector->GetLocalToWorldTransform())
197 Объявляет — const FDynamicMesh3* Mesh = LinearDeformer->GetMesh();
199 Вызывает Visualizer.SetPointParameters(FLinearColor(0, 0.3f, 0.95f, 1), 5.0f)
200 Перебор — for (int32 VertexID : ActiveSelectionVertices)
202   Вызывает Visualizer.DrawPoint(Mesh->GetVertex(VertexID))
205 Вызывает Visualizer.SetLineParameters(FLinearColor(0, 0.3f, 0.95f, 1), 3.0f)
206 Перебор — for (FIndex2i EdgeV : ActiveSelectionEdges)
208   Вызывает Visualizer.DrawLine(Mesh->GetVertex(EdgeV.A), Mesh->GetVertex(EdgeV.B))
210 Вызывает Visualizer.SetLineParameters(FLinearColor(0, 0.3f, 0.95f, 1), 1.0f)
211 Перебор — for (FIndex2i EdgeV : ActiveROIEdges)
213   Вызывает Visualizer.DrawLine(Mesh->GetVertex(EdgeV.A), Mesh->GetVertex(EdgeV.B))
216 Вызывает Visualizer.EndFrame()
```

<a id="sym-672612"></a>

## FBaseDynamicMeshSelector::~FBaseDynamicMeshSelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 28 · function

```
FBaseDynamicMeshSelector::~FBaseDynamicMeshSelector()
```

AST · строки 28–35

```
30 Если (TargetMesh.IsValid())
32   Вызывает ensureMsgf(false, TEXT("FBaseDynamicMeshSelector was not properly Shutdown!"))
33   Вызывает FBaseDynamicMeshSelector::Shutdown()
```

<a id="sym-672613"></a>

## FBaseDynamicMeshSelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 38 · function

```
void FBaseDynamicMeshSelector::Initialize(FGeometryIdentifier SourceGeometryIdentifierIn,UDynamicMesh * TargetMeshIn,TUniqueFunction<UE::Geometry::FTransformSRT3d ()> GetWorldTransformFuncIn)
```

AST · строки 38–50

```
43 Вызывает check(TargetMeshIn != nullptr)
45 Записывает в SourceGeometryIdentifier значение SourceGeometryIdentifierIn
46 Записывает в TargetMesh значение TargetMeshIn
47 Записывает в GetWorldTransformFunc значение MoveTemp(GetWorldTransformFuncIn)
49 Вызывает RegisterMeshChangedHandler()
```

<a id="sym-672614"></a>

## FBaseDynamicMeshSelector::RegisterMeshChangedHandler

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 52 · function

```
void FBaseDynamicMeshSelector::RegisterMeshChangedHandler()
```

AST · строки 52–58

```
54 Записывает в TargetMesh_OnMeshChangedHandle значение TargetMesh->OnMeshChanged().AddLambda([this](UDynamicMesh* Mesh, FDynamicMeshChangeInfo ChangeInfo) { InvalidateOnMeshChange(ChangeInfo); })
```

<a id="sym-672615"></a>

## FBaseDynamicMeshSelector::RegisterMeshChangedHandler::__anonb057ab650102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 55 · function

```
FBaseDynamicMeshSelector::RegisterMeshChangedHandler::__anonb057ab650102(UDynamicMesh* Mesh, FDynamicMeshChangeInfo ChangeInfo)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает InvalidateOnMeshChange(ChangeInfo)
```

<a id="sym-672616"></a>

## FBaseDynamicMeshSelector::InvalidateOnMeshChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 60 · function

```
void FBaseDynamicMeshSelector::InvalidateOnMeshChange(FDynamicMeshChangeInfo ChangeInfo)
```

AST · строки 60–77

```
62 Вызывает ColliderMesh.Reset()
63 Вызывает GroupEdgeSegmentTree.Reset()
64 Вызывает PathFinder.Reset()
65 Вызывает CachedVolumeDistanceToSelection.Reset()
67 Объявляет — const bool bTopologyMayHaveChanged = ChangeInfo.Type != EDynamicMeshChangeType::MeshVertexChange && ChangeInfo.Type != EDynamicMeshChangeType::DeformationEdit;
70 Если (bTopologyMayHaveChanged)
72   Вызывает GroupTopology.Reset()
76 Вызывает NotifyGeometryModified()
```

<a id="sym-672617"></a>

## FBaseDynamicMeshSelector::SupportsSleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 79 · function

```
bool FBaseDynamicMeshSelector::SupportsSleep() const
```

Возвращает результат TargetMesh.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–83

```
82 Возвращает TargetMesh.IsValid()
```

<a id="sym-672618"></a>

## FBaseDynamicMeshSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 85 · function

```
void FBaseDynamicMeshSelector::Shutdown()
```

AST · строки 85–99

```
87 Если (TargetMesh.IsValid())
89   Вызывает TargetMesh->OnMeshChanged().Remove(TargetMesh_OnMeshChangedHandle)
90   Вызывает TargetMesh_OnMeshChangedHandle.Reset()
92   Вызывает ColliderMesh.Reset()
93   Вызывает GroupTopology.Reset()
94   Вызывает GroupEdgeSegmentTree.Reset()
95   Вызывает PathFinder.Reset()
96   Вызывает CachedVolumeDistanceToSelection.Reset()
98 Записывает в TargetMesh значение nullptr
```

<a id="sym-672619"></a>

## FBaseDynamicMeshSelector::Sleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 101 · function

```
bool FBaseDynamicMeshSelector::Sleep()
```

AST · строки 101–121

```
103 Если (TargetMesh.IsValid() == false)
105   Возвращает false
108 Вызывает TargetMesh->OnMeshChanged().Remove(TargetMesh_OnMeshChangedHandle)
109 Вызывает TargetMesh_OnMeshChangedHandle.Reset()
111 Записывает в SleepingTargetMesh значение TargetMesh
112 Записывает в TargetMesh значение nullptr
114 Вызывает ColliderMesh.Reset()
115 Вызывает GroupTopology.Reset()
116 Вызывает GroupEdgeSegmentTree.Reset()
117 Вызывает PathFinder.Reset()
118 Вызывает CachedVolumeDistanceToSelection.Reset()
120 Возвращает true
```

<a id="sym-672620"></a>

## FBaseDynamicMeshSelector::Restore

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 123 · function

```
bool FBaseDynamicMeshSelector::Restore()
```

AST · строки 123–136

```
125 Если (SleepingTargetMesh.IsValid() == false)
127   Возвращает false
130 Записывает в TargetMesh значение SleepingTargetMesh.Get()
131 Записывает в SleepingTargetMesh значение nullptr
133 Вызывает RegisterMeshChangedHandler()
135 Возвращает true
```

<a id="sym-672621"></a>

## FBaseDynamicMeshSelector::InitializeSelectionFromPredicate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 139 · function

```
void FBaseDynamicMeshSelector::InitializeSelectionFromPredicate(FGeometrySelection & SelectionOut,TFunctionRef<bool (UE::Geometry::FGeoSelectionID)> SelectionIDPredicate,EInitializeSelectionMode InitializeMode,const FGeometrySelection * ReferenceSelection)
```

AST · строки 139–177

```
145 Если (IsLockable() && IsLocked())
145   Завершает вызов без значения
147 Объявляет — const FGroupTopology* UseGroupTopology = ( SelectionOut.TopologyType == EGeometryTopologyType::Polygroup ) ? GetGroupTopology() : nullptr;
150 Если (InitializeMode != EInitializeSelectionMode::All && ! ensure(ReferenceSelection != nullptr) )
152   Завершает вызов без значения
155 Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { if (InitializeMode == EInitializeSelectionMode::Connected) { UE::Geometry::MakeSelectAllConnectedSelection(Mesh, UseGroupTopology, *ReferenceSelection, SelectionIDPredicate, [](FGeoSelectionID, FGeoSelectionID) { return true; }, SelectionOut); } else if (InitializeMode == EInitializeSelectionMode::AdjacentToBorder) { UE::Geometry::FGeometrySelectionEditor TmpReadOnlyEditor; TmpReadOnlyEditor.Initialize( const_cast<FGeometrySelection*>(ReferenceSelection), (ReferenceSelection->TopologyType == EGeometryTopologyType::Polygroup) ); UE::Geometry::MakeBoundaryConnectedSelection(Mesh, UseGroupTopology, *ReferenceSelection, SelectionIDPredicate, SelectionOut); } else // All { UE::Geometry::MakeSelectAllSelection(Mesh, UseGroupTopology, SelectionIDPredicate, SelectionOut); } })
```

<a id="sym-672622"></a>

## FBaseDynamicMeshSelector::InitializeSelectionFromPredicate::__anonb057ab650202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 156 · function

```
FBaseDynamicMeshSelector::InitializeSelectionFromPredicate::__anonb057ab650202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 156–176

```
155 Захват лямбды — [&]
157 Если (InitializeMode == EInitializeSelectionMode::Connected)
159   Вызывает UE::Geometry::MakeSelectAllConnectedSelection(Mesh, UseGroupTopology, *ReferenceSelection, SelectionIDPredicate, [](FGeoSelectionID, FGeoSelectionID) { return true; }, SelectionOut)
164 Иначе
164   Если (InitializeMode == EInitializeSelectionMode::AdjacentToBorder)
166     Объявляет — UE::Geometry::FGeometrySelectionEditor TmpReadOnlyEditor;
167     Вызывает TmpReadOnlyEditor.Initialize( const_cast<FGeometrySelection*>(ReferenceSelection), (ReferenceSelection->TopologyType == EGeometryTopologyType::Polygroup) )
169     Вызывает UE::Geometry::MakeBoundaryConnectedSelection(Mesh, UseGroupTopology, *ReferenceSelection, SelectionIDPredicate, SelectionOut)
172   Иначе
174     Вызывает UE::Geometry::MakeSelectAllSelection(Mesh, UseGroupTopology, SelectionIDPredicate, SelectionOut)
```

<a id="sym-672623"></a>

## FBaseDynamicMeshSelector::InitializeSelectionFromPredicate::__anonb057ab650202::__anonb057ab650302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 161 · function

```
FBaseDynamicMeshSelector::InitializeSelectionFromPredicate::__anonb057ab650202::__anonb057ab650302(FGeoSelectionID, FGeoSelectionID)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Возвращает true
```

<a id="sym-672624"></a>

## FBaseDynamicMeshSelector::UpdateSelectionFromSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 181 · function

```
void FBaseDynamicMeshSelector::UpdateSelectionFromSelection(const FGeometrySelection & FromSelection,bool bAllowConversion,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionDelta * SelectionDelta)
```

AST · строки 181–221

```
188 Если (IsLockable() && IsLocked())
188   Завершает вызов без значения
190 Если ( FromSelection.IsSameType(SelectionEditor.GetSelection()) )
192   Вызывает UE::Geometry::UpdateSelectionWithNewElements(&SelectionEditor, UpdateConfig.ChangeType, FromSelection.Selection.Array(), SelectionDelta)
194   Завершает вызов без значения
197 Если (bAllowConversion == false)
199   Завершает вызов без значения
202 Объявляет — bool bConverted = false;
203 Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { FGeometrySelection TempSelection; TempSelection.InitializeTypes(SelectionEditor.GetElementType(), SelectionEditor.GetTopologyType()); bConverted = UE::Geometry::ConvertSelection(Mesh, GetGroupTopology(), FromSelection, TempSelection, EEnumerateSelectionConversionParams::ContainSelection); // todo do not always need group topology here... if ( bConverted ) { UE::Geometry::UpdateSelectionWithNewElements(&SelectionEditor, UpdateConfig.ChangeType, TempSelection.Selection.Array(), SelectionDelta); } })
214 Если (bConverted)
216   Завершает вызов без значения
```

<a id="sym-672625"></a>

## FBaseDynamicMeshSelector::UpdateSelectionFromSelection::__anonb057ab650402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 204 · function

```
FBaseDynamicMeshSelector::UpdateSelectionFromSelection::__anonb057ab650402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 204–213

```
203 Захват лямбды — [&]
205 Объявляет — FGeometrySelection TempSelection;
206 Вызывает TempSelection.InitializeTypes(SelectionEditor.GetElementType(), SelectionEditor.GetTopologyType())
207 Записывает в bConverted значение UE::Geometry::ConvertSelection(Mesh, GetGroupTopology(), FromSelection, TempSelection, EEnumerateSelectionConversionParams::ContainSelection)
208 Если ( bConverted )
210   Вызывает UE::Geometry::UpdateSelectionWithNewElements(&SelectionEditor, UpdateConfig.ChangeType, TempSelection.Selection.Array(), SelectionDelta)
```

<a id="sym-672626"></a>

## FBaseDynamicMeshSelector::RayHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 225 · function

```
bool FBaseDynamicMeshSelector::RayHitTest(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionHitQueryConfig QueryConfig,FInputRayHit & HitResultOut)
```

AST · строки 225–272

```
230 Записывает в HitResultOut значение FInputRayHit()
231 Если (IsLockable() && IsLocked())
231   Возвращает false
235 Объявляет — IMeshSpatial::FQueryOptions SpatialQueryOptions;
236 Если (!QueryConfig.bHitBackFaces)
238   Записывает в SpatialQueryOptions.TriangleFilterF значение [&](int32 Tid) { return GetColliderMesh()->GetTriNormal(Tid).Dot(RayInfo.WorldRay.Direction) < 0; }
242 Объявляет — FTransformSRT3d WorldTransform = GetWorldTransformFunc();
243 Объявляет — FRay3d LocalRay = WorldTransform.InverseTransformRay(RayInfo.WorldRay);
244 Объявляет — double RayHitT;
244 Объявляет — int32 HitTriangleID;
244 Объявляет — FVector3d HitBaryCoords;
245 Если (GetColliderMesh()->FindNearestHitTriangle(LocalRay, RayHitT, HitTriangleID, HitBaryCoords, SpatialQueryOptions))
247   Записывает в HitResultOut.bHit значение true
248   Записывает в HitResultOut.HitIdentifier значение HitTriangleID
249   Записывает в HitResultOut.HitOwner значение TargetMesh.Get()
250   Объявляет — FVector3d WorldPosition = WorldTransform.TransformPosition(LocalRay.PointAt(RayHitT));
251   Записывает в HitResultOut.HitDepth значение RayInfo.WorldRay.GetParameter(WorldPosition)
253 Иначе
253   Если ( QueryConfig.TopologyType == EGeometryTopologyType::Polygroup && QueryConfig.ElementType == EGeometryElementType::Edge )
255     Объявляет — auto EdgeHitToleranceTest = [RayInfo, WorldTransform](int32 ID, const FVector3d& A, const FVector3d& B) { return ToolSceneQueriesUtil::PointSnapQuery(RayInfo.CameraState, WorldTransform.TransformPosition(A), WorldTransform.TransformPosition(B)); };
260     Объявляет — FSegmentTree3::FSegment Segment;
261     Объявляет — FSegmentTree3::FRayNearestSegmentInfo SegmentInfo;
262     Если (GetGroupEdgeSpatial()->FindNearestVisibleSegmentHitByRay(LocalRay, EdgeHitToleranceTest, Segment, SegmentInfo))
264       Записывает в HitResultOut.bHit значение true
265       Записывает в HitResultOut.HitIdentifier значение Segment.ID
266       Записывает в HitResultOut.HitOwner значение TargetMesh.Get()
267       Объявляет — FVector3d WorldPosition = WorldTransform.TransformPosition(LocalRay.PointAt(SegmentInfo.RayParam));
268       Записывает в HitResultOut.HitDepth значение RayInfo.WorldRay.GetParameter(WorldPosition)
271 Возвращает HitResultOut.bHit
```

<a id="sym-672627"></a>

## FBaseDynamicMeshSelector::RayHitTest::__anonb057ab650502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 238 · function

```
FBaseDynamicMeshSelector::RayHitTest::__anonb057ab650502(int32 Tid)
```

Лямбда AST · строки 238–240

```
238 Захват лямбды — [&]
239 Возвращает GetColliderMesh()->GetTriNormal(Tid).Dot(RayInfo.WorldRay.Direction) < 0
```

<a id="sym-672628"></a>

## FBaseDynamicMeshSelector::RayHitTest::__anonb057ab650602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 256 · function

```
FBaseDynamicMeshSelector::RayHitTest::__anonb057ab650602(int32 ID, const FVector3d& A, const FVector3d& B)
```

Лямбда AST · строки 256–259

```
255 Захват лямбды — [RayInfo, WorldTransform]
257 Возвращает ToolSceneQueriesUtil::PointSnapQuery(RayInfo.CameraState, WorldTransform.TransformPosition(A), WorldTransform.TransformPosition(B))
```

<a id="sym-672629"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 275 · function

```
void FBaseDynamicMeshSelector::UpdateSelectionViaRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 275–301

```
281 Если (IsLockable() && IsLocked())
281   Завершает вызов без значения
283 Если (SelectionEditor.GetTopologyType() == EGeometryTopologyType::Triangle)
285   Вызывает UpdateSelectionViaRaycast_MeshTopology(RayInfo, SelectionEditor, UpdateConfig, ResultOut)
286   Завершает вызов без значения
288 Вызывает check(SelectionEditor.GetTopologyType() == EGeometryTopologyType::Polygroup)
290 Если (SelectionEditor.GetElementType() == EGeometryElementType::Edge)
292   Вызывает UpdateSelectionViaRaycast_GroupEdges(RayInfo, SelectionEditor, UpdateConfig, ResultOut)
294 Иначе
296   Объявляет — FRay3d LocalRay = GetWorldTransformFunc().InverseTransformRay(RayInfo.WorldRay);
297   Вызывает UE::Geometry::UpdateGroupSelectionViaRaycast( GetColliderMesh(), GetGroupTopology(), &SelectionEditor, LocalRay, UpdateConfig, ResultOut)
```

<a id="sym-672630"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 303 · function

```
void FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 303–356

```
309 Объявляет — FRay3d LocalRay = GetWorldTransformFunc().InverseTransformRay(RayInfo.WorldRay);
310 Вызывает UE::Geometry::UpdateTriangleSelectionViaRaycast( GetColliderMesh(), &SelectionEditor, LocalRay, UpdateConfig, ResultOut)
316 Если (SelectionEditor.GetElementType() == EGeometryElementType::Edge)
318   Объявляет — auto AffectBothTriEdgeIDs = [this, &SelectionEditor, &ResultOut](const EGeometrySelectionChangeType ChangeType) { ensure(ChangeType == EGeometrySelectionChangeType::Add || ChangeType == EGeometrySelectionChangeType::Remove); const TArray<uint64>& DeltaElements = (ChangeType == EGeometrySelectionChangeType::Add ? ResultOut.SelectionDelta.Added : ResultOut.SelectionDelta.Removed); TArray<uint64> ElementsToUpdateInSelection; for (const uint64 Element : DeltaElements) { FMeshTriEdgeID TriEdgeID(FGeoSelectionID(Element).GeometryID); TargetMesh->ProcessMesh([TriEdgeID, &ElementsToUpdateInSelection](const UE::Geometry::FDynamicMesh3& SourceMesh) { // the added or removed EdgeID const int32 EdgeID = SourceMesh.IsTriangle(TriEdgeID.TriangleID) ? SourceMesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex) : IndexConstants::InvalidID; if (SourceMesh.IsEdge(EdgeID)) { SourceMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [TriEdgeID, &ElementsToUpdateInSelection](const FMeshTriEdgeID OtherTriEdgeID) { // avoid adding to the selection the edge which already exists in selection // OR removing from the selection the edge which has already been removed if (OtherTriEdgeID.TriangleID == TriEdgeID.TriangleID) { return; } ElementsToUpdateInSelection.Add(OtherTriEdgeID.Encoded()); }); } }); } // adds/removes from SelectionEditor and adds to ResultOut.SelectionDelta.Added/Removed UpdateSelectionWithNewElements(&SelectionEditor, ChangeType, ElementsToUpdateInSelection, &ResultOut.SelectionDelta); };
353   Вызывает AffectBothTriEdgeIDs(EGeometrySelectionChangeType::Add)
354   Вызывает AffectBothTriEdgeIDs(EGeometrySelectionChangeType::Remove)
```

<a id="sym-672631"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology::__anonb057ab650702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 319 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology::__anonb057ab650702(const EGeometrySelectionChangeType ChangeType)
```

Лямбда AST · строки 319–350

```
318 Захват лямбды — [this, &SelectionEditor, &ResultOut]
320 Вызывает ensure(ChangeType == EGeometrySelectionChangeType::Add || ChangeType == EGeometrySelectionChangeType::Remove)
322 Объявляет — const TArray<uint64>& DeltaElements = (ChangeType == EGeometrySelectionChangeType::Add ? ResultOut.SelectionDelta.Added : ResultOut.SelectionDelta.Removed);
324 Объявляет — TArray<uint64> ElementsToUpdateInSelection;
325 Перебор — for (const uint64 Element : DeltaElements)
327   Объявляет — FMeshTriEdgeID TriEdgeID(FGeoSelectionID(Element).GeometryID);
328   Вызывает TargetMesh->ProcessMesh([TriEdgeID, &ElementsToUpdateInSelection](const UE::Geometry::FDynamicMesh3& SourceMesh) { // the added or removed EdgeID const int32 EdgeID = SourceMesh.IsTriangle(TriEdgeID.TriangleID) ? SourceMesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex) : IndexConstants::InvalidID; if (SourceMesh.IsEdge(EdgeID)) { SourceMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [TriEdgeID, &ElementsToUpdateInSelection](const FMeshTriEdgeID OtherTriEdgeID) { // avoid adding to the selection the edge which already exists in selection // OR removing from the selection the edge which has already been removed if (OtherTriEdgeID.TriangleID == TriEdgeID.TriangleID) { return; } ElementsToUpdateInSelection.Add(OtherTriEdgeID.Encoded()); }); } })
349 Вызывает UpdateSelectionWithNewElements(&SelectionEditor, ChangeType, ElementsToUpdateInSelection, &ResultOut.SelectionDelta)
```

<a id="sym-672632"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology::__anonb057ab650702::__anonb057ab650802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 329 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology::__anonb057ab650702::__anonb057ab650802(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 329–346

```
328 Захват лямбды — [TriEdgeID, &ElementsToUpdateInSelection]
331 Объявляет — const int32 EdgeID = SourceMesh.IsTriangle(TriEdgeID.TriangleID) ? SourceMesh.GetTriEdge(TriEdgeID.TriangleID, TriEdgeID.TriEdgeIndex) : IndexConstants::InvalidID;
332 Если (SourceMesh.IsEdge(EdgeID))
334   Вызывает SourceMesh.EnumerateTriEdgeIDsFromEdgeID(EdgeID, [TriEdgeID, &ElementsToUpdateInSelection](const FMeshTriEdgeID OtherTriEdgeID) { // avoid adding to the selection the edge which already exists in selection // OR removing from the selection the edge which has already been removed if (OtherTriEdgeID.TriangleID == TriEdgeID.TriangleID) { return; } ElementsToUpdateInSelection.Add(OtherTriEdgeID.Encoded()); })
```

<a id="sym-672633"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology::__anonb057ab650702::__anonb057ab650802::__anonb057ab650902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 336 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology::__anonb057ab650702::__anonb057ab650802::__anonb057ab650902(const FMeshTriEdgeID OtherTriEdgeID)
```

Лямбда AST · строки 336–344

```
335 Захват лямбды — [TriEdgeID, &ElementsToUpdateInSelection]
339 Если (OtherTriEdgeID.TriangleID == TriEdgeID.TriangleID)
341   Завершает вызов без значения
343 Вызывает ElementsToUpdateInSelection.Add(OtherTriEdgeID.Encoded())
```

<a id="sym-672634"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 359 · function

```
void FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 359–429

```
365 Объявляет — FTransformSRT3d WorldTransform = GetWorldTransformFunc();
366 Объявляет — FRay3d LocalRay = WorldTransform.InverseTransformRay(RayInfo.WorldRay);
368 Объявляет — auto EdgeHitToleranceTest = [RayInfo, WorldTransform](int32 ID, const FVector3d& A, const FVector3d& B) { return ToolSceneQueriesUtil::PointSnapQuery(RayInfo.CameraState, WorldTransform.TransformPosition(A), WorldTransform.TransformPosition(B)); };
374 Объявляет — IMeshSpatial::FQueryOptions SpatialQueryOptions;
375 Если (!SelectionEditor.GetQueryConfig().bHitBackFaces)
377   Записывает в SpatialQueryOptions.TriangleFilterF значение [&](int32 Tid) { return GetColliderMesh()->GetTriNormal(Tid).Dot(LocalRay.Direction) < 0; }
382 Если (SelectionEditor.GetQueryConfig().bOnlyVisible)
387   Объявляет — double RayHitT;
387   Объявляет — int32 HitTriangleID;
387   Объявляет — FVector3d HitBaryCoords;
388   Объявляет — bool bSurfaceMeshHit = GetColliderMesh()->FindNearestHitTriangle(LocalRay, RayHitT, HitTriangleID, HitBaryCoords, SpatialQueryOptions);
389   Если (bSurfaceMeshHit)
391     Объявляет — FVector3d SurfaceHitPos = LocalRay.PointAt(RayHitT);
392     Объявляет — FSegmentTree3::FSegment Segment;
393     Если (GetGroupEdgeSpatial()->FindNearestSegment(SurfaceHitPos, Segment))
395       Объявляет — FVector3d SegmentPoint = Segment.Segment.NearestPoint(SurfaceHitPos);
396       Если (EdgeHitToleranceTest(0, SurfaceHitPos, SegmentPoint))
398         Объявляет — int32 GroupEdgeID = GetGroupTopology()->FindGroupEdgeID(Segment.ID);
399         Если (GroupEdgeID >= 0)
401           Объявляет — FMeshTriEdgeID TriEdgeID;
402           Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { TriEdgeID = Mesh.GetTriEdgeIDFromEdgeID(Segment.ID); })
403           Объявляет — FGeoSelectionID SelectionID(TriEdgeID.Encoded(), GroupEdgeID);
404           Записывает в ResultOut.bSelectionModified значение UpdateSelectionWithNewElements(&SelectionEditor, UpdateConfig.ChangeType, TArray<uint64>{SelectionID.Encoded()}, & ResultOut.SelectionDelta)
405           Записывает в ResultOut.bSelectionMissed значение false
410     Завершает вызов без значения
415 Объявляет — FSegmentTree3::FSegment Segment;
416 Объявляет — FSegmentTree3::FRayNearestSegmentInfo SegmentInfo;
417 Если (GetGroupEdgeSpatial()->FindNearestVisibleSegmentHitByRay(LocalRay, EdgeHitToleranceTest, Segment, SegmentInfo, SpatialQueryOptions))
419   Объявляет — int32 GroupEdgeID = GetGroupTopology()->FindGroupEdgeID(Segment.ID);
420   Если (GroupEdgeID >= 0)
422     Объявляет — FMeshTriEdgeID TriEdgeID;
423     Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { TriEdgeID = Mesh.GetTriEdgeIDFromEdgeID(Segment.ID); })
424     Объявляет — FGeoSelectionID SelectionID(TriEdgeID.Encoded(), GroupEdgeID);
425     Записывает в ResultOut.bSelectionModified значение UpdateSelectionWithNewElements(&SelectionEditor, UpdateConfig.ChangeType, TArray<uint64>{SelectionID.Encoded()}, & ResultOut.SelectionDelta)
426     Записывает в ResultOut.bSelectionMissed значение false
```

<a id="sym-672635"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 369 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650a02(int32 ID, const FVector3d& A, const FVector3d& B)
```

Лямбда AST · строки 369–372

```
368 Захват лямбды — [RayInfo, WorldTransform]
370 Возвращает ToolSceneQueriesUtil::PointSnapQuery(RayInfo.CameraState, WorldTransform.TransformPosition(A), WorldTransform.TransformPosition(B))
```

<a id="sym-672636"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 377 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650b02(int32 Tid)
```

Лямбда AST · строки 377–379

```
377 Захват лямбды — [&]
378 Возвращает GetColliderMesh()->GetTriNormal(Tid).Dot(LocalRay.Direction) < 0
```

<a id="sym-672637"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 402 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650c02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [&]
402 Записывает в TriEdgeID значение Mesh.GetTriEdgeIDFromEdgeID(Segment.ID)
```

<a id="sym-672638"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 423 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges::__anonb057ab650d02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [&]
423 Записывает в TriEdgeID значение Mesh.GetTriEdgeIDFromEdgeID(Segment.ID)
```

<a id="sym-672639"></a>

## FBaseDynamicMeshSelector::GetSelectionPreviewForRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 434 · function

```
void FBaseDynamicMeshSelector::GetSelectionPreviewForRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & PreviewEditor)
```

AST · строки 434–444

```
438 Если (IsLockable() && IsLocked())
438   Завершает вызов без значения
440 Объявляет — FGeometrySelectionUpdateResult UpdateResult;
441 Вызывает UpdateSelectionViaRaycast(RayInfo, PreviewEditor, FGeometrySelectionUpdateConfig(), // defaults to add UpdateResult)
```

<a id="sym-672640"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 448 · function

```
void FBaseDynamicMeshSelector::UpdateSelectionViaShape(const FWorldShapeQueryInfo & ShapeInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 448–604

```
454 Записывает в ResultOut.bSelectionModified значение false
455 Записывает в ResultOut.bSelectionMissed значение true
457 Если (IsLockable() && IsLocked())
457   Завершает вызов без значения
459 Объявляет — FTransformSRT3d WorldTransform = GetWorldTransformFunc();
460 Объявляет — TArray<uint64> InsideElements;
465 Если ( SelectionEditor.GetTopologyType() == EGeometryTopologyType::Triangle )
467   Если ( SelectionEditor.GetElementType() == EGeometryElementType::Vertex )
469     Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { TArray<uint64> InsidePoints; for ( int32 vid : Mesh.VertexIndicesItr() ) { FVector3d WorldPos = WorldTransform.TransformPosition(Mesh.GetVertex(vid)); if ( ShapeInfo.Convex.IntersectPoint(WorldPos) ) { InsideElements.Add( FGeoSelectionID::MeshVertex(vid).Encoded() ); } } })
482   Иначе
482     Если ( SelectionEditor.GetElementType() == EGeometryElementType::Edge )
484       Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { TArray<uint64> InsideEdges; for ( int32 eid : Mesh.EdgeIndicesItr() ) { FVector3d A,B; Mesh.GetEdgeV(eid, A,B); A = WorldTransform.TransformPosition(A); B = WorldTransform.TransformPosition(B); if ( ShapeInfo.Convex.IntersectLineSegment(A,B) ) { InsideElements.Add( FGeoSelectionID::MeshEdge( Mesh.GetTriEdgeIDFromEdgeID(eid) ).Encoded() ); } } })
500     Иначе
500       Если (SelectionEditor.GetElementType() == EGeometryElementType::Face)
502         Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { TArray<uint64> InsideFaces; for ( int32 tid : Mesh.TriangleIndicesItr() ) { FVector3d A,B,C; Mesh.GetTriVertices(tid, A,B,C); A = WorldTransform.TransformPosition(A); B = WorldTransform.TransformPosition(B); C = WorldTransform.TransformPosition(C); bool bFullyContained = false; if ( ShapeInfo.Convex.IntersectTriangle(A,B,C, bFullyContained) ) { InsideElements.Add( FGeoSelectionID::MeshTriangle(tid).Encoded() ); } } })
521 Иначе
521   Если ( SelectionEditor.GetTopologyType() == EGeometryTopologyType::Polygroup )
523     Объявляет — const FGroupTopology* UseGroupTopology = GetGroupTopology();
525     Если ( SelectionEditor.GetElementType() == EGeometryElementType::Vertex )
527       Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { for (const FGroupTopology::FCorner& Corner : UseGroupTopology->Corners) { FVector3d WorldPos = WorldTransform.TransformPosition(Mesh.GetVertex(Corner.VertexID)); if ( ShapeInfo.Convex.IntersectPoint(WorldPos) ) { InsideElements.Add( FGeoSelectionID(Corner.VertexID, UseGroupTopology->GetCornerIDFromVertexID(Corner.VertexID)).Encoded() ); } } })
540     Иначе
540       Если (SelectionEditor.GetElementType() == EGeometryElementType::Edge)
542         Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { int32 NumEdges = UseGroupTopology->Edges.Num(); for ( int32 GroupEdgeID = 0; GroupEdgeID < NumEdges; ++GroupEdgeID) { const FGroupTopology::FGroupEdge& Edge = UseGroupTopology->Edges[GroupEdgeID]; bool bAnyIntersects = false; for (int32 eid : Edge.Span.Edges) { FVector3d A,B; Mesh.GetEdgeV(eid, A,B); A = WorldTransform.TransformPosition(A); B = WorldTransform.TransformPosition(B); if (ShapeInfo.Convex.IntersectLineSegment(A,B)) { bAnyIntersects = true; break; } } if (bAnyIntersects) { FMeshTriEdgeID EdgeTriID = Mesh.GetTriEdgeIDFromEdgeID(Edge.Span.Edges[0]); InsideElements.Add( FGeoSelectionID( EdgeTriID.Encoded(), GroupEdgeID).Encoded()); } } })
569       Иначе
569         Если (SelectionEditor.GetElementType() == EGeometryElementType::Face)
571           Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { for (const FGroupTopology::FGroup& Group : UseGroupTopology->Groups) { bool bAnyIntersects = false; for (int32 tid : Group.Triangles) { FVector3d A,B,C; Mesh.GetTriVertices(tid, A,B,C); A = WorldTransform.TransformPosition(A); B = WorldTransform.TransformPosition(B); C = WorldTransform.TransformPosition(C); bool bFullyContained = false; if (ShapeInfo.Convex.IntersectTriangle(A,B,C, bFullyContained)) { bAnyIntersects = true; break; } } if (bAnyIntersects) { InsideElements.Add( FGeoSelectionID(Group.Triangles[0], Group.GroupID).Encoded()); } } })
599 Если (InsideElements.Num() > 0 )
601   Записывает в ResultOut.bSelectionModified значение UpdateSelectionWithNewElements(&SelectionEditor, UpdateConfig.ChangeType, InsideElements, &ResultOut.SelectionDelta)
602   Записывает в ResultOut.bSelectionMissed значение false
```

<a id="sym-672641"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab650e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 470 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab650e02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 470–480

```
469 Захват лямбды — [&]
471 Объявляет — TArray<uint64> InsidePoints;
472 Перебор — for ( int32 vid : Mesh.VertexIndicesItr() )
474   Объявляет — FVector3d WorldPos = WorldTransform.TransformPosition(Mesh.GetVertex(vid));
475   Если ( ShapeInfo.Convex.IntersectPoint(WorldPos) )
477     Вызывает InsideElements.Add( FGeoSelectionID::MeshVertex(vid).Encoded() )
```

<a id="sym-672642"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab650f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 485 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab650f02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 485–498

```
484 Захват лямбды — [&]
486 Объявляет — TArray<uint64> InsideEdges;
487 Перебор — for ( int32 eid : Mesh.EdgeIndicesItr() )
489   Объявляет — FVector3d A,B;
490   Вызывает Mesh.GetEdgeV(eid, A,B)
491   Записывает в A значение WorldTransform.TransformPosition(A)
492   Записывает в B значение WorldTransform.TransformPosition(B)
493   Если ( ShapeInfo.Convex.IntersectLineSegment(A,B) )
495     Вызывает InsideElements.Add( FGeoSelectionID::MeshEdge( Mesh.GetTriEdgeIDFromEdgeID(eid) ).Encoded() )
```

<a id="sym-672643"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 503 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651002(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 503–518

```
502 Захват лямбды — [&]
504 Объявляет — TArray<uint64> InsideFaces;
505 Перебор — for ( int32 tid : Mesh.TriangleIndicesItr() )
507   Объявляет — FVector3d A,B,C;
508   Вызывает Mesh.GetTriVertices(tid, A,B,C)
509   Записывает в A значение WorldTransform.TransformPosition(A)
510   Записывает в B значение WorldTransform.TransformPosition(B)
511   Записывает в C значение WorldTransform.TransformPosition(C)
512   Объявляет — bool bFullyContained = false;
513   Если ( ShapeInfo.Convex.IntersectTriangle(A,B,C, bFullyContained) )
515     Вызывает InsideElements.Add( FGeoSelectionID::MeshTriangle(tid).Encoded() )
```

<a id="sym-672644"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 528 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 528–537

```
527 Захват лямбды — [&]
529 Перебор — for (const FGroupTopology::FCorner& Corner : UseGroupTopology->Corners)
531   Объявляет — FVector3d WorldPos = WorldTransform.TransformPosition(Mesh.GetVertex(Corner.VertexID));
532   Если ( ShapeInfo.Convex.IntersectPoint(WorldPos) )
534     Вызывает InsideElements.Add( FGeoSelectionID(Corner.VertexID, UseGroupTopology->GetCornerIDFromVertexID(Corner.VertexID)).Encoded() )
```

<a id="sym-672645"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 543 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 543–567

```
542 Захват лямбды — [&]
544 Объявляет — int32 NumEdges = UseGroupTopology->Edges.Num();
545 Цикл — for ( int32 GroupEdgeID = 0; GroupEdgeID < NumEdges; ++GroupEdgeID)
547   Объявляет — const FGroupTopology::FGroupEdge& Edge = UseGroupTopology->Edges[GroupEdgeID];
548   Объявляет — bool bAnyIntersects = false;
549   Перебор — for (int32 eid : Edge.Span.Edges)
551     Объявляет — FVector3d A,B;
552     Вызывает Mesh.GetEdgeV(eid, A,B)
553     Записывает в A значение WorldTransform.TransformPosition(A)
554     Записывает в B значение WorldTransform.TransformPosition(B)
555     Если (ShapeInfo.Convex.IntersectLineSegment(A,B))
557       Записывает в bAnyIntersects значение true
558       Выходит из ближайшего цикла или switch — break;
561   Если (bAnyIntersects)
563     Объявляет — FMeshTriEdgeID EdgeTriID = Mesh.GetTriEdgeIDFromEdgeID(Edge.Span.Edges[0]);
564     Вызывает InsideElements.Add( FGeoSelectionID( EdgeTriID.Encoded(), GroupEdgeID).Encoded())
```

<a id="sym-672646"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 572 · function

```
FBaseDynamicMeshSelector::UpdateSelectionViaShape::__anonb057ab651302(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 572–595

```
571 Захват лямбды — [&]
573 Перебор — for (const FGroupTopology::FGroup& Group : UseGroupTopology->Groups)
575   Объявляет — bool bAnyIntersects = false;
576   Перебор — for (int32 tid : Group.Triangles)
578     Объявляет — FVector3d A,B,C;
579     Вызывает Mesh.GetTriVertices(tid, A,B,C)
580     Записывает в A значение WorldTransform.TransformPosition(A)
581     Записывает в B значение WorldTransform.TransformPosition(B)
582     Записывает в C значение WorldTransform.TransformPosition(C)
583     Объявляет — bool bFullyContained = false;
584     Если (ShapeInfo.Convex.IntersectTriangle(A,B,C, bFullyContained))
586       Записывает в bAnyIntersects значение true
587       Выходит из ближайшего цикла или switch — break;
590   Если (bAnyIntersects)
592     Вызывает InsideElements.Add( FGeoSelectionID(Group.Triangles[0], Group.GroupID).Encoded())
```

<a id="sym-672647"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 607 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void FBaseDynamicMeshSelector::UpdateSoftSelection(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

AST · строки 607–635

```
612 Вызывает Selection.SoftSelectedVertices.Reset()
614 Если (InSoftSelectionConfig.bRecomputeDistances)
616   Вызывает PathFinder.Reset()
617   Вызывает CachedVolumeDistanceToSelection.Reset()
620 Если (!InSoftSelectionConfig.bEnabled)
622   Завершает вызов без значения
625 Выбор ветви — switch (InSoftSelectionConfig.DistanceMode)
627   Ветка ESoftSelectionDistanceMode::Volume
628     Вызывает UpdateSoftSelection_Volume(Selection, InSoftSelectionConfig)
629     Выходит из ближайшего цикла или switch — break;
630   Ветка ESoftSelectionDistanceMode::Surface
631   Ветка default
632     Вызывает UpdateSoftSelection_Surface(Selection, InSoftSelectionConfig)
633     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-672648"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Surface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 637 · function

```
void FBaseDynamicMeshSelector::UpdateSoftSelection_Surface(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

AST · строки 637–719

```
642 Если (!PathFinder.IsValid())
645   Записывает в PathFinder значение MakePimpl<TMeshDijkstra<FDynamicMesh3>>(GetDynamicMesh()->GetMeshPtr())
646   Объявляет — TArray<TMeshDijkstra<FDynamicMesh3>::FSeedPoint> SeedPoints;
648   Объявляет — TSet<int32> VertexIDs;
649   Вызывает GetDynamicMesh()->ProcessMesh([&Selection, &VertexIDs, this](const FDynamicMesh3& SourceMesh) { // get set of selected vertex IDs, and then vector (only converting to vector for VertexToTriangleOneRing...) if (Selection.TopologyType == EGeometryTopologyType::Polygroup) { UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, GetGroupTopology(), FTransform::Identity, [&VertexIDs](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } ); } else { UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, nullptr, [&VertexIDs](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } ); } })
666   Перебор — for (const int32 SelectedVertex : VertexIDs)
668     Вызывает SeedPoints.Add({ SelectedVertex, SelectedVertex, 0 })
672   Вызывает PathFinder->ComputeToMaxDistance(SeedPoints, TNumericLimits<double>::Max())
676 Вызывает PathFinder->EnumerateComputedPoint([&Selection, &InSoftSelectionConfig, this](TMeshDijkstra<FDynamicMesh3>::FComputedPoint InPoint) { // Skip points already in the selection if (InPoint.bSeedPoint) { return; } const double& Radius = InSoftSelectionConfig.Radius; if (InPoint.GraphDistance > Radius) { return; } FGeoSelectionID SelectionID; bool bAddPoint = false; if (Selection.TopologyType == EGeometryTopologyType::Triangle) { SelectionID = FGeoSelectionID((uint32)InPoint.PointID); bAddPoint = true; } else if (Selection.TopologyType == EGeometryTopologyType::Polygroup) { const int32 CornerID = GetGroupTopology()->GetCornerIDFromVertexID(InPoint.PointID); if (CornerID != IndexConstants::InvalidID) { bAddPoint = true; SelectionID = FGeoSelectionID(InPoint.PointID, CornerID); } } if (bAddPoint) { uint64 SelectionIDEncoded = SelectionID.Encoded(); double NormalizedDistance = Radius > UE_SMALL_NUMBER ? InPoint.GraphDistance / Radius : 0.0 ; double Weight = FMath::CubicInterp(1.0, 0.0, 0.0, 0.0, NormalizedDistance); Selection.SoftSelectedVertices.Add(SelectionIDEncoded, Weight); } })
```

<a id="sym-672649"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 650 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651402(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 650–664

```
649 Захват лямбды — [&Selection, &VertexIDs, this]
652 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
654   Вызывает UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, GetGroupTopology(), FTransform::Identity, [&VertexIDs](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } )
658 Иначе
660   Вызывает UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, nullptr, [&VertexIDs](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } )
```

<a id="sym-672650"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651402::__anonb057ab651502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 655 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651402::__anonb057ab651502(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 655–655

```
655 Захват лямбды — [&VertexIDs]
655 Вызывает VertexIDs.Add((int32)VertexID)
```

<a id="sym-672651"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651402::__anonb057ab651602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 661 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651402::__anonb057ab651602(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 661–661

```
661 Захват лямбды — [&VertexIDs]
661 Вызывает VertexIDs.Add((int32)VertexID)
```

<a id="sym-672652"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 677 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Surface::__anonb057ab651702(TMeshDijkstra<FDynamicMesh3>::FComputedPoint InPoint)
```

Лямбда AST · строки 677–718

```
676 Захват лямбды — [&Selection, &InSoftSelectionConfig, this]
679 Если (InPoint.bSeedPoint)
681   Завершает вызов без значения
684 Объявляет — const double& Radius = InSoftSelectionConfig.Radius;
686 Если (InPoint.GraphDistance > Radius)
688   Завершает вызов без значения
691 Объявляет — FGeoSelectionID SelectionID;
692 Объявляет — bool bAddPoint = false;
693 Если (Selection.TopologyType == EGeometryTopologyType::Triangle)
695   Записывает в SelectionID значение FGeoSelectionID((uint32)InPoint.PointID)
696   Записывает в bAddPoint значение true
698 Иначе
698   Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
700     Объявляет — const int32 CornerID = GetGroupTopology()->GetCornerIDFromVertexID(InPoint.PointID);
701     Если (CornerID != IndexConstants::InvalidID)
703       Записывает в bAddPoint значение true
704       Записывает в SelectionID значение FGeoSelectionID(InPoint.PointID, CornerID)
708 Если (bAddPoint)
710   Объявляет — uint64 SelectionIDEncoded = SelectionID.Encoded();
712   Объявляет — double NormalizedDistance = Radius > UE_SMALL_NUMBER ? InPoint.GraphDistance / Radius : 0.0 ;
714   Объявляет — double Weight = FMath::CubicInterp(1.0, 0.0, 0.0, 0.0, NormalizedDistance);
716   Вызывает Selection.SoftSelectedVertices.Add(SelectionIDEncoded, Weight)
```

<a id="sym-672653"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Volume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 721 · function

```
void FBaseDynamicMeshSelector::UpdateSoftSelection_Volume(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

AST · строки 721–844

```
726 Вызывает GetDynamicMesh()->ProcessMesh([&Selection, &InSoftSelectionConfig, this](const FDynamicMesh3& SourceMesh) { if (CachedVolumeDistanceToSelection.Num() != SourceMesh.MaxVertexID()) { CachedVolumeDistanceToSelection.Reset(); TArray<TPair<int32, FVector3d>> SeedVertices; TSet<int32> SeedVertexIDSet; auto AccumulateSeed = [&SeedVertices, &SeedVertexIDSet](uint32 VertexID, const FVector3d& Position) { bool bAlreadySeen = false; SeedVertexIDSet.Add((int32)VertexID, &bAlreadySeen); if (!bAlreadySeen) { SeedVertices.Emplace((int32)VertexID, Position); } }; if (Selection.TopologyType == EGeometryTopologyType::Polygroup) { UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, GetGroupTopology(), FTransform::Identity, AccumulateSeed); } else { UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, nullptr, AccumulateSeed); } if (SeedVertices.Num() == 0) { return; } FAxisAlignedBox3d UnionBox; for (const TPair<int32, FVector3d>& Seed : SeedVertices) { UnionBox.Contain(Seed.Value); } FSparseDynamicPointOctree3 SeedOctree; const double SeedExtent = FMath::Max(UnionBox.MaxDim(), 1.0); SeedOctree.ConfigureFromPointCountEstimate(SeedExtent, SeedVertices.Num()); for (int32 SeedIdx = 0; SeedIdx < SeedVertices.Num(); ++SeedIdx) { SeedOctree.InsertPoint(SeedIdx, SeedVertices[SeedIdx].Value); } const double DistanceThreshold = FMath::Max(SourceMesh.GetBounds().DiagonalLength() * 2.0, 1.0); CachedVolumeDistanceToSelection.Init(TNumericLimits<double>::Max(), SourceMesh.MaxVertexID()); ParallelFor(SourceMesh.MaxVertexID(), [&](int32 VertexID) { if (!SourceMesh.IsVertex(VertexID)) { return; } if (SeedVertexIDSet.Contains(VertexID)) { return; } const FVector3d VertexPos = SourceMesh.GetVertex(VertexID); const int32 NearestSeedIdx = SeedOctree.FindClosestPoint( VertexPos, DistanceThreshold, [](int32) { return true; }, [&SeedVertices, &VertexPos](int32 SeedIdx) -> double { return FVector3d::DistSquared(VertexPos, SeedVertices[SeedIdx].Value); }); if (NearestSeedIdx != INDEX_NONE) { CachedVolumeDistanceToSelection[VertexID] = FVector3d::Distance(VertexPos, SeedVertices[NearestSeedIdx].Value); } }); } const double Radius = InSoftSelectionConfig.Radius; if (Radius <= 0.0) { return; } const FGroupTopology* const PolygroupTopology = (Selection.TopologyType == EGeometryTopologyType::Polygroup) ? GetGroupTopology() : nullptr; for (const int32 VertexID : SourceMesh.VertexIndicesItr()) { const double Distance = CachedVolumeDistanceToSelection[VertexID]; if (Distance > Radius) { continue; } FGeoSelectionID SelectionID; bool bAddPoint = false; if (Selection.TopologyType == EGeometryTopologyType::Triangle) { SelectionID = FGeoSelectionID((uint32)VertexID); bAddPoint = true; } else if (PolygroupTopology != nullptr) { const int32 CornerID = PolygroupTopology->GetCornerIDFromVertexID(VertexID); if (CornerID != IndexConstants::InvalidID) { bAddPoint = true; SelectionID = FGeoSelectionID((uint32)VertexID, CornerID); } } if (bAddPoint) { const double NormalizedDistance = Radius > UE_SMALL_NUMBER ? Distance / Radius : 0.0; const double Weight = FMath::CubicInterp(1.0, 0.0, 0.0, 0.0, NormalizedDistance); Selection.SoftSelectedVertices.Add(SelectionID.Encoded(), Weight); } } })
```

<a id="sym-672654"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 727 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 727–843

```
726 Захват лямбды — [&Selection, &InSoftSelectionConfig, this]
728 Если (CachedVolumeDistanceToSelection.Num() != SourceMesh.MaxVertexID())
730   Вызывает CachedVolumeDistanceToSelection.Reset()
732   Объявляет — TArray<TPair<int32, FVector3d>> SeedVertices;
733   Объявляет — TSet<int32> SeedVertexIDSet;
734   Объявляет — auto AccumulateSeed = [&SeedVertices, &SeedVertexIDSet](uint32 VertexID, const FVector3d& Position) { bool bAlreadySeen = false; SeedVertexIDSet.Add((int32)VertexID, &bAlreadySeen); if (!bAlreadySeen) { SeedVertices.Emplace((int32)VertexID, Position); } };
744   Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
746     Вызывает UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, GetGroupTopology(), FTransform::Identity, AccumulateSeed)
748   Иначе
750     Вызывает UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, nullptr, AccumulateSeed)
753   Если (SeedVertices.Num() == 0)
755     Завершает вызов без значения
758   Объявляет — FAxisAlignedBox3d UnionBox;
759   Перебор — for (const TPair<int32, FVector3d>& Seed : SeedVertices)
761     Вызывает UnionBox.Contain(Seed.Value)
763   Объявляет — FSparseDynamicPointOctree3 SeedOctree;
765   Объявляет — const double SeedExtent = FMath::Max(UnionBox.MaxDim(), 1.0);
766   Вызывает SeedOctree.ConfigureFromPointCountEstimate(SeedExtent, SeedVertices.Num())
767   Цикл — for (int32 SeedIdx = 0; SeedIdx < SeedVertices.Num(); ++SeedIdx)
769     Вызывает SeedOctree.InsertPoint(SeedIdx, SeedVertices[SeedIdx].Value)
772   Объявляет — const double DistanceThreshold = FMath::Max(SourceMesh.GetBounds().DiagonalLength() * 2.0, 1.0);
773   Вызывает CachedVolumeDistanceToSelection.Init(TNumericLimits<double>::Max(), SourceMesh.MaxVertexID())
775   Вызывает ParallelFor(SourceMesh.MaxVertexID(), [&](int32 VertexID) { if (!SourceMesh.IsVertex(VertexID)) { return; } if (SeedVertexIDSet.Contains(VertexID)) { return; } const FVector3d VertexPos = SourceMesh.GetVertex(VertexID); const int32 NearestSeedIdx = SeedOctree.FindClosestPoint( VertexPos, DistanceThreshold, [](int32) { return true; }, [&SeedVertices, &VertexPos](int32 SeedIdx) -> double { return FVector3d::DistSquared(VertexPos, SeedVertices[SeedIdx].Value); }); if (NearestSeedIdx != INDEX_NONE) { CachedVolumeDistanceToSelection[VertexID] = FVector3d::Distance(VertexPos, SeedVertices[NearestSeedIdx].Value); } })
802 Объявляет — const double Radius = InSoftSelectionConfig.Radius;
803 Если (Radius <= 0.0)
805   Завершает вызов без значения
808 Объявляет — const FGroupTopology* const PolygroupTopology = (Selection.TopologyType == EGeometryTopologyType::Polygroup) ? GetGroupTopology() : nullptr;
811 Перебор — for (const int32 VertexID : SourceMesh.VertexIndicesItr())
813   Объявляет — const double Distance = CachedVolumeDistanceToSelection[VertexID];
814   Если (Distance > Radius)
816     Переходит к следующей итерации — continue;
819   Объявляет — FGeoSelectionID SelectionID;
820   Объявляет — bool bAddPoint = false;
821   Если (Selection.TopologyType == EGeometryTopologyType::Triangle)
823     Записывает в SelectionID значение FGeoSelectionID((uint32)VertexID)
824     Записывает в bAddPoint значение true
826   Иначе
826     Если (PolygroupTopology != nullptr)
828       Объявляет — const int32 CornerID = PolygroupTopology->GetCornerIDFromVertexID(VertexID);
829       Если (CornerID != IndexConstants::InvalidID)
831         Записывает в bAddPoint значение true
832         Записывает в SelectionID значение FGeoSelectionID((uint32)VertexID, CornerID)
836   Если (bAddPoint)
838     Объявляет — const double NormalizedDistance = Radius > UE_SMALL_NUMBER ? Distance / Radius : 0.0;
839     Объявляет — const double Weight = FMath::CubicInterp(1.0, 0.0, 0.0, 0.0, NormalizedDistance);
840     Вызывает Selection.SoftSelectedVertices.Add(SelectionID.Encoded(), Weight)
```

<a id="sym-672655"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 735 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651902(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 735–742

```
734 Захват лямбды — [&SeedVertices, &SeedVertexIDSet]
736 Объявляет — bool bAlreadySeen = false;
737 Вызывает SeedVertexIDSet.Add((int32)VertexID, &bAlreadySeen)
738 Если (!bAlreadySeen)
740   Вызывает SeedVertices.Emplace((int32)VertexID, Position)
```

<a id="sym-672656"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 776 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651a02(int32 VertexID)
```

Лямбда AST · строки 776–799

```
775 Захват лямбды — [&]
777 Если (!SourceMesh.IsVertex(VertexID))
779   Завершает вызов без значения
781 Если (SeedVertexIDSet.Contains(VertexID))
783   Завершает вызов без значения
786 Объявляет — const FVector3d VertexPos = SourceMesh.GetVertex(VertexID);
787 Объявляет — const int32 NearestSeedIdx = SeedOctree.FindClosestPoint( VertexPos, DistanceThreshold, [](int32) { return true; }, [&SeedVertices, &VertexPos](int32 SeedIdx) -> double { return FVector3d::DistSquared(VertexPos, SeedVertices[SeedIdx].Value); });
795 Если (NearestSeedIdx != INDEX_NONE)
797   Записывает в CachedVolumeDistanceToSelection[VertexID] значение FVector3d::Distance(VertexPos, SeedVertices[NearestSeedIdx].Value)
```

<a id="sym-672657"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651a02::__anonb057ab651b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 789 · function

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651a02::__anonb057ab651b02(int32)
```

Лямбда AST · строки 789–789

```
789 Захват лямбды — []
789 Возвращает true
```

<a id="sym-672658"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651a02::__anonb057ab651c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 791 · function

```
double FBaseDynamicMeshSelector::UpdateSoftSelection_Volume::__anonb057ab651802::__anonb057ab651a02::__anonb057ab651c02(int32 SeedIdx)
```

Лямбда AST · строки 791–793

```
790 Захват лямбды — [&SeedVertices, &VertexPos]
792 Возвращает FVector3d::DistSquared(VertexPos, SeedVertices[SeedIdx].Value)
```

<a id="sym-672659"></a>

## FBaseDynamicMeshSelector::ConvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 847 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS bool FBaseDynamicMeshSelector::ConvertSelection(const FGeometrySelection & FromSelectionIn,FGeometrySelection & ToSelectionOut,const EEnumerateSelectionConversionParams ConversionParams)
```

AST · строки 847–853

```
852 Возвращает UE::Geometry::ConvertSelection(GetDynamicMesh()->GetMeshRef(), GetGroupTopology(), FromSelectionIn, ToSelectionOut, ConversionParams)
```

<a id="sym-672660"></a>

## FBaseDynamicMeshSelector::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 856 · function

```
void FBaseDynamicMeshSelector::GetSelectionFrame(const FGeometrySelection & Selection,FFrame3d & SelectionFrame,bool bTransformToWorld)
```

AST · строки 856–881

```
858 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
860   Объявляет — const FGroupTopology* Topology = GetGroupTopology();
861   Объявляет — FGroupTopologySelection TopoSelection;
862   Вызывает TargetMesh->ProcessMesh([&](const UE::Geometry::FDynamicMesh3& SourceMesh) { UE::Geometry::ConvertPolygroupSelectionToTopologySelection(Selection, SourceMesh, Topology, TopoSelection); })
867   Записывает в SelectionFrame значение Topology->GetSelectionFrame(TopoSelection)
869 Иначе
871   Вызывает TargetMesh->ProcessMesh([&](const UE::Geometry::FDynamicMesh3& SourceMesh) { UE::Geometry::GetTriangleSelectionFrame(Selection, SourceMesh, SelectionFrame); })
877 Если (bTransformToWorld)
879   Вызывает SelectionFrame.Transform(GetLocalToWorldTransform())
```

<a id="sym-672661"></a>

## FBaseDynamicMeshSelector::GetSelectionFrame::__anonb057ab651d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 863 · function

```
FBaseDynamicMeshSelector::GetSelectionFrame::__anonb057ab651d02(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 863–865

```
862 Захват лямбды — [&]
864 Вызывает UE::Geometry::ConvertPolygroupSelectionToTopologySelection(Selection, SourceMesh, Topology, TopoSelection)
```

<a id="sym-672662"></a>

## FBaseDynamicMeshSelector::GetSelectionFrame::__anonb057ab651e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 872 · function

```
FBaseDynamicMeshSelector::GetSelectionFrame::__anonb057ab651e02(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 872–874

```
871 Захват лямбды — [&]
873 Вызывает UE::Geometry::GetTriangleSelectionFrame(Selection, SourceMesh, SelectionFrame)
```

<a id="sym-672663"></a>

## FBaseDynamicMeshSelector::GetTargetFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 883 · function

```
void FBaseDynamicMeshSelector::GetTargetFrame(const FGeometrySelection & Selection,FFrame3d & SelectionFrame)
```

AST · строки 883–893

```
885 Вызывает SelectionFrame.Transform(GetLocalToWorldTransform())
886 Объявляет — TQuaternion<double> TargetRotation = SelectionFrame.Rotation;
889 Вызывает GetSelectionFrame(Selection, SelectionFrame, true)
892 Записывает в SelectionFrame.Rotation значение TargetRotation
```

<a id="sym-672664"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 895 · function

```
void FBaseDynamicMeshSelector::AccumulateSelectionBounds(const FGeometrySelection & Selection,FGeometrySelectionBounds & BoundsInOut,bool bTransformToWorld)
```

AST · строки 895–931

```
897 Объявляет — FTransform UseTransform = (bTransformToWorld) ? GetLocalToWorldTransform() : FTransform::Identity;
898 Объявляет — UE::Geometry::FAxisAlignedBox3d TargetWorldBounds = UE::Geometry::FAxisAlignedBox3d::Empty();
899 Объявляет — int32 ElementCount = 0;
901 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
903   Объявляет — const FGroupTopology* Topology = GetGroupTopology();
904   Вызывает TargetMesh->ProcessMesh([&](const UE::Geometry::FDynamicMesh3& SourceMesh) { UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, GetGroupTopology(), UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; } ); })
914 Иначе
916   Вызывает TargetMesh->ProcessMesh([&](const UE::Geometry::FDynamicMesh3& SourceMesh) { UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, &UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; } ); })
927 Если (ElementCount > 0)
929   Вызывает BoundsInOut.WorldBounds.Contain(TargetWorldBounds)
```

<a id="sym-672665"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab651f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 905 · function

```
FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab651f02(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 905–912

```
904 Захват лямбды — [&]
906 Вызывает UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, GetGroupTopology(), UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; } )
```

<a id="sym-672666"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab651f02::__anonb057ab652002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 907 · function

```
FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab651f02::__anonb057ab652002(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 907–910

```
907 Захват лямбды — [&]
908 Вызывает TargetWorldBounds.Contain(Position)
909 Операция — ElementCount++
```

<a id="sym-672667"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab652102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 917 · function

```
FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab652102(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 917–924

```
916 Захват лямбды — [&]
918 Вызывает UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, &UseTransform, [&](uint32 VertexID, const FVector3d& Position) { TargetWorldBounds.Contain(Position); ElementCount++; } )
```

<a id="sym-672668"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab652102::__anonb057ab652202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 919 · function

```
FBaseDynamicMeshSelector::AccumulateSelectionBounds::__anonb057ab652102::__anonb057ab652202(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 919–922

```
919 Захват лямбды — [&]
920 Вызывает TargetWorldBounds.Contain(Position)
921 Операция — ElementCount++
```

<a id="sym-672669"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 935 · function

```
void FBaseDynamicMeshSelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & Elements,bool bTransformToWorld,bool bIsForPreview)
```

AST · строки 935–939

```
938 Вызывает AccumulateSelectionElements(Selection, Elements, bTransformToWorld, EEnumerateSelectionMapping::Default | (bIsForPreview ? EEnumerateSelectionMapping::FacesToEdges : EEnumerateSelectionMapping::None))
```

<a id="sym-672670"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 941 · function

```
void FBaseDynamicMeshSelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & Elements,bool bTransformToWorld,const EEnumerateSelectionMapping Flags)
```

AST · строки 941–953

```
943 Объявляет — const FTransform UseWorldTransform = GetLocalToWorldTransform();
944 Объявляет — const FTransform* ApplyTransform = (bTransformToWorld) ? &UseWorldTransform : nullptr;
946 Вызывает ToolSelectionUtil::AccumulateSelectionElements( Elements, Selection, TargetMesh->GetMeshRef(), Selection.TopologyType == EGeometryTopologyType::Polygroup ? GetGroupTopology() : nullptr, ApplyTransform, Flags)
```

<a id="sym-672671"></a>

## FBaseDynamicMeshSelector::AccumulateElementsFromPredicate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 955 · function

```
void FBaseDynamicMeshSelector::AccumulateElementsFromPredicate(FGeometrySelectionElements & Elements,bool bTransformToWorld,bool bIsForPreview,bool bUseGroupTopology,TFunctionRef<bool (EGeometryElementType,FGeoSelectionID)> Predicate)
```

AST · строки 955–969

```
957 Объявляет — auto AccumulateElementsOfTypeFromPredicate = [this, &Elements, &Predicate, bTransformToWorld, bIsForPreview, bUseGroupTopology](EGeometryElementType ElementType) { FGeometrySelection Selection; Selection.ElementType = ElementType; Selection.TopologyType = bUseGroupTopology ? EGeometryTopologyType::Polygroup : EGeometryTopologyType::Triangle; InitializeSelectionFromPredicate(Selection, [&Predicate, ElementType](FGeoSelectionID InID){ return Predicate(ElementType, InID); }); AccumulateSelectionElements(Selection, Elements, bTransformToWorld, EEnumerateSelectionMapping::Default); };
966 Вызывает AccumulateElementsOfTypeFromPredicate(EGeometryElementType::Vertex)
967 Вызывает AccumulateElementsOfTypeFromPredicate(EGeometryElementType::Edge)
968 Вызывает AccumulateElementsOfTypeFromPredicate(EGeometryElementType::Face)
```

<a id="sym-672672"></a>

## FBaseDynamicMeshSelector::AccumulateElementsFromPredicate::__anonb057ab652302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 958 · function

```
FBaseDynamicMeshSelector::AccumulateElementsFromPredicate::__anonb057ab652302(EGeometryElementType ElementType)
```

Лямбда AST · строки 958–964

```
957 Захват лямбды — [this, &Elements, &Predicate, bTransformToWorld, bIsForPreview, bUseGroupTopology]
959 Объявляет — FGeometrySelection Selection;
960 Записывает в Selection.ElementType значение ElementType
961 Записывает в Selection.TopologyType значение bUseGroupTopology ? EGeometryTopologyType::Polygroup : EGeometryTopologyType::Triangle
962 Вызывает InitializeSelectionFromPredicate(Selection, [&Predicate, ElementType](FGeoSelectionID InID){ return Predicate(ElementType, InID); })
963 Вызывает AccumulateSelectionElements(Selection, Elements, bTransformToWorld, EEnumerateSelectionMapping::Default)
```

<a id="sym-672673"></a>

## FBaseDynamicMeshSelector::AccumulateElementsFromPredicate::__anonb057ab652302::__anonb057ab652402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 962 · function

```
FBaseDynamicMeshSelector::AccumulateElementsFromPredicate::__anonb057ab652302::__anonb057ab652402(FGeoSelectionID InID)
```

Лямбда AST · строки 962–962

```
962 Захват лямбды — [&Predicate, ElementType]
962 Возвращает Predicate(ElementType, InID)
```

<a id="sym-672674"></a>

## FBaseDynamicMeshSelector::UpdateAfterGeometryEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 975 · function

```
void FBaseDynamicMeshSelector::UpdateAfterGeometryEdit(IToolsContextTransactionsAPI * TransactionsAPI,bool bInTransaction,TUniquePtr<FDynamicMeshChange> DynamicMeshChange,FText GeometryEditTransactionString)
```

AST · строки 975–983

```
981 Вызывает TransactionsAPI->AppendChange(GetDynamicMesh(), MakeUnique<FMeshChange>(MoveTemp(DynamicMeshChange)), GeometryEditTransactionString)
```

<a id="sym-672675"></a>

## FBaseDynamicMeshSelector::UpdateColliderMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 987 · function

```
void FBaseDynamicMeshSelector::UpdateColliderMesh()
```

AST · строки 987–996

```
990 Вызывает TargetMesh->ProcessMesh([&](const UE::Geometry::FDynamicMesh3& SourceMesh) { FColliderMesh::FBuildOptions BuildOptions; BuildOptions.bBuildAABBTree = BuildOptions.bBuildVertexMap = BuildOptions.bBuildTriangleMap = true; ColliderMesh = MakePimpl<FColliderMesh>(SourceMesh, BuildOptions); })
```

<a id="sym-672676"></a>

## FBaseDynamicMeshSelector::UpdateColliderMesh::__anonb057ab652502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 991 · function

```
FBaseDynamicMeshSelector::UpdateColliderMesh::__anonb057ab652502(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 991–995

```
990 Захват лямбды — [&]
992 Объявляет — FColliderMesh::FBuildOptions BuildOptions;
993 Записывает в BuildOptions.bBuildAABBTree значение BuildOptions.bBuildVertexMap = BuildOptions.bBuildTriangleMap = true
994 Записывает в ColliderMesh значение MakePimpl<FColliderMesh>(SourceMesh, BuildOptions)
```

<a id="sym-672677"></a>

## FBaseDynamicMeshSelector::GetColliderMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 998 · function

```
const FColliderMesh * FBaseDynamicMeshSelector::GetColliderMesh()
```

AST · строки 998–1005

```
1000 Если (!ColliderMesh.IsValid())
1002   Вызывает UpdateColliderMesh()
1004 Возвращает ColliderMesh.Get()
```

<a id="sym-672678"></a>

## FBaseDynamicMeshSelector::UpdateGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1008 · function

```
void FBaseDynamicMeshSelector::UpdateGroupTopology()
```

AST · строки 1008–1014

```
1013 Записывает в GroupTopology значение MakePimpl<FGroupTopology>(TargetMesh->GetMeshPtr(), true)
```

<a id="sym-672679"></a>

## FBaseDynamicMeshSelector::GetGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1016 · function

```
const FGroupTopology * FBaseDynamicMeshSelector::GetGroupTopology()
```

AST · строки 1016–1023

```
1018 Если (!GroupTopology.IsValid())
1020   Вызывает UpdateGroupTopology()
1022 Возвращает GroupTopology.Get()
```

<a id="sym-672680"></a>

## FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1027 · function

```
void FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree()
```

AST · строки 1027–1045

```
1029 Объявляет — const FGroupTopology* UseGroupTopology = GetGroupTopology();
1031 Вызывает TargetMesh->ProcessMesh([&](const UE::Geometry::FDynamicMesh3& SourceMesh) { TArray<int32> EdgeIDs; for (const FGroupTopology::FGroupEdge& GroupEdge : UseGroupTopology->Edges) { EdgeIDs.Append(GroupEdge.Span.Edges); } GroupEdgeSegmentTree = MakePimpl<FSegmentTree3>(); GroupEdgeSegmentTree->Build(EdgeIDs, [&SourceMesh](int32 EdgeID) { return FSegment3d( SourceMesh.GetEdgePoint(EdgeID, 0), SourceMesh.GetEdgePoint(EdgeID, 1) ); }, SourceMesh.EdgeCount() ); })
```

<a id="sym-672681"></a>

## FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree::__anonb057ab652602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1032 · function

```
FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree::__anonb057ab652602(const UE::Geometry::FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 1032–1044

```
1031 Захват лямбды — [&]
1033 Объявляет — TArray<int32> EdgeIDs;
1034 Перебор — for (const FGroupTopology::FGroupEdge& GroupEdge : UseGroupTopology->Edges)
1036   Вызывает EdgeIDs.Append(GroupEdge.Span.Edges)
1039 Записывает в GroupEdgeSegmentTree значение MakePimpl<FSegmentTree3>()
1040 Вызывает GroupEdgeSegmentTree->Build(EdgeIDs, [&SourceMesh](int32 EdgeID) { return FSegment3d( SourceMesh.GetEdgePoint(EdgeID, 0), SourceMesh.GetEdgePoint(EdgeID, 1) ); }, SourceMesh.EdgeCount() )
```

<a id="sym-672682"></a>

## FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree::__anonb057ab652602::__anonb057ab652702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1041 · function

```
FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree::__anonb057ab652602::__anonb057ab652702(int32 EdgeID)
```

Лямбда AST · строки 1041–1043

```
1040 Захват лямбды — [&SourceMesh]
1042 Возвращает FSegment3d( SourceMesh.GetEdgePoint(EdgeID, 0), SourceMesh.GetEdgePoint(EdgeID, 1) )
```

<a id="sym-672683"></a>

## FBaseDynamicMeshSelector::GetGroupEdgeSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1047 · function

```
const FSegmentTree3 * FBaseDynamicMeshSelector::GetGroupEdgeSpatial()
```

AST · строки 1047–1054

```
1049 Если (!GroupEdgeSegmentTree.IsValid())
1051   Вызывает UpdateGroupEdgeSegmentTree()
1053 Возвращает GroupEdgeSegmentTree.Get()
```

<a id="sym-672684"></a>

## FDynamicMeshComponentSelectorFactory::CanBuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1057 · function

```
bool FDynamicMeshComponentSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 1057–1068

```
1059 Если (TargetIdentifier.TargetType == FGeometryIdentifier::ETargetType::PrimitiveComponent)
1061   Объявляет — UDynamicMeshComponent* Component = TargetIdentifier.GetAsComponentType<UDynamicMeshComponent>();
1062   Если (Component)
1064     Возвращает true
1067 Возвращает false
```

<a id="sym-672685"></a>

## FDynamicMeshComponentSelectorFactory::BuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1070 · function

```
TUniquePtr<IGeometrySelector> FDynamicMeshComponentSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

AST · строки 1070–1084

```
1072 Объявляет — UDynamicMeshComponent* Component = TargetIdentifier.GetAsComponentType<UDynamicMeshComponent>();
1073 Вызывает check(Component != nullptr)
1075 Объявляет — TUniquePtr<FDynamicMeshSelector> Selector = MakeUnique<FDynamicMeshSelector>();
1076 Вызывает Selector->Initialize(TargetIdentifier, Component->GetDynamicMesh(), [TargetIdentifier]() -> FTransformSRT3d { UDynamicMeshComponent* Component = TargetIdentifier.GetAsComponentType<UDynamicMeshComponent>(); return IsValid(Component) ? (FTransformSRT3d)Component->GetComponentTransform() : FTransformSRT3d::Identity(); } )
1083 Возвращает Selector
```

<a id="sym-672686"></a>

## FDynamicMeshComponentSelectorFactory::BuildForTarget::__anonb057ab652802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1078 · function

```
FTransformSRT3d FDynamicMeshComponentSelectorFactory::BuildForTarget::__anonb057ab652802()
```

Лямбда AST · строки 1078–1081

```
1077 Захват лямбды — [TargetIdentifier]
1079 Объявляет — UDynamicMeshComponent* Component = TargetIdentifier.GetAsComponentType<UDynamicMeshComponent>();
1080 Возвращает IsValid(Component) ? (FTransformSRT3d)Component->GetComponentTransform() : FTransformSRT3d::Identity()
```

<a id="sym-672687"></a>

## FDynamicMeshSelector::InitializeTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1093 · function

```
IGeometrySelectionTransformer * FDynamicMeshSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

AST · строки 1093–1117

```
1095 Вызывает check(!ActiveTransformer)
1099 Объявляет — FGeometryIdentifier ParentIdentifier = GetSourceGeometryIdentifier();
1100 Если (ParentIdentifier.ObjectType == FGeometryIdentifier::EObjectType::DynamicMeshComponent)
1102   Вызывает ParentIdentifier.GetAsComponentType<UDynamicMeshComponent>()->SetTransientDeferCollisionUpdates(true)
1105 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
1107   Записывает в ActiveTransformer значение MakeShared<FDynamicMeshPolygroupTransformer>()
1109 Иначе
1111   Записывает в ActiveTransformer значение MakeShared<FBasicDynamicMeshSelectionTransformer>()
1115 Вызывает ActiveTransformer->Initialize(this)
1116 Возвращает ActiveTransformer.Get()
```

<a id="sym-672688"></a>

## FDynamicMeshSelector::ShutdownTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1119 · function

```
void FDynamicMeshSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

AST · строки 1119–1129

```
1121 Вызывает ActiveTransformer.Reset()
1123 Объявляет — FGeometryIdentifier ParentIdentifier = GetSourceGeometryIdentifier();
1124 Если (ParentIdentifier.ObjectType == FGeometryIdentifier::EObjectType::DynamicMeshComponent)
1126   Вызывает ParentIdentifier.GetAsComponentType<UDynamicMeshComponent>()->SetTransientDeferCollisionUpdates(false)
1127   Вызывает ParentIdentifier.GetAsComponentType<UDynamicMeshComponent>()->UpdateCollision(true)
```

<a id="sym-672689"></a>

## FBasicDynamicMeshSelectionTransformer::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1136 · function

```
void FBasicDynamicMeshSelectionTransformer::Initialize(FBaseDynamicMeshSelector * SelectorIn)
```

Выполняет присваивание Selector из SelectorIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1136–1139

```
1138 Записывает в Selector значение SelectorIn
```

<a id="sym-672690"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1141 · function

```
void FBasicDynamicMeshSelectionTransformer::BeginTransform(const FGeometrySelection & Selection)
```

AST · строки 1141–1227

```
1143 Объявляет — const FGroupTopology* UseTopology = nullptr;
1144 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
1146   Записывает в UseTopology значение Selector->GetGroupTopology()
1149 Объявляет — TSet<int32> VertexIDs;
1150 Вызывает Selector->GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { // get set of selected vertex IDs, and then vector (only converting to vector for VertexToTriangleOneRing...) if (Selection.TopologyType == EGeometryTopologyType::Polygroup) { UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, UseTopology, FTransform::Identity, [&](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } ); } else { UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, nullptr, [&](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } ); } NumSelectedMeshVertices = VertexIDs.Num(); MeshVertices = VertexIDs.Array(); int32 NumWeightedMeshVertices = NumSelectedMeshVertices + Selection.SoftSelectedVertices.Num(); MeshVertices.Reserve(NumWeightedMeshVertices); SoftSelectedVertexWeights.Reserve(Selection.SoftSelectedVertices.Num()); for (const TPair<uint64, double>& WeightedVertex : Selection.SoftSelectedVertices) { MeshVertices.Add(FGeoSelectionID(WeightedVertex.Key).GeometryID); SoftSelectedVertexWeights.Add(WeightedVertex.Value); } // save initial positions InitialPositions.Reserve(MeshVertices.Num()); for (int32 vid : MeshVertices) { InitialPositions.Add(SourceMesh.GetVertex(vid)); } UpdatedPositions.SetNum(MeshVertices.Num()); // get triangle ROI UE::Geometry::VertexToTriangleOneRing(&SourceMesh, MeshVertices, TriangleROI); // save overlay normals OverlayNormalsArray.Reset(); OverlayNormalsSet.Reset(); if (SourceMesh.HasAttributes() && SourceMesh.Attributes()->PrimaryNormals() != nullptr) { const FDynamicMeshNormalOverlay* Normals = SourceMesh.Attributes()->PrimaryNormals(); UE::Geometry::TrianglesToOverlayElements(Normals, TriangleROI, OverlayNormalsSet); OverlayNormalsArray = OverlayNormalsSet.Array(); } // collect selected mesh edges and vertices ActiveSelectionEdges.Reset(); ActiveSelectionVertices.Reset(); TSet<int32> SelectionEdges; UE::Geometry::EnumerateTriangleSelectionElements(Selection, SourceMesh, [&](int32 VertexID, FVector3d Position) { ActiveSelectionVertices.Add(VertexID); }, [&](int32 EdgeID, const FSegment3d&) { ActiveSelectionEdges.Add(SourceMesh.GetEdgeV(EdgeID)); SelectionEdges.Add(EdgeID); }, [&](int32 TriangleID, const FTriangle3d&) {}, /*ApplyTransform*/nullptr, /*bMapFacesToEdgeLoops*/true); ActiveROIEdges.Reset(); for (int32 tid : TriangleROI) { FIndex3i TriEdges = SourceMesh.GetTriEdges(tid); for (int32 k = 0; k < 3; ++k) { if (SelectionEdges.Contains(TriEdges[k]) == false) { ActiveROIEdges.Add(SourceMesh.GetEdgeV(TriEdges[k])); SelectionEdges.Add(TriEdges[k]); } } } })
1225 Записывает в ActiveVertexChange значение MakePimpl<FMeshVertexChangeBuilder>(EMeshVertexChangeComponents::VertexPositions | EMeshVertexChangeComponents::OverlayNormals)
1226 Вызывает UpdatePendingVertexChange(false)
```

<a id="sym-672691"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1151 · function

```
FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 1151–1223

```
1150 Захват лямбды — [&]
1153 Если (Selection.TopologyType == EGeometryTopologyType::Polygroup)
1155   Вызывает UE::Geometry::EnumeratePolygroupSelectionVertices(Selection, SourceMesh, UseTopology, FTransform::Identity, [&](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } )
1159 Иначе
1161   Вызывает UE::Geometry::EnumerateTriangleSelectionVertices(Selection, SourceMesh, nullptr, [&](uint32 VertexID, const FVector3d& Position) { VertexIDs.Add((int32)VertexID); } )
1166 Записывает в NumSelectedMeshVertices значение VertexIDs.Num()
1167 Записывает в MeshVertices значение VertexIDs.Array()
1169 Объявляет — int32 NumWeightedMeshVertices = NumSelectedMeshVertices + Selection.SoftSelectedVertices.Num();
1170 Вызывает MeshVertices.Reserve(NumWeightedMeshVertices)
1171 Вызывает SoftSelectedVertexWeights.Reserve(Selection.SoftSelectedVertices.Num())
1173 Перебор — for (const TPair<uint64, double>& WeightedVertex : Selection.SoftSelectedVertices)
1175   Вызывает MeshVertices.Add(FGeoSelectionID(WeightedVertex.Key).GeometryID)
1176   Вызывает SoftSelectedVertexWeights.Add(WeightedVertex.Value)
1180 Вызывает InitialPositions.Reserve(MeshVertices.Num())
1181 Перебор — for (int32 vid : MeshVertices)
1183   Вызывает InitialPositions.Add(SourceMesh.GetVertex(vid))
1185 Вызывает UpdatedPositions.SetNum(MeshVertices.Num())
1188 Вызывает UE::Geometry::VertexToTriangleOneRing(&SourceMesh, MeshVertices, TriangleROI)
1191 Вызывает OverlayNormalsArray.Reset()
1192 Вызывает OverlayNormalsSet.Reset()
1193 Если (SourceMesh.HasAttributes() && SourceMesh.Attributes()->PrimaryNormals() != nullptr)
1195   Объявляет — const FDynamicMeshNormalOverlay* Normals = SourceMesh.Attributes()->PrimaryNormals();
1196   Вызывает UE::Geometry::TrianglesToOverlayElements(Normals, TriangleROI, OverlayNormalsSet)
1197   Записывает в OverlayNormalsArray значение OverlayNormalsSet.Array()
1201 Вызывает ActiveSelectionEdges.Reset()
1202 Вызывает ActiveSelectionVertices.Reset()
1203 Объявляет — TSet<int32> SelectionEdges;
1204 Вызывает UE::Geometry::EnumerateTriangleSelectionElements(Selection, SourceMesh, [&](int32 VertexID, FVector3d Position) { ActiveSelectionVertices.Add(VertexID); }, [&](int32 EdgeID, const FSegment3d&) { ActiveSelectionEdges.Add(SourceMesh.GetEdgeV(EdgeID)); SelectionEdges.Add(EdgeID); }, [&](int32 TriangleID, const FTriangle3d&) {}, /*ApplyTransform*/nullptr, /*bMapFacesToEdgeLoops*/true)
1210 Вызывает ActiveROIEdges.Reset()
1211 Перебор — for (int32 tid : TriangleROI)
1213   Объявляет — FIndex3i TriEdges = SourceMesh.GetTriEdges(tid);
1214   Цикл — for (int32 k = 0; k < 3; ++k)
1216     Если (SelectionEdges.Contains(TriEdges[k]) == false)
1218       Вызывает ActiveROIEdges.Add(SourceMesh.GetEdgeV(TriEdges[k]))
1219       Вызывает SelectionEdges.Add(TriEdges[k])
```

<a id="sym-672692"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1156 · function

```
FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652a02(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 1156–1156

```
1156 Захват лямбды — [&]
1156 Вызывает VertexIDs.Add((int32)VertexID)
```

<a id="sym-672693"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1162 · function

```
FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652b02(uint32 VertexID, const FVector3d& Position)
```

Лямбда AST · строки 1162–1162

```
1162 Захват лямбды — [&]
1162 Вызывает VertexIDs.Add((int32)VertexID)
```

<a id="sym-672694"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1205 · function

```
FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652c02(int32 VertexID, FVector3d Position)
```

Лямбда AST · строки 1205–1205

```
1205 Захват лямбды — [&]
1205 Вызывает ActiveSelectionVertices.Add(VertexID)
```

<a id="sym-672695"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1206 · function

```
FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652d02(int32 EdgeID, const FSegment3d&)
```

Лямбда AST · строки 1206–1206

```
1206 Захват лямбды — [&]
1206 Вызывает ActiveSelectionEdges.Add(SourceMesh.GetEdgeV(EdgeID))
1206 Вызывает SelectionEdges.Add(EdgeID)
```

<a id="sym-672696"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1207 · function

```
FBasicDynamicMeshSelectionTransformer::BeginTransform::__anonb057ab652902::__anonb057ab652e02(int32 TriangleID, const FTriangle3d&)
```

Лямбда AST · строки 1207–1207

```
1207 Захват лямбды — [&]
1207 Пустое тело функции.
```

<a id="sym-672697"></a>

## FBasicDynamicMeshSelectionTransformer::UpdateTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1229 · function

```
void FBasicDynamicMeshSelectionTransformer::UpdateTransform(TFunctionRef<FVector3d (int32 VertexID,double Weight,const FVector3d & InitialPosition,const FTransform & WorldTransform)> PositionTransformFunc)
```

AST · строки 1229–1257

```
1233 Объявляет — int32 N = MeshVertices.Num();
1234 Объявляет — FTransform WorldTransform = Selector->GetLocalToWorldTransform();
1236 Цикл — for (int32 k = 0; k < N; ++k)
1238   Объявляет — double Weight = 1.0f;
1239   Если (k >= NumSelectedMeshVertices)
1241     Записывает в Weight значение SoftSelectedVertexWeights[(k - NumSelectedMeshVertices)]
1243   Записывает в UpdatedPositions[k] значение PositionTransformFunc(MeshVertices[k], Weight, InitialPositions[k], WorldTransform)
1246 Вызывает Selector->GetDynamicMesh()->EditMesh([&](FDynamicMesh3& EditMesh) { for (int32 k = 0; k < N; ++k) { EditMesh.SetVertex(MeshVertices[k], UpdatedPositions[k]); } FMeshNormals::RecomputeOverlayElementNormals(EditMesh, OverlayNormalsArray); }, EDynamicMeshChangeType::DeformationEdit, EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents, false)
```

<a id="sym-672698"></a>

## FBasicDynamicMeshSelectionTransformer::UpdateTransform::__anonb057ab652f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1247 · function

```
FBasicDynamicMeshSelectionTransformer::UpdateTransform::__anonb057ab652f02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1247–1255

```
1246 Захват лямбды — [&]
1248 Цикл — for (int32 k = 0; k < N; ++k)
1250   Вызывает EditMesh.SetVertex(MeshVertices[k], UpdatedPositions[k])
1253 Вызывает FMeshNormals::RecomputeOverlayElementNormals(EditMesh, OverlayNormalsArray)
```

<a id="sym-672699"></a>

## FBasicDynamicMeshSelectionTransformer::UpdatePendingVertexChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1259 · function

```
void FBasicDynamicMeshSelectionTransformer::UpdatePendingVertexChange(bool bFinal)
```

AST · строки 1259–1267

```
1262 Вызывает Selector->GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { ActiveVertexChange->SaveVertices(&SourceMesh, MeshVertices, !bFinal); ActiveVertexChange->SaveOverlayNormals(&SourceMesh, OverlayNormalsSet, !bFinal); })
```

<a id="sym-672700"></a>

## FBasicDynamicMeshSelectionTransformer::UpdatePendingVertexChange::__anonb057ab653002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1263 · function

```
FBasicDynamicMeshSelectionTransformer::UpdatePendingVertexChange::__anonb057ab653002(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 1263–1266

```
1262 Захват лямбды — [&]
1264 Вызывает ActiveVertexChange->SaveVertices(&SourceMesh, MeshVertices, !bFinal)
1265 Вызывает ActiveVertexChange->SaveOverlayNormals(&SourceMesh, OverlayNormalsSet, !bFinal)
```

<a id="sym-672701"></a>

## FBasicDynamicMeshSelectionTransformer::EndTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1269 · function

```
void FBasicDynamicMeshSelectionTransformer::EndTransform(IToolsContextTransactionsAPI * TransactionsAPI)
```

AST · строки 1269–1285

```
1271 Вызывает UpdatePendingVertexChange(true)
1273 Если (TransactionsAPI != nullptr)
1275   Объявляет — TUniquePtr<FToolCommandChange> Result = MoveTemp(ActiveVertexChange->Change);
1276   Вызывает TransactionsAPI->AppendChange(Selector->GetDynamicMesh(), MoveTemp(Result), LOCTEXT("DynamicMeshTransformChange", "Transform"))
1279 Вызывает ActiveVertexChange.Reset()
1281 Если (OnEndTransformFunc)
1283   Вызывает OnEndTransformFunc(TransactionsAPI)
```

<a id="sym-672702"></a>

## FBasicDynamicMeshSelectionTransformer::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1289 · function

```
void FBasicDynamicMeshSelectionTransformer::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1289–1320

```
1291 Если (!bEnableSelectionTransformDrawing)
1291   Завершает вызов без значения
1293 Объявляет — FToolDataVisualizer Visualizer;
1294 Записывает в Visualizer.bDepthTested значение false
1295 Вызывает Visualizer.BeginFrame(RenderAPI)
1297 Вызывает Visualizer.PushTransform(Selector->GetLocalToWorldTransform())
1299 Вызывает Selector->GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& SourceMesh) { Visualizer.SetPointParameters(FLinearColor(0, 0.3f, 0.95f, 1), 5.0f); for (int32 VertexID : ActiveSelectionVertices) { Visualizer.DrawPoint(SourceMesh.GetVertex(VertexID)); } Visualizer.SetLineParameters(FLinearColor(0, 0.3f, 0.95f, 1), 3.0f); for (FIndex2i EdgeV : ActiveSelectionEdges) { Visualizer.DrawLine(SourceMesh.GetVertex(EdgeV.A), SourceMesh.GetVertex(EdgeV.B)); } Visualizer.SetLineParameters(FLinearColor(0, 0.3f, 0.95f, 1), 1.0f); for (FIndex2i EdgeV : ActiveROIEdges) { Visualizer.DrawLine(SourceMesh.GetVertex(EdgeV.A), SourceMesh.GetVertex(EdgeV.B)); } })
1319 Вызывает Visualizer.EndFrame()
```

<a id="sym-672703"></a>

## FBasicDynamicMeshSelectionTransformer::PreviewRender::__anonb057ab653102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/DynamicMeshSelector.cpp, строка 1300 · function

```
FBasicDynamicMeshSelectionTransformer::PreviewRender::__anonb057ab653102(const FDynamicMesh3& SourceMesh)
```

Лямбда AST · строки 1300–1317

```
1299 Захват лямбды — [&]
1301 Вызывает Visualizer.SetPointParameters(FLinearColor(0, 0.3f, 0.95f, 1), 5.0f)
1302 Перебор — for (int32 VertexID : ActiveSelectionVertices)
1304   Вызывает Visualizer.DrawPoint(SourceMesh.GetVertex(VertexID))
1307 Вызывает Visualizer.SetLineParameters(FLinearColor(0, 0.3f, 0.95f, 1), 3.0f)
1308 Перебор — for (FIndex2i EdgeV : ActiveSelectionEdges)
1310   Вызывает Visualizer.DrawLine(SourceMesh.GetVertex(EdgeV.A), SourceMesh.GetVertex(EdgeV.B))
1312 Вызывает Visualizer.SetLineParameters(FLinearColor(0, 0.3f, 0.95f, 1), 1.0f)
1313 Перебор — for (FIndex2i EdgeV : ActiveROIEdges)
1315   Вызывает Visualizer.DrawLine(SourceMesh.GetVertex(EdgeV.A), SourceMesh.GetVertex(EdgeV.B))
```

<a id="sym-672704"></a>

## FGeometrySelectionDeltaChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 12 · function

```
void FGeometrySelectionDeltaChange::Apply(UObject * Object)
```

AST · строки 12–19

```
14 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
15 Если ( ensureMsgf(Manager, TEXT("FGeometrySelectionDeltaChange must be emitted on a UGeometrySelectionManager")) )
17   Вызывает Manager->ApplyChange(this)
```

<a id="sym-672705"></a>

## FGeometrySelectionDeltaChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 21 · function

```
void FGeometrySelectionDeltaChange::Revert(UObject * Object)
```

AST · строки 21–28

```
23 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
24 Если ( ensureMsgf(Manager, TEXT("FGeometrySelectionDeltaChange must be emitted on a UGeometrySelectionManager")) )
26   Вызывает Manager->RevertChange(this)
```

<a id="sym-672706"></a>

## FGeometrySelectionDeltaChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 30 · function

```
FString FGeometrySelectionDeltaChange::ToString() const
```

Возвращает результат TEXT с аргументами "FGeometrySelectionDeltaChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("FGeometrySelectionDeltaChange")
```

<a id="sym-672707"></a>

## FGeometrySelectionDeltaChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 35 · function

```
bool FGeometrySelectionDeltaChange::HasExpired(UObject * Object) const
```

AST · строки 35–39

```
37 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
38 Возвращает (Manager == nullptr || IsValid(Manager) == false || Manager->HasBeenShutDown())
```

<a id="sym-672708"></a>

## FGeometrySelectionDeltaChange::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 42 · function

```
void FGeometrySelectionDeltaChange::ApplyChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & ApplyDelta)
```

AST · строки 42–52

```
44 Если (Delta.Removed.Num() > 0)
46   Вызывает UE::Geometry::UpdateSelectionWithNewElements(Editor, EGeometrySelectionChangeType::Remove, Delta.Removed, &ApplyDelta)
48 Если (Delta.Added.Num() > 0)
50   Вызывает UE::Geometry::UpdateSelectionWithNewElements(Editor, EGeometrySelectionChangeType::Add, Delta.Added, &ApplyDelta)
```

<a id="sym-672709"></a>

## FGeometrySelectionDeltaChange::RevertChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 53 · function

```
void FGeometrySelectionDeltaChange::RevertChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & RevertDelta)
```

AST · строки 53–63

```
55 Если (Delta.Added.Num() > 0)
57   Вызывает UE::Geometry::UpdateSelectionWithNewElements(Editor, EGeometrySelectionChangeType::Remove, Delta.Added, &RevertDelta)
59 Если (Delta.Removed.Num() > 0)
61   Вызывает UE::Geometry::UpdateSelectionWithNewElements(Editor, EGeometrySelectionChangeType::Add, Delta.Removed, &RevertDelta)
```

<a id="sym-672710"></a>

## FGeometrySelectionReplaceChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 70 · function

```
void FGeometrySelectionReplaceChange::Apply(UObject * Object)
```

AST · строки 70–77

```
72 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
73 Если ( ensureMsgf(Manager, TEXT("FGeometrySelectionReplaceChange must be emitted on a UGeometrySelectionManager")) )
75   Вызывает Manager->ApplyChange(this)
```

<a id="sym-672711"></a>

## FGeometrySelectionReplaceChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 79 · function

```
void FGeometrySelectionReplaceChange::Revert(UObject * Object)
```

AST · строки 79–86

```
81 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
82 Если ( ensureMsgf(Manager, TEXT("FGeometrySelectionReplaceChange must be emitted on a UGeometrySelectionManager")) )
84   Вызывает Manager->RevertChange(this)
```

<a id="sym-672712"></a>

## FGeometrySelectionReplaceChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 88 · function

```
FString FGeometrySelectionReplaceChange::ToString() const
```

Возвращает результат TEXT с аргументами "FGeometrySelectionReplaceChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает TEXT("FGeometrySelectionReplaceChange")
```

<a id="sym-672713"></a>

## FGeometrySelectionReplaceChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 93 · function

```
bool FGeometrySelectionReplaceChange::HasExpired(UObject * Object) const
```

AST · строки 93–97

```
95 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
96 Возвращает (Manager == nullptr || IsValid(Manager) == false || Manager->HasBeenShutDown())
```

<a id="sym-672714"></a>

## FGeometrySelectionReplaceChange::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 99 · function

```
void FGeometrySelectionReplaceChange::ApplyChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & ApplyDelta)
```

Передаёт управление Editor->Replace с аргументами After, ApplyDelta. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Editor->Replace(After, ApplyDelta)
```

<a id="sym-672715"></a>

## FGeometrySelectionReplaceChange::RevertChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionChanges.cpp, строка 103 · function

```
void FGeometrySelectionReplaceChange::RevertChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & RevertDelta)
```

Передаёт управление Editor->Replace с аргументами Before, RevertDelta. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает Editor->Replace(Before, RevertDelta)
```

<a id="sym-672716"></a>

## UGeometrySelectionManager::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 35 · function

```
void UGeometrySelectionManager::Initialize(UInteractiveToolsContext * ToolsContextIn,IToolsContextTransactionsAPI * TransactionsAPIIn)
```

AST · строки 35–42

```
37 Записывает в ToolsContext значение ToolsContextIn
38 Записывает в TransactionsAPI значение TransactionsAPIIn
39 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
41 Вызывает OnSelectionModified.AddUObject(this, &UGeometrySelectionManager::UpdateSoftSelectionOnSelectionModified)
```

<a id="sym-672717"></a>

## UGeometrySelectionManager::RegisterSelectorFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 44 · function

```
void UGeometrySelectionManager::RegisterSelectorFactory(TUniquePtr<IGeometrySelectorFactory> Factory)
```

AST · строки 44–48

```
46 Вызывает Factories.Add(MoveTemp(Factory))
47 Вызывает ResetTargetCache()
```

<a id="sym-672718"></a>

## UGeometrySelectionManager::UnregisterSelectorFactories

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 50 · function

```
void UGeometrySelectionManager::UnregisterSelectorFactories()
```

AST · строки 50–54

```
52 Вызывает Factories.Empty()
53 Вызывает ResetTargetCache()
```

<a id="sym-672719"></a>

## UGeometrySelectionManager::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 56 · function

```
void UGeometrySelectionManager::Shutdown()
```

AST · строки 56–74

```
58 Вызывает DiscardSavedSelection()
59 Вызывает OnSelectionModified.Clear()
60 Записывает в ToolsContext значение nullptr
61 Записывает в TransactionsAPI значение nullptr
63 Вызывает DisconnectPreviewGeometry()
65 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
67   Вызывает SleepOrShutdownTarget(Target, false)
70 Вызывает ResetTargetCache()
71 Вызывает ActiveTargetReferences.Reset()
72 Вызывает ActiveTargetMap.Reset()
73 Вызывает UpdateSelectionRenderCacheOnTargetChange()
```

<a id="sym-672720"></a>

## UGeometrySelectionManager::HasBeenShutDown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 76 · function

```
bool UGeometrySelectionManager::HasBeenShutDown() const
```

AST · строки 76–79

```
78 Возвращает (ToolsContext == nullptr)
```

<a id="sym-672721"></a>

## FGeometrySelectionManager_SelectionTypeChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 92 · function

```
void FGeometrySelectionManager_SelectionTypeChange::Apply(UObject * Object)
```

AST · строки 92–139

```
97 Объявляет — bool bRebuildSelectable = false;
99 Объявляет — UGeometrySelectionManager* GeoSelectionManager = CastChecked<UGeometrySelectionManager>(Object);
102 Если ( (((ToElementType == EGeometryElementType::Vertex) && (FromElementType == EGeometryElementType::Edge || FromElementType == EGeometryElementType::Face)) || ((ToElementType == EGeometryElementType::Edge || ToElementType == EGeometryElementType::Face) && (FromElementType == EGeometryElementType::Vertex))) && (ToTopologyMode != UGeometrySelectionManager::EMeshTopologyMode::None) )
108   Вызывает GeoSelectionManager->RemoveAllSets()
109   Записывает в bRebuildSelectable значение true
112 Если (FromTopologyMode != ToTopologyMode)
115   Если (ToTopologyMode == UGeometrySelectionManager::EMeshTopologyMode::None)
117     Вызывает GeoSelectionManager->RemoveAllSets()
121   Иначе
123     Записывает в bRebuildSelectable значение true
125   Вызывает GeoSelectionManager->SetMeshTopologyModeInternal(ToTopologyMode)
128 Если (FromElementType != ToElementType)
130   Вызывает GeoSelectionManager->SetSelectionElementTypeInternal(ToElementType)
134 Если (bRebuildSelectable)
136   Вызывает GeoSelectionManager->RebuildSelectable()
```

<a id="sym-672722"></a>

## FGeometrySelectionManager_SelectionTypeChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 142 · function

```
void FGeometrySelectionManager_SelectionTypeChange::Revert(UObject * Object)
```

AST · строки 142–189

```
147 Объявляет — bool bRebuildSelectable = false;
149 Объявляет — UGeometrySelectionManager* GeoSelectionManager = CastChecked<UGeometrySelectionManager>(Object);
152 Если ( (((ToElementType == EGeometryElementType::Vertex) && (FromElementType == EGeometryElementType::Edge || FromElementType == EGeometryElementType::Face)) || ((ToElementType == EGeometryElementType::Edge || ToElementType == EGeometryElementType::Face) && (FromElementType == EGeometryElementType::Vertex))) && (FromTopologyMode != UGeometrySelectionManager::EMeshTopologyMode::None) )
158   Вызывает GeoSelectionManager->RemoveAllSets()
159   Записывает в bRebuildSelectable значение true
163 Если (FromTopologyMode != ToTopologyMode)
166   Если (FromTopologyMode == UGeometrySelectionManager::EMeshTopologyMode::None)
168     Вызывает GeoSelectionManager->RemoveAllSets()
172   Иначе
174     Записывает в bRebuildSelectable значение true
176   Вызывает GeoSelectionManager->SetMeshTopologyModeInternal(FromTopologyMode)
179 Если (FromElementType != ToElementType)
181   Вызывает GeoSelectionManager->SetSelectionElementTypeInternal(FromElementType)
185 Если (bRebuildSelectable)
187   Вызывает GeoSelectionManager->RebuildSelectable()
```

<a id="sym-672723"></a>

## FGeometrySelectionManager_SelectionTypeChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 192 · function

```
FString FGeometrySelectionManager_SelectionTypeChange::ToString() const
```

Возвращает результат TEXT с аргументами "FGeometrySelectionManager_SelectionTypeChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает TEXT("FGeometrySelectionManager_SelectionTypeChange")
```

<a id="sym-672724"></a>

## FGeometrySelectionManager_SelectionTypeChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 194 · function

```
bool FGeometrySelectionManager_SelectionTypeChange::HasExpired(UObject * Object) const
```

AST · строки 194–198

```
196 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
197 Возвращает (Manager == nullptr || IsValid(Manager) == false || Manager->HasBeenShutDown())
```

<a id="sym-672725"></a>

## UGeometrySelectionManager::SetSelectionElementTypeInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 203 · function

```
void UGeometrySelectionManager::SetSelectionElementTypeInternal(EGeometryElementType NewElementType)
```

AST · строки 203–220

```
205 Если (SelectionElementType != NewElementType)
207   Записывает в SelectionElementType значение NewElementType
209   Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
211     Записывает в Target->Selection.ElementType значение SelectionElementType
212     Объявляет — bool bEnableTopologyFilter = (Target->Selection.TopologyType == EGeometryTopologyType::Polygroup && Target->Selection.ElementType != EGeometryElementType::Vertex);
213     Вызывает Target->SelectionEditor->UpdateQueryConfig(GetCurrentSelectionQueryConfig(), bEnableTopologyFilter)
216   Объявляет — constexpr bool bMarkSelectableDirty = true;
217   Вызывает MarkRenderCachesDirty(bMarkSelectableDirty)
218   Вызывает ClearActivePreview()
```

<a id="sym-672726"></a>

## UGeometrySelectionManager::SetSelectionElementType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 223 · function

```
void UGeometrySelectionManager::SetSelectionElementType(EGeometryElementType NewElementType)
```

AST · строки 223–247

```
225 Если (SelectionElementType != NewElementType)
227   Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ChangeElementType", "Selection Type"))
229   Если (HasSelection())
231     Вызывает ClearSelection()
237   Объявляет — TUniquePtr<FGeometrySelectionManager_SelectionTypeChange> TypeChange = MakeUnique<FGeometrySelectionManager_SelectionTypeChange>();
238   Записывает в TypeChange->FromElementType значение SelectionElementType
239   Записывает в TypeChange->ToElementType значение NewElementType
240   Записывает в TypeChange->FromTopologyMode значение TypeChange->ToTopologyMode = MeshTopologyMode
241   Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(TypeChange), LOCTEXT("ChangeElementType", "Selection Type"))
243   Вызывает SetSelectionElementTypeInternal(NewElementType)
245   Вызывает GetTransactionsAPI()->EndUndoTransaction()
```

<a id="sym-672727"></a>

## UGeometrySelectionManager::SetMeshTopologyModeInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 252 · function

```
void UGeometrySelectionManager::SetMeshTopologyModeInternal(EMeshTopologyMode NewTopologyMode)
```

AST · строки 252–268

```
254 Если (MeshTopologyMode != NewTopologyMode)
256   Записывает в MeshTopologyMode значение NewTopologyMode
258   Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
260     Записывает в Target->Selection.TopologyType значение GetSelectionTopologyType()
261     Объявляет — bool bEnableTopologyFilter = (Target->Selection.TopologyType == EGeometryTopologyType::Polygroup && Target->Selection.ElementType != EGeometryElementType::Vertex);
262     Вызывает Target->SelectionEditor->UpdateQueryConfig(GetCurrentSelectionQueryConfig(), bEnableTopologyFilter)
265   Вызывает MarkRenderCachesDirty()
266   Вызывает ClearActivePreview()
```

<a id="sym-672728"></a>

## UGeometrySelectionManager::SetMeshTopologyMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 271 · function

```
void UGeometrySelectionManager::SetMeshTopologyMode(EMeshTopologyMode NewTopologyMode)
```

AST · строки 271–295

```
273 Если (MeshTopologyMode != NewTopologyMode)
275   Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ChangeSelectionMode", "Selection Mode"))
277   Если (HasSelection())
279     Вызывает ClearSelection()
285   Объявляет — TUniquePtr<FGeometrySelectionManager_SelectionTypeChange> TypeChange = MakeUnique<FGeometrySelectionManager_SelectionTypeChange>();
286   Записывает в TypeChange->FromTopologyMode значение MeshTopologyMode
287   Записывает в TypeChange->ToTopologyMode значение NewTopologyMode
288   Записывает в TypeChange->FromElementType значение TypeChange->ToElementType = SelectionElementType
289   Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(TypeChange),LOCTEXT("ChangeSelectionMode", "Selection Mode"))
291   Вызывает SetMeshTopologyModeInternal(NewTopologyMode)
293   Вызывает GetTransactionsAPI()->EndUndoTransaction()
```

<a id="sym-672729"></a>

## UGeometrySelectionManager::RebuildSelectable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 297 · function

```
void UGeometrySelectionManager::RebuildSelectable() const
```

AST · строки 297–303

```
299 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
301   Вызывает CreateOrUpdateAllSets(CachedSelectableRenderElements[k], UnselectedParams)
```

<a id="sym-672730"></a>

## UGeometrySelectionManager::UpdateSoftSelectionOnSelectionModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 306 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void UGeometrySelectionManager::UpdateSoftSelectionOnSelectionModified()
```

AST · строки 306–323

```
308 Если (!HasActiveTargets())
310   Завершает вызов без значения
313 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
315 Объявляет — IGeometrySelector::FUpdateSoftSelectionConfig SoftSelectionConfig;
316 Записывает в SoftSelectionConfig.bRecomputeDistances значение true
317 Записывает в SoftSelectionConfig.bEnabled значение bEnableSoftSelection
318 Записывает в SoftSelectionConfig.Radius значение SoftSelectionRadius
319 Записывает в SoftSelectionConfig.DistanceMode значение SoftSelectionDistanceMode
320 Вызывает Target->Selector->UpdateSoftSelection(Target->Selection, SoftSelectionConfig)
322 Вызывает MarkRenderCachesDirty(false)
```

<a id="sym-672731"></a>

## UGeometrySelectionManager::SetMeshSelectionTypeAndMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 329 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS void UGeometrySelectionManager::SetMeshSelectionTypeAndMode(EGeometryElementType NewElementType,EMeshTopologyMode NewTopologyMode,bool bConvertSelection)
```

AST · строки 329–409

```
331 Если (MeshTopologyMode != NewTopologyMode || SelectionElementType != NewElementType)
333   Объявляет — bool bHasSelection = HasSelection();
336   Объявляет — TArray<FGeometrySelection> OldTypeSelections;
337   Если (bHasSelection && bConvertSelection)
339     Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
341       Вызывает OldTypeSelections.Add(Target->Selection)
345   Вызывает ClearSelection()
348   Если (NewTopologyMode == EMeshTopologyMode::None && PreviewGeometry)
350     Вызывает RemoveAllSets()
354   Объявляет — bool bRebuildSelectable = false;
355   Если ( (((NewElementType == EGeometryElementType::Vertex) && (SelectionElementType == EGeometryElementType::Edge || SelectionElementType == EGeometryElementType::Face)) || ((NewElementType == EGeometryElementType::Edge || NewElementType == EGeometryElementType::Face) && (SelectionElementType == EGeometryElementType::Vertex))) && (NewTopologyMode != EMeshTopologyMode::None) )
361     Вызывает RemoveAllSets()
362     Записывает в bRebuildSelectable значение true
365   Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ChangeElementMethod", "Change Selection Method"))
370   Объявляет — TUniquePtr<FGeometrySelectionManager_SelectionTypeChange> TypeChange = MakeUnique<FGeometrySelectionManager_SelectionTypeChange>();
371   Записывает в TypeChange->FromElementType значение SelectionElementType
372   Записывает в TypeChange->ToElementType значение NewElementType
373   Записывает в TypeChange->FromTopologyMode значение MeshTopologyMode
374   Записывает в TypeChange->ToTopologyMode значение NewTopologyMode
375   Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(TypeChange), LOCTEXT("ChangeElementMethod", "Change Selection Method"))
377   Вызывает SetSelectionElementTypeInternal(NewElementType)
378   Вызывает SetMeshTopologyModeInternal(NewTopologyMode)
380   Если (bRebuildSelectable)
382     Вызывает RebuildSelectable()
385   Если (bHasSelection && bConvertSelection && ensure(ActiveTargetReferences.Num() == OldTypeSelections.Num()))
387     Цикл — for (int32 TargetIdx = 0; TargetIdx < ActiveTargetReferences.Num(); ++TargetIdx)
390       Объявляет — TSharedPtr<FGeometrySelectionTarget> Target = ActiveTargetReferences[TargetIdx];
391       Объявляет — FGeometrySelection InitialSelection = Target->Selection;
392       Объявляет — FGeometrySelectionDelta AfterDelta;
393       Вызывает Target->Selector->UpdateSelectionFromSelection(OldTypeSelections[TargetIdx], true, *Target->SelectionEditor, FGeometrySelectionUpdateConfig{EGeometrySelectionChangeType::Replace}, &AfterDelta)
394       Если (!AfterDelta.IsEmpty())
396         Объявляет — TUniquePtr<FGeometrySelectionReplaceChange> NewSelectionChange = MakeUnique<FGeometrySelectionReplaceChange>();
397         Записывает в NewSelectionChange->Identifier значение Target->TargetIdentifier
398         Записывает в NewSelectionChange->After значение Target->Selection
399         Записывает в NewSelectionChange->Before значение InitialSelection
400         Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(NewSelectionChange), LOCTEXT("ConvertSelection", "Convert Selection"))
405   Вызывает GetTransactionsAPI()->EndUndoTransaction()
407   Вызывает OnSelectionModified.Broadcast()
```

<a id="sym-672732"></a>

## UGeometrySelectionManager::GetSelectionTopologyType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 412 · function

```
EGeometryTopologyType UGeometrySelectionManager::GetSelectionTopologyType() const
```

AST · строки 412–422

```
414 Если (MeshTopologyMode == EMeshTopologyMode::Polygroup)
416   Возвращает EGeometryTopologyType::Polygroup
418 Иначе
420   Возвращает EGeometryTopologyType::Triangle
```

<a id="sym-672733"></a>

## UGeometrySelectionManager::GetCurrentSelectionQueryConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 425 · function

```
FGeometrySelectionHitQueryConfig UGeometrySelectionManager::GetCurrentSelectionQueryConfig() const
```

AST · строки 425–433

```
427 Объявляет — FGeometrySelectionHitQueryConfig HitQueryConfig;
428 Записывает в HitQueryConfig.TopologyType значение GetSelectionTopologyType()
429 Записывает в HitQueryConfig.ElementType значение GetSelectionElementType()
430 Записывает в HitQueryConfig.bOnlyVisible значение true
431 Записывает в HitQueryConfig.bHitBackFaces значение GetHitBackFaces()
432 Возвращает HitQueryConfig
```

<a id="sym-672734"></a>

## UGeometrySelectionManager::SetHitBackFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 436 · function

```
void UGeometrySelectionManager::SetHitBackFaces(const bool bInHitBackFaces)
```

AST · строки 436–445

```
438 Записывает в bHitBackFaces значение bInHitBackFaces
439 Перебор — for (const TSharedPtr<FGeometrySelectionTarget>& Target : ActiveTargetReferences)
441   Объявляет — FGeometrySelectionHitQueryConfig TargetQueryConfig = Target->SelectionEditor->GetQueryConfig();
442   Записывает в TargetQueryConfig.bHitBackFaces значение bHitBackFaces
443   Вызывает Target->SelectionEditor->UpdateQueryConfig(TargetQueryConfig, Target->SelectionEditor->GetIsTopologyIDFilteringEnabled())
```

<a id="sym-672735"></a>

## UGeometrySelectionManager::UpdateSoftSelectionOnConfigModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 448 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void UGeometrySelectionManager::UpdateSoftSelectionOnConfigModified(bool bRecomputeDistances)
```

AST · строки 448–465

```
450 Если (!HasActiveTargets())
452   Завершает вызов без значения
455 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
457 Объявляет — IGeometrySelector::FUpdateSoftSelectionConfig Config;
458 Записывает в Config.bRecomputeDistances значение bRecomputeDistances
459 Записывает в Config.bEnabled значение bEnableSoftSelection
460 Записывает в Config.Radius значение SoftSelectionRadius
461 Записывает в Config.DistanceMode значение SoftSelectionDistanceMode
462 Вызывает Target->Selector->UpdateSoftSelection(Target->Selection, Config)
464 Вызывает MarkRenderCachesDirty(false)
```

<a id="sym-672736"></a>

## UGeometrySelectionManager::SetSoftSelectionEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 468 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS void UGeometrySelectionManager::SetSoftSelectionEnabled(bool bEnable)
```

AST · строки 468–476

```
470 Если (bEnableSoftSelection != bEnable)
472   Записывает в bEnableSoftSelection значение bEnable
473   Объявляет — constexpr bool bRecomputeDistances = false;
474   Вызывает UpdateSoftSelectionOnConfigModified(bRecomputeDistances)
```

<a id="sym-672737"></a>

## UGeometrySelectionManager::SetSoftSelectionRadius

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 478 · function

```
void UGeometrySelectionManager::SetSoftSelectionRadius(double Radius)
```

AST · строки 478–487

```
480 Объявляет — double ClampedRadius = FMath::Max(Radius, 0);
481 Если (SoftSelectionRadius != ClampedRadius)
483   Записывает в SoftSelectionRadius значение ClampedRadius
484   Объявляет — constexpr bool bRecomputeDistances = false;
485   Вызывает UpdateSoftSelectionOnConfigModified(bRecomputeDistances)
```

<a id="sym-672738"></a>

## UGeometrySelectionManager::SetSoftSelectionDistanceMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 490 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void UGeometrySelectionManager::SetSoftSelectionDistanceMode(IGeometrySelector::ESoftSelectionDistanceMode InMode)
```

AST · строки 490–498

```
492 Если (SoftSelectionDistanceMode != InMode)
494   Записывает в SoftSelectionDistanceMode значение InMode
495   Объявляет — constexpr bool bRecomputeDistances = true;
496   Вызывает UpdateSoftSelectionOnConfigModified(bRecomputeDistances)
```

<a id="sym-672739"></a>

## UGeometrySelectionManager::HasSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 502 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS bool UGeometrySelectionManager::HasSelection() const
```

AST · строки 502–512

```
504 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
506   Если (Target->Selection.IsEmpty() == false)
508     Возвращает true
511 Возвращает false
```

<a id="sym-672740"></a>

## UGeometrySelectionManager::GetActiveSelectionInfo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 515 · function

```
void UGeometrySelectionManager::GetActiveSelectionInfo(EGeometryTopologyType & TopologyTypeOut,EGeometryElementType & ElementTypeOut,int & NumTargetsOut,bool & bIsEmpty) const
```

AST · строки 515–522

```
517 Объявляет — FGeometrySelectionHitQueryConfig Config = GetCurrentSelectionQueryConfig();
518 Записывает в TopologyTypeOut значение Config.TopologyType
519 Записывает в ElementTypeOut значение Config.ElementType
520 Записывает в NumTargetsOut значение ActiveTargetReferences.Num()
521 Записывает в bIsEmpty значение (NumTargetsOut == 0) || ActiveTargetReferences[0]->Selection.IsEmpty()
```

<a id="sym-672741"></a>

## FGeometrySelectionManager_ActiveTargetsChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 531 · function

```
void FGeometrySelectionManager_ActiveTargetsChange::Apply(UObject * Object)
```

AST · строки 531–534

```
533 Вызывает CastChecked<UGeometrySelectionManager>(Object)->SetTargetsOnUndoRedo(TargetsAfter)
```

<a id="sym-672742"></a>

## FGeometrySelectionManager_ActiveTargetsChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 536 · function

```
void FGeometrySelectionManager_ActiveTargetsChange::Revert(UObject * Object)
```

AST · строки 536–539

```
538 Вызывает CastChecked<UGeometrySelectionManager>(Object)->SetTargetsOnUndoRedo(TargetsBefore)
```

<a id="sym-672743"></a>

## FGeometrySelectionManager_ActiveTargetsChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 541 · function

```
FString FGeometrySelectionManager_ActiveTargetsChange::ToString() const
```

Возвращает результат TEXT с аргументами "FGeometrySelectionManager_ActiveTargetsChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает TEXT("FGeometrySelectionManager_ActiveTargetsChange")
```

<a id="sym-672744"></a>

## FGeometrySelectionManager_ActiveTargetsChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 543 · function

```
bool FGeometrySelectionManager_ActiveTargetsChange::HasExpired(UObject * Object) const
```

AST · строки 543–547

```
545 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
546 Возвращает (Manager == nullptr || IsValid(Manager) == false || Manager->HasBeenShutDown())
```

<a id="sym-672745"></a>

## FGeometrySelectionManager_TargetLockStateChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 558 · function

```
void FGeometrySelectionManager_TargetLockStateChange::Apply(UObject * Object)
```

AST · строки 558–561

```
560 Вызывает CastChecked<UGeometrySelectionManager>(Object)->SetTargetLockStateOnUndoRedo(TargetIdentifier, bToState)
```

<a id="sym-672746"></a>

## FGeometrySelectionManager_TargetLockStateChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 563 · function

```
void FGeometrySelectionManager_TargetLockStateChange::Revert(UObject * Object)
```

AST · строки 563–566

```
565 Вызывает CastChecked<UGeometrySelectionManager>(Object)->SetTargetLockStateOnUndoRedo(TargetIdentifier, !bToState)
```

<a id="sym-672747"></a>

## FGeometrySelectionManager_TargetLockStateChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 568 · function

```
FString FGeometrySelectionManager_TargetLockStateChange::ToString() const
```

Возвращает результат TEXT с аргументами "FGeometrySelectionManager_TargetLockStateChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–568

```
568 Возвращает TEXT("FGeometrySelectionManager_TargetLockStateChange")
```

<a id="sym-672748"></a>

## FGeometrySelectionManager_TargetLockStateChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 570 · function

```
bool FGeometrySelectionManager_TargetLockStateChange::HasExpired(UObject * Object) const
```

AST · строки 570–574

```
572 Объявляет — UGeometrySelectionManager* Manager = Cast<UGeometrySelectionManager>(Object);
573 Возвращает (Manager == nullptr || IsValid(Manager) == false || Manager->HasBeenShutDown())
```

<a id="sym-672749"></a>

## UGeometrySelectionManager::HasActiveTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 579 · function

```
bool UGeometrySelectionManager::HasActiveTargets() const
```

AST · строки 579–582

```
581 Возвращает (ActiveTargetReferences.Num() > 0)
```

<a id="sym-672750"></a>

## UGeometrySelectionManager::ValidateSelectionState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 584 · function

```
bool UGeometrySelectionManager::ValidateSelectionState() const
```

AST · строки 584–604

```
586 Перебор — for (const TSharedPtr<FGeometrySelectionTarget>& Target : ActiveTargetReferences)
588   Если (!Target.IsValid())
590     Возвращает false
594   Если (Target->SelectionIdentifer.TargetObject.IsStale())
596     Возвращает false
598   Если (Target->TargetIdentifier.TargetObject.IsStale())
600     Возвращает false
603 Возвращает true
```

<a id="sym-672751"></a>

## UGeometrySelectionManager::ClearActiveTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 606 · function

```
void UGeometrySelectionManager::ClearActiveTargets()
```

AST · строки 606–625

```
611 Вызывает ensure(HasSelection() == false)
612 Вызывает DiscardSavedSelection()
614 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
616   Вызывает SleepOrShutdownTarget(Target, false)
619 Вызывает ActiveTargetReferences.Reset()
620 Вызывает ActiveTargetMap.Reset()
622 Вызывает UpdateSelectionRenderCacheOnTargetChange()
624 Вызывает OnSelectionModified.Broadcast()
```

<a id="sym-672752"></a>

## UGeometrySelectionManager::AddActiveTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 627 · function

```
bool UGeometrySelectionManager::AddActiveTarget(FGeometryIdentifier TargetIdentifier)
```

AST · строки 627–664

```
629 Если (ActiveTargetMap.Contains(TargetIdentifier))
631   Возвращает false
635 Объявляет — const IGeometrySelectorFactory* UseFactory = nullptr;
636 Перебор — for (const TUniquePtr<IGeometrySelectorFactory>& Factory : Factories)
638   Если (Factory->CanBuildForTarget(TargetIdentifier))
640     Записывает в UseFactory значение Factory.Get()
641     Выходит из ближайшего цикла или switch — break;
644 Если (UseFactory == nullptr)
646   Возвращает false
649 Объявляет — TSharedPtr<FGeometrySelectionTarget> SelectionTarget = GetCachedTarget(TargetIdentifier, UseFactory);
650 Если (SelectionTarget.IsValid() == false)
652   Возвращает false
655 Вызывает ActiveTargetMap.Add(TargetIdentifier, SelectionTarget)
656 Вызывает ActiveTargetReferences.Add(SelectionTarget)
658 Записывает в SelectionTarget->OnGeometryModifiedHandle значение SelectionTarget->Selector->GetOnGeometryModifed().AddUObject(this, &UGeometrySelectionManager::OnTargetGeometryModified)
661 Вызывает UpdateSelectionRenderCacheOnTargetChange()
663 Возвращает true
```

<a id="sym-672753"></a>

## UGeometrySelectionManager::SynchronizeActiveTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 667 · function

```
void UGeometrySelectionManager::SynchronizeActiveTargets(const TArray<FGeometryIdentifier> & DesiredActiveSet,TFunctionRef<void ()> WillChangeActiveTargetsCallback)
```

AST · строки 667–698

```
671 Объявляет — TArray<FGeometryIdentifier> Before = GetCurrentTargetIdentifiers();
674 Если (DesiredActiveSet.Num() == 1)
677   Если ( ActiveTargetMap.Contains(DesiredActiveSet[0]) == false )
679     Вызывает WillChangeActiveTargetsCallback()
680     Вызывает ClearActiveTargets()
681     Вызывает AddActiveTarget(DesiredActiveSet[0])
684 Иначе
686   Вызывает WillChangeActiveTargetsCallback()
687   Вызывает ClearActiveTargets()
690 Объявляет — TArray<FGeometryIdentifier> After = GetCurrentTargetIdentifiers();
691 Если (Before != After)
693   Объявляет — TUniquePtr<FGeometrySelectionManager_ActiveTargetsChange> Change = MakeUnique<FGeometrySelectionManager_ActiveTargetsChange>();
694   Записывает в Change->TargetsBefore значение Before
695   Записывает в Change->TargetsAfter значение After
696   Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(Change), LOCTEXT("Change Targets", "Change Targets"))
```

<a id="sym-672754"></a>

## UGeometrySelectionManager::GetAnyCurrentTargetsLockable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 701 · function

```
bool UGeometrySelectionManager::GetAnyCurrentTargetsLockable() const
```

AST · строки 701–711

```
703 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
705   Если (Target->Selector->IsLockable())
707     Возвращает true
710 Возвращает false
```

<a id="sym-672755"></a>

## UGeometrySelectionManager::GetAnyCurrentTargetsLocked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 713 · function

```
bool UGeometrySelectionManager::GetAnyCurrentTargetsLocked() const
```

AST · строки 713–723

```
715 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
717   Если (Target->Selector->IsLockable() && Target->Selector->IsLocked())
719     Возвращает true
722 Возвращает false
```

<a id="sym-672756"></a>

## UGeometrySelectionManager::SetCurrentTargetsLockState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 725 · function

```
void UGeometrySelectionManager::SetCurrentTargetsLockState(bool bLocked)
```

AST · строки 725–761

```
727 Объявляет — bool bInTransaction = false;
729 Объявляет — bool bLockStateModified = false;
730 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
732   Если (Target->Selector->IsLockable() && Target->Selector->IsLocked() != bLocked)
734     Вызывает Target->Selector->SetLockedState(bLocked)
735     Записывает в bLockStateModified значение true
737     Если (!bInTransaction)
739       Вызывает GetTransactionsAPI()->BeginUndoTransaction( (bLocked) ? LOCTEXT("Lock Target", "Lock Target") : LOCTEXT("Unlock Target", "Unlock Target"))
741       Записывает в bInTransaction значение true
744     Объявляет — TUniquePtr<FGeometrySelectionManager_TargetLockStateChange> Change = MakeUnique<FGeometrySelectionManager_TargetLockStateChange>();
745     Записывает в Change->TargetIdentifier значение Target->TargetIdentifier
746     Записывает в Change->bToState значение bLocked
747     Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(Change), (bLocked) ? LOCTEXT("Lock Target", "Lock Target") : LOCTEXT("Unlock Target", "Unlock Target"))
752 Если (bLockStateModified)
754   Вызывает ClearSelection()
757 Если (bInTransaction)
759   Вызывает GetTransactionsAPI()->EndUndoTransaction()
```

<a id="sym-672757"></a>

## UGeometrySelectionManager::SetTargetLockStateOnUndoRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 763 · function

```
void UGeometrySelectionManager::SetTargetLockStateOnUndoRedo(FGeometryIdentifier TargetIdentifier,bool bLocked)
```

AST · строки 763–772

```
765 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
767   Если (Target->TargetIdentifier == TargetIdentifier)
769     Вызывает Target->Selector->SetLockedState(bLocked)
```

<a id="sym-672758"></a>

## UGeometrySelectionManager::GetCurrentTargetIdentifiers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 775 · function

```
TArray<FGeometryIdentifier> UGeometrySelectionManager::GetCurrentTargetIdentifiers() const
```

AST · строки 775–783

```
777 Объявляет — TArray<FGeometryIdentifier> Result;
778 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
780   Вызывает Result.Add(Target->TargetIdentifier)
782 Возвращает Result
```

<a id="sym-672759"></a>

## UGeometrySelectionManager::SetTargetsOnUndoRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 785 · function

```
void UGeometrySelectionManager::SetTargetsOnUndoRedo(TArray<FGeometryIdentifier> NewTargets)
```

AST · строки 785–792

```
787 Вызывает ClearActiveTargets()
788 Перебор — for (FGeometryIdentifier Identifier : NewTargets)
790   Вызывает AddActiveTarget(Identifier)
```

<a id="sym-672760"></a>

## UGeometrySelectionManager::SleepOrShutdownTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 796 · function

```
void UGeometrySelectionManager::SleepOrShutdownTarget(TSharedPtr<FGeometrySelectionTarget> Target,bool bForceShutdown)
```

AST · строки 796–812

```
798 Если (Target->Selector->SupportsSleep() && bForceShutdown == false)
800   Если (Target->Selector->Sleep())
802     Завершает вызов без значения
808 Вызывает TargetCache.Remove(Target->TargetIdentifier)
810 Вызывает Target->Selector->GetOnGeometryModifed().Remove(Target->OnGeometryModifiedHandle)
811 Вызывает Target->Selector->Shutdown()
```

<a id="sym-672761"></a>

## UGeometrySelectionManager::GetCachedTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 814 · function

```
TSharedPtr<UGeometrySelectionManager::FGeometrySelectionTarget> UGeometrySelectionManager::GetCachedTarget(FGeometryIdentifier TargetIdentifier,const IGeometrySelectorFactory * UseFactory)
```

AST · строки 814–875

```
816 Если (TargetCache.Contains(TargetIdentifier))
818   Объявляет — TSharedPtr<FGeometrySelectionTarget> FoundTarget = TargetCache[TargetIdentifier];
819   Вызывает FoundTarget->Selection.Reset()
820   Объявляет — bool bRestored = FoundTarget->Selector->Restore();
821   Если (bRestored)
824     Записывает в FoundTarget->Selection.ElementType значение GetSelectionElementType()
825     Записывает в FoundTarget->Selection.TopologyType значение GetSelectionTopologyType()
826     Объявляет — bool bEnableTopologyFilter = (FoundTarget->Selection.TopologyType == EGeometryTopologyType::Polygroup && FoundTarget->Selection.ElementType != EGeometryElementType::Vertex);
827     Вызывает FoundTarget->SelectionEditor->UpdateQueryConfig(GetCurrentSelectionQueryConfig(), bEnableTopologyFilter)
829     Возвращает FoundTarget
831   Иначе
834     Вызывает TargetCache.Remove(TargetIdentifier)
839 Если (UseFactory == nullptr)
841   Возвращает nullptr
845 Объявляет — TUniquePtr<IGeometrySelector> Selector = UseFactory->BuildForTarget(TargetIdentifier);
846 Если (Selector.IsValid() == false)
848   Возвращает nullptr
851 Объявляет — TSharedPtr<FGeometrySelectionTarget> SelectionTarget = MakeShared<FGeometrySelectionTarget>();
852 Записывает в SelectionTarget->Selector значение MoveTemp(Selector)
853 Записывает в SelectionTarget->TargetIdentifier значение TargetIdentifier
854 Записывает в SelectionTarget->SelectionIdentifer значение SelectionTarget->Selector->GetIdentifier()
855 Записывает в SelectionTarget->Selection.ElementType значение GetSelectionElementType()
856 Записывает в SelectionTarget->Selection.TopologyType значение GetSelectionTopologyType()
858 Записывает в SelectionTarget->SelectionEditor значение MakeUnique<FGeometrySelectionEditor>()
859 Объявляет — FGeometrySelectionHitQueryConfig HitQueryConfig = GetCurrentSelectionQueryConfig();
860 Объявляет — bool bEnableTopologyFilter = (HitQueryConfig.TopologyType == EGeometryTopologyType::Polygroup && HitQueryConfig.ElementType != EGeometryElementType::Vertex);
861 Вызывает SelectionTarget->SelectionEditor->Initialize(&SelectionTarget->Selection, HitQueryConfig, bEnableTopologyFilter)
863 Если (SelectionTarget->Selector->SupportsSleep())
865   Вызывает TargetCache.Add(TargetIdentifier, SelectionTarget)
868 Вызывает SelectionTarget->Selector->GetOnSelectableElementsChanged().AddWeakLambda(this, [this]() { RenderCachesDirtyFlags |= EEnumerateRenderCachesDirtyFlags::UnselectedCachesDirty; RebuildSelectableRenderCache(); })
874 Возвращает SelectionTarget
```

<a id="sym-672762"></a>

## UGeometrySelectionManager::GetCachedTarget::__anon6441923f0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 869 · function

```
UGeometrySelectionManager::GetCachedTarget::__anon6441923f0102()
```

Лямбда AST · строки 869–872

```
868 Захват лямбды — [this]
870 Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::UnselectedCachesDirty
871 Вызывает RebuildSelectableRenderCache()
```

<a id="sym-672763"></a>

## UGeometrySelectionManager::ResetTargetCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 877 · function

```
void UGeometrySelectionManager::ResetTargetCache()
```

AST · строки 877–887

```
880 Объявляет — TArray<TSharedPtr<FGeometrySelectionTarget>> ToShutdown;
881 Вызывает TargetCache.GenerateValueArray(ToShutdown)
882 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ToShutdown)
884   Вызывает SleepOrShutdownTarget(Target, true)
886 Вызывает TargetCache.Reset()
```

<a id="sym-672764"></a>

## UGeometrySelectionManager::RayHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 891 · function

```
bool UGeometrySelectionManager::RayHitTest(const FRay3d & WorldRay,FInputRayHit & HitResultOut)
```

AST · строки 891–920

```
895 Записывает в HitResultOut значение FInputRayHit()
896 Если (ActiveTargetReferences.Num() == 0)
898   Возвращает false
901 Объявляет — IGeometrySelector::FWorldRayQueryInfo RayQueryInfo;
902 Записывает в RayQueryInfo.WorldRay значение WorldRay
903 Объявляет — IToolsContextQueriesAPI* QueryAPI = this->ToolsContext->ToolManager->GetContextQueriesAPI();
904 Вызывает QueryAPI->GetCurrentViewState(RayQueryInfo.CameraState)
907 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
909 Объявляет — FGeometrySelectionHitQueryConfig HitQueryConfig = GetCurrentSelectionQueryConfig();
910 Объявляет — bool bHit = Target->Selector->RayHitTest(RayQueryInfo, HitQueryConfig, HitResultOut);
911 Если (bHit)
913   Записывает в HitResultOut.HitOwner значение ActiveTargetReferences[0].Get()
914   Записывает в HitResultOut.HitObject значение (ActiveTargetReferences[0]->TargetIdentifier.TargetType == FGeometryIdentifier::ETargetType::PrimitiveComponent) ? ActiveTargetReferences[0]->TargetIdentifier.TargetObject : nullptr
919 Возвращает bHit
```

<a id="sym-672765"></a>

## UGeometrySelectionManager::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 923 · function

```
void UGeometrySelectionManager::ClearSelection(bool bSaveSelectionBeforeClear)
```

AST · строки 923–974

```
925 Объявляет — bool bTransact = true;
927 Ветка препроцессора — #if WITH_EDITORONLY_DATA
929   Если (GIsTransacting)
931     Записывает в bTransact значение false
935 Если (!HasSelection())
937   Завершает вызов без значения
940 Если (bSaveSelectionBeforeClear)
942   Вызывает SaveCurrentSelection()
945 Если (bTransact)
947   Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ClearSelection", "Clear Selection"))
950 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
952   Объявляет — FGeometrySelectionDelta ClearDelta;
953   Вызывает Target->SelectionEditor->ClearSelection(ClearDelta)
954   Если (ClearDelta.IsEmpty() == false)
956     Объявляет — TUniquePtr<FGeometrySelectionDeltaChange> ClearChange = MakeUnique<FGeometrySelectionDeltaChange>();
957     Записывает в ClearChange->Identifier значение Target->TargetIdentifier
958     Записывает в ClearChange->Delta значение MoveTemp(ClearDelta)
960     Если (bTransact)
962       Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(ClearChange), LOCTEXT("ClearSelection", "Clear Selection"))
967 Если (bTransact)
969   Вызывает GetTransactionsAPI()->EndUndoTransaction()
972 Вызывает MarkRenderCachesDirty(false)
973 Вызывает OnSelectionModified.Broadcast()
```

<a id="sym-672766"></a>

## UGeometrySelectionManager::UpdateSelectionViaRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 977 · function

```
void UGeometrySelectionManager::UpdateSelectionViaRaycast(const FRay3d & WorldRay,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 977–1019

```
983 Записывает в ResultOut.bSelectionModified значение false
985 Если (ActiveTargetReferences.Num() == 0)
987   Завершает вызов без значения
991 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
993 Объявляет — IGeometrySelector::FWorldRayQueryInfo RayQueryInfo;
994 Записывает в RayQueryInfo.WorldRay значение WorldRay
995 Объявляет — IToolsContextQueriesAPI* QueryAPI = this->ToolsContext->ToolManager->GetContextQueriesAPI();
996 Вызывает QueryAPI->GetCurrentViewState(RayQueryInfo.CameraState)
998 Вызывает Target->Selector->UpdateSelectionViaRaycast( RayQueryInfo, *Target->SelectionEditor, UpdateConfig, ResultOut )
1002 Если (ResultOut.bSelectionModified)
1004   Объявляет — TUniquePtr<FGeometrySelectionDeltaChange> DeltaChange = MakeUnique<FGeometrySelectionDeltaChange>();
1005   Записывает в DeltaChange->Identifier значение Target->TargetIdentifier
1006   Записывает в DeltaChange->Delta значение ResultOut.SelectionDelta
1008   Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("UpdateSelectionViaRaycast", "Change Selection"))
1009   Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(DeltaChange), LOCTEXT("UpdateSelectionViaRaycast", "Change Selection"))
1010   Вызывает GetTransactionsAPI()->EndUndoTransaction()
1012   Вызывает MarkRenderCachesDirty(false)
1013   Вызывает OnSelectionModified.Broadcast()
1015 Иначе
1015   Если (ResultOut.bSelectionMissed && UpdateConfig.ChangeType == EGeometrySelectionChangeType::Replace)
1017     Вызывает ClearSelection()
```

<a id="sym-672767"></a>

## UGeometrySelectionManager::UpdateSelectionViaConvex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1022 · function

```
void UGeometrySelectionManager::UpdateSelectionViaConvex(const FConvexVolume & ConvexVolume,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 1022–1062

```
1027 Записывает в ResultOut.bSelectionModified значение false
1029 Если (ActiveTargetReferences.Num() == 0)
1031   Завершает вызов без значения
1035 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
1037 Объявляет — IGeometrySelector::FWorldShapeQueryInfo ShapeQueryInfo;
1038 Записывает в ShapeQueryInfo.Convex значение ConvexVolume
1039 Объявляет — IToolsContextQueriesAPI* QueryAPI = this->ToolsContext->ToolManager->GetContextQueriesAPI();
1040 Вызывает QueryAPI->GetCurrentViewState(ShapeQueryInfo.CameraState)
1042 Вызывает Target->Selector->UpdateSelectionViaShape( ShapeQueryInfo, *Target->SelectionEditor, UpdateConfig, ResultOut )
1045 Если (ResultOut.bSelectionModified)
1047   Объявляет — TUniquePtr<FGeometrySelectionDeltaChange> DeltaChange = MakeUnique<FGeometrySelectionDeltaChange>();
1048   Записывает в DeltaChange->Identifier значение Target->TargetIdentifier
1049   Записывает в DeltaChange->Delta значение ResultOut.SelectionDelta
1051   Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("UpdateSelectionViaConvex", "Change Selection"))
1052   Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(DeltaChange), LOCTEXT("UpdateSelectionViaConvex", "Change Selection"))
1053   Вызывает GetTransactionsAPI()->EndUndoTransaction()
1055   Вызывает MarkRenderCachesDirty(false)
1056   Вызывает OnSelectionModified.Broadcast()
1058 Иначе
1058   Если (ResultOut.bSelectionMissed && UpdateConfig.ChangeType == EGeometrySelectionChangeType::Replace)
1060     Вызывает ClearSelection()
```

<a id="sym-672768"></a>

## UGeometrySelectionManager::CanBeginTrackedSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1066 · function

```
bool UGeometrySelectionManager::CanBeginTrackedSelectionChange() const
```

AST · строки 1066–1069

```
1068 Возвращает ActiveTargetReferences.Num() > 0 && bInTrackedSelectionChange == false
```

<a id="sym-672769"></a>

## UGeometrySelectionManager::BeginTrackedSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1071 · function

```
bool UGeometrySelectionManager::BeginTrackedSelectionChange(FGeometrySelectionUpdateConfig UpdateConfig,bool bClearOnBegin)
```

AST · строки 1071–1105

```
1073 Если (ensureMsgf(CanBeginTrackedSelectionChange(), TEXT("Cannot begin Selection Change - validate CanBeginTrackedSelectionChange() before calling BeginTrackedSelectionChange()")) == false)
1075   Возвращает false
1078 Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ChangeSelection", "Change Selection"))
1079 Записывает в bInTrackedSelectionChange значение true
1082 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
1084 Записывает в ActiveTrackedUpdateConfig значение UpdateConfig
1085 Записывает в bSelectionModifiedDuringTrackedChange значение false
1088 Записывает в InitialTrackedDelta значение FGeometrySelectionDelta()
1089 Если (bClearOnBegin)
1091   Вызывает Target->SelectionEditor->ClearSelection(InitialTrackedDelta)
1092   Записывает в bSelectionModifiedDuringTrackedChange значение true
1095 Записывает в ActiveTrackedSelection значение Target->Selection
1096 Записывает в ActiveTrackedDelta значение FGeometrySelectionDelta()
1098 Если (bClearOnBegin && InitialTrackedDelta.IsEmpty() == false)
1100   Вызывает MarkRenderCachesDirty(false)
1101   Вызывает OnSelectionModified.Broadcast()
1104 Возвращает true
```

<a id="sym-672770"></a>

## UGeometrySelectionManager::AccumulateSelectionUpdate_Raycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1107 · function

```
void UGeometrySelectionManager::AccumulateSelectionUpdate_Raycast(const FRay3d & WorldRay,FGeometrySelectionUpdateResult & ResultOut)
```

AST · строки 1107–1133

```
1111 Если (!ensure(bInTrackedSelectionChange))
1111   Завершает вызов без значения
1114 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
1116 Объявляет — IGeometrySelector::FWorldRayQueryInfo RayQueryInfo;
1117 Записывает в RayQueryInfo.WorldRay значение WorldRay
1118 Объявляет — IToolsContextQueriesAPI* QueryAPI = this->ToolsContext->ToolManager->GetContextQueriesAPI();
1119 Вызывает QueryAPI->GetCurrentViewState(RayQueryInfo.CameraState)
1121 Вызывает Target->Selector->UpdateSelectionViaRaycast( RayQueryInfo, *Target->SelectionEditor, ActiveTrackedUpdateConfig, ResultOut )
1124 Если (ResultOut.bSelectionModified)
1126   Записывает в bSelectionModifiedDuringTrackedChange значение true
1127   Вызывает ActiveTrackedDelta.Added.Append( ResultOut.SelectionDelta.Added )
1128   Вызывает ActiveTrackedDelta.Removed.Append( ResultOut.SelectionDelta.Removed )
1130   Вызывает MarkRenderCachesDirty(false)
1131   Вызывает OnSelectionModified.Broadcast()
```

<a id="sym-672771"></a>

## UGeometrySelectionManager::EndTrackedSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1135 · function

```
void UGeometrySelectionManager::EndTrackedSelectionChange()
```

AST · строки 1135–1163

```
1137 Если ( ensure(bInTrackedSelectionChange) )
1139   Если (bSelectionModifiedDuringTrackedChange)
1141     Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
1143     Если (InitialTrackedDelta.IsEmpty() == false)
1145       Объявляет — TUniquePtr<FGeometrySelectionDeltaChange> InitialDeltaChange = MakeUnique<FGeometrySelectionDeltaChange>();
1146       Записывает в InitialDeltaChange->Identifier значение Target->TargetIdentifier
1147       Записывает в InitialDeltaChange->Delta значение MoveTemp(InitialTrackedDelta)
1148       Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(InitialDeltaChange), LOCTEXT("ChangeSelection", "Change Selection"))
1151     Если (ActiveTrackedDelta.IsEmpty() == false)
1153       Объявляет — TUniquePtr<FGeometrySelectionDeltaChange> AccumDeltaChange = MakeUnique<FGeometrySelectionDeltaChange>();
1154       Записывает в AccumDeltaChange->Identifier значение Target->TargetIdentifier
1155       Записывает в AccumDeltaChange->Delta значение MoveTemp(ActiveTrackedDelta)
1156       Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(AccumDeltaChange), LOCTEXT("ChangeSelection", "Change Selection"))
1160   Вызывает GetTransactionsAPI()->EndUndoTransaction()
1161   Записывает в bInTrackedSelectionChange значение false
```

<a id="sym-672772"></a>

## UGeometrySelectionManager::SetSelectionForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1166 · function

```
bool UGeometrySelectionManager::SetSelectionForComponent(UPrimitiveComponent * Component,const FGeometrySelection & NewSelection)
```

AST · строки 1166–1192

```
1168 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1170   Если (Target->TargetIdentifier.TargetObject == Component)
1172     Объявляет — FGeometrySelection InitialSelection = Target->Selection;
1173     Объявляет — FGeometrySelectionDelta AfterDelta;
1174     Вызывает Target->Selector->UpdateSelectionFromSelection( NewSelection, true, *Target->SelectionEditor, FGeometrySelectionUpdateConfig{EGeometrySelectionChangeType::Replace}, &AfterDelta)
1177     Если ( AfterDelta.IsEmpty() == false )
1179       Объявляет — TUniquePtr<FGeometrySelectionReplaceChange> NewSelectionChange = MakeUnique<FGeometrySelectionReplaceChange>();
1180       Записывает в NewSelectionChange->Identifier значение Target->TargetIdentifier
1181       Записывает в NewSelectionChange->After значение Target->Selection
1182       Записывает в NewSelectionChange->Before значение InitialSelection
1183       Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(NewSelectionChange), LOCTEXT("NewSelection", "New Selection"))
1185       Вызывает MarkRenderCachesDirty(false)
1186       Вызывает OnSelectionModified.Broadcast()
1188     Возвращает true
1191 Возвращает false
```

<a id="sym-672773"></a>

## UGeometrySelectionManager::SaveCurrentSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1194 · function

```
void UGeometrySelectionManager::SaveCurrentSelection()
```

AST · строки 1194–1202

```
1196 Вызывает SavedSelection.Reset()
1197 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1199   Вызывает SavedSelection.Targets.Add(Target->TargetIdentifier.TargetObject)
1200   Вызывает SavedSelection.Selections.Add(Target->Selection)
```

<a id="sym-672774"></a>

## UGeometrySelectionManager::RestoreSavedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1204 · function

```
bool UGeometrySelectionManager::RestoreSavedSelection()
```

AST · строки 1204–1263

```
1206 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1208   Если (GIsTransacting)
1210     Вызывает DiscardSavedSelection()
1211     Возвращает false
1215 Вызывает check(SavedSelection.Targets.Num() == SavedSelection.Selections.Num())
1216 Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("RestoreSelection", "Restore Selection"))
1218 Объявляет — bool bSuccess = true;
1219 Цикл — for (int32 TargetIdx = 0; TargetIdx < SavedSelection.Targets.Num(); ++TargetIdx)
1221   Если (!SavedSelection.Targets[TargetIdx].IsValid())
1223     Записывает в bSuccess значение false
1224     Переходит к следующей итерации — continue;
1226   Объявляет — const FGeometrySelection& NewSelection = SavedSelection.Selections[TargetIdx];
1227   Объявляет — bool bFound = false;
1228   Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1230     Если (SavedSelection.Targets[TargetIdx] == Target->TargetIdentifier.TargetObject)
1232       Объявляет — FGeometrySelection InitialSelection = Target->Selection;
1233       Объявляет — FGeometrySelectionDelta AfterDelta;
1234       Вызывает Target->Selector->UpdateSelectionFromSelection( NewSelection, true, *Target->SelectionEditor, FGeometrySelectionUpdateConfig{ EGeometrySelectionChangeType::Replace }, &AfterDelta)
1237       Если (AfterDelta.IsEmpty() == false)
1239         Объявляет — TUniquePtr<FGeometrySelectionReplaceChange> NewSelectionChange = MakeUnique<FGeometrySelectionReplaceChange>();
1240         Записывает в NewSelectionChange->Identifier значение Target->TargetIdentifier
1241         Записывает в NewSelectionChange->After значение Target->Selection
1242         Записывает в NewSelectionChange->Before значение InitialSelection
1243         Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(NewSelectionChange), LOCTEXT("RestoreSelection", "Restore Selection"))
1245         Вызывает MarkRenderCachesDirty(false)
1246         Вызывает OnSelectionModified.Broadcast()
1248       Записывает в bFound значение true
1249       Выходит из ближайшего цикла или switch — break;
1252   Если (!bFound)
1254     Записывает в bSuccess значение false
1258 Вызывает GetTransactionsAPI()->EndUndoTransaction()
1260 Вызывает DiscardSavedSelection()
1262 Возвращает bSuccess
```

<a id="sym-672775"></a>

## UGeometrySelectionManager::DiscardSavedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1265 · function

```
void UGeometrySelectionManager::DiscardSavedSelection()
```

Передаёт управление SavedSelection.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1265–1268

```
1267 Вызывает SavedSelection.Empty()
```

<a id="sym-672776"></a>

## UGeometrySelectionManager::HasSavedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1270 · function

```
bool UGeometrySelectionManager::HasSavedSelection()
```

AST · строки 1270–1273

```
1272 Возвращает !SavedSelection.Selections.IsEmpty()
```

<a id="sym-672777"></a>

## UGeometrySelectionManager::UpdateSelectionPreviewViaRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1276 · function

```
bool UGeometrySelectionManager::UpdateSelectionPreviewViaRaycast(const FRay3d & WorldRay)
```

AST · строки 1276–1355

```
1279 Если (ActiveTargetReferences.Num() == 0)
1281   Возвращает false
1286 Объявляет — FGeometrySelectionTarget* Target = ActiveTargetReferences[0].Get();
1288 Объявляет — IGeometrySelector::FWorldRayQueryInfo RayQueryInfo;
1289 Записывает в RayQueryInfo.WorldRay значение WorldRay
1290 Объявляет — IToolsContextQueriesAPI* QueryAPI = this->ToolsContext->ToolManager->GetContextQueriesAPI();
1291 Вызывает QueryAPI->GetCurrentViewState(RayQueryInfo.CameraState)
1293 Объявляет — FGeometrySelectionPreview NewPreview( *(Target->SelectionEditor) );
1294 Вызывает Target->Selector->GetConditionalSelectionPreviewForRaycast( RayQueryInfo, NewPreview, &Target->Selection )
1295 Если ( ! UE::Geometry::AreSelectionsIdentical(NewPreview.PreviewSelection, ActivePreviewSelection) )
1297   Записывает в ActivePreviewSelection значение MoveTemp(NewPreview.PreviewSelection)
1300   Записывает в SelectedActivePreviewSelection значение MoveTemp(NewPreview.PreviewSelection)
1301   Записывает в UnselectedActivePreviewSelection значение MoveTemp(NewPreview.PreviewSelection)
1302   Вызывает SelectedActivePreviewSelection.Reset()
1303   Вызывает UnselectedActivePreviewSelection.Reset()
1305   Если (MeshTopologyMode == EMeshTopologyMode::Polygroup)
1308     Объявляет — TSet<uint32> SelectedGroupIDs;
1309     Перебор — for (const uint64 ID : Target->Selection.Selection)
1311       Вызывает SelectedGroupIDs.Add(FGeoSelectionID(ID).TopologyID)
1315     Перебор — for (const uint64 ID : ActivePreviewSelection.Selection)
1317       Объявляет — const uint32 TopoID = FGeoSelectionID(ID).TopologyID;
1320       Если (SelectedGroupIDs.Contains(TopoID))
1322         Вызывает SelectedActivePreviewSelection.Selection.Add(ID)
1324       Иначе
1326         Вызывает UnselectedActivePreviewSelection.Selection.Add(ID)
1331   Иначе
1331     Если (MeshTopologyMode == EMeshTopologyMode::Triangle)
1333       Перебор — for (const uint64 ID : ActivePreviewSelection.Selection)
1335         Если (Target->Selection.Selection.Contains(ID))
1337           Вызывает SelectedActivePreviewSelection.Selection.Add(ID)
1339         Иначе
1341           Вызывает UnselectedActivePreviewSelection.Selection.Add(ID)
1345   Вызывает CachedSelectedPreviewRenderElements.Reset()
1346   Вызывает CachedUnselectedPreviewRenderElements.Reset()
1348   Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::PreviewCachesDirty
1350   Вызывает RemoveSets(HoverOverSelectedParams.Identifiers)
1351   Вызывает RemoveSets(HoverOverUnselectedParams.Identifiers)
1354 Возвращает (ActivePreviewSelection.IsEmpty() == false)
```

<a id="sym-672778"></a>

## UGeometrySelectionManager::ClearSelectionPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1357 · function

```
void UGeometrySelectionManager::ClearSelectionPreview()
```

Передаёт управление ClearActivePreview без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1357–1360

```
1359 Вызывает ClearActivePreview()
```

<a id="sym-672779"></a>

## UGeometrySelectionManager::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1362 · function

```
bool UGeometrySelectionManager::GetSelectionBounds(FGeometrySelectionBounds & BoundsOut) const
```

AST · строки 1362–1372

```
1364 Записывает в BoundsOut значение FGeometrySelectionBounds()
1366 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1368   Вызывает Target->Selector->AccumulateSelectionBounds(Target->Selection, BoundsOut, true)
1371 Возвращает (BoundsOut.WorldBounds.IsEmpty() == false)
```

<a id="sym-672780"></a>

## UGeometrySelectionManager::GetSelectionWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1375 · function

```
void UGeometrySelectionManager::GetSelectionWorldFrame(FFrame3d & SelectionFrame) const
```

AST · строки 1375–1385

```
1377 Записывает в SelectionFrame значение FFrame3d()
1378 Если (HasSelection())
1382   Объявляет — TSharedPtr<FGeometrySelectionTarget> Target = ActiveTargetReferences[0];
1383   Вызывает Target->Selector->GetSelectionFrame(Target->Selection, SelectionFrame, true)
```

<a id="sym-672781"></a>

## UGeometrySelectionManager::GetTargetWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1387 · function

```
void UGeometrySelectionManager::GetTargetWorldFrame(FFrame3d & SelectionFrame) const
```

AST · строки 1387–1397

```
1389 Записывает в SelectionFrame значение FFrame3d()
1390 Если (HasSelection())
1394   Объявляет — TSharedPtr<FGeometrySelectionTarget> Target = ActiveTargetReferences[0];
1395   Вызывает Target->Selector->GetTargetFrame(Target->Selection, SelectionFrame)
```

<a id="sym-672782"></a>

## UGeometrySelectionManager::HasSelectionForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1399 · function

```
bool UGeometrySelectionManager::HasSelectionForComponent(UPrimitiveComponent * Component) const
```

AST · строки 1399–1412

```
1401 Если (HasSelection())
1403   Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1405     Если (Target->TargetIdentifier.TargetObject == Component)
1407       Возвращает Target->Selection.IsEmpty()
1411 Возвращает false
```

<a id="sym-672783"></a>

## UGeometrySelectionManager::GetSelectionForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1414 · function

```
bool UGeometrySelectionManager::GetSelectionForComponent(UPrimitiveComponent * Component,FGeometrySelection & SelectionOut) const
```

AST · строки 1414–1428

```
1416 Если (HasSelection())
1418   Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1420     Если (Target->TargetIdentifier.TargetObject == Component)
1422       Записывает в SelectionOut значение Target->Selection
1423       Возвращает ! Target->Selection.IsEmpty()
1427 Возвращает false
```

<a id="sym-672784"></a>

## UGeometrySelectionManager::BeginTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1432 · function

```
bool UGeometrySelectionManager::BeginTransformation()
```

AST · строки 1432–1466

```
1434 Если (!ensure(IsInActiveTransformation() == false))
1436   Возвращает false
1438 Если (HasSelection() == false)
1440   Возвращает false
1443 Объявляет — bool bHaveTransformers = false;
1444 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1446   Объявляет — IGeometrySelectionTransformer* Transformer = Target->Selector->InitializeTransformation(Target->Selection);
1447   Если (Transformer != nullptr)
1449     Вызывает Transformer->BeginTransform(Target->Selection)
1450     Вызывает ActiveTransformations.Add(Transformer)
1451     Записывает в bHaveTransformers значение true
1453   Иначе
1455     Вызывает ActiveTransformations.Add(nullptr)
1459 Если (!bHaveTransformers)
1461   Вызывает ActiveTransformations.Reset()
1462   Возвращает false
1465 Возвращает true
```

<a id="sym-672785"></a>

## UGeometrySelectionManager::UpdateTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1468 · function

```
void UGeometrySelectionManager::UpdateTransformation(TFunctionRef<FVector3d (int32 VertexID,const FVector3d &,const FTransform &)> PositionTransformFunc)
```

AST · строки 1468–1476

```
1471 Объявляет — auto PositionTransformFuncWithUnusedWeight = [&PositionTransformFunc](int32 VertexID, double Weight, const FVector3d& Position, const FTransform& Transform) { return PositionTransformFunc(VertexID, Position, Transform); };
1475 Вызывает UpdateTransformation(PositionTransformFuncWithUnusedWeight)
```

<a id="sym-672786"></a>

## UGeometrySelectionManager::UpdateTransformation::__anon6441923f0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1472 · function

```
UGeometrySelectionManager::UpdateTransformation::__anon6441923f0202(int32 VertexID, double Weight, const FVector3d& Position, const FTransform& Transform)
```

Лямбда AST · строки 1472–1474

```
1471 Захват лямбды — [&PositionTransformFunc]
1473 Возвращает PositionTransformFunc(VertexID, Position, Transform)
```

<a id="sym-672787"></a>

## UGeometrySelectionManager::UpdateTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1478 · function

```
void UGeometrySelectionManager::UpdateTransformation(TFunctionRef<FVector3d (int32 VertexID,double Weight,const FVector3d &,const FTransform &)> PositionTransformFunc)
```

AST · строки 1478–1493

```
1481 Если ( ! ensure(IsInActiveTransformation()) )
1481   Завершает вызов без значения
1483 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1485   Если (ActiveTransformations[k] != nullptr)
1487     Вызывает ActiveTransformations[k]->UpdateTransform(PositionTransformFunc)
1491 Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::SelectionCachesDirty
1492 Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::SoftSelectionCachesDirty
```

<a id="sym-672788"></a>

## UGeometrySelectionManager::EndTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1495 · function

```
void UGeometrySelectionManager::EndTransformation()
```

AST · строки 1495–1521

```
1497 Если ( ! ensure(IsInActiveTransformation()) )
1497   Завершает вызов без значения
1503 Объявляет — TArray<IGeometrySelectionTransformer*> LocalTransformations = MoveTemp(ActiveTransformations);
1505 Вызывает GetTransactionsAPI()->BeginUndoTransaction(LOCTEXT("EndTransformation", "Transform Selection"))
1507 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1509   Если (LocalTransformations[k] != nullptr)
1511     Вызывает LocalTransformations[k]->EndTransform(GetTransactionsAPI())
1513     Вызывает ActiveTargetReferences[k]->Selector->ShutdownTransformation(LocalTransformations[k])
1517 Вызывает GetTransactionsAPI()->EndUndoTransaction()
1519 Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::SelectionCachesDirty
1520 Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::SoftSelectionCachesDirty
```

<a id="sym-672789"></a>

## UGeometrySelectionManager::UpdateTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1523 · function

```
void UGeometrySelectionManager::UpdateTransformation(const FTransform & StartTransform,const FVector & TranslationToApply,const FQuat & RotationToApply,const FVector & ScaleToApply,bool bWorldSpaceScale)
```

AST · строки 1523–1561

```
1531 Если (bWorldSpaceScale)
1535   Вызывает UpdateTransformation([&StartTransform, &TranslationToApply, &RotationToApply, &ScaleToApply](int32 VertexID, double Weight, const FVector3d& InitialPosition, const FTransform3d& WorldTransform) { FVector3d PosLocal = InitialPosition; FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal); FVector3d PosWorldGizmo = PosWorld - StartTransform.GetLocation(); FVector3d NewPosWorld = FQuat::Slerp(FQuat::Identity, RotationToApply, Weight) * (((ScaleToApply * Weight ) + 1.0f) * PosWorldGizmo) + (StartTransform.GetLocation() + TranslationToApply * Weight); FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld); return NewPosLocal; })
1546 Иначе
1548   Вызывает UpdateTransformation([&StartTransform, &TranslationToApply, &RotationToApply, &ScaleToApply](int32 VertexID, double Weight, const FVector3d& InitialPosition, const FTransform3d& WorldTransform) { // For a local gizmo, we just get the coordinates in the original frame, scale in that frame, // then interpret them as coordinates in the new frame. FVector3d PosLocal = InitialPosition; FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal); FVector3d PosGizmo = StartTransform.InverseTransformPosition(PosWorld); PosGizmo = ((ScaleToApply * Weight ) + 1.0f) * PosGizmo; FVector3d NewPosWorld = FQuat::Slerp(FQuat::Identity, RotationToApply, Weight) * StartTransform.GetRotation() * PosGizmo + (StartTransform.GetLocation() + TranslationToApply * Weight); FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld); return NewPosLocal; })
```

<a id="sym-672790"></a>

## UGeometrySelectionManager::UpdateTransformation::__anon6441923f0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1536 · function

```
UGeometrySelectionManager::UpdateTransformation::__anon6441923f0302(int32 VertexID, double Weight, const FVector3d& InitialPosition, const FTransform3d& WorldTransform)
```

Лямбда AST · строки 1536–1544

```
1535 Захват лямбды — [&StartTransform, &TranslationToApply, &RotationToApply, &ScaleToApply]
1537 Объявляет — FVector3d PosLocal = InitialPosition;
1538 Объявляет — FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal);
1539 Объявляет — FVector3d PosWorldGizmo = PosWorld - StartTransform.GetLocation();
1541 Объявляет — FVector3d NewPosWorld = FQuat::Slerp(FQuat::Identity, RotationToApply, Weight) * (((ScaleToApply * Weight ) + 1.0f) * PosWorldGizmo) + (StartTransform.GetLocation() + TranslationToApply * Weight);
1542 Объявляет — FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld);
1543 Возвращает NewPosLocal
```

<a id="sym-672791"></a>

## UGeometrySelectionManager::UpdateTransformation::__anon6441923f0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1549 · function

```
UGeometrySelectionManager::UpdateTransformation::__anon6441923f0402(int32 VertexID, double Weight, const FVector3d& InitialPosition, const FTransform3d& WorldTransform)
```

Лямбда AST · строки 1549–1559

```
1548 Захват лямбды — [&StartTransform, &TranslationToApply, &RotationToApply, &ScaleToApply]
1552 Объявляет — FVector3d PosLocal = InitialPosition;
1553 Объявляет — FVector3d PosWorld = WorldTransform.TransformPosition(PosLocal);
1554 Объявляет — FVector3d PosGizmo = StartTransform.InverseTransformPosition(PosWorld);
1555 Записывает в PosGizmo значение ((ScaleToApply * Weight ) + 1.0f) * PosGizmo
1556 Объявляет — FVector3d NewPosWorld = FQuat::Slerp(FQuat::Identity, RotationToApply, Weight) * StartTransform.GetRotation() * PosGizmo + (StartTransform.GetLocation() + TranslationToApply * Weight);
1557 Объявляет — FVector3d NewPosLocal = WorldTransform.InverseTransformPosition(NewPosWorld);
1558 Возвращает NewPosLocal
```

<a id="sym-672792"></a>

## UGeometrySelectionManager::CanExecuteSelectionCommand

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1565 · function

```
bool UGeometrySelectionManager::CanExecuteSelectionCommand(UGeometrySelectionEditCommand * Command)
```

AST · строки 1565–1583

```
1567 Если (SelectionArguments == nullptr)
1569   Записывает в SelectionArguments значение NewObject<UGeometrySelectionEditCommandArguments>()
1572 Объявляет — bool bCanExecute = true;
1573 Объявляет — bool bHaveSelections = false;
1574 Вызывает ProcessActiveSelections([&](FGeometrySelectionHandle Handle) { SelectionArguments->SelectionHandle = Handle; SelectionArguments->SetTransactionsAPI(TransactionsAPI); bCanExecute = bCanExecute && Command->CanExecuteCommand(SelectionArguments); bHaveSelections = true; })
1582 Возвращает ( bHaveSelections || (Command->AllowEmptySelection() && HasActiveTargets() && MeshTopologyMode != EMeshTopologyMode::None ) ) && bCanExecute
```

<a id="sym-672793"></a>

## UGeometrySelectionManager::CanExecuteSelectionCommand::__anon6441923f0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1575 · function

```
UGeometrySelectionManager::CanExecuteSelectionCommand::__anon6441923f0502(FGeometrySelectionHandle Handle)
```

Лямбда AST · строки 1575–1580

```
1574 Захват лямбды — [&]
1576 Записывает в SelectionArguments->SelectionHandle значение Handle
1577 Вызывает SelectionArguments->SetTransactionsAPI(TransactionsAPI)
1578 Записывает в bCanExecute значение bCanExecute && Command->CanExecuteCommand(SelectionArguments)
1579 Записывает в bHaveSelections значение true
```

<a id="sym-672794"></a>

## UGeometrySelectionManager::ExecuteSelectionCommand

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1585 · function

```
void UGeometrySelectionManager::ExecuteSelectionCommand(UGeometrySelectionEditCommand * Command)
```

AST · строки 1585–1658

```
1587 Если (SelectionArguments == nullptr)
1589   Записывает в SelectionArguments значение NewObject<UGeometrySelectionEditCommandArguments>()
1593 Объявляет — FText CommandText = Command->GetCommandShortString();
1594 Вызывает GetTransactionsAPI()->BeginUndoTransaction(CommandText)
1596 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1598   Если (Target->Selection.IsEmpty() && Command->AllowEmptySelection() == false)
1598     Переходит к следующей итерации — continue;
1610   Объявляет — TUniquePtr<FGeometrySelectionReplaceChange> ClearChange = MakeUnique<FGeometrySelectionReplaceChange>();
1611   Записывает в ClearChange->Identifier значение Target->TargetIdentifier
1612   Записывает в ClearChange->Before значение Target->Selection
1613   Вызывает ClearChange->After.InitializeTypes(ClearChange->Before)
1614   Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(ClearChange), LOCTEXT("ClearSelection", "Clear Selection"))
1617   Объявляет — UInteractiveCommandResult* ResultPtr = nullptr;
1618   Записывает в SelectionArguments->SelectionHandle значение FGeometrySelectionHandle{ Target->Selector->GetIdentifier(), &Target->Selection, Target->Selector.Get() }
1619   Записывает в SelectionArguments->ElementType значение SelectionElementType
1620   Записывает в SelectionArguments->TopologyMode значение GetSelectionTopologyType()
1621   Вызывает SelectionArguments->SetTransactionsAPI(TransactionsAPI)
1623   Если (Command->CanExecuteCommand(SelectionArguments))
1625     Вызывает Command->ExecuteCommand(SelectionArguments, &ResultPtr)
1629   Объявляет — FGeometrySelectionDelta ClearDelta;
1630   Вызывает Target->SelectionEditor->ClearSelection(ClearDelta)
1633   Если ( UGeometrySelectionEditCommandResult* SelectionResult = Cast<UGeometrySelectionEditCommandResult>(ResultPtr) )
1635     Если (SelectionResult->OutputSelection.IsEmpty() == false )
1637       Объявляет — FGeometrySelectionDelta AfterDelta;
1638       Вызывает Target->Selector->UpdateSelectionFromSelection( SelectionResult->OutputSelection, true, *Target->SelectionEditor, FGeometrySelectionUpdateConfig{EGeometrySelectionChangeType::Add}, &AfterDelta)
1641       Если (Target->Selection.IsEmpty() == false)
1643         Объявляет — TUniquePtr<FGeometrySelectionReplaceChange> NewSelectionChange = MakeUnique<FGeometrySelectionReplaceChange>();
1644         Записывает в NewSelectionChange->Identifier значение Target->TargetIdentifier
1645         Записывает в NewSelectionChange->After значение Target->Selection
1646         Вызывает NewSelectionChange->Before.InitializeTypes(Target->Selection)
1647         Вызывает GetTransactionsAPI()->AppendChange(this, MoveTemp(NewSelectionChange), LOCTEXT("NewSelection", "New Selection"))
1653 Вызывает GetTransactionsAPI()->EndUndoTransaction()
1656 Вызывает MarkRenderCachesDirty(false)
1657 Вызывает OnSelectionModified.Broadcast()
```

<a id="sym-672795"></a>

## UGeometrySelectionManager::ProcessActiveSelections

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1661 · function

```
void UGeometrySelectionManager::ProcessActiveSelections(TFunctionRef<void (FGeometrySelectionHandle)> ProcessFunc)
```

AST · строки 1661–1674

```
1663 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1665   Если (Target->Selection.IsEmpty() == false)
1667     Объявляет — FGeometrySelectionHandle Handle;
1668     Записывает в Handle.Selection значение & Target->Selection
1669     Записывает в Handle.Identifier значение Target->Selector->GetIdentifier()
1670     Записывает в Handle.Selector значение Target->Selector.Get()
1671     Вызывает ProcessFunc(Handle)
```

<a id="sym-672796"></a>

## UGeometrySelectionManager::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1684 · function

```
void UGeometrySelectionManager::ApplyChange(IGeometrySelectionChange * Change)
```

AST · строки 1684–1710

```
1687 Если ( ! ensure(HasBeenShutDown() == false) )
1689   Завершает вызов без значения
1692 Объявляет — FGeometryIdentifier Identifer = Change->GetIdentifier();
1694 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1696   Если (ActiveTargetReferences[k]->TargetIdentifier == Identifer)
1698     Объявляет — FGeometrySelectionDelta ApplyDelta;
1699     Вызывает Change->ApplyChange( ActiveTargetReferences[k]->SelectionEditor.Get(), ApplyDelta)
1701     Если (ApplyDelta.IsEmpty() == false)
1703       Вызывает MarkRenderCachesDirty(false)
1704       Вызывает OnSelectionModified.Broadcast()
1707     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-672797"></a>

## UGeometrySelectionManager::RevertChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1713 · function

```
void UGeometrySelectionManager::RevertChange(IGeometrySelectionChange * Change)
```

AST · строки 1713–1739

```
1716 Если ( ! ensure(HasBeenShutDown() == false) )
1718   Завершает вызов без значения
1721 Объявляет — FGeometryIdentifier Identifer = Change->GetIdentifier();
1723 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1725   Если (ActiveTargetReferences[k]->TargetIdentifier == Identifer)
1727     Объявляет — FGeometrySelectionDelta RevertDelta;
1728     Вызывает Change->RevertChange( ActiveTargetReferences[k]->SelectionEditor.Get(), RevertDelta)
1730     Если (RevertDelta.IsEmpty() == false)
1732       Вызывает MarkRenderCachesDirty(false)
1733       Вызывает OnSelectionModified.Broadcast()
1736     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-672798"></a>

## UGeometrySelectionManager::OnTargetGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1742 · function

```
void UGeometrySelectionManager::OnTargetGeometryModified(IGeometrySelector * Selector)
```

AST · строки 1742–1758

```
1744 Вызывает CachedSelectableRenderElements.Reset()
1745 Вызывает CachedSelectionRenderElements.Reset()
1746 Вызывает CachedSoftSelectionRenderElements.Reset()
1748 Вызывает CachedSelectableRenderElements.SetNum(ActiveTargetReferences.Num())
1749 Вызывает CachedSelectionRenderElements.SetNum(ActiveTargetReferences.Num())
1750 Вызывает CachedSoftSelectionRenderElements.SetNum(ActiveTargetReferences.Num())
1752 Вызывает RemoveSets(UnselectedParams.Identifiers)
1753 Вызывает RemoveSets(SelectedParams.Identifiers)
1754 Вызывает RemoveSets(SoftSelectedParams.Identifiers)
1756 Вызывает MarkRenderCachesDirty()
1757 Вызывает ClearActivePreview()
```

<a id="sym-672799"></a>

## UGeometrySelectionManager::UpdateSelectionRenderCacheOnTargetChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1761 · function

```
void UGeometrySelectionManager::UpdateSelectionRenderCacheOnTargetChange()
```

AST · строки 1761–1777

```
1763 Вызывает CachedSelectionRenderElements.Reset()
1764 Вызывает CachedSelectableRenderElements.Reset()
1765 Вызывает CachedSoftSelectionRenderElements.Reset()
1767 Вызывает CachedSelectionRenderElements.SetNum(ActiveTargetReferences.Num())
1768 Вызывает CachedSelectableRenderElements.SetNum(ActiveTargetReferences.Num())
1769 Вызывает CachedSoftSelectionRenderElements.SetNum(ActiveTargetReferences.Num())
1771 Вызывает RemoveSets(SelectedParams.Identifiers)
1772 Вызывает RemoveSets(UnselectedParams.Identifiers)
1773 Вызывает RemoveSets(SoftSelectedParams.Identifiers)
1775 Вызывает MarkRenderCachesDirty()
1776 Вызывает ClearActivePreview()
```

<a id="sym-672800"></a>

## UGeometrySelectionManager::MarkRenderCachesDirty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1779 · function

```
void UGeometrySelectionManager::MarkRenderCachesDirty(bool bMarkSelectableDirty)
```

AST · строки 1779–1786

```
1781 Если (bMarkSelectableDirty)
1783   Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::UnselectedCachesDirty
1785 Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::PreviewCachesDirty | EEnumerateRenderCachesDirtyFlags::SelectionCachesDirty | EEnumerateRenderCachesDirtyFlags::SoftSelectionCachesDirty
```

<a id="sym-672801"></a>

## UGeometrySelectionManager::RebuildSelectionRenderCaches

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1788 · function

```
void UGeometrySelectionManager::RebuildSelectionRenderCaches()
```

AST · строки 1788–1794

```
1790 Вызывает RebuildSelectionRenderCache()
1791 Вызывает RebuildSelectableRenderCache()
1792 Вызывает RebuildPreviewRenderCache()
1793 Вызывает RebuildSoftSelectionRenderCache()
```

<a id="sym-672802"></a>

## UGeometrySelectionManager::ClearActivePreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1796 · function

```
void UGeometrySelectionManager::ClearActivePreview()
```

AST · строки 1796–1808

```
1798 Вызывает ActivePreviewSelection.Reset()
1799 Вызывает SelectedActivePreviewSelection.Reset()
1800 Вызывает UnselectedActivePreviewSelection.Reset()
1801 Вызывает CachedSelectedPreviewRenderElements.Reset()
1802 Вызывает CachedUnselectedPreviewRenderElements.Reset()
1804 Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::PreviewCachesDirty
1806 Вызывает RemoveSets(HoverOverSelectedParams.Identifiers)
1807 Вызывает RemoveSets(HoverOverUnselectedParams.Identifiers)
```

<a id="sym-672803"></a>

## UGeometrySelectionManager::RemoveAllSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1811 · function

```
void UGeometrySelectionManager::RemoveAllSets() const
```

AST · строки 1811–1820

```
1813 Если (!ensure(PreviewGeometry))
1815   Завершает вызов без значения
1817 Вызывает PreviewGeometry->RemoveAllLineSets()
1818 Вызывает PreviewGeometry->RemoveAllPointSets()
1819 Вызывает PreviewGeometry->RemoveAllTriangleSets()
```

<a id="sym-672804"></a>

## UGeometrySelectionManager::RemoveSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1822 · function

```
void UGeometrySelectionManager::RemoveSets(const TArrayView<FString> & SetIdentifiers) const
```

AST · строки 1822–1831

```
1825 Если (PreviewGeometry)
1827   Вызывает PreviewGeometry->RemoveLineSet(SetIdentifiers[1])
1828   Вызывает PreviewGeometry->RemovePointSet(SetIdentifiers[0])
1829   Вызывает PreviewGeometry->RemoveTriangleSet(SetIdentifiers[2])
```

<a id="sym-672805"></a>

## UGeometrySelectionManager::CreateOrUpdateAllSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1833 · function

```
void UGeometrySelectionManager::CreateOrUpdateAllSets(const FGeometrySelectionElements & Elements,const FMeshElementSelectionParams SelectionParams) const
```

AST · строки 1833–1862

```
1835 Объявляет — UWorld* World = GetWorld();
1836 Если (World && !PreviewGeometry->ParentActor)
1838   Вызывает PreviewGeometry->CreateInWorld(World, FTransform::Identity)
1841 Вызывает PreviewGeometry->CreateOrUpdateLineSet(SelectionParams.Identifiers[1], Elements.Segments.Num(), [&](int32 j, TArray<FRenderableLine>& LinesOut) { const FSegment3d Seg = Elements.Segments[j]; LinesOut.Add(FRenderableLine(Seg.StartPoint(), Seg.EndPoint(), SelectionParams.Color, SelectionParams.LineThickness, SelectionParams.DepthBias)); }, 1)
1847 Вызывает PreviewGeometry->CreateOrUpdateTriangleSet(SelectionParams.Identifiers[2], Elements.Triangles.Num(), [&](int32 k, TArray<FRenderableTriangle>& TrianglesOut) { const FTriangle3d Triangle = Elements.Triangles[k]; const FVector3d Normal = Triangle.Normal(); FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, SelectionParams.Color); FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, SelectionParams.Color); FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, SelectionParams.Color); TrianglesOut.Add(FRenderableTriangle(SelectionParams.SelectionFillColor, A, B, C)); },1 )
1857 Вызывает PreviewGeometry->CreateOrUpdatePointSet(SelectionParams.Identifiers[0], Elements.Points.Num(), [&](int32 k, TArray<FRenderablePoint>& PointsOut) { const FVector3d Point = Elements.Points[k]; PointsOut.Add(FRenderablePoint(Point, SelectionParams.Color, SelectionParams.PointSize, SelectionParams.DepthBias)); })
```

<a id="sym-672806"></a>

## UGeometrySelectionManager::CreateOrUpdateAllSets::__anon6441923f0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1842 · function

```
UGeometrySelectionManager::CreateOrUpdateAllSets::__anon6441923f0602(int32 j, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 1842–1845

```
1841 Захват лямбды — [&]
1843 Объявляет — const FSegment3d Seg = Elements.Segments[j];
1844 Вызывает LinesOut.Add(FRenderableLine(Seg.StartPoint(), Seg.EndPoint(), SelectionParams.Color, SelectionParams.LineThickness, SelectionParams.DepthBias))
```

<a id="sym-672807"></a>

## UGeometrySelectionManager::CreateOrUpdateAllSets::__anon6441923f0702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1848 · function

```
UGeometrySelectionManager::CreateOrUpdateAllSets::__anon6441923f0702(int32 k, TArray<FRenderableTriangle>& TrianglesOut)
```

Лямбда AST · строки 1848–1855

```
1847 Захват лямбды — [&]
1849 Объявляет — const FTriangle3d Triangle = Elements.Triangles[k];
1850 Объявляет — const FVector3d Normal = Triangle.Normal();
1851 Объявляет — FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, SelectionParams.Color);
1852 Объявляет — FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, SelectionParams.Color);
1853 Объявляет — FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, SelectionParams.Color);
1854 Вызывает TrianglesOut.Add(FRenderableTriangle(SelectionParams.SelectionFillColor, A, B, C))
```

<a id="sym-672808"></a>

## UGeometrySelectionManager::CreateOrUpdateAllSets::__anon6441923f0802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1858 · function

```
UGeometrySelectionManager::CreateOrUpdateAllSets::__anon6441923f0802(int32 k, TArray<FRenderablePoint>& PointsOut)
```

Лямбда AST · строки 1858–1861

```
1857 Захват лямбды — [&]
1859 Объявляет — const FVector3d Point = Elements.Points[k];
1860 Вызывает PointsOut.Add(FRenderablePoint(Point, SelectionParams.Color, SelectionParams.PointSize, SelectionParams.DepthBias))
```

<a id="sym-672809"></a>

## UGeometrySelectionManager::RebuildSelectionRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1864 · function

```
void UGeometrySelectionManager::RebuildSelectionRenderCache()
```

AST · строки 1864–1882

```
1866 Если ((RenderCachesDirtyFlags & EEnumerateRenderCachesDirtyFlags::SelectionCachesDirty) == EEnumerateRenderCachesDirtyFlags::None)
1868   Завершает вызов без значения
1870 Вызывает check(ActiveTargetReferences.Num() == CachedSelectionRenderElements.Num())
1871 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1873   Объявляет — TSharedPtr<FGeometrySelectionTarget> Target = ActiveTargetReferences[k];
1875   Объявляет — FGeometrySelectionElements& SelectionElements = CachedSelectionRenderElements[k];
1876   Вызывает SelectionElements.Reset()
1877   Вызывает Target->Selector->AccumulateSelectionElements(Target->Selection, SelectionElements, true, EEnumerateSelectionMapping::Default)
1878   Вызывает CreateOrUpdateAllSets(SelectionElements, SelectedParams)
1881 Обновляет RenderCachesDirtyFlags операцией &= с ~EEnumerateRenderCachesDirtyFlags::SelectionCachesDirty
```

<a id="sym-672810"></a>

## UGeometrySelectionManager::RebuildSelectableRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1884 · function

```
void UGeometrySelectionManager::RebuildSelectableRenderCache()
```

AST · строки 1884–1911

```
1886 Если ((RenderCachesDirtyFlags & EEnumerateRenderCachesDirtyFlags::UnselectedCachesDirty) == EEnumerateRenderCachesDirtyFlags::None || MeshTopologyMode == EMeshTopologyMode::None)
1888   Завершает вызов без значения
1891 Вызывает check(ActiveTargetReferences.Num() == CachedSelectableRenderElements.Num())
1892 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1894   Объявляет — TSharedPtr<FGeometrySelectionTarget> Target = ActiveTargetReferences[k];
1896   Объявляет — FGeometrySelectionElements& AllElements = CachedSelectableRenderElements[k];
1897   Вызывает AllElements.Reset()
1899   Объявляет — FGeometrySelection AllElementSelection;
1900   Записывает в AllElementSelection.ElementType значение GetSelectionElementType()
1901   Записывает в AllElementSelection.TopologyType значение GetSelectionTopologyType()
1904   Вызывает Target->Selector->InitializeSelectionFromPredicate(AllElementSelection, [](FGeoSelectionID) -> bool { return true; }, IGeometrySelector::EInitializeSelectionMode::All, &Target->Selection)
1905   Вызывает Target->Selector->AccumulateSelectionElements(AllElementSelection, AllElements, true, EEnumerateSelectionMapping::FacesToEdges)
1907   Вызывает CreateOrUpdateAllSets(AllElements, UnselectedParams)
1910 Обновляет RenderCachesDirtyFlags операцией &= с ~EEnumerateRenderCachesDirtyFlags::UnselectedCachesDirty
```

<a id="sym-672811"></a>

## UGeometrySelectionManager::RebuildSelectableRenderCache::__anon6441923f0902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1904 · function

```
bool UGeometrySelectionManager::RebuildSelectableRenderCache::__anon6441923f0902(FGeoSelectionID)
```

Лямбда AST · строки 1904–1904

```
1904 Захват лямбды — []
1904 Возвращает true
```

<a id="sym-672812"></a>

## UGeometrySelectionManager::RebuildPreviewRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1913 · function

```
void UGeometrySelectionManager::RebuildPreviewRenderCache()
```

AST · строки 1913–1938

```
1915 Если ((RenderCachesDirtyFlags & EEnumerateRenderCachesDirtyFlags::PreviewCachesDirty) == EEnumerateRenderCachesDirtyFlags::None || ActiveTargetReferences.Num() == 0)
1917   Завершает вызов без значения
1921 Объявляет — const TSharedPtr<FGeometrySelectionTarget> Target = ActiveTargetReferences[0];
1923 Если (ActivePreviewSelection.IsEmpty() == false)
1925   Объявляет — EEnumerateSelectionMapping MappingFlags = EEnumerateSelectionMapping::Default | EEnumerateSelectionMapping::FacesToEdges;
1926   Если (CVarGeometrySelectionManager_FullSelectionHoverHighlights.GetValueOnGameThread() == 0)
1929     Обновляет MappingFlags операцией &= с ~EEnumerateSelectionMapping::FacesToFaces
1932   Вызывает Target->Selector->AccumulateSelectionElements(SelectedActivePreviewSelection, CachedSelectedPreviewRenderElements, true, MappingFlags)
1933   Вызывает Target->Selector->AccumulateSelectionElements(UnselectedActivePreviewSelection, CachedUnselectedPreviewRenderElements, true, MappingFlags)
1934   Вызывает CreateOrUpdateAllSets(CachedSelectedPreviewRenderElements, HoverOverSelectedParams)
1935   Вызывает CreateOrUpdateAllSets(CachedUnselectedPreviewRenderElements, HoverOverUnselectedParams)
1937 Обновляет RenderCachesDirtyFlags операцией &= с ~EEnumerateRenderCachesDirtyFlags::PreviewCachesDirty
```

<a id="sym-672813"></a>

## UGeometrySelectionManager::RebuildSoftSelectionRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1940 · function

```
void UGeometrySelectionManager::RebuildSoftSelectionRenderCache()
```

AST · строки 1940–1967

```
1942 Если ((RenderCachesDirtyFlags & EEnumerateRenderCachesDirtyFlags::SoftSelectionCachesDirty) == EEnumerateRenderCachesDirtyFlags::None)
1944   Завершает вызов без значения
1947 Вызывает check(ActiveTargetReferences.Num() == CachedSoftSelectionRenderElements.Num())
1948 Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1950   Объявляет — TSharedPtr<FGeometrySelectionTarget> Target = ActiveTargetReferences[k];
1952   Объявляет — FGeometrySelection SoftSelectionEdges;
1953   Записывает в SoftSelectionEdges.TopologyType значение GetSelectionTopologyType()
1954   Записывает в SoftSelectionEdges.ElementType значение EGeometryElementType::Edge
1956   Вызывает Target->Selector->ConvertSelection(Target->Selection.GetSoftSelectedVertices(), SoftSelectionEdges, EEnumerateSelectionConversionParams::ExpandSelection)
1958   Объявляет — FGeometrySelectionElements& SoftSelectionElements = CachedSoftSelectionRenderElements[k];
1959   Вызывает SoftSelectionElements.Reset()
1961   Вызывает Target->Selector->AccumulateSelectionElements(SoftSelectionEdges, SoftSelectionElements, true, EEnumerateSelectionMapping::Default)
1963   Вызывает CreateOrUpdateAllSets(SoftSelectionElements, SoftSelectedParams)
1966 Обновляет RenderCachesDirtyFlags операцией &= с ~EEnumerateRenderCachesDirtyFlags::SoftSelectionCachesDirty
```

<a id="sym-672814"></a>

## UGeometrySelectionManager::DebugPrintSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1969 · function

```
void UGeometrySelectionManager::DebugPrintSelection()
```

AST · строки 1969–1983

```
1971 Если (ActiveTargetReferences.Num() == 0)
1973   Вызывает UE_LOGF(LogGeometry, Warning, "[SelectionManager] No Active Selection")
1974   Завершает вызов без значения
1977 Объявляет — int32 NumSelected = 0;
1978 Перебор — for (TSharedPtr<FGeometrySelectionTarget> Target : ActiveTargetReferences)
1980   Обновляет NumSelected операцией += с Target->Selection.Num()
1982 Вызывает UE_LOGF(LogGeometry, Warning, "[SelectionManager] %d selected items in %d active targets", NumSelected, ActiveTargetReferences.Num())
```

<a id="sym-672815"></a>

## UGeometrySelectionManager::DebugRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 1986 · function

```
void UGeometrySelectionManager::DebugRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1986–2011

```
1989 Если (IsInActiveTransformation())
1991   Цикл — for (int32 k = 0; k < ActiveTargetReferences.Num(); ++k)
1993     Если (ActiveTransformations[k] != nullptr)
1995       Вызывает ActiveTransformations[k]->PreviewRender(RenderAPI)
1999   Завершает вызов без значения
2001 Если (!this->ToolsContext->ToolManager->HasAnyActiveTool())
2003   Вызывает RebuildSelectionRenderCaches()
2005 Иначе
2008   Вызывает RemoveAllSets()
2009   Обновляет RenderCachesDirtyFlags операцией |= с EEnumerateRenderCachesDirtyFlags::UnselectedCachesDirty
```

<a id="sym-672816"></a>

## UGeometrySelectionManager::SetSelectionColors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 2013 · function

```
void UGeometrySelectionManager::SetSelectionColors(FLinearColor UnselectedCol,FLinearColor HoverOverSelectedCol,FLinearColor HoverOverUnselectedCol,FLinearColor GeometrySelectedCol,FLinearColor SoftSelectedCol)
```

AST · строки 2013–2076

```
2020 Записывает в UnselectedParams.Color значение UnselectedCol.ToFColor(true)
2021 Записывает в HoverOverSelectedParams.Color значение HoverOverSelectedCol.ToFColor(true)
2022 Записывает в HoverOverUnselectedParams.Color значение HoverOverUnselectedCol.ToFColor(true)
2023 Записывает в SelectedParams.Color значение GeometrySelectedCol.ToFColor(true)
2024 Записывает в SoftSelectedParams.Color значение SoftSelectedCol.ToFColor(true)
2027 Если (UnselectedParams.SelectionFillColor == nullptr)
2029   Объявляет — auto SetMaterial = [this] (FMeshElementSelectionParams& Params, const FLinearColor Color) { Params.SelectionFillColor = ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(this->ToolsContext->ToolManager, Color, Params.DepthBias, Color.A); };
2035   Вызывает SetMaterial(UnselectedParams, UnselectedCol)
2036   Вызывает SetMaterial(HoverOverUnselectedParams, HoverOverUnselectedCol)
2037   Вызывает SetMaterial(SelectedParams, GeometrySelectedCol)
2038   Вызывает SetMaterial(SoftSelectedParams, SoftSelectedCol)
2041   Записывает в HoverOverSelectedParams.SelectionFillColor значение ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(this->ToolsContext->ToolManager, HoverOverSelectedCol, HoverOverSelectedParams.DepthBias)
2045 Иначе
2047   Объявляет — auto SetColorAndOpacity = [](const FMeshElementSelectionParams& Params, const FLinearColor Color) { Params.SelectionFillColor->SetScalarParameterValue("Opacity", Color.A); // no effect for HoverOverSelected Params.SelectionFillColor->SetVectorParameterValue("Color", Color); };
2053   Вызывает SetColorAndOpacity(UnselectedParams, UnselectedCol)
2054   Вызывает SetColorAndOpacity(HoverOverSelectedParams, HoverOverSelectedCol)
2055   Вызывает SetColorAndOpacity(HoverOverUnselectedParams, HoverOverUnselectedCol)
2056   Вызывает SetColorAndOpacity(SelectedParams, GeometrySelectedCol)
2057   Вызывает SetColorAndOpacity(SoftSelectedParams, SoftSelectedCol)
2061 Объявляет — auto UpdateAllSetsColor = [this](const FMeshElementSelectionParams& Params) { UPointSetComponent* PointSet = PreviewGeometry->FindPointSet(Params.Identifiers[0]); ULineSetComponent* LineSet = PreviewGeometry->FindLineSet(Params.Identifiers[1]); UTriangleSetComponent* TriSet = PreviewGeometry->FindTriangleSet(Params.Identifiers[2]); if (PointSet) { PointSet->SetAllPointsColor(Params.Color); } if (LineSet) { LineSet->SetAllLinesColor(Params.Color); } if (TriSet) { TriSet->SetAllTrianglesColor(Params.Color); } };
2071 Вызывает UpdateAllSetsColor(UnselectedParams)
2072 Вызывает UpdateAllSetsColor(HoverOverSelectedParams)
2073 Вызывает UpdateAllSetsColor(HoverOverUnselectedParams)
2074 Вызывает UpdateAllSetsColor(SelectedParams)
2075 Вызывает UpdateAllSetsColor(SoftSelectedParams)
```

<a id="sym-672817"></a>

## UGeometrySelectionManager::SetSelectionColors::__anon6441923f0a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 2030 · function

```
UGeometrySelectionManager::SetSelectionColors::__anon6441923f0a02(FMeshElementSelectionParams& Params, const FLinearColor Color)
```

Лямбда AST · строки 2030–2033

```
2029 Захват лямбды — [this]
2031 Записывает в Params.SelectionFillColor значение ToolSetupUtil::GetCustomTwoSidedDepthOffsetMaterial(this->ToolsContext->ToolManager, Color, Params.DepthBias, Color.A)
```

<a id="sym-672818"></a>

## UGeometrySelectionManager::SetSelectionColors::__anon6441923f0b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 2048 · function

```
UGeometrySelectionManager::SetSelectionColors::__anon6441923f0b02(const FMeshElementSelectionParams& Params, const FLinearColor Color)
```

Лямбда AST · строки 2048–2051

```
2047 Захват лямбды — []
2049 Вызывает Params.SelectionFillColor->SetScalarParameterValue("Opacity", Color.A)
2050 Вызывает Params.SelectionFillColor->SetVectorParameterValue("Color", Color)
```

<a id="sym-672819"></a>

## UGeometrySelectionManager::SetSelectionColors::__anon6441923f0c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 2062 · function

```
UGeometrySelectionManager::SetSelectionColors::__anon6441923f0c02(const FMeshElementSelectionParams& Params)
```

Лямбда AST · строки 2062–2069

```
2061 Захват лямбды — [this]
2063 Объявляет — UPointSetComponent* PointSet = PreviewGeometry->FindPointSet(Params.Identifiers[0]);
2064 Объявляет — ULineSetComponent* LineSet = PreviewGeometry->FindLineSet(Params.Identifiers[1]);
2065 Объявляет — UTriangleSetComponent* TriSet = PreviewGeometry->FindTriangleSet(Params.Identifiers[2]);
2066 Если (PointSet)
2066   Вызывает PointSet->SetAllPointsColor(Params.Color)
2067 Если (LineSet)
2067   Вызывает LineSet->SetAllLinesColor(Params.Color)
2068 Если (TriSet)
2068   Вызывает TriSet->SetAllTrianglesColor(Params.Color)
```

<a id="sym-672820"></a>

## UGeometrySelectionManager::DisconnectPreviewGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionManager.cpp, строка 2078 · function

```
void UGeometrySelectionManager::DisconnectPreviewGeometry()
```

AST · строки 2078–2086

```
2080 Если (PreviewGeometry)
2082   Вызывает RemoveAllSets()
2083   Вызывает PreviewGeometry->Disconnect()
2084   Записывает в PreviewGeometry значение nullptr
```

<a id="sym-672821"></a>

## __anon8b4ab1f60111::GetNumBoundarySegmentsEstimate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 20 · function

```
int32 __anon8b4ab1f60111::GetNumBoundarySegmentsEstimate(int32 NumTriangles)
```

AST · строки 20–24

```
22 Объявляет — int32 NumBoundarySegmentsEstimate = FMath::FloorToInt32(FMath::Sqrt((float)NumTriangles));
23 Возвращает NumBoundarySegmentsEstimate
```

<a id="sym-672822"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 27 · function

```
void UE::Geometry::InitializeGeometrySelectionVisualization(UPreviewGeometry * PreviewGeom,UGeometrySelectionVisualizationProperties * Settings,const FDynamicMesh3 & SourceMesh,const FGeometrySelection & Selection,const FGroupTopology * GroupTopology,const FGeometrySelection * TriangleVertexSelection,const TArray<int> * TriangleROI,const FTransform * ApplyTransform)
```

Границы Ctags · строки 27–207

```
37 Вызывает check(PreviewGeom)
38 Вызывает check(Settings)
39 Вызывает ensure(Selection.ElementType == (EGeometryElementType)Settings->SelectionElementType)
40 Вызывает ensure(Selection.TopologyType == (EGeometryTopologyType)Settings->SelectionTopologyType)
42 Объявляет — auto AddPointNone = [](int32, const FVector3d&) {};
43 Объявляет — auto AddSegmentNone = [](int32, const FSegment3d&) {};
44 Объявляет — auto AddTriangleNone = [](int32, const FTriangle3d&) {};
46 Объявляет — constexpr bool bIgnored = false;
48 Если (Settings->SelectionTopologyType == EGeometrySelectionTopologyType::Polygroup)
50   Объявляет — const bool bComputeGroupTopology = (GroupTopology == nullptr);
51   Объявляет — const FGroupTopology ComputedGroupTopology(&SourceMesh, bComputeGroupTopology);
52   Объявляет — const FGroupTopology* UseGroupTopology = bComputeGroupTopology ? &ComputedGroupTopology : GroupTopology;
54   Если (Settings->SelectionElementType == EGeometrySelectionElementType::Vertex)
58     Вызывает PreviewGeom->CreateOrUpdatePointSet(TEXT("VertexSelection"), 1, [&](int32, TArray<FRenderablePoint>& Points) { auto AddPoint = [&](int32, const FVector3d& Point) { Points.Add(FRenderablePoint(Point, Settings->PointColor, Settings->PointSize, Settings->DepthBias)); }; EnumeratePolygroupSelectionElements(Selection, SourceMesh, UseGroupTopology, AddPoint, AddSegmentNone, AddTriangleNone, ApplyTransform, bIgnored); })
69   Иначе
69     Если (Settings->SelectionElementType == EGeometrySelectionElementType::Edge)
73       Вызывает PreviewGeom->CreateOrUpdateLineSet(TEXT("EdgeSelection"), 1, [&](int32, TArray<FRenderableLine>& Lines) { auto AddSegment = [&](int32 Eid, const FSegment3d& Segment) { Lines.Add(FRenderableLine(Segment.StartPoint(), Segment.EndPoint(), Settings->LineColor, Settings->LineThickness, Settings->DepthBias)); }; EnumeratePolygroupSelectionElements(Selection, SourceMesh, UseGroupTopology, AddPointNone, AddSegment, AddTriangleNone, ApplyTransform, bIgnored); })
84     Иначе
84       Если (ensure(Settings->SelectionElementType == EGeometrySelectionElementType::Face))
88         Вызывает PreviewGeom->CreateOrUpdateTriangleSet(TEXT("FaceSelection"), 1, [&](int32, TArray<FRenderableTriangle>& Triangles) { auto AddTriangle = [&](int32 Tid, const FTriangle3d& Triangle) { FVector3d Normal = Triangle.Normal(); FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, Settings->FaceColor); FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, Settings->FaceColor); FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, Settings->FaceColor); Triangles.Add(FRenderableTriangle(Settings->GetFaceMaterial(), A, B, C)); }; EnumeratePolygroupSelectionElements(Selection, SourceMesh, UseGroupTopology, AddPointNone, AddSegmentNone, AddTriangle, ApplyTransform, false); }, Selection.Num())
106 Иначе
106   Если (ensure(Settings->SelectionTopologyType == EGeometrySelectionTopologyType::Triangle))
110     Если (Settings->SelectionElementType == EGeometrySelectionElementType::Vertex)
114       Вызывает PreviewGeom->CreateOrUpdatePointSet(TEXT("VertexSelection"), 1, [&](int32, TArray<FRenderablePoint>& Points) { auto AddPoint = [&](int32, const FVector3d& Point) { Points.Add(FRenderablePoint(Point, Settings->PointColor, Settings->PointSize, Settings->DepthBias)); }; EnumerateTriangleSelectionElements(Selection, SourceMesh, AddPoint, AddSegmentNone, AddTriangleNone, ApplyTransform, bIgnored); }, Selection.Num())
126     Иначе
126       Если (Settings->SelectionElementType == EGeometrySelectionElementType::Edge)
130         Вызывает PreviewGeom->CreateOrUpdateLineSet(TEXT("EdgeSelection"), 1, [&](int32, TArray<FRenderableLine>& Lines) { auto AddSegment = [&](int32, const FSegment3d& Segment) { Lines.Add(FRenderableLine(Segment.StartPoint(), Segment.EndPoint(), Settings->LineColor, Settings->LineThickness, Settings->DepthBias)); }; EnumerateTriangleSelectionElements(Selection, SourceMesh, AddPointNone, AddSegment, AddTriangleNone, ApplyTransform, bIgnored); }, Selection.Num())
142       Иначе
142         Если (ensure(Settings->SelectionElementType == EGeometrySelectionElementType::Face))
146           Вызывает PreviewGeom->CreateOrUpdateTriangleSet(TEXT("FaceSelection"), 1, [&](int32, TArray<FRenderableTriangle>& Triangles) { auto AddTriangle = [&](int32, const FTriangle3d& Triangle) { FVector3d Normal = Triangle.Normal(); FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, Settings->FaceColor); FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, Settings->FaceColor); FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, Settings->FaceColor); Triangles.Add(FRenderableTriangle(Settings->GetFaceMaterial(), A, B, C)); }; EnumerateTriangleSelectionElements(Selection, SourceMesh, AddPointNone, AddSegmentNone, AddTriangle, ApplyTransform, false); }, Selection.Num())
167 Если (Settings->bEnableShowEdgeSelectionVertices && TriangleVertexSelection)
169   Вызывает ensure(TriangleVertexSelection->TopologyType == EGeometryTopologyType::Triangle)
170   Вызывает ensure(TriangleVertexSelection->ElementType == EGeometryElementType::Vertex)
172   Вызывает PreviewGeom->CreateOrUpdatePointSet(TEXT("EdgeSelectionVertices"), 1, [&](int32, TArray<FRenderablePoint>& Points) { auto AddPoint = [&](int32, const FVector3d& Point) { Points.Add(FRenderablePoint(Point, Settings->LineColor, Settings->PointSize, Settings->DepthBias)); }; EnumerateTriangleSelectionElements(*TriangleVertexSelection, SourceMesh, AddPoint, AddSegmentNone, AddTriangleNone, ApplyTransform, bIgnored); }, Selection.Num())
185 Если (Settings->bEnableShowTriangleROIBorder && TriangleROI)
187   Объявляет — TSet<int32> BorderEdges;
188   Объявляет — FMeshRegionBoundaryLoops BoundaryLoops(&SourceMesh, *TriangleROI, true);
189   Перебор — for (const FEdgeLoop& Loop : BoundaryLoops.GetLoops())
191     Вызывает BorderEdges.Append(Loop.Edges)
194   Вызывает PreviewGeom->CreateOrUpdateLineSet(TEXT("TriangleROIBorder"), SourceMesh.MaxEdgeID(), [&](int32 Eid, TArray<FRenderableLine>& LinesOut) { if (BorderEdges.Contains(Eid)) { FVector A, B; SourceMesh.GetEdgeV(Eid, A, B); LinesOut.Add(FRenderableLine(A, B, Settings->TriangleROIBorderColor, Settings->LineThickness, Settings->DepthBias)); } }, GetNumBoundarySegmentsEstimate(TriangleROI->Num()))
206 Записывает в Settings->bVisualizationDirty значение false
```

<a id="sym-672823"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 42 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60202(int32, const FVector3d&)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Пустое тело функции.
```

<a id="sym-672824"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 43 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60302(int32, const FSegment3d&)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Пустое тело функции.
```

<a id="sym-672825"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 44 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60402(int32, const FTriangle3d&)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Пустое тело функции.
```

<a id="sym-672826"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 59 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60502(int32, TArray<FRenderablePoint>& Points)
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [&]
60 Объявляет — auto AddPoint = [&](int32, const FVector3d& Point) { Points.Add(FRenderablePoint(Point, Settings->PointColor, Settings->PointSize, Settings->DepthBias)); };
64 Вызывает EnumeratePolygroupSelectionElements(Selection, SourceMesh, UseGroupTopology, AddPoint, AddSegmentNone, AddTriangleNone, ApplyTransform, bIgnored)
```

<a id="sym-672827"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60502::__anon8b4ab1f60602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 61 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60502::__anon8b4ab1f60602(int32, const FVector3d& Point)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&]
62 Вызывает Points.Add(FRenderablePoint(Point, Settings->PointColor, Settings->PointSize, Settings->DepthBias))
```

<a id="sym-672828"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 74 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60702(int32, TArray<FRenderableLine>& Lines)
```

Лямбда AST · строки 74–80

```
73 Захват лямбды — [&]
75 Объявляет — auto AddSegment = [&](int32 Eid, const FSegment3d& Segment) { Lines.Add(FRenderableLine(Segment.StartPoint(), Segment.EndPoint(), Settings->LineColor, Settings->LineThickness, Settings->DepthBias)); };
79 Вызывает EnumeratePolygroupSelectionElements(Selection, SourceMesh, UseGroupTopology, AddPointNone, AddSegment, AddTriangleNone, ApplyTransform, bIgnored)
```

<a id="sym-672829"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60702::__anon8b4ab1f60802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 76 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60702::__anon8b4ab1f60802(int32 Eid, const FSegment3d& Segment)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [&]
77 Вызывает Lines.Add(FRenderableLine(Segment.StartPoint(), Segment.EndPoint(), Settings->LineColor, Settings->LineThickness, Settings->DepthBias))
```

<a id="sym-672830"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 89 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60902(int32, TArray<FRenderableTriangle>& Triangles)
```

Лямбда AST · строки 89–99

```
88 Захват лямбды — [&]
90 Объявляет — auto AddTriangle = [&](int32 Tid, const FTriangle3d& Triangle) { FVector3d Normal = Triangle.Normal(); FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, Settings->FaceColor); FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, Settings->FaceColor); FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, Settings->FaceColor); Triangles.Add(FRenderableTriangle(Settings->GetFaceMaterial(), A, B, C)); };
98 Вызывает EnumeratePolygroupSelectionElements(Selection, SourceMesh, UseGroupTopology, AddPointNone, AddSegmentNone, AddTriangle, ApplyTransform, false)
```

<a id="sym-672831"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60902::__anon8b4ab1f60a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 91 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60902::__anon8b4ab1f60a02(int32 Tid, const FTriangle3d& Triangle)
```

Лямбда AST · строки 91–97

```
90 Захват лямбды — [&]
92 Объявляет — FVector3d Normal = Triangle.Normal();
93 Объявляет — FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, Settings->FaceColor);
94 Объявляет — FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, Settings->FaceColor);
95 Объявляет — FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, Settings->FaceColor);
96 Вызывает Triangles.Add(FRenderableTriangle(Settings->GetFaceMaterial(), A, B, C))
```

<a id="sym-672832"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 115 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60b02(int32, TArray<FRenderablePoint>& Points)
```

Лямбда AST · строки 115–122

```
114 Захват лямбды — [&]
116 Объявляет — auto AddPoint = [&](int32, const FVector3d& Point) { Points.Add(FRenderablePoint(Point, Settings->PointColor, Settings->PointSize, Settings->DepthBias)); };
121 Вызывает EnumerateTriangleSelectionElements(Selection, SourceMesh, AddPoint, AddSegmentNone, AddTriangleNone, ApplyTransform, bIgnored)
```

<a id="sym-672833"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60b02::__anon8b4ab1f60c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 117 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60b02::__anon8b4ab1f60c02(int32, const FVector3d& Point)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [&]
118 Вызывает Points.Add(FRenderablePoint(Point, Settings->PointColor, Settings->PointSize, Settings->DepthBias))
```

<a id="sym-672834"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 131 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60d02(int32, TArray<FRenderableLine>& Lines)
```

Лямбда AST · строки 131–138

```
130 Захват лямбды — [&]
132 Объявляет — auto AddSegment = [&](int32, const FSegment3d& Segment) { Lines.Add(FRenderableLine(Segment.StartPoint(), Segment.EndPoint(), Settings->LineColor, Settings->LineThickness, Settings->DepthBias)); };
137 Вызывает EnumerateTriangleSelectionElements(Selection, SourceMesh, AddPointNone, AddSegment, AddTriangleNone, ApplyTransform, bIgnored)
```

<a id="sym-672835"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60d02::__anon8b4ab1f60e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 133 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60d02::__anon8b4ab1f60e02(int32, const FSegment3d& Segment)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [&]
134 Вызывает Lines.Add(FRenderableLine(Segment.StartPoint(), Segment.EndPoint(), Settings->LineColor, Settings->LineThickness, Settings->DepthBias))
```

<a id="sym-672836"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 147 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60f02(int32, TArray<FRenderableTriangle>& Triangles)
```

Лямбда AST · строки 147–158

```
146 Захват лямбды — [&]
148 Объявляет — auto AddTriangle = [&](int32, const FTriangle3d& Triangle) { FVector3d Normal = Triangle.Normal(); FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, Settings->FaceColor); FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, Settings->FaceColor); FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, Settings->FaceColor); Triangles.Add(FRenderableTriangle(Settings->GetFaceMaterial(), A, B, C)); };
157 Вызывает EnumerateTriangleSelectionElements(Selection, SourceMesh, AddPointNone, AddSegmentNone, AddTriangle, ApplyTransform, false)
```

<a id="sym-672837"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60f02::__anon8b4ab1f61002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 149 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f60f02::__anon8b4ab1f61002(int32, const FTriangle3d& Triangle)
```

Лямбда AST · строки 149–155

```
148 Захват лямбды — [&]
150 Объявляет — FVector3d Normal = Triangle.Normal();
151 Объявляет — FRenderableTriangleVertex A(Triangle.V[0], FVector2D(0,0), Normal, Settings->FaceColor);
152 Объявляет — FRenderableTriangleVertex B(Triangle.V[1], FVector2D(1,0), Normal, Settings->FaceColor);
153 Объявляет — FRenderableTriangleVertex C(Triangle.V[2], FVector2D(1,1), Normal, Settings->FaceColor);
154 Вызывает Triangles.Add(FRenderableTriangle(Settings->GetFaceMaterial(), A, B, C))
```

<a id="sym-672838"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f61102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 173 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f61102(int32, TArray<FRenderablePoint>& Points)
```

Лямбда AST · строки 173–180

```
172 Захват лямбды — [&]
174 Объявляет — auto AddPoint = [&](int32, const FVector3d& Point) { Points.Add(FRenderablePoint(Point, Settings->LineColor, Settings->PointSize, Settings->DepthBias)); };
179 Вызывает EnumerateTriangleSelectionElements(*TriangleVertexSelection, SourceMesh, AddPoint, AddSegmentNone, AddTriangleNone, ApplyTransform, bIgnored)
```

<a id="sym-672839"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f61102::__anon8b4ab1f61202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 175 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f61102::__anon8b4ab1f61202(int32, const FVector3d& Point)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [&]
176 Вызывает Points.Add(FRenderablePoint(Point, Settings->LineColor, Settings->PointSize, Settings->DepthBias))
```

<a id="sym-672840"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f61302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 194 · function

```
UE::Geometry::InitializeGeometrySelectionVisualization::__anon8b4ab1f61302(int32 Eid, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 194–201

```
194 Захват лямбды — [&]
195 Если (BorderEdges.Contains(Eid))
197   Объявляет — FVector A, B;
198   Вызывает SourceMesh.GetEdgeV(Eid, A, B)
199   Вызывает LinesOut.Add(FRenderableLine(A, B, Settings->TriangleROIBorderColor, Settings->LineThickness, Settings->DepthBias))
```

<a id="sym-672841"></a>

## UE::Geometry::UpdateGeometrySelectionVisualization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 209 · function

```
void UE::Geometry::UpdateGeometrySelectionVisualization(UPreviewGeometry * PreviewGeom,UGeometrySelectionVisualizationProperties * Settings)
```

Границы Ctags · строки 209–282

```
213 Если (Settings->bVisualizationDirty)
217   Если (Settings->SelectionElementType == EGeometrySelectionElementType::Vertex)
219     Вызывает PreviewGeom->UpdatePointSet(TEXT("VertexSelection"), [Settings](TObjectPtr<UPointSetComponent> PointSet) { PointSet->SetVisibility(Settings->ShowVertexSelectionPointSet()); PointSet->SetAllPointsColor(Settings->PointColor); PointSet->SetAllPointsSize(Settings->PointSize); PointSet->SetAllPointsDepthBias(Settings->DepthBias); PointSet->SetPointMaterial(Settings->GetPointMaterial()); })
230   Если (Settings->SelectionElementType == EGeometrySelectionElementType::Edge)
232     Вызывает PreviewGeom->UpdateLineSet(TEXT("EdgeSelection"), [Settings](TObjectPtr<ULineSetComponent> LineSet) { LineSet->SetVisibility(Settings->ShowEdgeSelectionLineSet()); LineSet->SetAllLinesColor(Settings->LineColor); LineSet->SetAllLinesThickness(Settings->LineThickness); LineSet->SetAllLinesDepthBias(Settings->DepthBias); LineSet->SetLineMaterial(Settings->GetLineMaterial()); })
243   Если (Settings->SelectionElementType == EGeometrySelectionElementType::Face)
245     Вызывает PreviewGeom->UpdateTriangleSet(TEXT("FaceSelection"), [Settings](TObjectPtr<UTriangleSetComponent> TriangleSet) { TriangleSet->SetVisibility(Settings->ShowFaceSelectionTriangleSet()); TriangleSet->SetAllTrianglesColor(Settings->FaceColor); TriangleSet->SetAllTrianglesMaterial(Settings->GetFaceMaterial()); })
254   Если (Settings->bEnableShowEdgeSelectionVertices)
256     Вызывает PreviewGeom->UpdatePointSet(TEXT("EdgeSelectionVertices"), [Settings](TObjectPtr<UPointSetComponent> PointSet) { PointSet->SetVisibility(Settings->ShowEdgeSelectionVerticesPointSet()); PointSet->SetAllPointsColor(Settings->LineColor); // line color is intentional here PointSet->SetAllPointsSize(Settings->PointSize); PointSet->SetAllPointsDepthBias(Settings->DepthBias); PointSet->SetPointMaterial(Settings->GetPointMaterial()); })
267   Если (Settings->bEnableShowTriangleROIBorder)
269     Вызывает PreviewGeom->UpdateLineSet(TEXT("TriangleROIBorder"), [Settings](TObjectPtr<ULineSetComponent> LineSet) { LineSet->SetVisibility(Settings->ShowTriangleROIBorderLineSet()); LineSet->SetAllLinesColor(Settings->TriangleROIBorderColor); LineSet->SetAllLinesThickness(Settings->LineThickness); LineSet->SetAllLinesDepthBias(Settings->DepthBias); LineSet->SetLineMaterial(Settings->GetLineMaterial()); })
280   Записывает в Settings->bVisualizationDirty значение false
```

<a id="sym-672842"></a>

## UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 220 · function

```
UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61402(TObjectPtr<UPointSetComponent> PointSet)
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — [Settings]
221 Вызывает PointSet->SetVisibility(Settings->ShowVertexSelectionPointSet())
222 Вызывает PointSet->SetAllPointsColor(Settings->PointColor)
223 Вызывает PointSet->SetAllPointsSize(Settings->PointSize)
224 Вызывает PointSet->SetAllPointsDepthBias(Settings->DepthBias)
225 Вызывает PointSet->SetPointMaterial(Settings->GetPointMaterial())
```

<a id="sym-672843"></a>

## UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 233 · function

```
UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61502(TObjectPtr<ULineSetComponent> LineSet)
```

Лямбда AST · строки 233–239

```
232 Захват лямбды — [Settings]
234 Вызывает LineSet->SetVisibility(Settings->ShowEdgeSelectionLineSet())
235 Вызывает LineSet->SetAllLinesColor(Settings->LineColor)
236 Вызывает LineSet->SetAllLinesThickness(Settings->LineThickness)
237 Вызывает LineSet->SetAllLinesDepthBias(Settings->DepthBias)
238 Вызывает LineSet->SetLineMaterial(Settings->GetLineMaterial())
```

<a id="sym-672844"></a>

## UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 246 · function

```
UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61602(TObjectPtr<UTriangleSetComponent> TriangleSet)
```

Лямбда AST · строки 246–250

```
245 Захват лямбды — [Settings]
247 Вызывает TriangleSet->SetVisibility(Settings->ShowFaceSelectionTriangleSet())
248 Вызывает TriangleSet->SetAllTrianglesColor(Settings->FaceColor)
249 Вызывает TriangleSet->SetAllTrianglesMaterial(Settings->GetFaceMaterial())
```

<a id="sym-672845"></a>

## UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 257 · function

```
UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61702(TObjectPtr<UPointSetComponent> PointSet)
```

Лямбда AST · строки 257–263

```
256 Захват лямбды — [Settings]
258 Вызывает PointSet->SetVisibility(Settings->ShowEdgeSelectionVerticesPointSet())
259 Вызывает PointSet->SetAllPointsColor(Settings->LineColor)
260 Вызывает PointSet->SetAllPointsSize(Settings->PointSize)
261 Вызывает PointSet->SetAllPointsDepthBias(Settings->DepthBias)
262 Вызывает PointSet->SetPointMaterial(Settings->GetPointMaterial())
```

<a id="sym-672846"></a>

## UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 270 · function

```
UE::Geometry::UpdateGeometrySelectionVisualization::__anon8b4ab1f61802(TObjectPtr<ULineSetComponent> LineSet)
```

Лямбда AST · строки 270–276

```
269 Захват лямбды — [Settings]
271 Вызывает LineSet->SetVisibility(Settings->ShowTriangleROIBorderLineSet())
272 Вызывает LineSet->SetAllLinesColor(Settings->TriangleROIBorderColor)
273 Вызывает LineSet->SetAllLinesThickness(Settings->LineThickness)
274 Вызывает LineSet->SetAllLinesDepthBias(Settings->DepthBias)
275 Вызывает LineSet->SetLineMaterial(Settings->GetLineMaterial())
```

<a id="sym-672847"></a>

## UE::Geometry::ComputeBoundsFromTriangleROI

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 284 · function

```
FAxisAlignedBox3d UE::Geometry::ComputeBoundsFromTriangleROI(const FDynamicMesh3 & Mesh,const TArray<int32> & TriangleROI,const FTransform3d * Transform)
```

Границы Ctags · строки 284–292

```
289 Объявляет — TArray<int32> VertexROI;
290 Вызывает UE::Geometry::TriangleToVertexIDs(&Mesh, TriangleROI, VertexROI)
291 Возвращает ComputeBoundsFromVertexROI(Mesh, VertexROI, Transform)
```

<a id="sym-672848"></a>

## UE::Geometry::ComputeBoundsFromVertexROI

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 294 · function

```
FAxisAlignedBox3d UE::Geometry::ComputeBoundsFromVertexROI(const FDynamicMesh3 & Mesh,const TArray<int32> & VertexROI,const FTransform3d * Transform)
```

Границы Ctags · строки 294–304

```
299 Если (Transform)
301   Возвращает FAxisAlignedBox3d::MakeBoundsFromIndices(VertexROI, [&Mesh, Transform](int32 Index) { return Transform->TransformPosition(Mesh.GetVertex(Index)); })
303 Возвращает FAxisAlignedBox3d::MakeBoundsFromIndices(VertexROI, [&Mesh](int32 Index) { return Mesh.GetVertex(Index); })
```

<a id="sym-672849"></a>

## UE::Geometry::ComputeBoundsFromVertexROI::__anon8b4ab1f61902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 301 · function

```
UE::Geometry::ComputeBoundsFromVertexROI::__anon8b4ab1f61902(int32 Index)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [&Mesh, Transform]
301 Возвращает Transform->TransformPosition(Mesh.GetVertex(Index))
```

<a id="sym-672850"></a>

## UE::Geometry::ComputeBoundsFromVertexROI::__anon8b4ab1f61a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GeometrySelectionVisualization.cpp, строка 303 · function

```
UE::Geometry::ComputeBoundsFromVertexROI::__anon8b4ab1f61a02(int32 Index)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [&Mesh]
303 Возвращает Mesh.GetVertex(Index)
```

<a id="sym-672851"></a>

## FGroupTopologyUtils::AddNewEdgeLoopEdgesFromCorner

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 10 · function

```
void FGroupTopologyUtils::AddNewEdgeLoopEdgesFromCorner(int32 EdgeID,int32 CornerID,TSet<int32> & EdgeSet) const
```

AST · строки 10–34

```
12 Объявляет — int32 LastCornerID = CornerID;
13 Объявляет — int32 LastEdgeID = EdgeID;
14 Цикл с условием — while (true)
16   Объявляет — int32 NextEid;
17   Если (!GetNextEdgeLoopEdge(LastEdgeID, LastCornerID, NextEid))
19     Выходит из ближайшего цикла или switch — break;
21   Если (EdgeSet.Contains(NextEid))
23     Выходит из ближайшего цикла или switch — break;
26   Вызывает EdgeSet.Add(NextEid)
28   Записывает в LastEdgeID значение NextEid
29   Объявляет — const FGroupTopology::FGroupEdge& LastEdge = GroupTopology->Edges[LastEdgeID];
30   Записывает в LastCornerID значение LastEdge.EndpointCorners[0] == LastCornerID ? LastEdge.EndpointCorners[1] : LastEdge.EndpointCorners[0]
32   Вызывает ensure(LastCornerID != IndexConstants::InvalidID)
```

<a id="sym-672852"></a>

## FGroupTopologyUtils::GetNextEdgeLoopEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 36 · function

```
bool FGroupTopologyUtils::GetNextEdgeLoopEdge(int32 IncomingEdgeID,int32 CornerID,int32 & NextEdgeIDOut) const
```

AST · строки 36–91

```
42 Записывает в NextEdgeIDOut значение IndexConstants::InvalidID
43 Объявляет — const FGroupTopology::FCorner& CurrentCorner = GroupTopology->Corners[CornerID];
45 Если (CurrentCorner.NeighbourGroupIDs.Num() != 4)
47   Возвращает false
54 Если (GroupTopology->GetMesh()->IsBoundaryVertex(GroupTopology->GetCornerVertexID(CornerID)))
56   Возвращает false
59 Объявляет — const FGroupTopology::FGroupEdge& IncomingEdge = GroupTopology->Edges[IncomingEdgeID];
64 Перебор — for (int32 Gid : CurrentCorner.NeighbourGroupIDs)
66   Если (Gid == IncomingEdge.Groups[0] || Gid == IncomingEdge.Groups[1])
68     Переходит к следующей итерации — continue;
72   Объявляет — const FGroupTopology::FGroup* Group = GroupTopology->FindGroupByID(Gid);
73   Перебор — for (const FGroupTopology::FGroupBoundary& Boundary : Group->Boundaries)
75     Перебор — for (int32 Eid : Boundary.GroupEdges)
77       Объявляет — const FGroupTopology::FGroupEdge& CandidateEdge = GroupTopology->Edges[Eid];
80       Если ((CandidateEdge.EndpointCorners[0] == CornerID || CandidateEdge.EndpointCorners[1] == CornerID) && CandidateEdge.Groups[0] != IncomingEdge.Groups[0] && CandidateEdge.Groups[0] != IncomingEdge.Groups[1] && CandidateEdge.Groups[1] != IncomingEdge.Groups[0] && CandidateEdge.Groups[1] != IncomingEdge.Groups[1])
84         Записывает в NextEdgeIDOut значение Eid
85         Возвращает true
90 Возвращает false
```

<a id="sym-672853"></a>

## FGroupTopologyUtils::AddNewBoundaryLoopEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 93 · function

```
void FGroupTopologyUtils::AddNewBoundaryLoopEdges(int32 StartEdgeID,int32 ForwardCornerID,TSet<int32> & EdgeSet) const
```

AST · строки 93–122

```
95 Если (!GroupTopology->IsBoundaryEdge(StartEdgeID))
97   Завершает вызов без значения
100 Объявляет — int32 LastCornerID = ForwardCornerID;
101 Объявляет — int32 LastEdgeID = StartEdgeID;
102 Цикл с условием — while (true)
104   Объявляет — int32 NextEid;
105   Если (!GetNextBoundaryLoopEdge(LastEdgeID, LastCornerID, NextEid))
107     Выходит из ближайшего цикла или switch — break;
109   Если (EdgeSet.Contains(NextEid))
111     Выходит из ближайшего цикла или switch — break;
114   Вызывает EdgeSet.Add(NextEid)
116   Записывает в LastEdgeID значение NextEid
117   Объявляет — const FGroupTopology::FGroupEdge& LastEdge = GroupTopology->Edges[LastEdgeID];
118   Записывает в LastCornerID значение LastEdge.EndpointCorners[0] == LastCornerID ? LastEdge.EndpointCorners[1] : LastEdge.EndpointCorners[0]
120   Вызывает ensure(LastCornerID != IndexConstants::InvalidID)
```

<a id="sym-672854"></a>

## FGroupTopologyUtils::GetNextBoundaryLoopEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 124 · function

```
bool FGroupTopologyUtils::GetNextBoundaryLoopEdge(int32 IncomingEdgeID,int32 CornerID,int32 & NextEdgeIDOut) const
```

AST · строки 124–159

```
126 Записывает в NextEdgeIDOut значение IndexConstants::InvalidID
128 Если (!GroupTopology->IsBoundaryEdge(IncomingEdgeID))
130   Возвращает false
133 Объявляет — TArray<int32> IncidentEdges;
134 Вызывает GroupTopology->FindCornerNbrEdges(CornerID, IncidentEdges)
136 Перебор — for (int32 GroupEdgeID : IncidentEdges)
138   Если (GroupTopology->IsBoundaryEdge(GroupEdgeID))
140     Если (GroupEdgeID == IncomingEdgeID)
142       Переходит к следующей итерации — continue;
144     Иначе
144       Если (NextEdgeIDOut == IndexConstants::InvalidID)
147         Записывает в NextEdgeIDOut значение GroupEdgeID
149       Иначе
152         Записывает в NextEdgeIDOut значение IndexConstants::InvalidID
153         Возвращает false
158 Возвращает ensure(NextEdgeIDOut != IndexConstants::InvalidID)
```

<a id="sym-672855"></a>

## FGroupTopologyUtils::AddNewEdgeRingEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 161 · function

```
void FGroupTopologyUtils::AddNewEdgeRingEdges(int32 StartEdgeID,int32 ForwardGroupID,TSet<int32> & EdgeSet) const
```

AST · строки 161–188

```
163 Объявляет — int32 CurrentEdgeID = StartEdgeID;
164 Объявляет — int32 CurrentForwardGroupID = ForwardGroupID;
165 Цикл с условием — while (true)
167   Если (CurrentForwardGroupID == IndexConstants::InvalidID)
169     Выходит из ближайшего цикла или switch — break;
172   Объявляет — int32 NextEdgeID;
173   Если (!GetQuadOppositeEdge(CurrentEdgeID, CurrentForwardGroupID, NextEdgeID))
175     Выходит из ближайшего цикла или switch — break;
177   Если (EdgeSet.Contains(NextEdgeID))
179     Выходит из ближайшего цикла или switch — break;
182   Вызывает EdgeSet.Add(NextEdgeID)
184   Записывает в CurrentEdgeID значение NextEdgeID
185   Объявляет — const FGroupTopology::FGroupEdge& Edge = GroupTopology->Edges[CurrentEdgeID];
186   Записывает в CurrentForwardGroupID значение (Edge.Groups[0] == CurrentForwardGroupID) ? Edge.Groups[1] : Edge.Groups[0]
```

<a id="sym-672856"></a>

## FGroupTopologyUtils::GetQuadOppositeEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 190 · function

```
bool FGroupTopologyUtils::GetQuadOppositeEdge(int32 EdgeIDIn,int32 GroupID,int32 & OppositeEdgeIDOut) const
```

AST · строки 190–215

```
192 Объявляет — const FGroupTopology::FGroup* Group = GroupTopology->FindGroupByID(GroupID);
193 Если (!ensure(Group))
195   Возвращает false
199 Цикл — for (int32 i = 0; i < Group->Boundaries.Num(); ++i)
201   Объявляет — const FGroupTopology::FGroupBoundary& Boundary = Group->Boundaries[i];
202   Объявляет — int32 EdgeIndex = Boundary.GroupEdges.IndexOfByKey(EdgeIDIn);
203   Если (EdgeIndex != INDEX_NONE)
205     Если (Boundary.GroupEdges.Num() != 4)
207       Возвращает false
210     Записывает в OppositeEdgeIDOut значение Boundary.GroupEdges[(EdgeIndex + 2) % 4]
211     Возвращает true
214 Возвращает ensure(false)
```

<a id="sym-672857"></a>

## FGroupTopologyUtils::GetEdgeEndpointCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 218 · function

```
FIndex2i FGroupTopologyUtils::GetEdgeEndpointCorners(int EdgeID) const
```

AST · строки 218–221

```
220 Возвращает GroupTopology->Edges[EdgeID].EndpointCorners
```

<a id="sym-672858"></a>

## FGroupTopologyUtils::GetEdgeGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 223 · function

```
FIndex2i FGroupTopologyUtils::GetEdgeGroups(int EdgeID) const
```

AST · строки 223–226

```
225 Возвращает GroupTopology->Edges[EdgeID].Groups
```

<a id="sym-672859"></a>

## FGroupTopologySelector::ExpandSelectionByEdgeLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 231 · function

```
bool FGroupTopologySelector::ExpandSelectionByEdgeLoops(FGroupTopologySelection & Selection)
```

AST · строки 231–251

```
233 Объявляет — TSet<int32>& EdgeSet = Selection.SelectedEdgeIDs;
234 Объявляет — int32 OriginalNumEdges = Selection.SelectedEdgeIDs.Num();
235 Объявляет — TSet<int32> ExpandedEdgeSet = EdgeSet;
236 Перебор — for (int32 Eid : Selection.SelectedEdgeIDs)
238   Объявляет — const FIndex2i EndpointCorners = GroupTopologyUtils.GetEdgeEndpointCorners(Eid);
239   Если (EndpointCorners[0] == IndexConstants::InvalidID)
241     Переходит к следующей итерации — continue;
245   Вызывает GroupTopologyUtils.AddNewEdgeLoopEdgesFromCorner(Eid, EndpointCorners[0], ExpandedEdgeSet)
246   Вызывает GroupTopologyUtils.AddNewEdgeLoopEdgesFromCorner(Eid, EndpointCorners[1], ExpandedEdgeSet)
248 Записывает в EdgeSet значение MoveTemp(ExpandedEdgeSet)
250 Возвращает EdgeSet.Num() > OriginalNumEdges
```

<a id="sym-672860"></a>

## FGroupTopologySelector::ExpandSelectionByBoundaryLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 253 · function

```
bool FGroupTopologySelector::ExpandSelectionByBoundaryLoops(FGroupTopologySelection & Selection)
```

AST · строки 253–278

```
255 Объявляет — TSet<int32>& EdgeSet = Selection.SelectedEdgeIDs;
256 Объявляет — int32 OriginalNumEdges = Selection.SelectedEdgeIDs.Num();
257 Объявляет — TSet<int32> ExpandedEdgeSet = EdgeSet;
258 Перебор — for (int32 Eid : Selection.SelectedEdgeIDs)
260   Если (!GroupTopologyUtils.GroupTopology->IsBoundaryEdge(Eid))
262     Переходит к следующей итерации — continue;
265   Объявляет — const FIndex2i EndpointCorners = GroupTopologyUtils.GetEdgeEndpointCorners(Eid);
266   Если (EndpointCorners[0] == IndexConstants::InvalidID)
268     Переходит к следующей итерации — continue;
272   Вызывает GroupTopologyUtils.AddNewBoundaryLoopEdges(Eid, EndpointCorners[0], ExpandedEdgeSet)
273   Вызывает GroupTopologyUtils.AddNewBoundaryLoopEdges(Eid, EndpointCorners[1], ExpandedEdgeSet)
275 Записывает в EdgeSet значение MoveTemp(ExpandedEdgeSet)
277 Возвращает EdgeSet.Num() > OriginalNumEdges
```

<a id="sym-672861"></a>

## FGroupTopologySelector::ExpandSelectionByEdgeRings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 280 · function

```
bool FGroupTopologySelector::ExpandSelectionByEdgeRings(FGroupTopologySelection & Selection)
```

AST · строки 280–302

```
282 Объявляет — TSet<int32>& EdgeSet = Selection.SelectedEdgeIDs;
283 Объявляет — int32 OriginalNumEdges = Selection.SelectedEdgeIDs.Num();
284 Объявляет — TSet<int32> ExpandedEdgeSet = EdgeSet;
285 Перебор — for (int32 Eid : Selection.SelectedEdgeIDs)
287   Объявляет — const FIndex2i EdgeGroups = GroupTopologyUtils.GetEdgeGroups(Eid);
290   Если (EdgeGroups[0] != IndexConstants::InvalidID)
292     Вызывает GroupTopologyUtils.AddNewEdgeRingEdges(Eid, EdgeGroups[0], ExpandedEdgeSet)
294   Если (EdgeGroups[0] != IndexConstants::InvalidID)
296     Вызывает GroupTopologyUtils.AddNewEdgeRingEdges(Eid, EdgeGroups[1], ExpandedEdgeSet)
299 Записывает в EdgeSet значение MoveTemp(ExpandedEdgeSet)
301 Возвращает EdgeSet.Num() > OriginalNumEdges
```

<a id="sym-672862"></a>

## FGroupTopologySelector::FGroupTopologySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 304 · function

```
FGroupTopologySelector::FGroupTopologySelector(const FDynamicMesh3 * Mesh,const FGroupTopology * Topology)
```

AST · строки 304–308

```
304 Инициализирует — : FMeshTopologySelector()
307 Вызывает Initialize(Mesh, Topology)
```

<a id="sym-672863"></a>

## FGroupTopologySelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 310 · function

```
void FGroupTopologySelector::Initialize(const FDynamicMesh3 * MeshIn,const FGroupTopology * TopologyIn)
```

AST · строки 310–317

```
312 Записывает в Mesh значение MeshIn
313 Записывает в TopologyProvider значение MakeUnique<FGroupTopologyProvider>(TopologyIn)
314 Записывает в GroupTopologyUtils.GroupTopology значение TopologyIn
315 Записывает в bGeometryInitialized значение false
316 Записывает в bGeometryUpToDate значение false
```

<a id="sym-672864"></a>

## FGroupTopologySelector::DrawSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 320 · function

```
void FGroupTopologySelector::DrawSelection(const FGroupTopologySelection & Selection,FToolDataVisualizer * Renderer,const FViewCameraState * CameraState,ECornerDrawStyle CornerDrawStyle)
```

AST · строки 320–393

```
322 Объявляет — FLinearColor UseColor = Renderer->LineColor;
323 Объявляет — float LineWidth = Renderer->LineThickness;
325 Если (CornerDrawStyle == ECornerDrawStyle::Point)
327   Перебор — for (int CornerID : Selection.SelectedCornerIDs)
329     Объявляет — int VertexID = TopologyProvider->GetCornerVertexID(CornerID);
330     Объявляет — FVector Position = (FVector)Mesh->GetVertex(VertexID);
332     Вызывает Renderer->DrawPoint(Position, Renderer->PointColor, Renderer->PointSize, false)
335 Иначе
337   Перебор — for (int CornerID : Selection.SelectedCornerIDs)
339     Объявляет — int VertexID = TopologyProvider->GetCornerVertexID(CornerID);
340     Объявляет — FVector Position = (FVector)Mesh->GetVertex(VertexID);
341     Объявляет — FVector WorldPosition = Renderer->TransformP(Position);
345     Объявляет — float Radius = (CameraState->bIsOrthographic) ? CameraState->OrthoWorldCoordinateWidth * 0.5 / 90.0 : (float)ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(*CameraState, (FVector3d)WorldPosition, 0.5);
347     Вызывает Renderer->DrawViewFacingCircle(Position, Radius, 16, UseColor, LineWidth, false)
352 Перебор — for (int EdgeID : Selection.SelectedEdgeIDs)
354   Объявляет — const TArray<int>& Vertices = TopologyProvider->GetGroupEdgeVertices(EdgeID);
355   Объявляет — int NV = Vertices.Num() - 1;
358   Объявляет — FVector A = (FVector)Mesh->GetVertex(Vertices[0]);
359   Если (CameraState->bIsOrthographic)
361     Вызывает Renderer->DrawPoint(A, UseColor, 10, false)
363   Цикл — for (int k = 0; k < NV; ++k)
365     Объявляет — FVector B = (FVector)Mesh->GetVertex(Vertices[k + 1]);
366     Вызывает Renderer->DrawLine(A, B, UseColor, LineWidth, false)
367     Записывает в A значение B
369   Если (CameraState->bIsOrthographic)
371     Вызывает Renderer->DrawPoint(A, UseColor, LineWidth, false)
377 Если (CameraState->bIsOrthographic && Selection.SelectedGroupIDs.Num() > 0)
379   Вызывает TopologyProvider->ForGroupSetEdges(Selection.SelectedGroupIDs, [&UseColor, LineWidth, Renderer, this](int EdgeID) { const TArray<int>& Vertices = TopologyProvider->GetGroupEdgeVertices(EdgeID); int NV = Vertices.Num() - 1; FVector A = (FVector)Mesh->GetVertex(Vertices[0]); for (int k = 0; k < NV; ++k) { FVector B = (FVector)Mesh->GetVertex(Vertices[k + 1]); Renderer->DrawLine(A, B, UseColor, LineWidth, false); A = B; } })
```

<a id="sym-672865"></a>

## FGroupTopologySelector::DrawSelection::__anona4e3285d0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/GroupTopologySelector.cpp, строка 381 · function

```
FGroupTopologySelector::DrawSelection::__anona4e3285d0102(int EdgeID)
```

Лямбда AST · строки 381–391

```
380 Захват лямбды — [&UseColor, LineWidth, Renderer, this]
382 Объявляет — const TArray<int>& Vertices = TopologyProvider->GetGroupEdgeVertices(EdgeID);
383 Объявляет — int NV = Vertices.Num() - 1;
384 Объявляет — FVector A = (FVector)Mesh->GetVertex(Vertices[0]);
385 Цикл — for (int k = 0; k < NV; ++k)
387   Объявляет — FVector B = (FVector)Mesh->GetVertex(Vertices[k + 1]);
388   Вызывает Renderer->DrawLine(A, B, UseColor, LineWidth, false)
389   Записывает в A значение B
```

<a id="sym-672866"></a>

## UMeshTopologySelectionMechanicProperties::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 22 · function

```
void UMeshTopologySelectionMechanicProperties::InvertSelection()
```

AST · строки 22–28

```
24 Если (Mechanic.IsValid())
26   Вызывает Mechanic->InvertSelection()
```

<a id="sym-672867"></a>

## UMeshTopologySelectionMechanicProperties::SelectAll

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 30 · function

```
void UMeshTopologySelectionMechanicProperties::SelectAll()
```

AST · строки 30–36

```
32 Если (Mechanic.IsValid())
34   Вызывает Mechanic->SelectAll()
```

<a id="sym-672868"></a>

## UMeshTopologySelectionMechanic::~UMeshTopologySelectionMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 38 · function

```
UMeshTopologySelectionMechanic::~UMeshTopologySelectionMechanic()
```

AST · строки 38–41

```
40 Вызывает checkf(PreviewGeometryActor == nullptr, TEXT("Shutdown() should be called before UMeshTopologySelectionMechanic is destroyed."))
```

<a id="sym-672869"></a>

## UMeshTopologySelectionMechanic::CreateProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 44 · function

```
UMeshTopologySelectionMechanicProperties * UMeshTopologySelectionMechanic::CreateProperties()
```

AST · строки 44–47

```
46 Возвращает NewObject<UMeshTopologySelectionMechanicProperties>(this)
```

<a id="sym-672870"></a>

## UMeshTopologySelectionMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 49 · function

```
void UMeshTopologySelectionMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 49–128

```
51 Вызывает UInteractionMechanic::Setup(ParentToolIn)
53 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>()
55 Вызывает HoverBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
56 Вызывает HoverBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
57 Вызывает HoverBehavior->Initialize(this)
58 Вызывает HoverBehavior->SetDefaultPriority(BasePriority)
59 Вызывает ParentToolIn->AddInputBehavior(HoverBehavior, this)
61 Записывает в MarqueeMechanic значение NewObject<URectangleMarqueeMechanic>()
62 Записывает в MarqueeMechanic->bUseExternalClickDragBehavior значение true
63 Вызывает MarqueeMechanic->Setup(ParentToolIn)
64 Вызывает MarqueeMechanic->OnDragRectangleStarted.AddUObject(this, &UMeshTopologySelectionMechanic::OnDragRectangleStarted)
65 Вызывает MarqueeMechanic->OnDragRectangleChanged.AddUObject(this, &UMeshTopologySelectionMechanic::OnDragRectangleChanged)
66 Вызывает MarqueeMechanic->OnDragRectangleFinished.AddUObject(this, &UMeshTopologySelectionMechanic::OnDragRectangleFinished)
67 Вызывает MarqueeMechanic->SetBasePriority(BasePriority.MakeLower())
70 Записывает в PolyLassoMechanic значение NewObject<UPolyLassoMarqueeMechanic>(this)
71 Вызывает PolyLassoMechanic->Setup(ParentToolIn)
72 Вызывает PolyLassoMechanic->SetIsEnabled(false)
73 Записывает в PolyLassoMechanic->SpacingTolerance значение 10.0f
74 Вызывает PolyLassoMechanic->OnDrawPolyLassoStarted.AddUObject(this, &UMeshTopologySelectionMechanic::OnPolyLassoStarted)
75 Вызывает PolyLassoMechanic->OnDrawPolyLassoChanged.AddUObject(this, &UMeshTopologySelectionMechanic::OnPolyLassoChanged)
76 Вызывает PolyLassoMechanic->OnDrawPolyLassoFinished.AddUObject(this, &UMeshTopologySelectionMechanic::OnPolyLassoFinished)
77 Вызывает PolyLassoMechanic->SetBasePriority(BasePriority.MakeLower())
79 Записывает в ClickOrDragBehavior значение NewObject<USingleClickOrDragInputBehavior>()
80 Вызывает ClickOrDragBehavior->Initialize(this, MarqueeMechanic)
81 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
82 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
83 Вызывает ClickOrDragBehavior->SetDefaultPriority(BasePriority)
84 Вызывает ParentTool->AddInputBehavior(ClickOrDragBehavior, this)
86 Записывает в Properties значение CreateProperties()
87 Вызывает Properties->Initialize(this)
88 Если (bAddSelectionFilterPropertiesToParentTool)
90   Вызывает AddToolPropertySource(Properties)
92 Вызывает Properties->WatchProperty(Properties->bSelectVertices, [this](bool bSelectVertices) { UpdateSelectorEnabled(); })
95 Вызывает Properties->WatchProperty(Properties->bSelectEdges, [this](bool bSelectVertices) { UpdateSelectorEnabled(); })
98 Вызывает Properties->WatchProperty(Properties->bSelectFaces, [this](bool bSelectFaces) { UpdateSelectorEnabled(); })
101 Вызывает Properties->WatchProperty(Properties->bSelectEdgeLoops, [this](bool bSelectEdgeLoops) { UpdateSelectorEnabled(); })
104 Вызывает Properties->WatchProperty(Properties->bSelectEdgeRings, [this](bool bSelectEdgeRings) { UpdateSelectorEnabled(); })
107 Вызывает Properties->WatchProperty(Properties->SelectionDragTool, [this](EMeshTopologySelectionMechanicDragTool DragTool) { UpdateSelectorEnabled(); })
112 Записывает в PolyEdgesRenderer.LineColor значение FLinearColor::Red
113 Записывает в PolyEdgesRenderer.LineThickness значение 2.0
114 Записывает в PolyEdgesRenderer.PointColor значение FLinearColor::Red
115 Записывает в PolyEdgesRenderer.PointSize значение 8.0f
116 Записывает в HilightRenderer.LineColor значение FLinearColor::Green
117 Записывает в HilightRenderer.LineThickness значение 4.0f
118 Записывает в HilightRenderer.PointColor значение FLinearColor::Green
119 Записывает в HilightRenderer.PointSize значение 10.0f
120 Записывает в SelectionRenderer.LineColor значение LinearColors::Gold3f()
121 Записывает в SelectionRenderer.LineThickness значение 4.0f
122 Записывает в SelectionRenderer.PointColor значение LinearColors::Gold3f()
123 Записывает в SelectionRenderer.PointSize значение 10.0f
125 Объявляет — float HighlightedFacePercentDepthOffset = 0.5f;
126 Записывает в HighlightedFaceMaterial значение ToolSetupUtil::GetSelectionMaterial(FLinearColor::Green, ParentToolIn->GetToolManager(), HighlightedFacePercentDepthOffset)
```

<a id="sym-672871"></a>

## UMeshTopologySelectionMechanic::Setup::__anon7be5003a0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 92 · function

```
UMeshTopologySelectionMechanic::Setup::__anon7be5003a0102(bool bSelectVertices)
```

Лямбда AST · строки 92–94

```
92 Захват лямбды — [this]
93 Вызывает UpdateSelectorEnabled()
```

<a id="sym-672872"></a>

## UMeshTopologySelectionMechanic::Setup::__anon7be5003a0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 95 · function

```
UMeshTopologySelectionMechanic::Setup::__anon7be5003a0202(bool bSelectVertices)
```

Лямбда AST · строки 95–97

```
95 Захват лямбды — [this]
96 Вызывает UpdateSelectorEnabled()
```

<a id="sym-672873"></a>

## UMeshTopologySelectionMechanic::Setup::__anon7be5003a0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 98 · function

```
UMeshTopologySelectionMechanic::Setup::__anon7be5003a0302(bool bSelectFaces)
```

Лямбда AST · строки 98–100

```
98 Захват лямбды — [this]
99 Вызывает UpdateSelectorEnabled()
```

<a id="sym-672874"></a>

## UMeshTopologySelectionMechanic::Setup::__anon7be5003a0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 101 · function

```
UMeshTopologySelectionMechanic::Setup::__anon7be5003a0402(bool bSelectEdgeLoops)
```

Лямбда AST · строки 101–103

```
101 Захват лямбды — [this]
102 Вызывает UpdateSelectorEnabled()
```

<a id="sym-672875"></a>

## UMeshTopologySelectionMechanic::Setup::__anon7be5003a0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 104 · function

```
UMeshTopologySelectionMechanic::Setup::__anon7be5003a0502(bool bSelectEdgeRings)
```

Лямбда AST · строки 104–106

```
104 Захват лямбды — [this]
105 Вызывает UpdateSelectorEnabled()
```

<a id="sym-672876"></a>

## UMeshTopologySelectionMechanic::Setup::__anon7be5003a0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 107 · function

```
UMeshTopologySelectionMechanic::Setup::__anon7be5003a0602(EMeshTopologySelectionMechanicDragTool DragTool)
```

Лямбда AST · строки 107–109

```
107 Захват лямбды — [this]
108 Вызывает UpdateSelectorEnabled()
```

<a id="sym-672877"></a>

## UMeshTopologySelectionMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 130 · function

```
void UMeshTopologySelectionMechanic::Shutdown()
```

AST · строки 130–138

```
132 Если (PreviewGeometryActor)
134   Вызывает PreviewGeometryActor->Destroy()
135   Записывает в PreviewGeometryActor значение nullptr
136   Записывает в DrawnTriangleSetComponent значение nullptr
```

<a id="sym-672878"></a>

## UMeshTopologySelectionMechanic::DisableBehaviors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 140 · function

```
void UMeshTopologySelectionMechanic::DisableBehaviors(UInteractiveTool * ParentToolIn)
```

AST · строки 140–147

```
142 Вызывает ParentToolIn->RemoveInputBehaviorsBySource(this)
143 Вызывает ParentToolIn->RemoveInputBehaviorsBySource(MarqueeMechanic)
144 Вызывает ParentToolIn->RemoveInputBehaviorsBySource(PolyLassoMechanic)
```

<a id="sym-672879"></a>

## UMeshTopologySelectionMechanic::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 149 · function

```
void UMeshTopologySelectionMechanic::SetIsEnabled(bool bBehaviorEnabledIn,bool bRenderTopologyIn)
```

AST · строки 149–154

```
151 Записывает в bIsEnabled значение bBehaviorEnabledIn
152 Записывает в bRenderTopology значение bRenderTopologyIn
153 Вызывает UpdateSelectorEnabled()
```

<a id="sym-672880"></a>

## UMeshTopologySelectionMechanic::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 156 · function

```
void UMeshTopologySelectionMechanic::SetTransform(const FTransform3d & InTargetTransform)
```

Выполняет присваивание TargetTransform из InTargetTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в TargetTransform значение InTargetTransform
```

<a id="sym-672881"></a>

## UMeshTopologySelectionMechanic::SetMarqueeSelectionUpdateType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 162 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UMeshTopologySelectionMechanic::SetMarqueeSelectionUpdateType(EMarqueeSelectionUpdateType InType)
```

AST · строки 162–177

```
164 Записывает в MarqueeSelectionUpdateType значение InType
165 Выбор ветви — switch (MarqueeSelectionUpdateType)
167   Ветка EMarqueeSelectionUpdateType::OnDrag
168     Вызывает SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType::OnDrag)
169     Выходит из ближайшего цикла или switch — break;
170   Ветка EMarqueeSelectionUpdateType::OnRelease
171     Вызывает SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType::OnRelease)
172     Выходит из ближайшего цикла или switch — break;
173   Ветка EMarqueeSelectionUpdateType::OnTickAndRelease
174     Вызывает SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType::OnTickAndRelease)
175     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-672882"></a>

## UMeshTopologySelectionMechanic::SetSelectionDragToolUpdateType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 180 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UMeshTopologySelectionMechanic::SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType InType)
```

Выполняет присваивание SelectionDragToolUpdateType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в SelectionDragToolUpdateType значение InType
```

<a id="sym-672883"></a>

## UMeshTopologySelectionMechanic::SetBasePriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 185 · function

```
void UMeshTopologySelectionMechanic::SetBasePriority(const FInputCapturePriority & Priority)
```

AST · строки 185–205

```
187 Записывает в BasePriority значение Priority
188 Если (ClickOrDragBehavior)
190   Вызывает ClickOrDragBehavior->SetDefaultPriority(Priority)
192 Если (HoverBehavior)
194   Вызывает HoverBehavior->SetDefaultPriority(Priority)
196 Объявляет — const FInputCapturePriority MarqueeAndLassoPriority = Priority.MakeLower();
197 Если (MarqueeMechanic)
199   Вызывает MarqueeMechanic->SetBasePriority(MarqueeAndLassoPriority)
201 Если (PolyLassoMechanic)
203   Вызывает PolyLassoMechanic->SetBasePriority(MarqueeAndLassoPriority)
```

<a id="sym-672884"></a>

## UMeshTopologySelectionMechanic::GetPriorityRange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 207 · function

```
TPair<FInputCapturePriority,FInputCapturePriority> UMeshTopologySelectionMechanic::GetPriorityRange() const
```

AST · строки 207–213

```
209 Объявляет — TPair<FInputCapturePriority, FInputCapturePriority> Result;
210 Записывает в Result.Key значение BasePriority
211 Записывает в Result.Value значение MarqueeMechanic->GetPriorityRange().Value
212 Возвращает Result
```

<a id="sym-672885"></a>

## UMeshTopologySelectionMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 215 · function

```
void UMeshTopologySelectionMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 215–274

```
218 Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
220 Если (bIsEnabled)
222   Вызывает MarqueeMechanic->Render(RenderAPI)
223   Вызывает PolyLassoMechanic->Render(RenderAPI)
226 Если (!bRenderTopology)
228   Завершает вызов без значения
231 Объявляет — FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
233 Объявляет — const FDynamicMesh3* TargetMesh = this->Mesh;
234 Объявляет — const FTransform Transform = static_cast<FTransform>(TargetTransform);
236 Объявляет — const FTopologyProvider* TopologyProvider = TopoSelector->GetTopologyProvider();
238 Вызывает PolyEdgesRenderer.BeginFrame(RenderAPI, RenderCameraState)
239 Вызывает PolyEdgesRenderer.SetTransform(Transform)
240 Если (bShowEdges)
242   Цикл — for (int EdgeID = 0; EdgeID < TopologyProvider->GetNumEdges(); ++EdgeID)
244     Объявляет — FVector3d A, B;
245     Перебор — for (int eid : TopologyProvider->GetGroupEdgeEdges(EdgeID))
247       Вызывает TargetMesh->GetEdgeV(eid, A, B)
248       Вызывает PolyEdgesRenderer.DrawLine(A, B)
252 Если (bShowSelectableCorners)
254   Цикл — for (int CornerID = 0; CornerID < TopologyProvider->GetNumCorners(); ++CornerID)
256     Объявляет — FVector3d A = TargetMesh->GetVertex(TopologyProvider->GetCornerVertexID(CornerID));
257     Вызывает PolyEdgesRenderer.DrawPoint(A)
260 Вызывает PolyEdgesRenderer.EndFrame()
262 Если (PersistentSelection.IsEmpty() == false)
264   Вызывает SelectionRenderer.BeginFrame(RenderAPI, RenderCameraState)
265   Вызывает SelectionRenderer.SetTransform(Transform)
266   Вызывает TopoSelector->DrawSelection(PersistentSelection, &SelectionRenderer, &RenderCameraState)
267   Вызывает SelectionRenderer.EndFrame()
270 Вызывает HilightRenderer.BeginFrame(RenderAPI, RenderCameraState)
271 Вызывает HilightRenderer.SetTransform(Transform)
272 Вызывает TopoSelector->DrawSelection(HilightSelection, &HilightRenderer, &RenderCameraState, FGroupTopologySelector::ECornerDrawStyle::Circle)
273 Вызывает HilightRenderer.EndFrame()
```

<a id="sym-672886"></a>

## UMeshTopologySelectionMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 276 · function

```
void UMeshTopologySelectionMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 276–285

```
278 Если (!bIsEnabled)
280   Завершает вызов без значения
283 Вызывает MarqueeMechanic->DrawHUD(Canvas, RenderAPI)
284 Вызывает PolyLassoMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-672887"></a>

## UMeshTopologySelectionMechanic::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 287 · function

```
void UMeshTopologySelectionMechanic::Tick(float DeltaTime)
```

AST · строки 287–296

```
289 Вызывает Super::Tick(DeltaTime)
291 Если (SelectionDragToolUpdateType == ESelectionDragToolUpdateType::OnTickAndRelease && PendingSelectionFunction)
293   Вызывает PendingSelectionFunction()
294   Вызывает PendingSelectionFunction.Reset()
```

<a id="sym-672888"></a>

## UMeshTopologySelectionMechanic::ClearHighlight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 298 · function

```
void UMeshTopologySelectionMechanic::ClearHighlight()
```

AST · строки 298–305

```
300 Вызывает checkf(DrawnTriangleSetComponent != nullptr, TEXT("Initialize() not called on UMeshTopologySelectionMechanic."))
302 Вызывает HilightSelection.Clear()
303 Вызывает DrawnTriangleSetComponent->Clear()
304 Вызывает CurrentlyHighlightedGroups.Empty()
```

<a id="sym-672889"></a>

## UMeshTopologySelectionMechanic::NotifyMeshChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 308 · function

```
void UMeshTopologySelectionMechanic::NotifyMeshChanged(bool bTopologyModified)
```

AST · строки 308–318

```
310 Вызывает ClearHighlight()
311 Вызывает TopoSelector->Invalidate(true, bTopologyModified)
312 Если (bTopologyModified)
314   Вызывает PersistentSelection.Clear()
315   Операция — SelectionTimestamp++
316   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-672890"></a>

## UMeshTopologySelectionMechanic::TopologyHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 321 · function

```
bool UMeshTopologySelectionMechanic::TopologyHitTest(const FRay & WorldRay,FHitResult & OutHit,bool bUseOrthoSettings)
```

AST · строки 321–325

```
323 Объявляет — FGroupTopologySelection Selection;
324 Возвращает TopologyHitTest(WorldRay, OutHit, Selection, bUseOrthoSettings)
```

<a id="sym-672891"></a>

## UMeshTopologySelectionMechanic::TopologyHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 327 · function

```
bool UMeshTopologySelectionMechanic::TopologyHitTest(const FRay & WorldRay,FHitResult & OutHit,FGroupTopologySelection & OutSelection,bool bUseOrthoSettings)
```

AST · строки 327–380

```
332 Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
334 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
336 Объявляет — FVector3d LocalPosition, LocalNormal;
337 Объявляет — int32 EdgeSegmentId;
338 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings(bUseOrthoSettings);
339 Если (TopoSelector->FindSelectedElement(TopoSelectorSettings, LocalRay, OutSelection, LocalPosition, LocalNormal, &EdgeSegmentId) == false)
341   Возвращает false
344 Если (OutSelection.SelectedCornerIDs.Num() > 0)
346   Записывает в OutHit.FaceIndex значение OutSelection.GetASelectedCornerID()
347   Записывает в OutHit.Distance значение LocalRay.GetParameter(LocalPosition)
348   Записывает в OutHit.ImpactPoint значение (FVector)TargetTransform.TransformPosition(LocalRay.PointAt(OutHit.Distance))
350 Иначе
350   Если (OutSelection.SelectedEdgeIDs.Num() > 0)
352     Записывает в OutHit.FaceIndex значение OutSelection.GetASelectedEdgeID()
353     Записывает в OutHit.Distance значение LocalRay.GetParameter(LocalPosition)
354     Записывает в OutHit.ImpactPoint значение (FVector)TargetTransform.TransformPosition(LocalRay.PointAt(OutHit.Distance))
355     Записывает в OutHit.Item значение EdgeSegmentId
357   Иначе
359     Объявляет — FDynamicMeshAABBTree3* Spatial = GetSpatialFunc();
360     Объявляет — int HitTID = Spatial->FindNearestHitTriangle(LocalRay);
361     Если (HitTID != IndexConstants::InvalidID)
363       Объявляет — FTriangle3d Triangle;
364       Вызывает Spatial->GetMesh()->GetTriVertices(HitTID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
365       Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
366       Если (Query.Find())
368         Записывает в OutHit.FaceIndex значение HitTID
369         Записывает в OutHit.Distance значение (float)Query.RayParameter
370         Записывает в OutHit.Normal значение (FVector)TargetTransform.TransformVectorNoScale(Spatial->GetMesh()->GetTriNormal(HitTID))
371         Записывает в OutHit.ImpactPoint значение (FVector)TargetTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
373       Иначе
375         Возвращает false
379 Возвращает true
```

<a id="sym-672892"></a>

## UMeshTopologySelectionMechanic::HandleRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 382 · function

```
void UMeshTopologySelectionMechanic::HandleRectangleChanged(const FCameraRectangle & InRectangle)
```

AST · строки 382–427

```
384 Если (!bIsEnabled)
386   Завершает вызов без значения
389 Объявляет — FGroupTopologySelection RectangleSelection;
391 Вызывает TopoSelector->FindSelectedElement(PreDragTopoSelectorSettings, InRectangle, TargetTransform, RectangleSelection, &TriIsOccludedCache)
394 Если (ShouldAddToSelectionFunc())
396   Записывает в PersistentSelection значение PreDragPersistentSelection
397   Если (ShouldRemoveFromSelectionFunc())
399     Вызывает PersistentSelection.Toggle(RectangleSelection)
401   Иначе
403     Вызывает PersistentSelection.Append(RectangleSelection)
406 Иначе
406   Если (ShouldRemoveFromSelectionFunc())
408     Записывает в PersistentSelection значение PreDragPersistentSelection
409     Вызывает PersistentSelection.Remove(RectangleSelection)
411   Иначе
414     Записывает в PersistentSelection значение RectangleSelection
421 Если ((!PersistentSelection.SelectedGroupIDs.IsEmpty() || !LastUpdateRectangleSelection.SelectedGroupIDs.IsEmpty()) // if groups are involved && PersistentSelection != LastUpdateRectangleSelection)
424   Записывает в LastUpdateRectangleSelection значение PersistentSelection
425   Вызывает OnFaceSelectionPreviewChanged.Broadcast()
```

<a id="sym-672893"></a>

## UMeshTopologySelectionMechanic::GetTopoSelectorSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 429 · function

```
FGroupTopologySelector::FSelectionSettings UMeshTopologySelectionMechanic::GetTopoSelectorSettings(bool bUseOrthoSettings)
```

AST · строки 429–454

```
431 Объявляет — FGroupTopologySelector::FSelectionSettings Settings;
433 Записывает в Settings.bEnableFaceHits значение Properties->bSelectFaces
434 Записывает в Settings.bEnableEdgeHits значение Properties->bSelectEdges || Properties->bSelectEdgeLoops || Properties->bSelectEdgeRings
435 Записывает в Settings.bEnableCornerHits значение Properties->bSelectVertices
436 Записывает в Settings.bHitBackFaces значение Properties->bHitBackFaces
438 Если (!PersistentSelection.IsEmpty() && (ShouldAddToSelectionFunc() || ShouldRemoveFromSelectionFunc()))
441   Записывает в Settings.bEnableFaceHits значение Settings.bEnableFaceHits && PersistentSelection.SelectedGroupIDs.Num() > 0
442   Записывает в Settings.bEnableEdgeHits значение Settings.bEnableEdgeHits && PersistentSelection.SelectedEdgeIDs.Num() > 0
443   Записывает в Settings.bEnableCornerHits значение Settings.bEnableCornerHits && PersistentSelection.SelectedCornerIDs.Num() > 0
446 Если (bUseOrthoSettings)
448   Записывает в Settings.bPreferProjectedElement значение Properties->bPreferProjectedElement
449   Записывает в Settings.bSelectDownRay значение Properties->bSelectDownRay
450   Записывает в Settings.bIgnoreOcclusion значение Properties->bIgnoreOcclusion
453 Возвращает Settings
```

<a id="sym-672894"></a>

## UMeshTopologySelectionMechanic::HasSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 456 · function

```
bool UMeshTopologySelectionMechanic::HasSelection() const
```

AST · строки 456–459

```
458 Возвращает PersistentSelection.IsEmpty() == false
```

<a id="sym-672895"></a>

## UMeshTopologySelectionMechanic::SetSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 461 · function

```
void UMeshTopologySelectionMechanic::SetSelection(const FGroupTopologySelection & Selection,bool bBroadcast)
```

AST · строки 461–469

```
463 Записывает в PersistentSelection значение Selection
464 Операция — SelectionTimestamp++
465 Если (bBroadcast)
467   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-672896"></a>

## UMeshTopologySelectionMechanic::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 472 · function

```
void UMeshTopologySelectionMechanic::ClearSelection()
```

AST · строки 472–477

```
474 Вызывает PersistentSelection.Clear()
475 Операция — SelectionTimestamp++
476 Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-672897"></a>

## UMeshTopologySelectionMechanic::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 479 · function

```
void UMeshTopologySelectionMechanic::InvertSelection()
```

AST · строки 479–531

```
481 Если (PersistentSelection.IsEmpty())
483   Вызывает SelectAll()
484   Завершает вызов без значения
487 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("SelectionChange", "Selection"))
488 Вызывает BeginChange()
490 Объявляет — const FGroupTopologySelection PreviousSelection = PersistentSelection;
491 Вызывает PersistentSelection.Clear()
493 Объявляет — const FTopologyProvider* TopologyProvider = TopoSelector->GetTopologyProvider();
495 Если (!PreviousSelection.SelectedCornerIDs.IsEmpty())
497   Цикл — for (int32 CornerID = 0; CornerID < TopologyProvider->GetNumCorners(); ++CornerID)
499     Если (!PreviousSelection.SelectedCornerIDs.Contains(CornerID))
501       Вызывает PersistentSelection.SelectedCornerIDs.Add(CornerID)
505 Иначе
505   Если (!PreviousSelection.SelectedEdgeIDs.IsEmpty())
507     Цикл — for (int32 EdgeID = 0; EdgeID < TopologyProvider->GetNumEdges(); ++EdgeID)
509       Если (!PreviousSelection.SelectedEdgeIDs.Contains(EdgeID))
511         Вызывает PersistentSelection.SelectedEdgeIDs.Add(EdgeID)
515   Иначе
515     Если (!PreviousSelection.SelectedGroupIDs.IsEmpty())
517       Цикл — for (int GroupIndex = 0; GroupIndex < TopologyProvider->GetNumGroups(); ++GroupIndex)
519         Объявляет — const int GroupID = TopologyProvider->GetGroupIDAt(GroupIndex);
520         Если (!PreviousSelection.SelectedGroupIDs.Contains(GroupID))
522           Вызывает PersistentSelection.SelectedGroupIDs.Add(GroupID)
527 Операция — SelectionTimestamp++
528 Вызывает OnSelectionChanged.Broadcast()
529 Вызывает EndChangeAndEmitIfModified()
530 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-672898"></a>

## UMeshTopologySelectionMechanic::SelectAll

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 533 · function

```
void UMeshTopologySelectionMechanic::SelectAll()
```

AST · строки 533–582

```
535 Объявляет — const FGroupTopologySelection PreviousSelection = PersistentSelection;
537 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("SelectionChange", "Selection"))
538 Вызывает BeginChange()
540 Объявляет — auto SelectAllIndices = [](int32 MaxExclusiveIndex, TSet<int32>& ContainerOut) { for (int32 i = 0; i < MaxExclusiveIndex; ++i) { ContainerOut.Add(i); } };
548 Вызывает PersistentSelection.Clear()
550 Объявляет — const FTopologyProvider* TopologyProvider = TopoSelector->GetTopologyProvider();
554 Если (Properties->bSelectVertices)
556   Вызывает SelectAllIndices(TopologyProvider->GetNumCorners(), PersistentSelection.SelectedCornerIDs)
558 Иначе
558   Если (Properties->bSelectEdges || Properties->bSelectEdgeLoops || Properties->bSelectEdgeRings)
560     Вызывает SelectAllIndices(TopologyProvider->GetNumEdges(), PersistentSelection.SelectedEdgeIDs)
562   Иначе
562     Если (Properties->bSelectFaces)
564       Цикл — for (int GroupIndex = 0; GroupIndex < TopologyProvider->GetNumGroups(); ++GroupIndex)
566         Объявляет — const int GroupID = TopologyProvider->GetGroupIDAt(GroupIndex);
567         Вызывает PersistentSelection.SelectedGroupIDs.Add(GroupID)
571 Операция — SelectionTimestamp++
572 Вызывает OnSelectionChanged.Broadcast()
574 Если (PreviousSelection != PersistentSelection)
576   Операция — SelectionTimestamp++
577   Вызывает OnSelectionChanged.Broadcast()
580 Вызывает EndChangeAndEmitIfModified()
581 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-672899"></a>

## UMeshTopologySelectionMechanic::SelectAll::__anon7be5003a0702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 541 · function

```
UMeshTopologySelectionMechanic::SelectAll::__anon7be5003a0702(int32 MaxExclusiveIndex, TSet<int32>& ContainerOut)
```

Лямбда AST · строки 541–546

```
540 Захват лямбды — []
542 Цикл — for (int32 i = 0; i < MaxExclusiveIndex; ++i)
544   Вызывает ContainerOut.Add(i)
```

<a id="sym-672900"></a>

## UMeshTopologySelectionMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 584 · function

```
FInputRayHit UMeshTopologySelectionMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 584–600

```
586 Если (!bIsEnabled)
588   Возвращает FInputRayHit()
591 Объявляет — FHitResult OutHit;
592 Объявляет — FGroupTopologySelection Selection;
593 Если (TopologyHitTest(ClickPos.WorldRay, OutHit, Selection, CameraState.bIsOrthographic))
595   Возвращает FInputRayHit(OutHit.Distance)
599 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-672901"></a>

## UMeshTopologySelectionMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 602 · function

```
void UMeshTopologySelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 602–618

```
604 Если (!ensure(bIsEnabled))
606   Завершает вызов без значения
610 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("SelectionChange", "Selection"))
611 Вызывает BeginChange()
614 Вызывает UpdateSelection(ClickPos.WorldRay, LastClickedHitPosition, LastClickedHitNormal)
616 Вызывает EndChangeAndEmitIfModified()
617 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-672902"></a>

## UMeshTopologySelectionMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 620 · function

```
FInputRayHit UMeshTopologySelectionMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 620–628

```
622 Объявляет — FHitResult OutHit;
623 Если (bIsEnabled && TopologyHitTest(PressPos.WorldRay, OutHit))
625   Возвращает FInputRayHit(OutHit.Distance)
627 Возвращает FInputRayHit()
```

<a id="sym-672903"></a>

## UMeshTopologySelectionMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 630 · function

```
void UMeshTopologySelectionMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 630–632

```
631 Пустое тело функции.
```

<a id="sym-672904"></a>

## UMeshTopologySelectionMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 634 · function

```
bool UMeshTopologySelectionMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 634–643

```
636 Если (!bIsEnabled)
638   Возвращает false
641 Вызывает UpdateHighlight(DevicePos.WorldRay)
642 Возвращает true
```

<a id="sym-672905"></a>

## UMeshTopologySelectionMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 645 · function

```
void UMeshTopologySelectionMechanic::OnEndHover()
```

Передаёт управление ClearHighlight без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает ClearHighlight()
```

<a id="sym-672906"></a>

## UMeshTopologySelectionMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 650 · function

```
void UMeshTopologySelectionMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 650–663

```
652 Выбор ветви — switch (ModifierID)
654   Ветка ShiftModifierID
655     Записывает в bShiftToggle значение bIsOn
656     Выходит из ближайшего цикла или switch — break;
657   Ветка CtrlModifierID
658     Записывает в bCtrlToggle значение bIsOn
659     Выходит из ближайшего цикла или switch — break;
660   Ветка default
661     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-672907"></a>

## UMeshTopologySelectionMechanic::OnSelectionToolDragStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 667 · function

```
void UMeshTopologySelectionMechanic::OnSelectionToolDragStarted()
```

AST · строки 667–681

```
669 Записывает в bCurrentlyMarqueeDragging значение true
671 Вызывает PendingSelectionFunction.Reset()
673 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("SelectionChange", "Selection"))
674 Вызывает BeginChange()
676 Записывает в PreDragPersistentSelection значение PersistentSelection
677 Записывает в LastUpdateRectangleSelection значение PersistentSelection
678 Записывает в PreDragTopoSelectorSettings значение GetTopoSelectorSettings(false)
680 Записывает в PreDragTopoSelectorSettings.bIgnoreOcclusion значение Properties->bIgnoreOcclusionForDragTools
```

<a id="sym-672908"></a>

## UMeshTopologySelectionMechanic::OnSelectionToolDragFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 683 · function

```
void UMeshTopologySelectionMechanic::OnSelectionToolDragFinished()
```

AST · строки 683–703

```
685 Если (PendingSelectionFunction)
687   Вызывает PendingSelectionFunction()
688   Вызывает PendingSelectionFunction.Reset()
691 Записывает в bCurrentlyMarqueeDragging значение false
693 Вызывает TriIsOccludedCache.Reset()
695 Если (PersistentSelection != PreDragPersistentSelection)
697   Операция — SelectionTimestamp++
698   Вызывает OnSelectionChanged.Broadcast()
701 Вызывает EndChangeAndEmitIfModified()
702 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-672909"></a>

## UMeshTopologySelectionMechanic::OnDragRectangleStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 707 · function

```
void UMeshTopologySelectionMechanic::OnDragRectangleStarted()
```

Передаёт управление OnSelectionToolDragStarted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 707–710

```
709 Вызывает OnSelectionToolDragStarted()
```

<a id="sym-672910"></a>

## UMeshTopologySelectionMechanic::OnDragRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 712 · function

```
void UMeshTopologySelectionMechanic::OnDragRectangleChanged(const FCameraRectangle & CurrentRectangle)
```

AST · строки 712–726

```
714 Если (SelectionDragToolUpdateType == ESelectionDragToolUpdateType::OnDrag)
716   Вызывает HandleRectangleChanged(CurrentRectangle)
718 Иначе
721   Записывает в PendingSelectionFunction значение [this, CurrentRectangle]() { HandleRectangleChanged(CurrentRectangle); }
```

<a id="sym-672911"></a>

## UMeshTopologySelectionMechanic::OnDragRectangleChanged::__anon7be5003a0802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 722 · function

```
UMeshTopologySelectionMechanic::OnDragRectangleChanged::__anon7be5003a0802()
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — [this, CurrentRectangle]
723 Вызывает HandleRectangleChanged(CurrentRectangle)
```

<a id="sym-672912"></a>

## UMeshTopologySelectionMechanic::OnDragRectangleFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 728 · function

```
void UMeshTopologySelectionMechanic::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

Передаёт управление OnSelectionToolDragFinished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 728–731

```
730 Вызывает OnSelectionToolDragFinished()
```

<a id="sym-672913"></a>

## UMeshTopologySelectionMechanic::OnPolyLassoStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 735 · function

```
void UMeshTopologySelectionMechanic::OnPolyLassoStarted()
```

Передаёт управление OnSelectionToolDragStarted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает OnSelectionToolDragStarted()
```

<a id="sym-672914"></a>

## UMeshTopologySelectionMechanic::OnPolyLassoChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 740 · function

```
void UMeshTopologySelectionMechanic::OnPolyLassoChanged(const FCameraPolyLasso & InLasso)
```

AST · строки 740–754

```
742 Если (SelectionDragToolUpdateType == ESelectionDragToolUpdateType::OnDrag)
744   Вызывает HandleLassoChanged(InLasso)
746 Иначе
749   Записывает в PendingSelectionFunction значение [this, InLasso]() { HandleLassoChanged(InLasso); }
```

<a id="sym-672915"></a>

## UMeshTopologySelectionMechanic::OnPolyLassoChanged::__anon7be5003a0902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 750 · function

```
UMeshTopologySelectionMechanic::OnPolyLassoChanged::__anon7be5003a0902()
```

Лямбда AST · строки 750–752

```
749 Захват лямбды — [this, InLasso]
751 Вызывает HandleLassoChanged(InLasso)
```

<a id="sym-672916"></a>

## MeshTopologySelectionMechanic::Private::MakeClosedLasso

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 759 · function

```
FCameraPolyLasso MeshTopologySelectionMechanic::Private::MakeClosedLasso(const FCameraPolyLasso & InLasso)
```

AST · строки 759–772

```
761 Объявляет — FCameraPolyLasso ClosedLasso{ InLasso };
763 Если (ClosedLasso.Polyline.Num() > 0)
765   Объявляет — const FVector2D FirstPoint = ClosedLasso.Polyline[0];
766   Если (FirstPoint != ClosedLasso.Polyline.Last())
768     Вызывает ClosedLasso.Polyline.Add(FirstPoint)
771 Возвращает ClosedLasso
```

<a id="sym-672917"></a>

## UMeshTopologySelectionMechanic::OnPolyLassoFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 775 · function

```
void UMeshTopologySelectionMechanic::OnPolyLassoFinished(const FCameraPolyLasso & InLasso,bool bCanceled)
```

Передаёт управление OnSelectionToolDragFinished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает OnSelectionToolDragFinished()
```

<a id="sym-672918"></a>

## UMeshTopologySelectionMechanic::HandleLassoChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 780 · function

```
void UMeshTopologySelectionMechanic::HandleLassoChanged(const FCameraPolyLasso & InLasso)
```

AST · строки 780–832

```
782 Если (!bIsEnabled)
784   Завершает вызов без значения
787 Объявляет — FCameraPolyLasso ClosedLasso = MeshTopologySelectionMechanic::Private::MakeClosedLasso(InLasso);
788 Если (ClosedLasso.Polyline.Num() < 3)
791   Завершает вызов без значения
794 Объявляет — FGroupTopologySelection RectangleSelection;
796 Вызывает TopoSelector->FindSelectedElement(PreDragTopoSelectorSettings, ClosedLasso, TargetTransform, RectangleSelection, &TriIsOccludedCache)
799 Если (ShouldAddToSelectionFunc())
801   Записывает в PersistentSelection значение PreDragPersistentSelection
802   Если (ShouldRemoveFromSelectionFunc())
804     Вызывает PersistentSelection.Toggle(RectangleSelection)
806   Иначе
808     Вызывает PersistentSelection.Append(RectangleSelection)
811 Иначе
811   Если (ShouldRemoveFromSelectionFunc())
813     Записывает в PersistentSelection значение PreDragPersistentSelection
814     Вызывает PersistentSelection.Remove(RectangleSelection)
816   Иначе
819     Записывает в PersistentSelection значение RectangleSelection
826 Если ((!PersistentSelection.SelectedGroupIDs.IsEmpty() || !LastUpdateRectangleSelection.SelectedGroupIDs.IsEmpty()) // if groups are involved && PersistentSelection != LastUpdateRectangleSelection)
829   Записывает в LastUpdateRectangleSelection значение PersistentSelection
830   Вызывает OnFaceSelectionPreviewChanged.Broadcast()
```

<a id="sym-672919"></a>

## UMeshTopologySelectionMechanic::UpdateSelectorEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 836 · function

```
void UMeshTopologySelectionMechanic::UpdateSelectorEnabled()
```

AST · строки 836–840

```
838 Вызывает UpdateMarqueeEnabled()
839 Вызывает UpdateLassoEnabled()
```

<a id="sym-672920"></a>

## UMeshTopologySelectionMechanic::UpdateMarqueeEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 842 · function

```
void UMeshTopologySelectionMechanic::UpdateMarqueeEnabled()
```

AST · строки 842–856

```
844 Объявляет — const bool bIsMarqueeEnabled = bIsEnabled && Properties->SelectionDragTool == EMeshTopologySelectionMechanicDragTool::Marquee && (Properties->bSelectVertices || Properties->bSelectEdges || Properties->bSelectFaces || Properties->bSelectEdgeLoops || Properties->bSelectEdgeRings);
848 Если (bIsMarqueeEnabled != MarqueeMechanic->IsEnabled())
850   Вызывает MarqueeMechanic->SetIsEnabled(bIsMarqueeEnabled)
851   Если (bIsMarqueeEnabled)
853     Вызывает ClickOrDragBehavior->SetDragTarget(MarqueeMechanic.Get())
```

<a id="sym-672921"></a>

## UMeshTopologySelectionMechanic::UpdateLassoEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 858 · function

```
void UMeshTopologySelectionMechanic::UpdateLassoEnabled()
```

AST · строки 858–872

```
860 Объявляет — const bool bIsPolyLassoEnabled = bIsEnabled && Properties->SelectionDragTool == EMeshTopologySelectionMechanicDragTool::Lasso && (Properties->bSelectVertices || Properties->bSelectEdges || Properties->bSelectFaces || Properties->bSelectEdgeLoops || Properties->bSelectEdgeRings);
864 Если (bIsPolyLassoEnabled != PolyLassoMechanic->IsEnabled())
866   Вызывает PolyLassoMechanic->SetIsEnabled(bIsPolyLassoEnabled)
867   Если (bIsPolyLassoEnabled)
869     Вызывает ClickOrDragBehavior->SetDragTarget(PolyLassoMechanic.Get())
```

<a id="sym-672922"></a>

## UMeshTopologySelectionMechanic::RenderMarquee

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 874 · function

```
void UMeshTopologySelectionMechanic::RenderMarquee(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 874–880

```
876 Если (MarqueeMechanic)
878   Вызывает MarqueeMechanic->Render(RenderAPI)
```

<a id="sym-672923"></a>

## UMeshTopologySelectionMechanic::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 882 · function

```
void UMeshTopologySelectionMechanic::BeginChange()
```

AST · строки 882–891

```
887 Вызывает ensure(ActiveChange.IsValid() == false)
888 Записывает в ActiveChange значение MakeUnique<FMeshTopologySelectionMechanicSelectionChange>()
889 Записывает в ActiveChange->Before значение PersistentSelection
890 Записывает в ActiveChange->Timestamp значение SelectionTimestamp
```

<a id="sym-672924"></a>

## UMeshTopologySelectionMechanic::EndChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 893 · function

```
TUniquePtr<FToolCommandChange> UMeshTopologySelectionMechanic::EndChange()
```

AST · строки 893–902

```
895 Если (ensure(ActiveChange.IsValid()) && SelectionTimestamp != ActiveChange->Timestamp)
897   Записывает в ActiveChange->After значение PersistentSelection
898   Возвращает MoveTemp(ActiveChange)
900 Записывает в ActiveChange значение TUniquePtr<FMeshTopologySelectionMechanicSelectionChange>()
901 Возвращает TUniquePtr<FToolCommandChange>()
```

<a id="sym-672925"></a>

## UMeshTopologySelectionMechanic::EndChangeAndEmitIfModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 904 · function

```
bool UMeshTopologySelectionMechanic::EndChangeAndEmitIfModified()
```

AST · строки 904–915

```
906 Если (ensure(ActiveChange.IsValid()) && SelectionTimestamp != ActiveChange->Timestamp)
908   Записывает в ActiveChange->After значение PersistentSelection
909   Вызывает GetParentTool()->GetToolManager()->EmitObjectChange(this, MoveTemp(ActiveChange), LOCTEXT("SelectionChangeMessage", "Selection Change"))
911   Возвращает true
913 Записывает в ActiveChange значение TUniquePtr<FMeshTopologySelectionMechanicSelectionChange>()
914 Возвращает false
```

<a id="sym-672926"></a>

## UMeshTopologySelectionMechanic::GetClickedHitPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 917 · function

```
void UMeshTopologySelectionMechanic::GetClickedHitPosition(FVector3d & PositionOut,FVector3d & NormalOut) const
```

AST · строки 917–921

```
919 Записывает в PositionOut значение LastClickedHitPosition
920 Записывает в NormalOut значение LastClickedHitNormal
```

<a id="sym-672927"></a>

## UMeshTopologySelectionMechanic::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 923 · function

```
FFrame3d UMeshTopologySelectionMechanic::GetSelectionFrame(bool bWorld,FFrame3d * InitialLocalFrame) const
```

AST · строки 923–937

```
925 Объявляет — FFrame3d UseFrame;
926 Если (PersistentSelection.IsEmpty() == false)
928   Записывает в UseFrame значение TopoSelector->GetTopologyProvider()->GetSelectionFrame(PersistentSelection, InitialLocalFrame)
931 Если (bWorld)
933   Вызывает UseFrame.Transform(TargetTransform)
936 Возвращает UseFrame
```

<a id="sym-672928"></a>

## UMeshTopologySelectionMechanic::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 939 · function

```
FAxisAlignedBox3d UMeshTopologySelectionMechanic::GetSelectionBounds(bool bWorld) const
```

AST · строки 939–965

```
941 Если ( ! PersistentSelection.IsEmpty() )
943   Объявляет — const FTopologyProvider* TopologyProvider = TopoSelector->GetTopologyProvider();
945   Если (bWorld)
947     Возвращает TopologyProvider->GetSelectionBounds(PersistentSelection, [this](const FVector3d& Pos) { return TargetTransform.TransformPosition(Pos); })
949   Иначе
951     Возвращает TopologyProvider->GetSelectionBounds(PersistentSelection, [this](const FVector3d& Pos) { return Pos; })
954 Иначе
956   Если (bWorld)
958     Возвращает FAxisAlignedBox3d(Mesh->GetBounds(), TargetTransform)
960   Иначе
962     Возвращает Mesh->GetBounds()
```

<a id="sym-672929"></a>

## UMeshTopologySelectionMechanic::GetSelectionBounds::__anon7be5003a0a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 947 · function

```
UMeshTopologySelectionMechanic::GetSelectionBounds::__anon7be5003a0a02(const FVector3d& Pos)
```

Лямбда AST · строки 947–947

```
947 Захват лямбды — [this]
947 Возвращает TargetTransform.TransformPosition(Pos)
```

<a id="sym-672930"></a>

## UMeshTopologySelectionMechanic::GetSelectionBounds::__anon7be5003a0b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 951 · function

```
UMeshTopologySelectionMechanic::GetSelectionBounds::__anon7be5003a0b02(const FVector3d& Pos)
```

Лямбда AST · строки 951–951

```
951 Захват лямбды — [this]
951 Возвращает Pos
```

<a id="sym-672931"></a>

## UMeshTopologySelectionMechanic::SetShowSelectableCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 967 · function

```
void UMeshTopologySelectionMechanic::SetShowSelectableCorners(bool bShowCorners)
```

Выполняет присваивание bShowSelectableCorners из bShowCorners. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 967–970

```
969 Записывает в bShowSelectableCorners значение bShowCorners
```

<a id="sym-672932"></a>

## FMeshTopologySelectionMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 974 · function

```
void FMeshTopologySelectionMechanicSelectionChange::Apply(UObject * Object)
```

AST · строки 974–982

```
976 Объявляет — UMeshTopologySelectionMechanic* Mechanic = Cast<UMeshTopologySelectionMechanic>(Object);
977 Если (Mechanic)
979   Записывает в Mechanic->PersistentSelection значение After
980   Вызывает Mechanic->OnSelectionChanged.Broadcast()
```

<a id="sym-672933"></a>

## FMeshTopologySelectionMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 983 · function

```
void FMeshTopologySelectionMechanicSelectionChange::Revert(UObject * Object)
```

AST · строки 983–991

```
985 Объявляет — UMeshTopologySelectionMechanic* Mechanic = Cast<UMeshTopologySelectionMechanic>(Object);
986 Если (Mechanic)
988   Записывает в Mechanic->PersistentSelection значение Before
989   Вызывает Mechanic->OnSelectionChanged.Broadcast()
```

<a id="sym-672934"></a>

## FMeshTopologySelectionMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 992 · function

```
FString FMeshTopologySelectionMechanicSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FMeshTopologySelectionMechanicSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–995

```
994 Возвращает TEXT("FMeshTopologySelectionMechanicSelectionChange")
```

<a id="sym-672935"></a>

## UMeshTopologySelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 997 · function

```
void UMeshTopologySelectionMechanic::Initialize(const FDynamicMesh3 * MeshIn,FTransform3d TargetTransformIn,UWorld * WorldIn,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFuncIn)
```

AST · строки 997–1046

```
1002 Записывает в this->Mesh значение MeshIn
1003 Записывает в this->TargetTransform значение TargetTransformIn
1005 Записывает в this->GetSpatialFunc значение GetSpatialSourceFuncIn
1006 Вызывает TopoSelector->SetSpatialSource(GetSpatialFunc)
1007 Записывает в TopoSelector->PointsWithinToleranceTest значение [this](const FVector3d& Position1, const FVector3d& Position2, double TolScale) { if (CameraState.bIsOrthographic) { // We could just always use ToolSceneQueriesUtil::PointSnapQuery. But in ortho viewports, we happen to know // that the only points that we will ever give this function will be the closest points between a ray and // some geometry, meaning that the vector between them will be orthogonal to the view ray. With this knowledge, // we can do the tolerance computation more efficiently than PointSnapQuery can, since we don't need to project // down to the view plane. // As in PointSnapQuery, we convert our angle-based tolerance to one we can use in an ortho viewport (instead of // dividing our field of view into 90 visual angle degrees, we divide the plane into 90 units). float OrthoTolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * CameraState.OrthoWorldCoordinateWidth / 90.0; OrthoTolerance *= TolScale; return DistanceSquared(TargetTransform.TransformPosition(Position1), TargetTransform.TransformPosition(Position2)) < OrthoTolerance * OrthoTolerance; } else { return ToolSceneQueriesUtil::PointSnapQuery(CameraState, TargetTransform.TransformPosition(Position1), TargetTransform.TransformPosition(Position2), ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * TolScale); } }
1031 Если (PreviewGeometryActor == nullptr)
1033   Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
1034   Объявляет — FActorSpawnParameters SpawnInfo;
1034   Операция — ;
1035   Записывает в PreviewGeometryActor значение WorldIn->SpawnActor<APreviewGeometryActor>(FVector::ZeroVector, Rotation, SpawnInfo)
1037   Записывает в DrawnTriangleSetComponent значение NewObject<UTriangleSetComponent>(PreviewGeometryActor)
1038   Вызывает PreviewGeometryActor->SetRootComponent(DrawnTriangleSetComponent)
1039   Вызывает DrawnTriangleSetComponent->RegisterComponent()
1042 Вызывает PreviewGeometryActor->SetActorTransform((FTransform)TargetTransformIn)
1044 Вызывает DrawnTriangleSetComponent->Clear()
1045 Вызывает CurrentlyHighlightedGroups.Empty()
```

<a id="sym-672936"></a>

## UMeshTopologySelectionMechanic::Initialize::__anon7be5003a0c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelectionMechanic.cpp, строка 1007 · function

```
UMeshTopologySelectionMechanic::Initialize::__anon7be5003a0c02(const FVector3d& Position1, const FVector3d& Position2, double TolScale)
```

Лямбда AST · строки 1007–1027

```
1007 Захват лямбды — [this]
1008 Если (CameraState.bIsOrthographic)
1017   Объявляет — float OrthoTolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * CameraState.OrthoWorldCoordinateWidth / 90.0;
1018   Обновляет OrthoTolerance операцией *= с TolScale
1019   Возвращает DistanceSquared(TargetTransform.TransformPosition(Position1), TargetTransform.TransformPosition(Position2)) < OrthoTolerance * OrthoTolerance
1021 Иначе
1023   Возвращает ToolSceneQueriesUtil::PointSnapQuery(CameraState, TargetTransform.TransformPosition(Position1), TargetTransform.TransformPosition(Position2), ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * TolScale)
```

<a id="sym-672937"></a>

## IsOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 17 · prototype

```
bool IsOccluded(const FGeometrySet3::FNearest & ClosestElement,const FVector3d & ViewOrigin,const FDynamicMeshAABBTree3 * Spatial,bool bBackFacesOcclude)
```

[Разбор связанной реализации](symbols-0673.md#sym-672950)

Комментарий исходника

```
Local utility function forward declarations
```

<a id="sym-672938"></a>

## IsOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 18 · prototype

```
bool IsOccluded(const FVector3d & Point,const FVector3d & ViewOrigin,const FDynamicMeshAABBTree3 * Spatial,bool bBackFacesOcclude)
```

[Разбор связанной реализации](symbols-0673.md#sym-672951)

<a id="sym-672939"></a>

## FMeshTopologySelector::FMeshTopologySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 20 · function

```
FMeshTopologySelector::FMeshTopologySelector()
```

AST · строки 20–27

```
23 Записывает в PointsWithinToleranceTest значение [](const FVector3d& A, const FVector3d& B, double TolScale) { return Distance(A, B) < (TolScale*1.0); }
25 Записывает в GetSpatial значение []() { return nullptr; }
```

<a id="sym-672940"></a>

## FMeshTopologySelector::FMeshTopologySelector::__anonb1696f9d0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 24 · function

```
FMeshTopologySelector::FMeshTopologySelector::__anonb1696f9d0102(const FVector3d& A, const FVector3d& B, double TolScale)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Возвращает Distance(A, B) < (TolScale*1.0)
```

<a id="sym-672941"></a>

## FMeshTopologySelector::FMeshTopologySelector::__anonb1696f9d0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 26 · function

```
FMeshTopologySelector::FMeshTopologySelector::__anonb1696f9d0202()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает nullptr
```

<a id="sym-672942"></a>

## FMeshTopologySelector::Invalidate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 30 · function

```
void FMeshTopologySelector::Invalidate(bool bTopologyDeformed,bool bTopologyModified)
```

AST · строки 30–40

```
32 Если (bTopologyDeformed)
34   Записывает в bGeometryUpToDate значение false
36 Если (bTopologyModified)
38   Записывает в bGeometryUpToDate значение bGeometryInitialized = false
```

<a id="sym-672943"></a>

## FMeshTopologySelector::GetGeometrySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 43 · function

```
const FGeometrySet3 & FMeshTopologySelector::GetGeometrySet()
```

Границы Ctags · строки 43–85

```
45 Если (bGeometryInitialized == false)
47   Вызывает GeometrySet.Reset()
48   Объявляет — int NumCorners = TopologyProvider->GetNumCorners();
49   Цикл — for (int CornerID = 0; CornerID < NumCorners; ++CornerID)
51     Объявляет — FVector3d Position = Mesh->GetVertex(TopologyProvider->GetCornerVertexID(CornerID));
52     Вызывает GeometrySet.AddPoint(CornerID, Position)
54   Объявляет — int NumEdges = TopologyProvider->GetNumEdges();
55   Цикл — for (int EdgeID = 0; EdgeID < NumEdges; ++EdgeID)
57     Объявляет — FPolyline3d Polyline;
58     Вызывает TopologyProvider->GetEdgePolyline(EdgeID, Polyline)
59     Вызывает GeometrySet.AddCurve(EdgeID, Polyline)
62   Записывает в bGeometryInitialized значение true
63   Записывает в bGeometryUpToDate значение true
66 Если (bGeometryUpToDate == false)
68   Объявляет — int NumCorners = TopologyProvider->GetNumCorners();
69   Цикл — for (int CornerID = 0; CornerID < NumCorners; ++CornerID)
71     Объявляет — FVector3d Position = Mesh->GetVertex(TopologyProvider->GetCornerVertexID(CornerID));
72     Вызывает GeometrySet.UpdatePoint(CornerID, Position)
74   Объявляет — int NumEdges = TopologyProvider->GetNumEdges();
75   Цикл — for (int EdgeID = 0; EdgeID < NumEdges; ++EdgeID)
77     Объявляет — FPolyline3d Polyline;
78     Вызывает TopologyProvider->GetEdgePolyline(EdgeID, Polyline)
79     Вызывает GeometrySet.UpdateCurve(EdgeID, Polyline)
81   Записывает в bGeometryUpToDate значение true
84 Возвращает GeometrySet
```

<a id="sym-672944"></a>

## FMeshTopologySelector::FindSelectedElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 87 · function

```
bool FMeshTopologySelector::FindSelectedElement(const FSelectionSettings & Settings,const FRay3d & Ray,FGroupTopologySelection & ResultOut,FVector3d & SelectedPositionOut,FVector3d & SelectedNormalOut,int32 * EdgeSegmentIdOut)
```

AST · строки 87–206

```
91 Объявляет — FDynamicMeshAABBTree3* Spatial = GetSpatial();
92 Объявляет — const FGeometrySet3& TopoSpatial = GetGeometrySet();
94 Объявляет — IMeshSpatial::FQueryOptions SpatialQueryOptions;
95 Если (Spatial && !Settings.bHitBackFaces)
97   Записывает в SpatialQueryOptions.TriangleFilterF значение [Spatial, &Ray](int32 Tid) { return Spatial->GetMesh()->GetTriNormal(Tid).Dot(Ray.Direction) < 0; }
105 Объявляет — double RayParameter = -1;
106 Объявляет — int HitTriangleID = IndexConstants::InvalidID;
107 Объявляет — FVector3d TriangleHitPos = FVector3d::ZeroVector;
108 Объявляет — bool bActuallyHitSurface = (Spatial != nullptr) ? Spatial->FindNearestHitTriangle(Ray, RayParameter, HitTriangleID, SpatialQueryOptions) : false;
109 Если (bActuallyHitSurface)
111   Записывает в TriangleHitPos значение Ray.PointAt(RayParameter)
112   Записывает в SelectedNormalOut значение Mesh->GetTriNormal(HitTriangleID)
114 Иначе
116   Записывает в SelectedNormalOut значение FVector3d::UnitZ()
118 Объявляет — bool bHaveFaceHit = (bActuallyHitSurface && Settings.bEnableFaceHits);
121 Объявляет — FGroupTopologySelection CornerResults;
122 Объявляет — FVector3d CornerPosition = FVector3d::ZeroVector;
123 Объявляет — int32 CornerSegmentEdgeID = 0;
124 Объявляет — bool bHaveCornerHit = false;
125 Если (Settings.bEnableCornerHits || (Settings.bEnableEdgeHits && Settings.bPreferProjectedElement))
127   Если (DoCornerBasedSelection(Settings, Ray, Spatial, TopoSpatial, CornerResults, CornerPosition, &CornerSegmentEdgeID))
129     Записывает в bHaveCornerHit значение true
134 Объявляет — FGroupTopologySelection EdgeResults;
135 Объявляет — FVector3d EdgePosition = FVector3d::ZeroVector;
136 Объявляет — int32 EdgeSegmentEdgeID = 0;
137 Объявляет — bool bHaveEdgeHit = false;
138 Если (Settings.bEnableEdgeHits || (Settings.bEnableFaceHits && Settings.bPreferProjectedElement))
140   Если (DoEdgeBasedSelection(Settings, Ray, Spatial, TopoSpatial, EdgeResults, EdgePosition, &EdgeSegmentEdgeID))
142     Записывает в bHaveEdgeHit значение true
150 Если (bHaveFaceHit)
152   Объявляет — constexpr double CornerFaceResolveProximityTolerance = 0.25;
153   Объявляет — constexpr double EdgeFaceResolveProximityTolerance = 0.20;
154   Если (bHaveCornerHit)
156     Записывает в bHaveCornerHit значение PointsWithinToleranceTest(CornerPosition, Ray.ClosestPoint(CornerPosition), CornerFaceResolveProximityTolerance)
158     Записывает в bHaveEdgeHit значение bHaveEdgeHit && !bHaveCornerHit
160   Если (bHaveEdgeHit)
162     Вызывает ensure(!bHaveCornerHit)
163     Записывает в bHaveEdgeHit значение PointsWithinToleranceTest(EdgePosition, Ray.ClosestPoint(EdgePosition), EdgeFaceResolveProximityTolerance)
169 Иначе
169   Если (bHaveCornerHit && bHaveEdgeHit)
171     Объявляет — constexpr double CornerEdgeResolveProximityTolerance = 0.75;
172     Записывает в bHaveCornerHit значение PointsWithinToleranceTest(CornerPosition, Ray.ClosestPoint(CornerPosition), CornerEdgeResolveProximityTolerance)
173     Записывает в bHaveEdgeHit значение !bHaveCornerHit
176 Если (bHaveCornerHit)
178   Записывает в ResultOut значение CornerResults
179   Записывает в SelectedPositionOut значение CornerPosition
180   Если (EdgeSegmentIdOut != nullptr)
182     Записывает в *EdgeSegmentIdOut значение CornerSegmentEdgeID
184   Возвращает true
186 Если (bHaveEdgeHit)
188   Записывает в ResultOut значение EdgeResults
189   Записывает в SelectedPositionOut значение EdgePosition
190   Если (EdgeSegmentIdOut != nullptr)
192     Записывает в *EdgeSegmentIdOut значение EdgeSegmentEdgeID
194   Возвращает true
196 Если (bHaveFaceHit)
199   Вызывает ResultOut.SelectedGroupIDs.Add(TopologyProvider->GetGroupIDForTriangle(HitTriangleID))
200   Записывает в SelectedPositionOut значение TriangleHitPos
201   Возвращает true
205 Возвращает false
```

<a id="sym-672945"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 97 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0302(int32 Tid)
```

Лямбда AST · строки 97–99

```
97 Захват лямбды — [Spatial, &Ray]
98 Возвращает Spatial->GetMesh()->GetTriNormal(Tid).Dot(Ray.Direction) < 0
```

<a id="sym-672946"></a>

## FMeshTopologySelector::DoCornerBasedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 208 · function

```
bool FMeshTopologySelector::DoCornerBasedSelection(const FSelectionSettings & Settings,const FRay3d & Ray,FDynamicMeshAABBTree3 * Spatial,const FGeometrySet3 & TopoSpatial,FGroupTopologySelection & ResultOut,FVector3d & SelectedPositionOut,int32 * EdgeSegmentIdOut) const
```

AST · строки 208–372

```
213 Объявляет — FGeometrySet3::FNearest SingleElement;
216 Объявляет — TArray<FGeometrySet3::FNearest> ElementsWithinTolerance;
217 Объявляет — TArray<int32> DownRayElements;
219 Объявляет — auto LocalTolTest = [this](const FVector3d& A, const FVector3d& B) { return PointsWithinToleranceTest(A, B, 1.0); };
222 Объявляет — const FGeometrySet3::FNearest* ClosestElement = nullptr;
223 Если (!Settings.bSelectDownRay)
225   Если (TopoSpatial.FindNearestPointToRay(Ray, SingleElement, LocalTolTest))
227     Записывает в ClosestElement значение &SingleElement
230 Иначе
233   Если (TopoSpatial.CollectPointsNearRay(Ray, ElementsWithinTolerance, LocalTolTest))
235     Объявляет — double MinRayT = TNumericLimits<double>::Max();
236     Перебор — for (const FGeometrySet3::FNearest& Element : ElementsWithinTolerance)
238       Если (Element.RayParam < MinRayT)
240         Записывает в MinRayT значение Element.RayParam
241         Записывает в ClosestElement значение &Element
248 Если (ClosestElement == nullptr)
250   Возвращает false
254 Если (!Settings.bIgnoreOcclusion && IsOccluded(*ClosestElement, Ray.Origin, Spatial, Settings.bHitBackFaces))
256   Возвращает false
260 Записывает в SelectedPositionOut значение ClosestElement->NearestGeoPoint
267 Если (Settings.bSelectDownRay)
269   Вызывает DownRayElements.Add(ClosestElement->ID)
270   Перебор — for (const FGeometrySet3::FNearest& Element : ElementsWithinTolerance)
272     Если (ClosestElement == &Element)
274       Переходит к следующей итерации — continue;
278     Объявляет — FVector3d ClosestTowardElement = UE::Geometry::Normalized(Element.NearestGeoPoint - ClosestElement->NearestGeoPoint);
280     Если (abs(ClosestTowardElement.Dot(Ray.Direction) - 1.0) < KINDA_SMALL_NUMBER)
282       Вызывает DownRayElements.Add(Element.ID)
288 Если (Settings.bPreferProjectedElement && Settings.bEnableEdgeHits)
290   Объявляет — TSet<int32> AddedTopologyEdges;
295   Объявляет — int32 ClosestVid = TopologyProvider->GetCornerVertexID(ClosestElement->ID);
296   Перебор — for (int32 Eid : Mesh->VtxEdgesItr(ClosestVid))
298     Объявляет — FDynamicMesh3::FEdge Edge = Mesh->GetEdge(Eid);
299     Объявляет — int32 OtherVid = (Edge.Vert.A == ClosestVid) ? Edge.Vert.B : Edge.Vert.A;
300     Объявляет — FVector3d EdgeVector = UE::Geometry::Normalized(Mesh->GetVertex(OtherVid) - Mesh->GetVertex(ClosestVid));
301     Если (abs(EdgeVector.Dot(Ray.Direction) - 1.0) < KINDA_SMALL_NUMBER)
303       Объявляет — int TopologyEdgeIndex = TopologyProvider->FindGroupEdgeID(Eid);
304       Если (TopologyEdgeIndex >= 0)
306         Вызывает ResultOut.SelectedEdgeIDs.Add(TopologyEdgeIndex)
307         Вызывает AddedTopologyEdges.Add(TopologyEdgeIndex)
309         Если (EdgeSegmentIdOut)
311           Вызывает TopologyProvider->GetGroupEdgeEdges(TopologyEdgeIndex).Find(Eid, *EdgeSegmentIdOut)
314         Выходит из ближайшего цикла или switch — break;
320   Если (Settings.bSelectDownRay && AddedTopologyEdges.Num() > 0)
322     Цикл — for (int i = 1; i < DownRayElements.Num(); ++i) // skip 0 because it is closest and done
325       Перебор — for (int32 Eid : Mesh->VtxEdgesItr(TopologyProvider->GetCornerVertexID(DownRayElements[i])))
327         Объявляет — FDynamicMesh3::FEdge Edge = Mesh->GetEdge(Eid);
328         Объявляет — FVector3d EdgeVector = UE::Geometry::Normalized(Mesh->GetVertex(Edge.Vert.A) - Mesh->GetVertex(Edge.Vert.B));
332         Если (abs(abs(EdgeVector.Dot(Ray.Direction)) - 1.0) < KINDA_SMALL_NUMBER)
334           Объявляет — int TopologyEdgeIndex = TopologyProvider->FindGroupEdgeID(Eid);
335           Если (TopologyEdgeIndex >= 0 && !AddedTopologyEdges.Contains(TopologyEdgeIndex))
337             Вызывает ResultOut.SelectedEdgeIDs.Add(TopologyEdgeIndex)
338             Вызывает AddedTopologyEdges.Add(TopologyEdgeIndex)
348   Если (AddedTopologyEdges.Num() > 0)
350     Возвращает true
355 Если (Settings.bEnableCornerHits)
357   Если (Settings.bSelectDownRay)
359     Перебор — for (int32 Id : DownRayElements)
361       Вызывает ResultOut.SelectedCornerIDs.Add(Id)
364   Иначе
366     Вызывает ResultOut.SelectedCornerIDs.Add(ClosestElement->ID)
368   Возвращает true
371 Возвращает false
```

<a id="sym-672947"></a>

## FMeshTopologySelector::DoCornerBasedSelection::__anonb1696f9d0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 219 · function

```
FMeshTopologySelector::DoCornerBasedSelection::__anonb1696f9d0402(const FVector3d& A, const FVector3d& B)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [this]
219 Возвращает PointsWithinToleranceTest(A, B, 1.0)
```

<a id="sym-672948"></a>

## FMeshTopologySelector::DoEdgeBasedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 374 · function

```
bool FMeshTopologySelector::DoEdgeBasedSelection(const FSelectionSettings & Settings,const FRay3d & Ray,FDynamicMeshAABBTree3 * Spatial,const FGeometrySet3 & TopoSpatial,FGroupTopologySelection & ResultOut,FVector3d & SelectedPositionOut,int32 * EdgeSegmentIdOut) const
```

AST · строки 374–570

```
379 Объявляет — FGeometrySet3::FNearest SingleElement;
382 Объявляет — TArray<FGeometrySet3::FNearest> ElementsWithinTolerance;
383 Объявляет — TArray<FIndex2i> DownRayElements;
385 Объявляет — auto LocalTolTest = [this](const FVector3d& A, const FVector3d& B) { return PointsWithinToleranceTest(A, B, 1.0); };
388 Объявляет — const FGeometrySet3::FNearest* ClosestElement = nullptr;
389 Если (!Settings.bSelectDownRay)
391   Если (TopoSpatial.FindNearestCurveToRay(Ray, SingleElement, LocalTolTest))
393     Записывает в ClosestElement значение &SingleElement
396 Иначе
399   Если (TopoSpatial.CollectCurvesNearRay(Ray, ElementsWithinTolerance, LocalTolTest))
401     Объявляет — double MinRayT = TNumericLimits<double>::Max();
402     Перебор — for (const FGeometrySet3::FNearest& Element : ElementsWithinTolerance)
404       Если (Element.RayParam < MinRayT)
406         Записывает в MinRayT значение Element.RayParam
407         Записывает в ClosestElement значение &Element
414 Если (ClosestElement == nullptr)
416   Возвращает false
420 Если (!Settings.bIgnoreOcclusion && IsOccluded(*ClosestElement, Ray.Origin, Spatial, Settings.bHitBackFaces))
422   Возвращает false
426 Записывает в SelectedPositionOut значение ClosestElement->NearestGeoPoint
431 Если (Settings.bSelectDownRay)
434   Вызывает DownRayElements.Add(FIndex2i(ClosestElement->ID, ClosestElement->PolySegmentIdx))
438   Объявляет — int32 ClosestEid = TopologyProvider->GetGroupEdgeEdges(ClosestElement->ID)[ClosestElement->PolySegmentIdx];
439   Объявляет — FDynamicMesh3::FEdge ClosestEdge = Mesh->GetEdge(ClosestEid);
440   Объявляет — UE::Geometry::FPlane3d PlaneThroughClosestEdge(Mesh->GetVertex(ClosestEdge.Vert.A), Mesh->GetVertex(ClosestEdge.Vert.B), Mesh->GetVertex(ClosestEdge.Vert.A) + Ray.Direction);
443   Перебор — for (const FGeometrySet3::FNearest& Element : ElementsWithinTolerance)
445     Если (ClosestElement == &Element)
447       Переходит к следующей итерации — continue;
451     Объявляет — int32 Eid = TopologyProvider->GetGroupEdgeEdges(Element.ID)[Element.PolySegmentIdx];
452     Объявляет — FDynamicMesh3::FEdge Edge = Mesh->GetEdge(Eid);
453     Если (abs(PlaneThroughClosestEdge.DistanceTo(Mesh->GetVertex(Edge.Vert.A))) < KINDA_SMALL_NUMBER && abs(PlaneThroughClosestEdge.DistanceTo(Mesh->GetVertex(Edge.Vert.B))) < KINDA_SMALL_NUMBER)
456       Вызывает DownRayElements.Add(FIndex2i(Element.ID, Element.PolySegmentIdx))
462 Если (Settings.bPreferProjectedElement && Settings.bEnableFaceHits)
464   Объявляет — TSet<int32> AddedGroups;
467   Объявляет — int32 Eid = TopologyProvider->GetGroupEdgeEdges(ClosestElement->ID)[ClosestElement->PolySegmentIdx];
468   Объявляет — FDynamicMesh3::FEdge Edge = Mesh->GetEdge(Eid);
469   Объявляет — FVector3d VertA = Mesh->GetVertex(Edge.Vert.A);
470   Объявляет — FVector3d VertB = Mesh->GetVertex(Edge.Vert.B);
475   Объявляет — UE::Geometry::FPlane3d PlaneThroughClosestEdge(VertA, VertB, VertA + Ray.Direction);
482   Объявляет — FVector3d EdgeVector = VertB - VertA;
483   Объявляет — FVector3d EdgeVecCrossDirection = EdgeVector.Cross(Ray.Direction);
484   Объявляет — FIndex2i OppositeVids = Mesh->GetEdgeOpposingV(Eid);
486   Объявляет — FVector3d OppositeVert = Mesh->GetVertex(OppositeVids.A);
487   Если (abs(PlaneThroughClosestEdge.DistanceTo(OppositeVert)) < KINDA_SMALL_NUMBER && EdgeVector.Cross(OppositeVert - VertA).Dot(EdgeVecCrossDirection) > 0)
490     Объявляет — int GroupId = TopologyProvider->GetGroupIDForTriangle(Edge.Tri.A);
491     Вызывает ResultOut.SelectedGroupIDs.Add(GroupId)
492     Вызывает AddedGroups.Add(GroupId)
494   Иначе
494     Если (OppositeVids.B != FDynamicMesh3::InvalidID)
496       Записывает в OppositeVert значение Mesh->GetVertex(OppositeVids.B)
498       Если (abs(PlaneThroughClosestEdge.DistanceTo(OppositeVert)) < KINDA_SMALL_NUMBER && EdgeVector.Cross(OppositeVert - VertA).Dot(EdgeVecCrossDirection) > 0)
501         Объявляет — int GroupId = TopologyProvider->GetGroupIDForTriangle(Edge.Tri.B);
502         Вызывает ResultOut.SelectedGroupIDs.Add(GroupId)
503         Вызывает AddedGroups.Add(GroupId)
508   Если (Settings.bSelectDownRay && AddedGroups.Num() > 0)
510     Цикл — for (int i = 1; i < DownRayElements.Num(); ++i) // skip 0 because it is closest and done
513       Записывает в Eid значение TopologyProvider->GetGroupEdgeEdges(DownRayElements[i].A)[DownRayElements[i].B]
514       Записывает в Edge значение Mesh->GetEdge(Eid)
515       Записывает в OppositeVids значение Mesh->GetEdgeOpposingV(Eid)
518       Если (abs(PlaneThroughClosestEdge.DistanceTo(Mesh->GetVertex(OppositeVids.A))) < KINDA_SMALL_NUMBER)
520         Объявляет — int GroupId = TopologyProvider->GetGroupIDForTriangle(Edge.Tri.A);
521         Если (!AddedGroups.Contains(GroupId))
523           Вызывает ResultOut.SelectedGroupIDs.Add(GroupId)
524           Вызывает AddedGroups.Add(GroupId)
527       Если (OppositeVids.B != FDynamicMesh3::InvalidID && abs(PlaneThroughClosestEdge.DistanceTo(Mesh->GetVertex(OppositeVids.B))) < KINDA_SMALL_NUMBER)
530         Объявляет — int GroupId = TopologyProvider->GetGroupIDForTriangle(Edge.Tri.B);
531         Если (!AddedGroups.Contains(GroupId))
533           Вызывает ResultOut.SelectedGroupIDs.Add(GroupId)
534           Вызывает AddedGroups.Add(GroupId)
541   Если (AddedGroups.Num() > 0)
543     Возвращает true
548 Если (Settings.bEnableEdgeHits)
550   Если (Settings.bSelectDownRay)
552     Перебор — for (const FIndex2i& ElementTuple : DownRayElements)
554       Вызывает ResultOut.SelectedEdgeIDs.Add(ElementTuple.A)
557   Иначе
559     Вызывает ResultOut.SelectedEdgeIDs.Add(ClosestElement->ID)
562   Если (EdgeSegmentIdOut)
564     Записывает в *EdgeSegmentIdOut значение ClosestElement->PolySegmentIdx
567   Возвращает true
569 Возвращает false
```

<a id="sym-672949"></a>

## FMeshTopologySelector::DoEdgeBasedSelection::__anonb1696f9d0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 385 · function

```
FMeshTopologySelector::DoEdgeBasedSelection::__anonb1696f9d0502(const FVector3d& A, const FVector3d& B)
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [this]
385 Возвращает PointsWithinToleranceTest(A, B, 1.0)
```

<a id="sym-672950"></a>

## IsOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 572 · function

```
bool IsOccluded(const FGeometrySet3::FNearest & ClosestElement,const FVector3d & ViewOrigin,const FDynamicMeshAABBTree3 * Spatial,bool bBackFacesOcclude)
```

Возвращает результат IsOccluded с аргументами ClosestElement.NearestGeoPoint, ViewOrigin, Spatial, bBackFacesOcclude. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–576

```
575 Возвращает IsOccluded(ClosestElement.NearestGeoPoint, ViewOrigin, Spatial, bBackFacesOcclude)
```

<a id="sym-672951"></a>

## IsOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 578 · function

```
bool IsOccluded(const FVector3d & Point,const FVector3d & ViewOrigin,const FDynamicMeshAABBTree3 * Spatial,bool bBackFacesOcclude)
```

AST · строки 578–601

```
582 Объявляет — FRay3d ToEyeRay(Point, UE::Geometry::Normalized(ViewOrigin - Point), true);
583 Обновляет ToEyeRay.Origin операцией += с (double)(100 * FMathf::ZeroTolerance) * ToEyeRay.Direction
585 Объявляет — IMeshSpatial::FQueryOptions QueryOptions;
586 Если (!bBackFacesOcclude)
590   Записывает в QueryOptions.TriangleFilterF значение [Spatial, &ToEyeRay](int32 Tid) { return Spatial->GetMesh()->GetTriNormal(Tid).Dot(ToEyeRay.Direction) > 0; }
596 Если (Spatial->FindNearestHitTriangle(ToEyeRay, QueryOptions) >= 0)
598   Возвращает true
600 Возвращает false
```

<a id="sym-672952"></a>

## IsOccluded::__anonb1696f9d0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 591 · function

```
IsOccluded::__anonb1696f9d0602(int32 Tid)
```

Лямбда AST · строки 591–593

```
590 Захват лямбды — [Spatial, &ToEyeRay]
592 Возвращает Spatial->GetMesh()->GetTriNormal(Tid).Dot(ToEyeRay.Direction) > 0
```

<a id="sym-672953"></a>

## FMeshTopologySelector::FindSelectedElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 603 · function

```
bool FMeshTopologySelector::FindSelectedElement(const FSelectionSettings & Settings,const FCameraRectangle & CameraRectangle,FTransform3d TargetTransform,FGroupTopologySelection & ResultOut,TMap<int32,bool> * TriIsOccludedCache)
```

AST · строки 603–788

```
612 Вызывает ResultOut.Clear()
613 Объявляет — FDynamicMeshAABBTree3* Spatial = GetSpatial();
616 Объявляет — FVector3d LocalCameraOrigin = TargetTransform.InverseTransformPosition((FVector3d)CameraRectangle.CameraState.Position);
619 Если (Settings.bEnableCornerHits)
621   Вызывает GeometrySet.ParallelFindAllPointsSatisfying( [&CameraRectangle, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial] (const FVector3d& PointPosition) { FVector TransformedPoint = TargetTransform.TransformPosition(PointPosition); return CameraRectangle.IsProjectedPointInRectangle(TransformedPoint) && (Settings.bIgnoreOcclusion || !IsOccluded(PointPosition, LocalCameraOrigin, Spatial, Settings.bHitBackFaces)); }, ResultOut.SelectedCornerIDs)
634 Если (ResultOut.SelectedCornerIDs.IsEmpty() && Settings.bEnableEdgeHits)
636   Вызывает GeometrySet.ParallelFindAllCurvesSatisfying( [&CameraRectangle, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial](const FPolyline3d& Curve) { // Testing occlusion properly seems like it would be a pain, so we'll just consider something occluded // if one of the endpoints is occluded. This will handle the common case of not wanting to select a // hidden edge that is connected to a visible corner. if (!Settings.bIgnoreOcclusion && (IsOccluded(Curve.Start(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces) || IsOccluded(Curve.End(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces))) { return false; } // Check whether any of the component segments intersect the rectangle const TArray<FVector3d>& Verts = Curve.GetVertices(); FVector3d CurrentVert = TargetTransform.TransformPosition(Verts[0]); for (int32 i = 1; i < Verts.Num(); ++i) { FVector3d NextVert = TargetTransform.TransformPosition(Verts[i]); if (CameraRectangle.IsProjectedSegmentIntersectingRectangle((FVector)CurrentVert, (FVector)NextVert)) { return true; } CurrentVert = NextVert; } return false; }, ResultOut.SelectedEdgeIDs)
666 Если (Settings.bEnableFaceHits && ResultOut.IsEmpty())
672   Объявляет — FConvexVolume WorldSpaceFrustum = CameraRectangle.FrustumAsConvexVolume();
673   Объявляет — FMatrix InverseTargetTransform(FTransform(TargetTransform).ToInverseMatrixWithScale());
675   Объявляет — FConvexVolume LocalFrustum;
676   Вызывает LocalFrustum.Planes.Empty(6)
677   Перебор — for (const FPlane& Plane : WorldSpaceFrustum.Planes)
679     Вызывает LocalFrustum.Planes.Add(Plane.TransformBy(InverseTargetTransform))
681   Вызывает LocalFrustum.Init()
683   Объявляет — FDynamicMeshAABBTree3::FTreeTraversal Traversal;
688   Объявляет — int CurrentDepth = -1;
689   Объявляет — int CurrentSelectAllDepth = TNumericLimits<int>::Max();
691   Записывает в Traversal.NextBoxF значение [&LocalFrustum, &CurrentDepth, &CurrentSelectAllDepth](const FAxisAlignedBox3d& Box, int Depth) { CurrentDepth = Depth; if (Depth > CurrentSelectAllDepth) { // We're currently inside a fully-selected box return true; } // Reset CurrentSelectAllDepth because we must have left the cotained subtree (if it was set to begin with) CurrentSelectAllDepth = TNumericLimits<int>::Max(); bool bFullyContained = false; bool bIntersects = LocalFrustum.IntersectBox(Box.Center(), Box.Extents(), bFullyContained); if (bFullyContained) { CurrentSelectAllDepth = Depth; } return bIntersects; }
712   Записывает в Traversal.NextTriangleF значение [this, &ResultOut, &CurrentDepth, &CurrentSelectAllDepth, &LocalFrustum, &LocalCameraOrigin, &Spatial, &Settings, TriIsOccludedCache](int Tid) { int32 TriGroupID = TopologyProvider->GetGroupIDForTriangle(Tid); // If this group already got selected, no need to do anything else. Helps avoid some occlusion tests. if (ResultOut.SelectedGroupIDs.Contains(TriGroupID)) { return; } // Apply frustum check. Skip if box was fully in frustum if (!(CurrentDepth >= CurrentSelectAllDepth)) { // TODO: This isn't an ideal way to check whether the triangle is inside the frustum because FPoly is
				// an old class that we probably want to avoid using. It's fine enough here, but it should be replaced. // Related note: It may be tempting to just check for containment of the centroid, but we probably don't
				// want to do that because it makes selection behavior dependent on the tesselation of the underlying
				// group. I.e. a remeshed cube face ends up being much more reliable to select than one made of two triangles 
				// where a marquee select of even the group center could fail if it's between the tri centroids. FIndex3i TriVids = Mesh->GetTriangle(Tid); FPoly TrianglePolygon; TrianglePolygon.Init(); for (int i = 0; i < 3; ++i) { TrianglePolygon.Vertices.Add((FVector3f)Mesh->GetVertex(TriVids[i])); } if (!LocalFrustum.ClipPolygon(TrianglePolygon)) { // Triangle was fully outside the frustum return; } } // Apply occlusion filter. Note that the back face filter is applied via TriangleFilterF in the traversal. if (!Settings.bIgnoreOcclusion) { bool bTriangleIsOccluded = false; // See if we've already calculated occlusion for this tri. bool* CachedOcclusion = TriIsOccludedCache->Find(Tid); if (CachedOcclusion) { bTriangleIsOccluded = *CachedOcclusion; } else { bTriangleIsOccluded = IsOccluded(Mesh->GetTriCentroid(Tid), LocalCameraOrigin, Spatial, Settings.bHitBackFaces); TriIsOccludedCache->Add(Tid, bTriangleIsOccluded); } if (bTriangleIsOccluded) { return; } } ResultOut.SelectedGroupIDs.Add(TriGroupID); }
775   Объявляет — IMeshSpatial::FQueryOptions Options;
776   Если (!Settings.bHitBackFaces)
778     Записывает в Options.TriangleFilterF значение [this, &LocalCameraOrigin](int32 Tid) { return Mesh->GetTriNormal(Tid).Dot(Mesh->GetVertex(Mesh->GetTriangle(Tid)[0]) - LocalCameraOrigin) < 0; }
784   Вызывает Spatial->DoTraversal(Traversal, Options)
787 Возвращает !ResultOut.IsEmpty()
```

<a id="sym-672954"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 624 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0702(const FVector3d& PointPosition)
```

Лямбда AST · строки 624–629

```
622 Захват лямбды — [&CameraRectangle, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial]
625 Объявляет — FVector TransformedPoint = TargetTransform.TransformPosition(PointPosition);
626 Возвращает CameraRectangle.IsProjectedPointInRectangle(TransformedPoint) && (Settings.bIgnoreOcclusion || !IsOccluded(PointPosition, LocalCameraOrigin, Spatial, Settings.bHitBackFaces))
```

<a id="sym-672955"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 638 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0802(const FPolyline3d& Curve)
```

Лямбда AST · строки 638–662

```
637 Захват лямбды — [&CameraRectangle, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial]
642 Если (!Settings.bIgnoreOcclusion && (IsOccluded(Curve.Start(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces) || IsOccluded(Curve.End(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces)))
646   Возвращает false
650 Объявляет — const TArray<FVector3d>& Verts = Curve.GetVertices();
651 Объявляет — FVector3d CurrentVert = TargetTransform.TransformPosition(Verts[0]);
652 Цикл — for (int32 i = 1; i < Verts.Num(); ++i)
654   Объявляет — FVector3d NextVert = TargetTransform.TransformPosition(Verts[i]);
655   Если (CameraRectangle.IsProjectedSegmentIntersectingRectangle((FVector)CurrentVert, (FVector)NextVert))
657     Возвращает true
659   Записывает в CurrentVert значение NextVert
661 Возвращает false
```

<a id="sym-672956"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 692 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0902(const FAxisAlignedBox3d& Box, int Depth)
```

Лямбда AST · строки 692–710

```
691 Захват лямбды — [&LocalFrustum, &CurrentDepth, &CurrentSelectAllDepth]
693 Записывает в CurrentDepth значение Depth
694 Если (Depth > CurrentSelectAllDepth)
697   Возвращает true
700 Записывает в CurrentSelectAllDepth значение TNumericLimits<int>::Max()
702 Объявляет — bool bFullyContained = false;
703 Объявляет — bool bIntersects = LocalFrustum.IntersectBox(Box.Center(), Box.Extents(), bFullyContained);
705 Если (bFullyContained)
707   Записывает в CurrentSelectAllDepth значение Depth
709 Возвращает bIntersects
```

<a id="sym-672957"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 715 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0a02(int Tid)
```

Лямбда AST · строки 715–772

```
713 Захват лямбды — [this, &ResultOut, &CurrentDepth, &CurrentSelectAllDepth, &LocalFrustum, &LocalCameraOrigin, &Spatial, &Settings, TriIsOccludedCache]
716 Объявляет — int32 TriGroupID = TopologyProvider->GetGroupIDForTriangle(Tid);
719 Если (ResultOut.SelectedGroupIDs.Contains(TriGroupID))
721   Завершает вызов без значения
725 Если (!(CurrentDepth >= CurrentSelectAllDepth))
733   Объявляет — FIndex3i TriVids = Mesh->GetTriangle(Tid);
734   Объявляет — FPoly TrianglePolygon;
735   Вызывает TrianglePolygon.Init()
736   Цикл — for (int i = 0; i < 3; ++i)
738     Вызывает TrianglePolygon.Vertices.Add((FVector3f)Mesh->GetVertex(TriVids[i]))
741   Если (!LocalFrustum.ClipPolygon(TrianglePolygon))
744     Завершает вызов без значения
749 Если (!Settings.bIgnoreOcclusion)
751   Объявляет — bool bTriangleIsOccluded = false;
754   Объявляет — bool* CachedOcclusion = TriIsOccludedCache->Find(Tid);
755   Если (CachedOcclusion)
757     Записывает в bTriangleIsOccluded значение *CachedOcclusion
759   Иначе
761     Записывает в bTriangleIsOccluded значение IsOccluded(Mesh->GetTriCentroid(Tid), LocalCameraOrigin, Spatial, Settings.bHitBackFaces)
762     Вызывает TriIsOccludedCache->Add(Tid, bTriangleIsOccluded)
765   Если (bTriangleIsOccluded)
767     Завершает вызов без значения
771 Вызывает ResultOut.SelectedGroupIDs.Add(TriGroupID)
```

<a id="sym-672958"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 779 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0b02(int32 Tid)
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [this, &LocalCameraOrigin]
780 Возвращает Mesh->GetTriNormal(Tid).Dot(Mesh->GetVertex(Mesh->GetTriangle(Tid)[0]) - LocalCameraOrigin) < 0
```

<a id="sym-672959"></a>

## FMeshTopologySelector::FindSelectedElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 790 · function

```
bool FMeshTopologySelector::FindSelectedElement(const FSelectionSettings & Settings,const FCameraPolyLasso & CameraLasso,FTransform3d TargetTransform,FGroupTopologySelection & ResultOut,TMap<int32,bool> * TriIsOccludedCache)
```

AST · строки 790–988

```
799 Вызывает ResultOut.Clear()
800 Объявляет — FDynamicMeshAABBTree3* Spatial = GetSpatial();
803 Объявляет — const FVector3d LocalCameraOrigin = TargetTransform.InverseTransformPosition((FVector3d)CameraLasso.CameraOrigin);
805 Объявляет — auto IsPointInsidePolyLine = [](const TArray<FVector2D>& InPolyLine, const FVector2D& Vertex2DPos) { const int32 NumPolyPoints = InPolyLine.Num(); if (NumPolyPoints > 0) { double WindingSum = 0; FVector2D Prev = (InPolyLine[0] - Vertex2DPos); FVector2D Curr = FVector2D::Zero(); for (int32 PointIndex = 1; PointIndex < NumPolyPoints; ++PointIndex) { Curr = (InPolyLine[PointIndex] - Vertex2DPos); WindingSum += (double)FMathf::Atan2(Prev.X * Curr.Y - Prev.Y * Curr.X, Prev.X * Curr.X + Prev.Y * Curr.Y); Prev = Curr; } WindingSum /= FMathd::TwoPi; return FMathd::Abs(WindingSum) > 0.3; } return false; };
825 Объявляет — auto VertexFilter = [&CameraLasso, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial, &IsPointInsidePolyLine] (const FVector3d& PointPosition) { const FVector TransformedPoint = TargetTransform.TransformPosition(PointPosition); const FVector2D Vertex2DPos = CameraLasso.GetProjectedPoint(TransformedPoint); const bool bIsInside = IsPointInsidePolyLine(CameraLasso.Polyline, Vertex2DPos); return bIsInside && (Settings.bIgnoreOcclusion || !IsOccluded(PointPosition, LocalCameraOrigin, Spatial, Settings.bHitBackFaces)); };
838 Если (Settings.bEnableCornerHits)
840   Вызывает GeometrySet.ParallelFindAllPointsSatisfying(VertexFilter, ResultOut.SelectedCornerIDs)
843 Объявляет — auto SegmentIntersectPolyLine = [IsPointInsidePolyLine](const TArray<FVector2D>& InPolyLine, const FSegment2d& Segment2D, bool TestPoints = true) { if (IsPointInsidePolyLine(InPolyLine, Segment2D.StartPoint())) { return true; } if (IsPointInsidePolyLine(InPolyLine, Segment2D.EndPoint())) { return true; } const int32 NumPolyPoints = InPolyLine.Num(); if (NumPolyPoints > 1) { for (int32 PointIndex = 1; PointIndex < NumPolyPoints; ++PointIndex) { const FSegment2d PolyLineSegment(InPolyLine[PointIndex - 1], InPolyLine[PointIndex]); if (PolyLineSegment.Intersects(Segment2D)) { return true; } } } return false; };
869 Объявляет — auto CurveFilter = [&CameraLasso, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial, SegmentIntersectPolyLine](const FPolyline3d& Curve) { // Testing occlusion properly seems like it would be a pain, so we'll just consider something occluded // if one of the endpoints is occluded. This will handle the common case of not wanting to select a // hidden edge that is connected to a visible corner. if (!Settings.bIgnoreOcclusion && (IsOccluded(Curve.Start(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces) || IsOccluded(Curve.End(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces))) { return false; } // Check whether any of the component segments intersect the rectangle const TArray<FVector3d>& Verts = Curve.GetVertices(); FVector2D CurrentVert = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Verts[0])); for (int32 VertIndex = 1; VertIndex < Verts.Num(); ++VertIndex) { const FVector2D NextVert = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Verts[VertIndex])); const FSegment2d Segment(CurrentVert, NextVert); if (SegmentIntersectPolyLine(CameraLasso.Polyline, Segment)) { // We consider an edge non occluded if at least one point is not // This is not perfect but it is a good approximation most most use case and still remain easy to evaluate if (Settings.bIgnoreOcclusion || !IsOccluded(Verts[VertIndex - 1], LocalCameraOrigin, Spatial, Settings.bHitBackFaces) || !IsOccluded(Verts[VertIndex], LocalCameraOrigin, Spatial, Settings.bHitBackFaces) ) { return true; } } CurrentVert = NextVert; } return false; };
906 Если (ResultOut.SelectedCornerIDs.IsEmpty() && Settings.bEnableEdgeHits)
908   Вызывает GeometrySet.ParallelFindAllCurvesSatisfying(CurveFilter, ResultOut.SelectedEdgeIDs)
911 Если (Settings.bEnableFaceHits && ResultOut.IsEmpty() && Mesh && TopologyProvider)
914   Объявляет — auto TriangleIntersectPolyLine = [IsPointInsidePolyLine](const TArray<FVector2D>& InPolyLine, const FVector2D& Vtx0, const FVector2D& Vtx1, const FVector2D& Vtx2) { const int32 NumPolyPoints = InPolyLine.Num(); if (NumPolyPoints > 1) { const FSegment2d Segment0(Vtx0, Vtx1); const FSegment2d Segment1(Vtx1, Vtx2); const FSegment2d Segment2(Vtx2, Vtx0); FVector WindingSums{ 0,0,0 }; for (int32 PointIndex = 1; PointIndex < NumPolyPoints; ++PointIndex) { const FVector2d PrevVert = InPolyLine[PointIndex - 1]; const FVector2d CurrVert = InPolyLine[PointIndex + 0]; const FSegment2d PolyLineSegment(PrevVert, CurrVert); if (PolyLineSegment.Intersects(Segment0) || PolyLineSegment.Intersects(Segment1) || PolyLineSegment.Intersects(Segment2) ) { return true; } const FVector2d Prev0 = PrevVert - Vtx0; const FVector2d Curr0 = CurrVert - Vtx0; WindingSums[0] += (double)FMathf::Atan2(Prev0.X * Curr0.Y - Prev0.Y * Curr0.X, Prev0.X * Curr0.X + Prev0.Y * Curr0.Y); const FVector2d Prev1 = PrevVert - Vtx1; const FVector2d Curr1 = CurrVert - Vtx1; WindingSums[1] += (double)FMathf::Atan2(Prev1.X * Curr1.Y - Prev1.Y * Curr1.X, Prev1.X * Curr1.X + Prev1.Y * Curr1.Y); const FVector2d Prev2 = PrevVert - Vtx2; const FVector2d Curr2 = CurrVert - Vtx2; WindingSums[2] += (double)FMathf::Atan2(Prev2.X * Curr2.Y - Prev2.Y * Curr2.X, Prev2.X * Curr2.X + Prev2.Y * Curr2.Y); } WindingSums /= FMathd::TwoPi; return( FMathd::Abs(WindingSums[0]) > 0.3 || FMathd::Abs(WindingSums[1]) > 0.3 || FMathd::Abs(WindingSums[2]) > 0.3 ); } return false; };
956   Объявляет — const int32 MaxTriangleID = Mesh->MaxTriangleID();
958   Объявляет — TArray<bool> SelectedTriangles;
959   Вызывает SelectedTriangles.Init(false, MaxTriangleID)
961   Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, &SelectedTriangles/*, &VerticesInLasso*/, TriangleIntersectPolyLine, &CameraLasso, &TargetTransform](int32 TriId) { if (Mesh->IsTriangle(TriId)) { const FIndex3i TriIndices = Mesh->GetTriangle(TriId); const FVector2D Vtx0 = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Mesh->GetVertex(TriIndices[0]))); const FVector2D Vtx1 = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Mesh->GetVertex(TriIndices[1]))); const FVector2D Vtx2 = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Mesh->GetVertex(TriIndices[2]))); if (TriangleIntersectPolyLine(CameraLasso.Polyline, Vtx0, Vtx1, Vtx2)) { SelectedTriangles[TriId] = true; } } })
978   Цикл — for (int32 TriId = 0; TriId < MaxTriangleID; ++TriId)
980     Если (SelectedTriangles[TriId])
982       Вызывает ResultOut.SelectedGroupIDs.Add(TopologyProvider->GetGroupIDForTriangle(TriId))
987 Возвращает !ResultOut.IsEmpty()
```

<a id="sym-672960"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 806 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0c02(const TArray<FVector2D>& InPolyLine, const FVector2D& Vertex2DPos)
```

Лямбда AST · строки 806–823

```
805 Захват лямбды — []
807 Объявляет — const int32 NumPolyPoints = InPolyLine.Num();
808 Если (NumPolyPoints > 0)
810   Объявляет — double WindingSum = 0;
811   Объявляет — FVector2D Prev = (InPolyLine[0] - Vertex2DPos);
812   Объявляет — FVector2D Curr = FVector2D::Zero();
813   Цикл — for (int32 PointIndex = 1; PointIndex < NumPolyPoints; ++PointIndex)
815     Записывает в Curr значение (InPolyLine[PointIndex] - Vertex2DPos)
816     Обновляет WindingSum операцией += с (double)FMathf::Atan2(Prev.X * Curr.Y - Prev.Y * Curr.X, Prev.X * Curr.X + Prev.Y * Curr.Y)
817     Записывает в Prev значение Curr
819   Обновляет WindingSum операцией /= с FMathd::TwoPi
820   Возвращает FMathd::Abs(WindingSum) > 0.3
822 Возвращает false
```

<a id="sym-672961"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 828 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0d02(const FVector3d& PointPosition)
```

Лямбда AST · строки 828–835

```
825 Захват лямбды — [&CameraLasso, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial, &IsPointInsidePolyLine]
829 Объявляет — const FVector TransformedPoint = TargetTransform.TransformPosition(PointPosition);
830 Объявляет — const FVector2D Vertex2DPos = CameraLasso.GetProjectedPoint(TransformedPoint);
831 Объявляет — const bool bIsInside = IsPointInsidePolyLine(CameraLasso.Polyline, Vertex2DPos);
832 Возвращает bIsInside && (Settings.bIgnoreOcclusion || !IsOccluded(PointPosition, LocalCameraOrigin, Spatial, Settings.bHitBackFaces))
```

<a id="sym-672962"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 844 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0e02(const TArray<FVector2D>& InPolyLine, const FSegment2d& Segment2D, bool TestPoints = true)
```

Лямбда AST · строки 844–867

```
843 Захват лямбды — [IsPointInsidePolyLine]
845 Если (IsPointInsidePolyLine(InPolyLine, Segment2D.StartPoint()))
847   Возвращает true
849 Если (IsPointInsidePolyLine(InPolyLine, Segment2D.EndPoint()))
851   Возвращает true
854 Объявляет — const int32 NumPolyPoints = InPolyLine.Num();
855 Если (NumPolyPoints > 1)
857   Цикл — for (int32 PointIndex = 1; PointIndex < NumPolyPoints; ++PointIndex)
859     Объявляет — const FSegment2d PolyLineSegment(InPolyLine[PointIndex - 1], InPolyLine[PointIndex]);
860     Если (PolyLineSegment.Intersects(Segment2D))
862       Возвращает true
866 Возвращает false
```

<a id="sym-672963"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 870 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d0f02(const FPolyline3d& Curve)
```

Лямбда AST · строки 870–903

```
869 Захват лямбды — [&CameraLasso, &TargetTransform, &Settings, &LocalCameraOrigin, Spatial, SegmentIntersectPolyLine]
874 Если (!Settings.bIgnoreOcclusion && (IsOccluded(Curve.Start(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces) || IsOccluded(Curve.End(), LocalCameraOrigin, Spatial, Settings.bHitBackFaces)))
878   Возвращает false
882 Объявляет — const TArray<FVector3d>& Verts = Curve.GetVertices();
883 Объявляет — FVector2D CurrentVert = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Verts[0]));
884 Цикл — for (int32 VertIndex = 1; VertIndex < Verts.Num(); ++VertIndex)
886   Объявляет — const FVector2D NextVert = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Verts[VertIndex]));
887   Объявляет — const FSegment2d Segment(CurrentVert, NextVert);
888   Если (SegmentIntersectPolyLine(CameraLasso.Polyline, Segment))
892     Если (Settings.bIgnoreOcclusion || !IsOccluded(Verts[VertIndex - 1], LocalCameraOrigin, Spatial, Settings.bHitBackFaces) || !IsOccluded(Verts[VertIndex], LocalCameraOrigin, Spatial, Settings.bHitBackFaces) )
897       Возвращает true
900   Записывает в CurrentVert значение NextVert
902 Возвращает false
```

<a id="sym-672964"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d1002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 915 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d1002(const TArray<FVector2D>& InPolyLine, const FVector2D& Vtx0, const FVector2D& Vtx1, const FVector2D& Vtx2)
```

Лямбда AST · строки 915–954

```
914 Захват лямбды — [IsPointInsidePolyLine]
916 Объявляет — const int32 NumPolyPoints = InPolyLine.Num();
917 Если (NumPolyPoints > 1)
919   Объявляет — const FSegment2d Segment0(Vtx0, Vtx1);
920   Объявляет — const FSegment2d Segment1(Vtx1, Vtx2);
921   Объявляет — const FSegment2d Segment2(Vtx2, Vtx0);
923   Объявляет — FVector WindingSums{ 0,0,0 };
924   Цикл — for (int32 PointIndex = 1; PointIndex < NumPolyPoints; ++PointIndex)
926     Объявляет — const FVector2d PrevVert = InPolyLine[PointIndex - 1];
927     Объявляет — const FVector2d CurrVert = InPolyLine[PointIndex + 0];
928     Объявляет — const FSegment2d PolyLineSegment(PrevVert, CurrVert);
929     Если (PolyLineSegment.Intersects(Segment0) || PolyLineSegment.Intersects(Segment1) || PolyLineSegment.Intersects(Segment2) )
933       Возвращает true
935     Объявляет — const FVector2d Prev0 = PrevVert - Vtx0;
936     Объявляет — const FVector2d Curr0 = CurrVert - Vtx0;
937     Обновляет WindingSums[0] операцией += с (double)FMathf::Atan2(Prev0.X * Curr0.Y - Prev0.Y * Curr0.X, Prev0.X * Curr0.X + Prev0.Y * Curr0.Y)
938     Объявляет — const FVector2d Prev1 = PrevVert - Vtx1;
939     Объявляет — const FVector2d Curr1 = CurrVert - Vtx1;
940     Обновляет WindingSums[1] операцией += с (double)FMathf::Atan2(Prev1.X * Curr1.Y - Prev1.Y * Curr1.X, Prev1.X * Curr1.X + Prev1.Y * Curr1.Y)
941     Объявляет — const FVector2d Prev2 = PrevVert - Vtx2;
942     Объявляет — const FVector2d Curr2 = CurrVert - Vtx2;
943     Обновляет WindingSums[2] операцией += с (double)FMathf::Atan2(Prev2.X * Curr2.Y - Prev2.Y * Curr2.X, Prev2.X * Curr2.X + Prev2.Y * Curr2.Y)
945   Обновляет WindingSums операцией /= с FMathd::TwoPi
947   Возвращает ( FMathd::Abs(WindingSums[0]) > 0.3 || FMathd::Abs(WindingSums[1]) > 0.3 || FMathd::Abs(WindingSums[2]) > 0.3 )
953 Возвращает false
```

<a id="sym-672965"></a>

## FMeshTopologySelector::FindSelectedElement::__anonb1696f9d1102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/MeshTopologySelector.cpp, строка 963 · function

```
FMeshTopologySelector::FindSelectedElement::__anonb1696f9d1102(int32 TriId)
```

Лямбда AST · строки 963–975

```
962 Захват лямбды — [this, &SelectedTriangles/*, &VerticesInLasso*/, TriangleIntersectPolyLine, &CameraLasso, &TargetTransform]
964 Если (Mesh->IsTriangle(TriId))
966   Объявляет — const FIndex3i TriIndices = Mesh->GetTriangle(TriId);
967   Объявляет — const FVector2D Vtx0 = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Mesh->GetVertex(TriIndices[0])));
968   Объявляет — const FVector2D Vtx1 = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Mesh->GetVertex(TriIndices[1])));
969   Объявляет — const FVector2D Vtx2 = CameraLasso.GetProjectedPoint(TargetTransform.TransformPosition(Mesh->GetVertex(TriIndices[2])));
970   Если (TriangleIntersectPolyLine(CameraLasso.Polyline, Vtx0, Vtx1, Vtx2))
972     Записывает в SelectedTriangles[TriId] значение true
```

<a id="sym-672966"></a>

## PolygonSelectionMechanicLocals::ToGeometryElementType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 21 · function

```
EGeometryElementType PolygonSelectionMechanicLocals::ToGeometryElementType(const FGroupTopologySelection & Selection)
```

AST · строки 21–32

```
23 Если (!Selection.SelectedCornerIDs.IsEmpty())
25   Возвращает EGeometryElementType::Vertex
27 Иначе
27   Если (!Selection.SelectedEdgeIDs.IsEmpty())
29     Возвращает EGeometryElementType::Edge
31 Возвращает EGeometryElementType::Face
```

<a id="sym-672967"></a>

## UPolygonSelectionMechanicProperties::GrowSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 37 · function

```
void UPolygonSelectionMechanicProperties::GrowSelection()
```

AST · строки 37–43

```
39 Если (UPolygonSelectionMechanic* PolygonMechanic = Cast<UPolygonSelectionMechanic>(Mechanic.Get()))
41   Вызывает PolygonMechanic->GrowSelection(/*bAsTriangleTopology*/ true)
```

<a id="sym-672968"></a>

## UPolygonSelectionMechanicProperties::ShrinkSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 45 · function

```
void UPolygonSelectionMechanicProperties::ShrinkSelection()
```

AST · строки 45–51

```
47 Если (UPolygonSelectionMechanic* PolygonMechanic = Cast<UPolygonSelectionMechanic>(Mechanic.Get()))
49   Вызывает PolygonMechanic->ShrinkSelection(/*bAsTriangleTopology*/ true)
```

<a id="sym-672969"></a>

## UPolygonSelectionMechanicProperties::FloodSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 53 · function

```
void UPolygonSelectionMechanicProperties::FloodSelection()
```

AST · строки 53–59

```
55 Если (UPolygonSelectionMechanic* PolygonMechanic = Cast<UPolygonSelectionMechanic>(Mechanic.Get()))
57   Вызывает PolygonMechanic->FloodSelection()
```

<a id="sym-672970"></a>

## UPolygonSelectionMechanicProperties::ConvertToBorder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 61 · function

```
void UPolygonSelectionMechanicProperties::ConvertToBorder()
```

AST · строки 61–67

```
63 Если (UPolygonSelectionMechanic* PolygonMechanic = Cast<UPolygonSelectionMechanic>(Mechanic.Get()))
65   Вызывает PolygonMechanic->ConvertSelectionToBorderVertices(/*bAsTriangleTopology*/ true)
```

<a id="sym-672971"></a>

## UPolygonSelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 71 · function

```
void UPolygonSelectionMechanic::Initialize(const FDynamicMesh3 * MeshIn,FTransform3d TargetTransformIn,UWorld * WorldIn,const FGroupTopology * TopologyIn,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFuncIn)
```

AST · строки 71–82

```
78 Записывает в Topology значение TopologyIn
79 Записывает в TopoSelector значение MakeShared<FGroupTopologySelector>(MeshIn, TopologyIn)
81 Вызывает UMeshTopologySelectionMechanic::Initialize(MeshIn, TargetTransformIn, WorldIn, GetSpatialSourceFuncIn)
```

<a id="sym-672972"></a>

## UPolygonSelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 84 · function

```
void UPolygonSelectionMechanic::Initialize(UDynamicMeshComponent * MeshComponentIn,const FGroupTopology * TopologyIn,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFuncIn)
```

AST · строки 84–94

```
89 Вызывает Initialize(MeshComponentIn->GetMesh(), (FTransform3d)MeshComponentIn->GetComponentTransform(), MeshComponentIn->GetWorld(), TopologyIn, GetSpatialSourceFuncIn)
```

<a id="sym-672973"></a>

## UPolygonSelectionMechanic::CreateProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 96 · function

```
UMeshTopologySelectionMechanicProperties * UPolygonSelectionMechanic::CreateProperties()
```

AST · строки 96–99

```
98 Возвращает NewObject<UPolygonSelectionMechanicProperties>(this)
```

<a id="sym-672974"></a>

## UPolygonSelectionMechanic::GetSelection_AsGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 101 · function

```
void UPolygonSelectionMechanic::GetSelection_AsGroupTopology(UE::Geometry::FGeometrySelection & SelectionOut,const FCompactMaps * CompactMapsToApply) const
```

AST · строки 101–162

```
103 Объявляет — const FGroupTopologySelection& CurSelection = PersistentSelection;
104 Если (SelectionOut.TopologyType != EGeometryTopologyType::Polygroup)
106   Завершает вызов без значения
108 Если (SelectionOut.ElementType == EGeometryElementType::Vertex)
110   Перебор — for (int32 CornerID : CurSelection.SelectedCornerIDs)
112     Объявляет — int32 VertexID = Topology->GetCornerVertexID(CornerID);
113     Если (CompactMapsToApply != nullptr)
115       Записывает в VertexID значение CompactMapsToApply->GetVertexMapping(VertexID)
117     Вызывает SelectionOut.Selection.Add( FGeoSelectionID(VertexID, CornerID).Encoded() )
120 Иначе
120   Если (SelectionOut.ElementType == EGeometryElementType::Edge)
122     Если ( CompactMapsToApply == nullptr )
124       Перебор — for (int32 GroupEdgeID : CurSelection.SelectedEdgeIDs)
126         Объявляет — const TArray<int>& GroupEdge = Topology->GetGroupEdgeEdges(GroupEdgeID);
127         Объявляет — FMeshTriEdgeID TriEdgeID = Topology->GetMesh()->GetTriEdgeIDFromEdgeID(GroupEdge[0]);
128         Вызывает SelectionOut.Selection.Add( FGeoSelectionID(TriEdgeID.Encoded(), GroupEdgeID).Encoded() )
131     Иначе
133       Перебор — for (int32 GroupEdgeID : CurSelection.SelectedEdgeIDs)
135         Объявляет — const TArray<int>& GroupEdgeVerts = Topology->GetGroupEdgeVertices(GroupEdgeID);
136         Если (GroupEdgeVerts.Num() > 1)
138           Объявляет — int32 VID0 = CompactMapsToApply->GetVertexMapping(GroupEdgeVerts[0]);
139           Объявляет — int32 VID1 = CompactMapsToApply->GetVertexMapping(GroupEdgeVerts[1]);
140           Объявляет — int32 FoundEID = Topology->GetMesh()->FindEdge(VID0, VID1);
141           Если (FoundEID != IndexConstants::InvalidID)
143             Объявляет — FMeshTriEdgeID TriEdgeID = Topology->GetMesh()->GetTriEdgeIDFromEdgeID(FoundEID);
144             Вызывает SelectionOut.Selection.Add(FGeoSelectionID(TriEdgeID.Encoded(), GroupEdgeID).Encoded())
150   Иначе
150     Если (SelectionOut.ElementType == EGeometryElementType::Face)
152       Перебор — for (int32 GroupID : CurSelection.SelectedGroupIDs)
154         Объявляет — const FGroupTopology::FGroup* GroupFace = Topology->FindGroupByID(GroupID);
155         Если ( GroupFace )
157           Объявляет — FGeoSelectionID ID = FGeoSelectionID(GroupFace->Triangles[0], GroupFace->GroupID);
158           Вызывает SelectionOut.Selection.Add(ID.Encoded())
```

<a id="sym-672975"></a>

## UPolygonSelectionMechanic::GetSelection_AsTriangleTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 165 · function

```
void UPolygonSelectionMechanic::GetSelection_AsTriangleTopology(UE::Geometry::FGeometrySelection & SelectionOut,const FCompactMaps * CompactMapsToApply) const
```

AST · строки 165–227

```
169 Объявляет — const FGroupTopologySelection& CurSelection = PersistentSelection;
170 Если (SelectionOut.TopologyType != EGeometryTopologyType::Triangle)
172   Завершает вызов без значения
174 Если (SelectionOut.ElementType == EGeometryElementType::Vertex)
176   Перебор — for (int32 CornerID : CurSelection.SelectedCornerIDs)
178     Объявляет — int32 VertexID = Topology->GetCornerVertexID(CornerID);
179     Если (CompactMapsToApply != nullptr)
181       Записывает в VertexID значение CompactMapsToApply->GetVertexMapping(VertexID)
183     Вызывает SelectionOut.Selection.Add( FGeoSelectionID::MeshVertex(VertexID).Encoded() )
186 Иначе
186   Если (SelectionOut.ElementType == EGeometryElementType::Edge)
188     Если ( CompactMapsToApply == nullptr )
190       Перебор — for (int32 GroupEdgeID : CurSelection.SelectedEdgeIDs)
192         Объявляет — const TArray<int>& GroupEdge = Topology->GetGroupEdgeEdges(GroupEdgeID);
193         Объявляет — FMeshTriEdgeID TriEdgeID = Topology->GetMesh()->GetTriEdgeIDFromEdgeID(GroupEdge[0]);
194         Вызывает SelectionOut.Selection.Add( FGeoSelectionID::MeshEdge(TriEdgeID).Encoded() )
197     Иначе
199       Перебор — for (int32 GroupEdgeID : CurSelection.SelectedEdgeIDs)
201         Объявляет — const TArray<int>& GroupEdgeVerts = Topology->GetGroupEdgeVertices(GroupEdgeID);
202         Если (GroupEdgeVerts.Num() > 1)
204           Объявляет — int32 VID0 = CompactMapsToApply->GetVertexMapping(GroupEdgeVerts[0]);
205           Объявляет — int32 VID1 = CompactMapsToApply->GetVertexMapping(GroupEdgeVerts[1]);
206           Объявляет — int32 FoundEID = Topology->GetMesh()->FindEdge(VID0, VID1);
207           Если (FoundEID != IndexConstants::InvalidID)
209             Объявляет — FMeshTriEdgeID TriEdgeID = Topology->GetMesh()->GetTriEdgeIDFromEdgeID(FoundEID);
210             Вызывает SelectionOut.Selection.Add(FGeoSelectionID::MeshEdge(TriEdgeID).Encoded())
216   Иначе
216     Если (SelectionOut.ElementType == EGeometryElementType::Face)
218       Перебор — for (int32 GroupID : CurSelection.SelectedGroupIDs)
220         Объявляет — const FGroupTopology::FGroup* GroupFace = Topology->FindGroupByID(GroupID);
221         Если ( GroupFace )
223           Вызывает SelectionOut.Selection.Add( FGeoSelectionID::MeshTriangle(GroupFace->Triangles[0]).Encoded() )
```

<a id="sym-672976"></a>

## UPolygonSelectionMechanic::SetSelection_AsGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 230 · function

```
void UPolygonSelectionMechanic::SetSelection_AsGroupTopology(const UE::Geometry::FGeometrySelection & Selection,const bool bBroadcastSelectionChanged)
```

AST · строки 230–290

```
232 Если (Selection.TopologyType != EGeometryTopologyType::Polygroup)
234   Завершает вызов без значения
237 Объявляет — TOptional<FGroupTopologySelection> PreviousSelection;
238 Если (bBroadcastSelectionChanged)
241   Записывает в PreviousSelection значение PersistentSelection
244 Вызывает PersistentSelection.Clear()
246 Если (Selection.ElementType == EGeometryElementType::Vertex)
248   Перебор — for (uint64 ElementID : Selection.Selection)
250     Объявляет — int32 VertexID = FGeoSelectionID(ElementID).GeometryID;
251     Объявляет — int32 CornerID = Topology->GetCornerIDFromVertexID(VertexID);
252     Если (CornerID != IndexConstants::InvalidID)
254       Вызывает PersistentSelection.SelectedCornerIDs.Add(CornerID)
258 Иначе
258   Если (Selection.ElementType == EGeometryElementType::Edge)
260     Перебор — for (uint64 ElementID : Selection.Selection)
262       Объявляет — FMeshTriEdgeID TriEdgeID(FGeoSelectionID(ElementID).GeometryID);
263       Объявляет — int32 GroupEdgeID = Topology->FindGroupEdgeID(TriEdgeID);
264       Если (GroupEdgeID != IndexConstants::InvalidID)
266         Вызывает PersistentSelection.SelectedEdgeIDs.Add(GroupEdgeID)
270   Иначе
270     Если (Selection.ElementType == EGeometryElementType::Face)
272       Перебор — for (uint64 ElementID : Selection.Selection)
274         Объявляет — int32 TriangleID = FGeoSelectionID(ElementID).GeometryID;
275         Объявляет — int32 GroupID = Topology->GetGroupID(TriangleID);
276         Если (Topology->FindGroupByID(GroupID) != nullptr)
278           Вызывает PersistentSelection.SelectedGroupIDs.Add(GroupID)
283 Если (bBroadcastSelectionChanged && ensure(PreviousSelection.IsSet()) && PersistentSelection != PreviousSelection.GetValue())
287   Операция — SelectionTimestamp++
288   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-672977"></a>

## UPolygonSelectionMechanic::SetSelection_AsTriangleTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 292 · function

```
void UPolygonSelectionMechanic::SetSelection_AsTriangleTopology(const UE::Geometry::FGeometrySelection & Selection,const bool bBroadcastSelectionChanged)
```

AST · строки 292–352

```
294 Если (Selection.TopologyType != EGeometryTopologyType::Triangle)
296   Завершает вызов без значения
299 Объявляет — TOptional<FGroupTopologySelection> PreviousSelection;
300 Если (bBroadcastSelectionChanged)
303   Записывает в PreviousSelection значение PersistentSelection
306 Вызывает PersistentSelection.Clear()
308 Если (Selection.ElementType == EGeometryElementType::Vertex)
310   Перебор — for (uint64 ElementID : Selection.Selection)
312     Объявляет — int32 VertexID = FGeoSelectionID(ElementID).GeometryID;
313     Объявляет — int32 CornerID = Topology->GetCornerIDFromVertexID(VertexID);
314     Если (CornerID != IndexConstants::InvalidID)
316       Вызывает PersistentSelection.SelectedCornerIDs.Add(CornerID)
320 Иначе
320   Если (Selection.ElementType == EGeometryElementType::Edge)
322     Перебор — for (uint64 ElementID : Selection.Selection)
324       Объявляет — FMeshTriEdgeID TriEdgeID(FGeoSelectionID(ElementID).GeometryID);
325       Объявляет — int32 GroupEdgeID = Topology->FindGroupEdgeID(TriEdgeID);
326       Если (GroupEdgeID != IndexConstants::InvalidID)
328         Вызывает PersistentSelection.SelectedEdgeIDs.Add(GroupEdgeID)
332   Иначе
332     Если (Selection.ElementType == EGeometryElementType::Face)
334       Перебор — for (uint64 ElementID : Selection.Selection)
336         Объявляет — int32 TriangleID = FGeoSelectionID(ElementID).GeometryID;
337         Объявляет — int32 GroupID = Topology->GetGroupID(TriangleID);
338         Если (Topology->FindGroupByID(GroupID) != nullptr)
340           Вызывает PersistentSelection.SelectedGroupIDs.Add(GroupID)
345 Если (bBroadcastSelectionChanged && ensure(PreviousSelection.IsSet()) && PersistentSelection != PreviousSelection.GetValue())
349   Операция — SelectionTimestamp++
350   Вызывает OnSelectionChanged.Broadcast()
```

<a id="sym-672978"></a>

## UPolygonSelectionMechanic::ExecuteActionThroughGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 354 · function

```
bool UPolygonSelectionMechanic::ExecuteActionThroughGeometrySelection(bool bAsTriangleTopology,const FText & TransactionName,TFunctionRef<bool (UE::Geometry::FGeometrySelection & SelectionToModifyInPlace)> SelectionProcessor)
```

AST · строки 354–402

```
357 Объявляет — using namespace PolygonSelectionMechanicLocals;
358 Объявляет — using namespace UE::Geometry;
360 Если (!Topology || !Topology->GetMesh())
362   Возвращает false
365 Объявляет — FGeometrySelection GeometrySelection;
366 Вызывает GeometrySelection.InitializeTypes(ToGeometryElementType(PersistentSelection), bAsTriangleTopology ? EGeometryTopologyType::Triangle : EGeometryTopologyType::Polygroup)
369 Если (bAsTriangleTopology)
371   Вызывает GetSelection_AsTriangleTopology(GeometrySelection)
373 Иначе
375   Вызывает GetSelection_AsGroupTopology(GeometrySelection)
378 Объявляет — bool bSuccess = SelectionProcessor(GeometrySelection);
379 Если (!bSuccess)
381   Возвращает false
384 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(TransactionName)
385 Вызывает BeginChange()
387 Если (bAsTriangleTopology)
389   Вызывает SetSelection_AsTriangleTopology(GeometrySelection)
391 Иначе
393   Вызывает SetSelection_AsGroupTopology(GeometrySelection)
396 Операция — SelectionTimestamp++
397 Вызывает OnSelectionChanged.Broadcast()
398 Вызывает EndChangeAndEmitIfModified()
399 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
401 Возвращает true
```

<a id="sym-672979"></a>

## UPolygonSelectionMechanic::GrowSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 404 · function

```
void UPolygonSelectionMechanic::GrowSelection(bool bAsTriangleTopology)
```

AST · строки 404–421

```
406 Объявляет — using namespace UE::Geometry;
408 Вызывает ExecuteActionThroughGeometrySelection(bAsTriangleTopology, LOCTEXT("GrowSelectionChange", "Grow Selection"), [this](FGeometrySelection& GeometrySelection) { FGeometrySelection BoundaryConnectedSelection; BoundaryConnectedSelection.InitializeTypes(GeometrySelection); bool bSuccess = MakeBoundaryConnectedSelection(*Topology->GetMesh(), Topology, GeometrySelection, [](FGeoSelectionID) { return true; }, BoundaryConnectedSelection); bSuccess = bSuccess && CombineSelectionInPlace(GeometrySelection, BoundaryConnectedSelection, UE::Geometry::EGeometrySelectionCombineModes::Add); return bSuccess; })
```

<a id="sym-672980"></a>

## UPolygonSelectionMechanic::GrowSelection::__anon2df97fd80102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 410 · function

```
UPolygonSelectionMechanic::GrowSelection::__anon2df97fd80102(FGeometrySelection& GeometrySelection)
```

Лямбда AST · строки 410–420

```
409 Захват лямбды — [this]
411 Объявляет — FGeometrySelection BoundaryConnectedSelection;
412 Вызывает BoundaryConnectedSelection.InitializeTypes(GeometrySelection)
414 Объявляет — bool bSuccess = MakeBoundaryConnectedSelection(*Topology->GetMesh(), Topology, GeometrySelection, [](FGeoSelectionID) { return true; }, BoundaryConnectedSelection);
416 Записывает в bSuccess значение bSuccess && CombineSelectionInPlace(GeometrySelection, BoundaryConnectedSelection, UE::Geometry::EGeometrySelectionCombineModes::Add)
419 Возвращает bSuccess
```

<a id="sym-672981"></a>

## UPolygonSelectionMechanic::GrowSelection::__anon2df97fd80102::__anon2df97fd80202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 415 · function

```
UPolygonSelectionMechanic::GrowSelection::__anon2df97fd80102::__anon2df97fd80202(FGeoSelectionID)
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — []
415 Возвращает true
```

<a id="sym-672982"></a>

## UPolygonSelectionMechanic::ShrinkSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 423 · function

```
void UPolygonSelectionMechanic::ShrinkSelection(bool bAsTriangleTopology)
```

AST · строки 423–440

```
425 Объявляет — using namespace UE::Geometry;
427 Вызывает ExecuteActionThroughGeometrySelection(bAsTriangleTopology, LOCTEXT("ShrinkSelectionChange", "Shrink Selection"), [this](FGeometrySelection& GeometrySelection) { FGeometrySelection BoundaryConnectedSelection; BoundaryConnectedSelection.InitializeTypes(GeometrySelection); bool bSuccess = MakeBoundaryConnectedSelection(*Topology->GetMesh(), Topology, GeometrySelection, [](FGeoSelectionID) { return true; }, BoundaryConnectedSelection); bSuccess = bSuccess && CombineSelectionInPlace(GeometrySelection, BoundaryConnectedSelection, UE::Geometry::EGeometrySelectionCombineModes::Subtract); return bSuccess; })
```

<a id="sym-672983"></a>

## UPolygonSelectionMechanic::ShrinkSelection::__anon2df97fd80302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 429 · function

```
UPolygonSelectionMechanic::ShrinkSelection::__anon2df97fd80302(FGeometrySelection& GeometrySelection)
```

Лямбда AST · строки 429–439

```
428 Захват лямбды — [this]
430 Объявляет — FGeometrySelection BoundaryConnectedSelection;
431 Вызывает BoundaryConnectedSelection.InitializeTypes(GeometrySelection)
433 Объявляет — bool bSuccess = MakeBoundaryConnectedSelection(*Topology->GetMesh(), Topology, GeometrySelection, [](FGeoSelectionID) { return true; }, BoundaryConnectedSelection);
435 Записывает в bSuccess значение bSuccess && CombineSelectionInPlace(GeometrySelection, BoundaryConnectedSelection, UE::Geometry::EGeometrySelectionCombineModes::Subtract)
438 Возвращает bSuccess
```

<a id="sym-672984"></a>

## UPolygonSelectionMechanic::ShrinkSelection::__anon2df97fd80302::__anon2df97fd80402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 434 · function

```
UPolygonSelectionMechanic::ShrinkSelection::__anon2df97fd80302::__anon2df97fd80402(FGeoSelectionID)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — []
434 Возвращает true
```

<a id="sym-672985"></a>

## UPolygonSelectionMechanic::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 442 · function

```
void UPolygonSelectionMechanic::InvertSelection(bool bAsTriangleTopology)
```

AST · строки 442–464

```
444 Объявляет — using namespace UE::Geometry;
446 Вызывает ExecuteActionThroughGeometrySelection(bAsTriangleTopology, LOCTEXT("InvertSelectionChange", "Invert Selection"), [this](FGeometrySelection& GeometrySelection) { FGeometrySelection NewSelection; NewSelection.InitializeTypes(GeometrySelection); bool bSuccess = MakeSelectAllSelection( *Topology->GetMesh(), Topology, [](FGeoSelectionID) { return true; }, NewSelection); bSuccess = bSuccess && CombineSelectionInPlace(NewSelection, GeometrySelection, UE::Geometry::EGeometrySelectionCombineModes::Subtract); GeometrySelection = MoveTemp(NewSelection); return bSuccess; })
```

<a id="sym-672986"></a>

## UPolygonSelectionMechanic::InvertSelection::__anon2df97fd80502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 448 · function

```
UPolygonSelectionMechanic::InvertSelection::__anon2df97fd80502(FGeometrySelection& GeometrySelection)
```

Лямбда AST · строки 448–463

```
447 Захват лямбды — [this]
449 Объявляет — FGeometrySelection NewSelection;
450 Вызывает NewSelection.InitializeTypes(GeometrySelection)
452 Объявляет — bool bSuccess = MakeSelectAllSelection( *Topology->GetMesh(), Topology, [](FGeoSelectionID) { return true; }, NewSelection);
457 Записывает в bSuccess значение bSuccess && CombineSelectionInPlace(NewSelection, GeometrySelection, UE::Geometry::EGeometrySelectionCombineModes::Subtract)
460 Записывает в GeometrySelection значение MoveTemp(NewSelection)
462 Возвращает bSuccess
```

<a id="sym-672987"></a>

## UPolygonSelectionMechanic::InvertSelection::__anon2df97fd80502::__anon2df97fd80602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 454 · function

```
UPolygonSelectionMechanic::InvertSelection::__anon2df97fd80502::__anon2df97fd80602(FGeoSelectionID)
```

Лямбда AST · строки 454–454

```
454 Захват лямбды — []
454 Возвращает true
```

<a id="sym-672988"></a>

## UPolygonSelectionMechanic::ConvertSelectionToBorderVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 466 · function

```
void UPolygonSelectionMechanic::ConvertSelectionToBorderVertices(bool bAsTriangleTopology)
```

AST · строки 466–507

```
468 Объявляет — using namespace UE::Geometry;
470 Вызывает ExecuteActionThroughGeometrySelection(bAsTriangleTopology, LOCTEXT("BorderSelectionChange", "Select Border"), [this, bAsTriangleTopology](FGeometrySelection& GeometrySelection) { TSet<int32> Unused; if (bAsTriangleTopology) { TSet<int32> BoundaryVertices; bool bSuccess = GetSelectionBoundaryVertices(*Topology->GetMesh(), Topology, GeometrySelection, BoundaryVertices, Unused); if (!bSuccess) { return false; } GeometrySelection.Selection.Reset(); GeometrySelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle); for (int32 Vid : BoundaryVertices) { GeometrySelection.Selection.Add(FGeoSelectionID::MeshVertex(Vid).Encoded()); } } else { TSet<int32> BoundaryCorners; bool bSuccess = GetSelectionBoundaryCorners(*Topology->GetMesh(), Topology, GeometrySelection, BoundaryCorners, Unused); if (!bSuccess) { return false; } GeometrySelection.Selection.Reset(); GeometrySelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Polygroup); for (int32 CornerID : BoundaryCorners) { GeometrySelection.Selection.Add(FGeoSelectionID(Topology->GetCornerVertexID(CornerID), CornerID).Encoded()); } } return true; })
```

<a id="sym-672989"></a>

## UPolygonSelectionMechanic::ConvertSelectionToBorderVertices::__anon2df97fd80702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 472 · function

```
UPolygonSelectionMechanic::ConvertSelectionToBorderVertices::__anon2df97fd80702(FGeometrySelection& GeometrySelection)
```

Лямбда AST · строки 472–506

```
471 Захват лямбды — [this, bAsTriangleTopology]
473 Объявляет — TSet<int32> Unused;
474 Если (bAsTriangleTopology)
476   Объявляет — TSet<int32> BoundaryVertices;
477   Объявляет — bool bSuccess = GetSelectionBoundaryVertices(*Topology->GetMesh(), Topology, GeometrySelection, BoundaryVertices, Unused);
480   Если (!bSuccess)
480     Возвращает false
482   Вызывает GeometrySelection.Selection.Reset()
483   Вызывает GeometrySelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Triangle)
484   Перебор — for (int32 Vid : BoundaryVertices)
486     Вызывает GeometrySelection.Selection.Add(FGeoSelectionID::MeshVertex(Vid).Encoded())
489 Иначе
491   Объявляет — TSet<int32> BoundaryCorners;
492   Объявляет — bool bSuccess = GetSelectionBoundaryCorners(*Topology->GetMesh(), Topology, GeometrySelection, BoundaryCorners, Unused);
495   Если (!bSuccess)
495     Возвращает false
497   Вызывает GeometrySelection.Selection.Reset()
498   Вызывает GeometrySelection.InitializeTypes(EGeometryElementType::Vertex, EGeometryTopologyType::Polygroup)
499   Перебор — for (int32 CornerID : BoundaryCorners)
501     Вызывает GeometrySelection.Selection.Add(FGeoSelectionID(Topology->GetCornerVertexID(CornerID), CornerID).Encoded())
505 Возвращает true
```

<a id="sym-672990"></a>

## UPolygonSelectionMechanic::FloodSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 509 · function

```
void UPolygonSelectionMechanic::FloodSelection()
```

AST · строки 509–527

```
511 Объявляет — using namespace UE::Geometry;
513 Вызывает ExecuteActionThroughGeometrySelection(true, LOCTEXT("FloodSelectionChange", "Flood Selection"), [this](FGeometrySelection& GeometrySelection) { FGeometrySelection NewSelection; NewSelection.InitializeTypes(GeometrySelection); bool bSuccess = MakeSelectAllConnectedSelection(*Topology->GetMesh(), Topology, GeometrySelection, [](FGeoSelectionID) { return true; }, [](FGeoSelectionID, FGeoSelectionID) { return true; }, NewSelection); if (!bSuccess) { return false; } GeometrySelection = NewSelection; return true; })
```

<a id="sym-672991"></a>

## UPolygonSelectionMechanic::FloodSelection::__anon2df97fd80802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 515 · function

```
UPolygonSelectionMechanic::FloodSelection::__anon2df97fd80802(FGeometrySelection& GeometrySelection)
```

Лямбда AST · строки 515–526

```
514 Захват лямбды — [this]
516 Объявляет — FGeometrySelection NewSelection;
517 Вызывает NewSelection.InitializeTypes(GeometrySelection)
518 Объявляет — bool bSuccess = MakeSelectAllConnectedSelection(*Topology->GetMesh(), Topology, GeometrySelection, [](FGeoSelectionID) { return true; }, [](FGeoSelectionID, FGeoSelectionID) { return true; }, NewSelection);
522 Если (!bSuccess)
522   Возвращает false
524 Записывает в GeometrySelection значение NewSelection
525 Возвращает true
```

<a id="sym-672992"></a>

## UPolygonSelectionMechanic::FloodSelection::__anon2df97fd80802::__anon2df97fd80902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 519 · function

```
UPolygonSelectionMechanic::FloodSelection::__anon2df97fd80802::__anon2df97fd80902(FGeoSelectionID)
```

Лямбда AST · строки 519–519

```
519 Захват лямбды — []
519 Возвращает true
```

<a id="sym-672993"></a>

## UPolygonSelectionMechanic::FloodSelection::__anon2df97fd80802::__anon2df97fd80a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 519 · function

```
UPolygonSelectionMechanic::FloodSelection::__anon2df97fd80802::__anon2df97fd80a02(FGeoSelectionID, FGeoSelectionID)
```

Лямбда AST · строки 519–519

```
519 Захват лямбды — []
519 Возвращает true
```

<a id="sym-672994"></a>

## UPolygonSelectionMechanic::UpdateHighlight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 530 · function

```
bool UPolygonSelectionMechanic::UpdateHighlight(const FRay & WorldRay)
```

AST · строки 530–604

```
532 Вызывает checkf(DrawnTriangleSetComponent != nullptr, TEXT("Initialize() not called on UMeshTopologySelectionMechanic."))
534 Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
536 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
538 Вызывает HilightSelection.Clear()
539 Объявляет — FVector3d LocalPosition, LocalNormal;
540 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings(CameraState.bIsOrthographic);
541 Объявляет — bool bHit = TopoSelector->FindSelectedElement(TopoSelectorSettings, LocalRay, HilightSelection, LocalPosition, LocalNormal);
543 Объявляет — TSharedPtr<FGroupTopologySelector> GroupTopoSelector = StaticCastSharedPtr<FGroupTopologySelector>(TopoSelector);
545 Если (HilightSelection.SelectedEdgeIDs.Num() > 0 && Properties->bSelectEdgeRings && ShouldSelectEdgeRingsFunc())
547   Вызывает GroupTopoSelector->ExpandSelectionByEdgeRings(HilightSelection)
549 Если (HilightSelection.SelectedEdgeIDs.Num() > 0 && Properties->bSelectEdgeLoops && ShouldSelectEdgeLoopsFunc())
551   Вызывает GroupTopoSelector->ExpandSelectionByEdgeLoops(HilightSelection)
552   Вызывает GroupTopoSelector->ExpandSelectionByBoundaryLoops(HilightSelection)
556 Если (PersistentSelection.Contains(HilightSelection))
558   Вызывает HilightSelection.Clear()
567 Объявляет — TSet<int> NewlyHighlightedGroups;
568 Вызывает NewlyHighlightedGroups.Append(HilightSelection.SelectedGroupIDs)
571 Если (!NewlyHighlightedGroups.Includes(CurrentlyHighlightedGroups))
573   Вызывает DrawnTriangleSetComponent->Clear()
574   Вызывает CurrentlyHighlightedGroups.Empty()
578 Если (!CurrentlyHighlightedGroups.Includes(NewlyHighlightedGroups))
581   Перебор — for (int Gid : HilightSelection.SelectedGroupIDs)
583     Если (!CurrentlyHighlightedGroups.Contains(Gid))
585       Перебор — for (int32 Tid : Topology->GetGroupTriangles(Gid))
588         Объявляет — FVector3d TriangleNormal = Mesh->GetTriNormal(Tid);
591         Объявляет — FIndex3i VertIndices = Mesh->GetTriangle(Tid);
592         Вызывает DrawnTriangleSetComponent->AddTriangle(FRenderableTriangle(HighlightedFaceMaterial, FRenderableTriangleVertex((FVector)Mesh->GetVertex(VertIndices.A), (FVector2D)Mesh->GetVertexUV(VertIndices.A), (FVector)TriangleNormal, FLinearColor(Mesh->GetVertexColor(VertIndices.A)).ToFColor(true)), FRenderableTriangleVertex((FVector)Mesh->GetVertex(VertIndices.B), (FVector2D)Mesh->GetVertexUV(VertIndices.B), (FVector)TriangleNormal, FLinearColor(Mesh->GetVertexColor(VertIndices.B)).ToFColor(true)), FRenderableTriangleVertex((FVector)Mesh->GetVertex(VertIndices.C), (FVector2D)Mesh->GetVertexUV(VertIndices.C), (FVector)TriangleNormal, FLinearColor(Mesh->GetVertexColor(VertIndices.C)).ToFColor(true))))
598       Вызывает CurrentlyHighlightedGroups.Add(Gid)
603 Возвращает bHit
```

<a id="sym-672995"></a>

## UPolygonSelectionMechanic::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/PolygonSelectionMechanic.cpp, строка 607 · function

```
bool UPolygonSelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

AST · строки 607–664

```
609 Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
611 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
613 Объявляет — const FGroupTopologySelection PreviousSelection = PersistentSelection;
615 Объявляет — FVector3d LocalPosition, LocalNormal;
616 Объявляет — FGroupTopologySelection Selection;
617 Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings(CameraState.bIsOrthographic);
618 Если (TopoSelector->FindSelectedElement(TopoSelectorSettings, LocalRay, Selection, LocalPosition, LocalNormal))
620   Записывает в LocalHitPositionOut значение LocalPosition
621   Записывает в LocalHitNormalOut значение LocalNormal
623   Объявляет — TSharedPtr<FGroupTopologySelector> GroupTopoSelector = StaticCastSharedPtr<FGroupTopologySelector>(TopoSelector);
625   Если (Selection.SelectedEdgeIDs.Num() > 0 && Properties->bSelectEdgeRings && ShouldSelectEdgeRingsFunc())
627     Вызывает GroupTopoSelector->ExpandSelectionByEdgeRings(Selection)
629   Если (Selection.SelectedEdgeIDs.Num() > 0 && Properties->bSelectEdgeLoops && ShouldSelectEdgeLoopsFunc())
631     Вызывает GroupTopoSelector->ExpandSelectionByEdgeLoops(Selection)
632     Вызывает GroupTopoSelector->ExpandSelectionByBoundaryLoops(Selection)
636 Если (ShouldAddToSelectionFunc())
638   Если (ShouldRemoveFromSelectionFunc())
640     Вызывает PersistentSelection.Toggle(Selection)
642   Иначе
644     Вызывает PersistentSelection.Append(Selection)
647 Иначе
647   Если (ShouldRemoveFromSelectionFunc())
649     Вызывает PersistentSelection.Remove(Selection)
651   Иначе
653     Записывает в PersistentSelection значение Selection
656 Если (PersistentSelection != PreviousSelection)
658   Операция — SelectionTimestamp++
659   Вызывает OnSelectionChanged.Broadcast()
660   Возвращает true
663 Возвращает false
```

<a id="sym-672996"></a>

## FSelectClickedAction::DoRayCast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/SelectClickedAction.cpp, строка 6 · function

```
FInputRayHit FSelectClickedAction::DoRayCast(const FInputDeviceRay & ClickPos,bool callbackOnHit)
```

AST · строки 6–20

```
8 Объявляет — FHitResult Result;
9 Объявляет — const TArray<const UPrimitiveComponent*>* IgnoreComponents = VisibleComponentsToIgnore.Num() == 0 ? nullptr : &VisibleComponentsToIgnore;
10 Объявляет — const TArray<const UPrimitiveComponent*>* InvisibleComponentsToInclude = InvisibleComponentsToHitTest.Num() == 0 ? nullptr : &InvisibleComponentsToHitTest;
11 Объявляет — bool bHitWorld = (SnapManager != nullptr) ? ToolSceneQueriesUtil::FindNearestVisibleObjectHit(SnapManager, Result, ClickPos.WorldRay, IgnoreComponents, InvisibleComponentsToInclude) : ToolSceneQueriesUtil::FindNearestVisibleObjectHit(World, Result, ClickPos.WorldRay, IgnoreComponents, InvisibleComponentsToInclude);
15 Если (callbackOnHit && bHitWorld && OnClickedPositionFunc != nullptr)
17   Вызывает OnClickedPositionFunc(Result)
19 Возвращает (bHitWorld) ? FInputRayHit(Result.Distance) : FInputRayHit()
```

<a id="sym-672997"></a>

## UE::Geometry::HaveAvailableGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 15 · function

```
bool UE::Geometry::HaveAvailableGeometrySelection(const FToolBuilderState & SceneState)
```

Границы Ctags · строки 15–19

```
17 Объявляет — UGeometrySelectionManager* SelectionManager = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGeometrySelectionManager>();
18 Возвращает (SelectionManager != nullptr && SelectionManager->HasSelection())
```

<a id="sym-672998"></a>

## UE::Geometry::GetCurrentGeometrySelectionForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 22 · function

```
bool UE::Geometry::GetCurrentGeometrySelectionForTarget(const FToolBuilderState & SceneState,UToolTarget * Target,FGeometrySelection & SelectionOut)
```

Возвращает результат GetCurrentGeometrySelectionForTarget с аргументами SceneState.ToolManager, Target, SelectionOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–25

```
24 Возвращает GetCurrentGeometrySelectionForTarget(SceneState.ToolManager, Target, SelectionOut)
```

<a id="sym-672999"></a>

## UE::Geometry::GetCurrentGeometrySelectionForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 28 · function

```
bool UE::Geometry::GetCurrentGeometrySelectionForTarget(UInteractiveToolManager * ToolManager,UToolTarget * Target,FGeometrySelection & SelectionOut)
```

Границы Ctags · строки 28–43

```
30 Объявляет — UGeometrySelectionManager* SelectionManager = ToolManager->GetContextObjectStore()->FindContext<UGeometrySelectionManager>();
31 Если (SelectionManager == nullptr)
33   Возвращает false
35 Объявляет — IPrimitiveComponentBackedTarget* TargetInterface = Cast<IPrimitiveComponentBackedTarget>(Target);
36 Если (TargetInterface == nullptr)
38   Возвращает false
41 Объявляет — bool bHaveSelection = SelectionManager->GetSelectionForComponent(TargetInterface->GetOwnerComponent(), SelectionOut);
42 Возвращает bHaveSelection
```

<a id="sym-673000"></a>

## UE::Geometry::GetCurrentSelectionWorldFrameBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Selection/StoredMeshSelectionUtil.cpp, строка 45 · function

```
bool UE::Geometry::GetCurrentSelectionWorldFrameBounds(const FToolBuilderState & SceneState,FFrame3d & OutWorldFrame,FAxisAlignedBox3d & OutWorldBounds,bool & bOutIsElementSelection)
```

Границы Ctags · строки 45–80

```
47 Объявляет — UGeometrySelectionManager* SelectionManager = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGeometrySelectionManager>();
48 Если (SelectionManager && SelectionManager->HasSelection())
50   Записывает в bOutIsElementSelection значение true
51   Объявляет — FGeometrySelectionBounds Bounds;
52   Вызывает SelectionManager->GetSelectionBounds(Bounds)
53   Записывает в OutWorldBounds значение Bounds.WorldBounds
54   Вызывает SelectionManager->GetSelectionWorldFrame(OutWorldFrame)
55   Возвращает true
57 Иначе
59   Записывает в bOutIsElementSelection значение false
60   Объявляет — FBox Bounds;
61   Перебор — for (AActor* Actor : SceneState.SelectedActors)
63     Обновляет Bounds операцией += с Actor->GetComponentsBoundingBox(true)
65   Перебор — for (UActorComponent* Component : SceneState.SelectedComponents)
67     Если (UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Component))
69       Обновляет Bounds операцией += с PrimComponent->Bounds.GetBox()
72   Если (Bounds.IsValid)
74     Записывает в OutWorldBounds значение (FAxisAlignedBox3d)Bounds
75     Записывает в OutWorldFrame значение FFrame3d(Bounds.GetCenter())
76     Возвращает true
79 Возвращает false
```

