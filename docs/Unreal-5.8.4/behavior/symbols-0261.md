# Записи 260001–261000

[По модулям](README.md) · [Предыдущий том](symbols-0260.md) · [Следующий том](symbols-0262.md)

<a id="sym-260001"></a>

## UOffsetMeshSelectionTool::Setup::__anonf82f5bf30d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 147 · function

```
UOffsetMeshSelectionTool::Setup::__anonf82f5bf30d02(bool)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [this]
147 Вызывает UpdateVisualizationSettings()
```

<a id="sym-260002"></a>

## UOffsetMeshSelectionTool::Setup::__anonf82f5bf30e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 155 · function

```
UOffsetMeshSelectionTool::Setup::__anonf82f5bf30e02(int32 tid)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [&]
155 Вызывает TriSelection.Select(tid)
```

<a id="sym-260003"></a>

## UOffsetMeshSelectionTool::Setup::__anonf82f5bf30f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 180 · function

```
UOffsetMeshSelectionTool::Setup::__anonf82f5bf30f02(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает OffsetROI.Contains(TriangleID)
```

<a id="sym-260004"></a>

## UOffsetMeshSelectionTool::Setup::__anonf82f5bf31002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 221 · function

```
UOffsetMeshSelectionTool::Setup::__anonf82f5bf31002(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this]
221 Возвращает RegionBorderTris.Contains(TriangleID)
```

<a id="sym-260005"></a>

## UOffsetMeshSelectionTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 244 · function

```
void UOffsetMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 244–353

```
246 Если ( OffsetProperties )
248   Вызывает OffsetProperties->SaveProperties(this)
251 Если (SourcePreview != nullptr )
253   Вызывает SourcePreview->Disconnect()
254   Записывает в SourcePreview значение nullptr
257 Если (EditCompute != nullptr)
261   Объявляет — FDynamicMeshOpResult ComputeResult = EditCompute->Shutdown();
262   Вызывает EditCompute->ClearOpFactory()
263   Вызывает EditCompute->OnOpCompleted.RemoveAll(this)
264   Записывает в EditCompute значение nullptr
266   Объявляет — UToolTarget* UseTarget = GetTarget();
267   Вызывает UE::ToolTarget::ShowSourceObject(UseTarget)
269   Если (ShutdownType == EToolShutdownType::Accept)
271     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("OffsetSelection", "Offset Selection"))
273     Объявляет — TArray<int32> SelectOutputTriangles;
276     Объявляет — auto ComputeFinalResult = [this, &SelectOutputTriangles](FDynamicMesh3& EditMesh) -> bool { TSharedPtr<FSharedConstDynamicMesh3> FullMeshShared = MakeShared<FSharedConstDynamicMesh3>(&EditMesh); TUniquePtr<FRegionOffsetOp> FinalOp = OperatorFactory->MakeNewOffsetOp(FullMeshShared, this->OffsetROI); SelectOutputTriangles = this->OffsetROI; bool bResult = FinalOp->CalculateResultInPlace(EditMesh, nullptr); if (EditMesh.IsCompact() == false) { FCompactMaps CompactMaps; EditMesh.CompactInPlace(&CompactMaps); if (CompactMaps.TriangleMapIsSet()) { for (int32& tid : SelectOutputTriangles) { tid = CompactMaps.GetTriangleMapping(tid); } } } FullMeshShared->ReleaseSharedObject(); return bResult; };
300     Объявляет — bool bChangeApplied = false;
301     Если (UE::ToolTarget::SupportsIncrementalMeshChanges(UseTarget))
303       Записывает в bChangeApplied значение UE::ToolTarget::ApplyIncrementalMeshEditChange(UseTarget, [&](FDynamicMesh3& EditMesh, UObject* TransactionTarget) { FDynamicMeshChangeTracker ChangeTracker(&EditMesh); ChangeTracker.BeginChange(); ChangeTracker.SaveTriangles(OffsetROI, true); if (ComputeFinalResult(EditMesh)) { TUniquePtr<FDynamicMeshChange> MeshEditChange = ChangeTracker.EndChange(); GetToolManager()->GetContextTransactionsAPI()->AppendChange( TransactionTarget, MakeUnique<FMeshChange>(MoveTemp(MeshEditChange)), LOCTEXT("OffsetSelection", "Offset Selection") ); return true; } return false; })
319       Вызывает ensureMsgf(bChangeApplied, TEXT("UOffsetMeshSelectionTool::OnShutdown : incremental mesh edit failed!"))
323     Если ( bChangeApplied == false )
325       Вызывает ComputeFinalResult(CurrentMesh)
326       Объявляет — const bool bModifiedTopology = true;
327       Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(UseTarget, CurrentMesh, bModifiedTopology)
334     Объявляет — FGeometrySelection OutputSelection;
335     Вызывает OutputSelection.InitializeTypes(EGeometryElementType::Face, EGeometryTopologyType::Triangle)
336     Перебор — for (int32 tid : SelectOutputTriangles)
338       Вызывает OutputSelection.Selection.Add( FGeoSelectionID::MeshTriangle(tid).Encoded() )
340     Вызывает UE::Geometry::SetToolOutputGeometrySelectionForTarget(this, UseTarget, OutputSelection)
343     Вызывает GetToolManager()->EndUndoTransaction()
347 Если ( EditRegionSharedMesh.IsValid() )
349   Вызывает EditRegionSharedMesh->ReleaseSharedObject()
352 Вызывает CurrentMesh.Clear()
```

<a id="sym-260006"></a>

## UOffsetMeshSelectionTool::OnShutdown::__anonf82f5bf31102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 277 · function

```
bool UOffsetMeshSelectionTool::OnShutdown::__anonf82f5bf31102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 277–297

```
276 Захват лямбды — [this, &SelectOutputTriangles]
278 Объявляет — TSharedPtr<FSharedConstDynamicMesh3> FullMeshShared = MakeShared<FSharedConstDynamicMesh3>(&EditMesh);
279 Объявляет — TUniquePtr<FRegionOffsetOp> FinalOp = OperatorFactory->MakeNewOffsetOp(FullMeshShared, this->OffsetROI);
280 Записывает в SelectOutputTriangles значение this->OffsetROI
281 Объявляет — bool bResult = FinalOp->CalculateResultInPlace(EditMesh, nullptr);
282 Если (EditMesh.IsCompact() == false)
284   Объявляет — FCompactMaps CompactMaps;
285   Вызывает EditMesh.CompactInPlace(&CompactMaps)
286   Если (CompactMaps.TriangleMapIsSet())
288     Перебор — for (int32& tid : SelectOutputTriangles)
290       Записывает в tid значение CompactMaps.GetTriangleMapping(tid)
295 Вызывает FullMeshShared->ReleaseSharedObject()
296 Возвращает bResult
```

<a id="sym-260007"></a>

## UOffsetMeshSelectionTool::OnShutdown::__anonf82f5bf31202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 305 · function

```
UOffsetMeshSelectionTool::OnShutdown::__anonf82f5bf31202(FDynamicMesh3& EditMesh, UObject* TransactionTarget)
```

Лямбда AST · строки 305–317

```
304 Захват лямбды — [&]
306 Объявляет — FDynamicMeshChangeTracker ChangeTracker(&EditMesh);
307 Вызывает ChangeTracker.BeginChange()
308 Вызывает ChangeTracker.SaveTriangles(OffsetROI, true)
309 Если (ComputeFinalResult(EditMesh))
311   Объявляет — TUniquePtr<FDynamicMeshChange> MeshEditChange = ChangeTracker.EndChange();
312   Вызывает GetToolManager()->GetContextTransactionsAPI()->AppendChange( TransactionTarget, MakeUnique<FMeshChange>(MoveTemp(MeshEditChange)), LOCTEXT("OffsetSelection", "Offset Selection") )
314   Возвращает true
316 Возвращает false
```

<a id="sym-260008"></a>

## UOffsetMeshSelectionTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 357 · function

```
void UOffsetMeshSelectionTool::OnTick(float DeltaTime)
```

Передаёт управление EditCompute->Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает EditCompute->Tick(DeltaTime)
```

<a id="sym-260009"></a>

## UOffsetMeshSelectionTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 363 · function

```
void UOffsetMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 363–365

```
364 Пустое тело функции.
```

<a id="sym-260010"></a>

## UOffsetMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 367 · function

```
FBox UOffsetMeshSelectionTool::GetWorldSpaceFocusBox()
```

AST · строки 367–374

```
369 Объявляет — FAxisAlignedBox3d CurBox = SelectionBoundsWorld;
370 Объявляет — FVector3d Translation = OffsetFrameWorld.Origin - InitialFrameWorld.Origin;
371 Обновляет CurBox.Min операцией += с Translation
371 Обновляет CurBox.Max операцией += с Translation
372 Вызывает CurBox.Contain(SelectionBoundsWorld)
373 Возвращает (FBox)CurBox
```

<a id="sym-260011"></a>

## UOffsetMeshSelectionTool::UpdateVisualizationSettings

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Polymodeling/OffsetMeshSelectionTool.cpp, строка 377 · function

```
void UOffsetMeshSelectionTool::UpdateVisualizationSettings()
```

AST · строки 377–391

```
379 Если (OffsetProperties->bShowInputMaterials)
381   Вызывает EditCompute->DisablePreviewMaterials()
382   Вызывает Cast<UDynamicMeshComponent>(EditCompute->PreviewMesh->GetRootComponent())->SetColorOverrideMode(EDynamicMeshComponentColorOverrideMode::None)
384 Иначе
386   Вызывает EditCompute->ConfigurePreviewMaterials( ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()), ToolSetupUtil::GetSelectionMaterial(FLinearColor::Yellow, GetToolManager()) )
389   Вызывает Cast<UDynamicMeshComponent>(EditCompute->PreviewMesh->GetRootComponent())->SetColorOverrideMode(EDynamicMeshComponentColorOverrideMode::Polygroups)
```

<a id="sym-260012"></a>

## NumberToStringWithFractionalPrecision

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Properties/MeshAnalysisProperties.cpp, строка 28 · function

```
FString NumberToStringWithFractionalPrecision(const RealType Number,const TArray<TTuple<RealType,int32>> & MagnitudeToFractionalDigits,const int DefaultMaxFractionalDigits=6)
```

AST · строки 28–55

```
32 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
33 Вызывает NumberFormattingOptions.SetUseGrouping(false)
34 Вызывает NumberFormattingOptions.SetMaximumFractionalDigits(DefaultMaxFractionalDigits)
36 Если (MagnitudeToFractionalDigits.Num() > 0)
38   Объявляет — TArray<TTuple<RealType, int32>> SortedMagnitudeToFractionalDigits = MagnitudeToFractionalDigits;
39   Вызывает SortedMagnitudeToFractionalDigits.Sort([](const TTuple<RealType, int32>& LHS, const TTuple<RealType, int32>& RHS) { return LHS.Key < RHS.Key; })
41   Если (Number < SortedMagnitudeToFractionalDigits.Last().Key)
43     Перебор — for (const TTuple<RealType, int32>& Tuple : SortedMagnitudeToFractionalDigits)
45       Если (Number < Tuple.Key)
47         Вызывает NumberFormattingOptions.SetMaximumFractionalDigits(Tuple.Value)
48         Выходит из ближайшего цикла или switch — break;
54 Возвращает FastDecimalFormat::NumberToString(Number, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
```

<a id="sym-260013"></a>

## NumberToStringWithFractionalPrecision::__anoneaa785130102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Properties/MeshAnalysisProperties.cpp, строка 39 · function

```
NumberToStringWithFractionalPrecision::__anoneaa785130102(const TTuple<RealType, int32>& LHS, const TTuple<RealType, int32>& RHS)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает LHS.Key < RHS.Key
```

<a id="sym-260014"></a>

## UMeshAnalysisProperties::Update

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Properties/MeshAnalysisProperties.cpp, строка 57 · function

```
void UMeshAnalysisProperties::Update(const FDynamicMesh3 & MeshIn,const FTransform & Transform)
```

AST · строки 57–71

```
59 Объявляет — FTriangleMeshAdapterd TransformedMesh = UE::Geometry::MakeTransformedDynamicMeshAdapter(&MeshIn, (FTransform3d)Transform);
60 Объявляет — FVector2d VolArea = TMeshQueries<FTriangleMeshAdapterd>::GetVolumeArea(TransformedMesh);
62 Объявляет — TArray<TTuple<double, int32>> MagnitudeToFractionalDigits;
63 Вызывает MagnitudeToFractionalDigits.Add(MakeTuple(0.1, 8))
64 Вызывает MagnitudeToFractionalDigits.Add(MakeTuple(1, 6))
66 Объявляет — const double VolInMeters = VolArea[0]/1000000;
67 Объявляет — const double AreaInMeters = VolArea[1]/10000;
69 Записывает в this->Volume значение NumberToStringWithFractionalPrecision(VolInMeters, MagnitudeToFractionalDigits, 4)
70 Записывает в this->SurfaceArea значение NumberToStringWithFractionalPrecision(AreaInMeters, MagnitudeToFractionalDigits, 4)
```

<a id="sym-260015"></a>

## URevolveBoundaryToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 31 · function

```
USingleSelectionMeshEditingTool * URevolveBoundaryToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–34

```
33 Возвращает NewObject<URevolveBoundaryTool>(SceneState.ToolManager)
```

<a id="sym-260016"></a>

## URevolveBoundaryToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 35 · function

```
bool URevolveBoundaryToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 35–41

```
38 Возвращает USingleSelectionMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-260017"></a>

## URevolveBoundaryToolBuilder::CanBuildTool::__anona68690de0102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 40 · function

```
URevolveBoundaryToolBuilder::CanBuildTool::__anona68690de0102(UActorComponent& Component)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-260018"></a>

## URevolveBoundaryOperatorFactory::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 45 · function

```
TUniquePtr<FDynamicMeshOperator> URevolveBoundaryOperatorFactory::MakeNewOperator()
```

AST · строки 45–78

```
47 Объявляет — TUniquePtr<FCurveSweepOp> CurveSweepOp = MakeUnique<FCurveSweepOp>();
50 Объявляет — const FGroupTopologySelection& ActiveSelection = RevolveBoundaryTool->SelectionMechanic->GetActiveSelection();
51 Если (ActiveSelection.SelectedEdgeIDs.Num() == 1)
53   Объявляет — int32 EdgeID = ActiveSelection.GetASelectedEdgeID();
54   Если (RevolveBoundaryTool->Topology->IsBoundaryEdge(EdgeID))
56     Объявляет — const TArray<int32>& VertexIndices = RevolveBoundaryTool->Topology->GetGroupEdgeVertices(EdgeID);
57     Объявляет — FTransform ToWorld = Cast<IPrimitiveComponentBackedTarget>(RevolveBoundaryTool->Target)->GetWorldTransform();
61     Объявляет — bool bIsLoop = VertexIndices.Num() && VertexIndices.Last() == VertexIndices[0];
62     Вызывает CurveSweepOp->ProfileCurve.Reserve(VertexIndices.Num() - (int32)bIsLoop)
63     Цикл — for (int32 i = 0; i < VertexIndices.Num() - (int32)bIsLoop; ++i)
65       Объявляет — int32 VertIndex = VertexIndices[i];
67       Объявляет — FVector3d NewPos = (FVector3d)ToWorld.TransformPosition((FVector)RevolveBoundaryTool->OriginalMesh->GetVertex(VertIndex));
68       Вызывает CurveSweepOp->ProfileCurve.Add(NewPos)
70     Записывает в CurveSweepOp->bProfileCurveIsClosed значение bIsLoop
74 Вызывает RevolveBoundaryTool->Settings->ApplyToCurveSweepOp(*RevolveBoundaryTool->MaterialProperties, RevolveBoundaryTool->RevolutionAxisOrigin, RevolveBoundaryTool->RevolutionAxisDirection, *CurveSweepOp)
77 Возвращает CurveSweepOp
```

<a id="sym-260019"></a>

## URevolveBoundaryTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 83 · function

```
void URevolveBoundaryTool::Setup()
```

AST · строки 83–160

```
85 Вызывает UMeshBoundaryToolBase::Setup()
89 Вызывает SelectionMechanic->DisableBehaviors(this)
90 Вызывает SelectionMechanic->SetShouldAddToSelectionFunc([]() {return false; })
91 Вызывает SelectionMechanic->SetShouldRemoveFromSelectionFunc([]() {return false; })
93 Объявляет — USingleClickInputBehavior* ClickBehavior = NewObject<USingleClickInputBehavior>();
94 Вызывает ClickBehavior->Initialize(this)
95 Вызывает ClickBehavior->Modifiers.RegisterModifier(CtrlModifier, FInputDeviceState::IsCtrlKeyDown)
96 Вызывает ClickBehavior->Modifiers.RegisterModifier(ShiftModifier, FInputDeviceState::IsShiftKeyDown)
97 Вызывает AddInputBehavior(ClickBehavior)
99 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
100 Вызывает OutputTypeProperties->RestoreProperties(this)
101 Вызывает OutputTypeProperties->InitializeDefault()
102 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
103 Вызывает AddToolPropertySource(OutputTypeProperties)
105 Записывает в Settings значение NewObject<URevolveBoundaryToolProperties>(this)
106 Вызывает Settings->RestoreProperties(this)
107 Вызывает AddToolPropertySource(Settings)
109 Записывает в MaterialProperties значение NewObject<UNewMeshMaterialProperties>(this)
110 Вызывает AddToolPropertySource(MaterialProperties)
111 Вызывает MaterialProperties->RestoreProperties(this)
114 Объявляет — FTransform LocalToWorld = UE::ToolTarget::GetLocalToWorldTransform(Target);
115 Записывает в Settings->AxisOrigin значение LocalToWorld.GetTranslation()
117 Вызывает UpdateRevolutionAxis()
120 Записывает в PlaneMechanic значение NewObject<UConstructionPlaneMechanic>(this)
121 Вызывает PlaneMechanic->Setup(this)
122 Вызывает PlaneMechanic->Initialize(GetTargetWorld(), FFrame3d(Settings->AxisOrigin, FRotator(Settings->AxisOrientation.X, Settings->AxisOrientation.Y, 0).Quaternion()))
124 Вызывает PlaneMechanic->UpdateClickPriority(ClickBehavior->GetPriority().MakeLower())
125 Записывает в PlaneMechanic->bShowGrid значение false
126 Вызывает PlaneMechanic->OnPlaneChanged.AddLambda([this]() { Settings->AxisOrigin = (FVector)PlaneMechanic->Plane.Origin; FRotator AxisOrientation = ((FQuat)PlaneMechanic->Plane.Rotation).Rotator(); Settings->AxisOrientation.X = AxisOrientation.Pitch; Settings->AxisOrientation.Y = AxisOrientation.Yaw; NotifyOfPropertyChangeByTool(Settings); UpdateRevolutionAxis(); })
135 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(Settings->bDisplayInputMesh)
137 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Revolve Boundary"))
138 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartRevolveBoundaryTool", "Revolve an open mesh boundary loop around an axis to create a new mesh. Ctrl+Click to align the axis to a surface/edge."), EToolMessageLevel::UserNotification)
141 Если (Topology->Edges.Num() == 1)
143   Объявляет — FGroupTopologySelection Selection;
144   Вызывает Selection.SelectedEdgeIDs.Add(0)
145   Вызывает SelectionMechanic->SetSelection(Selection)
146   Вызывает StartPreview()
148 Иначе
148   Если (Topology->Edges.Num() == 0)
150     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("NoBoundaryLoops", "This mesh does not have any boundary loops to display and revolve. Delete faces to create a boundary or use a different mesh."), EToolMessageLevel::UserWarning)
154   Иначе
156     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartRevolveBoundaryToolMultipleBoundaries", "Your mesh has multiple boundaries. Select the one you wish to use."), EToolMessageLevel::UserWarning)
```

<a id="sym-260020"></a>

## URevolveBoundaryTool::Setup::__anona68690de0202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 90 · function

```
URevolveBoundaryTool::Setup::__anona68690de0202()
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает false
```

<a id="sym-260021"></a>

## URevolveBoundaryTool::Setup::__anona68690de0302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 91 · function

```
URevolveBoundaryTool::Setup::__anona68690de0302()
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Возвращает false
```

<a id="sym-260022"></a>

## URevolveBoundaryTool::Setup::__anona68690de0402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 102 · function

```
URevolveBoundaryTool::Setup::__anona68690de0402(FString)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-260023"></a>

## URevolveBoundaryTool::Setup::__anona68690de0502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 126 · function

```
URevolveBoundaryTool::Setup::__anona68690de0502()
```

Лямбда AST · строки 126–133

```
126 Захват лямбды — [this]
127 Записывает в Settings->AxisOrigin значение (FVector)PlaneMechanic->Plane.Origin
128 Объявляет — FRotator AxisOrientation = ((FQuat)PlaneMechanic->Plane.Rotation).Rotator();
129 Записывает в Settings->AxisOrientation.X значение AxisOrientation.Pitch
130 Записывает в Settings->AxisOrientation.Y значение AxisOrientation.Yaw
131 Вызывает NotifyOfPropertyChangeByTool(Settings)
132 Вызывает UpdateRevolutionAxis()
```

<a id="sym-260024"></a>

## URevolveBoundaryTool::OnUpdateModifierState

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 162 · function

```
void URevolveBoundaryTool::OnUpdateModifierState(int ModifierId,bool bIsOn)
```

AST · строки 162–176

```
164 Если (ModifierId == CtrlModifier)
168   Записывает в bMoveAxisOnClick значение bIsOn
170 Иначе
170   Если (ModifierId == ShiftModifier)
174     Записывает в bAlignAxisOnClick значение !bIsOn
```

<a id="sym-260025"></a>

## URevolveBoundaryTool::IsHitByClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 178 · function

```
FInputRayHit URevolveBoundaryTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 178–186

```
180 Объявляет — FHitResult OutHit;
181 Если (SelectionMechanic->TopologyHitTest(ClickPos.WorldRay, OutHit))
183   Возвращает FInputRayHit(OutHit.Distance)
185 Возвращает FInputRayHit()
```

<a id="sym-260026"></a>

## URevolveBoundaryTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 188 · function

```
void URevolveBoundaryTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 188–240

```
192 Объявляет — FHitResult HitResult;
193 Если (SelectionMechanic->TopologyHitTest(ClickPos.WorldRay, HitResult))
195   Объявляет — FVector3d LocalHitPosition, LocalHitNormal;
196   Вызывает SelectionMechanic->UpdateSelection(ClickPos.WorldRay, LocalHitPosition, LocalHitNormal)
199   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
202   Если (bMoveAxisOnClick)
204     Объявляет — const FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
205     Объявляет — int32 ClickedEid = Topology->GetGroupEdgeEdges(Selection.GetASelectedEdgeID())[HitResult.Item];
207     Объявляет — FVector3d VertexA, VertexB;
208     Вызывает OriginalMesh->GetEdgeV(ClickedEid, VertexA, VertexB)
209     Объявляет — FTransform ToWorldTranform = Cast<IPrimitiveComponentBackedTarget>(Target)->GetWorldTransform();
210     Объявляет — FLine3d EdgeLine = FLine3d::FromPoints((FVector3d)ToWorldTranform.TransformPosition((FVector)VertexA), (FVector3d)ToWorldTranform.TransformPosition((FVector)VertexB));
214     Объявляет — FFrame3d RevolutionAxisFrame(EdgeLine.NearestPoint((FVector3d)HitResult.ImpactPoint), PlaneMechanic->Plane.Rotation);
216     Если (bAlignAxisOnClick)
218       Вызывает RevolutionAxisFrame.AlignAxis(0, EdgeLine.Direction)
221     Вызывает PlaneMechanic->SetPlaneWithoutBroadcast(RevolutionAxisFrame)
223     Записывает в Settings->AxisOrigin значение (FVector)RevolutionAxisFrame.Origin
224     Объявляет — FRotator AxisOrientation = ((FQuat)RevolutionAxisFrame.Rotation).Rotator();
225     Записывает в Settings->AxisOrientation.X значение AxisOrientation.Pitch
226     Записывает в Settings->AxisOrientation.Y значение AxisOrientation.Yaw
227     Вызывает UpdateRevolutionAxis()
231   Если (Preview == nullptr)
233     Вызывает StartPreview()
235   Иначе
237     Вызывает Preview->InvalidateResult()
```

<a id="sym-260027"></a>

## URevolveBoundaryTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 242 · function

```
bool URevolveBoundaryTool::CanAccept() const
```

AST · строки 242–245

```
244 Возвращает Preview != nullptr && Preview->HaveValidNonEmptyResult()
```

<a id="sym-260028"></a>

## URevolveBoundaryTool::UpdateRevolutionAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 250 · function

```
void URevolveBoundaryTool::UpdateRevolutionAxis()
```

AST · строки 250–258

```
252 Записывает в RevolutionAxisOrigin значение (FVector3d)Settings->AxisOrigin
253 Записывает в RevolutionAxisDirection значение (FVector3d)FRotator(Settings->AxisOrientation.X, Settings->AxisOrientation.Y, 0).RotateVector(FVector(1, 0, 0))
254 Если (Preview)
256   Вызывает Preview->InvalidateResult()
```

<a id="sym-260029"></a>

## URevolveBoundaryTool::StartPreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 260 · function

```
void URevolveBoundaryTool::StartPreview()
```

AST · строки 260–283

```
262 Объявляет — URevolveBoundaryOperatorFactory* RevolveBoundaryOpCreator = NewObject<URevolveBoundaryOperatorFactory>();
263 Записывает в RevolveBoundaryOpCreator->RevolveBoundaryTool значение this
265 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(RevolveBoundaryOpCreator)
266 Вызывает Preview->Setup(GetTargetWorld(), RevolveBoundaryOpCreator)
267 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
268 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
270 Вызывает Preview->ConfigureMaterials(MaterialProperties->Material.Get(), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
272 Вызывает Preview->PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
274 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview) { UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning); } )
281 Вызывает Preview->SetVisibility(true)
282 Вызывает Preview->InvalidateResult()
```

<a id="sym-260030"></a>

## URevolveBoundaryTool::StartPreview::__anona68690de0602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 276 · function

```
URevolveBoundaryTool::StartPreview::__anona68690de0602(const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview)
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — [this]
277 Вызывает UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning)
```

<a id="sym-260031"></a>

## URevolveBoundaryTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 285 · function

```
void URevolveBoundaryTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 285–310

```
287 Вызывает UMeshBoundaryToolBase::OnShutdown(ShutdownType)
289 Вызывает OutputTypeProperties->SaveProperties(this)
291 Вызывает Settings->SaveProperties(this)
292 Вызывает MaterialProperties->SaveProperties(this)
294 Вызывает PlaneMechanic->Shutdown()
296 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(true)
298 Если (Preview)
300   Если (ShutdownType == EToolShutdownType::Accept)
302     Вызывает Preview->PreviewMesh->CalculateTangents()
303     Вызывает GenerateAsset(Preview->Shutdown())
305   Иначе
307     Вызывает Preview->Cancel()
```

<a id="sym-260032"></a>

## URevolveBoundaryTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 312 · function

```
void URevolveBoundaryTool::GenerateAsset(const FDynamicMeshOpResult & OpResult)
```

AST · строки 312–335

```
314 Если (OpResult.Mesh->TriangleCount() <= 0)
316   Завершает вызов без значения
319 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RevolveBoundaryToolTransactionName", "Boundary Revolve Tool"))
321 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
322 Записывает в NewMeshObjectParams.TargetWorld значение GetTargetWorld()
323 Записывает в NewMeshObjectParams.Transform значение (FTransform)OpResult.Transform
324 Записывает в NewMeshObjectParams.BaseName значение TEXT("Revolve")
325 Вызывает NewMeshObjectParams.Materials.Add(MaterialProperties->Material.Get())
326 Вызывает NewMeshObjectParams.SetMesh(OpResult.Mesh.Get())
327 Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
328 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
329 Если (Result.IsOK() && Result.NewActor != nullptr)
331   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
334 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-260033"></a>

## URevolveBoundaryTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 337 · function

```
void URevolveBoundaryTool::OnTick(float DeltaTime)
```

AST · строки 337–348

```
339 Если (PlaneMechanic != nullptr)
341   Вызывает PlaneMechanic->Tick(DeltaTime)
344 Если (Preview)
346   Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-260034"></a>

## URevolveBoundaryTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 350 · function

```
void URevolveBoundaryTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 350–375

```
352 Вызывает UMeshBoundaryToolBase::Render(RenderAPI)
354 Объявляет — FViewCameraState CameraState;
355 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
357 Если (PlaneMechanic != nullptr)
359   Вызывает PlaneMechanic->Render(RenderAPI)
362   Объявляет — float PdiScale = CameraState.GetPDIScalingFactor();
363   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
365   Объявляет — FColor AxisColor(240, 16, 240);
366   Объявляет — double AxisThickness = 1 * PdiScale;
367   Объявляет — double AxisHalfLength = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, RevolutionAxisOrigin, 90);
369   Объявляет — FVector3d StartPoint = RevolutionAxisOrigin - (RevolutionAxisDirection * (AxisHalfLength * PdiScale));
370   Объявляет — FVector3d EndPoint = RevolutionAxisOrigin + (RevolutionAxisDirection * (AxisHalfLength * PdiScale));
372   Вызывает PDI->DrawLine((FVector)StartPoint, (FVector)EndPoint, AxisColor, SDPG_Foreground, AxisThickness, 0.0f, true)
```

<a id="sym-260035"></a>

## URevolveBoundaryTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveBoundaryTool.cpp, строка 377 · function

```
void URevolveBoundaryTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 377–396

```
379 Вызывает PlaneMechanic->SetPlaneWithoutBroadcast(FFrame3d(Settings->AxisOrigin, FRotator(Settings->AxisOrientation.X, Settings->AxisOrientation.Y, 0).Quaternion()))
381 Вызывает UpdateRevolutionAxis()
383 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(Settings->bDisplayInputMesh)
385 Если (Preview)
387   Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNewMeshMaterialProperties, Material)))
389     Вызывает Preview->ConfigureMaterials(MaterialProperties->Material.Get(), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
393   Вызывает Preview->PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
394   Вызывает Preview->InvalidateResult()
```

<a id="sym-260036"></a>

## URevolveSplineTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 27 · function

```
void URevolveSplineTool::Setup()
```

AST · строки 27–79

```
29 Вызывает UInteractiveTool::Setup()
31 Записывает в Settings значение NewObject<URevolveSplineToolProperties>(this)
32 Вызывает Settings->RestoreProperties(this)
33 Вызывает AddToolPropertySource(Settings)
35 Записывает в ToolActions значение NewObject<URevolveSplineToolActionPropertySet>(this)
36 Вызывает ToolActions->Initialize(this)
37 Вызывает AddToolPropertySource(ToolActions)
39 Вызывает SetToolDisplayName(LOCTEXT("RevolveSplineToolName", "Revolve Spline"))
40 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("RevolveSplineToolDescription", "Revolve the selected spline to create a mesh."), EToolMessageLevel::UserNotification)
49 Записывает в PlaneMechanic значение NewObject<UConstructionPlaneMechanic>(this)
50 Вызывает PlaneMechanic->Setup(this)
51 Вызывает PlaneMechanic->Initialize(GetTargetWorld(), FFrame3d(Settings->AxisOrigin, FRotator(Settings->AxisOrientation.X, Settings->AxisOrientation.Y, 0).Quaternion()))
53 Записывает в PlaneMechanic->bShowGrid значение false
54 Вызывает PlaneMechanic->OnPlaneChanged.AddLambda([this]() { Settings->AxisOrigin = (FVector)PlaneMechanic->Plane.Origin; FRotator AxisOrientation = ((FQuat)PlaneMechanic->Plane.Rotation).Rotator(); Settings->AxisOrientation.X = AxisOrientation.Pitch; Settings->AxisOrientation.Y = AxisOrientation.Yaw; NotifyOfPropertyChangeByTool(Settings); UpdateRevolutionAxis(); })
69 Если (Settings->bResetAxisOnStart)
71   Вызывает ResetAxis()
73 Иначе
75   Вызывает UpdateRevolutionAxis()
78 Вызывает Super::Setup()
```

<a id="sym-260037"></a>

## URevolveSplineTool::Setup::__anonf9264f850102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 54 · function

```
URevolveSplineTool::Setup::__anonf9264f850102()
```

Лямбда AST · строки 54–61

```
54 Захват лямбды — [this]
55 Записывает в Settings->AxisOrigin значение (FVector)PlaneMechanic->Plane.Origin
56 Объявляет — FRotator AxisOrientation = ((FQuat)PlaneMechanic->Plane.Rotation).Rotator();
57 Записывает в Settings->AxisOrientation.X значение AxisOrientation.Pitch
58 Записывает в Settings->AxisOrientation.Y значение AxisOrientation.Yaw
59 Вызывает NotifyOfPropertyChangeByTool(Settings)
60 Вызывает UpdateRevolutionAxis()
```

<a id="sym-260038"></a>

## URevolveSplineTool::ResetAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 81 · function

```
void URevolveSplineTool::ResetAxis()
```

AST · строки 81–111

```
83 Объявляет — USplineComponent* Spline = GetFirstSpline();
84 Если (!Spline)
86   Завершает вызов без значения
88 Объявляет — int32 NumSplinePoints = Spline->GetNumberOfSplinePoints();
89 Если (NumSplinePoints == 0)
91   Завершает вызов без значения
93 Записывает в Settings->AxisOrigin значение Spline->GetLocationAtSplinePoint(0, ESplineCoordinateSpace::World)
96 Объявляет — FVector3d PlaneX = Spline->GetLocationAtSplinePoint(NumSplinePoints-1, ESplineCoordinateSpace::World) - Settings->AxisOrigin;
97 Вызывает PlaneX.Normalize()
98 Объявляет — FFrame3d PlaneFrame(Settings->AxisOrigin, SplineFitPlaneNormal);
99 Если (!PlaneX.IsZero())
101   Объявляет — FVector3d PlaneY = SplineFitPlaneNormal.Cross(PlaneX);
102   Объявляет — FVector3d PlaneZ = PlaneX.Cross(PlaneY);
103   Записывает в PlaneFrame значение FFrame3d(Settings->AxisOrigin, PlaneX, PlaneY, PlaneZ)
105 Объявляет — FRotator AxisOrientation = ((FQuat)PlaneFrame.Rotation).Rotator();
106 Записывает в Settings->AxisOrientation.X значение AxisOrientation.Pitch
107 Записывает в Settings->AxisOrientation.Y значение AxisOrientation.Yaw
109 Вызывает NotifyOfPropertyChangeByTool(Settings)
110 Вызывает UpdateRevolutionAxis()
```

<a id="sym-260039"></a>

## URevolveSplineTool::OnSplineUpdate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 113 · function

```
void URevolveSplineTool::OnSplineUpdate()
```

AST · строки 113–164

```
115 Объявляет — USplineComponent* Spline = GetFirstSpline();
116 Если (!Spline)
118   Завершает вызов без значения
121 Записывает в bProfileCurveIsClosed значение Spline->IsClosedLoop()
124 Объявляет — TArray<FVector> SplineControlPoints;
125 Объявляет — int32 NumSplinePoints = Spline->GetNumberOfSplinePoints();
126 Цикл — for (int32 i = 0; i < NumSplinePoints; ++i)
128   Вызывает SplineControlPoints.Add(Spline->GetLocationAtSplinePoint(i, ESplineCoordinateSpace::World))
130 Вызывает PolygonTriangulation::ComputePolygonPlane<double>(SplineControlPoints, SplineFitPlaneNormal, SplineFitPlaneOrigin)
133 Вызывает ProfileCurve.Reset()
134 Выбор ветви — switch (Settings->SampleMode)
136   Ветка ERevolveSplineSampleMode::ControlPointsOnly
138     Записывает в ProfileCurve значение SplineControlPoints
140     Выходит из ближайшего цикла или switch — break;
141   Ветка ERevolveSplineSampleMode::PolyLineMaxError
143     Вызывает Spline->ConvertSplineToPolyLine(ESplineCoordinateSpace::World, Settings->ErrorTolerance * Settings->ErrorTolerance, ProfileCurve)
146     Операция — ;
147     Выходит из ближайшего цикла или switch — break;
148   Ветка ERevolveSplineSampleMode::UniformSpacingAlongCurve
150     Объявляет — double Length = Spline->GetSplineLength();
151     Объявляет — int32 NumSegments = FMath::RoundFromZero(Length / FMath::Max(0.01, Settings->MaxSampleDistance));
152     Объявляет — double SegmentLengthToUse = Length / NumSegments;
153     Цикл — for (int32 i = 0; i <= NumSegments; ++i)
155       Объявляет — double DistanceToSampleAt = Length * ((double)i / NumSegments);
156       Вызывает ProfileCurve.Add(Spline->GetLocationAtDistanceAlongSpline(DistanceToSampleAt, ESplineCoordinateSpace::World))
160     Выходит из ближайшего цикла или switch — break;
163 Вызывает Preview->InvalidateResult()
```

<a id="sym-260040"></a>

## URevolveSplineTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 166 · function

```
void URevolveSplineTool::OnTick(float DeltaTime)
```

AST · строки 166–174

```
168 Вызывает Super::OnTick(DeltaTime)
170 Если (PlaneMechanic)
172   Вызывает PlaneMechanic->Tick(DeltaTime)
```

<a id="sym-260041"></a>

## URevolveSplineTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 176 · function

```
void URevolveSplineTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 176–201

```
178 Вызывает Super::Render(RenderAPI)
180 Объявляет — FViewCameraState CameraState;
181 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
183 Если (PlaneMechanic)
185   Вызывает PlaneMechanic->Render(RenderAPI)
188   Объявляет — float PdiScale = CameraState.GetPDIScalingFactor();
189   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
191   Объявляет — FColor AxisColor(240, 16, 240);
192   Объявляет — double AxisThickness = 1 * PdiScale;
193   Объявляет — double AxisHalfLength = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, RevolutionAxisOrigin, 90);
195   Объявляет — FVector3d StartPoint = RevolutionAxisOrigin - (RevolutionAxisDirection * (AxisHalfLength * PdiScale));
196   Объявляет — FVector3d EndPoint = RevolutionAxisOrigin + (RevolutionAxisDirection * (AxisHalfLength * PdiScale));
198   Вызывает PDI->DrawLine((FVector)StartPoint, (FVector)EndPoint, AxisColor, SDPG_Foreground, AxisThickness, 0.0f, true)
```

<a id="sym-260042"></a>

## URevolveSplineTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 203 · function

```
void URevolveSplineTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 203–222

```
205 Если (Property)
207   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(URevolveSplineToolProperties, SampleMode) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(URevolveSplineToolProperties, ErrorTolerance) || Property->GetFName() == GET_MEMBER_NAME_CHECKED(URevolveSplineToolProperties, MaxSampleDistance))
211     Вызывает OnSplineUpdate()
216   Вызывает PlaneMechanic->SetPlaneWithoutBroadcast(FFrame3d(Settings->AxisOrigin, FRotator(Settings->AxisOrientation.X, Settings->AxisOrientation.Y, 0).Quaternion()))
218   Вызывает UpdateRevolutionAxis()
221 Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-260043"></a>

## URevolveSplineTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 224 · function

```
void URevolveSplineTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 224–235

```
226 Вызывает Settings->SaveProperties(this)
228 Вызывает Super::Shutdown(ShutdownType)
230 Вызывает PlaneMechanic->Shutdown()
232 Записывает в Settings значение nullptr
233 Записывает в ToolActions значение nullptr
234 Записывает в PlaneMechanic значение nullptr
```

<a id="sym-260044"></a>

## URevolveSplineTool::GeneratedAssetBaseName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 237 · function

```
FString URevolveSplineTool::GeneratedAssetBaseName() const
```

Возвращает результат TEXT с аргументами "RevolveSpline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает TEXT("RevolveSpline")
```

<a id="sym-260045"></a>

## URevolveSplineTool::TransactionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 241 · function

```
FText URevolveSplineTool::TransactionName() const
```

Возвращает результат LOCTEXT с аргументами "RevolveSplinesAction", "Revolve Spline". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает LOCTEXT("RevolveSplinesAction", "Revolve Spline")
```

<a id="sym-260046"></a>

## URevolveSplineTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 246 · function

```
TUniquePtr<FDynamicMeshOperator> URevolveSplineTool::MakeNewOperator()
```

AST · строки 246–276

```
248 Объявляет — TUniquePtr<FCurveSweepOp> CurveSweepOp = MakeUnique<FCurveSweepOp>();
251 Записывает в CurveSweepOp->ProfileCurve значение ProfileCurve
252 Записывает в CurveSweepOp->bProfileCurveIsClosed значение bProfileCurveIsClosed
255 Если (!bProfileCurveIsClosed && Settings->bClosePathToAxis && ProfileCurve.Num() > 1)
258   Объявляет — FVector3d FirstPoint = CurveSweepOp->ProfileCurve[0];
259   Объявляет — FVector3d LastPoint = CurveSweepOp->ProfileCurve.Last();
260   Объявляет — double DistanceAlongAxis = RevolutionAxisDirection.Dot(LastPoint - RevolutionAxisOrigin);
261   Объявляет — FVector3d ProjectedPoint = RevolutionAxisOrigin + (RevolutionAxisDirection * DistanceAlongAxis);
263   Вызывает CurveSweepOp->ProfileCurve.Add(ProjectedPoint)
265   Записывает в DistanceAlongAxis значение RevolutionAxisDirection.Dot(FirstPoint - RevolutionAxisOrigin)
266   Записывает в ProjectedPoint значение RevolutionAxisOrigin + (RevolutionAxisDirection * DistanceAlongAxis)
268   Вызывает CurveSweepOp->ProfileCurve.Add(ProjectedPoint)
269   Записывает в CurveSweepOp->bProfileCurveIsClosed значение true
272 Вызывает Settings->ApplyToCurveSweepOp(*MaterialProperties, RevolutionAxisOrigin, RevolutionAxisDirection, *CurveSweepOp)
275 Возвращает CurveSweepOp
```

<a id="sym-260047"></a>

## URevolveSplineTool::UpdateRevolutionAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 280 · function

```
void URevolveSplineTool::UpdateRevolutionAxis()
```

AST · строки 280–293

```
282 Записывает в RevolutionAxisOrigin значение (FVector3d)Settings->AxisOrigin
284 Объявляет — FRotator Rotator(Settings->AxisOrientation.X, Settings->AxisOrientation.Y, 0);
285 Записывает в RevolutionAxisDirection значение (FVector3d)Rotator.RotateVector(FVector(1, 0, 0))
287 Вызывает PlaneMechanic->SetPlaneWithoutBroadcast(FFrame3d(Settings->AxisOrigin, Rotator.Quaternion()))
289 Если (Preview)
291   Вызывает Preview->InvalidateResult()
```

<a id="sym-260048"></a>

## URevolveSplineTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 295 · function

```
void URevolveSplineTool::RequestAction(ERevolveSplineToolAction Action)
```

AST · строки 295–301

```
297 Если (Action == ERevolveSplineToolAction::ResetAxis)
299   Вызывает ResetAxis()
```

<a id="sym-260049"></a>

## URevolveSplineToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 306 · function

```
UInteractiveTool * URevolveSplineToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 306–311

```
308 Объявляет — URevolveSplineTool* NewTool = NewObject<URevolveSplineTool>(SceneState.ToolManager);
309 Вызывает InitializeNewTool(NewTool, SceneState)
310 Возвращает NewTool
```

<a id="sym-260050"></a>

## URevolveSplineToolActionPropertySet::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/RevolveSplineTool.cpp, строка 315 · function

```
void URevolveSplineToolActionPropertySet::PostAction(ERevolveSplineToolAction Action)
```

AST · строки 315–321

```
317 Если (ParentTool.IsValid())
319   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-260051"></a>

## USeamSculptToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 43 · function

```
UMeshSurfacePointTool * USeamSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 43–48

```
45 Объявляет — USeamSculptTool* SeamSculptTool = NewObject<USeamSculptTool>(SceneState.ToolManager);
46 Вызывает SeamSculptTool->SetWorld(SceneState.World)
47 Возвращает SeamSculptTool
```

<a id="sym-260052"></a>

## USeamSculptToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 51 · function

```
bool USeamSculptToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 51–56

```
53 Возвращает UMeshSurfacePointMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component); }) > 0
```

<a id="sym-260053"></a>

## USeamSculptToolBuilder::CanBuildTool::__anon1dc933d80102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 55 · function

```
USeamSculptToolBuilder::CanBuildTool::__anon1dc933d80102(UActorComponent& Component)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component)
```

<a id="sym-260054"></a>

## USeamSculptTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 60 · function

```
void USeamSculptTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в this->TargetWorld значение World
```

<a id="sym-260055"></a>

## USeamSculptTool::USeamSculptTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 65 · function

```
USeamSculptTool::USeamSculptTool()
```

AST · строки 65–68

```
67 Вызывает SetToolDisplayName(LOCTEXT("SeamSculptToolName", "Add UV Seams"))
```

<a id="sym-260056"></a>

## USeamSculptTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 70 · function

```
void USeamSculptTool::Setup()
```

AST · строки 70–113

```
72 Вызывает UDynamicMeshBrushTool::Setup()
75 Записывает в BrushProperties->bShowStrength значение BrushProperties->bShowFalloff = false
76 Вызывает BrushProperties->RestoreProperties(this)
78 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
79 Записывает в MeshTransform значение FTransform3d(TargetComponent->GetWorldTransform())
80 Записывает в InputMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(*PreviewMesh->GetMesh())
81 Вызывает FMeshNormals::QuickComputeVertexNormals(*InputMesh)
82 Объявляет — FAxisAlignedBox3d MeshBounds = InputMesh->GetBounds(true);
83 Записывает в NormalOffset значение MeshBounds.MinDim() * 0.001
84 Записывает в MeshMaxDim значение MeshBounds.MaxDim()
89 Записывает в Settings значение NewObject<USeamSculptToolProperties>(this)
90 Вызывает Settings->RestoreProperties(this)
91 Вызывает AddToolPropertySource(Settings)
93 Вызывает SetToolPropertySourceEnabled(BrushProperties, false)
95 Вызывает Settings->WatchProperty(Settings->bShowWireframe, [this](bool bNewValue) { PreviewMesh->EnableWireframe(bNewValue); })
98 Вызывает RecalculateBrushRadius()
100 Записывает в PreviewGeom значение NewObject<UPreviewGeometry>(this)
101 Вызывает PreviewGeom->CreateInWorld(TargetComponent->GetOwnerActor()->GetWorld(), TargetComponent->GetWorldTransform())
102 Вызывает InitPreviewGeometry()
105 Вызывает PreviewMesh->GetOnMeshChanged().AddLambda([this]() { bPreviewGeometryNeedsUpdate = true; })
107 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartSeamSculptTool", "Draw UV seams on the mesh by left click-dragging between mesh vertices."), EToolMessageLevel::UserNotification)
112 Записывает в BrushStampIndicator->bVisible значение false
```

<a id="sym-260057"></a>

## USeamSculptTool::Setup::__anon1dc933d80202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 96 · function

```
USeamSculptTool::Setup::__anon1dc933d80202(bool bNewValue)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Вызывает PreviewMesh->EnableWireframe(bNewValue)
```

<a id="sym-260058"></a>

## USeamSculptTool::Setup::__anon1dc933d80302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 105 · function

```
USeamSculptTool::Setup::__anon1dc933d80302()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Записывает в bPreviewGeometryNeedsUpdate значение true
```

<a id="sym-260059"></a>

## USeamSculptTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 118 · function

```
void USeamSculptTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 118–139

```
120 Вызывает PreviewGeom->Disconnect()
122 Вызывает Settings->SaveProperties(this)
124 Если (ShutdownType == EToolShutdownType::Accept)
127   Объявляет — FDynamicMesh3 ResultMesh(*PreviewMesh->GetMesh());
128   Вызывает UE::MeshUVTransforms::MakeSeamsDisjoint(ResultMesh.Attributes()->GetUVLayer(0))
132   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SeamSculptTransactionName", "UV Seam Edit"))
134   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, ResultMesh, true)
136   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-260060"></a>

## USeamSculptTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 142 · function

```
void USeamSculptTool::OnTick(float DeltaTime)
```

AST · строки 142–149

```
144 Если (bPreviewGeometryNeedsUpdate)
146   Вызывает UpdatePreviewGeometry()
147   Записывает в bPreviewGeometryNeedsUpdate значение false
```

<a id="sym-260061"></a>

## USeamSculptTool::OnBeginDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 152 · function

```
void USeamSculptTool::OnBeginDrag(const FRay & Ray)
```

AST · строки 152–165

```
154 Вызывает UBaseBrushTool::OnBeginDrag(Ray)
156 Если (CurrentSnapVertex >= 0)
158   Записывает в CaptureState значение EActiveCaptureState::DrawNewPath
159   Записывает в DrawPathStartVertex значение CurrentSnapVertex
160   Записывает в DrawPathStartPositionLocal значение CurrentSnapPositionLocal
161   Вызывает LongTransactions.Open(LOCTEXT("CreateSeamChange", "Add UV Seam"), GetToolManager())
163   Вызывает CurDrawPath.Reset()
```

<a id="sym-260062"></a>

## USeamSculptTool::OnUpdateDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 167 · function

```
void USeamSculptTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 167–189

```
169 Вызывает UBaseBrushTool::OnUpdateDrag(Ray)
171 Объявляет — FVector3d LocalRayDir = MeshTransform.InverseTransformVector((FVector3d)Ray.Direction);
172 Объявляет — FVector3d LocalPos = MeshTransform.InverseTransformPosition((FVector3d)LastBrushStamp.WorldPosition);
173 Объявляет — double NearDistSqr;
174 Объявляет — int32 NewSnapVertex = PreviewMesh->GetSpatial()->FindNearestVertex(LocalPos, NearDistSqr);
175 Объявляет — FVector3d SnapNormal = (FVector3d)InputMesh->GetVertexNormal(NewSnapVertex);
176 Если (Settings->bHitBackFaces == false && SnapNormal.Dot(LocalRayDir) > 0)
178   Завершает вызов без значения
181 Объявляет — FVector3d NewSnapPositionLocal = PreviewMesh->GetMesh()->GetVertex(NewSnapVertex);
183 Если (CaptureState == EActiveCaptureState::DrawNewPath)
185   Записывает в CurrentSnapVertex значение NewSnapVertex
186   Записывает в CurrentSnapPositionLocal значение NewSnapPositionLocal
187   Вызывает UpdateCurrentDrawPath()
```

<a id="sym-260063"></a>

## USeamSculptTool::OnEndDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 191 · function

```
void USeamSculptTool::OnEndDrag(const FRay & Ray)
```

AST · строки 191–203

```
193 Вызывает UBaseBrushTool::OnEndDrag(Ray)
195 Если (CaptureState == EActiveCaptureState::DrawNewPath)
197   Вызывает CreateSeamAlongPath()
198   Вызывает CurDrawPath.Reset()
199   Вызывает LongTransactions.Close(GetToolManager())
202 Записывает в CaptureState значение EActiveCaptureState::NoState
```

<a id="sym-260064"></a>

## USeamSculptTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 205 · function

```
bool USeamSculptTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 205–223

```
207 Объявляет — bool bHit = UDynamicMeshBrushTool::OnUpdateHover(DevicePos);
208 Если (bHit)
210   Объявляет — FVector3d LocalRayDir = MeshTransform.InverseTransformVector((FVector3d)DevicePos.WorldRay.Direction);
211   Объявляет — FVector3d LocalPos = MeshTransform.InverseTransformPosition((FVector3d)LastBrushStamp.WorldPosition);
212   Объявляет — double NearDistSqr;
213   Объявляет — int32 NewSnapVertex = PreviewMesh->GetSpatial()->FindNearestVertex(LocalPos, NearDistSqr);
214   Объявляет — FVector3d SnapNormal = (FVector3d)InputMesh->GetVertexNormal(NewSnapVertex);
215   Если (Settings->bHitBackFaces || SnapNormal.Dot(LocalRayDir) < 0)
217     Записывает в CurrentSnapVertex значение NewSnapVertex
218     Записывает в CurrentSnapPositionLocal значение PreviewMesh->GetMesh()->GetVertex(CurrentSnapVertex)
222 Возвращает bHit
```

<a id="sym-260065"></a>

## USeamSculptTool::UpdateCurrentDrawPath

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 226 · function

```
void USeamSculptTool::UpdateCurrentDrawPath()
```

AST · строки 226–263

```
228 Вызывает CurDrawPath.Reset()
229 Если (DrawPathStartVertex == CurrentSnapVertex || CurrentSnapVertex < 0 || DrawPathStartVertex < 0)
231   Завершает вызов без значения
234 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetPreviewDynamicMesh();
235 Объявляет — TMeshDijkstra<FDynamicMesh3> PathFinder(Mesh);
237 Если (Settings->PathSimilarityWeight > 0 && MeshMaxDim > 0)
239   Записывает в PathFinder.bEnableDistanceWeighting значение true
241   Объявляет — FLine3d DirectLine = FLine3d::FromPoints(Mesh->GetVertex(DrawPathStartVertex), Mesh->GetVertex(CurrentSnapVertex));
242   Записывает в PathFinder.GetWeightedDistanceFunc значение [this, Mesh, DirectLine](int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance) { double SimilarityMetric = SquaredDistanceFromLineIntegratedAlongSegment( DirectLine, FSegment3d(Mesh->GetVertex(FromVid), Mesh->GetVertex(ToVid))); // We want the relative path weights to not change if the mesh is uniformly scaled by a positive scalar s. // Our similarity metric is proportional to s^3, so divide by max dim squared to make it proportional // to s like EuclideanDistance, so that the final result is just scaled by s. We don't do cube root // because our adjustment needs to be distributive, to avoid being sensitive to path tesselation. SimilarityMetric /= (MeshMaxDim * MeshMaxDim); return EuclideanDistance + Settings->PathSimilarityWeight * SimilarityMetric; }
257 Объявляет — TArray<TMeshDijkstra<FDynamicMesh3>::FSeedPoint> SeedPoints;
258 Вызывает SeedPoints.Add({ DrawPathStartVertex, DrawPathStartVertex, 0 })
259 Если ( PathFinder.ComputeToTargetPoint(SeedPoints, CurrentSnapVertex) )
261   Вызывает PathFinder.FindPathToNearestSeed(CurrentSnapVertex, CurDrawPath)
```

<a id="sym-260066"></a>

## USeamSculptTool::UpdateCurrentDrawPath::__anon1dc933d80402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 243 · function

```
USeamSculptTool::UpdateCurrentDrawPath::__anon1dc933d80402(int32 FromVid, int32 ToVid, int32 SeedVid, double EuclideanDistance)
```

Лямбда AST · строки 243–254

```
242 Захват лямбды — [this, Mesh, DirectLine]
244 Объявляет — double SimilarityMetric = SquaredDistanceFromLineIntegratedAlongSegment( DirectLine, FSegment3d(Mesh->GetVertex(FromVid), Mesh->GetVertex(ToVid)));
251 Обновляет SimilarityMetric операцией /= с (MeshMaxDim * MeshMaxDim)
253 Возвращает EuclideanDistance + Settings->PathSimilarityWeight * SimilarityMetric
```

<a id="sym-260067"></a>

## USeamSculptTool::ApplyStamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 268 · function

```
void USeamSculptTool::ApplyStamp(const FBrushStampData & Stamp)
```

AST · строки 268–270

```
269 Пустое тело функции.
```

<a id="sym-260068"></a>

## USeamSculptTool::InitPreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 274 · function

```
void USeamSculptTool::InitPreviewGeometry()
```

AST · строки 274–300

```
276 Объявляет — FColor BoundaryColor = FColor(15, 15, 255);
277 Объявляет — float BoundaryThickness = 6.0;
278 Объявляет — FColor SeamColor = FColor(25, 150, 25);
279 Объявляет — float SeamThickness = 4.0;
281 Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetPreviewDynamicMesh();
283 Объявляет — int32 UVLayer = 0;
284 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = Mesh->Attributes()->GetUVLayer(UVLayer);
287 Объявляет — ULineSetComponent* BoundaryLines = PreviewGeom->AddLineSet(TEXT("BoundaryEdges"));
288 Перебор — for (int32 eid : Mesh->EdgeIndicesItr())
290   Если (Mesh->IsBoundaryEdge(eid))
292     Объявляет — FVector3d A, B;
293     Вызывает Mesh->GetEdgeV(eid, A, B)
294     Вызывает BoundaryLines->AddLine((FVector)A, (FVector)B, BoundaryColor, BoundaryThickness)
298 Объявляет — ULineSetComponent* SeamLines = PreviewGeom->AddLineSet(TEXT("Seams"));
299 Вызывает UpdatePreviewGeometry()
```

<a id="sym-260069"></a>

## USeamSculptTool::UpdatePreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 303 · function

```
void USeamSculptTool::UpdatePreviewGeometry()
```

AST · строки 303–326

```
305 Объявляет — FColor SeamColor = FColor(25, 150, 25);
306 Объявляет — float SeamThickness = 4.0;
308 Объявляет — const FDynamicMesh3* BaseMesh = InputMesh.Get();
309 Объявляет — const FDynamicMesh3* CurMesh = PreviewMesh->GetMesh();
311 Объявляет — int32 UVLayer = 0;
312 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = CurMesh->Attributes()->GetUVLayer(UVLayer);
314 Объявляет — ULineSetComponent* SeamLines = PreviewGeom->FindLineSet(TEXT("Seams"));
315 Вызывает SeamLines->Clear()
316 Перебор — for (int32 eid : CurMesh->EdgeIndicesItr())
318   Если (UVOverlay->IsSeamEdge(eid))
320     Объявляет — FIndex2i EdgeV = CurMesh->GetEdgeV(eid);
321     Объявляет — FVector3d V0 = BaseMesh->GetVertex(EdgeV.A) + NormalOffset * (FVector3d)BaseMesh->GetVertexNormal(EdgeV.A);
322     Объявляет — FVector3d V1 = BaseMesh->GetVertex(EdgeV.B) + NormalOffset * (FVector3d)BaseMesh->GetVertexNormal(EdgeV.B);
323     Вызывает SeamLines->AddLine((FVector)V0, (FVector)V1, SeamColor, SeamThickness)
```

<a id="sym-260070"></a>

## USeamSculptTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 331 · function

```
void USeamSculptTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 331–357

```
333 Объявляет — FToolDataVisualizer Draw;
334 Вызывает Draw.BeginFrame(RenderAPI)
335 Вызывает Draw.PushTransform(PreviewMesh->GetTransform())
337 Если (CurrentSnapVertex >= 0)
339   Вызывает Draw.DrawPoint(CurrentSnapPositionLocal, FLinearColor(0, 1, 0), 8.0, false)
342 Если (CaptureState == EActiveCaptureState::DrawNewPath)
344   Вызывает Draw.DrawPoint(DrawPathStartPositionLocal, FLinearColor(0, 1, 1), 10.0, false)
346   Объявляет — const FDynamicMesh3* Mesh = InputMesh.Get();
347   Объявляет — int32 PathLen = CurDrawPath.Num();
348   Цикл — for (int32 k = 0; k < PathLen - 1; ++k)
350     Объявляет — FVector3d V0 = Mesh->GetVertex(CurDrawPath[k]) + NormalOffset*(FVector3d)Mesh->GetVertexNormal(CurDrawPath[k]);
351     Объявляет — FVector3d V1 = Mesh->GetVertex(CurDrawPath[k+1]) + NormalOffset*(FVector3d)Mesh->GetVertexNormal(CurDrawPath[k+1]);
352     Вызывает Draw.DrawLine( (FVector)V0, (FVector)V1, FLinearColor(0,1,0), 2.0, false)
356 Вызывает Draw.EndFrame()
```

<a id="sym-260071"></a>

## USeamSculptTool::CreateSeamAlongPath

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 363 · function

```
void USeamSculptTool::CreateSeamAlongPath()
```

AST · строки 363–389

```
365 Если (CurDrawPath.Num() > 1)
367   Объявляет — TUniquePtr<FMeshChange> MeshEditChange = PreviewMesh->TrackedEditMesh([&](FDynamicMesh3& Mesh, FDynamicMeshChangeTracker& Tracker) { Tracker.SaveVertexOneRingTriangles(CurDrawPath, true); TSet<int32> PathEids; for (int32 i = 0; i < CurDrawPath.Num() - 1; ++i) { int32 Eid = Mesh.FindEdge(CurDrawPath[i], CurDrawPath[i + 1]); if (ensure(Eid != IndexConstants::InvalidID)) { PathEids.Add(Eid); } } FDynamicMeshUVEditor UVEditor(&Mesh, 0, false); UVEditor.CreateSeamsAtEdges(PathEids); });
384   Вызывает GetToolManager()->EmitObjectChange(PreviewMesh, MoveTemp(MeshEditChange), LOCTEXT("CreateSeamChange", "Add UV Seam"))
385   Вызывает CurDrawPath.Reset()
388 Записывает в bPreviewGeometryNeedsUpdate значение true
```

<a id="sym-260072"></a>

## USeamSculptTool::CreateSeamAlongPath::__anon1dc933d80502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SeamSculptTool.cpp, строка 368 · function

```
USeamSculptTool::CreateSeamAlongPath::__anon1dc933d80502(FDynamicMesh3& Mesh, FDynamicMeshChangeTracker& Tracker)
```

Лямбда AST · строки 368–382

```
367 Захват лямбды — [&]
369 Вызывает Tracker.SaveVertexOneRingTriangles(CurDrawPath, true)
371 Объявляет — TSet<int32> PathEids;
372 Цикл — for (int32 i = 0; i < CurDrawPath.Num() - 1; ++i)
374   Объявляет — int32 Eid = Mesh.FindEdge(CurDrawPath[i], CurDrawPath[i + 1]);
375   Если (ensure(Eid != IndexConstants::InvalidID))
377     Вызывает PathEids.Add(Eid)
380 Объявляет — FDynamicMeshUVEditor UVEditor(&Mesh, 0, false);
381 Вызывает UVEditor.CreateSeamsAtEdges(PathEids)
```

<a id="sym-260073"></a>

## USelfUnionMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 26 · function

```
void USelfUnionMeshesTool::SetupProperties()
```

AST · строки 26–37

```
28 Вызывает Super::SetupProperties()
29 Записывает в Properties значение NewObject<USelfUnionMeshesToolProperties>(this)
30 Вызывает Properties->RestoreProperties(this)
31 Вызывает AddToolPropertySource(Properties)
33 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Merge"))
34 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Compute a Self-Union of the input meshes, to resolve self-intersections. Use the transform gizmos to tweak the positions of the input objects (can help to resolve errors/failures)"), EToolMessageLevel::UserNotification)
```

<a id="sym-260074"></a>

## USelfUnionMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 40 · function

```
void USelfUnionMeshesTool::SaveProperties()
```

AST · строки 40–44

```
42 Вызывает Super::SaveProperties()
43 Вызывает Properties->SaveProperties(this)
```

<a id="sym-260075"></a>

## USelfUnionMeshesTool::TransformChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 47 · function

```
void USelfUnionMeshesTool::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 47–51

```
49 Вызывает ConvertInputsAndSetPreviewMaterials(false)
50 Вызывает Preview->InvalidateResult()
```

<a id="sym-260076"></a>

## USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 54 · function

```
void USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 54–163

```
56 Объявляет — FComponentMaterialSet AllMaterialSet;
57 Объявляет — TMap<UMaterialInterface*, int> KnownMaterials;
58 Объявляет — TArray<TArray<int>> MaterialRemap;
58 Вызывает MaterialRemap.SetNum(Targets.Num())
60 Если (!Properties->bOnlyUseFirstMeshMaterials)
62   Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
64     Объявляет — const FComponentMaterialSet ComponentMaterialSet = UE::ToolTarget::GetMaterialSet(Targets[ComponentIdx]);
65     Перебор — for (UMaterialInterface* Mat : ComponentMaterialSet.Materials)
67       Объявляет — int* FoundMatIdx = KnownMaterials.Find(Mat);
68       Объявляет — int MatIdx;
69       Если (FoundMatIdx)
71         Записывает в MatIdx значение *FoundMatIdx
73       Иначе
75         Записывает в MatIdx значение AllMaterialSet.Materials.Add(Mat)
76         Вызывает KnownMaterials.Add(Mat, MatIdx)
78       Вызывает MaterialRemap[ComponentIdx].Add(MatIdx)
82 Иначе
84   Записывает в AllMaterialSet значение UE::ToolTarget::GetMaterialSet(Targets[0])
85   Цикл — for (int MatIdx = 0; MatIdx < AllMaterialSet.Materials.Num(); MatIdx++)
87     Вызывает MaterialRemap[0].Add(MatIdx)
89   Цикл — for (int ComponentIdx = 1; ComponentIdx < Targets.Num(); ComponentIdx++)
91     Вызывает MaterialRemap[ComponentIdx].Init(0, Cast<IMaterialProvider>(Targets[ComponentIdx])->GetNumMaterials())
95 Записывает в CombinedSourceMeshes значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
96 Вызывает CombinedSourceMeshes->EnableAttributes()
97 Вызывает CombinedSourceMeshes->EnableTriangleGroups(0)
98 Вызывает CombinedSourceMeshes->Attributes()->EnableMaterialID()
99 Вызывает CombinedSourceMeshes->Attributes()->EnablePrimaryColors()
100 Объявляет — FDynamicMeshEditor AppendEditor(CombinedSourceMeshes.Get());
102 Записывает в CombinedCenter значение FVector3d(0, 0, 0)
103 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
105   Обновляет CombinedCenter операцией += с TransformProxies[ComponentIdx]->GetTransform().GetTranslation()
107 Обновляет CombinedCenter операцией /= с double(Targets.Num())
110 Объявляет — bool bNeedColorAttr = false;
111 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
113   Объявляет — FDynamicMesh3 ComponentMesh = UE::ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx]);
114   Записывает в bNeedColorAttr значение bNeedColorAttr || (ComponentMesh.Attributes()->HasPrimaryColors())
116   Вызывает ComponentMesh.EnableAttributes()
117   Вызывает ComponentMesh.Attributes()->EnableMaterialID()
118   Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = ComponentMesh.Attributes()->GetMaterialID();
119   Объявляет — int32 NumComponentMaterials = MaterialRemap[ComponentIdx].Num();
121   Если (NumComponentMaterials > 0)
123     Перебор — for (int TID : ComponentMesh.TriangleIndicesItr())
125       Объявляет — int32 MID = MaterialIDs->GetValue(TID);
126       Вызывает MaterialIDs->SetValue(TID, MaterialRemap[ComponentIdx][MID >= 0 && MID < NumComponentMaterials ? MID : 0])
129   Объявляет — FTransformSRT3d WorldTransform = TransformProxies[ComponentIdx]->GetTransform();
130   Если (WorldTransform.GetDeterminant() < 0)
132     Вызывает ComponentMesh.ReverseOrientation(false)
136   Объявляет — const int NumUVLayers = FMath::Max(CombinedSourceMeshes->Attributes()->NumUVLayers(), ComponentMesh.Attributes()->NumUVLayers());
137   Вызывает CombinedSourceMeshes->Attributes()->SetNumUVLayers(NumUVLayers)
139   Объявляет — FMeshIndexMappings IndexMaps;
140   Вызывает AppendEditor.AppendMesh(&ComponentMesh, IndexMaps, [WorldTransform, this](int VID, const FVector3d& Pos) { return WorldTransform.TransformPosition(Pos) - CombinedCenter; }, [WorldTransform](int VID, const FVector3d& Normal) { return WorldTransform.TransformNormal(Normal); } )
151 Если (!bNeedColorAttr)
153   Вызывает CombinedSourceMeshes->Attributes()->DisablePrimaryColors()
156 Вызывает Preview->ConfigureMaterials(AllMaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
158 Если (bSetPreviewMesh)
160   Вызывает Preview->PreviewMesh->UpdatePreview(CombinedSourceMeshes.Get())
161   Вызывает Preview->PreviewMesh->SetTransform(FTransform(CombinedCenter))
```

<a id="sym-260077"></a>

## USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials::__anon17f8592f0102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 142 · function

```
USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials::__anon17f8592f0102(int VID, const FVector3d& Pos)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [WorldTransform, this]
143 Возвращает WorldTransform.TransformPosition(Pos) - CombinedCenter
```

<a id="sym-260078"></a>

## USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials::__anon17f8592f0202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 146 · function

```
USelfUnionMeshesTool::ConvertInputsAndSetPreviewMaterials::__anon17f8592f0202(int VID, const FVector3d& Normal)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [WorldTransform]
147 Возвращает WorldTransform.TransformNormal(Normal)
```

<a id="sym-260079"></a>

## USelfUnionMeshesTool::SetPreviewCallbacks

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 166 · function

```
void USelfUnionMeshesTool::SetPreviewCallbacks()
```

AST · строки 166–187

```
168 Записывает в DrawnLineSet значение NewObject<ULineSetComponent>(Preview->PreviewMesh->GetRootComponent())
169 Вызывает DrawnLineSet->SetupAttachment(Preview->PreviewMesh->GetRootComponent())
170 Вызывает DrawnLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetToolManager()))
171 Вызывает DrawnLineSet->RegisterComponent()
173 Вызывает Preview->OnOpCompleted.AddLambda( [this](const FDynamicMeshOperator* Op) { const FSelfUnionMeshesOp* UnionOp = (const FSelfUnionMeshesOp*)(Op); CreatedBoundaryEdges = UnionOp->GetCreatedBoundaryEdges(); } )
180 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute*) { GetToolManager()->PostInvalidation(); UpdateVisualization(); } )
```

<a id="sym-260080"></a>

## USelfUnionMeshesTool::SetPreviewCallbacks::__anon17f8592f0302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 175 · function

```
USelfUnionMeshesTool::SetPreviewCallbacks::__anon17f8592f0302(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [this]
176 Объявляет — const FSelfUnionMeshesOp* UnionOp = (const FSelfUnionMeshesOp*)(Op);
177 Записывает в CreatedBoundaryEdges значение UnionOp->GetCreatedBoundaryEdges()
```

<a id="sym-260081"></a>

## USelfUnionMeshesTool::SetPreviewCallbacks::__anon17f8592f0402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 182 · function

```
USelfUnionMeshesTool::SetPreviewCallbacks::__anon17f8592f0402(const UMeshOpPreviewWithBackgroundCompute*)
```

Лямбда AST · строки 182–185

```
181 Захват лямбды — [this]
183 Вызывает GetToolManager()->PostInvalidation()
184 Вызывает UpdateVisualization()
```

<a id="sym-260082"></a>

## USelfUnionMeshesTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 190 · function

```
void USelfUnionMeshesTool::UpdateVisualization()
```

AST · строки 190–209

```
192 Объявляет — FColor BoundaryEdgeColor(240, 15, 15);
193 Объявляет — float BoundaryEdgeThickness = 2.0;
194 Объявляет — float BoundaryEdgeDepthBias = 2.0f;
196 Объявляет — const FDynamicMesh3* TargetMesh = Preview->PreviewMesh->GetPreviewDynamicMesh();
197 Объявляет — FVector3d A, B;
199 Вызывает DrawnLineSet->Clear()
200 Вызывает DrawnLineSet->SetWorldTransform(Preview->PreviewMesh->GetTransform())
201 Если (Properties->bShowNewBoundaryEdges)
203   Перебор — for (int EID : CreatedBoundaryEdges)
205     Вызывает TargetMesh->GetEdgeV(EID, A, B)
206     Вызывает DrawnLineSet->AddLine((FVector)A, (FVector)B, BoundaryEdgeColor, BoundaryEdgeThickness, BoundaryEdgeDepthBias)
```

<a id="sym-260083"></a>

## USelfUnionMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 212 · function

```
TUniquePtr<FDynamicMeshOperator> USelfUnionMeshesTool::MakeNewOperator()
```

AST · строки 212–225

```
214 Объявляет — TUniquePtr<FSelfUnionMeshesOp> Op = MakeUnique<FSelfUnionMeshesOp>();
216 Записывает в Op->bAttemptFixHoles значение Properties->bTryFixHoles
217 Записывает в Op->bTryCollapseExtraEdges значение Properties->bTryCollapseEdges
218 Записывает в Op->WindingNumberThreshold значение Properties->WindingThreshold
219 Записывает в Op->bTrimFlaps значение Properties->bTrimFlaps
221 Вызывает Op->SetResultTransform(FTransformSRT3d(CombinedCenter))
222 Записывает в Op->CombinedMesh значение CombinedSourceMeshes
224 Возвращает Op
```

<a id="sym-260084"></a>

## USelfUnionMeshesTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 228 · function

```
void USelfUnionMeshesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 228–253

```
230 Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(USelfUnionMeshesToolProperties, bOnlyUseFirstMeshMaterials)))
232   Если (!AreAllTargetsValid())
234     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("InvalidTargets", "Target meshes are no longer valid"), EToolMessageLevel::UserWarning)
235     Завершает вызов без значения
237   Вызывает ConvertInputsAndSetPreviewMaterials(false)
238   Вызывает Preview->InvalidateResult()
240 Иначе
240   Если (PropertySet == HandleSourcesProperties)
244   Иначе
244     Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(USelfUnionMeshesToolProperties, bShowNewBoundaryEdges)))
246       Вызывает GetToolManager()->PostInvalidation()
247       Вызывает UpdateVisualization()
249     Иначе
251       Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-260085"></a>

## USelfUnionMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 256 · function

```
FString USelfUnionMeshesTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "Merge". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает TEXT("Merge")
```

<a id="sym-260086"></a>

## USelfUnionMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SelfUnionMeshesTool.cpp, строка 262 · function

```
FText USelfUnionMeshesTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "SelfUnionMeshes", "Merge Meshes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает LOCTEXT("SelfUnionMeshes", "Merge Meshes")
```

<a id="sym-260087"></a>

## UBaseMeshFromSplinesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 24 · function

```
void UBaseMeshFromSplinesTool::Setup()
```

AST · строки 24–55

```
26 Вызывает UInteractiveTool::Setup()
30 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
31 Вызывает OutputTypeProperties->InitializeDefault()
32 Вызывает OutputTypeProperties->RestoreProperties(this)
33 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
34 Вызывает AddToolPropertySource(OutputTypeProperties)
36 Записывает в MaterialProperties значение NewObject<UNewMeshMaterialProperties>(this)
37 Вызывает AddToolPropertySource(MaterialProperties)
38 Вызывает MaterialProperties->RestoreProperties(this)
40 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
41 Вызывает Preview->Setup(GetTargetWorld(), this)
42 Вызывает Preview->PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
43 Вызывает Preview->ConfigureMaterials(MaterialProperties->Material.Get(), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
45 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
47 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview) { UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning); } )
54 Вызывает PollSplineUpdates()
```

<a id="sym-260088"></a>

## UBaseMeshFromSplinesTool::Setup::__anon932576be0102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 33 · function

```
UBaseMeshFromSplinesTool::Setup::__anon932576be0102(FString)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [this]
33 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-260089"></a>

## UBaseMeshFromSplinesTool::Setup::__anon932576be0202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 49 · function

```
UBaseMeshFromSplinesTool::Setup::__anon932576be0202(const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Вызывает UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning)
```

<a id="sym-260090"></a>

## UBaseMeshFromSplinesTool::PollSplineUpdates

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 57 · function

```
void UBaseMeshFromSplinesTool::PollSplineUpdates()
```

AST · строки 57–104

```
59 Если (bLostInputSpline)
61   Завершает вызов без значения
64 Объявляет — bool bSplinesUpdated = false;
65 Объявляет — int32 SplineIdx = 0;
66 Вызывает EnumerateSplines([this, &bSplinesUpdated, &SplineIdx](USplineComponent* SplineComponent) { int32 Version = SplineComponent->GetVersion(); FTransform Transform = SplineComponent->GetComponentTransform(); if (SplineIdx >= LastSplineVersions.Num()) { bSplinesUpdated = true; LastSplineVersions.Add(Version); LastSplineTransforms.Add(Transform); } else if (LastSplineVersions[SplineIdx] != Version || !LastSplineTransforms[SplineIdx].Equals(Transform)) { bSplinesUpdated = true; } LastSplineVersions[SplineIdx] = Version; LastSplineTransforms[SplineIdx] = Transform; ++SplineIdx; })
84 Если (LastSplineVersions.Num() != SplineIdx)
86   Если (SplineIdx < LastSplineVersions.Num())
88     Записывает в bLostInputSpline значение true
89     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("LostSpline", "Tool lost reference to an input spline; cannot respond to further spline changes."), EToolMessageLevel::UserWarning)
92     Завершает вызов без значения
94   Вызывает LastSplineVersions.SetNum(SplineIdx)
95   Вызывает LastSplineTransforms.SetNum(SplineIdx)
96   Записывает в bSplinesUpdated значение true
98 Если (bSplinesUpdated)
100   Вызывает OnSplineUpdate()
102   Вызывает Preview->InvalidateResult()
```

<a id="sym-260091"></a>

## UBaseMeshFromSplinesTool::PollSplineUpdates::__anon932576be0302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 67 · function

```
UBaseMeshFromSplinesTool::PollSplineUpdates::__anon932576be0302(USplineComponent* SplineComponent)
```

Лямбда AST · строки 67–83

```
66 Захват лямбды — [this, &bSplinesUpdated, &SplineIdx]
68 Объявляет — int32 Version = SplineComponent->GetVersion();
69 Объявляет — FTransform Transform = SplineComponent->GetComponentTransform();
70 Если (SplineIdx >= LastSplineVersions.Num())
72   Записывает в bSplinesUpdated значение true
73   Вызывает LastSplineVersions.Add(Version)
74   Вызывает LastSplineTransforms.Add(Transform)
76 Иначе
76   Если (LastSplineVersions[SplineIdx] != Version || !LastSplineTransforms[SplineIdx].Equals(Transform))
78     Записывает в bSplinesUpdated значение true
80 Записывает в LastSplineVersions[SplineIdx] значение Version
81 Записывает в LastSplineTransforms[SplineIdx] значение Transform
82 Операция — ++SplineIdx
```

<a id="sym-260092"></a>

## UBaseMeshFromSplinesTool::GetFirstSpline

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 106 · function

```
USplineComponent * UBaseMeshFromSplinesTool::GetFirstSpline() const
```

AST · строки 106–123

```
108 Объявляет — USplineComponent* ToRet = nullptr;
109 Цикл — for (int32 ActorIdx = 0; !ToRet && ActorIdx < ActorsWithSplines.Num(); ++ActorIdx)
111   Если (AActor* Actor = ActorsWithSplines[ActorIdx].Get())
113     Вызывает Actor->ForEachComponent<USplineComponent>(false, [&ToRet](USplineComponent* SplineComponent) { if (!ToRet) { ToRet = SplineComponent; } })
122 Возвращает ToRet
```

<a id="sym-260093"></a>

## UBaseMeshFromSplinesTool::GetFirstSpline::__anon932576be0402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 114 · function

```
UBaseMeshFromSplinesTool::GetFirstSpline::__anon932576be0402(USplineComponent* SplineComponent)
```

Лямбда AST · строки 114–119

```
113 Захват лямбды — [&ToRet]
115 Если (!ToRet)
117   Записывает в ToRet значение SplineComponent
```

<a id="sym-260094"></a>

## UBaseMeshFromSplinesTool::GetLastSpline

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 125 · function

```
USplineComponent * UBaseMeshFromSplinesTool::GetLastSpline() const
```

AST · строки 125–139

```
127 Объявляет — USplineComponent* ToRet = nullptr;
128 Цикл — for (int32 ActorIdx = ActorsWithSplines.Num() - 1; !ToRet && ActorIdx >= 0; --ActorIdx)
130   Если (AActor* Actor = ActorsWithSplines[ActorIdx].Get())
132     Вызывает Actor->ForEachComponent<USplineComponent>(false, [&ToRet](USplineComponent* SplineComponent) { ToRet = SplineComponent; })
138 Возвращает ToRet
```

<a id="sym-260095"></a>

## UBaseMeshFromSplinesTool::GetLastSpline::__anon932576be0502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 133 · function

```
UBaseMeshFromSplinesTool::GetLastSpline::__anon932576be0502(USplineComponent* SplineComponent)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [&ToRet]
134 Записывает в ToRet значение SplineComponent
```

<a id="sym-260096"></a>

## UBaseMeshFromSplinesTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 141 · function

```
void UBaseMeshFromSplinesTool::OnTick(float DeltaTime)
```

AST · строки 141–149

```
143 Вызывает PollSplineUpdates()
145 Если (Preview)
147   Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-260097"></a>

## UBaseMeshFromSplinesTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 151 · function

```
void UBaseMeshFromSplinesTool::SetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в TargetWorld значение World
```

<a id="sym-260098"></a>

## UBaseMeshFromSplinesTool::GetTargetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 156 · function

```
UWorld * UBaseMeshFromSplinesTool::GetTargetWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает TargetWorld.Get()
```

<a id="sym-260099"></a>

## UBaseMeshFromSplinesTool::HandleOperatorTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 161 · function

```
FTransform3d UBaseMeshFromSplinesTool::HandleOperatorTransform(const FDynamicMeshOpResult & OpResult)
```

AST · строки 161–183

```
163 Объявляет — FTransform3d NewTransform;
164 Если (ActorsWithSplines.Num() == 1 && ActorsWithSplines[0].IsValid())
166   Объявляет — FTransform3d ActorToWorld = (FTransform3d)ActorsWithSplines[0]->GetTransform();
167   Вызывает MeshTransforms::ApplyTransform(*OpResult.Mesh, OpResult.Transform, true)
168   Вызывает MeshTransforms::ApplyTransformInverse(*OpResult.Mesh, ActorToWorld, true)
169   Записывает в NewTransform значение ActorToWorld
171 Иначе
173   Объявляет — FVector3d Center = OpResult.Mesh->GetBounds().Center();
174   Объявляет — double Rescale = OpResult.Transform.GetScale().X;
175   Объявляет — FTransform3d LocalTransform(-Center * Rescale);
176   Вызывает LocalTransform.SetScale3D(FVector3d(Rescale, Rescale, Rescale))
177   Вызывает MeshTransforms::ApplyTransform(*OpResult.Mesh, LocalTransform, true)
178   Записывает в NewTransform значение OpResult.Transform
179   Вызывает NewTransform.SetScale3D(FVector3d::One())
180   Вызывает NewTransform.SetTranslation(NewTransform.GetTranslation() + NewTransform.TransformVector(Center * Rescale))
182 Возвращает NewTransform
```

<a id="sym-260100"></a>

## UBaseMeshFromSplinesTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 185 · function

```
void UBaseMeshFromSplinesTool::GenerateAsset(const FDynamicMeshOpResult & OpResult)
```

AST · строки 185–205

```
187 Если (OpResult.Mesh.Get() == nullptr)
187   Завершает вызов без значения
189 Объявляет — FTransform3d NewTransform = HandleOperatorTransform(OpResult);
191 Объявляет — FString BaseName = GeneratedAssetBaseName();
193 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
194 Записывает в NewMeshObjectParams.TargetWorld значение GetTargetWorld()
195 Записывает в NewMeshObjectParams.Transform значение (FTransform)NewTransform
196 Записывает в NewMeshObjectParams.BaseName значение BaseName
197 Вызывает NewMeshObjectParams.Materials.Add(MaterialProperties->Material.Get())
198 Вызывает NewMeshObjectParams.SetMesh(OpResult.Mesh.Get())
199 Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
200 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
201 Если (Result.IsOK() && Result.NewActor != nullptr)
203   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
```

<a id="sym-260101"></a>

## UBaseMeshFromSplinesTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 207 · function

```
void UBaseMeshFromSplinesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 207–223

```
209 Если (Property && (PropertySet == OutputTypeProperties))
211   Завершает вызов без значения
214 Если (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNewMeshMaterialProperties, Material))
216   Вызывает Preview->ConfigureMaterials(MaterialProperties->Material.Get(), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
220 Вызывает Preview->PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
222 Вызывает Preview->InvalidateResult()
```

<a id="sym-260102"></a>

## UBaseMeshFromSplinesTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 225 · function

```
void UBaseMeshFromSplinesTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 225–248

```
227 Вызывает OutputTypeProperties->SaveProperties(this)
228 Вызывает MaterialProperties->SaveProperties(this)
230 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
232 Если (ShutdownType == EToolShutdownType::Accept)
234   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SweepSplineAction", "Spline Triangulation"))
237   Вызывает GenerateAsset(Result)
239   Вызывает GetToolManager()->EndUndoTransaction()
242 Записывает в TargetWorld значение nullptr
243 Записывает в Preview значение nullptr
244 Записывает в MaterialProperties значение nullptr
245 Записывает в OutputTypeProperties значение nullptr
247 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-260103"></a>

## UBaseMeshFromSplinesTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 250 · function

```
bool UBaseMeshFromSplinesTool::CanAccept() const
```

Возвращает результат Preview->HaveValidNonEmptyResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает Preview->HaveValidNonEmptyResult()
```

<a id="sym-260104"></a>

## UBaseMeshFromSplinesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 255 · function

```
TUniquePtr<FDynamicMeshOperator> UBaseMeshFromSplinesTool::MakeNewOperator()
```

AST · строки 255–259

```
257 Вызывает checkNoEntry()
258 Возвращает TUniquePtr<FDynamicMeshOperator>()
```

<a id="sym-260105"></a>

## UBaseMeshFromSplinesToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 263 · function

```
bool UBaseMeshFromSplinesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 263–271

```
265 Объявляет — int32 NumSplines = ToolBuilderUtil::CountComponents(SceneState, [&](UActorComponent* Object) -> bool { return Object && Object->IsA<USplineComponent>(); });
269 Объявляет — FIndex2i SupportedRange = GetSupportedSplineCountRange();
270 Возвращает (NumSplines >= SupportedRange.A && (SupportedRange.B == -1 || NumSplines <= SupportedRange.B))
```

<a id="sym-260106"></a>

## UBaseMeshFromSplinesToolBuilder::CanBuildTool::__anon932576be0602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 266 · function

```
bool UBaseMeshFromSplinesToolBuilder::CanBuildTool::__anon932576be0602(UActorComponent* Object)
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [&]
267 Возвращает Object && Object->IsA<USplineComponent>()
```

<a id="sym-260107"></a>

## UBaseMeshFromSplinesToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 273 · function

```
void UBaseMeshFromSplinesToolBuilder::InitializeNewTool(UBaseMeshFromSplinesTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 273–292

```
275 Объявляет — TArray<UActorComponent*> Components = ToolBuilderUtil::FindAllComponents(SceneState, [&](UActorComponent* Object) { return Object && Object->IsA<USplineComponent>(); });
279 Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsWithSplines;
280 Объявляет — TSet<AActor*> FoundActors;
281 Перебор — for (UActorComponent* Component : Components)
283   Объявляет — AActor* ActorWithSpline = Component->GetOwner();
284   Если (!FoundActors.Contains(ActorWithSpline))
286     Вызывает FoundActors.Add(ActorWithSpline)
287     Вызывает ActorsWithSplines.Add(ActorWithSpline)
290 Вызывает NewTool->SetSplineActors(MoveTemp(ActorsWithSplines))
291 Вызывает NewTool->SetWorld(SceneState.World)
```

<a id="sym-260108"></a>

## UBaseMeshFromSplinesToolBuilder::InitializeNewTool::__anon932576be0702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/Splines/BaseMeshFromSplinesTool.cpp, строка 276 · function

```
UBaseMeshFromSplinesToolBuilder::InitializeNewTool::__anon932576be0702(UActorComponent* Object)
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — [&]
277 Возвращает Object && Object->IsA<USplineComponent>()
```

<a id="sym-260109"></a>

## USplitMeshesToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 32 · function

```
const FToolTargetTypeRequirements & USplitMeshesToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 32–40

```
34 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
39 Возвращает TypeRequirements
```

<a id="sym-260110"></a>

## USplitMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 42 · function

```
UMultiTargetWithSelectionTool * USplitMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 42–45

```
44 Возвращает NewObject<USplitMeshesTool>(SceneState.ToolManager)
```

<a id="sym-260111"></a>

## USplitMeshesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 54 · function

```
void USplitMeshesTool::Setup()
```

AST · строки 54–99

```
56 Вызывает UInteractiveTool::Setup()
58 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
59 Вызывает OutputTypeProperties->InitializeDefaultWithAuto()
60 Записывает в OutputTypeProperties->OutputType значение UCreateMeshObjectTypeProperties::AutoIdentifier
61 Вызывает OutputTypeProperties->RestoreProperties(this, TEXT("OutputTypeFromInputTool"))
62 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
63 Вызывает AddToolPropertySource(OutputTypeProperties)
65 Записывает в BasicProperties значение NewObject<USplitMeshesToolProperties>(this)
66 Вызывает BasicProperties->RestoreProperties(this)
67 Вызывает BasicProperties->WatchProperty(BasicProperties->SplitMethod, [this](ESplitMeshesMethod) { UpdateSplitMeshes(); })
68 Вызывает BasicProperties->WatchProperty(BasicProperties->ConnectVerticesThreshold, [this](double) { UpdateSplitMeshes(); })
69 Вызывает BasicProperties->WatchProperty(BasicProperties->bShowPreview, [this](bool bShowPreview) { UpdatePreviewVisibility(bShowPreview); })
70 Вызывает AddToolPropertySource(BasicProperties)
72 Объявляет — static FGetMeshParameters GetMeshParams;
73 Записывает в GetMeshParams.bWantMeshTangents значение true
75 Вызывает SourceMeshes.SetNum(Targets.Num())
76 Объявляет — bool bHasSelection = false;
77 Цикл — for (int32 k = 0; k < Targets.Num(); ++k)
79   Записывает в SourceMeshes[k].Mesh значение UE::ToolTarget::GetDynamicMeshCopy(Targets[k], GetMeshParams)
80   Записывает в SourceMeshes[k].Materials значение UE::ToolTarget::GetMaterialSet(Targets[k]).Materials
81   Записывает в bHasSelection значение bHasSelection || HasGeometrySelection(k)
83 Записывает в BasicProperties->bIsInSelectionMode значение bHasSelection
85 Вызывает PerTargetPreviews.Reserve(Targets.Num())
86 Цикл — for (int32 TargetIdx = 0; TargetIdx < Targets.Num(); ++TargetIdx)
88   Объявляет — UPreviewGeometry* PreviewGeom = PerTargetPreviews.Add_GetRef(NewObject<UPreviewGeometry>(this));
89   Вызывает PreviewGeom->CreateInWorld(UE::ToolTarget::GetTargetActor(Targets[TargetIdx])->GetWorld(), UE::ToolTarget::GetLocalToWorldTransform(Targets[TargetIdx]))
91 Записывает в PreviewMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager(), false)
93 Вызывает UpdateSplitMeshes()
95 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Split"))
96 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Split Meshes into parts"), EToolMessageLevel::UserNotification)
```

<a id="sym-260112"></a>

## USplitMeshesTool::Setup::__anon59b29f080102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 62 · function

```
USplitMeshesTool::Setup::__anon59b29f080102(FString)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-260113"></a>

## USplitMeshesTool::Setup::__anon59b29f080202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 67 · function

```
USplitMeshesTool::Setup::__anon59b29f080202(ESplitMeshesMethod)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Вызывает UpdateSplitMeshes()
```

<a id="sym-260114"></a>

## USplitMeshesTool::Setup::__anon59b29f080302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 68 · function

```
USplitMeshesTool::Setup::__anon59b29f080302(double)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Вызывает UpdateSplitMeshes()
```

<a id="sym-260115"></a>

## USplitMeshesTool::Setup::__anon59b29f080402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 69 · function

```
USplitMeshesTool::Setup::__anon59b29f080402(bool bShowPreview)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [this]
69 Вызывает UpdatePreviewVisibility(bShowPreview)
```

<a id="sym-260116"></a>

## USplitMeshesTool::UpdatePreviewVisibility

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 101 · function

```
void USplitMeshesTool::UpdatePreviewVisibility(bool bShowPreview)
```

AST · строки 101–109

```
103 Вызывает checkSlow(Targets.Num() == SplitMeshes.Num())
104 Цикл — for (int32 PreviewIdx = 0; PreviewIdx < PerTargetPreviews.Num(); ++PreviewIdx)
106   Вызывает PerTargetPreviews[PreviewIdx]->SetAllVisible(bShowPreview)
107   Вызывает UE::ToolTarget::SetSourceObjectVisible(Targets[PreviewIdx], !bShowPreview || SplitMeshes[PreviewIdx].bNoComponents)
```

<a id="sym-260117"></a>

## USplitMeshesTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 111 · function

```
bool USplitMeshesTool::CanAccept() const
```

Возвращает результат Super::CanAccept без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Super::CanAccept()
```

<a id="sym-260118"></a>

## USplitMeshesTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 116 · function

```
void USplitMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 116–196

```
118 Перебор — for (UPreviewGeometry* PreviewGeom : PerTargetPreviews)
120   Вызывает PreviewGeom->Disconnect()
124 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
126   Вызывает UE::ToolTarget::ShowSourceObject(Targets[ComponentIdx])
129 Вызывает OutputTypeProperties->SaveProperties(this, TEXT("OutputTypeFromInputTool"))
130 Вызывает BasicProperties->SaveProperties(this)
132 Если (ShutdownType == EToolShutdownType::Accept)
134   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SplitMeshesToolTransactionName", "Split Meshes"))
136   Объявляет — TArray<AActor*> NewSelectedActors;
137   Объявляет — TSet<AActor*> DeleteActors;
139   Цикл — for (int32 ti = 0; ti < Targets.Num(); ++ti)
141     Объявляет — FComponentsInfo& SplitInfo = SplitMeshes[ti];
142     Если (SplitInfo.bNoComponents)
144       Переходит к следующей итерации — continue;
146     Объявляет — AActor* TargetActor = UE::ToolTarget::GetTargetActor(Targets[ti]);
147     Вызывает check(TargetActor != nullptr)
148     Вызывает DeleteActors.Add(TargetActor)
150     Объявляет — FTransform3d SourceTransform = UE::ToolTarget::GetLocalToWorldTransform(Targets[ti]);
151     Объявляет — FString AssetName = TargetActor->GetActorNameOrLabel();
153     Объявляет — FCreateMeshObjectParams BaseMeshObjectParams;
154     Записывает в BaseMeshObjectParams.TargetWorld значение GetTargetWorld()
156     Если (OutputTypeProperties->OutputType == UCreateMeshObjectTypeProperties::AutoIdentifier)
158       Вызывает UE::ToolTarget::ConfigureCreateMeshObjectParams(Targets[ti], BaseMeshObjectParams)
160     Иначе
162       Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(BaseMeshObjectParams)
165     Объявляет — int32 NumComponents = SplitInfo.Meshes.Num();
166     Цикл — for (int32 k = 0; k < NumComponents; ++k)
168       Объявляет — FCreateMeshObjectParams NewMeshObjectParams = BaseMeshObjectParams;
169       Записывает в NewMeshObjectParams.BaseName значение FString::Printf(TEXT("%s_%d"), *AssetName, k)
170       Объявляет — FTransform3d PartTransform = SourceTransform;
171       Вызывает PartTransform.SetTranslation(SourceTransform.GetTranslation() + SplitInfo.Origins[k])
172       Записывает в NewMeshObjectParams.Transform значение (FTransform)PartTransform
173       Если (BasicProperties->bTransferMaterials)
175         Записывает в NewMeshObjectParams.Materials значение SplitInfo.Materials[k]
177       Вызывает NewMeshObjectParams.SetMesh(MoveTemp(SplitInfo.Meshes[k]))
179       Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
180       Если (Result.IsOK())
182         Вызывает NewSelectedActors.Add(Result.NewActor)
187   Перебор — for (AActor* DeleteActor : DeleteActors)
189     Вызывает DeleteActor->Destroy()
192   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), NewSelectedActors)
194   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-260119"></a>

## USplitMeshesTool::UpdateSplitMeshes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 201 · function

```
void USplitMeshesTool::UpdateSplitMeshes()
```

AST · строки 201–399

```
203 Вызывает SplitMeshes.Reset()
204 Вызывает SplitMeshes.SetNum(SourceMeshes.Num())
205 Записывает в NoSplitCount значение 0
207 Объявляет — int32 VisColorIdx = 0;
209 Цикл — for (int32 si = 0; si < SourceMeshes.Num(); ++si)
211   Объявляет — FComponentsInfo& SplitInfo = SplitMeshes[si];
212   Объявляет — const FDynamicMesh3* SourceMesh = &SourceMeshes[si].Mesh;
213   Объявляет — const TArray<UMaterialInterface*> SourceMaterials = SourceMeshes[si].Materials;
215   Объявляет — TArray<TArray<int32>> ComponentTriIndices;
216   Объявляет — int32 NumComponents = 0;
218   Объявляет — auto FillComponentTriIndicesFromTriIDs = [&ComponentTriIndices, &NumComponents, SourceMesh](TFunctionRef<int32(int32)> TIDtoID) { TMap<int32, int32> ComponentIDMap; for (int32 TID : SourceMesh->TriangleIndicesItr()) { int32 CompID = TIDtoID(TID); int32* FoundIdx = ComponentIDMap.Find(CompID); int32 UseIdx = -1; if (FoundIdx) { UseIdx = *FoundIdx; } else { UseIdx = ComponentTriIndices.AddDefaulted(); ComponentIDMap.Add(CompID, UseIdx); } ComponentTriIndices[UseIdx].Add(TID); } NumComponents = ComponentTriIndices.Num(); };
240   Объявляет — const bool bMeshHasGeometrySelection = HasGeometrySelection(si);
241   Если (bMeshHasGeometrySelection)
245     Записывает в NumComponents значение 2
247   Иначе
247     Если (BasicProperties->SplitMethod == ESplitMeshesMethod::ByMeshTopology || BasicProperties->SplitMethod == ESplitMeshesMethod::ByVertexOverlap)
249       Объявляет — FVertexConnectedComponents Components(SourceMesh->MaxVertexID());
250       Вызывает Components.ConnectTriangles(*SourceMesh)
251       Если (BasicProperties->SplitMethod == ESplitMeshesMethod::ByVertexOverlap)
253         Вызывает Components.ConnectCloseVertices(*SourceMesh, BasicProperties->ConnectVerticesThreshold, 2)
255       Вызывает FillComponentTriIndicesFromTriIDs([&](int32 TID)->int32 { return Components.GetComponent(SourceMesh->GetTriangle(TID).A); })
257     Иначе
257       Если (BasicProperties->SplitMethod == ESplitMeshesMethod::ByPolyGroup)
259         Вызывает FillComponentTriIndicesFromTriIDs([&](int32 TID)->int32 { return SourceMesh->GetTriangleGroup(TID); })
261       Иначе
261         Если (BasicProperties->SplitMethod == ESplitMeshesMethod::ByMaterialID)
263           Если (SourceMesh->HasAttributes())
265             Если (const FDynamicMeshMaterialAttribute* MaterialID = SourceMesh->Attributes()->GetMaterialID())
267               Вызывает FillComponentTriIndicesFromTriIDs([&](int32 TID)->int32 { return MaterialID->GetValue(TID); })
272   Если (NumComponents < 2)
274     Вызывает PerTargetPreviews[si]->RemoveAllTriangleSets()
275     Записывает в SplitInfo.bNoComponents значение true
276     Операция — NoSplitCount++
277     Переходит к следующей итерации — continue;
279   Записывает в SplitInfo.bNoComponents значение false
281   Вызывает SplitInfo.Meshes.SetNum(NumComponents)
282   Вызывает SplitInfo.Materials.SetNum(NumComponents)
283   Вызывает SplitInfo.Origins.SetNum(NumComponents)
284   Цикл — for (int32 k = 0; k < NumComponents; ++k)
286     Объявляет — FDynamicSubmesh3 SubmeshCalc;
287     Если (bMeshHasGeometrySelection)
291       Объявляет — TSet<int> SelectionTriangles;
292       Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection(si);
294       Вызывает UE::Geometry::EnumerateSelectionTriangles(InputSelection, *SourceMesh, [&](int32 TriangleID) { SelectionTriangles.Add(TriangleID); })
297       Объявляет — TArray<int> SelectionTrianglesArray = SelectionTriangles.Array();
299       Если (k == 0)
301         Записывает в SubmeshCalc значение FDynamicSubmesh3(SourceMesh, SelectionTrianglesArray)
303       Иначе
303         Если (k == 1)
305           Объявляет — TArray<int> NonSelectedTriangles;
306           Цикл — for (int TID = 0; TID < SourceMesh->MaxTriangleID(); TID++)
308             Если (SourceMesh->IsTriangle(TID) && !SelectionTriangles.Contains(TID))
310               Вызывает NonSelectedTriangles.Add(TID)
313           Записывает в SubmeshCalc значение FDynamicSubmesh3(SourceMesh, NonSelectedTriangles)
316     Иначе
319       Если (ensure(!ComponentTriIndices.IsEmpty()))
321         Записывает в SubmeshCalc значение FDynamicSubmesh3(SourceMesh, ComponentTriIndices[k])
325     Объявляет — FDynamicMesh3& Submesh = SubmeshCalc.GetSubmesh();
326     Объявляет — TArray<UMaterialInterface*> NewMaterials;
329     Объявляет — FDynamicMeshMaterialAttribute* MaterialIDs = Submesh.HasAttributes() ? Submesh.Attributes()->GetMaterialID() : nullptr;
330     Если (MaterialIDs)
332       Объявляет — TArray<int32> UniqueIDs;
333       Перебор — for (int32 tid : Submesh.TriangleIndicesItr())
335         Объявляет — int32 MaterialID = MaterialIDs->GetValue(tid);
336         Объявляет — int32 Index = UniqueIDs.IndexOfByKey(MaterialID);
337         Если (Index == INDEX_NONE)
339           Объявляет — int32 NewMaterialID = UniqueIDs.Num();
340           Вызывает UniqueIDs.Add(MaterialID)
341           Вызывает NewMaterials.Add(SourceMaterials.IsValidIndex(MaterialID) ? SourceMaterials[MaterialID] : nullptr)
342           Вызывает MaterialIDs->SetValue(tid, NewMaterialID)
344         Иначе
346           Вызывает MaterialIDs->SetValue(tid, Index)
352     Объявляет — constexpr bool bCenterPivots = false;
353     Объявляет — FVector3d Origin = FVector3d::ZeroVector;
354     Если (bCenterPivots)
357       Объявляет — FAxisAlignedBox3d Bounds = Submesh.GetBounds();
358       Записывает в Origin значение Bounds.Center()
359       Вызывает MeshTransforms::Translate(Submesh, -Origin)
362     Записывает в SplitInfo.Meshes[k] значение MoveTemp(Submesh)
363     Записывает в SplitInfo.Materials[k] значение MoveTemp(NewMaterials)
364     Записывает в SplitInfo.Origins[k] значение Origin
367   Вызывает PerTargetPreviews[si]->CreateOrUpdateTriangleSet(TEXT("Components"), 1, [&](int32, TArray<FRenderableTriangle>& Triangles) { for (const UE::Geometry::FDynamicMesh3& Mesh : SplitInfo.Meshes) { ++VisColorIdx; FColor MeshColor = LinearColors::SelectFColor(VisColorIdx); for (int32 TID : Mesh.TriangleIndicesItr()) { FVector3d Normal = Mesh.GetTriNormal(TID); FIndex3i Tri = Mesh.GetTriangle(TID); FRenderableTriangleVertex A(Mesh.GetVertex(Tri.A), FVector2D(0, 0), Normal, MeshColor); FRenderableTriangleVertex B(Mesh.GetVertex(Tri.B), FVector2D(1, 0), Normal, MeshColor); FRenderableTriangleVertex C(Mesh.GetVertex(Tri.C), FVector2D(1, 1), Normal, MeshColor); Triangles.Add(FRenderableTriangle(PreviewMaterial, A, B, C)); } } }, SourceMeshes[si].Mesh.TriangleCount())
387 Если (NoSplitCount > 0)
389   Вызывает GetToolManager()->DisplayMessage( FText::Format(LOCTEXT("NoComponentsMessage", "{0} of {1} Input Meshes cannot be Split."), NoSplitCount, SourceMeshes.Num()), EToolMessageLevel::UserWarning)
392 Иначе
394   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
397 Вызывает UpdatePreviewVisibility(BasicProperties->bShowPreview)
```

<a id="sym-260120"></a>

## USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 219 · function

```
USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080502(TFunctionRef<int32(int32)> TIDtoID)
```

Лямбда AST · строки 219–238

```
218 Захват лямбды — [&ComponentTriIndices, &NumComponents, SourceMesh]
220 Объявляет — TMap<int32, int32> ComponentIDMap;
221 Перебор — for (int32 TID : SourceMesh->TriangleIndicesItr())
223   Объявляет — int32 CompID = TIDtoID(TID);
224   Объявляет — int32* FoundIdx = ComponentIDMap.Find(CompID);
225   Объявляет — int32 UseIdx = -1;
226   Если (FoundIdx)
228     Записывает в UseIdx значение *FoundIdx
230   Иначе
232     Записывает в UseIdx значение ComponentTriIndices.AddDefaulted()
233     Вызывает ComponentIDMap.Add(CompID, UseIdx)
235   Вызывает ComponentTriIndices[UseIdx].Add(TID)
237 Записывает в NumComponents значение ComponentTriIndices.Num()
```

<a id="sym-260121"></a>

## USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 255 · function

```
int32 USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080602(int32 TID)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [&]
255 Возвращает Components.GetComponent(SourceMesh->GetTriangle(TID).A)
```

<a id="sym-260122"></a>

## USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 259 · function

```
int32 USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080702(int32 TID)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [&]
259 Возвращает SourceMesh->GetTriangleGroup(TID)
```

<a id="sym-260123"></a>

## USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 267 · function

```
int32 USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080802(int32 TID)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — [&]
267 Возвращает MaterialID->GetValue(TID)
```

<a id="sym-260124"></a>

## USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 295 · function

```
USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080902(int32 TriangleID)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — [&]
295 Вызывает SelectionTriangles.Add(TriangleID)
```

<a id="sym-260125"></a>

## USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/SplitMeshesTool.cpp, строка 368 · function

```
USplitMeshesTool::UpdateSplitMeshes::__anon59b29f080a02(int32, TArray<FRenderableTriangle>& Triangles)
```

Лямбда AST · строки 368–384

```
367 Захват лямбды — [&]
369 Перебор — for (const UE::Geometry::FDynamicMesh3& Mesh : SplitInfo.Meshes)
371   Операция — ++VisColorIdx
372   Объявляет — FColor MeshColor = LinearColors::SelectFColor(VisColorIdx);
374   Перебор — for (int32 TID : Mesh.TriangleIndicesItr())
376     Объявляет — FVector3d Normal = Mesh.GetTriNormal(TID);
377     Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
378     Объявляет — FRenderableTriangleVertex A(Mesh.GetVertex(Tri.A), FVector2D(0, 0), Normal, MeshColor);
379     Объявляет — FRenderableTriangleVertex B(Mesh.GetVertex(Tri.B), FVector2D(1, 0), Normal, MeshColor);
380     Объявляет — FRenderableTriangleVertex C(Mesh.GetVertex(Tri.C), FVector2D(1, 1), Normal, MeshColor);
381     Вызывает Triangles.Add(FRenderableTriangle(PreviewMaterial, A, B, C))
```

<a id="sym-260126"></a>

## UTransferMeshToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransferMeshTool.cpp, строка 28 · function

```
bool UTransferMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 28–31

```
30 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 2
```

<a id="sym-260127"></a>

## UTransferMeshToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransferMeshTool.cpp, строка 33 · function

```
UMultiSelectionMeshEditingTool * UTransferMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 33–36

```
35 Возвращает NewObject<UTransferMeshTool>(SceneState.ToolManager)
```

<a id="sym-260128"></a>

## UTransferMeshToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransferMeshTool.cpp, строка 38 · function

```
const FToolTargetTypeRequirements & UTransferMeshToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 38–47

```
40 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
46 Возвращает TypeRequirements
```

<a id="sym-260129"></a>

## UTransferMeshTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransferMeshTool.cpp, строка 53 · function

```
void UTransferMeshTool::Setup()
```

AST · строки 53–122

```
55 Вызывает UInteractiveTool::Setup()
57 Записывает в BasicProperties значение NewObject<UTransferMeshToolProperties>(this)
58 Вызывает BasicProperties->RestoreProperties(this)
59 Вызывает AddToolPropertySource(BasicProperties)
61 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Transfer"))
62 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Copy Mesh from Source object to Target object"), EToolMessageLevel::UserNotification)
67 Ветка препроцессора — #if WITH_EDITOR
68   Если (IStaticMeshBackedTarget* StaticMeshTarget = Cast<IStaticMeshBackedTarget>(Targets[0]))
70     Если (UStaticMesh* StaticMesh = StaticMeshTarget->GetStaticMesh())
72       Записывает в BasicProperties->bIsStaticMeshSource значение true
73       Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
74       Цикл — for (int32 si = 0; si < NumSourceModels; ++si)
76         Если (StaticMesh->IsMeshDescriptionValid(si))
78           Вызывает BasicProperties->SourceLODNamesList.Add(FString::Printf(TEXT("LOD %d"), si))
79           Вызывает BasicProperties->SourceLODEnums.Add(static_cast<EMeshLODIdentifier>(si))
84       Если (StaticMesh->IsHiResMeshDescriptionValid())
86         Вызывает BasicProperties->SourceLODNamesList.Add(TEXT("HiRes"))
87         Вызывает BasicProperties->SourceLODEnums.Add(EMeshLODIdentifier::HiResSource)
90       Записывает в BasicProperties->SourceLOD значение BasicProperties->SourceLODNamesList[0]
94   Если (IStaticMeshBackedTarget* StaticMeshTarget = Cast<IStaticMeshBackedTarget>(Targets[1]))
96     Если (UStaticMesh* StaticMesh = StaticMeshTarget->GetStaticMesh())
98       Записывает в BasicProperties->bIsStaticMeshTarget значение true
99       Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
100       Цикл — for (int32 si = 0; si < NumSourceModels; ++si)
102         Вызывает BasicProperties->TargetLODNamesList.Add( FString::Printf(TEXT("LOD %d"), si) )
103         Вызывает BasicProperties->TargetLODEnums.Add(static_cast<EMeshLODIdentifier>(si))
107       Если (NumSourceModels <= 7)
109         Вызывает BasicProperties->TargetLODNamesList.Add(FString::Printf(TEXT("LOD %d (New)"), NumSourceModels))
110         Вызывает BasicProperties->TargetLODEnums.Add(static_cast<EMeshLODIdentifier>(NumSourceModels))
114       Вызывает BasicProperties->TargetLODNamesList.Add(TEXT("HiRes"))
115       Вызывает BasicProperties->TargetLODEnums.Add(EMeshLODIdentifier::HiResSource)
117       Записывает в BasicProperties->TargetLOD значение BasicProperties->TargetLODNamesList[0]
```

<a id="sym-260130"></a>

## UTransferMeshTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransferMeshTool.cpp, строка 124 · function

```
bool UTransferMeshTool::CanAccept() const
```

Возвращает результат Super::CanAccept без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Super::CanAccept()
```

<a id="sym-260131"></a>

## UTransferMeshTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransferMeshTool.cpp, строка 129 · function

```
void UTransferMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 129–220

```
131 Вызывает BasicProperties->SaveProperties(this)
133 Если (ShutdownType == EToolShutdownType::Accept)
135   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("TransferMeshToolTransactionName", "Transfer Mesh"))
137   Объявляет — FComponentMaterialSet Materials = UE::ToolTarget::GetMaterialSet(Targets[0]);
138   Объявляет — const FComponentMaterialSet* TransferMaterials = (BasicProperties->bTransferMaterials) ? &Materials : nullptr;
140   Объявляет — FMeshDescription SourceMesh;
142   Объявляет — FGetMeshParameters GetMeshParams;
143   Записывает в GetMeshParams.bWantMeshTangents значение true
145   Если (IMeshDescriptionProvider* MeshDescriptionProvider = Cast<IMeshDescriptionProvider>(Targets[0]))
147     Объявляет — FString SelectedLOD = BasicProperties->SourceLOD;
148     Если (SelectedLOD.StartsWith(TEXT("HiRes")))
150       Записывает в GetMeshParams.bHaveRequestLOD значение true
151       Записывает в GetMeshParams.RequestLOD значение EMeshLODIdentifier::HiResSource
153     Иначе
155       Объявляет — int32 FoundIndex = BasicProperties->SourceLODNamesList.IndexOfByKey(BasicProperties->SourceLOD);
156       Если (FoundIndex != INDEX_NONE)
158         Записывает в GetMeshParams.bHaveRequestLOD значение true
159         Записывает в GetMeshParams.RequestLOD значение BasicProperties->SourceLODEnums[FoundIndex]
163   Записывает в SourceMesh значение UE::ToolTarget::GetMeshDescriptionCopy(Targets[0], GetMeshParams)
166   Объявляет — IMeshDescriptionCommitter* MeshDescriptionCommitter = Cast<IMeshDescriptionCommitter>(Targets[1]);
167   Если (BasicProperties->bIsStaticMeshTarget && MeshDescriptionCommitter)
169     Объявляет — FCommitMeshParameters CommitParams;
170     Объявляет — FString SelectedLOD = BasicProperties->TargetLOD;
171     Если (SelectedLOD.StartsWith(TEXT("HiRes")))
173       Записывает в CommitParams.bHaveTargetLOD значение true
174       Записывает в CommitParams.TargetLOD значение EMeshLODIdentifier::HiResSource
176     Иначе
178       Объявляет — int32 FoundIndex = BasicProperties->TargetLODNamesList.IndexOfByKey(BasicProperties->TargetLOD);
179       Если (FoundIndex != INDEX_NONE)
181         Записывает в CommitParams.bHaveTargetLOD значение true
182         Записывает в CommitParams.TargetLOD значение BasicProperties->TargetLODEnums[FoundIndex]
186     Если (TransferMaterials)
188       Вызывает UE::ToolTarget::CommitMaterialSetUpdate(Targets[1], *TransferMaterials, true)
191     Вызывает MeshDescriptionCommitter->CommitMeshDescription(MoveTemp(SourceMesh), CommitParams)
193   Иначе
195     Вызывает UE::ToolTarget::CommitMeshDescriptionUpdate(Targets[1], &SourceMesh, TransferMaterials)
199   Если (BasicProperties->bTransferCollision)
201     Объявляет — UPrimitiveComponent* SourceComponent = UE::ToolTarget::GetTargetComponent(Targets[0]);
202     Если (UE::Geometry::ComponentTypeSupportsCollision(SourceComponent, UE::Geometry::EComponentCollisionSupportLevel::ReadOnly))
204       Объявляет — UPrimitiveComponent* TargetComponent = UE::ToolTarget::GetTargetComponent(Targets[1]);
205       Если (UE::Geometry::ComponentTypeSupportsCollision(TargetComponent))
207         Объявляет — FComponentCollisionSettings SourceCollisionSettings = UE::Geometry::GetCollisionSettings(SourceComponent);
209         Объявляет — FSimpleShapeSet3d SourceShapeSet;
210         Если (UE::Geometry::GetCollisionShapes(SourceComponent, SourceShapeSet))
212           Вызывает UE::Geometry::SetSimpleCollision(TargetComponent, &SourceShapeSet, SourceCollisionSettings)
218   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-260132"></a>

## UTransformMeshesToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 36 · function

```
const FToolTargetTypeRequirements & UTransformMeshesToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 36–42

```
38 Объявляет — static FToolTargetTypeRequirements TypeRequirements( UPrimitiveComponentBackedTarget::StaticClass() );
41 Возвращает TypeRequirements
```

<a id="sym-260133"></a>

## UTransformMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 44 · function

```
UMultiSelectionMeshEditingTool * UTransformMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 44–47

```
46 Возвращает NewObject<UTransformMeshesTool>(SceneState.ToolManager)
```

<a id="sym-260134"></a>

## UTransformMeshesTool::UTransformMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 56 · function

```
UTransformMeshesTool::UTransformMeshesTool()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-260135"></a>

## UTransformMeshesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 61 · function

```
void UTransformMeshesTool::Setup()
```

AST · строки 61–96

```
63 Вызывает UInteractiveTool::Setup()
66 Записывает в DragAlignmentMechanic значение NewObject<UDragAlignmentMechanic>(this)
67 Вызывает DragAlignmentMechanic->Setup(this)
69 Объявляет — UClickDragInputBehavior* ClickDragBehavior = NewObject<UClickDragInputBehavior>(this);
70 Вызывает ClickDragBehavior->Initialize(this)
71 Вызывает AddInputBehavior(ClickDragBehavior)
73 Записывает в TransformProps значение NewObject<UTransformMeshesToolProperties>()
74 Вызывает AddToolPropertySource(TransformProps)
75 Вызывает TransformProps->RestoreProperties(this)
76 Вызывает TransformProps->WatchProperty(TransformProps->TransformMode, [this](ETransformMeshesTransformMode NewMode) { UpdateTransformMode(NewMode); })
77 Вызывает TransformProps->WatchProperty(TransformProps->bApplyToInstances, [this](bool bNewValue) { UpdateTransformMode(TransformProps->TransformMode); })
78 Вызывает TransformProps->WatchProperty(TransformProps->bSetPivotMode, [this](bool bNewValue) { UpdateSetPivotModes(bNewValue); })
81 Записывает в TransformProps->bHaveInstances значение false
82 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
84   Если (Cast<UInstancedStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx])) != nullptr)
86     Записывает в TransformProps->bHaveInstances значение true
90 Вызывает UpdateTransformMode(TransformProps->TransformMode)
92 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Transform"))
93 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTransformMeshesTool", "Transform the selected objects. Middle-mouse-drag on gizmo to reposition it. Hold Ctrl while dragging to snap/align. [A] cycles through Transform modes. [S] toggles Set Pivot Mode. [D] Toggles Snap Drag Mode. [W] and [E] cycle through Snap Drag Source and Rotation types."), EToolMessageLevel::UserNotification)
```

<a id="sym-260136"></a>

## UTransformMeshesTool::Setup::__anond3f2ac180102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 76 · function

```
UTransformMeshesTool::Setup::__anond3f2ac180102(ETransformMeshesTransformMode NewMode)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this]
76 Вызывает UpdateTransformMode(NewMode)
```

<a id="sym-260137"></a>

## UTransformMeshesTool::Setup::__anond3f2ac180202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 77 · function

```
UTransformMeshesTool::Setup::__anond3f2ac180202(bool bNewValue)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Вызывает UpdateTransformMode(TransformProps->TransformMode)
```

<a id="sym-260138"></a>

## UTransformMeshesTool::Setup::__anond3f2ac180302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 78 · function

```
UTransformMeshesTool::Setup::__anond3f2ac180302(bool bNewValue)
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Вызывает UpdateSetPivotModes(bNewValue)
```

<a id="sym-260139"></a>

## UTransformMeshesTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 104 · function

```
void UTransformMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 104–111

```
106 Вызывает TransformProps->SaveProperties(this)
108 Вызывает DragAlignmentMechanic->Shutdown()
110 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
```

<a id="sym-260140"></a>

## UTransformMeshesTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 116 · function

```
void UTransformMeshesTool::Render(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление DragAlignmentMechanic->Render с аргументами RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает DragAlignmentMechanic->Render(RenderAPI)
```

<a id="sym-260141"></a>

## UTransformMeshesTool::UpdateSetPivotModes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 123 · function

```
void UTransformMeshesTool::UpdateSetPivotModes(bool bEnableSetPivot)
```

AST · строки 123–129

```
125 Перебор — for (FTransformMeshesTarget& Target : ActiveGizmos)
127   Записывает в Target.TransformProxy->bSetPivotMode значение bEnableSetPivot
```

<a id="sym-260142"></a>

## UTransformMeshesTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 133 · function

```
void UTransformMeshesTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 133–220

```
143 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 1, TEXT("ToggleSetPivot"), LOCTEXT("TransformToggleSetPivot", "Toggle Set Pivot"), LOCTEXT("TransformToggleSetPivotTooltip", "Toggle Set Pivot on and off"), EModifierKey::None, EKeys::S, [this]() { if (bCurrentlyDragging) { return; } TransformProps->bSetPivotMode = !TransformProps->bSetPivotMode; TransformProps->CheckAndUpdateWatched(); NotifyOfPropertyChangeByTool(TransformProps); })
158 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 2, TEXT("ToggleSnapDrag"), LOCTEXT("TransformToggleSnapDrag", "Toggle SnapDrag"), LOCTEXT("TransformToggleSnapDragTooltip", "Toggle SnapDrag on and off"), EModifierKey::None, EKeys::D, [this]() { if (bCurrentlyDragging) { return; } TransformProps->bEnableSnapDragging = !TransformProps->bEnableSnapDragging; TransformProps->CheckAndUpdateWatched(); NotifyOfPropertyChangeByTool(TransformProps); })
173 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 3, TEXT("CycleTransformMode"), LOCTEXT("TransformCycleTransformMode", "Next Transform Mode"), LOCTEXT("TransformCycleTransformModeTooltip", "Cycle through available Transform Modes"), EModifierKey::None, EKeys::A, [this]() { if (bCurrentlyDragging) { return; } TransformProps->TransformMode = (ETransformMeshesTransformMode)(((uint8)TransformProps->TransformMode+1) % (uint8)ETransformMeshesTransformMode::LastValue); TransformProps->CheckAndUpdateWatched(); NotifyOfPropertyChangeByTool(TransformProps); })
189 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 4, TEXT("CycleSourceMode"), LOCTEXT("TransformCycleSourceMode", "Next SnapDrag Source Mode"), LOCTEXT("TransformCycleSourceModeTooltip", "Cycle through available SnapDrag Source Modes"), EModifierKey::None, EKeys::W, [this]() { if (bCurrentlyDragging) { return; } TransformProps->SnapDragSource = (ETransformMeshesSnapDragSource)(((uint8)TransformProps->SnapDragSource + 1) % (uint8)ETransformMeshesSnapDragSource::LastValue); TransformProps->CheckAndUpdateWatched(); NotifyOfPropertyChangeByTool(TransformProps); })
204 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 5, TEXT("CycleRotationMode"), LOCTEXT("TransformCycleRotationMode", "Next SnapDrag Rotation Mode"), LOCTEXT("TransformCycleRotationModeTooltip", "Cycle through available SnapDrag Rotation Modes"), EModifierKey::None, EKeys::E, [this]() { if (bCurrentlyDragging) { return; } TransformProps->RotationMode = (ETransformMeshesSnapDragRotationMode)(((uint8)TransformProps->RotationMode + 1) % (uint8)ETransformMeshesSnapDragRotationMode::LastValue); TransformProps->CheckAndUpdateWatched(); NotifyOfPropertyChangeByTool(TransformProps); })
```

<a id="sym-260143"></a>

## UTransformMeshesTool::RegisterActions::__anond3f2ac180402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 148 · function

```
UTransformMeshesTool::RegisterActions::__anond3f2ac180402()
```

Лямбда AST · строки 148–156

```
148 Захват лямбды — [this]
149 Если (bCurrentlyDragging)
151   Завершает вызов без значения
153 Записывает в TransformProps->bSetPivotMode значение !TransformProps->bSetPivotMode
154 Вызывает TransformProps->CheckAndUpdateWatched()
155 Вызывает NotifyOfPropertyChangeByTool(TransformProps)
```

<a id="sym-260144"></a>

## UTransformMeshesTool::RegisterActions::__anond3f2ac180502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 163 · function

```
UTransformMeshesTool::RegisterActions::__anond3f2ac180502()
```

Лямбда AST · строки 163–171

```
163 Захват лямбды — [this]
164 Если (bCurrentlyDragging)
166   Завершает вызов без значения
168 Записывает в TransformProps->bEnableSnapDragging значение !TransformProps->bEnableSnapDragging
169 Вызывает TransformProps->CheckAndUpdateWatched()
170 Вызывает NotifyOfPropertyChangeByTool(TransformProps)
```

<a id="sym-260145"></a>

## UTransformMeshesTool::RegisterActions::__anond3f2ac180602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 178 · function

```
UTransformMeshesTool::RegisterActions::__anond3f2ac180602()
```

Лямбда AST · строки 178–186

```
178 Захват лямбды — [this]
179 Если (bCurrentlyDragging)
181   Завершает вызов без значения
183 Записывает в TransformProps->TransformMode значение (ETransformMeshesTransformMode)(((uint8)TransformProps->TransformMode+1) % (uint8)ETransformMeshesTransformMode::LastValue)
184 Вызывает TransformProps->CheckAndUpdateWatched()
185 Вызывает NotifyOfPropertyChangeByTool(TransformProps)
```

<a id="sym-260146"></a>

## UTransformMeshesTool::RegisterActions::__anond3f2ac180702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 194 · function

```
UTransformMeshesTool::RegisterActions::__anond3f2ac180702()
```

Лямбда AST · строки 194–202

```
194 Захват лямбды — [this]
195 Если (bCurrentlyDragging)
197   Завершает вызов без значения
199 Записывает в TransformProps->SnapDragSource значение (ETransformMeshesSnapDragSource)(((uint8)TransformProps->SnapDragSource + 1) % (uint8)ETransformMeshesSnapDragSource::LastValue)
200 Вызывает TransformProps->CheckAndUpdateWatched()
201 Вызывает NotifyOfPropertyChangeByTool(TransformProps)
```

<a id="sym-260147"></a>

## UTransformMeshesTool::RegisterActions::__anond3f2ac180802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 209 · function

```
UTransformMeshesTool::RegisterActions::__anond3f2ac180802()
```

Лямбда AST · строки 209–217

```
209 Захват лямбды — [this]
210 Если (bCurrentlyDragging)
212   Завершает вызов без значения
214 Записывает в TransformProps->RotationMode значение (ETransformMeshesSnapDragRotationMode)(((uint8)TransformProps->RotationMode + 1) % (uint8)ETransformMeshesSnapDragRotationMode::LastValue)
215 Вызывает TransformProps->CheckAndUpdateWatched()
216 Вызывает NotifyOfPropertyChangeByTool(TransformProps)
```

<a id="sym-260148"></a>

## UTransformMeshesTool::UpdateTransformMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 226 · function

```
void UTransformMeshesTool::UpdateTransformMode(ETransformMeshesTransformMode NewMode)
```

AST · строки 226–247

```
228 Вызывает ResetActiveGizmos()
230 Выбор ветви — switch (NewMode)
232   Ветка default
233   Ветка ETransformMeshesTransformMode::SharedGizmo
234     Вызывает SetActiveGizmos_Single(false)
235     Выходит из ближайшего цикла или switch — break;
237   Ветка ETransformMeshesTransformMode::SharedGizmoLocal
238     Вызывает SetActiveGizmos_Single(true)
239     Выходит из ближайшего цикла или switch — break;
241   Ветка ETransformMeshesTransformMode::PerObjectGizmo
242     Вызывает SetActiveGizmos_PerObject()
243     Выходит из ближайшего цикла или switch — break;
246 Записывает в CurTransformMode значение NewMode
```

<a id="sym-260149"></a>

## UE::Local::AddInstancedComponentInstance

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 254 · function

```
void UE::Local::AddInstancedComponentInstance(UInstancedStaticMeshComponent * ISMC,int32 Index,UTransformProxy * TransformProxy,bool bModifyOnTransform)
```

AST · строки 254–267

```
256 Вызывает TransformProxy->AddComponentCustom(ISMC, [ISMC, Index]() { FTransform Tmp; ISMC->GetInstanceTransform(Index, Tmp, true); return Tmp; }, [ISMC, Index](const FTransform& NewTransform) { ISMC->UpdateInstanceTransform(Index, NewTransform, true, true, true); }, Index, bModifyOnTransform )
```

<a id="sym-260150"></a>

## UE::Local::AddInstancedComponentInstance::__anond3f2ac180902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 257 · function

```
UE::Local::AddInstancedComponentInstance::__anond3f2ac180902()
```

Лямбда AST · строки 257–261

```
257 Захват лямбды — [ISMC, Index]
258 Объявляет — FTransform Tmp;
259 Вызывает ISMC->GetInstanceTransform(Index, Tmp, true)
260 Возвращает Tmp
```

<a id="sym-260151"></a>

## UE::Local::AddInstancedComponentInstance::__anond3f2ac180a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 262 · function

```
UE::Local::AddInstancedComponentInstance::__anond3f2ac180a02(const FTransform& NewTransform)
```

Лямбда AST · строки 262–264

```
262 Захват лямбды — [ISMC, Index]
263 Вызывает ISMC->UpdateInstanceTransform(Index, NewTransform, true, true, true)
```

<a id="sym-260152"></a>

## UTransformMeshesTool::SetActiveGizmos_Single

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 274 · function

```
void UTransformMeshesTool::SetActiveGizmos_Single(bool bLocalRotations)
```

AST · строки 274–316

```
276 Вызывает check(ActiveGizmos.Num() == 0)
278 Объявляет — FTransformMeshesTarget Transformable;
279 Записывает в Transformable.TransformProxy значение NewObject<UTransformProxy>(this)
280 Записывает в Transformable.TransformProxy->bSetPivotMode значение TransformProps ? TransformProps->bSetPivotMode : false
281 Записывает в Transformable.TransformProxy->bRotatePerObject значение bLocalRotations
283 Объявляет — TArray<const UPrimitiveComponent*> ComponentsToIgnoreInAlignment;
285 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
287   Объявляет — UPrimitiveComponent* Component = UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]);
288   Объявляет — UInstancedStaticMeshComponent* InstancedComponent = Cast<UInstancedStaticMeshComponent>(Component);
289   Если (InstancedComponent != nullptr && TransformProps->bApplyToInstances)
291     Объявляет — int32 NumInstances = InstancedComponent->GetInstanceCount();
292     Цикл — for (int32 k = 0; k < NumInstances; ++k)
294       Если (InstancedComponent->IsValidInstance(k) == false)
294         Завершает вызов без значения
295       Вызывает UE::Local::AddInstancedComponentInstance(InstancedComponent, k, Transformable.TransformProxy, true)
298   Иначе
300     Вызывает Transformable.TransformProxy->AddComponent(Component)
303   Вызывает ComponentsToIgnoreInAlignment.Add(Component)
307 Объявляет — bool bCanNonUniformScale = Targets.Num() == 1 || bLocalRotations;
308 Объявляет — ETransformGizmoSubElements GizmoElements = (bCanNonUniformScale) ? ETransformGizmoSubElements::FullTranslateRotateScale : ETransformGizmoSubElements::TranslateRotateUniformScale;
310 Записывает в Transformable.TransformGizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GetToolManager(), GizmoElements, this)
311 Вызывает Transformable.TransformGizmo->SetActiveTarget(Transformable.TransformProxy)
313 Вызывает DragAlignmentMechanic->AddToGizmo(Transformable.TransformGizmo, &ComponentsToIgnoreInAlignment)
315 Вызывает ActiveGizmos.Add(Transformable)
```

<a id="sym-260153"></a>

## UTransformMeshesTool::SetActiveGizmos_PerObject

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 318 · function

```
void UTransformMeshesTool::SetActiveGizmos_PerObject()
```

AST · строки 318–371

```
320 Вызывает check(ActiveGizmos.Num() == 0)
322 Объявляет — TArray<const UPrimitiveComponent*> ComponentsToIgnoreInAlignment;
323 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
325   Объявляет — UPrimitiveComponent* Component = UE::ToolTarget::GetTargetComponent(Targets[ComponentIdx]);
326   Объявляет — UInstancedStaticMeshComponent* InstancedComponent = Cast<UInstancedStaticMeshComponent>(Component);
327   Если (InstancedComponent != nullptr && TransformProps->bApplyToInstances)
329     Объявляет — int32 NumInstances = InstancedComponent->GetInstanceCount();
330     Цикл — for (int32 k = 0; k < NumInstances; ++k)
332       Если (InstancedComponent->IsValidInstance(k) == false)
332         Завершает вызов без значения
335       Объявляет — FTransformMeshesTarget Transformable;
336       Записывает в Transformable.TransformProxy значение NewObject<UTransformProxy>(this)
337       Записывает в Transformable.TransformProxy->bSetPivotMode значение TransformProps ? TransformProps->bSetPivotMode : false
338       Вызывает UE::Local::AddInstancedComponentInstance(InstancedComponent, k, Transformable.TransformProxy, true)
340       Объявляет — ETransformGizmoSubElements GizmoElements = ETransformGizmoSubElements::FullTranslateRotateScale;
341       Записывает в Transformable.TransformGizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GetToolManager(), GizmoElements, this)
342       Вызывает Transformable.TransformGizmo->SetActiveTarget(Transformable.TransformProxy)
344       Вызывает ComponentsToIgnoreInAlignment.Reset()
345       Вызывает ComponentsToIgnoreInAlignment.Add(Component)
346       Вызывает DragAlignmentMechanic->AddToGizmo(Transformable.TransformGizmo, &ComponentsToIgnoreInAlignment)
348       Вызывает ActiveGizmos.Add(Transformable)
351   Иначе
354     Объявляет — FTransformMeshesTarget Transformable;
355     Записывает в Transformable.TransformProxy значение NewObject<UTransformProxy>(this)
356     Записывает в Transformable.TransformProxy->bSetPivotMode значение TransformProps ? TransformProps->bSetPivotMode : false
357     Вызывает Transformable.TransformProxy->AddComponent(Component)
359     Объявляет — ETransformGizmoSubElements GizmoElements = ETransformGizmoSubElements::FullTranslateRotateScale;
360     Записывает в Transformable.TransformGizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GetToolManager(), GizmoElements, this)
361     Вызывает Transformable.TransformGizmo->SetActiveTarget(Transformable.TransformProxy)
363     Вызывает ComponentsToIgnoreInAlignment.Reset()
364     Вызывает ComponentsToIgnoreInAlignment.Add(Component)
365     Вызывает DragAlignmentMechanic->AddToGizmo(Transformable.TransformGizmo, &ComponentsToIgnoreInAlignment)
367     Вызывает ActiveGizmos.Add(Transformable)
```

<a id="sym-260154"></a>

## UTransformMeshesTool::ResetActiveGizmos

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 373 · function

```
void UTransformMeshesTool::ResetActiveGizmos()
```

AST · строки 373–377

```
375 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
376 Вызывает ActiveGizmos.Reset()
```

<a id="sym-260155"></a>

## UTransformMeshesTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 382 · function

```
FInputRayHit UTransformMeshesTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 382–407

```
384 Если (TransformProps->bEnableSnapDragging == false || ActiveGizmos.Num() == 0)
386   Возвращает FInputRayHit()
389 Записывает в ActiveSnapDragIndex значение -1
391 Объявляет — float MinHitDistance = TNumericLimits<float>::Max();
392 Объявляет — FVector HitNormal;
394 Цикл — for ( int k = 0; k < Targets.Num(); ++k )
396   Объявляет — const IPrimitiveComponentBackedTarget* Target = Cast<IPrimitiveComponentBackedTarget>(Targets[k]);
398   Объявляет — FHitResult WorldHit;
399   Если (Target->HitTestComponent(PressPos.WorldRay, WorldHit))
401     Записывает в MinHitDistance значение FMath::Min(MinHitDistance, WorldHit.Distance)
402     Записывает в HitNormal значение WorldHit.Normal
403     Записывает в ActiveSnapDragIndex значение k
406 Возвращает (MinHitDistance < TNumericLimits<float>::Max()) ? FInputRayHit(MinHitDistance, HitNormal) : FInputRayHit()
```

<a id="sym-260156"></a>

## UTransformMeshesTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 409 · function

```
void UTransformMeshesTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 409–431

```
411 Объявляет — FInputRayHit HitPos = CanBeginClickDragSequence(PressPos);
412 Вызывает check(HitPos.bHit)
414 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("TransformToolTransformTxnName", "SnapDrag"))
416 Объявляет — FTransformMeshesTarget& ActiveTarget = (TransformProps->TransformMode == ETransformMeshesTransformMode::PerObjectGizmo) ? ActiveGizmos[ActiveSnapDragIndex] : ActiveGizmos[0];
419 Объявляет — USceneComponent* GizmoComponent = ActiveTarget.TransformGizmo->GetGizmoActor()->GetRootComponent();
420 Записывает в StartDragTransform значение GizmoComponent->GetComponentToWorld()
422 Если (TransformProps->SnapDragSource == ETransformMeshesSnapDragSource::ClickPoint)
424   Записывает в StartDragFrameWorld значение FFrame3d((FVector3d)PressPos.WorldRay.PointAt(HitPos.HitDepth), (FVector3d)HitPos.HitNormal)
426 Иначе
428   Записывает в StartDragFrameWorld значение FFrame3d(StartDragTransform)
```

<a id="sym-260157"></a>

## UTransformMeshesTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 434 · function

```
void UTransformMeshesTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 434–511

```
436 Записывает в bCurrentlyDragging значение true
437 Объявляет — bool bApplyToPivot = TransformProps->bSetPivotMode;
439 Объявляет — TArray<const UPrimitiveComponent*> IgnoreComponents;
440 Если (bApplyToPivot == false)
442   Объявляет — int IgnoreIndex = (TransformProps->TransformMode == ETransformMeshesTransformMode::PerObjectGizmo) ? ActiveSnapDragIndex : -1;
444   Цикл — for (int k = 0; k < Targets.Num(); ++k)
446     Если (IgnoreIndex == -1 || k == IgnoreIndex)
448       Вызывает IgnoreComponents.Add(UE::ToolTarget::GetTargetComponent(Targets[k]))
454 Объявляет — bool bRotate = (TransformProps->RotationMode != ETransformMeshesSnapDragRotationMode::Ignore);
455 Объявляет — float NormalSign = (TransformProps->RotationMode == ETransformMeshesSnapDragRotationMode::AlignFlipped) ? -1.0f : 1.0f;
457 Объявляет — FHitResult Result;
458 Объявляет — bool bWorldHit = ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, DragPos.WorldRay, &IgnoreComponents);
459 Если (bWorldHit == false)
461   Завершает вызов без значения
464 Если (bApplyToPivot)
466   Объявляет — FVector HitPos = Result.ImpactPoint;
467   Объявляет — FVector TargetNormal = (-NormalSign) * Result.Normal;
469   Объявляет — FQuaterniond AlignRotation = (bRotate) ? FQuaterniond(FVector3d::UnitZ(), (FVector3d)TargetNormal) : FQuaterniond::Identity();
472   Объявляет — FTransform NewTransform = StartDragTransform;
473   Вызывает NewTransform.SetRotation((FQuat)AlignRotation)
474   Вызывает NewTransform.SetTranslation(HitPos)
476   Объявляет — FTransformMeshesTarget& ActiveTarget = (TransformProps->TransformMode == ETransformMeshesTransformMode::PerObjectGizmo) ? ActiveGizmos[ActiveSnapDragIndex] : ActiveGizmos[0];
479   Вызывает ActiveTarget.TransformGizmo->SetNewGizmoTransform(NewTransform)
481 Иначе
483   Объявляет — FVector HitPos = Result.ImpactPoint;
484   Объявляет — FVector TargetNormal = NormalSign * Result.Normal;
486   Объявляет — FFrame3d FromFrameWorld = StartDragFrameWorld;
487   Объявляет — FFrame3d ToFrameWorld((FVector3d)HitPos, (FVector3d)TargetNormal);
488   Объявляет — FFrame3d ObjectFrameWorld(StartDragTransform);
490   Объявляет — FVector3d CenterShift = FromFrameWorld.Origin - ObjectFrameWorld.Origin;
491   Объявляет — FQuaterniond AlignRotation(FromFrameWorld.Z(), ToFrameWorld.Z());
492   Если (bRotate == false)
494     Записывает в AlignRotation значение FQuaterniond::Identity()
496   Объявляет — FVector3d AlignTranslate = ToFrameWorld.Origin - FromFrameWorld.Origin;
498   Объявляет — FTransform NewTransform = StartDragTransform;
499   Вызывает NewTransform.Accumulate( FTransform((FVector)CenterShift) )
500   Вызывает NewTransform.Accumulate( FTransform((FQuat)AlignRotation) )
501   Вызывает NewTransform.Accumulate( FTransform((FVector)AlignTranslate) )
502   Записывает в CenterShift значение AlignRotation * CenterShift
503   Вызывает NewTransform.Accumulate( FTransform((FVector)-CenterShift) )
505   Объявляет — FTransformMeshesTarget& ActiveTarget = (TransformProps->TransformMode == ETransformMeshesTransformMode::PerObjectGizmo) ? ActiveGizmos[ActiveSnapDragIndex] : ActiveGizmos[0];
508   Вызывает ActiveTarget.TransformGizmo->SetNewGizmoTransform(NewTransform)
```

<a id="sym-260158"></a>

## UTransformMeshesTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 514 · function

```
void UTransformMeshesTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

Передаёт управление OnTerminateDragSequence без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает OnTerminateDragSequence()
```

<a id="sym-260159"></a>

## UTransformMeshesTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TransformMeshesTool.cpp, строка 519 · function

```
void UTransformMeshesTool::OnTerminateDragSequence()
```

AST · строки 519–535

```
521 Записывает в bCurrentlyDragging значение false
522 Объявляет — FTransformMeshesTarget& ActiveTarget = (TransformProps->TransformMode == ETransformMeshesTransformMode::PerObjectGizmo) ? ActiveGizmos[ActiveSnapDragIndex] : ActiveGizmos[0];
525 Объявляет — USceneComponent* GizmoComponent = ActiveTarget.TransformGizmo->GetGizmoActor()->GetRootComponent();
526 Объявляет — FTransform EndDragtransform = GizmoComponent->GetComponentToWorld();
528 Объявляет — TUniquePtr<FComponentWorldTransformChange> Change = MakeUnique<FComponentWorldTransformChange>(StartDragTransform, EndDragtransform);
529 Вызывает GetToolManager()->EmitObjectChange(GizmoComponent, MoveTemp(Change), LOCTEXT("TransformToolTransformTxnName", "SnapDrag"))
532 Вызывает GetToolManager()->EndUndoTransaction()
534 Записывает в ActiveSnapDragIndex значение -1
```

<a id="sym-260160"></a>

## UTriangulateSplinesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 19 · function

```
void UTriangulateSplinesTool::Setup()
```

AST · строки 19–38

```
23 Записывает в TriangulateProperties значение NewObject<UTriangulateSplinesToolProperties>(this)
24 Вызывает TriangulateProperties->RestoreProperties(this)
25 Вызывает AddToolPropertySource(TriangulateProperties)
27 Вызывает TriangulateProperties->WatchProperty(TriangulateProperties->ErrorTolerance, [this](double ErrorTolerance) { OnSplineUpdate(); })
32 Вызывает SetToolDisplayName(LOCTEXT("TriangulateSplinesToolName", "Triangulate Splines"))
33 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("TriangulateSplinesToolToolDescription", "Triangulate the shapes of the selected splines."), EToolMessageLevel::UserNotification)
37 Вызывает Super::Setup()
```

<a id="sym-260161"></a>

## UTriangulateSplinesTool::Setup::__anona855ba750102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 28 · function

```
UTriangulateSplinesTool::Setup::__anona855ba750102(double ErrorTolerance)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this]
29 Вызывает OnSplineUpdate()
```

<a id="sym-260162"></a>

## UTriangulateSplinesTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 40 · function

```
void UTriangulateSplinesTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 40–44

```
42 Вызывает TriangulateProperties->SaveProperties(this)
43 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-260163"></a>

## UTriangulateSplinesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 46 · function

```
TUniquePtr<FDynamicMeshOperator> UTriangulateSplinesTool::MakeNewOperator()
```

AST · строки 46–78

```
48 Объявляет — TUniquePtr<FTriangulateCurvesOp> Op = MakeUnique<FTriangulateCurvesOp>();
50 Записывает в Op->Thickness значение TriangulateProperties->Thickness
51 Записывает в Op->bFlipResult значение TriangulateProperties->bFlipResult
52 Записывает в Op->CombineMethod значение TriangulateProperties->CombineMethod
53 Записывает в Op->FlattenMethod значение TriangulateProperties->FlattenMethod
54 Записывает в Op->CurveOffset значение TriangulateProperties->CurveOffset
55 Если (TriangulateProperties->CurveOffset == 0.0)
57   Записывает в Op->OffsetClosedMethod значение EOffsetClosedCurvesMethod::DoNotOffset
59 Иначе
61   Записывает в Op->OffsetClosedMethod значение TriangulateProperties->OffsetClosedCurves
63 Записывает в Op->OffsetOpenMethod значение TriangulateProperties->OpenCurves
64 Записывает в Op->OffsetJoinMethod значение TriangulateProperties->JoinMethod
65 Записывает в Op->OpenEndShape значение TriangulateProperties->EndShapes
66 Записывает в Op->MiterLimit значение TriangulateProperties->MiterLimit
67 Записывает в Op->UVScaleFactor значение MaterialProperties->UVScale
68 Записывает в Op->bWorldSpaceUVScale значение MaterialProperties->bWorldSpaceUVScale
70 Записывает в Op->bFlipResult значение TriangulateProperties->bFlipResult
72 Перебор — for (FPathCache& Path : SplinesCache)
74   Вызывает Op->AddWorldCurve(Path.Vertices, Path.bClosed, Path.ComponentTransform)
77 Возвращает Op
```

<a id="sym-260164"></a>

## UTriangulateSplinesTool::OnSplineUpdate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 80 · function

```
void UTriangulateSplinesTool::OnSplineUpdate()
```

AST · строки 80–96

```
82 Если (bLostInputSpline)
84   Завершает вызов без значения
87 Вызывает SplinesCache.Reset()
88 Вызывает EnumerateSplines([this](USplineComponent* SplineComponent) { FPathCache& Path = SplinesCache.Emplace_GetRef(); SplineComponent->ConvertSplineToPolyLine(ESplineCoordinateSpace::Type::World, TriangulateProperties->ErrorTolerance * TriangulateProperties->ErrorTolerance, Path.Vertices); Path.ComponentTransform = SplineComponent->GetComponentTransform(); Path.bClosed = SplineComponent->IsClosedLoop(); })
```

<a id="sym-260165"></a>

## UTriangulateSplinesTool::OnSplineUpdate::__anona855ba750202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 89 · function

```
UTriangulateSplinesTool::OnSplineUpdate::__anona855ba750202(USplineComponent* SplineComponent)
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [this]
90 Объявляет — FPathCache& Path = SplinesCache.Emplace_GetRef();
91 Вызывает SplineComponent->ConvertSplineToPolyLine(ESplineCoordinateSpace::Type::World, TriangulateProperties->ErrorTolerance * TriangulateProperties->ErrorTolerance, Path.Vertices)
93 Записывает в Path.ComponentTransform значение SplineComponent->GetComponentTransform()
94 Записывает в Path.bClosed значение SplineComponent->IsClosedLoop()
```

<a id="sym-260166"></a>

## UTriangulateSplinesTool::GeneratedAssetBaseName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 98 · function

```
FString UTriangulateSplinesTool::GeneratedAssetBaseName() const
```

Возвращает результат TEXT с аргументами "Triangulation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TEXT("Triangulation")
```

<a id="sym-260167"></a>

## UTriangulateSplinesTool::TransactionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 102 · function

```
FText UTriangulateSplinesTool::TransactionName() const
```

Возвращает результат LOCTEXT с аргументами "TriangulateSplinesAction", "Spline Triangulation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает LOCTEXT("TriangulateSplinesAction", "Spline Triangulation")
```

<a id="sym-260168"></a>

## UTriangulateSplinesToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/TriangulateSplinesTool.cpp, строка 110 · function

```
UInteractiveTool * UTriangulateSplinesToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 110–115

```
112 Объявляет — UTriangulateSplinesTool* NewTool = NewObject<UTriangulateSplinesTool>(SceneState.ToolManager);
113 Вызывает InitializeNewTool(NewTool, SceneState)
114 Возвращает NewTool
```

<a id="sym-260169"></a>

## UVTransferToolLocals::FTransferUVsOp::~FTransferUVsOp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 32 · function

```
UVTransferToolLocals::FTransferUVsOp::~FTransferUVsOp()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-260170"></a>

## UVTransferToolLocals::FTransferUVsOp::SetTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 48 · function

```
void UVTransferToolLocals::FTransferUVsOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в ResultTransform значение Transform
```

<a id="sym-260171"></a>

## UVTransferToolLocals::FTransferUVsOp::CalculateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 53 · function

```
void UVTransferToolLocals::FTransferUVsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 53–94

```
55 Если (Progress && Progress->Cancelled())
55   Завершает вызов без значения
57 Если (!DestinationMesh || !SourceMesh || SourceUVLayerIndex < 0 || SourceUVLayerIndex > 7 || DestUVLayerIndex < 0 || DestUVLayerIndex > 7 || !SourceMesh->HasAttributes() || SourceMesh->Attributes()->NumUVLayers() <= SourceUVLayerIndex || !DestinationMesh->HasAttributes() || DestinationMesh->Attributes()->NumUVLayers() <= DestUVLayerIndex)
65   Вызывает ensure(false)
66   Завершает вызов без значения
69 Вызывает ResultMesh->Copy(*DestinationMesh)
71 Если (Progress && Progress->Cancelled())
71   Завершает вызов без значения
73 Объявляет — UE::Geometry::FDynamicMeshUVTransfer Transferer(SourceMesh.Get(), ResultMesh.Get(), SourceUVLayerIndex, DestUVLayerIndex);
76 Записывает в Transferer.VertexSearchDistance значение VertexSearchDistance
77 Записывает в Transferer.VertexSearchCellSize значение VertexSearchCellSize
78 Записывает в Transferer.PathSimilarityWeight значение PathSimilarityWeight
79 Записывает в Transferer.bClearExistingSeamsInDestination значение bClearExistingSeams
85 Если (bTransferSeamsOnly)
87   Записывает в bTransferSucceeded значение Transferer.TransferSeams(Progress)
89 Иначе
91   Записывает в bTransferSucceeded значение Transferer.TransferSeamsAndUVs(Progress)
```

<a id="sym-260172"></a>

## UUVTransferTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 102 · function

```
void UUVTransferTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 102–138

```
104 Объявляет — using namespace UVTransferToolLocals;
106 Вызывает Settings->SaveProperties(this)
107 Вызывает DestinationMaterialSettings->SaveProperties(this, CacheIdentifier)
109 Вызывает SourceSeamVisualizer->Disconnect()
110 Вызывает DestinationSeamVisualizer->Disconnect()
112 Перебор — for (TObjectPtr<UToolTarget> Target : Targets)
114   Вызывает UE::ToolTarget::ShowSourceObject(Target)
117 Объявляет — FDynamicMeshOpResult Result = DestinationPreview->Shutdown();
118 Если (ShutdownType == EToolShutdownType::Accept)
120   Вызывает GenerateAsset(Result)
123 Вызывает SourcePreview->Disconnect()
125 Записывает в Settings значение nullptr
126 Записывает в DestinationMaterialSettings значение nullptr
127 Записывает в DestinationPreview значение nullptr
128 Записывает в SourcePreview значение nullptr
129 Записывает в SourceSeamVisualizer значение nullptr
130 Записывает в DestinationSeamVisualizer значение nullptr
132 Цикл — for (int i = 0; i < 2; ++i)
134   Вызывает Meshes[i].Reset()
135   Вызывает SelectionTidSets[i].Reset()
```

<a id="sym-260173"></a>

## UUVTransferTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 140 · function

```
void UUVTransferTool::Setup()
```

AST · строки 140–269

```
142 Объявляет — using namespace UVTransferToolLocals;
144 Вызывает UInteractiveTool::Setup()
147 Записывает в Settings значение NewObject<UUVTransferToolProperties>(this)
148 Вызывает Settings->RestoreProperties(this)
149 Вызывает AddToolPropertySource(Settings)
151 Записывает в DestinationMaterialSettings значение NewObject<UExistingMeshMaterialProperties>(this)
152 Вызывает DestinationMaterialSettings->RestoreProperties(this, CacheIdentifier)
153 Вызывает AddToolPropertySource(DestinationMaterialSettings)
156 Перебор — for (TObjectPtr<UToolTarget> Target : Targets)
158   Вызывает UE::ToolTarget::HideSourceObject(Target)
162 Цикл — for (int i = 0; i < 2; ++i)
164   Записывает в Meshes[i] значение MakeShared<UE::Geometry::FDynamicMesh3>(UE::ToolTarget::GetDynamicMeshCopy(Targets[i]))
165   Если (HasGeometrySelection(i))
167     Вызывает SelectionTidSets[i].Emplace()
168     Вызывает EnumerateSelectionTriangles(GetGeometrySelection(0), *Meshes[i], [this, i](int32 Tid) { SelectionTidSets[i]->Add(Tid); })
176 Записывает в DestinationPreview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
177 Вызывает DestinationPreview->Setup(GetTargetWorld(), this)
178 Вызывает DestinationPreview->OnOpCompleted.AddWeakLambda(this, [this](const UE::Geometry::FDynamicMeshOperator* UncastOp) { const FTransferUVsOp* Op = static_cast<const FTransferUVsOp*>(UncastOp); if (!Op->bTransferSucceeded) { GetToolManager()->DisplayMessage(LOCTEXT("TransferUnsuccessful", "Transfer was not fully successful, possibly because correspondence couldn't be found. The " "source mesh is expected to be a version of the destination mesh simplified via \"Existing Positions\" " "option so that any UV layout done on the simplified mesh can be mapped back to the (original) destination " "mesh via vertex positions."), EToolMessageLevel::UserWarning); } else { GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning); } })
195 Вызывает DestinationPreview->OnMeshUpdated.AddWeakLambda(this, [this](UMeshOpPreviewWithBackgroundCompute* Compute) { if (DestinationSeamVisualizer) { DestinationSeamVisualizer->NotifyMeshChanged(); } })
203 Записывает в SourcePreview значение NewObject<UPreviewMesh>(this)
204 Вызывает SourcePreview->CreateInWorld(GetTargetWorld(), FTransform::Identity)
206 Вызывает ReinitializePreviews()
208 Вызывает Settings->WatchProperty(Settings->SourceUVChannel, [this](const FString& NewValue) { InvalidatePreview(); })
212 Вызывает Settings->WatchProperty(Settings->bSameDestinationChannel, [this](bool NewValue) { ReinitializeUVChannelOptions(); InvalidatePreview(); })
217 Вызывает Settings->WatchProperty(Settings->DestUVChannel, [this](const FString& NewValue) { DestinationMaterialSettings->UpdateUVChannels(Settings->GetDestUVChannel(), Settings->GetDestUVChannelNames()); InvalidatePreview(); })
224 Записывает в SourceSeamVisualizer значение NewObject<UMeshElementsVisualizer>(this)
225 Вызывает SourceSeamVisualizer->CreateInWorld(GetWorld(), SourcePreview->GetTransform())
226 Если (ensure(SourceSeamVisualizer->Settings))
228   Вызывает SourceSeamVisualizer->Settings->ShowAllElements(false)
230 Вызывает SourceSeamVisualizer->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { SourcePreview->ProcessMesh(ProcessFunc); })
234 Записывает в DestinationSeamVisualizer значение NewObject<UMeshElementsVisualizer>(this)
235 Вызывает DestinationSeamVisualizer->CreateInWorld(GetWorld(), DestinationPreview->PreviewMesh->GetTransform())
236 Если (ensure(DestinationSeamVisualizer->Settings))
238   Вызывает DestinationSeamVisualizer->Settings->ShowAllElements(false)
240 Вызывает DestinationSeamVisualizer->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { DestinationPreview->ProcessCurrentMesh(ProcessFunc); })
243 Вызывает UpdateVisualizations()
245 Вызывает Settings->WatchProperty(Settings->bReverseDirection, [this](bool) { ReinitializePreviews(); InvalidatePreview(); })
253 Вызывает Settings->WatchProperty(Settings->VertexSearchDistance, [this](double) { InvalidatePreview(); })
254 Вызывает Settings->WatchProperty(Settings->PathSimilarityWeight, [this](double) { InvalidatePreview(); })
255 Вызывает Settings->WatchProperty(Settings->bTransferSeamsOnly, [this](bool) { InvalidatePreview(); })
256 Вызывает Settings->WatchProperty(Settings->bClearExistingSeams, [this](bool) { InvalidatePreview(); })
258 Вызывает Settings->WatchProperty(Settings->bShowWireframes, [this](bool) { UpdateVisualizations(); })
259 Вызывает Settings->WatchProperty(Settings->bShowSeams, [this](bool) { UpdateVisualizations(); })
261 Вызывает Settings->SilentUpdateWatched()
262 Вызывает DestinationMaterialSettings->SilentUpdateWatched()
264 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "UV Transfer"))
265 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStart", "Transfer UVs from a low-res mesh to a high-res mesh."), EToolMessageLevel::UserNotification)
268 Вызывает InvalidatePreview()
```

<a id="sym-260174"></a>

## UUVTransferTool::Setup::__anonfffbe9070102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 169 · function

```
UUVTransferTool::Setup::__anonfffbe9070102(int32 Tid)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this, i]
170 Вызывает SelectionTidSets[i]->Add(Tid)
```

<a id="sym-260175"></a>

## UUVTransferTool::Setup::__anonfffbe9070202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 179 · function

```
UUVTransferTool::Setup::__anonfffbe9070202(const UE::Geometry::FDynamicMeshOperator* UncastOp)
```

Лямбда AST · строки 179–194

```
178 Захват лямбды — [this]
180 Объявляет — const FTransferUVsOp* Op = static_cast<const FTransferUVsOp*>(UncastOp);
181 Если (!Op->bTransferSucceeded)
183   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("TransferUnsuccessful", "Transfer was not fully successful, possibly because correspondence couldn't be found. The " "source mesh is expected to be a version of the destination mesh simplified via \"Existing Positions\" " "option so that any UV layout done on the simplified mesh can be mapped back to the (original) destination " "mesh via vertex positions."), EToolMessageLevel::UserWarning)
190 Иначе
192   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
```

<a id="sym-260176"></a>

## UUVTransferTool::Setup::__anonfffbe9070302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 196 · function

```
UUVTransferTool::Setup::__anonfffbe9070302(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 196–201

```
195 Захват лямбды — [this]
197 Если (DestinationSeamVisualizer)
199   Вызывает DestinationSeamVisualizer->NotifyMeshChanged()
```

<a id="sym-260177"></a>

## UUVTransferTool::Setup::__anonfffbe9070402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 209 · function

```
UUVTransferTool::Setup::__anonfffbe9070402(const FString& NewValue)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this]
210 Вызывает InvalidatePreview()
```

<a id="sym-260178"></a>

## UUVTransferTool::Setup::__anonfffbe9070502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 213 · function

```
UUVTransferTool::Setup::__anonfffbe9070502(bool NewValue)
```

Лямбда AST · строки 213–216

```
212 Захват лямбды — [this]
214 Вызывает ReinitializeUVChannelOptions()
215 Вызывает InvalidatePreview()
```

<a id="sym-260179"></a>

## UUVTransferTool::Setup::__anonfffbe9070602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 218 · function

```
UUVTransferTool::Setup::__anonfffbe9070602(const FString& NewValue)
```

Лямбда AST · строки 218–222

```
217 Захват лямбды — [this]
219 Вызывает DestinationMaterialSettings->UpdateUVChannels(Settings->GetDestUVChannel(), Settings->GetDestUVChannelNames())
221 Вызывает InvalidatePreview()
```

<a id="sym-260180"></a>

## UUVTransferTool::Setup::__anonfffbe9070702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 230 · function

```
UUVTransferTool::Setup::__anonfffbe9070702(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 230–232

```
230 Захват лямбды — [this]
231 Вызывает SourcePreview->ProcessMesh(ProcessFunc)
```

<a id="sym-260181"></a>

## UUVTransferTool::Setup::__anonfffbe9070802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 240 · function

```
UUVTransferTool::Setup::__anonfffbe9070802(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 240–242

```
240 Захват лямбды — [this]
241 Вызывает DestinationPreview->ProcessCurrentMesh(ProcessFunc)
```

<a id="sym-260182"></a>

## UUVTransferTool::Setup::__anonfffbe9070902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 246 · function

```
UUVTransferTool::Setup::__anonfffbe9070902(bool)
```

Лямбда AST · строки 246–249

```
245 Захват лямбды — [this]
247 Вызывает ReinitializePreviews()
248 Вызывает InvalidatePreview()
```

<a id="sym-260183"></a>

## UUVTransferTool::Setup::__anonfffbe9070a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 253 · function

```
UUVTransferTool::Setup::__anonfffbe9070a02(double)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — [this]
253 Вызывает InvalidatePreview()
```

<a id="sym-260184"></a>

## UUVTransferTool::Setup::__anonfffbe9070b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 254 · function

```
UUVTransferTool::Setup::__anonfffbe9070b02(double)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [this]
254 Вызывает InvalidatePreview()
```

<a id="sym-260185"></a>

## UUVTransferTool::Setup::__anonfffbe9070c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 255 · function

```
UUVTransferTool::Setup::__anonfffbe9070c02(bool)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this]
255 Вызывает InvalidatePreview()
```

<a id="sym-260186"></a>

## UUVTransferTool::Setup::__anonfffbe9070d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 256 · function

```
UUVTransferTool::Setup::__anonfffbe9070d02(bool)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — [this]
256 Вызывает InvalidatePreview()
```

<a id="sym-260187"></a>

## UUVTransferTool::Setup::__anonfffbe9070e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 258 · function

```
UUVTransferTool::Setup::__anonfffbe9070e02(bool)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Вызывает UpdateVisualizations()
```

<a id="sym-260188"></a>

## UUVTransferTool::Setup::__anonfffbe9070f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 259 · function

```
UUVTransferTool::Setup::__anonfffbe9070f02(bool)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [this]
259 Вызывает UpdateVisualizations()
```

<a id="sym-260189"></a>

## UUVTransferTool::ReinitializePreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 271 · function

```
void UUVTransferTool::ReinitializePreviews()
```

AST · строки 271–308

```
273 Вызывает ReinitializeUVChannelOptions()
275 Объявляет — int SourceIndex = Settings->bReverseDirection ? 1 : 0;
276 Объявляет — int DestinationIndex = Settings->bReverseDirection ? 0 : 1;
278 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(DestinationPreview->PreviewMesh, Targets[DestinationIndex])
279 Вызывает DestinationPreview->ConfigureMaterials(UE::ToolTarget::GetMaterialSet(Targets[DestinationIndex]).Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
282 Записывает в DestinationPreview->OverrideMaterial значение DestinationMaterialSettings->GetActiveOverrideMaterial()
283 Вызывает DestinationPreview->PreviewMesh->UpdatePreview(Meshes[DestinationIndex].Get())
284 Вызывает DestinationPreview->PreviewMesh->SetTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Targets[DestinationIndex]))
286 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(SourcePreview, Targets[SourceIndex])
287 Вызывает SourcePreview->SetMaterials(UE::ToolTarget::GetMaterialSet(Targets[SourceIndex]).Materials)
288 Вызывает SourcePreview->UpdatePreview(Meshes[SourceIndex].Get())
289 Вызывает SourcePreview->SetTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Targets[SourceIndex]))
291 Вызывает DestinationMaterialSettings->UpdateUVChannels( Settings->GetDestUVChannel(), Settings->GetDestUVChannelNames())
295 Вызывает DestinationMaterialSettings->UpdateMaterials()
296 Записывает в DestinationPreview->OverrideMaterial значение DestinationMaterialSettings->GetActiveOverrideMaterial()
298 Если (SourceSeamVisualizer)
300   Вызывает SourceSeamVisualizer->SetTransform(SourcePreview->GetTransform())
301   Вызывает SourceSeamVisualizer->NotifyMeshChanged()
303 Если (DestinationSeamVisualizer)
305   Вызывает DestinationSeamVisualizer->SetTransform(DestinationPreview->PreviewMesh->GetTransform())
306   Вызывает DestinationSeamVisualizer->NotifyMeshChanged()
```

<a id="sym-260190"></a>

## UUVTransferTool::UpdateVisualizations

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 310 · function

```
void UUVTransferTool::UpdateVisualizations()
```

AST · строки 310–326

```
314 Если (ensure(SourceSeamVisualizer->Settings))
316   Записывает в SourceSeamVisualizer->Settings->bShowWireframe значение Settings->bShowWireframes
317   Записывает в SourceSeamVisualizer->Settings->bShowUVSeams значение Settings->bShowSeams
318   Вызывает SourceSeamVisualizer->Settings->CheckAndUpdateWatched()
320 Если (ensure(DestinationSeamVisualizer->Settings))
322   Записывает в DestinationSeamVisualizer->Settings->bShowWireframe значение Settings->bShowWireframes
323   Записывает в DestinationSeamVisualizer->Settings->bShowUVSeams значение Settings->bShowSeams
324   Вызывает DestinationSeamVisualizer->Settings->CheckAndUpdateWatched()
```

<a id="sym-260191"></a>

## UUVTransferTool::ReinitializeUVChannelOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 328 · function

```
void UUVTransferTool::ReinitializeUVChannelOptions()
```

AST · строки 328–346

```
330 Если (!ensure(Settings && Meshes[0] && Meshes[1] && Meshes[0]->HasAttributes() && Meshes[1]->HasAttributes()))
332   Завершает вызов без значения
335 Если (Settings->bSameDestinationChannel)
337   Объявляет — int32 NumChannels = FMath::Min(Meshes[0]->Attributes()->NumUVLayers(), Meshes[1]->Attributes()->NumUVLayers());
338   Вызывает Settings->ReinitializeChannelOptions(NumChannels, NumChannels)
340 Иначе
342   Объявляет — int SourceIndex = Settings->bReverseDirection ? 1 : 0;
343   Объявляет — int DestinationIndex = Settings->bReverseDirection ? 0 : 1;
344   Вызывает Settings->ReinitializeChannelOptions(Meshes[SourceIndex]->Attributes()->NumUVLayers(), Meshes[DestinationIndex]->Attributes()->NumUVLayers())
```

<a id="sym-260192"></a>

## UUVTransferTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 348 · function

```
void UUVTransferTool::OnTick(float DeltaTime)
```

AST · строки 348–362

```
350 Если (DestinationPreview)
352   Вызывает DestinationPreview->Tick(DeltaTime)
354 Если (DestinationSeamVisualizer)
356   Вызывает DestinationSeamVisualizer->OnTick(DeltaTime)
358 Если (SourceSeamVisualizer)
360   Вызывает SourceSeamVisualizer->OnTick(DeltaTime)
```

<a id="sym-260193"></a>

## UUVTransferTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 364 · function

```
void UUVTransferTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 364–366

```
365 Пустое тело функции.
```

<a id="sym-260194"></a>

## UUVTransferTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 368 · function

```
bool UUVTransferTool::CanAccept() const
```

AST · строки 368–371

```
370 Возвращает DestinationPreview && DestinationPreview->HaveValidResult()
```

<a id="sym-260195"></a>

## UUVTransferTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 373 · function

```
void UUVTransferTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 373–380

```
375 Если (PropertySet == DestinationMaterialSettings)
377   Вызывает DestinationMaterialSettings->UpdateMaterials()
378   Записывает в DestinationPreview->OverrideMaterial значение DestinationMaterialSettings->GetActiveOverrideMaterial()
```

<a id="sym-260196"></a>

## UUVTransferTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 382 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UUVTransferTool::MakeNewOperator()
```

AST · строки 382–411

```
384 Объявляет — using namespace UVTransferToolLocals;
385 Объявляет — TUniquePtr<FTransferUVsOp> Op = MakeUnique<FTransferUVsOp>();
387 Объявляет — int SourceIndex = Settings->bReverseDirection ? 1 : 0;
388 Объявляет — int DestinationIndex = Settings->bReverseDirection ? 0 : 1;
390 Записывает в Op->SourceMesh значение Meshes[SourceIndex]
391 Записывает в Op->DestinationMesh значение Meshes[DestinationIndex]
392 Вызывает Op->SetTransform(UE::ToolTarget::GetLocalToWorldTransform(Targets[DestinationIndex]))
401 Записывает в Op->SourceUVLayerIndex значение Settings->GetSourceUVChannel()
402 Записывает в Op->DestUVLayerIndex значение Settings->GetDestUVChannel()
403 Записывает в Op->bTransferSeamsOnly значение Settings->bTransferSeamsOnly
404 Записывает в Op->bClearExistingSeams значение Settings->bClearExistingSeams
406 Записывает в Op->VertexSearchDistance значение Settings->VertexSearchDistance
407 Записывает в Op->VertexSearchCellSize значение Settings->VertexSearchDistance
408 Записывает в Op->PathSimilarityWeight значение Settings->PathSimilarityWeight
410 Возвращает Op
```

<a id="sym-260197"></a>

## UUVTransferTool::InvalidatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 413 · function

```
void UUVTransferTool::InvalidatePreview()
```

AST · строки 413–419

```
415 Если (DestinationPreview)
417   Вызывает DestinationPreview->InvalidateResult()
```

<a id="sym-260198"></a>

## UUVTransferTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 421 · function

```
void UUVTransferTool::GenerateAsset(const FDynamicMeshOpResult & Result)
```

AST · строки 421–428

```
423 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("UVLayoutToolTransactionName", "UV Layout Tool"))
424 Вызывает UE::ToolTarget::CommitDynamicMeshUVUpdate( Targets[Settings->bReverseDirection ? 0 : 1], Result.Mesh.Get())
427 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-260199"></a>

## UUVTransferToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 433 · function

```
UMultiTargetWithSelectionTool * UUVTransferToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 433–436

```
435 Возвращает NewObject<UUVTransferTool>(SceneState.ToolManager)
```

<a id="sym-260200"></a>

## UUVTransferToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 438 · function

```
bool UUVTransferToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 438–442

```
440 Объявляет — const int32 NumTargets = SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements());
441 Возвращает NumTargets == 2
```

<a id="sym-260201"></a>

## UUVTransferToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 444 · function

```
const FToolTargetTypeRequirements & UUVTransferToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 444–451

```
446 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass() });
450 Возвращает TypeRequirements
```

<a id="sym-260202"></a>

## UUVTransferToolProperties::ReinitializeChannelOptions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 453 · function

```
void UUVTransferToolProperties::ReinitializeChannelOptions(int32 NumSourceChannels,int32 NumDestChannels)
```

AST · строки 453–492

```
455 Вызывает SourceUVChannels.Reset()
456 Вызывает DestUVChannels.Reset()
458 Объявляет — auto InitializeChannelNames = [](int32 NumChannelsIn, TArray<FString>& ChannelsOut) { for (int32 i = 0; i < NumChannelsIn; ++i) { ChannelsOut.Add(FString::Printf(TEXT("UV %d"), i)); } };
465 Вызывает InitializeChannelNames(NumSourceChannels, SourceUVChannels)
466 Вызывает InitializeChannelNames(NumDestChannels, DestUVChannels)
468 Объявляет — auto GetUpdatedCurrentChannel = [](const TArray<FString>& Channels, const FString& CurrentChannelIn) -> FString { if (Channels.IsEmpty()) { return TEXT(""); } if (CurrentChannelIn.IsEmpty()) { return Channels[0]; } int32 FoundIndex = Channels.IndexOfByKey(CurrentChannelIn); if (FoundIndex < 0) { // Probably a UV layer past the one we have, so use last layer return Channels.Last(); } return Channels[FoundIndex]; };
490 Записывает в SourceUVChannel значение GetUpdatedCurrentChannel(SourceUVChannels, SourceUVChannel)
491 Записывает в DestUVChannel значение GetUpdatedCurrentChannel(DestUVChannels, DestUVChannel)
```

<a id="sym-260203"></a>

## UUVTransferToolProperties::ReinitializeChannelOptions::__anonfffbe9071002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 459 · function

```
UUVTransferToolProperties::ReinitializeChannelOptions::__anonfffbe9071002(int32 NumChannelsIn, TArray<FString>& ChannelsOut)
```

Лямбда AST · строки 459–464

```
458 Захват лямбды — []
460 Цикл — for (int32 i = 0; i < NumChannelsIn; ++i)
462   Вызывает ChannelsOut.Add(FString::Printf(TEXT("UV %d"), i))
```

<a id="sym-260204"></a>

## UUVTransferToolProperties::ReinitializeChannelOptions::__anonfffbe9071102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 469 · function

```
FString UUVTransferToolProperties::ReinitializeChannelOptions::__anonfffbe9071102(const TArray<FString>& Channels, const FString& CurrentChannelIn)
```

Лямбда AST · строки 469–488

```
468 Захват лямбды — []
470 Если (Channels.IsEmpty())
472   Возвращает TEXT("")
475 Если (CurrentChannelIn.IsEmpty())
477   Возвращает Channels[0]
480 Объявляет — int32 FoundIndex = Channels.IndexOfByKey(CurrentChannelIn);
481 Если (FoundIndex < 0)
484   Возвращает Channels.Last()
487 Возвращает Channels[FoundIndex]
```

<a id="sym-260205"></a>

## UUVTransferToolProperties::GetSourceUVChannel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 494 · function

```
int32 UUVTransferToolProperties::GetSourceUVChannel()
```

Возвращает результат SourceUVChannels.IndexOfByKey с аргументами SourceUVChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–497

```
496 Возвращает SourceUVChannels.IndexOfByKey(SourceUVChannel)
```

<a id="sym-260206"></a>

## UUVTransferToolProperties::GetDestUVChannel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/UVTransferTool.cpp, строка 499 · function

```
int32 UUVTransferToolProperties::GetDestUVChannel()
```

AST · строки 499–502

```
501 Возвращает bSameDestinationChannel ? GetSourceUVChannel() : DestUVChannels.IndexOfByKey(DestUVChannel)
```

<a id="sym-260207"></a>

## UVolumeToMeshToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 30 · function

```
bool UVolumeToMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 30–33

```
32 Возвращает ToolBuilderUtil::CountSelectedActorsOfType<AVolume>(SceneState) == 1
```

<a id="sym-260208"></a>

## UVolumeToMeshToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 35 · function

```
UInteractiveTool * UVolumeToMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 35–46

```
37 Объявляет — UVolumeToMeshTool* NewTool = NewObject<UVolumeToMeshTool>(SceneState.ToolManager);
39 Вызывает NewTool->SetWorld(SceneState.World)
41 Объявляет — AVolume* Volume = ToolBuilderUtil::FindFirstActorOfType<AVolume>(SceneState);
42 Вызывает check(Volume != nullptr)
43 Вызывает NewTool->SetSelection(Volume)
45 Возвращает NewTool
```

<a id="sym-260209"></a>

## UVolumeToMeshTool::UVolumeToMeshTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 54 · function

```
UVolumeToMeshTool::UVolumeToMeshTool()
```

AST · строки 54–57

```
56 Вызывает SetToolDisplayName(LOCTEXT("VolumeToMeshToolName", "Volume to Mesh"))
```

<a id="sym-260210"></a>

## UVolumeToMeshTool::SetSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 60 · function

```
void UVolumeToMeshTool::SetSelection(AVolume * Volume)
```

Выполняет присваивание TargetVolume из Volume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в TargetVolume значение Volume
```

<a id="sym-260211"></a>

## UVolumeToMeshTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 66 · function

```
void UVolumeToMeshTool::Setup()
```

AST · строки 66–109

```
68 Вызывает UInteractiveTool::Setup()
70 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
71 Записывает в PreviewMesh->bBuildSpatialDataStructure значение false
72 Вызывает PreviewMesh->CreateInWorld(TargetVolume->GetWorld(), FTransform::Identity)
73 Вызывает PreviewMesh->SetTransform(TargetVolume->GetActorTransform())
74 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
76 Вызывает PreviewMesh->SetMaterial( ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager()) )
78 Вызывает PreviewMesh->SetOverrideRenderMaterial(ToolSetupUtil::GetSelectionMaterial(GetToolManager()))
79 Вызывает PreviewMesh->SetTriangleColorFunction([this](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); })
84 Записывает в VolumeEdgesSet значение NewObject<ULineSetComponent>(PreviewMesh->GetRootComponent())
85 Вызывает VolumeEdgesSet->SetupAttachment(PreviewMesh->GetRootComponent())
86 Вызывает VolumeEdgesSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetToolManager()))
87 Вызывает VolumeEdgesSet->RegisterComponent()
89 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
90 Вызывает OutputTypeProperties->RestoreProperties(this, TEXT("VolumeToMeshTool"))
91 Вызывает OutputTypeProperties->Initialize(true, false, true)
92 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
93 Вызывает AddToolPropertySource(OutputTypeProperties)
95 Записывает в Settings значение NewObject<UVolumeToMeshToolProperties>(this)
96 Вызывает Settings->RestoreProperties(this)
97 Вызывает AddToolPropertySource(Settings)
99 Вызывает Settings->WatchProperty(Settings->bWeldEdges, [this](bool) { bResultValid = false; })
100 Вызывает Settings->WatchProperty(Settings->bAutoRepair, [this](bool) { bResultValid = false; })
101 Вызывает Settings->WatchProperty(Settings->bOptimizeMesh, [this](bool) { bResultValid = false; })
102 Вызывает Settings->WatchProperty(Settings->bShowWireframe, [this](bool) { bResultValid = false; })
104 Записывает в bResultValid значение false
106 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Convert a Volume to a Mesh"), EToolMessageLevel::UserNotification)
```

<a id="sym-260212"></a>

## UVolumeToMeshTool::Setup::__anon02b72d7f0102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 80 · function

```
UVolumeToMeshTool::Setup::__anon02b72d7f0102(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Возвращает LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-260213"></a>

## UVolumeToMeshTool::Setup::__anon02b72d7f0202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 92 · function

```
UVolumeToMeshTool::Setup::__anon02b72d7f0202(FString)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-260214"></a>

## UVolumeToMeshTool::Setup::__anon02b72d7f0302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 99 · function

```
UVolumeToMeshTool::Setup::__anon02b72d7f0302(bool)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Записывает в bResultValid значение false
```

<a id="sym-260215"></a>

## UVolumeToMeshTool::Setup::__anon02b72d7f0402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 100 · function

```
UVolumeToMeshTool::Setup::__anon02b72d7f0402(bool)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this]
100 Записывает в bResultValid значение false
```

<a id="sym-260216"></a>

## UVolumeToMeshTool::Setup::__anon02b72d7f0502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 101 · function

```
UVolumeToMeshTool::Setup::__anon02b72d7f0502(bool)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Записывает в bResultValid значение false
```

<a id="sym-260217"></a>

## UVolumeToMeshTool::Setup::__anon02b72d7f0602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 102 · function

```
UVolumeToMeshTool::Setup::__anon02b72d7f0602(bool)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Записывает в bResultValid значение false
```

<a id="sym-260218"></a>

## UVolumeToMeshTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 113 · function

```
void UVolumeToMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 113–149

```
115 Вызывает OutputTypeProperties->SaveProperties(this, TEXT("VolumeToMeshTool"))
116 Вызывает Settings->SaveProperties(this)
118 Объявляет — FTransform3d Transform(PreviewMesh->GetTransform());
119 Вызывает PreviewMesh->SetVisible(false)
120 Вызывает PreviewMesh->Disconnect()
121 Записывает в PreviewMesh значение nullptr
123 Если (ShutdownType == EToolShutdownType::Accept )
125   Объявляет — UMaterialInterface* UseMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
127   Объявляет — FString NewName = TargetVolume.IsValid() ? FString::Printf(TEXT("%sMesh"), *TargetVolume->GetName()) : TEXT("Volume Mesh");
130   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("CreateMeshVolume", "Volume To Mesh"))
132   Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
133   Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
134   Записывает в NewMeshObjectParams.Transform значение (FTransform)Transform
135   Записывает в NewMeshObjectParams.BaseName значение NewName
136   Вызывает NewMeshObjectParams.Materials.Add(UseMaterial)
137   Вызывает NewMeshObjectParams.SetMesh(&CurrentMesh)
138   Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
139   Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
140   Если (Result.IsOK() && Result.NewActor != nullptr)
142     Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
145   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-260219"></a>

## UVolumeToMeshTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 152 · function

```
void UVolumeToMeshTool::OnTick(float DeltaTime)
```

AST · строки 152–158

```
154 Если (bResultValid == false)
156   Вызывает RecalculateMesh()
```

<a id="sym-260220"></a>

## UVolumeToMeshTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 160 · function

```
void UVolumeToMeshTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 160–162

```
161 Пустое тело функции.
```

<a id="sym-260221"></a>

## UVolumeToMeshTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 164 · function

```
bool UVolumeToMeshTool::CanAccept() const
```

AST · строки 164–167

```
166 Возвращает bResultValid && CurrentMesh.TriangleCount() > 0
```

<a id="sym-260222"></a>

## UVolumeToMeshTool::UpdateLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 170 · function

```
void UVolumeToMeshTool::UpdateLineSet()
```

AST · строки 170–202

```
172 Вызывает VolumeEdgesSet->Clear()
174 Объявляет — FColor BoundaryEdgeColor = LinearColors::VideoRed3b();
175 Объявляет — float BoundaryEdgeThickness = 1.0;
176 Объявляет — float BoundaryEdgeDepthBias = 2.0f;
178 Объявляет — FColor WireEdgeColor = LinearColors::Gray3b();
179 Объявляет — float WireEdgeThickness = 0.1f;
180 Объявляет — float WireEdgeDepthBias = 1.0f;
182 Если (Settings->bShowWireframe)
184   Вызывает VolumeEdgesSet->ReserveLines(CurrentMesh.EdgeCount())
186   Перебор — for (int32 eid : CurrentMesh.EdgeIndicesItr())
188     Объявляет — FVector3d A, B;
189     Вызывает CurrentMesh.GetEdgeV(eid, A, B)
190     Если (CurrentMesh.IsBoundaryEdge(eid))
192       Вызывает VolumeEdgesSet->AddLine((FVector)A, (FVector)B, BoundaryEdgeColor, BoundaryEdgeThickness, BoundaryEdgeDepthBias)
195     Иначе
197       Вызывает VolumeEdgesSet->AddLine((FVector)A, (FVector)B, WireEdgeColor, WireEdgeThickness, WireEdgeDepthBias)
```

<a id="sym-260223"></a>

## UVolumeToMeshTool::RecalculateMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VolumeToMeshTool.cpp, строка 204 · function

```
void UVolumeToMeshTool::RecalculateMesh()
```

AST · строки 204–228

```
206 Если (TargetVolume.IsValid())
208   Объявляет — UE::Conversion::FVolumeToMeshOptions Options;
209   Записывает в Options.bMergeVertices значение Settings->bWeldEdges
210   Записывает в Options.bAutoRepairMesh значение Settings->bAutoRepair
211   Записывает в Options.bOptimizeMesh значение Settings->bOptimizeMesh
213   Записывает в CurrentMesh значение FDynamicMesh3(EMeshComponents::FaceGroups)
214   Вызывает UE::Conversion::VolumeToDynamicMesh(TargetVolume.Get(), CurrentMesh, Options)
217   Вызывает CurrentMesh.EnableAttributes()
218   Объявляет — FDynamicMeshNormalOverlay* Normals = CurrentMesh.Attributes()->PrimaryNormals();
219   Вызывает FMeshNormals::InitializeOverlayTopologyFromFaceGroups(&CurrentMesh, Normals)
220   Вызывает FMeshNormals::QuickRecomputeOverlayNormals(CurrentMesh)
222   Вызывает PreviewMesh->UpdatePreview(&CurrentMesh)
225 Вызывает UpdateLineSet()
227 Записывает в bResultValid значение true
```

<a id="sym-260224"></a>

## UVoxelBlendMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelBlendMeshesTool.cpp, строка 35 · function

```
void UVoxelBlendMeshesTool::SetupProperties()
```

AST · строки 35–46

```
37 Вызывает Super::SetupProperties()
38 Записывает в BlendProperties значение NewObject<UVoxelBlendMeshesToolProperties>(this)
39 Вызывает BlendProperties->RestoreProperties(this)
40 Вызывает AddToolPropertySource(BlendProperties)
42 Вызывает SetToolDisplayName(LOCTEXT("VoxelBlendMeshesToolName", "Voxel Blend"))
43 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("VoxelBlendMeshesToolDescription", "Compute a volumetric Blend of the input meshes, controlled by the Blend Power/Falloff. UVs, sharp edges, and small/thin features will be lost. Increase Voxel Count to enhance accuracy."), EToolMessageLevel::UserNotification)
```

<a id="sym-260225"></a>

## UVoxelBlendMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelBlendMeshesTool.cpp, строка 49 · function

```
void UVoxelBlendMeshesTool::SaveProperties()
```

AST · строки 49–53

```
51 Вызывает Super::SaveProperties()
52 Вызывает BlendProperties->SaveProperties(this)
```

<a id="sym-260226"></a>

## UVoxelBlendMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelBlendMeshesTool.cpp, строка 56 · function

```
void UVoxelBlendMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 56–66

```
58 Вызывает Super::ConvertInputsAndSetPreviewMaterials(bSetPreviewMesh)
60 Если (!BlendProperties->bVoxWrap && HasOpenBoundariesInMeshInputs())
62   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("WarnOpenEdges", "Open edges found: Consider using the 'Vox Wrap Preprocess' settings to avoid artifacts."), EToolMessageLevel::UserWarning)
```

<a id="sym-260227"></a>

## UVoxelBlendMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelBlendMeshesTool.cpp, строка 69 · function

```
TUniquePtr<FDynamicMeshOperator> UVoxelBlendMeshesTool::MakeNewOperator()
```

AST · строки 69–91

```
71 Объявляет — TUniquePtr<FVoxelBlendMeshesOp> Op = MakeUnique<FVoxelBlendMeshesOp>();
73 Вызывает Op->Transforms.SetNum(Targets.Num())
74 Вызывает Op->Meshes.SetNum(Targets.Num())
75 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
77   Записывает в Op->Meshes[Idx] значение OriginalDynamicMeshes[Idx]
78   Записывает в Op->Transforms[Idx] значение TransformProxies[Idx]->GetTransform()
81 Записывает в Op->BlendFalloff значение BlendProperties->BlendFalloff
82 Записывает в Op->BlendPower значение BlendProperties->BlendPower
83 Записывает в Op->bSubtract значение BlendProperties->Operation == EVoxelBlendOperation::Subtract
84 Записывает в Op->bVoxWrap значение BlendProperties->bVoxWrap
85 Записывает в Op->bRemoveInternalsAfterVoxWrap значение BlendProperties->bRemoveInternalsAfterVoxWrap
86 Записывает в Op->ThickenShells значение BlendProperties->ThickenShells
88 Вызывает VoxProperties->SetPropertiesOnOp(*Op)
90 Возвращает Op
```

<a id="sym-260228"></a>

## UVoxelBlendMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelBlendMeshesTool.cpp, строка 94 · function

```
FString UVoxelBlendMeshesTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "Blended". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает TEXT("Blended")
```

<a id="sym-260229"></a>

## UVoxelBlendMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelBlendMeshesTool.cpp, строка 99 · function

```
FText UVoxelBlendMeshesTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "VoxelBlendMeshes", "Voxel Blend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает LOCTEXT("VoxelBlendMeshes", "Voxel Blend")
```

<a id="sym-260230"></a>

## UVoxelMorphologyMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelMorphologyMeshesTool.cpp, строка 32 · function

```
void UVoxelMorphologyMeshesTool::SetupProperties()
```

AST · строки 32–45

```
34 Вызывает Super::SetupProperties()
36 Записывает в MorphologyProperties значение NewObject<UVoxelMorphologyMeshesToolProperties>(this)
37 Вызывает MorphologyProperties->RestoreProperties(this)
38 Вызывает AddToolPropertySource(MorphologyProperties)
40 Вызывает SetToolDisplayName(LOCTEXT("VoxelMorphologyMeshesToolName", "Voxel Offset"))
41 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Apply Offset (aka Morphology) operations to the input meshes to create a new Mesh, using voxelization techniques. UVs, sharp edges, and small/thin features will be lost. Increase Voxel Count to enhance accuracy."), EToolMessageLevel::UserNotification)
```

<a id="sym-260231"></a>

## UVoxelMorphologyMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelMorphologyMeshesTool.cpp, строка 48 · function

```
void UVoxelMorphologyMeshesTool::SaveProperties()
```

AST · строки 48–52

```
50 Вызывает Super::SaveProperties()
51 Вызывает MorphologyProperties->SaveProperties(this)
```

<a id="sym-260232"></a>

## UVoxelMorphologyMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelMorphologyMeshesTool.cpp, строка 55 · function

```
void UVoxelMorphologyMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 55–65

```
57 Вызывает Super::ConvertInputsAndSetPreviewMaterials(bSetPreviewMesh)
59 Если (!MorphologyProperties->bVoxWrap && HasOpenBoundariesInMeshInputs())
61   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("WarnOpenEdges", "Open edges found: Consider using the 'Vox Wrap Preprocess' settings to avoid artifacts."), EToolMessageLevel::UserWarning)
```

<a id="sym-260233"></a>

## UVoxelMorphologyMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelMorphologyMeshesTool.cpp, строка 68 · function

```
TUniquePtr<FDynamicMeshOperator> UVoxelMorphologyMeshesTool::MakeNewOperator()
```

AST · строки 68–89

```
70 Объявляет — TUniquePtr<FVoxelMorphologyMeshesOp> Op = MakeUnique<FVoxelMorphologyMeshesOp>();
72 Вызывает Op->Transforms.SetNum(Targets.Num())
73 Вызывает Op->Meshes.SetNum(Targets.Num())
74 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
76   Записывает в Op->Meshes[Idx] значение OriginalDynamicMeshes[Idx]
77   Записывает в Op->Transforms[Idx] значение TransformProxies[Idx]->GetTransform()
80 Вызывает VoxProperties->SetPropertiesOnOp(*Op)
82 Записывает в Op->bVoxWrapInput значение MorphologyProperties->bVoxWrap
83 Записывает в Op->ThickenShells значение MorphologyProperties->ThickenShells
84 Записывает в Op->bRemoveInternalsAfterVoxWrap значение MorphologyProperties->bRemoveInternalsAfterVoxWrap
85 Записывает в Op->Distance значение MorphologyProperties->Distance
86 Записывает в Op->Operation значение MorphologyProperties->Operation
88 Возвращает Op
```

<a id="sym-260234"></a>

## UVoxelMorphologyMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelMorphologyMeshesTool.cpp, строка 92 · function

```
FString UVoxelMorphologyMeshesTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает TEXT("Offset")
```

<a id="sym-260235"></a>

## UVoxelMorphologyMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelMorphologyMeshesTool.cpp, строка 97 · function

```
FText UVoxelMorphologyMeshesTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "VoxelMorphologyMeshes", "Voxel Offset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает LOCTEXT("VoxelMorphologyMeshes", "Voxel Offset")
```

<a id="sym-260236"></a>

## UVoxelSolidifyMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelSolidifyMeshesTool.cpp, строка 32 · function

```
void UVoxelSolidifyMeshesTool::SetupProperties()
```

AST · строки 32–43

```
34 Вызывает Super::SetupProperties()
35 Записывает в SolidifyProperties значение NewObject<UVoxelSolidifyMeshesToolProperties>(this)
36 Вызывает SolidifyProperties->RestoreProperties(this)
37 Вызывает AddToolPropertySource(SolidifyProperties)
39 Вызывает SetToolDisplayName(LOCTEXT("VoxelSolidifyMeshesToolName", "Voxel Wrap"))
40 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("VoxelSolidifyMeshesToolDescription", "Create a new closed/solid shell mesh that wraps the input meshes. Holes will automatically be filled, controlled by the Winding Threshold. UVs, sharp edges, and small/thin features will be lost. Increase Voxel Count to enhance accuracy."), EToolMessageLevel::UserNotification)
```

<a id="sym-260237"></a>

## UVoxelSolidifyMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelSolidifyMeshesTool.cpp, строка 46 · function

```
void UVoxelSolidifyMeshesTool::SaveProperties()
```

AST · строки 46–50

```
48 Вызывает Super::SaveProperties()
49 Вызывает SolidifyProperties->SaveProperties(this)
```

<a id="sym-260238"></a>

## UVoxelSolidifyMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelSolidifyMeshesTool.cpp, строка 53 · function

```
TUniquePtr<FDynamicMeshOperator> UVoxelSolidifyMeshesTool::MakeNewOperator()
```

AST · строки 53–74

```
55 Объявляет — TUniquePtr<FVoxelSolidifyMeshesOp> Op = MakeUnique<FVoxelSolidifyMeshesOp>();
57 Вызывает Op->Transforms.SetNum(Targets.Num())
58 Вызывает Op->Meshes.SetNum(Targets.Num())
59 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
61   Записывает в Op->Meshes[Idx] значение OriginalDynamicMeshes[Idx]
62   Записывает в Op->Transforms[Idx] значение TransformProxies[Idx]->GetTransform()
65 Записывает в Op->bSolidAtBoundaries значение SolidifyProperties->bSolidAtBoundaries
66 Записывает в Op->WindingThreshold значение SolidifyProperties->WindingThreshold
67 Записывает в Op->bApplyThickenShells значение SolidifyProperties->bApplyThickenShells
68 Записывает в Op->ThickenShells значение SolidifyProperties->ThickenShells
69 Записывает в Op->SurfaceSearchSteps значение SolidifyProperties->SurfaceSearchSteps
70 Записывает в Op->ExtendBounds значение SolidifyProperties->ExtendBounds
71 Вызывает VoxProperties->SetPropertiesOnOp(*Op)
73 Возвращает Op
```

<a id="sym-260239"></a>

## UVoxelSolidifyMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelSolidifyMeshesTool.cpp, строка 78 · function

```
FString UVoxelSolidifyMeshesTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "Solid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает TEXT("Solid")
```

<a id="sym-260240"></a>

## UVoxelSolidifyMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/VoxelSolidifyMeshesTool.cpp, строка 83 · function

```
FText UVoxelSolidifyMeshesTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "VoxelSolidifyMeshes", "Voxel Shell". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает LOCTEXT("VoxelSolidifyMeshes", "Voxel Shell")
```

<a id="sym-260241"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 16 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-260242"></a>

## UAddPatchToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 26 · prototype

```
UE_API bool UAddPatchToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258906)

<a id="sym-260243"></a>

## UAddPatchToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 27 · prototype

```
UE_API UInteractiveTool * UAddPatchToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258907)

<a id="sym-260244"></a>

## UAddPatchToolProperties::UAddPatchToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 38 · prototype

```
UE_API UAddPatchToolProperties::UAddPatchToolProperties()
```

[Разбор связанной реализации](symbols-0259.md#sym-258908)

<a id="sym-260245"></a>

## UAddPatchTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 72 · prototype

```
UE_API void UAddPatchTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0259.md#sym-258909)

<a id="sym-260246"></a>

## UAddPatchTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 74 · prototype

```
UE_API void UAddPatchTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258910)

<a id="sym-260247"></a>

## UAddPatchTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 75 · prototype

```
UE_API void UAddPatchTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258911)

<a id="sym-260248"></a>

## UAddPatchTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 77 · prototype

```
UE_API void UAddPatchTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258912)

<a id="sym-260249"></a>

## UAddPatchTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 78 · prototype

```
UE_API void UAddPatchTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258918)

<a id="sym-260250"></a>

## UAddPatchTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 80 · function

```
bool UAddPatchTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-260251"></a>

## UAddPatchTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 81 · function

```
bool UAddPatchTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-260252"></a>

## UAddPatchTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 82 · function

```
bool UAddPatchTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-260253"></a>

## UAddPatchTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 84 · prototype

```
UE_API void UAddPatchTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0259.md#sym-258913)

<a id="sym-260254"></a>

## UAddPatchTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 86 · prototype

```
UE_API void UAddPatchTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258923)

<a id="sym-260255"></a>

## UAddPatchTool::BeginHoverSequenceHitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 90 · prototype

```
UE_API FInputRayHit UAddPatchTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258914)

Комментарий исходника

```
IHoverBehaviorTarget interface
```

<a id="sym-260256"></a>

## UAddPatchTool::OnBeginHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 91 · prototype

```
UE_API void UAddPatchTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258915)

<a id="sym-260257"></a>

## UAddPatchTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 92 · prototype

```
UE_API bool UAddPatchTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258916)

<a id="sym-260258"></a>

## UAddPatchTool::OnEndHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 93 · prototype

```
UE_API void UAddPatchTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0259.md#sym-258917)

<a id="sym-260259"></a>

## UAddPatchTool::UpdatePreviewPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 116 · prototype

```
UE_API void UAddPatchTool::UpdatePreviewPosition(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258919)

<a id="sym-260260"></a>

## UAddPatchTool::UpdatePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 117 · prototype

```
UE_API void UAddPatchTool::UpdatePreviewMesh()
```

[Разбор связанной реализации](symbols-0259.md#sym-258920)

<a id="sym-260261"></a>

## UAddPatchTool::GeneratePreviewBaseMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 120 · prototype

```
UE_API void UAddPatchTool::GeneratePreviewBaseMesh()
```

[Разбор связанной реализации](symbols-0259.md#sym-258922)

<a id="sym-260262"></a>

## UAddPatchTool::GeneratePlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AddPatchTool.h, строка 122 · prototype

```
UE_API void UAddPatchTool::GeneratePlane(UE::Geometry::FDynamicMesh3 * OutMesh)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 274](symbols-0259.md#sym-258922)

<a id="sym-260263"></a>

## UAlignObjectsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 27 · prototype

```
UE_API bool UAlignObjectsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258926)

<a id="sym-260264"></a>

## UAlignObjectsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 28 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UAlignObjectsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258927)

<a id="sym-260265"></a>

## UAlignObjectsToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 31 · prototype

```
UE_API const FToolTargetTypeRequirements & UAlignObjectsToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258925)

<a id="sym-260266"></a>

## UAlignObjectsTool::UAlignObjectsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 109 · prototype

```
UE_API UAlignObjectsTool::UAlignObjectsTool()
```

[Разбор связанной реализации](symbols-0259.md#sym-258928)

<a id="sym-260267"></a>

## UAlignObjectsTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 111 · prototype

```
UE_API void UAlignObjectsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0259.md#sym-258934)

<a id="sym-260268"></a>

## UAlignObjectsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 113 · prototype

```
UE_API void UAlignObjectsTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258929)

<a id="sym-260269"></a>

## UAlignObjectsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 114 · prototype

```
UE_API void UAlignObjectsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258930)

<a id="sym-260270"></a>

## UAlignObjectsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 116 · prototype

```
UE_API void UAlignObjectsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258931)

<a id="sym-260271"></a>

## UAlignObjectsTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 117 · prototype

```
UE_API void UAlignObjectsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258932)

<a id="sym-260272"></a>

## UAlignObjectsTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 119 · function

```
bool UAlignObjectsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-260273"></a>

## UAlignObjectsTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 120 · function

```
bool UAlignObjectsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–120

```
120 Возвращает true
```

<a id="sym-260274"></a>

## UAlignObjectsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 121 · function

```
bool UAlignObjectsTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–121

```
121 Возвращает true
```

<a id="sym-260275"></a>

## UAlignObjectsTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 123 · prototype

```
UE_API void UAlignObjectsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0259.md#sym-258933)

<a id="sym-260276"></a>

## UAlignObjectsTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 127 · prototype

```
UE_API FInputRayHit UAlignObjectsTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258940)

Комментарий исходника

```
ICLickDragBehaviorTarget interface
```

<a id="sym-260277"></a>

## UAlignObjectsTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 128 · prototype

```
UE_API void UAlignObjectsTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258941)

<a id="sym-260278"></a>

## UAlignObjectsTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 129 · prototype

```
UE_API void UAlignObjectsTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258942)

<a id="sym-260279"></a>

## UAlignObjectsTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 130 · prototype

```
UE_API void UAlignObjectsTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258943)

<a id="sym-260280"></a>

## UAlignObjectsTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 131 · prototype

```
UE_API void UAlignObjectsTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0259.md#sym-258944)

<a id="sym-260281"></a>

## UAlignObjectsTool::Precompute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 155 · prototype

```
UE_API void UAlignObjectsTool::Precompute()
```

[Разбор связанной реализации](symbols-0259.md#sym-258935)

<a id="sym-260282"></a>

## UAlignObjectsTool::UpdateAlignment

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 158 · prototype

```
UE_API void UAlignObjectsTool::UpdateAlignment()
```

[Разбор связанной реализации](symbols-0259.md#sym-258937)

<a id="sym-260283"></a>

## UAlignObjectsTool::UpdateAlignment_Pivots

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 159 · prototype

```
UE_API void UAlignObjectsTool::UpdateAlignment_Pivots()
```

[Разбор связанной реализации](symbols-0259.md#sym-258938)

<a id="sym-260284"></a>

## UAlignObjectsTool::UpdateAlignment_BoundingBoxes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/AlignObjectsTool.h, строка 160 · prototype

```
UE_API void UAlignObjectsTool::UpdateAlignment_BoundingBoxes()
```

[Разбор связанной реализации](symbols-0259.md#sym-258939)

<a id="sym-260285"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 24 · prototype

```
PREDECLARE_GEOMETRY(template<typename RealType> class TMeshTangents)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-260286"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 25 · prototype

```
PREDECLARE_GEOMETRY(class FMeshImageBakingCache)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-260287"></a>

## UBakeMeshAttributeMapsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 39 · prototype

```
UE_API bool UBakeMeshAttributeMapsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258946)

<a id="sym-260288"></a>

## UBakeMeshAttributeMapsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 40 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UBakeMeshAttributeMapsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258948)

<a id="sym-260289"></a>

## UBakeMeshAttributeMapsToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 43 · prototype

```
UE_API const FToolTargetTypeRequirements & UBakeMeshAttributeMapsToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258945)

<a id="sym-260290"></a>

## UBakeMeshAttributeMapsToolProperties::GetMapPreviewNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 84 · prototype

```
UE_API const TArray<FString> & UBakeMeshAttributeMapsToolProperties::GetMapPreviewNamesFunc()
```

[Разбор связанной реализации](symbols-0259.md#sym-258949)

<a id="sym-260291"></a>

## UBakeMeshAttributeMapsTool::UBakeMeshAttributeMapsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 100 · prototype

```
UBakeMeshAttributeMapsTool::UBakeMeshAttributeMapsTool()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-260292"></a>

## UBakeMeshAttributeMapsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 103 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258954)

Комментарий исходника

```
Begin UInteractiveTool interface
```

<a id="sym-260293"></a>

## UBakeMeshAttributeMapsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 104 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258996)

<a id="sym-260294"></a>

## UBakeMeshAttributeMapsTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 106 · function

```
bool UBakeMeshAttributeMapsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-260295"></a>

## UBakeMeshAttributeMapsTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 107 · function

```
bool UBakeMeshAttributeMapsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-260296"></a>

## UBakeMeshAttributeMapsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 108 · prototype

```
UE_API bool UBakeMeshAttributeMapsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258994)

<a id="sym-260297"></a>

## UBakeMeshAttributeMapsTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 112 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshMapBaker>> UBakeMeshAttributeMapsTool::MakeNewOperator()
```

Комментарий исходника

```
Begin IGenericDataOperatorFactory interface
```

<a id="sym-260298"></a>

## UBakeMeshAttributeMapsTool::UpdateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 133 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::UpdateResult()
```

[Разбор связанной реализации](symbols-0259.md#sym-258999)

Комментарий исходника

```
Begin UBakeMeshAttributeMapsToolBase interface
```

<a id="sym-260299"></a>

## UBakeMeshAttributeMapsTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 134 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0260.md#sym-259003)

<a id="sym-260300"></a>

## UBakeMeshAttributeMapsTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 136 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::GatherAnalytics(FBakeAnalytics::FMeshSettings & Data)
```

[Разбор связанной реализации](symbols-0260.md#sym-259006)

<a id="sym-260301"></a>

## UBakeMeshAttributeMapsTool::ValidDetailMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 143 · prototype

```
UE_API bool UBakeMeshAttributeMapsTool::ValidDetailMeshTangents()
```

[Разбор связанной реализации](symbols-0259.md#sym-258997)

<a id="sym-260302"></a>

## UBakeMeshAttributeMapsTool::UpdateDetailMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 151 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::UpdateDetailMesh()
```

[Разбор связанной реализации](symbols-0259.md#sym-258998)

<a id="sym-260303"></a>

## UBakeMeshAttributeMapsTool::UpdateOnModeChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 153 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::UpdateOnModeChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259004)

<a id="sym-260304"></a>

## UBakeMeshAttributeMapsTool::InvalidateResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 155 · prototype

```
UE_API void UBakeMeshAttributeMapsTool::InvalidateResults()
```

[Разбор связанной реализации](symbols-0260.md#sym-259005)

<a id="sym-260305"></a>

## UBakeMeshAttributeMapsTool::UpdateResult_DetailMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 157 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeMapsTool::UpdateResult_DetailMeshTangents(EBakeMapType BakeType)
```

[Разбор связанной реализации](symbols-0259.md#sym-259000)

<a id="sym-260306"></a>

## UBakeMeshAttributeMapsTool::UpdateResult_DetailNormalMap

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 161 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeMapsTool::UpdateResult_DetailNormalMap()
```

[Разбор связанной реализации](symbols-0260.md#sym-259001)

<a id="sym-260307"></a>

## UBakeMeshAttributeMapsTool::UpdateResult_UVShellMap

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 164 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeMapsTool::UpdateResult_UVShellMap(const FImageDimensions & Dimensions)
```

[Разбор связанной реализации](symbols-0260.md#sym-259002)

<a id="sym-260308"></a>

## UBakeMeshAttributeMapsTool::SetSourceObjectVisible

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsTool.h, строка 166 · function

```
void UBakeMeshAttributeMapsTool::SetSourceObjectVisible(bool bState)
```

AST · строки 166–172

```
168 Если (!bIsBakeToSelf)
170   Вызывает UE::ToolTarget::SetSourceObjectVisible(Targets[1], bState)
```

<a id="sym-260309"></a>

## UBakeMeshAttributeMapsToolBase::UBakeMeshAttributeMapsToolBase

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 43 · prototype

```
UBakeMeshAttributeMapsToolBase::UBakeMeshAttributeMapsToolBase()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-260310"></a>

## UBakeMeshAttributeMapsToolBase::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 46 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259007)

Комментарий исходника

```
Begin UInteractiveTool interface
```

<a id="sym-260311"></a>

## UBakeMeshAttributeMapsToolBase::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 47 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259010)

<a id="sym-260312"></a>

## UBakeMeshAttributeMapsToolBase::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 49 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259011)

<a id="sym-260313"></a>

## UBakeMeshAttributeMapsToolBase::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 50 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259012)

<a id="sym-260314"></a>

## UBakeMeshAttributeMapsToolBase::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 54 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshMapBaker>> UBakeMeshAttributeMapsToolBase::MakeNewOperator()
```

Комментарий исходника

```
Begin IGenericDataOperatorFactory interface
```

<a id="sym-260315"></a>

## UBakeMeshAttributeMapsToolBase::GetMapTypes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 64 · prototype

```
UE_API EBakeMapType UBakeMeshAttributeMapsToolBase::GetMapTypes(const int32 & MapTypes)
```

[Разбор связанной реализации](symbols-0260.md#sym-259027)

Комментарий исходника

```
Process a bitfield into an EBakeMapType. This function
may inject additional map types based on the enabled bits.
For example, enabling AmbientOcclusion if BentNormal is
active.
@return An enumerated map type from a bitfield
```

<a id="sym-260316"></a>

## UBakeMeshAttributeMapsToolBase::PostSetup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 90 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::PostSetup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259008)

Комментарий исходника

```
Post-client setup function. Should be invoked at end of client Setup().
Initialize common base tool properties (ex. visualization properties) and
analytics.
```

<a id="sym-260317"></a>

## UBakeMeshAttributeMapsToolBase::UpdateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 96 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::UpdateResult()
```

[Разбор связанной реализации](symbols-0260.md#sym-259014)

Комментарий исходника

```
Process dirty props and update background compute.
Invoked during Render.
```

<a id="sym-260318"></a>

## UBakeMeshAttributeMapsToolBase::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 102 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0260.md#sym-259016)

Комментарий исходника

```
Updates the preview material on the preview mesh with the
computed results. Invoked by OnMapsUpdated.
```

<a id="sym-260319"></a>

## UBakeMeshAttributeMapsToolBase::InvalidateCompute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 107 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::InvalidateCompute()
```

[Разбор связанной реализации](symbols-0260.md#sym-259017)

Комментарий исходника

```
Invalidates the background compute operator.
```

<a id="sym-260320"></a>

## UBakeMeshAttributeMapsToolBase::CreateTextureAssets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 115 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::CreateTextureAssets(const TMap<EBakeMapType,TObjectPtr<UTexture2D>> & Textures,UWorld * SourceWorld,UObject * SourceAsset)
```

[Разбор связанной реализации](symbols-0260.md#sym-259019)

Комментарий исходника

```
Create texture assets from our result map of Texture2D
@param Textures the result map of textures to create
@param SourceWorld the source world to define where the texture assets will be stored.
@param SourceAsset if not null, result textures will be stored adjacent to this asset.
```

<a id="sym-260321"></a>

## UBakeMeshAttributeMapsToolBase::FBakeSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 132 · function

```
bool UBakeMeshAttributeMapsToolBase::FBakeSettings::operator ==(const FBakeSettings & Other) const
```

AST · строки 132–139

```
134 Возвращает BakeMapTypes == Other.BakeMapTypes && Dimensions == Other.Dimensions && TargetUVLayer == Other.TargetUVLayer && DetailTimestamp == Other.DetailTimestamp && ProjectionDistance == Other.ProjectionDistance && SamplesPerPixel == Other.SamplesPerPixel && BitDepth == Other.BitDepth && SourceBakeMapTypes == Other.SourceBakeMapTypes && bProjectionInWorldSpace == Other.bProjectionInWorldSpace
```

<a id="sym-260322"></a>

## UBakeMeshAttributeMapsToolBase::UpdateResult_SampleFilterMask

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 143 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeMapsToolBase::UpdateResult_SampleFilterMask(UTexture2D * SampleFilterMask)
```

[Разбор связанной реализации](symbols-0260.md#sym-259015)

<a id="sym-260323"></a>

## UBakeMeshAttributeMapsToolBase::OnMapTypesUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 156 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::OnMapTypesUpdated(EBakeMapType ResultMapTypes,TMap<EBakeMapType,TObjectPtr<UTexture2D>> & Result,FString & MapPreview,TArray<FString> & MapPreviewNamesList,TMap<FString,FString> & MapPreviewNamesMap)
```

[Разбор связанной реализации](symbols-0260.md#sym-259024)

Комментарий исходника

```
To be invoked by client when bake map types change.
@param ResultMapTypes the requested map types to compute
@param Result the output map of bake result textures
@param MapPreview the map preview string property
@param MapPreviewNamesList the stored list of map preview display names.
@param MapPreviewNamesMap the stored map of map preview display names to enum string values.
```

<a id="sym-260324"></a>

## UBakeMeshAttributeMapsToolBase::OnMapsUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 187 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::OnMapsUpdated(const TUniquePtr<UE::Geometry::FMeshMapBaker> & NewResult)
```

[Разбор связанной реализации](symbols-0260.md#sym-259025)

Комментарий исходника

```
Retrieves the result of the FMeshMapBaker and generates UTexture2D into the CachedMaps.
It is the responsibility of the client to ensure that CachedMaps is appropriately sized for
the range of index values in MapIndex.

@param NewResult the resulting FMeshMapBaker from the background Compute
```

<a id="sym-260325"></a>

## UBakeMeshAttributeMapsToolBase::UpdatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 196 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::UpdatePreview(const FString & PreviewDisplayName,const TMap<FString,FString> & MapPreviewNamesMap)
```

[Разбор связанной реализации](symbols-0260.md#sym-259020)

Комментарий исходника

```
Update the preview material parameters for a given Bake type
display name.
@param PreviewDisplayName Displayed UI preview name to preview
@param MapPreviewNamesMap Map containing the list of displayed preview name to enum string value.
```

<a id="sym-260326"></a>

## UBakeMeshAttributeMapsToolBase::UpdatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 203 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::UpdatePreview(EBakeMapType PreviewMapType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259021)

Комментарий исходника

```
Update the preview material parameters for a given a Bake type.
@param PreviewMapType EBakeMapType to preview
```

<a id="sym-260327"></a>

## UBakeMeshAttributeMapsToolBase::ResetPreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 209 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::ResetPreview()
```

[Разбор связанной реализации](symbols-0260.md#sym-259022)

Комментарий исходника

```
Resets the preview material parameters to their default state.
```

<a id="sym-260328"></a>

## UBakeMeshAttributeMapsToolBase::UpdatePreviewNames

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 222 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::UpdatePreviewNames(const EBakeMapType MapTypes,FString & MapPreview,TArray<FString> & MapPreviewNamesList,TMap<FString,FString> & MapPreviewNamesMap)
```

[Разбор связанной реализации](symbols-0260.md#sym-259023)

Комментарий исходника

```
Updates a tool property set's MapPreviewNamesList from the list of
active map types. Also updates the MapPreview property if the current
preview option is no longer available.

@param MapTypes the requested map types to compute
@param MapPreview the map preview string property
@param MapPreviewNamesList the stored list of map preview display names.
@param MapPreviewNamesMap the stored map of map preview display names to enum string values.
```

<a id="sym-260329"></a>

## UBakeMeshAttributeMapsToolBase::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 258 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::GatherAnalytics(FBakeAnalytics::FMeshSettings & Data)
```

[Разбор связанной реализации](symbols-0260.md#sym-259031)

Комментарий исходника

```
Computes the NumTargetMeshTris, NumDetailMesh and NumDetailMeshTris analytics.
@param Data the mesh analytics data to compute
```

<a id="sym-260330"></a>

## UBakeMeshAttributeMapsToolBase::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 266 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::GatherAnalytics(const UE::Geometry::FMeshMapBaker & Result,const FBakeSettings & Settings,FBakeAnalytics & Data)
```

Комментарий исходника

```
Records bake timing and settings data for analytics.
@param Result the result of the bake.
@param Settings The bake settings used for the bake.
@param Data the output bake analytics struct.
```

<a id="sym-260331"></a>

## UBakeMeshAttributeMapsToolBase::RecordAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 275 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::RecordAnalytics(const FBakeAnalytics & Data,const FString & EventName)
```

[Разбор связанной реализации](symbols-0260.md#sym-259033)

Комментарий исходника

```
Posts an analytics event using the given analytics struct.
@param Data the bake analytics struct to output.
@param EventName the name of the analytics event to output.
```

<a id="sym-260332"></a>

## UBakeMeshAttributeMapsToolBase::GetAnalyticsEventName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 281 · function

```
FString UBakeMeshAttributeMapsToolBase::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "BakeTexture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает TEXT("BakeTexture")
```

<a id="sym-260333"></a>

## UBakeMeshAttributeMapsToolBase::GetTextureType

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 291 · prototype

```
UE_API UE::Geometry::FTexture2DBuilder::ETextureType UBakeMeshAttributeMapsToolBase::GetTextureType(EBakeMapType MapType,EBakeTextureBitDepth MapFormat)
```

[Разбор связанной реализации](symbols-0260.md#sym-259028)

Комментарий исходника

```
@return the Texture2D type for a given map type
```

<a id="sym-260334"></a>

## UBakeMeshAttributeMapsToolBase::GetTextureName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 294 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::GetTextureName(EBakeMapType MapType,const FString & BaseName,FString & TexName)
```

[Разбор связанной реализации](symbols-0260.md#sym-259029)

Комментарий исходника

```
@return the texture name given a base name and map type
```

<a id="sym-260335"></a>

## UBakeMeshAttributeMapsToolBase::InitializeEmptyMaps

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeMapsToolBase.h, строка 307 · prototype

```
UE_API void UBakeMeshAttributeMapsToolBase::InitializeEmptyMaps()
```

[Разбор связанной реализации](symbols-0260.md#sym-259030)

<a id="sym-260336"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 65 · prototype

```
ENUM_CLASS_FLAGS(EBakeMapType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-260337"></a>

## UBakeMeshAttributeTool::UBakeMeshAttributeTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 100 · prototype

```
UBakeMeshAttributeTool::UBakeMeshAttributeTool()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-260338"></a>

## UBakeMeshAttributeTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 103 · prototype

```
UE_API void UBakeMeshAttributeTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259034)

Комментарий исходника

```
Begin UInteractiveTool interface
```

<a id="sym-260339"></a>

## UBakeMeshAttributeTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 105 · function

```
bool UBakeMeshAttributeTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-260340"></a>

## UBakeMeshAttributeTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 106 · function

```
bool UBakeMeshAttributeTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-260341"></a>

## UBakeMeshAttributeTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 107 · function

```
bool UBakeMeshAttributeTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-260342"></a>

## UBakeMeshAttributeTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 111 · function

```
bool UBakeMeshAttributeTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-260343"></a>

## UBakeMeshAttributeTool::ValidTargetMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 162 · prototype

```
UE_API bool UBakeMeshAttributeTool::ValidTargetMeshTangents()
```

[Разбор связанной реализации](symbols-0260.md#sym-259035)

Комментарий исходника

```
Compute validity of the Target Mesh tangents. Only checks validity
once and then caches the result for successive calls.

@return true if the TargetMesh tangents are valid
```

<a id="sym-260344"></a>

## UBakeMeshAttributeTool::UpdateResult_TargetMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 172 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_TargetMeshTangents(EBakeMapType BakeType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259036)

Комментарий исходника

```
Update the OpState based on the validity of the target mesh tangents
```

<a id="sym-260345"></a>

## UBakeMeshAttributeTool::UpdateResult_Normal

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 174 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_Normal(const FImageDimensions & Dimensions)
```

[Разбор связанной реализации](symbols-0260.md#sym-259037)

<a id="sym-260346"></a>

## UBakeMeshAttributeTool::UpdateResult_Occlusion

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 177 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_Occlusion(const FImageDimensions & Dimensions)
```

[Разбор связанной реализации](symbols-0260.md#sym-259038)

<a id="sym-260347"></a>

## UBakeMeshAttributeTool::UpdateResult_Curvature

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 180 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_Curvature(const FImageDimensions & Dimensions)
```

[Разбор связанной реализации](symbols-0260.md#sym-259039)

<a id="sym-260348"></a>

## UBakeMeshAttributeTool::UpdateResult_MeshProperty

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 183 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_MeshProperty(const FImageDimensions & Dimensions)
```

[Разбор связанной реализации](symbols-0260.md#sym-259040)

<a id="sym-260349"></a>

## UBakeMeshAttributeTool::UpdateResult_Height

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 186 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_Height(const FImageDimensions & Dimensions)
```

[Разбор связанной реализации](symbols-0260.md#sym-259041)

<a id="sym-260350"></a>

## UBakeMeshAttributeTool::UpdateResult_Texture2DImage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 189 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_Texture2DImage(const FImageDimensions & Dimensions,const FDynamicMesh3 * DetailMesh)
```

[Разбор связанной реализации](symbols-0260.md#sym-259042)

<a id="sym-260351"></a>

## UBakeMeshAttributeTool::UpdateResult_MultiTexture

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 193 · prototype

```
UE_API EBakeOpState UBakeMeshAttributeTool::UpdateResult_MultiTexture(const FImageDimensions & Dimensions,const FDynamicMesh3 * DetailMesh)
```

[Разбор связанной реализации](symbols-0260.md#sym-259043)

<a id="sym-260352"></a>

## UBakeMeshAttributeTool::SelectColorTextureToBake

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 208 · prototype

```
UE_API int UBakeMeshAttributeTool::SelectColorTextureToBake(const TArray<UTexture * > & Textures)
```

[Разбор связанной реализации](symbols-0260.md#sym-259044)

Комментарий исходника

```
Given an array of textures associated with a material,
use heuristics to identify the color/albedo texture.
@param Textures array of textures associated with a material.
@return integer index into the Textures array representing the color/albedo texture
```

<a id="sym-260353"></a>

## UBakeMeshAttributeTool::ProcessComponentTextures

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 216 · prototype

```
void UBakeMeshAttributeTool::ProcessComponentTextures(const UPrimitiveComponent * Component,ProcessFn && ProcessFunc)
```

[Разбор связанной реализации](symbols-0261.md#sym-260355)

Комментарий исходника

```
Iterate through a primitive component's textures by material ID.
@param Component the component to query
@param ProcessFunc enumeration function with signature: void(int NumMaterials, int MaterialID, const TArray<UTexture*>& Textures)
```

<a id="sym-260354"></a>

## UBakeMeshAttributeTool::UpdateMultiTextureMaterialIDs

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 224 · prototype

```
UE_API void UBakeMeshAttributeTool::UpdateMultiTextureMaterialIDs(UToolTarget * Target,TArray<TObjectPtr<UTexture2D>> & AllSourceTextures,TArray<TObjectPtr<UTexture2D>> & MaterialIDTextures)
```

[Разбор связанной реализации](symbols-0260.md#sym-259045)

Комментарий исходника

```
Find all source textures and material IDs for a given target.
@param Target the tool target to inspect
@param AllSourceTextures the output array of all textures associated with the target.
@param MaterialIDTextures the output array of material IDs and best guess textures for those IDs on the target.
```

<a id="sym-260355"></a>

## UBakeMeshAttributeTool::ProcessComponentTextures

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeTool.h, строка 232 · function

```
void UBakeMeshAttributeTool::ProcessComponentTextures(const UPrimitiveComponent * Component,ProcessFn && ProcessFunc)
```

AST · строки 232–253

```
234 Если (!Component)
236   Завершает вызов без значения
239 Объявляет — TArray<UMaterialInterface*> Materials;
240 Вызывает Component->GetUsedMaterials(Materials)
242 Объявляет — const int32 NumMaterials = Materials.Num();
243 Цикл — for (int32 MaterialID = 0; MaterialID < NumMaterials; ++MaterialID) // TODO: This won't match MaterialIDs on the FDynamicMesh3 in general, will it?
245   Объявляет — UMaterialInterface* MaterialInterface = Materials[MaterialID];
246   Объявляет — TArray<UTexture*> Textures;
247   Если (MaterialInterface)
249     Вызывает MaterialInterface->GetUsedTextures(Textures)
251   Вызывает ProcessFunc(NumMaterials, MaterialID, Textures)
```

<a id="sym-260356"></a>

## UBakeInputMeshProperties::GetTargetUVLayerNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 117 · function

```
const TArray<FString> & UBakeInputMeshProperties::GetTargetUVLayerNamesFunc() const
```

Границы Ctags · строки 117–120

```
119 Возвращает TargetUVLayerNamesList
```

<a id="sym-260357"></a>

## UBakeInputMeshProperties::GetSourceUVLayerNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 126 · function

```
const TArray<FString> & UBakeInputMeshProperties::GetSourceUVLayerNamesFunc() const
```

Границы Ctags · строки 126–129

```
128 Возвращает SourceUVLayerNamesList
```

<a id="sym-260358"></a>

## UBakeTexture2DProperties::GetUVLayerNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 316 · function

```
const TArray<FString> & UBakeTexture2DProperties::GetUVLayerNamesFunc() const
```

Границы Ctags · строки 316–319

```
318 Возвращает UVLayerNamesList
```

<a id="sym-260359"></a>

## UBakeMultiTexture2DProperties::GetUVLayerNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 343 · function

```
const TArray<FString> & UBakeMultiTexture2DProperties::GetUVLayerNamesFunc() const
```

Границы Ctags · строки 343–346

```
345 Возвращает UVLayerNamesList
```

<a id="sym-260360"></a>

## FDetailMeshSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 388 · function

```
bool FDetailMeshSettings::operator ==(const FDetailMeshSettings & Other) const
```

AST · строки 388–391

```
390 Возвращает UVLayer == Other.UVLayer && NormalSpace == Other.NormalSpace
```

<a id="sym-260361"></a>

## FNormalMapSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 398 · function

```
bool FNormalMapSettings::operator ==(const FNormalMapSettings & Other) const
```

Результат определяет оператор == для левого операнда Dimensions и правого операнда Other.Dimensions.

AST · строки 398–401

```
400 Возвращает Dimensions == Other.Dimensions
```

<a id="sym-260362"></a>

## FOcclusionMapSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 413 · function

```
bool FOcclusionMapSettings::operator ==(const FOcclusionMapSettings & Other) const
```

AST · строки 413–421

```
415 Возвращает Dimensions == Other.Dimensions && OcclusionRays == Other.OcclusionRays && MaxDistance == Other.MaxDistance && SpreadAngle == Other.SpreadAngle && BiasAngle == Other.BiasAngle && NormalSpace == Other.NormalSpace
```

<a id="sym-260363"></a>

## FCurvatureMapSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 433 · function

```
bool FCurvatureMapSettings::operator ==(const FCurvatureMapSettings & Other) const
```

AST · строки 433–436

```
435 Возвращает Dimensions == Other.Dimensions && CurvatureType == Other.CurvatureType && RangeMultiplier == Other.RangeMultiplier && MinRangeMultiplier == Other.MinRangeMultiplier && ColorMode == Other.ColorMode && ClampMode == Other.ClampMode
```

<a id="sym-260364"></a>

## FMeshPropertyMapSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 443 · function

```
bool FMeshPropertyMapSettings::operator ==(const FMeshPropertyMapSettings & Other) const
```

Результат определяет оператор == для левого операнда Dimensions и правого операнда Other.Dimensions.

AST · строки 443–446

```
445 Возвращает Dimensions == Other.Dimensions
```

<a id="sym-260365"></a>

## FHeightMapSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 458 · function

```
bool FHeightMapSettings::operator ==(const FHeightMapSettings & Other) const
```

AST · строки 458–466

```
460 Возвращает Dimensions == Other.Dimensions && HeightRangeMode == Other.HeightRangeMode && InnerDistance == Other.InnerDistance && OuterDistance == Other.OuterDistance && InnerBoundsDistance == Other.InnerBoundsDistance && OuterBoundsDistance == Other.OuterBoundsDistance
```

<a id="sym-260366"></a>

## FUVShellMapSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 478 · function

```
bool FUVShellMapSettings::operator ==(const FUVShellMapSettings & Other) const
```

AST · строки 478–486

```
480 Возвращает Dimensions == Other.Dimensions && UVLayer == Other.UVLayer && WireframeThickness == Other.WireframeThickness && WireframeColor == Other.WireframeColor && ShellColor == Other.ShellColor && BackgroundColor == Other.BackgroundColor
```

<a id="sym-260367"></a>

## FTexture2DSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 494 · function

```
bool FTexture2DSettings::operator ==(const FTexture2DSettings & Other) const
```

AST · строки 494–497

```
496 Возвращает Dimensions == Other.Dimensions && UVLayer == Other.UVLayer
```

<a id="sym-260368"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeToolCommon.h, строка 511 · prototype

```
ENUM_CLASS_FLAGS(EBakeOpState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-260369"></a>

## UBakeMeshAttributeVertexToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 32 · prototype

```
UE_API bool UBakeMeshAttributeVertexToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259047)

<a id="sym-260370"></a>

## UBakeMeshAttributeVertexToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 33 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UBakeMeshAttributeVertexToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259048)

<a id="sym-260371"></a>

## UBakeMeshAttributeVertexTool::UBakeMeshAttributeVertexTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 140 · prototype

```
UBakeMeshAttributeVertexTool::UBakeMeshAttributeVertexTool()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-260372"></a>

## UBakeMeshAttributeVertexTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 143 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259054)

Комментарий исходника

```
Begin UInteractiveTool interface
```

<a id="sym-260373"></a>

## UBakeMeshAttributeVertexTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 144 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259089)

<a id="sym-260374"></a>

## UBakeMeshAttributeVertexTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 146 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259090)

<a id="sym-260375"></a>

## UBakeMeshAttributeVertexTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 147 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259091)

<a id="sym-260376"></a>

## UBakeMeshAttributeVertexTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 149 · function

```
bool UBakeMeshAttributeVertexTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-260377"></a>

## UBakeMeshAttributeVertexTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 150 · function

```
bool UBakeMeshAttributeVertexTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-260378"></a>

## UBakeMeshAttributeVertexTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 151 · prototype

```
UE_API bool UBakeMeshAttributeVertexTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259092)

<a id="sym-260379"></a>

## UBakeMeshAttributeVertexTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 155 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshVertexBaker>> UBakeMeshAttributeVertexTool::MakeNewOperator()
```

Комментарий исходника

```
Begin IGenericDataOperatorFactory interface
```

<a id="sym-260380"></a>

## UBakeMeshAttributeVertexTool::OnResultUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 178 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::OnResultUpdated(const TUniquePtr<UE::Geometry::FMeshVertexBaker> & NewResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-260381"></a>

## UBakeMeshAttributeVertexTool::UpdateDetailMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 183 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::UpdateDetailMesh()
```

[Разбор связанной реализации](symbols-0260.md#sym-259094)

<a id="sym-260382"></a>

## UBakeMeshAttributeVertexTool::UpdateOnModeChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 188 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::UpdateOnModeChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259095)

<a id="sym-260383"></a>

## UBakeMeshAttributeVertexTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 189 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0260.md#sym-259096)

<a id="sym-260384"></a>

## UBakeMeshAttributeVertexTool::UpdateColorTopology

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 190 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::UpdateColorTopology()
```

[Разбор связанной реализации](symbols-0260.md#sym-259097)

<a id="sym-260385"></a>

## UBakeMeshAttributeVertexTool::UpdateSourceVertexColors

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 191 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::UpdateSourceVertexColors()
```

[Разбор связанной реализации](symbols-0260.md#sym-259102)

<a id="sym-260386"></a>

## UBakeMeshAttributeVertexTool::UpdateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 192 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::UpdateResult()
```

[Разбор связанной реализации](symbols-0260.md#sym-259105)

<a id="sym-260387"></a>

## UBakeMeshAttributeVertexTool::FBakeSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 206 · function

```
bool UBakeMeshAttributeVertexTool::FBakeSettings::operator ==(const FBakeSettings & Other) const
```

AST · строки 206–219

```
208 Возвращает (OutputMode == Other.OutputMode && OutputType == Other.OutputType && OutputTypePerChannel[0] == Other.OutputTypePerChannel[0] && OutputTypePerChannel[1] == Other.OutputTypePerChannel[1] && OutputTypePerChannel[2] == Other.OutputTypePerChannel[2] && OutputTypePerChannel[3] == Other.OutputTypePerChannel[3] && TopologyMode == Other.TopologyMode && bProjectionInWorldSpace == Other.bProjectionInWorldSpace && ProjectionDistance == Other.ProjectionDistance && bSplitAtNormalSeams == Other.bSplitAtNormalSeams && bSplitAtUVSeams == Other.bSplitAtUVSeams)
```

<a id="sym-260388"></a>

## UBakeMeshAttributeVertexTool::SetSourceObjectVisible

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 223 · function

```
void UBakeMeshAttributeVertexTool::SetSourceObjectVisible(bool bState)
```

AST · строки 223–229

```
225 Если (!bIsBakeToSelf)
227   Вызывает UE::ToolTarget::SetSourceObjectVisible(Targets[1], bState)
```

<a id="sym-260389"></a>

## UBakeMeshAttributeVertexTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 258 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::GatherAnalytics(FBakeAnalytics::FMeshSettings & Data)
```

[Разбор связанной реализации](symbols-0260.md#sym-259108)

Комментарий исходника

```
Computes the NumTargetMeshTris, NumDetailMesh and NumDetailMeshTris analytics.
@param Data the mesh analytics data to compute
```

<a id="sym-260390"></a>

## UBakeMeshAttributeVertexTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 266 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::GatherAnalytics(const UE::Geometry::FMeshVertexBaker & Result,const FBakeSettings & Settings,FBakeAnalytics & Data)
```

Комментарий исходника

```
Records bake timing and settings data for analytics.
@param Result the result of the bake.
@param Settings The bake settings used for the bake.
@param Data the output bake analytics struct.
```

<a id="sym-260391"></a>

## UBakeMeshAttributeVertexTool::RecordAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMeshAttributeVertexTool.h, строка 275 · prototype

```
UE_API void UBakeMeshAttributeVertexTool::RecordAnalytics(const FBakeAnalytics & Data,const FString & EventName)
```

[Разбор связанной реализации](symbols-0260.md#sym-259111)

Комментарий исходника

```
Outputs an analytics event using the given analytics struct.
@param Data the bake analytics struct to output.
@param EventName the name of the analytics event to output.
```

<a id="sym-260392"></a>

## UBakeMultiMeshAttributeMapsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 30 · prototype

```
UE_API bool UBakeMultiMeshAttributeMapsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259116)

<a id="sym-260393"></a>

## UBakeMultiMeshAttributeMapsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 31 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UBakeMultiMeshAttributeMapsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259118)

<a id="sym-260394"></a>

## UBakeMultiMeshAttributeMapsToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 34 · prototype

```
UE_API const FToolTargetTypeRequirements & UBakeMultiMeshAttributeMapsToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259115)

<a id="sym-260395"></a>

## UBakeMultiMeshAttributeMapsToolProperties::GetMapPreviewNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 71 · function

```
const TArray<FString> & UBakeMultiMeshAttributeMapsToolProperties::GetMapPreviewNamesFunc()
```

Границы Ctags · строки 71–74

```
73 Возвращает MapPreviewNamesList
```

<a id="sym-260396"></a>

## UBakeMultiMeshInputToolProperties::GetTargetUVLayerNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 138 · function

```
const TArray<FString> & UBakeMultiMeshInputToolProperties::GetTargetUVLayerNamesFunc() const
```

Границы Ctags · строки 138–141

```
140 Возвращает TargetUVLayerNamesList
```

<a id="sym-260397"></a>

## FBakeMultiMeshDetailSettings::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 153 · function

```
bool FBakeMultiMeshDetailSettings::operator ==(const FBakeMultiMeshDetailSettings & Other) const
```

AST · строки 153–162

```
155 Объявляет — const int NumData = ColorMapData.Num();
156 Объявляет — bool bIsEqual = Other.ColorMapData.Num() == NumData;
157 Цикл — for (int Idx = 0; bIsEqual && Idx < NumData; ++Idx)
159   Записывает в bIsEqual значение bIsEqual && ColorMapData[Idx] == Other.ColorMapData[Idx]
161 Возвращает bIsEqual
```

<a id="sym-260398"></a>

## UBakeMultiMeshAttributeMapsTool::UBakeMultiMeshAttributeMapsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 176 · prototype

```
UBakeMultiMeshAttributeMapsTool::UBakeMultiMeshAttributeMapsTool()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-260399"></a>

## UBakeMultiMeshAttributeMapsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 179 · prototype

```
UE_API void UBakeMultiMeshAttributeMapsTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259155)

Комментарий исходника

```
Begin UInteractiveTool interface
```

<a id="sym-260400"></a>

## UBakeMultiMeshAttributeMapsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 180 · prototype

```
UE_API void UBakeMultiMeshAttributeMapsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259170)

<a id="sym-260401"></a>

## UBakeMultiMeshAttributeMapsTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 182 · function

```
bool UBakeMultiMeshAttributeMapsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–182

```
182 Возвращает true
```

<a id="sym-260402"></a>

## UBakeMultiMeshAttributeMapsTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 183 · function

```
bool UBakeMultiMeshAttributeMapsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–183

```
183 Возвращает true
```

<a id="sym-260403"></a>

## UBakeMultiMeshAttributeMapsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 184 · prototype

```
UE_API bool UBakeMultiMeshAttributeMapsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259168)

<a id="sym-260404"></a>

## UBakeMultiMeshAttributeMapsTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 188 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshMapBaker>> UBakeMultiMeshAttributeMapsTool::MakeNewOperator()
```

Комментарий исходника

```
Begin IGenericDataOperatorFactory interface
```

<a id="sym-260405"></a>

## UBakeMultiMeshAttributeMapsTool::UpdateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 207 · prototype

```
UE_API void UBakeMultiMeshAttributeMapsTool::UpdateResult()
```

[Разбор связанной реализации](symbols-0260.md#sym-259171)

Комментарий исходника

```
Begin UBakeMeshAttributeMapsToolBase interface
```

<a id="sym-260406"></a>

## UBakeMultiMeshAttributeMapsTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 208 · prototype

```
UE_API void UBakeMultiMeshAttributeMapsTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0260.md#sym-259174)

<a id="sym-260407"></a>

## UBakeMultiMeshAttributeMapsTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 210 · prototype

```
UE_API void UBakeMultiMeshAttributeMapsTool::GatherAnalytics(FBakeAnalytics::FMeshSettings & Data)
```

[Разбор связанной реализации](symbols-0260.md#sym-259177)

<a id="sym-260408"></a>

## UBakeMultiMeshAttributeMapsTool::UpdateOnModeChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 219 · prototype

```
UE_API void UBakeMultiMeshAttributeMapsTool::UpdateOnModeChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259175)

<a id="sym-260409"></a>

## UBakeMultiMeshAttributeMapsTool::InvalidateResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 221 · prototype

```
UE_API void UBakeMultiMeshAttributeMapsTool::InvalidateResults()
```

[Разбор связанной реализации](symbols-0260.md#sym-259176)

<a id="sym-260410"></a>

## UBakeMultiMeshAttributeMapsTool::UpdateResult_DetailMeshes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 225 · prototype

```
UE_API EBakeOpState UBakeMultiMeshAttributeMapsTool::UpdateResult_DetailMeshes()
```

[Разбор связанной реализации](symbols-0260.md#sym-259172)

<a id="sym-260411"></a>

## UBakeMultiMeshAttributeMapsTool::GetAnalyticsEventName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeMultiMeshAttributeMapsTool.h, строка 234 · function

```
FString UBakeMultiMeshAttributeMapsTool::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "BakeAll". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает TEXT("BakeAll")
```

<a id="sym-260412"></a>

## UE::Geometry::UpdateUVLayerNames

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeToolUtils.h, строка 27 · prototype

```
void UE::Geometry::UpdateUVLayerNames(FString & UVLayer,TArray<FString> & UVLayerNamesList,const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0260.md#sym-259179)

Комментарий исходника

```
Updates a tool property set's UVLayerNamesList from the list of UV layers
on a given mesh. Also updates the UVLayer property if the current UV layer
is no longer available.

@param UVLayer Selected UV Layer.
@param UVLayerNamesList List of available UV layers.
@param Mesh the mesh to query
```

<a id="sym-260413"></a>

## UE::Geometry::CreateBakePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeToolUtils.h, строка 29 · prototype

```
UPreviewMesh * UE::Geometry::CreateBakePreviewMesh(UObject * Tool,UToolTarget * ToolTarget,UWorld * World)
```

[Разбор связанной реализации](symbols-0260.md#sym-259180)

<a id="sym-260414"></a>

## UE::Geometry::GetTargetActorViaIPersistentDynamicMeshSource

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeToolUtils.h, строка 32 · prototype

```
AActor * UE::Geometry::GetTargetActorViaIPersistentDynamicMeshSource(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0260.md#sym-259181)

Комментарий исходника

```
@return AActor that owns a DynamicMeshComponent from a tool target, or nullptr if there is no such Actor
```

<a id="sym-260415"></a>

## UBakeTransformToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 30 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UBakeTransformToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259182)

<a id="sym-260416"></a>

## UBakeTransformToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 33 · prototype

```
UE_API const FToolTargetTypeRequirements & UBakeTransformToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259183)

<a id="sym-260417"></a>

## UBakeTransformToolProperties::UBakeTransformToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 58 · prototype

```
UE_API UBakeTransformToolProperties::UBakeTransformToolProperties()
```

[Разбор связанной реализации](symbols-0260.md#sym-259184)

<a id="sym-260418"></a>

## UBakeTransformTool::UBakeTransformTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 93 · prototype

```
UE_API UBakeTransformTool::UBakeTransformTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259185)

<a id="sym-260419"></a>

## UBakeTransformTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 95 · prototype

```
UE_API void UBakeTransformTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259186)

<a id="sym-260420"></a>

## UBakeTransformTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 96 · prototype

```
UE_API void UBakeTransformTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259187)

<a id="sym-260421"></a>

## UBakeTransformTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 98 · function

```
bool UBakeTransformTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–98

```
98 Возвращает true
```

<a id="sym-260422"></a>

## UBakeTransformTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 99 · function

```
bool UBakeTransformTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-260423"></a>

## UBakeTransformTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 102 · function

```
bool UBakeTransformTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–105

```
104 Возвращает true
```

<a id="sym-260424"></a>

## UBakeTransformTool::UpdateAssets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/BakeTransformTool.h, строка 115 · prototype

```
UE_API void UBakeTransformTool::UpdateAssets()
```

[Разбор связанной реализации](symbols-0260.md#sym-259188)

<a id="sym-260425"></a>

## UConvertMeshesToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 24 · prototype

```
UE_API bool UConvertMeshesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259192)

<a id="sym-260426"></a>

## UConvertMeshesToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 25 · prototype

```
UE_API UInteractiveTool * UConvertMeshesToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259190)

<a id="sym-260427"></a>

## UConvertMeshesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 57 · prototype

```
UE_API void UConvertMeshesTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259195)

<a id="sym-260428"></a>

## UConvertMeshesTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 58 · prototype

```
UE_API void UConvertMeshesTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259198)

<a id="sym-260429"></a>

## UConvertMeshesTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 60 · function

```
bool UConvertMeshesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-260430"></a>

## UConvertMeshesTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 61 · function

```
bool UConvertMeshesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-260431"></a>

## UConvertMeshesTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 62 · prototype

```
UE_API bool UConvertMeshesTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259197)

<a id="sym-260432"></a>

## UConvertMeshesTool::InitializeInputs

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 70 · function

```
void UConvertMeshesTool::InitializeInputs(TArray<TWeakObjectPtr<UPrimitiveComponent>> && InInputs)
```

AST · строки 70–73

```
72 Записывает в Inputs значение MoveTemp(InInputs)
```

<a id="sym-260433"></a>

## UConvertMeshesTool::SetTargetLOD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ConvertMeshesTool.h, строка 75 · function

```
void UConvertMeshesTool::SetTargetLOD(EMeshLODIdentifier LOD)
```

Выполняет присваивание TargetLOD из LOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в TargetLOD значение LOD
```

<a id="sym-260434"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 26 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-260435"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 27 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMeshChange)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-260436"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 28 · prototype

```
PREDECLARE_GEOMETRY(class FCubeGrid)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-260437"></a>

## UCubeGridToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 54 · prototype

```
UE_API bool UCubeGridToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259246)

<a id="sym-260438"></a>

## UCubeGridToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 55 · prototype

```
UE_API UInteractiveTool * UCubeGridToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259247)

<a id="sym-260439"></a>

## UCubeGridToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 59 · prototype

```
UE_API const FToolTargetTypeRequirements & UCubeGridToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259245)

<a id="sym-260440"></a>

## UCubeGridToolActions::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 250 · function

```
void UCubeGridToolActions::Initialize(UCubeGridTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–250

```
250 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-260441"></a>

## UCubeGridToolActions::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 252 · prototype

```
UE_API void UCubeGridToolActions::PostAction(ECubeGridToolAction Action)
```

[Разбор связанной реализации](symbols-0260.md#sym-259331)

<a id="sym-260442"></a>

## UCubeGridToolActions::Pull

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 256 · function

```
void UCubeGridToolActions::Pull()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::Pull. Сам вызов записан как отдельная инструкция.

AST · строки 256–256

```
256 Вызывает PostAction(ECubeGridToolAction::Pull)
```

<a id="sym-260443"></a>

## UCubeGridToolActions::Push

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 260 · function

```
void UCubeGridToolActions::Push()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::Push. Сам вызов записан как отдельная инструкция.

AST · строки 260–260

```
260 Вызывает PostAction(ECubeGridToolAction::Push)
```

<a id="sym-260444"></a>

## UCubeGridToolActions::SlideBack

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 264 · function

```
void UCubeGridToolActions::SlideBack()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::SlideBack. Сам вызов записан как отдельная инструкция.

AST · строки 264–264

```
264 Вызывает PostAction(ECubeGridToolAction::SlideBack)
```

<a id="sym-260445"></a>

## UCubeGridToolActions::SlideForward

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 268 · function

```
void UCubeGridToolActions::SlideForward()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::SlideForward. Сам вызов записан как отдельная инструкция.

AST · строки 268–268

```
268 Вызывает PostAction(ECubeGridToolAction::SlideForward)
```

<a id="sym-260446"></a>

## UCubeGridToolActions::CornerMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 274 · function

```
void UCubeGridToolActions::CornerMode()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::CornerMode. Сам вызов записан как отдельная инструкция.

AST · строки 274–274

```
274 Вызывает PostAction(ECubeGridToolAction::CornerMode)
```

<a id="sym-260447"></a>

## UCubeGridToolActions::Flip

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 278 · function

```
void UCubeGridToolActions::Flip()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::Flip. Сам вызов записан как отдельная инструкция.

AST · строки 278–278

```
278 Вызывает PostAction(ECubeGridToolAction::Flip)
```

<a id="sym-260448"></a>

## UCubeGridToolActions::ResetGridFromActor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 292 · function

```
void UCubeGridToolActions::ResetGridFromActor()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::ResetFromActor. Сам вызов записан как отдельная инструкция.

AST · строки 292–292

```
292 Вызывает PostAction(ECubeGridToolAction::ResetFromActor)
```

<a id="sym-260449"></a>

## UCubeGridToolActions::AcceptAndStartNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 302 · function

```
void UCubeGridToolActions::AcceptAndStartNew()
```

Передаёт управление PostAction с аргументами ECubeGridToolAction::AcceptAndStartNew. Сам вызов записан как отдельная инструкция.

AST · строки 302–302

```
302 Вызывает PostAction(ECubeGridToolAction::AcceptAndStartNew)
```

<a id="sym-260450"></a>

## UCubeGridTool::FSelection::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 349 · function

```
bool UCubeGridTool::FSelection::operator ==(const FSelection & Other) const
```

AST · строки 349–354

```
351 Возвращает Box == Other.Box && StartBox == Other.StartBox && Direction == Other.Direction
```

<a id="sym-260451"></a>

## UCubeGridTool::FSelection::operator !=

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 356 · function

```
bool UCubeGridTool::FSelection::operator !=(const FSelection & Other) const
```

AST · строки 356–359

```
358 Возвращает !(*this == Other)
```

<a id="sym-260452"></a>

## UCubeGridTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 362 · function

```
bool UCubeGridTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 362–362

```
362 Возвращает true
```

<a id="sym-260453"></a>

## UCubeGridTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 363 · function

```
bool UCubeGridTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 363–363

```
363 Возвращает true
```

<a id="sym-260454"></a>

## UCubeGridTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 364 · function

```
bool UCubeGridTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 364–364

```
364 Возвращает true
```

<a id="sym-260455"></a>

## UCubeGridTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 366 · prototype

```
UE_API void UCubeGridTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259253)

<a id="sym-260456"></a>

## UCubeGridTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 367 · prototype

```
UE_API void UCubeGridTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259286)

<a id="sym-260457"></a>

## UCubeGridTool::SetTarget

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 369 · function

```
void UCubeGridTool::SetTarget(TObjectPtr<UToolTarget> TargetIn)
```

Выполняет присваивание Target из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–369

```
369 Записывает в Target значение TargetIn
```

<a id="sym-260458"></a>

## UCubeGridTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 370 · function

```
void UCubeGridTool::SetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в TargetWorld значение World
```

<a id="sym-260459"></a>

## UCubeGridTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 372 · prototype

```
UE_API void UCubeGridTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259289)

<a id="sym-260460"></a>

## UCubeGridTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 373 · prototype

```
UE_API void UCubeGridTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259293)

<a id="sym-260461"></a>

## UCubeGridTool::DrawHUD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 374 · prototype

```
UE_API void UCubeGridTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259294)

<a id="sym-260462"></a>

## UCubeGridTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 376 · prototype

```
UE_API void UCubeGridTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259295)

<a id="sym-260463"></a>

## UCubeGridTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 378 · prototype

```
UE_API void UCubeGridTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259334)

<a id="sym-260464"></a>

## UCubeGridTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 380 · prototype

```
UE_API void UCubeGridTool::RequestAction(ECubeGridToolAction ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259332)

<a id="sym-260465"></a>

## UCubeGridTool::SetSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 382 · prototype

```
UE_API void UCubeGridTool::SetSelection(const FSelection & Selection,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0260.md#sym-259251)

<a id="sym-260466"></a>

## UCubeGridTool::ClearSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 383 · prototype

```
UE_API void UCubeGridTool::ClearSelection(bool bEmitChange)
```

[Разбор связанной реализации](symbols-0260.md#sym-259252)

<a id="sym-260467"></a>

## UCubeGridTool::UpdateUsingMeshChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 386 · prototype

```
UE_API void UCubeGridTool::UpdateUsingMeshChange(const UE::Geometry::FDynamicMeshChange & MeshChange,bool bRevert)
```

Комментарий исходника

```
Used by undo/redo
```

<a id="sym-260468"></a>

## UCubeGridTool::IsInDefaultMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 387 · prototype

```
UE_API bool UCubeGridTool::IsInDefaultMode() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259355)

<a id="sym-260469"></a>

## UCubeGridTool::IsInCornerMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 388 · prototype

```
UE_API bool UCubeGridTool::IsInCornerMode() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259356)

<a id="sym-260470"></a>

## UCubeGridTool::RevertToDefaultMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 389 · prototype

```
UE_API void UCubeGridTool::RevertToDefaultMode()
```

[Разбор связанной реализации](symbols-0260.md#sym-259357)

<a id="sym-260471"></a>

## UCubeGridTool::SetChangesMade

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 390 · prototype

```
UE_API void UCubeGridTool::SetChangesMade(bool bChangesMadeIn)
```

[Разбор связанной реализации](symbols-0260.md#sym-259359)

<a id="sym-260472"></a>

## UCubeGridTool::SetCurrentMeshTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 391 · prototype

```
UE_API void UCubeGridTool::SetCurrentMeshTransform(const FTransform & TransformIn)
```

[Разбор связанной реализации](symbols-0260.md#sym-259360)

<a id="sym-260473"></a>

## UCubeGridTool::SetCurrentExtrudeAmount

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 392 · prototype

```
UE_API void UCubeGridTool::SetCurrentExtrudeAmount(int32 ExtrudeAmount)
```

[Разбор связанной реализации](symbols-0260.md#sym-259361)

<a id="sym-260474"></a>

## UCubeGridTool::SetCornerSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 393 · prototype

```
UE_API void UCubeGridTool::SetCornerSelection(bool CornerSelectedFlags[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-260475"></a>

## UCubeGridTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 396 · prototype

```
UE_API FInputRayHit UCubeGridTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259309)

Комментарий исходника

```
IClickDragBehaviorTarget
```

<a id="sym-260476"></a>

## UCubeGridTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 397 · prototype

```
UE_API void UCubeGridTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259310)

<a id="sym-260477"></a>

## UCubeGridTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 398 · prototype

```
UE_API void UCubeGridTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259311)

<a id="sym-260478"></a>

## UCubeGridTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 399 · prototype

```
UE_API void UCubeGridTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259312)

<a id="sym-260479"></a>

## UCubeGridTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 400 · prototype

```
UE_API void UCubeGridTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0260.md#sym-259313)

<a id="sym-260480"></a>

## UCubeGridTool::BeginHoverSequenceHitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 403 · prototype

```
UE_API FInputRayHit UCubeGridTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259317)

Комментарий исходника

```
IHoverBehaviorTarget
```

<a id="sym-260481"></a>

## UCubeGridTool::OnBeginHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 404 · prototype

```
UE_API void UCubeGridTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259319)

<a id="sym-260482"></a>

## UCubeGridTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 405 · prototype

```
UE_API bool UCubeGridTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259320)

<a id="sym-260483"></a>

## UCubeGridTool::OnEndHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 406 · prototype

```
UE_API void UCubeGridTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0260.md#sym-259322)

<a id="sym-260484"></a>

## UCubeGridTool::OnUpdateModifierState

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 407 · prototype

```
UE_API void UCubeGridTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0260.md#sym-259323)

<a id="sym-260485"></a>

## UCubeGridTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 410 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UCubeGridTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-260486"></a>

## UCubeGridTool::SupportsNestedCancelCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 413 · function

```
bool UCubeGridTool::SupportsNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 413–413

```
413 Возвращает true
```

<a id="sym-260487"></a>

## UCubeGridTool::CanCurrentlyNestedCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 414 · prototype

```
UE_API bool UCubeGridTool::CanCurrentlyNestedCancel()
```

[Разбор связанной реализации](symbols-0260.md#sym-259363)

<a id="sym-260488"></a>

## UCubeGridTool::ExecuteNestedCancelCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 415 · prototype

```
UE_API bool UCubeGridTool::ExecuteNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0260.md#sym-259364)

<a id="sym-260489"></a>

## UCubeGridTool::SupportsNestedAcceptCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 416 · function

```
bool UCubeGridTool::SupportsNestedAcceptCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 416–416

```
416 Возвращает true
```

<a id="sym-260490"></a>

## UCubeGridTool::CanCurrentlyNestedAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 417 · prototype

```
UE_API bool UCubeGridTool::CanCurrentlyNestedAccept()
```

[Разбор связанной реализации](symbols-0260.md#sym-259365)

<a id="sym-260491"></a>

## UCubeGridTool::ExecuteNestedAcceptCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 418 · prototype

```
UE_API bool UCubeGridTool::ExecuteNestedAcceptCommand()
```

[Разбор связанной реализации](symbols-0260.md#sym-259366)

<a id="sym-260492"></a>

## UCubeGridTool::SupportsWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 421 · function

```
bool UCubeGridTool::SupportsWorldSpaceFocusBox()
```

AST · строки 421–421

```
421 Возвращает bHaveSelection
```

<a id="sym-260493"></a>

## UCubeGridTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 422 · prototype

```
UE_API FBox UCubeGridTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0260.md#sym-259346)

<a id="sym-260494"></a>

## UCubeGridTool::SetInitialGridPivot

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 424 · function

```
void UCubeGridTool::SetInitialGridPivot(FVector3d PivotPos)
```

AST · строки 424–428

```
426 Записывает в InitialGridPivot значение PivotPos
427 Записывает в bHasInitialGridPivot значение true
```

<a id="sym-260495"></a>

## UCubeGridTool::CanApplyPreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 430 · prototype

```
UE_API bool UCubeGridTool::CanApplyPreview() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259347)

<a id="sym-260496"></a>

## UCubeGridTool::GetHitGridFace

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 485 · prototype

```
UE_API bool UCubeGridTool::GetHitGridFace(const FRay & WorldRay,UE::Geometry::FCubeGrid::FCubeFace & FaceOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-260497"></a>

## UCubeGridTool::UpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 486 · prototype

```
UE_API bool UCubeGridTool::UpdateHover(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0260.md#sym-259318)

<a id="sym-260498"></a>

## UCubeGridTool::UpdateHoverLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 487 · prototype

```
UE_API void UCubeGridTool::UpdateHoverLineSet(bool bHaveHover,const UE::Geometry::FAxisAlignedBox3d & HoveredBox)
```

[Разбор связанной реализации](symbols-0260.md#sym-259321)

<a id="sym-260499"></a>

## UCubeGridTool::UpdateSelectionLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 488 · prototype

```
UE_API void UCubeGridTool::UpdateSelectionLineSet()
```

[Разбор связанной реализации](symbols-0260.md#sym-259316)

<a id="sym-260500"></a>

## UCubeGridTool::UpdateGridLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 489 · prototype

```
UE_API void UCubeGridTool::UpdateGridLineSet()
```

[Разбор связанной реализации](symbols-0260.md#sym-259324)

<a id="sym-260501"></a>

## UCubeGridTool::UpdateCornerModeLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 490 · prototype

```
UE_API void UCubeGridTool::UpdateCornerModeLineSet()
```

[Разбор связанной реализации](symbols-0260.md#sym-259325)

<a id="sym-260502"></a>

## UCubeGridTool::ClearHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 491 · prototype

```
UE_API void UCubeGridTool::ClearHover()
```

[Разбор связанной реализации](symbols-0260.md#sym-259296)

<a id="sym-260503"></a>

## UCubeGridTool::SlideSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 502 · prototype

```
UE_API void UCubeGridTool::SlideSelection(int32 ExtrudeAmount,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0260.md#sym-259250)

<a id="sym-260504"></a>

## UCubeGridTool::ApplyFlipSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 512 · prototype

```
UE_API void UCubeGridTool::ApplyFlipSelection()
```

[Разбор связанной реализации](symbols-0260.md#sym-259326)

<a id="sym-260505"></a>

## UCubeGridTool::ApplySlide

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 513 · prototype

```
UE_API void UCubeGridTool::ApplySlide(int32 NumBlocks)
```

[Разбор связанной реализации](symbols-0260.md#sym-259327)

<a id="sym-260506"></a>

## UCubeGridTool::ApplyPushPull

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 514 · prototype

```
UE_API void UCubeGridTool::ApplyPushPull(int32 NumBlocks)
```

[Разбор связанной реализации](symbols-0260.md#sym-259328)

<a id="sym-260507"></a>

## UCubeGridTool::SetGridPowerClamped

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 517 · prototype

```
UE_API void UCubeGridTool::SetGridPowerClamped(int32 GridPower)
```

[Разбор связанной реализации](symbols-0260.md#sym-259329)

Комментарий исходника

```
Parameter is signed on purpose so we can give negatives for clamping.
```

<a id="sym-260508"></a>

## UCubeGridTool::InvalidatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 528 · prototype

```
UE_API void UCubeGridTool::InvalidatePreview(bool bUpdateCornerLineSet=true)
```

[Разбор связанной реализации](symbols-0260.md#sym-259248)

Комментарий исходника

```
@param bUpdateCornerLineSet This can be set to false when the invalidation
 is a result of a grid transform change (which is applied to the line set
 via the LineSets->SetTransform), or when the corner shape otherwise doesn't
 change. Usually it can be left to true.
```

<a id="sym-260509"></a>

## UCubeGridTool::ApplyPreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 530 · prototype

```
UE_API void UCubeGridTool::ApplyPreview()
```

[Разбор связанной реализации](symbols-0260.md#sym-259290)

<a id="sym-260510"></a>

## UCubeGridTool::UpdateOpMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 545 · prototype

```
UE_API void UCubeGridTool::UpdateOpMaterials()
```

[Разбор связанной реализации](symbols-0260.md#sym-259284)

<a id="sym-260511"></a>

## UCubeGridTool::ResetMultiStepConsistencyData

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 553 · prototype

```
UE_API void UCubeGridTool::ResetMultiStepConsistencyData()
```

[Разбор связанной реализации](symbols-0260.md#sym-259304)

<a id="sym-260512"></a>

## UCubeGridTool::UpdateComputeInputs

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 557 · prototype

```
UE_API void UCubeGridTool::UpdateComputeInputs()
```

[Разбор связанной реализации](symbols-0260.md#sym-259285)

<a id="sym-260513"></a>

## UCubeGridTool::ApplyAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 563 · prototype

```
UE_API void UCubeGridTool::ApplyAction(ECubeGridToolAction ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259333)

<a id="sym-260514"></a>

## UCubeGridTool::ClearViewportButtonCustomization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 564 · prototype

```
UE_API void UCubeGridTool::ClearViewportButtonCustomization()
```

[Разбор связанной реализации](symbols-0260.md#sym-259358)

<a id="sym-260515"></a>

## UCubeGridTool::GridGizmoMoved

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 572 · prototype

```
UE_API void UCubeGridTool::GridGizmoMoved(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0260.md#sym-259297)

<a id="sym-260516"></a>

## UCubeGridTool::UpdateGizmoVisibility

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 573 · prototype

```
UE_API void UCubeGridTool::UpdateGizmoVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0260.md#sym-259305)

<a id="sym-260517"></a>

## UCubeGridTool::UpdateGridGizmo

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 584 · prototype

```
UE_API void UCubeGridTool::UpdateGridGizmo(const FTransform & NewTransform,bool bSilentlyUpdate=false)
```

[Разбор связанной реализации](symbols-0260.md#sym-259306)

Комментарий исходника

```
Updates the gizmo controlling the cube grid transform. Only updates the cube grid itself if
bSilentlyUpdate is false.

@param bSilentlyUpdate If true, gizmo is just repositioned without triggering any callback
  or emitting an undo transaction. If false, emits transactions and triggers the GridGizmoMoved
  callback (which will trigger UpdateGridTransform).
```

<a id="sym-260518"></a>

## UCubeGridTool::UpdateGridTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 594 · prototype

```
UE_API void UCubeGridTool::UpdateGridTransform(const FTransform & NewTransform,bool bUpdateDetailPanel=true,bool bTriggerDetailPanelRebuild=true)
```

[Разбор связанной реализации](symbols-0260.md#sym-259307)

Комментарий исходника

```
Updates the cube grid.

@param bUpdateDetailPanel Not needed if updating from the detail panel, otherwise should be true.
@param bTriggerDetailPanelRebuild Should be false if updating from a drag to avoid the costly rebuild, 
but otherwise should be true to update the edit conditions and "revert to default" arrows. Not relevant
if bUpdateDetailPanel is false.
```

<a id="sym-260519"></a>

## UCubeGridTool::RayCastSelectionPlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 597 · prototype

```
UE_API FInputRayHit UCubeGridTool::RayCastSelectionPlane(const FRay3d & WorldRay,FVector3d & HitPointOut)
```

[Разбор связанной реализации](symbols-0260.md#sym-259299)

<a id="sym-260520"></a>

## UCubeGridTool::CanBeginMiddleClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 599 · prototype

```
UE_API FInputRayHit UCubeGridTool::CanBeginMiddleClickDrag(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259300)

<a id="sym-260521"></a>

## UCubeGridTool::OnMiddleClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 600 · prototype

```
UE_API void UCubeGridTool::OnMiddleClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259301)

<a id="sym-260522"></a>

## UCubeGridTool::OnCtrlMiddleClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 601 · prototype

```
UE_API void UCubeGridTool::OnCtrlMiddleClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259298)

<a id="sym-260523"></a>

## UCubeGridTool::PrepForSelectionChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 602 · prototype

```
UE_API void UCubeGridTool::PrepForSelectionChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259302)

<a id="sym-260524"></a>

## UCubeGridTool::EndSelectionChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 603 · prototype

```
UE_API void UCubeGridTool::EndSelectionChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259303)

<a id="sym-260525"></a>

## UCubeGridTool::UpdateCornerGeometrySet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 616 · prototype

```
UE_API void UCubeGridTool::UpdateCornerGeometrySet()
```

[Разбор связанной реализации](symbols-0260.md#sym-259351)

<a id="sym-260526"></a>

## UCubeGridTool::StartCornerMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 617 · prototype

```
UE_API void UCubeGridTool::StartCornerMode()
```

[Разбор связанной реализации](symbols-0260.md#sym-259348)

<a id="sym-260527"></a>

## UCubeGridTool::ApplyCornerMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 618 · prototype

```
UE_API void UCubeGridTool::ApplyCornerMode(bool bDontWaitForTick=false)
```

[Разбор связанной реализации](symbols-0260.md#sym-259352)

<a id="sym-260528"></a>

## UCubeGridTool::CancelCornerMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 619 · prototype

```
UE_API void UCubeGridTool::CancelCornerMode()
```

[Разбор связанной реализации](symbols-0260.md#sym-259353)

<a id="sym-260529"></a>

## UCubeGridTool::AttemptToSelectCorner

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 620 · prototype

```
UE_API void UCubeGridTool::AttemptToSelectCorner(const FRay3d & WorldRay)
```

[Разбор связанной реализации](symbols-0260.md#sym-259314)

<a id="sym-260530"></a>

## UCubeGridTool::OutputCurrentResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 625 · prototype

```
UE_API void UCubeGridTool::OutputCurrentResults(bool bSetSelection)
```

[Разбор связанной реализации](symbols-0260.md#sym-259287)

<a id="sym-260531"></a>

## UCubeGridTool::AcceptToolAndStartNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/CubeGridTool.h, строка 626 · prototype

```
UE_API void UCubeGridTool::AcceptToolAndStartNew()
```

[Разбор связанной реализации](symbols-0260.md#sym-259288)

<a id="sym-260532"></a>

## UDrawPolyPathToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 31 · prototype

```
UE_API bool UDrawPolyPathToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259369)

<a id="sym-260533"></a>

## UDrawPolyPathToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 33 · prototype

```
UE_API UInteractiveTool * UDrawPolyPathToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259370)

<a id="sym-260534"></a>

## UDrawPolyPathTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 170 · prototype

```
UE_API void UDrawPolyPathTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0260.md#sym-259371)

<a id="sym-260535"></a>

## UDrawPolyPathTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 172 · prototype

```
UE_API void UDrawPolyPathTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259372)

<a id="sym-260536"></a>

## UDrawPolyPathTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 173 · prototype

```
UE_API void UDrawPolyPathTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259379)

<a id="sym-260537"></a>

## UDrawPolyPathTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 175 · prototype

```
UE_API void UDrawPolyPathTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259380)

<a id="sym-260538"></a>

## UDrawPolyPathTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 176 · prototype

```
UE_API void UDrawPolyPathTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259388)

<a id="sym-260539"></a>

## UDrawPolyPathTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 177 · prototype

```
UE_API void UDrawPolyPathTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259389)

<a id="sym-260540"></a>

## UDrawPolyPathTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 179 · function

```
bool UDrawPolyPathTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–179

```
179 Возвращает false
```

<a id="sym-260541"></a>

## UDrawPolyPathTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 180 · function

```
bool UDrawPolyPathTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 180–180

```
180 Возвращает false
```

<a id="sym-260542"></a>

## UDrawPolyPathTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 181 · function

```
bool UDrawPolyPathTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–181

```
181 Возвращает false
```

<a id="sym-260543"></a>

## UDrawPolyPathTool::HitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 183 · prototype

```
UE_API bool UDrawPolyPathTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0260.md#sym-259381)

<a id="sym-260544"></a>

## UDrawPolyPathTool::IsHitByClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 186 · prototype

```
UE_API FInputRayHit UDrawPolyPathTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259384)

Комментарий исходника

```
IClickBehaviorTarget API
```

<a id="sym-260545"></a>

## UDrawPolyPathTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 187 · prototype

```
UE_API void UDrawPolyPathTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259385)

<a id="sym-260546"></a>

## UDrawPolyPathTool::BeginHoverSequenceHitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 190 · prototype

```
UE_API FInputRayHit UDrawPolyPathTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259386)

Комментарий исходника

```
IHoverBehaviorTarget API
```

<a id="sym-260547"></a>

## UDrawPolyPathTool::OnBeginHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 191 · function

```
void UDrawPolyPathTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-260548"></a>

## UDrawPolyPathTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 192 · prototype

```
UE_API bool UDrawPolyPathTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259387)

<a id="sym-260549"></a>

## UDrawPolyPathTool::OnEndHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 193 · function

```
void UDrawPolyPathTool::OnEndHover()
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-260550"></a>

## UDrawPolyPathTool::OnUpdateModifierState

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 196 · prototype

```
UE_API void UDrawPolyPathTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0260.md#sym-259382)

Комментарий исходника

```
IModifierToggleBehaviorTarget
```

<a id="sym-260551"></a>

## UDrawPolyPathTool::SetInitialDrawFrame

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 198 · function

```
void UDrawPolyPathTool::SetInitialDrawFrame(UE::Geometry::FFrame3d Frame)
```

Выполняет присваивание DrawPlaneWorld из Frame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в DrawPlaneWorld значение Frame
```

<a id="sym-260552"></a>

## UDrawPolyPathTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 204 · prototype

```
UE_API bool UDrawPolyPathTool::IsInputSelectionValidOnOutput()
```

[Разбор связанной реализации](symbols-0260.md#sym-259383)

Комментарий исходника

```
IInteractiveToolManageGeometrySelectionAPI - enables restoration of previous selection when applicable
```

<a id="sym-260553"></a>

## UDrawPolyPathTool::CanUpdateDrawPlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 243 · prototype

```
UE_API bool UDrawPolyPathTool::CanUpdateDrawPlane() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259392)

<a id="sym-260554"></a>

## UDrawPolyPathTool::InitializeNewSurfacePath

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 279 · prototype

```
UE_API void UDrawPolyPathTool::InitializeNewSurfacePath()
```

[Разбор связанной реализации](symbols-0260.md#sym-259390)

<a id="sym-260555"></a>

## UDrawPolyPathTool::UpdateSurfacePathPlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 280 · prototype

```
UE_API void UDrawPolyPathTool::UpdateSurfacePathPlane()
```

[Разбор связанной реализации](symbols-0260.md#sym-259393)

<a id="sym-260556"></a>

## UDrawPolyPathTool::OnCompleteSurfacePath

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 281 · prototype

```
UE_API void UDrawPolyPathTool::OnCompleteSurfacePath()
```

[Разбор связанной реализации](symbols-0260.md#sym-259394)

<a id="sym-260557"></a>

## UDrawPolyPathTool::BeginSettingWidth

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 283 · prototype

```
UE_API void UDrawPolyPathTool::BeginSettingWidth()
```

[Разбор связанной реализации](symbols-0260.md#sym-259395)

<a id="sym-260558"></a>

## UDrawPolyPathTool::OnCompleteWidth

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 284 · prototype

```
UE_API void UDrawPolyPathTool::OnCompleteWidth()
```

[Разбор связанной реализации](symbols-0260.md#sym-259396)

<a id="sym-260559"></a>

## UDrawPolyPathTool::BeginSettingRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 286 · prototype

```
UE_API void UDrawPolyPathTool::BeginSettingRadius()
```

[Разбор связанной реализации](symbols-0260.md#sym-259397)

<a id="sym-260560"></a>

## UDrawPolyPathTool::OnCompleteRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 287 · prototype

```
UE_API void UDrawPolyPathTool::OnCompleteRadius()
```

[Разбор связанной реализации](symbols-0260.md#sym-259398)

<a id="sym-260561"></a>

## UDrawPolyPathTool::BeginSettingHeight

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 289 · prototype

```
UE_API void UDrawPolyPathTool::BeginSettingHeight()
```

[Разбор связанной реализации](symbols-0260.md#sym-259402)

<a id="sym-260562"></a>

## UDrawPolyPathTool::BeginInteractiveExtrudeHeight

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 290 · prototype

```
UE_API void UDrawPolyPathTool::BeginInteractiveExtrudeHeight()
```

[Разбор связанной реализации](symbols-0260.md#sym-259403)

<a id="sym-260563"></a>

## UDrawPolyPathTool::BeginConstantExtrudeHeight

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 291 · prototype

```
UE_API void UDrawPolyPathTool::BeginConstantExtrudeHeight()
```

[Разбор связанной реализации](symbols-0260.md#sym-259406)

<a id="sym-260564"></a>

## UDrawPolyPathTool::UpdateExtrudePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 292 · prototype

```
UE_API void UDrawPolyPathTool::UpdateExtrudePreview()
```

[Разбор связанной реализации](symbols-0260.md#sym-259407)

<a id="sym-260565"></a>

## UDrawPolyPathTool::OnCompleteExtrudeHeight

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 293 · prototype

```
UE_API void UDrawPolyPathTool::OnCompleteExtrudeHeight()
```

[Разбор связанной реализации](symbols-0260.md#sym-259399)

<a id="sym-260566"></a>

## UDrawPolyPathTool::UpdatePathPreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 295 · prototype

```
UE_API void UDrawPolyPathTool::UpdatePathPreview()
```

[Разбор связанной реализации](symbols-0260.md#sym-259400)

<a id="sym-260567"></a>

## UDrawPolyPathTool::InitializePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 296 · prototype

```
UE_API void UDrawPolyPathTool::InitializePreviewMesh()
```

[Разбор связанной реализации](symbols-0260.md#sym-259409)

<a id="sym-260568"></a>

## UDrawPolyPathTool::ClearPreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 297 · prototype

```
UE_API void UDrawPolyPathTool::ClearPreview()
```

[Разбор связанной реализации](symbols-0260.md#sym-259410)

<a id="sym-260569"></a>

## UDrawPolyPathTool::GeneratePathMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 299 · prototype

```
UE_API FVector3d UDrawPolyPathTool::GeneratePathMesh(UE::Geometry::FDynamicMesh3 & Mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-260570"></a>

## UDrawPolyPathTool::GenerateExtrudeMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 300 · prototype

```
UE_API void UDrawPolyPathTool::GenerateExtrudeMesh(UE::Geometry::FDynamicMesh3 & PathMesh)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1052](symbols-0260.md#sym-259414)

<a id="sym-260571"></a>

## UDrawPolyPathTool::EmitNewObject

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 301 · prototype

```
UE_API void UDrawPolyPathTool::EmitNewObject()
```

[Разбор связанной реализации](symbols-0260.md#sym-259414)

<a id="sym-260572"></a>

## UDrawPolyPathTool::ShowStartupMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 304 · prototype

```
UE_API void UDrawPolyPathTool::ShowStartupMessage()
```

[Разбор связанной реализации](symbols-0260.md#sym-259415)

Комментарий исходника

```
user feedback messages
```

<a id="sym-260573"></a>

## UDrawPolyPathTool::ShowExtrudeMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 305 · prototype

```
UE_API void UDrawPolyPathTool::ShowExtrudeMessage()
```

[Разбор связанной реализации](symbols-0260.md#sym-259416)

<a id="sym-260574"></a>

## UDrawPolyPathTool::ShowOffsetMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 306 · prototype

```
UE_API void UDrawPolyPathTool::ShowOffsetMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-260575"></a>

## UDrawPolyPathTool::UndoCurrentOperation

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 310 · prototype

```
UE_API void UDrawPolyPathTool::UndoCurrentOperation(EState DestinationState)
```

[Разбор связанной реализации](symbols-0260.md#sym-259417)

<a id="sym-260576"></a>

## UDrawPolyPathTool::CheckInCurve

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 311 · function

```
bool UDrawPolyPathTool::CheckInCurve(int32 Timestamp) const
```

Результат определяет оператор == для левого операнда CurrentCurveTimestamp и правого операнда Timestamp.

AST · строки 311–311

```
311 Возвращает CurrentCurveTimestamp == Timestamp
```

<a id="sym-260577"></a>

## FDrawPolyPathStateChange::FDrawPolyPathStateChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 327 · function

```
FDrawPolyPathStateChange::FDrawPolyPathStateChange(int32 CurveTimestampIn,UDrawPolyPathTool::EState PreviousStateIn)
```

AST · строки 327–331

```
328 Инициализирует — : CurveTimestamp(CurveTimestampIn) , PreviousState(PreviousStateIn)
330 Пустое тело функции.
```

<a id="sym-260578"></a>

## FDrawPolyPathStateChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 332 · function

```
void FDrawPolyPathStateChange::Apply(UObject * Object)
```

AST · строки 332–332

```
332 Пустое тело функции.
```

<a id="sym-260579"></a>

## FDrawPolyPathStateChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 333 · prototype

```
UE_API void FDrawPolyPathStateChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0260.md#sym-259418)

<a id="sym-260580"></a>

## FDrawPolyPathStateChange::HasExpired

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 334 · prototype

```
UE_API bool FDrawPolyPathStateChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259419)

<a id="sym-260581"></a>

## FDrawPolyPathStateChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/DrawPolyPathTool.h, строка 335 · prototype

```
UE_API FString FDrawPolyPathStateChange::ToString() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259420)

<a id="sym-260582"></a>

## UEditNormalsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 35 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UEditNormalsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259421)

<a id="sym-260583"></a>

## UEditNormalsToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 36 · prototype

```
UE_API void UEditNormalsToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259422)

<a id="sym-260584"></a>

## UEditNormalsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 37 · prototype

```
UE_API bool UEditNormalsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259423)

<a id="sym-260585"></a>

## UEditNormalsToolProperties::UEditNormalsToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 53 · prototype

```
UE_API UEditNormalsToolProperties::UEditNormalsToolProperties()
```

[Разбор связанной реализации](symbols-0260.md#sym-259425)

<a id="sym-260586"></a>

## UEditNormalsToolProperties::WillTopologyChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 55 · function

```
bool UEditNormalsToolProperties::WillTopologyChange()
```

AST · строки 55–58

```
57 Возвращает bFixInconsistentNormals || bInvertNormals || SplitNormalMethod != ESplitNormalMethod::UseExistingTopology
```

<a id="sym-260587"></a>

## UEditNormalsOperatorFactory::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 114 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UEditNormalsOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-260588"></a>

## UEditNormalsTool::UEditNormalsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 135 · prototype

```
UE_API UEditNormalsTool::UEditNormalsTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259426)

<a id="sym-260589"></a>

## UEditNormalsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 137 · prototype

```
UE_API void UEditNormalsTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259427)

<a id="sym-260590"></a>

## UEditNormalsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 138 · prototype

```
UE_API void UEditNormalsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259432)

<a id="sym-260591"></a>

## UEditNormalsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 140 · prototype

```
UE_API void UEditNormalsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259434)

<a id="sym-260592"></a>

## UEditNormalsTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 142 · function

```
bool UEditNormalsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-260593"></a>

## UEditNormalsTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 143 · prototype

```
UE_API bool UEditNormalsTool::HasAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259437)

<a id="sym-260594"></a>

## UEditNormalsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 144 · prototype

```
UE_API bool UEditNormalsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259438)

<a id="sym-260595"></a>

## UEditNormalsTool::PostEditChangeProperty

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 147 · prototype

```
UE_API void UEditNormalsTool::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0260.md#sym-259435)

<a id="sym-260596"></a>

## UEditNormalsTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 150 · prototype

```
UE_API void UEditNormalsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259436)

<a id="sym-260597"></a>

## UEditNormalsTool::SetGeometrySelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 153 · prototype

```
UE_API void UEditNormalsTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn)
```

[Разбор связанной реализации](symbols-0260.md#sym-259430)

Комментарий исходника

```
input selection support
```

<a id="sym-260598"></a>

## UEditNormalsTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 156 · function

```
bool UEditNormalsTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 156–159

```
158 Возвращает true
```

<a id="sym-260599"></a>

## UEditNormalsTool::UpdateNumPreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 178 · prototype

```
UE_API void UEditNormalsTool::UpdateNumPreviews()
```

[Разбор связанной реализации](symbols-0260.md#sym-259431)

<a id="sym-260600"></a>

## UEditNormalsTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 180 · prototype

```
UE_API void UEditNormalsTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

[Разбор связанной реализации](symbols-0260.md#sym-259441)

<a id="sym-260601"></a>

## UEditNormalsTool::OnSelectedGroupLayerChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 184 · prototype

```
UE_API void UEditNormalsTool::OnSelectedGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0260.md#sym-259439)

<a id="sym-260602"></a>

## UEditNormalsTool::UpdateActiveGroupLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditNormalsTool.h, строка 185 · prototype

```
UE_API void UEditNormalsTool::UpdateActiveGroupLayer()
```

[Разбор связанной реализации](symbols-0260.md#sym-259440)

<a id="sym-260603"></a>

## UEditPivotToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 31 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UEditPivotToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259442)

<a id="sym-260604"></a>

## UEditPivotToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 32 · prototype

```
UE_API void UEditPivotToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259443)

<a id="sym-260605"></a>

## UEditPivotToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 35 · prototype

```
UE_API const FToolTargetTypeRequirements & UEditPivotToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259444)

<a id="sym-260606"></a>

## UEditPivotToolActionPropertySet::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 123 · function

```
void UEditPivotToolActionPropertySet::Initialize(UEditPivotTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-260607"></a>

## UEditPivotToolActionPropertySet::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 124 · prototype

```
UE_API void UEditPivotToolActionPropertySet::PostAction(EEditPivotToolActions Action)
```

[Разбор связанной реализации](symbols-0260.md#sym-259445)

<a id="sym-260608"></a>

## UEditPivotToolActionPropertySet::Center

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 131 · function

```
void UEditPivotToolActionPropertySet::Center()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::Center. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает PostAction(EEditPivotToolActions::Center)
```

<a id="sym-260609"></a>

## UEditPivotToolActionPropertySet::Bottom

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 134 · function

```
void UEditPivotToolActionPropertySet::Bottom()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::Bottom . Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает PostAction(EEditPivotToolActions::Bottom )
```

<a id="sym-260610"></a>

## UEditPivotToolActionPropertySet::Top

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 137 · function

```
void UEditPivotToolActionPropertySet::Top()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::Top. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает PostAction(EEditPivotToolActions::Top)
```

<a id="sym-260611"></a>

## UEditPivotToolActionPropertySet::Left

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 140 · function

```
void UEditPivotToolActionPropertySet::Left()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::Left. Сам вызов записан как отдельная инструкция.

AST · строки 140–140

```
140 Вызывает PostAction(EEditPivotToolActions::Left)
```

<a id="sym-260612"></a>

## UEditPivotToolActionPropertySet::Right

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 143 · function

```
void UEditPivotToolActionPropertySet::Right()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::Right. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает PostAction(EEditPivotToolActions::Right)
```

<a id="sym-260613"></a>

## UEditPivotToolActionPropertySet::Front

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 146 · function

```
void UEditPivotToolActionPropertySet::Front()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::Front. Сам вызов записан как отдельная инструкция.

AST · строки 146–146

```
146 Вызывает PostAction(EEditPivotToolActions::Front)
```

<a id="sym-260614"></a>

## UEditPivotToolActionPropertySet::Back

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 149 · function

```
void UEditPivotToolActionPropertySet::Back()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::Back. Сам вызов записан как отдельная инструкция.

AST · строки 149–149

```
149 Вызывает PostAction(EEditPivotToolActions::Back)
```

<a id="sym-260615"></a>

## UEditPivotToolActionPropertySet::WorldOrigin

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 152 · function

```
void UEditPivotToolActionPropertySet::WorldOrigin()
```

Передаёт управление PostAction с аргументами EEditPivotToolActions::WorldOrigin. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает PostAction(EEditPivotToolActions::WorldOrigin)
```

<a id="sym-260616"></a>

## UEditPivotTool::UEditPivotTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 166 · prototype

```
UE_API UEditPivotTool::UEditPivotTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259446)

<a id="sym-260617"></a>

## UEditPivotTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 168 · prototype

```
UE_API void UEditPivotTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259458)

<a id="sym-260618"></a>

## UEditPivotTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 170 · prototype

```
UE_API void UEditPivotTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259447)

<a id="sym-260619"></a>

## UEditPivotTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 171 · prototype

```
UE_API void UEditPivotTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259448)

<a id="sym-260620"></a>

## UEditPivotTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 173 · prototype

```
UE_API void UEditPivotTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259454)

<a id="sym-260621"></a>

## UEditPivotTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 174 · prototype

```
UE_API void UEditPivotTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259455)

<a id="sym-260622"></a>

## UEditPivotTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 176 · function

```
bool UEditPivotTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–176

```
176 Возвращает true
```

<a id="sym-260623"></a>

## UEditPivotTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 177 · function

```
bool UEditPivotTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–177

```
177 Возвращает true
```

<a id="sym-260624"></a>

## UEditPivotTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 179 · prototype

```
UE_API void UEditPivotTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259456)

<a id="sym-260625"></a>

## UEditPivotTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 183 · prototype

```
UE_API FInputRayHit UEditPivotTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259464)

Комментарий исходника

```
ICLickDragBehaviorTarget interface
```

<a id="sym-260626"></a>

## UEditPivotTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 184 · prototype

```
UE_API void UEditPivotTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259465)

<a id="sym-260627"></a>

## UEditPivotTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 185 · prototype

```
UE_API void UEditPivotTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259466)

<a id="sym-260628"></a>

## UEditPivotTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 186 · prototype

```
UE_API void UEditPivotTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259467)

<a id="sym-260629"></a>

## UEditPivotTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 187 · prototype

```
UE_API void UEditPivotTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0260.md#sym-259468)

<a id="sym-260630"></a>

## UEditPivotTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 190 · function

```
bool UEditPivotTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–193

```
192 Возвращает true
```

<a id="sym-260631"></a>

## UEditPivotTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 202 · prototype

```
UE_API void UEditPivotTool::RequestAction(EEditPivotToolActions ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259453)

<a id="sym-260632"></a>

## UEditPivotTool::SetInitialPivot

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 204 · function

```
void UEditPivotTool::SetInitialPivot(FTransform3d InInitialPivot)
```

AST · строки 204–208

```
206 Записывает в bHasCustomInitialPivot значение true
207 Записывает в InitialPivot значение InInitialPivot
```

<a id="sym-260633"></a>

## UEditPivotTool::Precompute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 219 · prototype

```
UE_API void UEditPivotTool::Precompute()
```

[Разбор связанной реализации](symbols-0260.md#sym-259450)

<a id="sym-260634"></a>

## UEditPivotTool::UpdateSetPivotModes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 227 · prototype

```
UE_API void UEditPivotTool::UpdateSetPivotModes(bool bEnableSetPivot)
```

[Разбор связанной реализации](symbols-0260.md#sym-259457)

<a id="sym-260635"></a>

## UEditPivotTool::SetActiveGizmos_Single

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 228 · prototype

```
UE_API void UEditPivotTool::SetActiveGizmos_Single(bool bLocalRotations)
```

[Разбор связанной реализации](symbols-0260.md#sym-259462)

<a id="sym-260636"></a>

## UEditPivotTool::ResetActiveGizmos

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 229 · prototype

```
UE_API void UEditPivotTool::ResetActiveGizmos()
```

[Разбор связанной реализации](symbols-0260.md#sym-259463)

<a id="sym-260637"></a>

## UEditPivotTool::ApplyAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 234 · prototype

```
UE_API void UEditPivotTool::ApplyAction(EEditPivotToolActions ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259459)

<a id="sym-260638"></a>

## UEditPivotTool::SetPivotToBoxPoint

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 235 · prototype

```
UE_API void UEditPivotTool::SetPivotToBoxPoint(EEditPivotToolActions ActionPoint)
```

[Разбор связанной реализации](symbols-0260.md#sym-259460)

<a id="sym-260639"></a>

## UEditPivotTool::SetPivotToWorldOrigin

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 236 · prototype

```
UE_API void UEditPivotTool::SetPivotToWorldOrigin()
```

[Разбор связанной реализации](symbols-0260.md#sym-259461)

<a id="sym-260640"></a>

## UEditPivotTool::UpdateAssets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditPivotTool.h, строка 238 · prototype

```
UE_API void UEditPivotTool::UpdateAssets(const UE::Geometry::FFrame3d & NewPivotWorldFrame)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 178](symbols-0260.md#sym-259448)

<a id="sym-260641"></a>

## UEditUVIslandsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 33 · prototype

```
UE_API UMeshSurfacePointTool * UEditUVIslandsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259471)

<a id="sym-260642"></a>

## UEditUVIslandsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 34 · prototype

```
UE_API bool UEditUVIslandsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259472)

<a id="sym-260643"></a>

## FUVGroupTopology::FUVGroupTopology

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 46 · function

```
FUVGroupTopology::FUVGroupTopology()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-260644"></a>

## FUVGroupTopology::FUVGroupTopology

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 47 · prototype

```
UE_API FUVGroupTopology::FUVGroupTopology(const UE::Geometry::FDynamicMesh3 * Mesh,uint32 UVLayerIndex,bool bAutoBuild=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-260645"></a>

## FUVGroupTopology::CalculateIslandGroups

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 49 · prototype

```
UE_API void FUVGroupTopology::CalculateIslandGroups()
```

[Разбор связанной реализации](symbols-0260.md#sym-259499)

<a id="sym-260646"></a>

## FUVGroupTopology::GetGroupID

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 51 · function

```
int FUVGroupTopology::GetGroupID(int32 TriangleID) const
```

Возвращает результат индексирования TriIslandGroups значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа TriIslandGroups.

AST · строки 51–54

```
53 Возвращает TriIslandGroups[TriangleID]
```

<a id="sym-260647"></a>

## FUVGroupTopology::GetIslandFrame

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 56 · prototype

```
UE_API UE::Geometry::FFrame3d FUVGroupTopology::GetIslandFrame(int32 GroupID,UE::Geometry::FDynamicMeshAABBTree3 & AABBTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-260648"></a>

## UEditUVIslandsTool::UEditUVIslandsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 69 · prototype

```
UE_API UEditUVIslandsTool::UEditUVIslandsTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259474)

<a id="sym-260649"></a>

## UEditUVIslandsTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 71 · prototype

```
UE_API void UEditUVIslandsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259480)

<a id="sym-260650"></a>

## UEditUVIslandsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 73 · prototype

```
UE_API void UEditUVIslandsTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259475)

<a id="sym-260651"></a>

## UEditUVIslandsTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 74 · prototype

```
UE_API void UEditUVIslandsTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259478)

<a id="sym-260652"></a>

## UEditUVIslandsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 76 · prototype

```
UE_API void UEditUVIslandsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259497)

<a id="sym-260653"></a>

## UEditUVIslandsTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 77 · prototype

```
UE_API void UEditUVIslandsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259505)

<a id="sym-260654"></a>

## UEditUVIslandsTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 79 · function

```
bool UEditUVIslandsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-260655"></a>

## UEditUVIslandsTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 80 · function

```
bool UEditUVIslandsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-260656"></a>

## UEditUVIslandsTool::HitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 83 · prototype

```
UE_API bool UEditUVIslandsTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0260.md#sym-259484)

Комментарий исходника

```
UMeshSurfacePointTool API
```

<a id="sym-260657"></a>

## UEditUVIslandsTool::OnBeginDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 84 · prototype

```
UE_API void UEditUVIslandsTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0260.md#sym-259486)

<a id="sym-260658"></a>

## UEditUVIslandsTool::OnUpdateDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 85 · prototype

```
UE_API void UEditUVIslandsTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0260.md#sym-259487)

<a id="sym-260659"></a>

## UEditUVIslandsTool::OnEndDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 86 · prototype

```
UE_API void UEditUVIslandsTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0260.md#sym-259488)

<a id="sym-260660"></a>

## UEditUVIslandsTool::OnCancelDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 87 · prototype

```
UE_API void UEditUVIslandsTool::OnCancelDrag()
```

[Разбор связанной реализации](symbols-0260.md#sym-259489)

<a id="sym-260661"></a>

## UEditUVIslandsTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 88 · prototype

```
UE_API bool UEditUVIslandsTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259493)

<a id="sym-260662"></a>

## UEditUVIslandsTool::OnEndHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 89 · prototype

```
UE_API void UEditUVIslandsTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0260.md#sym-259494)

<a id="sym-260663"></a>

## UEditUVIslandsTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 92 · prototype

```
UE_API FInputRayHit UEditUVIslandsTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259485)

Комментарий исходника

```
IClickDragBehaviorTarget API
```

<a id="sym-260664"></a>

## UEditUVIslandsTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 95 · function

```
bool UEditUVIslandsTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-260665"></a>

## UEditUVIslandsTool::OnSelectionModifiedEvent

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 119 · prototype

```
UE_API void UEditUVIslandsTool::OnSelectionModifiedEvent()
```

[Разбор связанной реализации](symbols-0260.md#sym-259483)

<a id="sym-260666"></a>

## UEditUVIslandsTool::OnGizmoTransformBegin

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 127 · prototype

```
UE_API void UEditUVIslandsTool::OnGizmoTransformBegin(UTransformProxy * TransformProxy)
```

[Разбор связанной реализации](symbols-0260.md#sym-259490)

<a id="sym-260667"></a>

## UEditUVIslandsTool::OnGizmoTransformUpdate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 128 · prototype

```
UE_API void UEditUVIslandsTool::OnGizmoTransformUpdate(UTransformProxy * TransformProxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0260.md#sym-259491)

<a id="sym-260668"></a>

## UEditUVIslandsTool::OnGizmoTransformEnd

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 129 · prototype

```
UE_API void UEditUVIslandsTool::OnGizmoTransformEnd(UTransformProxy * TransformProxy)
```

[Разбор связанной реализации](symbols-0260.md#sym-259492)

<a id="sym-260669"></a>

## UEditUVIslandsTool::OnDynamicMeshComponentChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 132 · prototype

```
UE_API void UEditUVIslandsTool::OnDynamicMeshComponentChanged()
```

[Разбор связанной реализации](symbols-0260.md#sym-259509)

Комментарий исходника

```
realtime visualization
```

<a id="sym-260670"></a>

## UEditUVIslandsTool::ComputeUpdate_Gizmo

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 145 · prototype

```
UE_API void UEditUVIslandsTool::ComputeUpdate_Gizmo()
```

[Разбор связанной реализации](symbols-0260.md#sym-259496)

<a id="sym-260671"></a>

## UEditUVIslandsTool::PrecomputeTopology

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 148 · prototype

```
UE_API void UEditUVIslandsTool::PrecomputeTopology()
```

[Разбор связанной реализации](symbols-0260.md#sym-259503)

<a id="sym-260672"></a>

## UEditUVIslandsTool::GetSpatial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 151 · prototype

```
UE_API FDynamicMeshAABBTree3 & UEditUVIslandsTool::GetSpatial()
```

[Разбор связанной реализации](symbols-0260.md#sym-259482)

<a id="sym-260673"></a>

## UEditUVIslandsTool::UpdateUVTransformFromSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 168 · prototype

```
UE_API void UEditUVIslandsTool::UpdateUVTransformFromSelection(const FGroupTopologySelection & Selection)
```

[Разбор связанной реализации](symbols-0260.md#sym-259495)

<a id="sym-260674"></a>

## UEditUVIslandsTool::BeginChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 171 · prototype

```
UE_API void UEditUVIslandsTool::BeginChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259507)

<a id="sym-260675"></a>

## UEditUVIslandsTool::EndChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 172 · prototype

```
UE_API void UEditUVIslandsTool::EndChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259508)

<a id="sym-260676"></a>

## UEditUVIslandsTool::UpdateChangeFromROI

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 173 · prototype

```
UE_API void UEditUVIslandsTool::UpdateChangeFromROI(bool bFinal)
```

[Разбор связанной реализации](symbols-0260.md#sym-259506)

<a id="sym-260677"></a>

## UEditUVIslandsTool::OnMaterialSettingsChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/EditUVIslandsTool.h, строка 175 · prototype

```
UE_API void UEditUVIslandsTool::OnMaterialSettingsChanged()
```

[Разбор связанной реализации](symbols-0260.md#sym-259481)

<a id="sym-260678"></a>

## UExtractSplineTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 67 · prototype

```
UE_API void UExtractSplineTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259512)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-260679"></a>

## UExtractSplineTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 68 · prototype

```
UE_API void UExtractSplineTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259518)

<a id="sym-260680"></a>

## UExtractSplineTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 69 · prototype

```
UE_API void UExtractSplineTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259519)

<a id="sym-260681"></a>

## UExtractSplineTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 70 · function

```
bool UExtractSplineTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-260682"></a>

## UExtractSplineTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 71 · function

```
bool UExtractSplineTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-260683"></a>

## UExtractSplineTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 72 · prototype

```
UE_API bool UExtractSplineTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259520)

<a id="sym-260684"></a>

## UExtractSplineTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 73 · prototype

```
UE_API void UExtractSplineTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259521)

<a id="sym-260685"></a>

## UExtractSplineTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 74 · prototype

```
UE_API void UExtractSplineTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259522)

<a id="sym-260686"></a>

## UExtractSplineTool::GetSpatial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 89 · prototype

```
UE_API UE::Geometry::FDynamicMeshAABBTree3 & UExtractSplineTool::GetSpatial()
```

[Разбор связанной реализации](symbols-0260.md#sym-259535)

<a id="sym-260687"></a>

## UExtractSplineTool::SetupPreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 110 · prototype

```
UE_API void UExtractSplineTool::SetupPreviews()
```

[Разбор связанной реализации](symbols-0260.md#sym-259524)

<a id="sym-260688"></a>

## UExtractSplineTool::InvalidatePreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 111 · prototype

```
UE_API void UExtractSplineTool::InvalidatePreviews()
```

[Разбор связанной реализации](symbols-0260.md#sym-259526)

<a id="sym-260689"></a>

## UExtractSplineTool::UpdateVisibility

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 112 · prototype

```
UE_API void UExtractSplineTool::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0260.md#sym-259528)

<a id="sym-260690"></a>

## UExtractSplineTool::GetCutPlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 113 · prototype

```
UE_API void UExtractSplineTool::GetCutPlane(FVector & Origin,FVector & Normal)
```

[Разбор связанной реализации](symbols-0260.md#sym-259527)

<a id="sym-260691"></a>

## UExtractSplineTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 114 · prototype

```
UE_API void UExtractSplineTool::GenerateAsset()
```

[Разбор связанной реализации](symbols-0260.md#sym-259529)

<a id="sym-260692"></a>

## UExtractSplineTool::RegeneratePreviewSplines

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 115 · prototype

```
UE_API void UExtractSplineTool::RegeneratePreviewSplines()
```

[Разбор связанной реализации](symbols-0260.md#sym-259533)

<a id="sym-260693"></a>

## UExtractSplineTool::GatherSplineDataFromMeshBoundaries

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 116 · prototype

```
UE_API void UExtractSplineTool::GatherSplineDataFromMeshBoundaries()
```

[Разбор связанной реализации](symbols-0260.md#sym-259534)

<a id="sym-260694"></a>

## UExtractSplineTool::GatherSplineDataFromPolygroupSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 117 · prototype

```
UE_API void UExtractSplineTool::GatherSplineDataFromPolygroupSelection()
```

[Разбор связанной реализации](symbols-0260.md#sym-259536)

<a id="sym-260695"></a>

## UExtractSplineTool::SetInteractionMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 118 · prototype

```
UE_API void UExtractSplineTool::SetInteractionMode()
```

[Разбор связанной реализации](symbols-0260.md#sym-259523)

<a id="sym-260696"></a>

## UExtractSplineToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/ExtractSplineTool.h, строка 128 · prototype

```
UE_API UExtractSplineTool * UExtractSplineToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259511)

<a id="sym-260697"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 17 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-260698"></a>

## UMeshBoundaryToolBase::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 33 · function

```
bool UMeshBoundaryToolBase::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-260699"></a>

## UMeshBoundaryToolBase::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 34 · function

```
bool UMeshBoundaryToolBase::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-260700"></a>

## UMeshBoundaryToolBase::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 37 · prototype

```
UE_API void UMeshBoundaryToolBase::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259540)

<a id="sym-260701"></a>

## UMeshBoundaryToolBase::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 38 · prototype

```
UE_API void UMeshBoundaryToolBase::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259542)

<a id="sym-260702"></a>

## UMeshBoundaryToolBase::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 40 · prototype

```
UE_API void UMeshBoundaryToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259543)

<a id="sym-260703"></a>

## UMeshBoundaryToolBase::FBasicTopology::FBasicTopology

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 58 · function

```
UMeshBoundaryToolBase::FBasicTopology::FBasicTopology(const FDynamicMesh3 * Mesh,bool bAutoBuild)
```

AST · строки 58–68

```
58 Инициализирует — : FGroupTopology(Mesh, false)
61 Если (bAutoBuild)
66   Вызывает RebuildTopology()
```

<a id="sym-260704"></a>

## UMeshBoundaryToolBase::FBasicTopology::GetGroupID

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 70 · function

```
int UMeshBoundaryToolBase::FBasicTopology::GetGroupID(int TriangleID) const
```

AST · строки 70–73

```
72 Возвращает Mesh->IsTriangle(TriangleID) ? 1 : 0
```

<a id="sym-260705"></a>

## UMeshBoundaryToolBase::OnSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshBoundaryToolBase.h, строка 78 · function

```
void UMeshBoundaryToolBase::OnSelectionChanged()
```

Границы Ctags · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-260706"></a>

## UMeshInspectorToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 36 · prototype

```
UE_API USingleSelectionMeshEditingTool * UMeshInspectorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259551)

<a id="sym-260707"></a>

## UMeshInspectorToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 39 · prototype

```
UE_API const FToolTargetTypeRequirements & UMeshInspectorToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259550)

<a id="sym-260708"></a>

## UMeshInspectorMaterialProperties::GetUVChannelNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 181 · prototype

```
UE_API const TArray<FString> & UMeshInspectorMaterialProperties::GetUVChannelNamesFunc() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259545)

<a id="sym-260709"></a>

## UMeshInspectorMaterialProperties::RestoreProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 211 · prototype

```
UE_API void UMeshInspectorMaterialProperties::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier=TEXT (""))
```

[Разбор связанной реализации](symbols-0260.md#sym-259546)

Комментарий исходника

```
Needs custom restore in order to call setup
```

<a id="sym-260710"></a>

## UMeshInspectorMaterialProperties::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 213 · prototype

```
UE_API void UMeshInspectorMaterialProperties::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259547)

<a id="sym-260711"></a>

## UMeshInspectorMaterialProperties::UpdateMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 215 · prototype

```
UE_API void UMeshInspectorMaterialProperties::UpdateMaterials()
```

[Разбор связанной реализации](symbols-0260.md#sym-259548)

<a id="sym-260712"></a>

## UMeshInspectorMaterialProperties::GetActiveOverrideMaterial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 216 · prototype

```
UE_API UMaterialInterface * UMeshInspectorMaterialProperties::GetActiveOverrideMaterial() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259549)

<a id="sym-260713"></a>

## UMeshInspectorMaterialProperties::UpdateUVChannels

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 218 · prototype

```
UE_API void UMeshInspectorMaterialProperties::UpdateUVChannels(int32 UVChannelIndex,const TArray<FString> & UVChannelNames,bool bUpdateSelection=true)
```

[Разбор связанной реализации](symbols-0260.md#sym-259544)

<a id="sym-260714"></a>

## UMeshInspectorTool::UMeshInspectorTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 237 · prototype

```
UE_API UMeshInspectorTool::UMeshInspectorTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259552)

<a id="sym-260715"></a>

## UMeshInspectorTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 239 · prototype

```
UE_API void UMeshInspectorTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259571)

<a id="sym-260716"></a>

## UMeshInspectorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 241 · prototype

```
UE_API void UMeshInspectorTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259553)

<a id="sym-260717"></a>

## UMeshInspectorTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 242 · prototype

```
UE_API void UMeshInspectorTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259556)

<a id="sym-260718"></a>

## UMeshInspectorTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 244 · prototype

```
UE_API void UMeshInspectorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259558)

<a id="sym-260719"></a>

## UMeshInspectorTool::DrawHUD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 245 · prototype

```
UE_API void UMeshInspectorTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259559)

<a id="sym-260720"></a>

## UMeshInspectorTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 247 · function

```
bool UMeshInspectorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 247–247

```
247 Возвращает false
```

<a id="sym-260721"></a>

## UMeshInspectorTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 248 · prototype

```
UE_API bool UMeshInspectorTool::HasAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259569)

<a id="sym-260722"></a>

## UMeshInspectorTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 249 · prototype

```
UE_API bool UMeshInspectorTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259570)

<a id="sym-260723"></a>

## UMeshInspectorTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 251 · prototype

```
UE_API void UMeshInspectorTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259566)

<a id="sym-260724"></a>

## UMeshInspectorTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 254 · function

```
bool UMeshInspectorTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 254–257

```
256 Возвращает true
```

<a id="sym-260725"></a>

## UMeshInspectorTool::IncreaseLineWidthAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 261 · prototype

```
UE_API void UMeshInspectorTool::IncreaseLineWidthAction()
```

[Разбор связанной реализации](symbols-0260.md#sym-259574)

<a id="sym-260726"></a>

## UMeshInspectorTool::DecreaseLineWidthAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 262 · prototype

```
UE_API void UMeshInspectorTool::DecreaseLineWidthAction()
```

[Разбор связанной реализации](symbols-0260.md#sym-259575)

<a id="sym-260727"></a>

## UMeshInspectorTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 296 · prototype

```
UE_API void UMeshInspectorTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0260.md#sym-259567)

<a id="sym-260728"></a>

## UMeshInspectorTool::Precompute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 297 · prototype

```
UE_API void UMeshInspectorTool::Precompute()
```

[Разбор связанной реализации](symbols-0260.md#sym-259557)

<a id="sym-260729"></a>

## UMeshInspectorTool::GetSpatial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 303 · prototype

```
UE_API UE::Geometry::FDynamicMeshAABBTree3 * UMeshInspectorTool::GetSpatial()
```

[Разбор связанной реализации](symbols-0260.md#sym-259555)

<a id="sym-260730"></a>

## UMeshInspectorTool::OnSelectedGroupLayerChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 306 · prototype

```
UE_API void UMeshInspectorTool::OnSelectedGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0260.md#sym-259576)

<a id="sym-260731"></a>

## UMeshInspectorTool::UpdateActiveGroupLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshInspectorTool.h, строка 307 · prototype

```
UE_API void UMeshInspectorTool::UpdateActiveGroupLayer()
```

[Разбор связанной реализации](symbols-0260.md#sym-259577)

<a id="sym-260732"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshModelingToolsExp.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshModelingTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-260733"></a>

## FMeshModelingToolsExpModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshModelingToolsExp.h, строка 15 · prototype

```
void FMeshModelingToolsExpModule::StartupModule()
```

[Разбор связанной реализации](symbols-0260.md#sym-259579)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-260734"></a>

## FMeshModelingToolsExpModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshModelingToolsExp.h, строка 16 · prototype

```
void FMeshModelingToolsExpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0260.md#sym-259580)

<a id="sym-260735"></a>

## UMeshSelectionToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 33 · prototype

```
UE_API UMeshSurfacePointTool * UMeshSelectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259581)

<a id="sym-260736"></a>

## UMeshSelectionToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 34 · prototype

```
UE_API void UMeshSelectionToolBuilder::InitializeNewTool(UMeshSurfacePointTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259582)

<a id="sym-260737"></a>

## UMeshSelectionToolActionPropertySet::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 79 · function

```
void UMeshSelectionToolActionPropertySet::Initialize(UMeshSelectionTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-260738"></a>

## UMeshSelectionToolActionPropertySet::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 81 · prototype

```
UE_API void UMeshSelectionToolActionPropertySet::PostAction(EMeshSelectionToolActions Action)
```

[Разбор связанной реализации](symbols-0260.md#sym-259583)

<a id="sym-260739"></a>

## UMeshSelectionEditActions::Clear

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 95 · function

```
void UMeshSelectionEditActions::Clear()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::ClearSelection. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает PostAction(EMeshSelectionToolActions::ClearSelection)
```

<a id="sym-260740"></a>

## UMeshSelectionEditActions::SelectAll

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 102 · function

```
void UMeshSelectionEditActions::SelectAll()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::SelectAll. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает PostAction(EMeshSelectionToolActions::SelectAll)
```

<a id="sym-260741"></a>

## UMeshSelectionEditActions::Invert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 110 · function

```
void UMeshSelectionEditActions::Invert()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::InvertSelection. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает PostAction(EMeshSelectionToolActions::InvertSelection)
```

<a id="sym-260742"></a>

## UMeshSelectionEditActions::Grow

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 117 · function

```
void UMeshSelectionEditActions::Grow()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::GrowSelection. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает PostAction(EMeshSelectionToolActions::GrowSelection)
```

<a id="sym-260743"></a>

## UMeshSelectionEditActions::Shrink

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 124 · function

```
void UMeshSelectionEditActions::Shrink()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::ShrinkSelection. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает PostAction(EMeshSelectionToolActions::ShrinkSelection)
```

<a id="sym-260744"></a>

## UMeshSelectionEditActions::FloodFill

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 131 · function

```
void UMeshSelectionEditActions::FloodFill()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::ExpandToConnected. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает PostAction(EMeshSelectionToolActions::ExpandToConnected)
```

<a id="sym-260745"></a>

## UMeshSelectionEditActions::LargestTriCountPart

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 138 · function

```
void UMeshSelectionEditActions::LargestTriCountPart()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::SelectLargestComponentByTriCount. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает PostAction(EMeshSelectionToolActions::SelectLargestComponentByTriCount)
```

<a id="sym-260746"></a>

## UMeshSelectionEditActions::LargestAreaPart

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 145 · function

```
void UMeshSelectionEditActions::LargestAreaPart()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::SelectLargestComponentByArea. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает PostAction(EMeshSelectionToolActions::SelectLargestComponentByArea)
```

<a id="sym-260747"></a>

## UMeshSelectionEditActions::OptimizeBorder

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 152 · function

```
void UMeshSelectionEditActions::OptimizeBorder()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::OptimizeSelection. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает PostAction(EMeshSelectionToolActions::OptimizeSelection)
```

<a id="sym-260748"></a>

## UMeshSelectionEditActions::ExpandToMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 159 · function

```
void UMeshSelectionEditActions::ExpandToMaterials()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::SelectAllByMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает PostAction(EMeshSelectionToolActions::SelectAllByMaterial)
```

<a id="sym-260749"></a>

## UMeshSelectionMeshEditActions::Delete

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 176 · function

```
void UMeshSelectionMeshEditActions::Delete()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::DeleteSelected. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает PostAction(EMeshSelectionToolActions::DeleteSelected)
```

<a id="sym-260750"></a>

## UMeshSelectionMeshEditActions::Disconnect

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 183 · function

```
void UMeshSelectionMeshEditActions::Disconnect()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::DisconnectSelected. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает PostAction(EMeshSelectionToolActions::DisconnectSelected)
```

<a id="sym-260751"></a>

## UMeshSelectionMeshEditActions::FlipNormals

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 190 · function

```
void UMeshSelectionMeshEditActions::FlipNormals()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::FlipSelected. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает PostAction(EMeshSelectionToolActions::FlipSelected)
```

<a id="sym-260752"></a>

## UMeshSelectionMeshEditActions::CreatePolygroup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 197 · function

```
void UMeshSelectionMeshEditActions::CreatePolygroup()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::CreateGroup. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает PostAction(EMeshSelectionToolActions::CreateGroup)
```

<a id="sym-260753"></a>

## UMeshSelectionMeshEditActions::Separate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 204 · function

```
void UMeshSelectionMeshEditActions::Separate()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::SeparateSelected. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает PostAction(EMeshSelectionToolActions::SeparateSelected)
```

<a id="sym-260754"></a>

## UMeshSelectionMeshEditActions::Duplicate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 211 · function

```
void UMeshSelectionMeshEditActions::Duplicate()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::DuplicateSelected. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает PostAction(EMeshSelectionToolActions::DuplicateSelected)
```

<a id="sym-260755"></a>

## UMeshSelectionMeshEditActions::SmoothBorder

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 218 · function

```
void UMeshSelectionMeshEditActions::SmoothBorder()
```

Передаёт управление PostAction с аргументами EMeshSelectionToolActions::SmoothBoundary. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает PostAction(EMeshSelectionToolActions::SmoothBoundary)
```

<a id="sym-260756"></a>

## UMeshSelectionTool::UMeshSelectionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 318 · prototype

```
UE_API UMeshSelectionTool::UMeshSelectionTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259584)

<a id="sym-260757"></a>

## UMeshSelectionTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 320 · prototype

```
UE_API void UMeshSelectionTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0260.md#sym-259585)

<a id="sym-260758"></a>

## UMeshSelectionTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 322 · prototype

```
UE_API void UMeshSelectionTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259601)

<a id="sym-260759"></a>

## UMeshSelectionTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 324 · prototype

```
UE_API void UMeshSelectionTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259586)

<a id="sym-260760"></a>

## UMeshSelectionTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 326 · prototype

```
UE_API void UMeshSelectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259644)

<a id="sym-260761"></a>

## UMeshSelectionTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 327 · prototype

```
UE_API void UMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259643)

<a id="sym-260762"></a>

## UMeshSelectionTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 329 · function

```
bool UMeshSelectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–329

```
329 Возвращает true
```

<a id="sym-260763"></a>

## UMeshSelectionTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 330 · function

```
bool UMeshSelectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 330–330

```
330 Возвращает true
```

<a id="sym-260764"></a>

## UMeshSelectionTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 332 · function

```
bool UMeshSelectionTool::CanAccept() const
```

Возвращает результат Super::CanAccept без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает Super::CanAccept()
```

<a id="sym-260765"></a>

## UMeshSelectionTool::HitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 335 · prototype

```
UE_API bool UMeshSelectionTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0260.md#sym-259612)

Комментарий исходника

```
UBaseBrushTool overrides
```

<a id="sym-260766"></a>

## UMeshSelectionTool::OnBeginDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 336 · prototype

```
UE_API void UMeshSelectionTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0260.md#sym-259613)

<a id="sym-260767"></a>

## UMeshSelectionTool::OnUpdateDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 337 · prototype

```
UE_API void UMeshSelectionTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0260.md#sym-259614)

<a id="sym-260768"></a>

## UMeshSelectionTool::OnEndDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 338 · prototype

```
UE_API void UMeshSelectionTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0260.md#sym-259627)

<a id="sym-260769"></a>

## UMeshSelectionTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 339 · prototype

```
UE_API bool UMeshSelectionTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0260.md#sym-259628)

<a id="sym-260770"></a>

## UMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 342 · prototype

```
UE_API FBox UMeshSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0260.md#sym-259629)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-260771"></a>

## UMeshSelectionTool::SupportsNestedCancelCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 345 · prototype

```
UE_API bool UMeshSelectionTool::SupportsNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0260.md#sym-259630)

Комментарий исходника

```
IInteractiveToolCancelAPI
```

<a id="sym-260772"></a>

## UMeshSelectionTool::CanCurrentlyNestedCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 346 · prototype

```
UE_API bool UMeshSelectionTool::CanCurrentlyNestedCancel()
```

[Разбор связанной реализации](symbols-0260.md#sym-259631)

<a id="sym-260773"></a>

## UMeshSelectionTool::ExecuteNestedCancelCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 347 · prototype

```
UE_API bool UMeshSelectionTool::ExecuteNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0260.md#sym-259632)

<a id="sym-260774"></a>

## UMeshSelectionTool::SetGeometrySelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 350 · prototype

```
UE_API void UMeshSelectionTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn)
```

[Разбор связанной реализации](symbols-0260.md#sym-259600)

Комментарий исходника

```
input selection support
```

<a id="sym-260775"></a>

## UMeshSelectionTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 355 · prototype

```
UE_API void UMeshSelectionTool::RequestAction(EMeshSelectionToolActions ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259648)

<a id="sym-260776"></a>

## UMeshSelectionTool::CreateEditActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 379 · prototype

```
UE_API UMeshSelectionToolActionPropertySet * UMeshSelectionTool::CreateEditActions()
```

[Разбор связанной реализации](symbols-0260.md#sym-259597)

<a id="sym-260777"></a>

## UMeshSelectionTool::AddSubclassPropertySets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 380 · function

```
void UMeshSelectionTool::AddSubclassPropertySets()
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-260778"></a>

## UMeshSelectionTool::ApplyStamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 384 · prototype

```
UE_API void UMeshSelectionTool::ApplyStamp(const FBrushStampData & Stamp)
```

[Разбор связанной реализации](symbols-0260.md#sym-259620)

<a id="sym-260779"></a>

## UMeshSelectionTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 386 · prototype

```
UE_API void UMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259599)

<a id="sym-260780"></a>

## UMeshSelectionTool::GetOctree

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 403 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOctree3> & UMeshSelectionTool::GetOctree()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 524](symbols-0260.md#sym-259617)

<a id="sym-260781"></a>

## UMeshSelectionTool::UpdateFaceSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 412 · prototype

```
UE_API void UMeshSelectionTool::UpdateFaceSelection(const FBrushStampData & Stamp,const TArray<int> & BrushROI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259621)

<a id="sym-260782"></a>

## UMeshSelectionTool::CalculateVertexROI

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 419 · prototype

```
UE_API void UMeshSelectionTool::CalculateVertexROI(const FBrushStampData & Stamp,TArray<int> & VertexROI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259616)

<a id="sym-260783"></a>

## UMeshSelectionTool::CalculateTriangleROI

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 420 · prototype

```
UE_API void UMeshSelectionTool::CalculateTriangleROI(const FBrushStampData & Stamp,TArray<int> & TriangleROI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259617)

<a id="sym-260784"></a>

## UMeshSelectionTool::OnExternalSelectionChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 424 · prototype

```
UE_API void UMeshSelectionTool::OnExternalSelectionChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259611)

<a id="sym-260785"></a>

## UMeshSelectionTool::OnRegionHighlightUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 426 · prototype

```
UE_API void UMeshSelectionTool::OnRegionHighlightUpdated(const TArray<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0260.md#sym-259634)

<a id="sym-260786"></a>

## UMeshSelectionTool::OnRegionHighlightUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 427 · prototype

```
UE_API void UMeshSelectionTool::OnRegionHighlightUpdated(const TSet<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0260.md#sym-259635)

<a id="sym-260787"></a>

## UMeshSelectionTool::OnRegionHighlightUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 428 · prototype

```
UE_API void UMeshSelectionTool::OnRegionHighlightUpdated()
```

[Разбор связанной реализации](symbols-0260.md#sym-259633)

<a id="sym-260788"></a>

## UMeshSelectionTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 429 · prototype

```
UE_API void UMeshSelectionTool::UpdateVisualization(bool bSelectionModified)
```

[Разбор связанной реализации](symbols-0260.md#sym-259636)

<a id="sym-260789"></a>

## UMeshSelectionTool::GetCurrentFaceColor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 432 · prototype

```
UE_API FColor UMeshSelectionTool::GetCurrentFaceColor(const FDynamicMesh3 * Mesh,int TriangleID)
```

[Разбор связанной реализации](symbols-0260.md#sym-259639)

<a id="sym-260790"></a>

## UMeshSelectionTool::CacheUVIslandIDs

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 433 · prototype

```
UE_API void UMeshSelectionTool::CacheUVIslandIDs()
```

[Разбор связанной реализации](symbols-0260.md#sym-259640)

<a id="sym-260791"></a>

## UMeshSelectionTool::BeginChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 438 · prototype

```
UE_API void UMeshSelectionTool::BeginChange(bool bAdding)
```

[Разбор связанной реализации](symbols-0260.md#sym-259645)

<a id="sym-260792"></a>

## UMeshSelectionTool::EndChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 439 · prototype

```
UE_API TUniquePtr<FToolCommandChange> UMeshSelectionTool::EndChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259647)

<a id="sym-260793"></a>

## UMeshSelectionTool::CancelChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 440 · prototype

```
UE_API void UMeshSelectionTool::CancelChange()
```

[Разбор связанной реализации](symbols-0260.md#sym-259646)

<a id="sym-260794"></a>

## UMeshSelectionTool::ApplyAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 447 · prototype

```
UE_API void UMeshSelectionTool::ApplyAction(EMeshSelectionToolActions ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259649)

<a id="sym-260795"></a>

## UMeshSelectionTool::SelectAll

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 449 · prototype

```
UE_API void UMeshSelectionTool::SelectAll()
```

[Разбор связанной реализации](symbols-0260.md#sym-259650)

<a id="sym-260796"></a>

## UMeshSelectionTool::ClearSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 450 · prototype

```
UE_API void UMeshSelectionTool::ClearSelection()
```

[Разбор связанной реализации](symbols-0260.md#sym-259652)

<a id="sym-260797"></a>

## UMeshSelectionTool::InvertSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 451 · prototype

```
UE_API void UMeshSelectionTool::InvertSelection()
```

[Разбор связанной реализации](symbols-0260.md#sym-259653)

<a id="sym-260798"></a>

## UMeshSelectionTool::GrowShrinkSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 452 · prototype

```
UE_API void UMeshSelectionTool::GrowShrinkSelection(bool bGrow)
```

[Разбор связанной реализации](symbols-0260.md#sym-259654)

<a id="sym-260799"></a>

## UMeshSelectionTool::ExpandToConnected

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 453 · prototype

```
UE_API void UMeshSelectionTool::ExpandToConnected()
```

[Разбор связанной реализации](symbols-0260.md#sym-259655)

<a id="sym-260800"></a>

## UMeshSelectionTool::SelectAllByMaterial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 454 · prototype

```
UE_API void UMeshSelectionTool::SelectAllByMaterial()
```

[Разбор связанной реализации](symbols-0260.md#sym-259651)

<a id="sym-260801"></a>

## UMeshSelectionTool::SelectLargestComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 456 · prototype

```
UE_API void UMeshSelectionTool::SelectLargestComponent(bool bWeightByArea)
```

[Разбор связанной реализации](symbols-0260.md#sym-259656)

<a id="sym-260802"></a>

## UMeshSelectionTool::OptimizeSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 457 · prototype

```
UE_API void UMeshSelectionTool::OptimizeSelection()
```

[Разбор связанной реализации](symbols-0260.md#sym-259658)

<a id="sym-260803"></a>

## UMeshSelectionTool::DeleteSelectedTriangles

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 459 · prototype

```
UE_API void UMeshSelectionTool::DeleteSelectedTriangles()
```

[Разбор связанной реализации](symbols-0260.md#sym-259659)

<a id="sym-260804"></a>

## UMeshSelectionTool::DisconnectSelectedTriangles

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 460 · prototype

```
UE_API void UMeshSelectionTool::DisconnectSelectedTriangles()
```

[Разбор связанной реализации](symbols-0260.md#sym-259662)

<a id="sym-260805"></a>

## UMeshSelectionTool::SeparateSelectedTriangles

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 461 · prototype

```
UE_API void UMeshSelectionTool::SeparateSelectedTriangles(bool bDeleteSelected)
```

[Разбор связанной реализации](symbols-0260.md#sym-259664)

<a id="sym-260806"></a>

## UMeshSelectionTool::FlipSelectedTriangles

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 462 · prototype

```
UE_API void UMeshSelectionTool::FlipSelectedTriangles()
```

[Разбор связанной реализации](symbols-0260.md#sym-259665)

<a id="sym-260807"></a>

## UMeshSelectionTool::AssignNewGroupToSelectedTriangles

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 463 · prototype

```
UE_API void UMeshSelectionTool::AssignNewGroupToSelectedTriangles()
```

[Разбор связанной реализации](symbols-0260.md#sym-259667)

<a id="sym-260808"></a>

## UMeshSelectionTool::SmoothSelectionBoundary

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 465 · prototype

```
UE_API void UMeshSelectionTool::SmoothSelectionBoundary()
```

[Разбор связанной реализации](symbols-0260.md#sym-259669)

<a id="sym-260809"></a>

## UMeshSelectionTool::OnSelectedGroupLayerChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 468 · prototype

```
UE_API void UMeshSelectionTool::OnSelectedGroupLayerChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-260810"></a>

## UMeshSelectionTool::UpdateActiveGroupLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 469 · prototype

```
UE_API void UMeshSelectionTool::UpdateActiveGroupLayer()
```

[Разбор связанной реализации](symbols-0260.md#sym-259642)

<a id="sym-260811"></a>

## UMeshSelectionTool::ApplyShutdownAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MeshSelectionTool.h, строка 474 · prototype

```
UE_API void UMeshSelectionTool::ApplyShutdownAction(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259598)

<a id="sym-260812"></a>

## UMirrorToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 28 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UMirrorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259674)

<a id="sym-260813"></a>

## UMirrorOperatorFactory::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 118 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UMirrorOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-260814"></a>

## UMirrorToolActionPropertySet::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 150 · function

```
void UMirrorToolActionPropertySet::Initialize(UMirrorTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-260815"></a>

## UMirrorToolActionPropertySet::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 151 · prototype

```
UE_API void UMirrorToolActionPropertySet::PostAction(EMirrorToolAction Action)
```

[Разбор связанной реализации](symbols-0260.md#sym-259676)

<a id="sym-260816"></a>

## UMirrorToolActionPropertySet::ShiftToCenter

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 155 · function

```
void UMirrorToolActionPropertySet::ShiftToCenter()
```

Передаёт управление PostAction с аргументами EMirrorToolAction::ShiftToCenter. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает PostAction(EMirrorToolAction::ShiftToCenter)
```

<a id="sym-260817"></a>

## UMirrorToolActionPropertySet::Left

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 163 · function

```
void UMirrorToolActionPropertySet::Left()
```

Передаёт управление PostAction с аргументами EMirrorToolAction::Left. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает PostAction(EMirrorToolAction::Left)
```

<a id="sym-260818"></a>

## UMirrorToolActionPropertySet::Right

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 167 · function

```
void UMirrorToolActionPropertySet::Right()
```

Передаёт управление PostAction с аргументами EMirrorToolAction::Right. Сам вызов записан как отдельная инструкция.

AST · строки 167–167

```
167 Вызывает PostAction(EMirrorToolAction::Right)
```

<a id="sym-260819"></a>

## UMirrorToolActionPropertySet::Up

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 171 · function

```
void UMirrorToolActionPropertySet::Up()
```

Передаёт управление PostAction с аргументами EMirrorToolAction::Up. Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает PostAction(EMirrorToolAction::Up)
```

<a id="sym-260820"></a>

## UMirrorToolActionPropertySet::Down

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 175 · function

```
void UMirrorToolActionPropertySet::Down()
```

Передаёт управление PostAction с аргументами EMirrorToolAction::Down. Сам вызов записан как отдельная инструкция.

AST · строки 175–175

```
175 Вызывает PostAction(EMirrorToolAction::Down)
```

<a id="sym-260821"></a>

## UMirrorToolActionPropertySet::Forward

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 179 · function

```
void UMirrorToolActionPropertySet::Forward()
```

Передаёт управление PostAction с аргументами EMirrorToolAction::Forward. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает PostAction(EMirrorToolAction::Forward)
```

<a id="sym-260822"></a>

## UMirrorToolActionPropertySet::Backward

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 183 · function

```
void UMirrorToolActionPropertySet::Backward()
```

Передаёт управление PostAction с аргументами EMirrorToolAction::Backward. Сам вызов записан как отдельная инструкция.

AST · строки 183–183

```
183 Вызывает PostAction(EMirrorToolAction::Backward)
```

<a id="sym-260823"></a>

## UMirrorTool::UMirrorTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 195 · prototype

```
UE_API UMirrorTool::UMirrorTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259677)

<a id="sym-260824"></a>

## UMirrorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 197 · prototype

```
UE_API void UMirrorTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259682)

<a id="sym-260825"></a>

## UMirrorTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 198 · prototype

```
UE_API void UMirrorTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259689)

<a id="sym-260826"></a>

## UMirrorTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 200 · prototype

```
UE_API void UMirrorTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259680)

<a id="sym-260827"></a>

## UMirrorTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 201 · prototype

```
UE_API void UMirrorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259681)

<a id="sym-260828"></a>

## UMirrorTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 203 · function

```
bool UMirrorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–203

```
203 Возвращает true
```

<a id="sym-260829"></a>

## UMirrorTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 204 · function

```
bool UMirrorTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 204–204

```
204 Возвращает true
```

<a id="sym-260830"></a>

## UMirrorTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 205 · prototype

```
UE_API bool UMirrorTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259678)

<a id="sym-260831"></a>

## UMirrorTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 207 · prototype

```
UE_API void UMirrorTool::RequestAction(EMirrorToolAction ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259691)

<a id="sym-260832"></a>

## UMirrorTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 209 · prototype

```
UE_API void UMirrorTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259679)

<a id="sym-260833"></a>

## UMirrorTool::OnUpdateModifierState

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 212 · prototype

```
UE_API void UMirrorTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0260.md#sym-259693)

Комментарий исходника

```
IClickSequenceBehaviorTarget implementation
```

<a id="sym-260834"></a>

## UMirrorTool::ApplyAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 241 · prototype

```
UE_API void UMirrorTool::ApplyAction(EMirrorToolAction ActionType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259692)

<a id="sym-260835"></a>

## UMirrorTool::SetupPreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 243 · prototype

```
UE_API void UMirrorTool::SetupPreviews()
```

[Разбор связанной реализации](symbols-0260.md#sym-259687)

<a id="sym-260836"></a>

## UMirrorTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 244 · prototype

```
UE_API void UMirrorTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

[Разбор связанной реализации](symbols-0260.md#sym-259690)

<a id="sym-260837"></a>

## UMirrorTool::CheckAndDisplayWarnings

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/MirrorTool.h, строка 247 · prototype

```
UE_API void UMirrorTool::CheckAndDisplayWarnings()
```

[Разбор связанной реализации](symbols-0260.md#sym-259688)

<a id="sym-260838"></a>

## UPatternToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 43 · prototype

```
UE_API bool UPatternToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259694)

<a id="sym-260839"></a>

## UPatternToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 45 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UPatternToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259696)

<a id="sym-260840"></a>

## UPatternToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 47 · prototype

```
UE_API void UPatternToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259697)

<a id="sym-260841"></a>

## UPatternToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 52 · prototype

```
UE_API const FToolTargetTypeRequirements & UPatternToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259699)

<a id="sym-260842"></a>

## UPatternTool::UPatternTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 441 · prototype

```
UE_API UPatternTool::UPatternTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259713)

<a id="sym-260843"></a>

## UPatternTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 443 · prototype

```
UE_API void UPatternTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259714)

<a id="sym-260844"></a>

## UPatternTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 444 · prototype

```
UE_API void UPatternTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259744)

<a id="sym-260845"></a>

## UPatternTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 446 · prototype

```
UE_API void UPatternTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259745)

<a id="sym-260846"></a>

## UPatternTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 448 · prototype

```
UE_API void UPatternTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259751)

<a id="sym-260847"></a>

## UPatternTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 450 · function

```
bool UPatternTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 450–450

```
450 Возвращает true
```

<a id="sym-260848"></a>

## UPatternTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 451 · function

```
bool UPatternTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 451–451

```
451 Возвращает true
```

<a id="sym-260849"></a>

## UPatternTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 452 · function

```
bool UPatternTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 452–452

```
452 Возвращает true
```

<a id="sym-260850"></a>

## UPatternTool::SetEnableCreateISMCs

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 454 · prototype

```
UE_API void UPatternTool::SetEnableCreateISMCs(bool bEnable)
```

[Разбор связанной реализации](symbols-0260.md#sym-259758)

<a id="sym-260851"></a>

## UPatternTool::OnTransformGizmoUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 514 · prototype

```
UE_API void UPatternTool::OnTransformGizmoUpdated(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0260.md#sym-259759)

<a id="sym-260852"></a>

## UPatternTool::ResetTransformGizmoPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 515 · prototype

```
UE_API void UPatternTool::ResetTransformGizmoPosition()
```

[Разбор связанной реализации](symbols-0260.md#sym-259760)

<a id="sym-260853"></a>

## UPatternTool::ReconstructTransformGizmos

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 516 · prototype

```
UE_API void UPatternTool::ReconstructTransformGizmos()
```

[Разбор связанной реализации](symbols-0260.md#sym-259761)

<a id="sym-260854"></a>

## UPatternTool::MarkPatternDirty

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 529 · prototype

```
UE_API void UPatternTool::MarkPatternDirty()
```

[Разбор связанной реализации](symbols-0260.md#sym-259748)

<a id="sym-260855"></a>

## UPatternTool::OnSourceVisibilityToggled

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 531 · prototype

```
UE_API void UPatternTool::OnSourceVisibilityToggled(bool bVisible)
```

[Разбор связанной реализации](symbols-0260.md#sym-259747)

<a id="sym-260856"></a>

## UPatternTool::OnMainFrameUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 532 · prototype

```
UE_API void UPatternTool::OnMainFrameUpdated()
```

[Разбор связанной реализации](symbols-0260.md#sym-259752)

<a id="sym-260857"></a>

## UPatternTool::OnShapeUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 533 · prototype

```
UE_API void UPatternTool::OnShapeUpdated()
```

[Разбор связанной реализации](symbols-0260.md#sym-259753)

<a id="sym-260858"></a>

## UPatternTool::OnSingleAxisUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 534 · prototype

```
UE_API void UPatternTool::OnSingleAxisUpdated()
```

[Разбор связанной реализации](symbols-0260.md#sym-259754)

<a id="sym-260859"></a>

## UPatternTool::OnSinglePlaneUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 535 · prototype

```
UE_API void UPatternTool::OnSinglePlaneUpdated()
```

[Разбор связанной реализации](symbols-0260.md#sym-259755)

<a id="sym-260860"></a>

## UPatternTool::OnSpacingModeUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 536 · prototype

```
UE_API void UPatternTool::OnSpacingModeUpdated()
```

[Разбор связанной реализации](symbols-0260.md#sym-259756)

<a id="sym-260861"></a>

## UPatternTool::OnParametersUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 537 · prototype

```
UE_API void UPatternTool::OnParametersUpdated()
```

[Разбор связанной реализации](symbols-0260.md#sym-259757)

<a id="sym-260862"></a>

## UPatternTool::UpdatePattern

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 538 · prototype

```
UE_API void UPatternTool::UpdatePattern()
```

[Разбор связанной реализации](symbols-0260.md#sym-259767)

<a id="sym-260863"></a>

## UPatternTool::ComputeWorldTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 539 · prototype

```
UE_API void UPatternTool::ComputeWorldTransform(FTransform & OutWorldTransform,const FTransform & InElementTransform,const FTransform & InPatternTransform) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259769)

<a id="sym-260864"></a>

## UPatternTool::GetPatternTransforms_Linear

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 540 · prototype

```
UE_API void UPatternTool::GetPatternTransforms_Linear(TArray<UE::Geometry::FTransformSRT3d> & TransformsOut)
```

[Разбор связанной реализации](symbols-0260.md#sym-259764)

<a id="sym-260865"></a>

## UPatternTool::GetPatternTransforms_Grid

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 541 · prototype

```
UE_API void UPatternTool::GetPatternTransforms_Grid(TArray<UE::Geometry::FTransformSRT3d> & TransformsOut)
```

[Разбор связанной реализации](symbols-0260.md#sym-259765)

<a id="sym-260866"></a>

## UPatternTool::GetPatternTransforms_Radial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 542 · prototype

```
UE_API void UPatternTool::GetPatternTransforms_Radial(TArray<UE::Geometry::FTransformSRT3d> & TransformsOut)
```

[Разбор связанной реализации](symbols-0260.md#sym-259766)

<a id="sym-260867"></a>

## UPatternTool::RenderBoundingBoxes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 544 · prototype

```
UE_API void UPatternTool::RenderBoundingBoxes(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259746)

<a id="sym-260868"></a>

## UPatternTool::ComputePatternBounds

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 572 · prototype

```
UE_API void UPatternTool::ComputePatternBounds(int32 ElemIdx)
```

[Разбор связанной реализации](symbols-0260.md#sym-259770)

<a id="sym-260869"></a>

## UPatternTool::ComputeCombinedPatternBounds

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 573 · prototype

```
UE_API void UPatternTool::ComputeCombinedPatternBounds()
```

[Разбор связанной реализации](symbols-0260.md#sym-259771)

<a id="sym-260870"></a>

## UPatternTool::ComputeBoundingBoxWithTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 577 · prototype

```
UE_API void UPatternTool::ComputeBoundingBoxWithTransform(int32 ElemIdx,UE::Geometry::FAxisAlignedBox3d & BoundingBox,const UE::Geometry::FTransformSRT3d & Transform)
```

Комментарий исходника

```
Given an Element index and an FTransformSRT3d, determine the bounding box that contains the transformed underlying mesh
BoundingBox is made empty before growing to contain the transformed mesh.
```

<a id="sym-260871"></a>

## UPatternTool::GetPreviewStaticMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 600 · prototype

```
UE_API UStaticMeshComponent * UPatternTool::GetPreviewStaticMesh(const FPatternElement & Element)
```

[Разбор связанной реализации](symbols-0260.md#sym-259772)

<a id="sym-260872"></a>

## UPatternTool::ReturnStaticMeshes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 601 · prototype

```
UE_API void UPatternTool::ReturnStaticMeshes(FPatternElement & Element,FComponentSet & ComponentSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259773)

<a id="sym-260873"></a>

## UPatternTool::GetPreviewDynamicMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 604 · prototype

```
UE_API UDynamicMeshComponent * UPatternTool::GetPreviewDynamicMesh(const FPatternElement & Element)
```

[Разбор связанной реализации](symbols-0260.md#sym-259774)

<a id="sym-260874"></a>

## UPatternTool::ReturnDynamicMeshes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 605 · prototype

```
UE_API void UPatternTool::ReturnDynamicMeshes(FPatternElement & Element,FComponentSet & ComponentSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259775)

<a id="sym-260875"></a>

## UPatternTool::HideReturnedPreviewMeshes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 607 · prototype

```
UE_API void UPatternTool::HideReturnedPreviewMeshes()
```

[Разбор связанной реализации](symbols-0260.md#sym-259776)

<a id="sym-260876"></a>

## UPatternTool::InitializeElements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 614 · prototype

```
UE_API void UPatternTool::InitializeElements()
```

[Разбор связанной реализации](symbols-0260.md#sym-259749)

<a id="sym-260877"></a>

## UPatternTool::ResetPreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 615 · prototype

```
UE_API void UPatternTool::ResetPreviews()
```

[Разбор связанной реализации](symbols-0260.md#sym-259762)

<a id="sym-260878"></a>

## UPatternTool::DestroyPreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 616 · prototype

```
UE_API void UPatternTool::DestroyPreviews()
```

Реализация для этой записи пока не установлена.

<a id="sym-260879"></a>

## UPatternTool::EmitResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PatternTool.h, строка 618 · prototype

```
UE_API void UPatternTool::EmitResults()
```

[Разбор связанной реализации](symbols-0260.md#sym-259777)

<a id="sym-260880"></a>

## UE::PhysicsTools::InitializeCollisionGeometryVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionGeometryVisualization.h, строка 19 · prototype

```
void UE::PhysicsTools::InitializeCollisionGeometryVisualization(UPreviewGeometry * PreviewGeom,UCollisionGeometryVisualizationProperties * Settings,const FPhysicsDataCollection & PhysicsData,float DepthBias=0.f,int32 CircleStepResolution=16,bool bClearExistingLinesAndTriangles=true)
```

[Разбор связанной реализации](symbols-0260.md#sym-259806)

Комментарий исходника

```
Create triangle sets (solids) and line sets (wireframes) in a UPreviewGeometry for all the elements in a Physics Data Collection.
In line sets, Spheres and Capsules are drawn as 3-axis wireframes. Convexes are added as wireframes.
By default, clear existing lines and triangles from the preview
```

<a id="sym-260881"></a>

## UE::PhysicsTools::UpdateCollisionGeometryVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionGeometryVisualization.h, строка 30 · prototype

```
void UE::PhysicsTools::UpdateCollisionGeometryVisualization(UPreviewGeometry * PreviewGeom,UCollisionGeometryVisualizationProperties * Settings)
```

[Разбор связанной реализации](symbols-0260.md#sym-259809)

Комментарий исходника

```
Update line sets in a UPreviewGeometry.
```

<a id="sym-260882"></a>

## UE::PhysicsTools::PartiallyInitializeCollisionGeometryVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionGeometryVisualization.h, строка 44 · prototype

```
void UE::PhysicsTools::PartiallyInitializeCollisionGeometryVisualization(UPreviewGeometry * PartialPreviewGeom,UCollisionGeometryVisualizationProperties * Settings,const FPhysicsDataCollection & PhysicsData,int32 ColorIndex,float DepthBias=0.f,int32 CircleStepResolution=16)
```

[Разбор связанной реализации](symbols-0260.md#sym-259810)

Комментарий исходника

```
Like InitializeCollisionGeometryVisualization but only initializes part of the collision geometry visualization.

The ColorIndex parameter is used to implement Settings->bRandomColors since pseudorandom colors are determined
using unique integers for each line/triangle set, which may be stored in separate UPreviewGeometry objects. Since the
initialization is partial this function doesn't set Settings->bVisualizationDirty, the caller should do that.
```

<a id="sym-260883"></a>

## UE::PhysicsTools::PartiallyUpdateCollisionGeometryVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionGeometryVisualization.h, строка 59 · prototype

```
void UE::PhysicsTools::PartiallyUpdateCollisionGeometryVisualization(UPreviewGeometry * PartialPreviewGeom,UCollisionGeometryVisualizationProperties * Settings,int32 ColorIndex)
```

[Разбор связанной реализации](symbols-0260.md#sym-259813)

Комментарий исходника

```
Like UpdateCollisionGeometryVisualization but only updates part of the collision geometry visualization.

The ColorIndex parameter is used implement Settings->bRandomColors since pseudorandom colors are determined
using unique integers for each line/triangle set, which may be stored in separate UPreviewGeometry objects. Since the
update is partial this function doesn't check or set Settings->bVisualizationDirty, the caller should do that.
```

<a id="sym-260884"></a>

## UPhysicsObjectToolPropertySet::Reset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionPropertySets.h, строка 137 · prototype

```
UE_API void UPhysicsObjectToolPropertySet::Reset()
```

[Разбор связанной реализации](symbols-0260.md#sym-259823)

<a id="sym-260885"></a>

## UCollisionGeometryVisualizationProperties::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionPropertySets.h, строка 150 · prototype

```
UE_API void UCollisionGeometryVisualizationProperties::Initialize(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0260.md#sym-259814)

Комментарий исходника

```
Sets materials and registers property watchers to set bVisualizationDirty to true when any property changes
```

<a id="sym-260886"></a>

## UCollisionGeometryVisualizationProperties::GetLineSetColor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionPropertySets.h, строка 157 · prototype

```
UE_API FColor UCollisionGeometryVisualizationProperties::GetLineSetColor(int32 LineSetIndex=0) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259821)

Комментарий исходника

```
Returns the line set color.
If bRandomColors == true  LineSetIndex is used to choose the color
If bRandomColors == false LineSetIndex is ignored and this->Color is returned
```

<a id="sym-260887"></a>

## UCollisionGeometryVisualizationProperties::GetTriangleSetColor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionPropertySets.h, строка 160 · function

```
FColor UCollisionGeometryVisualizationProperties::GetTriangleSetColor(int32 TriangleSetIndex=0) const
```

Возвращает результат GetLineSetColor с аргументами TriangleSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает GetLineSetColor(TriangleSetIndex)
```

<a id="sym-260888"></a>

## UCollisionGeometryVisualizationProperties::GetLineMaterial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionPropertySets.h, строка 165 · function

```
UMaterialInterface * UCollisionGeometryVisualizationProperties::GetLineMaterial() const
```

AST · строки 165–170

```
167 Вызывает ensure(LineMaterial)
168 Вызывает ensure(LineMaterialShowingHidden)
169 Возвращает bShowHidden ? LineMaterialShowingHidden : LineMaterial
```

<a id="sym-260889"></a>

## UCollisionGeometryVisualizationProperties::GetSolidMaterial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionPropertySets.h, строка 173 · function

```
UMaterialInterface * UCollisionGeometryVisualizationProperties::GetSolidMaterial() const
```

AST · строки 173–177

```
175 Вызывает ensure(TriangleMaterial)
176 Возвращает TriangleMaterial
```

<a id="sym-260890"></a>

## UE::PhysicsTools::InitializePhysicsToolObjectPropertySet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/CollisionPropertySets.h, строка 236 · prototype

```
void UE::PhysicsTools::InitializePhysicsToolObjectPropertySet(const FPhysicsDataCollection * PhysicsData,UPhysicsObjectToolPropertySet * PropSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259822)

<a id="sym-260891"></a>

## UExtractCollisionGeometryToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 23 · prototype

```
UE_API USingleSelectionMeshEditingTool * UExtractCollisionGeometryToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259825)

<a id="sym-260892"></a>

## UExtractCollisionGeometryToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 26 · prototype

```
UE_API const FToolTargetTypeRequirements & UExtractCollisionGeometryToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259824)

<a id="sym-260893"></a>

## UExtractCollisionGeometryTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 76 · prototype

```
UE_API void UExtractCollisionGeometryTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259826)

<a id="sym-260894"></a>

## UExtractCollisionGeometryTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 77 · prototype

```
UE_API void UExtractCollisionGeometryTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259835)

<a id="sym-260895"></a>

## UExtractCollisionGeometryTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 79 · prototype

```
UE_API void UExtractCollisionGeometryTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259838)

<a id="sym-260896"></a>

## UExtractCollisionGeometryTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 81 · function

```
bool UExtractCollisionGeometryTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-260897"></a>

## UExtractCollisionGeometryTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 82 · function

```
bool UExtractCollisionGeometryTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-260898"></a>

## UExtractCollisionGeometryTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 83 · prototype

```
UE_API bool UExtractCollisionGeometryTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259837)

<a id="sym-260899"></a>

## UExtractCollisionGeometryTool::RecalculateMesh_Simple

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 113 · prototype

```
UE_API void UExtractCollisionGeometryTool::RecalculateMesh_Simple()
```

[Разбор связанной реализации](symbols-0260.md#sym-259839)

<a id="sym-260900"></a>

## UExtractCollisionGeometryTool::RecalculateMesh_Complex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/ExtractCollisionGeometryTool.h, строка 114 · prototype

```
UE_API void UExtractCollisionGeometryTool::RecalculateMesh_Complex()
```

[Разбор связанной реализации](symbols-0260.md#sym-259841)

<a id="sym-260901"></a>

## UPhysicsInspectorToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 21 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UPhysicsInspectorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259843)

<a id="sym-260902"></a>

## UPhysicsInspectorToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 24 · prototype

```
UE_API const FToolTargetTypeRequirements & UPhysicsInspectorToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259842)

<a id="sym-260903"></a>

## UPhysicsInspectorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 48 · prototype

```
UE_API void UPhysicsInspectorTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259844)

<a id="sym-260904"></a>

## UPhysicsInspectorTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 49 · prototype

```
UE_API void UPhysicsInspectorTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259848)

<a id="sym-260905"></a>

## UPhysicsInspectorTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 51 · prototype

```
UE_API void UPhysicsInspectorTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259849)

<a id="sym-260906"></a>

## UPhysicsInspectorTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 53 · function

```
bool UPhysicsInspectorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-260907"></a>

## UPhysicsInspectorTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 54 · function

```
bool UPhysicsInspectorTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-260908"></a>

## UPhysicsInspectorTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 55 · function

```
bool UPhysicsInspectorTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-260909"></a>

## UPhysicsInspectorTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 58 · function

```
bool UPhysicsInspectorTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-260910"></a>

## UPhysicsInspectorTool::OnCreatePhysics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 63 · prototype

```
UE_API void UPhysicsInspectorTool::OnCreatePhysics(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0260.md#sym-259847)

<a id="sym-260911"></a>

## UPhysicsInspectorTool::InitializePreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/PhysicsInspectorTool.h, строка 82 · prototype

```
UE_API void UPhysicsInspectorTool::InitializePreviewGeometry(bool bClearExisting)
```

[Разбор связанной реализации](symbols-0260.md#sym-259846)

Комментарий исходника

```
Helper to create or re-create preview geometry
```

<a id="sym-260912"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 27 · prototype

```
class:FMeshSimpleShapeApproximation PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-260913"></a>

## USetCollisionGeometryToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 35 · prototype

```
UE_API bool USetCollisionGeometryToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259852)

<a id="sym-260914"></a>

## USetCollisionGeometryToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 36 · prototype

```
UE_API void USetCollisionGeometryToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259854)

<a id="sym-260915"></a>

## USetCollisionGeometryToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 37 · prototype

```
UE_API UMultiSelectionMeshEditingTool * USetCollisionGeometryToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259855)

<a id="sym-260916"></a>

## USetCollisionGeometryToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 40 · prototype

```
UE_API const FToolTargetTypeRequirements & USetCollisionGeometryToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259851)

<a id="sym-260917"></a>

## USetCollisionGeometryTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 296 · prototype

```
UE_API void USetCollisionGeometryTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259856)

<a id="sym-260918"></a>

## USetCollisionGeometryTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 297 · prototype

```
UE_API void USetCollisionGeometryTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259893)

<a id="sym-260919"></a>

## USetCollisionGeometryTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 299 · prototype

```
UE_API void USetCollisionGeometryTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259895)

<a id="sym-260920"></a>

## USetCollisionGeometryTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 301 · function

```
bool USetCollisionGeometryTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 301–301

```
301 Возвращает true
```

<a id="sym-260921"></a>

## USetCollisionGeometryTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 302 · function

```
bool USetCollisionGeometryTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 302–302

```
302 Возвращает true
```

<a id="sym-260922"></a>

## USetCollisionGeometryTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 303 · function

```
bool USetCollisionGeometryTool::CanAccept() const
```

AST · строки 303–307

```
306 Возвращает Super::CanAccept() && bInputMeshesValid && Compute && Compute->HaveValidResult() && !VizSettings->bVisualizationDirty
```

<a id="sym-260923"></a>

## USetCollisionGeometryTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 310 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<FPhysicsDataCollection>> USetCollisionGeometryTool::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0260.md#sym-259892)

Комментарий исходника

```
Begin IGenericDataOperatorFactory interface
```

<a id="sym-260924"></a>

## USetCollisionGeometryTool::SetGeometrySelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 313 · prototype

```
UE_API void USetCollisionGeometryTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-260925"></a>

## USetCollisionGeometryTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 316 · function

```
bool USetCollisionGeometryTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 316–319

```
318 Возвращает true
```

<a id="sym-260926"></a>

## USetCollisionGeometryTool::OnInputModeChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 349 · prototype

```
UE_API void USetCollisionGeometryTool::OnInputModeChanged()
```

[Разбор связанной реализации](symbols-0260.md#sym-259897)

<a id="sym-260927"></a>

## USetCollisionGeometryTool::InvalidateCompute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 354 · prototype

```
UE_API void USetCollisionGeometryTool::InvalidateCompute()
```

[Разбор связанной реализации](symbols-0260.md#sym-259896)

Комментарий исходника

```
Invalidates the background compute operator.
```

<a id="sym-260928"></a>

## USetCollisionGeometryTool::PrecomputeInputMeshes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 387 · prototype

```
UE_API void USetCollisionGeometryTool::PrecomputeInputMeshes()
```

[Разбор связанной реализации](symbols-0260.md#sym-259905)

<a id="sym-260929"></a>

## USetCollisionGeometryTool::InitializeDerivedMeshSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 388 · prototype

```
UE_API void USetCollisionGeometryTool::InitializeDerivedMeshSet(const TArray<TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe>> & FromInputMeshes,TArray<TSharedPtr<FDynamicMesh3,ESPMode::ThreadSafe>> & ToMeshes,TFunctionRef<bool (const FDynamicMesh3 *,int32,int32)> TrisConnectedPredicate)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 866](symbols-0260.md#sym-259905)

<a id="sym-260930"></a>

## USetCollisionGeometryTool::OnSelectedGroupLayerChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 393 · prototype

```
UE_API void USetCollisionGeometryTool::OnSelectedGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0260.md#sym-259898)

<a id="sym-260931"></a>

## USetCollisionGeometryTool::GetActiveGroupLayer

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SetCollisionGeometryTool.h, строка 417 · prototype

```
UE_API UE::Geometry::FPolygroupSet USetCollisionGeometryTool::GetActiveGroupLayer(const FDynamicMesh3 * GroupLayersMesh)
```

[Разбор связанной реализации](symbols-0260.md#sym-259899)

<a id="sym-260932"></a>

## USimpleCollisionEditorToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 23 · prototype

```
UE_API bool USimpleCollisionEditorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259911)

<a id="sym-260933"></a>

## USimpleCollisionEditorToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 25 · prototype

```
UE_API USingleSelectionMeshEditingTool * USimpleCollisionEditorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259914)

<a id="sym-260934"></a>

## USimpleCollisionEditorToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 28 · prototype

```
UE_API const FToolTargetTypeRequirements & USimpleCollisionEditorToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259913)

<a id="sym-260935"></a>

## USimpleCollisionEditorToolActionProperties::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 50 · function

```
void USimpleCollisionEditorToolActionProperties::Initialize(USimpleCollisionEditorTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-260936"></a>

## USimpleCollisionEditorToolActionProperties::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 51 · prototype

```
UE_API void USimpleCollisionEditorToolActionProperties::PostAction(ESimpleCollisionEditorToolAction Action)
```

[Разбор связанной реализации](symbols-0260.md#sym-259915)

<a id="sym-260937"></a>

## USimpleCollisionEditorToolActionProperties::Duplicate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 55 · function

```
void USimpleCollisionEditorToolActionProperties::Duplicate()
```

Передаёт управление PostAction с аргументами ESimpleCollisionEditorToolAction::Duplicate. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает PostAction(ESimpleCollisionEditorToolAction::Duplicate)
```

<a id="sym-260938"></a>

## USimpleCollisionEditorToolActionProperties::Delete

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 62 · function

```
void USimpleCollisionEditorToolActionProperties::Delete()
```

Передаёт управление PostAction с аргументами ESimpleCollisionEditorToolAction::DeleteSelected. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает PostAction(ESimpleCollisionEditorToolAction::DeleteSelected)
```

<a id="sym-260939"></a>

## USimpleCollisionEditorToolActionProperties::DeleteAll

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 69 · function

```
void USimpleCollisionEditorToolActionProperties::DeleteAll()
```

Передаёт управление PostAction с аргументами ESimpleCollisionEditorToolAction::DeleteAll. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает PostAction(ESimpleCollisionEditorToolAction::DeleteAll)
```

<a id="sym-260940"></a>

## USimpleCollisionEditorToolActionProperties::AddSphere

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 76 · function

```
void USimpleCollisionEditorToolActionProperties::AddSphere()
```

Передаёт управление PostAction с аргументами ESimpleCollisionEditorToolAction::AddSphere. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает PostAction(ESimpleCollisionEditorToolAction::AddSphere)
```

<a id="sym-260941"></a>

## USimpleCollisionEditorToolActionProperties::AddBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 83 · function

```
void USimpleCollisionEditorToolActionProperties::AddBox()
```

Передаёт управление PostAction с аргументами ESimpleCollisionEditorToolAction::AddBox. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает PostAction(ESimpleCollisionEditorToolAction::AddBox)
```

<a id="sym-260942"></a>

## USimpleCollisionEditorToolActionProperties::AddCapsule

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 90 · function

```
void USimpleCollisionEditorToolActionProperties::AddCapsule()
```

Передаёт управление PostAction с аргументами ESimpleCollisionEditorToolAction::AddCapsule. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает PostAction(ESimpleCollisionEditorToolAction::AddCapsule)
```

<a id="sym-260943"></a>

## USimpleCollisionEditorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 105 · prototype

```
UE_API void USimpleCollisionEditorTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259916)

<a id="sym-260944"></a>

## USimpleCollisionEditorTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 106 · prototype

```
UE_API void USimpleCollisionEditorTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259917)

<a id="sym-260945"></a>

## USimpleCollisionEditorTool::DrawHUD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 108 · prototype

```
UE_API void USimpleCollisionEditorTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259920)

<a id="sym-260946"></a>

## USimpleCollisionEditorTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 110 · prototype

```
UE_API void USimpleCollisionEditorTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259921)

<a id="sym-260947"></a>

## USimpleCollisionEditorTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 111 · prototype

```
UE_API void USimpleCollisionEditorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259919)

<a id="sym-260948"></a>

## USimpleCollisionEditorTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 113 · function

```
bool USimpleCollisionEditorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-260949"></a>

## USimpleCollisionEditorTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 114 · function

```
bool USimpleCollisionEditorTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-260950"></a>

## USimpleCollisionEditorTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 115 · function

```
bool USimpleCollisionEditorTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-260951"></a>

## USimpleCollisionEditorTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 118 · function

```
bool USimpleCollisionEditorTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-260952"></a>

## USimpleCollisionEditorTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 129 · prototype

```
UE_API void USimpleCollisionEditorTool::RequestAction(ESimpleCollisionEditorToolAction Action)
```

[Разбор связанной реализации](symbols-0260.md#sym-259923)

<a id="sym-260953"></a>

## USimpleCollisionEditorTool::ApplyAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 130 · prototype

```
UE_API void USimpleCollisionEditorTool::ApplyAction(ESimpleCollisionEditorToolAction Action)
```

[Разбор связанной реализации](symbols-0260.md#sym-259924)

<a id="sym-260954"></a>

## USimpleCollisionEditorTool::InitializeObjectProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Physics/SimpleCollisionEditorTool.h, строка 137 · prototype

```
UE_API void USimpleCollisionEditorTool::InitializeObjectProperties(const FPhysicsDataCollection & PhysicsData,UPhysicsObjectToolPropertySet * PropSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259922)

<a id="sym-260955"></a>

## UPlaneCutToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 30 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UPlaneCutToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259925)

<a id="sym-260956"></a>

## UPlaneCutToolProperties::UPlaneCutToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 43 · function

```
UPlaneCutToolProperties::UPlaneCutToolProperties()
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-260957"></a>

## UPlaneCutOperatorFactory::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 94 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UPlaneCutOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-260958"></a>

## UPlaneCutTool::UPlaneCutTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 114 · prototype

```
UE_API UPlaneCutTool::UPlaneCutTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259926)

<a id="sym-260959"></a>

## UPlaneCutTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 116 · prototype

```
UE_API void UPlaneCutTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259927)

<a id="sym-260960"></a>

## UPlaneCutTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 117 · prototype

```
UE_API void UPlaneCutTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259936)

<a id="sym-260961"></a>

## UPlaneCutTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 119 · prototype

```
UE_API void UPlaneCutTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0260.md#sym-259930)

<a id="sym-260962"></a>

## UPlaneCutTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 121 · prototype

```
UE_API void UPlaneCutTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259939)

<a id="sym-260963"></a>

## UPlaneCutTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 122 · prototype

```
UE_API void UPlaneCutTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259938)

<a id="sym-260964"></a>

## UPlaneCutTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 124 · function

```
bool UPlaneCutTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-260965"></a>

## UPlaneCutTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 125 · function

```
bool UPlaneCutTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-260966"></a>

## UPlaneCutTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 126 · prototype

```
UE_API bool UPlaneCutTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259944)

<a id="sym-260967"></a>

## UPlaneCutTool::PostEditChangeProperty

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 129 · prototype

```
UE_API void UPlaneCutTool::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0260.md#sym-259940)

<a id="sym-260968"></a>

## UPlaneCutTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 132 · prototype

```
UE_API void UPlaneCutTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0260.md#sym-259942)

<a id="sym-260969"></a>

## UPlaneCutTool::Cut

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 149 · function

```
void UPlaneCutTool::Cut()
```

Выполняет присваивание PendingAction из EPlaneCutToolActions::Cut. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в PendingAction значение EPlaneCutToolActions::Cut
```

<a id="sym-260970"></a>

## UPlaneCutTool::FlipPlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 156 · function

```
void UPlaneCutTool::FlipPlane()
```

Выполняет присваивание PendingAction из EPlaneCutToolActions::FlipPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в PendingAction значение EPlaneCutToolActions::FlipPlane
```

<a id="sym-260971"></a>

## UPlaneCutTool::DoCut

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 180 · prototype

```
UE_API void UPlaneCutTool::DoCut()
```

[Разбор связанной реализации](symbols-0260.md#sym-259935)

<a id="sym-260972"></a>

## UPlaneCutTool::DoFlipPlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 181 · prototype

```
UE_API void UPlaneCutTool::DoFlipPlane()
```

[Разбор связанной реализации](symbols-0260.md#sym-259934)

<a id="sym-260973"></a>

## UPlaneCutTool::SetupPreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 183 · prototype

```
UE_API void UPlaneCutTool::SetupPreviews()
```

[Разбор связанной реализации](symbols-0260.md#sym-259933)

<a id="sym-260974"></a>

## UPlaneCutTool::InvalidatePreviews

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 185 · prototype

```
UE_API void UPlaneCutTool::InvalidatePreviews()
```

[Разбор связанной реализации](symbols-0260.md#sym-259943)

<a id="sym-260975"></a>

## UPlaneCutTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 187 · prototype

```
UE_API void UPlaneCutTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

[Разбор связанной реализации](symbols-0260.md#sym-259945)

<a id="sym-260976"></a>

## UPlaneCutTool::UpdateVisibility

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/PlaneCutTool.h, строка 189 · prototype

```
UE_API void UPlaneCutTool::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0260.md#sym-259941)

<a id="sym-260977"></a>

## UExtrudeMeshSelectionToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 28 · prototype

```
UE_API USingleTargetWithSelectionTool * UExtrudeMeshSelectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259947)

<a id="sym-260978"></a>

## UExtrudeMeshSelectionToolBuilder::RequiresInputSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 29 · function

```
bool UExtrudeMeshSelectionToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-260979"></a>

## UExtrudeMeshSelectionTool::UExtrudeMeshSelectionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 128 · prototype

```
UE_API UExtrudeMeshSelectionTool::UExtrudeMeshSelectionTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259951)

<a id="sym-260980"></a>

## UExtrudeMeshSelectionTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 130 · prototype

```
UE_API void UExtrudeMeshSelectionTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259952)

<a id="sym-260981"></a>

## UExtrudeMeshSelectionTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 131 · prototype

```
UE_API void UExtrudeMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0260.md#sym-259971)

<a id="sym-260982"></a>

## UExtrudeMeshSelectionTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 133 · prototype

```
UE_API void UExtrudeMeshSelectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0260.md#sym-259974)

<a id="sym-260983"></a>

## UExtrudeMeshSelectionTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 134 · prototype

```
UE_API void UExtrudeMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0260.md#sym-259975)

<a id="sym-260984"></a>

## UExtrudeMeshSelectionTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 136 · function

```
bool UExtrudeMeshSelectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–136

```
136 Возвращает true
```

<a id="sym-260985"></a>

## UExtrudeMeshSelectionTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 137 · function

```
bool UExtrudeMeshSelectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 137–137

```
137 Возвращает true
```

<a id="sym-260986"></a>

## UExtrudeMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 140 · prototype

```
UE_API FBox UExtrudeMeshSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0260.md#sym-259976)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-260987"></a>

## UExtrudeMeshSelectionTool::GetTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 142 · prototype

```
UE_API FTransform UExtrudeMeshSelectionTool::GetTransform() const
```

[Разбор связанной реализации](symbols-0260.md#sym-259977)

<a id="sym-260988"></a>

## UExtrudeMeshSelectionTool::SetTransform

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 143 · prototype

```
UE_API void UExtrudeMeshSelectionTool::SetTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0260.md#sym-259978)

<a id="sym-260989"></a>

## UExtrudeMeshSelectionTool::UpdateVisualizationSettings

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 182 · prototype

```
UE_API void UExtrudeMeshSelectionTool::UpdateVisualizationSettings()
```

[Разбор связанной реализации](symbols-0260.md#sym-259981)

<a id="sym-260990"></a>

## UExtrudeMeshSelectionTool::Initialize_GizmoMechanic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 184 · prototype

```
UE_API void UExtrudeMeshSelectionTool::Initialize_GizmoMechanic()
```

[Разбор связанной реализации](symbols-0260.md#sym-259979)

<a id="sym-260991"></a>

## UExtrudeMeshSelectionTool::GizmoTransformChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 192 · prototype

```
UE_API void UExtrudeMeshSelectionTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0260.md#sym-259980)

<a id="sym-260992"></a>

## UExtrudeMeshSelectionTool::UpdateInteractionMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/ExtrudeMeshSelectionTool.h, строка 194 · prototype

```
UE_API void UExtrudeMeshSelectionTool::UpdateInteractionMode(EExtrudeMeshSelectionInteractionMode InteractionMode)
```

[Разбор связанной реализации](symbols-0260.md#sym-259982)

<a id="sym-260993"></a>

## UOffsetMeshSelectionToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 26 · prototype

```
UE_API USingleTargetWithSelectionTool * UOffsetMeshSelectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0260.md#sym-259983)

<a id="sym-260994"></a>

## UOffsetMeshSelectionToolBuilder::RequiresInputSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 27 · function

```
bool UOffsetMeshSelectionToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-260995"></a>

## UOffsetMeshSelectionTool::UOffsetMeshSelectionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 121 · prototype

```
UE_API UOffsetMeshSelectionTool::UOffsetMeshSelectionTool()
```

[Разбор связанной реализации](symbols-0260.md#sym-259987)

<a id="sym-260996"></a>

## UOffsetMeshSelectionTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 123 · prototype

```
UE_API void UOffsetMeshSelectionTool::Setup()
```

[Разбор связанной реализации](symbols-0260.md#sym-259988)

<a id="sym-260997"></a>

## UOffsetMeshSelectionTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 124 · prototype

```
UE_API void UOffsetMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0261.md#sym-260005)

<a id="sym-260998"></a>

## UOffsetMeshSelectionTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 126 · prototype

```
UE_API void UOffsetMeshSelectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0261.md#sym-260008)

<a id="sym-260999"></a>

## UOffsetMeshSelectionTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 127 · prototype

```
UE_API void UOffsetMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0261.md#sym-260009)

<a id="sym-261000"></a>

## UOffsetMeshSelectionTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Public/Polymodeling/OffsetMeshSelectionTool.h, строка 129 · function

```
bool UOffsetMeshSelectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

