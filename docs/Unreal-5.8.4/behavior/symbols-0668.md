# Записи 667001–668000

[По модулям](README.md) · [Предыдущий том](symbols-0667.md) · [Следующий том](symbols-0669.md)

<a id="sym-667001"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 286 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0902(ELatticeInterpolationType)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Вызывает Preview->InvalidateResult()
```

<a id="sym-667002"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 290 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0a02(bool)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this]
291 Вызывает Preview->InvalidateResult()
```

<a id="sym-667003"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 294 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0b02(EToolContextCoordinateSystem)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [this]
295 Вызывает ControlPointsMechanic->SetCoordinateSystem(Settings->GizmoCoordinateSystem)
```

<a id="sym-667004"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 298 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0c02(bool)
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [this]
299 Вызывает ControlPointsMechanic->UpdateSetPivotMode(Settings->bSetPivotMode)
```

<a id="sym-667005"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 302 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0d02(bool)
```

Лямбда AST · строки 302–307

```
301 Захват лямбды — [this]
303 Если (Settings->bSoftDeformation)
305   Вызывает RebuildDeformer()
```

<a id="sym-667006"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 330 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0e02()
```

Лямбда AST · строки 330–342

```
329 Захват лямбды — [this]
331 Если (Settings->bSoftDeformation)
333   Вызывает SoftDeformLattice()
335 Вызывает ResetConstrainedPoints()
336 Вызывает Preview->InvalidateResult()
337 Записывает в Settings->bCanChangeResolution значение !ControlPointsMechanic->bHasChanged
338 Если (SculptLayerProperties)
340   Записывает в SculptLayerProperties->bCanEditLayers значение !ControlPointsMechanic->bHasChanged
```

<a id="sym-667007"></a>

## ULatticeDeformerTool::Setup::__anon7583256d0f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 346 · function

```
ULatticeDeformerTool::Setup::__anon7583256d0f02()
```

Лямбда AST · строки 346–351

```
345 Захват лямбды — [this]
347 Если (Settings->bSoftDeformation)
349   Вызывает RebuildDeformer()
```

<a id="sym-667008"></a>

## ULatticeDeformerTool::Setup::__anon7583256d1002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 358 · function

```
bool ULatticeDeformerTool::Setup::__anon7583256d1002()
```

Лямбда AST · строки 358–367

```
357 Захват лямбды — [this]
359 Перебор — for (int32 VID : ControlPointsMechanic->GetSelectedPointIDs())
361   Если (!ConstrainedLatticePoints.Contains(VID))
363     Возвращает false
366 Возвращает true
```

<a id="sym-667009"></a>

## ULatticeDeformerTool::RebuildDeformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 411 · function

```
void ULatticeDeformerTool::RebuildDeformer()
```

AST · строки 411–442

```
413 Записывает в LatticeGraph значение MakePimpl<UE::Geometry::FDynamicGraph3d>()
414 Вызывает MakeLatticeGraph(*Lattice, *LatticeGraph)
416 Объявляет — const TArray<FVector3d>& CurrentLatticePoints = ControlPointsMechanic->GetControlPoints();
417 Вызывает check(LatticeGraph->VertexCount() == CurrentLatticePoints.Num())
419 Перебор — for (int VID : LatticeGraph->VertexIndicesItr())
421   Вызывает LatticeGraph->SetVertex(VID, CurrentLatticePoints[VID])
424 Записывает в DeformationSolver значение UE::MeshDeformation::ConstructUniformConstrainedMeshDeformer(*LatticeGraph)
426 Цикл — for (int LatticePointIndex = 0; LatticePointIndex < CurrentLatticePoints.Num(); ++LatticePointIndex)
428   Если (ConstrainedLatticePoints.Contains(LatticePointIndex))
431     Вызывает DeformationSolver->AddConstraint(LatticePointIndex, 1.0, ConstrainedLatticePoints[LatticePointIndex], true)
433   Иначе
435     Если (ControlPointsMechanic->ControlPointIsSelected(LatticePointIndex))
437       Объявляет — const FVector3d& MovePosition = CurrentLatticePoints[LatticePointIndex];
438       Вызывает DeformationSolver->AddConstraint(LatticePointIndex, 1.0, MovePosition, true)
```

<a id="sym-667010"></a>

## ULatticeDeformerTool::ResetConstrainedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 445 · function

```
void ULatticeDeformerTool::ResetConstrainedPoints()
```

Передаёт управление ControlPointsMechanic->UpdatePointLocations с аргументами ConstrainedLatticePoints. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает ControlPointsMechanic->UpdatePointLocations(ConstrainedLatticePoints)
```

<a id="sym-667011"></a>

## ULatticeDeformerTool::SoftDeformLattice

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 450 · function

```
void ULatticeDeformerTool::SoftDeformLattice()
```

AST · строки 450–498

```
452 Если (!ensure(Lattice))
454   Завершает вызов без значения
457 Если (!ensure(ControlPointsMechanic))
459   Завершает вызов без значения
462 Если (!ensure(DeformationSolver))
464   Завершает вызов без значения
467 Объявляет — const TArray<FVector3d>& CurrentLatticePoints = ControlPointsMechanic->GetControlPoints();
469 Если (!ensure(LatticeGraph->VertexCount() == CurrentLatticePoints.Num()))
471   Завершает вызов без значения
474 Цикл — for (int LatticePointIndex = 0; LatticePointIndex < CurrentLatticePoints.Num(); ++LatticePointIndex)
476   Если (ControlPointsMechanic->ControlPointIsSelected(LatticePointIndex))
479     Если (ConstrainedLatticePoints.Contains(LatticePointIndex))
481       Переходит к следующей итерации — continue;
484     Если (!ensure(DeformationSolver->IsConstrained(LatticePointIndex)))
486       Переходит к следующей итерации — continue;
489     Объявляет — const FVector3d& MovePosition = CurrentLatticePoints[LatticePointIndex];
490     Вызывает DeformationSolver->UpdateConstraintPosition(LatticePointIndex, MovePosition, true)
494 Объявляет — TArray<FVector3d> DeformedLatticePoints;
495 Вызывает DeformationSolver->Deform(DeformedLatticePoints)
497 Вызывает ControlPointsMechanic->UpdateControlPointPositions(DeformedLatticePoints)
```

<a id="sym-667012"></a>

## ULatticeDeformerTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 501 · function

```
void ULatticeDeformerTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 501–544

```
503 Если (ShutdownType == EToolShutdownType::Accept && LatticeStorage)
505   Вызывает LatticeStorage->StoreLatticePoints(ControlPointsMechanic->GetControlPoints())
506   Вызывает LatticeStorage->StoreInterpolationType(Settings->InterpolationType)
509 Вызывает Settings->SaveProperties(this)
510 Вызывает ControlPointsMechanic->Shutdown()
512 Объявляет — ISceneComponentBackedTarget* TargetComponent = Cast<ISceneComponentBackedTarget>(Targets[0]);
513 Вызывает TargetComponent->SetOwnerVisibility(true)
515 Если (Preview)
517   Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
519   Если (ShutdownType == EToolShutdownType::Accept)
521     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("LatticeDeformerTool", "Lattice Deformer"))
523     Объявляет — FDynamicMesh3* const DynamicMeshResult = Result.Mesh.Get();
524     Вызывает check(DynamicMeshResult != nullptr)
529     Объявляет — FTransform3d LocalToWorld(TargetComponent->GetWorldTransform());
530     Вызывает MeshTransforms::ApplyTransformInverse(*DynamicMeshResult, LocalToWorld, true, ~MeshTransforms::ETransformAttributes::SculptLayers)
534     Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Targets[0], *DynamicMeshResult, true)
536     Вызывает GetToolManager()->EndUndoTransaction()
540 Если (LatticeStorage)
542   Вызывает LatticeStorage->InteractiveToolShutDown()
```

<a id="sym-667013"></a>

## ULatticeDeformerTool::StartPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 547 · function

```
void ULatticeDeformerTool::StartPreview()
```

AST · строки 547–576

```
549 Объявляет — ULatticeDeformerOperatorFactory* LatticeDeformOpCreator = NewObject<ULatticeDeformerOperatorFactory>();
550 Записывает в LatticeDeformOpCreator->LatticeDeformerTool значение this
552 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(LatticeDeformOpCreator)
553 Вызывает Preview->Setup(GetTargetWorld(), LatticeDeformOpCreator)
554 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Targets[0])
556 Вызывает Preview->SetIsMeshTopologyConstant(true, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals)
558 Объявляет — FComponentMaterialSet MaterialSet;
559 Вызывает Cast<IMaterialProvider>(Targets[0])->GetMaterialSet(MaterialSet)
560 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
565 Объявляет — UMaterialInterface* SelectionMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor(0.8f, 0.75f, 0.0f), GetToolManager());
566 Если (SelectionMaterial != nullptr)
568   Вызывает Preview->PreviewMesh->SetSecondaryRenderMaterial(SelectionMaterial)
571 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::NoTangents)
572 Вызывает Preview->SetVisibility(true)
573 Вызывает Preview->InvalidateResult()
575 Вызывает Cast<ISceneComponentBackedTarget>(Targets[0])->SetOwnerVisibility(false)
```

<a id="sym-667014"></a>

## ULatticeDeformerTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 579 · function

```
void ULatticeDeformerTool::ApplyAction(ELatticeDeformerToolAction Action)
```

AST · строки 579–592

```
581 Выбор ветви — switch (Action)
583   Ветка ELatticeDeformerToolAction::ClearConstraints
584     Вызывает ClearConstrainedPoints()
585     Выходит из ближайшего цикла или switch — break;
586   Ветка ELatticeDeformerToolAction::Constrain
587     Вызывает ConstrainSelectedPoints()
588     Выходит из ближайшего цикла или switch — break;
589   Ветка default
590     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667015"></a>

## ULatticeDeformerTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 595 · function

```
void ULatticeDeformerTool::OnTick(float DeltaTime)
```

AST · строки 595–619

```
597 Если (PendingAction != ELatticeDeformerToolAction::NoAction)
599   Вызывает ApplyAction(PendingAction)
600   Записывает в PendingAction значение ELatticeDeformerToolAction::NoAction
603 Если (Preview)
605   Если (bShouldRebuild)
607     Вызывает ClearConstrainedPoints()
608     Объявляет — TArray<FVector3d> LatticePoints;
609     Объявляет — TArray<FVector2i> LatticeEdges;
610     Вызывает InitializeLattice(LatticePoints, LatticeEdges)
611     Объявляет — FTransform3d LocalToWorld(Cast<ISceneComponentBackedTarget>(Targets[0])->GetWorldTransform());
612     Вызывает ControlPointsMechanic->Initialize(LatticePoints, LatticeEdges, LocalToWorld)
613     Вызывает Preview->InvalidateResult()
614     Записывает в bShouldRebuild значение false
617   Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-667016"></a>

## ULatticeDeformerTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 622 · function

```
void ULatticeDeformerTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 622–628

```
624 Если (ControlPointsMechanic != nullptr)
626   Вызывает ControlPointsMechanic->Render(RenderAPI)
```

<a id="sym-667017"></a>

## ULatticeDeformerTool::SetLatticeStorage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 630 · function

```
void ULatticeDeformerTool::SetLatticeStorage(const TScriptInterface<ILatticeStateStorage> & InLatticeStorage)
```

Выполняет присваивание LatticeStorage из InLatticeStorage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 630–633

```
632 Записывает в LatticeStorage значение InLatticeStorage
```

<a id="sym-667018"></a>

## ULatticeDeformerTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 635 · function

```
void ULatticeDeformerTool::RequestAction(ELatticeDeformerToolAction Action)
```

AST · строки 635–641

```
637 Если (PendingAction == ELatticeDeformerToolAction::NoAction)
639   Записывает в PendingAction значение Action
```

<a id="sym-667019"></a>

## ULatticeDeformerTool::ConstrainSelectedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 646 · function

```
void ULatticeDeformerTool::ConstrainSelectedPoints()
```

AST · строки 646–660

```
648 Объявляет — TMap<int, FVector3d> PrevConstrainedLatticePoints = ConstrainedLatticePoints;
649 Объявляет — const TArray<FVector3d>& CurrentControlPointPositions = ControlPointsMechanic->GetControlPoints();
650 Перебор — for (int32 VID : ControlPointsMechanic->GetSelectedPointIDs())
652   Записывает в ConstrainedLatticePoints.FindOrAdd(VID) значение CurrentControlPointPositions[VID]
654 Вызывает UpdateMechanicColorOverrides()
656 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FLatticeDeformerToolConstrainedPointsChange>(PrevConstrainedLatticePoints, ConstrainedLatticePoints, CurrentChangeStamp), LatticeConstraintChangeTransactionText)
```

<a id="sym-667020"></a>

## ULatticeDeformerTool::ClearConstrainedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 662 · function

```
void ULatticeDeformerTool::ClearConstrainedPoints()
```

AST · строки 662–672

```
664 Объявляет — TMap<int, FVector3d> PrevConstrainedLatticePoints = ConstrainedLatticePoints;
665 Вызывает ConstrainedLatticePoints.Reset()
666 Вызывает UpdateMechanicColorOverrides()
668 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FLatticeDeformerToolConstrainedPointsChange>(PrevConstrainedLatticePoints, ConstrainedLatticePoints, CurrentChangeStamp), LatticeConstraintChangeTransactionText)
```

<a id="sym-667021"></a>

## ULatticeDeformerTool::UpdateMechanicColorOverrides

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 675 · function

```
void ULatticeDeformerTool::UpdateMechanicColorOverrides()
```

AST · строки 675–684

```
677 Вызывает ControlPointsMechanic->ClearAllPointColorOverrides()
678 Перебор — for ( const TPair<int32,FVector3d>& Constraint : ConstrainedLatticePoints)
680   Вызывает ControlPointsMechanic->SetPointColorOverride(Constraint.Key, FColor::Cyan)
682 Вызывает RebuildDeformer()
683 Вызывает ControlPointsMechanic->UpdateDrawables()
```

<a id="sym-667022"></a>

## ULatticeDeformerTool::AllowToolMeshUpdates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 686 · function

```
bool ULatticeDeformerTool::AllowToolMeshUpdates() const
```

AST · строки 686–689

```
688 Возвращает !ControlPointsMechanic->IsGizmoBeingDragged() && !ControlPointsMechanic->bHasChanged
```

<a id="sym-667023"></a>

## ULatticeDeformerTool::UpdateToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 691 · function

```
void ULatticeDeformerTool::UpdateToolMeshes(TFunctionRef<TUniquePtr<FMeshRegionChangeBase> (FDynamicMesh3 &,int32 MeshIdx)> UpdateMesh)
```

AST · строки 691–698

```
693 Если (AllowToolMeshUpdates())
695   Вызывает UpdateMesh(*OriginalMesh, 0)
696   Записывает в bShouldRebuild значение true
```

<a id="sym-667024"></a>

## ULatticeDeformerTool::ProcessToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 700 · function

```
void ULatticeDeformerTool::ProcessToolMeshes(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &,int32 MeshIdx)> ProcessMesh) const
```

Передаёт управление ProcessMesh с аргументами *OriginalMesh, 0. Сам вызов записан как отдельная инструкция.

AST · строки 700–703

```
702 Вызывает ProcessMesh(*OriginalMesh, 0)
```

<a id="sym-667025"></a>

## ULatticeDeformerTool::NumToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 705 · function

```
int32 ULatticeDeformerTool::NumToolMeshes() const
```

AST · строки 705–708

```
707 Возвращает 1
```

<a id="sym-667026"></a>

## FLatticeDeformerToolConstrainedPointsChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 712 · function

```
void FLatticeDeformerToolConstrainedPointsChange::Apply(UObject * Object)
```

AST · строки 712–722

```
714 Объявляет — ULatticeDeformerTool* Tool = Cast<ULatticeDeformerTool>(Object);
715 Если (!ensure(Tool))
717   Завершает вызов без значения
720 Записывает в Tool->ConstrainedLatticePoints значение NewConstrainedLatticePoints
721 Вызывает Tool->UpdateMechanicColorOverrides()
```

<a id="sym-667027"></a>

## FLatticeDeformerToolConstrainedPointsChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 724 · function

```
void FLatticeDeformerToolConstrainedPointsChange::Revert(UObject * Object)
```

AST · строки 724–734

```
726 Объявляет — ULatticeDeformerTool* Tool = Cast<ULatticeDeformerTool>(Object);
727 Если (!ensure(Tool))
729   Завершает вызов без значения
732 Записывает в Tool->ConstrainedLatticePoints значение PrevConstrainedLatticePoints
733 Вызывает Tool->UpdateMechanicColorOverrides()
```

<a id="sym-667028"></a>

## FLatticeDeformerToolConstrainedPointsChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/LatticeDeformerTool.cpp, строка 736 · function

```
FString FLatticeDeformerToolConstrainedPointsChange::ToString() const
```

Возвращает результат TEXT с аргументами "FLatticeDeformerToolConstrainedPointsChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает TEXT("FLatticeDeformerToolConstrainedPointsChange")
```

<a id="sym-667029"></a>

## FMeshDescriptionVertexAttributeAdapter::FMeshDescriptionVertexAttributeAdapter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 49 · function

```
FMeshDescriptionVertexAttributeAdapter::FMeshDescriptionVertexAttributeAdapter(FMeshDescription * MeshIn,FName AttribNameIn,TVertexAttributesRef<float> AttribIn)
```

AST · строки 49–52

```
50 Инициализирует — : Mesh(MeshIn), AttributeName(AttribNameIn), Attribute(AttribIn)
51 Пустое тело функции.
```

<a id="sym-667030"></a>

## FMeshDescriptionVertexAttributeAdapter::ElementNum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 54 · function

```
int32 FMeshDescriptionVertexAttributeAdapter::ElementNum() const
```

Возвращает результат Attribute.GetNumElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Attribute.GetNumElements()
```

<a id="sym-667031"></a>

## FMeshDescriptionVertexAttributeAdapter::GetValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 59 · function

```
float FMeshDescriptionVertexAttributeAdapter::GetValue(int32 Index) const
```

AST · строки 59–62

```
61 Возвращает Attribute.Get(FVertexID(Index))
```

<a id="sym-667032"></a>

## FMeshDescriptionVertexAttributeAdapter::SetValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 64 · function

```
void FMeshDescriptionVertexAttributeAdapter::SetValue(int32 Index,float Value)
```

AST · строки 64–67

```
66 Вызывает Attribute.Set(FVertexID(Index), Value)
```

<a id="sym-667033"></a>

## FMeshDescriptionVertexAttributeAdapter::GetValueRange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 69 · function

```
FInterval1f FMeshDescriptionVertexAttributeAdapter::GetValueRange()
```

Возвращает результат FInterval1f с аргументами 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FInterval1f(0.0f, 1.0f)
```

<a id="sym-667034"></a>

## FDynamicMeshVertexAttributeAdapter::FDynamicMeshVertexAttributeAdapter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 81 · function

```
FDynamicMeshVertexAttributeAdapter::FDynamicMeshVertexAttributeAdapter(FDynamicMesh3 * InMesh,FDynamicMeshWeightAttribute * InWeightAttribute)
```

AST · строки 81–84

```
82 Инициализирует — : Mesh(InMesh), WeightAttribute(InWeightAttribute)
83 Пустое тело функции.
```

<a id="sym-667035"></a>

## FDynamicMeshVertexAttributeAdapter::ElementNum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 86 · function

```
int32 FDynamicMeshVertexAttributeAdapter::ElementNum() const
```

Возвращает результат Mesh->MaxVertexID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Mesh->MaxVertexID()
```

<a id="sym-667036"></a>

## FDynamicMeshVertexAttributeAdapter::GetValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 91 · function

```
float FDynamicMeshVertexAttributeAdapter::GetValue(int32 Index) const
```

AST · строки 91–96

```
93 Объявляет — float Wt;
94 Вызывает WeightAttribute->GetValue(Index, &Wt)
95 Возвращает Wt
```

<a id="sym-667037"></a>

## FDynamicMeshVertexAttributeAdapter::SetValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 98 · function

```
void FDynamicMeshVertexAttributeAdapter::SetValue(int32 Index,float Value)
```

Передаёт управление WeightAttribute->SetScalarValue с аргументами Index, Value. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает WeightAttribute->SetScalarValue(Index, Value)
```

<a id="sym-667038"></a>

## FDynamicMeshVertexAttributeAdapter::GetValueRange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 103 · function

```
FInterval1f FDynamicMeshVertexAttributeAdapter::GetValueRange()
```

Возвращает результат FInterval1f с аргументами 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FInterval1f(0.0f, 1.0f)
```

<a id="sym-667039"></a>

## FDynamicMeshVertexAttributeSource::FDynamicMeshVertexAttributeSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 114 · function

```
FDynamicMeshVertexAttributeSource::FDynamicMeshVertexAttributeSource(FDynamicMesh3 * MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в Mesh значение MeshIn
```

<a id="sym-667040"></a>

## FDynamicMeshVertexAttributeSource::GetAttributeElementNum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 119 · function

```
int32 FDynamicMeshVertexAttributeSource::GetAttributeElementNum()
```

Возвращает результат Mesh->MaxVertexID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает Mesh->MaxVertexID()
```

<a id="sym-667041"></a>

## FDynamicMeshVertexAttributeSource::GetAttributeList

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 124 · function

```
TArray<FName> FDynamicMeshVertexAttributeSource::GetAttributeList()
```

AST · строки 124–138

```
126 Объявляет — TArray<FName> Result;
128 Если (FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
130   Объявляет — const int32 NumLayers = Attributes->NumWeightLayers();
131   Вызывает Result.Reserve(NumLayers)
132   Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
134     Вызывает Result.Add(Attributes->GetWeightLayer(LayerIdx)->GetName())
137 Возвращает Result
```

<a id="sym-667042"></a>

## FDynamicMeshVertexAttributeSource::GetAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 141 · function

```
TUniquePtr<IMeshVertexAttributeAdapter> FDynamicMeshVertexAttributeSource::GetAttribute(FName AttributeName)
```

AST · строки 141–156

```
143 Если (FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
145   Объявляет — const int32 NumLayers = Attributes->NumWeightLayers();
146   Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
148     Объявляет — FDynamicMeshWeightAttribute* WeightLayer = Attributes->GetWeightLayer(LayerIdx);
149     Если (WeightLayer->GetName() == AttributeName)
151       Возвращает MakeUnique<FDynamicMeshVertexAttributeAdapter>(Mesh, WeightLayer)
155 Возвращает nullptr
```

<a id="sym-667043"></a>

## FMeshDescriptionVertexAttributeSource::FMeshDescriptionVertexAttributeSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 166 · function

```
FMeshDescriptionVertexAttributeSource::FMeshDescriptionVertexAttributeSource(FMeshDescription * MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в Mesh значение MeshIn
```

<a id="sym-667044"></a>

## FMeshDescriptionVertexAttributeSource::GetAttributeElementNum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 171 · function

```
int32 FMeshDescriptionVertexAttributeSource::GetAttributeElementNum()
```

AST · строки 171–174

```
173 Возвращает Mesh->Vertices().Num()
```

<a id="sym-667045"></a>

## FMeshDescriptionVertexAttributeSource::GetAttributeList

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 176 · function

```
TArray<FName> FMeshDescriptionVertexAttributeSource::GetAttributeList()
```

AST · строки 176–189

```
178 Объявляет — TAttributesSet<FVertexID>& VertexAttribs = Mesh->VertexAttributes();
179 Объявляет — TArray<FName> Result;
181 Вызывает VertexAttribs.ForEach([&](const FName AttributeName, auto AttributesRef) { if (VertexAttribs.HasAttributeOfType<float>(AttributeName)) { Result.Add(AttributeName); } })
188 Возвращает Result
```

<a id="sym-667046"></a>

## FMeshDescriptionVertexAttributeSource::GetAttributeList::__anon3571ec300202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 182 · function

```
FMeshDescriptionVertexAttributeSource::GetAttributeList::__anon3571ec300202(const FName AttributeName, auto AttributesRef)
```

Лямбда AST · строки 182–187

```
181 Захват лямбды — [&]
183 Если (VertexAttribs.HasAttributeOfType<float>(AttributeName))
185   Вызывает Result.Add(AttributeName)
```

<a id="sym-667047"></a>

## FMeshDescriptionVertexAttributeSource::GetAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 192 · function

```
TUniquePtr<IMeshVertexAttributeAdapter> FMeshDescriptionVertexAttributeSource::GetAttribute(FName AttributeName)
```

AST · строки 192–202

```
194 Объявляет — TAttributesSet<FVertexID>& VertexAttribs = Mesh->VertexAttributes();
195 Объявляет — TVertexAttributesRef<float> Attrib = VertexAttribs.GetAttributesRef<float>(AttributeName);
196 Если (Attrib.IsValid())
198   Возвращает MakeUnique<FMeshDescriptionVertexAttributeAdapter>(Mesh, AttributeName, Attrib)
201 Возвращает nullptr
```

<a id="sym-667048"></a>

## UMeshAttributePaintToolProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 206 · function

```
void UMeshAttributePaintToolProperties::Initialize(const TArray<FName> & AttributeNames,bool bInitialize)
```

AST · строки 206–217

```
208 Вызывает Attributes.Reset(AttributeNames.Num())
209 Перебор — for (const FName& AttributeName : AttributeNames)
211   Вызывает Attributes.Add(AttributeName.ToString())
214 Если (bInitialize)
215   Записывает в Attribute значение (Attributes.Num() > 0) ? Attributes[0] : TEXT("")
```

<a id="sym-667049"></a>

## UMeshAttributePaintToolProperties::ValidateSelectedAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 220 · function

```
bool UMeshAttributePaintToolProperties::ValidateSelectedAttribute(bool bUpdateIfInvalid)
```

AST · строки 220–232

```
222 Объявляет — int32 FoundIndex = Attributes.IndexOfByKey(Attribute);
223 Если (FoundIndex == INDEX_NONE)
225   Если (bUpdateIfInvalid)
227     Записывает в Attribute значение (Attributes.Num() > 0) ? Attributes[0] : TEXT("")
229   Возвращает false
231 Возвращает true
```

<a id="sym-667050"></a>

## UMeshAttributePaintToolProperties::GetSelectedAttributeIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 234 · function

```
int32 UMeshAttributePaintToolProperties::GetSelectedAttributeIndex()
```

AST · строки 234–239

```
236 Вызывает ensure(INDEX_NONE == -1)
237 Объявляет — int32 FoundIndex = Attributes.IndexOfByKey(Attribute);
238 Возвращает FoundIndex
```

<a id="sym-667051"></a>

## UMeshAttributePaintEditActions::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 242 · function

```
void UMeshAttributePaintEditActions::PostAction(EMeshAttributePaintToolActions Action)
```

AST · строки 242–248

```
244 Если (ParentTool.IsValid() && Cast<UMeshAttributePaintTool>(ParentTool))
246   Вызывает Cast<UMeshAttributePaintTool>(ParentTool)->RequestAction(Action)
```

<a id="sym-667052"></a>

## UMeshAttributePaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 257 · function

```
UMeshSurfacePointTool * UMeshAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 257–268

```
259 Объявляет — UMeshAttributePaintTool* NewTool = NewObject<UMeshAttributePaintTool>(SceneState.ToolManager);
260 Вызывает NewTool->SetWorld(SceneState.World)
262 Если (ColorMapFactory)
264   Вызывает NewTool->SetColorMap(ColorMapFactory())
267 Возвращает NewTool
```

<a id="sym-667053"></a>

## UMeshAttributePaintToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 271 · function

```
void UMeshAttributePaintToolBuilder::InitializeNewTool(UMeshSurfacePointTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 271–285

```
273 Вызывает Super::InitializeNewTool(NewTool, SceneState)
275 Объявляет — UMeshAttributePaintTool* Tool = Cast< UMeshAttributePaintTool>(NewTool);
276 Если (ensure(Tool && Tool->GetTarget()))
278   Объявляет — UE::Geometry::FGeometrySelection Selection;
279   Объявляет — bool bHaveSelection = UE::Geometry::GetCurrentGeometrySelectionForTarget(SceneState, Tool->GetTarget(), Selection);
280   Если (bHaveSelection)
282     Вызывает Tool->SetGeometrySelection(MoveTemp(Selection))
```

<a id="sym-667054"></a>

## UMeshAttributePaintToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 287 · function

```
bool UMeshAttributePaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 287–292

```
289 Возвращает UMeshSurfacePointMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-667055"></a>

## UMeshAttributePaintToolBuilder::CanBuildTool::__anon3571ec300302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 291 · function

```
UMeshAttributePaintToolBuilder::CanBuildTool::__anon3571ec300302(UActorComponent& Component)
```

Лямбда AST · строки 291–291

```
291 Захват лямбды — []
291 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-667056"></a>

## UMeshAttributePaintToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 294 · function

```
const FToolTargetTypeRequirements & UMeshAttributePaintToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 294–303

```
296 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), USceneComponentBackedTarget::StaticClass() });
302 Возвращает TypeRequirements
```

<a id="sym-667057"></a>

## UMeshAttributePaintTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 306 · function

```
void UMeshAttributePaintTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в this->TargetWorld значение World
```

<a id="sym-667058"></a>

## UMeshAttributePaintTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 311 · function

```
void UMeshAttributePaintTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn)
```

Выполняет присваивание GeometrySelection из SelectionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в GeometrySelection значение SelectionIn
```

<a id="sym-667059"></a>

## UMeshAttributePaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 318 · function

```
void UMeshAttributePaintTool::Setup()
```

AST · строки 318–456

```
320 Объявляет — const FString PropertyCacheId = GetPropertyCacheIdentifier();
323 Записывает в BrushActionProps значение NewObject<UMeshAttributePaintBrushOperationProperties>(this)
324 Вызывает BrushActionProps->RestoreProperties(this, PropertyCacheId)
325 Вызывает AddToolPropertySource(BrushActionProps)
327 Записывает в ViewProperties значение NewObject<UMeshAttributePaintToolVisualizationProperties>(this)
328 Вызывает ViewProperties->RestoreProperties(this, PropertyCacheId)
329 Вызывает AddToolPropertySource(ViewProperties)
332 Записывает в bBakeRotateScale значение true
333 Вызывает UDynamicMeshBrushTool::Setup()
334 Если (ensure(BrushProperties))
336   Записывает в BrushProperties->bToolSupportsPressureSensitivity значение true
337   Записывает в BrushProperties->bShowHitBackFaces значение true
338   Записывает в BrushProperties->bSpecifyRadius значение true
342 Вызывает BrushProperties->RestoreProperties(this, PropertyCacheId)
344 Записывает в AttribProps значение NewObject<UMeshAttributePaintToolProperties>(this)
345 Вызывает AttribProps->RestoreProperties(this, PropertyCacheId)
346 Вызывает AddToolPropertySource(AttribProps)
353 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
355 Вызывает PreviewMesh->SetShadowsEnabled(false)
357 Записывает в BrushActionProps->bToolHasSelection значение GeometrySelection.IsSet()
358 Вызывает SelectionTids.Reset()
359 Вызывает SelectionVids.Reset()
361 Вызывает PreviewMesh->EditMesh([this](FDynamicMesh3& Mesh) { // enable vtx colors on preview mesh Mesh.EnableAttributes(); Mesh.Attributes()->DisablePrimaryColors(); Mesh.Attributes()->EnablePrimaryColors(); // Create an overlay that has no split elements, init with zero value. Mesh.Attributes()->PrimaryColors()->CreatePerVertex(0.f, true); if (GeometrySelection.IsSet()) { UE::Geometry::EnumerateSelectionTriangles(GeometrySelection.GetValue(), *PreviewMesh->GetMesh(), [this, &Mesh](int32 TriangleID) { SelectionTids.Add(TriangleID); FIndex3i Triangle = Mesh.GetTriangle(TriangleID); for (int i = 0; i < 3; ++i) { SelectionVids.Add(Triangle[i]); } }); PreviewMesh->EnableSecondaryTriangleBuffers([this](const UE::Geometry::FDynamicMesh3*, int32 Tid) { return !SelectionTids.Contains(Tid); }); PreviewMesh->SetSecondaryBuffersVisibility(!BrushActionProps->bIsolateGeometrySelection); } })
394 Вызывает VerticesOctree.Initialize(PreviewMesh->GetMesh(), true)
397 Если (IMaterialProvider* MaterialProvider = Cast<IMaterialProvider>(Target))
399   Объявляет — FComponentMaterialSet MaterialSet;
400   Вызывает MaterialProvider->GetMaterialSet(MaterialSet)
401   Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
403     Вызывает PreviewMesh->SetMaterial(k, MaterialSet.Materials[k])
408 Вызывает PreviewMesh->SetEnableRenderMeshDecomposition(true)
410 Вызывает UpdateMaterialMode(ViewProperties->MaterialMode)
412 Вызывает RecalculateBrushRadius()
414 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Paint WeightMaps"))
415 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartAttribPaint", "Paint per-vertex attribute maps. Ctrl to Erase/Subtract, Shift to Smooth. [/] to change Brush Size."), EToolMessageLevel::UserNotification)
419 Записывает в ColorMapper значение MakeUnique<FFloatAttributeColorMapper>()
421 Если (bPreferMeshDescription && Cast<IMeshDescriptionProvider>(Target) && Cast<IMeshDescriptionCommitter>(Target))
423   Записывает в EditedMesh значение MakeUnique<FMeshDescription>()
424   Записывает в AttributeSource значение MakeUnique<FMeshDescriptionVertexAttributeSource>(EditedMesh.Get())
425   Записывает в *EditedMesh значение *UE::ToolTarget::GetMeshDescription(Target)
427 Иначе
429   Записывает в EditedDynamicMesh значение MakeUnique<FDynamicMesh3>()
430   Объявляет — FGetMeshParameters Params;
431   Записывает в Params.bWantMeshTangents значение true
432   Записывает в *EditedDynamicMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target, Params)
433   Записывает в AttributeSource значение MakeUnique< FDynamicMeshVertexAttributeSource>(EditedDynamicMesh.Get())
436 Вызывает InitializeAttributes()
437 Если (AttribProps->Attributes.Num() > 0)
439   Записывает в PendingNewSelectedIndex значение 0
442 Вызывает SelectedAttributeWatcher.Initialize([this]() { AttribProps->ValidateSelectedAttribute(true); return AttribProps->GetSelectedAttributeIndex(); }, [this](int32 NewValue) { PendingNewSelectedIndex = NewValue; }, AttribProps->GetSelectedAttributeIndex())
445 Записывает в bVisibleAttributeValid значение false
447 Вызывает BrushActionProps->WatchProperty(BrushActionProps->bIsolateGeometrySelection, [this](bool) { PreviewMesh->SetSecondaryBuffersVisibility(!BrushActionProps->bIsolateGeometrySelection); })
452 Вызывает ViewProperties->WatchProperty(ViewProperties->MaterialMode, [this](EMeshAttributePaintMaterialMode NewMode) { UpdateMaterialMode(NewMode); })
454 Вызывает ViewProperties->WatchProperty(ViewProperties->bFlatShading, [this](bool bNewValue) { UpdateFlatShadingSetting(bNewValue); })
```

<a id="sym-667060"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 362 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300402(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 362–391

```
361 Захват лямбды — [this]
364 Вызывает Mesh.EnableAttributes()
365 Вызывает Mesh.Attributes()->DisablePrimaryColors()
366 Вызывает Mesh.Attributes()->EnablePrimaryColors()
368 Вызывает Mesh.Attributes()->PrimaryColors()->CreatePerVertex(0.f, true)
370 Если (GeometrySelection.IsSet())
372   Вызывает UE::Geometry::EnumerateSelectionTriangles(GeometrySelection.GetValue(), *PreviewMesh->GetMesh(), [this, &Mesh](int32 TriangleID) { SelectionTids.Add(TriangleID); FIndex3i Triangle = Mesh.GetTriangle(TriangleID); for (int i = 0; i < 3; ++i) { SelectionVids.Add(Triangle[i]); } })
383   Вызывает PreviewMesh->EnableSecondaryTriangleBuffers([this](const UE::Geometry::FDynamicMesh3*, int32 Tid) { return !SelectionTids.Contains(Tid); })
388   Вызывает PreviewMesh->SetSecondaryBuffersVisibility(!BrushActionProps->bIsolateGeometrySelection)
```

<a id="sym-667061"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300402::__anon3571ec300502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 374 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300402::__anon3571ec300502(int32 TriangleID)
```

Лямбда AST · строки 374–381

```
373 Захват лямбды — [this, &Mesh]
375 Вызывает SelectionTids.Add(TriangleID)
376 Объявляет — FIndex3i Triangle = Mesh.GetTriangle(TriangleID);
377 Цикл — for (int i = 0; i < 3; ++i)
379   Вызывает SelectionVids.Add(Triangle[i])
```

<a id="sym-667062"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300402::__anon3571ec300602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 384 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300402::__anon3571ec300602(const UE::Geometry::FDynamicMesh3*, int32 Tid)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [this]
385 Возвращает !SelectionTids.Contains(Tid)
```

<a id="sym-667063"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 442 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300702()
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [this]
442 Вызывает AttribProps->ValidateSelectedAttribute(true)
442 Возвращает AttribProps->GetSelectedAttributeIndex()
```

<a id="sym-667064"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 443 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300802(int32 NewValue)
```

Лямбда AST · строки 443–443

```
443 Захват лямбды — [this]
443 Записывает в PendingNewSelectedIndex значение NewValue
```

<a id="sym-667065"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 448 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300902(bool)
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — [this]
449 Вызывает PreviewMesh->SetSecondaryBuffersVisibility(!BrushActionProps->bIsolateGeometrySelection)
```

<a id="sym-667066"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 453 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300a02(EMeshAttributePaintMaterialMode NewMode)
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — [this]
453 Вызывает UpdateMaterialMode(NewMode)
```

<a id="sym-667067"></a>

## UMeshAttributePaintTool::Setup::__anon3571ec300b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 455 · function

```
UMeshAttributePaintTool::Setup::__anon3571ec300b02(bool bNewValue)
```

Лямбда AST · строки 455–455

```
455 Захват лямбды — [this]
455 Вызывает UpdateFlatShadingSetting(bNewValue)
```

<a id="sym-667068"></a>

## UMeshAttributePaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 458 · function

```
void UMeshAttributePaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

Передаёт управление UDynamicMeshBrushTool::RegisterActions с аргументами ActionSet. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает UDynamicMeshBrushTool::RegisterActions(ActionSet)
```

<a id="sym-667069"></a>

## UMeshAttributePaintTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 466 · function

```
void UMeshAttributePaintTool::RequestAction(EMeshAttributePaintToolActions ActionType)
```

AST · строки 466–474

```
468 Если (bHavePendingAction)
470   Завершает вызов без значения
472 Записывает в PendingAction значение ActionType
473 Записывает в bHavePendingAction значение true
```

<a id="sym-667070"></a>

## UMeshAttributePaintTool::SetColorMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 477 · function

```
void UMeshAttributePaintTool::SetColorMap(TUniquePtr<FFloatAttributeColorMapper> ColorMap)
```

AST · строки 477–480

```
479 Записывает в ColorMapper значение MoveTemp(ColorMap)
```

<a id="sym-667071"></a>

## UMeshAttributePaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 483 · function

```
void UMeshAttributePaintTool::OnTick(float DeltaTime)
```

AST · строки 483–511

```
485 Вызывает SelectedAttributeWatcher.CheckAndUpdate()
487 Если (bStampPending)
489   Вызывает ApplyStamp(LastStamp)
490   Записывает в bStampPending значение false
493 Если (bHavePendingAction)
495   Вызывает ApplyAction(PendingAction)
496   Записывает в bHavePendingAction значение false
497   Записывает в PendingAction значение EMeshAttributePaintToolActions::NoAction
500 Если (PendingNewSelectedIndex >= 0)
502   Вызывает UpdateSelectedAttribute(PendingNewSelectedIndex)
503   Записывает в PendingNewSelectedIndex значение -1
506 Если (bVisibleAttributeValid == false)
508   Вызывает UpdateVisibleAttribute()
509   Записывает в bVisibleAttributeValid значение true
```

<a id="sym-667072"></a>

## UMeshAttributePaintTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 518 · function

```
void UMeshAttributePaintTool::OnBeginDrag(const FRay & WorldRay)
```

AST · строки 518–529

```
520 Вызывает UDynamicMeshBrushTool::OnBeginDrag(WorldRay)
522 Вызывает PreviewBrushROI.Reset()
523 Записывает в bInRemoveStroke значение GetCtrlToggle()
524 Записывает в bInSmoothStroke значение GetShiftToggle()
525 Вызывает BeginChange()
526 Записывает в StartStamp значение UBaseBrushTool::LastBrushStamp
527 Записывает в LastStamp значение StartStamp
528 Записывает в bStampPending значение true
```

<a id="sym-667073"></a>

## UMeshAttributePaintTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 533 · function

```
void UMeshAttributePaintTool::OnUpdateDrag(const FRay & WorldRay)
```

AST · строки 533–539

```
535 Вызывает UDynamicMeshBrushTool::OnUpdateDrag(WorldRay)
537 Записывает в LastStamp значение UBaseBrushTool::LastBrushStamp
538 Записывает в bStampPending значение true
```

<a id="sym-667074"></a>

## UMeshAttributePaintTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 543 · function

```
void UMeshAttributePaintTool::OnEndDrag(const FRay & Ray)
```

AST · строки 543–559

```
545 Вызывает UDynamicMeshBrushTool::OnEndDrag(Ray)
547 Записывает в bInRemoveStroke значение bInSmoothStroke = false
548 Записывает в bStampPending значение false
551 Если (ActiveChangeBuilder)
553   Если (TUniquePtr<FMeshAttributePaintChange> Change = EndChange())
555     Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(Change), LOCTEXT("AttributeValuesChange", "Paint"))
557   Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-667075"></a>

## UMeshAttributePaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 562 · function

```
bool UMeshAttributePaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 562–575

```
564 Вызывает UDynamicMeshBrushTool::OnUpdateHover(DevicePos)
567 Объявляет — FHitResult OutHit;
568 Если (UDynamicMeshBrushTool::HitTest(DevicePos.WorldRay, OutHit))
570   Вызывает PreviewBrushROI.Reset()
571   Вызывает CalculateVertexROI(LastBrushStamp, PreviewBrushROI)
574 Возвращает true
```

<a id="sym-667076"></a>

## UMeshAttributePaintTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 577 · function

```
bool UMeshAttributePaintTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 577–584

```
579 Возвращает PreviewMesh->FindRayIntersection(FRay3d(Ray), OutHit, [this](int32 Tid) { return (IsFilteringTrianglesBySelection() ? SelectionTids.Contains(Tid) : true) && (IsFilteringTrianglesByFrontFacing() ? !IsTriangleBackFacing(Tid, PreviewMesh->GetMesh()) : true); })
```

<a id="sym-667077"></a>

## UMeshAttributePaintTool::HitTest::__anon3571ec300c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 580 · function

```
UMeshAttributePaintTool::HitTest::__anon3571ec300c02(int32 Tid)
```

Лямбда AST · строки 580–583

```
579 Захват лямбды — [this]
581 Возвращает (IsFilteringTrianglesBySelection() ? SelectionTids.Contains(Tid) : true) && (IsFilteringTrianglesByFrontFacing() ? !IsTriangleBackFacing(Tid, PreviewMesh->GetMesh()) : true)
```

<a id="sym-667078"></a>

## UMeshAttributePaintTool::CalculateVertexROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 587 · function

```
void UMeshAttributePaintTool::CalculateVertexROI(const FBrushStampData & Stamp,TArray<int> & VertexROI)
```

AST · строки 587–635

```
589 Объявляет — FTransform3d Transform(PreviewMesh->GetTransform());
590 Объявляет — FVector3d StampPosLocal = Transform.InverseTransformPosition((FVector3d)Stamp.WorldPosition);
592 Объявляет — float Radius = GetCurrentBrushRadiusLocal();
593 Объявляет — float RadiusSqr = Radius * Radius;
594 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetPreviewDynamicMesh();
595 Объявляет — FAxisAlignedBox3d QueryBox(StampPosLocal, Radius);
597 Если (IsFilteringTrianglesBySelection() || IsFilteringTrianglesByFrontFacing())
599   Объявляет — FVector3d LocalEyePosition;
600   Если (IsFilteringTrianglesByFrontFacing())
602     Объявляет — FViewCameraState StateOut;
603     Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
604     Записывает в LocalEyePosition значение (CurrentTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position))
607   Вызывает VerticesOctree.ParallelRangeQuery(QueryBox, [this, Mesh, &StampPosLocal, RadiusSqr, &LocalEyePosition](int32 VertexID) { const bool bIsSelectionValid = !IsFilteringTrianglesBySelection() || SelectionVids.Contains(VertexID); bool bIsFrontFaceValid = !IsFilteringTrianglesByFrontFacing(); if (!bIsFrontFaceValid) { bIsFrontFaceValid = true; Mesh->EnumerateVertexTriangles(VertexID, [this, Mesh, &LocalEyePosition, &bIsFrontFaceValid](int32 TriID) { FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriID, Normal, Area, Centroid); bIsFrontFaceValid = bIsFrontFaceValid && Normal.Dot((Centroid - LocalEyePosition)) < 0; }); } return bIsSelectionValid && bIsFrontFaceValid && DistanceSquared(Mesh->GetVertex(VertexID), StampPosLocal) < RadiusSqr; }, VertexROI)
627 Иначе
629   Вызывает VerticesOctree.ParallelRangeQuery(QueryBox, [Mesh, &StampPosLocal, RadiusSqr](int32 VertexID) { return DistanceSquared(Mesh->GetVertex(VertexID), StampPosLocal) < RadiusSqr; }, VertexROI)
```

<a id="sym-667079"></a>

## UMeshAttributePaintTool::CalculateVertexROI::__anon3571ec300d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 609 · function

```
UMeshAttributePaintTool::CalculateVertexROI::__anon3571ec300d02(int32 VertexID)
```

Лямбда AST · строки 609–625

```
608 Захват лямбды — [this, Mesh, &StampPosLocal, RadiusSqr, &LocalEyePosition]
610 Объявляет — const bool bIsSelectionValid = !IsFilteringTrianglesBySelection() || SelectionVids.Contains(VertexID);
611 Объявляет — bool bIsFrontFaceValid = !IsFilteringTrianglesByFrontFacing();
612 Если (!bIsFrontFaceValid)
614   Записывает в bIsFrontFaceValid значение true
615   Вызывает Mesh->EnumerateVertexTriangles(VertexID, [this, Mesh, &LocalEyePosition, &bIsFrontFaceValid](int32 TriID) { FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriID, Normal, Area, Centroid); bIsFrontFaceValid = bIsFrontFaceValid && Normal.Dot((Centroid - LocalEyePosition)) < 0; })
623 Возвращает bIsSelectionValid && bIsFrontFaceValid && DistanceSquared(Mesh->GetVertex(VertexID), StampPosLocal) < RadiusSqr
```

<a id="sym-667080"></a>

## UMeshAttributePaintTool::CalculateVertexROI::__anon3571ec300d02::__anon3571ec300e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 616 · function

```
UMeshAttributePaintTool::CalculateVertexROI::__anon3571ec300d02::__anon3571ec300e02(int32 TriID)
```

Лямбда AST · строки 616–621

```
615 Захват лямбды — [this, Mesh, &LocalEyePosition, &bIsFrontFaceValid]
617 Объявляет — FVector3d Normal, Centroid;
618 Объявляет — double Area;
619 Вызывает Mesh->GetTriInfo(TriID, Normal, Area, Centroid)
620 Записывает в bIsFrontFaceValid значение bIsFrontFaceValid && Normal.Dot((Centroid - LocalEyePosition)) < 0
```

<a id="sym-667081"></a>

## UMeshAttributePaintTool::CalculateVertexROI::__anon3571ec300f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 631 · function

```
UMeshAttributePaintTool::CalculateVertexROI::__anon3571ec300f02(int32 VertexID)
```

Лямбда AST · строки 631–633

```
630 Захват лямбды — [Mesh, &StampPosLocal, RadiusSqr]
632 Возвращает DistanceSquared(Mesh->GetVertex(VertexID), StampPosLocal) < RadiusSqr
```

<a id="sym-667082"></a>

## UMeshAttributePaintTool::InitializeAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 644 · function

```
void UMeshAttributePaintTool::InitializeAttributes()
```

AST · строки 644–678

```
646 Вызывает AttribProps->Initialize(AttributeSource->GetAttributeList(), true)
648 Если (AttribProps->Attributes.Num() == 0)
650   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("StartAttribPaintFailed", "No Float attributes exist for this mesh. Use the Attribute Editor to create one."), EToolMessageLevel::UserWarning)
654 Иначе
657   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
660 Записывает в AttributeBufferCount значение AttributeSource->GetAttributeElementNum()
661 Объявляет — TArray<FName> AttributeNames = AttributeSource->GetAttributeList();
663 Вызывает Attributes.SetNum(AttributeNames.Num())
664 Цикл — for (int32 k = 0; k < AttributeNames.Num(); ++k)
666   Записывает в Attributes[k].Name значение AttributeNames[k]
667   Записывает в Attributes[k].Attribute значение AttributeSource->GetAttribute(AttributeNames[k])
668   Вызывает Attributes[k].CurrentValues.SetNum(AttributeBufferCount)
669   Цикл — for (int32 i = 0; i < AttributeBufferCount; ++i)
671     Записывает в Attributes[k].CurrentValues[i] значение Attributes[k].Attribute->GetValue(i)
673   Записывает в Attributes[k].InitialValues значение Attributes[k].CurrentValues
676 Записывает в CurrentAttributeIndex значение -1
677 Записывает в PendingNewSelectedIndex значение -1
```

<a id="sym-667083"></a>

## UMeshAttributePaintTool::StoreCurrentAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 683 · function

```
void UMeshAttributePaintTool::StoreCurrentAttribute()
```

AST · строки 683–695

```
685 Если (CurrentAttributeIndex >= 0)
687   Объявляет — FAttributeData& AttribData = Attributes[CurrentAttributeIndex];
688   Цикл — for (int32 k = 0; k < AttributeBufferCount; ++k)
690     Вызывает AttribData.Attribute->SetValue(k, AttribData.CurrentValues[k])
692   Записывает в CurrentAttributeIndex значение -1
693   Записывает в CurrentValueRange значение FInterval1f(0.0f, 1.0f)
```

<a id="sym-667084"></a>

## UMeshAttributePaintTool::UpdateVisibleAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 698 · function

```
void UMeshAttributePaintTool::UpdateVisibleAttribute()
```

AST · строки 698–728

```
701 Вызывает StoreCurrentAttribute()
703 Записывает в CurrentAttributeIndex значение AttribProps->GetSelectedAttributeIndex()
705 Если (CurrentAttributeIndex >= 0)
707   Объявляет — FAttributeData& AttribData = Attributes[CurrentAttributeIndex];
708   Записывает в CurrentValueRange значение AttribData.Attribute->GetValueRange()
711   Вызывает PreviewMesh->EditMesh([&](FDynamicMesh3& Mesh) { FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors(); FNonManifoldMappingSupport NonManifoldMappingSupport(Mesh); for (int32 vid : Mesh.VertexIndicesItr()) { const int32 srcvid = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(vid); const float Value = AttribData.CurrentValues[srcvid]; const FVector4f Color4f = ToVector4<float>(ColorMapper->ToColor(Value)); // Note: This tool specifically constructs the color overlay element IDs to exactly match vertex IDs checkSlow(ColorOverlay->GetParentVertex(vid) == vid); ColorOverlay->SetElement(vid, Color4f); } })
726   Записывает в AttribProps->Attribute значение AttribData.Name.ToString()
```

<a id="sym-667085"></a>

## UMeshAttributePaintTool::UpdateVisibleAttribute::__anon3571ec301002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 712 · function

```
UMeshAttributePaintTool::UpdateVisibleAttribute::__anon3571ec301002(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 712–724

```
711 Захват лямбды — [&]
713 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors();
714 Объявляет — FNonManifoldMappingSupport NonManifoldMappingSupport(Mesh);
715 Перебор — for (int32 vid : Mesh.VertexIndicesItr())
717   Объявляет — const int32 srcvid = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(vid);
718   Объявляет — const float Value = AttribData.CurrentValues[srcvid];
719   Объявляет — const FVector4f Color4f = ToVector4<float>(ColorMapper->ToColor(Value));
721   Вызывает checkSlow(ColorOverlay->GetParentVertex(vid) == vid)
722   Вызывает ColorOverlay->SetElement(vid, Color4f)
```

<a id="sym-667086"></a>

## UMeshAttributePaintTool::CalculateBrushFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 740 · function

```
double UMeshAttributePaintTool::CalculateBrushFalloff(double Distance)
```

AST · строки 740–752

```
742 Объявляет — double f = FMathd::Clamp(1.0 - BrushProperties->BrushFalloffAmount, 0.0, 1.0);
743 Объявляет — double d = Distance / GetCurrentBrushRadiusLocal();
744 Объявляет — double w = 1;
745 Если (d > f)
747   Записывает в d значение FMathd::Clamp((d - f) / (1.0 - f), 0.0, 1.0)
748   Записывает в w значение (1.0 - d * d)
749   Записывает в w значение w * w * w
751 Возвращает w
```

<a id="sym-667087"></a>

## UMeshAttributePaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 756 · function

```
void UMeshAttributePaintTool::ApplyStamp(const FBrushStampData & Stamp)
```

AST · строки 756–842

```
758 Если (CurrentAttributeIndex < 0)
760   Завершает вызов без значения
763 Объявляет — FAttributeData& AttribData = Attributes[CurrentAttributeIndex];
765 Объявляет — FStampActionData ActionData;
766 Вызывает CalculateVertexROI(Stamp, ActionData.ROIVertices)
768 Выбор ветви — switch (BrushActionProps->BrushAction)
770   Ветка EBrushActionMode::FloodFill
772     Объявляет — const bool bEmptyROIVertices = (ActionData.ROIVertices.Num() == 0);
773     Если (bEmptyROIVertices)
775       Объявляет — const int32 TID = Stamp.HitResult.FaceIndex;
776       Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetPreviewDynamicMesh();
777       Если (Mesh->IsTriangle(TID))
779         Объявляет — const FIndex3i VIDs = Mesh->GetTriangle(TID);
780         Вызывает ActionData.ROIVertices.Add(VIDs[0])
783     Вызывает ApplyStamp_FloodFill(Stamp, ActionData)
784     Выходит из ближайшего цикла или switch — break;
786   Ветка EBrushActionMode::Paint
787     Вызывает ApplyStamp_Paint(Stamp, ActionData, {BrushActionProps->BrushValue, bInSmoothStroke, bInRemoveStroke})
788     Выходит из ближайшего цикла или switch — break;
789   Ветка EBrushActionMode::Smooth
790     Вызывает ApplyStamp_Paint(Stamp, ActionData, {BrushActionProps->BrushValue, true, bInRemoveStroke})
791     Выходит из ближайшего цикла или switch — break;
792   Ветка EBrushActionMode::Erase
793     Вызывает ApplyStamp_Paint(Stamp, ActionData, {BrushActionProps->BrushValue, bInSmoothStroke, !bInRemoveStroke})
794     Выходит из ближайшего цикла или switch — break;
795   Ветка default
796     Вызывает ensure(false)
801 Объявляет — TFuture<void> ChangeBuilderCompute;
802 Если (ActiveChangeBuilder)
804   Записывает в ChangeBuilderCompute значение Async(AttributePaintToolAsyncExecTarget, [this, &ActionData]() { ActiveChangeBuilder->UpdateValues(ActionData.ROIVertices, ActionData.ROIBefore, ActionData.ROIAfter); })
811 Вызывает PreviewMesh->DeferredEditMesh([&](FDynamicMesh3& Mesh) { TArray<int> ElIDs; FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors(); FNonManifoldMappingSupport NonManifoldMappingSupport(Mesh); int32 NumVertices = ActionData.ROIVertices.Num(); for (int32 k = 0; k < NumVertices; ++k) { int32 vid = ActionData.ROIVertices[k]; int32 srcvid = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(vid); AttribData.CurrentValues[srcvid] = ActionData.ROIAfter[k]; FVector4f NewColor(ToVector4<float>(ColorMapper->ToColor(ActionData.ROIAfter[k]))); // Note: This tool specifically constructs the color overlay element IDs to exactly match vertex IDs checkSlow(ColorOverlay->GetParentVertex(vid) == vid); ColorOverlay->SetElement(vid, NewColor); AttribData.Attribute->SetValue(vid, AttribData.CurrentValues[srcvid]); ElIDs.Reset(); } }, false)
832 Если (ViewProperties->MaterialMode == EMeshAttributePaintMaterialMode::Shaded || ViewProperties->MaterialMode == EMeshAttributePaintMaterialMode::ColorOnly)
835   Вызывает PreviewMesh->NotifyVertexRegionDeferredEditCompleted(ActionData.ROIVertices, EMeshRenderAttributeFlags::VertexColors)
838 Если (ActiveChangeBuilder)
840   Вызывает ChangeBuilderCompute.Wait()
```

<a id="sym-667088"></a>

## UMeshAttributePaintTool::ApplyStamp::__anon3571ec301102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 805 · function

```
UMeshAttributePaintTool::ApplyStamp::__anon3571ec301102()
```

Лямбда AST · строки 805–807

```
804 Захват лямбды — [this, &ActionData]
806 Вызывает ActiveChangeBuilder->UpdateValues(ActionData.ROIVertices, ActionData.ROIBefore, ActionData.ROIAfter)
```

<a id="sym-667089"></a>

## UMeshAttributePaintTool::ApplyStamp::__anon3571ec301202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 812 · function

```
UMeshAttributePaintTool::ApplyStamp::__anon3571ec301202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 812–829

```
811 Захват лямбды — [&]
813 Объявляет — TArray<int> ElIDs;
814 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors();
815 Объявляет — FNonManifoldMappingSupport NonManifoldMappingSupport(Mesh);
816 Объявляет — int32 NumVertices = ActionData.ROIVertices.Num();
817 Цикл — for (int32 k = 0; k < NumVertices; ++k)
819   Объявляет — int32 vid = ActionData.ROIVertices[k];
820   Объявляет — int32 srcvid = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(vid);
821   Записывает в AttribData.CurrentValues[srcvid] значение ActionData.ROIAfter[k]
822   Объявляет — FVector4f NewColor(ToVector4<float>(ColorMapper->ToColor(ActionData.ROIAfter[k])));
824   Вызывает checkSlow(ColorOverlay->GetParentVertex(vid) == vid)
825   Вызывает ColorOverlay->SetElement(vid, NewColor)
826   Вызывает AttribData.Attribute->SetValue(vid, AttribData.CurrentValues[srcvid])
827   Вызывает ElIDs.Reset()
```

<a id="sym-667090"></a>

## UMeshAttributePaintTool::UpdateMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 844 · function

```
void UMeshAttributePaintTool::UpdateMaterialMode(EMeshAttributePaintMaterialMode MaterialMode)
```

AST · строки 844–874

```
846 Если (MaterialMode == EMeshAttributePaintMaterialMode::Shaded)
848   Объявляет — UMaterialInterface* SculptMaterial = ToolSetupUtil::GetVertexColorSculptMaterial(GetToolManager());
849   Если (SculptMaterial != nullptr)
851     Записывает в ActiveOverrideMaterial значение UMaterialInstanceDynamic::Create(SculptMaterial, this)
854 Иначе
854   Если (MaterialMode == EMeshAttributePaintMaterialMode::ColorOnly && GEngine && GEngine->VertexColorViewModeMaterial_ColorOnly)
858     Записывает в ActiveOverrideMaterial значение nullptr
859     Вызывает PreviewMesh->SetOverrideRenderMaterial(GEngine->VertexColorViewModeMaterial_ColorOnly)
861   Иначе
861     Если (MaterialMode == EMeshAttributePaintMaterialMode::ExistingMaterial)
863       Записывает в ActiveOverrideMaterial значение nullptr
864       Вызывает PreviewMesh->ClearOverrideRenderMaterial()
867 Если (ActiveOverrideMaterial != nullptr)
869   Вызывает PreviewMesh->SetOverrideRenderMaterial(ActiveOverrideMaterial)
870   Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (ViewProperties->bFlatShading) ? 1.0f : 0.0f)
873 Вызывает PreviewMesh->SetShadowsEnabled(false)
```

<a id="sym-667091"></a>

## UMeshAttributePaintTool::UpdateFlatShadingSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 876 · function

```
void UMeshAttributePaintTool::UpdateFlatShadingSetting(bool bNewValue)
```

AST · строки 876–882

```
878 Если (ActiveOverrideMaterial != nullptr)
880   Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (bNewValue) ? 1.0f : 0.0f)
```

<a id="sym-667092"></a>

## UMeshAttributePaintTool::ApplyStamp_Paint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 884 · function

```
void UMeshAttributePaintTool::ApplyStamp_Paint(const FBrushStampData & Stamp,FStampActionData & ActionData)
```

Передаёт управление ApplyStamp_Paint с аргументами Stamp, ActionData, {1.0f, bInSmoothStroke, bInRemoveStroke}. Сам вызов записан как отдельная инструкция.

AST · строки 884–887

```
886 Вызывает ApplyStamp_Paint(Stamp, ActionData, {1.0f, bInSmoothStroke, bInRemoveStroke})
```

<a id="sym-667093"></a>

## UMeshAttributePaintTool::ApplyStamp_Paint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 889 · function

```
void UMeshAttributePaintTool::ApplyStamp_Paint(const FBrushStampData & Stamp,FStampActionData & ActionData,const FBrushActionData & BrushData)
```

AST · строки 889–944

```
891 Объявляет — FTransform3d Transform(PreviewMesh->GetTransform());
892 Объявляет — FVector3d StampPosLocal = Transform.InverseTransformPosition((FVector3d)Stamp.WorldPosition);
894 Объявляет — int32 NumVertices = ActionData.ROIVertices.Num();
895 Вызывает ActionData.ROIBefore.SetNum(NumVertices)
896 Вызывает ActionData.ROIAfter.SetNum(NumVertices)
898 Объявляет — FAttributeData& AttribData = Attributes[CurrentAttributeIndex];
900 Объявляет — const FDynamicMesh3* CurrentMesh = PreviewMesh->GetMesh();
901 Объявляет — FNonManifoldMappingSupport NonManifoldMappingSupport(*CurrentMesh);
902 Если (BrushData.bSmooth)
904   Объявляет — constexpr float SmoothSpeed = 0.25f;
906   Цикл — for (int32 k = 0; k < NumVertices; ++k)
908     Объявляет — int32 vid = ActionData.ROIVertices[k];
909     Объявляет — FVector3d Position = CurrentMesh->GetVertex(vid);
910     Объявляет — float ValueSum = 0, WeightSum = 0;
911     Перебор — for (int32 NbrVID : CurrentMesh->VtxVerticesItr(vid))
913       Объявляет — int32 srcNbrVID = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(NbrVID);
914       Объявляет — FVector3d NbrPos = CurrentMesh->GetVertex(NbrVID);
915       Объявляет — float Weight = FMathf::Clamp(1.0f / DistanceSquared(NbrPos, Position), 0.0001f, 1000.0f);
916       Обновляет ValueSum операцией += с Weight * AttribData.CurrentValues[srcNbrVID]
917       Обновляет WeightSum операцией += с Weight
919     Обновляет ValueSum операцией /= с WeightSum
921     Объявляет — float Falloff = (float)CalculateBrushFalloff(Distance(Position, StampPosLocal));
922     Объявляет — const int32 srcvid = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(vid);
923     Объявляет — float NewValue = FMathf::Lerp(AttribData.CurrentValues[srcvid], ValueSum, SmoothSpeed*Falloff);
925     Записывает в ActionData.ROIBefore[k] значение AttribData.CurrentValues[srcvid]
926     Записывает в ActionData.ROIAfter[k] значение CurrentValueRange.Clamp(NewValue)
929 Иначе
931   Объявляет — const float TargetValue = BrushData.bErase ? CurrentValueRange.Min : BrushData.BrushValue;
932   Объявляет — const float UseStrength = BrushProperties->BrushStrength * CurrentValueRange.Length();
933   Цикл — for (int32 k = 0; k < NumVertices; ++k)
935     Объявляет — const int32 vid = ActionData.ROIVertices[k];
936     Объявляет — const int32 srcvid = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(vid);
937     Объявляет — const FVector3d Position = CurrentMesh->GetVertex(vid);
938     Объявляет — const float Falloff = static_cast<float>(CalculateBrushFalloff(Distance(Position, StampPosLocal)));
939     Записывает в ActionData.ROIBefore[k] значение AttribData.CurrentValues[srcvid]
940     Объявляет — const float ValueAfter = FMath::Lerp(ActionData.ROIBefore[k], TargetValue, UseStrength*Falloff);
941     Записывает в ActionData.ROIAfter[k] значение CurrentValueRange.Clamp(ValueAfter)
```

<a id="sym-667094"></a>

## UMeshAttributePaintTool::ApplyStamp_FloodFill

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 947 · function

```
void UMeshAttributePaintTool::ApplyStamp_FloodFill(const FBrushStampData & Stamp,FStampActionData & ActionData)
```

AST · строки 947–1017

```
949 Объявляет — FAttributeData& AttribData = Attributes[CurrentAttributeIndex];
950 Объявляет — const FDynamicMesh3* CurrentMesh = PreviewMesh->GetMesh();
953 Объявляет — TSet<int32> RemainingTriangles;
954 Перебор — for (int32 vid : ActionData.ROIVertices)
956   Если (IsFilteringTrianglesBySelection())
958     Вызывает CurrentMesh->EnumerateVertexTriangles(vid, [&](int32 tid) { if (SelectionTids.Contains(tid)) { RemainingTriangles.Add(tid); } })
966   Иначе
968     Вызывает CurrentMesh->EnumerateVertexTriangles(vid, [&](int32 tid) { RemainingTriangles.Add(tid); })
972 Объявляет — float SetValue = BrushProperties->BrushStrength * CurrentValueRange.Length();
973 Если (bInRemoveStroke)
975   Записывает в SetValue значение CurrentValueRange.Min
978 Объявляет — FNonManifoldMappingSupport NonManifoldMappingSupport(*CurrentMesh);
979 Вызывает ActionData.ROIVertices.Reset()
980 Объявляет — TArray<int32> InputTriROI, OutputTriROI, QueueTempBuffer;
981 Объявляет — TSet<int32> DoneTempBuffer, DoneVertices;
982 Цикл с условием — while (RemainingTriangles.Num() > 0)
984   Вызывает OutputTriROI.Reset()
985   Вызывает QueueTempBuffer.Reset()
986   Вызывает DoneTempBuffer.Reset()
987   Вызывает InputTriROI.Reset()
989   Вызывает InputTriROI.Add(*RemainingTriangles.CreateConstIterator())
990   Объявляет — TFunction<bool(int32, int32)> TidFilter = [](int32, int32){ return true; };
991   Если (IsFilteringTrianglesBySelection())
993     Записывает в TidFilter значение [this](int32 Index, int32 Tid) { return SelectionTids.Contains(Tid); }
995   Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(CurrentMesh, InputTriROI, OutputTriROI, &QueueTempBuffer, &DoneTempBuffer, TidFilter)
997   Перебор — for (int32 tid : OutputTriROI)
999     Вызывает RemainingTriangles.Remove(tid)
1000     Объявляет — FIndex3i TriVertices = CurrentMesh->GetTriangle(tid);
1001     Цикл — for (int32 j = 0; j < 3; ++j)
1003       Если (DoneVertices.Contains(TriVertices[j]) == false)
1005         Объявляет — int32 vid = TriVertices[j];
1006         Вызывает ActionData.ROIVertices.Add(vid)
1007         Объявляет — int32 srcvid = NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(vid);
1008         Вызывает ActionData.ROIBefore.Add(AttribData.CurrentValues[srcvid])
1009         Вызывает ActionData.ROIAfter.Add(SetValue)
1010         Вызывает DoneVertices.Add(vid)
```

<a id="sym-667095"></a>

## UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 959 · function

```
UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301302(int32 tid)
```

Лямбда AST · строки 959–964

```
958 Захват лямбды — [&]
960 Если (SelectionTids.Contains(tid))
962   Вызывает RemainingTriangles.Add(tid)
```

<a id="sym-667096"></a>

## UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 968 · function

```
UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301402(int32 tid)
```

Лямбда AST · строки 968–968

```
968 Захват лямбды — [&]
968 Вызывает RemainingTriangles.Add(tid)
```

<a id="sym-667097"></a>

## UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 990 · function

```
UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301502(int32, int32)
```

Лямбда AST · строки 990–990

```
990 Захват лямбды — []
990 Возвращает true
```

<a id="sym-667098"></a>

## UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 993 · function

```
UMeshAttributePaintTool::ApplyStamp_FloodFill::__anon3571ec301602(int32 Index, int32 Tid)
```

Лямбда AST · строки 993–993

```
993 Захват лямбды — [this]
993 Возвращает SelectionTids.Contains(Tid)
```

<a id="sym-667099"></a>

## UMeshAttributePaintTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1023 · function

```
void UMeshAttributePaintTool::ApplyAction(EMeshAttributePaintToolActions ActionType)
```

AST · строки 1023–1028

```
1024 Пустое тело функции.
```

<a id="sym-667100"></a>

## UMeshAttributePaintTool::UpdateSelectedAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1032 · function

```
void UMeshAttributePaintTool::UpdateSelectedAttribute(int32 NewSelectedIndex)
```

AST · строки 1032–1037

```
1034 Вызывает AttribProps->Initialize(AttributeSource->GetAttributeList(), false)
1035 Записывает в AttribProps->Attribute значение AttribProps->Attributes[FMath::Clamp(NewSelectedIndex, 0, AttribProps->Attributes.Num() - 1)]
1036 Записывает в bVisibleAttributeValid значение false
```

<a id="sym-667101"></a>

## UMeshAttributePaintTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1042 · function

```
void UMeshAttributePaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 1042–1067

```
1044 Объявляет — const FString PropertyCacheId = GetPropertyCacheIdentifier();
1045 Вызывает BrushProperties->SaveProperties(this, PropertyCacheId)
1046 Вызывает BrushActionProps->SaveProperties(this, PropertyCacheId)
1047 Вызывает ViewProperties->SaveProperties(this, PropertyCacheId)
1049 Вызывает StoreCurrentAttribute()
1051 Если (ShutdownType == EToolShutdownType::Accept)
1054   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshAttributePaintTool", "Edit Attributes"))
1056   Если (EditedMesh.IsValid())
1058     Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Target, EditedMesh.Get())
1060   Иначе
1062     Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *EditedDynamicMesh, false)
1065   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667102"></a>

## UMeshAttributePaintTool::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1070 · function

```
FString UMeshAttributePaintTool::GetPropertyCacheIdentifier() const
```

Возвращает результат TEXT с аргументами "UMeshAttributePaintTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает TEXT("UMeshAttributePaintTool")
```

<a id="sym-667103"></a>

## UMeshAttributePaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1076 · function

```
void UMeshAttributePaintTool::BeginChange()
```

AST · строки 1076–1091

```
1078 Если (CurrentAttributeIndex < 0)
1080   Вызывает ActiveChangeBuilder.Reset()
1081   Завершает вызов без значения
1083 Если (! ActiveChangeBuilder)
1085   Записывает в ActiveChangeBuilder значение MakeUnique<TIndexedValuesChangeBuilder<float, FMeshAttributePaintChange>>()
1087 Вызывает ActiveChangeBuilder->BeginNewChange()
1088 Записывает в ActiveChangeBuilder->Change->CustomData значение CurrentAttributeIndex
1090 Вызывает LongTransactions.Open(LOCTEXT("AttributeValuesChange", "Paint"), GetToolManager())
```

<a id="sym-667104"></a>

## UMeshAttributePaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1094 · function

```
TUniquePtr<FMeshAttributePaintChange> UMeshAttributePaintTool::EndChange()
```

AST · строки 1094–1118

```
1096 Если (!ensure(ActiveChangeBuilder))
1098   Возвращает nullptr
1101 Объявляет — TUniquePtr<FMeshAttributePaintChange> Result = ActiveChangeBuilder->ExtractResult();
1102 Если (Result)
1104   Записывает в Result->ApplyFunction значение [](UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values) { UMeshAttributePaintTool* Tool = CastChecked<UMeshAttributePaintTool>(Object); Tool->ExternalUpdateValues(AttribIndex, Indices, Values); }
1109   Записывает в Result->RevertFunction значение [](UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values) { UMeshAttributePaintTool* Tool = CastChecked<UMeshAttributePaintTool>(Object); Tool->ExternalUpdateValues(AttribIndex, Indices, Values); }
1114   Возвращает MoveTemp(Result)
1117 Возвращает nullptr
```

<a id="sym-667105"></a>

## UMeshAttributePaintTool::EndChange::__anon3571ec301702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1105 · function

```
UMeshAttributePaintTool::EndChange::__anon3571ec301702(UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values)
```

Лямбда AST · строки 1105–1108

```
1104 Захват лямбды — []
1106 Объявляет — UMeshAttributePaintTool* Tool = CastChecked<UMeshAttributePaintTool>(Object);
1107 Вызывает Tool->ExternalUpdateValues(AttribIndex, Indices, Values)
```

<a id="sym-667106"></a>

## UMeshAttributePaintTool::EndChange::__anon3571ec301802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1110 · function

```
UMeshAttributePaintTool::EndChange::__anon3571ec301802(UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values)
```

Лямбда AST · строки 1110–1113

```
1109 Захват лямбды — []
1111 Объявляет — UMeshAttributePaintTool* Tool = CastChecked<UMeshAttributePaintTool>(Object);
1112 Вызывает Tool->ExternalUpdateValues(AttribIndex, Indices, Values)
```

<a id="sym-667107"></a>

## UMeshAttributePaintTool::ExternalUpdateValues

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1122 · function

```
void UMeshAttributePaintTool::ExternalUpdateValues(int32 AttribIndex,const TArray<int32> & VertexIndices,const TArray<float> & NewValues)
```

AST · строки 1122–1151

```
1124 Если (!ensure(Attributes.IsValidIndex(AttribIndex)))
1126   Завершает вызов без значения
1128 Объявляет — FAttributeData& AttribData = Attributes[AttribIndex];
1130 Объявляет — int32 NumV = VertexIndices.Num();
1131 Цикл — for (int32 k = 0; k < NumV; ++k)
1133   Записывает в AttribData.CurrentValues[VertexIndices[k]] значение NewValues[k]
1136 Если (AttribIndex == CurrentAttributeIndex)
1138   Вызывает PreviewMesh->EditMesh([&](FDynamicMesh3& Mesh) { FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors(); for (int32 vid : VertexIndices) { FVector4f NewColor( ToVector4<float>(ColorMapper->ToColor(AttribData.CurrentValues[vid])) ); // Note: This tool specifically constructs the color overlay element IDs to exactly match vertex IDs checkSlow(ColorOverlay->GetParentVertex(vid) == vid); ColorOverlay->SetElement(vid, NewColor); AttribData.Attribute->SetValue(vid, AttribData.CurrentValues[vid]); } })
```

<a id="sym-667108"></a>

## UMeshAttributePaintTool::ExternalUpdateValues::__anon3571ec301902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1139 · function

```
UMeshAttributePaintTool::ExternalUpdateValues::__anon3571ec301902(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1139–1149

```
1138 Захват лямбды — [&]
1140 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors();
1141 Перебор — for (int32 vid : VertexIndices)
1143   Объявляет — FVector4f NewColor( ToVector4<float>(ColorMapper->ToColor(AttribData.CurrentValues[vid])) );
1145   Вызывает checkSlow(ColorOverlay->GetParentVertex(vid) == vid)
1146   Вызывает ColorOverlay->SetElement(vid, NewColor)
1147   Вызывает AttribData.Attribute->SetValue(vid, AttribData.CurrentValues[vid])
```

<a id="sym-667109"></a>

## UMeshAttributePaintTool::IsFilteringTrianglesBySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1153 · function

```
bool UMeshAttributePaintTool::IsFilteringTrianglesBySelection() const
```

AST · строки 1153–1156

```
1155 Возвращает BrushActionProps->bIsolateGeometrySelection && !SelectionTids.IsEmpty()
```

<a id="sym-667110"></a>

## UMeshAttributePaintTool::IsFilteringTrianglesByFrontFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1158 · function

```
bool UMeshAttributePaintTool::IsFilteringTrianglesByFrontFacing() const
```

Возвращает результат применения оператора ! к BrushProperties->bHitBackFaces.

AST · строки 1158–1161

```
1160 Возвращает !BrushProperties->bHitBackFaces
```

<a id="sym-667111"></a>

## UMeshAttributePaintTool::IsTriangleBackFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshAttributePaintTool.cpp, строка 1163 · function

```
bool UMeshAttributePaintTool::IsTriangleBackFacing(int32 TriangleID,const FDynamicMesh3 * QueryMesh) const
```

AST · строки 1163–1178

```
1165 Если (TriangleID != IndexConstants::InvalidID)
1167   Объявляет — FViewCameraState StateOut;
1168   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1169   Объявляет — FVector3d LocalEyePosition(CurrentTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
1171   Объявляет — FVector3d Normal, Centroid;
1172   Объявляет — double Area;
1173   Вызывает QueryMesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
1175   Возвращает (Normal.Dot((Centroid - LocalEyePosition)) >= 0)
1177 Возвращает false
```

<a id="sym-667112"></a>

## UMeshGroupPaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 61 · function

```
UMeshSurfacePointTool * UMeshGroupPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 61–66

```
63 Объявляет — UMeshGroupPaintTool* SculptTool = NewObject<UMeshGroupPaintTool>(SceneState.ToolManager);
64 Вызывает SculptTool->SetWorld(SceneState.World)
65 Возвращает SculptTool
```

<a id="sym-667113"></a>

## UMeshGroupPaintToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 67 · function

```
bool UMeshGroupPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 67–72

```
69 Возвращает UMeshSurfacePointMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-667114"></a>

## UMeshGroupPaintToolBuilder::CanBuildTool::__anoncdc4d5890202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 71 · function

```
UMeshGroupPaintToolBuilder::CanBuildTool::__anoncdc4d5890202(UActorComponent& Component)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-667115"></a>

## UMeshGroupPaintToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 77 · function

```
void UMeshGroupPaintToolActionPropertySet::PostAction(EMeshGroupPaintToolActions Action)
```

AST · строки 77–83

```
79 Если (ParentTool.IsValid())
81   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-667116"></a>

## UMeshGroupPaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 93 · function

```
void UMeshGroupPaintTool::Setup()
```

AST · строки 93–256

```
95 Вызывает UMeshSculptToolBase::Setup()
97 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Paint PolyGroups"))
100 Объявляет — FActorSpawnParameters SpawnInfo;
101 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
102 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(PreviewMeshActor)
103 Вызывает InitializeSculptMeshComponent(DynamicMeshComponent, PreviewMeshActor)
106 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
107 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
109   Вызывает DynamicMeshComponent->SetMaterial(k, MaterialSet.Materials[k])
112 Вызывает DynamicMeshComponent->SetInvalidateProxyOnChangeEnabled(false)
113 Записывает в OnDynamicMeshComponentChangedHandle значение DynamicMeshComponent->OnMeshChanged.AddUObject(this, &UMeshGroupPaintTool::OnDynamicMeshComponentChanged)
115 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
116 Вызывает Mesh->EnableVertexColors(FVector3f::One())
117 Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetBounds(true);
119 Объявляет — TFuture<void> PrecomputeFuture = Async(GroupPaintToolAsyncExecTarget, [&]() { PrecomputeFilterData(); });
124 Объявляет — TFuture<void> OctreeFuture = Async(GroupPaintToolAsyncExecTarget, [&]() { // initialize dynamic octree if (Mesh->TriangleCount() > 100000) { Octree.RootDimension = Bounds.MaxDim() / 10.0; Octree.SetMaxTreeDepth(4); } else { Octree.RootDimension = Bounds.MaxDim(); Octree.SetMaxTreeDepth(8); } Octree.Initialize(Mesh); //Octree.CheckValidity(EValidityCheckFailMode::Check, true, true); //FDynamicMeshOctree3::FStatistics Stats; //Octree.ComputeStatistics(Stats); //UE_LOGF(LogTemp, Warning, "Octree Stats: %ls", *Stats.ToString()); });
145 Объявляет — TUniquePtr<FMeshRenderDecomposition> Decomp = MakeUnique<FMeshRenderDecomposition>();
146 Вызывает FMeshRenderDecomposition::BuildChunkedDecomposition(Mesh, &MaterialSet, *Decomp)
147 Вызывает Decomp->BuildAssociations(Mesh)
149 Вызывает DynamicMeshComponent->SetExternalDecomposition(MoveTemp(Decomp))
153 Записывает в MinimumBrushAdaptiveSizeRatio значение 0.001
154 Вызывает UMeshSculptToolBase::InitializeBrushSizeRange(Bounds)
156 Записывает в FilterProperties значение NewObject<UGroupPaintBrushFilterProperties>(this)
159 Записывает в PolyLassoMechanic значение NewObject<UPolyLassoMarqueeMechanic>(this)
160 Вызывает PolyLassoMechanic->Setup(this)
161 Вызывает PolyLassoMechanic->SetIsEnabled(false)
162 Записывает в PolyLassoMechanic->SpacingTolerance значение 10.0f
163 Вызывает PolyLassoMechanic->OnDrawPolyLassoFinished.AddUObject(this, &UMeshGroupPaintTool::OnPolyLassoFinished)
165 Записывает в PolygroupLayerProperties значение NewObject<UPolygroupLayersProperties>(this)
166 Записывает в PolygroupLayerProperties->bSupportLabels значение true
167 Вызывает PolygroupLayerProperties->RestoreProperties(this, TEXT("MeshGroupPaintTool"))
168 Вызывает PolygroupLayerProperties->InitializeGroupLayers(GetSculptMesh())
169 Вызывает PolygroupLayerProperties->WatchProperty(PolygroupLayerProperties->ActiveGroupLayer, [&](FName) { OnSelectedGroupLayerChanged(); })
170 Вызывает UpdateActiveGroupLayer()
171 Вызывает AddToolPropertySource(PolygroupLayerProperties)
174 Вызывает FilterProperties->WatchProperty(FilterProperties->SubToolType, [this](EMeshGroupPaintInteractionType NewType) { UpdateSubToolType(NewType); })
176 Вызывает FilterProperties->WatchProperty(FilterProperties->BrushSize, [this](float NewSize) { UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize = NewSize; CalculateBrushRadius(); })
178 Вызывает FilterProperties->WatchProperty(FilterProperties->bHitBackFaces, [this](bool bNewValue) { UMeshSculptToolBase::BrushProperties->bHitBackFaces = bNewValue; })
180 Вызывает FilterProperties->RestoreProperties(this)
181 Записывает в FilterProperties->BrushSize значение UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize
182 Записывает в FilterProperties->bHitBackFaces значение UMeshSculptToolBase::BrushProperties->bHitBackFaces
183 Записывает в FilterProperties->SetGroup значение IsPaintingLabel() ? LabelAdapter->GetMaxGroupID() : ActiveGroupSet->MaxGroupID
184 Вызывает AddToolPropertySource(FilterProperties)
186 Вызывает InitializeIndicator()
189 Вызывает AddToolPropertySource(UMeshSculptToolBase::BrushProperties)
190 Записывает в UMeshSculptToolBase::BrushProperties->bShowPerBrushProps значение false
191 Записывает в UMeshSculptToolBase::BrushProperties->bShowFalloff значение false
192 Записывает в UMeshSculptToolBase::BrushProperties->bShowLazyness значение false
193 Вызывает CalculateBrushRadius()
195 Записывает в PaintBrushOpProperties значение NewObject<UGroupPaintBrushOpProps>(this)
196 Вызывает RegisterBrushType((int32)EMeshGroupPaintBrushType::Paint, LOCTEXT("Paint", "Paint"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FGroupPaintBrushOp>(); }), PaintBrushOpProperties)
201 Записывает в EraseBrushOpProperties значение NewObject<UGroupEraseBrushOpProps>(this)
202 Записывает в EraseBrushOpProperties->GetCurrentGroupLambda значение [this]() { return PaintBrushOpProperties->GetGroup(); }
204 Вызывает RegisterSecondaryBrushType((int32)EMeshGroupPaintBrushType::Erase, LOCTEXT("Erase", "Erase"), MakeUnique<TBasicMeshSculptBrushOpFactory<FGroupEraseBrushOp>>(), EraseBrushOpProperties)
208 Вызывает AddToolPropertySource(UMeshSculptToolBase::ViewProperties)
210 Вызывает AddToolPropertySource(UMeshSculptToolBase::GizmoProperties)
211 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::GizmoProperties, false)
215 Вызывает FilterProperties->WatchProperty( FilterProperties->PrimaryBrushType, [this](EMeshGroupPaintBrushType NewType) { UpdateBrushType(NewType); })
219 Вызывает UMeshSculptToolBase::OnCompleteSetup()
221 Вызывает UpdateBrushType(FilterProperties->PrimaryBrushType)
222 Вызывает SetActiveSecondaryBrushType((int32)EMeshGroupPaintBrushType::Erase)
224 Записывает в FreezeActions значение NewObject<UMeshGroupPaintToolFreezeActions>(this)
225 Вызывает FreezeActions->Initialize(this)
226 Вызывает AddToolPropertySource(FreezeActions)
228 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
229 Вызывает MeshElementsDisplay->CreateInWorld(DynamicMeshComponent->GetWorld(), DynamicMeshComponent->GetComponentTransform())
230 Если (ensure(MeshElementsDisplay->Settings))
232   Вызывает MeshElementsDisplay->Settings->RestoreProperties(this, TEXT("MeshGroupPaintTool"))
233   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
235 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { ProcessFunc(*GetSculptMesh()); })
240 Вызывает DynamicMeshComponent->SetTriangleColorFunction([this](const FDynamicMesh3* Mesh, int TriangleID) { return GetColorForGroup(GetGroup(TriangleID)); })
246 Вызывает SetViewPropertiesEnabled(false)
247 Вызывает UpdateMaterialMode(EMeshEditingMaterialModes::VertexColor)
248 Вызывает UpdateWireframeVisibility(false)
249 Вызывает UpdateFlatShadingSetting(true)
252 Вызывает UpdateSubToolType(FilterProperties->SubToolType)
254 Вызывает PrecomputeFuture.Wait()
255 Вызывает OctreeFuture.Wait()
```

<a id="sym-667117"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 120 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890302()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [&]
121 Вызывает PrecomputeFilterData()
```

<a id="sym-667118"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 125 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890402()
```

Лямбда AST · строки 125–142

```
124 Захват лямбды — [&]
127 Если (Mesh->TriangleCount() > 100000)
129   Записывает в Octree.RootDimension значение Bounds.MaxDim() / 10.0
130   Вызывает Octree.SetMaxTreeDepth(4)
132 Иначе
134   Записывает в Octree.RootDimension значение Bounds.MaxDim()
135   Вызывает Octree.SetMaxTreeDepth(8)
137 Вызывает Octree.Initialize(Mesh)
```

<a id="sym-667119"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 169 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890502(FName)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [&]
169 Вызывает OnSelectedGroupLayerChanged()
```

<a id="sym-667120"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 175 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890602(EMeshGroupPaintInteractionType NewType)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Вызывает UpdateSubToolType(NewType)
```

<a id="sym-667121"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 177 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890702(float NewSize)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Записывает в UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize значение NewSize
177 Вызывает CalculateBrushRadius()
```

<a id="sym-667122"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 179 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890802(bool bNewValue)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [this]
179 Записывает в UMeshSculptToolBase::BrushProperties->bHitBackFaces значение bNewValue
```

<a id="sym-667123"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 197 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890902()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [this]
197 Возвращает MakeUnique<FGroupPaintBrushOp>()
```

<a id="sym-667124"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 202 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890a02()
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — [this]
202 Возвращает PaintBrushOpProperties->GetGroup()
```

<a id="sym-667125"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 216 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890b02(EMeshGroupPaintBrushType NewType)
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — [this]
216 Вызывает UpdateBrushType(NewType)
```

<a id="sym-667126"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 235 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890c02(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 235–237

```
235 Захват лямбды — [this]
236 Вызывает ProcessFunc(*GetSculptMesh())
```

<a id="sym-667127"></a>

## UMeshGroupPaintTool::Setup::__anoncdc4d5890d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 241 · function

```
UMeshGroupPaintTool::Setup::__anoncdc4d5890d02(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Возвращает GetColorForGroup(GetGroup(TriangleID))
```

<a id="sym-667128"></a>

## UMeshGroupPaintTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 258 · function

```
void UMeshGroupPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 258–281

```
260 Если (DynamicMeshComponent != nullptr)
262   Вызывает DynamicMeshComponent->OnMeshChanged.Remove(OnDynamicMeshComponentChangedHandle)
265 Если (ensure(MeshElementsDisplay->Settings))
267   Вызывает MeshElementsDisplay->Settings->SaveProperties(this, TEXT("MeshGroupPaintTool"))
269 Вызывает MeshElementsDisplay->Disconnect()
271 Вызывает FilterProperties->SaveProperties(this)
272 Вызывает PolygroupLayerProperties->SaveProperties(this, TEXT("MeshGroupPaintTool"))
274 Если (PreviewMeshActor != nullptr)
276   Вызывает PreviewMeshActor->Destroy()
277   Записывает в PreviewMeshActor значение nullptr
280 Вызывает UMeshSculptToolBase::Shutdown(ShutdownType)
```

<a id="sym-667129"></a>

## UMeshGroupPaintTool::CommitResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 284 · function

```
void UMeshGroupPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

AST · строки 284–292

```
286 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("GroupPaintToolTransactionName", "Paint Groups"))
287 Вызывает Component->ProcessMesh([&](const FDynamicMesh3& CurMesh) { UE::ToolTarget::CommitDynamicMeshUpdate(Target, CurMesh, true); })
291 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667130"></a>

## UMeshGroupPaintTool::CommitResult::__anoncdc4d5890e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 288 · function

```
UMeshGroupPaintTool::CommitResult::__anoncdc4d5890e02(const FDynamicMesh3& CurMesh)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [&]
289 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, CurMesh, true)
```

<a id="sym-667131"></a>

## UMeshGroupPaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 295 · function

```
void UMeshGroupPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 295–320

```
297 Вызывает UMeshSculptToolBase::RegisterActions(ActionSet)
299 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 500, TEXT("PickGroupColorUnderCursor"), LOCTEXT("PickGroupColorUnderCursor", "Pick PolyGroup"), LOCTEXT("PickGroupColorUnderCursorTooltip", "Switch the active PolyGroup to the group currently under the cursor"), EModifierKey::Shift, EKeys::G, [this]() { bPendingPickGroup = true; })
306 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 501, TEXT("ToggleFrozenGroup"), LOCTEXT("ToggleFrozenGroup", "Toggle Group Frozen State"), LOCTEXT("ToggleFrozenGroupTooltip", "Toggle Group Frozen State"), EModifierKey::Shift, EKeys::F, [this]() { bPendingToggleFreezeGroup = true; })
314 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 502, TEXT("CreateNewGroup"), LOCTEXT("CreateNewGroup", "New Group"), LOCTEXT("CreateNewGroupTooltip", "Allocate a new Polygroup and set as Current"), EModifierKey::Shift, EKeys::Q, [this]() { AllocateNewGroupAndSetAsCurrentAction(); })
```

<a id="sym-667132"></a>

## UMeshGroupPaintTool::RegisterActions::__anoncdc4d5890f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 304 · function

```
UMeshGroupPaintTool::RegisterActions::__anoncdc4d5890f02()
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [this]
304 Записывает в bPendingPickGroup значение true
```

<a id="sym-667133"></a>

## UMeshGroupPaintTool::RegisterActions::__anoncdc4d5891002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 311 · function

```
UMeshGroupPaintTool::RegisterActions::__anoncdc4d5891002()
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [this]
311 Записывает в bPendingToggleFreezeGroup значение true
```

<a id="sym-667134"></a>

## UMeshGroupPaintTool::RegisterActions::__anoncdc4d5891102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 319 · function

```
UMeshGroupPaintTool::RegisterActions::__anoncdc4d5891102()
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — [this]
319 Вызывает AllocateNewGroupAndSetAsCurrentAction()
```

<a id="sym-667135"></a>

## UMeshGroupPaintTool::GetActiveBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 323 · function

```
TUniquePtr<FMeshSculptBrushOp> & UMeshGroupPaintTool::GetActiveBrushOp()
```

Границы Ctags · строки 323–333

```
325 Если (GetInEraseStroke())
327   Возвращает SecondaryBrushOp
329 Иначе
331   Возвращает PrimaryBrushOp
```

<a id="sym-667136"></a>

## UMeshGroupPaintTool::IncreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 335 · function

```
void UMeshGroupPaintTool::IncreaseBrushRadiusAction()
```

AST · строки 335–340

```
337 Вызывает Super::IncreaseBrushRadiusAction()
338 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
339 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-667137"></a>

## UMeshGroupPaintTool::DecreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 342 · function

```
void UMeshGroupPaintTool::DecreaseBrushRadiusAction()
```

AST · строки 342–347

```
344 Вызывает Super::DecreaseBrushRadiusAction()
345 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
346 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-667138"></a>

## UMeshGroupPaintTool::IncreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 349 · function

```
void UMeshGroupPaintTool::IncreaseBrushRadiusSmallStepAction()
```

AST · строки 349–354

```
351 Вызывает Super::IncreaseBrushRadiusSmallStepAction()
352 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
353 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-667139"></a>

## UMeshGroupPaintTool::DecreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 356 · function

```
void UMeshGroupPaintTool::DecreaseBrushRadiusSmallStepAction()
```

AST · строки 356–361

```
358 Вызывает Super::DecreaseBrushRadiusSmallStepAction()
359 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
360 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-667140"></a>

## UMeshGroupPaintTool::IsInBrushSubMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 364 · function

```
bool UMeshGroupPaintTool::IsInBrushSubMode() const
```

AST · строки 364–369

```
366 Возвращает FilterProperties->SubToolType == EMeshGroupPaintInteractionType::Brush || FilterProperties->SubToolType == EMeshGroupPaintInteractionType::Fill || FilterProperties->SubToolType == EMeshGroupPaintInteractionType::GroupFill
```

<a id="sym-667141"></a>

## UMeshGroupPaintTool::OnBeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 372 · function

```
void UMeshGroupPaintTool::OnBeginStroke(const FRay & WorldRay)
```

AST · строки 372–409

```
374 Вызывает UpdateBrushPosition(WorldRay)
376 Если (PaintBrushOpProperties)
378   Записывает в PaintBrushOpProperties->Group значение GetGroupToSet()
379   Записывает в PaintBrushOpProperties->bOnlyPaintUngrouped значение FilterProperties->bOnlySetUngrouped
381 Если (EraseBrushOpProperties)
383   Записывает в EraseBrushOpProperties->Group значение GetGroupToErase()
384   Записывает в EraseBrushOpProperties->bOnlyEraseCurrent значение FilterProperties->bOnlyEraseCurrent
388 Записывает в LastStamp.WorldFrame значение GetBrushFrameWorld()
389 Записывает в LastStamp.LocalFrame значение GetBrushFrameLocal()
390 Записывает в LastStamp.Radius значение GetCurrentBrushRadius()
391 Записывает в LastStamp.Falloff значение GetCurrentBrushFalloff()
392 Записывает в LastStamp.Direction значение GetInInvertStroke() ? -1.0 : 1.0
393 Записывает в LastStamp.Depth значение GetCurrentBrushDepth()
394 Записывает в LastStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
395 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
397 Объявляет — FSculptBrushOptions SculptOptions;
399 Записывает в SculptOptions.ConstantReferencePlane значение GetCurrentStrokeReferencePlane()
401 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
402 Вызывает UseBrushOp->ConfigureOptions(SculptOptions)
403 Вызывает UseBrushOp->BeginStroke(GetSculptMesh(), LastStamp, VertexROI)
405 Вызывает AccumulatedTriangleROI.Reset()
408 Вызывает BeginChange()
```

<a id="sym-667142"></a>

## UMeshGroupPaintTool::OnEndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 411 · function

```
void UMeshGroupPaintTool::OnEndStroke()
```

AST · строки 411–417

```
413 Вызывает GetActiveBrushOp()->EndStroke(GetSculptMesh(), LastStamp, VertexROI)
416 Вызывает EndChange()
```

<a id="sym-667143"></a>

## UMeshGroupPaintTool::OnCancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 419 · function

```
void UMeshGroupPaintTool::OnCancelStroke()
```

AST · строки 419–425

```
421 Вызывает GetActiveBrushOp()->CancelStroke()
422 Вызывает ActiveGroupEditBuilder.Reset()
423 Вызывает ActiveLabelEditBuilder.Reset()
424 Записывает в bDrawGroupsDataValid значение false
```

<a id="sym-667144"></a>

## UMeshGroupPaintTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 428 · function

```
void UMeshGroupPaintTool::UpdateROI(const FSculptBrushStamp & BrushStamp)
```

AST · строки 428–564

```
430 Вызывает SCOPE_CYCLE_COUNTER(GroupPaintTool_UpdateROI)
432 Объявляет — const int32 SetGroupID = GetInEraseStroke() ? GetGroupToErase() : GetGroupToSet();
434 Объявляет — const FVector3d& BrushPos = BrushStamp.LocalFrame.Origin;
435 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
436 Объявляет — float RadiusSqr = GetCurrentBrushRadius() * GetCurrentBrushRadius();
437 Объявляет — FAxisAlignedBox3d BrushBox( BrushPos - GetCurrentBrushRadius() * FVector3d::One(), BrushPos + GetCurrentBrushRadius() * FVector3d::One());
441 Вызывает TriangleROI.Reset()
443 Объявляет — int32 CenterTID = GetBrushTriangleID();
444 Если (Mesh->IsTriangle(CenterTID))
446   Вызывает TriangleROI.Add(CenterTID)
449 Объявляет — FVector3d CenterNormal = Mesh->IsTriangle(CenterTID) ? TriNormals[CenterTID] : FVector3d::One();
451 Объявляет — bool bVolumetric = (FilterProperties->BrushAreaMode == EMeshGroupPaintBrushAreaType::Volumetric);
452 Объявляет — bool bUseAngleThreshold = (bVolumetric == false) && (FilterProperties->AngleThreshold < 180.0f);
453 Объявляет — double DotAngleThreshold = FMathd::Cos(FilterProperties->AngleThreshold * FMathd::DegToRad);
454 Объявляет — bool bStopAtUVSeams = FilterProperties->bUVSeams;
455 Объявляет — bool bStopAtNormalSeams = FilterProperties->bNormalSeams;
457 Объявляет — auto CheckEdgeCriteria = [&](int32 t1, int32 t2) -> bool { if (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold) { int32 eid = Mesh->FindEdgeFromTriPair(t1, t2); if (bStopAtUVSeams == false || UVSeamEdges[eid] == false) { if (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false) { return true; } } } return false; };
473 Объявляет — bool bFill = (FilterProperties->SubToolType == EMeshGroupPaintInteractionType::Fill);
474 Объявляет — bool bGroupFill = (FilterProperties->SubToolType == EMeshGroupPaintInteractionType::GroupFill);
476 Если (bVolumetric)
478   Вызывает Octree.RangeQuery(BrushBox, [&](int TriIdx) { if ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr) { TriangleROI.Add(TriIdx); } })
487 Иначе
489   Если (Mesh->IsTriangle(CenterTID))
491     Объявляет — TArray<int32> StartROI;
492     Вызывает StartROI.Add(CenterTID)
493     Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { if ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr) { return CheckEdgeCriteria(t1, t2); } return false; })
505 Если (bFill)
507   Объявляет — TArray<int32> StartROI;
508   Перебор — for (int32 tid : TriangleROI)
510     Вызывает StartROI.Add(tid)
512   Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { return CheckEdgeCriteria(t1, t2); })
518 Иначе
518   Если (bGroupFill)
520     Объявляет — TArray<int32> StartROI;
521     Объявляет — TSet<int32> FillGroups;
522     Перебор — for (int32 tid : TriangleROI)
524       Объявляет — const int32 Group = GetGroup(tid);
525       Если (Group != SetGroupID)
527         Вызывает StartROI.Add(tid)
528         Вызывает FillGroups.Add(Group)
531     Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { return FillGroups.Contains(GetGroup(t2)); })
540 Если (FilterProperties->VisibilityFilter != EMeshGroupPaintVisibilityType::None)
542   Объявляет — TArray<int32> ResultBuffer;
543   Вызывает ApplyVisibilityFilter(TriangleROI, TempROIBuffer, ResultBuffer)
547 Вызывает VertexSetBuffer.Reset()
548 Перебор — for (int32 tid : TriangleROI)
550   Объявляет — FIndex3i Tri = Mesh->GetTriangle(tid);
551   Вызывает VertexSetBuffer.Add(Tri.A)
551   Вызывает VertexSetBuffer.Add(Tri.B)
551   Вызывает VertexSetBuffer.Add(Tri.C)
553 Вызывает VertexROI.SetNum(0, EAllowShrinking::No)
554 Вызывает BufferUtil::AppendElements(VertexROI, VertexSetBuffer)
557 Вызывает ROITriangleBuffer.Reserve(TriangleROI.Num())
558 Вызывает ROITriangleBuffer.SetNum(0, EAllowShrinking::No)
559 Перебор — for (int32 tid : TriangleROI)
561   Вызывает ROITriangleBuffer.Add(tid)
563 Вызывает ROIGroupBuffer.SetNum(ROITriangleBuffer.Num(), EAllowShrinking::No)
```

<a id="sym-667145"></a>

## UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 458 · function

```
bool UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891202(int32 t1, int32 t2)
```

Лямбда AST · строки 458–471

```
457 Захват лямбды — [&]
459 Если (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold)
461   Объявляет — int32 eid = Mesh->FindEdgeFromTriPair(t1, t2);
462   Если (bStopAtUVSeams == false || UVSeamEdges[eid] == false)
464     Если (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false)
466       Возвращает true
470 Возвращает false
```

<a id="sym-667146"></a>

## UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 479 · function

```
UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891302(int TriIdx)
```

Лямбда AST · строки 479–485

```
479 Захват лямбды — [&]
481 Если ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr)
483   Вызывает TriangleROI.Add(TriIdx)
```

<a id="sym-667147"></a>

## UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 495 · function

```
UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891402(int t1, int t2)
```

Лямбда AST · строки 495–501

```
494 Захват лямбды — [&]
496 Если ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr)
498   Возвращает CheckEdgeCriteria(t1, t2)
500 Возвращает false
```

<a id="sym-667148"></a>

## UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 514 · function

```
UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891502(int t1, int t2)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [&]
515 Возвращает CheckEdgeCriteria(t1, t2)
```

<a id="sym-667149"></a>

## UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 533 · function

```
UMeshGroupPaintTool::UpdateROI::__anoncdc4d5891602(int t1, int t2)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — [&]
534 Возвращает FillGroups.Contains(GetGroup(t2))
```

<a id="sym-667150"></a>

## UMeshGroupPaintTool::UpdateStampPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 566 · function

```
bool UMeshGroupPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

AST · строки 566–606

```
568 Вызывает CalculateBrushRadius()
570 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
572 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
573 Выбор ветви — switch (TargetType)
575   Ветка ESculptBrushOpTargetType::SculptMesh
576   Ветка ESculptBrushOpTargetType::TargetMesh
577     Вызывает UpdateBrushPositionOnSculptMesh(WorldRay, true)
578     Выходит из ближайшего цикла или switch — break;
579   Ветка ESculptBrushOpTargetType::ActivePlane
580     Вызывает check(false)
581     Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
582     Выходит из ближайшего цикла или switch — break;
585 Если (UseBrushOp->GetAlignStampToView())
587   Вызывает AlignBrushToView()
590 Записывает в CurrentStamp значение LastStamp
591 Записывает в CurrentStamp.DeltaTime значение FMathd::Min((FDateTime::Now() - LastStamp.TimeStamp).GetTotalSeconds(), 1.0)
592 Записывает в CurrentStamp.WorldFrame значение GetBrushFrameWorld()
593 Записывает в CurrentStamp.LocalFrame значение GetBrushFrameLocal()
594 Записывает в CurrentStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
596 Записывает в CurrentStamp.PrevLocalFrame значение LastStamp.LocalFrame
597 Записывает в CurrentStamp.PrevWorldFrame значение LastStamp.WorldFrame
599 Объявляет — FVector3d MoveDelta = CurrentStamp.LocalFrame.Origin - CurrentStamp.PrevLocalFrame.Origin;
600 Если (UseBrushOp->IgnoreZeroMovements() && MoveDelta.SquaredLength() < FMathd::ZeroTolerance)
602   Возвращает false
605 Возвращает true
```

<a id="sym-667151"></a>

## UMeshGroupPaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 609 · function

```
bool UMeshGroupPaintTool::ApplyStamp()
```

AST · строки 609–627

```
611 Вызывает SCOPE_CYCLE_COUNTER(GroupPaintToolApplyStamp)
613 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
616 Объявляет — FMeshTriangleGroupEditBrushOp* GroupBrushOp = (FMeshTriangleGroupEditBrushOp*)UseBrushOp.Get();
618 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
619 Вызывает GroupBrushOp->ApplyStampByTriangles(Mesh, CurrentStamp, ROITriangleBuffer, ROIGroupBuffer)
621 Объявляет — bool bUpdated = SyncMeshWithGroupBuffer(Mesh);
623 Записывает в LastStamp значение CurrentStamp
624 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
626 Возвращает bUpdated
```

<a id="sym-667152"></a>

## UMeshGroupPaintTool::SyncMeshWithGroupBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 632 · function

```
bool UMeshGroupPaintTool::SyncMeshWithGroupBuffer(FDynamicMesh3 * Mesh)
```

AST · строки 632–666

```
634 Объявляет — int NumModified = 0;
635 Объявляет — const int32 NumT = ROITriangleBuffer.Num();
637 Цикл — for ( int32 k = 0; k < NumT; ++k)
639   Объявляет — int TriIdx = ROITriangleBuffer[k];
640   Объявляет — const int32 CurGroupID = GetGroup(TriIdx);
641   Если (FrozenGroups.Contains(CurGroupID))
643     Переходит к следующей итерации — continue;
646   Если (ROIGroupBuffer[k] != CurGroupID)
648     Если (IsPaintingLabel())
650       Вызывает ActiveLabelEditBuilder->SaveTriangle(TriIdx, LabelAdapter->GetValueFromGroup(CurGroupID), LabelAdapter->GetValueFromGroup(ROIGroupBuffer[k]))
654     Иначе
656       Вызывает ActiveGroupEditBuilder->SaveTriangle(TriIdx, CurGroupID, ROIGroupBuffer[k])
659     Вызывает SetGroup(TriIdx, ROIGroupBuffer[k], *Mesh)
661     Операция — NumModified++
665 Возвращает (NumModified > 0)
```

<a id="sym-667153"></a>

## UMeshGroupPaintTool::OnPolyLassoFinished

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 671 · function

```
void UMeshGroupPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

AST · строки 671–747

```
674 Объявляет — TArray<FVector2D> Polyline = Lasso.Polyline;
675 Объявляет — int32 N = Polyline.Num();
676 Если (N < 2)
678   Завершает вызов без значения
684 Если (UPolyLassoMarqueeMechanic::ApproximateSelfClipPolyline(Polyline) == false)
686   Объявляет — FVector2d StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
687   Объявляет — FLine2d StartLine(Polyline[0], StartDirOut);
688   Объявляет — FVector2d EndDirOut = UE::Geometry::Normalized(Polyline[N - 1] - Polyline[N - 2]);
689   Объявляет — FLine2d EndLine(Polyline[N - 1], EndDirOut);
694   Объявляет — FPolygon2d Polygon(Polyline);
695   Объявляет — float PerpSign = Polygon.IsClockwise() ? -1.0 : 1.0;
697   Вызывает Polyline.Insert(StartLine.PointAt(10000.0f), 0)
698   Вызывает Polyline.Insert(Polyline[0] + 1000 * PerpSign * UE::Geometry::PerpCW(StartDirOut), 0)
700   Вызывает Polyline.Add(EndLine.PointAt(10000.0f))
701   Вызывает Polyline.Add(Polyline.Last() + 1000 * PerpSign * UE::Geometry::PerpCW(EndDirOut))
702   Объявляет — FVector2d StartPos = Polyline[0];
703   Вызывает Polyline.Add(StartPos)
706 Записывает в N значение Polyline.Num()
709 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
710 Вызывает TempROIBuffer.SetNum(Mesh->MaxVertexID())
711 Вызывает ParallelFor(Mesh->MaxVertexID(), [&](int32 vid) { if (Mesh->IsVertex(vid)) { FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(vid)); FVector2d PlanePos = (FVector2d)Lasso.GetProjectedPoint((FVector)WorldPos); double WindingSum = 0; FVector2d a = Polyline[0] - PlanePos, b = FVector2d::Zero(); for (int32 i = 1; i < N; ++i) { b = Polyline[i] - PlanePos; WindingSum += (double)FMathd::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y); a = b; } WindingSum /= FMathd::TwoPi; bool bInside = FMathd::Abs(WindingSum) > 0.3; TempROIBuffer[vid] = bInside ? 1 : 0; } else { TempROIBuffer[vid] = -1; } })
737 Объявляет — FMeshVertexSelection VertexSelection(Mesh);
738 Вызывает VertexSelection.SelectByVertexID([&](int32 vid) { return TempROIBuffer[vid] == 1; })
739 Объявляет — FMeshFaceSelection FaceSelection(Mesh, VertexSelection, FilterProperties->MinTriVertCount);
740 Если (FaceSelection.Num() == 0)
742   Завершает вызов без значения
745 Объявляет — const int32 SetGroupID = GetInEraseStroke() ? GetGroupToErase() : GetGroupToSet();
746 Вызывает SetTrianglesToGroupID(FaceSelection.AsSet(), SetGroupID, GetInEraseStroke())
```

<a id="sym-667154"></a>

## UMeshGroupPaintTool::OnPolyLassoFinished::__anoncdc4d5891702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 712 · function

```
UMeshGroupPaintTool::OnPolyLassoFinished::__anoncdc4d5891702(int32 vid)
```

Лямбда AST · строки 712–734

```
711 Захват лямбды — [&]
713 Если (Mesh->IsVertex(vid))
715   Объявляет — FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(vid));
716   Объявляет — FVector2d PlanePos = (FVector2d)Lasso.GetProjectedPoint((FVector)WorldPos);
718   Объявляет — double WindingSum = 0;
719   Объявляет — FVector2d a = Polyline[0] - PlanePos, b = FVector2d::Zero();
720   Цикл — for (int32 i = 1; i < N; ++i)
722     Записывает в b значение Polyline[i] - PlanePos
723     Обновляет WindingSum операцией += с (double)FMathd::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y)
724     Записывает в a значение b
726   Обновляет WindingSum операцией /= с FMathd::TwoPi
727   Объявляет — bool bInside = FMathd::Abs(WindingSum) > 0.3;
728   Записывает в TempROIBuffer[vid] значение bInside ? 1 : 0
730 Иначе
732   Записывает в TempROIBuffer[vid] значение -1
```

<a id="sym-667155"></a>

## UMeshGroupPaintTool::OnPolyLassoFinished::__anoncdc4d5891802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 738 · function

```
UMeshGroupPaintTool::OnPolyLassoFinished::__anoncdc4d5891802(int32 vid)
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — [&]
738 Возвращает TempROIBuffer[vid] == 1
```

<a id="sym-667156"></a>

## UMeshGroupPaintTool::SetTrianglesToGroupID

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 752 · function

```
void UMeshGroupPaintTool::SetTrianglesToGroupID(const TSet<int32> & Triangles,int32 ToGroupID,bool bIsErase)
```

AST · строки 752–794

```
754 Вызывает BeginChange()
756 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
757 Перебор — for (int32 tid : Triangles)
759   Объявляет — int32 CurGroupID = GetGroup(tid);
760   Если (CurGroupID == ToGroupID || FrozenGroups.Contains(CurGroupID))
762     Переходит к следующей итерации — continue;
764   Если (bIsErase == false && FilterProperties->bOnlySetUngrouped && CurGroupID != 0)
766     Переходит к следующей итерации — continue;
768   Если (bIsErase && FilterProperties->bOnlyEraseCurrent && CurGroupID != GetGroupToSet())
770     Переходит к следующей итерации — continue;
773   Вызывает TempROIBuffer.Add(tid)
776 Если (HaveVisibilityFilter())
778   Объявляет — TArray<int32> VisibleTriangles;
779   Вызывает VisibleTriangles.Reserve(TempROIBuffer.Num())
780   Вызывает ApplyVisibilityFilter(TempROIBuffer, VisibleTriangles)
781   Записывает в TempROIBuffer значение MoveTemp(VisibleTriangles)
784 Вызывает SaveTriangleEdits()
785 Перебор — for (int32 tid : TempROIBuffer)
787   Вызывает SetGroup(tid, ToGroupID, *GetSculptMesh())
789 Вызывает SaveTriangleEdits()
791 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
792 Вызывает GetToolManager()->PostInvalidation()
793 Вызывает EndChange()
```

<a id="sym-667157"></a>

## UMeshGroupPaintTool::HaveVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 798 · function

```
bool UMeshGroupPaintTool::HaveVisibilityFilter() const
```

Результат определяет оператор != для левого операнда FilterProperties->VisibilityFilter и правого операнда EMeshGroupPaintVisibilityType::None.

AST · строки 798–801

```
800 Возвращает FilterProperties->VisibilityFilter != EMeshGroupPaintVisibilityType::None
```

<a id="sym-667158"></a>

## UMeshGroupPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 804 · function

```
void UMeshGroupPaintTool::ApplyVisibilityFilter(TSet<int32> & Triangles,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

AST · строки 804–821

```
806 Вызывает ROIBuffer.SetNum(0, EAllowShrinking::No)
807 Вызывает ROIBuffer.Reserve(Triangles.Num())
808 Перебор — for (int32 tid : Triangles)
810   Вызывает ROIBuffer.Add(tid)
813 Вызывает OutputBuffer.Reset()
814 Вызывает ApplyVisibilityFilter(TempROIBuffer, OutputBuffer)
816 Вызывает Triangles.Reset()
817 Перебор — for (int32 tid : OutputBuffer)
819   Вызывает TriangleROI.Add(tid)
```

<a id="sym-667159"></a>

## UMeshGroupPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 823 · function

```
void UMeshGroupPaintTool::ApplyVisibilityFilter(const TArray<int32> & Triangles,TArray<int32> & VisibleTriangles)
```

AST · строки 823–868

```
825 Если (!HaveVisibilityFilter())
827   Записывает в VisibleTriangles значение Triangles
828   Завершает вызов без значения
831 Объявляет — FViewCameraState StateOut;
832 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
833 Объявляет — FTransform3d LocalToWorld = UE::ToolTarget::GetLocalToWorldTransform(Target);
834 Объявляет — FVector3d LocalEyePosition(LocalToWorld.InverseTransformPosition(StateOut.Position));
836 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
838 Объявляет — int32 NumTriangles = Triangles.Num();
840 Вызывает VisibilityFilterBuffer.SetNum(NumTriangles, EAllowShrinking::No)
841 Вызывает ParallelFor(NumTriangles, [&](int32 idx) { VisibilityFilterBuffer[idx] = true; FVector3d Centroid = Mesh->GetTriCentroid(Triangles[idx]); FVector3d FaceNormal = Mesh->GetTriNormal(Triangles[idx]); if (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0) { VisibilityFilterBuffer[idx] = false; } if (FilterProperties->VisibilityFilter == EMeshGroupPaintVisibilityType::Unoccluded) { int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition))); if (HitTID != Triangles[idx]) { VisibilityFilterBuffer[idx] = false; } } })
860 Вызывает VisibleTriangles.Reset()
861 Цикл — for (int32 k = 0; k < NumTriangles; ++k)
863   Если (VisibilityFilterBuffer[k])
865     Вызывает VisibleTriangles.Add(Triangles[k])
```

<a id="sym-667160"></a>

## UMeshGroupPaintTool::ApplyVisibilityFilter::__anoncdc4d5891902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 842 · function

```
UMeshGroupPaintTool::ApplyVisibilityFilter::__anoncdc4d5891902(int32 idx)
```

Лямбда AST · строки 842–858

```
841 Захват лямбды — [&]
843 Записывает в VisibilityFilterBuffer[idx] значение true
844 Объявляет — FVector3d Centroid = Mesh->GetTriCentroid(Triangles[idx]);
845 Объявляет — FVector3d FaceNormal = Mesh->GetTriNormal(Triangles[idx]);
846 Если (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0)
848   Записывает в VisibilityFilterBuffer[idx] значение false
850 Если (FilterProperties->VisibilityFilter == EMeshGroupPaintVisibilityType::Unoccluded)
852   Объявляет — int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition)));
853   Если (HitTID != Triangles[idx])
855     Записывает в VisibilityFilterBuffer[idx] значение false
```

<a id="sym-667161"></a>

## UMeshGroupPaintTool::FindHitSculptMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 872 · function

```
int32 UMeshGroupPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 872–899

```
874 Если (!IsInBrushSubMode())
876   Возвращает IndexConstants::InvalidID
879 Если (GetBrushCanHitBackFaces())
881   Возвращает Octree.FindNearestHitObject(LocalRay)
883 Иначе
885   Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
887   Объявляет — FViewCameraState StateOut;
888   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
889   Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
890   Объявляет — int HitTID = Octree.FindNearestHitObject(LocalRay, [this, Mesh, &LocalEyePosition](int TriangleID) { FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid); return Normal.Dot((Centroid - LocalEyePosition)) < 0; });
897   Возвращает HitTID
```

<a id="sym-667162"></a>

## UMeshGroupPaintTool::FindHitSculptMeshTriangleConst::__anoncdc4d5891a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 891 · function

```
UMeshGroupPaintTool::FindHitSculptMeshTriangleConst::__anoncdc4d5891a02(int TriangleID)
```

Лямбда AST · строки 891–896

```
891 Захват лямбды — [this, Mesh, &LocalEyePosition]
892 Объявляет — FVector3d Normal, Centroid;
893 Объявляет — double Area;
894 Вызывает Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
895 Возвращает Normal.Dot((Centroid - LocalEyePosition)) < 0
```

<a id="sym-667163"></a>

## UMeshGroupPaintTool::FindHitTargetMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 901 · function

```
int32 UMeshGroupPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 901–905

```
903 Вызывает check(false)
904 Возвращает IndexConstants::InvalidID
```

<a id="sym-667164"></a>

## UMeshGroupPaintTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 909 · function

```
bool UMeshGroupPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

AST · строки 909–933

```
911 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
913 Объявляет — bool bHit = false;
914 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
915 Выбор ветви — switch (TargetType)
917   Ветка ESculptBrushOpTargetType::SculptMesh
918   Ветка ESculptBrushOpTargetType::TargetMesh
919     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
920     Выходит из ближайшего цикла или switch — break;
921   Ветка ESculptBrushOpTargetType::ActivePlane
922     Вызывает check(false)
923     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
924     Выходит из ближайшего цикла или switch — break;
927 Если (bHit && UseBrushOp->GetAlignStampToView())
929   Вызывает AlignBrushToView()
932 Возвращает bHit
```

<a id="sym-667165"></a>

## UMeshGroupPaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 938 · function

```
bool UMeshGroupPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 938–947

```
940 Записывает в PendingStampType значение FilterProperties->PrimaryBrushType
942 Если (ensure(InStroke() == false))
944   Вызывает UpdateBrushPosition(DevicePos.WorldRay)
946 Возвращает true
```

<a id="sym-667166"></a>

## UMeshGroupPaintTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 949 · function

```
void UMeshGroupPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 949–1020

```
951 Если (PolyLassoMechanic)
954   Записывает в PolyLassoMechanic->LineColor значение GetInEraseStroke() ? FLinearColor::Red : FLinearColor::Green
955   Вызывает PolyLassoMechanic->DrawHUD(Canvas, RenderAPI)
959 Объявляет — float DPIScale = Canvas->GetDPIScale();
960 Объявляет — UFont* UseFont = GEngine->GetSmallFont();
961 Объявляет — FViewCameraState CamState = RenderAPI->GetCameraState();
962 Объявляет — const FSceneView* SceneView = RenderAPI->GetSceneView();
963 Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)CamState.Position));
965 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
967 Объявляет — auto GetGroupString = [GroupIdLayer = ActiveGroupSet.Get(), GroupLabelAdapter = LabelAdapter.Get()](int CursorHitTID) { if (GroupLabelAdapter) { return FString::Printf(TEXT("('%s')"), *GroupLabelAdapter->GetValue(CursorHitTID).ToString()); } return FString::Printf(TEXT("%d"), GroupIdLayer->GetTriangleGroup(CursorHitTID)); };
977 Если (FilterProperties->bShowHitGroup)
979   Объявляет — int CursorHitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, Normalized(HoverStamp.LocalFrame.Origin - LocalEyePosition)));
980   Если (Mesh->IsTriangle(CursorHitTID))
982     Объявляет — FVector2D CursorPixelPos;
983     Вызывает SceneView->WorldToPixel(HoverStamp.WorldFrame.Origin, CursorPixelPos)
984     Объявляет — const FString CursorString = GetGroupString(CursorHitTID);
985     Вызывает Canvas->DrawShadowedString(CursorPixelPos.X / (double)DPIScale, CursorPixelPos.Y / (double)DPIScale, *CursorString, UseFont, FLinearColor::White)
990 Если (FilterProperties->bShowAllGroups)
992   Если (bDrawGroupsDataValid == false)
994     Если (IsPaintingLabel())
996       Вызывает GroupVisualizationCache.UpdateGroupInfo_ConnectedComponents(*Mesh, *LabelAdapter)
998     Иначе
1000       Вызывает GroupVisualizationCache.UpdateGroupInfo_ConnectedComponents(*Mesh, *ActiveGroupSet)
1002     Записывает в bDrawGroupsDataValid значение true
1004   Перебор — for (const FGroupVisualizationCache::FGroupInfo& GroupInfo : GroupVisualizationCache)
1006     Объявляет — FRay3d EyeRay;
1007     Записывает в EyeRay.Origin значение LocalEyePosition
1008     Записывает в EyeRay.Direction значение Normalized(GroupInfo.Center - LocalEyePosition)
1009     Объявляет — int HitTID = Octree.FindNearestHitObject(EyeRay);
1010     Если (HitTID == GroupInfo.CenterTris.A || HitTID == GroupInfo.CenterTris.B)
1012       Объявляет — FVector2D PixelPos;
1013       Вызывает SceneView->WorldToPixel(CurTargetTransform.TransformPosition(GroupInfo.Center), PixelPos)
1014       Объявляет — FString String = FString::Printf(TEXT("%d"), GroupInfo.GroupID);
1015       Вызывает Canvas->DrawShadowedString(PixelPos.X / (double)DPIScale, PixelPos.Y / (double)DPIScale, *String, UseFont, FLinearColor::White)
```

<a id="sym-667167"></a>

## UMeshGroupPaintTool::DrawHUD::__anoncdc4d5891b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 968 · function

```
UMeshGroupPaintTool::DrawHUD::__anoncdc4d5891b02(int CursorHitTID)
```

Лямбда AST · строки 968–974

```
967 Захват лямбды — [GroupIdLayer = ActiveGroupSet.Get(), GroupLabelAdapter = LabelAdapter.Get()]
969 Если (GroupLabelAdapter)
971   Возвращает FString::Printf(TEXT("('%s')"), *GroupLabelAdapter->GetValue(CursorHitTID).ToString())
973 Возвращает FString::Printf(TEXT("%d"), GroupIdLayer->GetTriangleGroup(CursorHitTID))
```

<a id="sym-667168"></a>

## UMeshGroupPaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1023 · function

```
void UMeshGroupPaintTool::OnTick(float DeltaTime)
```

AST · строки 1023–1119

```
1025 Вызывает UMeshSculptToolBase::OnTick(DeltaTime)
1026 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
1028 Объявляет — bool bIsLasso = (FilterProperties->SubToolType == EMeshGroupPaintInteractionType::PolyLasso);
1029 Вызывает PolyLassoMechanic->SetIsEnabled(bIsLasso)
1031 Вызывает ConfigureIndicator(FilterProperties->BrushAreaMode == EMeshGroupPaintBrushAreaType::Volumetric)
1032 Вызывает SetIndicatorVisibility(bIsLasso == false)
1034 Если (bHavePendingAction)
1036   Вызывает ApplyAction(PendingAction)
1037   Записывает в bHavePendingAction значение false
1038   Записывает в PendingAction значение EMeshGroupPaintToolActions::NoAction
1041 Вызывает SCOPE_CYCLE_COUNTER(GroupPaintToolTick)
1044 Если (bUndoUpdatePending)
1047   Вызывает WaitForPendingUndoRedoUpdate()
1050   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(AccumulatedTriangleROI, EMeshRenderAttributeFlags::VertexColors)
1051   Вызывает GetToolManager()->PostInvalidation()
1052   Записывает в bDrawGroupsDataValid значение false
1055   Записывает в bUndoUpdatePending значение false
1056   Завершает вызов без значения
1059 Если (bPendingPickGroup || bPendingToggleFreezeGroup)
1061   Если (GetBrushTriangleID() >= 0 && IsStampPending() == false )
1063     Если (GetSculptMesh()->IsTriangle(GetBrushTriangleID()))
1065       Объявляет — const int32 HitGroupID = GetGroup(GetBrushTriangleID());
1066       Если (bPendingPickGroup)
1068         Записывает в FilterProperties->SetGroup значение HitGroupID
1069         Если (IsPaintingLabel())
1071           Записывает в FilterProperties->SetLabel значение LabelAdapter->GetValueFromGroup(HitGroupID)
1073         Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
1075       Иначе
1075         Если (bPendingToggleFreezeGroup)
1077           Вызывает ToggleFrozenGroup(HitGroupID)
1081   Записывает в bPendingPickGroup значение bPendingToggleFreezeGroup = false
1084 Объявляет — auto ExecuteStampOperation = [this](int StampIndex, const FRay& StampRay) { SCOPE_CYCLE_COUNTER(GroupPaintTool_Tick_ApplyStampBlock); // update sculpt ROI UpdateROI(CurrentStamp); // append updated ROI to modified region (async) TFuture<void> AccumulateROI = Async(GroupPaintToolAsyncExecTarget, [&]() { AccumulatedTriangleROI.Append(TriangleROI); }); // apply the stamp bool bGroupsModified = ApplyStamp(); if (bGroupsModified) { SCOPE_CYCLE_COUNTER(GroupPaintTool_Tick_UpdateMeshBlock); DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors); GetToolManager()->PostInvalidation(); } // we don't really need to wait for these to happen to end Tick()... AccumulateROI.Wait(); };
1111 Если (IsInBrushSubMode())
1113   Вызывает ProcessPerTickStamps( [this](const FRay& StampRay) -> bool { return UpdateStampPosition(StampRay); }, ExecuteStampOperation)
```

<a id="sym-667169"></a>

## UMeshGroupPaintTool::OnTick::__anoncdc4d5891c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1085 · function

```
UMeshGroupPaintTool::OnTick::__anoncdc4d5891c02(int StampIndex, const FRay& StampRay)
```

Лямбда AST · строки 1085–1109

```
1084 Захват лямбды — [this]
1086 Вызывает SCOPE_CYCLE_COUNTER(GroupPaintTool_Tick_ApplyStampBlock)
1089 Вызывает UpdateROI(CurrentStamp)
1092 Объявляет — TFuture<void> AccumulateROI = Async(GroupPaintToolAsyncExecTarget, [&]() { AccumulatedTriangleROI.Append(TriangleROI); });
1098 Объявляет — bool bGroupsModified = ApplyStamp();
1100 Если (bGroupsModified)
1102   Вызывает SCOPE_CYCLE_COUNTER(GroupPaintTool_Tick_UpdateMeshBlock)
1103   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors)
1104   Вызывает GetToolManager()->PostInvalidation()
1108 Вызывает AccumulateROI.Wait()
```

<a id="sym-667170"></a>

## UMeshGroupPaintTool::OnTick::__anoncdc4d5891c02::__anoncdc4d5891d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1093 · function

```
UMeshGroupPaintTool::OnTick::__anoncdc4d5891c02::__anoncdc4d5891d02()
```

Лямбда AST · строки 1093–1095

```
1092 Захват лямбды — [&]
1094 Вызывает AccumulatedTriangleROI.Append(TriangleROI)
```

<a id="sym-667171"></a>

## UMeshGroupPaintTool::OnTick::__anoncdc4d5891e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1114 · function

```
bool UMeshGroupPaintTool::OnTick::__anoncdc4d5891e02(const FRay& StampRay)
```

Лямбда AST · строки 1114–1116

```
1114 Захват лямбды — [this]
1115 Возвращает UpdateStampPosition(StampRay)
```

<a id="sym-667172"></a>

## UMeshGroupPaintTool::AllocateNewGroupAndSetAsCurrentAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1124 · function

```
void UMeshGroupPaintTool::AllocateNewGroupAndSetAsCurrentAction()
```

AST · строки 1124–1128

```
1126 Записывает в FilterProperties->SetGroup значение IsPaintingLabel() ? LabelAdapter->GetMaxGroupID() : ActiveGroupSet->MaxGroupID
1127 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-667173"></a>

## UMeshGroupPaintTool::GetColorForGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1132 · function

```
FColor UMeshGroupPaintTool::GetColorForGroup(int32 GroupID)
```

AST · строки 1132–1141

```
1134 Объявляет — FColor Color = LinearColors::SelectFColor(GroupID);
1135 Если (FrozenGroups.Contains(GroupID))
1137   Объявляет — int32 GrayValue = (Color.R + Color.G + Color.B) / 3;
1138   Записывает в Color.R значение Color.G = Color.B = FMath::Clamp(GrayValue, 0, 255)
1140 Возвращает Color
```

<a id="sym-667174"></a>

## UMeshGroupPaintTool::ToggleFrozenGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1143 · function

```
void UMeshGroupPaintTool::ToggleFrozenGroup(int32 FreezeGroupID)
```

AST · строки 1143–1170

```
1145 Если (FreezeGroupID == 0)
1145   Завершает вызов без значения
1147 Объявляет — TArray<int32> InitialFrozenGroups = FrozenGroups;
1148 Если (FrozenGroups.Contains(FreezeGroupID))
1150   Вызывает FrozenGroups.Remove(FreezeGroupID)
1152 Иначе
1154   Вызывает FrozenGroups.Add(FreezeGroupID)
1157 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1158 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1159 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
1161   Объявляет — int32 TriGroupID = GetGroup(tid);
1162   Если (TriGroupID == FreezeGroupID)
1164     Вызывает TempROIBuffer.Add(tid)
1167 Вызывает EmitFrozenGroupsChange(InitialFrozenGroups, FrozenGroups, LOCTEXT("ToggleFrozenGroupChange", "Toggle Frozen Group"))
1168 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1169 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-667175"></a>

## UMeshGroupPaintTool::FreezeOtherGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1172 · function

```
void UMeshGroupPaintTool::FreezeOtherGroups(int32 KeepGroupID)
```

AST · строки 1172–1190

```
1174 Объявляет — TArray<int32> InitialFrozenGroups = FrozenGroups;
1175 Вызывает FrozenGroups.Reset()
1176 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1177 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1178 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
1180   Объявляет — int32 GroupID = GetGroup(tid);
1181   Если ( GroupID != 0 && GroupID != KeepGroupID)
1183     Вызывает FrozenGroups.AddUnique(GetGroup(tid))
1184     Вызывает TempROIBuffer.Add(tid)
1187 Вызывает EmitFrozenGroupsChange(InitialFrozenGroups, FrozenGroups, LOCTEXT("FreezeOtherGroups", "Freeze Other Groups"))
1188 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1189 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-667176"></a>

## UMeshGroupPaintTool::ClearAllFrozenGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1192 · function

```
void UMeshGroupPaintTool::ClearAllFrozenGroups()
```

AST · строки 1192–1208

```
1194 Объявляет — TArray<int32> InitialFrozenGroups = FrozenGroups;
1195 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1196 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1197 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
1199   Если ( FrozenGroups.Contains(GetGroup(tid)) )
1201     Вызывает TempROIBuffer.Add(tid)
1204 Вызывает FrozenGroups.Reset()
1205 Вызывает EmitFrozenGroupsChange(InitialFrozenGroups, FrozenGroups, LOCTEXT("ClearAllFrozenGroups", "Clear Frozen Groups"))
1206 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1207 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-667177"></a>

## UMeshGroupPaintTool::EmitFrozenGroupsChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1212 · function

```
void UMeshGroupPaintTool::EmitFrozenGroupsChange(const TArray<int32> & FromGroups,const TArray<int32> & ToGroups,const FText & ChangeText)
```

AST · строки 1212–1226

```
1214 Если (FromGroups != ToGroups)
1216   Объявляет — TUniquePtr<TSimpleValueLambdaChange<TArray<int32>>> FrozenGroupsChange = MakeUnique<TSimpleValueLambdaChange<TArray<int32>>>();
1217   Записывает в FrozenGroupsChange->FromValue значение FromGroups
1218   Записывает в FrozenGroupsChange->ToValue значение ToGroups
1219   Записывает в FrozenGroupsChange->ValueChangeFunc значение [this](UObject*, const TArray<int32>& FromGroups, const TArray<int32>& ToGroups, bool) { FrozenGroups = ToGroups; DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors); }
1224   Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(FrozenGroupsChange), ChangeText)
```

<a id="sym-667178"></a>

## UMeshGroupPaintTool::EmitFrozenGroupsChange::__anoncdc4d5891f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1220 · function

```
UMeshGroupPaintTool::EmitFrozenGroupsChange::__anoncdc4d5891f02(UObject*, const TArray<int32>& FromGroups, const TArray<int32>& ToGroups, bool)
```

Лямбда AST · строки 1220–1223

```
1219 Захват лямбды — [this]
1221 Записывает в FrozenGroups значение ToGroups
1222 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
```

<a id="sym-667179"></a>

## UMeshGroupPaintTool::GrowCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1229 · function

```
void UMeshGroupPaintTool::GrowCurrentGroupAction()
```

AST · строки 1229–1252

```
1231 Вызывает BeginChange()
1233 Объявляет — const int32 CurrentGroupID = GetGroupToSet();
1234 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1235 Объявляет — FMeshFaceSelection InitialSelection(Mesh);
1236 Вызывает InitialSelection.Select([&](int32 tid) { return GetGroup(tid) == CurrentGroupID; })
1237 Объявляет — FMeshFaceSelection ExpandSelection(InitialSelection);
1238 Вызывает ExpandSelection.ExpandToOneRingNeighbours([&](int32 tid) { return FrozenGroups.Contains(GetGroup(tid)) == false; })
1239 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1240 Вызывает ExpandSelection.SetDifference(InitialSelection, TempROIBuffer)
1242 Вызывает SaveTriangleEdits()
1243 Перебор — for (int32 tid : TempROIBuffer)
1245   Вызывает SetGroup(tid, CurrentGroupID, *GetSculptMesh())
1247 Вызывает SaveTriangleEdits()
1249 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1250 Вызывает GetToolManager()->PostInvalidation()
1251 Вызывает EndChange()
```

<a id="sym-667180"></a>

## UMeshGroupPaintTool::GrowCurrentGroupAction::__anoncdc4d5892002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1236 · function

```
UMeshGroupPaintTool::GrowCurrentGroupAction::__anoncdc4d5892002(int32 tid)
```

Лямбда AST · строки 1236–1236

```
1236 Захват лямбды — [&]
1236 Возвращает GetGroup(tid) == CurrentGroupID
```

<a id="sym-667181"></a>

## UMeshGroupPaintTool::GrowCurrentGroupAction::__anoncdc4d5892102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1238 · function

```
UMeshGroupPaintTool::GrowCurrentGroupAction::__anoncdc4d5892102(int32 tid)
```

Лямбда AST · строки 1238–1238

```
1238 Захват лямбды — [&]
1238 Возвращает FrozenGroups.Contains(GetGroup(tid)) == false
```

<a id="sym-667182"></a>

## UMeshGroupPaintTool::ShrinkCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1255 · function

```
void UMeshGroupPaintTool::ShrinkCurrentGroupAction()
```

AST · строки 1255–1279

```
1257 Вызывает BeginChange()
1259 Объявляет — const int32 CurrentGroupID = GetGroupToSet();
1260 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1261 Объявляет — FMeshFaceSelection InitialSelection(Mesh);
1262 Вызывает InitialSelection.Select([&](int32 tid) { return GetGroup(tid) == CurrentGroupID; })
1263 Объявляет — FMeshFaceSelection ContractSelection(InitialSelection);
1264 Вызывает ContractSelection.ContractBorderByOneRingNeighbours()
1265 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1266 Вызывает InitialSelection.SetDifference(ContractSelection, TempROIBuffer)
1268 Вызывает SaveTriangleEdits()
1269 Перебор — for (int32 tid : TempROIBuffer)
1272   Вызывает SetGroup(tid, 0, *GetSculptMesh())
1274 Вызывает SaveTriangleEdits()
1276 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1277 Вызывает GetToolManager()->PostInvalidation()
1278 Вызывает EndChange()
```

<a id="sym-667183"></a>

## UMeshGroupPaintTool::ShrinkCurrentGroupAction::__anoncdc4d5892202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1262 · function

```
UMeshGroupPaintTool::ShrinkCurrentGroupAction::__anoncdc4d5892202(int32 tid)
```

Лямбда AST · строки 1262–1262

```
1262 Захват лямбды — [&]
1262 Возвращает GetGroup(tid) == CurrentGroupID
```

<a id="sym-667184"></a>

## UMeshGroupPaintTool::ClearCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1282 · function

```
void UMeshGroupPaintTool::ClearCurrentGroupAction()
```

AST · строки 1282–1307

```
1284 Вызывает BeginChange()
1286 Объявляет — const int32 CurrentGroupID = GetGroupToSet();
1287 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1288 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1289 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
1291   Если (GetGroup(tid) == CurrentGroupID)
1293     Вызывает TempROIBuffer.Add(tid)
1297 Вызывает SaveTriangleEdits()
1298 Перебор — for (int32 tid : TempROIBuffer)
1300   Вызывает SetGroup(tid, 0, *GetSculptMesh())
1302 Вызывает SaveTriangleEdits()
1304 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1305 Вызывает GetToolManager()->PostInvalidation()
1306 Вызывает EndChange()
```

<a id="sym-667185"></a>

## UMeshGroupPaintTool::FloodFillCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1310 · function

```
void UMeshGroupPaintTool::FloodFillCurrentGroupAction()
```

AST · строки 1310–1336

```
1312 Вызывает BeginChange()
1314 Объявляет — const int32 SetGroupID = GetGroupToSet();
1315 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1316 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1317 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
1319   Объявляет — const int32 GroupID = GetGroup(tid);
1320   Если (GroupID == 0 && GroupID != SetGroupID && FrozenGroups.Contains(GroupID) == false)
1322     Вызывает TempROIBuffer.Add(tid)
1326 Вызывает SaveTriangleEdits()
1327 Перебор — for (int32 tid : TempROIBuffer)
1329   Вызывает SetGroup(tid, SetGroupID, *GetSculptMesh())
1331 Вызывает SaveTriangleEdits()
1333 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1334 Вызывает GetToolManager()->PostInvalidation()
1335 Вызывает EndChange()
```

<a id="sym-667186"></a>

## UMeshGroupPaintTool::ClearAllGroupsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1339 · function

```
void UMeshGroupPaintTool::ClearAllGroupsAction()
```

AST · строки 1339–1363

```
1341 Вызывает BeginChange()
1343 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1344 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1345 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
1347   Если (GetGroup(tid) != 0)
1349     Вызывает TempROIBuffer.Add(tid)
1353 Вызывает SaveTriangleEdits()
1354 Перебор — for (int32 tid : TempROIBuffer)
1356   Вызывает SetGroup(tid, 0, *GetSculptMesh())
1358 Вызывает SaveTriangleEdits()
1360 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TempROIBuffer, EMeshRenderAttributeFlags::VertexColors)
1361 Вызывает GetToolManager()->PostInvalidation()
1362 Вызывает EndChange()
```

<a id="sym-667187"></a>

## UMeshGroupPaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1371 · function

```
void UMeshGroupPaintTool::BeginChange()
```

AST · строки 1371–1385

```
1373 Вызывает check(ActiveGroupEditBuilder == nullptr && ActiveLabelEditBuilder == nullptr)
1375 Если (IsPaintingLabel())
1377   Записывает в ActiveLabelEditBuilder значение MakeUnique<FDynamicMeshTriangleLabelEditBuilder>(LabelAdapter.Get())
1379 Иначе
1381   Записывает в ActiveGroupEditBuilder значение MakeUnique<FDynamicMeshGroupEditBuilder>(ActiveGroupSet.Get())
1384 Вызывает LongTransactions.Open(LOCTEXT("GroupPaintChange", "Group Stroke"), GetToolManager())
```

<a id="sym-667188"></a>

## UMeshGroupPaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1387 · function

```
void UMeshGroupPaintTool::EndChange()
```

AST · строки 1387–1425

```
1389 Вызывает check(ActiveGroupEditBuilder || ActiveLabelEditBuilder)
1391 Объявляет — static const FText Description = LOCTEXT("GroupPaintChange", "Group Stroke");
1392 Если (ActiveLabelEditBuilder)
1394   Объявляет — TUniquePtr<FDynamicMeshTriangleLabelEdit> EditResult = ActiveLabelEditBuilder->ExtractResult();
1395   Записывает в ActiveLabelEditBuilder значение nullptr
1397   Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshTriangleLabelChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshTriangleLabelChange>>();
1398   Записывает в NewChange->WrappedChange значение MakeUnique<FMeshTriangleLabelChange>(MoveTemp(EditResult))
1399   Записывает в NewChange->BeforeModify значение [this](bool bRevert) { this->WaitForPendingUndoRedoUpdate(); }
1404   Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(NewChange), Description)
1406 Иначе
1408   Объявляет — TUniquePtr<FDynamicMeshGroupEdit> EditResult = ActiveGroupEditBuilder->ExtractResult();
1409   Записывает в ActiveGroupEditBuilder значение nullptr
1411   Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshPolygroupChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshPolygroupChange>>();
1412   Записывает в NewChange->WrappedChange значение MakeUnique<FMeshPolygroupChange>(MoveTemp(EditResult))
1413   Записывает в NewChange->BeforeModify значение [this](bool bRevert) { this->WaitForPendingUndoRedoUpdate(); }
1418   Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(NewChange), Description)
1421 Вызывает LongTransactions.Close(GetToolManager())
1424 Записывает в bDrawGroupsDataValid значение false
```

<a id="sym-667189"></a>

## UMeshGroupPaintTool::EndChange::__anoncdc4d5892302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1400 · function

```
UMeshGroupPaintTool::EndChange::__anoncdc4d5892302(bool bRevert)
```

Лямбда AST · строки 1400–1402

```
1399 Захват лямбды — [this]
1401 Вызывает this->WaitForPendingUndoRedoUpdate()
```

<a id="sym-667190"></a>

## UMeshGroupPaintTool::EndChange::__anoncdc4d5892402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1414 · function

```
UMeshGroupPaintTool::EndChange::__anoncdc4d5892402(bool bRevert)
```

Лямбда AST · строки 1414–1416

```
1413 Захват лямбды — [this]
1415 Вызывает this->WaitForPendingUndoRedoUpdate()
```

<a id="sym-667191"></a>

## UMeshGroupPaintTool::SaveTriangleEdits

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1427 · function

```
void UMeshGroupPaintTool::SaveTriangleEdits() const
```

AST · строки 1427–1443

```
1429 Если (IsPaintingLabel())
1431   Если (ensure(ActiveLabelEditBuilder))
1433     Вызывает ActiveLabelEditBuilder->SaveTriangles(TempROIBuffer)
1436 Иначе
1438   Если (ensure(ActiveGroupEditBuilder))
1440     Вызывает ActiveGroupEditBuilder->SaveTriangles(TempROIBuffer)
```

<a id="sym-667192"></a>

## UMeshGroupPaintTool::WaitForPendingUndoRedoUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1445 · function

```
void UMeshGroupPaintTool::WaitForPendingUndoRedoUpdate()
```

AST · строки 1445–1451

```
1447 Если (bUndoUpdatePending)
1449   Записывает в bUndoUpdatePending значение false
```

<a id="sym-667193"></a>

## UMeshGroupPaintTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1453 · function

```
void UMeshGroupPaintTool::OnDynamicMeshComponentChanged()
```

AST · строки 1453–1475

```
1456 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1459 Если (bUndoUpdatePending)
1462   Вызывает WaitForPendingUndoRedoUpdate()
1467 Иначе
1474 Записывает в bUndoUpdatePending значение true
```

<a id="sym-667194"></a>

## UMeshGroupPaintTool::PrecomputeFilterData

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1478 · function

```
void UMeshGroupPaintTool::PrecomputeFilterData()
```

AST · строки 1478–1511

```
1480 Если (const FDynamicMesh3* Mesh = GetSculptMesh())
1482   Вызывает TriNormals.SetNum(Mesh->MaxTriangleID())
1483   Вызывает ParallelFor(Mesh->MaxTriangleID(), [&](int32 tid) { if (Mesh->IsTriangle(tid)) { TriNormals[tid] = Mesh->GetTriNormal(tid); } })
1491   Вызывает UVSeamEdges.SetNum(Mesh->MaxEdgeID())
1492   Вызывает NormalSeamEdges.SetNum(Mesh->MaxEdgeID())
1494   Если (const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
1496     Объявляет — const FDynamicMeshNormalOverlay* Normals = Attributes->PrimaryNormals();
1497     Объявляет — const FDynamicMeshUVOverlay* UVs = Attributes->PrimaryUV();
1498     Если (Normals || UVs)
1500       Вызывает ParallelFor(Mesh->MaxEdgeID(), [&](int32 eid) { if (Mesh->IsEdge(eid)) { UVSeamEdges[eid] = UVs ? UVs->IsSeamEdge(eid) : 0; NormalSeamEdges[eid] = Normals ? Normals->IsSeamEdge(eid) : 0; } })
```

<a id="sym-667195"></a>

## UMeshGroupPaintTool::PrecomputeFilterData::__anoncdc4d5892502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1484 · function

```
UMeshGroupPaintTool::PrecomputeFilterData::__anoncdc4d5892502(int32 tid)
```

Лямбда AST · строки 1484–1489

```
1483 Захват лямбды — [&]
1485 Если (Mesh->IsTriangle(tid))
1487   Записывает в TriNormals[tid] значение Mesh->GetTriNormal(tid)
```

<a id="sym-667196"></a>

## UMeshGroupPaintTool::PrecomputeFilterData::__anoncdc4d5892602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1501 · function

```
UMeshGroupPaintTool::PrecomputeFilterData::__anoncdc4d5892602(int32 eid)
```

Лямбда AST · строки 1501–1507

```
1500 Захват лямбды — [&]
1502 Если (Mesh->IsEdge(eid))
1504   Записывает в UVSeamEdges[eid] значение UVs ? UVs->IsSeamEdge(eid) : 0
1505   Записывает в NormalSeamEdges[eid] значение Normals ? Normals->IsSeamEdge(eid) : 0
```

<a id="sym-667197"></a>

## UMeshGroupPaintTool::GetGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1513 · function

```
int32 UMeshGroupPaintTool::GetGroup(const int32 TriangleID) const
```

AST · строки 1513–1516

```
1515 Возвращает IsPaintingLabel() ? LabelAdapter->GetGroup(TriangleID) : ActiveGroupSet->GetGroup(TriangleID)
```

<a id="sym-667198"></a>

## UMeshGroupPaintTool::SetGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1518 · function

```
void UMeshGroupPaintTool::SetGroup(const int32 TriangleID,const int32 GroupID,FDynamicMesh3 & Mesh) const
```

AST · строки 1518–1521

```
1520 Возвращает IsPaintingLabel() ? LabelAdapter->SetGroup(TriangleID, GroupID, Mesh) : ActiveGroupSet->SetGroup(TriangleID, GroupID, Mesh)
```

<a id="sym-667199"></a>

## UMeshGroupPaintTool::GetGroupToSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1523 · function

```
int32 UMeshGroupPaintTool::GetGroupToSet() const
```

AST · строки 1523–1526

```
1525 Возвращает IsPaintingLabel() ? LabelAdapter->GetGroupFromValue(FilterProperties->SetLabel) : FilterProperties->SetGroup
```

<a id="sym-667200"></a>

## UMeshGroupPaintTool::GetGroupToErase

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1528 · function

```
int32 UMeshGroupPaintTool::GetGroupToErase() const
```

AST · строки 1528–1531

```
1530 Возвращает IsPaintingLabel() ? LabelAdapter->GetGroupFromValue(FilterProperties->EraseLabel) : FilterProperties->EraseGroup
```

<a id="sym-667201"></a>

## UMeshGroupPaintTool::OnSelectedGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1533 · function

```
void UMeshGroupPaintTool::OnSelectedGroupLayerChanged()
```

AST · строки 1533–1561

```
1535 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ChangeActiveGroupLayer", "Change Polygroup Layer"))
1537 Объявляет — TArray<int32> InitialFrozenGroups = FrozenGroups;
1539 Объявляет — int32 ActiveLayerIndex = (ActiveGroupSet) ? ActiveGroupSet->GetPolygroupIndex() : -1;
1540 Вызывает UpdateActiveGroupLayer()
1541 Объявляет — int32 NewLayerIndex = (ActiveGroupSet) ? ActiveGroupSet->GetPolygroupIndex() : -1;
1543 Если (ActiveLayerIndex != NewLayerIndex)
1546   Вызывает EmitFrozenGroupsChange(InitialFrozenGroups, FrozenGroups, LOCTEXT("ClearAllFrozenGroups", "Clear Frozen Groups"))
1548   Объявляет — TUniquePtr<TSimpleValueLambdaChange<int32>> GroupLayerChange = MakeUnique<TSimpleValueLambdaChange<int32>>();
1549   Записывает в GroupLayerChange->FromValue значение ActiveLayerIndex
1550   Записывает в GroupLayerChange->ToValue значение NewLayerIndex
1551   Записывает в GroupLayerChange->ValueChangeFunc значение [this](UObject*, int32 FromIndex, int32 ToIndex, bool) { this->PolygroupLayerProperties->SetSelectedFromPolygroupIndex(ToIndex); this->PolygroupLayerProperties->SilentUpdateWatched(); // to prevent OnSelectedGroupLayerChanged() from being called immediately this->UpdateActiveGroupLayer(); }
1557   Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(GroupLayerChange), LOCTEXT("ChangeActiveGroupLayer", "Change Polygroup Layer"))
1560 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667202"></a>

## UMeshGroupPaintTool::OnSelectedGroupLayerChanged::__anoncdc4d5892702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1552 · function

```
UMeshGroupPaintTool::OnSelectedGroupLayerChanged::__anoncdc4d5892702(UObject*, int32 FromIndex, int32 ToIndex, bool)
```

Лямбда AST · строки 1552–1556

```
1551 Захват лямбды — [this]
1553 Вызывает this->PolygroupLayerProperties->SetSelectedFromPolygroupIndex(ToIndex)
1554 Вызывает this->PolygroupLayerProperties->SilentUpdateWatched()
1555 Вызывает this->UpdateActiveGroupLayer()
```

<a id="sym-667203"></a>

## UMeshGroupPaintTool::UpdateActiveGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1564 · function

```
void UMeshGroupPaintTool::UpdateActiveGroupLayer()
```

AST · строки 1564–1604

```
1566 Вызывает ActiveGroupSet.Reset()
1567 Вызывает LabelAdapter.Reset()
1568 Записывает в FilterProperties->bPaintingLabels значение false
1570 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1572 Если (PolygroupLayerProperties->HasSelectedPolygroup() == false)
1574   Записывает в ActiveGroupSet значение MakeUnique<FPolygroupSet>(Mesh)
1576 Иначе
1578   Объявляет — FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer;
1579   Объявляет — FDynamicMeshPolygroupAttribute* FoundAttrib = FindPolygroupLayerByName(*Mesh, SelectedName);
1580   Если (!FoundAttrib)
1582     Если (FDynamicMeshTriangleLabelAttribute* Labels = FindTriangleLabelLayerByName(*Mesh, SelectedName))
1584       Записывает в LabelAdapter значение MakeShared<FTriangleLabelAdapter>(Mesh, Labels)
1585       Записывает в FilterProperties->bPaintingLabels значение true
1589   Если (!LabelAdapter.IsValid())
1591     Вызывает ensureMsgf(FoundAttrib, TEXT("Selected Attribute Not Found! Falling back to Default group layer."))
1592     Записывает в ActiveGroupSet значение MakeUnique<FPolygroupSet>(Mesh, FoundAttrib)
1596 Записывает в FilterProperties->bPaintingLabels значение IsPaintingLabel()
1599 Вызывает FrozenGroups.Reset()
1602 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1603 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-667204"></a>

## UMeshGroupPaintTool::UpdateSubToolType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1608 · function

```
void UMeshGroupPaintTool::UpdateSubToolType(EMeshGroupPaintInteractionType NewType)
```

AST · строки 1608–1618

```
1614 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::BrushProperties, false)
1616 Вызывает SetToolPropertySourceEnabled(FilterProperties, true)
1617 Вызывает SetBrushOpPropsVisibility(false)
```

<a id="sym-667205"></a>

## UMeshGroupPaintTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1621 · function

```
void UMeshGroupPaintTool::UpdateBrushType(EMeshGroupPaintBrushType BrushType)
```

AST · строки 1621–1632

```
1623 Объявляет — static const FText BaseMessage = LOCTEXT("OnStartTool", "Hold Shift to Erase. [/] and S/D change Size (+Shift to small-step). Shift+Q for New Group, Shift+G to pick Group, Shift+F to Freeze Group.");
1624 Объявляет — FTextBuilder Builder;
1625 Вызывает Builder.AppendLine(BaseMessage)
1627 Вызывает SetActivePrimaryBrushType((int32)BrushType)
1629 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
1631 Вызывает GetToolManager()->DisplayMessage(Builder.ToText(), EToolMessageLevel::UserNotification)
```

<a id="sym-667206"></a>

## UMeshGroupPaintTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1637 · function

```
void UMeshGroupPaintTool::RequestAction(EMeshGroupPaintToolActions ActionType)
```

AST · строки 1637–1644

```
1639 Если (!bHavePendingAction)
1641   Записывает в PendingAction значение ActionType
1642   Записывает в bHavePendingAction значение true
```

<a id="sym-667207"></a>

## UMeshGroupPaintTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshGroupPaintTool.cpp, строка 1647 · function

```
void UMeshGroupPaintTool::ApplyAction(EMeshGroupPaintToolActions ActionType)
```

AST · строки 1647–1684

```
1649 Выбор ветви — switch (ActionType)
1651   Ветка EMeshGroupPaintToolActions::ClearFrozen
1652     Вызывает ClearAllFrozenGroups()
1653     Выходит из ближайшего цикла или switch — break;
1655   Ветка EMeshGroupPaintToolActions::FreezeCurrent
1656     Вызывает ToggleFrozenGroup(GetGroupToSet())
1657     Выходит из ближайшего цикла или switch — break;
1659   Ветка EMeshGroupPaintToolActions::FreezeOthers
1660     Вызывает FreezeOtherGroups(GetGroupToSet())
1661     Выходит из ближайшего цикла или switch — break;
1663   Ветка EMeshGroupPaintToolActions::GrowCurrent
1664     Вызывает GrowCurrentGroupAction()
1665     Выходит из ближайшего цикла или switch — break;
1667   Ветка EMeshGroupPaintToolActions::ShrinkCurrent
1668     Вызывает ShrinkCurrentGroupAction()
1669     Выходит из ближайшего цикла или switch — break;
1671   Ветка EMeshGroupPaintToolActions::ClearCurrent
1672     Вызывает ClearCurrentGroupAction()
1673     Выходит из ближайшего цикла или switch — break;
1675   Ветка EMeshGroupPaintToolActions::FloodFillCurrent
1676     Вызывает FloodFillCurrentGroupAction()
1677     Выходит из ближайшего цикла или switch — break;
1679   Ветка EMeshGroupPaintToolActions::ClearAll
1680     Вызывает ClearAllGroupsAction()
1681     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667208"></a>

## FMeshModelingToolsModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshModelingTools.cpp, строка 7 · function

```
void FMeshModelingToolsModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-667209"></a>

## FMeshModelingToolsModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshModelingTools.cpp, строка 12 · function

```
void FMeshModelingToolsModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-667210"></a>

## UMeshSpaceDeformerToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 42 · function

```
USingleSelectionMeshEditingTool * UMeshSpaceDeformerToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 42–45

```
44 Возвращает NewObject<UMeshSpaceDeformerTool>(SceneState.ToolManager)
```

<a id="sym-667211"></a>

## USpaceDeformerOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 48 · function

```
TUniquePtr<FDynamicMeshOperator> USpaceDeformerOperatorFactory::MakeNewOperator()
```

AST · строки 48–104

```
51 Вызывает check(SpaceDeformerTool)
53 Объявляет — const ENonlinearOperationType OperationType = SpaceDeformerTool->Settings->SelectedOperationType;
56 Объявляет — TUniquePtr<FMeshSpaceDeformerOp> DeformerOp;
58 Выбор ветви — switch (OperationType)
60   Ветка ENonlinearOperationType::Bend
62     Записывает в DeformerOp значение MakeUnique<FBendMeshOp>()
63     Записывает в static_cast<FBendMeshOp*>(DeformerOp.Get())->BendDegrees значение SpaceDeformerTool->Settings->BendDegrees
64     Записывает в static_cast<FBendMeshOp*>(DeformerOp.Get())->bLockBottom значение SpaceDeformerTool->Settings->bLockBottom
65     Выходит из ближайшего цикла или switch — break;
67   Ветка ENonlinearOperationType::Flare
69     Записывает в DeformerOp значение MakeUnique<FFlareMeshOp>()
70     Записывает в static_cast<FFlareMeshOp*>(DeformerOp.Get())->FlarePercentY значение SpaceDeformerTool->Settings->FlarePercentY
71     Записывает в static_cast<FFlareMeshOp*>(DeformerOp.Get())->FlarePercentX значение SpaceDeformerTool->Settings->bLockXAndYFlaring ? SpaceDeformerTool->Settings->FlarePercentY : SpaceDeformerTool->Settings->FlarePercentX
73     Если (SpaceDeformerTool->Settings->FlareProfileType == EFlareProfileType::SinMode)
75       Записывает в static_cast<FFlareMeshOp*>(DeformerOp.Get())->FlareType значение FFlareMeshOp::EFlareType::SinFlare
77     Иначе
77       Если (SpaceDeformerTool->Settings->FlareProfileType == EFlareProfileType::SinSquaredMode)
79         Записывает в static_cast<FFlareMeshOp*>(DeformerOp.Get())->FlareType значение FFlareMeshOp::EFlareType::SinSqrFlare
81       Иначе
83         Записывает в static_cast<FFlareMeshOp*>(DeformerOp.Get())->FlareType значение FFlareMeshOp::EFlareType::LinearFlare
85     Выходит из ближайшего цикла или switch — break;
87   Ветка ENonlinearOperationType::Twist
89     Записывает в DeformerOp значение MakeUnique<FTwistMeshOp>()
90     Записывает в static_cast<FTwistMeshOp*>(DeformerOp.Get())->TwistDegrees значение SpaceDeformerTool->Settings->TwistDegrees
91     Записывает в static_cast<FTwistMeshOp*>(DeformerOp.Get())->bLockBottom значение SpaceDeformerTool->Settings->bLockBottom
92     Выходит из ближайшего цикла или switch — break;
94   Ветка default
95     Вызывает check(0)
99 Вызывает SpaceDeformerTool->UpdateOpParameters(*DeformerOp)
103 Возвращает DeformerOp
```

<a id="sym-667212"></a>

## UMeshSpaceDeformerToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 107 · function

```
void UMeshSpaceDeformerToolActionPropertySet::PostAction(EMeshSpaceDeformerToolAction Action)
```

AST · строки 107–113

```
109 Если (ParentTool.IsValid())
111   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-667213"></a>

## UMeshSpaceDeformerTool::UMeshSpaceDeformerTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 119 · function

```
UMeshSpaceDeformerTool::UMeshSpaceDeformerTool()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-667214"></a>

## UMeshSpaceDeformerTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 123 · function

```
bool UMeshSpaceDeformerTool::CanAccept() const
```

AST · строки 123–126

```
125 Возвращает Super::CanAccept() && (Preview == nullptr || Preview->HaveValidResult())
```

<a id="sym-667215"></a>

## UMeshSpaceDeformerTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 128 · function

```
void UMeshSpaceDeformerTool::Setup()
```

AST · строки 128–317

```
130 Вызывает UInteractiveTool::Setup()
132 Записывает в Settings значение NewObject<UMeshSpaceDeformerToolProperties>(this)
133 Вызывает Settings->RestoreProperties(this)
134 Вызывает AddToolPropertySource(Settings)
136 Записывает в ToolActions значение NewObject<UMeshSpaceDeformerToolActionPropertySet>(this)
137 Вызывает ToolActions->Initialize(this)
138 Вызывает AddToolPropertySource(ToolActions)
142 Записывает в OriginalDynamicMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
143 Записывает в *OriginalDynamicMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
146 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
147 Объявляет — FTransform MeshTransform = TargetComponent->GetWorldTransform();
151 Вызывает TargetComponent->SetOwnerVisibility(false)
153 Записывает в OriginalMeshPreview значение NewObject<UPreviewMesh>()
154 Вызывает OriginalMeshPreview->CreateInWorld(GetTargetWorld(), MeshTransform)
155 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(OriginalMeshPreview, Target)
156 Вызывает OriginalMeshPreview->UpdatePreview(OriginalDynamicMesh.Get())
157 Вызывает OriginalMeshPreview->SetMaterial(0, ToolSetupUtil::GetCustomDepthOffsetMaterial(GetToolManager(), FLinearColor::White, -0.5f, // depth offset, 0.5% inward 0.4f))
160 Вызывает OriginalMeshPreview->SetVisible(Settings->bShowOriginalMesh)
165 Объявляет — FAxisAlignedBox3d BBox = OriginalDynamicMesh->GetBounds();
166 Объявляет — FVector3d Dimensions = BBox.IsEmpty() ? FVector3d::Zero() : BBox.Max - BBox.Min;
167 Записывает в MeshCenter значение BBox.IsEmpty() ? FVector3d::Zero() : (FVector3d)MeshTransform.TransformPosition((FVector)BBox.Center())
169 Записывает в Dimensions значение FVector3d(MeshTransform.GetScale3D().GetAbs()) * Dimensions
170 Объявляет — double WorldMajorLength = 0;
173 Если (Dimensions.Z >= Dimensions.Y && Dimensions.Z >= Dimensions.X)
175   Записывает в WorldMajorLength значение Dimensions.Z
176   Записывает в GizmoFrame значение FFrame3d(MeshCenter, FVector3d::UnitX(), FVector3d::UnitY(), FVector3d::UnitZ())
178 Иначе
178   Если (Dimensions.Y >= Dimensions.X)
180     Записывает в WorldMajorLength значение Dimensions.Y
181     Записывает в GizmoFrame значение FFrame3d(MeshCenter, FVector3d::UnitZ(), FVector3d::UnitX(), FVector3d::UnitY())
183   Иначе
185     Записывает в WorldMajorLength значение Dimensions.X
186     Записывает в GizmoFrame значение FFrame3d(MeshCenter, FVector3d::UnitY(), FVector3d::UnitZ(), FVector3d::UnitX())
189 Вызывает GizmoFrame.Rotate((FQuaterniond)MeshTransform.GetRotation())
193 Записывает в ModifierGizmoLength значение WorldMajorLength
196 Записывает в SetPointInWorldConnector значение MakePimpl<FSelectClickedAction>()
197 Записывает в SetPointInWorldConnector->SnapManager значение USceneSnappingManager::Find(GetToolManager())
198 Вызывает SetPointInWorldConnector->InvisibleComponentsToHitTest.Add(TargetComponent->GetOwnerComponent())
199 Записывает в SetPointInWorldConnector->OnClickedPositionFunc значение [this](const FHitResult& Hit) { SetGizmoFrameFromWorldPos(Hit.ImpactPoint, Hit.ImpactNormal, Settings->bAlignToNormalOnCtrlClick); }
204 Объявляет — USingleClickInputBehavior* ClickToSetPlaneBehavior = NewObject<USingleClickInputBehavior>();
205 Записывает в ClickToSetPlaneBehavior->ModifierCheckFunc значение FInputDeviceState::IsCtrlKeyDown
207 Вызывает ClickToSetPlaneBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsCtrlKeyDown)
208 Вызывает ClickToSetPlaneBehavior->Initialize(SetPointInWorldConnector.Get())
209 Вызывает AddInputBehavior(ClickToSetPlaneBehavior)
214 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
215 Вызывает TransformProxy->SetTransform(GizmoFrame.ToFTransform())
216 Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GetToolManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
219 Вызывает TransformGizmo->SetActiveTarget(TransformProxy, GetToolManager())
222 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UMeshSpaceDeformerTool::TransformProxyChanged)
225 Записывает в UpIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
226 Записывает в DownIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
227 Записывает в ForwardIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
230 Записывает в UpIntervalSource->Value значение WorldMajorLength/2
231 Записывает в DownIntervalSource->Value значение -WorldMajorLength / 2
232 Записывает в ForwardIntervalSource->Value значение GetModifierGizmoValue()
235 Записывает в Settings->UpperBoundsInterval значение UpIntervalSource->Value
236 Записывает в Settings->LowerBoundsInterval значение DownIntervalSource->Value
240 Вызывает UpIntervalSource->OnParameterChanged.AddLambda([this](IGizmoFloatParameterSource* ParamSource, FGizmoFloatParameterChange Change)->void { Settings->UpperBoundsInterval = Change.CurrentValue; UpdatePreview(); })
246 Вызывает DownIntervalSource->OnParameterChanged.AddLambda([this](IGizmoFloatParameterSource* ParamSource, FGizmoFloatParameterChange Change)->void { Settings->LowerBoundsInterval = Change.CurrentValue; UpdatePreview(); })
252 Вызывает ForwardIntervalSource->OnParameterChanged.AddLambda([this](IGizmoFloatParameterSource* ParamSource, FGizmoFloatParameterChange Change)->void { ApplyModifierGizmoValue(Change.CurrentValue); UpdatePreview(); })
259 Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(UIntervalGizmo::GizmoName, NewObject<UIntervalGizmoBuilder>())
260 Записывает в IntervalGizmo значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UIntervalGizmo>(UIntervalGizmo::GizmoName, TEXT("MeshSpaceDefomerInterval"), this)
263 Вызывает IntervalGizmo->SetActiveTarget(TransformProxy, UpIntervalSource, DownIntervalSource, ForwardIntervalSource, GetToolManager())
266 Записывает в StateTarget значение IntervalGizmo->StateTarget
269 Записывает в VisualizationRenderer.bDepthTested значение false
270 Записывает в VisualizationRenderer.LineColor значение FLinearColor::Yellow
271 Записывает в VisualizationRenderer.LineThickness значение 4.0
272 Вызывает VisualizationRenderer.SetTransform(GizmoFrame.ToFTransform())
277 Объявляет — USpaceDeformerOperatorFactory* DeformerOperatorFactory = NewObject<USpaceDeformerOperatorFactory>(this);
278 Записывает в DeformerOperatorFactory->SpaceDeformerTool значение this
281 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(DeformerOperatorFactory, "Preview")
282 Вызывает Preview->Setup(GetTargetWorld(), DeformerOperatorFactory)
283 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Target)
284 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
286 Вызывает Preview->SetIsMeshTopologyConstant(true, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals)
289 Вызывает Preview->PreviewMesh->UpdatePreview(OriginalDynamicMesh.Get())
290 Вызывает Preview->PreviewMesh->SetTransform(MeshTransform)
292 Объявляет — FComponentMaterialSet MaterialSet;
293 Записывает в MaterialSet значение UE::ToolTarget::GetMaterialSet(Target)
294 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
297 Вызывает Preview->SetVisibility(true)
300 Вызывает UpdatePreview()
303 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
304 Вызывает DragAlignmentMechanic->Setup(this)
309 Объявляет — TArray<const UPrimitiveComponent*> ComponentsToInclude{ TargetComponent->GetOwnerComponent() } ;
310 Вызывает DragAlignmentMechanic->AddToGizmo(TransformGizmo, nullptr, &ComponentsToInclude)
311 Вызывает DragAlignmentMechanic->AddToGizmo(IntervalGizmo, nullptr, &ComponentsToInclude)
313 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Space Warp"))
314 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("MeshSpaceDeformerToolDescription", "Deform the vertices of the selected Mesh using various spatial deformations. Use the in-viewport Gizmo to control the extents/strength of the deformation. Hold Ctrl while translating/rotating gizmo to align to world."), EToolMessageLevel::UserNotification)
```

<a id="sym-667216"></a>

## UMeshSpaceDeformerTool::Setup::__anon0a2df0200102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 200 · function

```
UMeshSpaceDeformerTool::Setup::__anon0a2df0200102(const FHitResult& Hit)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [this]
201 Вызывает SetGizmoFrameFromWorldPos(Hit.ImpactPoint, Hit.ImpactNormal, Settings->bAlignToNormalOnCtrlClick)
```

<a id="sym-667217"></a>

## UMeshSpaceDeformerTool::Setup::__anon0a2df0200202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 241 · function

```
void UMeshSpaceDeformerTool::Setup::__anon0a2df0200202(IGizmoFloatParameterSource* ParamSource, FGizmoFloatParameterChange Change)
```

Лямбда AST · строки 241–244

```
240 Захват лямбды — [this]
242 Записывает в Settings->UpperBoundsInterval значение Change.CurrentValue
243 Вызывает UpdatePreview()
```

<a id="sym-667218"></a>

## UMeshSpaceDeformerTool::Setup::__anon0a2df0200302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 247 · function

```
void UMeshSpaceDeformerTool::Setup::__anon0a2df0200302(IGizmoFloatParameterSource* ParamSource, FGizmoFloatParameterChange Change)
```

Лямбда AST · строки 247–250

```
246 Захват лямбды — [this]
248 Записывает в Settings->LowerBoundsInterval значение Change.CurrentValue
249 Вызывает UpdatePreview()
```

<a id="sym-667219"></a>

## UMeshSpaceDeformerTool::Setup::__anon0a2df0200402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 253 · function

```
void UMeshSpaceDeformerTool::Setup::__anon0a2df0200402(IGizmoFloatParameterSource* ParamSource, FGizmoFloatParameterChange Change)
```

Лямбда AST · строки 253–256

```
252 Захват лямбды — [this]
254 Вызывает ApplyModifierGizmoValue(Change.CurrentValue)
255 Вызывает UpdatePreview()
```

<a id="sym-667220"></a>

## UMeshSpaceDeformerTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 319 · function

```
void UMeshSpaceDeformerTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 319–351

```
321 Вызывает Settings->SaveProperties(this)
324 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(true)
325 Вызывает OriginalMeshPreview->SetVisible(false)
326 Вызывает OriginalMeshPreview->Disconnect()
327 Записывает в OriginalMeshPreview значение nullptr
329 Если (Preview != nullptr)
331   Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
332   Если (ShutdownType == EToolShutdownType::Accept)
335     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshSpaceDeformer", "Space Deformer"))
337     Объявляет — FDynamicMesh3* DynamicMeshResult = Result.Mesh.Get();
338     Вызывает check(DynamicMeshResult != nullptr)
340     Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *DynamicMeshResult, true)
342     Вызывает GetToolManager()->EndUndoTransaction()
346 Вызывает DragAlignmentMechanic->Shutdown()
348 Объявляет — UInteractiveGizmoManager* GizmoManager = GetToolManager()->GetPairedGizmoManager();
349 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
350 Вызывает GizmoManager->DeregisterGizmoType(UIntervalGizmo::GizmoName)
```

<a id="sym-667221"></a>

## UMeshSpaceDeformerTool::TransformProxyChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 355 · function

```
void UMeshSpaceDeformerTool::TransformProxyChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 355–360

```
357 Записывает в GizmoFrame значение FFrame3d(Transform.GetLocation(), Transform.GetRotation())
358 Вызывает VisualizationRenderer.SetTransform(GizmoFrame.ToFTransform())
359 Вызывает UpdatePreview()
```

<a id="sym-667222"></a>

## UMeshSpaceDeformerTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 362 · function

```
void UMeshSpaceDeformerTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 362–371

```
364 Записывает в UpIntervalSource->Value значение Settings->UpperBoundsInterval
365 Записывает в DownIntervalSource->Value значение Settings->LowerBoundsInterval
366 Записывает в ForwardIntervalSource->Value значение GetModifierGizmoValue()
368 Вызывает UpdatePreview()
370 Вызывает OriginalMeshPreview->SetVisible(Settings->bShowOriginalMesh)
```

<a id="sym-667223"></a>

## UMeshSpaceDeformerTool::UpdateOpParameters

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 373 · function

```
void UMeshSpaceDeformerTool::UpdateOpParameters(FMeshSpaceDeformerOp & MeshSpaceDeformerOp) const
```

AST · строки 373–382

```
375 Записывает в MeshSpaceDeformerOp.OriginalMesh значение OriginalDynamicMesh
376 Вызывает MeshSpaceDeformerOp.SetTransform(Cast<IPrimitiveComponentBackedTarget>(Target)->GetWorldTransform())
377 Записывает в MeshSpaceDeformerOp.GizmoFrame значение GizmoFrame
380 Записывает в MeshSpaceDeformerOp.UpperBoundsInterval значение Settings->UpperBoundsInterval
381 Записывает в MeshSpaceDeformerOp.LowerBoundsInterval значение Settings->LowerBoundsInterval
```

<a id="sym-667224"></a>

## UMeshSpaceDeformerTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 384 · function

```
void UMeshSpaceDeformerTool::RequestAction(EMeshSpaceDeformerToolAction ActionType)
```

AST · строки 384–390

```
386 Если (PendingAction == EMeshSpaceDeformerToolAction::NoAction)
388   Записывает в PendingAction значение ActionType
```

<a id="sym-667225"></a>

## UMeshSpaceDeformerTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 392 · function

```
void UMeshSpaceDeformerTool::ApplyAction(EMeshSpaceDeformerToolAction ActionType)
```

AST · строки 392–398

```
394 Если (PendingAction == EMeshSpaceDeformerToolAction::ShiftToCenter)
396   Вызывает SetGizmoFrameFromWorldPos((FVector)MeshCenter)
```

<a id="sym-667226"></a>

## UMeshSpaceDeformerTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 400 · function

```
void UMeshSpaceDeformerTool::OnTick(float DeltaTime)
```

AST · строки 400–413

```
403 Если (PendingAction != EMeshSpaceDeformerToolAction::NoAction)
405   Вызывает ApplyAction(PendingAction)
406   Записывает в PendingAction значение EMeshSpaceDeformerToolAction::NoAction
409 Если (Preview != nullptr)
411   Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-667227"></a>

## UMeshSpaceDeformerTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 415 · function

```
void UMeshSpaceDeformerTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 415–431

```
417 Вызывает DragAlignmentMechanic->Render(RenderAPI)
419 Если (Settings->bDrawVisualization && Settings->SelectedOperationType == ENonlinearOperationType::Bend)
421   Вызывает VisualizationRenderer.BeginFrame(RenderAPI, RenderAPI->GetCameraState())
422   Цикл — for (int32 i = 1; i < VisualizationPoints.Num(); ++i)
424     Вызывает VisualizationRenderer.DrawLine(VisualizationPoints[i - 1], VisualizationPoints[i])
426   Вызывает VisualizationRenderer.EndFrame()
428 Иначе
```

<a id="sym-667228"></a>

## UMeshSpaceDeformerTool::UpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 433 · function

```
void UMeshSpaceDeformerTool::UpdatePreview()
```

AST · строки 433–469

```
435 Если (Settings->SelectedOperationType == ENonlinearOperationType::Bend)
437   Объявляет — const int32 NUM_RENDER_POINTS = 30;
439   Вызывает VisualizationPoints.SetNumUninitialized(NUM_RENDER_POINTS)
441   Объявляет — double BentLength = Settings->UpperBoundsInterval - Settings->LowerBoundsInterval;
442   Объявляет — double ArcAngle = Settings->BendDegrees * PI / 180;
443   Объявляет — double ArcRadius = BentLength / ArcAngle;
445   Объявляет — double RotationCenterZ = Settings->bLockBottom ? Settings->LowerBoundsInterval : 0;
446   Объявляет — FVector2d RotationCenterYZ(ArcRadius, RotationCenterZ);
448   Объявляет — double PointSpacing = BentLength / (NUM_RENDER_POINTS - 1);
450   Цикл — for (int32 i = 0; i < NUM_RENDER_POINTS; ++i)
452     Объявляет — double OriginalZ = Settings->LowerBoundsInterval + PointSpacing * i;
453     Объявляет — FVector2d YZToRotate(0, RotationCenterZ);
456     Объявляет — double AngleToRotate = -ArcAngle * (OriginalZ - RotationCenterZ) / BentLength;
458     Объявляет — FMatrix2d RotationMatrix = FMatrix2d::RotationRad(AngleToRotate);
459     Объявляет — FVector2d RotatedYZ = RotationMatrix * (YZToRotate - RotationCenterYZ) + RotationCenterYZ;
461     Записывает в VisualizationPoints[i] значение FVector3d(0, RotatedYZ.X, RotatedYZ.Y)
465 Если (Preview)
467   Вызывает Preview->InvalidateResult()
```

<a id="sym-667229"></a>

## UMeshSpaceDeformerTool::SetGizmoFrameFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 472 · function

```
void UMeshSpaceDeformerTool::SetGizmoFrameFromWorldPos(const FVector & Position,const FVector & Normal,bool bAlignNormal)
```

AST · строки 472–490

```
474 Записывает в GizmoFrame.Origin значение (FVector3d)Position
475 Если (bAlignNormal)
482   Объявляет — FVector3d FrameZ(Normal);
483   Объявляет — FVector3d FrameY = UE::Geometry::Normalized(FrameZ.Cross(FVector3d::UnitZ()));
484   Объявляет — FVector3d FrameX = FrameY.Cross(FrameZ);
485   Записывает в GizmoFrame значение FFrame3d((FVector3d)Position, FrameX, FrameY, FrameZ)
488 Вызывает TransformGizmo->ReinitializeGizmoTransform(GizmoFrame.ToFTransform())
489 Вызывает UpdatePreview()
```

<a id="sym-667230"></a>

## UMeshSpaceDeformerTool::GetModifierGizmoValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 497 · function

```
double UMeshSpaceDeformerTool::GetModifierGizmoValue() const
```

AST · строки 497–512

```
499 Выбор ветви — switch (Settings->SelectedOperationType)
501   Ветка ENonlinearOperationType::Bend
502     Возвращает Settings->BendDegrees * ModifierGizmoLength / 180
503   Ветка ENonlinearOperationType::Flare
504     Возвращает Settings->FlarePercentY * ModifierGizmoLength / 100
505   Ветка ENonlinearOperationType::Twist
506     Возвращает Settings->TwistDegrees * ModifierGizmoLength / 360
510 Вызывает check(false)
511 Возвращает 0
```

<a id="sym-667231"></a>

## UMeshSpaceDeformerTool::ApplyModifierGizmoValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshSpaceDeformerTool.cpp, строка 513 · function

```
void UMeshSpaceDeformerTool::ApplyModifierGizmoValue(double Value)
```

AST · строки 513–529

```
515 Выбор ветви — switch (Settings->SelectedOperationType)
517   Ветка ENonlinearOperationType::Bend
518     Записывает в Settings->BendDegrees значение 180 * Value / ModifierGizmoLength
519     Выходит из ближайшего цикла или switch — break;
520   Ветка ENonlinearOperationType::Flare
521     Записывает в Settings->FlarePercentY значение 100 * Value / ModifierGizmoLength
522     Выходит из ближайшего цикла или switch — break;
523   Ветка ENonlinearOperationType::Twist
524     Записывает в Settings->TwistDegrees значение 360 * Value/ ModifierGizmoLength
525     Выходит из ближайшего цикла или switch — break;
526   Ветка default
527     Вызывает check(false)
```

<a id="sym-667232"></a>

## UMeshVertexPaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 83 · function

```
UMeshSurfacePointTool * UMeshVertexPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 83–88

```
85 Объявляет — UMeshVertexPaintTool* SculptTool = NewObject<UMeshVertexPaintTool>(SceneState.ToolManager);
86 Вызывает SculptTool->SetWorld(SceneState.World)
87 Возвращает SculptTool
```

<a id="sym-667233"></a>

## UMeshVertexPaintToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 90 · function

```
void UMeshVertexPaintToolBuilder::InitializeNewTool(UMeshSurfacePointTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 90–103

```
92 Вызывает Super::InitializeNewTool(NewTool, SceneState)
93 Объявляет — UMeshVertexPaintTool* Tool = Cast<UMeshVertexPaintTool>(NewTool);
94 Если (ensure(Tool && Tool->GetTarget()))
96   Объявляет — UE::Geometry::FGeometrySelection Selection;
97   Объявляет — bool bHaveSelection = UE::Geometry::GetCurrentGeometrySelectionForTarget(SceneState, Tool->GetTarget(), Selection);
98   Если (bHaveSelection)
100     Вызывает Tool->SetGeometrySelection(MoveTemp(Selection))
```

<a id="sym-667234"></a>

## UMeshVertexPaintToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 105 · function

```
bool UMeshVertexPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 105–110

```
107 Возвращает UMeshSurfacePointMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return Cast<UMeshComponent>(&Component) != nullptr; }) > 0
```

<a id="sym-667235"></a>

## UMeshVertexPaintToolBuilder::CanBuildTool::__anone642e3ba0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 109 · function

```
UMeshVertexPaintToolBuilder::CanBuildTool::__anone642e3ba0202(UActorComponent& Component)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — []
109 Возвращает Cast<UMeshComponent>(&Component) != nullptr
```

<a id="sym-667236"></a>

## UMeshVertexPaintToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 112 · function

```
const FToolTargetTypeRequirements & UMeshVertexPaintToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 112–121

```
114 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
120 Возвращает TypeRequirements
```

<a id="sym-667237"></a>

## UMeshVertexPaintToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 126 · function

```
void UMeshVertexPaintToolActionPropertySet::PostAction(EMeshVertexPaintToolActions Action)
```

AST · строки 126–132

```
128 Если (ParentTool.IsValid())
130   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-667238"></a>

## UMeshVertexPaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 142 · function

```
void UMeshVertexPaintTool::Setup()
```

AST · строки 142–447

```
153 Вызывает UMeshSculptToolBase::Setup()
155 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Paint Vertex Colors"))
158 Объявляет — FActorSpawnParameters SpawnInfo;
159 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
160 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(PreviewMeshActor)
161 Вызывает InitializeSculptMeshComponent(DynamicMeshComponent, PreviewMeshActor)
164 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
165 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
167   Вызывает DynamicMeshComponent->SetMaterial(k, MaterialSet.Materials[k])
170 Вызывает DynamicMeshComponent->SetInvalidateProxyOnChangeEnabled(false)
171 Записывает в OnDynamicMeshComponentChangedHandle значение DynamicMeshComponent->OnMeshChanged.AddUObject(this, &UMeshVertexPaintTool::OnDynamicMeshComponentChanged)
173 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
174 Записывает в ActiveColorOverlay значение (Mesh->Attributes() != nullptr) ? Mesh->Attributes()->PrimaryColors() : nullptr
176 Если (ActiveColorOverlay == nullptr)
178   Если (Mesh->Attributes() == nullptr)
180     Вызывает Mesh->EnableAttributes()
182   Если (Mesh->Attributes()->PrimaryColors() == nullptr)
184     Вызывает Mesh->Attributes()->EnablePrimaryColors()
186   Записывает в ActiveColorOverlay значение Mesh->Attributes()->PrimaryColors()
187   Если (ActiveColorOverlay == nullptr)
189     Вызывает GetToolManager()->PostActiveToolShutdownRequest(this, EToolShutdownType::Cancel, true, LOCTEXT("InvalidColorsMessage", "Target Mesh does not support Vertex Colors"))
191     Завершает вызов без значения
193   Вызывает ActiveColorOverlay->CreateFromPredicate( [](int, int, int) { return false; }, 1.0f)
196 Иначе
198   Вызывает ActiveColorOverlay->SplitVerticesWithPredicate( [](int ElementIdx, int TriID) { return true; }, [this](int ElementIdx, int TriID, float* FillVect) { FVector4f CurValue = ActiveColorOverlay->GetElement(ElementIdx); FillVect[0] = CurValue.X; FillVect[1] = CurValue.Y; FillVect[2] = CurValue.Z; FillVect[3] = CurValue.W; })
208 Вызывает StrokeInitialColorBuffer.SetNum(ActiveColorOverlay->MaxElementID())
209 Вызывает StrokeAccumColorBuffer.SetNum(ActiveColorOverlay->MaxElementID())
213 Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetBounds(true);
215 Записывает в FilterProperties значение NewObject<UVertexPaintBrushFilterProperties>(this)
216 Вызывает FilterProperties->RestoreProperties(this)
217 Вызывает FilterProperties->WatchProperty(FilterProperties->MaterialMode, [this](EMeshVertexPaintMaterialMode) { UpdateVertexPaintMaterialMode(); })
218 Записывает в FilterProperties->bToolHasSelection значение GeometrySelection.IsSet()
219 Вызывает SelectionTids.Reset()
221 Объявляет — TFuture<void> PrecomputeFuture = Async(VertexPaintToolAsyncExecTarget, [&]() { PrecomputeFilterData(); });
226 Объявляет — TFuture<void> OctreeFuture = Async(VertexPaintToolAsyncExecTarget, [&]() { // initialize dynamic octree if (Mesh->TriangleCount() > 100000) { Octree.RootDimension = Bounds.MaxDim() / 10.0; Octree.SetMaxTreeDepth(4); } else { Octree.RootDimension = Bounds.MaxDim(); Octree.SetMaxTreeDepth(8); } Octree.Initialize(Mesh); });
242 Объявляет — TFuture<void> AABBTreeFuture = Async(VertexPaintToolAsyncExecTarget, [&]() { AABBTree.SetMesh(Mesh, true); });
247 Объявляет — TFuture<void> InitializeSymmetry = Async(VertexPaintToolAsyncExecTarget, [Mesh, this]() { TryToInitializeSymmetry(); });
253 Объявляет — TUniquePtr<FMeshRenderDecomposition> Decomp = MakeUnique<FMeshRenderDecomposition>();
254 Вызывает FMeshRenderDecomposition::BuildChunkedDecomposition(Mesh, &MaterialSet, *Decomp)
255 Вызывает Decomp->BuildAssociations(Mesh)
256 Вызывает DynamicMeshComponent->SetExternalDecomposition(MoveTemp(Decomp))
259 Вызывает UMeshSculptToolBase::InitializeBrushSizeRange(Bounds)
262 Записывает в PolyLassoMechanic значение NewObject<UPolyLassoMarqueeMechanic>(this)
263 Вызывает PolyLassoMechanic->Setup(this)
264 Вызывает PolyLassoMechanic->SetIsEnabled(false)
265 Записывает в PolyLassoMechanic->SpacingTolerance значение 10.0f
266 Вызывает PolyLassoMechanic->OnDrawPolyLassoFinished.AddUObject(this, &UMeshVertexPaintTool::OnPolyLassoFinished)
268 Записывает в PolygroupLayerProperties значение NewObject<UPolygroupLayersProperties>(this)
269 Вызывает PolygroupLayerProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
270 Вызывает PolygroupLayerProperties->InitializeGroupLayers(GetSculptMesh())
271 Вызывает PolygroupLayerProperties->WatchProperty(PolygroupLayerProperties->ActiveGroupLayer, [&](FName) { OnSelectedGroupLayerChanged(); })
272 Вызывает UpdateActiveGroupLayer()
274 Записывает в BasicProperties значение NewObject<UVertexPaintBasicProperties>(this)
275 Вызывает BasicProperties->RestoreProperties(this)
276 Вызывает BasicProperties->WatchProperty(BasicProperties->SubToolType, [this](EMeshVertexPaintInteractionType NewType) { UpdateSubToolType(NewType); })
278 Вызывает BasicProperties->WatchProperty(BasicProperties->ChannelFilter, [this](const FModelingToolsColorChannelFilter&) { OnChannelFilterModified(); })
280 Вызывает BasicProperties->WatchProperty(BasicProperties->SecondaryActionType, [this](EMeshVertexPaintSecondaryActionType NewType) { UpdateSecondaryBrushType(NewType); })
282 Вызывает BasicProperties->WatchProperty(BasicProperties->bIsErasePressureEnabled, [this](const bool bEnabled) { EraseBrushOpProperties->bIsStrengthPressureEnabled = bEnabled; })
284 Вызывает BasicProperties->WatchProperty(BasicProperties->bIsPaintPressureEnabled, [this](const bool bEnabled) { PaintBrushOpProperties->bIsStrengthPressureEnabled = bEnabled; })
287 Вызывает InitializeIndicator()
289 Вызывает AddToolPropertySource(BasicProperties)
290 Вызывает AddToolPropertySource(UMeshSculptToolBase::BrushProperties)
293 Записывает в UMeshSculptToolBase::BrushProperties->bShowPerBrushProps значение false
294 Записывает в UMeshSculptToolBase::BrushProperties->bShowFalloff значение true
295 Записывает в UMeshSculptToolBase::BrushProperties->bShowLazyness значение true
296 Записывает в UMeshSculptToolBase::BrushProperties->bShowFlowRate значение true
297 Записывает в UMeshSculptToolBase::BrushProperties->bShowSpacing значение true
298 Записывает в UMeshSculptToolBase::BrushProperties->BrushFalloffAmount значение 0.66f
299 Записывает в UMeshSculptToolBase::BrushProperties->BrushSize.bToolSupportsPressureSensitivity значение true
300 Вызывает CalculateBrushRadius()
302 Записывает в SymmetryProperties значение NewObject<UMeshSymmetryProperties>(this)
303 Вызывает SymmetryProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
304 Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение false
305 Вызывает AddToolPropertySource(SymmetryProperties)
307 Записывает в PaintBrushOpProperties значение NewObject<UVertexColorPaintBrushOpProps>(this)
308 Вызывает RegisterBrushType((int32)EMeshVertexPaintBrushType::Paint, LOCTEXT("Paint", "Paint"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FVertexPaintBrushOp>(); }), PaintBrushOpProperties)
313 Записывает в EraseBrushOpProperties значение NewObject<UVertexColorPaintBrushOpProps>(this)
314 Вызывает RegisterSecondaryBrushType((int32)EMeshVertexPaintBrushType::Erase, LOCTEXT("Erase", "Erase"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FVertexPaintBrushOp>(); }), EraseBrushOpProperties)
318 Вызывает RegisterSecondaryBrushType((int32)EMeshVertexPaintBrushType::Soften, LOCTEXT("Soften", "Soften"), MakeUnique<TBasicMeshSculptBrushOpFactory<FVertexColorSoftenBrushOp>>(), NewObject<UVertexColorSoftenBrushOpProps>(this))
322 Вызывает RegisterSecondaryBrushType((int32)EMeshVertexPaintBrushType::Smooth, LOCTEXT("Smooth", "Smooth"), MakeUnique<TBasicMeshSculptBrushOpFactory<FVertexColorSmoothBrushOp>>(), NewObject<UVertexColorSmoothBrushOpProps>(this))
327 Вызывает RegisterStandardFalloffTypes()
330 Записывает в QuickActions значение NewObject<UMeshVertexPaintToolQuickActions>(this)
331 Вызывает QuickActions->Initialize(this)
333 Записывает в UtilityActions значение NewObject<UMeshVertexPaintToolUtilityActions>(this)
334 Вызывает UtilityActions->Initialize(this)
336 Вызывает AddToolPropertySource(FilterProperties)
337 Вызывает AddToolPropertySource(UMeshSculptToolBase::ViewProperties)
338 Вызывает AddToolPropertySource(QuickActions)
339 Вызывает AddToolPropertySource(UtilityActions)
340 Вызывает AddToolPropertySource(PolygroupLayerProperties)
342 Вызывает AddToolPropertySource(UMeshSculptToolBase::GizmoProperties)
343 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::GizmoProperties, false)
347 Вызывает BasicProperties->WatchProperty(BasicProperties->PrimaryBrushType, [this](EMeshVertexPaintBrushType NewType) { UpdateBrushType(NewType); })
351 Вызывает UMeshSculptToolBase::OnCompleteSetup()
353 Вызывает UpdateBrushType(BasicProperties->PrimaryBrushType)
354 Вызывает UpdateSecondaryBrushType(BasicProperties->SecondaryActionType)
355 Вызывает SetPrimaryFalloffType(EMeshSculptFalloffType::Smooth)
357 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
358 Вызывает MeshElementsDisplay->CreateInWorld(DynamicMeshComponent->GetWorld(), DynamicMeshComponent->GetComponentTransform())
359 Если (ensure(MeshElementsDisplay->Settings))
361   Записывает в MeshElementsDisplay->Settings->bShowColorSeams значение false
362   Вызывает MeshElementsDisplay->Settings->RestoreProperties(this, GetPropertyCacheIdentifier())
363   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
365 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { const UE::Geometry::FDynamicMesh3* const FullMesh = GetSculptMesh(); if (ShouldFilterTrianglesBySelection()) { // Arguably there should be a way to add a filter to the visualizer, but we've done it this way elsewhere... UE::Geometry::FDynamicSubmesh3 Submesh(FullMesh, SelectionTids.Array()); ProcessFunc(Submesh.GetSubmesh()); } else { ProcessFunc(*FullMesh); } })
379 Вызывает FilterProperties->WatchProperty(FilterProperties->bIsolateGeometrySelection, [this](bool) { DynamicMeshComponent->SetSecondaryBuffersVisibility(!ShouldFilterTrianglesBySelection()); MeshElementsDisplay->NotifyMeshChanged(); })
386 Объявляет — TArray<FName> TargetWeightMaps;
387 Вызывает UE::WeightMaps::FindVertexWeightMaps(UE::ToolTarget::GetMeshDescription(Target), TargetWeightMaps)
388 Перебор — for (FName Name : TargetWeightMaps)
390   Вызывает UtilityActions->WeightMapsList.Add(Name.ToString())
392 Если (UtilityActions->WeightMapsList.Num() > 0)
394   Записывает в UtilityActions->WeightMap значение FName(UtilityActions->WeightMapsList[0])
398 Записывает в this->SourceLOD значение UE::ToolTarget::GetTargetMeshDescriptionLOD(Target, this->bTargetSupportsLODs)
399 Если (bTargetSupportsLODs)
401   Записывает в this->AvailableLODs значение UE::ToolTarget::GetMeshDescriptionLODs(Target, bTargetSupportsLODs, false, true)
402   Вызывает this->AvailableLODs.Remove(SourceLOD)
404 Если (this->bTargetSupportsLODs && AvailableLODs.Num() > 0)
406   Цикл — for ( int32 k = 0; k < AvailableLODs.Num(); ++k)
408     Объявляет — EMeshLODIdentifier LOD = AvailableLODs[k];
409     Если (LOD != SourceLOD)
411       Если (LOD == EMeshLODIdentifier::HiResSource)
413         Вызывает UtilityActions->LODNamesList.Add(TEXT("HiRes"))
415       Иначе
417         Вызывает UtilityActions->LODNamesList.Add(FString::Printf(TEXT("LOD %d"), static_cast<int32>(LOD)))
422   Записывает в UtilityActions->CopyToLODName значение UtilityActions->LODNamesList[0]
427 Вызывает SetViewPropertiesEnabled(false)
428 Вызывает UpdateWireframeVisibility(false)
429 Вызывает UpdateFlatShadingSetting(true)
430 Вызывает UpdateVertexPaintMaterialMode()
433 Вызывает UpdateSubToolType(BasicProperties->SubToolType)
434 Вызывает OnChannelFilterModified()
436 Вызывает PrecomputeFuture.Wait()
437 Вызывает OctreeFuture.Wait()
438 Вызывает AABBTreeFuture.Wait()
439 Вызывает InitializeSymmetry.Wait()
442 Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение bMeshSymmetryIsValid
443 Записывает в bApplySymmetry значение bMeshSymmetryIsValid && SymmetryProperties->bEnableSymmetry
445 Вызывает SymmetryProperties->WatchProperty(SymmetryProperties->bEnableSymmetry, [this](bool bNewValue) { bApplySymmetry = bMeshSymmetryIsValid && bNewValue; })
```

<a id="sym-667239"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 194 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0302(int, int, int)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Возвращает false
```

<a id="sym-667240"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 199 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0402(int ElementIdx, int TriID)
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — []
199 Возвращает true
```

<a id="sym-667241"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 201 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0502(int ElementIdx, int TriID, float* FillVect)
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [this]
202 Объявляет — FVector4f CurValue = ActiveColorOverlay->GetElement(ElementIdx);
203 Записывает в FillVect[0] значение CurValue.X
203 Записывает в FillVect[1] значение CurValue.Y
203 Записывает в FillVect[2] значение CurValue.Z
203 Записывает в FillVect[3] значение CurValue.W
```

<a id="sym-667242"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 217 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0602(EMeshVertexPaintMaterialMode)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [this]
217 Вызывает UpdateVertexPaintMaterialMode()
```

<a id="sym-667243"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 222 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0702()
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [&]
223 Вызывает PrecomputeFilterData()
```

<a id="sym-667244"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 227 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0802()
```

Лямбда AST · строки 227–240

```
226 Захват лямбды — [&]
229 Если (Mesh->TriangleCount() > 100000)
231   Записывает в Octree.RootDimension значение Bounds.MaxDim() / 10.0
232   Вызывает Octree.SetMaxTreeDepth(4)
234 Иначе
236   Записывает в Octree.RootDimension значение Bounds.MaxDim()
237   Вызывает Octree.SetMaxTreeDepth(8)
239 Вызывает Octree.Initialize(Mesh)
```

<a id="sym-667245"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 243 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0902()
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [&]
244 Вызывает AABBTree.SetMesh(Mesh, true)
```

<a id="sym-667246"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 248 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0a02()
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [Mesh, this]
249 Вызывает TryToInitializeSymmetry()
```

<a id="sym-667247"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 271 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0b02(FName)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [&]
271 Вызывает OnSelectedGroupLayerChanged()
```

<a id="sym-667248"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 277 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0c02(EMeshVertexPaintInteractionType NewType)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — [this]
277 Вызывает UpdateSubToolType(NewType)
```

<a id="sym-667249"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 279 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0d02(const FModelingToolsColorChannelFilter&)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — [this]
279 Вызывает OnChannelFilterModified()
```

<a id="sym-667250"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 281 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0e02(EMeshVertexPaintSecondaryActionType NewType)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — [this]
281 Вызывает UpdateSecondaryBrushType(NewType)
```

<a id="sym-667251"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba0f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 283 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba0f02(const bool bEnabled)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [this]
283 Записывает в EraseBrushOpProperties->bIsStrengthPressureEnabled значение bEnabled
```

<a id="sym-667252"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba1002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 285 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba1002(const bool bEnabled)
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [this]
285 Записывает в PaintBrushOpProperties->bIsStrengthPressureEnabled значение bEnabled
```

<a id="sym-667253"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba1102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 309 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba1102()
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [this]
309 Возвращает MakeUnique<UE::Geometry::FVertexPaintBrushOp>()
```

<a id="sym-667254"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba1202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 315 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba1202()
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [this]
315 Возвращает MakeUnique<UE::Geometry::FVertexPaintBrushOp>()
```

<a id="sym-667255"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba1302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 348 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba1302(EMeshVertexPaintBrushType NewType)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this]
348 Вызывает UpdateBrushType(NewType)
```

<a id="sym-667256"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba1402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 366 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba1402(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 366–378

```
365 Захват лямбды — [this]
367 Объявляет — const UE::Geometry::FDynamicMesh3* const FullMesh = GetSculptMesh();
368 Если (ShouldFilterTrianglesBySelection())
371   Объявляет — UE::Geometry::FDynamicSubmesh3 Submesh(FullMesh, SelectionTids.Array());
372   Вызывает ProcessFunc(Submesh.GetSubmesh())
374 Иначе
376   Вызывает ProcessFunc(*FullMesh)
```

<a id="sym-667257"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba1502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 380 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba1502(bool)
```

Лямбда AST · строки 380–383

```
379 Захват лямбды — [this]
381 Вызывает DynamicMeshComponent->SetSecondaryBuffersVisibility(!ShouldFilterTrianglesBySelection())
382 Вызывает MeshElementsDisplay->NotifyMeshChanged()
```

<a id="sym-667258"></a>

## UMeshVertexPaintTool::Setup::__anone642e3ba1602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 446 · function

```
UMeshVertexPaintTool::Setup::__anone642e3ba1602(bool bNewValue)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this]
446 Записывает в bApplySymmetry значение bMeshSymmetryIsValid && bNewValue
```

<a id="sym-667259"></a>

## UMeshVertexPaintTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 449 · function

```
void UMeshVertexPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 449–486

```
451 Если (DynamicMeshComponent != nullptr)
453   Вызывает DynamicMeshComponent->OnMeshChanged.Remove(OnDynamicMeshComponentChangedHandle)
456 Если (ensure(MeshElementsDisplay->Settings))
458   Вызывает MeshElementsDisplay->Settings->SaveProperties(this, GetPropertyCacheIdentifier())
460 Вызывает MeshElementsDisplay->Disconnect()
462 Вызывает BasicProperties->SaveProperties(this)
463 Вызывает FilterProperties->SaveProperties(this)
464 Вызывает PolygroupLayerProperties->SaveProperties(this, GetPropertyCacheIdentifier())
465 Вызывает SymmetryProperties->SaveProperties(this, GetPropertyCacheIdentifier())
467 Если (PreviewMeshActor != nullptr)
469   Вызывает PreviewMeshActor->Destroy()
470   Записывает в PreviewMeshActor значение nullptr
473 Если (ShutdownType == EToolShutdownType::Accept)
476   Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
477   Объявляет — FDynamicMeshColorOverlay* ColorOverlay = GetActiveColorOverlay();
478   Перебор — for (int32 vid : Mesh->VertexIndicesItr())
480     Вызывает FSplitAttributeWelder::WeldSplitColors(vid, *ColorOverlay, static_cast<float>(FMathd::ZeroTolerance))
482   Вызывает Mesh->CompactInPlace()
485 Вызывает UMeshSculptToolBase::Shutdown(ShutdownType)
```

<a id="sym-667260"></a>

## UMeshVertexPaintTool::CommitResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 489 · function

```
void UMeshVertexPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

AST · строки 489–507

```
491 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("VertexPaintToolTransactionName", "Paint Vertex Colors"))
493 Ветка препроцессора — #if WITH_EDITOR
495   Объявляет — TOptional<UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture> SuppressCapture;
496   Если (CVarVertexPaintSuppressPostEditChangeCapture.GetValueOnGameThread())
498     Вызывает SuppressCapture.Emplace()
502 Вызывает Component->ProcessMesh([&](const FDynamicMesh3& CurMesh) { UE::ToolTarget::CommitDynamicMeshUpdate(Target, CurMesh, true); })
506 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667261"></a>

## UMeshVertexPaintTool::CommitResult::__anone642e3ba1702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 503 · function

```
UMeshVertexPaintTool::CommitResult::__anone642e3ba1702(const FDynamicMesh3& CurMesh)
```

Лямбда AST · строки 503–505

```
502 Захват лямбды — [&]
504 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, CurMesh, true)
```

<a id="sym-667262"></a>

## UMeshVertexPaintTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 510 · function

```
void UMeshVertexPaintTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn)
```

Выполняет присваивание GeometrySelection из SelectionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 510–513

```
512 Записывает в GeometrySelection значение SelectionIn
```

<a id="sym-667263"></a>

## UMeshVertexPaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 515 · function

```
void UMeshVertexPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 515–547

```
517 Вызывает UMeshSculptToolBase::RegisterActions(ActionSet)
519 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 500, TEXT("PickColorUnderCursor"), LOCTEXT("PickColorUnderCursor", "Pick Color"), LOCTEXT("PickColorUnderCursorTooltip", "Switch the Paint Color to the color currently under the cursor"), EModifierKey::Shift, EKeys::G, [this]() { bPendingPickColor = true; })
526 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 501, TEXT("PickEraseColorUnderCursor"), LOCTEXT("PickEraseColorUnderCursor", "Pick Erase Color"), LOCTEXT("PickEraseColorUnderCursorTooltip", "Switch the Erase Color to the color currently under the cursor"), EModifierKey::Control | EModifierKey::Shift, EKeys::G, [this]() { bPendingPickEraseColor = true; })
```

<a id="sym-667264"></a>

## UMeshVertexPaintTool::RegisterActions::__anone642e3ba1802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 524 · function

```
UMeshVertexPaintTool::RegisterActions::__anone642e3ba1802()
```

Лямбда AST · строки 524–524

```
524 Захват лямбды — [this]
524 Записывает в bPendingPickColor значение true
```

<a id="sym-667265"></a>

## UMeshVertexPaintTool::RegisterActions::__anone642e3ba1902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 531 · function

```
UMeshVertexPaintTool::RegisterActions::__anone642e3ba1902()
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — [this]
531 Записывает в bPendingPickEraseColor значение true
```

<a id="sym-667266"></a>

## UMeshVertexPaintTool::GetActiveBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 550 · function

```
TUniquePtr<FMeshSculptBrushOp> & UMeshVertexPaintTool::GetActiveBrushOp()
```

Границы Ctags · строки 550–560

```
552 Если (GetInEraseStroke())
554   Возвращает SecondaryBrushOp
556 Иначе
558   Возвращает PrimaryBrushOp
```

<a id="sym-667267"></a>

## UMeshVertexPaintTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 563 · function

```
void UMeshVertexPaintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление CalculateBrushRadius без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает CalculateBrushRadius()
```

<a id="sym-667268"></a>

## UMeshVertexPaintTool::IsInBrushSubMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 570 · function

```
bool UMeshVertexPaintTool::IsInBrushSubMode() const
```

AST · строки 570–576

```
572 Возвращает BasicProperties->SubToolType == EMeshVertexPaintInteractionType::Brush || BasicProperties->SubToolType == EMeshVertexPaintInteractionType::Fill || BasicProperties->SubToolType == EMeshVertexPaintInteractionType::GroupFill || BasicProperties->SubToolType == EMeshVertexPaintInteractionType::TriFill
```

<a id="sym-667269"></a>

## UMeshVertexPaintTool::OnBeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 579 · function

```
void UMeshVertexPaintTool::OnBeginStroke(const FRay & WorldRay)
```

AST · строки 579–652

```
581 Вызывает UpdateBrushPosition(WorldRay)
583 Если (PaintBrushOpProperties)
585   Записывает в PaintBrushOpProperties->Color значение BasicProperties->PaintColor
586   Записывает в PaintBrushOpProperties->BlendMode значение (EVertexColorPaintBrushOpBlendMode)(int32)BasicProperties->BlendMode
587   Записывает в PaintBrushOpProperties->bApplyFalloff значение (BasicProperties->SubToolType == EMeshVertexPaintInteractionType::Brush)
589 Если (EraseBrushOpProperties)
591   Записывает в EraseBrushOpProperties->Color значение BasicProperties->EraseColor
592   Записывает в EraseBrushOpProperties->BlendMode значение EVertexColorPaintBrushOpBlendMode::Lerp
593   Записывает в EraseBrushOpProperties->bApplyFalloff значение (BasicProperties->SubToolType == EMeshVertexPaintInteractionType::Brush)
596 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
597 Если (GetInSmoothingStroke() && BasicProperties->SecondaryActionType == EMeshVertexPaintSecondaryActionType::Smooth)
600   Вызывает UseBrushOp->PropertySet->SetStrength(0.01 + BasicProperties->SmoothStrength / 2.0)
602 Иначе
604   Вызывает UseBrushOp->PropertySet->SetStrength( FMathf::Pow(BasicProperties->Strength, 2.0f))
607 Вызывает UseBrushOp->PropertySet->SetFalloff(UMeshSculptToolBase::BrushProperties->BrushFalloffAmount)
610 Записывает в LastStamp.WorldFrame значение GetBrushFrameWorld()
611 Записывает в LastStamp.LocalFrame значение GetBrushFrameLocal()
612 Записывает в LastStamp.Radius значение GetCurrentBrushRadius()
613 Записывает в LastStamp.Falloff значение GetCurrentBrushFalloff()
614 Записывает в LastStamp.Direction значение GetInInvertStroke() ? -1.0 : 1.0
615 Записывает в LastStamp.Depth значение GetCurrentBrushDepth()
616 Записывает в LastStamp.Power значение GetActiveBrushStrength()
617 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
620 Если (bApplySymmetry)
622   Записывает в LastStamp.LocalFrame значение Symmetry->GetPositiveSideFrame(LastStamp.LocalFrame)
623   Записывает в LastStamp.WorldFrame значение LastStamp.LocalFrame
624   Вызывает LastStamp.WorldFrame.Transform(CurTargetTransform)
627 Объявляет — FSculptBrushOptions SculptOptions;
629 Записывает в SculptOptions.ConstantReferencePlane значение GetCurrentStrokeReferencePlane()
634 Если (GetInSmoothingStroke() == false && PaintBrushOpProperties->BlendMode == EVertexColorPaintBrushOpBlendMode::Mix)
636   Объявляет — FDynamicMeshColorOverlay* ColorOverlay = GetActiveColorOverlay();
637   Объявляет — int32 NumElements = StrokeAccumColorBuffer.Num();
638   Цикл — for (int32 k = 0; k < NumElements; ++k)
640     Записывает в StrokeAccumColorBuffer[k] значение FVector4f::Zero()
641     Записывает в StrokeInitialColorBuffer[k] значение ColorOverlay->IsElement(k) ? ColorOverlay->GetElement(k) : FVector4f::One()
645 Вызывает UseBrushOp->ConfigureOptions(SculptOptions)
646 Вызывает UseBrushOp->BeginStroke(GetSculptMesh(), LastStamp, VertexROI)
648 Вызывает AccumulatedTriangleROI.Reset()
651 Вызывает BeginChange()
```

<a id="sym-667270"></a>

## UMeshVertexPaintTool::OnEndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 654 · function

```
void UMeshVertexPaintTool::OnEndStroke()
```

AST · строки 654–660

```
656 Вызывает GetActiveBrushOp()->EndStroke(GetSculptMesh(), LastStamp, VertexROI)
659 Вызывает EndChange()
```

<a id="sym-667271"></a>

## UMeshVertexPaintTool::OnCancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 662 · function

```
void UMeshVertexPaintTool::OnCancelStroke()
```

AST · строки 662–666

```
664 Вызывает GetActiveBrushOp()->CancelStroke()
665 Вызывает ActiveChangeBuilder.Reset()
```

<a id="sym-667272"></a>

## UMeshVertexPaintTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 670 · function

```
void UMeshVertexPaintTool::UpdateROI(const FSculptBrushStamp & BrushStamp)
```

AST · строки 670–882

```
672 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_UpdateROI)
674 Объявляет — const FVector3d& BrushPos = BrushStamp.LocalFrame.Origin;
675 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
676 Объявляет — float RadiusSqr = GetCurrentBrushRadius() * GetCurrentBrushRadius();
677 Объявляет — FAxisAlignedBox3d BrushBox( BrushPos - GetCurrentBrushRadius() * FVector3d::One(), BrushPos + GetCurrentBrushRadius() * FVector3d::One());
681 Вызывает TriangleROI.Reset()
685 Объявляет — bool bShouldFilterTrianglesBySelection = ShouldFilterTrianglesBySelection();
691 Объявляет — int32 CenterTID = GetBrushTriangleID();
692 Если (bApplySymmetry || BrushProperties->Lazyness > 0)
694   Объявляет — double NearDistSqr;
695   Объявляет — IMeshSpatial::FQueryOptions QueryOptions;
696   Если (bShouldFilterTrianglesBySelection)
698     Записывает в QueryOptions.TriangleFilterF значение [this](int32 Tid) { return SelectionTids.Contains(Tid); }
700   Записывает в CenterTID значение AABBTree.FindNearestTriangle(BrushPos, NearDistSqr, QueryOptions)
703 Если (Mesh->IsTriangle(CenterTID))
705   Вызывает TriangleROI.Add(CenterTID)
708 Объявляет — FVector3d CenterNormal = Mesh->IsTriangle(CenterTID) ? TriNormals[CenterTID] : FVector3d::One();
710 Объявляет — bool bVolumetric = (FilterProperties->BrushAreaMode == EMeshVertexPaintBrushAreaType::Volumetric);
711 Объявляет — bool bUseAngleThreshold = (bVolumetric == false) && (FilterProperties->AngleThreshold < 180.0f);
712 Объявляет — double DotAngleThreshold = FMathd::Cos(FilterProperties->AngleThreshold * FMathd::DegToRad);
713 Объявляет — bool bStopAtUVSeams = FilterProperties->bUVSeams;
714 Объявляет — bool bStopAtNormalSeams = FilterProperties->bNormalSeams;
716 Объявляет — auto CheckEdgeCriteria = [&](int32 t1, int32 t2) -> bool { if (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold) { int32 eid = Mesh->FindEdgeFromTriPair(t1, t2); if (bStopAtUVSeams == false || UVSeamEdges[eid] == false) { if (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false) { return true; } } } return false; };
732 Если (bVolumetric)
734   Вызывает Octree.RangeQuery(BrushBox, [&](int TriIdx) { if (bShouldFilterTrianglesBySelection && !SelectionTids.Contains(TriIdx)) { return; } if ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr) { TriangleROI.Add(TriIdx); } })
746 Иначе
748   Если (Mesh->IsTriangle(CenterTID))
750     Объявляет — TArray<int32> StartROI;
751     Вызывает StartROI.Add(CenterTID)
752     Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { if (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2))) { return false; } if ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr) { return CheckEdgeCriteria(t1, t2); } return false; })
768 Объявляет — auto FillROI = [this, bShouldFilterTrianglesBySelection, CheckEdgeCriteria, Mesh](TSet<int32>& ResultROI) { TArray<int32> StartROI; for (int32 tid : ResultROI) { StartROI.Add(tid); } FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, ResultROI, &TempROIBuffer, [&](int t1, int t2) { if (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2))) { return false; } return CheckEdgeCriteria(t1, t2); }); };
786 Объявляет — auto GroupFillROI = [this, bShouldFilterTrianglesBySelection, CheckEdgeCriteria, Mesh](TSet<int>& ResultROI) { TArray<int32> StartROI; TSet<int32> FillGroups; for (int32 tid : ResultROI) { StartROI.Add(tid); FillGroups.Add(ActiveGroupSet->GetGroup(tid)); } FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, ResultROI, &TempROIBuffer, [&](int t1, int t2) { if (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2))) { return false; } return (FillGroups.Contains(ActiveGroupSet->GetGroup(t2))); }); };
806 Объявляет — auto PostProcessROI = [this, &FillROI, &GroupFillROI](TSet<int>& ResultROI) { if (BasicProperties->SubToolType == EMeshVertexPaintInteractionType::Fill) { FillROI(ResultROI); } else if (BasicProperties->SubToolType == EMeshVertexPaintInteractionType::GroupFill) { GroupFillROI(ResultROI); } // apply visibility filter if (FilterProperties->VisibilityFilter != EMeshVertexPaintVisibilityType::None) { TArray<int32> ResultBuffer; ApplyVisibilityFilter(ResultROI, TempROIBuffer, ResultBuffer); } };
825 Если (bApplySymmetry)
827   Вызывает TempVertexSet.Reset()
828   Перебор — for (int32 tid : TriangleROI)
830     Объявляет — FIndex3i Tri = Mesh->GetTriangle(tid);
831     Вызывает TempVertexSet.Add(Tri.A)
831     Вызывает TempVertexSet.Add(Tri.B)
831     Вызывает TempVertexSet.Add(Tri.C)
833   Вызывает VertexROI.SetNum(0, EAllowShrinking::No)
834   Вызывает BufferUtil::AppendElements(VertexROI, TempVertexSet)
837   Вызывает SymmetricVertexROI.Reset()
838   Вызывает Symmetry->GetMirrorVertexROI(VertexROI, SymmetricVertexROI, true)
839   Вызывает SymmetricTriangleROI.Reset()
841   Перебор — for (int32 VertexID : SymmetricVertexROI)
843     Если (Mesh->IsVertex(VertexID))
845       Вызывает Mesh->EnumerateVertexTriangles(VertexID, [&](int32 tid) { SymmetricTriangleROI.Add(tid); })
852   Вызывает PostProcessROI(SymmetricTriangleROI)
855   Вызывает SymmetricROITriangleBuffer.Reserve(SymmetricTriangleROI.Num())
856   Вызывает SymmetricROITriangleBuffer.SetNum(0, EAllowShrinking::No)
857   Перебор — for (int32 tid : SymmetricTriangleROI)
859     Вызывает SymmetricROITriangleBuffer.Add(tid)
863 Вызывает PostProcessROI(TriangleROI)
866 Вызывает TempVertexSet.Reset()
867 Перебор — for (int32 tid : TriangleROI)
869   Объявляет — FIndex3i Tri = Mesh->GetTriangle(tid);
870   Вызывает TempVertexSet.Add(Tri.A)
870   Вызывает TempVertexSet.Add(Tri.B)
870   Вызывает TempVertexSet.Add(Tri.C)
872 Вызывает VertexROI.SetNum(0, EAllowShrinking::No)
873 Вызывает BufferUtil::AppendElements(VertexROI, TempVertexSet)
876 Вызывает ROITriangleBuffer.Reserve(TriangleROI.Num())
877 Вызывает ROITriangleBuffer.SetNum(0, EAllowShrinking::No)
878 Перебор — for (int32 tid : TriangleROI)
880   Вызывает ROITriangleBuffer.Add(tid)
```

<a id="sym-667273"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba1a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 698 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba1a02(int32 Tid)
```

Лямбда AST · строки 698–698

```
698 Захват лямбды — [this]
698 Возвращает SelectionTids.Contains(Tid)
```

<a id="sym-667274"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba1b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 717 · function

```
bool UMeshVertexPaintTool::UpdateROI::__anone642e3ba1b02(int32 t1, int32 t2)
```

Лямбда AST · строки 717–730

```
716 Захват лямбды — [&]
718 Если (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold)
720   Объявляет — int32 eid = Mesh->FindEdgeFromTriPair(t1, t2);
721   Если (bStopAtUVSeams == false || UVSeamEdges[eid] == false)
723     Если (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false)
725       Возвращает true
729 Возвращает false
```

<a id="sym-667275"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba1c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 735 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba1c02(int TriIdx)
```

Лямбда AST · строки 735–744

```
735 Захват лямбды — [&]
736 Если (bShouldFilterTrianglesBySelection && !SelectionTids.Contains(TriIdx))
738   Завершает вызов без значения
740 Если ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr)
742   Вызывает TriangleROI.Add(TriIdx)
```

<a id="sym-667276"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba1d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 754 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba1d02(int t1, int t2)
```

Лямбда AST · строки 754–764

```
753 Захват лямбды — [&]
755 Если (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2)))
757   Возвращает false
759 Если ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr)
761   Возвращает CheckEdgeCriteria(t1, t2)
763 Возвращает false
```

<a id="sym-667277"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba1e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 769 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba1e02(TSet<int32>& ResultROI)
```

Лямбда AST · строки 769–784

```
768 Захват лямбды — [this, bShouldFilterTrianglesBySelection, CheckEdgeCriteria, Mesh]
770 Объявляет — TArray<int32> StartROI;
771 Перебор — for (int32 tid : ResultROI)
773   Вызывает StartROI.Add(tid)
775 Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, ResultROI, &TempROIBuffer, [&](int t1, int t2) { if (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2))) { return false; } return CheckEdgeCriteria(t1, t2); })
```

<a id="sym-667278"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba1e02::__anone642e3ba1f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 777 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba1e02::__anone642e3ba1f02(int t1, int t2)
```

Лямбда AST · строки 777–783

```
776 Захват лямбды — [&]
778 Если (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2)))
780   Возвращает false
782 Возвращает CheckEdgeCriteria(t1, t2)
```

<a id="sym-667279"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba2002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 787 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba2002(TSet<int>& ResultROI)
```

Лямбда AST · строки 787–804

```
786 Захват лямбды — [this, bShouldFilterTrianglesBySelection, CheckEdgeCriteria, Mesh]
788 Объявляет — TArray<int32> StartROI;
789 Объявляет — TSet<int32> FillGroups;
790 Перебор — for (int32 tid : ResultROI)
792   Вызывает StartROI.Add(tid)
793   Вызывает FillGroups.Add(ActiveGroupSet->GetGroup(tid))
795 Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, ResultROI, &TempROIBuffer, [&](int t1, int t2) { if (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2))) { return false; } return (FillGroups.Contains(ActiveGroupSet->GetGroup(t2))); })
```

<a id="sym-667280"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba2002::__anone642e3ba2102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 797 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba2002::__anone642e3ba2102(int t1, int t2)
```

Лямбда AST · строки 797–803

```
796 Захват лямбды — [&]
798 Если (bShouldFilterTrianglesBySelection && (!SelectionTids.Contains(t1) || !SelectionTids.Contains(t2)))
800   Возвращает false
802 Возвращает (FillGroups.Contains(ActiveGroupSet->GetGroup(t2)))
```

<a id="sym-667281"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba2202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 807 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba2202(TSet<int>& ResultROI)
```

Лямбда AST · строки 807–823

```
806 Захват лямбды — [this, &FillROI, &GroupFillROI]
808 Если (BasicProperties->SubToolType == EMeshVertexPaintInteractionType::Fill)
810   Вызывает FillROI(ResultROI)
812 Иначе
812   Если (BasicProperties->SubToolType == EMeshVertexPaintInteractionType::GroupFill)
814     Вызывает GroupFillROI(ResultROI)
818 Если (FilterProperties->VisibilityFilter != EMeshVertexPaintVisibilityType::None)
820   Объявляет — TArray<int32> ResultBuffer;
821   Вызывает ApplyVisibilityFilter(ResultROI, TempROIBuffer, ResultBuffer)
```

<a id="sym-667282"></a>

## UMeshVertexPaintTool::UpdateROI::__anone642e3ba2302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 846 · function

```
UMeshVertexPaintTool::UpdateROI::__anone642e3ba2302(int32 tid)
```

Лямбда AST · строки 846–848

```
845 Захват лямбды — [&]
847 Вызывает SymmetricTriangleROI.Add(tid)
```

<a id="sym-667283"></a>

## UMeshVertexPaintTool::UpdateStampPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 884 · function

```
bool UMeshVertexPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

AST · строки 884–933

```
886 Вызывает CalculateBrushRadius()
888 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
890 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
891 Выбор ветви — switch (TargetType)
893   Ветка ESculptBrushOpTargetType::SculptMesh
894   Ветка ESculptBrushOpTargetType::TargetMesh
895     Вызывает UpdateBrushPositionOnSculptMesh(WorldRay, true)
896     Выходит из ближайшего цикла или switch — break;
897   Ветка ESculptBrushOpTargetType::ActivePlane
898     Вызывает check(false)
899     Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
900     Выходит из ближайшего цикла или switch — break;
903 Если (UseBrushOp->GetAlignStampToView())
905   Вызывает AlignBrushToView()
908 Записывает в CurrentStamp значение LastStamp
909 Записывает в CurrentStamp.DeltaTime значение FMathd::Min((FDateTime::Now() - LastStamp.TimeStamp).GetTotalSeconds(), 1.0)
910 Записывает в CurrentStamp.WorldFrame значение GetBrushFrameWorld()
911 Записывает в CurrentStamp.Radius значение GetActiveBrushRadius()
912 Записывает в CurrentStamp.LocalFrame значение GetBrushFrameLocal()
913 Записывает в CurrentStamp.Power значение GetActiveBrushStrength()
916 Если (bApplySymmetry)
918   Записывает в CurrentStamp.LocalFrame значение Symmetry->GetPositiveSideFrame(CurrentStamp.LocalFrame)
919   Записывает в CurrentStamp.WorldFrame значение CurrentStamp.LocalFrame
920   Вызывает CurrentStamp.WorldFrame.Transform(CurTargetTransform)
923 Записывает в CurrentStamp.PrevLocalFrame значение LastStamp.LocalFrame
924 Записывает в CurrentStamp.PrevWorldFrame значение LastStamp.WorldFrame
926 Объявляет — FVector3d MoveDelta = CurrentStamp.LocalFrame.Origin - CurrentStamp.PrevLocalFrame.Origin;
927 Если (UseBrushOp->IgnoreZeroMovements() && MoveDelta.SquaredLength() < FMathd::ZeroTolerance)
929   Возвращает false
932 Возвращает true
```

<a id="sym-667284"></a>

## UMeshVertexPaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 936 · function

```
bool UMeshVertexPaintTool::ApplyStamp()
```

AST · строки 936–995

```
938 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_ApplyStamp)
940 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
943 Объявляет — FMeshVertexColorBrushOp* VertexColorBrushOp = (FMeshVertexColorBrushOp*)UseBrushOp.Get();
947 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_ApplyStamp_ElementROI)
948 Вызывает InitializeElementROIFromTriangleROI(ROITriangleBuffer, true)
951 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
953 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_ApplyStamp_ApplyStampToVertexColors)
954 Вызывает VertexColorBrushOp->ApplyStampToVertexColors(Mesh, GetActiveColorOverlay(), StrokeInitialColorBuffer, StrokeAccumColorBuffer, CurrentStamp, ROIElementBuffer, ROIColorBuffer)
959 Объявляет — bool bUpdated = SyncMeshWithColorBuffer(Mesh);
962 Если (bApplySymmetry)
966   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_ApplyStamp_ElementROI)
967   Вызывает InitializeElementROIFromTriangleROI(SymmetricROITriangleBuffer, true)
971   Объявляет — FFrame3d PosLocalFrame = CurrentStamp.LocalFrame;
972   Объявляет — FFrame3d PosWorldFrame = CurrentStamp.WorldFrame;
973   Записывает в CurrentStamp.LocalFrame.Origin значение Symmetry->GetMirroredPosition(CurrentStamp.LocalFrame.Origin)
974   Записывает в CurrentStamp.LocalFrame.Rotation значение Symmetry->GetMirroredOrientation(CurrentStamp.LocalFrame.Rotation)
975   Записывает в CurrentStamp.WorldFrame значение CurrentStamp.LocalFrame
976   Вызывает CurrentStamp.WorldFrame.Transform(CurTargetTransform)
979   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_ApplyStamp_ApplyStampToVertexColors)
980   Вызывает VertexColorBrushOp->ApplyStampToVertexColors(Mesh, GetActiveColorOverlay(), StrokeInitialColorBuffer, StrokeAccumColorBuffer, CurrentStamp, ROIElementBuffer, ROIColorBuffer)
986   Записывает в CurrentStamp.LocalFrame значение PosLocalFrame
987   Записывает в CurrentStamp.WorldFrame значение PosWorldFrame
989   Записывает в bUpdated значение SyncMeshWithColorBuffer(Mesh) || bUpdated
992 Записывает в LastStamp значение CurrentStamp
993 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
994 Возвращает bUpdated
```

<a id="sym-667285"></a>

## UMeshVertexPaintTool::SyncMeshWithColorBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1000 · function

```
bool UMeshVertexPaintTool::SyncMeshWithColorBuffer(FDynamicMesh3 * Mesh)
```

AST · строки 1000–1027

```
1002 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_SyncMeshWithColorBuffer)
1004 Объявляет — int NumModified = 0;
1005 Объявляет — const int32 NumElems = ROIElementBuffer.Num();
1007 Если (FDynamicMeshAttributeSet* AttributeSet = Mesh->Attributes())
1009   Если (FDynamicMeshColorOverlay* ColorAttrib = AttributeSet->PrimaryColors())
1011     Цикл — for (int32 k = 0; k < NumElems; ++k)
1014       Объявляет — int32 ElementID = ROIElementBuffer[k];
1015       Объявляет — FVector4f CurColor = ColorAttrib->GetElement(ElementID);
1016       Объявляет — FVector4f NewColor = ROIColorBuffer[k];
1017       Вызывает ApplyChannelFilter(CurColor, NewColor)
1018       Вызывает ActiveChangeBuilder->UpdateValue(ElementID, CurColor, NewColor)
1019       Вызывает ColorAttrib->SetElement(ElementID, NewColor)
1020       Операция — NumModified++
1026 Возвращает (NumModified > 0)
```

<a id="sym-667286"></a>

## UMeshVertexPaintTool::OnPolyLassoFinished

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1033 · function

```
void UMeshVertexPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

AST · строки 1033–1109

```
1036 Объявляет — TArray<FVector2D> Polyline = Lasso.Polyline;
1037 Объявляет — int32 N = Polyline.Num();
1038 Если (N < 2)
1040   Завершает вызов без значения
1046 Если (UPolyLassoMarqueeMechanic::ApproximateSelfClipPolyline(Polyline) == false)
1048   Объявляет — FVector2d StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
1049   Объявляет — FLine2d StartLine(Polyline[0], StartDirOut);
1050   Объявляет — FVector2d EndDirOut = UE::Geometry::Normalized(Polyline[N-1] - Polyline[N-2]);
1051   Объявляет — FLine2d EndLine(Polyline[N-1], EndDirOut);
1056   Объявляет — FPolygon2d Polygon(Polyline);
1057   Объявляет — float PerpSign = Polygon.IsClockwise() ? -1.0 : 1.0;
1059   Вызывает Polyline.Insert(StartLine.PointAt(10000.0f), 0)
1060   Вызывает Polyline.Insert(Polyline[0] + 1000 * PerpSign * UE::Geometry::PerpCW(StartDirOut), 0)
1062   Вызывает Polyline.Add(EndLine.PointAt(10000.0f))
1063   Вызывает Polyline.Add(Polyline.Last() + 1000 * PerpSign * UE::Geometry::PerpCW(EndDirOut))
1064   Объявляет — FVector2d StartPos = Polyline[0];
1065   Вызывает Polyline.Add(StartPos)
1068 Записывает в N значение Polyline.Num()
1071 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1072 Вызывает TempROIBuffer.SetNum(Mesh->MaxVertexID())
1073 Вызывает ParallelFor(Mesh->MaxVertexID(), [&](int32 vid) { if (Mesh->IsVertex(vid)) { FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(vid)); FVector2d PlanePos = (FVector2d)Lasso.GetProjectedPoint((FVector)WorldPos); double WindingSum = 0; FVector2d a = Polyline[0] - PlanePos, b = FVector2d::Zero(); for (int32 i = 1; i < N; ++i) { b = Polyline[i] - PlanePos; WindingSum += (double)FMathd::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y); a = b; } WindingSum /= FMathd::TwoPi; bool bInside = FMathd::Abs(WindingSum) > 0.3; TempROIBuffer[vid] = bInside ? 1 : 0; } else { TempROIBuffer[vid] = -1; } })
1099 Объявляет — FMeshVertexSelection VertexSelection(Mesh);
1100 Вызывает VertexSelection.SelectByVertexID([&](int32 vid) { return TempROIBuffer[vid] == 1; })
1101 Объявляет — FMeshFaceSelection FaceSelection(Mesh, VertexSelection, FilterProperties->MinTriVertCount);
1102 Если (FaceSelection.Num() == 0)
1104   Завершает вызов без значения
1107 Объявляет — FLinearColor SetColor = GetInEraseStroke() ? BasicProperties->EraseColor : BasicProperties->PaintColor;
1108 Вызывает SetTrianglesToVertexColor(FaceSelection.AsSet(), SetColor)
```

<a id="sym-667287"></a>

## UMeshVertexPaintTool::OnPolyLassoFinished::__anone642e3ba2402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1074 · function

```
UMeshVertexPaintTool::OnPolyLassoFinished::__anone642e3ba2402(int32 vid)
```

Лямбда AST · строки 1074–1096

```
1073 Захват лямбды — [&]
1075 Если (Mesh->IsVertex(vid))
1077   Объявляет — FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(vid));
1078   Объявляет — FVector2d PlanePos = (FVector2d)Lasso.GetProjectedPoint((FVector)WorldPos);
1080   Объявляет — double WindingSum = 0;
1081   Объявляет — FVector2d a = Polyline[0] - PlanePos, b = FVector2d::Zero();
1082   Цикл — for (int32 i = 1; i < N; ++i)
1084     Записывает в b значение Polyline[i] - PlanePos
1085     Обновляет WindingSum операцией += с (double)FMathd::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y)
1086     Записывает в a значение b
1088   Обновляет WindingSum операцией /= с FMathd::TwoPi
1089   Объявляет — bool bInside = FMathd::Abs(WindingSum) > 0.3;
1090   Записывает в TempROIBuffer[vid] значение bInside ? 1 : 0
1092 Иначе
1094   Записывает в TempROIBuffer[vid] значение -1
```

<a id="sym-667288"></a>

## UMeshVertexPaintTool::OnPolyLassoFinished::__anone642e3ba2502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1100 · function

```
UMeshVertexPaintTool::OnPolyLassoFinished::__anone642e3ba2502(int32 vid)
```

Лямбда AST · строки 1100–1100

```
1100 Захват лямбды — [&]
1100 Возвращает TempROIBuffer[vid] == 1
```

<a id="sym-667289"></a>

## UMeshVertexPaintTool::SetTrianglesToVertexColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1112 · function

```
void UMeshVertexPaintTool::SetTrianglesToVertexColor(const TSet<int32> & Triangles,const FLinearColor & ToColor)
```

AST · строки 1112–1120

```
1114 Вызывает TempROIBuffer.Reset()
1115 Перебор — for (int32 tid : Triangles)
1117   Вызывает TempROIBuffer.Add(tid)
1119 Вызывает SetTrianglesToVertexColor(TempROIBuffer, ToColor)
```

<a id="sym-667290"></a>

## UMeshVertexPaintTool::SetTrianglesToVertexColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1123 · function

```
void UMeshVertexPaintTool::SetTrianglesToVertexColor(const TArray<int32> & Triangles,const FLinearColor & ToColor)
```

AST · строки 1123–1155

```
1125 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1126 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = GetActiveColorOverlay();
1128 Объявляет — const TArray<int32>* UseTriangles = &Triangles;
1129 Объявляет — TArray<int32> VisibleTriangles;
1130 Если (HaveVisibilityFilter())
1132   Вызывает VisibleTriangles.Reserve(Triangles.Num())
1133   Вызывает ApplyVisibilityFilter(Triangles, VisibleTriangles)
1134   Записывает в UseTriangles значение &VisibleTriangles
1138 Вызывает InitializeElementROIFromTriangleROI(*UseTriangles, false)
1140 Если (ROIElementSet.Num() > 0)
1142   Вызывает BeginChange()
1143   Перебор — for (int32 ElementID : ROIElementSet)
1145     Объявляет — FVector4f CurColor = ColorOverlay->GetElement(ElementID);
1146     Объявляет — FVector4f NewColor = (FVector4f)ToColor;
1147     Вызывает ApplyChannelFilter(CurColor, NewColor)
1148     Вызывает ActiveChangeBuilder->UpdateValue(ElementID, CurColor, NewColor)
1149     Вызывает ColorOverlay->SetElement(ElementID, NewColor)
1151   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(*UseTriangles, EMeshRenderAttributeFlags::VertexColors)
1152   Вызывает GetToolManager()->PostInvalidation()
1153   Вызывает EndChange()
```

<a id="sym-667291"></a>

## UMeshVertexPaintTool::InitializeElementROIFromTriangleROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1159 · function

```
void UMeshVertexPaintTool::InitializeElementROIFromTriangleROI(const TArray<int32> & Triangles,bool bInitializeFlatBuffers)
```

AST · строки 1159–1216

```
1161 Вызывает ROIElementBuffer.Reset()
1162 Вызывает ROIColorBuffer.Reset()
1163 Вызывает ROIElementSet.Reset()
1165 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1166 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = GetActiveColorOverlay();
1168 Если (BasicProperties->bHardEdges)
1170   Перебор — for (int32 tid : Triangles)
1172     Если (ColorOverlay->IsSetTriangle(tid))
1174       Объявляет — FIndex3i TriElementIDs = ColorOverlay->GetTriangle(tid);
1175       Вызывает ROIElementSet.Add(TriElementIDs.A)
1176       Вызывает ROIElementSet.Add(TriElementIDs.B)
1177       Вызывает ROIElementSet.Add(TriElementIDs.C)
1181 Иначе
1185   Объявляет — TArray<int> TempElementIDs;
1186   Вызывает TempVertexSet.Reset()
1187   Перебор — for (int32 tid : Triangles)
1189     Объявляет — FIndex3i TriVertIDs = Mesh->GetTriangle(tid);
1190     Цикл — for (int32 j = 0; j < 3; ++j)
1192       Объявляет — int32 vid = TriVertIDs[j];
1193       Если (TempVertexSet.Contains(vid) == false)
1195         Вызывает TempVertexSet.Add(vid)
1196         Вызывает TempElementIDs.Reset()
1197         Вызывает ColorOverlay->GetVertexElements(vid, TempElementIDs)
1198         Перебор — for (int32 ElementID : TempElementIDs)
1200           Вызывает ROIElementSet.Add(ElementID)
1207 Если (bInitializeFlatBuffers)
1209   Записывает в ROIElementBuffer значение ROIElementSet.Array()
1210   Вызывает ROIColorBuffer.SetNum(ROIElementBuffer.Num())
1211   Цикл — for (int32 k = 0; k < ROIElementBuffer.Num(); ++k)
1213     Записывает в ROIColorBuffer[k] значение ColorOverlay->GetElement(ROIElementBuffer[k])
```

<a id="sym-667292"></a>

## UMeshVertexPaintTool::HaveVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1219 · function

```
bool UMeshVertexPaintTool::HaveVisibilityFilter() const
```

AST · строки 1219–1223

```
1221 Возвращает ShouldFilterTrianglesBySelection() || FilterProperties->VisibilityFilter != EMeshVertexPaintVisibilityType::None
```

<a id="sym-667293"></a>

## UMeshVertexPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1226 · function

```
void UMeshVertexPaintTool::ApplyVisibilityFilter(TSet<int32> & Triangles,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

AST · строки 1226–1243

```
1228 Вызывает ROIBuffer.SetNum(0, EAllowShrinking::No)
1229 Вызывает ROIBuffer.Reserve(Triangles.Num())
1230 Перебор — for (int32 tid : Triangles)
1232   Вызывает ROIBuffer.Add(tid)
1235 Вызывает OutputBuffer.Reset()
1236 Вызывает ApplyVisibilityFilter(TempROIBuffer, OutputBuffer)
1238 Вызывает Triangles.Reset()
1239 Перебор — for (int32 tid : OutputBuffer)
1241   Вызывает Triangles.Add(tid)
```

<a id="sym-667294"></a>

## UMeshVertexPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1245 · function

```
void UMeshVertexPaintTool::ApplyVisibilityFilter(const TArray<int32> & Triangles,TArray<int32> & VisibleTriangles)
```

AST · строки 1245–1296

```
1247 Если (!HaveVisibilityFilter())
1249   Записывает в VisibleTriangles значение Triangles
1250   Завершает вызов без значения
1253 Объявляет — FViewCameraState StateOut;
1254 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1255 Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition(StateOut.Position));
1257 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1259 Объявляет — int32 NumTriangles = Triangles.Num();
1260 Объявляет — bool bShouldFilterUnselected = ShouldFilterTrianglesBySelection();
1262 Вызывает VisibilityFilterBuffer.SetNum(NumTriangles, EAllowShrinking::No)
1263 Вызывает ParallelFor(NumTriangles, [&](int32 idx) { VisibilityFilterBuffer[idx] = true; if (bShouldFilterUnselected && !SelectionTids.Contains(idx)) { VisibilityFilterBuffer[idx] = false; return; } FVector3d Centroid = Mesh->GetTriCentroid(Triangles[idx]); FVector3d FaceNormal = Mesh->GetTriNormal(Triangles[idx]); if (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0) { VisibilityFilterBuffer[idx] = false; return; } if (FilterProperties->VisibilityFilter == EMeshVertexPaintVisibilityType::Unoccluded) { int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition))); if (HitTID != Triangles[idx]) { VisibilityFilterBuffer[idx] = false; } } })
1288 Вызывает VisibleTriangles.Reset()
1289 Цикл — for (int32 k = 0; k < NumTriangles; ++k)
1291   Если (VisibilityFilterBuffer[k])
1293     Вызывает VisibleTriangles.Add(Triangles[k])
```

<a id="sym-667295"></a>

## UMeshVertexPaintTool::ApplyVisibilityFilter::__anone642e3ba2602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1264 · function

```
UMeshVertexPaintTool::ApplyVisibilityFilter::__anone642e3ba2602(int32 idx)
```

Лямбда AST · строки 1264–1286

```
1263 Захват лямбды — [&]
1265 Записывает в VisibilityFilterBuffer[idx] значение true
1266 Если (bShouldFilterUnselected && !SelectionTids.Contains(idx))
1268   Записывает в VisibilityFilterBuffer[idx] значение false
1269   Завершает вызов без значения
1271 Объявляет — FVector3d Centroid = Mesh->GetTriCentroid(Triangles[idx]);
1272 Объявляет — FVector3d FaceNormal = Mesh->GetTriNormal(Triangles[idx]);
1273 Если (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0)
1275   Записывает в VisibilityFilterBuffer[idx] значение false
1276   Завершает вызов без значения
1278 Если (FilterProperties->VisibilityFilter == EMeshVertexPaintVisibilityType::Unoccluded)
1280   Объявляет — int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition)));
1281   Если (HitTID != Triangles[idx])
1283     Записывает в VisibilityFilterBuffer[idx] значение false
```

<a id="sym-667296"></a>

## UMeshVertexPaintTool::FindHitSculptMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1300 · function

```
int32 UMeshVertexPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1300–1336

```
1302 Если (!IsInBrushSubMode())
1304   Возвращает IndexConstants::InvalidID
1307 Объявляет — bool bShouldFilterUnselected = ShouldFilterTrianglesBySelection();
1308 Если (GetBrushCanHitBackFaces())
1310   Если (bShouldFilterUnselected)
1312     Возвращает Octree.FindNearestHitObject(LocalRay, [this](int32 Tid) { return SelectionTids.Contains(Tid); })
1314   Возвращает Octree.FindNearestHitObject(LocalRay)
1316 Иначе
1318   Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1320   Объявляет — FViewCameraState StateOut;
1321   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1322   Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
1323   Объявляет — int HitTID = Octree.FindNearestHitObject(LocalRay, [this, Mesh, &LocalEyePosition, bShouldFilterUnselected](int TriangleID) { if (bShouldFilterUnselected && !SelectionTids.Contains(TriangleID)) { return false; } FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid); return Normal.Dot((Centroid - LocalEyePosition)) < 0; });
1334   Возвращает HitTID
```

<a id="sym-667297"></a>

## UMeshVertexPaintTool::FindHitSculptMeshTriangleConst::__anone642e3ba2702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1312 · function

```
UMeshVertexPaintTool::FindHitSculptMeshTriangleConst::__anone642e3ba2702(int32 Tid)
```

Лямбда AST · строки 1312–1312

```
1312 Захват лямбды — [this]
1312 Возвращает SelectionTids.Contains(Tid)
```

<a id="sym-667298"></a>

## UMeshVertexPaintTool::FindHitSculptMeshTriangleConst::__anone642e3ba2802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1324 · function

```
UMeshVertexPaintTool::FindHitSculptMeshTriangleConst::__anone642e3ba2802(int TriangleID)
```

Лямбда AST · строки 1324–1333

```
1324 Захват лямбды — [this, Mesh, &LocalEyePosition, bShouldFilterUnselected]
1325 Если (bShouldFilterUnselected && !SelectionTids.Contains(TriangleID))
1327   Возвращает false
1329 Объявляет — FVector3d Normal, Centroid;
1330 Объявляет — double Area;
1331 Вызывает Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
1332 Возвращает Normal.Dot((Centroid - LocalEyePosition)) < 0
```

<a id="sym-667299"></a>

## UMeshVertexPaintTool::FindHitTargetMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1338 · function

```
int32 UMeshVertexPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1338–1342

```
1340 Вызывает check(false)
1341 Возвращает IndexConstants::InvalidID
```

<a id="sym-667300"></a>

## UMeshVertexPaintTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1346 · function

```
bool UMeshVertexPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

AST · строки 1346–1370

```
1348 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1350 Объявляет — bool bHit = false;
1351 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1352 Выбор ветви — switch (TargetType)
1354   Ветка ESculptBrushOpTargetType::SculptMesh
1355   Ветка ESculptBrushOpTargetType::TargetMesh
1356     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1357     Выходит из ближайшего цикла или switch — break;
1358   Ветка ESculptBrushOpTargetType::ActivePlane
1359     Вызывает check(false)
1360     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1361     Выходит из ближайшего цикла или switch — break;
1364 Если (bHit && UseBrushOp->GetAlignStampToView())
1366   Вызывает AlignBrushToView()
1369 Возвращает bHit
```

<a id="sym-667301"></a>

## UMeshVertexPaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1375 · function

```
bool UMeshVertexPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1375–1391

```
1377 Записывает в PendingStampType значение BasicProperties->PrimaryBrushType
1379 Если (ensure(InStroke() == false))
1381   Вызывает UpdateBrushPosition(DevicePos.WorldRay)
1384   Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1385   Вызывает UseBrushOp->PropertySet->SetStrength( FMathf::Pow(BasicProperties->Strength, 2.0f) )
1387   Вызывает UseBrushOp->PropertySet->SetFalloff(UMeshSculptToolBase::BrushProperties->BrushFalloffAmount)
1390 Возвращает true
```

<a id="sym-667302"></a>

## UMeshVertexPaintTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1393 · function

```
void UMeshVertexPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1393–1430

```
1395 Если (PolyLassoMechanic)
1398   Записывает в PolyLassoMechanic->LineColor значение GetInEraseStroke() ? FLinearColor::Red : FLinearColor::Green
1399   Вызывает PolyLassoMechanic->DrawHUD(Canvas, RenderAPI)
1403 Объявляет — float DPIScale = Canvas->GetDPIScale();
1404 Объявляет — UFont* UseFont = GEngine->GetSmallFont();
1405 Объявляет — FViewCameraState CamState = RenderAPI->GetCameraState();
1406 Объявляет — const FSceneView* SceneView = RenderAPI->GetSceneView();
1407 Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)CamState.Position));
1409 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1411 Если (FilterProperties->bShowHitColor)
1413   Объявляет — FRay3d LocalRay(LocalEyePosition, Normalized(HoverStamp.LocalFrame.Origin - LocalEyePosition));
1414   Объявляет — int CursorHitTID = ShouldFilterTrianglesBySelection() ? Octree.FindNearestHitObject(LocalRay, [this](int32 Tid) {return SelectionTids.Contains(Tid); }) : Octree.FindNearestHitObject(LocalRay);
1417   Если (Mesh->IsTriangle(CursorHitTID))
1419     Объявляет — FIntrRay3Triangle3d Intersection = TMeshQueries<FDynamicMesh3>::RayTriangleIntersection(*GetSculptMesh(), CursorHitTID, LocalRay);
1420     Объявляет — FVector3f BaryCoords = (FVector3f)Intersection.TriangleBaryCoords;
1421     Объявляет — FVector4f InterpColor;
1422     Вызывает GetActiveColorOverlay()->GetTriBaryInterpolate<float>(CursorHitTID, &BaryCoords.X, &InterpColor.X)
1423     Объявляет — FVector2D CursorPixelPos;
1424     Вызывает SceneView->WorldToPixel(HoverStamp.WorldFrame.Origin, CursorPixelPos)
1425     Объявляет — FString CursorString = FString::Printf(TEXT("%.3f %.3f %.3f %.3f"), InterpColor.X, InterpColor.Y, InterpColor.Z, InterpColor.W);
1426     Вызывает Canvas->DrawShadowedString(CursorPixelPos.X / (double)DPIScale, CursorPixelPos.Y / (double)DPIScale, *CursorString, UseFont, FLinearColor::White)
```

<a id="sym-667303"></a>

## UMeshVertexPaintTool::DrawHUD::__anone642e3ba2902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1415 · function

```
UMeshVertexPaintTool::DrawHUD::__anone642e3ba2902(int32 Tid)
```

Лямбда AST · строки 1415–1415

```
1415 Захват лямбды — [this]
1415 Возвращает SelectionTids.Contains(Tid)
```

<a id="sym-667304"></a>

## UMeshVertexPaintTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1432 · function

```
void UMeshVertexPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1432–1446

```
1434 Вызывает UMeshSculptToolBase::Render(RenderAPI)
1437 Если (bApplySymmetry)
1439   Объявляет — FToolDataVisualizer Visualizer;
1440   Вызывает Visualizer.BeginFrame(RenderAPI)
1441   Объявляет — FVector3d MirrorPoint = CurTargetTransform.TransformPosition( Symmetry->GetMirroredPosition(HoverStamp.LocalFrame.Origin));
1443   Вызывает Visualizer.DrawPoint(MirrorPoint, FLinearColor(1.0f, 0.1f, 0.1f, 1), 5.0f, false)
1444   Вызывает Visualizer.EndFrame()
```

<a id="sym-667305"></a>

## UMeshVertexPaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1448 · function

```
void UMeshVertexPaintTool::OnTick(float DeltaTime)
```

AST · строки 1448–1555

```
1450 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_OnTick)
1452 Вызывает UMeshSculptToolBase::OnTick(DeltaTime)
1453 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
1455 Объявляет — bool bIsLasso = (BasicProperties->SubToolType == EMeshVertexPaintInteractionType::PolyLasso);
1456 Вызывает PolyLassoMechanic->SetIsEnabled(bIsLasso)
1458 Вызывает ConfigureIndicator(FilterProperties->BrushAreaMode == EMeshVertexPaintBrushAreaType::Volumetric)
1459 Вызывает SetIndicatorVisibility(bIsLasso == false)
1461 Если (bHavePendingAction)
1463   Вызывает ApplyAction(PendingAction)
1464   Записывает в bHavePendingAction значение false
1465   Записывает в PendingAction значение EMeshVertexPaintToolActions::NoAction
1469 Если (bUndoUpdatePending)
1472   Вызывает WaitForPendingUndoRedoUpdate()
1475   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(AccumulatedTriangleROI, EMeshRenderAttributeFlags::VertexColors)
1476   Вызывает GetToolManager()->PostInvalidation()
1479   Записывает в bUndoUpdatePending значение false
1480   Завершает вызов без значения
1483 Если (bPendingPickColor || bPendingPickEraseColor )
1485   Объявляет — int32 HitTriangleID = GetBrushTriangleID();
1486   Если (HitTriangleID >= 0 && IsStampPending() == false )
1488     Если (GetSculptMesh()->IsTriangle(HitTriangleID))
1490       Если (bPendingPickColor || bPendingPickEraseColor)
1492         Если (const FDynamicMeshAttributeSet* AttributeSet = GetSculptMesh()->Attributes())
1494           Если (const FDynamicMeshColorOverlay* ColorAttrib = AttributeSet->PrimaryColors())
1496             Если (ColorAttrib->IsSetTriangle(HitTriangleID))
1498               Объявляет — FVector4f HitColor;
1500               Объявляет — FVector3f BaryCoords = (1.0f / 3.0f) * FVector3f::One();
1501               Вызывает ColorAttrib->GetTriBaryInterpolate<float>(HitTriangleID, &BaryCoords.X, &HitColor.X)
1502               Если (bPendingPickEraseColor)
1504                 Записывает в BasicProperties->EraseColor значение HitColor
1506               Иначе
1508                 Записывает в BasicProperties->PaintColor значение HitColor
1510               Вызывает NotifyOfPropertyChangeByTool(BasicProperties)
1517   Записывает в bPendingPickColor значение bPendingPickEraseColor = false
1520 Объявляет — auto ExecuteStampOperation = [this](int StampIndex, const FRay& StampRay) { TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_OnTick_InStroke); // update sculpt ROI UpdateROI(CurrentStamp); // append updated ROI to modified region (async) TFuture<void> AccumulateROI = Async(VertexPaintToolAsyncExecTarget, [&]() { AccumulatedTriangleROI.Append(TriangleROI); }); // apply the stamp bool bColorModified = ApplyStamp(); if (bColorModified) { TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_OnTick_UpdateComponent); DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors); GetToolManager()->PostInvalidation(); } // we don't really need to wait for these to happen to end Tick()... AccumulateROI.Wait(); };
1547 Если (IsInBrushSubMode())
1549   Вызывает ProcessPerTickStamps( [this](const FRay& StampRay) -> bool { return UpdateStampPosition(StampRay); }, ExecuteStampOperation)
```

<a id="sym-667306"></a>

## UMeshVertexPaintTool::OnTick::__anone642e3ba2a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1521 · function

```
UMeshVertexPaintTool::OnTick::__anone642e3ba2a02(int StampIndex, const FRay& StampRay)
```

Лямбда AST · строки 1521–1545

```
1520 Захват лямбды — [this]
1522 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_OnTick_InStroke)
1525 Вызывает UpdateROI(CurrentStamp)
1528 Объявляет — TFuture<void> AccumulateROI = Async(VertexPaintToolAsyncExecTarget, [&]() { AccumulatedTriangleROI.Append(TriangleROI); });
1534 Объявляет — bool bColorModified = ApplyStamp();
1536 Если (bColorModified)
1538   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshVPaint_OnTick_UpdateComponent)
1539   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors)
1540   Вызывает GetToolManager()->PostInvalidation()
1544 Вызывает AccumulateROI.Wait()
```

<a id="sym-667307"></a>

## UMeshVertexPaintTool::OnTick::__anone642e3ba2a02::__anone642e3ba2b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1529 · function

```
UMeshVertexPaintTool::OnTick::__anone642e3ba2a02::__anone642e3ba2b02()
```

Лямбда AST · строки 1529–1531

```
1528 Захват лямбды — [&]
1530 Вызывает AccumulatedTriangleROI.Append(TriangleROI)
```

<a id="sym-667308"></a>

## UMeshVertexPaintTool::OnTick::__anone642e3ba2c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1550 · function

```
bool UMeshVertexPaintTool::OnTick::__anone642e3ba2c02(const FRay& StampRay)
```

Лямбда AST · строки 1550–1552

```
1550 Захват лямбды — [this]
1551 Возвращает UpdateStampPosition(StampRay)
```

<a id="sym-667309"></a>

## UMeshVertexPaintTool::ApplyChannelFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1558 · function

```
void UMeshVertexPaintTool::ApplyChannelFilter(const FVector4f & CurColor,FVector4f & NewColor)
```

AST · строки 1558–1577

```
1560 Объявляет — const FModelingToolsColorChannelFilter& ChannelFilter = BasicProperties->ChannelFilter;
1561 Если (ChannelFilter.bRed == false)
1563   Записывает в NewColor.X значение CurColor.X
1565 Если (ChannelFilter.bGreen == false)
1567   Записывает в NewColor.Y значение CurColor.Y
1569 Если (ChannelFilter.bBlue == false)
1571   Записывает в NewColor.Z значение CurColor.Z
1573 Если (ChannelFilter.bAlpha == false)
1575   Записывает в NewColor.W значение CurColor.W
```

<a id="sym-667310"></a>

## UMeshVertexPaintTool::OnChannelFilterModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1579 · function

```
void UMeshVertexPaintTool::OnChannelFilterModified()
```

AST · строки 1579–1615

```
1581 Объявляет — FModelingToolsColorChannelFilter NewFilter = BasicProperties->ChannelFilter;
1584 Если (FilterProperties->MaterialMode == EMeshVertexPaintMaterialMode::OriginalMaterial)
1586   Записывает в NewFilter значение FModelingToolsColorChannelFilter()
1589 Если (NewFilter.bRed && NewFilter.bGreen && NewFilter.bBlue)
1591   Вызывает DynamicMeshComponent->ClearVertexColorRemappingFunction()
1593 Иначе
1593   Если (NewFilter.bRed || NewFilter.bBlue || NewFilter.bGreen)
1595     Вызывает DynamicMeshComponent->SetVertexColorRemappingFunction([Filter = NewFilter](FVector4f& Color) { Color.X = (Filter.bRed) ? Color.X : 0; Color.Y = (Filter.bGreen) ? Color.Y : 0; Color.Z = (Filter.bBlue) ? Color.Z : 0; })
1602   Иначе
1602     Если (NewFilter.bAlpha)
1604       Вызывает DynamicMeshComponent->SetVertexColorRemappingFunction([Filter = NewFilter](FVector4f& Color) { Color.X = Color.W; Color.Y = Color.W; Color.Z = Color.W; })
1611     Иначе
1613       Вызывает DynamicMeshComponent->ClearVertexColorRemappingFunction()
```

<a id="sym-667311"></a>

## UMeshVertexPaintTool::OnChannelFilterModified::__anone642e3ba2d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1596 · function

```
UMeshVertexPaintTool::OnChannelFilterModified::__anone642e3ba2d02(FVector4f& Color)
```

Лямбда AST · строки 1596–1600

```
1595 Захват лямбды — [Filter = NewFilter]
1597 Записывает в Color.X значение (Filter.bRed) ? Color.X : 0
1598 Записывает в Color.Y значение (Filter.bGreen) ? Color.Y : 0
1599 Записывает в Color.Z значение (Filter.bBlue) ? Color.Z : 0
```

<a id="sym-667312"></a>

## UMeshVertexPaintTool::OnChannelFilterModified::__anone642e3ba2e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1605 · function

```
UMeshVertexPaintTool::OnChannelFilterModified::__anone642e3ba2e02(FVector4f& Color)
```

Лямбда AST · строки 1605–1609

```
1604 Захват лямбды — [Filter = NewFilter]
1606 Записывает в Color.X значение Color.W
1607 Записывает в Color.Y значение Color.W
1608 Записывает в Color.Z значение Color.W
```

<a id="sym-667313"></a>

## UMeshVertexPaintTool::GetColorForGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1618 · function

```
FColor UMeshVertexPaintTool::GetColorForGroup(int32 GroupID)
```

Возвращает результат LinearColors::SelectFColor с аргументами GroupID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1618–1621

```
1620 Возвращает LinearColors::SelectFColor(GroupID)
```

<a id="sym-667314"></a>

## UMeshVertexPaintTool::UpdateVertexPaintMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1625 · function

```
void UMeshVertexPaintTool::UpdateVertexPaintMaterialMode()
```

AST · строки 1625–1644

```
1627 Если (FilterProperties->MaterialMode == EMeshVertexPaintMaterialMode::OriginalMaterial)
1629   Вызывает UpdateMaterialMode(EMeshEditingMaterialModes::ExistingMaterial)
1631 Иначе
1631   Если (FilterProperties->MaterialMode == EMeshVertexPaintMaterialMode::LitVertexColor)
1634     Вызывает UpdateMaterialMode(EMeshEditingMaterialModes::VertexColor)
1636   Иначе
1636     Если (FilterProperties->MaterialMode == EMeshVertexPaintMaterialMode::UnlitVertexColor && GEngine && GEngine->VertexColorViewModeMaterial_ColorOnly)
1639       Вызывает UpdateMaterialMode(EMeshEditingMaterialModes::ExistingMaterial)
1640       Вызывает GetSculptMeshComponent()->SetOverrideRenderMaterial(GEngine->VertexColorViewModeMaterial_ColorOnly)
1643 Вызывает OnChannelFilterModified()
```

<a id="sym-667315"></a>

## UMeshVertexPaintTool::FloodFillColorAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1648 · function

```
void UMeshVertexPaintTool::FloodFillColorAction(FLinearColor Color)
```

AST · строки 1648–1659

```
1650 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1651 Вызывает TempROIBuffer.Reset()
1652 Вызывает TempROIBuffer.Reserve(Mesh->TriangleCount())
1653 Перебор — for (int32 tid : Mesh->TriangleIndicesItr())
1655   Вызывает TempROIBuffer.Add(tid)
1658 Вызывает SetTrianglesToVertexColor(TempROIBuffer, Color)
```

<a id="sym-667316"></a>

## UMeshVertexPaintTool::ApplyCurrentUtilityAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1662 · function

```
void UMeshVertexPaintTool::ApplyCurrentUtilityAction()
```

AST · строки 1662–1691

```
1664 Выбор ветви — switch (UtilityActions->Operation)
1666   Ветка EMeshVertexPaintToolUtilityOperations::BlendAllSeams
1667     Вызывает BlendAllSeams()
1668     Завершает вызов без значения
1669   Ветка EMeshVertexPaintToolUtilityOperations::FillChannels
1670     Вызывает FillChannels()
1671     Завершает вызов без значения
1672   Ветка EMeshVertexPaintToolUtilityOperations::InvertChannels
1673     Вызывает InvertChannels()
1674     Завершает вызов без значения
1675   Ветка EMeshVertexPaintToolUtilityOperations::CopyChannelToChannel
1676     Вызывает CopyChannelToChannel()
1677     Завершает вызов без значения
1678   Ветка EMeshVertexPaintToolUtilityOperations::SwapChannels
1679     Вызывает SwapChannels()
1680     Завершает вызов без значения
1681   Ветка EMeshVertexPaintToolUtilityOperations::CopyFromWeightMap
1682     Вызывает CopyFromWeightMap()
1683     Завершает вызов без значения
1684   Ветка EMeshVertexPaintToolUtilityOperations::CopyToOtherLODs
1685     Вызывает CopyToOtherLODs()
1686     Завершает вызов без значения
1687   Ветка EMeshVertexPaintToolUtilityOperations::CopyToSingleLOD
1688     Вызывает CopyToSpecificLOD()
1689     Завершает вызов без значения
```

<a id="sym-667317"></a>

## UMeshVertexPaintTool::BlendAllSeams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1695 · function

```
void UMeshVertexPaintTool::BlendAllSeams()
```

AST · строки 1695–1726

```
1697 Вызывает BeginChange()
1699 Объявляет — TArray<int32> TempElementIDs;
1700 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1701 Объявляет — FDynamicMeshColorOverlay* VertexColors = GetActiveColorOverlay();
1702 Перебор — for (int32 VertexID : Mesh->VertexIndicesItr())
1704   Вызывает TempElementIDs.Reset()
1705   Вызывает VertexColors->GetVertexElements(VertexID, TempElementIDs)
1706   Если (TempElementIDs.Num() > 1)
1708     Объявляет — FVector4f SumColor = FVector4f::Zero();
1709     Перебор — for (int32 ElementID : TempElementIDs)
1711       Обновляет SumColor операцией += с VertexColors->GetElement(ElementID)
1713     Обновляет SumColor операцией /= с (double)TempElementIDs.Num()
1714     Перебор — for (int32 ElementID : TempElementIDs)
1716       Вызывает ActiveChangeBuilder->UpdateValue(ElementID, VertexColors->GetElement(ElementID), SumColor)
1717       Вызывает VertexColors->SetElement(ElementID, SumColor)
1722 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1723 Вызывает GetToolManager()->PostInvalidation()
1725 Вызывает EndChange()
```

<a id="sym-667318"></a>

## UMeshVertexPaintTool::FillChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1728 · function

```
void UMeshVertexPaintTool::FillChannels()
```

AST · строки 1728–1754

```
1730 Объявляет — float FillValue = UtilityActions->SourceValue;
1731 Объявляет — FIndex4i Targets = UtilityActions->TargetChannels.AsFlags();
1732 Если (Targets == FIndex4i::Zero())
1734   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoChannelsSelectedMessage", "At least one Target Channel must be selected"), EToolMessageLevel::UserError)
1736   Завершает вызов без значения
1739 Вызывает BeginChange()
1740 Объявляет — FDynamicMeshColorOverlay* VertexColors = GetActiveColorOverlay();
1741 Перебор — for (int32 ElementID : VertexColors->ElementIndicesItr())
1743   Объявляет — FVector4f CurColor = VertexColors->GetElement(ElementID);
1744   Объявляет — FVector4f NewColor( Targets[0] ? FillValue : CurColor.X, Targets[1] ? FillValue : CurColor.Y, Targets[2] ? FillValue : CurColor.Z, Targets[3] ? FillValue : CurColor.W);
1747   Вызывает ActiveChangeBuilder->UpdateValue(ElementID, CurColor, NewColor)
1748   Вызывает VertexColors->SetElement(ElementID, NewColor)
1751 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1752 Вызывает GetToolManager()->PostInvalidation()
1753 Вызывает EndChange()
```

<a id="sym-667319"></a>

## UMeshVertexPaintTool::InvertChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1756 · function

```
void UMeshVertexPaintTool::InvertChannels()
```

AST · строки 1756–1783

```
1758 Объявляет — FIndex4i Targets = UtilityActions->TargetChannels.AsFlags();
1759 Если (Targets == FIndex4i::Zero())
1761   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoChannelsSelectedMessage", "At least one Target Channel must be selected"), EToolMessageLevel::UserError)
1763   Завершает вызов без значения
1766 Вызывает BeginChange()
1767 Объявляет — FDynamicMeshColorOverlay* VertexColors = GetActiveColorOverlay();
1768 Перебор — for (int32 ElementID : VertexColors->ElementIndicesItr())
1770   Объявляет — FVector4f CurColor = VertexColors->GetElement(ElementID);
1771   Объявляет — FVector4f NewColor( Targets[0] ? FMathf::Clamp(1.0f-CurColor.X,0,1.0f) : CurColor.X, Targets[1] ? FMathf::Clamp(1.0f-CurColor.Y,0,1.0f) : CurColor.Y, Targets[2] ? FMathf::Clamp(1.0f-CurColor.Z,0,1.0f) : CurColor.Z, Targets[3] ? FMathf::Clamp(1.0f-CurColor.W,0,1.0f) : CurColor.W);
1776   Вызывает ActiveChangeBuilder->UpdateValue(ElementID, CurColor, NewColor)
1777   Вызывает VertexColors->SetElement(ElementID, NewColor)
1780 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1781 Вызывает GetToolManager()->PostInvalidation()
1782 Вызывает EndChange()
```

<a id="sym-667320"></a>

## UMeshVertexPaintTool::CopyChannelToChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1786 · function

```
void UMeshVertexPaintTool::CopyChannelToChannel()
```

AST · строки 1786–1821

```
1788 Объявляет — int32 SourceChannelIndex = VectorUtil::Clamp(static_cast<int32>(UtilityActions->SourceChannel), 0, 3);
1789 Объявляет — FIndex4i Targets = UtilityActions->TargetChannels.AsFlags();
1790 Записывает в Targets[SourceChannelIndex] значение 0
1791 Если (Targets == FIndex4i::Zero())
1793   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoChannelsSelectedMessage", "At least one Target Channel must be selected"), EToolMessageLevel::UserError)
1795   Завершает вызов без значения
1798 Вызывает BeginChange()
1800 Объявляет — FDynamicMeshColorOverlay* VertexColors = GetActiveColorOverlay();
1801 Перебор — for (int32 ElementID : VertexColors->ElementIndicesItr())
1803   Объявляет — FVector4f CurColor = VertexColors->GetElement(ElementID);
1804   Объявляет — FVector4f NewColor = CurColor;
1805   Объявляет — float SourceValue = CurColor[SourceChannelIndex];
1806   Цикл — for (int32 j = 0; j < 4; ++j)
1808     Если (Targets[j] != 0)
1810       Записывает в NewColor[j] значение SourceValue
1813   Вызывает ActiveChangeBuilder->UpdateValue(ElementID, CurColor, NewColor)
1814   Вызывает VertexColors->SetElement(ElementID, NewColor)
1817 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1818 Вызывает GetToolManager()->PostInvalidation()
1820 Вызывает EndChange()
```

<a id="sym-667321"></a>

## UMeshVertexPaintTool::SwapChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1823 · function

```
void UMeshVertexPaintTool::SwapChannels()
```

AST · строки 1823–1850

```
1825 Объявляет — int32 SourceChannelIndex = VectorUtil::Clamp(static_cast<int32>(UtilityActions->SourceChannel), 0, 3);
1826 Объявляет — int32 DestChannelIndex = VectorUtil::Clamp(static_cast<int32>(UtilityActions->TargetChannel), 0, 3);
1827 Если (SourceChannelIndex == DestChannelIndex)
1829   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("SameSourceDestMessage", "Source and Destination must be different Channels"), EToolMessageLevel::UserError)
1831   Завершает вызов без значения
1834 Вызывает BeginChange()
1836 Объявляет — FDynamicMeshColorOverlay* VertexColors = GetActiveColorOverlay();
1837 Перебор — for (int32 ElementID : VertexColors->ElementIndicesItr())
1839   Объявляет — FVector4f CurColor = VertexColors->GetElement(ElementID);
1840   Объявляет — FVector4f NewColor = CurColor;
1841   Вызывает Swap(NewColor[SourceChannelIndex], NewColor[DestChannelIndex])
1842   Вызывает ActiveChangeBuilder->UpdateValue(ElementID, CurColor, NewColor)
1843   Вызывает VertexColors->SetElement(ElementID, NewColor)
1846 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1847 Вызывает GetToolManager()->PostInvalidation()
1849 Вызывает EndChange()
```

<a id="sym-667322"></a>

## UMeshVertexPaintTool::CopyFromWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1854 · function

```
void UMeshVertexPaintTool::CopyFromWeightMap()
```

AST · строки 1854–1896

```
1856 Объявляет — FIndex4i Targets = UtilityActions->TargetChannels.AsFlags();
1857 Если (Targets == FIndex4i::Zero())
1859   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoChannelsSelectedMessage", "At least one Target Channel must be selected"), EToolMessageLevel::UserError)
1861   Завершает вызов без значения
1864 Объявляет — FIndexedWeightMap1f WeightMap;
1865 Объявляет — bool bFound = UE::WeightMaps::GetVertexWeightMap(UE::ToolTarget::GetMeshDescription(Target), UtilityActions->WeightMap, WeightMap, 1.0f);
1868 Если (!bFound)
1870   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoWeightMapMessage", "Selected Weight Map could not be found on the Target Mesh"), EToolMessageLevel::UserError)
1872   Завершает вызов без значения
1877 Вызывает BeginChange()
1878 Объявляет — FDynamicMeshColorOverlay* VertexColors = GetActiveColorOverlay();
1879 Перебор — for (int32 ElementID : VertexColors->ElementIndicesItr())
1881   Объявляет — int32 ParentVertex = VertexColors->GetParentVertex(ElementID);
1882   Объявляет — float Value = WeightMap.GetValue(ParentVertex);
1883   Записывает в Value значение FMathf::Clamp(Value, 0.0f, 1.0f)
1885   Объявляет — FVector4f CurColor = VertexColors->GetElement(ElementID);
1886   Объявляет — FVector4f NewColor( Targets[0] ? Value : CurColor.X, Targets[1] ? Value : CurColor.Y, Targets[2] ? Value : CurColor.Z, Targets[3] ? Value : CurColor.W);
1889   Вызывает ActiveChangeBuilder->UpdateValue(ElementID, CurColor, NewColor)
1890   Вызывает VertexColors->SetElement(ElementID, NewColor)
1893 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1894 Вызывает GetToolManager()->PostInvalidation()
1895 Вызывает EndChange()
```

<a id="sym-667323"></a>

## UELocal::CopyVertexColorsToLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1903 · function

```
void UELocal::CopyVertexColorsToLOD(const FDynamicMesh3 & FromMesh,const FDynamicMeshColorOverlay & FromColors,const FDynamicMeshAABBTree3 & Spatial,FDynamicMesh3 & ToMesh,const FVector4f & FallbackColor)
```

AST · строки 1903–1956

```
1910 Если (ToMesh.HasAttributes() == false)
1912   Вызывает ToMesh.EnableAttributes()
1914 Если (ToMesh.Attributes()->HasPrimaryColors() == false)
1916   Вызывает ToMesh.Attributes()->EnablePrimaryColors()
1918 Объявляет — FDynamicMeshColorOverlay& ToColors = *ToMesh.Attributes()->PrimaryColors();
1919 Вызывает ToColors.ClearElements()
1924 Объявляет — TArray<FVector4f> VertexColors;
1925 Вызывает VertexColors.SetNum(ToMesh.MaxVertexID())
1926 Перебор — for (int32 vid : ToMesh.VertexIndicesItr())
1928   Объявляет — FVector3d ToPos = ToMesh.GetVertex(vid);
1929   Объявляет — double NearDistSqr;
1930   Объявляет — int32 NearestTri = Spatial.FindNearestTriangle(ToPos, NearDistSqr);
1931   Если (FromColors.IsSetTriangle(NearestTri) == false)
1933     Записывает в VertexColors[vid] значение FallbackColor
1934     Выходит из ближайшего цикла или switch — break;
1937   Объявляет — FDistPoint3Triangle3d Dist = TMeshQueries<FDynamicMesh3>::TriangleDistance(FromMesh, NearestTri, ToPos);
1938   Объявляет — FVector3f BaryCoords = (FVector3f)Dist.TriangleBaryCoords;
1939   Объявляет — FVector4f InterpColor;
1940   Вызывает FromColors.GetTriBaryInterpolate<float>(NearestTri, &BaryCoords.X, &InterpColor.X)
1941   Записывает в VertexColors[vid] значение InterpColor
1944 Объявляет — TArray<int32> VertToElemMap;
1945 Вызывает VertToElemMap.SetNum(VertexColors.Num())
1946 Перебор — for (int32 vid : ToMesh.VertexIndicesItr())
1948   Записывает в VertToElemMap[vid] значение ToColors.AppendElement(VertexColors[vid])
1950 Перебор — for (int32 tid : ToMesh.TriangleIndicesItr())
1952   Объявляет — FIndex3i TriVerts = ToMesh.GetTriangle(tid);
1953   Вызывает ToColors.SetTriangle(tid, FIndex3i( VertToElemMap[TriVerts.A], VertToElemMap[TriVerts.B], VertToElemMap[TriVerts.C]))
```

<a id="sym-667324"></a>

## UELocal::GetMeshDescriptionLODWithCopiedVertexColors

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1958 · function

```
void UELocal::GetMeshDescriptionLODWithCopiedVertexColors(UToolTarget * Target,EMeshLODIdentifier CopyToLOD,FDynamicMesh3 & SourceMesh,FDynamicMeshColorOverlay & ColorOverlay,FDynamicMeshAABBTree3 & SourceMeshSpatial,FVector4f DefaultColor,FMeshDescription & UpdatedMeshDescriptionOut)
```

AST · строки 1958–1976

```
1964 Записывает в UpdatedMeshDescriptionOut значение UE::ToolTarget::GetMeshDescriptionCopy(Target, FGetMeshParameters(true, CopyToLOD))
1966 Объявляет — FDynamicMesh3 LODMesh;
1967 Объявляет — FMeshDescriptionToDynamicMesh Converter1;
1968 Записывает в Converter1.bTransformVertexColorsLinearToSRGB значение true
1969 Вызывает Converter1.Convert(&UpdatedMeshDescriptionOut, LODMesh)
1971 Вызывает UELocal::CopyVertexColorsToLOD(SourceMesh, ColorOverlay, SourceMeshSpatial, LODMesh, DefaultColor)
1973 Объявляет — FDynamicMeshToMeshDescription Converter2;
1974 Записывает в Converter2.ConversionOptions.bTransformVtxColorsSRGBToLinear значение true
1975 Вызывает Converter2.UpdateVertexColors(&LODMesh, UpdatedMeshDescriptionOut)
```

<a id="sym-667325"></a>

## UMeshVertexPaintTool::CopyToOtherLODs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 1983 · function

```
void UMeshVertexPaintTool::CopyToOtherLODs()
```

AST · строки 1983–2024

```
1986 Если (bTargetSupportsLODs == false)
1988   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoLODsErrorMessage", "Target Mesh does not support LODs"), EToolMessageLevel::UserError)
1990   Завершает вызов без значения
1992 Объявляет — TArray<EMeshLODIdentifier> CopyToLODs = AvailableLODs;
1993 Если (UtilityActions->bCopyToHiRes == false)
1995   Вызывает CopyToLODs.Remove(EMeshLODIdentifier::HiResSource)
1997 Если (CopyToLODs.Num() == 0)
1999   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoLODsToCopyToMessage", "Target Mesh does not have any other editable LODs"), EToolMessageLevel::UserError)
2001   Завершает вызов без значения
2004 Объявляет — FDynamicMesh3* SourceMesh = GetSculptMesh();
2005 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = GetActiveColorOverlay();
2006 Объявляет — FDynamicMeshAABBTree3 SourceMeshSpatial(SourceMesh, true);
2008 Объявляет — TArray<FMeshDescription> LODMeshDescriptions;
2009 Вызывает LODMeshDescriptions.SetNum(CopyToLODs.Num())
2010 Цикл — for (int32 k = 0; k < CopyToLODs.Num(); ++k)
2012   Объявляет — EMeshLODIdentifier LOD = CopyToLODs[k];
2013   Вызывает UELocal::GetMeshDescriptionLODWithCopiedVertexColors(Target, LOD, *SourceMesh, *ColorOverlay, SourceMeshSpatial, (FVector4f)BasicProperties->PaintColor, LODMeshDescriptions[k])
2017 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CopyToOtherLODs", "Copy Vertex Colors To LODs"))
2018 Цикл — for (int32 k = 0; k < CopyToLODs.Num(); ++k)
2020   Объявляет — EMeshLODIdentifier LOD = CopyToLODs[k];
2021   Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Target, &LODMeshDescriptions[k], nullptr /*no material set changes*/, FCommitMeshParameters(true, LOD))
2023 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667326"></a>

## UMeshVertexPaintTool::CopyToSpecificLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2027 · function

```
void UMeshVertexPaintTool::CopyToSpecificLOD()
```

AST · строки 2027–2057

```
2030 Если (bTargetSupportsLODs == false)
2032   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoLODsErrorMessage", "Target Mesh does not support LODs"), EToolMessageLevel::UserError)
2034   Завершает вызов без значения
2037 Объявляет — int32 Index = UtilityActions->LODNamesList.IndexOfByKey(UtilityActions->CopyToLODName);
2038 Если (Index == INDEX_NONE)
2040   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("MissingLODMessage", "Could not find selected LOD on Target Mesh"), EToolMessageLevel::UserError)
2042   Завершает вызов без значения
2045 Объявляет — FDynamicMesh3* SourceMesh = GetSculptMesh();
2046 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = GetActiveColorOverlay();
2047 Объявляет — FDynamicMeshAABBTree3 SourceMeshSpatial(SourceMesh, true);
2049 Объявляет — FMeshDescription LODMeshDescription;
2050 Объявляет — EMeshLODIdentifier LOD = AvailableLODs[Index];
2051 Вызывает UELocal::GetMeshDescriptionLODWithCopiedVertexColors(Target, LOD, *SourceMesh, *ColorOverlay, SourceMeshSpatial, (FVector4f)BasicProperties->PaintColor, LODMeshDescription)
2054 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CopyToSpecificLOD", "Copy Vertex Colors To LOD"))
2055 Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Target, &LODMeshDescription, nullptr /*no material set changes*/, FCommitMeshParameters(true, LOD))
2056 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667327"></a>

## UMeshVertexPaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2064 · function

```
void UMeshVertexPaintTool::BeginChange()
```

AST · строки 2064–2071

```
2066 Вызывает check(ActiveChangeBuilder == nullptr)
2068 Записывает в ActiveChangeBuilder значение MakeUnique<TIndexedValuesChangeBuilder<FVector4f, FMeshVertexColorPaintChange>>()
2069 Вызывает ActiveChangeBuilder->BeginNewChange()
2070 Вызывает LongTransactions.Open(LOCTEXT("VertexPaintChange", "Paint Stroke"), GetToolManager())
```

<a id="sym-667328"></a>

## UMeshVertexPaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2074 · function

```
void UMeshVertexPaintTool::EndChange()
```

AST · строки 2074–2101

```
2076 Вызывает check(ActiveChangeBuilder)
2078 Объявляет — TUniquePtr<FMeshVertexColorPaintChange> EditResult = ActiveChangeBuilder->ExtractResult();
2079 Записывает в ActiveChangeBuilder значение nullptr
2081 Записывает в EditResult->ApplyFunction значение [](UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<FVector4f>& Values) { UMeshVertexPaintTool* Tool = CastChecked<UMeshVertexPaintTool>(Object); Tool->ExternalUpdateValues(Indices, Values); }
2086 Записывает в EditResult->RevertFunction значение [](UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<FVector4f>& Values) { UMeshVertexPaintTool* Tool = CastChecked<UMeshVertexPaintTool>(Object); Tool->ExternalUpdateValues(Indices, Values); }
2092 Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshVertexColorPaintChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshVertexColorPaintChange>>();
2093 Записывает в NewChange->WrappedChange значение MoveTemp(EditResult)
2094 Записывает в NewChange->BeforeModify значение [this](bool bRevert) { this->WaitForPendingUndoRedoUpdate(); }
2099 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(NewChange), LOCTEXT("VertexPaintChange", "Paint Stroke"))
2100 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-667329"></a>

## UMeshVertexPaintTool::EndChange::__anone642e3ba2f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2082 · function

```
UMeshVertexPaintTool::EndChange::__anone642e3ba2f02(UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<FVector4f>& Values)
```

Лямбда AST · строки 2082–2085

```
2081 Захват лямбды — []
2083 Объявляет — UMeshVertexPaintTool* Tool = CastChecked<UMeshVertexPaintTool>(Object);
2084 Вызывает Tool->ExternalUpdateValues(Indices, Values)
```

<a id="sym-667330"></a>

## UMeshVertexPaintTool::EndChange::__anone642e3ba3002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2087 · function

```
UMeshVertexPaintTool::EndChange::__anone642e3ba3002(UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<FVector4f>& Values)
```

Лямбда AST · строки 2087–2090

```
2086 Захват лямбды — []
2088 Объявляет — UMeshVertexPaintTool* Tool = CastChecked<UMeshVertexPaintTool>(Object);
2089 Вызывает Tool->ExternalUpdateValues(Indices, Values)
```

<a id="sym-667331"></a>

## UMeshVertexPaintTool::EndChange::__anone642e3ba3102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2095 · function

```
UMeshVertexPaintTool::EndChange::__anone642e3ba3102(bool bRevert)
```

Лямбда AST · строки 2095–2097

```
2094 Захват лямбды — [this]
2096 Вызывает this->WaitForPendingUndoRedoUpdate()
```

<a id="sym-667332"></a>

## UMeshVertexPaintTool::ExternalUpdateValues

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2105 · function

```
void UMeshVertexPaintTool::ExternalUpdateValues(const TArray<int32> & ElementIDs,const TArray<FVector4f> & NewValues)
```

AST · строки 2105–2120

```
2107 Вызывает DynamicMeshComponent->EditMesh([&](FDynamicMesh3& Mesh) { FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors(); int32 N = ElementIDs.Num(); for ( int32 k = 0; k < N; ++k) { int32 ElementID = ElementIDs[k]; ColorOverlay->SetElement(ElementID, NewValues[k]); } })
2119 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-667333"></a>

## UMeshVertexPaintTool::ExternalUpdateValues::__anone642e3ba3202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2108 · function

```
UMeshVertexPaintTool::ExternalUpdateValues::__anone642e3ba3202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 2108–2117

```
2107 Захват лямбды — [&]
2109 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors();
2111 Объявляет — int32 N = ElementIDs.Num();
2112 Цикл — for ( int32 k = 0; k < N; ++k)
2114   Объявляет — int32 ElementID = ElementIDs[k];
2115   Вызывает ColorOverlay->SetElement(ElementID, NewValues[k])
```

<a id="sym-667334"></a>

## UMeshVertexPaintTool::WaitForPendingUndoRedoUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2124 · function

```
void UMeshVertexPaintTool::WaitForPendingUndoRedoUpdate()
```

AST · строки 2124–2130

```
2126 Если (bUndoUpdatePending)
2128   Записывает в bUndoUpdatePending значение false
```

<a id="sym-667335"></a>

## UMeshVertexPaintTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2132 · function

```
void UMeshVertexPaintTool::OnDynamicMeshComponentChanged()
```

AST · строки 2132–2154

```
2135 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
2138 Если (bUndoUpdatePending)
2141   Вызывает WaitForPendingUndoRedoUpdate()
2146 Иначе
2153 Записывает в bUndoUpdatePending значение true
```

<a id="sym-667336"></a>

## UMeshVertexPaintTool::PrecomputeFilterData

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2157 · function

```
void UMeshVertexPaintTool::PrecomputeFilterData()
```

AST · строки 2157–2197

```
2159 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2161 Вызывает TriNormals.SetNum(Mesh->MaxTriangleID())
2162 Вызывает ParallelFor(Mesh->MaxTriangleID(), [&](int32 tid) { if (Mesh->IsTriangle(tid)) { TriNormals[tid] = Mesh->GetTriNormal(tid); } })
2170 Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh->Attributes()->PrimaryNormals();
2171 Объявляет — const FDynamicMeshUVOverlay* UVs = Mesh->Attributes()->PrimaryUV();
2172 Вызывает UVSeamEdges.SetNum(Mesh->MaxEdgeID())
2173 Вызывает NormalSeamEdges.SetNum(Mesh->MaxEdgeID())
2174 Вызывает ParallelFor(Mesh->MaxEdgeID(), [&](int32 eid) { if (Mesh->IsEdge(eid)) { UVSeamEdges[eid] = UVs ? UVs->IsSeamEdge(eid) : false; NormalSeamEdges[eid] = Normals ? Normals->IsSeamEdge(eid) : false; } })
2183 Если (GeometrySelection.IsSet())
2185   Вызывает UE::Geometry::EnumerateSelectionTriangles(GeometrySelection.GetValue(), *Mesh, [this, &Mesh](int32 TriangleID) { SelectionTids.Add(TriangleID); })
2191   Вызывает DynamicMeshComponent->EnableSecondaryTriangleBuffers([this](const UE::Geometry::FDynamicMesh3*, int32 Tid) { return !SelectionTids.Contains(Tid); })
2195   Вызывает DynamicMeshComponent->SetSecondaryBuffersVisibility(!ShouldFilterTrianglesBySelection())
```

<a id="sym-667337"></a>

## UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2163 · function

```
UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3302(int32 tid)
```

Лямбда AST · строки 2163–2168

```
2162 Захват лямбды — [&]
2164 Если (Mesh->IsTriangle(tid))
2166   Записывает в TriNormals[tid] значение Mesh->GetTriNormal(tid)
```

<a id="sym-667338"></a>

## UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2175 · function

```
UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3402(int32 eid)
```

Лямбда AST · строки 2175–2181

```
2174 Захват лямбды — [&]
2176 Если (Mesh->IsEdge(eid))
2178   Записывает в UVSeamEdges[eid] значение UVs ? UVs->IsSeamEdge(eid) : false
2179   Записывает в NormalSeamEdges[eid] значение Normals ? Normals->IsSeamEdge(eid) : false
```

<a id="sym-667339"></a>

## UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2187 · function

```
UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3502(int32 TriangleID)
```

Лямбда AST · строки 2187–2189

```
2186 Захват лямбды — [this, &Mesh]
2188 Вызывает SelectionTids.Add(TriangleID)
```

<a id="sym-667340"></a>

## UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2192 · function

```
UMeshVertexPaintTool::PrecomputeFilterData::__anone642e3ba3602(const UE::Geometry::FDynamicMesh3*, int32 Tid)
```

Лямбда AST · строки 2192–2194

```
2191 Захват лямбды — [this]
2193 Возвращает !SelectionTids.Contains(Tid)
```

<a id="sym-667341"></a>

## UMeshVertexPaintTool::ShouldFilterTrianglesBySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2199 · function

```
bool UMeshVertexPaintTool::ShouldFilterTrianglesBySelection() const
```

AST · строки 2199–2202

```
2201 Возвращает FilterProperties->bIsolateGeometrySelection && !SelectionTids.IsEmpty()
```

<a id="sym-667342"></a>

## UMeshVertexPaintTool::OnSelectedGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2205 · function

```
void UMeshVertexPaintTool::OnSelectedGroupLayerChanged()
```

AST · строки 2205–2228

```
2207 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ChangeActiveGroupLayer", "Change Polygroup Layer"))
2209 Объявляет — int32 ActiveLayerIndex = (ActiveGroupSet) ? ActiveGroupSet->GetPolygroupIndex() : -1;
2210 Вызывает UpdateActiveGroupLayer()
2211 Объявляет — int32 NewLayerIndex = (ActiveGroupSet) ? ActiveGroupSet->GetPolygroupIndex() : -1;
2213 Если (ActiveLayerIndex != NewLayerIndex)
2215   Объявляет — TUniquePtr<TSimpleValueLambdaChange<int32>> GroupLayerChange = MakeUnique<TSimpleValueLambdaChange<int32>>();
2216   Записывает в GroupLayerChange->FromValue значение ActiveLayerIndex
2217   Записывает в GroupLayerChange->ToValue значение NewLayerIndex
2218   Записывает в GroupLayerChange->ValueChangeFunc значение [this](UObject*, int32 FromIndex, int32 ToIndex, bool) { this->PolygroupLayerProperties->SetSelectedFromPolygroupIndex(ToIndex); this->PolygroupLayerProperties->SilentUpdateWatched(); // to prevent OnSelectedGroupLayerChanged() from being called immediately this->UpdateActiveGroupLayer(); }
2224   Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(GroupLayerChange), LOCTEXT("ChangeActiveGroupLayer", "Change Polygroup Layer"))
2227 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667343"></a>

## UMeshVertexPaintTool::OnSelectedGroupLayerChanged::__anone642e3ba3702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2219 · function

```
UMeshVertexPaintTool::OnSelectedGroupLayerChanged::__anone642e3ba3702(UObject*, int32 FromIndex, int32 ToIndex, bool)
```

Лямбда AST · строки 2219–2223

```
2218 Захват лямбды — [this]
2220 Вызывает this->PolygroupLayerProperties->SetSelectedFromPolygroupIndex(ToIndex)
2221 Вызывает this->PolygroupLayerProperties->SilentUpdateWatched()
2222 Вызывает this->UpdateActiveGroupLayer()
```

<a id="sym-667344"></a>

## UMeshVertexPaintTool::UpdateActiveGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2231 · function

```
void UMeshVertexPaintTool::UpdateActiveGroupLayer()
```

AST · строки 2231–2248

```
2233 Если (PolygroupLayerProperties->HasSelectedPolygroup() == false)
2235   Записывает в ActiveGroupSet значение MakeUnique<UE::Geometry::FPolygroupSet>(GetSculptMesh())
2237 Иначе
2239   Объявляет — FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer;
2240   Объявляет — FDynamicMeshPolygroupAttribute* FoundAttrib = UE::Geometry::FindPolygroupLayerByName(*GetSculptMesh(), SelectedName);
2241   Вызывает ensureMsgf(FoundAttrib, TEXT("Selected Attribute Not Found! Falling back to Default group layer."))
2242   Записывает в ActiveGroupSet значение MakeUnique<UE::Geometry::FPolygroupSet>(GetSculptMesh(), FoundAttrib)
2246 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
2247 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-667345"></a>

## UMeshVertexPaintTool::UpdateSubToolType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2252 · function

```
void UMeshVertexPaintTool::UpdateSubToolType(EMeshVertexPaintInteractionType NewType)
```

AST · строки 2252–2261

```
2254 Записывает в FilterProperties->CurrentSubToolType значение BasicProperties->SubToolType
2256 Объявляет — bool bSculptPropsVisible = (NewType != EMeshVertexPaintInteractionType::PolyLasso);
2257 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::BrushProperties, bSculptPropsVisible)
2260 Вызывает SetBrushOpPropsVisibility(false)
```

<a id="sym-667346"></a>

## UMeshVertexPaintTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2264 · function

```
void UMeshVertexPaintTool::UpdateBrushType(EMeshVertexPaintBrushType BrushType)
```

AST · строки 2264–2275

```
2266 Объявляет — static const FText BaseMessage = LOCTEXT("OnStartTool", "Hold Shift to Erase. [/] and S/D change Size (+Shift to small-step). Shift+G to pick Paint Color, +Ctrl for Erase Color.");
2267 Объявляет — FTextBuilder Builder;
2268 Вызывает Builder.AppendLine(BaseMessage)
2270 Вызывает SetActivePrimaryBrushType((int32)BrushType)
2272 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
2274 Вызывает GetToolManager()->DisplayMessage(Builder.ToText(), EToolMessageLevel::UserNotification)
```

<a id="sym-667347"></a>

## UMeshVertexPaintTool::UpdateSecondaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2277 · function

```
void UMeshVertexPaintTool::UpdateSecondaryBrushType(EMeshVertexPaintSecondaryActionType NewType)
```

AST · строки 2277–2291

```
2279 Если (NewType == EMeshVertexPaintSecondaryActionType::Erase)
2281   Вызывает SetActiveSecondaryBrushType((int32)EMeshVertexPaintBrushType::Erase)
2283 Иначе
2283   Если (NewType == EMeshVertexPaintSecondaryActionType::Soften)
2285     Вызывает SetActiveSecondaryBrushType((int32)EMeshVertexPaintBrushType::Soften)
2287   Иначе
2287     Если (NewType == EMeshVertexPaintSecondaryActionType::Smooth)
2289       Вызывает SetActiveSecondaryBrushType((int32)EMeshVertexPaintBrushType::Smooth)
```

<a id="sym-667348"></a>

## UMeshVertexPaintTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2294 · function

```
void UMeshVertexPaintTool::RequestAction(EMeshVertexPaintToolActions ActionType)
```

AST · строки 2294–2301

```
2296 Если (!bHavePendingAction)
2298   Записывает в PendingAction значение ActionType
2299   Записывает в bHavePendingAction значение true
```

<a id="sym-667349"></a>

## UMeshVertexPaintTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2304 · function

```
void UMeshVertexPaintTool::ApplyAction(EMeshVertexPaintToolActions ActionType)
```

AST · строки 2304–2329

```
2306 Выбор ветви — switch (ActionType)
2309   Ветка EMeshVertexPaintToolActions::PaintAll
2310     Вызывает FloodFillColorAction(BasicProperties->PaintColor)
2311     Выходит из ближайшего цикла или switch — break;
2313   Ветка EMeshVertexPaintToolActions::EraseAll
2314     Вызывает FloodFillColorAction(BasicProperties->EraseColor)
2315     Выходит из ближайшего цикла или switch — break;
2317   Ветка EMeshVertexPaintToolActions::FillBlack
2318     Вызывает FloodFillColorAction(FLinearColor::Black)
2319     Выходит из ближайшего цикла или switch — break;
2321   Ветка EMeshVertexPaintToolActions::FillWhite
2322     Вызывает FloodFillColorAction(FLinearColor::White)
2323     Выходит из ближайшего цикла или switch — break;
2325   Ветка EMeshVertexPaintToolActions::ApplyCurrentUtility
2326     Вызывает ApplyCurrentUtilityAction()
2327     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667350"></a>

## UMeshVertexPaintTool::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2331 · function

```
FString UMeshVertexPaintTool::GetPropertyCacheIdentifier() const
```

Возвращает результат TEXT с аргументами "MeshVertexPaintTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2331–2334

```
2333 Возвращает TEXT("MeshVertexPaintTool")
```

<a id="sym-667351"></a>

## UMeshVertexPaintTool::TryToInitializeSymmetry

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexPaintTool.cpp, строка 2337 · function

```
void UMeshVertexPaintTool::TryToInitializeSymmetry()
```

AST · строки 2337–2356

```
2342 Объявляет — FAxisAlignedBox3d Bounds = GetSculptMesh()->GetBounds(true);
2344 Объявляет — TArray<FVector3d> PreferAxes;
2345 Вызывает PreferAxes.Add(this->InitialTargetTransform.GetRotation().AxisX())
2346 Вызывает PreferAxes.Add(this->InitialTargetTransform.GetRotation().AxisY())
2348 Объявляет — FMeshPlanarSymmetry FindSymmetry;
2349 Объявляет — FFrame3d FoundPlane;
2350 Если (FindSymmetry.FindPlaneAndInitialize(GetSculptMesh(), Bounds, FoundPlane, PreferAxes))
2352   Записывает в Symmetry значение MakePimpl<FMeshPlanarSymmetry>()
2353   Записывает в *Symmetry значение MoveTemp(FindSymmetry)
2354   Записывает в bMeshSymmetryIsValid значение true
```

<a id="sym-667352"></a>

## UMeshVertexSculptToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 87 · function

```
UMeshSurfacePointTool * UMeshVertexSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 87–93

```
89 Объявляет — UMeshVertexSculptTool* SculptTool = NewObject<UMeshVertexSculptTool>(SceneState.ToolManager);
90 Вызывает SculptTool->SetWorld(SceneState.World)
91 Вызывает SculptTool->SetDefaultPrimaryBrushID(DefaultPrimaryBrushID)
92 Возвращает SculptTool
```

<a id="sym-667353"></a>

## UMeshVertexSculptToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 102 · function

```
const FToolTargetTypeRequirements & UMeshVertexSculptToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 102–105

```
104 Возвращает VSculptTypeRequirements
```

<a id="sym-667354"></a>

## FVertexSculptNonSymmetricChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 114 · prototype

```
void FVertexSculptNonSymmetricChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0668.md#sym-667463)

<a id="sym-667355"></a>

## FVertexSculptNonSymmetricChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 115 · prototype

```
void FVertexSculptNonSymmetricChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0668.md#sym-667464)

<a id="sym-667356"></a>

## UMeshVertexSculptTool::SaveActiveStrokeModifiers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 123 · function

```
void UMeshVertexSculptTool::SaveActiveStrokeModifiers()
```

AST · строки 123–130

```
125 Вызывает Super::SaveActiveStrokeModifiers()
126 Если (MeshVertexSculptToolLocals::CVarSwapSmoothInvertModifiers.GetValueOnGameThread())
128   Вызывает Swap(bSmoothing, bInvert)
```

<a id="sym-667357"></a>

## UMeshVertexSculptTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 132 · function

```
void UMeshVertexSculptTool::Setup()
```

AST · строки 132–378

```
134 Вызывает UMeshSculptToolBase::Setup()
136 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Sculpt"))
139 Вызывает check(TargetWorld)
140 Объявляет — FActorSpawnParameters SpawnInfo;
141 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
142 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(PreviewMeshActor)
144 Вызывает InitializeSculptMeshComponent(DynamicMeshComponent, PreviewMeshActor)
147 Объявляет — FComponentMaterialSet MaterialSet;
148 Вызывает Cast<IMaterialProvider>(Target)->GetMaterialSet(MaterialSet)
149 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
151   Вызывает DynamicMeshComponent->SetMaterial(k, MaterialSet.Materials[k])
154 Вызывает DynamicMeshComponent->SetInvalidateProxyOnChangeEnabled(false)
155 Записывает в OnDynamicMeshComponentChangedHandle значение DynamicMeshComponent->OnMeshRegionChanged.AddUObject(this, &UMeshVertexSculptTool::OnDynamicMeshComponentChanged)
157 Объявляет — FDynamicMesh3* SculptMesh = GetSculptMesh();
158 Объявляет — FAxisAlignedBox3d Bounds = SculptMesh->GetBounds(true);
159 Записывает в InitialBoundsMaxDim значение Bounds.MaxDim()
162 Объявляет — float RootCellSizeOverride = FMath::Abs(MeshVertexSculptToolLocals::OctreeRootCellSizeOverride->GetFloat());
163 Объявляет — int TreeDepthOverride = FMath::Abs(MeshVertexSculptToolLocals::OctreeTreeDepthOverride->GetInt());
164 Объявляет — TFuture<void> InitializeOctree = Async(VertexSculptToolAsyncExecTarget, [SculptMesh, Bounds, RootCellSizeOverride, TreeDepthOverride, this]() { double RootDim; int32 Depth; if (SculptMesh->TriangleCount() > 100000) { RootDim = InitialBoundsMaxDim / 10.0; Depth = 4; } else { RootDim = InitialBoundsMaxDim / 2.0; Depth = 8; } if (!FMath::IsNearlyZero(RootCellSizeOverride)) { RootDim = RootCellSizeOverride; } if (TreeDepthOverride > 0) { Depth = TreeDepthOverride; } // Vertex octree for region-of-interest range queries VertexOctree.RootDimension = RootDim; VertexOctree.MaxTreeDepth = Depth; VertexOctree.Initialize(SculptMesh, false); // Triangle octree for hit testing Octree.RootDimension = RootDim; Octree.SetMaxTreeDepth(Depth); Octree.Initialize(SculptMesh); });
200 Объявляет — TFuture<void> InitializeComponents = Async(VertexSculptToolAsyncExecTarget, [SculptMesh, this]() { TriangleComponentIDs.SetNum(SculptMesh->MaxTriangleID()); FMeshConnectedComponents Components(SculptMesh); Components.FindConnectedTriangles(); int32 ComponentIdx = 1; for (const FMeshConnectedComponents::FComponent& Component : Components) { for (int32 TriIdx : Component.Indices) { TriangleComponentIDs[TriIdx] = ComponentIdx; } ComponentIdx++; } });
216 Объявляет — TFuture<void> InitializeSymmetry = Async(VertexSculptToolAsyncExecTarget, [SculptMesh, this]() { TryToInitializeSymmetry(); });
222 Объявляет — TFuture<void> InitializeGroups = Async(VertexSculptToolAsyncExecTarget, [SculptMesh, this]() { ActiveGroupSet = MakeUnique<UE::Geometry::FPolygroupSet>(SculptMesh); });
228 Объявляет — TFuture<void> InitializeBaseMesh = Async(VertexSculptToolAsyncExecTarget, [this]() { UpdateBaseMesh(nullptr); bTargetDirty = false; });
236 Объявляет — TFuture<void> InitializeCachedConnectivity = Async(VertexSculptToolAsyncExecTarget, [SculptMesh, this]() { CachedVtxTriConnectivity.SetNum(SculptMesh->MaxVertexID()); CachedVtxVtxConnectivity.SetNum(SculptMesh->MaxVertexID()); for (int32 VID : SculptMesh->VertexIndicesItr()) { SculptMesh->EnumerateVertexTriangles(VID, [VID, this](int32 TID) { CachedVtxTriConnectivity[VID].Add(TID); }); SculptMesh->EnumerateVertexVertices(VID, [VID, this](int32 OtherVID) { CachedVtxVtxConnectivity[VID].Add(OtherVID); }); } });
248 Объявляет — TFuture<void> InitializeRenderDecomp = Async(VertexSculptToolAsyncExecTarget, [SculptMesh, &MaterialSet, this]() { if (SculptMesh->TriangleCount() == 0) { return; } TUniquePtr<FMeshRenderDecomposition> Decomp = MakeUnique<FMeshRenderDecomposition>(); FMeshRenderDecomposition::BuildChunkedDecomposition(SculptMesh, &MaterialSet, *Decomp); Decomp->BuildAssociations(SculptMesh); //UE_LOGF(LogTemp, Warning, "Decomposition has %d groups", Decomp->Num()); DynamicMeshComponent->SetExternalDecomposition(MoveTemp(Decomp)); });
262 Вызывает InitializeOctree.Wait()
263 Вызывает InitializeComponents.Wait()
264 Вызывает InitializeGroups.Wait()
265 Вызывает InitializeBaseMesh.Wait()
266 Вызывает InitializeRenderDecomp.Wait()
267 Вызывает InitializeSymmetry.Wait()
268 Вызывает InitializeCachedConnectivity.Wait()
271 Вызывает UMeshSculptToolBase::InitializeBrushSizeRange(Bounds)
274 Записывает в SculptProperties значение NewObject<UVertexBrushSculptProperties>(this)
275 Записывает в SculptProperties->Tool значение this
278 Записывает в ActiveVertexChange значение nullptr
280 Вызывает InitializeIndicator()
283 Вызывает AddToolPropertySource(UMeshSculptToolBase::BrushProperties)
284 Записывает в UMeshSculptToolBase::BrushProperties->bShowPerBrushProps значение false
285 Записывает в UMeshSculptToolBase::BrushProperties->bShowFalloff значение false
286 Записывает в UMeshSculptToolBase::BrushProperties->BrushSize.bToolSupportsPressureSensitivity значение true
287 Вызывает SculptProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
289 Вызывает AddToolPropertySource(SculptProperties)
290 Вызывает CalculateBrushRadius()
292 Записывает в AlphaProperties значение NewObject<UVertexBrushAlphaProperties>(this)
293 Вызывает AlphaProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
294 Записывает в AlphaProperties->Tool значение this
295 Вызывает AddToolPropertySource(AlphaProperties)
297 Записывает в SymmetryProperties значение NewObject<UMeshSymmetryProperties>(this)
298 Вызывает SymmetryProperties->RestoreProperties(this, GetPropertyCacheIdentifier())
299 Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение false
300 Вызывает AddToolPropertySource(SymmetryProperties)
302 Если (ISceneComponentBackedTarget* SceneComponentTarget = Cast<ISceneComponentBackedTarget>(Target))
304   Если (IMeshSculptLayersManager* SculptLayersManager = Cast<IMeshSculptLayersManager>(SceneComponentTarget->GetOwnerSceneComponent()))
306     Если (SculptLayersManager->HasSculptLayers())
308       Записывает в SculptLayerProperties значение NewObject<UMeshSculptLayerProperties>(this)
309       Вызывает SculptLayerProperties->Init(this, SculptLayersManager->NumLockedBaseSculptLayers())
310       Вызывает AddToolPropertySource(SculptLayerProperties)
317 Записывает в this->BaseMeshQueryFunc значение [&](int32 VertexID, const FVector3d& Position, double MaxDist, FVector3d& PosOut, FVector3d& NormalOut) { return GetBaseMeshNearest(VertexID, Position, MaxDist, PosOut, NormalOut); }
322 Вызывает RegisterBrushes()
324 Если (DefaultPrimaryBrushID >= 0 && ensure(BrushOpFactories.Contains(DefaultPrimaryBrushID)))
326   Записывает в SculptProperties->PrimaryBrushID значение DefaultPrimaryBrushID
330 Вызывает RegisterStandardFalloffTypes()
332 Вызывает AddToolPropertySource(UMeshSculptToolBase::GizmoProperties)
333 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::GizmoProperties, false)
335 Вызывает UMeshSculptToolBase::GizmoProperties->RecenterGizmoIfFar(GetSculptMeshComponent()->GetComponentTransform().TransformPosition(Bounds.Center()), Bounds.MaxDim())
337 Вызывает AddToolPropertySource(UMeshSculptToolBase::ViewProperties)
340 Вызывает SculptProperties->WatchProperty( SculptProperties->PrimaryBrushID, [this](int32 NewType) { UpdateBrushType(NewType); })
343 Вызывает SculptProperties->WatchProperty( SculptProperties->PrimaryFalloffType, [this](EMeshSculptFalloffType NewType) { SetPrimaryFalloffType(NewType); // Request to have the details panel rebuilt to ensure the new falloff property value is propagated to the details customization OnDetailsPanelRequestRebuild.Broadcast(); })
350 Вызывает SculptProperties->WatchProperty(AlphaProperties->Alpha, [this](UTexture2D* NewAlpha) { UpdateBrushAlpha(AlphaProperties->Alpha); // Request to have the details panel rebuilt to ensure the new alpha property value is propagated to the details customization OnDetailsPanelRequestRebuild.Broadcast(); })
358 Вызывает UMeshSculptToolBase::OnCompleteSetup()
360 Вызывает UpdateBrushType(SculptProperties->PrimaryBrushID)
361 Вызывает SetPrimaryFalloffType(SculptProperties->PrimaryFalloffType)
362 Вызывает UpdateBrushAlpha(AlphaProperties->Alpha)
363 Вызывает SetActiveSecondaryBrushType(0)
365 Записывает в StampRandomStream значение FRandomStream(31337)
368 Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение bMeshSymmetryIsValid
369 Записывает в bApplySymmetry значение bMeshSymmetryIsValid && SymmetryProperties->bEnableSymmetry
371 Вызывает SymmetryProperties->WatchProperty(SymmetryProperties->bEnableSymmetry, [this](bool bNewValue) { bApplySymmetry = bMeshSymmetryIsValid && bNewValue; })
373 Вызывает SymmetryProperties->WatchProperty(SymmetryProperties->bSymmetryCanBeEnabled, [this](bool bNewValue) { bApplySymmetry = bMeshSymmetryIsValid && bNewValue && SymmetryProperties->bEnableSymmetry; })
```

<a id="sym-667358"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 165 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90202()
```

Лямбда AST · строки 165–197

```
164 Захват лямбды — [SculptMesh, Bounds, RootCellSizeOverride, TreeDepthOverride, this]
166 Объявляет — double RootDim;
167 Объявляет — int32 Depth;
168 Если (SculptMesh->TriangleCount() > 100000)
170   Записывает в RootDim значение InitialBoundsMaxDim / 10.0
171   Записывает в Depth значение 4
173 Иначе
175   Записывает в RootDim значение InitialBoundsMaxDim / 2.0
176   Записывает в Depth значение 8
179 Если (!FMath::IsNearlyZero(RootCellSizeOverride))
181   Записывает в RootDim значение RootCellSizeOverride
183 Если (TreeDepthOverride > 0)
185   Записывает в Depth значение TreeDepthOverride
189 Записывает в VertexOctree.RootDimension значение RootDim
190 Записывает в VertexOctree.MaxTreeDepth значение Depth
191 Вызывает VertexOctree.Initialize(SculptMesh, false)
194 Записывает в Octree.RootDimension значение RootDim
195 Вызывает Octree.SetMaxTreeDepth(Depth)
196 Вызывает Octree.Initialize(SculptMesh)
```

<a id="sym-667359"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 201 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90302()
```

Лямбда AST · строки 201–214

```
200 Захват лямбды — [SculptMesh, this]
202 Вызывает TriangleComponentIDs.SetNum(SculptMesh->MaxTriangleID())
203 Объявляет — FMeshConnectedComponents Components(SculptMesh);
204 Вызывает Components.FindConnectedTriangles()
205 Объявляет — int32 ComponentIdx = 1;
206 Перебор — for (const FMeshConnectedComponents::FComponent& Component : Components)
208   Перебор — for (int32 TriIdx : Component.Indices)
210     Записывает в TriangleComponentIDs[TriIdx] значение ComponentIdx
212   Операция — ComponentIdx++
```

<a id="sym-667360"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 217 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90402()
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [SculptMesh, this]
218 Вызывает TryToInitializeSymmetry()
```

<a id="sym-667361"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 223 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90502()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [SculptMesh, this]
224 Записывает в ActiveGroupSet значение MakeUnique<UE::Geometry::FPolygroupSet>(SculptMesh)
```

<a id="sym-667362"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 229 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90602()
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — [this]
230 Вызывает UpdateBaseMesh(nullptr)
231 Записывает в bTargetDirty значение false
```

<a id="sym-667363"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 237 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90702()
```

Лямбда AST · строки 237–245

```
236 Захват лямбды — [SculptMesh, this]
238 Вызывает CachedVtxTriConnectivity.SetNum(SculptMesh->MaxVertexID())
239 Вызывает CachedVtxVtxConnectivity.SetNum(SculptMesh->MaxVertexID())
240 Перебор — for (int32 VID : SculptMesh->VertexIndicesItr())
242   Вызывает SculptMesh->EnumerateVertexTriangles(VID, [VID, this](int32 TID) { CachedVtxTriConnectivity[VID].Add(TID); })
243   Вызывает SculptMesh->EnumerateVertexVertices(VID, [VID, this](int32 OtherVID) { CachedVtxVtxConnectivity[VID].Add(OtherVID); })
```

<a id="sym-667364"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90702::__anondf839af90802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 242 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90702::__anondf839af90802(int32 TID)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [VID, this]
242 Вызывает CachedVtxTriConnectivity[VID].Add(TID)
```

<a id="sym-667365"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90702::__anondf839af90902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 243 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90702::__anondf839af90902(int32 OtherVID)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [VID, this]
243 Вызывает CachedVtxVtxConnectivity[VID].Add(OtherVID)
```

<a id="sym-667366"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 249 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90a02()
```

Лямбда AST · строки 249–259

```
248 Захват лямбды — [SculptMesh, &MaterialSet, this]
250 Если (SculptMesh->TriangleCount() == 0)
252   Завершает вызов без значения
254 Объявляет — TUniquePtr<FMeshRenderDecomposition> Decomp = MakeUnique<FMeshRenderDecomposition>();
255 Вызывает FMeshRenderDecomposition::BuildChunkedDecomposition(SculptMesh, &MaterialSet, *Decomp)
256 Вызывает Decomp->BuildAssociations(SculptMesh)
258 Вызывает DynamicMeshComponent->SetExternalDecomposition(MoveTemp(Decomp))
```

<a id="sym-667367"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 318 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90b02(int32 VertexID, const FVector3d& Position, double MaxDist, FVector3d& PosOut, FVector3d& NormalOut)
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [&]
319 Возвращает GetBaseMeshNearest(VertexID, Position, MaxDist, PosOut, NormalOut)
```

<a id="sym-667368"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 341 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90c02(int32 NewType)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [this]
341 Вызывает UpdateBrushType(NewType)
```

<a id="sym-667369"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 344 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90d02(EMeshSculptFalloffType NewType)
```

Лямбда AST · строки 344–348

```
344 Захват лямбды — [this]
345 Вызывает SetPrimaryFalloffType(NewType)
347 Вызывает OnDetailsPanelRequestRebuild.Broadcast()
```

<a id="sym-667370"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 351 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90e02(UTexture2D* NewAlpha)
```

Лямбда AST · строки 351–355

```
351 Захват лямбды — [this]
352 Вызывает UpdateBrushAlpha(AlphaProperties->Alpha)
354 Вызывает OnDetailsPanelRequestRebuild.Broadcast()
```

<a id="sym-667371"></a>

## UMeshVertexSculptTool::Setup::__anondf839af90f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 372 · function

```
UMeshVertexSculptTool::Setup::__anondf839af90f02(bool bNewValue)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [this]
372 Записывает в bApplySymmetry значение bMeshSymmetryIsValid && bNewValue
```

<a id="sym-667372"></a>

## UMeshVertexSculptTool::Setup::__anondf839af91002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 375 · function

```
UMeshVertexSculptTool::Setup::__anondf839af91002(bool bNewValue)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [this]
376 Записывает в bApplySymmetry значение bMeshSymmetryIsValid && bNewValue && SymmetryProperties->bEnableSymmetry
```

<a id="sym-667373"></a>

## UMeshVertexSculptTool::RegisterBrushes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 380 · function

```
void UMeshVertexSculptTool::RegisterBrushes()
```

AST · строки 380–466

```
382 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Smooth, LOCTEXT("SmoothBrush", "Smooth"), MakeUnique<TBasicMeshSculptBrushOpFactory<FSmoothBrushOp>>(), NewObject<USmoothBrushOpProps>(this))
386 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::SmoothFill, LOCTEXT("SmoothFill", "SmoothFill"), MakeUnique<TBasicMeshSculptBrushOpFactory<FSmoothFillBrushOp>>(), NewObject<USmoothFillBrushOpProps>(this))
390 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Move, LOCTEXT("Move", "Move"), MakeUnique<TBasicMeshSculptBrushOpFactory<FMoveBrushOp>>(), NewObject<UMoveBrushOpProps>(this))
394 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Offset, LOCTEXT("Offset", "SculptN"), MakeUnique<TBasicMeshSculptBrushOpFactory<UE::Geometry::FSingleNormalSculptBrushOp>>(), NewObject<UStandardSculptBrushOpProps>(this))
398 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::SculptView, LOCTEXT("SculptView", "SculptV"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FViewAlignedSculptBrushOp>(BaseMeshQueryFunc); }), NewObject<UViewAlignedSculptBrushOpProps>(this))
402 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::SculptMax, LOCTEXT("SculptMax", "SculptMx"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<UE::Geometry::FSingleNormalMaxSculptBrushOp>(BaseMeshQueryFunc); }), NewObject<USculptMaxBrushOpProps>(this))
406 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Inflate, LOCTEXT("Inflate", "Inflate"), MakeUnique<TBasicMeshSculptBrushOpFactory<FInflateBrushOp>>(), NewObject<UInflateBrushOpProps>(this))
410 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::InflateStroke, LOCTEXT("InflateStroke", "InflateSt"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FSurfaceSculptBrushOp>(BaseMeshQueryFunc); }), NewObject<USculptMaxBrushOpProps>(this))
414 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::InflateMax, LOCTEXT("InflateMax", "InflateMax"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FSurfaceMaxSculptBrushOp>(BaseMeshQueryFunc); }), NewObject<USculptMaxBrushOpProps>(this))
418 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Pinch, LOCTEXT("Pinch", "Pinch"), MakeUnique<TBasicMeshSculptBrushOpFactory<FPinchBrushOp>>(), NewObject<UPinchBrushOpProps>(this))
422 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Flatten, LOCTEXT("Flatten", "Flatten"), MakeUnique<TBasicMeshSculptBrushOpFactory<FFlattenBrushOp>>(), NewObject<UFlattenBrushOpProps>(this))
426 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Plane, LOCTEXT("Plane", "PlaneN"), MakeUnique<TBasicMeshSculptBrushOpFactory<FPlaneBrushOp>>(), NewObject<UPlaneBrushOpProps>(this))
430 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::PlaneViewAligned, LOCTEXT("PlaneViewAligned", "PlaneV"), MakeUnique<TBasicMeshSculptBrushOpFactory<FPlaneBrushOp>>(), NewObject<UViewAlignedPlaneBrushOpProps>(this))
434 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::FixedPlane, LOCTEXT("FixedPlane", "PlaneW"), MakeUnique<TBasicMeshSculptBrushOpFactory<FPlaneBrushOp>>(), NewObject<UFixedPlaneBrushOpProps>(this))
438 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::ScaleKelvin, LOCTEXT("ScaleKelvin", "Scale"), MakeUnique<TBasicMeshSculptBrushOpFactory<FScaleKelvinletBrushOp>>(), NewObject<UScaleKelvinletBrushOpProps>(this))
442 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::PullKelvin, LOCTEXT("PullKelvin", "Grab"), MakeUnique<TBasicMeshSculptBrushOpFactory<FPullKelvinletBrushOp>>(), NewObject<UPullKelvinletBrushOpProps>(this))
446 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::PullSharpKelvin, LOCTEXT("PullSharpKelvin", "GrabSharp"), MakeUnique<TBasicMeshSculptBrushOpFactory<FSharpPullKelvinletBrushOp>>(), NewObject<USharpPullKelvinletBrushOpProps>(this))
450 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::TwistKelvin, LOCTEXT("TwistKelvin", "Twist"), MakeUnique<TBasicMeshSculptBrushOpFactory<FTwistKelvinletBrushOp>>(), NewObject<UTwistKelvinletBrushOpProps>(this))
454 Если (DoesTargetHaveSculptLayers())
456   Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::EraseSculptLayer, LOCTEXT("EraseSculptLayer", "EraseSculptLayer"), MakeUnique<TBasicMeshSculptBrushOpFactory<FEraseSculptLayerBrushOp>>(), NewObject<UEraseSculptLayerBrushOpProps>(this))
463 Вызывает RegisterSecondaryBrushType(0, LOCTEXT("Smooth", "Smooth"), MakeUnique<TBasicMeshSculptBrushOpFactory<FSmoothBrushOp>>(), NewObject<USecondarySmoothBrushOpProps>(this))
```

<a id="sym-667374"></a>

## UMeshVertexSculptTool::RegisterBrushes::__anondf839af91102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 399 · function

```
UMeshVertexSculptTool::RegisterBrushes::__anondf839af91102()
```

Лямбда AST · строки 399–399

```
399 Захват лямбды — [this]
399 Возвращает MakeUnique<FViewAlignedSculptBrushOp>(BaseMeshQueryFunc)
```

<a id="sym-667375"></a>

## UMeshVertexSculptTool::RegisterBrushes::__anondf839af91202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 403 · function

```
UMeshVertexSculptTool::RegisterBrushes::__anondf839af91202()
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — [this]
403 Возвращает MakeUnique<UE::Geometry::FSingleNormalMaxSculptBrushOp>(BaseMeshQueryFunc)
```

<a id="sym-667376"></a>

## UMeshVertexSculptTool::RegisterBrushes::__anondf839af91302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 411 · function

```
UMeshVertexSculptTool::RegisterBrushes::__anondf839af91302()
```

Лямбда AST · строки 411–411

```
411 Захват лямбды — [this]
411 Возвращает MakeUnique<FSurfaceSculptBrushOp>(BaseMeshQueryFunc)
```

<a id="sym-667377"></a>

## UMeshVertexSculptTool::RegisterBrushes::__anondf839af91402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 415 · function

```
UMeshVertexSculptTool::RegisterBrushes::__anondf839af91402()
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — [this]
415 Возвращает MakeUnique<FSurfaceMaxSculptBrushOp>(BaseMeshQueryFunc)
```

<a id="sym-667378"></a>

## UMeshVertexSculptTool::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 468 · function

```
FString UMeshVertexSculptTool::GetPropertyCacheIdentifier() const
```

Возвращает результат TEXT с аргументами "UMeshVertexSculptTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает TEXT("UMeshVertexSculptTool")
```

<a id="sym-667379"></a>

## UMeshVertexSculptTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 473 · function

```
void UMeshVertexSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 473–498

```
475 Если (OctreeGeometry)
477   Вызывает OctreeGeometry->Disconnect()
478   Записывает в OctreeGeometry значение nullptr
481 Если (DynamicMeshComponent != nullptr)
483   Вызывает DynamicMeshComponent->OnMeshChanged.Remove(OnDynamicMeshComponentChangedHandle)
486 Вызывает SculptProperties->SaveProperties(this, GetPropertyCacheIdentifier())
487 Вызывает AlphaProperties->SaveProperties(this, GetPropertyCacheIdentifier())
488 Вызывает SymmetryProperties->SaveProperties(this, GetPropertyCacheIdentifier())
490 Если (PreviewMeshActor != nullptr)
492   Вызывает PreviewMeshActor->Destroy()
493   Записывает в PreviewMeshActor значение nullptr
497 Вызывает UMeshSculptToolBase::Shutdown(ShutdownType)
```

<a id="sym-667380"></a>

## UMeshVertexSculptTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 501 · function

```
void UMeshVertexSculptTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление CalculateBrushRadius без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает CalculateBrushRadius()
```

<a id="sym-667381"></a>

## UMeshVertexSculptTool::UpdateToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 506 · function

```
void UMeshVertexSculptTool::UpdateToolMeshes(TFunctionRef<TUniquePtr<FMeshRegionChangeBase> (FDynamicMesh3 &,int32 MeshIdx)> UpdateMesh)
```

AST · строки 506–553

```
508 Если (AllowToolMeshUpdates())
511   Вызывает WaitForPendingStampUpdateConst()
512   Вызывает WaitForPendingUndoRedoUpdate()
514   Объявляет — TUniquePtr<FMeshRegionChangeBase> Change = UpdateMesh(*GetSculptMesh(), 0);
516   Если (Change)
519     Объявляет — constexpr bool bUpdateRender = true;
520     Вызывает OnDynamicMeshComponentChanged_Internal(DynamicMeshComponent, Change.Get(), false, bUpdateRender)
522     Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshRegionChangeBase>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshRegionChangeBase>>();
523     Записывает в NewChange->WrappedChange значение MoveTemp(Change)
524     Записывает в NewChange->BeforeModify значение [this](bool bRevert) { this->WaitForPendingUndoRedoUpdate(); }
529     Записывает в NewChange->AfterModify значение [this](bool bRevert) { this->RefreshSculptLayerProperties(); }
534     Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(NewChange), LOCTEXT("UpdateVertexSculptMesh", "Updated Mesh"))
536     Если (bMeshSymmetryIsValid)
539       Если (!Symmetry->ValidateSymmetry(*GetSculptMesh()))
541         Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FVertexSculptNonSymmetricChange>(), LOCTEXT("InvalidateSymmetryChange", "Invalidate Symmetry"))
542         Записывает в bMeshSymmetryIsValid значение false
543         Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение bMeshSymmetryIsValid
548   Иначе
550     Вызывает DynamicMeshComponent->FastNotifyPositionsUpdated()
```

<a id="sym-667382"></a>

## UMeshVertexSculptTool::UpdateToolMeshes::__anondf839af91502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 525 · function

```
UMeshVertexSculptTool::UpdateToolMeshes::__anondf839af91502(bool bRevert)
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — [this]
526 Вызывает this->WaitForPendingUndoRedoUpdate()
```

<a id="sym-667383"></a>

## UMeshVertexSculptTool::UpdateToolMeshes::__anondf839af91602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 530 · function

```
UMeshVertexSculptTool::UpdateToolMeshes::__anondf839af91602(bool bRevert)
```

Лямбда AST · строки 530–532

```
529 Захват лямбды — [this]
531 Вызывает this->RefreshSculptLayerProperties()
```

<a id="sym-667384"></a>

## UMeshVertexSculptTool::MakeBrushIndicatorMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 555 · function

```
UPreviewMesh * UMeshVertexSculptTool::MakeBrushIndicatorMesh(UObject * Parent,UWorld * World)
```

AST · строки 555–586

```
557 Объявляет — UPreviewMesh* PlaneMesh = NewObject<UPreviewMesh>(Parent);
558 Вызывает PlaneMesh->CreateInWorld(World, FTransform::Identity)
560 Объявляет — FRectangleMeshGenerator RectGen;
561 Записывает в RectGen.Width значение RectGen.Height = 2.0
562 Записывает в RectGen.WidthVertexCount значение RectGen.HeightVertexCount = 1
563 Объявляет — FDynamicMesh3 Mesh(&RectGen.Generate());
564 Объявляет — FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->PrimaryUV();
566 Перебор — for (int32 eid : UVOverlay->ElementIndicesItr())
568   Объявляет — FVector2f UV = UVOverlay->GetElement(eid);
569   Записывает в UV.X значение 1.0 - UV.X
570   Записывает в UV.Y значение 1.0 - UV.Y
571   Вызывает UVOverlay->SetElement(eid, UV)
573 Вызывает PlaneMesh->UpdatePreview(&Mesh)
575 Записывает в BrushIndicatorMaterial значение ToolSetupUtil::GetDefaultBrushAlphaMaterial(GetToolManager())
576 Если (BrushIndicatorMaterial)
578   Вызывает PlaneMesh->SetMaterial(BrushIndicatorMaterial)
582 Вызывает Cast<UDynamicMeshComponent>(PlaneMesh->GetRootComponent())->SetEnableRaytracing(false)
583 Вызывает PlaneMesh->SetShadowsEnabled(false)
585 Возвращает PlaneMesh
```

<a id="sym-667385"></a>

## UMeshVertexSculptTool::InitializeIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 588 · function

```
void UMeshVertexSculptTool::InitializeIndicator()
```

AST · строки 588–593

```
590 Вызывает UMeshSculptToolBase::InitializeIndicator()
592 Записывает в BrushIndicator->bDrawRadiusCircle значение true
```

<a id="sym-667386"></a>

## UMeshVertexSculptTool::SetActiveBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 595 · function

```
void UMeshVertexSculptTool::SetActiveBrushType(int32 Identifier)
```

AST · строки 595–606

```
597 Если (SculptProperties->PrimaryBrushID != Identifier)
599   Записывает в SculptProperties->PrimaryBrushID значение Identifier
600   Вызывает UpdateBrushType(SculptProperties->PrimaryBrushID)
601   Вызывает SculptProperties->SilentUpdateWatched()
```

<a id="sym-667387"></a>

## UMeshVertexSculptTool::SetActiveFalloffType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 608 · function

```
void UMeshVertexSculptTool::SetActiveFalloffType(int32 Identifier)
```

AST · строки 608–620

```
610 Объявляет — EMeshSculptFalloffType NewFalloffType = static_cast<EMeshSculptFalloffType>(Identifier);
611 Если (SculptProperties->PrimaryFalloffType != NewFalloffType)
613   Записывает в SculptProperties->PrimaryFalloffType значение NewFalloffType
614   Вызывает SetPrimaryFalloffType(SculptProperties->PrimaryFalloffType)
615   Вызывает SculptProperties->SilentUpdateWatched()
```

<a id="sym-667388"></a>

## UMeshVertexSculptTool::SetRegionFilterType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 622 · function

```
void UMeshVertexSculptTool::SetRegionFilterType(int32 Identifier)
```

AST · строки 622–625

```
624 Записывает в SculptProperties->BrushFilter значение static_cast<EMeshVertexSculptBrushFilterType>(Identifier)
```

<a id="sym-667389"></a>

## UMeshVertexSculptTool::OnBeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 628 · function

```
void UMeshVertexSculptTool::OnBeginStroke(const FRay & WorldRay)
```

AST · строки 628–691

```
630 Вызывает WaitForPendingUndoRedoUpdate()
632 Вызывает UpdateBrushPosition(WorldRay)
634 Объявляет — const FFrame3d LocalFrame = GetSymmetricBrushFrameLocal();
635 Объявляет — const FFrame3d WorldFrame = GetSymmetricBrushFrameWorld();
637 Объявляет — bool bUpdatedROI = false;
638 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
639 Объявляет — FMeshSculptBrushOp::EReferencePlaneType ReferencePlaneType = UseBrushOp->GetReferencePlaneType();
640 Если (ReferencePlaneType == FMeshSculptBrushOp::EReferencePlaneType::InitialROI || ReferencePlaneType == FMeshSculptBrushOp::EReferencePlaneType::InitialROI_ViewAligned)
643   Записывает в bUpdatedROI значение true
644   Вызывает UpdateROI(LocalFrame)
645   Вызывает UpdateStrokeReferencePlaneForROI(LocalFrame, TriangleROIArray, ReferencePlaneType == FMeshSculptBrushOp::EReferencePlaneType::InitialROI_ViewAligned)
648 Иначе
648   Если (ReferencePlaneType == FMeshSculptBrushOp::EReferencePlaneType::WorkPlane)
650     Вызывает UpdateStrokeReferencePlaneFromWorkPlane()
653 Если (UseBrushOp->GetROIUpdateType() == FMeshSculptBrushOp::EROIUpdateType::UseInitial)
655   Если (!bUpdatedROI)
657     Записывает в bUpdatedROI значение true
658     Вызывает UpdateROI(LocalFrame)
663 Записывает в LastStamp.WorldFrame значение WorldFrame
664 Записывает в LastStamp.LocalFrame значение LocalFrame
665 Записывает в LastStamp.Radius значение GetCurrentBrushRadius()
666 Записывает в LastStamp.Falloff значение GetCurrentBrushFalloff()
667 Записывает в LastStamp.Direction значение GetInInvertStroke() ? -1.0 : 1.0
668 Записывает в LastStamp.Depth значение GetCurrentBrushDepth()
669 Записывает в LastStamp.Power значение GetActiveBrushStrength()
670 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
672 Записывает в PreviousRayDirection значение FVector3d::ZeroVector
674 Записывает в LastStamp.PrevLocalFrame значение LastStamp.LocalFrame
675 Записывает в LastStamp.PrevWorldFrame значение LastStamp.WorldFrame
677 Записывает в InitialStrokeTriangleID значение -1
678 Записывает в InitialStrokeTriangleID значение GetBrushTriangleID()
680 Объявляет — FSculptBrushOptions SculptOptions;
682 Записывает в SculptOptions.ConstantReferencePlane значение GetCurrentStrokeReferencePlane()
684 Вызывает UseBrushOp->ConfigureOptions(SculptOptions)
685 Вызывает UseBrushOp->BeginStroke(GetSculptMesh(), LastStamp, VertexROI)
687 Вызывает AccumulatedTriangleROI.Reset()
690 Вызывает BeginChange()
```

<a id="sym-667390"></a>

## UMeshVertexSculptTool::OnEndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 693 · function

```
void UMeshVertexSculptTool::OnEndStroke()
```

AST · строки 693–702

```
696 Записывает в bTargetDirty значение true
698 Вызывает GetActiveBrushOp()->EndStroke(GetSculptMesh(), LastStamp, VertexROI)
701 Вызывает EndChange()
```

<a id="sym-667391"></a>

## UMeshVertexSculptTool::OnCancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 705 · function

```
void UMeshVertexSculptTool::OnCancelStroke()
```

AST · строки 705–713

```
707 Вызывает GetActiveBrushOp()->CancelStroke()
709 Операция — delete ActiveVertexChange
710 Записывает в ActiveVertexChange значение nullptr
712 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-667392"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 718 · function

```
void UMeshVertexSculptTool::ComputeVertexAndTriangleROI(const FFrame3d & LocalFrame)
```

AST · строки 718–976

```
720 Если (RequireConnectivityToHitPointInStamp() // It's possible for LastBrushTriangleID to be null if we started a stroke and brushed off the // edge of the mesh. && LastBrushTriangleID == IndexConstants::InvalidID)
728   Вызывает WaitForPendingStampUpdateConst()
730   Вызывает VertexROI.Reset()
731   Вызывает TriangleROIArray.Reset()
732   Вызывает SymmetricVertexROI.Reset()
733   Завершает вызов без значения
736 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
737 Объявляет — FVector3d BrushPos = LocalFrame.Origin;
740 Объявляет — float RadiusSqr = GetCurrentBrushRadius() * GetCurrentBrushRadius();
742 Объявляет — TFunction<bool(int32 Vid)> IsVertInBrush = [Mesh, &BrushPos, RadiusSqr](int32 Vid) { return DistanceSquared(BrushPos, Mesh->GetVertexRef(Vid)) < RadiusSqr; };
748 Объявляет — FAxisAlignedBox3d BrushBox( BrushPos - GetCurrentBrushRadius() * FVector3d::One(), BrushPos + GetCurrentBrushRadius() * FVector3d::One());
753 Объявляет — TFunction<bool(const FAxisAlignedBox3d&)> BoundsPredicateFunc;
757 Объявляет — TUniquePtr<FMeshSculptBrushOp>& CurrentBrush = GetActiveBrushOp();
758 Если (CurrentBrush && (CurrentBrush->GetBrushRegionType() == FMeshSculptBrushOp::EBrushRegionType::InfiniteCylinder || CurrentBrush->GetBrushRegionType() == FMeshSculptBrushOp::EBrushRegionType::CylinderOnSphere))
762   Объявляет — double CylinderRadius = GetCurrentBrushRadius();
763   Объявляет — double CylinderHeight = UE_LARGE_WORLD_MAX;
765   Объявляет — FVector3d CylinderCenter, CylinderAxis;
766   Если (CurrentBrush->GetBrushRegionType() == FMeshSculptBrushOp::EBrushRegionType::InfiniteCylinder)
768     Записывает в CylinderCenter значение BrushPos
769     Записывает в CylinderAxis значение LocalFrame.Z()
772     Объявляет — FLine3d CylinderLine(CylinderCenter, CylinderAxis);
773     Записывает в IsVertInBrush значение [Mesh, CylinderLine, RadiusSqr](int32 Vid) { return CylinderLine.DistanceSquared(Mesh->GetVertexRef(Vid)) < RadiusSqr; }
778   Иначе
780     Объявляет — FVector3d SphereCenter = GizmoProperties ? CurTargetTransform.InverseTransformPosition(GizmoProperties->Position) : FVector3d::ZeroVector;
782     Записывает в CylinderAxis значение BrushPos - SphereCenter
783     Если (!CylinderAxis.Normalize())
785       Записывает в CylinderAxis значение FVector3d::UnitZ()
790     Записывает в CylinderHeight значение FMath::Max(InitialBoundsMaxDim, 1000)
791     Записывает в CylinderCenter значение SphereCenter + CylinderAxis * (CylinderHeight / 2)
793     Записывает в IsVertInBrush значение [Mesh, CylinderCenter, CylinderAxis, CylinderHeight, CylinderRadius](int32 Vid) { return UE::Geometry::DoesCylinderContainPoint(CylinderCenter, CylinderAxis, CylinderRadius, CylinderHeight, Mesh->GetVertexRef(Vid)); }
801   Записывает в BrushBox значение FAxisAlignedBox3d::Empty()
802   Вызывает BrushBox.Contain(CylinderCenter + CylinderAxis * (CylinderHeight / 2))
803   Вызывает BrushBox.Contain(CylinderCenter - CylinderAxis * (CylinderHeight / 2))
804   Вызывает BrushBox.Expand(CylinderRadius)
808   Если (CylinderAxis.GetAbsMax() < 1.-UE_DOUBLE_KINDA_SMALL_NUMBER)
810     Объявляет — FLine3d CylinderLine(CylinderCenter, CylinderAxis);
811     Записывает в BoundsPredicateFunc значение [CylinderLine, CylinderRadius](const FAxisAlignedBox3d& CellBounds) { FVector3d BoundsCenter = CellBounds.Center(); double LineDistSq = CylinderLine.DistanceSquared(BoundsCenter); double OverlapRadius = (CylinderRadius + CellBounds.Diagonal().Length() * .5); return LineDistSq <= OverlapRadius * OverlapRadius; }
822 Объявляет — int32 ActiveComponentID = -1;
823 Объявляет — int32 ActiveGroupID = -1;
824 Если (SculptProperties->BrushFilter == EMeshVertexSculptBrushFilterType::Component)
826   Записывает в ActiveComponentID значение (InitialStrokeTriangleID >= 0 && InitialStrokeTriangleID < TriangleComponentIDs.Num()) ? TriangleComponentIDs[InitialStrokeTriangleID] : -1
829 Иначе
829   Если (SculptProperties->BrushFilter == EMeshVertexSculptBrushFilterType::PolyGroup)
831     Записывает в ActiveGroupID значение Mesh->IsTriangle(InitialStrokeTriangleID) ? ActiveGroupSet->GetGroup(InitialStrokeTriangleID) : -1
834 Объявляет — bool bFilterByBoundary = SculptProperties->bLockBoundaries;
837 Объявляет — TArray<int32> VertexQueryBuffer;
839 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_UpdateROI_RangeQuery)
840 Объявляет — auto VertexPredicate = [this, Mesh, &IsVertInBrush, bFilterByBoundary, ActiveComponentID, ActiveGroupID](int32 VID) -> bool { if (!IsVertInBrush(VID)) { return false; } if (bFilterByBoundary && Mesh->IsBoundaryVertex(VID)) { return false; } if (ActiveComponentID >= 0 || ActiveGroupID >= 0) { for (int32 tid : CachedVtxTriConnectivity[VID]) { if (ActiveComponentID >= 0 && TriangleComponentIDs[tid] != ActiveComponentID) { continue; } if (ActiveGroupID >= 0 && ActiveGroupSet->GetGroup(tid) != ActiveGroupID) { continue; } return true; // found a tri matching the group and component filters } return false; // filter(s) were active and didn't find a match } return true; };
868 Если (BoundsPredicateFunc)
870   Вызывает VertexOctree.ParallelRangeQuery(BrushBox, BoundsPredicateFunc, VertexPredicate, VertexQueryBuffer)
872 Иначе
874   Вызывает VertexOctree.ParallelRangeQuery(BrushBox, VertexPredicate, VertexQueryBuffer)
878 Объявляет — auto ShouldExcludeVertex = [Mesh, bFilterByBoundary](int32 VID) { return bFilterByBoundary && Mesh->IsBoundaryVertex(VID); };
881 Вызывает WaitForPendingStampUpdateConst()
885 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_UpdateROI_BuildROI)
887 Если (RequireConnectivityToHitPointInStamp() && ensure(LastBrushTriangleID != IndexConstants::InvalidID))
890   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_UpdateROI_BuildROI_FindConnectedComponents)
893   Вызывает VertexROILookup.Initialize(Mesh->MaxVertexID())
894   Перебор — for (int32 VID : VertexQueryBuffer)
896     Вызывает VertexROILookup.Add(VID)
901   Объявляет — FIndex3i HitTriVids = Mesh->GetTriangle(LastBrushTriangleID);
902   Объявляет — TArray<int32> SeedVids;
903   Цикл — for (int i = 0; i < 3; ++i)
905     Если (VertexROILookup.Contains(HitTriVids[i]))
907       Вызывает SeedVids.Add(HitTriVids[i])
912   Объявляет — TArray<int32> LocalQueue;
913   Вызывает LocalQueue.Append(SeedVids)
915   Вызывает VertexROIBuilder.Initialize(Mesh->MaxVertexID())
916   Перебор — for (int32 InputValue : SeedVids)
918     Вызывает VertexROIBuilder.Add(InputValue)
921   Цикл с условием — while (LocalQueue.Num() > 0)
923     Объявляет — int32 CurVertexID = LocalQueue.Pop(EAllowShrinking::No);
925     Перебор — for (int32 NbrVertexID : CachedVtxVtxConnectivity[CurVertexID])
927       Если (!VertexROIBuilder.Contains(NbrVertexID) && VertexROILookup.Contains(NbrVertexID))
929         Вызывает LocalQueue.Add(NbrVertexID)
930         Вызывает VertexROIBuilder.Add(NbrVertexID)
935   Вызывает VertexROIBuilder.SwapValuesWith(VertexROI)
937 Иначе
939   Записывает в VertexROI значение MoveTemp(VertexQueryBuffer)
942 Если (bApplySymmetry)
944   Вызывает SymmetricVertexROI.Reset()
945   Вызывает Symmetry->GetMirrorVertexROI(VertexROI, SymmetricVertexROI, true, ShouldExcludeVertex)
949 Вызывает TriangleROIBuilder.Initialize(Mesh->MaxTriangleID())
951 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_UpdateROI_BuildROI_ConvertToTriangles)
952 Перебор — for (int32 VID : VertexROI)
954   Перебор — for (int32 TID : CachedVtxTriConnectivity[VID])
956     Вызывает TriangleROIBuilder.Add(TID)
960 Если (bApplySymmetry)
962   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_UpdateROI_BuildROI_ConvertSymmetricROIToTriangles)
963   Перебор — for (int32 VID : SymmetricVertexROI)
965     Если (Mesh->IsVertex(VID))
967       Перебор — for (int32 TID : CachedVtxTriConnectivity[VID])
969         Вызывает TriangleROIBuilder.Add(TID)
974 Вызывает TriangleROIBuilder.SwapValuesWith(TriangleROIArray)
```

<a id="sym-667393"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 743 · function

```
UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91702(int32 Vid)
```

Лямбда AST · строки 743–745

```
742 Захват лямбды — [Mesh, &BrushPos, RadiusSqr]
744 Возвращает DistanceSquared(BrushPos, Mesh->GetVertexRef(Vid)) < RadiusSqr
```

<a id="sym-667394"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 774 · function

```
UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91802(int32 Vid)
```

Лямбда AST · строки 774–776

```
773 Захват лямбды — [Mesh, CylinderLine, RadiusSqr]
775 Возвращает CylinderLine.DistanceSquared(Mesh->GetVertexRef(Vid)) < RadiusSqr
```

<a id="sym-667395"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 794 · function

```
UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91902(int32 Vid)
```

Лямбда AST · строки 794–797

```
793 Захват лямбды — [Mesh, CylinderCenter, CylinderAxis, CylinderHeight, CylinderRadius]
795 Возвращает UE::Geometry::DoesCylinderContainPoint(CylinderCenter, CylinderAxis, CylinderRadius, CylinderHeight, Mesh->GetVertexRef(Vid))
```

<a id="sym-667396"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 812 · function

```
UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91a02(const FAxisAlignedBox3d& CellBounds)
```

Лямбда AST · строки 812–817

```
811 Захват лямбды — [CylinderLine, CylinderRadius]
813 Объявляет — FVector3d BoundsCenter = CellBounds.Center();
814 Объявляет — double LineDistSq = CylinderLine.DistanceSquared(BoundsCenter);
815 Объявляет — double OverlapRadius = (CylinderRadius + CellBounds.Diagonal().Length() * .5);
816 Возвращает LineDistSq <= OverlapRadius * OverlapRadius
```

<a id="sym-667397"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 841 · function

```
bool UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91b02(int32 VID)
```

Лямбда AST · строки 841–867

```
840 Захват лямбды — [this, Mesh, &IsVertInBrush, bFilterByBoundary, ActiveComponentID, ActiveGroupID]
842 Если (!IsVertInBrush(VID))
844   Возвращает false
846 Если (bFilterByBoundary && Mesh->IsBoundaryVertex(VID))
848   Возвращает false
850 Если (ActiveComponentID >= 0 || ActiveGroupID >= 0)
852   Перебор — for (int32 tid : CachedVtxTriConnectivity[VID])
854     Если (ActiveComponentID >= 0 && TriangleComponentIDs[tid] != ActiveComponentID)
856       Переходит к следующей итерации — continue;
858     Если (ActiveGroupID >= 0 && ActiveGroupSet->GetGroup(tid) != ActiveGroupID)
860       Переходит к следующей итерации — continue;
862     Возвращает true
864   Возвращает false
866 Возвращает true
```

<a id="sym-667398"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 878 · function

```
UMeshVertexSculptTool::ComputeVertexAndTriangleROI::__anondf839af91c02(int32 VID)
```

Лямбда AST · строки 878–878

```
878 Захват лямбды — [Mesh, bFilterByBoundary]
878 Возвращает bFilterByBoundary && Mesh->IsBoundaryVertex(VID)
```

<a id="sym-667399"></a>

## UMeshVertexSculptTool::PrepROIVertPositionBuffers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 980 · function

```
void UMeshVertexSculptTool::PrepROIVertPositionBuffers()
```

AST · строки 980–1005

```
982 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
984 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DynamicMeshSculptTool_UpdateROI_4ROI)
985 Объявляет — int32 ROISize = VertexROI.Num();
986 Вызывает ROIPositionBuffer.SetNum(ROISize, EAllowShrinking::No)
987 Вызывает ROIPrevPositionBuffer.SetNum(ROISize, EAllowShrinking::No)
988 Вызывает ParallelFor(ROISize, [&](int i) { ROIPrevPositionBuffer[i] = Mesh->GetVertexRef(VertexROI[i]); })
993 Если (bApplySymmetry)
995   Вызывает SymmetricROIPositionBuffer.SetNum(ROISize, EAllowShrinking::No)
996   Вызывает SymmetricROIPrevPositionBuffer.SetNum(ROISize, EAllowShrinking::No)
997   Вызывает ParallelFor(ROISize, [&](int i) { if ( Mesh->IsVertex(SymmetricVertexROI[i]) ) { SymmetricROIPrevPositionBuffer[i] = Mesh->GetVertexRef(SymmetricVertexROI[i]); } })
```

<a id="sym-667400"></a>

## UMeshVertexSculptTool::PrepROIVertPositionBuffers::__anondf839af91d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 989 · function

```
UMeshVertexSculptTool::PrepROIVertPositionBuffers::__anondf839af91d02(int i)
```

Лямбда AST · строки 989–991

```
988 Захват лямбды — [&]
990 Записывает в ROIPrevPositionBuffer[i] значение Mesh->GetVertexRef(VertexROI[i])
```

<a id="sym-667401"></a>

## UMeshVertexSculptTool::PrepROIVertPositionBuffers::__anondf839af91e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 998 · function

```
UMeshVertexSculptTool::PrepROIVertPositionBuffers::__anondf839af91e02(int i)
```

Лямбда AST · строки 998–1003

```
997 Захват лямбды — [&]
999 Если ( Mesh->IsVertex(SymmetricVertexROI[i]) )
1001   Записывает в SymmetricROIPrevPositionBuffer[i] значение Mesh->GetVertexRef(SymmetricVertexROI[i])
```

<a id="sym-667402"></a>

## UMeshVertexSculptTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1007 · function

```
void UMeshVertexSculptTool::UpdateROI(const FVector3d & BrushPos)
```

AST · строки 1007–1010

```
1009 Вызывает UpdateROI(FFrame3d(BrushPos))
```

<a id="sym-667403"></a>

## UMeshVertexSculptTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1012 · function

```
void UMeshVertexSculptTool::UpdateROI(const FFrame3d & LocalFrame)
```

AST · строки 1012–1018

```
1014 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_UpdateROI)
1016 Вызывает ComputeVertexAndTriangleROI(LocalFrame)
1017 Вызывает PrepROIVertPositionBuffers()
```

<a id="sym-667404"></a>

## UMeshVertexSculptTool::UpdateStampPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1025 · function

```
bool UMeshVertexSculptTool::UpdateStampPosition(const FRay & WorldRay)
```

AST · строки 1025–1086

```
1027 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_UpdateStampPosition)
1029 Вызывает CalculateBrushRadius()
1031 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1033 Записывает в bMouseMoved значение (PreviousRayDirection - WorldRay.Direction).SquaredLength() > FMathd::ZeroTolerance
1036 Если (bMouseMoved || !UseBrushOp->UseLastStampFrameOnZeroMovement())
1038   Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1039   Выбор ветви — switch (TargetType)
1041     Ветка ESculptBrushOpTargetType::SculptMesh
1042       Вызывает UpdateBrushPositionOnSculptMesh(WorldRay, true)
1043       Выходит из ближайшего цикла или switch — break;
1044     Ветка ESculptBrushOpTargetType::TargetMesh
1045       Вызывает UpdateBrushPositionOnTargetMesh(WorldRay, true)
1046       Выходит из ближайшего цикла или switch — break;
1047     Ветка ESculptBrushOpTargetType::ActivePlane
1048       Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
1049       Выходит из ближайшего цикла или switch — break;
1053   Вызывает RealignBrush(UseBrushOp->GetStampAlignmentType())
1056 Записывает в CurrentStamp значение LastStamp
1058 Записывает в CurrentStamp.DeltaTime значение 0.03
1059 Записывает в CurrentStamp.WorldFrame значение GetSymmetricBrushFrameWorld()
1060 Записывает в CurrentStamp.Radius значение GetActiveBrushRadius()
1061 Записывает в CurrentStamp.LocalFrame значение GetSymmetricBrushFrameLocal()
1062 Записывает в CurrentStamp.Power значение GetActiveBrushStrength()
1064 Если (bHaveBrushAlpha && (AlphaProperties->RotationAngle != 0 || AlphaProperties->bRandomize))
1066   Объявляет — float UseAngle = AlphaProperties->RotationAngle;
1067   Если (AlphaProperties->bRandomize)
1069     Обновляет UseAngle операцией += с (StampRandomStream.GetFraction() - 0.5f) * 2.0f * AlphaProperties->RandomRange
1073   Вызывает CurrentStamp.WorldFrame.Rotate(FQuaterniond(CurrentStamp.WorldFrame.Z(), UseAngle, true))
1074   Вызывает CurrentStamp.LocalFrame.Rotate(FQuaterniond(CurrentStamp.LocalFrame.Z(), UseAngle, true))
1077 Записывает в CurrentStamp.PrevLocalFrame значение LastStamp.LocalFrame
1078 Записывает в CurrentStamp.PrevWorldFrame значение LastStamp.WorldFrame
1080 Если (bMouseMoved)
1082   Записывает в LastMovedStamp значение CurrentStamp
1083   Записывает в PreviousRayDirection значение WorldRay.Direction
1085 Возвращает bMouseMoved || !UseBrushOp->IgnoreZeroMovements()
```

<a id="sym-667405"></a>

## UMeshVertexSculptTool::RealignBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1089 · function

```
void UMeshVertexSculptTool::RealignBrush(FMeshSculptBrushOp::EStampAlignmentType AlignmentType)
```

AST · строки 1089–1118

```
1091 Выбор ветви — switch (AlignmentType)
1093   Ветка FMeshSculptBrushOp::EStampAlignmentType::HitNormal
1095     Выходит из ближайшего цикла или switch — break;
1096   Ветка FMeshSculptBrushOp::EStampAlignmentType::Camera
1097     Вызывает AlignBrushToView()
1098     Выходит из ближайшего цикла или switch — break;
1099   Ветка FMeshSculptBrushOp::EStampAlignmentType::ReferencePlane
1102     Вызывает UpdateBrushFrameWorld(GetBrushFrameWorld().Origin, GizmoProperties ? GizmoProperties->Rotation.GetAxisZ() : FVector3d::UnitZ())
1104     Выходит из ближайшего цикла или switch — break;
1105   Ветка FMeshSculptBrushOp::EStampAlignmentType::ReferenceSphere
1107     Объявляет — FVector3d BrushLocation = GetBrushFrameWorld().Origin;
1108     Объявляет — FVector3d SphereCenter = GizmoProperties ? GizmoProperties->Position : FVector3d::ZeroVector;
1109     Объявляет — FVector3d NormalToUse = BrushLocation - SphereCenter;
1110     Если (!NormalToUse.Normalize())
1112       Записывает в NormalToUse значение FVector3d::UnitZ()
1114     Вызывает UpdateBrushFrameWorld(BrushLocation, NormalToUse)
1115     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667406"></a>

## UMeshVertexSculptTool::CanUpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1120 · function

```
bool UMeshVertexSculptTool::CanUpdateBrushType() const
```

Результат определяет оператор == для левого операнда DefaultPrimaryBrushID и правого операнда -1.

AST · строки 1120–1123

```
1122 Возвращает DefaultPrimaryBrushID == -1
```

<a id="sym-667407"></a>

## UMeshVertexSculptTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1125 · function

```
TFuture<void> UMeshVertexSculptTool::ApplyStamp()
```

AST · строки 1125–1256

```
1127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_ApplyStamp)
1129 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1131 Объявляет — FSculptBrushStamp* StampToUse = &CurrentStamp;
1134 Если (UseBrushOp->WantsStampRegionPlane())
1136   Записывает в StampToUse->RegionPlane значение ComputeStampRegionPlane(StampToUse->LocalFrame, TriangleROIArray, true, false, false)
1140 Если (bHaveBrushAlpha)
1142   Записывает в StampToUse->StampAlphaFunc значение [this](const FSculptBrushStamp& Stamp, const FVector3d& Position) { return this->SampleBrushAlpha(Stamp, Position); }
1149 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1151 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_ApplyStamp_Apply)
1153 Объявляет — FDynamicMesh3* MeshForBrush = Mesh;
1154 Если (UseBrushOp->GetStampInputMeshType() == FMeshSculptBrushOp::EStampInputMeshType::BaseMesh)
1156   Записывает в MeshForBrush значение GetBaseMesh()
1159 Вызывает UseBrushOp->ApplyStamp(MeshForBrush, *StampToUse, VertexROI, ROIPositionBuffer)
1163 Записывает в StampToUse->StampAlphaFunc значение nullptr
1167 Если (bApplySymmetry)
1170   Вызывает Symmetry->ApplySymmetryPlaneConstraints(VertexROI, ROIPositionBuffer)
1176   Объявляет — const int32 NumV = ROIPositionBuffer.Num();
1177   Вызывает ParallelFor(NumV, [&](int32 k) { int VertIdx = VertexROI[k]; const FVector3d& NewPos = ROIPositionBuffer[k]; Mesh->SetVertex(VertIdx, NewPos, false); })
1185   Вызывает Symmetry->ComputeSymmetryConstrainedPositions(VertexROI, SymmetricVertexROI, ROIPositionBuffer, SymmetricROIPositionBuffer)
1189 Объявляет — TFuture<void> SaveVertexFuture;
1190 Если (ActiveVertexChange != nullptr)
1192   Записывает в SaveVertexFuture значение Async(VertexSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_SyncMeshWithPositionBuffer_UpdateChange); const int32 NumV = ROIPositionBuffer.Num(); for (int k = 0; k < NumV; ++k) { int VertIdx = VertexROI[k]; ActiveVertexChange->UpdateVertex(VertIdx, ROIPrevPositionBuffer[k], ROIPositionBuffer[k]); } if (bApplySymmetry) { int32 NumSymV = SymmetricVertexROI.Num(); for (int32 k = 0; k < NumSymV; ++k) { if (SymmetricVertexROI[k] >= 0) { ActiveVertexChange->UpdateVertex(SymmetricVertexROI[k], SymmetricROIPrevPositionBuffer[k], SymmetricROIPositionBuffer[k]); } } } })
1219 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_ApplyStamp_Sync)
1220 Объявляет — const int32 NumV = ROIPositionBuffer.Num();
1224 Если (bApplySymmetry == false)
1226   Вызывает ParallelFor(NumV, [&](int32 k) { int VertIdx = VertexROI[k]; const FVector3d& NewPos = ROIPositionBuffer[k]; Mesh->SetVertex(VertIdx, NewPos, false); })
1235 Если (bApplySymmetry)
1237   Вызывает ParallelFor(NumV, [&](int32 k) { int VertIdx = SymmetricVertexROI[k]; if (Mesh->IsVertex(VertIdx)) { const FVector3d& NewPos = SymmetricROIPositionBuffer[k]; Mesh->SetVertex(VertIdx, NewPos, false); } })
1248 Вызывает Mesh->UpdateChangeStamps(true, false)
1251 Записывает в LastStamp значение *StampToUse
1252 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
1255 Возвращает SaveVertexFuture
```

<a id="sym-667408"></a>

## UMeshVertexSculptTool::ApplyStamp::__anondf839af91f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1143 · function

```
UMeshVertexSculptTool::ApplyStamp::__anondf839af91f02(const FSculptBrushStamp& Stamp, const FVector3d& Position)
```

Лямбда AST · строки 1143–1145

```
1142 Захват лямбды — [this]
1144 Возвращает this->SampleBrushAlpha(Stamp, Position)
```

<a id="sym-667409"></a>

## UMeshVertexSculptTool::ApplyStamp::__anondf839af92002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1178 · function

```
UMeshVertexSculptTool::ApplyStamp::__anondf839af92002(int32 k)
```

Лямбда AST · строки 1178–1182

```
1177 Захват лямбды — [&]
1179 Объявляет — int VertIdx = VertexROI[k];
1180 Объявляет — const FVector3d& NewPos = ROIPositionBuffer[k];
1181 Вызывает Mesh->SetVertex(VertIdx, NewPos, false)
```

<a id="sym-667410"></a>

## UMeshVertexSculptTool::ApplyStamp::__anondf839af92102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1193 · function

```
UMeshVertexSculptTool::ApplyStamp::__anondf839af92102()
```

Лямбда AST · строки 1193–1214

```
1192 Захват лямбды — [this]
1194 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_SyncMeshWithPositionBuffer_UpdateChange)
1195 Объявляет — const int32 NumV = ROIPositionBuffer.Num();
1196 Цикл — for (int k = 0; k < NumV; ++k)
1198   Объявляет — int VertIdx = VertexROI[k];
1199   Вызывает ActiveVertexChange->UpdateVertex(VertIdx, ROIPrevPositionBuffer[k], ROIPositionBuffer[k])
1202 Если (bApplySymmetry)
1204   Объявляет — int32 NumSymV = SymmetricVertexROI.Num();
1205   Цикл — for (int32 k = 0; k < NumSymV; ++k)
1207     Если (SymmetricVertexROI[k] >= 0)
1209       Вызывает ActiveVertexChange->UpdateVertex(SymmetricVertexROI[k], SymmetricROIPrevPositionBuffer[k], SymmetricROIPositionBuffer[k])
```

<a id="sym-667411"></a>

## UMeshVertexSculptTool::ApplyStamp::__anondf839af92202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1227 · function

```
UMeshVertexSculptTool::ApplyStamp::__anondf839af92202(int32 k)
```

Лямбда AST · строки 1227–1231

```
1226 Захват лямбды — [&]
1228 Объявляет — int VertIdx = VertexROI[k];
1229 Объявляет — const FVector3d& NewPos = ROIPositionBuffer[k];
1230 Вызывает Mesh->SetVertex(VertIdx, NewPos, false)
```

<a id="sym-667412"></a>

## UMeshVertexSculptTool::ApplyStamp::__anondf839af92302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1238 · function

```
UMeshVertexSculptTool::ApplyStamp::__anondf839af92302(int32 k)
```

Лямбда AST · строки 1238–1245

```
1237 Захват лямбды — [&]
1239 Объявляет — int VertIdx = SymmetricVertexROI[k];
1240 Если (Mesh->IsVertex(VertIdx))
1242   Объявляет — const FVector3d& NewPos = SymmetricROIPositionBuffer[k];
1243   Вызывает Mesh->SetVertex(VertIdx, NewPos, false)
```

<a id="sym-667413"></a>

## UMeshVertexSculptTool::IsHitTriangleBackFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1261 · function

```
bool UMeshVertexSculptTool::IsHitTriangleBackFacing(int32 TriangleID,const FDynamicMesh3 * QueryMesh) const
```

AST · строки 1261–1276

```
1263 Если (TriangleID != IndexConstants::InvalidID)
1265   Объявляет — FViewCameraState StateOut;
1266   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1267   Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
1269   Объявляет — FVector3d Normal, Centroid;
1270   Объявляет — double Area;
1271   Вызывает QueryMesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
1273   Возвращает (Normal.Dot((Centroid - LocalEyePosition)) >= 0)
1275 Возвращает false
```

<a id="sym-667414"></a>

## UMeshVertexSculptTool::FindHitSculptMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1279 · function

```
int32 UMeshVertexSculptTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1279–1292

```
1282 Вызывает WaitForPendingStampUpdateConst()
1284 Вызывает WaitForPendingUndoRedoUpdate()
1286 Объявляет — int32 HitTID = Octree.FindNearestHitObject(LocalRay);
1287 Если (GetBrushCanHitBackFaces() == false && IsHitTriangleBackFacing(HitTID, GetSculptMesh()))
1289   Записывает в HitTID значение IndexConstants::InvalidID
1291 Возвращает HitTID
```

<a id="sym-667415"></a>

## UMeshVertexSculptTool::FindHitTargetMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1294 · function

```
int32 UMeshVertexSculptTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1294–1302

```
1296 Объявляет — int32 HitTID = BaseMeshSpatial.FindNearestHitObject(LocalRay);
1297 Если (GetBrushCanHitBackFaces() == false && IsHitTriangleBackFacing(HitTID, GetBaseMesh()))
1299   Записывает в HitTID значение IndexConstants::InvalidID
1301 Возвращает HitTID
```

<a id="sym-667416"></a>

## UMeshVertexSculptTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1306 · function

```
bool UMeshVertexSculptTool::UpdateBrushPosition(const FRay & WorldRay)
```

AST · строки 1306–1332

```
1308 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1310 Объявляет — bool bHit = false;
1311 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1312 Выбор ветви — switch (TargetType)
1314   Ветка ESculptBrushOpTargetType::SculptMesh
1315     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1316     Выходит из ближайшего цикла или switch — break;
1317   Ветка ESculptBrushOpTargetType::TargetMesh
1318     Записывает в bHit значение UpdateBrushPositionOnTargetMesh(WorldRay, false)
1319     Выходит из ближайшего цикла или switch — break;
1320   Ветка ESculptBrushOpTargetType::ActivePlane
1322     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1323     Выходит из ближайшего цикла или switch — break;
1326 Если (bHit)
1328   Вызывает RealignBrush(UseBrushOp->GetStampAlignmentType())
1331 Возвращает bHit
```

<a id="sym-667417"></a>

## UMeshVertexSculptTool::UpdateHoverStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1337 · function

```
void UMeshVertexSculptTool::UpdateHoverStamp(const FFrame3d & StampFrameWorld)
```

AST · строки 1337–1345

```
1339 Объявляет — FFrame3d HoverFrame = StampFrameWorld;
1340 Если (bHaveBrushAlpha && (AlphaProperties->RotationAngle != 0))
1342   Вызывает HoverFrame.Rotate(FQuaterniond(HoverFrame.Z(), AlphaProperties->RotationAngle, true))
1344 Вызывает UMeshSculptToolBase::UpdateHoverStamp(HoverFrame)
```

<a id="sym-667418"></a>

## UMeshVertexSculptTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1347 · function

```
bool UMeshVertexSculptTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1347–1407

```
1350 Записывает в UMeshSurfacePointTool::LastWorldRay значение DevicePos.WorldRay
1352 Записывает в PendingStampBrushID значение SculptProperties->PrimaryBrushID
1353 Если (ensure(InStroke() == false))
1355   Вызывает UpdateBrushPosition(DevicePos.WorldRay)
1357   Если (BrushIndicatorMaterial)
1359     Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffRatio"), GetCurrentBrushFalloff())
1361     Выбор ветви — switch (SculptProperties->PrimaryFalloffType)
1363       Ветка default
1364       Ветка EMeshSculptFalloffType::Smooth
1365       Ветка EMeshSculptFalloffType::BoxSmooth
1366         Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffMode"), 0.0f)
1367         Выходит из ближайшего цикла или switch — break;
1368       Ветка EMeshSculptFalloffType::Linear
1369       Ветка EMeshSculptFalloffType::BoxLinear
1370         Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffMode"), 0.3333333f)
1371         Выходит из ближайшего цикла или switch — break;
1372       Ветка EMeshSculptFalloffType::Inverse
1373       Ветка EMeshSculptFalloffType::BoxInverse
1374         Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffMode"), 0.6666666f)
1375         Выходит из ближайшего цикла или switch — break;
1376       Ветка EMeshSculptFalloffType::Round
1377       Ветка EMeshSculptFalloffType::BoxRound
1378         Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffMode"), 1.0f)
1379         Выходит из ближайшего цикла или switch — break;
1382     Выбор ветви — switch (SculptProperties->PrimaryFalloffType)
1384       Ветка default
1385       Ветка EMeshSculptFalloffType::Smooth
1386       Ветка EMeshSculptFalloffType::Linear
1387       Ветка EMeshSculptFalloffType::Inverse
1388       Ветка EMeshSculptFalloffType::Round
1389         Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffShape"), 0.0f)
1390         Выходит из ближайшего цикла или switch — break;
1391       Ветка EMeshSculptFalloffType::BoxSmooth
1392       Ветка EMeshSculptFalloffType::BoxLinear
1393       Ветка EMeshSculptFalloffType::BoxInverse
1394       Ветка EMeshSculptFalloffType::BoxRound
1395         Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffShape"), 1.0f)
1399     Объявляет — FLinearColor IndicatorColor;
1400     Вызывает BrushIndicatorMaterial->GetVectorParameterDefaultValue(TEXT("IndicatorColor"), IndicatorColor)
1401     Записывает в IndicatorColor.A значение SculptProperties->StampOpacity
1402     Вызывает BrushIndicatorMaterial->SetVectorParameterValue(TEXT("IndicatorColor"), IndicatorColor)
1406 Возвращает true
```

<a id="sym-667419"></a>

## UMeshVertexSculptTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1410 · function

```
void UMeshVertexSculptTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1410–1424

```
1412 Вызывает UMeshSculptToolBase::Render(RenderAPI)
1415 Если (bApplySymmetry)
1417   Объявляет — FToolDataVisualizer Visualizer;
1418   Вызывает Visualizer.BeginFrame(RenderAPI)
1419   Объявляет — FVector3d MirrorPoint = CurTargetTransform.TransformPosition( Symmetry->GetMirroredPosition(HoverStamp.LocalFrame.Origin));
1421   Вызывает Visualizer.DrawPoint(MirrorPoint, FLinearColor(1.0f, 0.1f, 0.1f, 1), 5.0f, false)
1422   Вызывает Visualizer.EndFrame()
```

<a id="sym-667420"></a>

## UMeshVertexSculptTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1427 · function

```
void UMeshVertexSculptTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1427–1434

```
1429 Вызывает Super::DrawHUD(Canvas, RenderAPI)
1430 Если (BrushEditBehavior.IsValid())
1432   Вызывает BrushEditBehavior->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-667421"></a>

## VertexSculptAsyncHelpers::ChainedAsync

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1439 · function

```
TFuture<decltype(Forward<CallableType> (Callable)()) > VertexSculptAsyncHelpers::ChainedAsync(TFuture<TGateFutureType> && GateFuture,EAsyncExecution Execution,CallableType && Callable)
```

AST · строки 1439–1443

```
1441 Вызывает GateFuture.Wait()
1442 Возвращает Async(Execution, Callable)
```

<a id="sym-667422"></a>

## UMeshVertexSculptTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1447 · function

```
void UMeshVertexSculptTool::OnTick(float DeltaTime)
```

AST · строки 1447–1670

```
1449 Вызывает UMeshSculptToolBase::OnTick(DeltaTime)
1451 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick)
1454 Вызывает WaitForPendingUndoRedoUpdate()
1457 Если (bCachedFreezeTarget != SculptProperties->bFreezeTarget)
1459   Вызывает UpdateBaseMesh(nullptr)
1460   Записывает в bTargetDirty значение false
1463 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1464 Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
1465 Объявляет — const bool bUsingOverlayNormalsOut = Normals != nullptr;
1466 Объявляет — TFuture<void> AccumulateROI;
1467 Объявляет — TFuture<void> NormalsROI;
1468 Объявляет — TArray<TArray<int>> TriangleROIArrays;
1469 Объявляет — FUniqueIndexSet TriangleROISet;
1471 Объявляет — auto PreExecuteStampOperation = [this, Mesh, &TriangleROISet](int StampCount) { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_PreStrokeUpdate); // need to make sure previous stamp finished WaitForPendingStampUpdateConst(); TriangleROISet.Initialize(Mesh->TriangleCount(), (Mesh->TriangleCount() * 0.1) ); };
1481 Объявляет — auto ExecuteStampOperation = [this, Mesh, bUsingOverlayNormalsOut, &AccumulateROI, &NormalsROI, &TriangleROISet](int StampIndex, const FRay& StampRay) { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_StrokeUpdate); { if (GetActiveBrushOp()->GetROIUpdateType() == FMeshSculptBrushOp::EROIUpdateType::UpdatePerStamp) { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_UpdateROI); // update sculpt ROI UpdateROI(CurrentStamp.LocalFrame); } } // Instead of figuring out which triangles are unique here, we're going to simply accumulate the stamp ROIs in place
		{
			TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_AccumROIWrapper);
			AccumulateROI = VertexSculptAsyncHelpers::ChainedAsync(MoveTemp(AccumulateROI), VertexSculptToolAsyncExecTarget, [this, StampIndex, &TriangleROISet, TriangleROIArrayCopy = TriangleROIArray]()
				{
					TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_AccumROI);
					for (const int& Tid : TriangleROIArrayCopy)
					{
						TriangleROISet.Add(Tid);
					}
				});
		}

		// need to make sure previous stamp finished
		WaitForPendingStampUpdateConst();

		// Nathan - Hypothetically we can apply more than one stamp at a time, but this would require
		// understanding which stamps do and don't overlap. Any non-overlapping stamps technically // could be applied in parallel. TFuture<void> UpdateChangeFuture; { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_ApplyStamp); UpdateChangeFuture = ApplyStamp(); } { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_ApplyStampWait); UpdateChangeFuture.Wait(); } };
1524 Объявляет — auto PostExecuteStampOperation = [this, Mesh, bUsingOverlayNormalsOut, &AccumulateROI, &NormalsROI, &TriangleROISet]() { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_PostStrokeUpdate); // NOTE: you might try to speculatively do the octree remove here, to save doing it later on Reinsert(). // This will not improve things, as Reinsert() checks if it needs to actually re-insert, which avoids many // removes, and does much of the work of Remove anyway. // // begin octree rebuild calculation if (!MeshVertexSculptToolLocals::DisableOctreeUpdates->GetBool()) { // We've run into cases where we got to here before the previous octree future finished
			//  executing, so make sure that the previous one is done.
			WaitForPendingStampUpdateConst();

			StampUpdateOctreeFuture = Async(VertexSculptToolAsyncExecTarget, [this]()
			{
				TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_OctreeReinsert);
				// Vertex octree reinsertion (for next stamp's range query) TFuture<void> VertexOctreeUpdateFuture = Async(VertexSculptToolAsyncExecTarget, [this]() { VertexOctree.ReinsertVertices(VertexROI); if (bApplySymmetry) { const FDynamicMesh3* SculptMesh = GetSculptMesh(); VertexOctree.ReinsertFilteredVertices(SymmetricVertexROI, [SculptMesh](int32 VID) {return !SculptMesh->IsVertex(VID);}); } }); // Triangle octree reinsertion (for hit testing) Octree.ReinsertTrianglesParallel(TriangleROIArray, OctreeUpdateTempBuffer, OctreeUpdateTempFlagBuffer); VertexOctreeUpdateFuture.Wait(); bOctreeUpdated = true; }); } // Prepare list of triangles to process after all stamps are applied AccumulateROI.Wait(); TArray<int> AccumulatedTriangleROIArray; TriangleROISet.SwapValuesWith(AccumulatedTriangleROIArray); // precompute dynamic mesh update info TArray<int32> RenderUpdateSets; FAxisAlignedBox3d RenderUpdateBounds; TFuture<bool> RenderUpdatePrecompute; { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_PrecomputeUpdateMesh); RenderUpdatePrecompute = DynamicMeshComponent->FastNotifyTriangleVerticesUpdated_TryPrecompute( AccumulatedTriangleROIArray, RenderUpdateSets, RenderUpdateBounds); } // recalculate normals. This has to complete before we can update component { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_RecalcNormals); NormalsROI.Wait(); UE::SculptUtil::RecalculateROINormalForTriangles(Mesh, AccumulatedTriangleROIArray, bUsingOverlayNormalsOut); } { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_UpdateMesh); RenderUpdatePrecompute.Wait(); DynamicMeshComponent->FastNotifyTriangleVerticesUpdated_ApplyPrecompute(AccumulatedTriangleROIArray, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals, RenderUpdatePrecompute, RenderUpdateSets, RenderUpdateBounds); GetToolManager()->PostInvalidation(); } AccumulatedTriangleROI.Append(AccumulatedTriangleROIArray); };
1594 Вызывает ProcessPerTickStamps( [this](const FRay& StampRay) -> bool { return UpdateStampPosition(StampRay); }, PreExecuteStampOperation, ExecuteStampOperation, PostExecuteStampOperation)
1600 Если (InStroke() == false && bTargetDirty)
1602   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_UpdateTarget)
1603   Вызывает check(InStroke() == false)
1606   Вызывает UpdateBaseMesh(&AccumulatedTriangleROI)
1607   Вызывает AccumulatedTriangleROI.Reset()
1609   Записывает в bTargetDirty значение false
1613 Если (MeshVertexSculptToolLocals::EnableOctreeVisuals->GetBool())
1615   Если (!OctreeGeometry)
1618     Записывает в OctreeGeometry значение NewObject<UPreviewGeometry>()
1619     Вызывает OctreeGeometry->CreateInWorld(TargetWorld, FTransform())
1622     Вызывает OctreeGeometry->AddPointSet(MeshVertexSculptToolLocals::OctreePointSetID)
1623     Вызывает OctreeGeometry->AddLineSet(MeshVertexSculptToolLocals::OctreeLineSetID)
1626   Объявляет — ULineSetComponent* OctreeLineSet = OctreeGeometry->FindLineSet(MeshVertexSculptToolLocals::OctreeLineSetID);
1628   Если (bOctreeUpdated)
1630     Вызывает OctreeLineSet->Clear()
1632     Если (!CutTree)
1634       Записывает в CutTree значение MakeShared<FDynamicMeshOctree3::FTreeCutSet>(Octree.BuildLevelCutSet(0))
1636     Иначе
1638       Объявляет — TArray<FDynamicMeshOctree3::FCellReference> NewCells;
1639       Вызывает Octree.UpdateLevelCutSet(*CutTree, NewCells)
1642     Объявляет — int ColorSeed = 0;
1643     Перебор — for (const FDynamicMeshOctree3::FCellReference& CellRef : CutTree->CutCells)
1645       Объявляет — FColor CutColor = FColor::MakeRandomSeededColor(ColorSeed++);
1646       Вызывает Octree.CollectTriangles(CellRef, [this, OctreeLineSet, Mesh, &CutColor](int32 Tid) { FVector A, B, C; Mesh->GetTriVertices(Tid, A, B, C); OctreeLineSet->AddLine(A, B, CutColor, 2.0); OctreeLineSet->AddLine(B, C, CutColor, 2.0); OctreeLineSet->AddLine(C, A, CutColor, 2.0); })
1655     Записывает в bOctreeUpdated значение false
1658 Иначе
1660   Если (OctreeGeometry)
1662     Объявляет — ULineSetComponent* OctreeLineSet = OctreeGeometry->FindLineSet(MeshVertexSculptToolLocals::OctreeLineSetID);
1663     Если (bOctreeUpdated)
1665       Вызывает OctreeLineSet->Clear()
```

<a id="sym-667423"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1472 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92402(int StampCount)
```

Лямбда AST · строки 1472–1478

```
1471 Захват лямбды — [this, Mesh, &TriangleROISet]
1473 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_PreStrokeUpdate)
1475 Вызывает WaitForPendingStampUpdateConst()
1477 Вызывает TriangleROISet.Initialize(Mesh->TriangleCount(), (Mesh->TriangleCount() * 0.1) )
```

<a id="sym-667424"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1482 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92502(int StampIndex, const FRay& StampRay)
```

Лямбда AST · строки 1482–1522

```
1481 Захват лямбды — [this, Mesh, bUsingOverlayNormalsOut, &AccumulateROI, &NormalsROI, &TriangleROISet]
1483 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_StrokeUpdate)
1485 Если (GetActiveBrushOp()->GetROIUpdateType() == FMeshSculptBrushOp::EROIUpdateType::UpdatePerStamp)
1487   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_UpdateROI)
1489   Вызывает UpdateROI(CurrentStamp.LocalFrame)
1495 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_AccumROIWrapper)
1496 Записывает в AccumulateROI значение VertexSculptAsyncHelpers::ChainedAsync(MoveTemp(AccumulateROI), VertexSculptToolAsyncExecTarget, [this, StampIndex, &TriangleROISet, TriangleROIArrayCopy = TriangleROIArray]() { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_AccumROI); for (const int& Tid : TriangleROIArrayCopy) { TriangleROISet.Add(Tid); } })
1507 Вызывает WaitForPendingStampUpdateConst()
1512 Объявляет — TFuture<void> UpdateChangeFuture;
1514 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_ApplyStamp)
1515 Записывает в UpdateChangeFuture значение ApplyStamp()
1519 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_ApplyStampWait)
1520 Вызывает UpdateChangeFuture.Wait()
```

<a id="sym-667425"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92502::__anondf839af92602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1497 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92502::__anondf839af92602()
```

Лямбда AST · строки 1497–1503

```
1496 Захват лямбды — [this, StampIndex, &TriangleROISet, TriangleROIArrayCopy = TriangleROIArray]
1498 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_AccumROI)
1499 Перебор — for (const int& Tid : TriangleROIArrayCopy)
1501   Вызывает TriangleROISet.Add(Tid)
```

<a id="sym-667426"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1525 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92702()
```

Лямбда AST · строки 1525–1592

```
1524 Захват лямбды — [this, Mesh, bUsingOverlayNormalsOut, &AccumulateROI, &NormalsROI, &TriangleROISet]
1526 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_PostStrokeUpdate)
1533 Если (!MeshVertexSculptToolLocals::DisableOctreeUpdates->GetBool())
1537   Вызывает WaitForPendingStampUpdateConst()
1539   Записывает в StampUpdateOctreeFuture значение Async(VertexSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_OctreeReinsert); // Vertex octree reinsertion (for next stamp's range query) TFuture<void> VertexOctreeUpdateFuture = Async(VertexSculptToolAsyncExecTarget, [this]() { VertexOctree.ReinsertVertices(VertexROI); if (bApplySymmetry) { const FDynamicMesh3* SculptMesh = GetSculptMesh(); VertexOctree.ReinsertFilteredVertices(SymmetricVertexROI, [SculptMesh](int32 VID) {return !SculptMesh->IsVertex(VID);}); } }); // Triangle octree reinsertion (for hit testing) Octree.ReinsertTrianglesParallel(TriangleROIArray, OctreeUpdateTempBuffer, OctreeUpdateTempFlagBuffer); VertexOctreeUpdateFuture.Wait(); bOctreeUpdated = true; })
1561 Вызывает AccumulateROI.Wait()
1562 Объявляет — TArray<int> AccumulatedTriangleROIArray;
1563 Вызывает TriangleROISet.SwapValuesWith(AccumulatedTriangleROIArray)
1566 Объявляет — TArray<int32> RenderUpdateSets;
1566 Объявляет — FAxisAlignedBox3d RenderUpdateBounds;
1567 Объявляет — TFuture<bool> RenderUpdatePrecompute;
1569 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_PrecomputeUpdateMesh)
1570 Записывает в RenderUpdatePrecompute значение DynamicMeshComponent->FastNotifyTriangleVerticesUpdated_TryPrecompute( AccumulatedTriangleROIArray, RenderUpdateSets, RenderUpdateBounds)
1576 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_RecalcNormals)
1577 Вызывает NormalsROI.Wait()
1578 Вызывает UE::SculptUtil::RecalculateROINormalForTriangles(Mesh, AccumulatedTriangleROIArray, bUsingOverlayNormalsOut)
1582 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_UpdateMesh)
1583 Вызывает RenderUpdatePrecompute.Wait()
1584 Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated_ApplyPrecompute(AccumulatedTriangleROIArray, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals, RenderUpdatePrecompute, RenderUpdateSets, RenderUpdateBounds)
1588 Вызывает GetToolManager()->PostInvalidation()
1591 Вызывает AccumulatedTriangleROI.Append(AccumulatedTriangleROIArray)
```

<a id="sym-667427"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92702::__anondf839af92802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1540 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92702::__anondf839af92802()
```

Лямбда AST · строки 1540–1557

```
1539 Захват лямбды — [this]
1541 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Tick_OctreeReinsert)
1543 Объявляет — TFuture<void> VertexOctreeUpdateFuture = Async(VertexSculptToolAsyncExecTarget, [this]() { VertexOctree.ReinsertVertices(VertexROI); if (bApplySymmetry) { const FDynamicMesh3* SculptMesh = GetSculptMesh(); VertexOctree.ReinsertFilteredVertices(SymmetricVertexROI, [SculptMesh](int32 VID) {return !SculptMesh->IsVertex(VID);}); } });
1554 Вызывает Octree.ReinsertTrianglesParallel(TriangleROIArray, OctreeUpdateTempBuffer, OctreeUpdateTempFlagBuffer)
1555 Вызывает VertexOctreeUpdateFuture.Wait()
1556 Записывает в bOctreeUpdated значение true
```

<a id="sym-667428"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92702::__anondf839af92802::__anondf839af92902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1544 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92702::__anondf839af92802::__anondf839af92902()
```

Лямбда AST · строки 1544–1551

```
1543 Захват лямбды — [this]
1545 Вызывает VertexOctree.ReinsertVertices(VertexROI)
1546 Если (bApplySymmetry)
1548   Объявляет — const FDynamicMesh3* SculptMesh = GetSculptMesh();
1549   Вызывает VertexOctree.ReinsertFilteredVertices(SymmetricVertexROI, [SculptMesh](int32 VID) {return !SculptMesh->IsVertex(VID);})
```

<a id="sym-667429"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92702::__anondf839af92802::__anondf839af92902::__anondf839af92a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1549 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92702::__anondf839af92802::__anondf839af92902::__anondf839af92a02(int32 VID)
```

Лямбда AST · строки 1549–1549

```
1549 Захват лямбды — [SculptMesh]
1549 Возвращает !SculptMesh->IsVertex(VID)
```

<a id="sym-667430"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1595 · function

```
bool UMeshVertexSculptTool::OnTick::__anondf839af92b02(const FRay& StampRay)
```

Лямбда AST · строки 1595–1597

```
1595 Захват лямбды — [this]
1596 Возвращает UpdateStampPosition(StampRay)
```

<a id="sym-667431"></a>

## UMeshVertexSculptTool::OnTick::__anondf839af92c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1646 · function

```
UMeshVertexSculptTool::OnTick::__anondf839af92c02(int32 Tid)
```

Лямбда AST · строки 1646–1652

```
1646 Захват лямбды — [this, OctreeLineSet, Mesh, &CutColor]
1647 Объявляет — FVector A, B, C;
1648 Вызывает Mesh->GetTriVertices(Tid, A, B, C)
1649 Вызывает OctreeLineSet->AddLine(A, B, CutColor, 2.0)
1650 Вызывает OctreeLineSet->AddLine(B, C, CutColor, 2.0)
1651 Вызывает OctreeLineSet->AddLine(C, A, CutColor, 2.0)
```

<a id="sym-667432"></a>

## UMeshVertexSculptTool::WaitForPendingStampUpdateConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1674 · function

```
void UMeshVertexSculptTool::WaitForPendingStampUpdateConst() const
```

AST · строки 1674–1680

```
1676 Если (StampUpdateOctreeFuture.IsValid() && !StampUpdateOctreeFuture.IsReady())
1678   Вызывает StampUpdateOctreeFuture.Wait()
```

<a id="sym-667433"></a>

## UMeshVertexSculptTool::UpdateBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1684 · function

```
void UMeshVertexSculptTool::UpdateBaseMesh(const TSet<int32> * TriangleSet)
```

AST · строки 1684–1730

```
1686 Если (SculptProperties != nullptr)
1688   Записывает в bCachedFreezeTarget значение SculptProperties->bFreezeTarget
1689   Если (SculptProperties->bFreezeTarget)
1691     Завершает вызов без значения
1695 Объявляет — const FDynamicMesh3* SculptMesh = GetSculptMesh();
1696 Если ( ! TriangleSet )
1698   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Target_FullUpdate)
1699   Вызывает BaseMesh.Copy(*SculptMesh, false, false, false, false)
1700   Вызывает BaseMesh.EnableVertexNormals(FVector3f::UnitZ())
1701   Вызывает FMeshNormals::QuickComputeVertexNormals(BaseMesh)
1702   Вызывает BaseMeshSpatial.SetMaxTreeDepth(8)
1703   Записывает в BaseMeshSpatial значение FDynamicMeshOctree3()
1704   Вызывает BaseMeshSpatial.Initialize(&BaseMesh)
1706 Иначе
1708   Вызывает BaseMeshIndexBuffer.Reset()
1709   Перебор — for ( int32 tid : *TriangleSet)
1711     Объявляет — FIndex3i Tri = BaseMesh.GetTriangle(tid);
1712     Вызывает BaseMesh.SetVertex(Tri.A, SculptMesh->GetVertex(Tri.A))
1713     Вызывает BaseMesh.SetVertex(Tri.B, SculptMesh->GetVertex(Tri.B))
1714     Вызывает BaseMesh.SetVertex(Tri.C, SculptMesh->GetVertex(Tri.C))
1715     Вызывает BaseMeshIndexBuffer.Add(tid)
1717   Объявляет — auto UpdateBaseNormals = Async(VertexSculptToolAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Target_UpdateBaseNormals); FMeshNormals::QuickComputeVertexNormalsForTriangles(BaseMesh, BaseMeshIndexBuffer); });
1722   Объявляет — auto ReinsertTriangles = Async(VertexSculptToolAsyncExecTarget, [TriangleSet, this]() { TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Target_Reinsert); BaseMeshSpatial.ReinsertTriangles(*TriangleSet); });
1727   Вызывает UpdateBaseNormals.Wait()
1728   Вызывает ReinsertTriangles.Wait()
```

<a id="sym-667434"></a>

## UMeshVertexSculptTool::UpdateBaseMesh::__anondf839af92d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1718 · function

```
UMeshVertexSculptTool::UpdateBaseMesh::__anondf839af92d02()
```

Лямбда AST · строки 1718–1721

```
1717 Захват лямбды — [this]
1719 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Target_UpdateBaseNormals)
1720 Вызывает FMeshNormals::QuickComputeVertexNormalsForTriangles(BaseMesh, BaseMeshIndexBuffer)
```

<a id="sym-667435"></a>

## UMeshVertexSculptTool::UpdateBaseMesh::__anondf839af92e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1723 · function

```
UMeshVertexSculptTool::UpdateBaseMesh::__anondf839af92e02()
```

Лямбда AST · строки 1723–1726

```
1722 Захват лямбды — [TriangleSet, this]
1724 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VtxSculptTool_Target_Reinsert)
1725 Вызывает BaseMeshSpatial.ReinsertTriangles(*TriangleSet)
```

<a id="sym-667436"></a>

## UMeshVertexSculptTool::GetBaseMeshNearest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1733 · function

```
bool UMeshVertexSculptTool::GetBaseMeshNearest(int32 VertexID,const FVector3d & Position,double SearchRadius,FVector3d & TargetPosOut,FVector3d & TargetNormalOut)
```

AST · строки 1733–1738

```
1735 Записывает в TargetPosOut значение BaseMesh.GetVertex(VertexID)
1736 Записывает в TargetNormalOut значение (FVector3d)BaseMesh.GetVertexNormal(VertexID)
1737 Возвращает true
```

<a id="sym-667437"></a>

## UMeshVertexSculptTool::IncreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1745 · function

```
void UMeshVertexSculptTool::IncreaseBrushSpeedAction()
```

AST · строки 1745–1752

```
1747 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1748 Объявляет — float CurStrength = UseBrushOp->PropertySet->GetStrength();
1749 Объявляет — float NewStrength = FMath::Clamp(CurStrength + 0.05f, 0.0f, 1.0f);
1750 Вызывает UseBrushOp->PropertySet->SetStrength(NewStrength)
1751 Вызывает NotifyOfPropertyChangeByTool(UseBrushOp->PropertySet.Get())
```

<a id="sym-667438"></a>

## UMeshVertexSculptTool::DecreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1754 · function

```
void UMeshVertexSculptTool::DecreaseBrushSpeedAction()
```

AST · строки 1754–1761

```
1756 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1757 Объявляет — float CurStrength = UseBrushOp->PropertySet->GetStrength();
1758 Объявляет — float NewStrength = FMath::Clamp(CurStrength - 0.05f, 0.0f, 1.0f);
1759 Вызывает UseBrushOp->PropertySet->SetStrength(NewStrength)
1760 Вызывает NotifyOfPropertyChangeByTool(UseBrushOp->PropertySet.Get())
```

<a id="sym-667439"></a>

## UMeshVertexSculptTool::UpdateBrushAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1763 · function

```
void UMeshVertexSculptTool::UpdateBrushAlpha(UTexture2D * NewAlpha)
```

AST · строки 1763–1793

```
1765 Если (this->BrushAlpha != NewAlpha)
1767   Записывает в this->BrushAlpha значение NewAlpha
1768   Если (this->BrushAlpha != nullptr)
1770     Объявляет — TImageBuilder<FVector4f> AlphaValues;
1772     Объявляет — constexpr bool bPreferPlatformData = false;
1773     Объявляет — const bool bReadOK = UE::AssetUtils::ReadTexture(this->BrushAlpha, AlphaValues, bPreferPlatformData);
1774     Если (bReadOK)
1776       Записывает в BrushAlphaValues значение MoveTemp(AlphaValues)
1777       Записывает в BrushAlphaDimensions значение AlphaValues.GetDimensions()
1778       Записывает в bHaveBrushAlpha значение true
1780       Вызывает BrushIndicatorMaterial->SetTextureParameterValue(TEXT("BrushAlpha"), NewAlpha)
1781       Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("AlphaPower"), 1.0)
1783       Завершает вызов без значения
1786   Записывает в bHaveBrushAlpha значение false
1787   Записывает в BrushAlphaValues значение TImageBuilder<FVector4f>()
1788   Записывает в BrushAlphaDimensions значение FImageDimensions()
1790   Вызывает BrushIndicatorMaterial->SetTextureParameterValue(TEXT("BrushAlpha"), nullptr)
1791   Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("AlphaPower"), 0.0)
```

<a id="sym-667440"></a>

## UMeshVertexSculptTool::SampleBrushAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1796 · function

```
double UMeshVertexSculptTool::SampleBrushAlpha(const FSculptBrushStamp & Stamp,const FVector3d & Position) const
```

AST · строки 1796–1811

```
1798 Если (! bHaveBrushAlpha)
1798   Возвращает 1.0
1800 Объявляет — static const FVector4f InvalidValue(0, 0, 0, 0);
1802 Объявляет — FVector2d AlphaUV = Stamp.LocalFrame.ToPlaneUV(Position, 2);
1803 Объявляет — double u = AlphaUV.X / Stamp.Radius;
1804 Записывает в u значение 1.0 - (u + 1.0) / 2.0
1805 Объявляет — double v = AlphaUV.Y / Stamp.Radius;
1806 Записывает в v значение 1.0 - (v + 1.0) / 2.0
1807 Если (u < 0 || u > 1)
1807   Возвращает 0.0
1808 Если (v < 0 || v > 1)
1808   Возвращает 0.0
1809 Объявляет — FVector4f AlphaValue = BrushAlphaValues.BilinearSampleUV<float>(FVector2d(u, v), InvalidValue);
1810 Возвращает FMathd::Clamp(AlphaValue.X, 0.0, 1.0)
```

<a id="sym-667441"></a>

## UMeshVertexSculptTool::TryToInitializeSymmetry

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1814 · function

```
void UMeshVertexSculptTool::TryToInitializeSymmetry()
```

AST · строки 1814–1833

```
1819 Объявляет — FAxisAlignedBox3d Bounds = GetSculptMesh()->GetBounds(true);
1821 Объявляет — TArray<FVector3d> PreferAxes;
1822 Вызывает PreferAxes.Add(this->InitialTargetTransform.GetRotation().AxisX())
1823 Вызывает PreferAxes.Add(this->InitialTargetTransform.GetRotation().AxisY())
1825 Объявляет — FMeshPlanarSymmetry FindSymmetry;
1826 Объявляет — FFrame3d FoundPlane;
1827 Если (FindSymmetry.FindPlaneAndInitialize(GetSculptMesh(), Bounds, FoundPlane, PreferAxes))
1829   Записывает в Symmetry значение MakePimpl<FMeshPlanarSymmetry>()
1830   Записывает в *Symmetry значение MoveTemp(FindSymmetry)
1831   Записывает в bMeshSymmetryIsValid значение true
```

<a id="sym-667442"></a>

## UMeshVertexSculptTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1839 · function

```
void UMeshVertexSculptTool::BeginChange()
```

AST · строки 1839–1844

```
1841 Вызывает check(ActiveVertexChange == nullptr)
1842 Записывает в ActiveVertexChange значение new FMeshVertexChangeBuilder()
1843 Вызывает LongTransactions.Open(LOCTEXT("VertexSculptChange", "Brush Stroke"), GetToolManager())
```

<a id="sym-667443"></a>

## UMeshVertexSculptTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1846 · function

```
void UMeshVertexSculptTool::EndChange()
```

AST · строки 1846–1869

```
1848 Вызывает check(ActiveVertexChange)
1850 Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshVertexChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshVertexChange>>();
1851 Записывает в NewChange->WrappedChange значение MoveTemp(ActiveVertexChange->Change)
1852 Записывает в NewChange->BeforeModify значение [this](bool bRevert) { this->WaitForPendingUndoRedoUpdate(); }
1857 Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(NewChange), LOCTEXT("VertexSculptChange", "Brush Stroke"))
1858 Если (bMeshSymmetryIsValid && bApplySymmetry == false)
1861   Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FVertexSculptNonSymmetricChange>(), LOCTEXT("DisableSymmetryChange", "Disable Symmetry"))
1862   Записывает в bMeshSymmetryIsValid значение false
1863   Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение bMeshSymmetryIsValid
1865 Вызывает LongTransactions.Close(GetToolManager())
1867 Операция — delete ActiveVertexChange
1868 Записывает в ActiveVertexChange значение nullptr
```

<a id="sym-667444"></a>

## UMeshVertexSculptTool::EndChange::__anondf839af92f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1853 · function

```
UMeshVertexSculptTool::EndChange::__anondf839af92f02(bool bRevert)
```

Лямбда AST · строки 1853–1855

```
1852 Захват лямбды — [this]
1854 Вызывает this->WaitForPendingUndoRedoUpdate()
```

<a id="sym-667445"></a>

## UMeshVertexSculptTool::SetDefaultPrimaryBrushID

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1871 · function

```
void UMeshVertexSculptTool::SetDefaultPrimaryBrushID(const int32 InPrimaryBrushID)
```

Выполняет присваивание DefaultPrimaryBrushID из InPrimaryBrushID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1871–1874

```
1873 Записывает в DefaultPrimaryBrushID значение InPrimaryBrushID
```

<a id="sym-667446"></a>

## UMeshVertexSculptTool::WaitForPendingUndoRedoUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1877 · function

```
void UMeshVertexSculptTool::WaitForPendingUndoRedoUpdate() const
```

Передаёт управление UndoUpdateFuture.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1877–1880

```
1879 Вызывает UndoUpdateFuture.Wait()
```

<a id="sym-667447"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1882 · function

```
void UMeshVertexSculptTool::OnDynamicMeshComponentChanged(UDynamicMeshComponent * Component,const FMeshRegionChangeBase * Change,bool bRevert)
```

Передаёт управление OnDynamicMeshComponentChanged_Internal с аргументами Component, Change, bRevert, /*bUpdateRender*/false. Сам вызов записан как отдельная инструкция.

AST · строки 1882–1885

```
1884 Вызывает OnDynamicMeshComponentChanged_Internal(Component, Change, bRevert, /*bUpdateRender*/false)
```

<a id="sym-667448"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1886 · function

```
void UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal(UDynamicMeshComponent * Component,const FMeshRegionChangeBase * Change,bool bRevert,bool bUpdateRender)
```

AST · строки 1886–1948

```
1889 Вызывает WaitForPendingStampUpdateConst()
1891 Вызывает WaitForPendingUndoRedoUpdate()
1893 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1897 Вызывает checkSlow(Mesh->MaxVertexID() == CachedVtxTriConnectivity.Num())
1900 Вызывает AccumulatedTriangleROI.Reset()
1901 Объявляет — TArray<int32> ChangedVertices;
1902 Вызывает Change->ProcessChangeVertices(Mesh, [this, &Mesh, &ChangedVertices](TConstArrayView<int32> Vertices) { AccumulatedTriangleROI.Reserve(Vertices.Num() * 4); for (int32 VID : Vertices) { AccumulatedTriangleROI.Append(CachedVtxTriConnectivity[VID]); } ChangedVertices.Append(Vertices.GetData(), Vertices.Num()); }, bRevert)
1912 Вызывает UndoUpdateFuture.Reset()
1915 Вызывает UE::SculptUtil::RecalculateROINormals(Mesh, AccumulatedTriangleROI, NormalsROIBuilder)
1917 Если (bUpdateRender)
1919   Вызывает Component->FastNotifyTriangleVerticesUpdated(AccumulatedTriangleROI, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals)
1924 Записывает в UndoUpdateOctreeFuture значение Async(VertexSculptToolAsyncExecTarget, [this, Mesh, ChangedVerts = MoveTemp(ChangedVertices)]() { // Vertex octree reinsert changed vertices VertexOctree.ReinsertVertices(ChangedVerts); // Triangle octree reinsert affected triangles (for hit testing) Octree.ReinsertTriangles(AccumulatedTriangleROI); bOctreeUpdated = true; return true; })
1935 Записывает в UndoUpdateBaseMeshFuture значение Async(VertexSculptToolAsyncExecTarget, [this, Mesh]() { UpdateBaseMesh(&AccumulatedTriangleROI); return true; })
1941 Записывает в UndoUpdateFuture значение Async(VertexSculptToolAsyncExecTarget, [this]() { UndoUpdateOctreeFuture.Wait(); UndoUpdateBaseMeshFuture.Wait(); })
1947 Вызывает RefreshSculptLayerProperties()
```

<a id="sym-667449"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1903 · function

```
UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93002(TConstArrayView<int32> Vertices)
```

Лямбда AST · строки 1903–1910

```
1902 Захват лямбды — [this, &Mesh, &ChangedVertices]
1904 Вызывает AccumulatedTriangleROI.Reserve(Vertices.Num() * 4)
1905 Перебор — for (int32 VID : Vertices)
1907   Вызывает AccumulatedTriangleROI.Append(CachedVtxTriConnectivity[VID])
1909 Вызывает ChangedVertices.Append(Vertices.GetData(), Vertices.Num())
```

<a id="sym-667450"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1925 · function

```
UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93102()
```

Лямбда AST · строки 1925–1932

```
1924 Захват лямбды — [this, Mesh, ChangedVerts = MoveTemp(ChangedVertices)]
1927 Вызывает VertexOctree.ReinsertVertices(ChangedVerts)
1929 Вызывает Octree.ReinsertTriangles(AccumulatedTriangleROI)
1930 Записывает в bOctreeUpdated значение true
1931 Возвращает true
```

<a id="sym-667451"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1936 · function

```
UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93202()
```

Лямбда AST · строки 1936–1939

```
1935 Захват лямбды — [this, Mesh]
1937 Вызывает UpdateBaseMesh(&AccumulatedTriangleROI)
1938 Возвращает true
```

<a id="sym-667452"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1942 · function

```
UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal::__anondf839af93302()
```

Лямбда AST · строки 1942–1945

```
1941 Захват лямбды — [this]
1943 Вызывает UndoUpdateOctreeFuture.Wait()
1944 Вызывает UndoUpdateBaseMeshFuture.Wait()
```

<a id="sym-667453"></a>

## UMeshVertexSculptTool::RefreshSculptLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1951 · function

```
void UMeshVertexSculptTool::RefreshSculptLayerProperties()
```

AST · строки 1951–1957

```
1953 Если (SculptLayerProperties)
1955   Вызывает SculptLayerProperties->RefreshFromMesh()
```

<a id="sym-667454"></a>

## UMeshVertexSculptTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1961 · function

```
void UMeshVertexSculptTool::UpdateBrushType(EMeshVertexSculptBrushType BrushType)
```

AST · строки 1961–1964

```
1963 Вызывает UpdateBrushType((int32)BrushType)
```

<a id="sym-667455"></a>

## UMeshVertexSculptTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1966 · function

```
void UMeshVertexSculptTool::UpdateBrushType(int32 BrushID)
```

AST · строки 1966–2028

```
1968 Объявляет — static const FText BaseMessage = LOCTEXT("OnStartSculptTool", "Hold Shift to Smooth, Ctrl to Invert (where applicable). [/] change Size (+Shift to small-step).");
1969 Объявляет — FTextBuilder Builder;
1970 Вызывает Builder.AppendLine(BaseMessage)
1972 Вызывает SetActivePrimaryBrushType(BrushID)
1976 Если (!PrimaryBrushOp && ensure(!BrushOpFactories.IsEmpty()))
1978   Вызывает UE_LOGF(LogGeometry, Error, "Sculpt tool was unable to activate chosen brush.")
1979   Вызывает SetActivePrimaryBrushType(BrushOpFactories.CreateIterator()->Key)
1980   Вызывает ensure(PrimaryBrushOp)
1983 Если (BrushEditBehavior.IsValid())
1986   Объявляет — auto PropertySetSupportsStrength = [this]() { return PrimaryBrushOp->PropertySet.IsValid() && Cast<UBaseKelvinletBrushOpProps>(PrimaryBrushOp->PropertySet.Get()) == nullptr; };
1991   Если (PropertySetSupportsStrength())
1993     Записывает в BrushEditBehavior->VerticalProperty.Name значение LOCTEXT("BrushStrength", "Strength")
1994     Записывает в BrushEditBehavior->VerticalProperty.GetValueFunc значение [this](){ return PrimaryBrushOp->PropertySet->GetStrength(); }
1995     Записывает в BrushEditBehavior->VerticalProperty.SetValueFunc значение [this](float NewValue){ PrimaryBrushOp->PropertySet->SetStrength(FMath::Clamp(NewValue, 0.f, 1.f)); }
1996     Записывает в BrushEditBehavior->VerticalProperty.bEnabled значение true
1998   Иначе
2000     Записывает в BrushEditBehavior->VerticalProperty.bEnabled значение false
2004 Если (ensure(SculptProperties))
2006   Записывает в SculptProperties->bCanFreezeTarget значение BrushID == (int32)EMeshVertexSculptBrushType::Offset || BrushID == (int32)EMeshVertexSculptBrushType::SculptMax || BrushID == (int32)EMeshVertexSculptBrushType::SculptView || BrushID == (int32)EMeshVertexSculptBrushType::InflateStroke || BrushID == (int32)EMeshVertexSculptBrushType::InflateMax || BrushID == (int32)EMeshVertexSculptBrushType::Pinch
2013 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
2014 Если (PrimaryBrushOp && (PrimaryBrushOp->GetReferencePlaneType() == FMeshSculptBrushOp::EReferencePlaneType::WorkPlane || PrimaryBrushOp->GetStampAlignmentType() == FMeshSculptBrushOp::EStampAlignmentType::ReferencePlane || PrimaryBrushOp->GetStampAlignmentType() == FMeshSculptBrushOp::EStampAlignmentType::ReferenceSphere))
2019   Вызывает Builder.AppendLine(LOCTEXT("FixedPlaneTip", "Use T to reposition Work Plane at cursor, Shift+T to align to Normal, Ctrl+Shift+T to align to View"))
2020   Вызывает SetToolPropertySourceEnabled(GizmoProperties, true)
2023 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
2024 Объявляет — bool bEnableAlpha = UseBrushOp && UseBrushOp->UsesAlpha();
2025 Вызывает SetToolPropertySourceEnabled(AlphaProperties, bEnableAlpha)
2027 Вызывает GetToolManager()->DisplayMessage(Builder.ToText(), EToolMessageLevel::UserNotification)
```

<a id="sym-667456"></a>

## UMeshVertexSculptTool::UpdateBrushType::__anondf839af93402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1987 · function

```
UMeshVertexSculptTool::UpdateBrushType::__anondf839af93402()
```

Лямбда AST · строки 1987–1989

```
1986 Захват лямбды — [this]
1988 Возвращает PrimaryBrushOp->PropertySet.IsValid() && Cast<UBaseKelvinletBrushOpProps>(PrimaryBrushOp->PropertySet.Get()) == nullptr
```

<a id="sym-667457"></a>

## UMeshVertexSculptTool::UpdateBrushType::__anondf839af93502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1994 · function

```
UMeshVertexSculptTool::UpdateBrushType::__anondf839af93502()
```

Лямбда AST · строки 1994–1994

```
1994 Захват лямбды — [this]
1994 Возвращает PrimaryBrushOp->PropertySet->GetStrength()
```

<a id="sym-667458"></a>

## UMeshVertexSculptTool::UpdateBrushType::__anondf839af93602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 1995 · function

```
UMeshVertexSculptTool::UpdateBrushType::__anondf839af93602(float NewValue)
```

Лямбда AST · строки 1995–1995

```
1995 Захват лямбды — [this]
1995 Вызывает PrimaryBrushOp->PropertySet->SetStrength(FMath::Clamp(NewValue, 0.f, 1.f))
```

<a id="sym-667459"></a>

## UMeshVertexSculptTool::GetSymmetricBrushFrameWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 2030 · function

```
FFrame3d UMeshVertexSculptTool::GetSymmetricBrushFrameWorld() const
```

AST · строки 2030–2039

```
2032 Объявляет — FFrame3d OutFrame = GetBrushFrameWorld();
2033 Если (bApplySymmetry)
2035   Записывает в OutFrame значение GetSymmetricBrushFrameLocal()
2036   Вызывает OutFrame.Transform(CurTargetTransform)
2038 Возвращает OutFrame
```

<a id="sym-667460"></a>

## UMeshVertexSculptTool::GetSymmetricBrushFrameLocal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 2041 · function

```
FFrame3d UMeshVertexSculptTool::GetSymmetricBrushFrameLocal() const
```

AST · строки 2041–2045

```
2043 Объявляет — const FFrame3d LocalFrame = GetBrushFrameLocal();
2044 Возвращает bApplySymmetry && Symmetry ? Symmetry->GetPositiveSideFrame(LocalFrame) : LocalFrame
```

<a id="sym-667461"></a>

## UMeshVertexSculptTool::DoesTargetHaveSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 2047 · function

```
bool UMeshVertexSculptTool::DoesTargetHaveSculptLayers() const
```

AST · строки 2047–2057

```
2049 Если (ISceneComponentBackedTarget* SceneComponentTarget = Cast<ISceneComponentBackedTarget>(Target))
2051   Если (IMeshSculptLayersManager* SculptLayersManager = Cast<IMeshSculptLayersManager>(SceneComponentTarget->GetOwnerSceneComponent()))
2053     Возвращает SculptLayersManager->HasSculptLayers()
2056 Возвращает false
```

<a id="sym-667462"></a>

## UMeshVertexSculptTool::UndoRedo_RestoreSymmetryPossibleState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 2060 · function

```
void UMeshVertexSculptTool::UndoRedo_RestoreSymmetryPossibleState(bool bSetToValue)
```

AST · строки 2060–2064

```
2062 Записывает в bMeshSymmetryIsValid значение bSetToValue
2063 Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение bMeshSymmetryIsValid
```

<a id="sym-667463"></a>

## FVertexSculptNonSymmetricChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 2070 · function

```
void FVertexSculptNonSymmetricChange::Apply(UObject * Object)
```

AST · строки 2070–2076

```
2072 Если (Cast<UMeshVertexSculptTool>(Object))
2074   Вызывает Cast<UMeshVertexSculptTool>(Object)->UndoRedo_RestoreSymmetryPossibleState(false)
```

<a id="sym-667464"></a>

## FVertexSculptNonSymmetricChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/MeshVertexSculptTool.cpp, строка 2077 · function

```
void FVertexSculptNonSymmetricChange::Revert(UObject * Object)
```

AST · строки 2077–2083

```
2079 Если (Cast<UMeshVertexSculptTool>(Object))
2081   Вызывает Cast<UMeshVertexSculptTool>(Object)->UndoRedo_RestoreSymmetryPossibleState(true)
```

<a id="sym-667465"></a>

## UOffsetMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 21 · function

```
USingleTargetWithSelectionTool * UOffsetMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 21–24

```
23 Возвращает NewObject<UOffsetMeshTool>(SceneState.ToolManager)
```

<a id="sym-667466"></a>

## UOffsetMeshTool::UOffsetMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 30 · function

```
UOffsetMeshTool::UOffsetMeshTool()
```

AST · строки 30–33

```
32 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Offset"))
```

<a id="sym-667467"></a>

## UOffsetMeshTool::InitializeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 35 · function

```
void UOffsetMeshTool::InitializeProperties()
```

AST · строки 35–57

```
37 Записывает в OffsetProperties значение NewObject<UOffsetMeshToolProperties>(this)
38 Вызывает AddToolPropertySource(OffsetProperties)
39 Вызывает OffsetProperties->RestoreProperties(this)
40 Вызывает OffsetProperties->WatchProperty(OffsetProperties->OffsetType, [&](EOffsetMeshToolOffsetType) { UpdateOptionalPropertyVisibility(); InvalidateResult(); })
42 Вызывает OffsetProperties->WatchProperty(OffsetProperties->Distance, [&](float) { InvalidateResult(); })
44 Вызывает OffsetProperties->WatchProperty(OffsetProperties->bCreateShell, [&](bool) { InvalidateResult(); })
48 Записывает в IterativeProperties значение AddOptionalPropertySet<UIterativeOffsetProperties>( [&]() { return OffsetProperties->OffsetType == EOffsetMeshToolOffsetType::Iterative; })
51 Записывает в ImplicitProperties значение AddOptionalPropertySet<UImplicitOffsetProperties>( [&]() { return OffsetProperties->OffsetType == EOffsetMeshToolOffsetType::Implicit; })
54 Записывает в WeightMapProperties значение AddWeightMapPropertySet<UOffsetWeightMapSetProperties>()
55 Вызывает WeightMapProperties->WatchProperty(WeightMapProperties->MinDistance, [&](float) { InvalidateResult(); })
```

<a id="sym-667468"></a>

## UOffsetMeshTool::InitializeProperties::__anonff14ea070102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 41 · function

```
UOffsetMeshTool::InitializeProperties::__anonff14ea070102(EOffsetMeshToolOffsetType)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [&]
41 Вызывает UpdateOptionalPropertyVisibility()
41 Вызывает InvalidateResult()
```

<a id="sym-667469"></a>

## UOffsetMeshTool::InitializeProperties::__anonff14ea070202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 43 · function

```
UOffsetMeshTool::InitializeProperties::__anonff14ea070202(float)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [&]
43 Вызывает InvalidateResult()
```

<a id="sym-667470"></a>

## UOffsetMeshTool::InitializeProperties::__anonff14ea070302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 45 · function

```
UOffsetMeshTool::InitializeProperties::__anonff14ea070302(bool)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [&]
45 Вызывает InvalidateResult()
```

<a id="sym-667471"></a>

## UOffsetMeshTool::InitializeProperties::__anonff14ea070402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 49 · function

```
UOffsetMeshTool::InitializeProperties::__anonff14ea070402()
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [&]
49 Возвращает OffsetProperties->OffsetType == EOffsetMeshToolOffsetType::Iterative
```

<a id="sym-667472"></a>

## UOffsetMeshTool::InitializeProperties::__anonff14ea070502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 52 · function

```
UOffsetMeshTool::InitializeProperties::__anonff14ea070502()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [&]
52 Возвращает OffsetProperties->OffsetType == EOffsetMeshToolOffsetType::Implicit
```

<a id="sym-667473"></a>

## UOffsetMeshTool::InitializeProperties::__anonff14ea070602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 56 · function

```
UOffsetMeshTool::InitializeProperties::__anonff14ea070602(float)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [&]
56 Вызывает InvalidateResult()
```

<a id="sym-667474"></a>

## UOffsetMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 60 · function

```
void UOffsetMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

Передаёт управление OffsetProperties->SaveProperties с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OffsetProperties->SaveProperties(this)
```

<a id="sym-667475"></a>

## UOffsetMeshTool::GetToolMessageString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 66 · function

```
FText UOffsetMeshTool::GetToolMessageString() const
```

Возвращает результат LOCTEXT с аргументами "StartOffsetToolMessage", "Offset the mesh vertex positions using various Offsetting methods.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает LOCTEXT("StartOffsetToolMessage", "Offset the mesh vertex positions using various Offsetting methods.")
```

<a id="sym-667476"></a>

## UOffsetMeshTool::GetAcceptTransactionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 71 · function

```
FText UOffsetMeshTool::GetAcceptTransactionName() const
```

Возвращает результат LOCTEXT с аргументами "OffsetMeshToolTransactionName", "Offset Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("OffsetMeshToolTransactionName", "Offset Mesh")
```

<a id="sym-667477"></a>

## UOffsetMeshTool::HasMeshTopologyChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 77 · function

```
bool UOffsetMeshTool::HasMeshTopologyChanged() const
```

AST · строки 77–80

```
79 Возвращает OffsetProperties->bCreateShell
```

<a id="sym-667478"></a>

## UOffsetMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/OffsetMeshTool.cpp, строка 84 · function

```
TUniquePtr<FDynamicMeshOperator> UOffsetMeshTool::MakeNewOperator()
```

AST · строки 84–138

```
86 Объявляет — const FDynamicMesh3* Mesh = &GetInitialMesh();
88 Объявляет — TUniquePtr<FMeshOffsetBaseOp> MeshOp;
89 Выбор ветви — switch (OffsetProperties->OffsetType)
91   Ветка default
92   Ветка EOffsetMeshToolOffsetType::Iterative
94     Объявляет — TUniquePtr<FIterativeOffsetMeshOp> IterOp = MakeUnique<FIterativeOffsetMeshOp>(Mesh);
95     Записывает в IterOp->Steps значение IterativeProperties->Steps
96     Записывает в IterOp->SmoothAlpha значение IterativeProperties->SmoothingPerStep
97     Записывает в IterOp->bReprojectSmooth значение IterativeProperties->bReprojectSmooth
98     Записывает в IterOp->bFixedBoundary значение (!IterativeProperties->bOffsetBoundaries)
99     Записывает в MeshOp значение MoveTemp(IterOp)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка EOffsetMeshToolOffsetType::Implicit
105     Объявляет — TUniquePtr<FLaplacianOffsetMeshOp> ImplicitOp = MakeUnique<FLaplacianOffsetMeshOp>(Mesh);
106     Объявляет — double NonlinearT = FMathd::Pow(ImplicitProperties->Smoothness, 2.0);
108     Объявляет — double ScaledPower = (NonlinearT / 50.0) * Mesh->VertexCount();
109     Записывает в ImplicitOp->Softness значение ScaledPower
110     Записывает в ImplicitOp->bUniformWeights значение (ImplicitProperties->bPreserveUVs == false)
111     Записывает в ImplicitOp->bFixedBoundary значение true
112     Записывает в MeshOp значение MoveTemp(ImplicitOp)
114     Выходит из ближайшего цикла или switch — break;
117 Объявляет — double MaxDist = FMathd::Abs(OffsetProperties->Distance);
118 Объявляет — double MinDist = FMathd::Abs(WeightMapProperties->MinDistance);
119 Записывает в MinDist значение FMathd::Min(MinDist, MaxDist)
120 Обновляет MaxDist операцией *= с GetScaleNormalizationFactor()
121 Обновляет MinDist операцией *= с GetScaleNormalizationFactor()
122 Записывает в MeshOp->OffsetRange значение FInterval1d(MinDist, MaxDist)
123 Записывает в MeshOp->OffsetSign значение (OffsetProperties->Distance < 0) ? -1.0 : 1.0
125 Записывает в MeshOp->BaseNormals значение this->GetInitialVtxNormals()
126 Записывает в MeshOp->bCreateShell значение OffsetProperties->bCreateShell
127 Если (MeshOp->bCreateShell)
129   Записывает в MeshOp->BoundaryLoops значение GetInitialBoundaryLoops()
132 Записывает в MeshOp->WeightMap значение GetActiveWeightMap()
133 Записывает в MeshOp->bUseWeightMap значение true
135 Вызывает MeshOp->SetTransform( FTransform3d(GetPreviewTransform()) )
137 Возвращает MoveTemp(MeshOp)
```

<a id="sym-667479"></a>

## UProjectToTargetToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ProjectToTargetTool.cpp, строка 20 · function

```
bool UProjectToTargetToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 20–23

```
22 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 2
```

<a id="sym-667480"></a>

## UProjectToTargetToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ProjectToTargetTool.cpp, строка 25 · function

```
UMultiSelectionMeshEditingTool * UProjectToTargetToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 25–28

```
27 Возвращает NewObject<UProjectToTargetTool>(SceneState.ToolManager)
```

<a id="sym-667481"></a>

## UProjectToTargetTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ProjectToTargetTool.cpp, строка 30 · function

```
void UProjectToTargetTool::Setup()
```

AST · строки 30–45

```
33 Вызывает check(Targets.Num() == 2)
34 Записывает в ProjectionTarget значение MakeUnique<FDynamicMesh3>()
35 Записывает в *ProjectionTarget значение UE::ToolTarget::GetDynamicMeshCopy(Targets[1])
36 Записывает в ProjectionTargetSpatial значение MakeUnique<FDynamicMeshAABBTree3>(ProjectionTarget.Get(), true)
39 Вызывает URemeshMeshTool::Setup()
41 Вызывает SetToolDisplayName(LOCTEXT("ProjectToTargetToolName", "Project To Target"))
42 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("ProjectToTargetToolDescription", "Incrementally deform the first selected mesh towards the second, while applying Remeshing. This can be used to improve the accuracy of shrink-wrapping strategies."), EToolMessageLevel::UserNotification)
```

<a id="sym-667482"></a>

## UProjectToTargetTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ProjectToTargetTool.cpp, строка 48 · function

```
TUniquePtr<FDynamicMeshOperator> UProjectToTargetTool::MakeNewOperator()
```

AST · строки 48–84

```
50 Объявляет — UProjectToTargetToolProperties* ProjectProperties = Cast<UProjectToTargetToolProperties>(BasicProperties);
51 Если (!ensure(ProjectProperties))
53   Возвращает nullptr
56 Объявляет — TUniquePtr<FDynamicMeshOperator> Op = URemeshMeshTool::MakeNewOperator();
58 Объявляет — FDynamicMeshOperator* RawOp = Op.Get();
59 Объявляет — FRemeshMeshOp* RemeshOp = static_cast<FRemeshMeshOp*>(RawOp);
60 Вызывает check(RemeshOp)
62 Записывает в RemeshOp->ProjectionTarget значение ProjectionTarget.Get()
63 Записывает в RemeshOp->ProjectionTargetSpatial значение ProjectionTargetSpatial.Get()
65 Записывает в RemeshOp->ToolMeshLocalToWorld значение UE::ToolTarget::GetLocalToWorldTransform(Targets[0])
66 Записывает в RemeshOp->TargetMeshLocalToWorld значение UE::ToolTarget::GetLocalToWorldTransform(Targets[1])
67 Записывает в RemeshOp->bUseWorldSpace значение ProjectProperties->bWorldSpace
68 Записывает в RemeshOp->bParallel значение ProjectProperties->bParallel
70 Если (ProjectProperties->RemeshType == ERemeshType::NormalFlow)
72   Записывает в RemeshOp->FaceProjectionPassesPerRemeshIteration значение ProjectProperties->FaceProjectionPassesPerRemeshIteration
73   Записывает в RemeshOp->SurfaceProjectionSpeed значение ProjectProperties->SurfaceProjectionSpeed
74   Записывает в RemeshOp->NormalAlignmentSpeed значение ProjectProperties->NormalAlignmentSpeed
75   Записывает в RemeshOp->bSmoothInFillAreas значение ProjectProperties->bSmoothInFillAreas
76   Записывает в RemeshOp->FillAreaDistanceMultiplier значение ProjectProperties->FillAreaDistanceMultiplier
77   Записывает в RemeshOp->FillAreaSmoothMultiplier значение ProjectProperties->FillAreaSmoothMultiplier
80   Записывает в RemeshOp->MinActiveEdgeFraction значение 0.0
83 Возвращает Op
```

<a id="sym-667483"></a>

## UNewMeshMaterialProperties::UNewMeshMaterialProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshMaterialProperties.cpp, строка 14 · function

```
UNewMeshMaterialProperties::UNewMeshMaterialProperties()
```

AST · строки 14–17

```
16 Записывает в Material значение CreateDefaultSubobject<UMaterialInterface>(TEXT("MATERIAL"))
```

<a id="sym-667484"></a>

## UExistingMeshMaterialProperties::GetUVChannelNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshMaterialProperties.cpp, строка 19 · function

```
const TArray<FString> & UExistingMeshMaterialProperties::GetUVChannelNamesFunc() const
```

Границы Ctags · строки 19–22

```
21 Возвращает UVChannelNamesList
```

<a id="sym-667485"></a>

## UExistingMeshMaterialProperties::RestoreProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshMaterialProperties.cpp, строка 24 · function

```
void UExistingMeshMaterialProperties::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier)
```

AST · строки 24–28

```
26 Вызывает Super::RestoreProperties(RestoreToTool, CacheIdentifier)
27 Вызывает Setup()
```

<a id="sym-667486"></a>

## UExistingMeshMaterialProperties::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshMaterialProperties.cpp, строка 30 · function

```
void UExistingMeshMaterialProperties::Setup()
```

AST · строки 30–42

```
32 Объявляет — UMaterial* CheckerMaterialBase = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/CheckerMaterial"));
33 Если (CheckerMaterialBase != nullptr)
35   Записывает в CheckerMaterial значение UMaterialInstanceDynamic::Create(CheckerMaterialBase, NULL)
36   Если (CheckerMaterial != nullptr)
38     Вызывает CheckerMaterial->SetScalarParameterValue("Density", CheckerDensity)
39     Вызывает CheckerMaterial->SetScalarParameterValue("UVChannel", static_cast<float>(UVChannelNamesList.IndexOfByKey(UVChannel)))
```

<a id="sym-667487"></a>

## UExistingMeshMaterialProperties::UpdateMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshMaterialProperties.cpp, строка 44 · function

```
void UExistingMeshMaterialProperties::UpdateMaterials()
```

AST · строки 44–51

```
46 Если (CheckerMaterial != nullptr)
48   Вызывает CheckerMaterial->SetScalarParameterValue("Density", CheckerDensity)
49   Вызывает CheckerMaterial->SetScalarParameterValue("UVChannel", static_cast<float>(UVChannelNamesList.IndexOfByKey(UVChannel)))
```

<a id="sym-667488"></a>

## UExistingMeshMaterialProperties::GetActiveOverrideMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshMaterialProperties.cpp, строка 54 · function

```
UMaterialInterface * UExistingMeshMaterialProperties::GetActiveOverrideMaterial() const
```

AST · строки 54–65

```
56 Если (MaterialMode == ESetMeshMaterialMode::Checkerboard && CheckerMaterial != nullptr)
58   Возвращает CheckerMaterial
60 Если (MaterialMode == ESetMeshMaterialMode::Override && OverrideMaterial != nullptr)
62   Возвращает OverrideMaterial
64 Возвращает nullptr
```

<a id="sym-667489"></a>

## UExistingMeshMaterialProperties::UpdateUVChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshMaterialProperties.cpp, строка 67 · function

```
void UExistingMeshMaterialProperties::UpdateUVChannels(int32 UVChannelIndex,const TArray<FString> & UVChannelNames,bool bUpdateSelection)
```

AST · строки 67–74

```
69 Записывает в UVChannelNamesList значение UVChannelNames
70 Если (bUpdateSelection)
72   Записывает в UVChannel значение 0 <= UVChannelIndex && UVChannelIndex < UVChannelNames.Num() ? UVChannelNames[UVChannelIndex] : TEXT("")
```

<a id="sym-667490"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogSculptLayerProps)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-667491"></a>

## UMeshSculptLayerProperties::Init

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 15 · function

```
void UMeshSculptLayerProperties::Init(IModelingToolExternalDynamicMeshUpdateAPI * InTool,int32 InNumLockedBaseLayers)
```

AST · строки 15–41

```
17 Записывает в bCanEditLayers значение true
18 Вызывает LayerWeights.Reset()
20 Записывает в Tool значение InTool
21 Если (!Tool)
23   Завершает вызов без значения
25 Записывает в NumLockedBaseLayers значение InNumLockedBaseLayers
27 Вызывает Tool->ProcessToolMeshes([this](const UE::Geometry::FDynamicMesh3& Mesh, int32 MeshIdx) { // Sculpt layer UI only supports a single mesh for now if (MeshIdx > 0) { return; } bCanEditLayers = Mesh.HasAttributes() && Mesh.Attributes()->NumSculptLayers() > NumLockedBaseLayers; if (bCanEditLayers) { UpdateSettingsFromMesh(Mesh.Attributes()->GetSculptLayers()); } } )
```

<a id="sym-667492"></a>

## UMeshSculptLayerProperties::Init::__anon06bb92430102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 28 · function

```
UMeshSculptLayerProperties::Init::__anon06bb92430102(const UE::Geometry::FDynamicMesh3& Mesh, int32 MeshIdx)
```

Лямбда AST · строки 28–39

```
27 Захват лямбды — [this]
30 Если (MeshIdx > 0)
32   Завершает вызов без значения
34 Записывает в bCanEditLayers значение Mesh.HasAttributes() && Mesh.Attributes()->NumSculptLayers() > NumLockedBaseLayers
35 Если (bCanEditLayers)
37   Вызывает UpdateSettingsFromMesh(Mesh.Attributes()->GetSculptLayers())
```

<a id="sym-667493"></a>

## UMeshSculptLayerProperties::UpdateSettingsFromMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 43 · function

```
void UMeshSculptLayerProperties::UpdateSettingsFromMesh(const UE::Geometry::FDynamicMeshSculptLayers * SculptLayers)
```

AST · строки 43–53

```
45 Объявляет — TConstArrayView<double> SourceWeights = SculptLayers->GetLayerWeights();
46 Объявляет — int32 NumLayers = FMath::Max(0, SourceWeights.Num() - NumLockedBaseLayers);
47 Вызывает LayerWeights.SetNum(NumLayers)
48 Цикл — for (int32 Idx = 0; Idx < LayerWeights.Num(); ++Idx)
50   Записывает в LayerWeights[Idx] значение SourceWeights[Idx + NumLockedBaseLayers]
52 Записывает в ActiveLayer значение SculptLayers->GetActiveLayer()
```

<a id="sym-667494"></a>

## UMeshSculptLayerProperties::SetLayerWeights

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 55 · function

```
void UMeshSculptLayerProperties::SetLayerWeights(UE::Geometry::FDynamicMeshSculptLayers * SculptLayers) const
```

AST · строки 55–64

```
57 Объявляет — TArray<double> FullLayerWeights(SculptLayers->GetLayerWeights());
58 Вызывает FullLayerWeights.SetNum(LayerWeights.Num() + NumLockedBaseLayers)
59 Цикл — for (int32 Idx = 0; Idx < LayerWeights.Num(); ++Idx)
61   Записывает в FullLayerWeights[Idx + NumLockedBaseLayers] значение LayerWeights[Idx]
63 Вызывает SculptLayers->UpdateLayerWeights(FullLayerWeights)
```

<a id="sym-667495"></a>

## UMeshSculptLayerProperties::ReadSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 66 · function

```
bool UMeshSculptLayerProperties::ReadSculptLayers(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FDynamicMeshSculptLayers * SculptLayers)> ReadFn)
```

AST · строки 66–90

```
68 Объявляет — bool bFoundLayers = false;
69 Если (Tool)
71   Вызывает Tool->ProcessToolMeshes([this, &ReadFn, &bFoundLayers](const UE::Geometry::FDynamicMesh3& Mesh, int32 Idx) -> void { // Sculpt layer UI only supports a single mesh for now if (Idx > 0) { return; } if (const UE::Geometry::FDynamicMeshAttributeSet* Attributes = Mesh.Attributes()) { if (const UE::Geometry::FDynamicMeshSculptLayers* SculptLayers = Attributes->GetSculptLayers()) { ReadFn(Mesh, SculptLayers); bFoundLayers = true; } } } )
89 Возвращает bFoundLayers
```

<a id="sym-667496"></a>

## UMeshSculptLayerProperties::ReadSculptLayers::__anon06bb92430202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 72 · function

```
void UMeshSculptLayerProperties::ReadSculptLayers::__anon06bb92430202(const UE::Geometry::FDynamicMesh3& Mesh, int32 Idx)
```

Лямбда AST · строки 72–86

```
71 Захват лямбды — [this, &ReadFn, &bFoundLayers]
74 Если (Idx > 0)
76   Завершает вызов без значения
78 Если (const UE::Geometry::FDynamicMeshAttributeSet* Attributes = Mesh.Attributes())
80   Если (const UE::Geometry::FDynamicMeshSculptLayers* SculptLayers = Attributes->GetSculptLayers())
82     Вызывает ReadFn(Mesh, SculptLayers)
83     Записывает в bFoundLayers значение true
```

<a id="sym-667497"></a>

## UMeshSculptLayerProperties::EditSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 92 · function

```
void UMeshSculptLayerProperties::EditSculptLayers(TFunctionRef<void (UE::Geometry::FDynamicMesh3 & Mesh,UE::Geometry::FDynamicMeshSculptLayers * SculptLayers)> EditFn,bool bEmitChange)
```

AST · строки 92–126

```
94 Если (Tool && Tool->AllowToolMeshUpdates())
96   Вызывает Tool->UpdateToolMeshes([this, &EditFn, bEmitChange](UE::Geometry::FDynamicMesh3& Mesh, int32 Idx) -> TUniquePtr<FMeshRegionChangeBase> { // Sculpt layer UI only supports a single mesh for now if (Idx > 0) { return nullptr; } if (!InitialMesh) { InitialMesh = MakeShared<UE::Geometry::FDynamicMesh3>(Mesh); } if (UE::Geometry::FDynamicMeshAttributeSet* Attributes = Mesh.Attributes()) { if (UE::Geometry::FDynamicMeshSculptLayers* SculptLayers = Attributes->GetSculptLayers()) { EditFn(Mesh, SculptLayers); } } if (!bEmitChange) { return nullptr; } TUniquePtr<FMeshRegionChangeBase> Result(new FMeshReplacementChange(InitialMesh, MakeShared<FDynamicMesh3>(Mesh))); InitialMesh = nullptr; return MoveTemp(Result); } )
```

<a id="sym-667498"></a>

## UMeshSculptLayerProperties::EditSculptLayers::__anon06bb92430302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 97 · function

```
TUniquePtr<FMeshRegionChangeBase> UMeshSculptLayerProperties::EditSculptLayers::__anon06bb92430302(UE::Geometry::FDynamicMesh3& Mesh, int32 Idx)
```

Лямбда AST · строки 97–123

```
96 Захват лямбды — [this, &EditFn, bEmitChange]
99 Если (Idx > 0)
101   Возвращает nullptr
104 Если (!InitialMesh)
106   Записывает в InitialMesh значение MakeShared<UE::Geometry::FDynamicMesh3>(Mesh)
108 Если (UE::Geometry::FDynamicMeshAttributeSet* Attributes = Mesh.Attributes())
110   Если (UE::Geometry::FDynamicMeshSculptLayers* SculptLayers = Attributes->GetSculptLayers())
112     Вызывает EditFn(Mesh, SculptLayers)
116 Если (!bEmitChange)
118   Возвращает nullptr
120 Объявляет — TUniquePtr<FMeshRegionChangeBase> Result(new FMeshReplacementChange(InitialMesh, MakeShared<FDynamicMesh3>(Mesh)));
121 Записывает в InitialMesh значение nullptr
122 Возвращает MoveTemp(Result)
```

<a id="sym-667499"></a>

## UMeshSculptLayerProperties::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 129 · function

```
void UMeshSculptLayerProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 129–147

```
131 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
133 Вызывает EditSculptLayers([this, &PropertyChangedEvent](UE::Geometry::FDynamicMesh3& Mesh, FDynamicMeshSculptLayers* SculptLayers) { if (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UMeshSculptLayerProperties, LayerWeights)) { SetLayerWeights(SculptLayers); } if (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UMeshSculptLayerProperties, ActiveLayer)) { ActiveLayer = FMath::Clamp(ActiveLayer, NumLockedBaseLayers, SculptLayers->NumLayers() - 1); SculptLayers->SetActiveLayer(ActiveLayer); } }, PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive )
```

<a id="sym-667500"></a>

## UMeshSculptLayerProperties::PostEditChangeProperty::__anon06bb92430402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 134 · function

```
UMeshSculptLayerProperties::PostEditChangeProperty::__anon06bb92430402(UE::Geometry::FDynamicMesh3& Mesh, FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 134–144

```
133 Захват лямбды — [this, &PropertyChangedEvent]
135 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UMeshSculptLayerProperties, LayerWeights))
137   Вызывает SetLayerWeights(SculptLayers)
139 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UMeshSculptLayerProperties, ActiveLayer))
141   Записывает в ActiveLayer значение FMath::Clamp(ActiveLayer, NumLockedBaseLayers, SculptLayers->NumLayers() - 1)
142   Вызывает SculptLayers->SetActiveLayer(ActiveLayer)
```

<a id="sym-667501"></a>

## UMeshSculptLayerProperties::AddLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 150 · function

```
void UMeshSculptLayerProperties::AddLayer()
```

AST · строки 150–159

```
152 Вызывает Modify()
154 Вызывает EditSculptLayers([this](UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers) { Mesh.Attributes()->EnableSculptLayers(SculptLayers->NumLayers() + 1); LayerWeights.Add(1.0); }, true)
```

<a id="sym-667502"></a>

## UMeshSculptLayerProperties::AddLayer::__anon06bb92430502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 155 · function

```
UMeshSculptLayerProperties::AddLayer::__anon06bb92430502(UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [this]
156 Вызывает Mesh.Attributes()->EnableSculptLayers(SculptLayers->NumLayers() + 1)
157 Вызывает LayerWeights.Add(1.0)
```

<a id="sym-667503"></a>

## UMeshSculptLayerProperties::RemoveLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 161 · function

```
bool UMeshSculptLayerProperties::RemoveLayer()
```

AST · строки 161–201

```
163 Если (LayerWeights.Num() <= 1)
165   Возвращает false
167 Объявляет — bool bRemoveSuccessful = false;
169 Вызывает EditSculptLayers([this, &bRemoveSuccessful](UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers) { if (!SculptLayers->DiscardSculptLayer(ActiveLayer)) { return; } UpdateSettingsFromMesh(SculptLayers); // If the system picked a locked active layer, try to pick a different layer instead if (ActiveLayer < NumLockedBaseLayers) { // We shouldn't set a zero-weight layer as the active layer, so look for a non-zero weight layer to set int32 NonZeroLayerIdx = INDEX_NONE; for (int32 Idx = 0; Idx < LayerWeights.Num(); ++Idx) { if (LayerWeights[Idx] != 0.0) { NonZeroLayerIdx = Idx; break; } } // if all layers had zero weight, just pick the first layer and set its weight to 1.0 so it is ready to sculpt on if (NonZeroLayerIdx == INDEX_NONE) { LayerWeights[0] = 1.0; NonZeroLayerIdx = 0; SetLayerWeights(SculptLayers); } ActiveLayer = SculptLayers->SetActiveLayer(NumLockedBaseLayers + NonZeroLayerIdx); } bRemoveSuccessful = true; }, true)
200 Возвращает bRemoveSuccessful
```

<a id="sym-667504"></a>

## UMeshSculptLayerProperties::RemoveLayer::__anon06bb92430602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 170 · function

```
UMeshSculptLayerProperties::RemoveLayer::__anon06bb92430602(UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 170–199

```
169 Захват лямбды — [this, &bRemoveSuccessful]
171 Если (!SculptLayers->DiscardSculptLayer(ActiveLayer))
173   Завершает вызов без значения
175 Вызывает UpdateSettingsFromMesh(SculptLayers)
177 Если (ActiveLayer < NumLockedBaseLayers)
180   Объявляет — int32 NonZeroLayerIdx = INDEX_NONE;
181   Цикл — for (int32 Idx = 0; Idx < LayerWeights.Num(); ++Idx)
183     Если (LayerWeights[Idx] != 0.0)
185       Записывает в NonZeroLayerIdx значение Idx
186       Выходит из ближайшего цикла или switch — break;
190   Если (NonZeroLayerIdx == INDEX_NONE)
192     Записывает в LayerWeights[0] значение 1.0
193     Записывает в NonZeroLayerIdx значение 0
194     Вызывает SetLayerWeights(SculptLayers)
196   Записывает в ActiveLayer значение SculptLayers->SetActiveLayer(NumLockedBaseLayers + NonZeroLayerIdx)
198 Записывает в bRemoveSuccessful значение true
```

<a id="sym-667505"></a>

## UMeshSculptLayerProperties::RemoveLayerAtIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 203 · function

```
bool UMeshSculptLayerProperties::RemoveLayerAtIndex(const int32 IndexOfLayerToRemove)
```

AST · строки 203–267

```
206 Если (!LayerWeights.IsValidIndex(IndexOfLayerToRemove))
208   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not removed. Invalid index: %d.", IndexOfLayerToRemove)
209   Возвращает false
212 Вызывает Modify()
214 Объявляет — bool bRemoveSuccessful = false;
217 Объявляет — const int32 AdjustedIndex = IndexOfLayerToRemove + NumLockedBaseLayers;
219 Если (AdjustedIndex == ActiveLayer)
221   Записывает в bRemoveSuccessful значение RemoveLayer()
223 Иначе
225   Вызывает EditSculptLayers([this, &AdjustedIndex, &IndexOfLayerToRemove, &bRemoveSuccessful](UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers) { if (!SculptLayers->DiscardSculptLayer(AdjustedIndex)) { return; } if (ActiveLayer > IndexOfLayerToRemove) { // ideally, when deleting the active layer, we should set the prior layer to the new active one, // unless that layer's weight is 0. double LayerWeightTarget = SculptLayers->GetLayerWeights()[ActiveLayer - 1]; if (LayerWeightTarget != 0.0) { ActiveLayer = SculptLayers->SetActiveLayer(ActiveLayer - 1); } // find a different layer to set as the active one else { int32 NonZeroLayerIdx = INDEX_NONE; for (int32 Idx = 0; Idx < LayerWeights.Num(); ++Idx) { if (LayerWeights[Idx] != 0.0) { NonZeroLayerIdx = Idx; break; } } // if all layers had zero weight, just pick the first layer and set its weight to 1.0 so it is ready to sculpt on if (NonZeroLayerIdx == INDEX_NONE) { LayerWeights[0] = 1.0; NonZeroLayerIdx = 0; SetLayerWeights(SculptLayers); } ActiveLayer = SculptLayers->SetActiveLayer(NumLockedBaseLayers + NonZeroLayerIdx); } } UpdateSettingsFromMesh(SculptLayers); bRemoveSuccessful = true; }, true)
266 Возвращает bRemoveSuccessful
```

<a id="sym-667506"></a>

## UMeshSculptLayerProperties::RemoveLayerAtIndex::__anon06bb92430702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 226 · function

```
UMeshSculptLayerProperties::RemoveLayerAtIndex::__anon06bb92430702(UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 226–264

```
225 Захват лямбды — [this, &AdjustedIndex, &IndexOfLayerToRemove, &bRemoveSuccessful]
227 Если (!SculptLayers->DiscardSculptLayer(AdjustedIndex))
229   Завершает вызов без значения
231 Если (ActiveLayer > IndexOfLayerToRemove)
235   Объявляет — double LayerWeightTarget = SculptLayers->GetLayerWeights()[ActiveLayer - 1];
236   Если (LayerWeightTarget != 0.0)
238     Записывает в ActiveLayer значение SculptLayers->SetActiveLayer(ActiveLayer - 1)
241   Иначе
243     Объявляет — int32 NonZeroLayerIdx = INDEX_NONE;
244     Цикл — for (int32 Idx = 0; Idx < LayerWeights.Num(); ++Idx)
246       Если (LayerWeights[Idx] != 0.0)
248         Записывает в NonZeroLayerIdx значение Idx
249         Выходит из ближайшего цикла или switch — break;
253     Если (NonZeroLayerIdx == INDEX_NONE)
255       Записывает в LayerWeights[0] значение 1.0
256       Записывает в NonZeroLayerIdx значение 0
257       Вызывает SetLayerWeights(SculptLayers)
259     Записывает в ActiveLayer значение SculptLayers->SetActiveLayer(NumLockedBaseLayers + NonZeroLayerIdx)
262 Вызывает UpdateSettingsFromMesh(SculptLayers)
263 Записывает в bRemoveSuccessful значение true
```

<a id="sym-667507"></a>

## UMeshSculptLayerProperties::GetLayerName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 269 · function

```
FName UMeshSculptLayerProperties::GetLayerName(const int32 InIndex)
```

AST · строки 269–288

```
272 Если (!LayerWeights.IsValidIndex(InIndex))
274   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not found. Invalid index: %d.", InIndex)
275   Возвращает NAME_None
278 Объявляет — FName LayerName;
279 Вызывает ReadSculptLayers([this, &InIndex, &LayerName](const UE::Geometry::FDynamicMesh3& Mesh, const UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)->void { if (const UE::Geometry::FDynamicMeshSculptLayerAttribute* Layer = SculptLayers->GetLayer(InIndex + NumLockedBaseLayers)) { LayerName = Layer->GetName(); } UpdateSettingsFromMesh(SculptLayers); })
287 Возвращает LayerName
```

<a id="sym-667508"></a>

## UMeshSculptLayerProperties::GetLayerName::__anon06bb92430802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 280 · function

```
void UMeshSculptLayerProperties::GetLayerName::__anon06bb92430802(const UE::Geometry::FDynamicMesh3& Mesh, const UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 280–286

```
279 Захват лямбды — [this, &InIndex, &LayerName]
281 Если (const UE::Geometry::FDynamicMeshSculptLayerAttribute* Layer = SculptLayers->GetLayer(InIndex + NumLockedBaseLayers))
283   Записывает в LayerName значение Layer->GetName()
285 Вызывает UpdateSettingsFromMesh(SculptLayers)
```

<a id="sym-667509"></a>

## UMeshSculptLayerProperties::RefreshFromMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 290 · function

```
void UMeshSculptLayerProperties::RefreshFromMesh()
```

AST · строки 290–300

```
292 Вызывает ReadSculptLayers([this](const UE::Geometry::FDynamicMesh3& Mesh, const UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)->void { if (SculptLayers) { UpdateSettingsFromMesh(SculptLayers); OnMeshLayersPanelRequestRebuild.Broadcast(); } })
```

<a id="sym-667510"></a>

## UMeshSculptLayerProperties::RefreshFromMesh::__anon06bb92430902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 293 · function

```
void UMeshSculptLayerProperties::RefreshFromMesh::__anon06bb92430902(const UE::Geometry::FDynamicMesh3& Mesh, const UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 293–299

```
292 Захват лямбды — [this]
294 Если (SculptLayers)
296   Вызывает UpdateSettingsFromMesh(SculptLayers)
297   Вызывает OnMeshLayersPanelRequestRebuild.Broadcast()
```

<a id="sym-667511"></a>

## UMeshSculptLayerProperties::SetLayerName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 302 · function

```
void UMeshSculptLayerProperties::SetLayerName(const int32 InIndex,const FName InLayerName)
```

AST · строки 302–316

```
305 Если (!LayerWeights.IsValidIndex(InIndex))
307   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not found. Invalid index: %d.", InIndex)
308   Завершает вызов без значения
311 Вызывает EditSculptLayers([this, &InIndex, &InLayerName](UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers) { SculptLayers->GetLayer(InIndex + NumLockedBaseLayers)->SetName(InLayerName); UpdateSettingsFromMesh(SculptLayers); }, true)
```

<a id="sym-667512"></a>

## UMeshSculptLayerProperties::SetLayerName::__anon06bb92430a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 312 · function

```
UMeshSculptLayerProperties::SetLayerName::__anon06bb92430a02(UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 312–315

```
311 Захват лямбды — [this, &InIndex, &InLayerName]
313 Вызывает SculptLayers->GetLayer(InIndex + NumLockedBaseLayers)->SetName(InLayerName)
314 Вызывает UpdateSettingsFromMesh(SculptLayers)
```

<a id="sym-667513"></a>

## UMeshSculptLayerProperties::MoveLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 318 · function

```
void UMeshSculptLayerProperties::MoveLayer(const int32 InInitIndex,int32 InTargetIndex)
```

AST · строки 318–351

```
321 Записывает в InTargetIndex значение FMath::Clamp(InTargetIndex, 0, LayerWeights.Num() - 1)
323 Если (!LayerWeights.IsValidIndex(InInitIndex))
325   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not moved. Invalid source index, %d.", InInitIndex)
326   Завершает вызов без значения
329 Если (!LayerWeights.IsValidIndex(InTargetIndex))
331   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not moved. Invalid target index, %d.", InTargetIndex)
332   Завершает вызов без значения
335 Если (InInitIndex == InTargetIndex)
337   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not moved. Source and target index cannot be the same.")
338   Завершает вызов без значения
341 Вызывает Modify()
344 Объявляет — int32 AdjustedInitIndex = InInitIndex + NumLockedBaseLayers;
345 Объявляет — int32 AdjustedTargetIndex = InTargetIndex + NumLockedBaseLayers;
346 Вызывает EditSculptLayers([this, &AdjustedInitIndex, &AdjustedTargetIndex](UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers) { SculptLayers->MoveLayer(AdjustedInitIndex, AdjustedTargetIndex); UpdateSettingsFromMesh(SculptLayers); }, true)
```

<a id="sym-667514"></a>

## UMeshSculptLayerProperties::MoveLayer::__anon06bb92430b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 347 · function

```
UMeshSculptLayerProperties::MoveLayer::__anon06bb92430b02(UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 347–350

```
346 Захват лямбды — [this, &AdjustedInitIndex, &AdjustedTargetIndex]
348 Вызывает SculptLayers->MoveLayer(AdjustedInitIndex, AdjustedTargetIndex)
349 Вызывает UpdateSettingsFromMesh(SculptLayers)
```

<a id="sym-667515"></a>

## UMeshSculptLayerProperties::SetActiveLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 353 · function

```
void UMeshSculptLayerProperties::SetActiveLayer(const int32 InIndex)
```

AST · строки 353–377

```
356 Если (!LayerWeights.IsValidIndex(InIndex))
358   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not found. Invalid index: %d.", InIndex)
359   Завершает вызов без значения
362 Объявляет — const int32 AdjustedIndex = InIndex + NumLockedBaseLayers;
365 Если (AdjustedIndex == ActiveLayer)
367   Завершает вызов без значения
370 Записывает в ActiveLayer значение FMath::Clamp(AdjustedIndex, NumLockedBaseLayers, LayerWeights.Num())
371 Объявляет — FProperty* ActiveLayerProp = FindFProperty<FProperty>(UMeshSculptLayerProperties::StaticClass(), GET_MEMBER_NAME_CHECKED(UMeshSculptLayerProperties, ActiveLayer));
373 Объявляет — FPropertyChangedEvent PropertyChangedEvent(ActiveLayerProp);
374 Ветка препроцессора — #if WITH_EDITOR
375   Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-667516"></a>

## UMeshSculptLayerProperties::SetLayerWeight

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 379 · function

```
void UMeshSculptLayerProperties::SetLayerWeight(const int32 InIndex,double InWeight,const EPropertyChangeType::Type ChangeType)
```

AST · строки 379–405

```
382 Если (!LayerWeights.IsValidIndex(InIndex))
384   Вызывает UE_LOGF(LogSculptLayerProps, Warning, "Sculpt Layer not found. Invalid index: %d.", InIndex)
385   Завершает вызов без значения
388 Вызывает Modify()
391 Объявляет — const int32 AdjustedIndex = InIndex + NumLockedBaseLayers;
394 Если (AdjustedIndex == ActiveLayer && InWeight == 0.0)
396   Записывает в InWeight значение 0.1
399 Записывает в LayerWeights[InIndex] значение InWeight
401 Вызывает EditSculptLayers([this, &AdjustedIndex, &InWeight](UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers) { SetLayerWeights(SculptLayers); }, ChangeType != EPropertyChangeType::Interactive)
```

<a id="sym-667517"></a>

## UMeshSculptLayerProperties::SetLayerWeight::__anon06bb92430c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshSculptLayerProperties.cpp, строка 402 · function

```
UMeshSculptLayerProperties::SetLayerWeight::__anon06bb92430c02(UE::Geometry::FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshSculptLayers* SculptLayers)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this, &AdjustedIndex, &InWeight]
403 Вызывает SetLayerWeights(SculptLayers)
```

<a id="sym-667518"></a>

## UMeshStatisticsProperties::Update

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshStatisticsProperties.cpp, строка 18 · function

```
void UMeshStatisticsProperties::Update(const FDynamicMesh3 & MeshIn)
```

AST · строки 18–42

```
20 Записывает в this->Mesh значение FString::Printf(TEXT("T: %d  V: %d  E: %d"), MeshIn.TriangleCount(), MeshIn.VertexCount(), MeshIn.EdgeCount())
22 Если (MeshIn.HasAttributes())
24   Объявляет — const FDynamicMeshAttributeSet* Attribs = MeshIn.Attributes();
26   Объявляет — FString UVString;
27   Цикл — for ( int k = 0; k < Attribs->NumUVLayers(); k++)
29     Объявляет — const FDynamicMeshUVOverlay* UVLayer = Attribs->GetUVLayer(k);
30     Обновляет UVString операцией += с FString::Printf(TEXT("UV%d: %d  "), k, UVLayer->ElementCount())
32   Записывает в this->UV значение UVString
34   Записывает в this->Attributes значение FString::Printf(TEXT("Normals: %d"), Attribs->GetNormalLayer(0)->ElementCount())
36 Иначе
38   Записывает в this->UV значение FString(TEXT("none"))
39   Записывает в this->Attributes значение FString(TEXT("none"))
```

<a id="sym-667519"></a>

## UMeshUVChannelProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshUVChannelProperties.cpp, строка 14 · function

```
void UMeshUVChannelProperties::Initialize(int32 NumUVChannels,bool bInitializeSelection)
```

AST · строки 14–25

```
16 Вызывает UVChannelNamesList.Reset()
17 Цикл — for (int32 k = 0; k < NumUVChannels; ++k)
19   Вызывает UVChannelNamesList.Add(FString::Printf(TEXT("UV %d"), k))
21 Если (bInitializeSelection)
23   Записывает в UVChannel значение (NumUVChannels > 0) ? UVChannelNamesList[0] : TEXT("")
```

<a id="sym-667520"></a>

## UMeshUVChannelProperties::GetUVChannelNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshUVChannelProperties.cpp, строка 28 · function

```
const TArray<FString> & UMeshUVChannelProperties::GetUVChannelNamesFunc() const
```

Границы Ctags · строки 28–31

```
30 Возвращает UVChannelNamesList
```

<a id="sym-667521"></a>

## UMeshUVChannelProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshUVChannelProperties.cpp, строка 34 · function

```
void UMeshUVChannelProperties::Initialize(const FMeshDescription * MeshDescription,bool bInitializeSelection)
```

AST · строки 34–39

```
36 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> InstanceUVs = MeshDescription->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
38 Вызывает Initialize(InstanceUVs.GetNumChannels(), bInitializeSelection)
```

<a id="sym-667522"></a>

## UMeshUVChannelProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshUVChannelProperties.cpp, строка 41 · function

```
void UMeshUVChannelProperties::Initialize(const FDynamicMesh3 * Mesh,bool bInitializeSelection)
```

AST · строки 41–45

```
43 Объявляет — int32 NumUVChannels = Mesh->HasAttributes() ? Mesh->Attributes()->NumUVLayers() : 0;
44 Вызывает Initialize(NumUVChannels, bInitializeSelection)
```

<a id="sym-667523"></a>

## UMeshUVChannelProperties::ValidateSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshUVChannelProperties.cpp, строка 49 · function

```
bool UMeshUVChannelProperties::ValidateSelection(bool bUpdateIfInvalid)
```

AST · строки 49–61

```
51 Объявляет — int32 FoundIndex = UVChannelNamesList.IndexOfByKey(UVChannel);
52 Если (FoundIndex == INDEX_NONE)
54   Если (bUpdateIfInvalid)
56     Записывает в UVChannel значение (UVChannelNamesList.Num() > 0) ? UVChannelNamesList[0] : TEXT("")
58   Возвращает false
60 Возвращает true
```

<a id="sym-667524"></a>

## UMeshUVChannelProperties::GetSelectedChannelIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshUVChannelProperties.cpp, строка 63 · function

```
int32 UMeshUVChannelProperties::GetSelectedChannelIndex(bool bForceToZeroOnFailure)
```

AST · строки 63–71

```
65 Объявляет — int32 FoundIndex = UVChannelNamesList.IndexOfByKey(UVChannel);
66 Если (FoundIndex == INDEX_NONE)
68   Возвращает (bForceToZeroOnFailure ) ? 0 : -1
70 Возвращает FoundIndex
```

<a id="sym-667525"></a>

## UMeshWeightChannelDensityProperties::InitializeAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshWeightChannelProperties.cpp, строка 10 · function

```
void UMeshWeightChannelDensityProperties::InitializeAttributes(const UE::Geometry::FDynamicMesh3 * const Mesh)
```

AST · строки 10–24

```
12 Объявляет — using namespace UE::Geometry;
14 Вызывает AttributeNames.Reset()
15 Если (const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes())
17   Объявляет — const int32 NumLayers = Attributes->NumWeightLayers();
18   Вызывает AttributeNames.SetNum(NumLayers)
19   Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
21     Записывает в AttributeNames[LayerIdx] значение Attributes->GetWeightLayer(LayerIdx)->GetName()
```

<a id="sym-667526"></a>

## UMeshWeightChannelDensityProperties::ValidateSelectedAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshWeightChannelProperties.cpp, строка 26 · function

```
void UMeshWeightChannelDensityProperties::ValidateSelectedAttribute()
```

AST · строки 26–33

```
28 Объявляет — const int32 FoundIndex = AttributeNames.IndexOfByKey(SelectedAttribute);
29 Если (FoundIndex == INDEX_NONE)
31   Записывает в SelectedAttribute значение (AttributeNames.Num() > 0) ? AttributeNames[0] : TEXT("")
```

<a id="sym-667527"></a>

## UMeshWeightChannelDensityProperties::GetSelectedWeightAttributeIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/MeshWeightChannelProperties.cpp, строка 35 · function

```
int32 UMeshWeightChannelDensityProperties::GetSelectedWeightAttributeIndex(const UE::Geometry::FDynamicMesh3 * const Mesh) const
```

AST · строки 35–54

```
37 Объявляет — using namespace UE::Geometry;
39 Объявляет — int32 WeightMapAttributeLayerIndex = -1;
40 Если (const FDynamicMeshAttributeSet* const Attribs = Mesh->Attributes())
42   Цикл — for (int32 AttributeIndex = 0; AttributeIndex < Attribs->NumWeightLayers(); ++AttributeIndex)
44     Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = Attribs->GetWeightLayer(AttributeIndex);
46     Если (AttributeLayer->GetName() == SelectedAttribute)
48       Записывает в WeightMapAttributeLayerIndex значение AttributeIndex
49       Выходит из ближайшего цикла или switch — break;
53 Возвращает WeightMapAttributeLayerIndex
```

<a id="sym-667528"></a>

## URevolveProperties::ApplyToCurveSweepOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Properties/RevolveProperties.cpp, строка 13 · function

```
void URevolveProperties::ApplyToCurveSweepOp(const UNewMeshMaterialProperties & MaterialProperties,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,FCurveSweepOp & CurveSweepOpOut) const
```

AST · строки 13–114

```
20 Объявляет — bool bReverseProfileCurve = !RevolveUtil::ProfileIsCCWRelativeRevolve(CurveSweepOpOut.ProfileCurve, RevolutionAxisOrigin, RevolutionAxisDirection, CurveSweepOpOut.bProfileCurveIsClosed);
22 Записывает в bReverseProfileCurve значение bReverseProfileCurve ^ bFlipMesh ^ bReverseRevolutionDirection
23 Если (bReverseProfileCurve)
25   Цикл — for (int32 i = 0; i < CurveSweepOpOut.ProfileCurve.Num() / 2; ++i)
27     Вызывает Swap(CurveSweepOpOut.ProfileCurve[i], CurveSweepOpOut.ProfileCurve[CurveSweepOpOut.ProfileCurve.Num() - 1 - i])
31 Объявляет — const double TotalRevolutionDegrees = (HeightOffsetPerDegree == 0) ? RevolveDegreesClamped : RevolveDegrees;
33 Объявляет — const int32 Steps = bExplicitSteps ? NumExplicitSteps : FMath::CeilToInt(TotalRevolutionDegrees / StepsMaxDegrees);
35 Объявляет — double DegreesPerStep = TotalRevolutionDegrees / Steps;
36 Объявляет — double DegreesOffset = RevolveDegreesOffset;
37 Если (bReverseRevolutionDirection)
39   Обновляет DegreesPerStep операцией *= с -1
40   Обновляет DegreesOffset операцией *= с -1
42 Объявляет — const double DownAxisOffsetPerStep = TotalRevolutionDegrees * HeightOffsetPerDegree / Steps;
44 Если (bPathAtMidpointOfStep && DegreesPerStep != 0 && abs(DegreesPerStep) < 180)
46   Вызывает RevolveUtil::MakeProfileCurveMidpointOfFirstStep(CurveSweepOpOut.ProfileCurve, DegreesPerStep, RevolutionAxisOrigin, RevolutionAxisDirection)
50 Записывает в CurveSweepOpOut.bSweepCurveIsClosed значение bWeldFullRevolution && HeightOffsetPerDegree == 0 && TotalRevolutionDegrees == 360
51 Объявляет — const int32 NumSweepFrames = CurveSweepOpOut.bSweepCurveIsClosed ? Steps : Steps + 1;
52 Вызывает CurveSweepOpOut.SweepCurve.Reserve(NumSweepFrames)
53 Вызывает RevolveUtil::GenerateSweepCurve(RevolutionAxisOrigin, RevolutionAxisDirection, DegreesOffset, DegreesPerStep, DownAxisOffsetPerStep, NumSweepFrames, CurveSweepOpOut.SweepCurve)
57 Если (bWeldVertsOnAxis && DownAxisOffsetPerStep == 0)
59   Вызывает RevolveUtil::WeldPointsOnAxis(CurveSweepOpOut.ProfileCurve, RevolutionAxisOrigin, RevolutionAxisDirection, AxisWeldTolerance, CurveSweepOpOut.ProfileVerticesToWeld)
62 Записывает в CurveSweepOpOut.bSharpNormals значение bSharpNormals
63 Записывает в CurveSweepOpOut.SharpNormalAngleTolerance значение SharpNormalsDegreeThreshold
64 Записывает в CurveSweepOpOut.DiagonalTolerance значение QuadSplitCompactTolerance
65 Объявляет — const double UVScale = MaterialProperties.UVScale;
66 Записывает в CurveSweepOpOut.UVScale значение FVector2d(UVScale, UVScale)
67 Если (bReverseProfileCurve ^ bFlipVs)
69   Обновляет CurveSweepOpOut.UVScale[1] операцией *= с -1
70   Записывает в CurveSweepOpOut.UVOffset значение FVector2d(0, UVScale)
72 Записывает в CurveSweepOpOut.bUVsSkipFullyWeldedEdges значение bUVsSkipFullyWeldedEdges
73 Записывает в CurveSweepOpOut.bUVScaleRelativeWorld значение MaterialProperties.bWorldSpaceUVScale
74 Записывает в CurveSweepOpOut.UnitUVInWorldCoordinates значение 100
75 Выбор ветви — switch (PolygroupMode)
77   Ветка ERevolvePropertiesPolygroupMode::PerShape
78     Записывает в CurveSweepOpOut.PolygonGroupingMode значение EProfileSweepPolygonGrouping::Single
79     Выходит из ближайшего цикла или switch — break;
80   Ветка ERevolvePropertiesPolygroupMode::PerFace
81     Записывает в CurveSweepOpOut.PolygonGroupingMode значение EProfileSweepPolygonGrouping::PerFace
82     Выходит из ближайшего цикла или switch — break;
83   Ветка ERevolvePropertiesPolygroupMode::PerRevolveStep
84     Записывает в CurveSweepOpOut.PolygonGroupingMode значение EProfileSweepPolygonGrouping::PerSweepSegment
85     Выходит из ближайшего цикла или switch — break;
86   Ветка ERevolvePropertiesPolygroupMode::PerPathSegment
87     Записывает в CurveSweepOpOut.PolygonGroupingMode значение EProfileSweepPolygonGrouping::PerProfileSegment
88     Выходит из ближайшего цикла или switch — break;
90 Выбор ветви — switch (QuadSplitMode)
92   Ветка ERevolvePropertiesQuadSplit::Compact
93     Записывает в CurveSweepOpOut.QuadSplitMode значение EProfileSweepQuadSplit::ShortestDiagonal
94     Выходит из ближайшего цикла или switch — break;
95   Ветка ERevolvePropertiesQuadSplit::Uniform
96     Записывает в CurveSweepOpOut.QuadSplitMode значение EProfileSweepQuadSplit::Uniform
97     Выходит из ближайшего цикла или switch — break;
99 Выбор ветви — switch (GetCapFillMode())
101   Ветка ERevolvePropertiesCapFillMode::None
102     Записывает в CurveSweepOpOut.CapFillMode значение FCurveSweepOp::ECapFillMode::None
103     Выходит из ближайшего цикла или switch — break;
104   Ветка ERevolvePropertiesCapFillMode::Delaunay
105     Записывает в CurveSweepOpOut.CapFillMode значение FCurveSweepOp::ECapFillMode::Delaunay
106     Выходит из ближайшего цикла или switch — break;
107   Ветка ERevolvePropertiesCapFillMode::EarClipping
108     Записывает в CurveSweepOpOut.CapFillMode значение FCurveSweepOp::ECapFillMode::EarClipping
109     Выходит из ближайшего цикла или switch — break;
110   Ветка ERevolvePropertiesCapFillMode::CenterFan
111     Записывает в CurveSweepOpOut.CapFillMode значение FCurveSweepOp::ECapFillMode::CenterFan
112     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667529"></a>

## URecomputeUVsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 25 · function

```
USingleSelectionMeshEditingTool * URecomputeUVsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 25–29

```
27 Объявляет — URecomputeUVsTool* NewTool = NewObject<URecomputeUVsTool>(SceneState.ToolManager);
28 Возвращает NewTool
```

<a id="sym-667530"></a>

## URecomputeUVsToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 31 · function

```
bool URecomputeUVsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–36

```
33 Возвращает USingleSelectionMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component); }) > 0
```

<a id="sym-667531"></a>

## URecomputeUVsToolBuilder::CanBuildTool::__anon4e0033a50102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 35 · function

```
URecomputeUVsToolBuilder::CanBuildTool::__anon4e0033a50102(UActorComponent& Component)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component)
```

<a id="sym-667532"></a>

## URecomputeUVsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 43 · function

```
void URecomputeUVsTool::Setup()
```

AST · строки 43–129

```
45 Вызывает UInteractiveTool::Setup()
47 Записывает в InputMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
48 Записывает в *InputMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
50 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
51 Объявляет — FTransform TargetTransform = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
55 Записывает в Settings значение NewObject<URecomputeUVsToolProperties>(this)
56 Вызывает Settings->RestoreProperties(this)
57 Записывает в Settings->bUDIMCVAREnabled значение false
58 Записывает в Settings->bEnableUDIMLayout значение false
59 Вызывает AddToolPropertySource(Settings)
61 Записывает в UVChannelProperties значение NewObject<UMeshUVChannelProperties>(this)
62 Вызывает UVChannelProperties->RestoreProperties(this)
63 Вызывает UVChannelProperties->Initialize(InputMesh.Get(), false)
64 Вызывает UVChannelProperties->ValidateSelection(true)
65 Вызывает UVChannelProperties->WatchProperty(UVChannelProperties->UVChannel, [this](const FString& NewValue) { MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList); })
70 Вызывает AddToolPropertySource(UVChannelProperties)
72 Записывает в PolygroupLayerProperties значение NewObject<UPolygroupLayersProperties>(this)
73 Вызывает PolygroupLayerProperties->RestoreProperties(this, TEXT("RecomputeUVsTool"))
74 Вызывает PolygroupLayerProperties->InitializeGroupLayers(InputMesh.Get())
75 Вызывает PolygroupLayerProperties->WatchProperty(PolygroupLayerProperties->ActiveGroupLayer, [&](FName) { OnSelectedGroupLayerChanged(); })
76 Вызывает AddToolPropertySource(PolygroupLayerProperties)
77 Вызывает UpdateActiveGroupLayer()
79 Записывает в MaterialSettings значение NewObject<UExistingMeshMaterialProperties>(this)
80 Записывает в MaterialSettings->MaterialMode значение ESetMeshMaterialMode::Checkerboard
81 Вызывает MaterialSettings->RestoreProperties(this, TEXT("ModelingUVTools"))
82 Вызывает AddToolPropertySource(MaterialSettings)
84 Вызывает UE::ToolTarget::HideSourceObject(Target)
87 Вызывает MaterialSettings->UpdateMaterials()
89 Записывает в RecomputeUVsOpFactory значение NewObject<URecomputeUVsOpFactory>()
90 Записывает в RecomputeUVsOpFactory->OriginalMesh значение InputMesh
91 Записывает в RecomputeUVsOpFactory->InputGroups значение ActiveGroupSet
92 Записывает в RecomputeUVsOpFactory->Settings значение Settings
93 Записывает в RecomputeUVsOpFactory->TargetTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
94 Записывает в RecomputeUVsOpFactory->GetSelectedUVChannel значение [this]() { return GetSelectedUVChannel(); }
96 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
97 Вызывает Preview->Setup(GetTargetWorld(), RecomputeUVsOpFactory)
98 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Target)
99 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
100 Вызывает Preview->PreviewMesh->ReplaceMesh(*InputMesh)
101 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
102 Вызывает Preview->PreviewMesh->SetTransform(TargetTransform)
104 Вызывает Preview->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Op) { OnPreviewMeshUpdated(); })
109 Записывает в Preview->OverrideMaterial значение MaterialSettings->GetActiveOverrideMaterial()
111 Если (bCreateUVLayoutViewOnSetup)
113   Записывает в UVLayoutView значение NewObject<UUVLayoutPreview>(this)
114   Вызывает UVLayoutView->CreateInWorld(GetTargetWorld())
115   Вызывает UVLayoutView->SetSourceMaterials(MaterialSet)
116   Вызывает UVLayoutView->SetSourceWorldPosition(TargetTransform, UE::ToolTarget::GetTargetActor(Target)->GetComponentsBoundingBox())
117   Записывает в UVLayoutView->Settings->bEnabled значение false
118   Записывает в UVLayoutView->Settings->bShowWireframe значение false
119   Вызывает UVLayoutView->Settings->RestoreProperties(this, TEXT("RecomputeUVsTool"))
120   Вызывает AddToolPropertySource(UVLayoutView->Settings)
123 Вызывает Preview->InvalidateResult()
125 Вызывает SetToolDisplayName(LOCTEXT("ToolNameLocal", "UV Unwrap"))
126 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool_Regions", "Generate UVs for PolyGroups or existing UV islands of the mesh using various strategies."), EToolMessageLevel::UserNotification)
```

<a id="sym-667533"></a>

## URecomputeUVsTool::Setup::__anon4e0033a50202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 66 · function

```
URecomputeUVsTool::Setup::__anon4e0033a50202(const FString& NewValue)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [this]
67 Вызывает MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList)
```

<a id="sym-667534"></a>

## URecomputeUVsTool::Setup::__anon4e0033a50302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 75 · function

```
URecomputeUVsTool::Setup::__anon4e0033a50302(FName)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [&]
75 Вызывает OnSelectedGroupLayerChanged()
```

<a id="sym-667535"></a>

## URecomputeUVsTool::Setup::__anon4e0033a50402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 94 · function

```
URecomputeUVsTool::Setup::__anon4e0033a50402()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Возвращает GetSelectedUVChannel()
```

<a id="sym-667536"></a>

## URecomputeUVsTool::Setup::__anon4e0033a50502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 105 · function

```
URecomputeUVsTool::Setup::__anon4e0033a50502(UMeshOpPreviewWithBackgroundCompute* Op)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Вызывает OnPreviewMeshUpdated()
```

<a id="sym-667537"></a>

## URecomputeUVsTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 132 · function

```
void URecomputeUVsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 132–147

```
134 Объявляет — bool bForceMaterialUpdate = false;
135 Если (PropertySet == Settings || PropertySet == UVChannelProperties)
138   Вызывает Preview->InvalidateResult()
139   Записывает в bForceMaterialUpdate значение true
142 Если (PropertySet == MaterialSettings || bForceMaterialUpdate)
144   Вызывает MaterialSettings->UpdateMaterials()
145   Записывает в Preview->OverrideMaterial значение MaterialSettings->GetActiveOverrideMaterial()
```

<a id="sym-667538"></a>

## URecomputeUVsTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 150 · function

```
void URecomputeUVsTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 150–182

```
152 Если (UVLayoutView)
154   Вызывает UVLayoutView->Settings->SaveProperties(this, TEXT("RecomputeUVsTool"))
155   Вызывает UVLayoutView->Disconnect()
158 Вызывает UVChannelProperties->SaveProperties(this)
159 Вызывает Settings->SaveProperties(this)
160 Вызывает PolygroupLayerProperties->RestoreProperties(this, TEXT("RecomputeUVsTool"))
161 Вызывает MaterialSettings->SaveProperties(this, TEXT("ModelingUVTools"))
163 Вызывает UE::ToolTarget::ShowSourceObject(Target)
165 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
166 Если (ShutdownType == EToolShutdownType::Accept)
168   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RecomputeUVs", "Recompute UVs"))
169   Объявляет — FDynamicMesh3* NewDynamicMesh = Result.Mesh.Get();
170   Если (ensure(NewDynamicMesh))
172     Вызывает UE::ToolTarget::CommitDynamicMeshUVUpdate(Target, NewDynamicMesh)
174   Вызывает GetToolManager()->EndUndoTransaction()
177 Если (RecomputeUVsOpFactory)
179   Записывает в RecomputeUVsOpFactory значение nullptr
```

<a id="sym-667539"></a>

## URecomputeUVsTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 184 · function

```
void URecomputeUVsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 184–190

```
186 Если (UVLayoutView)
188   Вызывает UVLayoutView->Render(RenderAPI)
```

<a id="sym-667540"></a>

## URecomputeUVsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 193 · function

```
void URecomputeUVsTool::OnTick(float DeltaTime)
```

AST · строки 193–201

```
195 Вызывает Preview->Tick(DeltaTime)
197 Если (UVLayoutView)
199   Вызывает UVLayoutView->OnTick(DeltaTime)
```

<a id="sym-667541"></a>

## URecomputeUVsTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 203 · function

```
bool URecomputeUVsTool::CanAccept() const
```

AST · строки 203–206

```
205 Возвращает Super::CanAccept() && Preview->HaveValidResult()
```

<a id="sym-667542"></a>

## URecomputeUVsTool::GetSelectedUVChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 209 · function

```
int32 URecomputeUVsTool::GetSelectedUVChannel() const
```

AST · строки 209–212

```
211 Возвращает UVChannelProperties ? UVChannelProperties->GetSelectedChannelIndex(true) : 0
```

<a id="sym-667543"></a>

## URecomputeUVsTool::OnSelectedGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 214 · function

```
void URecomputeUVsTool::OnSelectedGroupLayerChanged()
```

AST · строки 214–218

```
216 Вызывает UpdateActiveGroupLayer()
217 Вызывает Preview->InvalidateResult()
```

<a id="sym-667544"></a>

## URecomputeUVsTool::UpdateActiveGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 221 · function

```
void URecomputeUVsTool::UpdateActiveGroupLayer()
```

AST · строки 221–238

```
223 Если (PolygroupLayerProperties->HasSelectedPolygroup() == false)
225   Записывает в ActiveGroupSet значение MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(InputMesh.Get())
227 Иначе
229   Объявляет — FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer;
230   Объявляет — FDynamicMeshPolygroupAttribute* FoundAttrib = UE::Geometry::FindPolygroupLayerByName(*InputMesh, SelectedName);
231   Вызывает ensureMsgf(FoundAttrib, TEXT("Selected Attribute Not Found! Falling back to Default group layer."))
232   Записывает в ActiveGroupSet значение MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(InputMesh.Get(), FoundAttrib)
234 Если (RecomputeUVsOpFactory)
236   Записывает в RecomputeUVsOpFactory->InputGroups значение ActiveGroupSet
```

<a id="sym-667545"></a>

## URecomputeUVsTool::OnPreviewMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 241 · function

```
void URecomputeUVsTool::OnPreviewMeshUpdated()
```

AST · строки 241–257

```
243 Если (UVLayoutView)
245   Объявляет — int32 UVChannel = UVChannelProperties ? UVChannelProperties->GetSelectedChannelIndex(true) : 0;
246   Вызывает Preview->PreviewMesh->ProcessMesh([&](const FDynamicMesh3& NewMesh) { UVLayoutView->UpdateUVMesh(&NewMesh, UVChannel); })
252 Если (MaterialSettings)
254   Вызывает MaterialSettings->UpdateMaterials()
```

<a id="sym-667546"></a>

## URecomputeUVsTool::OnPreviewMeshUpdated::__anon4e0033a50602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RecomputeUVsTool.cpp, строка 247 · function

```
URecomputeUVsTool::OnPreviewMeshUpdated::__anon4e0033a50602(const FDynamicMesh3& NewMesh)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&]
248 Вызывает UVLayoutView->UpdateUVMesh(&NewMesh, UVChannel)
```

<a id="sym-667547"></a>

## URemeshMeshToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 41 · function

```
bool URemeshMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 41–44

```
43 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-667548"></a>

## URemeshMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 46 · function

```
UMultiSelectionMeshEditingTool * URemeshMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 46–49

```
48 Возвращает NewObject<URemeshMeshTool>(SceneState.ToolManager)
```

<a id="sym-667549"></a>

## URemeshMeshToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 51 · function

```
const FToolTargetTypeRequirements & URemeshMeshToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 51–60

```
53 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
59 Возвращает TypeRequirements
```

<a id="sym-667550"></a>

## URemeshMeshToolProperties::URemeshMeshToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 65 · function

```
URemeshMeshToolProperties::URemeshMeshToolProperties()
```

AST · строки 65–88

```
67 Записывает в TargetTriangleCount значение 5000
68 Записывает в SmoothingStrength значение 0.25
69 Записывает в RemeshIterations значение 20
70 Записывает в MaxRemeshIterations значение 20
71 Записывает в ExtraProjectionIterations значение 5
72 Записывает в bDiscardAttributes значение false
73 Записывает в RemeshType значение ERemeshType::Standard
74 Записывает в SmoothingType значение ERemeshSmoothingType::MeanValue
75 Записывает в bPreserveSharpEdges значение true
76 Записывает в bShowGroupColors значение false
78 Записывает в TargetEdgeLength значение 5.0
79 Записывает в bFlips значение true
80 Записывает в bSplits значение true
81 Записывает в bCollapses значение true
82 Записывает в bReproject значение true
83 Записывает в bReprojectConstraints значение false
84 Записывает в BoundaryCornerAngleThreshold значение 45.0
85 Записывает в bPreventNormalFlips значение true
86 Записывает в bPreventTinyTriangles значение true
87 Записывает в bUseTargetEdgeLength значение false
```

<a id="sym-667551"></a>

## URemeshMeshTool::URemeshMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 90 · function

```
URemeshMeshTool::URemeshMeshTool(const FObjectInitializer &)
```

AST · строки 90–95

```
92 Записывает в BasicProperties значение CreateDefaultSubobject<URemeshMeshToolProperties>(TEXT("RemeshProperties"))
94 Вызывает BasicProperties->ClearFlags(RF_Transactional)
```

<a id="sym-667552"></a>

## URemeshMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 98 · function

```
void URemeshMeshTool::Setup()
```

AST · строки 98–186

```
100 Вызывает UInteractiveTool::Setup()
102 Вызывает check(BasicProperties)
103 Вызывает BasicProperties->RestoreProperties(this)
104 Записывает в MeshStatisticsProperties значение NewObject<UMeshStatisticsProperties>(this)
106 Вызывает check(Targets.Num() > 0)
107 Вызывает check(Targets[0])
110 Вызывает UE::ToolTarget::HideSourceObject(Targets[0])
111 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
112 Вызывает Preview->Setup(GetTargetWorld(), this)
113 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Targets[0])
115 Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[0]);
116 Вызывает Preview->ConfigureMaterials( MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
119 Вызывает BasicProperties->WatchProperty(BasicProperties->bShowGroupColors, [this](bool bNewValue) { UpdateVisualization();})
122 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(UE::ToolTarget::GetDynamicMeshCopy(Targets[0]))
124 Вызывает Preview->PreviewMesh->SetTransform((FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[0]))
125 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
126 Вызывает Preview->PreviewMesh->UpdatePreview(OriginalMesh.Get())
128 Записывает в OriginalMeshSpatial значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(OriginalMesh.Get(), true)
131 Записывает в InitialMeshArea значение TMeshQueries<FDynamicMesh3>::GetVolumeArea(*OriginalMesh).Y
135 Объявляет — constexpr int32 MinInitialTriangles = 5000;
136 Объявляет — constexpr int32 MaxInitialTriangles = 100'000;
137 Записывает в BasicProperties->TargetTriangleCount значение FMath::Clamp(OriginalMesh->TriangleCount(), MinInitialTriangles, MaxInitialTriangles)
138 Записывает в BasicProperties->TargetEdgeLength значение FRemeshMeshOp::CalculateTargetEdgeLength(OriginalMesh.Get(), BasicProperties->TargetTriangleCount, InitialMeshArea)
140 Записывает в WeightMapProperties значение NewObject<UMeshWeightChannelDensityProperties>(this)
141 Вызывает WeightMapProperties->RestoreProperties(this)
142 Вызывает WeightMapProperties->InitializeAttributes(OriginalMesh.Get())
143 Вызывает WeightMapProperties->ValidateSelectedAttribute()
146 Вызывает WeightMapProperties->WatchProperty(WeightMapProperties->SelectedAttribute, [this](const FName& NewName) { WeightMapProperties->ValidateSelectedAttribute(); })
153 Вызывает AddToolPropertySource(BasicProperties)
154 Вызывает AddToolPropertySource(WeightMapProperties)
155 Вызывает AddToolPropertySource(MeshStatisticsProperties)
158 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
159 Вызывает MeshElementsDisplay->CreateInWorld(Preview->PreviewMesh->GetWorld(), Preview->PreviewMesh->GetTransform())
160 Если (ensure(MeshElementsDisplay->Settings))
162   Записывает в MeshElementsDisplay->Settings->bShowWireframe значение true
163   Вызывает MeshElementsDisplay->Settings->RestoreProperties(this, TEXT("Remesh"))
164   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
166 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { Preview->ProcessCurrentMesh(ProcessFunc); })
170 Вызывает Preview->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Compute) { Compute->ProcessCurrentMesh([&](const FDynamicMesh3& ReadMesh) { MeshStatisticsProperties->Update(ReadMesh); MeshElementsDisplay->NotifyMeshChanged(); }); })
180 Вызывает Preview->InvalidateResult()
182 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Remesh"))
183 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Retriangulate the selected Mesh. Use the Boundary Constraints to preserve mesh borders. Enable Discard Attributes to ignore UV/Normal Seams. "), EToolMessageLevel::UserNotification)
```

<a id="sym-667553"></a>

## URemeshMeshTool::Setup::__anon23182bc40102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 120 · function

```
URemeshMeshTool::Setup::__anon23182bc40102(bool bNewValue)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Вызывает UpdateVisualization()
```

<a id="sym-667554"></a>

## URemeshMeshTool::Setup::__anon23182bc40202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 148 · function

```
URemeshMeshTool::Setup::__anon23182bc40202(const FName& NewName)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Вызывает WeightMapProperties->ValidateSelectedAttribute()
```

<a id="sym-667555"></a>

## URemeshMeshTool::Setup::__anon23182bc40302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 166 · function

```
URemeshMeshTool::Setup::__anon23182bc40302(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 166–168

```
166 Захват лямбды — [this]
167 Вызывает Preview->ProcessCurrentMesh(ProcessFunc)
```

<a id="sym-667556"></a>

## URemeshMeshTool::Setup::__anon23182bc40402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 171 · function

```
URemeshMeshTool::Setup::__anon23182bc40402(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 171–177

```
170 Захват лямбды — [this]
172 Вызывает Compute->ProcessCurrentMesh([&](const FDynamicMesh3& ReadMesh) { MeshStatisticsProperties->Update(ReadMesh); MeshElementsDisplay->NotifyMeshChanged(); })
```

<a id="sym-667557"></a>

## URemeshMeshTool::Setup::__anon23182bc40402::__anon23182bc40502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 173 · function

```
URemeshMeshTool::Setup::__anon23182bc40402::__anon23182bc40502(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [&]
174 Вызывает MeshStatisticsProperties->Update(ReadMesh)
175 Вызывает MeshElementsDisplay->NotifyMeshChanged()
```

<a id="sym-667558"></a>

## URemeshMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 188 · function

```
void URemeshMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 188–212

```
190 Вызывает BasicProperties->SaveProperties(this)
191 Вызывает WeightMapProperties->SaveProperties(this)
193 Если (ensure(MeshElementsDisplay->Settings))
195   Вызывает MeshElementsDisplay->Settings->SaveProperties(this, TEXT("Remesh"))
197 Вызывает MeshElementsDisplay->Disconnect()
200 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
202   Вызывает UE::ToolTarget::ShowSourceObject(Targets[ComponentIdx])
205 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
206 Если (ShutdownType == EToolShutdownType::Accept)
208   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RemeshMeshToolTransactionName", "Remesh Mesh"))
209   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Targets[0], *Result.Mesh, true)
210   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667559"></a>

## URemeshMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 214 · function

```
void URemeshMeshTool::OnTick(float DeltaTime)
```

AST · строки 214–218

```
216 Вызывает Preview->Tick(DeltaTime)
217 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
```

<a id="sym-667560"></a>

## URemeshMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 220 · function

```
TUniquePtr<FDynamicMeshOperator> URemeshMeshTool::MakeNewOperator()
```

AST · строки 220–299

```
222 Объявляет — TUniquePtr<FRemeshMeshOp> Op = MakeUnique<FRemeshMeshOp>();
224 Записывает в Op->RemeshType значение BasicProperties->RemeshType
226 Если (!BasicProperties->bUseTargetEdgeLength)
228   Записывает в Op->TargetEdgeLength значение FRemeshMeshOp::CalculateTargetEdgeLength(OriginalMesh.Get(), BasicProperties->TargetTriangleCount, InitialMeshArea)
229   Записывает в Op->TriangleCountHint значение 2.0 * BasicProperties->TargetTriangleCount
231 Иначе
233   Записывает в Op->TargetEdgeLength значение BasicProperties->TargetEdgeLength
236 Записывает в Op->bCollapses значение BasicProperties->bCollapses
237 Записывает в Op->bDiscardAttributes значение BasicProperties->bDiscardAttributes
239 Записывает в Op->bResultMustHaveAttributesEnabled значение true
240 Записывает в Op->bFlips значение BasicProperties->bFlips
241 Записывает в Op->bPreserveSharpEdges значение BasicProperties->bPreserveSharpEdges
242 Записывает в Op->MeshBoundaryConstraint значение (EEdgeRefineFlags)BasicProperties->MeshBoundaryConstraint
243 Записывает в Op->GroupBoundaryConstraint значение (EEdgeRefineFlags)BasicProperties->GroupBoundaryConstraint
244 Записывает в Op->MaterialBoundaryConstraint значение (EEdgeRefineFlags)BasicProperties->MaterialBoundaryConstraint
245 Записывает в Op->bPreventNormalFlips значение BasicProperties->bPreventNormalFlips
246 Записывает в Op->bPreventTinyTriangles значение BasicProperties->bPreventTinyTriangles
247 Записывает в Op->bReproject значение BasicProperties->bReproject
248 Записывает в Op->bReprojectConstraints значение BasicProperties->bReprojectConstraints
249 Записывает в Op->BoundaryCornerAngleThreshold значение BasicProperties->BoundaryCornerAngleThreshold
250 Записывает в Op->bSplits значение BasicProperties->bSplits
251 Записывает в Op->RemeshIterations значение BasicProperties->RemeshIterations
252 Записывает в Op->MaxRemeshIterations значение BasicProperties->MaxRemeshIterations
253 Записывает в Op->ExtraProjectionIterations значение BasicProperties->ExtraProjectionIterations
254 Записывает в Op->SmoothingStrength значение BasicProperties->SmoothingStrength
255 Записывает в Op->SmoothingType значение BasicProperties->SmoothingType
257 Объявляет — FTransform LocalToWorld = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
258 Вызывает Op->SetTransform(LocalToWorld)
260 Записывает в Op->OriginalMesh значение OriginalMesh
261 Записывает в Op->OriginalMeshSpatial значение OriginalMeshSpatial
263 Записывает в Op->ProjectionTarget значение nullptr
264 Записывает в Op->ProjectionTargetSpatial значение nullptr
267 Если (WeightMapProperties->bUseWeightMap)
269   Объявляет — int32 WeightMapAttributeLayerIndex = WeightMapProperties->GetSelectedWeightAttributeIndex(OriginalMesh.Get());
271   Если (WeightMapAttributeLayerIndex >= 0)
273     Записывает в Op->bNeedsWeightMaps значение true
274     Записывает в Op->CustomEdgeLengthScaleF значение [WeightMapAttributeLayerIndex, RelativeDensity = WeightMapProperties->RelativeDensity](const FDynamicMesh3& Mesh, int VertexA, int VertexB) -> double { if (Mesh.HasAttributes() && Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex)) { const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex); float WeightValueA; AttributeLayer->GetValue(VertexA, &WeightValueA); WeightValueA = FMath::Clamp(WeightValueA, 0.0f, 1.0f); float WeightValueB; AttributeLayer->GetValue(VertexB, &WeightValueB); WeightValueB = FMath::Clamp(WeightValueB, 0.0f, 1.0f); const double AvgWeight = 0.5 * (WeightValueA + WeightValueB); return FMath::Pow(0.5, -RelativeDensity * AvgWeight); } return 1.0; }
298 Возвращает Op
```

<a id="sym-667561"></a>

## URemeshMeshTool::MakeNewOperator::__anon23182bc40602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 275 · function

```
double URemeshMeshTool::MakeNewOperator::__anon23182bc40602(const FDynamicMesh3& Mesh, int VertexA, int VertexB)
```

Лямбда AST · строки 275–294

```
274 Захват лямбды — [WeightMapAttributeLayerIndex, RelativeDensity = WeightMapProperties->RelativeDensity]
276 Если (Mesh.HasAttributes() && Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex))
278   Объявляет — const FDynamicMeshWeightAttribute* const AttributeLayer = Mesh.Attributes()->GetWeightLayer(WeightMapAttributeLayerIndex);
280   Объявляет — float WeightValueA;
281   Вызывает AttributeLayer->GetValue(VertexA, &WeightValueA)
282   Записывает в WeightValueA значение FMath::Clamp(WeightValueA, 0.0f, 1.0f)
284   Объявляет — float WeightValueB;
285   Вызывает AttributeLayer->GetValue(VertexB, &WeightValueB)
286   Записывает в WeightValueB значение FMath::Clamp(WeightValueB, 0.0f, 1.0f)
288   Объявляет — const double AvgWeight = 0.5 * (WeightValueA + WeightValueB);
290   Возвращает FMath::Pow(0.5, -RelativeDensity * AvgWeight)
293 Возвращает 1.0
```

<a id="sym-667562"></a>

## URemeshMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 302 · function

```
void URemeshMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 302–311

```
304 Если ( Property )
306   Если ( Property->GetFName() != GET_MEMBER_NAME_CHECKED(URemeshMeshToolProperties, bShowGroupColors) )
308     Вызывает Preview->InvalidateResult()
```

<a id="sym-667563"></a>

## URemeshMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 313 · function

```
void URemeshMeshTool::UpdateVisualization()
```

AST · строки 313–329

```
315 Если (BasicProperties->bShowGroupColors)
317   Записывает в Preview->OverrideMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager())
318   Вызывает Preview->PreviewMesh->SetTriangleColorFunction([this](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); }, UPreviewMesh::ERenderUpdateMode::FastUpdate)
324 Иначе
326   Записывает в Preview->OverrideMaterial значение nullptr
327   Вызывает Preview->PreviewMesh->ClearTriangleColorFunction(UPreviewMesh::ERenderUpdateMode::FastUpdate)
```

<a id="sym-667564"></a>

## URemeshMeshTool::UpdateVisualization::__anon23182bc40702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 319 · function

```
URemeshMeshTool::UpdateVisualization::__anon23182bc40702(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [this]
320 Возвращает LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-667565"></a>

## URemeshMeshTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemeshMeshTool.cpp, строка 331 · function

```
bool URemeshMeshTool::CanAccept() const
```

AST · строки 331–334

```
333 Возвращает Super::CanAccept() && Preview->HaveValidResult()
```

<a id="sym-667566"></a>

## URemoveOccludedTrianglesToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 44 · function

```
UMultiSelectionMeshEditingTool * URemoveOccludedTrianglesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 44–47

```
46 Возвращает NewObject<URemoveOccludedTrianglesTool>(SceneState.ToolManager)
```

<a id="sym-667567"></a>

## URemoveOccludedTrianglesToolProperties::URemoveOccludedTrianglesToolProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 56 · function

```
URemoveOccludedTrianglesToolProperties::URemoveOccludedTrianglesToolProperties()
```

AST · строки 56–59

```
57 Пустое тело функции.
```

<a id="sym-667568"></a>

## URemoveOccludedTrianglesAdvancedProperties::URemoveOccludedTrianglesAdvancedProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 61 · function

```
URemoveOccludedTrianglesAdvancedProperties::URemoveOccludedTrianglesAdvancedProperties()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-667569"></a>

## URemoveOccludedTrianglesTool::URemoveOccludedTrianglesTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 66 · function

```
URemoveOccludedTrianglesTool::URemoveOccludedTrianglesTool()
```

AST · строки 66–69

```
68 Вызывает SetToolDisplayName(LOCTEXT("ProjectToTargetToolName", "Jacket"))
```

<a id="sym-667570"></a>

## URemoveOccludedTrianglesTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 71 · function

```
void URemoveOccludedTrianglesTool::Setup()
```

AST · строки 71–132

```
73 Вызывает UInteractiveTool::Setup()
76 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
78   Вызывает UE::ToolTarget::HideSourceObject(Targets[Idx])
83 Объявляет — TArray<int32> MapToFirstOccurrences;
84 Объявляет — bool bAnyHasSameSource = GetMapToSharedSourceData(MapToFirstOccurrences);
85 Вызывает TargetToPreviewIdx.SetNum(Targets.Num())
86 Вызывает PreviewToTargetIdx.Reset()
87 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < MapToFirstOccurrences.Num(); ComponentIdx++)
89   Если (MapToFirstOccurrences[ComponentIdx] == ComponentIdx)
91     Объявляет — int32 NumPreviews = PreviewToTargetIdx.Num();
92     Вызывает PreviewToTargetIdx.Add(ComponentIdx)
93     Записывает в TargetToPreviewIdx[ComponentIdx] значение NumPreviews
95   Иначе
97     Записывает в TargetToPreviewIdx[ComponentIdx] значение TargetToPreviewIdx[MapToFirstOccurrences[ComponentIdx]]
101 Если (bAnyHasSameSource)
103   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("JacketingMultipleAssetWithSameSource", "WARNING: Multiple meshes in your selection use the same source asset!  Triangles will be conservatively removed from these meshes only when they are occluded in every selected instance."), EToolMessageLevel::UserWarning)
109 Вызывает SetupPreviews()
111 Записывает в BasicProperties значение NewObject<URemoveOccludedTrianglesToolProperties>(this, TEXT("Remove Occluded Triangle Settings"))
112 Записывает в AdvancedProperties значение NewObject<URemoveOccludedTrianglesAdvancedProperties>(this, TEXT("Advanced Settings"))
113 Вызывает MakePolygroupLayerProperties()
115 Вызывает BasicProperties->WatchProperty(BasicProperties->Action, [this](EOccludedAction Action) { SetToolPropertySourceEnabled(PolygroupLayersProperties, Action == EOccludedAction::SetNewGroup); } )
120 Вызывает AddToolPropertySource(BasicProperties)
121 Вызывает AddToolPropertySource(PolygroupLayersProperties)
122 Вызывает AddToolPropertySource(AdvancedProperties)
124 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
126   Вызывает Preview->InvalidateResult()
129 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("RemoveOccludedTrianglesToolDescription", "Remove triangles that are fully contained within the selected Meshes, and hence cannot be visible with opaque shading."), EToolMessageLevel::UserNotification)
```

<a id="sym-667571"></a>

## URemoveOccludedTrianglesTool::Setup::__anon2df71f2d0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 116 · function

```
URemoveOccludedTrianglesTool::Setup::__anon2df71f2d0102(EOccludedAction Action)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Вызывает SetToolPropertySourceEnabled(PolygroupLayersProperties, Action == EOccludedAction::SetNewGroup)
```

<a id="sym-667572"></a>

## URemoveOccludedTrianglesTool::MakePolygroupLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 135 · function

```
void URemoveOccludedTrianglesTool::MakePolygroupLayerProperties()
```

AST · строки 135–160

```
137 Записывает в PolygroupLayersProperties значение NewObject<UPolygroupLayersProperties>(this, TEXT("Polygroup Layer"))
138 Объявляет — auto GetGroupLayerNames = [](const FDynamicMesh3& Mesh) { TSet<FName> Names; if (Mesh.Attributes()) { for (int32 LayerIdx = 0; LayerIdx < Mesh.Attributes()->NumPolygroupLayers(); LayerIdx++) { FName Name = Mesh.Attributes()->GetPolygroupLayer(LayerIdx)->GetName(); Names.Add(Name); } } return Names; };
153 Вызывает check(OriginalDynamicMeshes.Num() > 0)
154 Объявляет — TSet<FName> CommonLayerNames = GetGroupLayerNames(*OriginalDynamicMeshes[0]);
155 Цикл — for (int32 Idx = 1; Idx < OriginalDynamicMeshes.Num(); Idx++)
157   Записывает в CommonLayerNames значение CommonLayerNames.Intersect(GetGroupLayerNames(*OriginalDynamicMeshes[Idx]))
159 Вызывает PolygroupLayersProperties->InitializeGroupLayers(CommonLayerNames)
```

<a id="sym-667573"></a>

## URemoveOccludedTrianglesTool::MakePolygroupLayerProperties::__anon2df71f2d0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 139 · function

```
URemoveOccludedTrianglesTool::MakePolygroupLayerProperties::__anon2df71f2d0202(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 139–152

```
138 Захват лямбды — []
140 Объявляет — TSet<FName> Names;
142 Если (Mesh.Attributes())
144   Цикл — for (int32 LayerIdx = 0; LayerIdx < Mesh.Attributes()->NumPolygroupLayers(); LayerIdx++)
146     Объявляет — FName Name = Mesh.Attributes()->GetPolygroupLayer(LayerIdx)->GetName();
147     Вызывает Names.Add(Name)
151 Возвращает Names
```

<a id="sym-667574"></a>

## URemoveOccludedTrianglesTool::SetupPreviews

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 163 · function

```
void URemoveOccludedTrianglesTool::SetupPreviews()
```

AST · строки 163–290

```
165 Объявляет — int32 NumTargets = Targets.Num();
166 Объявляет — int32 NumPreviews = PreviewToTargetIdx.Num();
168 Ветка препроцессора — #if WITH_EDITOR
169   Объявляет — static const FText SlowTaskText = LOCTEXT("RemoveOccludedTrianglesInit", "Building mesh occlusion data...");
171   Объявляет — FScopedSlowTask SlowTask(NumTargets, SlowTaskText);
172   Вызывает SlowTask.MakeDialog()
175   Объявляет — auto EnterProgressFrame = [&SlowTask](float Progress) { SlowTask.EnterProgressFrame(Progress); };
179   Ветка препроцессора — #else
180     Объявляет — auto EnterProgressFrame = [](float Progress) {};
184 Объявляет — UMaterialInterface* OccludedMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor(0.9f, 0.1f, 0.9f), GetToolManager());
186 Вызывает OccludedGroupIDs.Init(-1, NumPreviews)
187 Вызывает OccludedGroupLayers.Init(-1, NumPreviews)
189 Вызывает OccluderTrees.SetNum(NumTargets)
190 Вызывает OccluderWindings.SetNum(NumTargets)
191 Вызывает OccluderTransforms.SetNum(NumTargets)
193 Вызывает OriginalDynamicMeshes.SetNum(NumPreviews)
194 Вызывает PreviewToCopyIdx.Reset()
194 Вызывает PreviewToCopyIdx.SetNum(NumPreviews)
195 Цикл — for (int32 TargetIdx = 0; TargetIdx < NumTargets; TargetIdx++)
197   Вызывает EnterProgressFrame(1)
199   Объявляет — int PreviewIdx = TargetToPreviewIdx[TargetIdx];
202   Объявляет — auto IsOccludedGroupFn = [this, PreviewIdx](const FDynamicMesh3* Mesh, int32 TriangleID) { int GroupID = OccludedGroupIDs[PreviewIdx]; if (GroupID >= 0) { int LayerIndex = OccludedGroupLayers[PreviewIdx]; if (LayerIndex < 0) { return Mesh->GetTriangleGroup(TriangleID) == GroupID; } else { check(Mesh->HasAttributes() && Mesh->Attributes()->NumPolygroupLayers() > LayerIndex); return Mesh->Attributes()->GetPolygroupLayer(LayerIndex)->GetValue(TriangleID) == GroupID; } } return false; };
221   Объявляет — bool bHasConverted = OriginalDynamicMeshes[PreviewIdx].IsValid();
223   Если (!bHasConverted)
225     Объявляет — URemoveOccludedTrianglesOperatorFactory *OpFactory = NewObject<URemoveOccludedTrianglesOperatorFactory>();
226     Записывает в OpFactory->Tool значение this
227     Записывает в OpFactory->PreviewIdx значение PreviewIdx
228     Записывает в OriginalDynamicMeshes[PreviewIdx] значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
229     Записывает в *OriginalDynamicMeshes[PreviewIdx] значение UE::ToolTarget::GetDynamicMeshCopy(Targets[TargetIdx])
231     Объявляет — UMeshOpPreviewWithBackgroundCompute* Preview = Previews.Add_GetRef(NewObject<UMeshOpPreviewWithBackgroundCompute>(OpFactory, "Preview"));
232     Вызывает Preview->Setup(GetTargetWorld(), OpFactory)
233     Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
234     Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
236     Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[TargetIdx]);
237     Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
241     Вызывает Preview->PreviewMesh->SetTransform((FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[TargetIdx]))
242     Вызывает Preview->PreviewMesh->UpdatePreview(OriginalDynamicMeshes[PreviewIdx].Get())
243     Вызывает Preview->SetVisibility(true)
245     Записывает в OccluderTrees[TargetIdx] значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(OriginalDynamicMeshes[PreviewIdx].Get())
246     Записывает в OccluderWindings[TargetIdx] значение MakeShared<TFastWindingTree<FDynamicMesh3>, ESPMode::ThreadSafe>(OccluderTrees[TargetIdx].Get())
247     Записывает в OccluderTransforms[TargetIdx] значение UE::ToolTarget::GetLocalToWorldTransform(Targets[TargetIdx])
250     Записывает в Preview->SecondaryMaterial значение OccludedMaterial
253     Вызывает Previews[PreviewIdx]->OnOpCompleted.AddLambda([this, PreviewIdx](const FDynamicMeshOperator* UncastOp) { const FRemoveOccludedTrianglesOp* Op = static_cast<const FRemoveOccludedTrianglesOp*>(UncastOp); OccludedGroupIDs[PreviewIdx] = Op->CreatedGroupID; OccludedGroupLayers[PreviewIdx] = Op->CreatedGroupLayerIndex; })
260     Вызывает Preview->PreviewMesh->EnableSecondaryTriangleBuffers(MoveTemp(IsOccludedGroupFn))
262   Иначе
265     Объявляет — int CopyIdx = PreviewCopies.Num();
266     Объявляет — UPreviewMesh* PreviewMesh = PreviewCopies.Add_GetRef(NewObject<UPreviewMesh>(this));
267     Вызывает PreviewMesh->CreateInWorld(GetTargetWorld(), (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[TargetIdx]))
269     Вызывает PreviewToCopyIdx[PreviewIdx].Add(CopyIdx)
271     Вызывает PreviewMesh->UpdatePreview(OriginalDynamicMeshes[PreviewIdx].Get())
273     Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[TargetIdx]);
274     Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
276     Вызывает PreviewMesh->SetVisible(true)
278     Записывает в OccluderTrees[TargetIdx] значение OccluderTrees[PreviewToTargetIdx[PreviewIdx]]
279     Записывает в OccluderWindings[TargetIdx] значение OccluderWindings[PreviewToTargetIdx[PreviewIdx]]
280     Записывает в OccluderTransforms[TargetIdx] значение UE::ToolTarget::GetLocalToWorldTransform(Targets[TargetIdx])
282     Вызывает PreviewMesh->SetSecondaryRenderMaterial(OccludedMaterial)
283     Вызывает PreviewMesh->EnableSecondaryTriangleBuffers(MoveTemp(IsOccludedGroupFn))
285     Вызывает Previews[PreviewIdx]->OnMeshUpdated.AddLambda([this, CopyIdx](UMeshOpPreviewWithBackgroundCompute* Compute) { PreviewCopies[CopyIdx]->UpdatePreview(Compute->PreviewMesh->GetPreviewDynamicMesh()); })
```

<a id="sym-667575"></a>

## URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 176 · function

```
URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0302(float Progress)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [&SlowTask]
177 Вызывает SlowTask.EnterProgressFrame(Progress)
```

<a id="sym-667576"></a>

## URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 180 · function

```
URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0402(float Progress)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — []
180 Пустое тело функции.
```

<a id="sym-667577"></a>

## URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 203 · function

```
URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0502(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 203–219

```
202 Захват лямбды — [this, PreviewIdx]
204 Объявляет — int GroupID = OccludedGroupIDs[PreviewIdx];
205 Если (GroupID >= 0)
207   Объявляет — int LayerIndex = OccludedGroupLayers[PreviewIdx];
208   Если (LayerIndex < 0)
210     Возвращает Mesh->GetTriangleGroup(TriangleID) == GroupID
212   Иначе
214     Вызывает check(Mesh->HasAttributes() && Mesh->Attributes()->NumPolygroupLayers() > LayerIndex)
215     Возвращает Mesh->Attributes()->GetPolygroupLayer(LayerIndex)->GetValue(TriangleID) == GroupID
218 Возвращает false
```

<a id="sym-667578"></a>

## URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 253 · function

```
URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0602(const FDynamicMeshOperator* UncastOp)
```

Лямбда AST · строки 253–257

```
253 Захват лямбды — [this, PreviewIdx]
254 Объявляет — const FRemoveOccludedTrianglesOp* Op = static_cast<const FRemoveOccludedTrianglesOp*>(UncastOp);
255 Записывает в OccludedGroupIDs[PreviewIdx] значение Op->CreatedGroupID
256 Записывает в OccludedGroupLayers[PreviewIdx] значение Op->CreatedGroupLayerIndex
```

<a id="sym-667579"></a>

## URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 285 · function

```
URemoveOccludedTrianglesTool::SetupPreviews::__anon2df71f2d0702(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 285–287

```
285 Захват лямбды — [this, CopyIdx]
286 Вызывает PreviewCopies[CopyIdx]->UpdatePreview(Compute->PreviewMesh->GetPreviewDynamicMesh())
```

<a id="sym-667580"></a>

## URemoveOccludedTrianglesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 294 · function

```
void URemoveOccludedTrianglesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 294–326

```
296 Если (ShutdownType == EToolShutdownType::Accept && AreAllTargetsValid() == false)
298   Вызывает UE_LOGF(LogTemp, Error, "Tool Target has become Invalid (possibly it has been Force Deleted). Aborting Tool.")
299   Записывает в ShutdownType значение EToolShutdownType::Cancel
303 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
305   Вызывает UE::ToolTarget::ShowSourceObject(Targets[ComponentIdx])
309 Перебор — for (UPreviewMesh* PreviewMesh : PreviewCopies)
311   Вызывает PreviewMesh->SetVisible(false)
312   Вызывает PreviewMesh->Disconnect()
313   Записывает в PreviewMesh значение nullptr
315 Вызывает PreviewCopies.Empty()
317 Объявляет — TArray<FDynamicMeshOpResult> Results;
318 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
320   Вызывает Results.Add(Preview->Shutdown())
322 Если (ShutdownType == EToolShutdownType::Accept)
324   Вызывает GenerateAsset(Results)
```

<a id="sym-667581"></a>

## URemoveOccludedTrianglesOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 328 · function

```
TUniquePtr<FDynamicMeshOperator> URemoveOccludedTrianglesOperatorFactory::MakeNewOperator()
```

AST · строки 328–401

```
330 Объявляет — TUniquePtr<FRemoveOccludedTrianglesOp> Op = MakeUnique<FRemoveOccludedTrianglesOp>();
331 Записывает в Op->NormalOffset значение Tool->AdvancedProperties->NormalOffset
332 Записывает в Op->bSetTriangleGroupInsteadOfRemoving значение Tool->BasicProperties->Action == EOccludedAction::SetNewGroup
333 Записывает в Op->ActiveGroupLayer значение Tool->PolygroupLayersProperties->ActiveGroupLayer
334 Записывает в Op->bActiveGroupLayerIsDefault значение !Tool->PolygroupLayersProperties->HasSelectedPolygroup()
336 Выбор ветви — switch (Tool->BasicProperties->OcclusionTestMethod)
338   Ветка EOcclusionCalculationUIMode::GeneralizedWindingNumber
339     Записывает в Op->InsideMode значение EOcclusionCalculationMode::FastWindingNumber
340     Выходит из ближайшего цикла или switch — break;
341   Ветка EOcclusionCalculationUIMode::RaycastOcclusionSamples
342     Записывает в Op->InsideMode значение EOcclusionCalculationMode::SimpleOcclusionTest
343     Выходит из ближайшего цикла или switch — break;
344   Ветка default
345     Вызывает ensure(false)
347 Выбор ветви — switch (Tool->BasicProperties->TriangleSampling)
349   Ветка EOcclusionTriangleSamplingUIMode::Vertices
350     Записывает в Op->TriangleSamplingMethod значение EOcclusionTriangleSampling::Vertices
351     Выходит из ближайшего цикла или switch — break;
356   Ветка EOcclusionTriangleSamplingUIMode::VerticesAndCentroids
357     Записывает в Op->TriangleSamplingMethod значение EOcclusionTriangleSampling::VerticesAndCentroids
358     Выходит из ближайшего цикла или switch — break;
359   Ветка default
360     Вызывает ensure(false)
362 Записывает в Op->WindingIsoValue значение Tool->BasicProperties->WindingIsoValue
364 Объявляет — int ComponentIndex = Tool->PreviewToTargetIdx[PreviewIdx];
365 Объявляет — FTransform LocalToWorld = (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Tool->Targets[ComponentIndex]);
366 Записывает в Op->OriginalMesh значение Tool->OriginalDynamicMeshes[PreviewIdx]
368 Если (Tool->BasicProperties->bOnlySelfOcclude)
370   Объявляет — int32 TargetIdx = Tool->PreviewToTargetIdx[PreviewIdx];
371   Вызывает Op->OccluderTrees.Add(Tool->OccluderTrees[TargetIdx])
372   Вызывает Op->OccluderWindings.Add(Tool->OccluderWindings[TargetIdx])
373   Вызывает Op->OccluderTransforms.Add(FTransformSRT3d::Identity())
375 Иначе
377   Записывает в Op->OccluderTrees значение Tool->OccluderTrees
378   Записывает в Op->OccluderWindings значение Tool->OccluderWindings
379   Записывает в Op->OccluderTransforms значение Tool->OccluderTransforms
382 Записывает в Op->AddRandomRays значение Tool->BasicProperties->AddRandomRays
384 Записывает в Op->AddTriangleSamples значение Tool->BasicProperties->AddTriangleSamples
386 Записывает в Op->ShrinkRemoval значение Tool->BasicProperties->ShrinkRemoval
388 Записывает в Op->MinAreaConnectedComponent значение Tool->BasicProperties->MinAreaIsland
390 Записывает в Op->MinTriCountConnectedComponent значение Tool->BasicProperties->MinTriCountIsland
392 Вызывает Op->SetTransform(LocalToWorld)
394 Вызывает Op->MeshTransforms.Add((FTransformSRT3d)LocalToWorld)
395 Перебор — for (int32 CopyIdx : Tool->PreviewToCopyIdx[PreviewIdx])
397   Вызывает Op->MeshTransforms.Add((FTransformSRT3d)Tool->PreviewCopies[CopyIdx]->GetTransform())
400 Возвращает Op
```

<a id="sym-667582"></a>

## URemoveOccludedTrianglesTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 403 · function

```
void URemoveOccludedTrianglesTool::OnTick(float DeltaTime)
```

AST · строки 403–428

```
405 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
407   Вызывает Preview->Tick(DeltaTime)
410 Цикл — for (int PreviewIdx = 0; PreviewIdx < Previews.Num(); PreviewIdx++)
412   Объявляет — UMeshOpPreviewWithBackgroundCompute* Preview = Previews[PreviewIdx];
413   Объявляет — bool bIsWorking = Preview->IsUsingWorkingMaterial();
414   Перебор — for (int CopyIdx : PreviewToCopyIdx[PreviewIdx])
416     Если (bIsWorking)
418       Вызывает PreviewCopies[CopyIdx]->SetOverrideRenderMaterial(Preview->WorkingMaterial)
419       Вызывает PreviewCopies[CopyIdx]->ClearSecondaryRenderMaterial()
421     Иначе
423       Вызывает PreviewCopies[CopyIdx]->ClearOverrideRenderMaterial()
424       Вызывает PreviewCopies[CopyIdx]->SetSecondaryRenderMaterial(Preview->SecondaryMaterial)
```

<a id="sym-667583"></a>

## URemoveOccludedTrianglesTool::PostEditChangeProperty

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 433 · function

```
void URemoveOccludedTrianglesTool::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 433–439

```
435 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
437   Вызывает Preview->InvalidateResult()
```

<a id="sym-667584"></a>

## URemoveOccludedTrianglesTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 442 · function

```
void URemoveOccludedTrianglesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 442–448

```
444 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
446   Вызывает Preview->InvalidateResult()
```

<a id="sym-667585"></a>

## URemoveOccludedTrianglesTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 452 · function

```
bool URemoveOccludedTrianglesTool::CanAccept() const
```

AST · строки 452–462

```
454 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
456   Если (!Preview->HaveValidResult())
458     Возвращает false
461 Возвращает Super::CanAccept()
```

<a id="sym-667586"></a>

## URemoveOccludedTrianglesTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/RemoveOccludedTrianglesTool.cpp, строка 465 · function

```
void URemoveOccludedTrianglesTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

AST · строки 465–524

```
467 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RemoveOccludedTrianglesToolTransactionName", "Remove Occluded Triangles"))
469 Вызывает check(Results.Num() == Previews.Num())
472 Объявляет — bool bWantDestroy = false;
473 Цикл — for (int32 PreviewIdx = 0; PreviewIdx < Previews.Num(); PreviewIdx++)
475   Записывает в bWantDestroy значение bWantDestroy || (Results[PreviewIdx].Mesh.Get()->TriangleCount() == 0)
478 Если (bWantDestroy)
480   Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("RemoveOccludedDestroyQuestion", "Jacketing has removed all triangles from at least one mesh. Do you actually want to delete these mesh components? Note that either way all actors will remain, and meshes that would not have all triangles removed will still be jacketed as normal."), LOCTEXT("RemoveOccludedDestroyTitle", "Delete mesh components?"));
483   Если (Ret == EAppReturnType::No || Ret == EAppReturnType::Cancel)
485     Записывает в bWantDestroy значение false
489 Объявляет — FSelectedObjectsChangeList NewSelection;
490 Цикл — for (int32 PreviewIdx = 0; PreviewIdx < Previews.Num(); PreviewIdx++)
492   Вызывает check(Results[PreviewIdx].Mesh.Get() != nullptr)
493   Объявляет — int ComponentIdx = PreviewToTargetIdx[PreviewIdx];
495   Если (Results[PreviewIdx].Mesh.Get()->TriangleCount() == 0)
497     Если (bWantDestroy)
499       Цикл — for (int TargetIdx = 0; TargetIdx < Targets.Num(); TargetIdx++)
501         Если (TargetToPreviewIdx[TargetIdx] == PreviewIdx)
503           Вызывает UE::ToolTarget::GetTargetComponent(Targets[TargetIdx])->DestroyComponent()
507     Переходит к следующей итерации — continue;
510   Вызывает UE::ToolTarget::CommitMeshDescriptionUpdateViaDynamicMesh(Targets[ComponentIdx], *Results[PreviewIdx].Mesh, true)
512   Вызывает NewSelection.Actors.Add(UE::ToolTarget::GetTargetActor(Targets[ComponentIdx]))
517 Если (bWantDestroy)
519   Записывает в NewSelection.ModificationType значение NewSelection.Actors.Num() > 0 ? ESelectedObjectsModificationType::Replace : ESelectedObjectsModificationType::Clear
520   Вызывает GetToolManager()->RequestSelectionChange(NewSelection)
523 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667587"></a>

## FBrushToolRadius::InitializeWorldSizeRange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 46 · function

```
void FBrushToolRadius::InitializeWorldSizeRange(TInterval<float> Range,bool bValidateWorldRadius)
```

AST · строки 46–57

```
48 Записывает в WorldSizeRange значение Range
49 Если (WorldRadius < WorldSizeRange.Min)
51   Записывает в WorldRadius значение WorldSizeRange.Interpolate(0.2f)
53 Иначе
53   Если (WorldRadius > WorldSizeRange.Max)
55     Записывает в WorldRadius значение WorldSizeRange.Interpolate(0.8f)
```

<a id="sym-667588"></a>

## FBrushToolRadius::GetWorldRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 59 · function

```
float FBrushToolRadius::GetWorldRadius() const
```

AST · строки 59–69

```
61 Если (SizeType == EBrushToolSizeType::Adaptive)
63   Возвращает 0.5 * WorldSizeRange.Interpolate( FMath::Max(0, AdaptiveSize) )
65 Иначе
67   Возвращает WorldRadius
```

<a id="sym-667589"></a>

## FBrushToolRadius::IncreaseRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 71 · function

```
void FBrushToolRadius::IncreaseRadius(bool bSmallStep)
```

AST · строки 71–83

```
73 Объявляет — float StepSize = (bSmallStep) ? 0.005f : 0.025f;
74 Если (SizeType == EBrushToolSizeType::Adaptive)
76   Записывает в AdaptiveSize значение FMath::Clamp(AdaptiveSize + StepSize, 0.0f, 1.0f)
78 Иначе
80   Объявляет — float dt = StepSize * 0.5 * WorldSizeRange.Size();
81   Записывает в WorldRadius значение FMath::Clamp(WorldRadius + dt, WorldSizeRange.Min, WorldSizeRange.Max)
```

<a id="sym-667590"></a>

## FBrushToolRadius::DecreaseRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 85 · function

```
void FBrushToolRadius::DecreaseRadius(bool bSmallStep)
```

AST · строки 85–97

```
87 Объявляет — float StepSize = (bSmallStep) ? 0.005f : 0.025f;
88 Если (SizeType == EBrushToolSizeType::Adaptive)
90   Записывает в AdaptiveSize значение FMath::Clamp(AdaptiveSize - StepSize, 0.0f, 1.0f)
92 Иначе
94   Объявляет — float dt = StepSize * 0.5 * WorldSizeRange.Size();
95   Записывает в WorldRadius значение FMath::Clamp(WorldRadius - dt, WorldSizeRange.Min, WorldSizeRange.Max)
```

<a id="sym-667591"></a>

## UMeshSculptToolBase::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 102 · function

```
void UMeshSculptToolBase::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в this->TargetWorld значение World
```

<a id="sym-667592"></a>

## UMeshSculptToolBase::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 107 · function

```
void UMeshSculptToolBase::Setup()
```

AST · строки 107–185

```
109 Вызывает UMeshSurfacePointTool::Setup()
111 Объявляет — const FString PropertyCacheId = GetPropertyCacheIdentifier();
113 Записывает в BrushProperties значение NewObject<USculptBrushProperties>(this)
114 Если (SharesBrushPropertiesChanges())
116   Вызывает BrushProperties->RestoreProperties(this, PropertyCacheId)
125 Записывает в GizmoProperties значение NewObject<UWorkPlaneProperties>()
126 Вызывает GizmoProperties->RestoreProperties(this, PropertyCacheId)
130 Записывает в PlaneTransformProxy значение NewObject<UTransformProxy>(this)
131 Вызывает PlaneTransformProxy->OnTransformChanged.AddUObject(this, &UMeshSculptToolBase::PlaneTransformChanged)
137 Вызывает GizmoPositionWatcher.Initialize( [this]() { return GizmoProperties->Position; }, [this](FVector NewPosition) { UpdateGizmoFromProperties(); }, GizmoProperties->Position)
140 Вызывает GizmoRotationWatcher.Initialize( [this]() { return GizmoProperties->Rotation; }, [this](FQuat NewRotation) { UpdateGizmoFromProperties(); }, GizmoProperties->Rotation)
147 Записывает в ViewProperties значение NewObject<UMeshEditingViewProperties>()
148 Вызывает ViewProperties->RestoreProperties(this, PropertyCacheId)
150 Вызывает ViewProperties->WatchProperty(ViewProperties->bShowWireframe, [this](bool bNewValue) { UpdateWireframeVisibility(bNewValue); })
152 Вызывает ViewProperties->WatchProperty(ViewProperties->MaterialMode, [this](EMeshEditingMaterialModes NewMode) { UpdateMaterialMode(NewMode); })
154 Вызывает ViewProperties->WatchProperty(ViewProperties->CustomMaterial, [this](TWeakObjectPtr<UMaterialInterface> NewMaterial) { UpdateCustomMaterial(NewMaterial); })
156 Вызывает ViewProperties->WatchProperty(ViewProperties->bFlatShading, [this](bool bNewValue) { UpdateFlatShadingSetting(bNewValue); })
158 Вызывает ViewProperties->WatchProperty(ViewProperties->Color, [this](FLinearColor NewColor) { UpdateColorSetting(NewColor); })
161 Вызывает ViewProperties->WatchProperty(ViewProperties->TransparentMaterialColor, [this](FLinearColor NewColor) { UpdateTransparentColorSetting(NewColor); })
163 Вызывает ViewProperties->WatchProperty(ViewProperties->Opacity, [this](double NewValue) { UpdateOpacitySetting(NewValue); })
165 Вызывает ViewProperties->WatchProperty(ViewProperties->bTwoSided, [this](bool bOn) { UpdateTwoSidedSetting(bOn); })
167 Вызывает ViewProperties->WatchProperty(ViewProperties->Image, [this](UTexture2D* NewImage) { UpdateImageSetting(NewImage); })
172 Записывает в BrushEditBehavior значение NewObject<ULocalTwoAxisPropertyEditInputBehavior>(this)
174 Вызывает SetupBrushEditBehaviorSetup(*BrushEditBehavior)
176 Вызывает BrushEditBehavior->OnDragUpdated.AddWeakLambda(this, [this]() { CalculateBrushRadius(); NotifyOfPropertyChangeByTool(BrushProperties); })
182 Вызывает BrushEditBehavior->Initialize()
183 Вызывает AddInputBehavior(BrushEditBehavior.Get())
```

<a id="sym-667593"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 138 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0202()
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this]
138 Возвращает GizmoProperties->Position
```

<a id="sym-667594"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 139 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0302(FVector NewPosition)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Вызывает UpdateGizmoFromProperties()
```

<a id="sym-667595"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 141 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0402()
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [this]
141 Возвращает GizmoProperties->Rotation
```

<a id="sym-667596"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 142 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0502(FQuat NewRotation)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Вызывает UpdateGizmoFromProperties()
```

<a id="sym-667597"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 151 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0602(bool bNewValue)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [this]
151 Вызывает UpdateWireframeVisibility(bNewValue)
```

<a id="sym-667598"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 153 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0702(EMeshEditingMaterialModes NewMode)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Вызывает UpdateMaterialMode(NewMode)
```

<a id="sym-667599"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 155 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0802(TWeakObjectPtr<UMaterialInterface> NewMaterial)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Вызывает UpdateCustomMaterial(NewMaterial)
```

<a id="sym-667600"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 157 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0902(bool bNewValue)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this]
157 Вызывает UpdateFlatShadingSetting(bNewValue)
```

<a id="sym-667601"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 159 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0a02(FLinearColor NewColor)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [this]
159 Вызывает UpdateColorSetting(NewColor)
```

<a id="sym-667602"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 162 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0b02(FLinearColor NewColor)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [this]
162 Вызывает UpdateTransparentColorSetting(NewColor)
```

<a id="sym-667603"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 164 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0c02(double NewValue)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [this]
164 Вызывает UpdateOpacitySetting(NewValue)
```

<a id="sym-667604"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 166 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0d02(bool bOn)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [this]
166 Вызывает UpdateTwoSidedSetting(bOn)
```

<a id="sym-667605"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 168 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0e02(UTexture2D* NewImage)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [this]
168 Вызывает UpdateImageSetting(NewImage)
```

<a id="sym-667606"></a>

## UMeshSculptToolBase::Setup::__anon7de7f45e0f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 177 · function

```
UMeshSculptToolBase::Setup::__anon7de7f45e0f02()
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [this]
178 Вызывает CalculateBrushRadius()
179 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-667607"></a>

## UMeshSculptToolBase::SetupBrushEditBehaviorSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 187 · function

```
void UMeshSculptToolBase::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

Передаёт управление MapHorizontalBrushEditBehaviorToBrushSize с аргументами OutBehavior. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает MapHorizontalBrushEditBehaviorToBrushSize(OutBehavior)
```

<a id="sym-667608"></a>

## UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 192 · function

```
void UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

AST · строки 192–228

```
194 Записывает в OutBehavior.HorizontalProperty.GetValueFunc значение [this]() { if (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive) { return BrushProperties->BrushSize.AdaptiveSize; } else { return BrushProperties->BrushSize.WorldRadius; } }
205 Записывает в OutBehavior.HorizontalProperty.SetValueFunc значение [this](float NewValue) { if (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive) { BrushProperties->BrushSize.AdaptiveSize = FMath::Clamp(NewValue, 0.f, 1.f); } else { BrushProperties->BrushSize.WorldRadius = FMath::Max(NewValue, 0.01f); } #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(USculptBrushProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USculptBrushProperties, BrushSize))); BrushProperties->PostEditChangeProperty(PropertyChangedEvent); #endif }
221 Записывает в OutBehavior.HorizontalProperty.MutateDeltaFunc значение [this](float Delta) { // Scale delta if brush size is in world units. return Delta * (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::World ? (CameraState.Position - LastBrushFrameWorld.Origin).Length() : 1.f); }
226 Записывает в OutBehavior.HorizontalProperty.Name значение LOCTEXT("BrushRadius", "Radius")
227 Записывает в OutBehavior.HorizontalProperty.bEnabled значение true
```

<a id="sym-667609"></a>

## UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize::__anon7de7f45e1002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 195 · function

```
UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize::__anon7de7f45e1002()
```

Лямбда AST · строки 195–204

```
194 Захват лямбды — [this]
196 Если (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
198   Возвращает BrushProperties->BrushSize.AdaptiveSize
200 Иначе
202   Возвращает BrushProperties->BrushSize.WorldRadius
```

<a id="sym-667610"></a>

## UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize::__anon7de7f45e1102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 206 · function

```
UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize::__anon7de7f45e1102(float NewValue)
```

Лямбда AST · строки 206–220

```
205 Захват лямбды — [this]
207 Если (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
209   Записывает в BrushProperties->BrushSize.AdaptiveSize значение FMath::Clamp(NewValue, 0.f, 1.f)
211 Иначе
213   Записывает в BrushProperties->BrushSize.WorldRadius значение FMath::Max(NewValue, 0.01f)
216 Ветка препроцессора — #if WITH_EDITOR
217   Объявляет — FPropertyChangedEvent PropertyChangedEvent(USculptBrushProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(USculptBrushProperties, BrushSize)));
218   Вызывает BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-667611"></a>

## UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize::__anon7de7f45e1202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 222 · function

```
UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize::__anon7de7f45e1202(float Delta)
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — [this]
224 Возвращает Delta * (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::World ? (CameraState.Position - LastBrushFrameWorld.Origin).Length() : 1.f)
```

<a id="sym-667612"></a>

## UMeshSculptToolBase::OnCompleteSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 230 · function

```
void UMeshSculptToolBase::OnCompleteSetup()
```

AST · строки 230–238

```
232 Вызывает RestoreAllBrushTypeProperties(this)
234 Перебор — for (auto Pair : BrushOpPropSets)
236   Вызывает SetToolPropertySourceEnabled(Pair.Value, false)
```

<a id="sym-667613"></a>

## UMeshSculptToolBase::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 241 · function

```
void UMeshSculptToolBase::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 241–301

```
243 Если (StrokeGeometry)
245   Вызывает StrokeGeometry->Disconnect()
246   Записывает в StrokeGeometry значение nullptr
249 Если (ShutdownType == EToolShutdownType::Accept && AreAllTargetsValid() == false)
251   Вызывает UE_LOGF(LogTemp, Error, "Tool Target has become Invalid (possibly it has been Force Deleted). Aborting Tool.")
252   Записывает в ShutdownType значение EToolShutdownType::Cancel
255 Вызывает UMeshSurfacePointTool::Shutdown(ShutdownType)
257 Объявляет — const FString PropertyCacheId = GetPropertyCacheIdentifier();
259 Вызывает BrushIndicatorMesh->Disconnect()
260 Записывает в BrushIndicatorMesh значение nullptr
262 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
263 Записывает в BrushIndicator значение nullptr
264 Вызывает GetToolManager()->GetPairedGizmoManager()->DeregisterGizmoType(VertexSculptIndicatorGizmoType)
266 Если (SharesBrushPropertiesChanges())
268   Вызывает BrushProperties->SaveProperties(this, PropertyCacheId)
270 Если (GizmoProperties)
272   Вызывает GizmoProperties->SaveProperties(this, PropertyCacheId)
275 Вызывает ViewProperties->SaveProperties(this, PropertyCacheId)
277 Вызывает SaveAllBrushTypeProperties(this)
281 Объявляет — UBaseDynamicMeshComponent* DynamicMeshComponent = GetSculptMeshComponent();
282 Если (DynamicMeshComponent != nullptr)
284   Вызывает UE::ToolTarget::ShowSourceObject(Target)
286   Если (ShutdownType == EToolShutdownType::Accept)
289     Вызывает DynamicMeshComponent->ApplyTransform(InitialTargetTransform, true)
292     Вызывает CommitResult(DynamicMeshComponent, false)
295   Вызывает DynamicMeshComponent->UnregisterComponent()
296   Вызывает DynamicMeshComponent->DestroyComponent()
297   Записывает в DynamicMeshComponent значение nullptr
300 Вызывает LongTransactions.CloseAll(GetToolManager())
```

<a id="sym-667614"></a>

## UMeshSculptToolBase::CommitResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 305 · function

```
void UMeshSculptToolBase::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

AST · строки 305–313

```
307 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SculptMeshToolTransactionName", "Sculpt Mesh"))
308 Вызывает Component->ProcessMesh([&](const FDynamicMesh3& CurMesh) { UE::ToolTarget::CommitDynamicMeshUpdate(Target, CurMesh, bModifiedTopology); })
312 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-667615"></a>

## UMeshSculptToolBase::CommitResult::__anon7de7f45e1302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 309 · function

```
UMeshSculptToolBase::CommitResult::__anon7de7f45e1302(const FDynamicMesh3& CurMesh)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — [&]
310 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, CurMesh, bModifiedTopology)
```

<a id="sym-667616"></a>

## UMeshSculptToolBase::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 316 · function

```
void UMeshSculptToolBase::OnTick(float DeltaTime)
```

AST · строки 316–346

```
318 Вызывает GizmoPositionWatcher.CheckAndUpdate()
319 Вызывает GizmoRotationWatcher.CheckAndUpdate()
321 Записывает в ActivePressure значение GetCurrentDevicePressure()
323 Если (InStroke() == false)
325   Вызывает SaveActiveStrokeModifiers()
327 Иначе
329   Вызывает AccumulateStrokeTime(DeltaTime)
333 Записывает в CurrentBrushFalloff значение 0.5
334 Если (GetActiveBrushOp()->PropertySet.IsValid())
336   Записывает в CurrentBrushFalloff значение FMathd::Clamp(GetActiveBrushOp()->PropertySet->GetFalloff(), 0.0, 1.0)
339 Вызывает UpdateHoverStamp(GetBrushFrameWorld())
342 Вызывает BrushIndicator->Update((float)GetCurrentBrushRadius(), HoverStamp.WorldFrame.ToFTransform(), 1.0f - (float)GetCurrentBrushFalloff())
345 Вызывает UpdateWorkPlane()
```

<a id="sym-667617"></a>

## UMeshSculptToolBase::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 349 · function

```
void UMeshSculptToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 349–372

```
351 Вызывает UMeshSurfacePointTool::Render(RenderAPI)
353 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
355 Объявляет — FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
357 Если (BrushIndicatorMaterial)
359   Объявляет — double FixedDimScale = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(RenderCameraState, HoverStamp.WorldFrame.Origin, 1.5f);
360   Вызывает BrushIndicatorMaterial->SetScalarParameterValue(TEXT("FalloffWidth"), FixedDimScale)
363 Если (ShowWorkPlane() && bDrawWorkPlaneGridLines)
365   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
366   Объявляет — FColor GridColor(128, 128, 128, 32);
367   Объявляет — float GridThickness = 0.5f*RenderCameraState.GetPDIScalingFactor();
368   Объявляет — int NumGridLines = 10;
369   Объявляет — FFrame3d DrawFrame(GizmoProperties->Position, GizmoProperties->Rotation);
370   Вызывает MeshDebugDraw::DrawSimpleFixedScreenAreaGrid(RenderCameraState, DrawFrame, NumGridLines, 45.0, GridThickness, GridColor, false, PDI, FTransform::Identity)
```

<a id="sym-667618"></a>

## UMeshSculptToolBase::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 375 · function

```
FString UMeshSculptToolBase::GetPropertyCacheIdentifier() const
```

Возвращает результат TEXT с аргументами "UMeshSculptToolBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает TEXT("UMeshSculptToolBase")
```

<a id="sym-667619"></a>

## UMeshSculptToolBase::InitializeSculptMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 381 · function

```
void UMeshSculptToolBase::InitializeSculptMeshComponent(UBaseDynamicMeshComponent * Component,AActor * Actor)
```

AST · строки 381–409

```
383 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Component, nullptr)
386 Вызывает Component->SetShadowsEnabled(false)
387 Вызывает Component->SetupAttachment(Actor->GetRootComponent())
388 Вызывает Component->RegisterComponent()
391 Объявляет — static FGetMeshParameters GetMeshParams;
392 Записывает в GetMeshParams.bWantMeshTangents значение true
393 Вызывает Component->SetMesh(UE::ToolTarget::GetDynamicMeshCopy(Target, GetMeshParams))
394 Объявляет — double MaxDimension = Component->GetMesh()->GetBounds(true).MaxDim();
398 Записывает в InitialTargetTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
400 Вызывает InitialTargetTransform.ClampMinimumScale(0.01)
401 Объявляет — FVector3d Translation = InitialTargetTransform.GetTranslation();
402 Вызывает InitialTargetTransform.SetTranslation(FVector3d::Zero())
403 Вызывает Component->ApplyTransform(InitialTargetTransform, false)
404 Записывает в CurTargetTransform значение FTransform3d(Translation)
405 Вызывает Component->SetWorldTransform((FTransform)CurTargetTransform)
408 Вызывает UE::ToolTarget::HideSourceObject(Target)
```

<a id="sym-667620"></a>

## UMeshSculptToolBase::RegisterBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 415 · function

```
void UMeshSculptToolBase::RegisterBrushType(int32 Identifier,FText Name,TUniquePtr<FMeshSculptBrushOpFactory> Factory,UMeshSculptBrushOpProps * PropSet)
```

AST · строки 415–436

```
417 Объявляет — FBrushTypeInfo TypeInfo;
418 Записывает в TypeInfo.Name значение Name
419 Записывает в TypeInfo.Identifier значение Identifier
420 Вызывает RegisteredPrimaryBrushTypes.Add(TypeInfo)
423 Если (TObjectPtr<UMeshSculptBrushOpProps>* OldPropSet = BrushOpPropSets.Find(Identifier))
425   Вызывает RemoveToolPropertySource(*OldPropSet)
428 Вызывает BrushOpPropSets.Add(Identifier, PropSet)
429 Вызывает BrushOpFactories.Add(Identifier, MoveTemp(Factory))
431 Если (!ToolPropertyObjects.Contains(PropSet))
433   Вызывает AddToolPropertySource(PropSet)
435 Вызывает SetToolPropertySourceEnabled(PropSet, false)
```

<a id="sym-667621"></a>

## UMeshSculptToolBase::RegisterSecondaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 438 · function

```
void UMeshSculptToolBase::RegisterSecondaryBrushType(int32 Identifier,FText Name,TUniquePtr<FMeshSculptBrushOpFactory> Factory,UMeshSculptBrushOpProps * PropSet)
```

AST · строки 438–459

```
440 Объявляет — FBrushTypeInfo TypeInfo;
441 Записывает в TypeInfo.Name значение Name
442 Записывает в TypeInfo.Identifier значение Identifier
443 Вызывает RegisteredSecondaryBrushTypes.Add(TypeInfo)
446 Если (TObjectPtr<UMeshSculptBrushOpProps>* OldPropSet = SecondaryBrushOpPropSets.Find(Identifier))
448   Вызывает RemoveToolPropertySource(*OldPropSet)
451 Вызывает SecondaryBrushOpPropSets.Add(Identifier, PropSet)
452 Вызывает SecondaryBrushOpFactories.Add(Identifier, MoveTemp(Factory))
454 Если (!ToolPropertyObjects.Contains(PropSet))
456   Вызывает AddToolPropertySource(PropSet)
458 Вызывает SetToolPropertySourceEnabled(PropSet, false)
```

<a id="sym-667622"></a>

## UMeshSculptToolBase::SaveAllBrushTypeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 463 · function

```
void UMeshSculptToolBase::SaveAllBrushTypeProperties(UInteractiveTool * SaveFromTool)
```

AST · строки 463–474

```
465 Объявляет — const FString PropertyCacheId = GetPropertyCacheIdentifier();
466 Перебор — for (auto Pair : BrushOpPropSets)
468   Вызывает Pair.Value->SaveProperties(SaveFromTool, PropertyCacheId)
470 Перебор — for (auto Pair : SecondaryBrushOpPropSets)
472   Вызывает Pair.Value->SaveProperties(SaveFromTool, PropertyCacheId)
```

<a id="sym-667623"></a>

## UMeshSculptToolBase::RestoreAllBrushTypeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 475 · function

```
void UMeshSculptToolBase::RestoreAllBrushTypeProperties(UInteractiveTool * RestoreToTool)
```

AST · строки 475–486

```
477 Объявляет — const FString PropertyCacheId = GetPropertyCacheIdentifier();
478 Перебор — for (auto Pair : BrushOpPropSets)
480   Вызывает Pair.Value->RestoreProperties(RestoreToTool, PropertyCacheId)
482 Перебор — for (auto Pair : SecondaryBrushOpPropSets)
484   Вызывает Pair.Value->RestoreProperties(RestoreToTool, PropertyCacheId)
```

<a id="sym-667624"></a>

## UMeshSculptToolBase::SetActivePrimaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 489 · function

```
void UMeshSculptToolBase::SetActivePrimaryBrushType(int32 Identifier)
```

AST · строки 489–515

```
491 Объявляет — TUniquePtr<FMeshSculptBrushOpFactory>* Factory = BrushOpFactories.Find(Identifier);
492 Если (Factory == nullptr)
494   Вызывает ensure(false)
495   Завершает вызов без значения
498 Если (PrimaryVisiblePropSet != nullptr)
500   Вызывает SetToolPropertySourceEnabled(PrimaryVisiblePropSet, false)
501   Записывает в PrimaryVisiblePropSet значение nullptr
504 Записывает в PrimaryBrushOp значение (*Factory)->Build()
505 Записывает в PrimaryBrushOp->Falloff значение PrimaryFalloff
507 Объявляет — TObjectPtr<UMeshSculptBrushOpProps>* FoundProps = BrushOpPropSets.Find(Identifier);
508 Если (FoundProps != nullptr)
510   Вызывает SetToolPropertySourceEnabled(*FoundProps, bBrushOpPropsVisible)
511   Записывает в PrimaryVisiblePropSet значение *FoundProps
513   Записывает в PrimaryBrushOp->PropertySet значение PrimaryVisiblePropSet
```

<a id="sym-667625"></a>

## UMeshSculptToolBase::SetActiveSecondaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 519 · function

```
void UMeshSculptToolBase::SetActiveSecondaryBrushType(int32 Identifier)
```

AST · строки 519–547

```
521 Объявляет — TUniquePtr<FMeshSculptBrushOpFactory>* Factory = SecondaryBrushOpFactories.Find(Identifier);
522 Если (Factory == nullptr)
524   Вызывает ensure(false)
525   Завершает вызов без значения
528 Если (SecondaryVisiblePropSet != nullptr)
530   Вызывает SetToolPropertySourceEnabled(SecondaryVisiblePropSet, false)
531   Записывает в SecondaryVisiblePropSet значение nullptr
534 Записывает в SecondaryBrushOp значение (*Factory)->Build()
535 Объявляет — TSharedPtr<FMeshSculptFallofFunc> SecondaryFalloff = MakeShared<FMeshSculptFallofFunc>();
535 Операция — ;
536 Записывает в SecondaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeStandardSmoothFalloff()
537 Записывает в SecondaryBrushOp->Falloff значение SecondaryFalloff
539 Объявляет — TObjectPtr<UMeshSculptBrushOpProps>* FoundProps = SecondaryBrushOpPropSets.Find(Identifier);
540 Если (FoundProps != nullptr)
542   Вызывает SetToolPropertySourceEnabled(*FoundProps, bBrushOpPropsVisible)
543   Записывает в SecondaryVisiblePropSet значение *FoundProps
545   Записывает в SecondaryBrushOp->PropertySet значение SecondaryVisiblePropSet
```

<a id="sym-667626"></a>

## UMeshSculptToolBase::GetActiveBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 551 · function

```
TUniquePtr<FMeshSculptBrushOp> & UMeshSculptToolBase::GetActiveBrushOp()
```

Границы Ctags · строки 551–561

```
553 Если (GetInSmoothingStroke())
555   Возвращает SecondaryBrushOp
557 Иначе
559   Возвращает PrimaryBrushOp
```

<a id="sym-667627"></a>

## UMeshSculptToolBase::SetBrushOpPropsVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 563 · function

```
void UMeshSculptToolBase::SetBrushOpPropsVisibility(bool bVisible)
```

AST · строки 563–574

```
565 Записывает в bBrushOpPropsVisible значение bVisible
566 Если (PrimaryVisiblePropSet)
568   Вызывает SetToolPropertySourceEnabled(PrimaryVisiblePropSet, bVisible)
570 Если (SecondaryVisiblePropSet)
572   Вызывает SetToolPropertySourceEnabled(SecondaryVisiblePropSet, bVisible)
```

<a id="sym-667628"></a>

## UMeshSculptToolBase::RegisterStandardFalloffTypes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 577 · function

```
void UMeshSculptToolBase::RegisterStandardFalloffTypes()
```

AST · строки 577–587

```
579 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("Smooth", "Smooth"), TEXT("Smooth"), (int32)EMeshSculptFalloffType::Smooth})
580 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("Linear", "Linear"), TEXT("Linear"), (int32)EMeshSculptFalloffType::Linear } )
581 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("Inverse", "Inverse"), TEXT("Inverse"), (int32)EMeshSculptFalloffType::Inverse } )
582 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("Round", "Round"), TEXT("Round"), (int32)EMeshSculptFalloffType::Round } )
583 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("BoxSmooth", "BoxSmooth"), TEXT("BoxSmooth"), (int32)EMeshSculptFalloffType::BoxSmooth } )
584 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("BoxLinear", "BoxLinear"), TEXT("BoxLinear"), (int32)EMeshSculptFalloffType::BoxLinear } )
585 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("BoxInverse", "BoxInverse"), TEXT("BoxInverse"), (int32)EMeshSculptFalloffType::BoxInverse } )
586 Вызывает RegisteredPrimaryFalloffTypes.Add( FFalloffTypeInfo{ LOCTEXT("BoxRound", "BoxRound"), TEXT("BoxRound"), (int32)EMeshSculptFalloffType::BoxRound } )
```

<a id="sym-667629"></a>

## UMeshSculptToolBase::SetPrimaryFalloffType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 589 · function

```
void UMeshSculptToolBase::SetPrimaryFalloffType(EMeshSculptFalloffType FalloffType)
```

AST · строки 589–620

```
591 Записывает в PrimaryFalloff значение MakeShared<FMeshSculptFallofFunc>()
592 Выбор ветви — switch (FalloffType)
594   Ветка default
595   Ветка EMeshSculptFalloffType::Smooth
596     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeStandardSmoothFalloff()
597     Выходит из ближайшего цикла или switch — break;
598   Ветка EMeshSculptFalloffType::Linear
599     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeLinearFalloff()
600     Выходит из ближайшего цикла или switch — break;
601   Ветка EMeshSculptFalloffType::Inverse
602     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeInverseFalloff()
603     Выходит из ближайшего цикла или switch — break;
604   Ветка EMeshSculptFalloffType::Round
605     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeRoundFalloff()
606     Выходит из ближайшего цикла или switch — break;
607   Ветка EMeshSculptFalloffType::BoxSmooth
608     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeSmoothBoxFalloff()
609     Выходит из ближайшего цикла или switch — break;
610   Ветка EMeshSculptFalloffType::BoxLinear
611     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeLinearBoxFalloff()
612     Выходит из ближайшего цикла или switch — break;
613   Ветка EMeshSculptFalloffType::BoxInverse
614     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeInverseBoxFalloff()
615     Выходит из ближайшего цикла или switch — break;
616   Ветка EMeshSculptFalloffType::BoxRound
617     Записывает в PrimaryFalloff->FalloffFunc значение UE::SculptFalloffs::MakeRoundBoxFalloff()
618     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667630"></a>

## UMeshSculptToolBase::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 625 · function

```
bool UMeshSculptToolBase::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 625–645

```
627 Объявляет — FRay3d LocalRay = GetLocalRay(Ray);
629 Объявляет — int HitTID = FindHitSculptMeshTriangle(LocalRay);
630 Если (HitTID != IndexConstants::InvalidID)
632   Объявляет — FTriangle3d Triangle;
633   Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
634   Вызывает Mesh->GetTriVertices(HitTID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
635   Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
636   Вызывает Query.Find()
638   Записывает в OutHit.FaceIndex значение HitTID
639   Записывает в OutHit.Distance значение Query.RayParameter
640   Записывает в OutHit.Normal значение (FVector)CurTargetTransform.TransformNormal(Mesh->GetTriNormal(HitTID))
641   Записывает в OutHit.ImpactPoint значение (FVector)CurTargetTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
642   Возвращает true
644 Возвращает false
```

<a id="sym-667631"></a>

## UMeshSculptToolBase::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 647 · function

```
void UMeshSculptToolBase::OnBeginDrag(const FRay & WorldRay)
```

AST · строки 647–673

```
649 Вызывает SaveActiveStrokeModifiers()
651 Объявляет — FHitResult OutHit;
652 Если (HitTest(WorldRay, OutHit))
654   Записывает в bInStroke значение true
655   Вызывает ResetStrokeTime()
656   Вызывает PendingInputRays.Reset()
657   Вызывает PreviousInputRay.Reset()
658   Вызывает PreviousUnfilteredHitPosition.Reset()
660   Вызывает UpdateBrushTargetPlaneFromHit(WorldRay, OutHit)
663   Вызывает PendingInputRays.Add({ .Ray = WorldRay, .Timestamp = ActiveStrokeTime, .Pressure = GetActivePressure() })
664   Записывает в PendingStampRay значение WorldRay
665   Записывает в bIsStampPending значение true
668   Записывает в PrimaryBrushOp->Falloff значение PrimaryFalloff
670   Вызывает OnBeginStroke(WorldRay)
671   Вызывает OnUpdateDrag(WorldRay)
```

<a id="sym-667632"></a>

## UMeshSculptToolBase::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 675 · function

```
void UMeshSculptToolBase::OnUpdateDrag(const FRay & WorldRay)
```

AST · строки 675–682

```
677 Если (InStroke())
679   Вызывает PendingInputRays.Add({ .Ray = WorldRay, .Timestamp = ActiveStrokeTime, .Pressure = GetActivePressure() })
680   Записывает в PendingStampRay значение WorldRay
```

<a id="sym-667633"></a>

## UMeshSculptToolBase::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 684 · function

```
void UMeshSculptToolBase::OnEndDrag(const FRay & Ray)
```

AST · строки 684–692

```
686 Записывает в bInStroke значение false
689 Записывает в bIsStampPending значение false
691 Вызывает OnEndStroke()
```

<a id="sym-667634"></a>

## UMeshSculptToolBase::OnCancelDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 694 · function

```
void UMeshSculptToolBase::OnCancelDrag()
```

AST · строки 694–702

```
696 Записывает в bInStroke значение false
699 Записывает в bIsStampPending значение false
701 Вызывает OnCancelStroke()
```

<a id="sym-667635"></a>

## UMeshSculptToolBase::GetLocalRay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 704 · function

```
FRay3d UMeshSculptToolBase::GetLocalRay(const FRay & WorldRay) const
```

AST · строки 704–710

```
706 Объявляет — FRay3d LocalRay(CurTargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), CurTargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
708 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
709 Возвращает LocalRay
```

<a id="sym-667636"></a>

## UMeshSculptToolBase::GetBrushSizePressureSensitivityEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 712 · function

```
bool UMeshSculptToolBase::GetBrushSizePressureSensitivityEnabled() const
```

AST · строки 712–719

```
714 Если (ToolPropertyObjects.Contains(BrushProperties) && BrushProperties->BrushSize.bToolSupportsPressureSensitivity)
716   Возвращает BrushProperties->BrushSize.bEnablePressureSensitivity
718 Возвращает false
```

<a id="sym-667637"></a>

## UMeshSculptToolBase::GetBrushStrengthPressureEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 721 · function

```
bool UMeshSculptToolBase::GetBrushStrengthPressureEnabled()
```

AST · строки 721–729

```
723 Объявляет — TUniquePtr<FMeshSculptBrushOp>& BrushOp = GetActiveBrushOp();
724 Если (BrushOp->PropertySet.IsValid())
726   Возвращает BrushOp->PropertySet->GetStrengthPressureEnabled()
728 Возвращает false
```

<a id="sym-667638"></a>

## UMeshSculptToolBase::SetBrushStrengthPressureEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 731 · function

```
void UMeshSculptToolBase::SetBrushStrengthPressureEnabled(const bool bEnabled)
```

AST · строки 731–738

```
733 Объявляет — TUniquePtr<FMeshSculptBrushOp>& BrushOp = GetActiveBrushOp();
734 Если (BrushOp->PropertySet.IsValid())
736   Записывает в BrushOp->PropertySet->bIsStrengthPressureEnabled значение bEnabled
```

<a id="sym-667639"></a>

## UMeshSculptToolBase::UpdateBrushFrameWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 740 · function

```
void UMeshSculptToolBase::UpdateBrushFrameWorld(const FVector3d & NewPosition,const FVector3d & NewNormal)
```

AST · строки 740–782

```
742 Объявляет — FFrame3d PrevBrushFrameWorld = LastBrushFrameWorld;
744 Объявляет — bool bTriedFrameRepair = false;
745 Операция — retry_frame_update: FFrame3d NewFrame = LastBrushFrameWorld;
747 Записывает в NewFrame.Origin значение NewPosition
748 Вызывает NewFrame.AlignAxis(2, NewNormal)
749 Объявляет — FVector3d CameraUp = (FVector3d)CameraState.Up();
751 Если (FMathd::Abs(CameraUp.Dot(NewNormal)) < 0.98)
753   Вызывает NewFrame.ConstrainedAlignAxis(1, CameraUp, NewFrame.Z())
756 Если ( (NewFrame.Rotation.Length() - 1.0) > 0.1 )
758   Записывает в LastBrushFrameWorld значение FFrame3d(LastBrushFrameWorld.Origin)
759   Если (bTriedFrameRepair == false)
761     Записывает в bTriedFrameRepair значение true
762     Переходит к метке — goto retry_frame_update;
766 Если (InStroke() && BrushProperties->Lazyness > 0)
768   Объявляет — double t = FMathd::Lerp(1.0, 0.1, (double)BrushProperties->Lazyness);
769   Записывает в LastBrushFrameWorld.Origin значение UE::Geometry::Lerp(LastBrushFrameWorld.Origin, NewFrame.Origin, t)
770   Записывает в LastBrushFrameWorld.Rotation значение FQuaterniond(LastBrushFrameWorld.Rotation, NewFrame.Rotation, t)
772 Иначе
774   Записывает в LastBrushFrameWorld значение NewFrame
777 Обновляет ActiveStrokePathArcLen операцией += с Distance(LastBrushFrameWorld.Origin, PrevBrushFrameWorld.Origin)
779 Записывает в LastBrushFrameLocal значение LastBrushFrameWorld
780 Вызывает LastBrushFrameLocal.Transform(CurTargetTransform.InverseUnsafe())
```

<a id="sym-667640"></a>

## UMeshSculptToolBase::AlignBrushToView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 784 · function

```
void UMeshSculptToolBase::AlignBrushToView()
```

AST · строки 784–787

```
786 Вызывает UpdateBrushFrameWorld(GetBrushFrameWorld().Origin, -(FVector3d)CameraState.Forward())
```

<a id="sym-667641"></a>

## UMeshSculptToolBase::UpdateBrushTargetPlaneFromHit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 791 · function

```
void UMeshSculptToolBase::UpdateBrushTargetPlaneFromHit(const FRay & WorldRayIn,const FHitResult & Hit)
```

AST · строки 791–796

```
793 Объявляет — FRay3d WorldRay(WorldRayIn);
794 Объявляет — FVector3d WorldPosWithBrushDepth = WorldRay.PointAt(Hit.Distance) + GetCurrentBrushDepth() * GetCurrentBrushRadius() * WorldRay.Direction;
795 Записывает в ActiveBrushTargetPlaneWorld значение FFrame3d(WorldPosWithBrushDepth, -WorldRay.Direction)
```

<a id="sym-667642"></a>

## UMeshSculptToolBase::ProjectWorldRayOnActivePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 798 · function

```
bool UMeshSculptToolBase::ProjectWorldRayOnActivePlane(const FRay & WorldRayIn,FVector3d & ProjectedPosition,FVector3d & ProjectedNormal) const
```

AST · строки 798–804

```
800 Объявляет — FRay3d WorldRay(WorldRayIn);
801 Вызывает ActiveBrushTargetPlaneWorld.RayPlaneIntersection(WorldRay.Origin, WorldRay.Direction, 2, ProjectedPosition)
802 Записывает в ProjectedNormal значение ActiveBrushTargetPlaneWorld.Z()
803 Возвращает true
```

<a id="sym-667643"></a>

## UMeshSculptToolBase::ProjectWorldRayOnTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 806 · function

```
bool UMeshSculptToolBase::ProjectWorldRayOnTargetMesh(const FRay & WorldRayIn,bool bFallbackToViewPlane,FVector3d & ProjectedPosition,FVector3d & ProjectedNormal,int32 & HitTriangle) const
```

AST · строки 806–830

```
808 Объявляет — FRay3d WorldRay(WorldRayIn);
809 Объявляет — FRay3d LocalRay = GetLocalRay(WorldRayIn);
810 Объявляет — int32 HitTID = FindHitTargetMeshTriangleConst(LocalRay);
811 Если (HitTID != IndexConstants::InvalidID)
813   Объявляет — const FDynamicMesh3* BaseMesh = GetBaseMesh();
814   Объявляет — FIntrRay3Triangle3d Query = TMeshQueries<FDynamicMesh3>::TriangleIntersection(*BaseMesh, HitTID, LocalRay);
815   Записывает в ProjectedNormal значение CurTargetTransform.TransformNormal(BaseMesh->GetTriNormal(HitTID))
816   Записывает в ProjectedPosition значение CurTargetTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
817   Записывает в HitTriangle значение HitTID
818   Возвращает true
821 Если (bFallbackToViewPlane)
823   Объявляет — FFrame3d BrushPlane(GetBrushFrameWorld().Origin, (FVector3d)CameraState.Forward());
824   Вызывает BrushPlane.RayPlaneIntersection(WorldRay.Origin, WorldRay.Direction, 2, ProjectedPosition)
825   Записывает в ProjectedNormal значение ActiveBrushTargetPlaneWorld.Z()
826   Возвращает true
829 Возвращает false
```

<a id="sym-667644"></a>

## UMeshSculptToolBase::ProjectWorldRayOnSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 832 · function

```
bool UMeshSculptToolBase::ProjectWorldRayOnSculptMesh(const FRay & WorldRayIn,bool bFallbackToViewPlane,FVector3d & ProjectedPosition,FVector3d & ProjectedNormal,int32 & HitTriangle) const
```

AST · строки 832–858

```
834 Записывает в HitTriangle значение IndexConstants::InvalidID
836 Объявляет — FRay3d WorldRay(WorldRayIn);
837 Объявляет — FRay3d LocalRay = GetLocalRay(WorldRayIn);
838 Объявляет — int32 HitTID = FindHitSculptMeshTriangleConst(LocalRay);
839 Если (HitTID != IndexConstants::InvalidID)
841   Объявляет — const FDynamicMesh3* SculptMesh = GetSculptMesh();
842   Объявляет — FIntrRay3Triangle3d Query = TMeshQueries<FDynamicMesh3>::TriangleIntersection(*SculptMesh, HitTID, LocalRay);
843   Записывает в ProjectedNormal значение CurTargetTransform.TransformNormal(SculptMesh->GetTriNormal(HitTID))
844   Записывает в ProjectedPosition значение CurTargetTransform.TransformPosition(LocalRay.PointAt(Query.RayParameter))
845   Записывает в HitTriangle значение HitTID
846   Возвращает true
849 Если (bFallbackToViewPlane)
851   Объявляет — FFrame3d BrushPlane(GetBrushFrameWorld().Origin, (FVector3d)CameraState.Forward());
852   Вызывает BrushPlane.RayPlaneIntersection(WorldRay.Origin, WorldRay.Direction, 2, ProjectedPosition)
853   Записывает в ProjectedNormal значение ActiveBrushTargetPlaneWorld.Z()
854   Возвращает true
857 Возвращает false
```

<a id="sym-667645"></a>

## UMeshSculptToolBase::UpdateBrushPositionOnActivePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 860 · function

```
bool UMeshSculptToolBase::UpdateBrushPositionOnActivePlane(const FRay & WorldRayIn)
```

AST · строки 860–868

```
862 Записывает в LastBrushTriangleID значение IndexConstants::InvalidID
863 Объявляет — FVector3d NewHitPosWorld;
864 Объявляет — FVector3d NewHitNormalWorld;
865 Объявляет — bool bHit = ProjectWorldRayOnActivePlane(WorldRayIn, NewHitPosWorld, NewHitNormalWorld);
866 Вызывает UpdateBrushFrameWorld(NewHitPosWorld, ActiveBrushTargetPlaneWorld.Z())
867 Возвращает bHit
```

<a id="sym-667646"></a>

## UMeshSculptToolBase::UpdateBrushPositionOnTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 870 · function

```
bool UMeshSculptToolBase::UpdateBrushPositionOnTargetMesh(const FRay & WorldRayIn,bool bFallbackToViewPlane)
```

AST · строки 870–885

```
872 Записывает в LastBrushTriangleID значение IndexConstants::InvalidID
873 Объявляет — FRay3d LocalRay = GetLocalRay(WorldRayIn);
874 Объявляет — FVector3d NewHitPosWorld;
875 Объявляет — FVector3d NewHitNormalWorld;
876 Объявляет — int32 HitTID;
877 Объявляет — bool bHit = ProjectWorldRayOnTargetMesh(WorldRayIn, bFallbackToViewPlane, NewHitPosWorld, NewHitNormalWorld, HitTID);
878 Вызывает UpdateBrushFrameWorld(NewHitPosWorld, NewHitNormalWorld)
879 Вызывает UpdateHitTargetMeshTriangle(HitTID, LocalRay)
880 Если (HitTID != IndexConstants::InvalidID)
882   Записывает в LastBrushTriangleID значение HitTID
884 Возвращает bHit
```

<a id="sym-667647"></a>

## UMeshSculptToolBase::UpdateBrushPositionOnSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 887 · function

```
bool UMeshSculptToolBase::UpdateBrushPositionOnSculptMesh(const FRay & WorldRayIn,bool bFallbackToViewPlane)
```

AST · строки 887–902

```
889 Записывает в LastBrushTriangleID значение IndexConstants::InvalidID
890 Объявляет — FRay3d LocalRay = GetLocalRay(WorldRayIn);
891 Объявляет — FVector3d NewHitPosWorld;
892 Объявляет — FVector3d NewHitNormalWorld;
893 Объявляет — int32 HitTID;
894 Объявляет — bool bHit = ProjectWorldRayOnSculptMesh(WorldRayIn, bFallbackToViewPlane, NewHitPosWorld, NewHitNormalWorld, HitTID);
895 Вызывает UpdateBrushFrameWorld(NewHitPosWorld, NewHitNormalWorld)
896 Вызывает UpdateHitSculptMeshTriangle(HitTID, LocalRay)
897 Если (HitTID != IndexConstants::InvalidID)
899   Записывает в LastBrushTriangleID значение HitTID
901 Возвращает bHit
```

<a id="sym-667648"></a>

## UMeshSculptToolBase::SaveActiveStrokeModifiers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 904 · function

```
void UMeshSculptToolBase::SaveActiveStrokeModifiers()
```

AST · строки 904–908

```
906 Записывает в bSmoothing значение GetShiftToggle()
907 Записывает в bInvert значение GetCtrlToggle()
```

<a id="sym-667649"></a>

## UMeshSculptToolBase::UpdateHoverStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 911 · function

```
void UMeshSculptToolBase::UpdateHoverStamp(const FFrame3d & StampFrameWorld)
```

AST · строки 911–916

```
913 Записывает в HoverStamp.WorldFrame значение StampFrameWorld
914 Записывает в HoverStamp.LocalFrame значение HoverStamp.WorldFrame
915 Вызывает HoverStamp.LocalFrame.Transform(CurTargetTransform.InverseUnsafe())
```

<a id="sym-667650"></a>

## UMeshSculptToolBase::GetStampTemporalFlowRate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 918 · function

```
float UMeshSculptToolBase::GetStampTemporalFlowRate() const
```

AST · строки 918–921

```
920 Возвращает BrushProperties->FlowRate
```

<a id="sym-667651"></a>

## UMeshSculptToolBase::ProcessPerTickStamps

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 923 · function

```
void UMeshSculptToolBase::ProcessPerTickStamps(TFunction<bool (const FRay & StampRay)> UpdateStampPosition,TFunction<void (int StampIndex,const FRay & StampRay)> ExecuteStampOperation)
```

AST · строки 923–926

```
925 Вызывает ProcessPerTickStamps(UpdateStampPosition, [](int StampCount) {}, ExecuteStampOperation, [] {})
```

<a id="sym-667652"></a>

## UMeshSculptToolBase::ProcessPerTickStamps::__anon7de7f45e1402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 925 · function

```
UMeshSculptToolBase::ProcessPerTickStamps::__anon7de7f45e1402(int StampCount)
```

Лямбда AST · строки 925–925

```
925 Захват лямбды — []
925 Пустое тело функции.
```

<a id="sym-667653"></a>

## UMeshSculptToolBase::ProcessPerTickStamps::__anon7de7f45e1502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 925 · function

```
UMeshSculptToolBase::ProcessPerTickStamps::__anon7de7f45e1502
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-667653)

<a id="sym-667654"></a>

## UMeshSculptToolBase::ProcessPerTickStamps

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 928 · function

```
void UMeshSculptToolBase::ProcessPerTickStamps(TFunction<bool (const FRay & StampRay)> UpdateStampPosition,TFunction<void (int StampCount)> PreExecuteStampsOperation,TFunction<void (int StampIndex,const FRay & StampRay)> ExecuteStampOperation,TFunction<void ()> PostExecuteStampsOperation)
```

AST · строки 928–966

```
930 Если (InStroke())
932   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BaseSculptTool_Tick_ProcessPerTickStamps)
933   Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
936   Объявляет — TGuardValue<double> CachedActivePressure(ActivePressure, ActivePressure);
939   Если (UpdateStampPosition(GetPendingStampRayWorld()) == false)
941     Завершает вызов без значения
944   Вызывает UpdateStampPendingState()
945   Если (IsStampPending() == false)
947     Завершает вызов без значения
950   Если (!PendingStampRays.IsEmpty())
952     Вызывает PreExecuteStampsOperation(PendingStampRays.Num())
953     Цикл — for (int Index = 0; Index < PendingStampRays.Num(); ++Index)
955       Объявляет — const FStampRayData& StampRay = PendingStampRays[Index];
957       Записывает в ActivePressure значение StampRay.Pressure
959       Вызывает UpdateStampPosition(StampRay.StampRay)
960       Вызывает ExecuteStampOperation(Index, StampRay.StampRay)
962     Вызывает PostExecuteStampsOperation()
```

<a id="sym-667655"></a>

## UMeshSculptToolBase::UpdateStampPendingState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 970 · function

```
void UMeshSculptToolBase::UpdateStampPendingState()
```

AST · строки 970–1205

```
972 Если (InStroke() == false)
972   Завершает вызов без значения
973 Вызывает PendingStampRays.Empty()
976 Если (!GetActiveBrushOp()->SupportsStrokeType(BrushProperties->StrokeType))
978   Вызывает PendingStampRays.Add({ .StampRay = PendingStampRay, .Pressure = GetActivePressure() })
979   Записывает в bIsStampPending значение true
980   Завершает вызов без значения
983 Выбор ветви — switch (BrushProperties->StrokeType)
985   Ветка EMeshSculptStrokeType::Airbrush
989     Объявляет — bool bFlowStampPending = false;
990     Объявляет — float UseStampFlowRate = GetStampTemporalFlowRate();
991     Если (UseStampFlowRate >= 1.0)
993       Записывает в bFlowStampPending значение true
995     Иначе
995       Если (UseStampFlowRate == 0.0)
997         Записывает в bFlowStampPending значение (LastFlowTimeStamp++ == 0)
999       Иначе
1001         Объявляет — double dt = (1.0 - UseStampFlowRate);
1002         Объявляет — int FlowTimestamp = (int)(ActiveStrokeTime / dt);
1003         Если (FlowTimestamp > LastFlowTimeStamp)
1005           Записывает в LastFlowTimeStamp значение FlowTimestamp
1006           Записывает в bFlowStampPending значение true
1010     Вызывает PendingStampRays.Add({ .StampRay = PendingStampRay, .Pressure = GetActivePressure() })
1011     Записывает в bIsStampPending значение bFlowStampPending
1012     Завершает вызов без значения
1014   Ветка EMeshSculptStrokeType::Spacing
1019     Если (PendingInputRays.IsEmpty())
1021       Записывает в bIsStampPending значение false
1022       Завершает вызов без значения
1024     Записывает в bIsStampPending значение true
1026     Объявляет — auto GetHitPosition = [this](const FRay& WorldRay, FVector3d& HitPositionOut)->bool { TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp(); ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType(); bool bHit = false; FVector3d HitNormal; int32 HitTriangle = IndexConstants::InvalidID; switch (TargetType) { case ESculptBrushOpTargetType::SculptMesh: bHit = ProjectWorldRayOnSculptMesh(WorldRay, true, HitPositionOut, HitNormal, HitTriangle); break; case ESculptBrushOpTargetType::TargetMesh: bHit = ProjectWorldRayOnTargetMesh(WorldRay, true, HitPositionOut, HitNormal, HitTriangle); break; case ESculptBrushOpTargetType::ActivePlane: bHit = ProjectWorldRayOnActivePlane(WorldRay, HitPositionOut, HitNormal); break; } return bHit; };
1052     Если (BrushProperties->RayDensity <= KINDA_SMALL_NUMBER)
1055       Вызывает Algo::Transform(PendingInputRays, PendingStampRays, [](const FInputRayData& InputRay) { return FStampRayData{ .StampRay = InputRay.Ray, .Pressure = InputRay.Pressure }; })
1058     Иначе
1060       Объявляет — FFrame3d CameraPlane(CameraState.Position + CameraState.Forward(), CameraState.Forward());
1064       Объявляет — constexpr double NumSamplesForScreenWidth = 200;
1065       Объявляет — double ScreenWidth = CameraState.bIsOrthographic ? CameraState.OrthoWorldCoordinateWidth // Width of screen at 1 unit away from camera : FMath::Tan(FMath::DegreesToRadians(FMath::Clamp(CameraState.HorizontalFOVDegrees / 2, 0.f, 179.f))) * 2;
1068       Объявляет — double CameraPlaneSpacing = ScreenWidth / NumSamplesForScreenWidth;
1070       Объявляет — auto GetCameraPlaneIntersection = [this, &CameraPlane, &GetHitPosition](const FRay& WorldRay, FVector3d& IntersectionOut) -> bool { // This is simpler if we assume that we're shooting rays from behind the camera plane. But
				//  we'll do the proper thing and imagine that we may be getting VR rays. We'll find the // hit location and then project back from there. FVector3d HitPosition; if (!GetHitPosition(WorldRay, HitPosition)) { return false; } FVector3d Direction = HitPosition - CameraState.Position; if (!Direction.Normalize()) { return false; } return CameraPlane.RayPlaneIntersection(CameraState.Position, Direction, 2, IntersectionOut); };
1089       Объявляет — auto UpsampleSegment = [this, &GetCameraPlaneIntersection, CameraPlaneSpacing](const FInputRayData& Start, const FInputRayData& End) { FVector3d CameraPlaneEnd, CameraPlaneStart; if (!GetCameraPlaneIntersection(End.Ray, CameraPlaneEnd)) { return; } if (!GetCameraPlaneIntersection(Start.Ray, CameraPlaneStart)) { // Can at least place the end PendingStampRays.Add({ .StampRay = End.Ray, .Pressure = End.Pressure }); return; } FVector3d CameraPlaneSegmentVector = CameraPlaneEnd - CameraPlaneStart; double DistInCameraPlane = CameraPlaneSegmentVector.Length(); if (DistInCameraPlane == 0) { return; } int32 NumSubSegments = FMath::CeilToInt(DistInCameraPlane / CameraPlaneSpacing); for (int i = 1; i <= NumSubSegments; ++i) // 1-based seems simpler here { double TAlongSegment = (double)i / NumSubSegments; FVector3d PositionInCameraPlane = CameraPlaneStart + TAlongSegment * CameraPlaneSegmentVector; FVector3d Direction = PositionInCameraPlane - CameraState.Position; if (ensure(Direction.Normalize())) { double InterpolatedPressure = FMath::Lerp(Start.Pressure, End.Pressure, TAlongSegment); PendingStampRays.Add({ .StampRay = FRay(CameraState.Position, Direction), .Pressure = InterpolatedPressure }); } } };
1126       Если (!PreviousInputRay.IsSet())
1128         Вызывает PendingStampRays.Add({ .StampRay = PendingInputRays[0].Ray, .Pressure = PendingInputRays[0].Pressure })
1130       Иначе
1132         Вызывает UpsampleSegment(PreviousInputRay.GetValue(), PendingInputRays[0])
1135       Цикл — for (int32 PendingInputIndex = 1; PendingInputIndex < PendingInputRays.Num(); ++PendingInputIndex)
1137         Вызывает UpsampleSegment(PendingInputRays[PendingInputIndex - 1], PendingInputRays[PendingInputIndex])
1140     Записывает в PreviousInputRay значение PendingInputRays.Last()
1141     Вызывает PendingInputRays.Reset()
1145     Объявляет — TGuardValue<double> CachedActivePressure(ActivePressure, ActivePressure);
1146     Объявляет — auto GetRadiusFromPressure = [this](double PressureIn) { ActivePressure = PressureIn; return GetActiveBrushRadius(); };
1152     Объявляет — int32 DestIndex = 0;
1153     Цикл — for (int32 SourceIndex = 0; SourceIndex < PendingStampRays.Num(); ++SourceIndex)
1155       Объявляет — FVector3d HitPosition;
1156       Объявляет — auto PassItem = [SourceIndex, &DestIndex, this]() { if (SourceIndex != DestIndex) { PendingStampRays[DestIndex] = PendingStampRays[SourceIndex]; } ++DestIndex; };
1165       Если (!GetHitPosition(PendingStampRays[SourceIndex].StampRay, HitPosition))
1168         Вызывает PassItem()
1169         Переходит к следующей итерации — continue;
1172       Объявляет — double HitRadius = GetRadiusFromPressure(PendingStampRays[SourceIndex].Pressure);
1173       Если (!PreviousUnfilteredHitPosition.IsSet())
1175         Вызывает PassItem()
1176         Записывает в PreviousUnfilteredHitPosition значение HitPosition
1177         Записывает в PreviousUnfilteredHitRadius значение HitRadius
1178         Переходит к следующей итерации — continue;
1181       Объявляет — double DistanceToNotOverlap = PreviousUnfilteredHitRadius + HitRadius;
1182       Объявляет — double Spacing = BrushProperties->Spacing * DistanceToNotOverlap;
1183       Если (FVector3d::Distance(HitPosition, PreviousUnfilteredHitPosition.GetValue()) >= Spacing)
1185         Вызывает PassItem()
1186         Записывает в PreviousUnfilteredHitPosition значение HitPosition
1187         Записывает в PreviousUnfilteredHitRadius значение HitRadius
1188         Переходит к следующей итерации — continue;
1191     Вызывает PendingStampRays.SetNum(DestIndex)
1192     Завершает вызов без значения
1195   Ветка EMeshSculptStrokeType::Dots
1197     Вызывает PendingStampRays.Add({ .StampRay = PendingStampRay, .Pressure = GetActivePressure() })
1198     Записывает в bIsStampPending значение true
1199     Завершает вызов без значения
1202   Ветка default
1203     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667656"></a>

## UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1027 · function

```
bool UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1602(const FRay& WorldRay, FVector3d& HitPositionOut)
```

Лямбда AST · строки 1027–1048

```
1026 Захват лямбды — [this]
1028 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1029 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1031 Объявляет — bool bHit = false;
1032 Объявляет — FVector3d HitNormal;
1033 Объявляет — int32 HitTriangle = IndexConstants::InvalidID;
1034 Выбор ветви — switch (TargetType)
1036   Ветка ESculptBrushOpTargetType::SculptMesh
1037     Записывает в bHit значение ProjectWorldRayOnSculptMesh(WorldRay, true, HitPositionOut, HitNormal, HitTriangle)
1038     Выходит из ближайшего цикла или switch — break;
1039   Ветка ESculptBrushOpTargetType::TargetMesh
1040     Записывает в bHit значение ProjectWorldRayOnTargetMesh(WorldRay, true, HitPositionOut, HitNormal, HitTriangle)
1041     Выходит из ближайшего цикла или switch — break;
1042   Ветка ESculptBrushOpTargetType::ActivePlane
1043     Записывает в bHit значение ProjectWorldRayOnActivePlane(WorldRay, HitPositionOut, HitNormal)
1044     Выходит из ближайшего цикла или switch — break;
1047 Возвращает bHit
```

<a id="sym-667657"></a>

## UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1056 · function

```
UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1702(const FInputRayData& InputRay)
```

Лямбда AST · строки 1056–1056

```
1055 Захват лямбды — []
1056 Возвращает FStampRayData{ .StampRay = InputRay.Ray, .Pressure = InputRay.Pressure }
```

<a id="sym-667658"></a>

## UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1071 · function

```
bool UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1802(const FRay& WorldRay, FVector3d& IntersectionOut)
```

Лямбда AST · строки 1071–1086

```
1070 Захват лямбды — [this, &CameraPlane, &GetHitPosition]
1075 Объявляет — FVector3d HitPosition;
1076 Если (!GetHitPosition(WorldRay, HitPosition))
1078   Возвращает false
1080 Объявляет — FVector3d Direction = HitPosition - CameraState.Position;
1081 Если (!Direction.Normalize())
1083   Возвращает false
1085 Возвращает CameraPlane.RayPlaneIntersection(CameraState.Position, Direction, 2, IntersectionOut)
```

<a id="sym-667659"></a>

## UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1090 · function

```
UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1902(const FInputRayData& Start, const FInputRayData& End)
```

Лямбда AST · строки 1090–1124

```
1089 Захват лямбды — [this, &GetCameraPlaneIntersection, CameraPlaneSpacing]
1091 Объявляет — FVector3d CameraPlaneEnd, CameraPlaneStart;
1092 Если (!GetCameraPlaneIntersection(End.Ray, CameraPlaneEnd))
1094   Завершает вызов без значения
1096 Если (!GetCameraPlaneIntersection(Start.Ray, CameraPlaneStart))
1099   Вызывает PendingStampRays.Add({ .StampRay = End.Ray, .Pressure = End.Pressure })
1100   Завершает вызов без значения
1103 Объявляет — FVector3d CameraPlaneSegmentVector = CameraPlaneEnd - CameraPlaneStart;
1104 Объявляет — double DistInCameraPlane = CameraPlaneSegmentVector.Length();
1105 Если (DistInCameraPlane == 0)
1107   Завершает вызов без значения
1110 Объявляет — int32 NumSubSegments = FMath::CeilToInt(DistInCameraPlane / CameraPlaneSpacing);
1111 Цикл — for (int i = 1; i <= NumSubSegments; ++i) // 1-based seems simpler here
1113   Объявляет — double TAlongSegment = (double)i / NumSubSegments;
1115   Объявляет — FVector3d PositionInCameraPlane = CameraPlaneStart + TAlongSegment * CameraPlaneSegmentVector;
1116   Объявляет — FVector3d Direction = PositionInCameraPlane - CameraState.Position;
1118   Если (ensure(Direction.Normalize()))
1120     Объявляет — double InterpolatedPressure = FMath::Lerp(Start.Pressure, End.Pressure, TAlongSegment);
1121     Вызывает PendingStampRays.Add({ .StampRay = FRay(CameraState.Position, Direction), .Pressure = InterpolatedPressure })
```

<a id="sym-667660"></a>

## UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1147 · function

```
UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1a02(double PressureIn)
```

Лямбда AST · строки 1147–1150

```
1146 Захват лямбды — [this]
1148 Записывает в ActivePressure значение PressureIn
1149 Возвращает GetActiveBrushRadius()
```

<a id="sym-667661"></a>

## UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1157 · function

```
UMeshSculptToolBase::UpdateStampPendingState::__anon7de7f45e1b02()
```

Лямбда AST · строки 1157–1163

```
1156 Захват лямбды — [SourceIndex, &DestIndex, this]
1158 Если (SourceIndex != DestIndex)
1160   Записывает в PendingStampRays[DestIndex] значение PendingStampRays[SourceIndex]
1162 Операция — ++DestIndex
```

<a id="sym-667662"></a>

## UMeshSculptToolBase::ResetStrokeTime

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1208 · function

```
void UMeshSculptToolBase::ResetStrokeTime()
```

AST · строки 1208–1214

```
1210 Записывает в ActiveStrokeTime значение 0.0
1211 Записывает в LastFlowTimeStamp значение 0
1212 Записывает в ActiveStrokePathArcLen значение 0
1213 Записывает в LastSpacingTimestamp значение 0
```

<a id="sym-667663"></a>

## UMeshSculptToolBase::AccumulateStrokeTime

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1216 · function

```
void UMeshSculptToolBase::AccumulateStrokeTime(float DeltaTime)
```

AST · строки 1216–1219

```
1218 Обновляет ActiveStrokeTime операцией += с DeltaTime
```

<a id="sym-667664"></a>

## UMeshSculptToolBase::ComputeStampRegionPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1222 · function

```
FFrame3d UMeshSculptToolBase::ComputeStampRegionPlane(const FFrame3d & StampFrame,const TSet<int32> & StampTriangles,bool bIgnoreDepth,bool bViewAligned,bool bInvDistFalloff)
```

AST · строки 1222–1226

```
1224 Вызывает check(false)
1225 Возвращает FFrame3d()
```

<a id="sym-667665"></a>

## UMeshSculptToolBase::ComputeStampRegionPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1228 · function

```
FFrame3d UMeshSculptToolBase::ComputeStampRegionPlane(const FFrame3d & StampFrame,const TArray<int32> & StampTriangles,bool bIgnoreDepth,bool bViewAligned,bool bInvDistFalloff)
```

AST · строки 1228–1288

```
1230 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1231 Объявляет — double FalloffRadius = GetCurrentBrushRadius();
1232 Если (bInvDistFalloff)
1234   Обновляет FalloffRadius операцией *= с 0.5
1236 Объявляет — FVector3d StampNormal = StampFrame.Z();
1238 Объявляет — FVector3d AverageNormal(0, 0, 0);
1239 Объявляет — FVector3d AveragePos(0, 0, 0);
1240 Объявляет — double WeightSum = 0;
1241 Перебор — for (int TriID : StampTriangles)
1243   Объявляет — FVector3d Normal, Centroid;
1243   Объявляет — double Area;
1244   Вызывает Mesh->GetTriInfo(TriID, Normal, Area, Centroid)
1245   Если (Normal.Dot(StampNormal) < -0.2)
1247     Переходит к следующей итерации — continue;
1250   Объявляет — double Distance = UE::Geometry::Distance(StampFrame.Origin, Centroid);
1251   Объявляет — double NormalizedDistance = (Distance / FalloffRadius) + 0.0001;
1253   Объявляет — double Weight = Area;
1254   Если (bInvDistFalloff)
1256     Объявляет — double RampT = FMathd::Clamp(1.0 - NormalizedDistance, 0.0, 1.0);
1257     Обновляет Weight операцией *= с FMathd::Clamp(RampT * RampT * RampT, 0.0, 1.0)
1259   Иначе
1261     Если (NormalizedDistance > 0.5)
1263       Объявляет — double d = FMathd::Clamp((NormalizedDistance - 0.5) / (1.0 - 0.5), 0.0, 1.0);
1264       Объявляет — double t = (1.0 - d * d);
1265       Обновляет Weight операцией *= с (t * t * t)
1269   Обновляет AverageNormal операцией += с Weight * Mesh->GetTriNormal(TriID)
1270   Обновляет AveragePos операцией += с Weight * Centroid
1271   Обновляет WeightSum операцией += с Weight
1273 Вызывает UE::Geometry::Normalize(AverageNormal)
1274 Обновляет AveragePos операцией /= с WeightSum
1276 Если (bViewAligned)
1278   Записывает в AverageNormal значение -(FVector3d)CameraState.Forward()
1281 Объявляет — FFrame3d Result = FFrame3d(AveragePos, AverageNormal);
1282 Если (bIgnoreDepth == false)
1284   Обновляет Result.Origin операцией -= с GetCurrentBrushDepth() * GetCurrentBrushRadius() * Result.Z()
1287 Возвращает Result
```

<a id="sym-667666"></a>

## UMeshSculptToolBase::UpdateStrokeReferencePlaneForROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1292 · function

```
void UMeshSculptToolBase::UpdateStrokeReferencePlaneForROI(const FFrame3d & StampFrame,const TArray<int32> & TriangleROI,bool bViewAligned)
```

AST · строки 1292–1295

```
1294 Записывает в StrokePlane значение ComputeStampRegionPlane(StampFrame, TriangleROI, false, bViewAligned)
```

<a id="sym-667667"></a>

## UMeshSculptToolBase::UpdateStrokeReferencePlaneFromWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1297 · function

```
void UMeshSculptToolBase::UpdateStrokeReferencePlaneFromWorkPlane()
```

AST · строки 1297–1302

```
1299 Записывает в StrokePlane значение FFrame3d( CurTargetTransform.InverseTransformPosition((FVector3d)GizmoProperties->Position), CurTargetTransform.GetRotation().Inverse() * (FQuaterniond)GizmoProperties->Rotation)
```

<a id="sym-667668"></a>

## UMeshSculptToolBase::InitializeBrushSizeRange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1306 · function

```
void UMeshSculptToolBase::InitializeBrushSizeRange(const FAxisAlignedBox3d & TargetBounds)
```

AST · строки 1306–1313

```
1308 Объявляет — double MaxDimension = TargetBounds.MaxDim();
1309 Записывает в BrushRelativeSizeRange значение FInterval1d(MaxDimension * MinimumBrushAdaptiveSizeRatio, MaxDimension)
1310 Вызывает BrushProperties->BrushSize.InitializeWorldSizeRange( TInterval<float>((float)BrushRelativeSizeRange.Min, (float)BrushRelativeSizeRange.Max))
1312 Вызывает CalculateBrushRadius()
```

<a id="sym-667669"></a>

## UMeshSculptToolBase::CalculateBrushRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1316 · function

```
void UMeshSculptToolBase::CalculateBrushRadius()
```

AST · строки 1316–1319

```
1318 Записывает в CurrentBrushRadius значение BrushProperties->BrushSize.GetWorldRadius()
```

<a id="sym-667670"></a>

## UMeshSculptToolBase::GetActiveBrushRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1321 · function

```
double UMeshSculptToolBase::GetActiveBrushRadius()
```

AST · строки 1321–1336

```
1323 Если (GetBrushSizePressureSensitivityEnabled())
1325   Если (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
1327     Возвращает 0.5 * BrushProperties->BrushSize.WorldSizeRange.Interpolate(BrushProperties->BrushSize.AdaptiveSize * GetActivePressure())
1329   Если (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::World)
1331     Объявляет — const TInterval<float> WorldSizeRange = BrushProperties->BrushSize.WorldSizeRange;
1332     Возвращает FMath::Lerp(WorldSizeRange.Min, BrushProperties->BrushSize.GetWorldRadius(), GetActivePressure())
1335 Возвращает CurrentBrushRadius
```

<a id="sym-667671"></a>

## UMeshSculptToolBase::GetActiveBrushStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1338 · function

```
double UMeshSculptToolBase::GetActiveBrushStrength()
```

AST · строки 1338–1352

```
1340 Объявляет — TUniquePtr<FMeshSculptBrushOp>& BrushOp = GetActiveBrushOp();
1341 Если (BrushOp->PropertySet.IsValid())
1343   Объявляет — double Strength = GetCurrentBrushStrength();
1344   Если (GetBrushStrengthPressureEnabled())
1346     Обновляет Strength операцией *= с GetActivePressure()
1349   Возвращает FMathd::Clamp(Strength, 0.0, 1.0)
1351 Возвращает 1.0
```

<a id="sym-667672"></a>

## UMeshSculptToolBase::GetCurrentBrushStrength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1355 · function

```
double UMeshSculptToolBase::GetCurrentBrushStrength()
```

AST · строки 1355–1363

```
1357 Объявляет — TUniquePtr<FMeshSculptBrushOp>& BrushOp = GetActiveBrushOp();
1358 Если (BrushOp->PropertySet.IsValid())
1360   Возвращает FMathd::Clamp(BrushOp->PropertySet->GetStrength(), 0.0, 1.0)
1362 Возвращает 1.0
```

<a id="sym-667673"></a>

## UMeshSculptToolBase::GetCurrentBrushDepth

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1365 · function

```
double UMeshSculptToolBase::GetCurrentBrushDepth()
```

AST · строки 1365–1373

```
1367 Объявляет — TUniquePtr<FMeshSculptBrushOp>& BrushOp = GetActiveBrushOp();
1368 Если (BrushOp->PropertySet.IsValid())
1370   Возвращает FMathd::Clamp(BrushOp->PropertySet->GetDepth(), -1.0, 1.0)
1372 Возвращает 0.0
```

<a id="sym-667674"></a>

## UMeshSculptToolBase::IncreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1379 · function

```
void UMeshSculptToolBase::IncreaseBrushRadiusAction()
```

AST · строки 1379–1384

```
1381 Вызывает BrushProperties->BrushSize.IncreaseRadius(false)
1382 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
1383 Вызывает CalculateBrushRadius()
```

<a id="sym-667675"></a>

## UMeshSculptToolBase::DecreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1386 · function

```
void UMeshSculptToolBase::DecreaseBrushRadiusAction()
```

AST · строки 1386–1391

```
1388 Вызывает BrushProperties->BrushSize.DecreaseRadius(false)
1389 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
1390 Вызывает CalculateBrushRadius()
```

<a id="sym-667676"></a>

## UMeshSculptToolBase::IncreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1393 · function

```
void UMeshSculptToolBase::IncreaseBrushRadiusSmallStepAction()
```

AST · строки 1393–1398

```
1395 Вызывает BrushProperties->BrushSize.IncreaseRadius(true)
1396 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
1397 Вызывает CalculateBrushRadius()
```

<a id="sym-667677"></a>

## UMeshSculptToolBase::DecreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1400 · function

```
void UMeshSculptToolBase::DecreaseBrushRadiusSmallStepAction()
```

AST · строки 1400–1405

```
1402 Вызывает BrushProperties->BrushSize.DecreaseRadius(true)
1403 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
1404 Вызывает CalculateBrushRadius()
```

<a id="sym-667678"></a>

## UMeshSculptToolBase::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1409 · function

```
FBox UMeshSculptToolBase::GetWorldSpaceFocusBox()
```

AST · строки 1409–1418

```
1411 Если (LastBrushTriangleID == INDEX_NONE)
1413   Возвращает Super::GetWorldSpaceFocusBox()
1415 Объявляет — FVector Center = LastBrushFrameWorld.Origin;
1416 Объявляет — double Size = GetCurrentBrushRadius();
1417 Возвращает FBox(Center - FVector(Size), Center + FVector(Size))
```

<a id="sym-667679"></a>

## UMeshSculptToolBase::SetViewPropertiesEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1423 · function

```
void UMeshSculptToolBase::SetViewPropertiesEnabled(bool bNewValue)
```

AST · строки 1423–1429

```
1425 Если (ViewProperties)
1427   Вызывает SetToolPropertySourceEnabled(ViewProperties, bNewValue)
```

<a id="sym-667680"></a>

## UMeshSculptToolBase::UpdateWireframeVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1431 · function

```
void UMeshSculptToolBase::UpdateWireframeVisibility(bool bNewValue)
```

AST · строки 1431–1434

```
1433 Вызывает GetSculptMeshComponent()->SetEnableWireframeRenderPass(bNewValue)
```

<a id="sym-667681"></a>

## UMeshSculptToolBase::UpdateFlatShadingSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1436 · function

```
void UMeshSculptToolBase::UpdateFlatShadingSetting(bool bNewValue)
```

AST · строки 1436–1442

```
1438 Если (ActiveOverrideMaterial != nullptr)
1440   Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (bNewValue) ? 1.0f : 0.0f)
```

<a id="sym-667682"></a>

## UMeshSculptToolBase::UpdateColorSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1444 · function

```
void UMeshSculptToolBase::UpdateColorSetting(FLinearColor NewColor)
```

AST · строки 1444–1453

```
1446 Если (ViewProperties->MaterialMode != EMeshEditingMaterialModes::Transparent)
1448   Если (ActiveOverrideMaterial != nullptr)
1450     Вызывает ActiveOverrideMaterial->SetVectorParameterValue(TEXT("Color"), NewColor)
```

<a id="sym-667683"></a>

## UMeshSculptToolBase::UpdateTransparentColorSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1455 · function

```
void UMeshSculptToolBase::UpdateTransparentColorSetting(FLinearColor NewColor)
```

AST · строки 1455–1465

```
1458 Если (ViewProperties->MaterialMode == EMeshEditingMaterialModes::Transparent)
1460   Если (ActiveOverrideMaterial != nullptr)
1462     Вызывает ActiveOverrideMaterial->SetVectorParameterValue(TEXT("Color"), NewColor)
```

<a id="sym-667684"></a>

## UMeshSculptToolBase::UpdateImageSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1469 · function

```
void UMeshSculptToolBase::UpdateImageSetting(UTexture2D * NewImage)
```

AST · строки 1469–1475

```
1471 Если (ActiveOverrideMaterial != nullptr)
1473   Вызывает ActiveOverrideMaterial->SetTextureParameterValue(TEXT("ImageTexture"), NewImage)
```

<a id="sym-667685"></a>

## UMeshSculptToolBase::UpdateOpacitySetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1477 · function

```
void UMeshSculptToolBase::UpdateOpacitySetting(double Opacity)
```

AST · строки 1477–1483

```
1479 Если (ActiveOverrideMaterial != nullptr)
1481   Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("Opacity"), Opacity)
```

<a id="sym-667686"></a>

## UMeshSculptToolBase::UpdateTwoSidedSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1485 · function

```
void UMeshSculptToolBase::UpdateTwoSidedSetting(bool bOn)
```

AST · строки 1485–1496

```
1487 Если (ViewProperties->MaterialMode == EMeshEditingMaterialModes::Transparent)
1489   Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetTransparentSculptMaterial(GetToolManager(), ViewProperties->TransparentMaterialColor, ViewProperties->Opacity, bOn)
1491   Если (ActiveOverrideMaterial)
1493     Вызывает GetSculptMeshComponent()->SetOverrideRenderMaterial(ActiveOverrideMaterial)
```

<a id="sym-667687"></a>

## UMeshSculptToolBase::UpdateCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1498 · function

```
void UMeshSculptToolBase::UpdateCustomMaterial(TWeakObjectPtr<UMaterialInterface> NewMaterial)
```

AST · строки 1498–1513

```
1500 Если (ViewProperties->MaterialMode == EMeshEditingMaterialModes::Custom)
1502   Если (NewMaterial.IsValid())
1504     Записывает в ActiveOverrideMaterial значение UMaterialInstanceDynamic::Create(NewMaterial.Get(), this)
1505     Вызывает GetSculptMeshComponent()->SetOverrideRenderMaterial(ActiveOverrideMaterial)
1507   Иначе
1509     Вызывает GetSculptMeshComponent()->ClearOverrideRenderMaterial()
1510     Записывает в ActiveOverrideMaterial значение nullptr
```

<a id="sym-667688"></a>

## UMeshSculptToolBase::UpdateMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1516 · function

```
void UMeshSculptToolBase::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

AST · строки 1516–1590

```
1518 Если (MaterialMode == EMeshEditingMaterialModes::ExistingMaterial)
1520   Вызывает GetSculptMeshComponent()->ClearOverrideRenderMaterial()
1521   Если (UPrimitiveComponent* TargetComponent = UE::ToolTarget::GetTargetComponent(Target))
1523     Вызывает GetSculptMeshComponent()->SetShadowsEnabled(TargetComponent->bCastDynamicShadow)
1525   Записывает в ActiveOverrideMaterial значение nullptr
1527 Иначе
1529   Если (MaterialMode == EMeshEditingMaterialModes::Custom)
1531     Если (ViewProperties->CustomMaterial.IsValid())
1533       Записывает в ActiveOverrideMaterial значение UMaterialInstanceDynamic::Create(ViewProperties->CustomMaterial.Get(), this)
1535     Иначе
1537       Вызывает GetSculptMeshComponent()->ClearOverrideRenderMaterial()
1538       Записывает в ActiveOverrideMaterial значение nullptr
1541   Иначе
1541     Если (MaterialMode == EMeshEditingMaterialModes::CustomImage)
1543       Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetCustomImageBasedSculptMaterial(GetToolManager(), ViewProperties->Image)
1544       Если (ViewProperties->Image != nullptr)
1546         Вызывает ActiveOverrideMaterial->SetTextureParameterValue(TEXT("ImageTexture"), ViewProperties->Image)
1549     Иначе
1549       Если (MaterialMode == EMeshEditingMaterialModes::VertexColor)
1551         Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager())
1553       Иначе
1553         Если (MaterialMode == EMeshEditingMaterialModes::Transparent)
1555           Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetTransparentSculptMaterial(GetToolManager(), ViewProperties->TransparentMaterialColor, ViewProperties->Opacity, ViewProperties->bTwoSided)
1558         Иначе
1560           Объявляет — UMaterialInterface* SculptMaterial = nullptr;
1561           Выбор ветви — switch (MaterialMode)
1563             Ветка EMeshEditingMaterialModes::Diffuse
1564               Записывает в SculptMaterial значение ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager())
1565               Выходит из ближайшего цикла или switch — break;
1566             Ветка EMeshEditingMaterialModes::Grey
1567               Записывает в SculptMaterial значение ToolSetupUtil::GetImageBasedSculptMaterial(GetToolManager(), ToolSetupUtil::ImageMaterialType::DefaultBasic)
1568               Выходит из ближайшего цикла или switch — break;
1569             Ветка EMeshEditingMaterialModes::Soft
1570               Записывает в SculptMaterial значение ToolSetupUtil::GetImageBasedSculptMaterial(GetToolManager(), ToolSetupUtil::ImageMaterialType::DefaultSoft)
1571               Выходит из ближайшего цикла или switch — break;
1572             Ветка EMeshEditingMaterialModes::TangentNormal
1573               Записывает в SculptMaterial значение ToolSetupUtil::GetImageBasedSculptMaterial(GetToolManager(), ToolSetupUtil::ImageMaterialType::TangentNormalFromView)
1574               Выходит из ближайшего цикла или switch — break;
1576           Если (SculptMaterial != nullptr )
1578             Записывает в ActiveOverrideMaterial значение UMaterialInstanceDynamic::Create(SculptMaterial, this)
1582   Если (ActiveOverrideMaterial != nullptr)
1584     Вызывает GetSculptMeshComponent()->SetOverrideRenderMaterial(ActiveOverrideMaterial)
1585     Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (ViewProperties->bFlatShading) ? 1.0f : 0.0f)
1588   Вызывает GetSculptMeshComponent()->SetShadowsEnabled(false)
```

<a id="sym-667689"></a>

## UMeshSculptToolBase::InitializeIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1600 · function

```
void UMeshSculptToolBase::InitializeIndicator()
```

AST · строки 1600–1613

```
1603 Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(VertexSculptIndicatorGizmoType, NewObject<UBrushStampIndicatorBuilder>())
1604 Записывает в BrushIndicator значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UBrushStampIndicator>(VertexSculptIndicatorGizmoType, FString(), this)
1605 Записывает в BrushIndicatorMesh значение MakeBrushIndicatorMesh(this, TargetWorld)
1606 Записывает в BrushIndicator->AttachedComponent значение BrushIndicatorMesh->GetRootComponent()
1607 Записывает в BrushIndicator->LineThickness значение 1.0
1608 Записывает в BrushIndicator->bDrawIndicatorLines значение true
1609 Записывает в BrushIndicator->bDrawRadiusCircle значение false
1610 Записывает в BrushIndicator->LineColor значение FLinearColor(0.9f, 0.4f, 0.4f)
1612 Записывает в bIsVolumetricIndicator значение true
```

<a id="sym-667690"></a>

## UMeshSculptToolBase::GetIsVolumetricIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1615 · function

```
bool UMeshSculptToolBase::GetIsVolumetricIndicator()
```

AST · строки 1615–1618

```
1617 Возвращает bIsVolumetricIndicator
```

<a id="sym-667691"></a>

## UMeshSculptToolBase::ConfigureIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1620 · function

```
void UMeshSculptToolBase::ConfigureIndicator(bool bVolumetric)
```

AST · строки 1620–1633

```
1622 Если (bIsVolumetricIndicator == bVolumetric)
1622   Завершает вызов без значения
1623 Записывает в bIsVolumetricIndicator значение bVolumetric
1624 Вызывает BrushIndicatorMesh->SetVisible(GetIndicatorVisibility() && bIsVolumetricIndicator)
1625 Если (bVolumetric)
1627   Записывает в BrushIndicator->bDrawRadiusCircle значение false
1629 Иначе
1631   Записывает в BrushIndicator->bDrawRadiusCircle значение true
```

<a id="sym-667692"></a>

## UMeshSculptToolBase::SetIndicatorVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1636 · function

```
void UMeshSculptToolBase::SetIndicatorVisibility(bool bVisible)
```

AST · строки 1636–1643

```
1638 Если (GetIndicatorVisibility() != bVisible)
1640   Записывает в BrushIndicator->bVisible значение bVisible
1641   Вызывает BrushIndicatorMesh->SetVisible(bVisible && bIsVolumetricIndicator)
```

<a id="sym-667693"></a>

## UMeshSculptToolBase::GetIndicatorVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1645 · function

```
bool UMeshSculptToolBase::GetIndicatorVisibility() const
```

AST · строки 1645–1648

```
1647 Возвращает BrushIndicator->bVisible
```

<a id="sym-667694"></a>

## UMeshSculptToolBase::MakeBrushIndicatorMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1650 · function

```
UPreviewMesh * UMeshSculptToolBase::MakeBrushIndicatorMesh(UObject * Parent,UWorld * World)
```

AST · строки 1650–1671

```
1652 Объявляет — UPreviewMesh* SphereMesh = NewObject<UPreviewMesh>(Parent);
1653 Вызывает SphereMesh->CreateInWorld(World, FTransform::Identity)
1654 Объявляет — FSphereGenerator SphereGen;
1655 Записывает в SphereGen.NumPhi значение SphereGen.NumTheta = 32
1656 Вызывает SphereGen.Generate()
1657 Объявляет — FDynamicMesh3 Mesh(&SphereGen);
1658 Вызывает SphereMesh->UpdatePreview(&Mesh)
1660 Записывает в BrushIndicatorMaterial значение ToolSetupUtil::GetDefaultBrushVolumeMaterial(GetToolManager())
1661 Если (BrushIndicatorMaterial)
1663   Вызывает SphereMesh->SetMaterial(BrushIndicatorMaterial)
1667 Вызывает Cast<UDynamicMeshComponent>(SphereMesh->GetRootComponent())->SetEnableRaytracing(false)
1668 Вызывает SphereMesh->SetShadowsEnabled(false)
1670 Возвращает SphereMesh
```

<a id="sym-667695"></a>

## UMeshSculptToolBase::UpdateWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1676 · function

```
void UMeshSculptToolBase::UpdateWorkPlane()
```

AST · строки 1676–1715

```
1678 Объявляет — bool bGizmoVisible = ShowWorkPlane() && (GizmoProperties->bShowGizmo);
1679 Вызывает UpdateFixedPlaneGizmoVisibility(bGizmoVisible)
1680 Записывает в GizmoProperties->bPropertySetEnabled значение ShowWorkPlane()
1682 Если (PendingWorkPlaneUpdate != EPendingWorkPlaneUpdate::NoUpdatePending)
1685   Объявляет — FRay CursorWorldRay = UMeshSurfacePointTool::LastWorldRay;
1686   Объявляет — FHitResult Result;
1687   Объявляет — bool bWorldHit = ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, CursorWorldRay);
1688   Объявляет — FRay3d LocalRay = GetLocalRay(CursorWorldRay);
1689   Объявляет — int32 SculptMeshTid = FindHitSculptMeshTriangle(LocalRay);
1690   Объявляет — bool bObjectHit = (SculptMeshTid != IndexConstants::InvalidID);
1691   Если (bWorldHit && (bObjectHit == false || (CursorWorldRay.GetParameter(Result.ImpactPoint) < CursorWorldRay.GetParameter((FVector)HoverStamp.WorldFrame.Origin))))
1694     Вызывает SetFixedSculptPlaneFromWorldPos(Result.ImpactPoint, Result.ImpactNormal, PendingWorkPlaneUpdate)
1696   Иначе
1698     Объявляет — FVector3d Normal = HoverStamp.WorldFrame.Z();
1702     Если (bObjectHit && PendingWorkPlaneUpdate == EPendingWorkPlaneUpdate::MoveToHitPositionNormal)
1704       Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1705       Если (ensure(Mesh))
1707         Записывает в Normal значение Mesh->GetTriNormal(SculptMeshTid)
1711     Вызывает SetFixedSculptPlaneFromWorldPos((FVector)HoverStamp.WorldFrame.Origin, Normal, PendingWorkPlaneUpdate)
1713   Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::NoUpdatePending
```

<a id="sym-667696"></a>

## UMeshSculptToolBase::SetFixedSculptPlaneFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1718 · function

```
void UMeshSculptToolBase::SetFixedSculptPlaneFromWorldPos(const FVector & Position,const FVector & Normal,EPendingWorkPlaneUpdate UpdateType)
```

AST · строки 1718–1743

```
1720 Если (UpdateType == EPendingWorkPlaneUpdate::MoveToHitPositionNormal)
1722   Вызывает UpdateFixedSculptPlanePosition(Position)
1723   Объявляет — FFrame3d CurFrame(FVector::ZeroVector, GizmoProperties->Rotation);
1724   Вызывает CurFrame.AlignAxis(2, (FVector3d)Normal)
1725   Вызывает UpdateFixedSculptPlaneRotation((FQuat)CurFrame.Rotation)
1727 Иначе
1727   Если (UpdateType == EPendingWorkPlaneUpdate::MoveToHitPositionViewAligned)
1729     Вызывает UpdateFixedSculptPlanePosition(Position)
1730     Объявляет — FFrame3d CurFrame(FVector::ZeroVector, GizmoProperties->Rotation);
1731     Вызывает CurFrame.AlignAxis(2, -(FVector3d)CameraState.Forward())
1732     Вызывает UpdateFixedSculptPlaneRotation((FQuat)CurFrame.Rotation)
1734   Иначе
1736     Вызывает UpdateFixedSculptPlanePosition(Position)
1739 Если (PlaneTransformGizmo != nullptr)
1741   Вызывает PlaneTransformGizmo->SetNewGizmoTransform(FTransform(GizmoProperties->Rotation, GizmoProperties->Position))
```

<a id="sym-667697"></a>

## UMeshSculptToolBase::PlaneTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1745 · function

```
void UMeshSculptToolBase::PlaneTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 1745–1749

```
1747 Вызывает UpdateFixedSculptPlaneRotation(Transform.GetRotation())
1748 Вызывает UpdateFixedSculptPlanePosition(Transform.GetLocation())
```

<a id="sym-667698"></a>

## UMeshSculptToolBase::UpdateFixedSculptPlanePosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1751 · function

```
void UMeshSculptToolBase::UpdateFixedSculptPlanePosition(const FVector & Position)
```

AST · строки 1751–1755

```
1753 Записывает в GizmoProperties->Position значение Position
1754 Вызывает GizmoPositionWatcher.SilentUpdate()
```

<a id="sym-667699"></a>

## UMeshSculptToolBase::UpdateFixedSculptPlaneRotation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1757 · function

```
void UMeshSculptToolBase::UpdateFixedSculptPlaneRotation(const FQuat & Rotation)
```

AST · строки 1757–1761

```
1759 Записывает в GizmoProperties->Rotation значение Rotation
1760 Вызывает GizmoRotationWatcher.SilentUpdate()
```

<a id="sym-667700"></a>

## UMeshSculptToolBase::UpdateGizmoFromProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1763 · function

```
void UMeshSculptToolBase::UpdateGizmoFromProperties()
```

AST · строки 1763–1769

```
1765 Если (PlaneTransformGizmo != nullptr)
1767   Вызывает PlaneTransformGizmo->SetNewGizmoTransform(FTransform(GizmoProperties->Rotation, GizmoProperties->Position))
```

<a id="sym-667701"></a>

## UMeshSculptToolBase::UpdateFixedPlaneGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1771 · function

```
void UMeshSculptToolBase::UpdateFixedPlaneGizmoVisibility(bool bVisible)
```

AST · строки 1771–1793

```
1773 Если (bVisible == false)
1775   Если (PlaneTransformGizmo != nullptr)
1777     Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(PlaneTransformGizmo)
1778     Записывает в PlaneTransformGizmo значение nullptr
1781 Иначе
1783   Если (PlaneTransformGizmo == nullptr)
1785     Записывает в PlaneTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GetToolManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
1787     Записывает в PlaneTransformGizmo->bUseContextCoordinateSystem значение false
1788     Записывает в PlaneTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
1789     Вызывает PlaneTransformGizmo->SetActiveTarget(PlaneTransformProxy, GetToolManager())
1790     Вызывает PlaneTransformGizmo->ReinitializeGizmoTransform(FTransform(GizmoProperties->Rotation, GizmoProperties->Position))
```

<a id="sym-667702"></a>

## UMeshSculptToolBase::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1801 · function

```
void UMeshSculptToolBase::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 1801–1867

```
1803 Объявляет — constexpr EToolActionKeyRepeatMode KeyRepeatOnBrushAdjust = EToolActionKeyRepeatMode::Enabled;
1804 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::IncreaseBrushSize, TEXT("SculptIncreaseRadius"), LOCTEXT("SculptIncreaseRadius", "Increase Radius"), LOCTEXT("SculptIncreaseRadiusTooltip", "Increase Brush Radius"), EModifierKey::None, EKeys::RightBracket, [this]() { IncreaseBrushRadiusAction(); }, KeyRepeatOnBrushAdjust)
1812 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::DecreaseBrushSize, TEXT("SculptDecreaseRadius"), LOCTEXT("SculptDecreaseRadius", "Decrease Radius"), LOCTEXT("SculptDecreaseRadiusTooltip", "Decrease Brush Radius"), EModifierKey::None, EKeys::LeftBracket, [this]() { DecreaseBrushRadiusAction(); }, KeyRepeatOnBrushAdjust)
1820 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 54, TEXT("SculptIncreaseRadiusSmallStep"), LOCTEXT("SculptIncreaseRadius", "Increase Radius"), LOCTEXT("SculptIncreaseRadiusTooltip", "Increase Brush Radius"), EModifierKey::Shift, EKeys::RightBracket, [this]() { IncreaseBrushRadiusSmallStepAction(); }, KeyRepeatOnBrushAdjust)
1828 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 55, TEXT("SculptDecreaseRadiusSmallStemp"), LOCTEXT("SculptDecreaseRadius", "Decrease Radius"), LOCTEXT("SculptDecreaseRadiusTooltip", "Decrease Brush Radius"), EModifierKey::Shift, EKeys::LeftBracket, [this]() { DecreaseBrushRadiusSmallStepAction(); }, KeyRepeatOnBrushAdjust)
1838 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::ToggleWireframe, TEXT("ToggleWireframe"), LOCTEXT("ToggleWireframe", "Toggle Wireframe"), LOCTEXT("ToggleWireframeTooltip", "Toggle visibility of wireframe overlay"), EModifierKey::Alt, EKeys::W, [this]() { ViewProperties->bShowWireframe = !ViewProperties->bShowWireframe; })
1847 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 100, TEXT("SetSculptWorkSurfacePosNormal"), LOCTEXT("SetSculptWorkSurfacePosNormal", "Reorient Work Surface"), LOCTEXT("SetSculptWorkSurfacePosNormalTooltip", "Move the Sculpting Work Plane/Surface to Position and Normal of World hit point under cursor"), EModifierKey::Shift, EKeys::T, [this]() { PendingWorkPlaneUpdate = EPendingWorkPlaneUpdate::MoveToHitPositionNormal; })
1854 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 101, TEXT("SetSculptWorkSurfacePos"), LOCTEXT("SetSculptWorkSurfacePos", "Reposition Work Surface"), LOCTEXT("SetSculptWorkSurfacePosTooltip", "Move the Sculpting Work Plane/Surface to World hit point under cursor (keep current Orientation)"), EModifierKey::None, EKeys::T, [this]() { PendingWorkPlaneUpdate = EPendingWorkPlaneUpdate::MoveToHitPosition; })
1861 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 102, TEXT("SetSculptWorkSurfaceView"), LOCTEXT("SetSculptWorkSurfaceView", "View-Align Work Surface"), LOCTEXT("SetSculptWorkSurfaceViewTooltip", "Move the Sculpting Work Plane/Surface to World hit point under cursor and align to View"), EModifierKey::Control | EModifierKey::Shift, EKeys::T, [this]() { PendingWorkPlaneUpdate = EPendingWorkPlaneUpdate::MoveToHitPositionViewAligned; })
```

<a id="sym-667703"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e1c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1809 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e1c02()
```

Лямбда AST · строки 1809–1809

```
1809 Захват лямбды — [this]
1809 Вызывает IncreaseBrushRadiusAction()
```

<a id="sym-667704"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e1d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1817 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e1d02()
```

Лямбда AST · строки 1817–1817

```
1817 Захват лямбды — [this]
1817 Вызывает DecreaseBrushRadiusAction()
```

<a id="sym-667705"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e1e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1825 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e1e02()
```

Лямбда AST · строки 1825–1825

```
1825 Захват лямбды — [this]
1825 Вызывает IncreaseBrushRadiusSmallStepAction()
```

<a id="sym-667706"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e1f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1833 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e1f02()
```

Лямбда AST · строки 1833–1833

```
1833 Захват лямбды — [this]
1833 Вызывает DecreaseBrushRadiusSmallStepAction()
```

<a id="sym-667707"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e2002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1843 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e2002()
```

Лямбда AST · строки 1843–1843

```
1843 Захват лямбды — [this]
1843 Записывает в ViewProperties->bShowWireframe значение !ViewProperties->bShowWireframe
```

<a id="sym-667708"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e2102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1852 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e2102()
```

Лямбда AST · строки 1852–1852

```
1852 Захват лямбды — [this]
1852 Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::MoveToHitPositionNormal
```

<a id="sym-667709"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e2202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1859 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e2202()
```

Лямбда AST · строки 1859–1859

```
1859 Захват лямбды — [this]
1859 Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::MoveToHitPosition
```

<a id="sym-667710"></a>

## UMeshSculptToolBase::RegisterActions::__anon7de7f45e2302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptToolBase.cpp, строка 1866 · function

```
UMeshSculptToolBase::RegisterActions::__anon7de7f45e2302()
```

Лямбда AST · строки 1866–1866

```
1866 Захват лямбды — [this]
1866 Записывает в PendingWorkPlaneUpdate значение EPendingWorkPlaneUpdate::MoveToHitPositionViewAligned
```

<a id="sym-667711"></a>

## UE::SculptUtil::RecalculateNormals_Overlay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 9 · function

```
void UE::SculptUtil::RecalculateNormals_Overlay(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,TSet<int32> & VertexSetBuffer,TArray<int32> & NormalsBuffer)
```

Границы Ctags · строки 9–42

```
15 Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
16 Вызывает check(Normals != nullptr)
18 Вызывает NormalsBuffer.Reset()
19 Вызывает VertexSetBuffer.Reset()
20 Перебор — for (int32 TriangleID : ModifiedTris)
22   Объявляет — FIndex3i TriElems = Normals->GetTriangle(TriangleID);
23   Если (TriElems.A != INDEX_NONE)
25     Цикл — for (int32 j = 0; j < 3; ++j)
27       Объявляет — int32 elemid = TriElems[j];
28       Если (VertexSetBuffer.Contains(elemid) == false)
30         Вызывает VertexSetBuffer.Add(elemid)
31         Вызывает NormalsBuffer.Add(elemid)
37 Вызывает ParallelFor(NormalsBuffer.Num(), [&](int32 k) { int32 elemid = NormalsBuffer[k]; FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid); Normals->SetElement(elemid, (FVector3f)NewNormal); })
```

<a id="sym-667712"></a>

## UE::SculptUtil::RecalculateNormals_Overlay::__anon30a7b9e30102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 37 · function

```
UE::SculptUtil::RecalculateNormals_Overlay::__anon30a7b9e30102(int32 k)
```

Лямбда AST · строки 37–41

```
37 Захват лямбды — [&]
38 Объявляет — int32 elemid = NormalsBuffer[k];
39 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid);
40 Вызывает Normals->SetElement(elemid, (FVector3f)NewNormal)
```

<a id="sym-667713"></a>

## UE::SculptUtil::RecalculateNormals_PerVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 46 · function

```
void UE::SculptUtil::RecalculateNormals_PerVertex(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,TSet<int32> & VertexSetBuffer,TArray<int32> & NormalsBuffer)
```

Границы Ctags · строки 46–73

```
52 Вызывает NormalsBuffer.Reset()
53 Вызывает VertexSetBuffer.Reset()
54 Перебор — for (int32 TriangleID : ModifiedTris)
56   Объявляет — FIndex3i TriV = Mesh->GetTriangle(TriangleID);
57   Цикл — for (int32 j = 0; j < 3; ++j)
59     Объявляет — int32 vid = TriV[j];
60     Если (VertexSetBuffer.Contains(vid) == false)
62       Вызывает VertexSetBuffer.Add(vid)
63       Вызывает NormalsBuffer.Add(vid)
68 Вызывает ParallelFor(NormalsBuffer.Num(), [&](int32 k) { int32 vid = NormalsBuffer[k]; FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid); Mesh->SetVertexNormal(vid, (FVector3f)NewNormal); })
```

<a id="sym-667714"></a>

## UE::SculptUtil::RecalculateNormals_PerVertex::__anon30a7b9e30202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 68 · function

```
UE::SculptUtil::RecalculateNormals_PerVertex::__anon30a7b9e30202(int32 k)
```

Лямбда AST · строки 68–72

```
68 Захват лямбды — [&]
69 Объявляет — int32 vid = NormalsBuffer[k];
70 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid);
71 Вызывает Mesh->SetVertexNormal(vid, (FVector3f)NewNormal)
```

<a id="sym-667715"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 77 · function

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,const TSet<int32> & TriangleROI,TSet<int32> & VertexSetBuffer,TArray<int32> & NormalsBuffer,bool bForceVertex)
```

Границы Ctags · строки 77–92

```
84 Если (Mesh->HasAttributes() && Mesh->Attributes()->PrimaryNormals() && bForceVertex == false)
86   Вызывает RecalculateNormals_Overlay(Mesh, TriangleROI, VertexSetBuffer, NormalsBuffer)
88 Иначе
90   Вызывает RecalculateNormals_PerVertex(Mesh, TriangleROI, VertexSetBuffer, NormalsBuffer)
```

<a id="sym-667716"></a>

## UE::SculptUtil::RecalculateNormals_Overlay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 103 · function

```
void UE::SculptUtil::RecalculateNormals_Overlay(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,FUniqueIndexSet & VertexSetTemp)
```

Границы Ctags · строки 103–129

```
108 Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
109 Вызывает check(Normals != nullptr)
111 Вызывает VertexSetTemp.Initialize(Normals->MaxElementID())
112 Перебор — for (int32 TriangleID : ModifiedTris)
114   Объявляет — FIndex3i TriElems = Normals->GetTriangle(TriangleID);
115   Если (TriElems.A != INDEX_NONE)
117     Вызывает VertexSetTemp.Add(TriElems.A)
118     Вызывает VertexSetTemp.Add(TriElems.B)
119     Вызывает VertexSetTemp.Add(TriElems.C)
123 Объявляет — const TArray<int32>& ElemIndices = VertexSetTemp.Indices();
124 Вызывает ParallelFor(ElemIndices.Num(), [&](int32 k) { int32 elemid = ElemIndices[k]; FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid); Normals->SetElement(elemid, (FVector3f)NewNormal); })
```

<a id="sym-667717"></a>

## UE::SculptUtil::RecalculateNormals_Overlay::__anon30a7b9e30302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 124 · function

```
UE::SculptUtil::RecalculateNormals_Overlay::__anon30a7b9e30302(int32 k)
```

Лямбда AST · строки 124–128

```
124 Захват лямбды — [&]
125 Объявляет — int32 elemid = ElemIndices[k];
126 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid);
127 Вызывает Normals->SetElement(elemid, (FVector3f)NewNormal)
```

<a id="sym-667718"></a>

## UE::SculptUtil::RecalculateNormals_PerVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 133 · function

```
void UE::SculptUtil::RecalculateNormals_PerVertex(FDynamicMesh3 * Mesh,const TSet<int32> & ModifiedTris,FUniqueIndexSet & VertexSetTemp)
```

Границы Ctags · строки 133–153

```
138 Вызывает VertexSetTemp.Initialize(Mesh->MaxVertexID())
139 Перебор — for (int32 TriangleID : ModifiedTris)
141   Объявляет — const FIndex3i& Triangle = Mesh->GetTriangleRef(TriangleID);
142   Вызывает VertexSetTemp.Add(Triangle.A)
143   Вызывает VertexSetTemp.Add(Triangle.B)
144   Вызывает VertexSetTemp.Add(Triangle.C)
147 Объявляет — const TArray<int32>& ElemIndices = VertexSetTemp.Indices();
148 Вызывает ParallelFor(ElemIndices.Num(), [&](int32 k) { int32 vid = ElemIndices[k]; FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid); Mesh->SetVertexNormal(vid, (FVector3f)NewNormal); })
```

<a id="sym-667719"></a>

## UE::SculptUtil::RecalculateNormals_PerVertex::__anon30a7b9e30402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 148 · function

```
UE::SculptUtil::RecalculateNormals_PerVertex::__anon30a7b9e30402(int32 k)
```

Лямбда AST · строки 148–152

```
148 Захват лямбды — [&]
149 Объявляет — int32 vid = ElemIndices[k];
150 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid);
151 Вызывает Mesh->SetVertexNormal(vid, (FVector3f)NewNormal)
```

<a id="sym-667720"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 157 · function

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,const TSet<int32> & TriangleROI,FUniqueIndexSet & VertexSetTemp,bool bForceVertex)
```

Границы Ctags · строки 157–171

```
163 Если (Mesh->HasAttributes() && Mesh->Attributes()->PrimaryNormals() && bForceVertex == false)
165   Вызывает RecalculateNormals_Overlay(Mesh, TriangleROI, VertexSetTemp)
167 Иначе
169   Вызывает RecalculateNormals_PerVertex(Mesh, TriangleROI, VertexSetTemp)
```

<a id="sym-667721"></a>

## ParallelComputeROIBounds

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 176 · function

```
FAxisAlignedBox3d ParallelComputeROIBounds(const FDynamicMesh3 & Mesh,const TArray<int32> & Triangles)
```

Возвращает результат Mesh.GetBoundsForTriangleSelection с аргументами Triangles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает Mesh.GetBoundsForTriangleSelection(Triangles)
```

<a id="sym-667722"></a>

## UE::SculptUtil::PrecalculateNormalsROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 195 · function

```
void UE::SculptUtil::PrecalculateNormalsROI(const FDynamicMesh3 * Mesh,const TArray<int32> & TriangleROI,FUniqueIndexSet & IndexSetTemp,bool & bIsOverlayElements,bool bForceVertex)
```

Границы Ctags · строки 195–299

```
202 Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
203 Если (Normals != nullptr && bForceVertex == false)
205   Записывает в bIsOverlayElements значение true
207   Объявляет — static TArray<int32> List;
208   Объявляет — static TArray<std::atomic<bool>> Flags;
209   Если (Flags.Num() != Normals->MaxElementID())
211     Вызывает Flags.SetNum(Normals->MaxElementID())
214   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrecalculateNormalsROI_InitClear)
215   Вызывает ParallelFor(Normals->MaxElementID(), [&](int32 i) { Flags[i] = false; })
219   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrecalculateNormalsROI_FIND)
220   Вызывает List.Reset()
221   Объявляет — FCriticalSection ListLock;
222   Объявляет — int32 N = TriangleROI.Num();
223   Вызывает ParallelFor(TriangleROI.Num(), [&](int i) { FIndex3i TriElems = Normals->GetTriangle(TriangleROI[i]); Flags[TriElems.A] = true; Flags[TriElems.B] = true; Flags[TriElems.C] = true; //bool PrevA = false, PrevB = false, PrevC = false; //bool SetA = Flags[TriElems.A].compare_exchange_strong(PrevA, true); //bool SetB = Flags[TriElems.B].compare_exchange_strong(PrevB, true); //bool SetC = Flags[TriElems.C].compare_exchange_strong(PrevC, true); //if ( SetA || SetB || SetC ) //{ // ListLock.Lock(); // if (SetA) List.Add(TriElems.A); // if (SetB) List.Add(TriElems.B); // if (SetC) List.Add(TriElems.C); // ListLock.Unlock(); //} })
244   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrecalculateNormalsROI_NORMALS)
245   Вызывает ParallelFor(Normals->MaxElementID(), [&](int32 elemid) { if (Flags[elemid] == true) { FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid); //Normals->SetElement(elemid, (FVector3f)NewNormal); } })
273   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrecalculateNormalsROI_BitArraySet)
274   Вызывает IndexSetTemp.Initialize(Normals->MaxElementID())
275   Перебор — for (int32 TriangleID : TriangleROI)
277     Объявляет — FIndex3i TriElems = Normals->GetTriangle(TriangleID);
278     Вызывает IndexSetTemp.Add(TriElems.A)
279     Вызывает IndexSetTemp.Add(TriElems.B)
280     Вызывает IndexSetTemp.Add(TriElems.C)
284   Вызывает UE_LOGF(LogTemp, Warning, "LIST %d  INDEXSET %d", List.Num(), IndexSetTemp.Indices().Num())
286 Иначе
288   Записывает в bIsOverlayElements значение false
290   Вызывает IndexSetTemp.Initialize(Mesh->MaxVertexID())
291   Перебор — for (int32 TriangleID : TriangleROI)
293     Объявляет — const FIndex3i& Triangle = Mesh->GetTriangleRef(TriangleID);
294     Вызывает IndexSetTemp.Add(Triangle.A)
295     Вызывает IndexSetTemp.Add(Triangle.B)
296     Вызывает IndexSetTemp.Add(Triangle.C)
```

<a id="sym-667723"></a>

## UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 215 · function

```
UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30602(int32 i)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [&]
215 Записывает в Flags[i] значение false
```

<a id="sym-667724"></a>

## UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 223 · function

```
UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30702(int i)
```

Лямбда AST · строки 223–240

```
223 Захват лямбды — [&]
224 Объявляет — FIndex3i TriElems = Normals->GetTriangle(TriangleROI[i]);
225 Записывает в Flags[TriElems.A] значение true
226 Записывает в Flags[TriElems.B] значение true
227 Записывает в Flags[TriElems.C] значение true
```

<a id="sym-667725"></a>

## UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 245 · function

```
UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30802(int32 elemid)
```

Лямбда AST · строки 245–251

```
245 Захват лямбды — [&]
246 Если (Flags[elemid] == true)
248   Объявляет — FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid);
```

<a id="sym-667726"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 303 · function

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,const TArray<int32> & Indices,bool bIsOverlayElements)
```

Границы Ctags · строки 303–322

```
305 Если (bIsOverlayElements)
307   Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
308   Вызывает ParallelFor(Indices.Num(), [&](int32 k) { int32 elemid = Indices[k]; FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid); Normals->SetElement(elemid, (FVector3f)NewNormal); })
314 Иначе
316   Вызывает ParallelFor(Indices.Num(), [&](int32 k) { int32 vid = Indices[k]; FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid); Mesh->SetVertexNormal(vid, (FVector3f)NewNormal); })
```

<a id="sym-667727"></a>

## UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 308 · function

```
UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30902(int32 k)
```

Лямбда AST · строки 308–312

```
308 Захват лямбды — [&]
309 Объявляет — int32 elemid = Indices[k];
310 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid);
311 Вызывает Normals->SetElement(elemid, (FVector3f)NewNormal)
```

<a id="sym-667728"></a>

## UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 316 · function

```
UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30a02(int32 k)
```

Лямбда AST · строки 316–320

```
316 Захват лямбды — [&]
317 Объявляет — int32 vid = Indices[k];
318 Объявляет — FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid);
319 Вызывает Mesh->SetVertexNormal(vid, (FVector3f)NewNormal)
```

<a id="sym-667729"></a>

## UE::SculptUtil::PrecalculateNormalsROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 327 · function

```
void UE::SculptUtil::PrecalculateNormalsROI(const FDynamicMesh3 * Mesh,const TArray<int32> & TriangleROI,TArray<std::atomic<bool>> & ROIFlags,bool & bIsOverlayElements,bool bForceVertex)
```

Границы Ctags · строки 327–360

```
330 Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
331 Если (Normals != nullptr && bForceVertex == false)
333   Записывает в bIsOverlayElements значение true
335   Если (ROIFlags.Num() != Normals->MaxElementID())
337     Вызывает ROIFlags.SetNum(Normals->MaxElementID())
338     Вызывает ParallelFor(Normals->MaxElementID(), [&](int i) { ROIFlags[i] = false; })
342   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrecalculateNormalsROI_FIND)
343   Вызывает ParallelFor(TriangleROI.Num(), [&](int i) { if (Normals->IsSetTriangle(TriangleROI[i])) { FIndex3i TriElems = Normals->GetTriangle(TriangleROI[i]); ROIFlags[TriElems.A] = true; ROIFlags[TriElems.B] = true; ROIFlags[TriElems.C] = true; } })
354 Иначе
356   Записывает в bIsOverlayElements значение false
358   Вызывает check(false)
```

<a id="sym-667730"></a>

## UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 338 · function

```
UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30b02(int i)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [&]
338 Записывает в ROIFlags[i] значение false
```

<a id="sym-667731"></a>

## UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 343 · function

```
UE::SculptUtil::PrecalculateNormalsROI::__anon30a7b9e30c02(int i)
```

Лямбда AST · строки 343–351

```
343 Захват лямбды — [&]
344 Если (Normals->IsSetTriangle(TriangleROI[i]))
346   Объявляет — FIndex3i TriElems = Normals->GetTriangle(TriangleROI[i]);
347   Записывает в ROIFlags[TriElems.A] значение true
348   Записывает в ROIFlags[TriElems.B] значение true
349   Записывает в ROIFlags[TriElems.C] значение true
```

<a id="sym-667732"></a>

## UE::SculptUtil::RecalculateROINormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 362 · function

```
void UE::SculptUtil::RecalculateROINormals(FDynamicMesh3 * Mesh,TArray<std::atomic<bool>> & ROIFlags,bool bIsOverlayElements)
```

Границы Ctags · строки 362–406

```
364 Если (bIsOverlayElements)
366   Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh->HasAttributes() ? Mesh->Attributes()->PrimaryNormals() : nullptr;
367   Вызывает ParallelFor(ROIFlags.Num(), [&](int32 elemid) { if (ROIFlags[elemid]) { FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid); Normals->SetElement(elemid, (FVector3f)NewNormal); ROIFlags[elemid] = false; } //bool bFalse = false; //bool bWasTrue = ROIFlags[elemid].compare_exchange_strong(bFalse, true); //if (bWasTrue) //{ // FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid); // Normals->SetElement(elemid, (FVector3f)NewNormal); //} })
385 Иначе
387   Вызывает ParallelFor(ROIFlags.Num(), [&](int32 vid) { if (ROIFlags[vid]) { FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid); Mesh->SetVertexNormal(vid, (FVector3f)NewNormal); ROIFlags[vid] = false; } //bool bFalse = false; //bool bWasTrue = ROIFlags[vid].compare_exchange_strong(bFalse, true); //if (bWasTrue) //{ // FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid); // Mesh->SetVertexNormal(vid, (FVector3f)NewNormal); //} })
```

<a id="sym-667733"></a>

## UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 368 · function

```
UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30d02(int32 elemid)
```

Лямбда AST · строки 368–383

```
367 Захват лямбды — [&]
369 Если (ROIFlags[elemid])
371   Объявляет — FVector3d NewNormal = FMeshNormals::ComputeOverlayNormal(*Mesh, Normals, elemid);
372   Вызывает Normals->SetElement(elemid, (FVector3f)NewNormal)
373   Записывает в ROIFlags[elemid] значение false
```

<a id="sym-667734"></a>

## UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 388 · function

```
UE::SculptUtil::RecalculateROINormals::__anon30a7b9e30e02(int32 vid)
```

Лямбда AST · строки 388–403

```
387 Захват лямбды — [&]
389 Если (ROIFlags[vid])
391   Объявляет — FVector3d NewNormal = FMeshNormals::ComputeVertexNormal(*Mesh, vid);
392   Вызывает Mesh->SetVertexNormal(vid, (FVector3f)NewNormal)
393   Записывает в ROIFlags[vid] значение false
```

<a id="sym-667735"></a>

## UE::SculptUtil::RecalculateROINormalForTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Sculpting/MeshSculptUtil.cpp, строка 409 · function

```
void UE::SculptUtil::RecalculateROINormalForTriangles(FDynamicMesh3 * Mesh,TArray<int> Triangles,bool bIsOverlayElements)
```

Границы Ctags · строки 409–419

```
411 Если (bIsOverlayElements)
413   Вызывает FMeshNormals::RecomputeOverlayTriNormals(*Mesh, Triangles)
415 Иначе
417   Вызывает FMeshNormals::QuickComputeVertexNormalsForTriangles(*Mesh, Triangles)
```

<a id="sym-667736"></a>

## USmoothMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 25 · function

```
USingleTargetWithSelectionTool * USmoothMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 25–28

```
27 Возвращает NewObject<USmoothMeshTool>(SceneState.ToolManager)
```

<a id="sym-667737"></a>

## USmoothMeshTool::USmoothMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 34 · function

```
USmoothMeshTool::USmoothMeshTool()
```

AST · строки 34–38

```
36 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Smooth"))
```

<a id="sym-667738"></a>

## USmoothMeshTool::InitializeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 40 · function

```
void USmoothMeshTool::InitializeProperties()
```

AST · строки 40–61

```
42 Записывает в SmoothProperties значение NewObject<USmoothMeshToolProperties>(this)
43 Вызывает AddToolPropertySource(SmoothProperties)
44 Вызывает SmoothProperties->RestoreProperties(this)
45 Вызывает SmoothProperties->WatchProperty(SmoothProperties->SmoothingType, [&](ESmoothMeshToolSmoothType) { UpdateOptionalPropertyVisibility(); InvalidateResult(); })
48 Записывает в IterativeProperties значение AddOptionalPropertySet<UIterativeSmoothProperties>( [&]() { return SmoothProperties->SmoothingType == ESmoothMeshToolSmoothType::Iterative; } )
51 Записывает в DiffusionProperties значение AddOptionalPropertySet<UDiffusionSmoothProperties>( [&]() { return SmoothProperties->SmoothingType == ESmoothMeshToolSmoothType::Diffusion; })
54 Записывает в ImplicitProperties значение AddOptionalPropertySet<UImplicitSmoothProperties>( [&]() { return SmoothProperties->SmoothingType == ESmoothMeshToolSmoothType::Implicit; })
57 Записывает в WeightMapProperties значение AddWeightMapPropertySet<USmoothWeightMapSetProperties>( [&]() { return SmoothProperties->SmoothingType != ESmoothMeshToolSmoothType::Diffusion; })
59 Вызывает WeightMapProperties->WatchProperty(WeightMapProperties->MinSmoothMultiplier, [&](float) { InvalidateResult(); })
```

<a id="sym-667739"></a>

## USmoothMeshTool::InitializeProperties::__anon5c722cda0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 46 · function

```
USmoothMeshTool::InitializeProperties::__anon5c722cda0102(ESmoothMeshToolSmoothType)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [&]
46 Вызывает UpdateOptionalPropertyVisibility()
46 Вызывает InvalidateResult()
```

<a id="sym-667740"></a>

## USmoothMeshTool::InitializeProperties::__anon5c722cda0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 49 · function

```
USmoothMeshTool::InitializeProperties::__anon5c722cda0202()
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [&]
49 Возвращает SmoothProperties->SmoothingType == ESmoothMeshToolSmoothType::Iterative
```

<a id="sym-667741"></a>

## USmoothMeshTool::InitializeProperties::__anon5c722cda0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 52 · function

```
USmoothMeshTool::InitializeProperties::__anon5c722cda0302()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [&]
52 Возвращает SmoothProperties->SmoothingType == ESmoothMeshToolSmoothType::Diffusion
```

<a id="sym-667742"></a>

## USmoothMeshTool::InitializeProperties::__anon5c722cda0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 55 · function

```
USmoothMeshTool::InitializeProperties::__anon5c722cda0402()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [&]
55 Возвращает SmoothProperties->SmoothingType == ESmoothMeshToolSmoothType::Implicit
```

<a id="sym-667743"></a>

## USmoothMeshTool::InitializeProperties::__anon5c722cda0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 58 · function

```
USmoothMeshTool::InitializeProperties::__anon5c722cda0502()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [&]
58 Возвращает SmoothProperties->SmoothingType != ESmoothMeshToolSmoothType::Diffusion
```

<a id="sym-667744"></a>

## USmoothMeshTool::InitializeProperties::__anon5c722cda0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 60 · function

```
USmoothMeshTool::InitializeProperties::__anon5c722cda0602(float)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [&]
60 Вызывает InvalidateResult()
```

<a id="sym-667745"></a>

## USmoothMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 64 · function

```
void USmoothMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

Передаёт управление SmoothProperties->SaveProperties с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SmoothProperties->SaveProperties(this)
```

<a id="sym-667746"></a>

## USmoothMeshTool::GetToolMessageString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 70 · function

```
FText USmoothMeshTool::GetToolMessageString() const
```

Возвращает результат LOCTEXT с аргументами "StartSmoothToolMessage", "Smooth the mesh vertex positions using various smoothing methods.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает LOCTEXT("StartSmoothToolMessage", "Smooth the mesh vertex positions using various smoothing methods.")
```

<a id="sym-667747"></a>

## USmoothMeshTool::GetAcceptTransactionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 75 · function

```
FText USmoothMeshTool::GetAcceptTransactionName() const
```

Возвращает результат LOCTEXT с аргументами "SmoothMeshToolTransactionName", "Smooth Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает LOCTEXT("SmoothMeshToolTransactionName", "Smooth Mesh")
```

<a id="sym-667748"></a>

## USmoothMeshTool::HasMeshTopologyChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 81 · function

```
bool USmoothMeshTool::HasMeshTopologyChanged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-667749"></a>

## USmoothMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 87 · function

```
TUniquePtr<FDynamicMeshOperator> USmoothMeshTool::MakeNewOperator()
```

AST · строки 87–183

```
89 Объявляет — TUniquePtr<FSmoothingOpBase> MeshOp;
91 Объявляет — const FDynamicMesh3* Mesh = &GetInitialMesh();
93 Объявляет — bool bUsingSelection = false;
95 Объявляет — UE::Geometry::FDynamicSubmesh3 SubmeshToSmooth;
97 Если (HasGeometrySelection())
100   Объявляет — TSet<int> TrianglesSelected;
101   Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection();
102   Вызывает UE::Geometry::EnumerateSelectionTriangles(InputSelection, *Mesh, [&](int32 TriangleID){TrianglesSelected.Add(TriangleID); })
106   Записывает в SubmeshToSmooth значение FDynamicSubmesh3(Mesh,TrianglesSelected.Array())
107   Записывает в bUsingSelection значение true
110 Объявляет — FSmoothingOpBase::FOptions Options;
111 Записывает в Options.BaseNormals значение this->GetInitialVtxNormals()
113 Если (HasActiveWeightMap())
115   Записывает в Options.bUseWeightMap значение true
116   Записывает в Options.WeightMap значение GetActiveWeightMap()
117   Записывает в Options.WeightMapMinMultiplier значение WeightMapProperties->MinSmoothMultiplier
120 Выбор ветви — switch (SmoothProperties->SmoothingType)
122   Ветка default
123   Ветка ESmoothMeshToolSmoothType::Iterative
124     Записывает в Options.SmoothAlpha значение IterativeProperties->SmoothingPerStep
125     Записывает в Options.BoundarySmoothAlpha значение FMathd::Lerp(0.0, 0.9, IterativeProperties->SmoothingPerStep)
126     Записывает в Options.Iterations значение IterativeProperties->Steps
127     Записывает в Options.bSmoothBoundary значение IterativeProperties->bSmoothBoundary
128     Записывает в Options.bUniform значение true
129     Записывает в Options.bUseImplicit значение false
130     Если (bUsingSelection)
132       Записывает в MeshOp значение MakeUnique<FIterativeSmoothingOp>(Mesh, Options, SubmeshToSmooth)
134     Иначе
136       Записывает в MeshOp значение MakeUnique<FIterativeSmoothingOp>(Mesh, Options)
138     Выходит из ближайшего цикла или switch — break;
140   Ветка ESmoothMeshToolSmoothType::Diffusion
141     Записывает в Options.SmoothAlpha значение DiffusionProperties->SmoothingPerStep
142     Записывает в Options.BoundarySmoothAlpha значение FMathd::Lerp(0.0, 0.9, IterativeProperties->SmoothingPerStep)
143     Записывает в Options.Iterations значение DiffusionProperties->Steps
144     Записывает в Options.bUniform значение DiffusionProperties->bPreserveUVs == false
145     Записывает в Options.bUseImplicit значение true
146     Если (bUsingSelection)
148       Записывает в MeshOp значение MakeUnique<FIterativeSmoothingOp>(Mesh, Options, SubmeshToSmooth)
150     Иначе
152       Записывает в MeshOp значение MakeUnique<FIterativeSmoothingOp>(Mesh, Options)
154     Выходит из ближайшего цикла или switch — break;
156   Ветка ESmoothMeshToolSmoothType::Implicit
158     Записывает в Options.SmoothAlpha значение ImplicitProperties->SmoothSpeed
159     Записывает в Options.BoundarySmoothAlpha значение 0.0
160     Объявляет — double NonlinearT = FMathd::Pow(ImplicitProperties->Smoothness, 2.0);
162     Объявляет — double ScaledPower = (NonlinearT/50.0) * Mesh->VertexCount();
163     Записывает в Options.SmoothPower значение ScaledPower
164     Записывает в Options.bUniform значение ImplicitProperties->bPreserveUVs == false
165     Записывает в Options.bUseImplicit значение true
166     Записывает в Options.NormalOffset значение ImplicitProperties->VolumeCorrection
167     Если (bUsingSelection)
169       Записывает в MeshOp значение MakeUnique<FCotanSmoothingOp>(Mesh, Options, SubmeshToSmooth)
171     Иначе
173       Записывает в MeshOp значение MakeUnique<FCotanSmoothingOp>(Mesh, Options)
176     Выходит из ближайшего цикла или switch — break;
179 Объявляет — FTransform3d XForm3d(GetPreviewTransform());
180 Вызывает MeshOp->SetTransform(XForm3d)
182 Возвращает MeshOp
```

<a id="sym-667750"></a>

## USmoothMeshTool::MakeNewOperator::__anon5c722cda0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/SmoothMeshTool.cpp, строка 103 · function

```
USmoothMeshTool::MakeNewOperator::__anon5c722cda0702(int32 TriangleID)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [&]
103 Вызывает TrianglesSelected.Add(TriangleID)
```

<a id="sym-667751"></a>

## DisplaceMeshToolTestsLocals::CreateSingleTriangleMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 16 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> DisplaceMeshToolTestsLocals::CreateSingleTriangleMesh()
```

AST · строки 16–25

```
18 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> Mesh = MakeShareable<FDynamicMesh3>(new FDynamicMesh3);
19 Объявляет — int VertexIndexA = Mesh->AppendVertex(FVector3d{ 0,0,0 });
20 Объявляет — int VertexIndexB = Mesh->AppendVertex(FVector3d{ 0,1,0 });
21 Объявляет — int VertexIndexC = Mesh->AppendVertex(FVector3d{ 1,0,0 });
22 Вызывает Mesh->AppendTriangle(VertexIndexA, VertexIndexB, VertexIndexC)
24 Возвращает Mesh
```

<a id="sym-667752"></a>

## DisplaceMeshToolTestsLocals::CreateTestBoxMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 27 · function

```
TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe> DisplaceMeshToolTestsLocals::CreateTestBoxMesh()
```

AST · строки 27–37

```
29 Объявляет — FGridBoxMeshGenerator BoxGenerator;
30 Записывает в BoxGenerator.Box значение UE::Geometry::FOrientedBox3d(FVector3d::Zero(), FVector3d(1.0, 1.0, 1.0))
31 Объявляет — int EdgeNum = 5;
32 Записывает в BoxGenerator.EdgeVertices значение FIndex3i(EdgeNum, EdgeNum, EdgeNum)
33 Вызывает BoxGenerator.Generate()
35 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> Mesh = MakeShareable<FDynamicMesh3>(new FDynamicMesh3(&BoxGenerator));
36 Возвращает Mesh
```

<a id="sym-667753"></a>

## UDisplaceMeshTestConstant::RunTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 46 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (UDisplaceMeshTestConstant,"MeshModeling.DisplaceMesh.Constant Displace Type",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UDisplaceMeshTestConstant::RunTest(const FString & Parameters)
```

AST · строки 46–84

```
48 Объявляет — using namespace DisplaceMeshToolTestsLocals;
51 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InputMesh = CreateSingleTriangleMesh();
54 Вызывает UTEST_TRUE("Input mesh has 3 vertices", InputMesh->VertexCount() == 3)
55 Вызывает UTEST_TRUE("Input mesh has 1 triangle", InputMesh->TriangleCount() == 1)
56 Вызывает UTEST_TRUE("Input mesh has vertex at index 0", InputMesh->IsVertex(0))
59 Объявляет — UE::Geometry::FMeshNormals InputMeshNormals(InputMesh.Get());
60 Вызывает InputMeshNormals.ComputeVertexNormals()
61 Вызывает UTEST_TRUE("Input mesh normals point in +Z direction", FMath::IsNearlyZero((InputMeshNormals.GetNormals()[0] - FVector3d{ 0,0,1 }).Length()))
63 Объявляет — EDisplaceMeshToolDisplaceType DisplaceType = EDisplaceMeshToolDisplaceType::Constant;
64 Объявляет — DisplaceMeshParameters Params;
65 Записывает в Params.DisplaceIntensity значение 10.0f
67 Объявляет — FDisplaceMeshOpFactory DisplaceOpFactory(InputMesh, Params, DisplaceType);
68 Объявляет — TUniquePtr<FDynamicMeshOperator> DisplaceOp = DisplaceOpFactory.MakeNewOperator();
71 Объявляет — FProgressCancel ProgressCancel;
72 Вызывает DisplaceOp->CalculateResult(&ProgressCancel)
75 Объявляет — TUniquePtr<FDynamicMesh3> FinalMesh = DisplaceOp->ExtractResult();
77 Вызывает UTEST_TRUE("Resulting mesh has 3 vertices", FinalMesh->VertexCount() == 3)
78 Вызывает UTEST_TRUE("Resulting mesh has 1 triangle", FinalMesh->TriangleCount() == 1)
79 Вызывает UTEST_TRUE("Input mesh has vertex at index 0", FinalMesh->IsVertex(0))
81 Вызывает UTEST_TRUE("Resulting mesh moved in the normal direction", (FinalMesh->GetVertex(0).Z > InputMesh->GetVertex(0).Z))
83 Возвращает true
```

<a id="sym-667754"></a>

## UDisplaceMeshTestRandom::RunTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 93 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (UDisplaceMeshTestRandom,"MeshModeling.DisplaceMesh.Random Displace Type",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UDisplaceMeshTestRandom::RunTest(const FString & Parameters)
```

AST · строки 93–120

```
95 Объявляет — using namespace DisplaceMeshToolTestsLocals;
98 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InputMesh = CreateSingleTriangleMesh();
100 Объявляет — EDisplaceMeshToolDisplaceType DisplaceType = EDisplaceMeshToolDisplaceType::RandomNoise;
101 Объявляет — DisplaceMeshParameters Params;
102 Записывает в Params.DisplaceIntensity значение 100.0f
103 Записывает в Params.RandomSeed значение 100
105 Объявляет — FDisplaceMeshOpFactory DisplaceOpFactory(InputMesh, Params, DisplaceType);
106 Объявляет — TUniquePtr<FDynamicMeshOperator> DisplaceOp = DisplaceOpFactory.MakeNewOperator();
109 Объявляет — FProgressCancel ProgressCancel;
110 Вызывает DisplaceOp->CalculateResult(&ProgressCancel)
113 Объявляет — TUniquePtr<FDynamicMesh3> FinalMesh = DisplaceOp->ExtractResult();
116 Объявляет — double Dist0 = (InputMesh->GetVertex(0) - FinalMesh->GetVertex(0)).Length();
117 Вызывает UTEST_TRUE("Mesh vertex moved", Dist0 > 1e-4)
119 Возвращает true
```

<a id="sym-667755"></a>

## UDisplaceMeshTestPerlin::RunTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 129 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (UDisplaceMeshTestPerlin,"MeshModeling.DisplaceMesh.Perlin Noise Displace Type",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UDisplaceMeshTestPerlin::RunTest(const FString & Parameters)
```

AST · строки 129–157

```
131 Объявляет — using namespace DisplaceMeshToolTestsLocals;
134 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InputMesh = CreateSingleTriangleMesh();
136 Объявляет — EDisplaceMeshToolDisplaceType DisplaceType = EDisplaceMeshToolDisplaceType::PerlinNoise;
137 Объявляет — DisplaceMeshParameters Params;
138 Записывает в Params.RandomSeed значение 100
139 Вызывает Params.PerlinLayerProperties.Add({ 1.0f, 100.0f })
140 Записывает в Params.DisplaceIntensity значение 1.0
142 Объявляет — FDisplaceMeshOpFactory DisplaceOpFactory(InputMesh, Params, DisplaceType);
143 Объявляет — TUniquePtr<FDynamicMeshOperator> DisplaceOp = DisplaceOpFactory.MakeNewOperator();
146 Объявляет — FProgressCancel ProgressCancel;
147 Вызывает DisplaceOp->CalculateResult(&ProgressCancel)
149 Объявляет — TUniquePtr<FDynamicMesh3> FinalMesh = DisplaceOp->ExtractResult();
152 Объявляет — FVector3d FinalMeshVertex = FinalMesh->GetVertex(0);
153 Объявляет — double Dist0 = (InputMesh->GetVertex(0) - FinalMeshVertex).Length();
154 Вызывает UTEST_TRUE("Mesh vertex moved", Dist0 > 1e-4)
156 Возвращает true
```

<a id="sym-667756"></a>

## UDisplaceMeshTestSine::RunTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 166 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (UDisplaceMeshTestSine,"MeshModeling.DisplaceMesh.Sine Displace Type",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UDisplaceMeshTestSine::RunTest(const FString & Parameters)
```

AST · строки 166–202

```
168 Объявляет — using namespace DisplaceMeshToolTestsLocals;
171 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InputMesh = CreateSingleTriangleMesh();
173 Объявляет — EDisplaceMeshToolDisplaceType DisplaceType = EDisplaceMeshToolDisplaceType::SineWave;
174 Объявляет — DisplaceMeshParameters Params;
175 Записывает в Params.DisplaceIntensity значение 1.0f
176 Записывает в Params.SineWaveFrequency значение 1.0f
177 Записывает в Params.SineWavePhaseShift значение 0.0f
178 Записывает в Params.SineWaveDirection значение { 0.0f, 0.0f, 1.0f }
180 Объявляет — FDisplaceMeshOpFactory DisplaceOpFactory(InputMesh, Params, DisplaceType);
181 Объявляет — TUniquePtr<FDynamicMeshOperator> DisplaceOp = DisplaceOpFactory.MakeNewOperator();
184 Объявляет — FProgressCancel ProgressCancel;
185 Вызывает DisplaceOp->CalculateResult(&ProgressCancel)
188 Объявляет — TUniquePtr<FDynamicMesh3> FinalMesh = DisplaceOp->ExtractResult();
190 Объявляет — double ComputedZ0 = FinalMesh->GetVertex(0).Z;
191 Объявляет — double ComputedZ1 = FinalMesh->GetVertex(1).Z;
192 Объявляет — double ComputedZ2 = FinalMesh->GetVertex(2).Z;
193 Объявляет — double ExpectedZ0 = InputMesh->GetVertex(0).Z + FMath::Sin(0.0);
194 Объявляет — double ExpectedZ1 = InputMesh->GetVertex(1).Z + FMath::Sin(1.0);
195 Объявляет — double ExpectedZ2 = InputMesh->GetVertex(2).Z + FMath::Sin(1.0);
197 Вызывает UTEST_TRUE("Sine displacement computed as expected", FMath::IsNearlyEqual(ComputedZ0, ExpectedZ0, 1e-4))
198 Вызывает UTEST_TRUE("Sine displacement computed as expected", FMath::IsNearlyEqual(ComputedZ1, ExpectedZ1, 1e-4))
199 Вызывает UTEST_TRUE("Sine displacement computed as expected", FMath::IsNearlyEqual(ComputedZ2, ExpectedZ2, 1e-4))
201 Возвращает true
```

<a id="sym-667757"></a>

## UDisplaceMeshTestSineDirection::RunTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 211 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (UDisplaceMeshTestSineDirection,"MeshModeling.DisplaceMesh.Sine Displace with Direction",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UDisplaceMeshTestSineDirection::RunTest(const FString & Parameters)
```

AST · строки 211–247

```
213 Объявляет — using namespace DisplaceMeshToolTestsLocals;
216 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InputMesh = CreateSingleTriangleMesh();
218 Объявляет — EDisplaceMeshToolDisplaceType DisplaceType = EDisplaceMeshToolDisplaceType::SineWave;
219 Объявляет — DisplaceMeshParameters Params;
220 Записывает в Params.DisplaceIntensity значение 1.0f
221 Записывает в Params.SineWaveFrequency значение 1.0f
222 Записывает в Params.SineWavePhaseShift значение 0.0f
223 Записывает в Params.SineWaveDirection значение { 0.0f, 1.0f, 0.0f }
225 Объявляет — FDisplaceMeshOpFactory DisplaceOpFactory(InputMesh, Params, DisplaceType);
226 Объявляет — TUniquePtr<FDynamicMeshOperator> DisplaceOp = DisplaceOpFactory.MakeNewOperator();
229 Объявляет — FProgressCancel ProgressCancel;
230 Вызывает DisplaceOp->CalculateResult(&ProgressCancel)
233 Объявляет — TUniquePtr<FDynamicMesh3> FinalMesh = DisplaceOp->ExtractResult();
235 Объявляет — double ComputedY0 = FinalMesh->GetVertex(0).Y;
236 Объявляет — double ComputedY1 = FinalMesh->GetVertex(1).Y;
237 Объявляет — double ComputedY2 = FinalMesh->GetVertex(2).Y;
238 Объявляет — double ExpectedY0 = InputMesh->GetVertex(0).Y + FMath::Sin(0.0);
239 Объявляет — double ExpectedY1 = InputMesh->GetVertex(1).Y + FMath::Sin(0.0);
240 Объявляет — double ExpectedY2 = InputMesh->GetVertex(2).Y + FMath::Sin(1.0);
242 Вызывает UTEST_TRUE("Y-axis sine displacement computed as expected", FMath::IsNearlyEqual(ComputedY0, ExpectedY0, 1e-4))
243 Вызывает UTEST_TRUE("Y-axis sine displacement computed as expected", FMath::IsNearlyEqual(ComputedY1, ExpectedY1, 1e-4))
244 Вызывает UTEST_TRUE("Y-axis sine displacement computed as expected", FMath::IsNearlyEqual(ComputedY2, ExpectedY2, 1e-4))
246 Возвращает true
```

<a id="sym-667758"></a>

## UDisplaceMeshTestDirectionalFilter::RunTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/Tests/DisplaceMeshTool_Tests.inl, строка 263 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (UDisplaceMeshTestDirectionalFilter,"MeshModeling.DisplaceMesh.Directional Filter",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool UDisplaceMeshTestDirectionalFilter::RunTest(const FString & Parameters)
```

AST · строки 263–313

```
265 Объявляет — using namespace DisplaceMeshToolTestsLocals;
269 Объявляет — TSharedPtr<FDynamicMesh3, ESPMode::ThreadSafe> InputMesh = CreateTestBoxMesh();
271 Объявляет — UE::Geometry::FMeshNormals InputMeshNormals(InputMesh.Get());
272 Вызывает InputMeshNormals.ComputeVertexNormals()
274 Объявляет — EDisplaceMeshToolDisplaceType DisplaceType = EDisplaceMeshToolDisplaceType::RandomNoise;
275 Объявляет — DisplaceMeshParameters Params;
276 Записывает в Params.DisplaceIntensity значение 100.0f
277 Записывает в Params.RandomSeed значение 100
278 Записывает в Params.bEnableFilter значение true
279 Записывает в Params.FilterDirection значение FVector{ 0.0f, 1.0f, 0.0f }
280 Записывает в Params.FilterWidth значение 0.2f
282 Объявляет — FDisplaceMeshOpFactory DisplaceOpFactory(InputMesh, Params, DisplaceType);
283 Объявляет — TUniquePtr<FDynamicMeshOperator> DisplaceOp = DisplaceOpFactory.MakeNewOperator();
286 Объявляет — FProgressCancel ProgressCancel;
287 Вызывает DisplaceOp->CalculateResult(&ProgressCancel)
290 Объявляет — TUniquePtr<FDynamicMesh3> FinalMesh = DisplaceOp->ExtractResult();
292 Вызывает UTEST_TRUE("Before and after mesh vertex counts match", InputMesh->VertexCount() == FinalMesh->VertexCount())
294 Перебор — for (auto VertexID : InputMesh->VertexIndicesItr())
296   Объявляет — double DistanceMoved = (InputMesh->GetVertex(VertexID) - FinalMesh->GetVertex(VertexID)).Length();
297   Объявляет — FVector3d VertexNormal = InputMeshNormals[VertexID];
298   Объявляет — double Dot = VertexNormal.Dot((FVector3d)Params.FilterDirection);
300   Если (Dot < -0.5)
303     Вызывает UTEST_TRUE("Vertex whose normal doesn't match the filter direction should not move", FMath::IsNearlyZero(DistanceMoved))
305   Иначе
305     Если (Dot > 0.5)
308       Вызывает UTEST_TRUE("Vertex whose normal matches the filter direction should move", DistanceMoved > 1e-4)
312 Возвращает true
```

<a id="sym-667759"></a>

## PolyEditActivityUtil::CreatePolyEditPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditActivityUtil.cpp, строка 16 · function

```
UPolyEditPreviewMesh * PolyEditActivityUtil::CreatePolyEditPreviewMesh(UInteractiveTool & Tool,const UPolyEditActivityContext & ActivityContext)
```

AST · строки 16–25

```
18 Объявляет — UPolyEditPreviewMesh* EditPreview = NewObject<UPolyEditPreviewMesh>(&Tool);
19 Вызывает EditPreview->CreateInWorld(Tool.GetWorld(), FTransform::Identity)
20 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(EditPreview, nullptr)
21 Вызывает UpdatePolyEditPreviewMaterials(Tool, ActivityContext, *EditPreview, EPreviewMaterialType::PreviewMaterial)
22 Вызывает EditPreview->EnableWireframe(true)
24 Возвращает EditPreview
```

<a id="sym-667760"></a>

## PolyEditActivityUtil::UpdatePolyEditPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditActivityUtil.cpp, строка 27 · function

```
void PolyEditActivityUtil::UpdatePolyEditPreviewMaterials(UInteractiveTool & Tool,const UPolyEditActivityContext & ActivityContext,UPolyEditPreviewMesh & EditPreview,EPreviewMaterialType MaterialType)
```

AST · строки 27–54

```
30 Если (MaterialType == EPreviewMaterialType::SourceMaterials)
32   Объявляет — TArray<UMaterialInterface*> Materials;
33   Вызывает ActivityContext.Preview->PreviewMesh->GetMaterials(Materials)
35   Вызывает EditPreview.ClearOverrideRenderMaterial()
36   Вызывает EditPreview.SetMaterials(Materials)
38 Иначе
38   Если (MaterialType == EPreviewMaterialType::PreviewMaterial)
40     Вызывает EditPreview.ClearOverrideRenderMaterial()
41     Вызывает EditPreview.SetMaterial( ToolSetupUtil::GetSelectionMaterial(FLinearColor(0.8f, 0.75f, 0.0f), Tool.GetToolManager()))
44   Иначе
44     Если (MaterialType == EPreviewMaterialType::UVMaterial)
46       Объявляет — UMaterial* CheckerMaterialBase = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/CheckerMaterial"));
47       Если (CheckerMaterialBase != nullptr)
49         Объявляет — UMaterialInstanceDynamic* CheckerMaterial = UMaterialInstanceDynamic::Create(CheckerMaterialBase, NULL);
50         Вызывает CheckerMaterial->SetScalarParameterValue("Density", 1)
51         Вызывает EditPreview.SetOverrideRenderMaterial(CheckerMaterial)
```

<a id="sym-667761"></a>

## FBevelOp::~FBevelOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 24 · function

```
FBevelOp::~FBevelOp()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-667762"></a>

## FBevelOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 37 · function

```
void FBevelOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в ResultTransform значение Transform
```

<a id="sym-667763"></a>

## FBevelOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 43 · function

```
void FBevelOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 43–82

```
45 Если (FMath::Abs(BevelDistance) < KINDA_SMALL_NUMBER || (Progress && Progress->Cancelled()))
47   Завершает вызов без значения
49 Вызывает ResultMesh->Copy(*OriginalMesh, true, true, true, true)
51 Объявляет — UE::Geometry::FMeshBevel Bevel;
52 Записывает в Bevel.InsetDistance значение BevelDistance
53 Записывает в Bevel.MaterialIDMode значение FMeshBevel::EMaterialIDMode::InferMaterialID
54 Записывает в Bevel.MaterialIDMode значение (bInferMaterialID) ? FMeshBevel::EMaterialIDMode::InferMaterialID_ConstantIfAmbiguous : FMeshBevel::EMaterialIDMode::ConstantMaterialID
55 Записывает в Bevel.SetConstantMaterialID значение SetMaterialID
56 Записывает в Bevel.NumSubdivisions значение Subdivisions
57 Записывает в Bevel.RoundWeight значение RoundWeight
58 Объявляет — bool bBevelSetupValid = false;
59 Если (BevelGroupEdges.Num() > 0)
61   Вызывает Bevel.InitializeFromGroupTopologyEdges(*ResultMesh, *MeshTopology, BevelGroupEdges)
62   Записывает в bBevelSetupValid значение true
64 Иначе
64   Если (BevelGroupFaces.Num() > 0)
66     Записывает в bBevelSetupValid значение Bevel.InitializeFromGroupTopologyFaces(*ResultMesh, *MeshTopology, BevelGroupFaces)
68   Иначе
70     Вызывает Bevel.InitializeFromGroupTopology(*ResultMesh, *MeshTopology)
71     Записывает в bBevelSetupValid значение true
73 Если (bBevelSetupValid)
75   Вызывает Bevel.Apply(*ResultMesh, nullptr)
76   Вызывает SetResultInfo(FGeometryResult())
78 Иначе
80   Вызывает SetResultInfo(FGeometryResult::Failed())
```

<a id="sym-667764"></a>

## UPolyEditBevelEdgeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 87 · function

```
TUniquePtr<FDynamicMeshOperator> UPolyEditBevelEdgeActivity::MakeNewOperator()
```

AST · строки 87–123

```
90 Объявляет — TUniquePtr<FBevelOp> Op = MakeUnique<FBevelOp>();
91 Записывает в Op->OriginalMesh значение ActivityContext->CurrentMesh
92 Записывает в Op->MeshTopology значение ActivityContext->CurrentTopology
93 Записывает в Op->BevelDistance значение BevelProperties->BevelDistance
94 Записывает в Op->Subdivisions значение BevelProperties->Subdivisions
95 Записывает в Op->RoundWeight значение BevelProperties->RoundWeight
96 Записывает в Op->bInferMaterialID значение BevelProperties->bInferMaterialID
97 Записывает в Op->SetMaterialID значение BevelProperties->SetMaterialID
100 Если (ActiveSelection.SelectedEdgeIDs.Num() > 0)
102   Перебор — for (int32 eid : ActiveSelection.SelectedEdgeIDs)
104     Вызывает Op->BevelGroupEdges.Add(eid)
107 Иначе
107   Если (ActiveSelection.SelectedGroupIDs.Num() > 0)
109     Перебор — for (int32 gid : ActiveSelection.SelectedGroupIDs)
111       Вызывает Op->BevelGroupFaces.Add(gid)
114   Иначе
116     Вызывает UE_LOGF(LogGeometry, Warning, "UPolyEditBevelEdgeActivity::MakeNewOperator : empty selection")
119 Объявляет — FTransform3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
120 Вызывает Op->SetResultTransform(WorldTransform)
122 Возвращает Op
```

<a id="sym-667765"></a>

## UPolyEditBevelEdgeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 125 · function

```
void UPolyEditBevelEdgeActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 125–160

```
127 Вызывает Super::Setup(ParentToolIn)
129 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
131 Записывает в BevelProperties значение NewObject<UPolyEditBevelEdgeProperties>()
132 Вызывает BevelProperties->RestoreProperties(ParentTool.Get())
133 Вызывает AddToolPropertySource(BevelProperties)
134 Вызывает SetToolPropertySourceEnabled(BevelProperties, false)
135 Вызывает BevelProperties->WatchProperty(BevelProperties->BevelDistance, [this](float) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
140 Вызывает BevelProperties->WatchProperty(BevelProperties->Subdivisions, [this](int) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
145 Вызывает BevelProperties->WatchProperty(BevelProperties->RoundWeight, [this](float) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
150 Вызывает BevelProperties->WatchProperty(BevelProperties->bInferMaterialID, [this](bool) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
155 Вызывает BevelProperties->WatchProperty(BevelProperties->SetMaterialID, [this](int) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
```

<a id="sym-667766"></a>

## UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 135 · function

```
UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10102(float)
```

Лямбда AST · строки 135–139

```
135 Захват лямбды — [this]
136 Если (bIsRunning)
137   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667767"></a>

## UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 140 · function

```
UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10202(int)
```

Лямбда AST · строки 140–144

```
140 Захват лямбды — [this]
141 Если (bIsRunning)
142   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667768"></a>

## UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 145 · function

```
UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10302(float)
```

Лямбда AST · строки 145–149

```
145 Захват лямбды — [this]
146 Если (bIsRunning)
147   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667769"></a>

## UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 150 · function

```
UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10402(bool)
```

Лямбда AST · строки 150–154

```
150 Захват лямбды — [this]
151 Если (bIsRunning)
152   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667770"></a>

## UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 155 · function

```
UPolyEditBevelEdgeActivity::Setup::__anon0fec9db10502(int)
```

Лямбда AST · строки 155–159

```
155 Захват лямбды — [this]
156 Если (bIsRunning)
157   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667771"></a>

## UPolyEditBevelEdgeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 162 · function

```
void UPolyEditBevelEdgeActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 162–174

```
164 Если (bIsRunning)
166   Вызывает End(ShutdownType)
169 Вызывает BevelProperties->SaveProperties(ParentTool.Get())
171 Записывает в BevelProperties значение nullptr
172 Записывает в ParentTool значение nullptr
173 Записывает в ActivityContext значение nullptr
```

<a id="sym-667772"></a>

## UPolyEditBevelEdgeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 176 · function

```
bool UPolyEditBevelEdgeActivity::CanStart() const
```

AST · строки 176–212

```
178 Если (ActivityContext)
180   Объявляет — const FGroupTopologySelection& Selection = ActivityContext->SelectionMechanic->GetActiveSelection();
182   Перебор — for (int32 GroupEdge : Selection.SelectedEdgeIDs)
185     Если (ActivityContext->CurrentTopology->Edges[GroupEdge].Groups.B != IndexConstants::InvalidID)
187       Возвращает true
190   Перебор — for (int32 GroupID : Selection.SelectedGroupIDs)
192     Объявляет — const FGroupTopology::FGroup* Group = ActivityContext->CurrentTopology->FindGroupByID(GroupID);
193     Если (Group)
195       Перебор — for (const FGroupTopology::FGroupBoundary& Boundary : Group->Boundaries)
197         Перебор — for (int32 GroupEdgeID : Boundary.GroupEdges)
199           Объявляет — const FGroupTopology::FGroupEdge& GroupEdge = ActivityContext->CurrentTopology->Edges[GroupEdgeID];
200           Объявляет — int32 OtherGroupID = GroupEdge.OtherGroupID(GroupID);
202           Если (OtherGroupID != IndexConstants::InvalidID && !Selection.SelectedGroupIDs.Contains(OtherGroupID))
204             Возвращает true
211 Возвращает false
```

<a id="sym-667773"></a>

## UPolyEditBevelEdgeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 214 · function

```
EToolActivityStartResult UPolyEditBevelEdgeActivity::Start()
```

AST · строки 214–247

```
216 Если (!CanStart())
218   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnBevelFailedMesssage", "Cannot Bevel with current selection: Make sure your selection includes (or borders) non-boundary edges."), EToolMessageLevel::UserWarning)
219   Возвращает EToolActivityStartResult::FailedStart
223 Вызывает ActivityContext->Preview->ChangeOpFactory(this)
224 Вызывает ActivityContext->Preview->OnOpCompleted.AddWeakLambda(this, [this](const UE::Geometry::FDynamicMeshOperator* UncastOp) { const FBevelOp* Op = static_cast<const FBevelOp*>(UncastOp); FGeometryResult Result = Op->GetResultInfo(); // If bevel failed, print a message and kill the activity // Warning: if FBevelOp is modified to allow failure based on the bevel parameters, this could incorrectly terminate the operation, and will require more complex handling if (Result.HasFailed()) { ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnBevelFailedMessage", "Bevel failed for current selection"), EToolMessageLevel::UserWarning); EndInternal(); Cast<IToolActivityHost>(ParentTool)->NotifyActivitySelfEnded(this); } })
239 Вызывает SetToolPropertySourceEnabled(BevelProperties, true)
241 Вызывает BeginBevel()
243 Записывает в bIsRunning значение true
245 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginBevelActivity", "Begin Bevel"))
246 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667774"></a>

## UPolyEditBevelEdgeActivity::Start::__anon0fec9db10602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 225 · function

```
UPolyEditBevelEdgeActivity::Start::__anon0fec9db10602(const UE::Geometry::FDynamicMeshOperator* UncastOp)
```

Лямбда AST · строки 225–237

```
225 Захват лямбды — [this]
226 Объявляет — const FBevelOp* Op = static_cast<const FBevelOp*>(UncastOp);
227 Объявляет — FGeometryResult Result = Op->GetResultInfo();
231 Если (Result.HasFailed())
233   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnBevelFailedMessage", "Bevel failed for current selection"), EToolMessageLevel::UserWarning)
234   Вызывает EndInternal()
235   Вызывает Cast<IToolActivityHost>(ParentTool)->NotifyActivitySelfEnded(this)
```

<a id="sym-667775"></a>

## UPolyEditBevelEdgeActivity::BeginBevel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 249 · function

```
void UPolyEditBevelEdgeActivity::BeginBevel()
```

AST · строки 249–258

```
251 Записывает в ActiveSelection значение ActivityContext->SelectionMechanic->GetActiveSelection()
254 Вызывает ActivityContext->SelectionMechanic->SetSelection(FGroupTopologySelection(), false)
257 Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667776"></a>

## UPolyEditBevelEdgeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 260 · function

```
bool UPolyEditBevelEdgeActivity::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 260–263

```
262 Возвращает true
```

<a id="sym-667777"></a>

## UPolyEditBevelEdgeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 265 · function

```
EToolActivityEndResult UPolyEditBevelEdgeActivity::End(EToolShutdownType ShutdownType)
```

AST · строки 265–293

```
267 Если (!ensure(bIsRunning))
269   Вызывает EndInternal()
270   Возвращает EToolActivityEndResult::ErrorDuringEnd
273 Если (ShutdownType == EToolShutdownType::Cancel)
275   Вызывает EndInternal()
278   Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
280   Возвращает EToolActivityEndResult::Cancelled
282 Иначе
285   Вызывает ActivityContext->Preview->CancelCompute()
288   Вызывает ApplyBevel()
290   Вызывает EndInternal()
291   Возвращает EToolActivityEndResult::Completed
```

<a id="sym-667778"></a>

## UPolyEditBevelEdgeActivity::EndInternal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 296 · function

```
void UPolyEditBevelEdgeActivity::EndInternal()
```

AST · строки 296–308

```
298 Если (ActivityContext->SelectionMechanic->GetActiveSelection() != ActiveSelection)
301   Вызывает ActivityContext->SelectionMechanic->SetSelection(ActiveSelection, false)
304 Вызывает ActivityContext->Preview->ClearOpFactory()
305 Вызывает ActivityContext->Preview->OnOpCompleted.RemoveAll(this)
306 Вызывает SetToolPropertySourceEnabled(BevelProperties, false)
307 Записывает в bIsRunning значение false
```

<a id="sym-667779"></a>

## UPolyEditBevelEdgeActivity::ApplyBevel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 310 · function

```
void UPolyEditBevelEdgeActivity::ApplyBevel()
```

AST · строки 310–354

```
312 Объявляет — const FDynamicMesh3* ResultMesh = ActivityContext->Preview->PreviewMesh->GetMesh();
314 Если (ResultMesh->TriangleCount() == 0)
316   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnBevelEmptyMeshMessage", "Bevel created empty mesh, ignoring"), EToolMessageLevel::UserWarning)
318   Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
319   Завершает вызов без значения
323 Объявляет — FDynamicMeshChangeTracker ChangeTracker(ActivityContext->CurrentMesh.Get());
324 Вызывает ChangeTracker.BeginChange()
328 Объявляет — TArray<int32> AllTids;
329 Перебор — for (int32 Tid : ActivityContext->CurrentMesh->TriangleIndicesItr())
331   Вызывает AllTids.Add(Tid)
333 Вызывает ChangeTracker.SaveTriangles(AllTids, true /*bSaveVertices*/)
336 Вызывает ActivityContext->CurrentMesh->Copy(*ResultMesh, true, true, true, true)
339 Объявляет — FGroupTopologySelection NewSelection;
344 Если (ActivityContext->SelectionMechanic->GetActiveSelection() != ActiveSelection)
346   Вызывает ActivityContext->SelectionMechanic->SetSelection(ActiveSelection, false)
350 Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshBevelChange", "Bevel"), ChangeTracker.EndChange(), NewSelection)
353 Записывает в ActiveSelection значение NewSelection
```

<a id="sym-667780"></a>

## UPolyEditBevelEdgeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 357 · function

```
void UPolyEditBevelEdgeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 357–359

```
358 Пустое тело функции.
```

<a id="sym-667781"></a>

## UPolyEditBevelEdgeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.cpp, строка 361 · function

```
void UPolyEditBevelEdgeActivity::Tick(float DeltaTime)
```

AST · строки 361–363

```
362 Пустое тело функции.
```

<a id="sym-667782"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 20 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-667783"></a>

## UPolyEditBevelEdgeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 65 · prototype

```
UE_API void UPolyEditBevelEdgeActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667765)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-667784"></a>

## UPolyEditBevelEdgeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 66 · prototype

```
UE_API void UPolyEditBevelEdgeActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667771)

<a id="sym-667785"></a>

## UPolyEditBevelEdgeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 67 · prototype

```
UE_API bool UPolyEditBevelEdgeActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667772)

<a id="sym-667786"></a>

## UPolyEditBevelEdgeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 68 · prototype

```
UE_API EToolActivityStartResult UPolyEditBevelEdgeActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667773)

<a id="sym-667787"></a>

## UPolyEditBevelEdgeActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 69 · function

```
bool UPolyEditBevelEdgeActivity::IsRunning() const
```

AST · строки 69–69

```
69 Возвращает bIsRunning
```

<a id="sym-667788"></a>

## UPolyEditBevelEdgeActivity::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 70 · function

```
bool UPolyEditBevelEdgeActivity::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-667789"></a>

## UPolyEditBevelEdgeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 71 · prototype

```
UE_API bool UPolyEditBevelEdgeActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667776)

<a id="sym-667790"></a>

## UPolyEditBevelEdgeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 72 · prototype

```
UE_API EToolActivityEndResult UPolyEditBevelEdgeActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667777)

<a id="sym-667791"></a>

## UPolyEditBevelEdgeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 73 · prototype

```
UE_API void UPolyEditBevelEdgeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667780)

<a id="sym-667792"></a>

## UPolyEditBevelEdgeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 74 · prototype

```
UE_API void UPolyEditBevelEdgeActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667781)

<a id="sym-667793"></a>

## UPolyEditBevelEdgeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 77 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPolyEditBevelEdgeActivity::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-667794"></a>

## UPolyEditBevelEdgeActivity::BeginBevel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 84 · prototype

```
UE_API void UPolyEditBevelEdgeActivity::BeginBevel()
```

[Разбор связанной реализации](symbols-0668.md#sym-667775)

<a id="sym-667795"></a>

## UPolyEditBevelEdgeActivity::ApplyBevel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 85 · prototype

```
UE_API void UPolyEditBevelEdgeActivity::ApplyBevel()
```

[Разбор связанной реализации](symbols-0668.md#sym-667779)

<a id="sym-667796"></a>

## UPolyEditBevelEdgeActivity::EndInternal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditBevelEdgeActivity.h, строка 86 · prototype

```
UE_API void UPolyEditBevelEdgeActivity::EndInternal()
```

[Разбор связанной реализации](symbols-0668.md#sym-667778)

<a id="sym-667797"></a>

## UPolyEditCutFacesActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 26 · function

```
void UPolyEditCutFacesActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 26–44

```
28 Вызывает Super::Setup(ParentToolIn)
30 Записывает в CutProperties значение NewObject<UPolyEditCutProperties>()
31 Вызывает CutProperties->RestoreProperties(ParentToolIn)
32 Вызывает AddToolPropertySource(CutProperties)
33 Вызывает SetToolPropertySourceEnabled(CutProperties, false)
36 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
37 Вызывает ClickBehavior->Initialize(this)
38 Вызывает ParentTool->AddInputBehavior(ClickBehavior)
39 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
40 Вызывает HoverBehavior->Initialize(this)
41 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
43 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
```

<a id="sym-667798"></a>

## UPolyEditCutFacesActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 46 · function

```
void UPolyEditCutFacesActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 46–54

```
48 Вызывает Clear()
49 Вызывает CutProperties->SaveProperties(ParentTool.Get())
51 Записывает в CutProperties значение nullptr
52 Записывает в ParentTool значение nullptr
53 Записывает в ActivityContext значение nullptr
```

<a id="sym-667799"></a>

## UPolyEditCutFacesActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 56 · function

```
bool UPolyEditCutFacesActivity::CanStart() const
```

AST · строки 56–64

```
58 Если (!ActivityContext)
60   Возвращает false
62 Объявляет — const FGroupTopologySelection& Selection = ActivityContext->SelectionMechanic->GetActiveSelection();
63 Возвращает !Selection.SelectedGroupIDs.IsEmpty()
```

<a id="sym-667800"></a>

## UPolyEditCutFacesActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 66 · function

```
EToolActivityStartResult UPolyEditCutFacesActivity::Start()
```

AST · строки 66–83

```
68 Если (!CanStart())
70   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnCutFacesFailedMessage", "Cannot cut without face selection."), EToolMessageLevel::UserWarning)
73   Возвращает EToolActivityStartResult::FailedStart
76 Вызывает Clear()
77 Вызывает BeginCutFaces()
78 Записывает в bIsRunning значение true
80 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginCutFacesActivity", "Begin Cut Faces"))
82 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667801"></a>

## UPolyEditCutFacesActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 85 · function

```
bool UPolyEditCutFacesActivity::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-667802"></a>

## UPolyEditCutFacesActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 90 · function

```
EToolActivityEndResult UPolyEditCutFacesActivity::End(EToolShutdownType)
```

AST · строки 90–97

```
92 Вызывает Clear()
93 Объявляет — EToolActivityEndResult ToReturn = bIsRunning ? EToolActivityEndResult::Cancelled : EToolActivityEndResult::ErrorDuringEnd;
95 Записывает в bIsRunning значение false
96 Возвращает ToReturn
```

<a id="sym-667803"></a>

## UPolyEditCutFacesActivity::BeginCutFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 99 · function

```
void UPolyEditCutFacesActivity::BeginCutFaces()
```

AST · строки 99–127

```
101 Объявляет — const FGroupTopologySelection& ActiveSelection = ActivityContext->SelectionMechanic->GetActiveSelection();
102 Объявляет — TArray<int32> ActiveTriangleSelection;
103 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
105 Объявляет — FTransform3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
107 Записывает в EditPreview значение PolyEditActivityUtil::CreatePolyEditPreviewMesh(*ParentTool, *ActivityContext)
108 Объявляет — FTransform3d WorldTranslation, WorldRotateScale;
109 Вызывает EditPreview->ApplyTranslationToPreview(WorldTransform, WorldTranslation, WorldRotateScale)
110 Вызывает EditPreview->InitializeStaticType(ActivityContext->CurrentMesh.Get(), ActiveTriangleSelection, &WorldRotateScale)
112 Объявляет — FDynamicMesh3 StaticHitTargetMesh;
113 Вызывает EditPreview->MakeInsetTypeTargetMesh(StaticHitTargetMesh)
115 Записывает в SurfacePathMechanic значение NewObject<UCollectSurfacePathMechanic>(this)
116 Вызывает SurfacePathMechanic->Setup(ParentTool.Get())
117 Вызывает SurfacePathMechanic->InitializeMeshSurface(MoveTemp(StaticHitTargetMesh))
118 Вызывает SurfacePathMechanic->SetFixedNumPointsMode(2)
119 Записывает в SurfacePathMechanic->bSnapToTargetMeshVertices значение true
120 Объявляет — double SnapTol = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD();
121 Записывает в SurfacePathMechanic->SpatialSnapPointsFunc значение [this, SnapTol](FVector3d Position1, FVector3d Position2) { return CutProperties->bSnapToVertices && ToolSceneQueriesUtil::PointSnapQuery(this->CameraState, Position1, Position2, SnapTol); }
126 Вызывает SetToolPropertySourceEnabled(CutProperties, true)
```

<a id="sym-667804"></a>

## UPolyEditCutFacesActivity::BeginCutFaces::__anon1536bfbc0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 122 · function

```
UPolyEditCutFacesActivity::BeginCutFaces::__anon1536bfbc0102(FVector3d Position1, FVector3d Position2)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this, SnapTol]
123 Возвращает CutProperties->bSnapToVertices && ToolSceneQueriesUtil::PointSnapQuery(this->CameraState, Position1, Position2, SnapTol)
```

<a id="sym-667805"></a>

## UPolyEditCutFacesActivity::ApplyCutFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 129 · function

```
void UPolyEditCutFacesActivity::ApplyCutFaces()
```

AST · строки 129–202

```
131 Вызывает check(SurfacePathMechanic != nullptr && EditPreview != nullptr)
133 Объявляет — const FGroupTopologySelection& ActiveSelection = ActivityContext->SelectionMechanic->GetActiveSelection();
134 Объявляет — TArray<int32> ActiveTriangleSelection;
135 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
138 Объявляет — FFrame3d Point0(SurfacePathMechanic->HitPath[0]), Point1(SurfacePathMechanic->HitPath[1]);
139 Объявляет — FVector3d PlaneNormal;
140 Если (CutProperties->Orientation == EPolyEditCutPlaneOrientation::ViewDirection)
142   Объявляет — FVector3d Direction0 = UE::Geometry::Normalized(Point0.Origin - (FVector3d)CameraState.Position);
143   Объявляет — FVector3d Direction1 = UE::Geometry::Normalized(Point1.Origin - (FVector3d)CameraState.Position);
144   Записывает в PlaneNormal значение Direction1.Cross(Direction0)
146 Иначе
148   Объявляет — FVector3d LineDirection = UE::Geometry::Normalized(Point1.Origin - Point0.Origin);
149   Объявляет — FVector3d UpVector = UE::Geometry::Normalized(Point0.Z() + Point1.Z());
150   Записывает в PlaneNormal значение LineDirection.Cross(UpVector)
152 Объявляет — FVector3d PlaneOrigin = 0.5 * (Point0.Origin + Point1.Origin);
154 Объявляет — FTransformSRT3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
155 Записывает в PlaneOrigin значение WorldTransform.InverseTransformPosition(PlaneOrigin)
156 Записывает в PlaneNormal значение WorldTransform.InverseTransformNormal(PlaneNormal)
157 Вызывает UE::Geometry::Normalize(PlaneNormal)
160 Объявляет — FDynamicMeshChangeTracker ChangeTracker(ActivityContext->CurrentMesh.Get());
161 Вызывает ChangeTracker.BeginChange()
162 Объявляет — TArray<int32> VertexSelection;
163 Вызывает UE::Geometry::TriangleToVertexIDs(ActivityContext->CurrentMesh.Get(), ActiveTriangleSelection, VertexSelection)
164 Вызывает ChangeTracker.SaveVertexOneRingTriangles(VertexSelection, true)
167 Объявляет — FGroupTopologySelection OutputSelection;
168 Объявляет — FMeshPlaneCut Cut(ActivityContext->CurrentMesh.Get(), PlaneOrigin, PlaneNormal);
169 Записывает в Cut.bSimplifyAlongNewEdges значение !ActivityContext->bTriangleMode
170 Записывает в Cut.SimplifySettings.bPreserveVertexNormals значение false
171 Объявляет — FMeshEdgeSelection Edges(ActivityContext->CurrentMesh.Get());
172 Вызывает Edges.SelectTriangleEdges(ActiveTriangleSelection)
173 Записывает в Cut.EdgeFilterFunc значение [&](int EdgeID) { return Edges.IsSelected(EdgeID); }
174 Объявляет — TSet<int32> TriangleSelectionSet;
175 Если (ActivityContext->bTriangleMode)
177   Вызывает TriangleSelectionSet.Append(ActiveTriangleSelection)
179 Если (Cut.SplitEdgesOnly(true, ActivityContext->bTriangleMode ? &TriangleSelectionSet : nullptr))
181   Если (!ActivityContext->bTriangleMode)
183     Перебор — for (FMeshPlaneCut::FCutResultRegion& Region : Cut.ResultRegions)
185       Вызывает OutputSelection.SelectedGroupIDs.Add(Region.GroupID)
188   Иначе
190     Вызывает OutputSelection.SelectedGroupIDs.Append(TriangleSelectionSet)
195 Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshCutFacesChange", "Cut Faces"), ChangeTracker.EndChange(), OutputSelection)
199 Вызывает Clear()
200 Записывает в bIsRunning значение false
201 Вызывает Cast<IToolActivityHost>(ParentTool)->NotifyActivitySelfEnded(this)
```

<a id="sym-667806"></a>

## UPolyEditCutFacesActivity::ApplyCutFaces::__anon1536bfbc0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 173 · function

```
UPolyEditCutFacesActivity::ApplyCutFaces::__anon1536bfbc0202(int EdgeID)
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [&]
173 Возвращает Edges.IsSelected(EdgeID)
```

<a id="sym-667807"></a>

## UPolyEditCutFacesActivity::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 204 · function

```
void UPolyEditCutFacesActivity::Clear()
```

AST · строки 204–214

```
206 Если (EditPreview != nullptr)
208   Вызывает EditPreview->Disconnect()
209   Записывает в EditPreview значение nullptr
212 Записывает в SurfacePathMechanic значение nullptr
213 Вызывает SetToolPropertySourceEnabled(CutProperties, false)
```

<a id="sym-667808"></a>

## UPolyEditCutFacesActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 216 · function

```
void UPolyEditCutFacesActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 216–224

```
218 Вызывает ParentTool->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
220 Если (SurfacePathMechanic != nullptr)
222   Вызывает SurfacePathMechanic->Render(RenderAPI)
```

<a id="sym-667809"></a>

## UPolyEditCutFacesActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 226 · function

```
void UPolyEditCutFacesActivity::Tick(float DeltaTime)
```

AST · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-667810"></a>

## UPolyEditCutFacesActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 230 · function

```
FInputRayHit UPolyEditCutFacesActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 230–235

```
232 Объявляет — FInputRayHit OutHit;
233 Записывает в OutHit.bHit значение bIsRunning
234 Возвращает OutHit
```

<a id="sym-667811"></a>

## UPolyEditCutFacesActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 237 · function

```
void UPolyEditCutFacesActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 237–252

```
239 Если (bIsRunning && SurfacePathMechanic->TryAddPointFromRay((FRay3d)ClickPos.WorldRay))
241   Если (SurfacePathMechanic->IsDone())
243     Операция — ++ActivityStamp
244     Вызывает ApplyCutFaces()
246   Иначе
248     Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FPolyEditCutFacesActivityFirstPointChange>(ActivityStamp), LOCTEXT("CutLineStart", "Cut Line Start"))
```

<a id="sym-667812"></a>

## UPolyEditCutFacesActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 254 · function

```
FInputRayHit UPolyEditCutFacesActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 254–259

```
256 Объявляет — FInputRayHit OutHit;
257 Записывает в OutHit.bHit значение bIsRunning
258 Возвращает OutHit
```

<a id="sym-667813"></a>

## UPolyEditCutFacesActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 261 · function

```
bool UPolyEditCutFacesActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 261–265

```
263 Вызывает SurfacePathMechanic->UpdatePreviewPoint((FRay3d)DevicePos.WorldRay)
264 Возвращает bIsRunning
```

<a id="sym-667814"></a>

## FPolyEditCutFacesActivityFirstPointChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditCutFacesActivity.cpp, строка 267 · function

```
void FPolyEditCutFacesActivityFirstPointChange::Revert(UObject * Object)
```

AST · строки 267–275

```
269 Объявляет — UPolyEditCutFacesActivity* Activity = Cast<UPolyEditCutFacesActivity>(Object);
270 Если (ensure(Activity->SurfacePathMechanic))
272   Вызывает Activity->SurfacePathMechanic->PopLastPoint()
274 Записывает в bHaveDoneUndo значение true
```

<a id="sym-667815"></a>

## PolyEditExtrudeActivityLocals::CreatePatchMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 30 · function

```
TSharedPtr<FDynamicMesh3> PolyEditExtrudeActivityLocals::CreatePatchMesh(const FDynamicMesh3 * SourceMesh,TArray<int32> Triangles)
```

AST · строки 30–35

```
32 Объявляет — FDynamicSubmesh3 Submesh(SourceMesh, Triangles, (int32)(EMeshComponents::FaceGroups) | (int32)(EMeshComponents::VertexNormals), true);
34 Возвращает MakeShared<FDynamicMesh3>(MoveTemp(Submesh.GetSubmesh()))
```

<a id="sym-667816"></a>

## PolyEditExtrudeActivityLocals::ToOpDirectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 38 · function

```
FExtrudeOp::EDirectionMode PolyEditExtrudeActivityLocals::ToOpDirectionMode(EnumType Value)
```

AST · строки 38–41

```
40 Возвращает static_cast<FExtrudeOp::EDirectionMode>(static_cast<int>(Value))
```

<a id="sym-667817"></a>

## PolyEditExtrudeActivityLocals::GetDistanceMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 43 · function

```
EPolyEditExtrudeDistanceMode PolyEditExtrudeActivityLocals::GetDistanceMode(UPolyEditExtrudeActivity & Activity,UPolyEditExtrudeActivity::EPropertySetToUse PropertySetToUse)
```

AST · строки 43–57

```
45 Выбор ветви — switch (PropertySetToUse)
47   Ветка UPolyEditExtrudeActivity::EPropertySetToUse::Extrude
48     Возвращает Activity.ExtrudeProperties->DistanceMode
49   Ветка UPolyEditExtrudeActivity::EPropertySetToUse::Offset
50     Возвращает Activity.OffsetProperties->DistanceMode
51   Ветка UPolyEditExtrudeActivity::EPropertySetToUse::PushPull
52     Возвращает Activity.PushPullProperties->DistanceMode
55 Вызывает ensure(false)
56 Возвращает Activity.ExtrudeProperties->DistanceMode
```

<a id="sym-667818"></a>

## PolyEditExtrudeActivityLocals::GetFixedDistance

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 59 · function

```
double PolyEditExtrudeActivityLocals::GetFixedDistance(UPolyEditExtrudeActivity & Activity,UPolyEditExtrudeActivity::EPropertySetToUse PropertySetToUse)
```

AST · строки 59–73

```
61 Выбор ветви — switch (PropertySetToUse)
63   Ветка UPolyEditExtrudeActivity::EPropertySetToUse::Extrude
64     Возвращает Activity.ExtrudeProperties->Distance
65   Ветка UPolyEditExtrudeActivity::EPropertySetToUse::Offset
66     Возвращает Activity.OffsetProperties->Distance
67   Ветка UPolyEditExtrudeActivity::EPropertySetToUse::PushPull
68     Возвращает Activity.PushPullProperties->Distance
71 Вызывает ensure(false)
72 Возвращает Activity.ExtrudeProperties->Distance
```

<a id="sym-667819"></a>

## UPolyEditExtrudeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 76 · function

```
TUniquePtr<FDynamicMeshOperator> UPolyEditExtrudeActivity::MakeNewOperator()
```

AST · строки 76–122

```
78 Объявляет — using namespace PolyEditExtrudeActivityLocals;
80 Объявляет — TUniquePtr<FExtrudeOp> Op = MakeUnique<FExtrudeOp>();
81 Записывает в Op->OriginalMesh значение ActivityContext->CurrentMesh
82 Записывает в Op->ExtrudeMode значение ExtrudeMode
84 Выбор ветви — switch (PropertySetToUse)
86   Ветка EPropertySetToUse::Extrude
87     Записывает в Op->DirectionMode значение ToOpDirectionMode(ExtrudeProperties->DirectionMode)
88     Записывает в Op->bShellsToSolids значение ExtrudeProperties->bShellsToSolids
89     Записывает в Op->bUseColinearityForSettingBorderGroups значение ExtrudeProperties->bUseColinearityForSettingBorderGroups
90     Записывает в Op->MaxScaleForAdjustingTriNormalsOffset значение ExtrudeProperties->MaxDistanceScaleFactor
91     Выходит из ближайшего цикла или switch — break;
92   Ветка EPropertySetToUse::Offset
93     Записывает в Op->DirectionMode значение ToOpDirectionMode(OffsetProperties->DirectionMode)
94     Записывает в Op->bShellsToSolids значение OffsetProperties->bShellsToSolids
95     Записывает в Op->bUseColinearityForSettingBorderGroups значение OffsetProperties->bUseColinearityForSettingBorderGroups
96     Записывает в Op->MaxScaleForAdjustingTriNormalsOffset значение OffsetProperties->MaxDistanceScaleFactor
97     Выходит из ближайшего цикла или switch — break;
98   Ветка EPropertySetToUse::PushPull
99     Записывает в Op->DirectionMode значение ToOpDirectionMode(PushPullProperties->DirectionMode)
100     Записывает в Op->bShellsToSolids значение PushPullProperties->bShellsToSolids
101     Записывает в Op->bUseColinearityForSettingBorderGroups значение PushPullProperties->bUseColinearityForSettingBorderGroups
102     Записывает в Op->MaxScaleForAdjustingTriNormalsOffset значение PushPullProperties->MaxDistanceScaleFactor
103     Выходит из ближайшего цикла или switch — break;
106 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, Op->TriangleSelection)
108 Записывает в Op->ExtrudeDistance значение GetDistanceMode(*this, PropertySetToUse) == EPolyEditExtrudeDistanceMode::Fixed ? GetFixedDistance(*this, PropertySetToUse) : ExtrudeHeightMechanic->CurrentHeight
114 Записывает в Op->UVScaleFactor значение Op->ExtrudeMode == FExtrudeOp::EExtrudeMode::MoveAndStitch ? UVScaleFactor : 1.0
116 Объявляет — FTransform3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
117 Вызывает Op->SetResultTransform(WorldTransform)
119 Записывает в Op->MeshSpaceExtrudeDirection значение WorldTransform.InverseTransformVector(GetExtrudeDirection())
121 Возвращает Op
```

<a id="sym-667820"></a>

## UPolyEditExtrudeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 124 · function

```
void UPolyEditExtrudeActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 124–269

```
126 Вызывает Super::Setup(ParentToolIn)
128 Записывает в ExtrudeProperties значение NewObject<UPolyEditExtrudeProperties>()
129 Вызывает ExtrudeProperties->RestoreProperties(ParentTool.Get())
130 Вызывает AddToolPropertySource(ExtrudeProperties)
131 Вызывает SetToolPropertySourceEnabled(ExtrudeProperties, false)
132 Вызывает ExtrudeProperties->WatchProperty(ExtrudeProperties->Direction, [this](EPolyEditExtrudeDirection) { if (bIsRunning && ExtrudeProperties->DirectionMode == EPolyEditExtrudeModeOptions::SingleDirection) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
140 Вызывает ExtrudeProperties->WatchProperty(ExtrudeProperties->MeasureDirection, [this](EPolyEditExtrudeDirection) { if (bIsRunning && ExtrudeProperties->DirectionMode != EPolyEditExtrudeModeOptions::SingleDirection) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
148 Вызывает ExtrudeProperties->WatchProperty(ExtrudeProperties->DirectionMode, [this](EPolyEditExtrudeModeOptions) { if (bIsRunning) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
156 Вызывает ExtrudeProperties->WatchProperty(ExtrudeProperties->DistanceMode, [this](EPolyEditExtrudeDistanceMode) { if (bIsRunning) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
164 Вызывает ExtrudeProperties->WatchProperty(ExtrudeProperties->Distance, [this](double) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
171 Вызывает ExtrudeProperties->WatchProperty(ExtrudeProperties->bShellsToSolids, [this](bool) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
180 Записывает в OffsetProperties значение NewObject<UPolyEditOffsetProperties>()
181 Вызывает OffsetProperties->RestoreProperties(ParentTool.Get())
182 Вызывает AddToolPropertySource(OffsetProperties)
183 Вызывает SetToolPropertySourceEnabled(OffsetProperties, false)
184 Вызывает OffsetProperties->WatchProperty(OffsetProperties->MeasureDirection, [this](EPolyEditExtrudeDirection) { if (bIsRunning) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
192 Вызывает OffsetProperties->WatchProperty(OffsetProperties->DirectionMode, [this](EPolyEditOffsetModeOptions) { if (bIsRunning) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
200 Вызывает OffsetProperties->WatchProperty(OffsetProperties->DistanceMode, [this](EPolyEditExtrudeDistanceMode) { if (bIsRunning) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
208 Вызывает OffsetProperties->WatchProperty(OffsetProperties->Distance, [this](double) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
216 Записывает в PushPullProperties значение NewObject<UPolyEditPushPullProperties>()
217 Вызывает PushPullProperties->RestoreProperties(ParentTool.Get())
218 Вызывает AddToolPropertySource(PushPullProperties)
219 Вызывает SetToolPropertySourceEnabled(PushPullProperties, false)
220 Вызывает PushPullProperties->WatchProperty(PushPullProperties->MeasureDirection, [this](EPolyEditExtrudeDirection) { if (bIsRunning && PushPullProperties->DirectionMode != EPolyEditPushPullModeOptions::SingleDirection) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
228 Вызывает PushPullProperties->WatchProperty(PushPullProperties->SingleDirection, [this](EPolyEditExtrudeDirection) { if (bIsRunning && PushPullProperties->DirectionMode == EPolyEditPushPullModeOptions::SingleDirection) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
236 Вызывает PushPullProperties->WatchProperty(PushPullProperties->DirectionMode, [this](EPolyEditPushPullModeOptions) { if (bIsRunning) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
244 Вызывает PushPullProperties->WatchProperty(PushPullProperties->DistanceMode, [this](EPolyEditExtrudeDistanceMode) { if (bIsRunning) { ReinitializeExtrudeHeightMechanic(); ActivityContext->Preview->InvalidateResult(); } })
252 Вызывает PushPullProperties->WatchProperty(PushPullProperties->Distance, [this](double) { if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
261 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
262 Вызывает ClickBehavior->Initialize(this)
263 Вызывает ParentTool->AddInputBehavior(ClickBehavior)
264 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
265 Вызывает HoverBehavior->Initialize(this)
266 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
268 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
```

<a id="sym-667821"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 133 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0102(EPolyEditExtrudeDirection)
```

Лямбда AST · строки 133–139

```
133 Захват лямбды — [this]
134 Если (bIsRunning && ExtrudeProperties->DirectionMode == EPolyEditExtrudeModeOptions::SingleDirection)
136   Вызывает ReinitializeExtrudeHeightMechanic()
137   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667822"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 141 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0202(EPolyEditExtrudeDirection)
```

Лямбда AST · строки 141–147

```
141 Захват лямбды — [this]
142 Если (bIsRunning && ExtrudeProperties->DirectionMode != EPolyEditExtrudeModeOptions::SingleDirection)
144   Вызывает ReinitializeExtrudeHeightMechanic()
145   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667823"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 149 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0302(EPolyEditExtrudeModeOptions)
```

Лямбда AST · строки 149–155

```
149 Захват лямбды — [this]
150 Если (bIsRunning)
152   Вызывает ReinitializeExtrudeHeightMechanic()
153   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667824"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 157 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0402(EPolyEditExtrudeDistanceMode)
```

Лямбда AST · строки 157–163

```
157 Захват лямбды — [this]
158 Если (bIsRunning)
160   Вызывает ReinitializeExtrudeHeightMechanic()
161   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667825"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 165 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0502(double)
```

Лямбда AST · строки 165–170

```
165 Захват лямбды — [this]
166 Если (bIsRunning)
168   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667826"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 172 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0602(bool)
```

Лямбда AST · строки 172–177

```
172 Захват лямбды — [this]
173 Если (bIsRunning)
175   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667827"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 185 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0702(EPolyEditExtrudeDirection)
```

Лямбда AST · строки 185–191

```
185 Захват лямбды — [this]
186 Если (bIsRunning)
188   Вызывает ReinitializeExtrudeHeightMechanic()
189   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667828"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 193 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0802(EPolyEditOffsetModeOptions)
```

Лямбда AST · строки 193–199

```
193 Захват лямбды — [this]
194 Если (bIsRunning)
196   Вызывает ReinitializeExtrudeHeightMechanic()
197   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667829"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 201 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0902(EPolyEditExtrudeDistanceMode)
```

Лямбда AST · строки 201–207

```
201 Захват лямбды — [this]
202 Если (bIsRunning)
204   Вызывает ReinitializeExtrudeHeightMechanic()
205   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667830"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 209 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0a02(double)
```

Лямбда AST · строки 209–214

```
209 Захват лямбды — [this]
210 Если (bIsRunning)
212   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667831"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 221 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0b02(EPolyEditExtrudeDirection)
```

Лямбда AST · строки 221–227

```
221 Захват лямбды — [this]
222 Если (bIsRunning && PushPullProperties->DirectionMode != EPolyEditPushPullModeOptions::SingleDirection)
224   Вызывает ReinitializeExtrudeHeightMechanic()
225   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667832"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 229 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0c02(EPolyEditExtrudeDirection)
```

Лямбда AST · строки 229–235

```
229 Захват лямбды — [this]
230 Если (bIsRunning && PushPullProperties->DirectionMode == EPolyEditPushPullModeOptions::SingleDirection)
232   Вызывает ReinitializeExtrudeHeightMechanic()
233   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667833"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 237 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0d02(EPolyEditPushPullModeOptions)
```

Лямбда AST · строки 237–243

```
237 Захват лямбды — [this]
238 Если (bIsRunning)
240   Вызывает ReinitializeExtrudeHeightMechanic()
241   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667834"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 245 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0e02(EPolyEditExtrudeDistanceMode)
```

Лямбда AST · строки 245–251

```
245 Захват лямбды — [this]
246 Если (bIsRunning)
248   Вызывает ReinitializeExtrudeHeightMechanic()
249   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667835"></a>

## UPolyEditExtrudeActivity::Setup::__anon2304dbaf0f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 253 · function

```
UPolyEditExtrudeActivity::Setup::__anon2304dbaf0f02(double)
```

Лямбда AST · строки 253–258

```
253 Захват лямбды — [this]
254 Если (bIsRunning)
256   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667836"></a>

## UPolyEditExtrudeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 271 · function

```
void UPolyEditExtrudeActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 271–287

```
273 Если (bIsRunning)
275   Вызывает End(ShutdownType)
278 Вызывает ExtrudeProperties->SaveProperties(ParentTool.Get())
279 Вызывает OffsetProperties->SaveProperties(ParentTool.Get())
280 Вызывает PushPullProperties->SaveProperties(ParentTool.Get())
282 Записывает в ExtrudeProperties значение nullptr
283 Записывает в OffsetProperties значение nullptr
284 Записывает в PushPullProperties значение nullptr
285 Записывает в ParentTool значение nullptr
286 Записывает в ActivityContext значение nullptr
```

<a id="sym-667837"></a>

## UPolyEditExtrudeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 289 · function

```
bool UPolyEditExtrudeActivity::CanStart() const
```

AST · строки 289–297

```
291 Если (!ActivityContext)
293   Возвращает false
295 Объявляет — const FGroupTopologySelection& Selection = ActivityContext->SelectionMechanic->GetActiveSelection();
296 Возвращает !Selection.SelectedGroupIDs.IsEmpty()
```

<a id="sym-667838"></a>

## UPolyEditExtrudeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 299 · function

```
EToolActivityStartResult UPolyEditExtrudeActivity::Start()
```

AST · строки 299–353

```
301 Объявляет — using namespace PolyEditExtrudeActivityLocals;
303 Если (!CanStart())
305   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnExtrudeFailedMesssage", "Action requires face selection."), EToolMessageLevel::UserWarning)
308   Возвращает EToolActivityStartResult::FailedStart
312 Вызывает ActivityContext->Preview->ChangeOpFactory(this)
313 Вызывает ActivityContext->Preview->OnOpCompleted.AddWeakLambda(this, [this](const UE::Geometry::FDynamicMeshOperator* UncastOp) { const FExtrudeOp* Op = static_cast<const FExtrudeOp*>(UncastOp); NewSelectionGids = Op->ExtrudedFaceNewGids; })
319 Выбор ветви — switch (PropertySetToUse)
321   Ветка EPropertySetToUse::Extrude
322     Вызывает SetToolPropertySourceEnabled(ExtrudeProperties, true)
323     Выходит из ближайшего цикла или switch — break;
324   Ветка EPropertySetToUse::Offset
325     Вызывает SetToolPropertySourceEnabled(OffsetProperties, true)
326     Выходит из ближайшего цикла или switch — break;
327   Ветка EPropertySetToUse::PushPull
328     Вызывает SetToolPropertySourceEnabled(PushPullProperties, true)
329     Выходит из ближайшего цикла или switch — break;
334 Записывает в ExtrudeHeightMechanic значение NewObject<UPlaneDistanceFromHitMechanic>(this)
335 Вызывает ExtrudeHeightMechanic->Setup(ParentTool.Get())
336 Записывает в ExtrudeHeightMechanic->WorldHitQueryFunc значение [this](const FRay& WorldRay, FHitResult& HitResult) { return ToolSceneQueriesUtil::FindNearestVisibleObjectHit(GetParentTool(), HitResult, WorldRay); }
340 Записывает в ExtrudeHeightMechanic->WorldPointSnapFunc значение [this](const FVector3d& WorldPos, FVector3d& SnapPos) { return ToolSceneQueriesUtil::FindWorldGridSnapPoint(ParentTool.Get(), WorldPos, SnapPos); }
344 Записывает в ExtrudeHeightMechanic->CurrentHeight значение GetFixedDistance(*this, PropertySetToUse)
346 Вызывает BeginExtrude()
348 Записывает в bRequestedApply значение false
349 Записывает в bIsRunning значение true
351 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginExtrudeActivity", "Begin Extrude"))
352 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667839"></a>

## UPolyEditExtrudeActivity::Start::__anon2304dbaf1002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 314 · function

```
UPolyEditExtrudeActivity::Start::__anon2304dbaf1002(const UE::Geometry::FDynamicMeshOperator* UncastOp)
```

Лямбда AST · строки 314–317

```
314 Захват лямбды — [this]
315 Объявляет — const FExtrudeOp* Op = static_cast<const FExtrudeOp*>(UncastOp);
316 Записывает в NewSelectionGids значение Op->ExtrudedFaceNewGids
```

<a id="sym-667840"></a>

## UPolyEditExtrudeActivity::Start::__anon2304dbaf1102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 337 · function

```
UPolyEditExtrudeActivity::Start::__anon2304dbaf1102(const FRay& WorldRay, FHitResult& HitResult)
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [this]
338 Возвращает ToolSceneQueriesUtil::FindNearestVisibleObjectHit(GetParentTool(), HitResult, WorldRay)
```

<a id="sym-667841"></a>

## UPolyEditExtrudeActivity::Start::__anon2304dbaf1202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 341 · function

```
UPolyEditExtrudeActivity::Start::__anon2304dbaf1202(const FVector3d& WorldPos, FVector3d& SnapPos)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this]
342 Возвращает ToolSceneQueriesUtil::FindWorldGridSnapPoint(ParentTool.Get(), WorldPos, SnapPos)
```

<a id="sym-667842"></a>

## UPolyEditExtrudeActivity::BeginExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 357 · function

```
void UPolyEditExtrudeActivity::BeginExtrude()
```

AST · строки 357–390

```
359 Объявляет — using namespace PolyEditExtrudeActivityLocals;
361 Записывает в ActiveSelection значение ActivityContext->SelectionMechanic->GetActiveSelection()
367 Вызывает ActivityContext->SelectionMechanic->SetSelection(FGroupTopologySelection(), false)
369 Объявляет — TArray<int32> ActiveTriangleSelection;
370 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
372 Записывает в PatchMesh значение CreatePatchMesh(ActivityContext->CurrentMesh.Get(), ActiveTriangleSelection)
373 Объявляет — UE::Geometry::FDynamicMeshAABBTree3 PatchSpatial(PatchMesh.Get(), true);
376 Объявляет — FFrame3d ActiveSelectionFrameLocal = ActivityContext->CurrentTopology->GetSelectionFrame(ActiveSelection);
377 Записывает в ActiveSelectionFrameWorld значение ActiveSelectionFrameLocal
378 Записывает в ActiveSelectionFrameWorld.Origin значение PatchSpatial.FindNearestPoint(ActiveSelectionFrameLocal.Origin)
379 Объявляет — FTransform3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
380 Вызывает ActiveSelectionFrameWorld.Transform(WorldTransform)
382 Вызывает ReinitializeExtrudeHeightMechanic()
383 Вызывает ActivityContext->Preview->InvalidateResult()
385 Объявляет — float BoundsMaxDim = ActivityContext->CurrentMesh->GetBounds().MaxDim();
386 Если (BoundsMaxDim > 0)
388   Записывает в UVScaleFactor значение 1.0 / BoundsMaxDim
```

<a id="sym-667843"></a>

## UPolyEditExtrudeActivity::ReinitializeExtrudeHeightMechanic

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 393 · function

```
void UPolyEditExtrudeActivity::ReinitializeExtrudeHeightMechanic()
```

AST · строки 393–433

```
395 Объявляет — using namespace PolyEditExtrudeActivityLocals;
397 Если (GetDistanceMode(*this, PropertySetToUse) != EPolyEditExtrudeDistanceMode::ClickInViewport)
399   Завершает вызов без значения
402 Объявляет — FFrame3d ExtrusionFrameWorld = ActiveSelectionFrameWorld;
403 Вызывает ExtrusionFrameWorld.AlignAxis(2, GetExtrudeDirection())
405 Объявляет — FDynamicMesh3 ExtrudeHitTargetMesh;
411 Записывает в ExtrudeHitTargetMesh значение *PatchMesh
412 Вызывает MeshTransforms::ApplyTransform(ExtrudeHitTargetMesh, (FTransform3d)ActivityContext->Preview->PreviewMesh->GetTransform(), true)
415 Объявляет — double Length = 99999.0;
416 Объявляет — FVector3d ExtrudeDirection = GetExtrudeDirection();
417 Вызывает MeshTransforms::Translate(ExtrudeHitTargetMesh, -Length * ExtrudeDirection)
419 Объявляет — FOffsetMeshRegion Extruder(&ExtrudeHitTargetMesh);
420 Записывает в Extruder.OffsetPositionFunc значение [Length, ExtrudeDirection](const FVector3d& Position, const FVector3d& Normal, int VertexID) { return FVector3d(Position + 2.0 * Length * ExtrudeDirection); }
425 Вызывает Extruder.Triangles.Reserve(PatchMesh->TriangleCount())
426 Перебор — for (int32 Tid : PatchMesh->TriangleIndicesItr())
428   Вызывает Extruder.Triangles.Add(Tid)
430 Вызывает Extruder.Apply()
432 Вызывает ExtrudeHeightMechanic->Initialize(MoveTemp(ExtrudeHitTargetMesh), ExtrusionFrameWorld, true)
```

<a id="sym-667844"></a>

## UPolyEditExtrudeActivity::ReinitializeExtrudeHeightMechanic::__anon2304dbaf1302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 422 · function

```
UPolyEditExtrudeActivity::ReinitializeExtrudeHeightMechanic::__anon2304dbaf1302(const FVector3d& Position, const FVector3d& Normal, int VertexID)
```

Лямбда AST · строки 422–424

```
420 Захват лямбды — [Length, ExtrudeDirection]
423 Возвращает FVector3d(Position + 2.0 * Length * ExtrudeDirection)
```

<a id="sym-667845"></a>

## UPolyEditExtrudeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 435 · function

```
bool UPolyEditExtrudeActivity::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 435–438

```
437 Возвращает true
```

<a id="sym-667846"></a>

## UPolyEditExtrudeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 440 · function

```
EToolActivityEndResult UPolyEditExtrudeActivity::End(EToolShutdownType ShutdownType)
```

AST · строки 440–468

```
442 Если (!ensure(bIsRunning))
444   Вызывает EndInternal()
445   Возвращает EToolActivityEndResult::ErrorDuringEnd
448 Если (ShutdownType == EToolShutdownType::Cancel)
450   Вызывает EndInternal()
453   Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
455   Возвращает EToolActivityEndResult::Cancelled
457 Иначе
460   Вызывает ActivityContext->Preview->CancelCompute()
463   Вызывает ApplyExtrude()
465   Вызывает EndInternal()
466   Возвращает EToolActivityEndResult::Completed
```

<a id="sym-667847"></a>

## UPolyEditExtrudeActivity::EndInternal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 471 · function

```
void UPolyEditExtrudeActivity::EndInternal()
```

AST · строки 471–488

```
473 Если (ActivityContext->SelectionMechanic->GetActiveSelection() != ActiveSelection)
476   Вызывает ActivityContext->SelectionMechanic->SetSelection(ActiveSelection, false)
479 Вызывает ActivityContext->Preview->ClearOpFactory()
480 Вызывает ActivityContext->Preview->OnOpCompleted.RemoveAll(this)
481 Вызывает PatchMesh.Reset()
482 Вызывает ExtrudeHeightMechanic->Shutdown()
483 Записывает в ExtrudeHeightMechanic значение nullptr
484 Вызывает SetToolPropertySourceEnabled(ExtrudeProperties, false)
485 Вызывает SetToolPropertySourceEnabled(OffsetProperties, false)
486 Вызывает SetToolPropertySourceEnabled(PushPullProperties, false)
487 Записывает в bIsRunning значение false
```

<a id="sym-667848"></a>

## UPolyEditExtrudeActivity::ApplyExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 490 · function

```
void UPolyEditExtrudeActivity::ApplyExtrude()
```

AST · строки 490–567

```
492 Вызывает check(ExtrudeHeightMechanic != nullptr)
494 Объявляет — const FDynamicMesh3* ResultMesh = ActivityContext->Preview->PreviewMesh->GetMesh();
496 Если (ResultMesh->TriangleCount() == 0)
498   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnDeleteAllFailedMessage", "Cannot Delete Entire Mesh"), EToolMessageLevel::UserWarning)
503   Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
504   Завершает вызов без значения
513 Объявляет — FDynamicMeshChangeTracker ChangeTracker(ActivityContext->CurrentMesh.Get());
514 Вызывает ChangeTracker.BeginChange()
515 Если (ExtrudeMode == FExtrudeOp::EExtrudeMode::MoveAndStitch)
517   Объявляет — TArray<int32> ActiveTriangleSelection;
518   Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles( ActiveSelection, ActiveTriangleSelection)
521   Вызывает ChangeTracker.SaveTriangles(ActiveTriangleSelection, true /*bSaveVertices*/)
523 Иначе
525   Объявляет — TArray<int32> AllTids;
526   Перебор — for (int32 Tid : ActivityContext->CurrentMesh->TriangleIndicesItr())
528     Вызывает AllTids.Add(Tid)
530   Вызывает ChangeTracker.SaveTriangles(AllTids, true /*bSaveVertices*/)
534 Вызывает ActivityContext->CurrentMesh->Copy(*ResultMesh, true, true, true, true)
538 Объявляет — FGroupTopologySelection NewSelection;
539 Если (ActivityContext->bTriangleMode)
541   Объявляет — TSet<int32> GidSet(NewSelectionGids);
542   Перебор — for (int32 Tid : ResultMesh->TriangleIndicesItr())
544     Если (GidSet.Contains(ResultMesh->GetTriangleGroup(Tid)))
546       Вызывает NewSelection.SelectedGroupIDs.Add(Tid)
550 Иначе
552   Вызывает NewSelection.SelectedGroupIDs.Append(NewSelectionGids)
557 Если (ActivityContext->SelectionMechanic->GetActiveSelection() != ActiveSelection)
559   Вызывает ActivityContext->SelectionMechanic->SetSelection(ActiveSelection, false)
563 Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshExtrudeChange", "Extrude"), ChangeTracker.EndChange(), NewSelection)
566 Записывает в ActiveSelection значение NewSelection
```

<a id="sym-667849"></a>

## UPolyEditExtrudeActivity::GetExtrudeDirection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 570 · function

```
FVector3d UPolyEditExtrudeActivity::GetExtrudeDirection() const
```

AST · строки 570–606

```
572 Объявляет — EPolyEditExtrudeDirection DirectionToUse = EPolyEditExtrudeDirection::SelectionNormal;
573 Выбор ветви — switch (PropertySetToUse)
575   Ветка EPropertySetToUse::Extrude
576     Записывает в DirectionToUse значение ExtrudeProperties->DirectionMode == EPolyEditExtrudeModeOptions::SingleDirection ? ExtrudeProperties->Direction : ExtrudeProperties->MeasureDirection
578     Выходит из ближайшего цикла или switch — break;
579   Ветка EPropertySetToUse::Offset
580     Записывает в DirectionToUse значение OffsetProperties->MeasureDirection
581     Выходит из ближайшего цикла или switch — break;
582   Ветка EPropertySetToUse::PushPull
583     Записывает в DirectionToUse значение PushPullProperties->DirectionMode == EPolyEditPushPullModeOptions::SingleDirection ? PushPullProperties->SingleDirection : PushPullProperties->MeasureDirection
585     Выходит из ближайшего цикла или switch — break;
588 Выбор ветви — switch (DirectionToUse)
590   Ветка default
591   Ветка EPolyEditExtrudeDirection::SelectionNormal
592     Возвращает ActiveSelectionFrameWorld.Z()
593   Ветка EPolyEditExtrudeDirection::WorldX
594     Возвращает FVector3d::UnitX()
595   Ветка EPolyEditExtrudeDirection::WorldY
596     Возвращает FVector3d::UnitY()
597   Ветка EPolyEditExtrudeDirection::WorldZ
598     Возвращает FVector3d::UnitZ()
599   Ветка EPolyEditExtrudeDirection::LocalX
600     Возвращает FTransformSRT3d(ActivityContext->Preview->PreviewMesh->GetTransform()).GetRotation().AxisX()
601   Ветка EPolyEditExtrudeDirection::LocalY
602     Возвращает FTransformSRT3d(ActivityContext->Preview->PreviewMesh->GetTransform()).GetRotation().AxisY()
603   Ветка EPolyEditExtrudeDirection::LocalZ
604     Возвращает FTransformSRT3d(ActivityContext->Preview->PreviewMesh->GetTransform()).GetRotation().AxisZ()
```

<a id="sym-667850"></a>

## UPolyEditExtrudeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 608 · function

```
void UPolyEditExtrudeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 608–618

```
610 Объявляет — using namespace PolyEditExtrudeActivityLocals;
612 Если (ensure(bIsRunning) && ExtrudeHeightMechanic != nullptr && GetDistanceMode(*this, PropertySetToUse) == EPolyEditExtrudeDistanceMode::ClickInViewport)
616   Вызывает ExtrudeHeightMechanic->Render(RenderAPI)
```

<a id="sym-667851"></a>

## UPolyEditExtrudeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 620 · function

```
void UPolyEditExtrudeActivity::Tick(float DeltaTime)
```

AST · строки 620–637

```
622 Если (!ensure(bIsRunning))
624   Завершает вызов без значения
627 Если (bRequestedApply && ActivityContext->Preview->HaveValidResult())
629   Вызывает ApplyExtrude()
630   Записывает в bRequestedApply значение false
633   Вызывает EndInternal()
634   Вызывает Cast<IToolActivityHost>(ParentTool)->NotifyActivitySelfEnded(this)
635   Завершает вызов без значения
```

<a id="sym-667852"></a>

## UPolyEditExtrudeActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 639 · function

```
FInputRayHit UPolyEditExtrudeActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 639–647

```
641 Объявляет — using namespace PolyEditExtrudeActivityLocals;
643 Объявляет — FInputRayHit OutHit;
644 Записывает в OutHit.bHit значение bIsRunning && GetDistanceMode(*this, PropertySetToUse) == EPolyEditExtrudeDistanceMode::ClickInViewport
646 Возвращает OutHit
```

<a id="sym-667853"></a>

## UPolyEditExtrudeActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 649 · function

```
void UPolyEditExtrudeActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 649–655

```
651 Если (bIsRunning && !bRequestedApply)
653   Записывает в bRequestedApply значение true
```

<a id="sym-667854"></a>

## UPolyEditExtrudeActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 657 · function

```
FInputRayHit UPolyEditExtrudeActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 657–664

```
659 Объявляет — using namespace PolyEditExtrudeActivityLocals;
661 Объявляет — FInputRayHit OutHit;
662 Записывает в OutHit.bHit значение bIsRunning && GetDistanceMode(*this, PropertySetToUse) == EPolyEditExtrudeDistanceMode::ClickInViewport
663 Возвращает OutHit
```

<a id="sym-667855"></a>

## UPolyEditExtrudeActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeActivity.cpp, строка 666 · function

```
bool UPolyEditExtrudeActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 666–674

```
668 Если (bIsRunning && !bRequestedApply)
670   Вызывает ExtrudeHeightMechanic->UpdateCurrentDistance(DevicePos.WorldRay)
671   Вызывает ActivityContext->Preview->InvalidateResult()
673 Возвращает bIsRunning
```

<a id="sym-667856"></a>

## PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::~FExtrudeEdgeOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 45 · function

```
PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::~FExtrudeEdgeOp()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-667857"></a>

## PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 71 · function

```
void PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 71–147

```
73 Объявляет — using namespace UE::Geometry;
75 Если (Progress && Progress->Cancelled())
75   Завершает вызов без значения
77 Вызывает ResultMesh->Copy(*OriginalMesh)
78 Записывает в ResultTransform значение OriginalMeshTransform
80 Если (Progress && Progress->Cancelled())
80   Завершает вызов без значения
82 Если ((DirectionMode == EPolyEditExtrudeEdgeDirectionMode::LocalExtrudeFrames && LocalFrameParams.IsNearlyZero()) || (DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection && SingleDirectionVector.IsNearlyZero()))
85   Завершает вызов без значения
88 Объявляет — FExtrudeBoundaryEdges Extruder(ResultMesh.Get());
90 Выбор ветви — switch (DirectionMode)
92   Ветка EPolyEditExtrudeEdgeDirectionMode::LocalExtrudeFrames
93     Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid) { return ExtrudeFrame.FromFramePoint(LocalFrameParams); }
97     Выходит из ближайшего цикла или switch — break;
98   Ветка EPolyEditExtrudeEdgeDirectionMode::SingleDirection
99     Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid) { return Position + SingleDirectionVector; }
103     Выходит из ближайшего цикла или switch — break;
106 Записывает в Extruder.InputEids значение SelectedEids
107 Записывает в Extruder.GroupsToSetPerEid значение GroupsToSetPerEid
108 Записывает в Extruder.ScalingAdjustmentLimit значение ScalingAdjustmentLimit
109 Записывает в Extruder.bUsePerVertexExtrudeFrames значение DirectionMode == EPolyEditExtrudeEdgeDirectionMode::LocalExtrudeFrames
110 Записывает в Extruder.bAssignAnyBoundaryNeighborToUnmatched значение bAssignAnyBoundaryNeighborToUnmatched
112 Если (Progress && Progress->Cancelled())
112   Завершает вызов без значения
114 Вызывает Extruder.Apply(Progress)
116 Если (Progress && Progress->Cancelled())
116   Завершает вызов без значения
118 Записывает в NewSelectionEids значение Extruder.NewExtrudedEids
120 Объявляет — TSet<int32> EdgesToRenderSet;
121 Если (bGatherAllEdgesForRender)
123   Перебор — for (int32 Tid : Extruder.NewTids)
125     Объявляет — FIndex3i TriEids = ResultMesh->GetTriEdges(Tid);
126     Цикл — for (int i = 0; i < 3; ++i)
128       Вызывает EdgesToRenderSet.Add(TriEids[i])
132 Иначе
132   Если (bGatherGroupBoundariesForRender)
134     Перебор — for (int32 Tid : Extruder.NewTids)
136       Объявляет — FIndex3i TriEids = ResultMesh->GetTriEdges(Tid);
137       Цикл — for (int i = 0; i < 3; ++i)
139         Если (ResultMesh->IsBoundaryEdge(TriEids[i]) || ResultMesh->IsGroupBoundaryEdge(TriEids[i]))
141           Вызывает EdgesToRenderSet.Add(TriEids[i])
146 Записывает в EdgesToRender значение EdgesToRenderSet.Array()
```

<a id="sym-667858"></a>

## PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::CalculateResult::__anone0d420e40102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 94 · function

```
PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::CalculateResult::__anone0d420e40102(const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [this]
95 Возвращает ExtrudeFrame.FromFramePoint(LocalFrameParams)
```

<a id="sym-667859"></a>

## PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::CalculateResult::__anone0d420e40202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 100 · function

```
PolyEditExtrudeEdgeActivityLocals::FExtrudeEdgeOp::CalculateResult::__anone0d420e40202(const FVector3d& Position, const FExtrudeBoundaryEdges::FExtrudeFrame& ExtrudeFrame, int32 SourceVid)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [this]
101 Возвращает Position + SingleDirectionVector
```

<a id="sym-667860"></a>

## UPolyEditExtrudeEdgeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 151 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPolyEditExtrudeEdgeActivity::MakeNewOperator()
```

AST · строки 151–182

```
153 Объявляет — using namespace PolyEditExtrudeEdgeActivityLocals;
155 Объявляет — TUniquePtr<FExtrudeEdgeOp> Op = MakeUnique<FExtrudeEdgeOp>();
156 Записывает в Op->OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*ActivityContext->CurrentMesh)
157 Записывает в Op->OriginalMeshTransform значение ActivityContext->Preview->PreviewMesh->GetTransform()
158 Записывает в Op->SelectedEids значение SelectedEids
159 Записывает в Op->GroupsToSetPerEid значение GroupsToSetPerEid
160 Записывает в Op->ScalingAdjustmentLimit значение Settings->bAdjustToExtrudeEvenly ? MAX_VERT_MOVEMENT_ADJUSTMENT_SCALE : 1.0
161 Записывает в Op->DirectionMode значение Settings->DirectionMode
162 Записывает в Op->bGatherAllEdgesForRender значение ActivityContext->bTriangleMode
163 Записывает в Op->bGatherGroupBoundariesForRender значение true
164 Записывает в Op->bAssignAnyBoundaryNeighborToUnmatched значение Settings->bUseUnselectedForFrames
166 Если (Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection)
168   Объявляет — FVector3d WorldDestination = SingleDirectionVectorWorldSpace + ExtrudeFrameForGizmoWorldSpace.Origin;
170   Записывает в Op->SingleDirectionVector значение CurrentMeshTransform.InverseTransformPosition(WorldDestination) - ExtrudeFrameForGizmoMeshSpace.Frame.Origin
173 Иначе
175   Объявляет — FVector3d WorldDestination = ExtrudeFrameForGizmoWorldSpace.FromFramePoint(ParamsInWorldExtrudeFrame);
177   Записывает в Op->LocalFrameParams значение ExtrudeFrameForGizmoMeshSpace.ToFramePoint( CurrentMeshTransform.InverseTransformPosition(WorldDestination))
181 Возвращает Op
```

<a id="sym-667861"></a>

## UPolyEditExtrudeEdgeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 185 · function

```
void UPolyEditExtrudeEdgeActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 185–297

```
187 Вызывает Super::Setup(ParentToolIn)
189 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
191 Записывает в Settings значение NewObject<UPolyEditExtrudeEdgeActivityProperties>()
192 Вызывает Settings->RestoreProperties(ParentTool.Get())
193 Вызывает AddToolPropertySource(Settings)
194 Вызывает SetToolPropertySourceEnabled(Settings, false)
196 Записывает в ExtrudeFrameProxy значение NewObject<UTransformProxy>(this)
197 Вызывает ExtrudeFrameProxy->OnTransformChanged.AddWeakLambda(this, [this](UTransformProxy*, FTransform Transform) { // TODO: It's possible to get these callbacks from undo while the activity is not running because the // transform changes are only expired by exiting the tool, not the activity. This is easy enough to // guard against, but may need a broader solution someday. if (bIsRunning && ActivityContext && ActivityContext->Preview) { ParamsInWorldExtrudeFrame = ExtrudeFrameForGizmoWorldSpace.ToFramePoint(Transform.GetLocation()); ActivityContext->Preview->InvalidateResult(); } })
209 Записывает в SingleDirectionProxy значение NewObject<UTransformProxy>(this)
210 Вызывает SingleDirectionProxy->OnTransformChanged.AddWeakLambda(this, [this](UTransformProxy*, FTransform Transform) { if (bIsRunning && ActivityContext && ActivityContext->Preview) { SingleDirectionVectorWorldSpace = Transform.GetLocation() - ExtrudeFrameForGizmoWorldSpace.Origin; ActivityContext->Preview->InvalidateResult(); } })
219 Вызывает Settings->WatchProperty(Settings->DirectionMode, [this](EPolyEditExtrudeEdgeDirectionMode) { ConvertToNewDirectionMode(Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection); })
223 Вызывает Settings->WatchProperty(Settings->Distance, [this](double) { if (!bIsRunning) { return; } // When distance changes, we keep the same extrude direction (set by gizmo or automatically) and // just adjust the length of extrusion in world space. auto AdjustVectorLength = [this](FVector3d& VectorToAdjust) { if (bExtrudeDistanceWasNegative) { // The normlized extrude vector is actually in the opposite direction VectorToAdjust *= -1; } VectorToAdjust.Normalize(); if (VectorToAdjust.IsZero()) { VectorToAdjust = FVector3d::UnitX(); } VectorToAdjust *= Settings->Distance; }; if (Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection) { AdjustVectorLength(SingleDirectionVectorWorldSpace); } else { AdjustVectorLength(ParamsInWorldExtrudeFrame); } bExtrudeDistanceWasNegative = Settings->Distance < 0; if (bIsRunning) { ActivityContext->Preview->InvalidateResult(); } })
260 Вызывает Settings->WatchProperty(Settings->DistanceMode, [this](EPolyEditExtrudeEdgeDistanceMode) { if (!bIsRunning) { return; } // When swapping distance mode, we would like things to stay pretty much where they are. // This can be done by updating from params, since both methods of operation are just // setting those. if (Settings->DistanceMode == EPolyEditExtrudeEdgeDistanceMode::Fixed) { UpdateDistanceFromParams(); } else { UpdateGizmosFromCurrentParams(); } UpdateGizmoVisibility(); })
278 Объявляет — auto UpdateExtrudeFrame = [this]() { if (!bIsRunning) { return; } RecalculateGizmoExtrudeFrame(); UpdateGizmosFromCurrentParams(); ActivityContext->Preview->InvalidateResult(); };
287 Вызывает Settings->WatchProperty(Settings->bUseUnselectedForFrames, [UpdateExtrudeFrame](bool) { UpdateExtrudeFrame(); })
291 Вызывает Settings->WatchProperty(Settings->bAdjustToExtrudeEvenly, [UpdateExtrudeFrame](bool) { UpdateExtrudeFrame(); })
296 Вызывает Settings->SilentUpdateWatched()
```

<a id="sym-667862"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 198 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40302(UTransformProxy*, FTransform Transform)
```

Лямбда AST · строки 198–207

```
197 Захват лямбды — [this]
202 Если (bIsRunning && ActivityContext && ActivityContext->Preview)
204   Записывает в ParamsInWorldExtrudeFrame значение ExtrudeFrameForGizmoWorldSpace.ToFramePoint(Transform.GetLocation())
205   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667863"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 211 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40402(UTransformProxy*, FTransform Transform)
```

Лямбда AST · строки 211–217

```
210 Захват лямбды — [this]
212 Если (bIsRunning && ActivityContext && ActivityContext->Preview)
214   Записывает в SingleDirectionVectorWorldSpace значение Transform.GetLocation() - ExtrudeFrameForGizmoWorldSpace.Origin
215   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667864"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 220 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40502(EPolyEditExtrudeEdgeDirectionMode)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this]
221 Вызывает ConvertToNewDirectionMode(Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection)
```

<a id="sym-667865"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 224 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40602(double)
```

Лямбда AST · строки 224–259

```
223 Захват лямбды — [this]
225 Если (!bIsRunning)
225   Завершает вызов без значения
230 Объявляет — auto AdjustVectorLength = [this](FVector3d& VectorToAdjust) { if (bExtrudeDistanceWasNegative) { // The normlized extrude vector is actually in the opposite direction VectorToAdjust *= -1; } VectorToAdjust.Normalize(); if (VectorToAdjust.IsZero()) { VectorToAdjust = FVector3d::UnitX(); } VectorToAdjust *= Settings->Distance; };
245 Если (Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection)
247   Вызывает AdjustVectorLength(SingleDirectionVectorWorldSpace)
249 Иначе
251   Вызывает AdjustVectorLength(ParamsInWorldExtrudeFrame)
253 Записывает в bExtrudeDistanceWasNegative значение Settings->Distance < 0
255 Если (bIsRunning)
257   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667866"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40602::__anone0d420e40702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 231 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40602::__anone0d420e40702(FVector3d& VectorToAdjust)
```

Лямбда AST · строки 231–243

```
230 Захват лямбды — [this]
232 Если (bExtrudeDistanceWasNegative)
235   Обновляет VectorToAdjust операцией *= с -1
237 Вызывает VectorToAdjust.Normalize()
238 Если (VectorToAdjust.IsZero())
240   Записывает в VectorToAdjust значение FVector3d::UnitX()
242 Обновляет VectorToAdjust операцией *= с Settings->Distance
```

<a id="sym-667867"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 261 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40802(EPolyEditExtrudeEdgeDistanceMode)
```

Лямбда AST · строки 261–276

```
260 Захват лямбды — [this]
262 Если (!bIsRunning)
262   Завершает вызов без значения
267 Если (Settings->DistanceMode == EPolyEditExtrudeEdgeDistanceMode::Fixed)
269   Вызывает UpdateDistanceFromParams()
271 Иначе
273   Вызывает UpdateGizmosFromCurrentParams()
275 Вызывает UpdateGizmoVisibility()
```

<a id="sym-667868"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 279 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40902()
```

Лямбда AST · строки 279–285

```
278 Захват лямбды — [this]
280 Если (!bIsRunning)
280   Завершает вызов без значения
282 Вызывает RecalculateGizmoExtrudeFrame()
283 Вызывает UpdateGizmosFromCurrentParams()
284 Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667869"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 288 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40a02(bool)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [UpdateExtrudeFrame]
289 Вызывает UpdateExtrudeFrame()
```

<a id="sym-667870"></a>

## UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 292 · function

```
UPolyEditExtrudeEdgeActivity::Setup::__anone0d420e40b02(bool)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [UpdateExtrudeFrame]
293 Вызывает UpdateExtrudeFrame()
```

<a id="sym-667871"></a>

## UPolyEditExtrudeEdgeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 300 · function

```
EToolActivityStartResult UPolyEditExtrudeEdgeActivity::Start()
```

AST · строки 300–372

```
302 Объявляет — using namespace PolyEditExtrudeEdgeActivityLocals;
304 Если (!CanStart())
306   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnExtrudeFailedMesssage", "Action requires boundary edge selection."), EToolMessageLevel::UserWarning)
309   Возвращает EToolActivityStartResult::FailedStart
312 Записывает в CurrentMeshTransform значение ActivityContext->Preview->PreviewMesh->GetTransform()
314 Вызывает ActivityContext->Preview->ChangeOpFactory(this)
315 Вызывает ActivityContext->Preview->OnOpCompleted.AddWeakLambda(this, [this](const UE::Geometry::FDynamicMeshOperator* UncastOp) { const FExtrudeEdgeOp* Op = static_cast<const FExtrudeEdgeOp*>(UncastOp); NewSelectionEids = Op->NewSelectionEids; EidsToRender = Op->EdgesToRender; })
322 Вызывает ActivityContext->Preview->OnMeshUpdated.AddWeakLambda(this, [this](UMeshOpPreviewWithBackgroundCompute*) { // Do this here instead of OnOpCompleted, because we need access to the updated mesh. UpdateDrawnPreviewEdges(); })
329 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>()
330 Вызывает PreviewGeometry->CreateInWorld(ActivityContext->Preview->GetWorld(), FTransform::Identity)
331 Вызывает PreviewGeometry->SetTransform(CurrentMeshTransform)
333 Вызывает SetToolPropertySourceEnabled(Settings, true)
334 Записывает в bIsRunning значение true
339 Записывает в ActiveSelection значение ActivityContext->SelectionMechanic->GetActiveSelection()
340 Вызывает ActivityContext->SelectionMechanic->ClearSelection()
341 Записывает в bRevertedSelection значение false
342 Вызывает GatherSelectedEids()
344 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
345 Записывает в ExtrudeFrameGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAxisX | ETransformGizmoSubElements::TranslateAxisZ | ETransformGizmoSubElements::TranslatePlaneXZ, this)
348 Вызывает ExtrudeFrameGizmo->SetActiveTarget(ExtrudeFrameProxy, GetParentTool()->GetToolManager())
349 Вызывает ExtrudeFrameGizmo->SetVisibility(false)
351 Записывает в ExtrudeFrameGizmo->bUseContextCoordinateSystem значение false
352 Записывает в ExtrudeFrameGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
354 Записывает в SingleDirectionGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes, this)
357 Вызывает SingleDirectionGizmo->SetActiveTarget(SingleDirectionProxy)
358 Вызывает SingleDirectionGizmo->SetVisibility(false)
360 Вызывает RecalculateGizmoExtrudeFrame()
362 Вызывает ResetParams()
363 Вызывает UpdateGizmosFromCurrentParams()
365 Вызывает UpdateGizmoVisibility()
368 Вызывает ActivityContext->Preview->InvalidateResult()
370 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginExtrudeEdgeActivity", "Begin Extrude Edges"))
371 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667872"></a>

## UPolyEditExtrudeEdgeActivity::Start::__anone0d420e40c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 317 · function

```
UPolyEditExtrudeEdgeActivity::Start::__anone0d420e40c02(const UE::Geometry::FDynamicMeshOperator* UncastOp)
```

Лямбда AST · строки 317–321

```
316 Захват лямбды — [this]
318 Объявляет — const FExtrudeEdgeOp* Op = static_cast<const FExtrudeEdgeOp*>(UncastOp);
319 Записывает в NewSelectionEids значение Op->NewSelectionEids
320 Записывает в EidsToRender значение Op->EdgesToRender
```

<a id="sym-667873"></a>

## UPolyEditExtrudeEdgeActivity::Start::__anone0d420e40d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 324 · function

```
UPolyEditExtrudeEdgeActivity::Start::__anone0d420e40d02(UMeshOpPreviewWithBackgroundCompute*)
```

Лямбда AST · строки 324–327

```
323 Захват лямбды — [this]
326 Вызывает UpdateDrawnPreviewEdges()
```

<a id="sym-667874"></a>

## UPolyEditExtrudeEdgeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 375 · function

```
EToolActivityEndResult UPolyEditExtrudeEdgeActivity::End(EToolShutdownType ShutdownType)
```

AST · строки 375–403

```
377 Если (!ensure(bIsRunning))
379   Вызывает EndInternal()
380   Возвращает EToolActivityEndResult::ErrorDuringEnd
383 Если (ShutdownType == EToolShutdownType::Cancel)
385   Вызывает EndInternal()
388   Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
390   Возвращает EToolActivityEndResult::Cancelled
392 Иначе
395   Вызывает ActivityContext->Preview->CancelCompute()
398   Вызывает ApplyExtrude()
400   Вызывает EndInternal()
401   Возвращает EToolActivityEndResult::Completed
```

<a id="sym-667875"></a>

## UPolyEditExtrudeEdgeActivity::ApplyExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 406 · function

```
void UPolyEditExtrudeEdgeActivity::ApplyExtrude()
```

AST · строки 406–445

```
408 Объявляет — using namespace UE::Geometry;
409 Объявляет — using namespace PolyEditExtrudeEdgeActivityLocals;
411 Объявляет — const FDynamicMesh3* ResultMesh = ActivityContext->Preview->PreviewMesh->GetMesh();
413 Объявляет — UE::Geometry::FMeshEdgesFromTriangleSubIndices StableEdgeIDs;
414 Вызывает StableEdgeIDs.InitializeFromEdgeIDs(*ResultMesh, NewSelectionEids)
416 Объявляет — FDynamicMeshChangeTracker ChangeTracker(ActivityContext->CurrentMesh.Get());
417 Вызывает ChangeTracker.BeginChange()
419 Вызывает ActivityContext->CurrentMesh->Copy(*ResultMesh)
424 Если (!bRevertedSelection)
426   Вызывает ActivityContext->SelectionMechanic->SetSelection(ActiveSelection, false)
427   Записывает в bRevertedSelection значение true
430 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(TransactionLabel)
431 Объявляет — FGroupTopologySelection NewSelection;
432 Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(TransactionLabel, ChangeTracker.EndChange(), NewSelection)
433 Вызывает ActivityContext->SelectionMechanic->BeginChange()
435 Вызывает StableEdgeIDs.GetEdgeIDs(*ActivityContext->CurrentMesh, NewSelectionEids)
437 Перебор — for (int32 Eid : NewSelectionEids)
439   Вызывает NewSelection.SelectedEdgeIDs.Add(ActivityContext->CurrentTopology->FindGroupEdgeID(Eid))
442 Вызывает ActivityContext->SelectionMechanic->SetSelection(NewSelection)
443 Вызывает ActivityContext->SelectionMechanic->EndChangeAndEmitIfModified()
444 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-667876"></a>

## UPolyEditExtrudeEdgeActivity::EndInternal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 448 · function

```
void UPolyEditExtrudeEdgeActivity::EndInternal()
```

AST · строки 448–469

```
451 Если (!bRevertedSelection)
453   Вызывает ActivityContext->SelectionMechanic->SetSelection(ActiveSelection, false)
454   Записывает в bRevertedSelection значение true
457 Вызывает ActivityContext->Preview->ClearOpFactory()
458 Вызывает ActivityContext->Preview->OnOpCompleted.RemoveAll(this)
459 Вызывает ActivityContext->Preview->OnMeshUpdated.RemoveAll(this)
460 Вызывает SetToolPropertySourceEnabled(Settings, false)
462 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
463 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
465 Вызывает PreviewGeometry->Disconnect()
466 Записывает в PreviewGeometry значение nullptr
468 Записывает в bIsRunning значение false
```

<a id="sym-667877"></a>

## UPolyEditExtrudeEdgeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 473 · function

```
void UPolyEditExtrudeEdgeActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 473–480

```
475 Если (IsRunning())
477   Вызывает End(ShutdownType)
479 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-667878"></a>

## UPolyEditExtrudeEdgeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 482 · function

```
bool UPolyEditExtrudeEdgeActivity::CanStart() const
```

AST · строки 482–502

```
484 Объявляет — using namespace UE::Geometry;
485 Если (!ActivityContext)
487   Возвращает false
489 Объявляет — const FGroupTopologySelection& Selection = ActivityContext->SelectionMechanic->GetActiveSelection();
490 Если (Selection.SelectedEdgeIDs.IsEmpty())
492   Возвращает false
494 Перебор — for (int32 GroupEdgeID : Selection.SelectedEdgeIDs)
496   Если (ActivityContext->CurrentTopology->IsBoundaryEdge(GroupEdgeID))
498     Возвращает true
501 Возвращает false
```

<a id="sym-667879"></a>

## UPolyEditExtrudeEdgeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 504 · function

```
bool UPolyEditExtrudeEdgeActivity::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 504–507

```
506 Возвращает true
```

<a id="sym-667880"></a>

## UPolyEditExtrudeEdgeActivity::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 510 · function

```
void UPolyEditExtrudeEdgeActivity::UpdateGizmoVisibility()
```

AST · строки 510–526

```
512 Если (!bIsRunning || !ensure(SingleDirectionGizmo && ExtrudeFrameGizmo))
514   Завершает вызов без значения
516 Если (Settings->DistanceMode == EPolyEditExtrudeEdgeDistanceMode::Fixed)
518   Вызывает SingleDirectionGizmo->SetVisibility(false)
519   Вызывает ExtrudeFrameGizmo->SetVisibility(false)
521 Иначе
523   Вызывает ExtrudeFrameGizmo->SetVisibility(Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::LocalExtrudeFrames)
524   Вызывает SingleDirectionGizmo->SetVisibility(Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection)
```

<a id="sym-667881"></a>

## UPolyEditExtrudeEdgeActivity::GatherSelectedEids

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 528 · function

```
void UPolyEditExtrudeEdgeActivity::GatherSelectedEids()
```

AST · строки 528–572

```
530 Вызывает SelectedEids.Reset()
531 Вызывает GroupsToSetPerEid.Reset()
533 Объявляет — int32 GroupID = ActivityContext->CurrentMesh->MaxGroupID();
536 Объявляет — TMap<int32, int32> NeighborGroupToNewGroup;
538 Перебор — for (int32 GroupEdgeID : ActiveSelection.SelectedEdgeIDs)
540   Если (!ActivityContext->CurrentTopology->IsBoundaryEdge(GroupEdgeID))
542     Переходит к следующей итерации — continue;
545   Если (ActivityContext->bTriangleMode)
547     Объявляет — int32 MeshEdgeID = ActivityContext->CurrentTopology->Edges[GroupEdgeID].Span.Edges[0];
548     Вызывает SelectedEids.Add(MeshEdgeID)
550     Объявляет — int32 Tid = ActivityContext->CurrentMesh->GetEdgeT(MeshEdgeID).A;
551     Объявляет — int32 NeighborGroup = ActivityContext->CurrentMesh->GetTriangleGroup(Tid);
553     Объявляет — int32* NewGroupID = NeighborGroupToNewGroup.Find(NeighborGroup);
554     Если (!NewGroupID)
556       Записывает в NewGroupID значение &NeighborGroupToNewGroup.Add(NeighborGroup, GroupID)
557       Операция — ++GroupID
559     Вызывает GroupsToSetPerEid.Add(*NewGroupID)
561   Иначе
563     Перебор — for (int32 Eid : ActivityContext->CurrentTopology->GetGroupEdgeEdges(GroupEdgeID))
565       Вызывает SelectedEids.Add(Eid)
566       Вызывает GroupsToSetPerEid.Add(GroupID)
569     Операция — ++GroupID
```

<a id="sym-667882"></a>

## UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 578 · function

```
void UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges()
```

AST · строки 578–605

```
580 Объявляет — using namespace PolyEditExtrudeEdgeActivityLocals;
582 Если (!bIsRunning || !ActivityContext || !ActivityContext->Preview || !ActivityContext->Preview->PreviewMesh || !PreviewGeometry)
586   Завершает вызов без значения
589 Вызывает ActivityContext->Preview->PreviewMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { PreviewGeometry->CreateOrUpdateLineSet(TEXT("NewBoundaries"), EidsToRender.Num(), [this, &Mesh] (int32 Index, TArray<FRenderableLine>& Lines) { int32 Eid = EidsToRender[Index]; if (!ensure(Mesh.IsEdge(Eid))) { return; } FIndex2i EdgeVids = Mesh.GetEdgeV(Eid); Lines.Add(FRenderableLine(Mesh.GetVertex(EdgeVids.A), Mesh.GetVertex(EdgeVids.B), GroupLineColor, GroupLineThickness, GroupLineDepthBias)); }); })
```

<a id="sym-667883"></a>

## UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges::__anone0d420e40e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 590 · function

```
UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges::__anone0d420e40e02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 590–604

```
589 Захват лямбды — [this]
591 Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("NewBoundaries"), EidsToRender.Num(), [this, &Mesh] (int32 Index, TArray<FRenderableLine>& Lines) { int32 Eid = EidsToRender[Index]; if (!ensure(Mesh.IsEdge(Eid))) { return; } FIndex2i EdgeVids = Mesh.GetEdgeV(Eid); Lines.Add(FRenderableLine(Mesh.GetVertex(EdgeVids.A), Mesh.GetVertex(EdgeVids.B), GroupLineColor, GroupLineThickness, GroupLineDepthBias)); })
```

<a id="sym-667884"></a>

## UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges::__anone0d420e40e02::__anone0d420e40f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 593 · function

```
UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges::__anone0d420e40e02::__anone0d420e40f02(int32 Index, TArray<FRenderableLine>& Lines)
```

Лямбда AST · строки 593–603

```
591 Захват лямбды — [this, &Mesh]
594 Объявляет — int32 Eid = EidsToRender[Index];
595 Если (!ensure(Mesh.IsEdge(Eid)))
597   Завершает вызов без значения
600 Объявляет — FIndex2i EdgeVids = Mesh.GetEdgeV(Eid);
601 Вызывает Lines.Add(FRenderableLine(Mesh.GetVertex(EdgeVids.A), Mesh.GetVertex(EdgeVids.B), GroupLineColor, GroupLineThickness, GroupLineDepthBias))
```

<a id="sym-667885"></a>

## UPolyEditExtrudeEdgeActivity::UpdateDistanceFromParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 609 · function

```
void UPolyEditExtrudeEdgeActivity::UpdateDistanceFromParams()
```

AST · строки 609–619

```
611 Если (Settings->DirectionMode == EPolyEditExtrudeEdgeDirectionMode::SingleDirection)
613   Записывает в Settings->Distance значение SingleDirectionVectorWorldSpace.Length()
615 Иначе
617   Записывает в Settings->Distance значение ExtrudeFrameForGizmoWorldSpace.FromFrameVector(ParamsInWorldExtrudeFrame).Length()
```

<a id="sym-667886"></a>

## UPolyEditExtrudeEdgeActivity::UpdateGizmosFromCurrentParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 621 · function

```
void UPolyEditExtrudeEdgeActivity::UpdateGizmosFromCurrentParams()
```

AST · строки 621–636

```
623 Объявляет — FVector3d SingleDirectionGizmoLocation = SingleDirectionVectorWorldSpace + ExtrudeFrameForGizmoWorldSpace.Origin;
625 Объявляет — FVector3d ExtrudeFrameGizmoLocation = ExtrudeFrameForGizmoWorldSpace.FromFramePoint(ParamsInWorldExtrudeFrame);
627 Вызывает SingleDirectionGizmo->ReinitializeGizmoTransform(FTransform( FQuat(ExtrudeFrameForGizmoWorldSpace.Rotation), SingleDirectionGizmoLocation))
631 Вызывает ExtrudeFrameGizmo->ReinitializeGizmoTransform(FTransform( FQuat(ExtrudeFrameForGizmoWorldSpace.Rotation), ExtrudeFrameGizmoLocation))
635 Вызывает ExtrudeFrameGizmo->SetDisplaySpaceTransform(ExtrudeFrameForGizmoWorldSpace.ToFTransform())
```

<a id="sym-667887"></a>

## UPolyEditExtrudeEdgeActivity::ConvertToNewDirectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 638 · function

```
void UPolyEditExtrudeEdgeActivity::ConvertToNewDirectionMode(bool bToSingleDirection)
```

AST · строки 638–672

```
640 Если (bToSingleDirection)
643   Объявляет — FVector3d CurrentPosition = ExtrudeFrameForGizmoWorldSpace.FromFramePoint(ParamsInWorldExtrudeFrame);
644   Записывает в SingleDirectionVectorWorldSpace значение CurrentPosition - ExtrudeFrameForGizmoWorldSpace.Origin
647   Записывает в CurrentPosition значение ExtrudeFrameGizmo->GetGizmoTransform().GetLocation()
648   Объявляет — FTransform NewTransform(FQuat(ExtrudeFrameForGizmoWorldSpace.Rotation), CurrentPosition);
649   Вызывает SingleDirectionGizmo->ReinitializeGizmoTransform(NewTransform)
651 Иначе
654   Объявляет — FVector3d CurrentPosition = ExtrudeFrameForGizmoWorldSpace.Origin + SingleDirectionVectorWorldSpace;
655   Записывает в ParamsInWorldExtrudeFrame значение ExtrudeFrameForGizmoWorldSpace.ToFramePoint(CurrentPosition)
656   Записывает в ParamsInWorldExtrudeFrame.Y значение 0
659   Записывает в CurrentPosition значение SingleDirectionGizmo->GetGizmoTransform().GetLocation()
660   Объявляет — FVector3d FramePoint = ExtrudeFrameForGizmoWorldSpace.ToFramePoint(CurrentPosition);
661   Записывает в FramePoint.Y значение 0
662   Объявляет — FTransform NewTransform(FQuat(ExtrudeFrameForGizmoWorldSpace.Rotation), ExtrudeFrameForGizmoWorldSpace.FromFramePoint(FramePoint));
664   Вызывает ExtrudeFrameGizmo->ReinitializeGizmoTransform(NewTransform)
666 Вызывает UpdateGizmoVisibility()
668 Если (bIsRunning)
670   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667888"></a>

## UPolyEditExtrudeEdgeActivity::ResetParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 674 · function

```
void UPolyEditExtrudeEdgeActivity::ResetParams()
```

AST · строки 674–678

```
676 Записывает в SingleDirectionVectorWorldSpace значение ExtrudeFrameForGizmoWorldSpace.X() * Settings->Distance
677 Записывает в ParamsInWorldExtrudeFrame значение FVector3d::UnitX() * Settings->Distance
```

<a id="sym-667889"></a>

## UPolyEditExtrudeEdgeActivity::RecalculateGizmoExtrudeFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 680 · function

```
void UPolyEditExtrudeEdgeActivity::RecalculateGizmoExtrudeFrame()
```

AST · строки 680–716

```
682 Объявляет — using namespace PolyEditExtrudeEdgeActivityLocals;
683 Объявляет — using namespace UE::Geometry;
689 Объявляет — TArray<FExtrudeBoundaryEdges::FNewVertSourceData> NewVertData;
690 Объявляет — TMap<int32, FIndex2i> EidToIndicesIntoNewVerts;
691 Вызывает FExtrudeBoundaryEdges::GetInputEdgePairings( *ActivityContext->CurrentMesh, SelectedEids, Settings->bUseUnselectedForFrames, NewVertData, EidToIndicesIntoNewVerts)
695 Если (!ensure(!NewVertData.IsEmpty()))
697   Завершает вызов без значения
700 Объявляет — FExtrudeBoundaryEdges::FExtrudeFrame ExtrudeFrame;
701 Вызывает FExtrudeBoundaryEdges::GetExtrudeFrame( *ActivityContext->CurrentMesh, NewVertData[0].SourceVid, NewVertData[0].SourceEidPair.A, NewVertData[0].SourceEidPair.B, ExtrudeFrame, Settings->bAdjustToExtrudeEvenly ? MAX_VERT_MOVEMENT_ADJUSTMENT_SCALE : 1.0)
708 Записывает в ExtrudeFrameForGizmoMeshSpace значение ExtrudeFrame
713 Записывает в ExtrudeFrameForGizmoWorldSpace значение FFrame3d( CurrentMeshTransform.TransformPosition(ExtrudeFrameForGizmoMeshSpace.Frame.Origin), CurrentMeshTransform.TransformRotation(FQuat(ExtrudeFrameForGizmoMeshSpace.Frame.Rotation)))
```

<a id="sym-667890"></a>

## UPolyEditExtrudeEdgeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 718 · function

```
void UPolyEditExtrudeEdgeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 718–732

```
720 Объявляет — using namespace PolyEditExtrudeEdgeActivityLocals;
722 Если (bIsRunning)
726   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
727   Вызывает PDI->DrawLine(ExtrudeFrameForGizmoWorldSpace.Origin, ExtrudeFrameForGizmoWorldSpace.FromFramePoint(FVector3d(1000, 0, 0)), ExtrudeFrameLineColor, SDPG_Foreground, ExtrudeFrameLineThickness, 1.0, true)
```

<a id="sym-667891"></a>

## UPolyEditExtrudeEdgeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.cpp, строка 734 · function

```
void UPolyEditExtrudeEdgeActivity::Tick(float DeltaTime)
```

AST · строки 734–736

```
735 Пустое тело функции.
```

<a id="sym-667892"></a>

## UPolyEditExtrudeEdgeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 83 · prototype

```
void UPolyEditExtrudeEdgeActivity::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0668.md#sym-667861)

Комментарий исходника

```
IInteractiveToolActivity
```

<a id="sym-667893"></a>

## UPolyEditExtrudeEdgeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 84 · prototype

```
void UPolyEditExtrudeEdgeActivity::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667877)

<a id="sym-667894"></a>

## UPolyEditExtrudeEdgeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 85 · prototype

```
bool UPolyEditExtrudeEdgeActivity::CanStart() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667878)

<a id="sym-667895"></a>

## UPolyEditExtrudeEdgeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 86 · prototype

```
EToolActivityStartResult UPolyEditExtrudeEdgeActivity::Start()
```

[Разбор связанной реализации](symbols-0668.md#sym-667871)

<a id="sym-667896"></a>

## UPolyEditExtrudeEdgeActivity::IsRunning

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 87 · function

```
bool UPolyEditExtrudeEdgeActivity::IsRunning() const
```

AST · строки 87–87

```
87 Возвращает bIsRunning
```

<a id="sym-667897"></a>

## UPolyEditExtrudeEdgeActivity::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 88 · function

```
bool UPolyEditExtrudeEdgeActivity::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-667898"></a>

## UPolyEditExtrudeEdgeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 89 · prototype

```
bool UPolyEditExtrudeEdgeActivity::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667879)

<a id="sym-667899"></a>

## UPolyEditExtrudeEdgeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 90 · prototype

```
EToolActivityEndResult UPolyEditExtrudeEdgeActivity::End(EToolShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667874)

<a id="sym-667900"></a>

## UPolyEditExtrudeEdgeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 91 · prototype

```
void UPolyEditExtrudeEdgeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667890)

<a id="sym-667901"></a>

## UPolyEditExtrudeEdgeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 92 · prototype

```
void UPolyEditExtrudeEdgeActivity::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667891)

<a id="sym-667902"></a>

## UPolyEditExtrudeEdgeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 95 · prototype

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPolyEditExtrudeEdgeActivity::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0668.md#sym-667860)

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-667903"></a>

## UPolyEditExtrudeEdgeActivity::ApplyExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 121 · prototype

```
void UPolyEditExtrudeEdgeActivity::ApplyExtrude()
```

[Разбор связанной реализации](symbols-0668.md#sym-667875)

<a id="sym-667904"></a>

## UPolyEditExtrudeEdgeActivity::EndInternal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 122 · prototype

```
void UPolyEditExtrudeEdgeActivity::EndInternal()
```

[Разбор связанной реализации](symbols-0668.md#sym-667876)

<a id="sym-667905"></a>

## UPolyEditExtrudeEdgeActivity::UpdateGizmosFromCurrentParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 132 · prototype

```
void UPolyEditExtrudeEdgeActivity::UpdateGizmosFromCurrentParams()
```

[Разбор связанной реализации](symbols-0668.md#sym-667886)

<a id="sym-667906"></a>

## UPolyEditExtrudeEdgeActivity::UpdateDistanceFromParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 133 · prototype

```
void UPolyEditExtrudeEdgeActivity::UpdateDistanceFromParams()
```

[Разбор связанной реализации](symbols-0668.md#sym-667885)

<a id="sym-667907"></a>

## UPolyEditExtrudeEdgeActivity::ConvertToNewDirectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 134 · prototype

```
void UPolyEditExtrudeEdgeActivity::ConvertToNewDirectionMode(bool bToSingleDirection)
```

[Разбор связанной реализации](symbols-0668.md#sym-667887)

<a id="sym-667908"></a>

## UPolyEditExtrudeEdgeActivity::ResetParams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 135 · prototype

```
void UPolyEditExtrudeEdgeActivity::ResetParams()
```

[Разбор связанной реализации](symbols-0668.md#sym-667888)

<a id="sym-667909"></a>

## UPolyEditExtrudeEdgeActivity::RecalculateGizmoExtrudeFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 137 · prototype

```
void UPolyEditExtrudeEdgeActivity::RecalculateGizmoExtrudeFrame()
```

[Разбор связанной реализации](symbols-0668.md#sym-667889)

<a id="sym-667910"></a>

## UPolyEditExtrudeEdgeActivity::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 138 · prototype

```
void UPolyEditExtrudeEdgeActivity::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0668.md#sym-667880)

<a id="sym-667911"></a>

## UPolyEditExtrudeEdgeActivity::GatherSelectedEids

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 144 · prototype

```
void UPolyEditExtrudeEdgeActivity::GatherSelectedEids()
```

[Разбор связанной реализации](symbols-0668.md#sym-667881)

<a id="sym-667912"></a>

## UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditExtrudeEdgeActivity.h, строка 147 · prototype

```
void UPolyEditExtrudeEdgeActivity::UpdateDrawnPreviewEdges()
```

[Разбор связанной реализации](symbols-0668.md#sym-667882)

<a id="sym-667913"></a>

## PolyEditInsertEdgeActivityLocals::GetSharedBoundary

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 23 · prototype

```
bool PolyEditInsertEdgeActivityLocals::GetSharedBoundary(const FGroupTopology & Topology,const FGroupEdgeInserter::FGroupEdgeSplitPoint & StartPoint,int32 StartTopologyID,bool bStartIsCorner,const FGroupEdgeInserter::FGroupEdgeSplitPoint & EndPoint,int32 EndTopologyID,bool bEndIsCorner,int32 & GroupIDOut,int32 & BoundaryIndexOut)
```

[Разбор связанной реализации](symbols-0668.md#sym-667940)

<a id="sym-667914"></a>

## PolyEditInsertEdgeActivityLocals::DoesBoundaryContainPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 27 · prototype

```
bool PolyEditInsertEdgeActivityLocals::DoesBoundaryContainPoint(const FGroupTopology & Topology,const FGroupTopology::FGroupBoundary & Boundary,int32 PointTopologyID,bool bPointIsCorner)
```

[Разбор связанной реализации](symbols-0668.md#sym-667941)

<a id="sym-667915"></a>

## UPolyEditInsertEdgeActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 33 · function

```
TUniquePtr<FDynamicMeshOperator> UPolyEditInsertEdgeActivity::MakeNewOperator()
```

AST · строки 33–58

```
35 Объявляет — TUniquePtr<FGroupEdgeInsertionOp> Op = MakeUnique<FGroupEdgeInsertionOp>();
37 Записывает в Op->OriginalMesh значение ComputeStartMesh
38 Записывает в Op->OriginalTopology значение ComputeStartTopology
39 Вызывает Op->SetTransform(TargetTransform)
41 Если (Settings->InsertionMode == EGroupEdgeInsertionMode::PlaneCut)
43   Записывает в Op->Mode значение FGroupEdgeInserter::EInsertionMode::PlaneCut
45 Иначе
47   Записывает в Op->Mode значение FGroupEdgeInserter::EInsertionMode::Retriangulate
50 Записывает в Op->VertexTolerance значение Settings->VertexTolerance
52 Записывает в Op->StartPoint значение StartPoint
53 Записывает в Op->EndPoint значение EndPoint
54 Записывает в Op->CommonGroupID значение CommonGroupID
55 Записывает в Op->CommonBoundaryIndex значение CommonBoundaryIndex
57 Возвращает Op
```

<a id="sym-667916"></a>

## UPolyEditInsertEdgeActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 60 · function

```
void UPolyEditInsertEdgeActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 60–104

```
62 Вызывает Super::Setup(ParentToolIn)
65 Записывает в Settings значение NewObject<UGroupEdgeInsertionProperties>(this)
66 Вызывает Settings->RestoreProperties(ParentTool.Get())
67 Вызывает AddToolPropertySource(Settings)
68 Вызывает SetToolPropertySourceEnabled(Settings, false)
69 Вызывает Settings->GetOnModified().AddUObject(this, &UPolyEditInsertEdgeActivity::OnPropertyModified)
72 Записывает в ExistingEdgesRenderer.LineColor значение FLinearColor::Red
73 Записывает в ExistingEdgesRenderer.LineThickness значение 2.0
74 Записывает в PreviewEdgeRenderer.LineColor значение FLinearColor::Green
75 Записывает в PreviewEdgeRenderer.LineThickness значение 4.0
76 Записывает в PreviewEdgeRenderer.PointColor значение FLinearColor::Green
77 Записывает в PreviewEdgeRenderer.PointSize значение 8.0
78 Записывает в PreviewEdgeRenderer.bDepthTested значение false
81 Записывает в TopologySelectorSettings.bEnableEdgeHits значение true
82 Записывает в TopologySelectorSettings.bEnableCornerHits значение true
83 Записывает в TopologySelectorSettings.bEnableFaceHits значение false
86 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
87 Вызывает ClickBehavior->Initialize(this)
88 Вызывает ParentTool->AddInputBehavior(ClickBehavior)
89 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
90 Вызывает HoverBehavior->Initialize(this)
91 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
93 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
96 Записывает в TopologySelector значение ActivityContext->SelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()
98 Вызывает ActivityContext->OnUndoRedo.AddWeakLambda(this, [this](bool bGroupTopologyModified) { UpdateComputeInputs(); ToolState = EState::GettingStart; ClearPreview(true); })
```

<a id="sym-667917"></a>

## UPolyEditInsertEdgeActivity::Setup::__anonfc1834780102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 99 · function

```
UPolyEditInsertEdgeActivity::Setup::__anonfc1834780102(bool bGroupTopologyModified)
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [this]
100 Вызывает UpdateComputeInputs()
101 Записывает в ToolState значение EState::GettingStart
102 Вызывает ClearPreview(true)
```

<a id="sym-667918"></a>

## UPolyEditInsertEdgeActivity::UpdateComputeInputs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 106 · function

```
void UPolyEditInsertEdgeActivity::UpdateComputeInputs()
```

AST · строки 106–114

```
108 Записывает в ComputeStartMesh значение MakeShared<FDynamicMesh3>(*ActivityContext->CurrentMesh)
110 Объявляет — TSharedPtr<FGroupTopology> NonConstTopology = MakeShared<FGroupTopology>(*ActivityContext->CurrentTopology);
111 Вызывает NonConstTopology->RetargetOnClonedMesh(ComputeStartMesh.Get())
113 Записывает в ComputeStartTopology значение NonConstTopology
```

<a id="sym-667919"></a>

## UPolyEditInsertEdgeActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 117 · function

```
void UPolyEditInsertEdgeActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 117–133

```
119 Если (bIsRunning)
121   Вызывает End(ShutdownType)
124 Вызывает Settings->SaveProperties(ParentTool.Get())
125 Вызывает Settings->GetOnModified().Clear()
127 Вызывает TopologySelector.Reset()
128 Записывает в Settings значение nullptr
129 Вызывает ActivityContext->OnUndoRedo.RemoveAll(this)
130 Записывает в ActivityContext значение nullptr
132 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-667920"></a>

## UPolyEditInsertEdgeActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 135 · function

```
EToolActivityStartResult UPolyEditInsertEdgeActivity::Start()
```

AST · строки 135–167

```
137 Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("InsertEdgeActivityDescription", "Click two points on the boundary of a face to " "insert a new edge between the points and split the face."), EToolMessageLevel::UserNotification)
142 Вызывает SetToolPropertySourceEnabled(Settings, true)
145 Если (!ActivityContext->SelectionMechanic->GetActiveSelection().IsEmpty())
147   Вызывает ActivityContext->SelectionMechanic->BeginChange()
148   Вызывает ActivityContext->SelectionMechanic->ClearSelection()
149   Вызывает ParentTool->GetToolManager()->EmitObjectChange(ActivityContext->SelectionMechanic, ActivityContext->SelectionMechanic->EndChange(), LOCTEXT("ClearSelection", "Clear Selection"))
153 Записывает в TargetTransform значение ActivityContext->Preview->PreviewMesh->GetTransform()
155 Вызывает UpdateComputeInputs()
156 Вызывает SetupPreview()
158 Записывает в ToolState значение EState::GettingStart
159 Записывает в bLastComputeSucceeded значение false
161 Записывает в bIsRunning значение true
164 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginInsertEdgeActivity", "Begin Insert Edge"))
166 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667921"></a>

## UPolyEditInsertEdgeActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 169 · function

```
EToolActivityEndResult UPolyEditInsertEdgeActivity::End(EToolShutdownType ShutdownType)
```

AST · строки 169–193

```
171 Если (!bIsRunning)
173   Возвращает EToolActivityEndResult::ErrorDuringEnd
176 Вызывает SetToolPropertySourceEnabled(Settings, false)
177 Вызывает Settings->GetOnModified().Clear()
179 Вызывает ActivityContext->Preview->OnOpCompleted.RemoveAll(this)
180 Вызывает ActivityContext->Preview->OnMeshUpdated.RemoveAll(this)
181 Записывает в ToolState значение EState::GettingStart
184 Вызывает ClearPreview(true)
185 Вызывает ActivityContext->Preview->ClearOpFactory()
187 Вызывает LatestOpTopologyResult.Reset()
188 Вызывает LatestOpChangedTids.Reset()
190 Записывает в bIsRunning значение false
192 Возвращает CanAccept() ? EToolActivityEndResult::Completed : EToolActivityEndResult::Cancelled
```

<a id="sym-667922"></a>

## UPolyEditInsertEdgeActivity::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 195 · function

```
void UPolyEditInsertEdgeActivity::SetupPreview()
```

AST · строки 195–236

```
197 Вызывает ActivityContext->Preview->ChangeOpFactory(this)
201 Вызывает ActivityContext->Preview->OnOpCompleted.AddWeakLambda(this, [this](const FDynamicMeshOperator* UncastOp) { const FGroupEdgeInsertionOp* Op = static_cast<const FGroupEdgeInsertionOp*>(UncastOp); LatestOpTopologyResult.Reset(); LatestOpChangedTids.Reset(); PreviewEdges.Reset(); // See if this compute is actually outdated, i.e. we changed the mesh // out from under it. if (Op->OriginalMesh != ComputeStartMesh) { bLastComputeSucceeded = false; return; } bLastComputeSucceeded = Op->bSucceeded; if (bLastComputeSucceeded) { Op->GetEdgeLocations(PreviewEdges); LatestOpTopologyResult = Op->ResultTopology; LatestOpChangedTids = Op->ChangedTids; } })
230 Вызывает ActivityContext->Preview->OnMeshUpdated.AddWeakLambda(this, [this](UMeshOpPreviewWithBackgroundCompute*) { if (!bLastComputeSucceeded) { ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get()); } })
```

<a id="sym-667923"></a>

## UPolyEditInsertEdgeActivity::SetupPreview::__anonfc1834780202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 201 · function

```
UPolyEditInsertEdgeActivity::SetupPreview::__anonfc1834780202(const FDynamicMeshOperator* UncastOp)
```

Лямбда AST · строки 201–224

```
201 Захват лямбды — [this]
202 Объявляет — const FGroupEdgeInsertionOp* Op = static_cast<const FGroupEdgeInsertionOp*>(UncastOp);
204 Вызывает LatestOpTopologyResult.Reset()
205 Вызывает LatestOpChangedTids.Reset()
206 Вызывает PreviewEdges.Reset()
210 Если (Op->OriginalMesh != ComputeStartMesh)
212   Записывает в bLastComputeSucceeded значение false
213   Завершает вызов без значения
216 Записывает в bLastComputeSucceeded значение Op->bSucceeded
218 Если (bLastComputeSucceeded)
220   Вызывает Op->GetEdgeLocations(PreviewEdges)
221   Записывает в LatestOpTopologyResult значение Op->ResultTopology
222   Записывает в LatestOpChangedTids значение Op->ChangedTids
```

<a id="sym-667924"></a>

## UPolyEditInsertEdgeActivity::SetupPreview::__anonfc1834780302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 230 · function

```
UPolyEditInsertEdgeActivity::SetupPreview::__anonfc1834780302(UMeshOpPreviewWithBackgroundCompute*)
```

Лямбда AST · строки 230–235

```
230 Захват лямбды — [this]
231 Если (!bLastComputeSucceeded)
233   Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
```

<a id="sym-667925"></a>

## UPolyEditInsertEdgeActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 238 · function

```
bool UPolyEditInsertEdgeActivity::CanStart() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 238–241

```
240 Возвращает true
```

<a id="sym-667926"></a>

## UPolyEditInsertEdgeActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 243 · function

```
void UPolyEditInsertEdgeActivity::Tick(float DeltaTime)
```

AST · строки 243–294

```
245 Если (ToolState == EState::WaitingForInsertComplete && ActivityContext->Preview->HaveValidResult())
247   Если (bLastComputeSucceeded)
249     Объявляет — FDynamicMeshChangeTracker ChangeTracker(ActivityContext->CurrentMesh.Get());
250     Вызывает ChangeTracker.BeginChange()
251     Вызывает ChangeTracker.SaveTriangles(*LatestOpChangedTids, true /*bSaveVertices*/)
254     Вызывает ActivityContext->CurrentMesh->Copy(*ActivityContext->Preview->PreviewMesh->GetMesh(), true, true, true, true)
257     Записывает в *ActivityContext->CurrentTopology значение *LatestOpTopologyResult
258     Вызывает ActivityContext->CurrentTopology->RetargetOnClonedMesh(ActivityContext->CurrentMesh.Get())
260     Вызывает UpdateComputeInputs()
263     Объявляет — FGroupTopologySelection EmptySelection;
264     Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(LOCTEXT("EdgeInsertionTransactionName", "Edge Insertion"), ChangeTracker.EndChange(), EmptySelection)
267     Записывает в ToolState значение EState::GettingStart
269     Если (Settings->bContinuousInsertion)
273       Объявляет — FVector3d PreviewPoint;
274       Если (GetHoveredItem(LastEndPointWorldRay, StartPoint, StartTopologyID, bStartIsCorner, PreviewPoint))
276         Вызывает PreviewPoints.Reset()
277         Вызывает PreviewPoints.Add(PreviewPoint)
278         Записывает в ToolState значение EState::GettingEnd
280         Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FGroupEdgeInsertionFirstPointChange>(CurrentChangeStamp), PolyEditInsertEdgeActivityLocals::GroupEdgeStartTransactionName)
286   Иначе
288     Записывает в ToolState значение PreviewPoints.Num() > 0 ? EState::GettingEnd : EState::GettingStart
291   Вызывает PreviewEdges.Reset()
```

<a id="sym-667927"></a>

## UPolyEditInsertEdgeActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 296 · function

```
void UPolyEditInsertEdgeActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 296–328

```
298 Вызывает ParentTool->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
301 Объявляет — FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
302 Вызывает ExistingEdgesRenderer.BeginFrame(RenderAPI, RenderCameraState)
303 Вызывает ExistingEdgesRenderer.SetTransform(TargetTransform)
305 Перебор — for (const FGroupTopology::FGroupEdge& Edge : ActivityContext->CurrentTopology->Edges)
307   Объявляет — FVector3d A, B;
308   Перебор — for (int32 eid : Edge.Span.Edges)
310     Вызывает ActivityContext->CurrentMesh->GetEdgeV(eid, A, B)
311     Вызывает ExistingEdgesRenderer.DrawLine(A, B)
314 Вызывает ExistingEdgesRenderer.EndFrame()
317 Вызывает PreviewEdgeRenderer.BeginFrame(RenderAPI, RenderCameraState)
318 Вызывает PreviewEdgeRenderer.SetTransform(TargetTransform)
319 Перебор — for (const TPair<FVector3d, FVector3d>& EdgeVerts : PreviewEdges)
321   Вызывает PreviewEdgeRenderer.DrawLine(EdgeVerts.Key, EdgeVerts.Value)
323 Перебор — for (const FVector3d& Point : PreviewPoints)
325   Вызывает PreviewEdgeRenderer.DrawPoint(Point)
327 Вызывает PreviewEdgeRenderer.EndFrame()
```

<a id="sym-667928"></a>

## UPolyEditInsertEdgeActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 330 · function

```
bool UPolyEditInsertEdgeActivity::CanAccept() const
```

Результат определяет оператор != для левого операнда ToolState и правого операнда EState::WaitingForInsertComplete.

AST · строки 330–333

```
332 Возвращает ToolState != EState::WaitingForInsertComplete
```

<a id="sym-667929"></a>

## UPolyEditInsertEdgeActivity::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 335 · function

```
void UPolyEditInsertEdgeActivity::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 335–342

```
337 Вызывает PreviewEdges.Reset()
341 Вызывает ClearPreview(false)
```

<a id="sym-667930"></a>

## UPolyEditInsertEdgeActivity::ClearPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 344 · function

```
void UPolyEditInsertEdgeActivity::ClearPreview(bool bClearDrawnElements)
```

AST · строки 344–362

```
346 Вызывает ActivityContext->Preview->CancelCompute()
347 Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
348 Записывает в bShowingBaseMesh значение true
350 Если (bClearDrawnElements)
352   Вызывает PreviewEdges.Reset()
353   Вызывает PreviewPoints.Reset()
357   Если (!ensure(ToolState != EState::GettingEnd))
359     Записывает в ToolState значение EState::GettingStart
```

<a id="sym-667931"></a>

## UPolyEditInsertEdgeActivity::ConditionallyUpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 368 · function

```
void UPolyEditInsertEdgeActivity::ConditionallyUpdatePreview(const FGroupEdgeInserter::FGroupEdgeSplitPoint & NewEndPoint,int32 NewEndTopologyID,bool bNewEndIsCorner,int32 NewCommonGroupID,int32 NewBoundaryIndex)
```

AST · строки 368–400

```
372 Если (bShowingBaseMesh || bEndIsCorner != bNewEndIsCorner || EndTopologyID != NewEndTopologyID || EndPoint.bIsVertex != NewEndPoint.bIsVertex || EndPoint.ElementID != NewEndPoint.ElementID || (!NewEndPoint.bIsVertex && NewEndPoint.EdgeTValue != EndPoint.EdgeTValue) || CommonGroupID != NewCommonGroupID || CommonBoundaryIndex != NewBoundaryIndex)
379   Записывает в EndPoint значение NewEndPoint
380   Записывает в EndTopologyID значение NewEndTopologyID
381   Записывает в bEndIsCorner значение bNewEndIsCorner
382   Записывает в CommonGroupID значение NewCommonGroupID
383   Записывает в CommonBoundaryIndex значение NewBoundaryIndex
387   Если (bStartIsCorner)
389     Вызывает GetCornerTangent(StartTopologyID, CommonGroupID, CommonBoundaryIndex, StartPoint.Tangent)
391   Если (bEndIsCorner)
393     Вызывает GetCornerTangent(EndTopologyID, CommonGroupID, CommonBoundaryIndex, EndPoint.Tangent)
396   Записывает в bShowingBaseMesh значение false
397   Вызывает PreviewEdges.Reset()
398   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667932"></a>

## UPolyEditInsertEdgeActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 402 · function

```
FInputRayHit UPolyEditInsertEdgeActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 402–454

```
404 Объявляет — FInputRayHit Hit;
409 Если (!bIsRunning)
411   Возвращает Hit
414 Выбор ветви — switch (ToolState)
416   Ветка EState::WaitingForInsertComplete
417     Выходит из ближайшего цикла или switch — break;
419   Ветка EState::GettingStart
421     Вызывает PreviewPoints.Reset()
422     Объявляет — FVector3d RayPoint;
423     Если (TopologyHitTest(PressPos.WorldRay, RayPoint))
425       Записывает в Hit значение FInputRayHit(PressPos.WorldRay.GetParameter((FVector)RayPoint))
427     Выходит из ближайшего цикла или switch — break;
429   Ветка EState::GettingEnd
431     Объявляет — FVector3d RayPoint;
432     Объявляет — FRay3d LocalRay;
433     Если (TopologyHitTest(PressPos.WorldRay, RayPoint, &LocalRay))
435       Записывает в Hit значение FInputRayHit(PressPos.WorldRay.GetParameter((FVector)RayPoint))
437     Иначе
442       Объявляет — double RayT = 0;
443       Объявляет — int32 Tid = FDynamicMesh3::InvalidID;
444       Если (ActivityContext->MeshSpatial->FindNearestHitTriangle(LocalRay, RayT, Tid))
446         Записывает в Hit значение FInputRayHit(RayT)
449     Выходит из ближайшего цикла или switch — break;
453 Возвращает Hit
```

<a id="sym-667933"></a>

## UPolyEditInsertEdgeActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 456 · function

```
bool UPolyEditInsertEdgeActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 456–540

```
458 Объявляет — using namespace PolyEditInsertEdgeActivityLocals;
460 Если (!bIsRunning)
462   Возвращает false
465 Выбор ветви — switch (ToolState)
467   Ветка EState::WaitingForInsertComplete
468     Возвращает false
470   Ветка EState::GettingStart
473     Вызывает PreviewPoints.Reset()
474     Объявляет — FVector3d PreviewPoint;
475     Если (GetHoveredItem(DevicePos.WorldRay, StartPoint, StartTopologyID, bStartIsCorner, PreviewPoint))
477       Вызывает PreviewPoints.Add(PreviewPoint)
478       Возвращает true
480     Возвращает false
482   Ветка EState::GettingEnd
486     Если (!ensure(PreviewPoints.Num() > 0))
488       Записывает в ToolState значение EState::GettingStart
489       Вызывает ClearPreview(true)
490       Возвращает false
493     Вызывает PreviewPoints.SetNum(1)
497     Объявляет — FGroupEdgeInserter::FGroupEdgeSplitPoint SnappedPoint;
498     Объявляет — int32 PointTopologyID, GroupID, BoundaryIndex;
499     Объявляет — bool bPointIsCorner;
500     Объявляет — FVector3d PreviewPoint;
501     Объявляет — FRay3d LocalRay;
502     Если (GetHoveredItem(DevicePos.WorldRay, SnappedPoint, PointTopologyID, bPointIsCorner, PreviewPoint, &LocalRay))
505       Если (!(SnappedPoint.bIsVertex == StartPoint.bIsVertex && SnappedPoint.ElementID == StartPoint.ElementID) && GetSharedBoundary(*ActivityContext->CurrentTopology, StartPoint, StartTopologyID, bStartIsCorner, SnappedPoint, PointTopologyID, bPointIsCorner, GroupID, BoundaryIndex))
509         Вызывает ConditionallyUpdatePreview(SnappedPoint, PointTopologyID, bPointIsCorner, GroupID, BoundaryIndex)
511       Иначе
513         Вызывает PreviewEdges.Reset()
515       Вызывает PreviewPoints.Add(PreviewPoint)
517       Возвращает true
522     Если (!bShowingBaseMesh)
524       Вызывает ClearPreview(false)
526     Вызывает PreviewEdges.Reset()
527     Объявляет — double RayT = 0;
528     Объявляет — int32 Tid = FDynamicMesh3::InvalidID;
529     Если (ActivityContext->MeshSpatial->FindNearestHitTriangle(LocalRay, RayT, Tid))
531       Вызывает PreviewEdges.Emplace(PreviewPoints[0], LocalRay.PointAt(RayT))
532       Возвращает true
534     Возвращает false
538 Вызывает check(false)
539 Возвращает false
```

<a id="sym-667934"></a>

## UPolyEditInsertEdgeActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 542 · function

```
void UPolyEditInsertEdgeActivity::OnEndHover()
```

AST · строки 542–560

```
544 Если (!bIsRunning)
546   Завершает вызов без значения
548 Выбор ветви — switch (ToolState)
550   Ветка EState::WaitingForInsertComplete
551   Ветка EState::GettingStart
552     Вызывает ClearPreview(true)
553     Выходит из ближайшего цикла или switch — break;
554   Ветка EState::GettingEnd
556     Вызывает ClearPreview(false)
557     Вызывает PreviewPoints.SetNum(1)
558     Вызывает PreviewEdges.Reset()
```

<a id="sym-667935"></a>

## UPolyEditInsertEdgeActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 562 · function

```
FInputRayHit UPolyEditInsertEdgeActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 562–590

```
564 Объявляет — FInputRayHit Hit;
567 Если (!bIsRunning)
569   Возвращает Hit
572 Выбор ветви — switch (ToolState)
574   Ветка EState::WaitingForInsertComplete
575     Выходит из ближайшего цикла или switch — break;
578   Ветка EState::GettingStart
579   Ветка EState::GettingEnd
581     Объявляет — FVector3d RayPoint;
582     Если (TopologyHitTest(ClickPos.WorldRay, RayPoint))
584       Записывает в Hit значение FInputRayHit(ClickPos.WorldRay.GetParameter((FVector)RayPoint))
586     Выходит из ближайшего цикла или switch — break;
589 Возвращает Hit
```

<a id="sym-667936"></a>

## UPolyEditInsertEdgeActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 592 · function

```
void UPolyEditInsertEdgeActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 592–647

```
594 Объявляет — using namespace PolyEditInsertEdgeActivityLocals;
596 Выбор ветви — switch (ToolState)
598   Ветка EState::WaitingForInsertComplete
599     Выходит из ближайшего цикла или switch — break;
601   Ветка EState::GettingStart
604     Объявляет — FVector3d PreviewPoint;
605     Если (GetHoveredItem(ClickPos.WorldRay, StartPoint, StartTopologyID, bStartIsCorner, PreviewPoint))
607       Вызывает PreviewPoints.Reset()
608       Вызывает PreviewPoints.Add(PreviewPoint)
609       Записывает в ToolState значение EState::GettingEnd
611       Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(PolyEditInsertEdgeActivityLocals::GroupEdgeStartTransactionName)
612       Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FGroupEdgeInsertionFirstPointChange>(CurrentChangeStamp), PolyEditInsertEdgeActivityLocals::GroupEdgeStartTransactionName)
614       Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
616     Выходит из ближайшего цикла или switch — break;
618   Ветка EState::GettingEnd
622     Объявляет — FVector3d PreviewPoint;
623     Объявляет — FGroupEdgeInserter::FGroupEdgeSplitPoint SnappedPoint;
624     Объявляет — int32 PointTopologyID, GroupID, BoundaryIndex;
625     Объявляет — bool bPointIsCorner;
626     Если (GetHoveredItem(ClickPos.WorldRay, SnappedPoint, PointTopologyID, bPointIsCorner, PreviewPoint))
629       Если (!(SnappedPoint.bIsVertex == StartPoint.bIsVertex && SnappedPoint.ElementID == StartPoint.ElementID) && GetSharedBoundary(*ActivityContext->CurrentTopology, StartPoint, StartTopologyID, bStartIsCorner, SnappedPoint, PointTopologyID, bPointIsCorner, GroupID, BoundaryIndex))
633         Вызывает ConditionallyUpdatePreview(SnappedPoint, PointTopologyID, bPointIsCorner, GroupID, BoundaryIndex)
634         Записывает в ToolState значение EState::WaitingForInsertComplete
636       Иначе
638         Вызывает ClearPreview(false)
642     Записывает в LastEndPointWorldRay значение ClickPos.WorldRay
644     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-667937"></a>

## UPolyEditInsertEdgeActivity::TopologyHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 649 · function

```
bool UPolyEditInsertEdgeActivity::TopologyHitTest(const FRay & WorldRay,FVector3d & RayPositionOut,FRay3d * LocalRayOut)
```

AST · строки 649–670

```
652 Объявляет — FRay3d LocalRay((FVector3d)TargetTransform.InverseTransformPosition(WorldRay.Origin), (FVector3d)TargetTransform.InverseTransformVector(WorldRay.Direction), false);
655 Если (LocalRayOut)
657   Записывает в *LocalRayOut значение LocalRay
660 Объявляет — FGroupTopologySelection Selection;
661 Объявляет — FVector3d Position, Normal;
662 Записывает в TopologySelectorSettings.bHitBackFaces значение ActivityContext->SelectionMechanic->Properties->bHitBackFaces
663 Если (TopologySelector->FindSelectedElement(TopologySelectorSettings, LocalRay, Selection, Position, Normal))
666   Записывает в RayPositionOut значение TargetTransform.TransformPosition(Position)
667   Возвращает true
669 Возвращает false
```

<a id="sym-667938"></a>

## UPolyEditInsertEdgeActivity::GetHoveredItem

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 672 · function

```
bool UPolyEditInsertEdgeActivity::GetHoveredItem(const FRay & WorldRay,FGroupEdgeInserter::FGroupEdgeSplitPoint & PointOut,int32 & TopologyElementIDOut,bool & bIsCornerOut,FVector3d & PositionOut,FRay3d * LocalRayOut)
```

AST · строки 672–771

```
677 Записывает в TopologyElementIDOut значение FDynamicMesh3::InvalidID
678 Записывает в PointOut.ElementID значение FDynamicMesh3::InvalidID
681 Объявляет — FRay3d LocalRay((FVector3d)TargetTransform.InverseTransformPosition(WorldRay.Origin), (FVector3d)TargetTransform.InverseTransformVector(WorldRay.Direction), false);
683 Если (LocalRayOut)
685   Записывает в *LocalRayOut значение LocalRay
687 Объявляет — FGroupTopologySelection Selection;
688 Объявляет — FVector3d Position, Normal;
689 Объявляет — int32 EdgeSegmentID;
690 Записывает в TopologySelectorSettings.bHitBackFaces значение ActivityContext->SelectionMechanic->Properties->bHitBackFaces
691 Если (!TopologySelector->FindSelectedElement( TopologySelectorSettings, LocalRay, Selection, Position, Normal, &EdgeSegmentID))
694   Возвращает false
696 Иначе
696   Если (Selection.SelectedCornerIDs.Num() > 0)
699     Записывает в TopologyElementIDOut значение Selection.GetASelectedCornerID()
700     Записывает в bIsCornerOut значение true
701     Записывает в PointOut.bIsVertex значение true
702     Записывает в PointOut.ElementID значение ActivityContext->CurrentTopology->GetCornerVertexID(TopologyElementIDOut)
706     Записывает в PositionOut значение ActivityContext->CurrentMesh->GetVertex(PointOut.ElementID)
708   Иначе
711     Вызывает check(Selection.SelectedEdgeIDs.Num() > 0)
713     Записывает в TopologyElementIDOut значение Selection.GetASelectedEdgeID()
714     Записывает в bIsCornerOut значение false
716     Объявляет — const FGroupTopology::FGroupEdge& GroupEdge = ActivityContext->CurrentTopology->Edges[TopologyElementIDOut];
718     Объявляет — int32 Eid = GroupEdge.Span.Edges[EdgeSegmentID];
719     Объявляет — int32 StartVid = GroupEdge.Span.Vertices[EdgeSegmentID];
720     Объявляет — int32 EndVid = GroupEdge.Span.Vertices[EdgeSegmentID + 1];
721     Объявляет — FVector3d StartVert = ActivityContext->CurrentMesh->GetVertex(StartVid);
722     Объявляет — FVector3d EndVert = ActivityContext->CurrentMesh->GetVertex(EndVid);
723     Объявляет — FVector3d EdgeVector = EndVert - StartVert;
724     Объявляет — double EdgeLength = EdgeVector.Length();
725     Вызывает check(EdgeLength > 0)
727     Записывает в PointOut.Tangent значение EdgeVector / EdgeLength
729     Объявляет — FRay EdgeRay((FVector)StartVert, (FVector)PointOut.Tangent, true);
730     Объявляет — float DistDownEdge = EdgeRay.GetParameter((FVector)Position);
733     Если (DistDownEdge <= Settings->VertexTolerance)
735       Записывает в PointOut.bIsVertex значение true
736       Записывает в PointOut.ElementID значение StartVid
737       Записывает в PositionOut значение StartVert
738       Если (EdgeSegmentID > 0)
741         Обновляет PointOut.Tangent операцией += с UE::Geometry::Normalized(StartVert - ActivityContext->CurrentMesh->GetVertex(GroupEdge.Span.Vertices[EdgeSegmentID - 1]))
743         Вызывает UE::Geometry::Normalize(PointOut.Tangent)
746     Иначе
746       Если (abs(DistDownEdge - EdgeLength) <= Settings->VertexTolerance)
748         Записывает в PointOut.bIsVertex значение true
749         Записывает в PointOut.ElementID значение EndVid
750         Записывает в PositionOut значение EndVert
751         Если (EdgeSegmentID + 2 < GroupEdge.Span.Vertices.Num())
753           Обновляет PointOut.Tangent операцией += с UE::Geometry::Normalized( ActivityContext->CurrentMesh->GetVertex(GroupEdge.Span.Vertices[EdgeSegmentID + 2]) - EndVert)
755           Вызывает UE::Geometry::Normalize(PointOut.Tangent)
758       Иначе
760         Записывает в PointOut.bIsVertex значение false
761         Записывает в PointOut.ElementID значение Eid
762         Записывает в PointOut.EdgeTValue значение DistDownEdge / EdgeLength
763         Записывает в PositionOut значение (FVector3d)EdgeRay.PointAt(DistDownEdge)
764         Если (ActivityContext->CurrentMesh->GetEdgeV(Eid).A != StartVid)
766           Записывает в PointOut.EdgeTValue значение 1 - PointOut.EdgeTValue
770 Возвращает true
```

<a id="sym-667939"></a>

## UPolyEditInsertEdgeActivity::GetCornerTangent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 773 · function

```
void UPolyEditInsertEdgeActivity::GetCornerTangent(int32 CornerID,int32 GroupID,int32 BoundaryIndex,FVector3d & TangentOut)
```

AST · строки 773–803

```
775 Записывает в TangentOut значение FVector3d::Zero()
777 Объявляет — int32 CornerVid = ActivityContext->CurrentTopology->GetCornerVertexID(CornerID);
778 Вызывает check(CornerVid != FDynamicMesh3::InvalidID)
780 Объявляет — const FGroupTopology::FGroup* Group = ActivityContext->CurrentTopology->FindGroupByID(GroupID);
781 Вызывает check(Group && BoundaryIndex >= 0 && BoundaryIndex < Group->Boundaries.Num())
783 Объявляет — const FGroupTopology::FGroupBoundary& Boundary = Group->Boundaries[BoundaryIndex];
784 Объявляет — TArray<FVector3d> AdjacentPoints;
785 Перебор — for (int32 GroupEdgeID : Boundary.GroupEdges)
787   Объявляет — TArray<int32> Vertices = ActivityContext->CurrentTopology->Edges[GroupEdgeID].Span.Vertices;
788   Если (Vertices[0] == CornerVid)
790     Вызывает AdjacentPoints.Add(ActivityContext->CurrentMesh->GetVertex(Vertices[1]))
792   Иначе
792     Если (Vertices.Last() == CornerVid)
794       Вызывает AdjacentPoints.Add(ActivityContext->CurrentMesh->GetVertex(Vertices[Vertices.Num()-2]))
797 Вызывает check(AdjacentPoints.Num() == 2)
799 Объявляет — FVector3d CornerPosition = ActivityContext->CurrentMesh->GetVertex(CornerVid);
800 Записывает в TangentOut значение UE::Geometry::Normalized(CornerPosition - AdjacentPoints[0])
801 Обновляет TangentOut операцией += с UE::Geometry::Normalized(AdjacentPoints[1] - CornerPosition)
802 Вызывает UE::Geometry::Normalize(TangentOut)
```

<a id="sym-667940"></a>

## PolyEditInsertEdgeActivityLocals::GetSharedBoundary

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 805 · function

```
bool PolyEditInsertEdgeActivityLocals::GetSharedBoundary(const FGroupTopology & Topology,const FGroupEdgeInserter::FGroupEdgeSplitPoint & StartPoint,int32 StartTopologyID,bool bStartIsCorner,const FGroupEdgeInserter::FGroupEdgeSplitPoint & EndPoint,int32 EndTopologyID,bool bEndIsCorner,int32 & GroupIDOut,int32 & BoundaryIndexOut)
```

AST · строки 805–903

```
825 Записывает в GroupIDOut значение FDynamicMesh3::InvalidID
826 Записывает в BoundaryIndexOut значение FDynamicMesh3::InvalidID
828 Объявляет — TArray<TPair<int32, int32>> CandidateGroupIDsAndBoundaryIndices;
829 Если (bStartIsCorner)
832   Объявляет — const FGroupTopology::FCorner& StartCorner = Topology.Corners[StartTopologyID];
833   Перебор — for (int32 GroupID : StartCorner.NeighbourGroupIDs)
835     Объявляет — const FGroupTopology::FGroup* Group = Topology.FindGroupByID(GroupID);
836     Цикл — for (int32 i = 0; i < Group->Boundaries.Num(); ++i)
838       Объявляет — const FGroupTopology::FGroupBoundary& Boundary = Group->Boundaries[i];
839       Если (DoesBoundaryContainPoint(Topology, Boundary, EndTopologyID, bEndIsCorner) && DoesBoundaryContainPoint(Topology, Boundary, StartTopologyID, bStartIsCorner))
842         Вызывает CandidateGroupIDsAndBoundaryIndices.Emplace(GroupID, i)
843         Выходит из ближайшего цикла или switch — break;
848 Иначе
851   Объявляет — const FGroupTopology::FGroupEdge& GroupEdge = Topology.Edges[StartTopologyID];
852   Объявляет — const FGroupTopology::FGroup* Group = Topology.FindGroupByID(GroupEdge.Groups.A);
853   Цикл — for (int32 i = 0; i < Group->Boundaries.Num(); ++i)
855     Объявляет — const FGroupTopology::FGroupBoundary& Boundary = Group->Boundaries[i];
857     Если (DoesBoundaryContainPoint(Topology, Boundary, EndTopologyID, bEndIsCorner) && DoesBoundaryContainPoint(Topology, Boundary, StartTopologyID, bStartIsCorner))
860       Вызывает CandidateGroupIDsAndBoundaryIndices.Emplace(GroupEdge.Groups.A, i)
861       Выходит из ближайшего цикла или switch — break;
864   Если (GroupEdge.Groups.B != FDynamicMesh3::InvalidID)
866     Записывает в Group значение Topology.FindGroupByID(GroupEdge.Groups.B)
867     Цикл — for (int32 i = 0; i < Group->Boundaries.Num(); ++i)
869       Объявляет — const FGroupTopology::FGroupBoundary& Boundary = Group->Boundaries[i];
871       Если (DoesBoundaryContainPoint(Topology, Boundary, EndTopologyID, bEndIsCorner) && DoesBoundaryContainPoint(Topology, Boundary, StartTopologyID, bStartIsCorner))
874         Вызывает CandidateGroupIDsAndBoundaryIndices.Emplace(GroupEdge.Groups.B, i)
875         Выходит из ближайшего цикла или switch — break;
881 Если (CandidateGroupIDsAndBoundaryIndices.Num() == 0)
883   Возвращает false
887 Если (CandidateGroupIDsAndBoundaryIndices.Num() > 1)
889   Перебор — for (const TPair<int32, int32>& GroupIDBoundaryIdxPair : CandidateGroupIDsAndBoundaryIndices)
891     Если (Topology.FindGroupByID(GroupIDBoundaryIdxPair.Key)->Boundaries.Num() == 1)
893       Записывает в GroupIDOut значение GroupIDBoundaryIdxPair.Key
894       Записывает в BoundaryIndexOut значение 0
895       Возвращает true
900 Записывает в GroupIDOut значение CandidateGroupIDsAndBoundaryIndices[0].Key
901 Записывает в BoundaryIndexOut значение CandidateGroupIDsAndBoundaryIndices[0].Value
902 Возвращает true
```

<a id="sym-667941"></a>

## PolyEditInsertEdgeActivityLocals::DoesBoundaryContainPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 905 · function

```
bool PolyEditInsertEdgeActivityLocals::DoesBoundaryContainPoint(const FGroupTopology & Topology,const FGroupTopology::FGroupBoundary & Boundary,int32 PointTopologyID,bool bPointIsCorner)
```

AST · строки 905–923

```
908 Перебор — for (int32 GroupEdgeID : Boundary.GroupEdges)
910   Если (!bPointIsCorner && GroupEdgeID == PointTopologyID)
912     Возвращает true
915   Объявляет — const FGroupTopology::FGroupEdge& GroupEdge = Topology.Edges[GroupEdgeID];
916   Если (bPointIsCorner && (GroupEdge.EndpointCorners.A == PointTopologyID || GroupEdge.EndpointCorners.B == PointTopologyID))
919     Возвращает true
922 Возвращает false
```

<a id="sym-667942"></a>

## FGroupEdgeInsertionFirstPointChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeActivity.cpp, строка 925 · function

```
void FGroupEdgeInsertionFirstPointChange::Revert(UObject * Object)
```

AST · строки 925–936

```
927 Объявляет — UPolyEditInsertEdgeActivity* Activity = Cast<UPolyEditInsertEdgeActivity>(Object);
929 Вызывает check(Activity->ToolState == UPolyEditInsertEdgeActivity::EState::GettingEnd || Activity->ToolState == UPolyEditInsertEdgeActivity::EState::WaitingForInsertComplete)
931 Записывает в Activity->ToolState значение UPolyEditInsertEdgeActivity::EState::GettingStart
933 Вызывает Activity->ClearPreview(true)
935 Записывает в bHaveDoneUndo значение true
```

<a id="sym-667943"></a>

## UPolyEditInsertEdgeLoopActivity::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 23 · function

```
TUniquePtr<FDynamicMeshOperator> UPolyEditInsertEdgeLoopActivity::MakeNewOperator()
```

AST · строки 23–78

```
25 Объявляет — TUniquePtr<FEdgeLoopInsertionOp> Op = MakeUnique<FEdgeLoopInsertionOp>();
27 Записывает в Op->OriginalMesh значение ComputeStartMesh
28 Записывает в Op->OriginalTopology значение ComputeStartTopology
29 Вызывает Op->SetTransform(TargetTransform)
31 Если (Settings->InsertionMode == EEdgeLoopInsertionMode::PlaneCut)
33   Записывает в Op->Mode значение FGroupEdgeInserter::EInsertionMode::PlaneCut
35 Иначе
37   Записывает в Op->Mode значение FGroupEdgeInserter::EInsertionMode::Retriangulate
40 Записывает в Op->VertexTolerance значение Settings->VertexTolerance
42 Если (!ensure(InputGroupEdgeID >= 0))
44   Возвращает Op
46 Записывает в Op->GroupEdgeID значение InputGroupEdgeID
48 Записывает в Op->StartCornerID значение Settings->bFlipOffsetDirection ? Op->OriginalTopology->Edges[Op->GroupEdgeID].EndpointCorners.B : Op->OriginalTopology->Edges[Op->GroupEdgeID].EndpointCorners.A
53 Если (Settings->PositionMode == EEdgeLoopPositioningMode::Even)
55   Объявляет — int32 NumLoops = Settings->NumLoops;
56   Цикл — for (int32 i = 0; i < NumLoops; ++i)
58     Вызывает Op->InputLengths.Add((i + 1.0) / (NumLoops + 1.0))
61 Иначе
61   Если (Settings->bInteractive)
63     Вызывает Op->InputLengths.Add(InteractiveInputLength)
65   Иначе
65     Если (Settings->PositionMode == EEdgeLoopPositioningMode::ProportionOffset)
67       Вызывает Op->InputLengths.Add(Settings->ProportionOffset)
69     Иначе
71       Вызывает Op->InputLengths.Add(Settings->DistanceOffset)
74 Записывает в Op->bInputsAreProportions значение (Settings->PositionMode == EEdgeLoopPositioningMode::Even || Settings->PositionMode == EEdgeLoopPositioningMode::ProportionOffset)
77 Возвращает Op
```

<a id="sym-667944"></a>

## UPolyEditInsertEdgeLoopActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 80 · function

```
void UPolyEditInsertEdgeLoopActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 80–124

```
82 Вызывает Super::Setup(ParentToolIn)
85 Записывает в Settings значение NewObject<UEdgeLoopInsertionProperties>(this)
86 Вызывает Settings->RestoreProperties(ParentTool.Get())
87 Вызывает AddToolPropertySource(Settings)
88 Вызывает SetToolPropertySourceEnabled(Settings, false)
89 Вызывает Settings->GetOnModified().AddUObject(this, &UPolyEditInsertEdgeLoopActivity::OnPropertyModified)
92 Записывает в PreviewEdgeRenderer.LineColor значение FLinearColor::Green
93 Записывает в PreviewEdgeRenderer.LineThickness значение 2.0
94 Записывает в PreviewEdgeRenderer.bDepthTested значение false
97 Записывает в ProblemTopologyRenderer.LineColor значение FLinearColor::Red
98 Записывает в ProblemTopologyRenderer.LineThickness значение 3.0
99 Записывает в ProblemTopologyRenderer.DepthBias значение 1.0
100 Записывает в ProblemTopologyRenderer.bDepthTested значение false
102 Записывает в TopologySelectorSettings.bEnableEdgeHits значение true
103 Записывает в TopologySelectorSettings.bEnableFaceHits значение false
104 Записывает в TopologySelectorSettings.bEnableCornerHits значение false
107 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
108 Вызывает ClickBehavior->Initialize(this)
109 Вызывает ParentTool->AddInputBehavior(ClickBehavior, this)
110 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
111 Вызывает HoverBehavior->Initialize(this)
112 Вызывает ParentTool->AddInputBehavior(HoverBehavior, this)
114 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
117 Записывает в TopologySelector значение ActivityContext->SelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()
119 Вызывает ActivityContext->OnUndoRedo.AddWeakLambda(this, [this](bool bGroupTopologyModified) { UpdateComputeInputs(); ClearPreview(); })
```

<a id="sym-667945"></a>

## UPolyEditInsertEdgeLoopActivity::Setup::__anoneea5ac320102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 120 · function

```
UPolyEditInsertEdgeLoopActivity::Setup::__anoneea5ac320102(bool bGroupTopologyModified)
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [this]
121 Вызывает UpdateComputeInputs()
122 Вызывает ClearPreview()
```

<a id="sym-667946"></a>

## UPolyEditInsertEdgeLoopActivity::UpdateComputeInputs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 126 · function

```
void UPolyEditInsertEdgeLoopActivity::UpdateComputeInputs()
```

AST · строки 126–134

```
128 Записывает в ComputeStartMesh значение MakeShared<FDynamicMesh3>(*ActivityContext->CurrentMesh)
130 Объявляет — TSharedPtr<FGroupTopology> NonConstTopology = MakeShared<FGroupTopology>(*ActivityContext->CurrentTopology);
131 Вызывает NonConstTopology->RetargetOnClonedMesh(ComputeStartMesh.Get())
133 Записывает в ComputeStartTopology значение NonConstTopology
```

<a id="sym-667947"></a>

## UPolyEditInsertEdgeLoopActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 136 · function

```
void UPolyEditInsertEdgeLoopActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 136–153

```
138 Если (bIsRunning)
140   Вызывает End(ShutdownType)
143 Вызывает Settings->SaveProperties(ParentTool.Get())
144 Вызывает Settings->GetOnModified().Clear()
146 Вызывает TopologySelector.Reset()
147 Записывает в Settings значение nullptr
149 Вызывает ActivityContext->OnUndoRedo.RemoveAll(this)
150 Записывает в ActivityContext значение nullptr
152 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-667948"></a>

## UPolyEditInsertEdgeLoopActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 155 · function

```
EToolActivityStartResult UPolyEditInsertEdgeLoopActivity::Start()
```

AST · строки 155–188

```
157 Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("InsertEdgeLoopActivityDescription", "Click an edge to insert an edge loop passing across " "that edge. Edge loops follow a sequence of quad-like polygroups."), EToolMessageLevel::UserNotification)
162 Вызывает SetToolPropertySourceEnabled(Settings, true)
165 Если (!ActivityContext->SelectionMechanic->GetActiveSelection().IsEmpty())
167   Вызывает ActivityContext->SelectionMechanic->BeginChange()
168   Вызывает ActivityContext->SelectionMechanic->ClearSelection()
169   Вызывает ParentTool->GetToolManager()->EmitObjectChange(ActivityContext->SelectionMechanic, ActivityContext->SelectionMechanic->EndChange(), LOCTEXT("ClearSelection", "Clear Selection"))
173 Записывает в TargetTransform значение ActivityContext->Preview->PreviewMesh->GetTransform()
175 Вызывает UpdateComputeInputs()
176 Вызывает SetupPreview()
178 Записывает в bWaitingForInsertionCompletion значение false
179 Записывает в bLastComputeSucceeded значение false
180 Записывает в InputGroupEdgeID значение FDynamicMesh3::InvalidID
182 Записывает в bIsRunning значение true
185 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginInsertEdgeLoopActivity", "Begin Insert Edge Loop"))
187 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667949"></a>

## UPolyEditInsertEdgeLoopActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 190 · function

```
EToolActivityEndResult UPolyEditInsertEdgeLoopActivity::End(EToolShutdownType ShutdownType)
```

AST · строки 190–208

```
192 Если (!bIsRunning)
194   Возвращает EToolActivityEndResult::ErrorDuringEnd
197 Вызывает SetToolPropertySourceEnabled(Settings, false)
198 Вызывает Settings->GetOnModified().Clear()
200 Вызывает ActivityContext->Preview->OnOpCompleted.RemoveAll(this)
201 Вызывает ActivityContext->Preview->OnMeshUpdated.RemoveAll(this)
202 Вызывает ClearPreview()
203 Вызывает ActivityContext->Preview->ClearOpFactory()
205 Записывает в bIsRunning значение false
207 Возвращает CanAccept() ? EToolActivityEndResult::Completed : EToolActivityEndResult::Cancelled
```

<a id="sym-667950"></a>

## UPolyEditInsertEdgeLoopActivity::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 210 · function

```
void UPolyEditInsertEdgeLoopActivity::SetupPreview()
```

AST · строки 210–273

```
212 Вызывает ActivityContext->Preview->ChangeOpFactory(this)
217 Вызывает ActivityContext->Preview->OnOpCompleted.AddWeakLambda(this, [this](const FDynamicMeshOperator* UncastOp) { const FEdgeLoopInsertionOp* Op = static_cast<const FEdgeLoopInsertionOp*>(UncastOp); LatestOpTopologyResult.Reset(); PreviewEdges.Reset(); LatestOpChangedTids.Reset(); // See if this compute is actually outdated, i.e. we changed the mesh // out from under it. if (Op->OriginalMesh != ComputeStartMesh) { bLastComputeSucceeded = false; return; } bLastComputeSucceeded = Op->bSucceeded; if (bLastComputeSucceeded) { Op->GetLoopEdgeLocations(PreviewEdges); LatestOpTopologyResult = Op->ResultTopology; LatestOpChangedTids = Op->ChangedTids; } // Regardless of success, extract things for highlighting any non-quads that stopped our loop. ProblemTopologyEdges.Reset(); ProblemTopologyVerts.Reset(); for (int32 GroupEdgeID : Op->ProblemGroupEdgeIDs) { for (int32 Eid : ActivityContext->CurrentTopology->GetGroupEdgeEdges(GroupEdgeID)) { TPair<FVector3d, FVector3d> Endpoints; ActivityContext->CurrentMesh->GetEdgeV(Eid, Endpoints.Key, Endpoints.Value); ProblemTopologyEdges.Add(MoveTemp(Endpoints)); } FGroupTopology::FGroupEdge& GroupEdge = ActivityContext->CurrentTopology->Edges[GroupEdgeID]; if (GroupEdge.EndpointCorners.A != FDynamicMesh3::InvalidID) { ProblemTopologyVerts.AddUnique(ActivityContext->CurrentMesh->GetVertex( ActivityContext->CurrentTopology->Corners[GroupEdge.EndpointCorners.A].VertexID)); ProblemTopologyVerts.AddUnique(ActivityContext->CurrentMesh->GetVertex( ActivityContext->CurrentTopology->Corners[GroupEdge.EndpointCorners.B].VertexID)); } } })
267 Вызывает ActivityContext->Preview->OnMeshUpdated.AddWeakLambda(this, [this](UMeshOpPreviewWithBackgroundCompute*) { if (!bLastComputeSucceeded) { ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get()); } })
```

<a id="sym-667951"></a>

## UPolyEditInsertEdgeLoopActivity::SetupPreview::__anoneea5ac320202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 217 · function

```
UPolyEditInsertEdgeLoopActivity::SetupPreview::__anoneea5ac320202(const FDynamicMeshOperator* UncastOp)
```

Лямбда AST · строки 217–261

```
217 Захват лямбды — [this]
218 Объявляет — const FEdgeLoopInsertionOp* Op = static_cast<const FEdgeLoopInsertionOp*>(UncastOp);
220 Вызывает LatestOpTopologyResult.Reset()
221 Вызывает PreviewEdges.Reset()
222 Вызывает LatestOpChangedTids.Reset()
226 Если (Op->OriginalMesh != ComputeStartMesh)
228   Записывает в bLastComputeSucceeded значение false
229   Завершает вызов без значения
232 Записывает в bLastComputeSucceeded значение Op->bSucceeded
234 Если (bLastComputeSucceeded)
236   Вызывает Op->GetLoopEdgeLocations(PreviewEdges)
237   Записывает в LatestOpTopologyResult значение Op->ResultTopology
238   Записывает в LatestOpChangedTids значение Op->ChangedTids
242 Вызывает ProblemTopologyEdges.Reset()
243 Вызывает ProblemTopologyVerts.Reset()
244 Перебор — for (int32 GroupEdgeID : Op->ProblemGroupEdgeIDs)
246   Перебор — for (int32 Eid : ActivityContext->CurrentTopology->GetGroupEdgeEdges(GroupEdgeID))
248     Объявляет — TPair<FVector3d, FVector3d> Endpoints;
249     Вызывает ActivityContext->CurrentMesh->GetEdgeV(Eid, Endpoints.Key, Endpoints.Value)
250     Вызывает ProblemTopologyEdges.Add(MoveTemp(Endpoints))
252   Объявляет — FGroupTopology::FGroupEdge& GroupEdge = ActivityContext->CurrentTopology->Edges[GroupEdgeID];
253   Если (GroupEdge.EndpointCorners.A != FDynamicMesh3::InvalidID)
255     Вызывает ProblemTopologyVerts.AddUnique(ActivityContext->CurrentMesh->GetVertex( ActivityContext->CurrentTopology->Corners[GroupEdge.EndpointCorners.A].VertexID))
257     Вызывает ProblemTopologyVerts.AddUnique(ActivityContext->CurrentMesh->GetVertex( ActivityContext->CurrentTopology->Corners[GroupEdge.EndpointCorners.B].VertexID))
```

<a id="sym-667952"></a>

## UPolyEditInsertEdgeLoopActivity::SetupPreview::__anoneea5ac320302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 267 · function

```
UPolyEditInsertEdgeLoopActivity::SetupPreview::__anoneea5ac320302(UMeshOpPreviewWithBackgroundCompute*)
```

Лямбда AST · строки 267–272

```
267 Захват лямбды — [this]
268 Если (!bLastComputeSucceeded)
270   Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
```

<a id="sym-667953"></a>

## UPolyEditInsertEdgeLoopActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 275 · function

```
bool UPolyEditInsertEdgeLoopActivity::CanStart() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 275–278

```
277 Возвращает true
```

<a id="sym-667954"></a>

## UPolyEditInsertEdgeLoopActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 280 · function

```
void UPolyEditInsertEdgeLoopActivity::Tick(float DeltaTime)
```

AST · строки 280–312

```
283 Если (bWaitingForInsertionCompletion && ActivityContext->Preview->HaveValidResult())
285   Если (bLastComputeSucceeded)
287     Объявляет — FDynamicMeshChangeTracker ChangeTracker(ActivityContext->CurrentMesh.Get());
288     Вызывает ChangeTracker.BeginChange()
289     Вызывает ChangeTracker.SaveTriangles(*LatestOpChangedTids, true /*bSaveVertices*/)
292     Вызывает ActivityContext->CurrentMesh->Copy(*ActivityContext->Preview->PreviewMesh->GetMesh(), true, true, true, true)
295     Записывает в *ActivityContext->CurrentTopology значение *LatestOpTopologyResult
296     Вызывает ActivityContext->CurrentTopology->RetargetOnClonedMesh(ActivityContext->CurrentMesh.Get())
298     Вызывает UpdateComputeInputs()
301     Объявляет — FGroupTopologySelection EmptySelection;
302     Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(LOCTEXT("EdgeLoopInsertionTransactionName", "Edge Loop Insertion"), ChangeTracker.EndChange(), EmptySelection)
306   Вызывает PreviewEdges.Reset()
307   Вызывает ProblemTopologyEdges.Reset()
308   Вызывает ProblemTopologyVerts.Reset()
310   Записывает в bWaitingForInsertionCompletion значение false
```

<a id="sym-667955"></a>

## UPolyEditInsertEdgeLoopActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 314 · function

```
void UPolyEditInsertEdgeLoopActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 314–342

```
316 Вызывает ParentTool->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
319 Вызывает PreviewEdgeRenderer.BeginFrame(RenderAPI, CameraState)
320 Вызывает PreviewEdgeRenderer.SetTransform(TargetTransform)
321 Перебор — for (TPair<FVector3d, FVector3d>& EdgeVerts : PreviewEdges)
323   Вызывает PreviewEdgeRenderer.DrawLine(EdgeVerts.Key, EdgeVerts.Value)
325 Вызывает PreviewEdgeRenderer.EndFrame()
327 Если (Settings->bHighlightProblemGroups)
330   Вызывает ProblemTopologyRenderer.BeginFrame(RenderAPI, CameraState)
331   Вызывает ProblemTopologyRenderer.SetTransform(TargetTransform)
332   Перебор — for (TPair<FVector3d, FVector3d>& EdgeVerts : ProblemTopologyEdges)
334     Вызывает ProblemTopologyRenderer.DrawLine(EdgeVerts.Key, EdgeVerts.Value)
336   Перебор — for (FVector3d& Vert : ProblemTopologyVerts)
338     Вызывает ProblemTopologyRenderer.DrawViewFacingX(Vert, ProblemVertTickWidth)
340   Вызывает ProblemTopologyRenderer.EndFrame()
```

<a id="sym-667956"></a>

## UPolyEditInsertEdgeLoopActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 344 · function

```
bool UPolyEditInsertEdgeLoopActivity::CanAccept() const
```

Возвращает результат применения оператора ! к bWaitingForInsertionCompletion.

AST · строки 344–347

```
346 Возвращает !bWaitingForInsertionCompletion
```

<a id="sym-667957"></a>

## UPolyEditInsertEdgeLoopActivity::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 349 · function

```
void UPolyEditInsertEdgeLoopActivity::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление ClearPreview без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает ClearPreview()
```

<a id="sym-667958"></a>

## UPolyEditInsertEdgeLoopActivity::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 354 · function

```
FInputRayHit UPolyEditInsertEdgeLoopActivity::HitTest(const FRay & WorldRay)
```

AST · строки 354–379

```
356 Объявляет — FInputRayHit Hit;
359 Объявляет — FRay3d LocalRay((FVector3d)TargetTransform.InverseTransformPosition(WorldRay.Origin), (FVector3d)TargetTransform.InverseTransformVector(WorldRay.Direction), false);
361 Объявляет — FGroupTopologySelection Selection;
362 Объявляет — FVector3d Position, Normal;
363 Записывает в TopologySelectorSettings.bHitBackFaces значение ActivityContext->SelectionMechanic->Properties->bHitBackFaces
364 Если (TopologySelector->FindSelectedElement( TopologySelectorSettings, LocalRay, Selection, Position, Normal))
370   Объявляет — int32 GroupEdgeID = Selection.GetASelectedEdgeID();
371   Объявляет — const FGroupTopology::FGroupEdge& GroupEdge = ActivityContext->CurrentTopology->Edges[GroupEdgeID];
372   Если (GroupEdge.EndpointCorners.A != FDynamicMesh3::InvalidID)
374     Записывает в Hit значение FInputRayHit(LocalRay.GetParameter(Position))
378 Возвращает Hit
```

<a id="sym-667959"></a>

## UPolyEditInsertEdgeLoopActivity::UpdateHoveredItem

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 381 · function

```
bool UPolyEditInsertEdgeLoopActivity::UpdateHoveredItem(const FRay & WorldRay)
```

AST · строки 381–475

```
384 Объявляет — FRay3d LocalRay((FVector3d)TargetTransform.InverseTransformPosition(WorldRay.Origin), (FVector3d)TargetTransform.InverseTransformVector(WorldRay.Direction), false);
387 Объявляет — FGroupTopologySelection Selection;
388 Объявляет — FVector3d Position, Normal;
389 Объявляет — int32 EdgeSegmentID;
390 Записывает в TopologySelectorSettings.bHitBackFaces значение ActivityContext->SelectionMechanic->Properties->bHitBackFaces
391 Если (!TopologySelector->FindSelectedElement( TopologySelectorSettings, LocalRay, Selection, Position, Normal, &EdgeSegmentID))
394   Вызывает ClearPreview()
395   Возвращает false
399 Объявляет — int32 GroupEdgeID = Selection.GetASelectedEdgeID();
400 Объявляет — FGroupTopology::FGroupEdge GroupEdge = ActivityContext->CurrentTopology->Edges[GroupEdgeID];
401 Если (GroupEdge.EndpointCorners.A == FDynamicMesh3::InvalidID)
403   Вызывает ClearPreview()
404   Возвращает false
407 Если (Settings->PositionMode == EEdgeLoopPositioningMode::Even)
411   Вызывает ConditionallyUpdatePreview(GroupEdgeID)
412   Возвращает true
414 Если (!Settings->bInteractive)
417   Объявляет — double TotalLength = ActivityContext->CurrentTopology->GetEdgeArcLength(GroupEdgeID);
418   Если (Settings->PositionMode == EEdgeLoopPositioningMode::DistanceOffset)
420     Если (Settings->DistanceOffset > TotalLength || Settings->DistanceOffset <= Settings->VertexTolerance)
422       Вызывает ClearPreview()
423       Возвращает false
426   Иначе
426     Если (Settings->PositionMode == EEdgeLoopPositioningMode::ProportionOffset)
428       Если (abs(Settings->ProportionOffset * TotalLength - TotalLength) <= Settings->VertexTolerance)
430         Вызывает ClearPreview()
431         Возвращает false
435   Вызывает ConditionallyUpdatePreview(GroupEdgeID)
436   Возвращает true
440 Объявляет — double NewInputLength = 0;
441 Объявляет — int32 StartVid = GroupEdge.Span.Vertices[EdgeSegmentID];
442 Объявляет — int32 EndVid = GroupEdge.Span.Vertices[EdgeSegmentID + 1];
443 Объявляет — FVector3d StartVert = ActivityContext->CurrentMesh->GetVertex(StartVid);
444 Объявляет — FVector3d EndVert = ActivityContext->CurrentMesh->GetVertex(EndVid);
446 Объявляет — FRay EdgeRay((FVector)StartVert, (FVector)(EndVert - StartVert), false);
448 Объявляет — double DistDownEdge = EdgeRay.GetParameter((FVector)Position);
450 Объявляет — TArray<double> PerVertexLengths;
451 Объявляет — double TotalLength = ActivityContext->CurrentTopology->GetEdgeArcLength(GroupEdgeID, &PerVertexLengths);
453 Записывает в NewInputLength значение PerVertexLengths[EdgeSegmentID] + DistDownEdge
454 Если (Settings->bFlipOffsetDirection)
457   Записывает в NewInputLength значение TotalLength - NewInputLength
462 Если (NewInputLength <= Settings->VertexTolerance || (Settings->PositionMode == EEdgeLoopPositioningMode::ProportionOffset && abs(NewInputLength - TotalLength) <= Settings->VertexTolerance))
466   Вызывает ClearPreview()
467   Возвращает false
469 Если (Settings->PositionMode == EEdgeLoopPositioningMode::ProportionOffset)
471   Обновляет NewInputLength операцией /= с TotalLength
473 Вызывает ConditionallyUpdatePreview(GroupEdgeID, &NewInputLength)
474 Возвращает true
```

<a id="sym-667960"></a>

## UPolyEditInsertEdgeLoopActivity::ClearPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 477 · function

```
void UPolyEditInsertEdgeLoopActivity::ClearPreview()
```

AST · строки 477–485

```
479 Вызывает ActivityContext->Preview->CancelCompute()
480 Вызывает ActivityContext->Preview->PreviewMesh->UpdatePreview(ActivityContext->CurrentMesh.Get())
481 Записывает в InputGroupEdgeID значение FDynamicMesh3::InvalidID
482 Вызывает PreviewEdges.Reset()
483 Вызывает ProblemTopologyEdges.Reset()
484 Вызывает ProblemTopologyVerts.Reset()
```

<a id="sym-667961"></a>

## UPolyEditInsertEdgeLoopActivity::ConditionallyUpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 491 · function

```
void UPolyEditInsertEdgeLoopActivity::ConditionallyUpdatePreview(int32 NewGroupID,double * NewInteractiveInputLength)
```

AST · строки 491–505

```
493 Если (InputGroupEdgeID != NewGroupID || (NewInteractiveInputLength && Settings->PositionMode != EEdgeLoopPositioningMode::Even && *NewInteractiveInputLength != InteractiveInputLength))
497   Записывает в InputGroupEdgeID значение NewGroupID
498   Если (NewInteractiveInputLength)
500     Записывает в InteractiveInputLength значение *NewInteractiveInputLength
502   Вызывает PreviewEdges.Reset()
503   Вызывает ActivityContext->Preview->InvalidateResult()
```

<a id="sym-667962"></a>

## UPolyEditInsertEdgeLoopActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 507 · function

```
FInputRayHit UPolyEditInsertEdgeLoopActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 507–518

```
512 Если (bWaitingForInsertionCompletion || !bIsRunning)
514   Возвращает FInputRayHit()
517 Возвращает HitTest(PressPos.WorldRay)
```

<a id="sym-667963"></a>

## UPolyEditInsertEdgeLoopActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 520 · function

```
bool UPolyEditInsertEdgeLoopActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 520–528

```
522 Если (bWaitingForInsertionCompletion || !bIsRunning)
524   Возвращает false
527 Возвращает UpdateHoveredItem(DevicePos.WorldRay)
```

<a id="sym-667964"></a>

## UPolyEditInsertEdgeLoopActivity::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 530 · function

```
void UPolyEditInsertEdgeLoopActivity::OnEndHover()
```

AST · строки 530–547

```
543 Если (bIsRunning && !bWaitingForInsertionCompletion)
545   Вызывает ClearPreview()
```

<a id="sym-667965"></a>

## UPolyEditInsertEdgeLoopActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 549 · function

```
FInputRayHit UPolyEditInsertEdgeLoopActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 549–558

```
551 Объявляет — FInputRayHit Hit;
552 Если (bWaitingForInsertionCompletion || !bIsRunning)
554   Возвращает Hit
557 Возвращает HitTest(ClickPos.WorldRay)
```

<a id="sym-667966"></a>

## UPolyEditInsertEdgeLoopActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsertEdgeLoopActivity.cpp, строка 560 · function

```
void UPolyEditInsertEdgeLoopActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 560–572

```
562 Если (bWaitingForInsertionCompletion)
564   Завершает вызов без значения
567 Если (UpdateHoveredItem(ClickPos.WorldRay))
569   Записывает в bWaitingForInsertionCompletion значение true
```

<a id="sym-667967"></a>

## UPolyEditInsetOutsetActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 27 · function

```
void UPolyEditInsetOutsetActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 27–45

```
29 Вызывает Super::Setup(ParentToolIn)
31 Записывает в Settings значение NewObject<UPolyEditInsetOutsetProperties>()
32 Вызывает Settings->RestoreProperties(ParentTool.Get())
33 Вызывает AddToolPropertySource(Settings)
34 Вызывает SetToolPropertySourceEnabled(Settings, false)
37 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
38 Вызывает ClickBehavior->Initialize(this)
39 Вызывает ParentTool->AddInputBehavior(ClickBehavior)
40 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
41 Вызывает HoverBehavior->Initialize(this)
42 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
44 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
```

<a id="sym-667968"></a>

## UPolyEditInsetOutsetActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 47 · function

```
void UPolyEditInsetOutsetActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 47–55

```
49 Вызывает Clear()
50 Вызывает Settings->SaveProperties(ParentTool.Get())
52 Записывает в Settings значение nullptr
53 Записывает в ParentTool значение nullptr
54 Записывает в ActivityContext значение nullptr
```

<a id="sym-667969"></a>

## UPolyEditInsetOutsetActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 57 · function

```
bool UPolyEditInsetOutsetActivity::CanStart() const
```

AST · строки 57–65

```
59 Если (!ActivityContext)
61   Возвращает false
63 Объявляет — const FGroupTopologySelection& Selection = ActivityContext->SelectionMechanic->GetActiveSelection();
64 Возвращает !Selection.SelectedGroupIDs.IsEmpty()
```

<a id="sym-667970"></a>

## UPolyEditInsetOutsetActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 67 · function

```
EToolActivityStartResult UPolyEditInsetOutsetActivity::Start()
```

AST · строки 67–87

```
69 Если (!CanStart())
71   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("InsetOutsetNoSelectionMesssage", "Cannot inset or outset without face selection."), EToolMessageLevel::UserWarning)
74   Возвращает EToolActivityStartResult::FailedStart
77 Вызывает Clear()
78 Если (!BeginInset())
80   Возвращает EToolActivityStartResult::FailedStart
82 Записывает в bIsRunning значение true
84 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginInsetOutsetActivity", "Begin Inset/Outset"))
86 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667971"></a>

## UPolyEditInsetOutsetActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 89 · function

```
bool UPolyEditInsetOutsetActivity::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–92

```
91 Возвращает true
```

<a id="sym-667972"></a>

## UPolyEditInsetOutsetActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 94 · function

```
EToolActivityEndResult UPolyEditInsetOutsetActivity::End(EToolShutdownType ShutdownType)
```

AST · строки 94–115

```
96 Если (!bIsRunning)
98   Вызывает Clear()
99   Возвращает EToolActivityEndResult::ErrorDuringEnd
102 Если (ShutdownType == EToolShutdownType::Cancel)
104   Вызывает Clear()
105   Записывает в bIsRunning значение false
106   Возвращает EToolActivityEndResult::Cancelled
108 Иначе
110   Вызывает ApplyInset()
111   Вызывает Clear()
112   Записывает в bIsRunning значение false
113   Возвращает EToolActivityEndResult::Completed
```

<a id="sym-667973"></a>

## UPolyEditInsetOutsetActivity::BeginInset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 117 · function

```
bool UPolyEditInsetOutsetActivity::BeginInset()
```

AST · строки 117–168

```
119 Объявляет — const FGroupTopologySelection& ActiveSelection = ActivityContext->SelectionMechanic->GetActiveSelection();
120 Объявляет — TArray<int32> ActiveTriangleSelection;
121 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
123 Объявляет — FTransform3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
125 Записывает в EditPreview значение PolyEditActivityUtil::CreatePolyEditPreviewMesh(*ParentTool, *ActivityContext)
126 Объявляет — FTransform3d WorldTranslation, WorldRotateScale;
127 Вызывает EditPreview->ApplyTranslationToPreview(WorldTransform, WorldTranslation, WorldRotateScale)
128 Вызывает EditPreview->InitializeInsetType(ActivityContext->CurrentMesh.Get(), ActiveTriangleSelection, &WorldRotateScale)
131 Вызывает ActivityContext->Preview->PreviewMesh->SetSecondaryBuffersVisibility(false)
134 Объявляет — FDynamicMesh3 InsetHitTargetMesh;
135 Вызывает EditPreview->MakeInsetTypeTargetMesh(InsetHitTargetMesh)
137 Записывает в CurveDistMechanic значение NewObject<USpatialCurveDistanceMechanic>(this)
138 Вызывает CurveDistMechanic->Setup(ParentTool.Get())
139 Записывает в CurveDistMechanic->WorldPointSnapFunc значение [this](const FVector3d& WorldPos, FVector3d& SnapPos) { return ToolSceneQueriesUtil::FindWorldGridSnapPoint(ParentTool.Get(), WorldPos, SnapPos); }
143 Записывает в CurveDistMechanic->CurrentDistance значение 1.0f
145 Объявляет — FMeshBoundaryLoops Loops(&InsetHitTargetMesh);
146 Если (Loops.Loops.Num() == 0)
148   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("InsetOutsetNoBorderMesssage", "Cannot inset or outset when selection has no border."), EToolMessageLevel::UserWarning)
151   Возвращает false
153 Объявляет — TArray<FVector3d> LoopVertices;
154 Вызывает Loops.Loops[0].GetVertices(LoopVertices)
155 Вызывает CurveDistMechanic->InitializePolyLoop(LoopVertices, FTransformSRT3d::Identity())
157 Вызывает SetToolPropertySourceEnabled(Settings, true)
159 Объявляет — float BoundsMaxDim = ActivityContext->CurrentMesh->GetBounds().MaxDim();
160 Если (BoundsMaxDim > 0)
162   Записывает в UVScaleFactor значение 1.0 / BoundsMaxDim
165 Записывает в bPreviewUpdatePending значение true
167 Возвращает true
```

<a id="sym-667974"></a>

## UPolyEditInsetOutsetActivity::BeginInset::__anoncbdac7350102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 140 · function

```
UPolyEditInsetOutsetActivity::BeginInset::__anoncbdac7350102(const FVector3d& WorldPos, FVector3d& SnapPos)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this]
141 Возвращает ToolSceneQueriesUtil::FindWorldGridSnapPoint(ParentTool.Get(), WorldPos, SnapPos)
```

<a id="sym-667975"></a>

## UPolyEditInsetOutsetActivity::ApplyInset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 170 · function

```
void UPolyEditInsetOutsetActivity::ApplyInset()
```

AST · строки 170–197

```
172 Вызывает check(CurveDistMechanic != nullptr && EditPreview != nullptr)
174 Объявляет — const FGroupTopologySelection& ActiveSelection = ActivityContext->SelectionMechanic->GetActiveSelection();
175 Объявляет — TArray<int32> ActiveTriangleSelection;
176 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
178 Объявляет — FInsetMeshRegion Inset(ActivityContext->CurrentMesh.Get());
179 Записывает в Inset.UVScaleFactor значение UVScaleFactor
180 Записывает в Inset.Triangles значение ActiveTriangleSelection
181 Записывает в Inset.InsetDistance значение (Settings->bOutset) ? -CurveDistMechanic->CurrentDistance : CurveDistMechanic->CurrentDistance
183 Записывает в Inset.bReproject значение (Settings->bOutset) ? false : Settings->bReproject
184 Записывает в Inset.Softness значение Settings->Softness
185 Записывает в Inset.bSolveRegionInteriors значение !Settings->bBoundaryOnly
186 Записывает в Inset.AreaCorrection значение Settings->AreaScale
188 Записывает в Inset.ChangeTracker значение MakeUnique<FDynamicMeshChangeTracker>(ActivityContext->CurrentMesh.Get())
189 Вызывает Inset.ChangeTracker->BeginChange()
190 Вызывает Inset.Apply()
192 Вызывает FMeshNormals::QuickComputeVertexNormalsForTriangles(*ActivityContext->CurrentMesh, Inset.AllModifiedTriangles)
195 Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshInsetOutsetChange", "Inset/Outset"), Inset.ChangeTracker->EndChange(), ActiveSelection)
```

<a id="sym-667976"></a>

## UPolyEditInsetOutsetActivity::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 199 · function

```
void UPolyEditInsetOutsetActivity::Clear()
```

AST · строки 199–211

```
201 Если (EditPreview != nullptr)
203   Вызывает EditPreview->Disconnect()
204   Записывает в EditPreview значение nullptr
207 Вызывает ActivityContext->Preview->PreviewMesh->SetSecondaryBuffersVisibility(true)
209 Записывает в CurveDistMechanic значение nullptr
210 Вызывает SetToolPropertySourceEnabled(Settings, false)
```

<a id="sym-667977"></a>

## UPolyEditInsetOutsetActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 213 · function

```
void UPolyEditInsetOutsetActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 213–219

```
215 Если (CurveDistMechanic != nullptr)
217   Вызывает CurveDistMechanic->Render(RenderAPI)
```

<a id="sym-667978"></a>

## UPolyEditInsetOutsetActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 221 · function

```
void UPolyEditInsetOutsetActivity::Tick(float DeltaTime)
```

AST · строки 221–235

```
223 Если (EditPreview && bPreviewUpdatePending)
225   Объявляет — double Sign = Settings->bOutset ? -1.0 : 1.0;
226   Объявляет — bool bReproject = (Settings->bOutset) ? false : Settings->bReproject;
227   Объявляет — double Softness = Settings->Softness;
228   Объявляет — bool bBoundaryOnly = Settings->bBoundaryOnly;
229   Объявляет — double AreaCorrection = Settings->AreaScale;
230   Вызывает EditPreview->UpdateInsetType(Sign * CurveDistMechanic->CurrentDistance, bReproject, Softness, AreaCorrection, bBoundaryOnly)
233   Записывает в bPreviewUpdatePending значение false
```

<a id="sym-667979"></a>

## UPolyEditInsetOutsetActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 237 · function

```
FInputRayHit UPolyEditInsetOutsetActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 237–242

```
239 Объявляет — FInputRayHit OutHit;
240 Записывает в OutHit.bHit значение bIsRunning
241 Возвращает OutHit
```

<a id="sym-667980"></a>

## UPolyEditInsetOutsetActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 244 · function

```
void UPolyEditInsetOutsetActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 244–255

```
246 Если (bIsRunning)
248   Вызывает ApplyInset()
251   Вызывает Clear()
252   Записывает в bIsRunning значение false
253   Вызывает Cast<IToolActivityHost>(ParentTool)->NotifyActivitySelfEnded(this)
```

<a id="sym-667981"></a>

## UPolyEditInsetOutsetActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 257 · function

```
FInputRayHit UPolyEditInsetOutsetActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 257–262

```
259 Объявляет — FInputRayHit OutHit;
260 Записывает в OutHit.bHit значение bIsRunning
261 Возвращает OutHit
```

<a id="sym-667982"></a>

## UPolyEditInsetOutsetActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditInsetOutsetActivity.cpp, строка 264 · function

```
bool UPolyEditInsetOutsetActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 264–269

```
266 Вызывает CurveDistMechanic->UpdateCurrentDistance(DevicePos.WorldRay)
267 Записывает в bPreviewUpdatePending значение true
268 Возвращает bIsRunning
```

<a id="sym-667983"></a>

## UPolyEditPlanarProjectionUVActivity::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 22 · function

```
void UPolyEditPlanarProjectionUVActivity::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 22–40

```
24 Вызывает Super::Setup(ParentToolIn)
26 Записывает в SetUVProperties значение NewObject<UPolyEditSetUVProperties>()
27 Вызывает SetUVProperties->RestoreProperties(ParentTool.Get())
28 Вызывает AddToolPropertySource(SetUVProperties)
29 Вызывает SetToolPropertySourceEnabled(SetUVProperties, false)
32 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
33 Вызывает ClickBehavior->Initialize(this)
34 Вызывает ParentTool->AddInputBehavior(ClickBehavior)
35 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
36 Вызывает HoverBehavior->Initialize(this)
37 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
39 Записывает в ActivityContext значение ParentTool->GetToolManager()->GetContextObjectStore()->FindContext<UPolyEditActivityContext>()
```

<a id="sym-667984"></a>

## UPolyEditPlanarProjectionUVActivity::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 42 · function

```
void UPolyEditPlanarProjectionUVActivity::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 42–50

```
44 Вызывает Clear()
45 Вызывает SetUVProperties->SaveProperties(ParentTool.Get())
47 Записывает в SetUVProperties значение nullptr
48 Записывает в ParentTool значение nullptr
49 Записывает в ActivityContext значение nullptr
```

<a id="sym-667985"></a>

## UPolyEditPlanarProjectionUVActivity::CanStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 52 · function

```
bool UPolyEditPlanarProjectionUVActivity::CanStart() const
```

AST · строки 52–60

```
54 Если (!ActivityContext)
56   Возвращает false
58 Объявляет — const FGroupTopologySelection& Selection = ActivityContext->SelectionMechanic->GetActiveSelection();
59 Возвращает !Selection.SelectedGroupIDs.IsEmpty()
```

<a id="sym-667986"></a>

## UPolyEditPlanarProjectionUVActivity::Start

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 62 · function

```
EToolActivityStartResult UPolyEditPlanarProjectionUVActivity::Start()
```

AST · строки 62–82

```
64 Если (!CanStart())
66   Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnSetUVsFailedMesssage", "Cannot set UVs without face selection."), EToolMessageLevel::UserWarning)
69   Возвращает EToolActivityStartResult::FailedStart
72 Вызывает Clear()
73 Вызывает BeginSetUVs()
74 Записывает в bIsRunning значение true
76 Вызывает ParentTool->GetToolManager()->DisplayMessage( LOCTEXT("OnBeginSetUVsMessage", "Click on the face to Set UVs"), EToolMessageLevel::UserMessage)
79 Вызывает ActivityContext->EmitActivityStart(LOCTEXT("BeginSetUVsActivity", "Begin Set UVs"))
81 Возвращает EToolActivityStartResult::Running
```

<a id="sym-667987"></a>

## UPolyEditPlanarProjectionUVActivity::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 84 · function

```
bool UPolyEditPlanarProjectionUVActivity::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–87

```
86 Возвращает false
```

<a id="sym-667988"></a>

## UPolyEditPlanarProjectionUVActivity::End

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 89 · function

```
EToolActivityEndResult UPolyEditPlanarProjectionUVActivity::End(EToolShutdownType)
```

AST · строки 89–96

```
91 Вызывает Clear()
92 Объявляет — EToolActivityEndResult ToReturn = bIsRunning ? EToolActivityEndResult::Cancelled : EToolActivityEndResult::ErrorDuringEnd;
94 Записывает в bIsRunning значение false
95 Возвращает ToReturn
```

<a id="sym-667989"></a>

## UPolyEditPlanarProjectionUVActivity::BeginSetUVs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 98 · function

```
void UPolyEditPlanarProjectionUVActivity::BeginSetUVs()
```

AST · строки 98–142

```
100 Объявляет — using namespace UE::Geometry::PolyEditActivityUtil;
102 Объявляет — TArray<int32> ActiveTriangleSelection;
103 Объявляет — const FGroupTopologySelection& ActiveSelection = ActivityContext->SelectionMechanic->GetActiveSelection();
104 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
106 Объявляет — FTransform3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
108 Записывает в EditPreview значение PolyEditActivityUtil::CreatePolyEditPreviewMesh(*ParentTool, *ActivityContext)
109 Объявляет — FTransform3d WorldTranslation, WorldRotateScale;
110 Вызывает EditPreview->ApplyTranslationToPreview(WorldTransform, WorldTranslation, WorldRotateScale)
111 Вызывает EditPreview->InitializeStaticType(ActivityContext->CurrentMesh.Get(), ActiveTriangleSelection, &WorldRotateScale)
113 Вызывает UpdatePolyEditPreviewMaterials(*ParentTool, *ActivityContext, *EditPreview, (SetUVProperties->bShowMaterial) ? EPreviewMaterialType::SourceMaterials : EPreviewMaterialType::UVMaterial)
115 Записывает в CurrentPreviewMaterial значение SetUVProperties->bShowMaterial ? EPreviewMaterialType::SourceMaterials : EPreviewMaterialType::UVMaterial
118 Объявляет — FDynamicMesh3 StaticHitTargetMesh;
119 Вызывает EditPreview->MakeInsetTypeTargetMesh(StaticHitTargetMesh)
122 Вызывает ActivityContext->Preview->PreviewMesh->SetSecondaryBuffersVisibility(false)
124 Записывает в SurfacePathMechanic значение NewObject<UCollectSurfacePathMechanic>(this)
125 Вызывает SurfacePathMechanic->Setup(ParentTool.Get())
126 Вызывает SurfacePathMechanic->InitializeMeshSurface(MoveTemp(StaticHitTargetMesh))
127 Вызывает SurfacePathMechanic->SetFixedNumPointsMode(2)
128 Записывает в SurfacePathMechanic->bSnapToTargetMeshVertices значение true
129 Объявляет — double SnapTol = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD();
130 Записывает в SurfacePathMechanic->SpatialSnapPointsFunc значение [this, SnapTol](FVector3d Position1, FVector3d Position2) { return ToolSceneQueriesUtil::PointSnapQuery(this->CameraState, Position1, Position2, SnapTol); }
135 Записывает в ActiveSelectionBounds значение FAxisAlignedBox3d::Empty()
136 Перебор — for (int tid : ActiveTriangleSelection)
138   Вызывает ActiveSelectionBounds.Contain(ActivityContext->CurrentMesh->GetTriBounds(tid))
141 Вызывает SetToolPropertySourceEnabled(SetUVProperties, true)
```

<a id="sym-667990"></a>

## UPolyEditPlanarProjectionUVActivity::BeginSetUVs::__anona17b97f40102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 131 · function

```
UPolyEditPlanarProjectionUVActivity::BeginSetUVs::__anona17b97f40102(FVector3d Position1, FVector3d Position2)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this, SnapTol]
132 Возвращает ToolSceneQueriesUtil::PointSnapQuery(this->CameraState, Position1, Position2, SnapTol)
```

<a id="sym-667991"></a>

## UPolyEditPlanarProjectionUVActivity::UpdateSetUVS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 144 · function

```
void UPolyEditPlanarProjectionUVActivity::UpdateSetUVS()
```

AST · строки 144–182

```
147 Объявляет — FFrame3d WorldPlanarFrame = SurfacePathMechanic->PreviewPathPoint;
148 Объявляет — FFrame3d LocalPlanarFrame;
149 Объявляет — double UVScale = 1.0 / ActiveSelectionBounds.MaxDim();
150 Объявляет — FTransformSRT3d WorldTransform = EditPreview->GetTransform();
151 Если (SurfacePathMechanic->HitPath.Num() == 1)
153   Вызывает SurfacePathMechanic->InitializePlaneSurface(WorldPlanarFrame)
155   Объявляет — FVector3d Delta = WorldPlanarFrame.Origin - SurfacePathMechanic->HitPath[0].Origin;
156   Объявляет — double Dist = UE::Geometry::Normalize(Delta);
157   Обновляет UVScale операцией *= с FMathd::Lerp(1.0, 25.0, Dist / ActiveSelectionBounds.MaxDim())
158   Записывает в WorldPlanarFrame значение SurfacePathMechanic->HitPath[0]
159   Объявляет — FVector3d WorldNormal = WorldPlanarFrame.Z();
160   Объявляет — FVector3d LocalNormal = WorldTransform.InverseTransformNormal(WorldNormal);
161   Записывает в LocalPlanarFrame значение FFrame3d(WorldTransform.InverseTransformPosition(WorldPlanarFrame.Origin), LocalNormal)
162   Вызывает LocalPlanarFrame.ConstrainedAlignAxis(0, WorldTransform.InverseTransformVector(Delta), LocalPlanarFrame.Z())
164 Иначе
166   Объявляет — FVector3d WorldNormal = WorldPlanarFrame.Z();
167   Объявляет — FVector3d LocalNormal = WorldTransform.InverseTransformNormal(WorldNormal);
168   Записывает в LocalPlanarFrame значение FFrame3d(WorldTransform.InverseTransformPosition(WorldPlanarFrame.Origin), LocalNormal)
171 Вызывает EditPreview->UpdateStaticType([&](FDynamicMesh3& Mesh) { FDynamicMeshEditor Editor(&Mesh); TArray<int32> AllTriangles; for (int32 tid : Mesh.TriangleIndicesItr()) { AllTriangles.Add(tid); } Editor.SetTriangleUVsFromProjection(AllTriangles, LocalPlanarFrame, UVScale, FVector2f::Zero(), false); }, false)
```

<a id="sym-667992"></a>

## UPolyEditPlanarProjectionUVActivity::UpdateSetUVS::__anona17b97f40202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 172 · function

```
UPolyEditPlanarProjectionUVActivity::UpdateSetUVS::__anona17b97f40202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 172–180

```
171 Захват лямбды — [&]
173 Объявляет — FDynamicMeshEditor Editor(&Mesh);
174 Объявляет — TArray<int32> AllTriangles;
175 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
177   Вызывает AllTriangles.Add(tid)
179 Вызывает Editor.SetTriangleUVsFromProjection(AllTriangles, LocalPlanarFrame, UVScale, FVector2f::Zero(), false)
```

<a id="sym-667993"></a>

## UPolyEditPlanarProjectionUVActivity::ApplySetUVs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 184 · function

```
void UPolyEditPlanarProjectionUVActivity::ApplySetUVs()
```

AST · строки 184–224

```
186 Объявляет — const FGroupTopologySelection& ActiveSelection = ActivityContext->SelectionMechanic->GetActiveSelection();
187 Объявляет — TArray<int32> ActiveTriangleSelection;
188 Вызывает ActivityContext->CurrentTopology->GetSelectedTriangles(ActiveSelection, ActiveTriangleSelection)
191 Объявляет — FFrame3d WorldPlanarFrame = SurfacePathMechanic->HitPath[0];
192 Объявляет — double WorldUVScale = 1.0 / ActiveSelectionBounds.MaxDim();
193 Объявляет — FVector3d WorldDelta = SurfacePathMechanic->HitPath[1].Origin - WorldPlanarFrame.Origin;
194 Объявляет — double WorldDist = UE::Geometry::Normalize(WorldDelta);
195 Обновляет WorldUVScale операцией *= с FMathd::Lerp(1.0, 25.0, WorldDist / ActiveSelectionBounds.MaxDim())
196 Объявляет — FVector3d WorldNormal = WorldPlanarFrame.Z();
199 Объявляет — FTransformSRT3d WorldTransform(ActivityContext->Preview->PreviewMesh->GetTransform());
200 Объявляет — FVector3d LocalNormal = WorldTransform.InverseTransformNormal(WorldNormal);
201 Объявляет — FFrame3d LocalPlanarFrame(WorldTransform.InverseTransformPosition(WorldPlanarFrame.Origin), LocalNormal);
202 Вызывает LocalPlanarFrame.ConstrainedAlignAxis(0, WorldTransform.InverseTransformVector(WorldDelta), LocalPlanarFrame.Z())
204 Объявляет — FVector3d ScalePt = WorldPlanarFrame.Origin + WorldUVScale * (WorldPlanarFrame.X() + WorldPlanarFrame.Y()) * FMathd::InvSqrt2;
205 Записывает в ScalePt значение WorldTransform.InverseTransformPosition(ScalePt)
206 Объявляет — double LocalUVScale = Distance(ScalePt, LocalPlanarFrame.Origin);
209 Объявляет — FDynamicMeshChangeTracker ChangeTracker(ActivityContext->CurrentMesh.Get());
210 Вызывает ChangeTracker.BeginChange()
211 Вызывает ChangeTracker.SaveTriangles(ActiveTriangleSelection, true)
212 Объявляет — FDynamicMeshEditor Editor(ActivityContext->CurrentMesh.Get());
213 Вызывает Editor.SetTriangleUVsFromProjection(ActiveTriangleSelection, LocalPlanarFrame, LocalUVScale, FVector2f::Zero(), false, 0)
217 Вызывает ActivityContext->EmitCurrentMeshChangeAndUpdate(LOCTEXT("PolyMeshSetUVsChange", "Set UVs"), ChangeTracker.EndChange(), ActiveSelection)
221 Вызывает Clear()
222 Записывает в bIsRunning значение false
223 Вызывает Cast<IToolActivityHost>(ParentTool)->NotifyActivitySelfEnded(this)
```

<a id="sym-667994"></a>

## UPolyEditPlanarProjectionUVActivity::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 226 · function

```
void UPolyEditPlanarProjectionUVActivity::Clear()
```

AST · строки 226–238

```
228 Если (EditPreview != nullptr)
230   Вызывает EditPreview->Disconnect()
231   Записывает в EditPreview значение nullptr
234 Вызывает ActivityContext->Preview->PreviewMesh->SetSecondaryBuffersVisibility(true)
236 Записывает в SurfacePathMechanic значение nullptr
237 Вызывает SetToolPropertySourceEnabled(SetUVProperties, false)
```

<a id="sym-667995"></a>

## UPolyEditPlanarProjectionUVActivity::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 240 · function

```
void UPolyEditPlanarProjectionUVActivity::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 240–248

```
242 Вызывает ParentTool->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
244 Если (SurfacePathMechanic != nullptr)
246   Вызывает SurfacePathMechanic->Render(RenderAPI)
```

<a id="sym-667996"></a>

## UPolyEditPlanarProjectionUVActivity::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 250 · function

```
void UPolyEditPlanarProjectionUVActivity::Tick(float DeltaTime)
```

AST · строки 250–266

```
252 Объявляет — using namespace UE::Geometry::PolyEditActivityUtil;
254 Объявляет — EPreviewMaterialType WantMaterial = (SetUVProperties->bShowMaterial) ? EPreviewMaterialType::SourceMaterials : EPreviewMaterialType::UVMaterial;
255 Если (CurrentPreviewMaterial != WantMaterial)
257   Вызывает UpdatePolyEditPreviewMaterials(*ParentTool, *ActivityContext, *EditPreview, WantMaterial)
258   Записывает в CurrentPreviewMaterial значение WantMaterial
261 Если (bPreviewUpdatePending)
263   Вызывает UpdateSetUVS()
264   Записывает в bPreviewUpdatePending значение false
```

<a id="sym-667997"></a>

## UPolyEditPlanarProjectionUVActivity::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 268 · function

```
FInputRayHit UPolyEditPlanarProjectionUVActivity::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 268–273

```
270 Объявляет — FInputRayHit OutHit;
271 Записывает в OutHit.bHit значение bIsRunning
272 Возвращает OutHit
```

<a id="sym-667998"></a>

## UPolyEditPlanarProjectionUVActivity::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 275 · function

```
void UPolyEditPlanarProjectionUVActivity::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 275–284

```
277 Если (bIsRunning && SurfacePathMechanic->TryAddPointFromRay((FRay3d)ClickPos.WorldRay))
279   Если (SurfacePathMechanic->IsDone())
281     Вызывает ApplySetUVs()
```

<a id="sym-667999"></a>

## UPolyEditPlanarProjectionUVActivity::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 286 · function

```
FInputRayHit UPolyEditPlanarProjectionUVActivity::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 286–291

```
288 Объявляет — FInputRayHit OutHit;
289 Записывает в OutHit.bHit значение bIsRunning
290 Возвращает OutHit
```

<a id="sym-668000"></a>

## UPolyEditPlanarProjectionUVActivity::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/ToolActivities/PolyEditPlanarProjectionUVActivity.cpp, строка 293 · function

```
bool UPolyEditPlanarProjectionUVActivity::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 293–298

```
295 Вызывает SurfacePathMechanic->UpdatePreviewPoint((FRay3d)DevicePos.WorldRay)
296 Записывает в bPreviewUpdatePending значение true
297 Возвращает bIsRunning
```

