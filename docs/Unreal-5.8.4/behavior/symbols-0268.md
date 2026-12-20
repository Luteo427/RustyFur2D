# Записи 267001–268000

[По модулям](README.md) · [Предыдущий том](symbols-0267.md) · [Следующий том](symbols-0269.md)

<a id="sym-267001"></a>

## FMeshResizingToolActionCommandBindings::UnbindActiveCommands

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.h, строка 48 · prototype

```
void FMeshResizingToolActionCommandBindings::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266995)

<a id="sym-267002"></a>

## FMeshResizingToolActionCommandBindings::BindCommandsForCurrentTool

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshResizingToolActionCommandBindings.h, строка 49 · prototype

```
void FMeshResizingToolActionCommandBindings::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

[Разбор связанной реализации](symbols-0267.md#sym-266996)

<a id="sym-267003"></a>

## UE::MeshResizing::Private::PseudoRandomColor

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 28 · function

```
FLinearColor UE::MeshResizing::Private::PseudoRandomColor(int32 NumColorRotations)
```

AST · строки 28–38

```
30 Объявляет — constexpr uint8 Spread = 157;
31 Объявляет — uint8 Seed = Spread;
32 Записывает в NumColorRotations значение FMath::Abs(NumColorRotations)
33 Цикл — for (int32 Rotation = 0; Rotation < NumColorRotations; ++Rotation)
35   Обновляет Seed операцией += с Spread
37 Возвращает FLinearColor::MakeFromHSV8(Seed, 180, 140)
```

<a id="sym-267004"></a>

## UE::MeshResizing::Private::DrawText

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 40 · function

```
void UE::MeshResizing::Private::DrawText(FCanvas * Canvas,const FSceneView * SceneView,const FVector & Pos,const FString & Text,const FLinearColor & Color,const float Scale=1.f)
```

AST · строки 40–55

```
42 Если (Canvas && SceneView)
44   Объявляет — FVector2D PixelLocation;
45   Если (SceneView->WorldToPixel(Pos, PixelLocation))
48     Объявляет — const float DPIScale = Canvas->GetDPIScale();
49     Объявляет — FCanvasTextItem TextItem(PixelLocation / DPIScale, FText::FromString(Text), GEngine->GetSmallFont(), Color);
50     Записывает в TextItem.Scale значение FVector2D::UnitVector * Scale
51     Вызывает TextItem.EnableShadow(FLinearColor::Black)
52     Вызывает TextItem.Draw(Canvas)
```

<a id="sym-267005"></a>

## UMeshWrapLandmarkSelectionMechanic::UpdateSelection

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 60 · function

```
bool UMeshWrapLandmarkSelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

AST · строки 60–102

```
62 Объявляет — using namespace UE::Geometry;
63 Если (bCtrlToggle)
66   Если (const UMeshWrapLandmarkSelectionTool* const SelectionTool = Cast<UMeshWrapLandmarkSelectionTool>(ParentTool))
68     Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
70     Вызывает UE::Geometry::Normalize(LocalRay.Direction)
72     Объявляет — const FGroupTopologySelection PreviousSelection = PersistentSelection;
74     Объявляет — FVector3d LocalPosition, LocalNormal;
75     Объявляет — FGroupTopologySelection Selection;
76     Объявляет — FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings(CameraState.bIsOrthographic);
77     Если (TopoSelector->FindSelectedElement(TopoSelectorSettings, LocalRay, Selection, LocalPosition, LocalNormal) && Selection.SelectedCornerIDs.Num() == 1)
79       Объявляет — const int32 SelectedCornerID = Selection.GetASelectedCornerID();
80       Объявляет — const int32 LandmarkIndex = SelectionTool->GetFirstLandmarkWithID(SelectedCornerID);
81       Если (LandmarkIndex != INDEX_NONE)
83         Записывает в LocalHitPositionOut значение LocalPosition
84         Записывает в LocalHitNormalOut значение LocalNormal
86         Если (PersistentSelection != Selection || bHadCtrlOnSelection != bCtrlToggle)
88           Записывает в bHadCtrlOnSelection значение bCtrlToggle
89           Записывает в PersistentSelection значение Selection
90           Операция — SelectionTimestamp++
91           Вызывает OnSelectionChanged.Broadcast()
92           Возвращает true
97   Возвращает false
99 Записывает в bHadCtrlOnSelection значение false
100 Записывает в bHadShiftOnSelection значение bShiftToggle
101 Возвращает UPolygonSelectionMechanic::UpdateSelection(WorldRay, LocalHitPositionOut, LocalHitNormalOut)
```

<a id="sym-267006"></a>

## UMeshWrapLandmarkSelectionTool::InitializeSculptMeshFromTarget

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 108 · function

```
void UMeshWrapLandmarkSelectionTool::InitializeSculptMeshFromTarget()
```

AST · строки 108–151

```
110 Объявляет — using namespace UE::Geometry;
117 Если (PreviewMesh)
119   Вызывает PreviewMesh->Disconnect()
121 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this, TEXT("PreviewMesh"))
122 Вызывает PreviewMesh->CreateInWorld(GetTargetWorld(), FTransform::Identity)
124 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, Target)
127 Записывает в PreviewMesh->bBuildSpatialDataStructure значение true
130 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
131 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
135 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial"));
136 Если (Material != nullptr)
138   Если (UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, GetToolManager()))
140     Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), FLinearColor::Yellow)
141     Вызывает PreviewMesh->SetSecondaryRenderMaterial(MatInstance)
145 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
146 Вызывает PreviewMesh->UpdatePreview(UE::ToolTarget::GetDynamicMeshCopy(Target))
147 Вызывает PreviewMesh->SetVisible(true)
150 Вызывает UE::ToolTarget::HideSourceObject(Target)
```

<a id="sym-267007"></a>

## UMeshWrapLandmarkSelectionTool::Setup

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 155 · function

```
void UMeshWrapLandmarkSelectionTool::Setup()
```

AST · строки 155–277

```
157 Объявляет — using namespace UE::Geometry;
159 Вызывает InitializeSculptMeshFromTarget()
165 Записывает в SelectionMechanic значение NewObject<UMeshWrapLandmarkSelectionMechanic>(this)
166 Записывает в SelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
167 Вызывает SelectionMechanic->Setup(this)
168 Вызывает SelectionMechanic->Properties->RestoreProperties(this)
169 Записывает в SelectionMechanic->Properties->bDisplayPolygroupReliantControls значение false
171 Записывает в SelectionMechanic->Properties->bCanSelectVertices значение true
172 Записывает в SelectionMechanic->Properties->bCanSelectEdges значение false
173 Записывает в SelectionMechanic->Properties->bCanSelectFaces значение false
174 Записывает в SelectionMechanic->Properties->bSelectVertices значение true
175 Записывает в SelectionMechanic->Properties->bSelectEdges значение false
176 Записывает в SelectionMechanic->Properties->bSelectFaces значение false
178 Записывает в SelectionMechanic->Properties->SelectionDragTool значение EMeshTopologySelectionMechanicDragTool::None
180 Вызывает SelectionMechanic->SetShowEdges(false)
181 Вызывает SelectionMechanic->SetShowSelectableCorners(false)
183 Записывает в SelectionMechanic->PolyEdgesRenderer.DepthBias значение 0.01f
184 Записывает в SelectionMechanic->PolyEdgesRenderer.LineThickness значение 1.0f
185 Записывает в SelectionMechanic->PolyEdgesRenderer.PointSize значение 2.0f
187 Записывает в SelectionMechanic->SelectionRenderer.DepthBias значение 0.01f
188 Записывает в SelectionMechanic->SelectionRenderer.LineThickness значение 1.0f
189 Записывает в SelectionMechanic->SelectionRenderer.PointSize значение 2.0f
191 Вызывает SelectionMechanic->OnSelectionChanged.AddWeakLambda(this, [this]() { UpdateLandmarkFromSelection(); })
197 Вызывает SelectionMechanic->SetShouldAddToSelectionFunc([]() { return false; })
198 Вызывает SelectionMechanic->SetShouldRemoveFromSelectionFunc([]() { return false; })
201 Вызывает PreviewMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { Topology = MakeUnique<FTriangleGroupTopology>(&Mesh, true); SelectionMechanic->Initialize(&Mesh, FTransform3d(), GetTargetWorld(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); }); })
217 Записывает в ToolProperties значение NewObject<UMeshWrapLandmarkSelectionToolProperties>()
218 Вызывает ToolProperties->WatchProperty(ToolProperties->bShowVertices, [this](bool bNewShowVertices) { SelectionMechanic->SetShowSelectableCorners(bNewShowVertices); })
223 Вызывает ToolProperties->WatchProperty(ToolProperties->bShowEdges, [this](bool bNewShowEdges) { SelectionMechanic->SetShowEdges(bNewShowEdges); })
231 Вызывает ToolProperties->RestoreProperties(this)
234 Вызывает SetPropertiesFromSelectedNode()
235 Если (SelectionNodeToUpdate)
237   Записывает в SelectionNodeToUpdate->bCanDebugDraw значение false
240 Вызывает ToolProperties->WatchProperty(ToolProperties->Landmarks, [this](const TArray<FMeshWrapToolLandmark>& NewLandmarks) { auto SameLandmarkAsNode = [this]() -> bool { if (SelectionNodeToUpdate == nullptr || ToolProperties == nullptr) { return false; } if (ToolProperties->Landmarks.Num() != SelectionNodeToUpdate->Landmarks.Num()) { return false; } const int32 NumLandmarks = ToolProperties->Landmarks.Num(); for (int32 Idx = 0; Idx < NumLandmarks; ++Idx) { const FMeshWrapToolLandmark& ToolLandmark = ToolProperties->Landmarks[Idx]; const FMeshWrapLandmark& NodeLandmark = SelectionNodeToUpdate->Landmarks[Idx]; if (ToolLandmark.Identifier != NodeLandmark.Identifier) { return false; } if (ToolLandmark.VertexIndex != NodeLandmark.VertexIndex) { return false; } } return true; }; bAnyChangeMade = !SameLandmarkAsNode(); })
271 Вызывает ToolProperties->WatchProperty(ToolProperties->CurrentEditableLandmark, [this](int32 NewCurrentEditableLandmark) { SetCurrentEditableLandmark(NewCurrentEditableLandmark); })
276 Вызывает AddToolPropertySource(ToolProperties)
```

<a id="sym-267008"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00102

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 192 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00102()
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Вызывает UpdateLandmarkFromSelection()
```

<a id="sym-267009"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00202

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 197 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00202()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Возвращает false
```

<a id="sym-267010"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00302

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 198 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00302()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — []
198 Возвращает false
```

<a id="sym-267011"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00402

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 202 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 202–210

```
201 Захват лямбды — [this]
203 Записывает в Topology значение MakeUnique<FTriangleGroupTopology>(&Mesh, true)
205 Вызывает SelectionMechanic->Initialize(&Mesh, FTransform3d(), GetTargetWorld(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); })
```

<a id="sym-267012"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00402::__anon2194ebd00502

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 209 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00402::__anon2194ebd00502()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [this]
209 Возвращает PreviewMesh->GetSpatial()
```

<a id="sym-267013"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00602

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 219 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00602(bool bNewShowVertices)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [this]
220 Вызывает SelectionMechanic->SetShowSelectableCorners(bNewShowVertices)
```

<a id="sym-267014"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00702

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 224 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00702(bool bNewShowEdges)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this]
225 Вызывает SelectionMechanic->SetShowEdges(bNewShowEdges)
```

<a id="sym-267015"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00802

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 242 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00802(const TArray<FMeshWrapToolLandmark>& NewLandmarks)
```

Лямбда AST · строки 242–270

```
241 Захват лямбды — [this]
243 Объявляет — auto SameLandmarkAsNode = [this]() -> bool { if (SelectionNodeToUpdate == nullptr || ToolProperties == nullptr) { return false; } if (ToolProperties->Landmarks.Num() != SelectionNodeToUpdate->Landmarks.Num()) { return false; } const int32 NumLandmarks = ToolProperties->Landmarks.Num(); for (int32 Idx = 0; Idx < NumLandmarks; ++Idx) { const FMeshWrapToolLandmark& ToolLandmark = ToolProperties->Landmarks[Idx]; const FMeshWrapLandmark& NodeLandmark = SelectionNodeToUpdate->Landmarks[Idx]; if (ToolLandmark.Identifier != NodeLandmark.Identifier) { return false; } if (ToolLandmark.VertexIndex != NodeLandmark.VertexIndex) { return false; } } return true; };
269 Записывает в bAnyChangeMade значение !SameLandmarkAsNode()
```

<a id="sym-267016"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00802::__anon2194ebd00902

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 244 · function

```
bool UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00802::__anon2194ebd00902()
```

Лямбда AST · строки 244–268

```
243 Захват лямбды — [this]
245 Если (SelectionNodeToUpdate == nullptr || ToolProperties == nullptr)
247   Возвращает false
249 Если (ToolProperties->Landmarks.Num() != SelectionNodeToUpdate->Landmarks.Num())
251   Возвращает false
253 Объявляет — const int32 NumLandmarks = ToolProperties->Landmarks.Num();
254 Цикл — for (int32 Idx = 0; Idx < NumLandmarks; ++Idx)
256   Объявляет — const FMeshWrapToolLandmark& ToolLandmark = ToolProperties->Landmarks[Idx];
257   Объявляет — const FMeshWrapLandmark& NodeLandmark = SelectionNodeToUpdate->Landmarks[Idx];
258   Если (ToolLandmark.Identifier != NodeLandmark.Identifier)
260     Возвращает false
262   Если (ToolLandmark.VertexIndex != NodeLandmark.VertexIndex)
264     Возвращает false
267 Возвращает true
```

<a id="sym-267017"></a>

## UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00a02

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 272 · function

```
UMeshWrapLandmarkSelectionTool::Setup::__anon2194ebd00a02(int32 NewCurrentEditableLandmark)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [this]
273 Вызывает SetCurrentEditableLandmark(NewCurrentEditableLandmark)
```

<a id="sym-267018"></a>

## UMeshWrapLandmarkSelectionTool::SetPropertiesFromSelectedNode

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 279 · function

```
void UMeshWrapLandmarkSelectionTool::SetPropertiesFromSelectedNode()
```

AST · строки 279–295

```
281 Вызывает ToolProperties->Landmarks.Reset()
283 Записывает в SelectionNodeToUpdate значение DataflowContextObject->GetSelectedNodeOfType<FMeshWrapLandmarksNode>()
284 Если (ensure(SelectionNodeToUpdate))
286   Вызывает ToolProperties->Landmarks.SetNum(SelectionNodeToUpdate->Landmarks.Num())
287   Цикл — for (int32 Index = 0; Index < SelectionNodeToUpdate->Landmarks.Num(); ++Index)
289     Записывает в ToolProperties->Landmarks[Index].Identifier значение SelectionNodeToUpdate->Landmarks[Index].Identifier
290     Записывает в ToolProperties->Landmarks[Index].VertexIndex значение SelectionNodeToUpdate->Landmarks[Index].VertexIndex
294 Записывает в ToolProperties->CurrentEditableLandmark значение INDEX_NONE
```

<a id="sym-267019"></a>

## UMeshWrapLandmarkSelectionTool::GetFirstLandmarkWithID

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 297 · function

```
int32 UMeshWrapLandmarkSelectionTool::GetFirstLandmarkWithID(const int32 Id) const
```

AST · строки 297–312

```
299 Если (Id == INDEX_NONE)
302   Возвращает INDEX_NONE
304 Цикл — for (int32 Index = 0; Index < ToolProperties->Landmarks.Num(); ++Index)
306   Если (ToolProperties->Landmarks[Index].VertexIndex == Id)
308     Возвращает Index
311 Возвращает INDEX_NONE
```

<a id="sym-267020"></a>

## UMeshWrapLandmarkSelectionTool::SetCurrentEditableLandmark

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 314 · function

```
void UMeshWrapLandmarkSelectionTool::SetCurrentEditableLandmark(int32 Index)
```

AST · строки 314–334

```
316 Если (ToolProperties->CurrentEditableLandmark != Index)
318   Записывает в ToolProperties->CurrentEditableLandmark значение ToolProperties->Landmarks.IsValidIndex(Index) ? Index : INDEX_NONE
319   Если (ToolProperties->CurrentEditableLandmark != INDEX_NONE)
322     Объявляет — FGroupTopologySelection LandmarkSelection;
323     Вызывает PreviewMesh->ProcessMesh([this, &LandmarkSelection](const UE::Geometry::FDynamicMesh3& Mesh) { if (Mesh.IsVertex(ToolProperties->Landmarks[ToolProperties->CurrentEditableLandmark].VertexIndex)) { LandmarkSelection.SelectedCornerIDs = TSet<int32>({ ToolProperties->Landmarks[ToolProperties->CurrentEditableLandmark].VertexIndex }); } })
330     Объявляет — constexpr bool bBroadcastChange = false;
331     Вызывает SelectionMechanic->SetSelection(LandmarkSelection, bBroadcastChange)
```

<a id="sym-267021"></a>

## UMeshWrapLandmarkSelectionTool::SetCurrentEditableLandmark::__anon2194ebd00b02

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 324 · function

```
UMeshWrapLandmarkSelectionTool::SetCurrentEditableLandmark::__anon2194ebd00b02(const UE::Geometry::FDynamicMesh3& Mesh)
```

Лямбда AST · строки 324–329

```
323 Захват лямбды — [this, &LandmarkSelection]
325 Если (Mesh.IsVertex(ToolProperties->Landmarks[ToolProperties->CurrentEditableLandmark].VertexIndex))
327   Записывает в LandmarkSelection.SelectedCornerIDs значение TSet<int32>({ ToolProperties->Landmarks[ToolProperties->CurrentEditableLandmark].VertexIndex })
```

<a id="sym-267022"></a>

## UMeshWrapLandmarkSelectionTool::UpdateLandmarkFromSelection

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 336 · function

```
void UMeshWrapLandmarkSelectionTool::UpdateLandmarkFromSelection()
```

AST · строки 336–377

```
338 Объявляет — const UE::Geometry::FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
339 Объявляет — const int32 SelectedCornerID = Selection.GetASelectedCornerID();
340 Если (SelectionMechanic->GetHadCtrlOnSelection())
342   Объявляет — const int32 LandmarkIndex = GetFirstLandmarkWithID(SelectedCornerID);
343   Если (ToolProperties->Landmarks.IsValidIndex(LandmarkIndex))
345     Вызывает SetCurrentEditableLandmark(LandmarkIndex)
348 Иначе
350   Объявляет — bool bIsValidVertex = false;
351   Если (SelectedCornerID != INDEX_NONE)
353     Вызывает PreviewMesh->ProcessMesh([this, SelectedCornerID, &bIsValidVertex](const UE::Geometry::FDynamicMesh3& Mesh) { bIsValidVertex = Mesh.IsVertex(SelectedCornerID); })
359   Если (SelectionMechanic->GetHadShiftOnSelection() || !ToolProperties->Landmarks.IsValidIndex(ToolProperties->CurrentEditableLandmark))
361     Если (bIsValidVertex)
364       Записывает в bAnyChangeMade значение true
365       Объявляет — FMeshWrapToolLandmark& NewLandmark = ToolProperties->Landmarks.AddDefaulted_GetRef();
366       Записывает в NewLandmark.Identifier значение TEXT("NewLandmark_") + FString::FromInt(ToolProperties->Landmarks.Num()-1)
367       Записывает в NewLandmark.VertexIndex значение SelectedCornerID
368       Записывает в ToolProperties->CurrentEditableLandmark значение ToolProperties->Landmarks.Num() - 1
371   Иначе
373     Записывает в bAnyChangeMade значение true
374     Записывает в ToolProperties->Landmarks[ToolProperties->CurrentEditableLandmark].VertexIndex значение bIsValidVertex ? SelectedCornerID : INDEX_NONE
```

<a id="sym-267023"></a>

## UMeshWrapLandmarkSelectionTool::UpdateLandmarkFromSelection::__anon2194ebd00c02

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 354 · function

```
UMeshWrapLandmarkSelectionTool::UpdateLandmarkFromSelection::__anon2194ebd00c02(const UE::Geometry::FDynamicMesh3& Mesh)
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [this, SelectedCornerID, &bIsValidVertex]
355 Записывает в bIsValidVertex значение Mesh.IsVertex(SelectedCornerID)
```

<a id="sym-267024"></a>

## UMeshWrapLandmarkSelectionTool::OnShutdown

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 379 · function

```
void UMeshWrapLandmarkSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 379–410

```
381 Если (ShutdownType == EToolShutdownType::Accept && CanAccept())
383   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshWrapLandmarkSelectionToolTransactionName", "Mesh Wrap Landmark"))
384   Вызывает UpdateSelectedNode()
385   Вызывает GetToolManager()->EndUndoTransaction()
387   Если (SelectionNodeToUpdate)
389     Вызывает SelectionNodeToUpdate->Invalidate()
393 Вызывает SelectionMechanic->Properties->SaveProperties(this)
394 Вызывает ToolProperties->SaveProperties(this)
396 Если (PreviewMesh != nullptr)
398   Вызывает UE::ToolTarget::ShowSourceObject(Target)
399   Вызывает PreviewMesh->Disconnect()
400   Записывает в PreviewMesh значение nullptr
403 Вызывает SelectionMechanic->Shutdown()
405 Вызывает Topology.Reset()
406 Если (SelectionNodeToUpdate)
408   Записывает в SelectionNodeToUpdate->bCanDebugDraw значение true
```

<a id="sym-267025"></a>

## UMeshWrapLandmarkSelectionTool::Render

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 412 · function

```
void UMeshWrapLandmarkSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 412–434

```
414 Вызывает check(PreviewMesh)
415 Вызывает check(RenderAPI)
417 Вызывает SelectionMechanic->Render(RenderAPI)
420 Объявляет — FPrimitiveDrawInterface* const PDI = RenderAPI->GetPrimitiveDrawInterface();
421 Вызывает PreviewMesh->ProcessMesh([this, PDI](const UE::Geometry::FDynamicMesh3& Mesh) { for (int32 Index = 0; Index < ToolProperties->Landmarks.Num(); ++Index) { if (Mesh.IsVertex(ToolProperties->Landmarks[Index].VertexIndex)) { if (Index != ToolProperties->CurrentEditableLandmark) { PDI->DrawPoint(Mesh.GetVertexRef(ToolProperties->Landmarks[Index].VertexIndex), UE::MeshResizing::Private::PseudoRandomColor(Index), 10.f, SDPG_World); } } } })
```

<a id="sym-267026"></a>

## UMeshWrapLandmarkSelectionTool::Render::__anon2194ebd00d02

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 422 · function

```
UMeshWrapLandmarkSelectionTool::Render::__anon2194ebd00d02(const UE::Geometry::FDynamicMesh3& Mesh)
```

Лямбда AST · строки 422–433

```
421 Захват лямбды — [this, PDI]
423 Цикл — for (int32 Index = 0; Index < ToolProperties->Landmarks.Num(); ++Index)
425   Если (Mesh.IsVertex(ToolProperties->Landmarks[Index].VertexIndex))
427     Если (Index != ToolProperties->CurrentEditableLandmark)
429       Вызывает PDI->DrawPoint(Mesh.GetVertexRef(ToolProperties->Landmarks[Index].VertexIndex), UE::MeshResizing::Private::PseudoRandomColor(Index), 10.f, SDPG_World)
```

<a id="sym-267027"></a>

## UMeshWrapLandmarkSelectionTool::DrawHUD

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 436 · function

```
void UMeshWrapLandmarkSelectionTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 436–459

```
438 Вызывает check(RenderAPI)
439 Вызывает check(Canvas)
441 Вызывает SelectionMechanic->DrawHUD(Canvas, RenderAPI)
443 Объявляет — static const FLinearColor SelectionColor = UE::Geometry::LinearColors::Gold3f();
445 Если (const FSceneView* const SceneView = RenderAPI->GetSceneView())
447   Вызывает PreviewMesh->ProcessMesh([this, Canvas, SceneView](const UE::Geometry::FDynamicMesh3& Mesh) { for (int32 Index = 0; Index < ToolProperties->Landmarks.Num(); ++Index) { if (Mesh.IsVertex(ToolProperties->Landmarks[Index].VertexIndex)) { UE::MeshResizing::Private::DrawText(Canvas, SceneView, Mesh.GetVertexRef(ToolProperties->Landmarks[Index].VertexIndex), FString::FromInt(Index) + FString(" ") + ToolProperties->Landmarks[Index].Identifier, Index == ToolProperties->CurrentEditableLandmark ? SelectionColor : UE::MeshResizing::Private::PseudoRandomColor(Index)); } } })
```

<a id="sym-267028"></a>

## UMeshWrapLandmarkSelectionTool::DrawHUD::__anon2194ebd00e02

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 448 · function

```
UMeshWrapLandmarkSelectionTool::DrawHUD::__anon2194ebd00e02(const UE::Geometry::FDynamicMesh3& Mesh)
```

Лямбда AST · строки 448–457

```
447 Захват лямбды — [this, Canvas, SceneView]
449 Цикл — for (int32 Index = 0; Index < ToolProperties->Landmarks.Num(); ++Index)
451   Если (Mesh.IsVertex(ToolProperties->Landmarks[Index].VertexIndex))
453     Вызывает UE::MeshResizing::Private::DrawText(Canvas, SceneView, Mesh.GetVertexRef(ToolProperties->Landmarks[Index].VertexIndex), FString::FromInt(Index) + FString(" ") + ToolProperties->Landmarks[Index].Identifier, Index == ToolProperties->CurrentEditableLandmark ? SelectionColor : UE::MeshResizing::Private::PseudoRandomColor(Index))
```

<a id="sym-267029"></a>

## UMeshWrapLandmarkSelectionTool::CanAccept

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 461 · function

```
bool UMeshWrapLandmarkSelectionTool::CanAccept() const
```

AST · строки 461–464

```
463 Возвращает bAnyChangeMade
```

<a id="sym-267030"></a>

## UMeshWrapLandmarkSelectionTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 466 · function

```
FBox UMeshWrapLandmarkSelectionTool::GetWorldSpaceFocusBox()
```

AST · строки 466–470

```
468 Объявляет — static constexpr bool bWorld = true;
469 Возвращает FBox(SelectionMechanic->GetSelectionBounds(bWorld))
```

<a id="sym-267031"></a>

## UMeshWrapLandmarkSelectionTool::SetDataflowContextObject

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 472 · function

```
void UMeshWrapLandmarkSelectionTool::SetDataflowContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

Выполняет присваивание DataflowContextObject из InDataflowContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 472–475

```
474 Записывает в DataflowContextObject значение InDataflowContextObject
```

<a id="sym-267032"></a>

## UMeshWrapLandmarkSelectionTool::UpdateSelectedNode

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 477 · function

```
void UMeshWrapLandmarkSelectionTool::UpdateSelectedNode()
```

AST · строки 477–497

```
479 Если (ensureMsgf(SelectionNodeToUpdate, TEXT("Expected non-null pointer to Selection Node")))
482   Если (UDataflow* const Dataflow = DataflowContextObject->GetDataflowAsset())
484     Вызывает GetToolManager()->GetContextTransactionsAPI()->AppendChange(Dataflow, FMeshWrapLandmarksNode::MakeSelectedNodeChange(*SelectionNodeToUpdate), LOCTEXT("MeshWrapLandmarkUpdate", "Update Mesh Wrap Landmarks Node"))
489   Вызывает SelectionNodeToUpdate->Landmarks.SetNum(ToolProperties->Landmarks.Num())
490   Цикл — for (int32 Index = 0; Index < ToolProperties->Landmarks.Num(); ++Index)
492     Записывает в SelectionNodeToUpdate->Landmarks[Index].Identifier значение ToolProperties->Landmarks[Index].Identifier
493     Записывает в SelectionNodeToUpdate->Landmarks[Index].VertexIndex значение ToolProperties->Landmarks[Index].VertexIndex
```

<a id="sym-267033"></a>

## UMeshWrapLandmarkSelectionToolBuilder::GetSupportedConstructionViewModes

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 501 · function

```
void UMeshWrapLandmarkSelectionToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 501–503

```
502 Пустое тело функции.
```

<a id="sym-267034"></a>

## UMeshWrapLandmarkSelectionToolBuilder::CanBuildTool

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 505 · function

```
bool UMeshWrapLandmarkSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 505–513

```
507 Если (UDataflowContextObject* const DataflowContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
509   Возвращает DataflowContextObject->GetSelectedNodeOfType<FMeshWrapLandmarksNode>() != nullptr && SceneState.TargetManager != nullptr &&(SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1)
512 Возвращает false
```

<a id="sym-267035"></a>

## UMeshWrapLandmarkSelectionToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 515 · function

```
const FToolTargetTypeRequirements & UMeshWrapLandmarkSelectionToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 515–519

```
517 Объявляет — static FToolTargetTypeRequirements TypeRequirements(UPrimitiveComponentBackedTarget::StaticClass());
518 Возвращает TypeRequirements
```

<a id="sym-267036"></a>

## UMeshWrapLandmarkSelectionToolBuilder::BuildTool

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.cpp, строка 523 · function

```
UInteractiveTool * UMeshWrapLandmarkSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 523–537

```
525 Объявляет — UMeshWrapLandmarkSelectionTool* const NewTool = NewObject<UMeshWrapLandmarkSelectionTool>(SceneState.ToolManager);
527 Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
528 Вызывает NewTool->SetTarget(Target)
529 Вызывает NewTool->SetWorld(SceneState.World)
531 Если (UDataflowContextObject* const DataflowContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
533   Вызывает NewTool->SetDataflowContextObject(DataflowContextObject)
536 Возвращает NewTool
```

<a id="sym-267037"></a>

## UMeshWrapLandmarkSelectionMechanic::UpdateSelection

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 27 · prototype

```
bool UMeshWrapLandmarkSelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

[Разбор связанной реализации](symbols-0268.md#sym-267005)

<a id="sym-267038"></a>

## UMeshWrapLandmarkSelectionMechanic::GetHadShiftOnSelection

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 29 · function

```
bool UMeshWrapLandmarkSelectionMechanic::GetHadShiftOnSelection() const
```

AST · строки 29–29

```
29 Возвращает bHadShiftOnSelection
```

<a id="sym-267039"></a>

## UMeshWrapLandmarkSelectionMechanic::GetHadCtrlOnSelection

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 30 · function

```
bool UMeshWrapLandmarkSelectionMechanic::GetHadCtrlOnSelection() const
```

AST · строки 30–30

```
30 Возвращает bHadCtrlOnSelection
```

<a id="sym-267040"></a>

## FMeshWrapToolLandmark::GENERATED_USTRUCT_BODY

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 43 · prototype

```
FMeshWrapToolLandmark::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-267041"></a>

## FMeshWrapToolLandmark::operator ==

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 52 · function

```
bool FMeshWrapToolLandmark::operator ==(const FMeshWrapToolLandmark & Other) const
```

AST · строки 52–55

```
54 Возвращает Identifier == Other.Identifier && VertexIndex == Other.VertexIndex
```

<a id="sym-267042"></a>

## UMeshWrapLandmarkSelectionTool::GetFirstLandmarkWithID

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 88 · prototype

```
int32 UMeshWrapLandmarkSelectionTool::GetFirstLandmarkWithID(const int32 Id) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267019)

<a id="sym-267043"></a>

## UMeshWrapLandmarkSelectionTool::Setup

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 94 · prototype

```
void UMeshWrapLandmarkSelectionTool::Setup()
```

[Разбор связанной реализации](symbols-0268.md#sym-267007)

<a id="sym-267044"></a>

## UMeshWrapLandmarkSelectionTool::OnShutdown

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 95 · prototype

```
void UMeshWrapLandmarkSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0268.md#sym-267024)

<a id="sym-267045"></a>

## UMeshWrapLandmarkSelectionTool::Render

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 96 · prototype

```
void UMeshWrapLandmarkSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0268.md#sym-267025)

<a id="sym-267046"></a>

## UMeshWrapLandmarkSelectionTool::DrawHUD

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 97 · prototype

```
void UMeshWrapLandmarkSelectionTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0268.md#sym-267027)

<a id="sym-267047"></a>

## UMeshWrapLandmarkSelectionTool::HasCancel

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 99 · function

```
bool UMeshWrapLandmarkSelectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-267048"></a>

## UMeshWrapLandmarkSelectionTool::HasAccept

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 100 · function

```
bool UMeshWrapLandmarkSelectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-267049"></a>

## UMeshWrapLandmarkSelectionTool::CanAccept

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 101 · prototype

```
bool UMeshWrapLandmarkSelectionTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267029)

<a id="sym-267050"></a>

## UMeshWrapLandmarkSelectionTool::GetWorldSpaceFocusBox

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 104 · prototype

```
FBox UMeshWrapLandmarkSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0268.md#sym-267030)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-267051"></a>

## UMeshWrapLandmarkSelectionTool::SetDataflowContextObject

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 106 · prototype

```
void UMeshWrapLandmarkSelectionTool::SetDataflowContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

[Разбор связанной реализации](symbols-0268.md#sym-267031)

<a id="sym-267052"></a>

## UMeshWrapLandmarkSelectionTool::UpdateSelectedNode

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 108 · prototype

```
void UMeshWrapLandmarkSelectionTool::UpdateSelectedNode()
```

[Разбор связанной реализации](symbols-0268.md#sym-267032)

<a id="sym-267053"></a>

## UMeshWrapLandmarkSelectionTool::InitializeSculptMeshFromTarget

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 109 · prototype

```
void UMeshWrapLandmarkSelectionTool::InitializeSculptMeshFromTarget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267006)

<a id="sym-267054"></a>

## UMeshWrapLandmarkSelectionTool::SetPropertiesFromSelectedNode

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 110 · prototype

```
void UMeshWrapLandmarkSelectionTool::SetPropertiesFromSelectedNode()
```

[Разбор связанной реализации](symbols-0268.md#sym-267018)

<a id="sym-267055"></a>

## UMeshWrapLandmarkSelectionTool::SetCurrentEditableLandmark

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 111 · prototype

```
void UMeshWrapLandmarkSelectionTool::SetCurrentEditableLandmark(int32 Index)
```

[Разбор связанной реализации](symbols-0268.md#sym-267020)

<a id="sym-267056"></a>

## UMeshWrapLandmarkSelectionTool::UpdateLandmarkFromSelection

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 112 · prototype

```
void UMeshWrapLandmarkSelectionTool::UpdateLandmarkFromSelection()
```

[Разбор связанной реализации](symbols-0268.md#sym-267022)

<a id="sym-267057"></a>

## UMeshWrapLandmarkSelectionToolBuilder::GetSupportedConstructionViewModes

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 145 · prototype

```
UE_API void UMeshWrapLandmarkSelectionToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267033)

Комментарий исходника

```
IDataflowEditorToolBuilder
```

<a id="sym-267058"></a>

## UMeshWrapLandmarkSelectionToolBuilder::CanBuildTool

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 148 · prototype

```
UE_API bool UMeshWrapLandmarkSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267034)

Комментарий исходника

```
UInteractiveToolWithToolTargetsBuilder
```

<a id="sym-267059"></a>

## UMeshWrapLandmarkSelectionToolBuilder::BuildTool

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 149 · prototype

```
UE_API UInteractiveTool * UMeshWrapLandmarkSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267036)

<a id="sym-267060"></a>

## UMeshWrapLandmarkSelectionToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshResizing/Source/MeshResizingEditorTools/Private/MeshResizing/MeshWrapLandmarkSelectionTool.h, строка 150 · prototype

```
UE_API const FToolTargetTypeRequirements & UMeshWrapLandmarkSelectionToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267035)

<a id="sym-267061"></a>

## UE::MeshResizing::RegisterAlignUVMeshNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/AlignUVMeshNode.cpp, строка 15 · function

```
void UE::MeshResizing::RegisterAlignUVMeshNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FAlignUVMeshNode. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAlignUVMeshNode)
```

<a id="sym-267062"></a>

## UE::MeshResizing::Private::BestFitTransform

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/AlignUVMeshNode.cpp, строка 23 · function

```
FTransform2f UE::MeshResizing::Private::BestFitTransform(const TArray<FVector2f> & Source,const TArray<FVector2f> & Dest,bool bAllowScale)
```

AST · строки 23–74

```
28 Объявляет — FMatrix44d ATA(EForceInit::ForceInitToZero);
29 Перебор — for (const FVector2f& S : Source)
31   Обновляет ATA.M[0][0] операцией += с S[0] * S[0] + S[1] * S[1]
32   Обновляет ATA.M[0][2] операцией += с S[0]
33   Обновляет ATA.M[2][0] операцией += с S[0]
34   Обновляет ATA.M[0][3] операцией += с S[1]
35   Обновляет ATA.M[3][0] операцией += с S[1]
36   Обновляет ATA.M[1][1] операцией += с S[0] * S[0] + S[1] * S[1]
37   Обновляет ATA.M[1][2] операцией += с -S[1]
38   Обновляет ATA.M[2][1] операцией += с -S[1]
39   Обновляет ATA.M[1][3] операцией += с S[0]
40   Обновляет ATA.M[3][1] операцией += с S[0]
41   Обновляет ATA.M[2][2] операцией += с 1
42   Обновляет ATA.M[3][3] операцией += с 1
45 Объявляет — FVector4d ATb(0, 0, 0, 0);
46 Цикл — for (int32 VectorIndex = 0; VectorIndex < Source.Num(); ++VectorIndex)
48   Объявляет — const FVector2f& S = Source[VectorIndex];
49   Объявляет — const FVector2f& D = Dest[VectorIndex];
51   Обновляет ATb[0] операцией += с D[0] * S[0] + D[1] * S[1]
52   Обновляет ATb[1] операцией += с -D[0] * S[1] + D[1] * S[0]
53   Обновляет ATb[2] операцией += с D[0]
54   Обновляет ATb[3] операцией += с D[1]
57 Объявляет — const FMatrix44d ATAInv = ATA.Inverse();
58 Объявляет — const FVector4d Solution = ATAInv.TransformFVector4(ATb);
60 Объявляет — float CosTheta = Solution[0];
61 Объявляет — float SinTheta = Solution[1];
63 Если (!bAllowScale)
66   Объявляет — const float Scale = FMath::Sqrt(CosTheta * CosTheta + SinTheta * SinTheta);
67   Записывает в CosTheta значение Solution[0] / Scale
68   Записывает в SinTheta значение Solution[1] / Scale
71 Объявляет — const FVector2f Translation(Solution[2], Solution[3]);
72 Объявляет — const FMatrix2x2f ScaleAndRotation(CosTheta, SinTheta, -SinTheta, CosTheta);
73 Возвращает FTransform2f(ScaleAndRotation, Translation)
```

<a id="sym-267063"></a>

## FAlignUVMeshNode::FAlignUVMeshNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/AlignUVMeshNode.cpp, строка 78 · function

```
FAlignUVMeshNode::FAlignUVMeshNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 78–87

```
79 Инициализирует — : FDataflowNode(InParam, InGuid)
81 Вызывает RegisterInputConnection(&ResizingMesh)
82 Вызывает RegisterInputConnection(&BaseMesh)
83 Вызывает RegisterInputConnection(&UVChannelIndex)
84 Вызывает RegisterInputConnection(&BaseUVChannelIndex)
85 Вызывает RegisterOutputConnection(&ResizingMesh, &ResizingMesh)
86 Вызывает RegisterOutputConnection(&UVChannelIndex, &UVChannelIndex)
```

<a id="sym-267064"></a>

## FAlignUVMeshNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/AlignUVMeshNode.cpp, строка 89 · function

```
void FAlignUVMeshNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 89–201

```
91 Объявляет — using namespace UE::Geometry;
92 Объявляет — using namespace UE::MeshResizing;
94 Если (Out->IsA(&UVChannelIndex))
96   Вызывает SafeForwardInput(Context, &UVChannelIndex, &UVChannelIndex)
97   Завершает вызов без значения
99 Иначе
99   Если (Out->IsA(&ResizingMesh))
101     Если (TObjectPtr<UDataflowMesh> InResizingMesh = GetValue(Context, &ResizingMesh))
103       Если (TObjectPtr<UDataflowMesh> InBaseMesh = GetValue(Context, &BaseMesh))
105         Если (InResizingMesh->GetDynamicMesh() && InBaseMesh->GetDynamicMesh())
107           Если (InResizingMesh->GetDynamicMeshRef().HasAttributes() && InBaseMesh->GetDynamicMeshRef().HasAttributes())
109             Объявляет — const int32 UVChannel = GetValue(Context, &UVChannelIndex);
110             Объявляет — int32 BaseUVChannel = GetValue(Context, &BaseUVChannelIndex);
111             Если (BaseUVChannel == -1)
113               Записывает в BaseUVChannel значение UVChannel
116             Если (UVChannel >= 0 && InResizingMesh->GetDynamicMeshRef().Attributes()->NumUVLayers() > UVChannel && InBaseMesh->GetDynamicMeshRef().Attributes()->NumUVLayers() > BaseUVChannel)
118               Объявляет — const FDynamicMeshUVOverlay* const InResizedUVOverlay = InResizingMesh->GetDynamicMeshRef().Attributes()->GetUVLayer(UVChannel);
120               Объявляет — FDynamicMesh3 ResizedMesh;
121               Вызывает ResizedMesh.Copy(InResizingMesh->GetDynamicMeshRef())
122               Объявляет — FDynamicMeshUVOverlay* const ResizedUVOverlay = ResizedMesh.Attributes()->GetUVLayer(UVChannel);
124               Объявляет — FMeshConnectedComponents UVIslands(&ResizedMesh);
125               Вызывает UVIslands.FindConnectedTriangles([ResizedUVOverlay](int32 Triangle0, int32 Triangle1) { return ResizedUVOverlay ? ResizedUVOverlay->AreTrianglesConnected(Triangle0, Triangle1) : false; })
130               Объявляет — const FDynamicMeshUVOverlay* const BaseUVOverlay = InBaseMesh->GetDynamicMeshRef().Attributes()->GetUVLayer(BaseUVChannel);
132               Перебор — for (const FMeshConnectedComponents::FComponent& Island : UVIslands.Components)
134                 Если (!ensure(Island.Indices.Num() > 0))
136                   Переходит к следующей итерации — continue;
139                 Объявляет — TSet<int32> IslandVertices;
140                 Перебор — for (int32 TriID : Island.Indices)
142                   Объявляет — FIndex3i Tri = ResizedMesh.GetTriangle(TriID);
143                   Вызывает IslandVertices.Add(Tri[0])
144                   Вызывает IslandVertices.Add(Tri[1])
145                   Вызывает IslandVertices.Add(Tri[2])
148                 Объявляет — TArray<FVector2f> ResizedUVs, BaseUVs;
149                 Объявляет — TArray<int32> ElementIndices;
150                 Перебор — for (int32 ElementIndex : InResizedUVOverlay->ElementIndicesItr())
152                   Объявляет — const int32 VertexForElement = InResizedUVOverlay->GetParentVertex(ElementIndex);
153                   Если (IslandVertices.Contains(VertexForElement))
155                     Вызывает ElementIndices.Add(ElementIndex)
156                     Вызывает ResizedUVs.Add(InResizedUVOverlay->GetElement(ElementIndex))
157                     Вызывает BaseUVs.Add(BaseUVOverlay->GetElement(ElementIndex))
161                 Объявляет — const FTransform2f BestFit = Private::BestFitTransform(BaseUVs, ResizedUVs, bScale);
162                 Объявляет — const FTransform2f InverseBestFit = BestFit.Inverse();
164                 Цикл — for (int32 UVIndex = 0; UVIndex < ResizedUVs.Num(); ++UVIndex)
166                   Объявляет — const int32 ElementIndex = ElementIndices[UVIndex];
167                   Объявляет — const int32 ElementVertex = InResizedUVOverlay->GetParentVertex(ElementIndex);
168                   Если (IslandVertices.Contains(ElementVertex))
170                     Объявляет — const FVector2f UV = InverseBestFit.TransformPoint(ResizedUVs[UVIndex]);
171                     Вызывает ResizedUVOverlay->SetElement(ElementIndex, UV)
176               Объявляет — TObjectPtr<UDataflowMesh> OutResizedMesh = NewObject<UDataflowMesh>();
177               Вызывает OutResizedMesh->SetDynamicMesh(MoveTemp(ResizedMesh))
178               Вызывает OutResizedMesh->SetMaterials(InResizingMesh->GetMaterials())
179               Вызывает SetValue(Context, OutResizedMesh, &ResizingMesh)
180               Вызывает SetValue(Context, UVChannel, &UVChannelIndex)
181               Завершает вызов без значения
183             Иначе
185               Вызывает Context.Warning(TEXT("Invalid UVChannelIndex or BaseUVChannelIndex"), this, Out)
188           Иначе
190             Вызывает Context.Warning(TEXT("An input mesh does not have an AttributeSet"), this, Out)
193         Иначе
195           Вызывает Context.Warning(TEXT("An input mesh does not have a DynamicMesh object"), this, Out)
199     Вызывает SafeForwardInput(Context, &ResizingMesh, &ResizingMesh)
```

<a id="sym-267065"></a>

## FAlignUVMeshNode::Evaluate::__anon942438250102

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/AlignUVMeshNode.cpp, строка 126 · function

```
FAlignUVMeshNode::Evaluate::__anon942438250102(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [ResizedUVOverlay]
127 Возвращает ResizedUVOverlay ? ResizedUVOverlay->AreTrianglesConnected(Triangle0, Triangle1) : false
```

<a id="sym-267066"></a>

## FAlignUVMeshNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/AlignUVMeshNode.h, строка 39 · prototype

```
void FAlignUVMeshNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267064)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267067"></a>

## UE::MeshResizing::RegisterAlignUVMeshNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/AlignUVMeshNode.h, строка 46 · prototype

```
void UE::MeshResizing::RegisterAlignUVMeshNodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267061)

<a id="sym-267068"></a>

## UE::MeshResizing::RegisterBaseBodyDataflowNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.cpp, строка 20 · function

```
void UE::MeshResizing::RegisterBaseBodyDataflowNodes()
```

AST · строки 20–33

```
22 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSkeletalMeshToMeshDataflowNode_v2)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateResizableProxyDataflowNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateInterpolatedProxyDataflowNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSkeletalMeshToMeshDataflowNode)
32 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(TObjectPtr<USkeletalMesh>, TObjectPtr<UDataflowMesh>, FSkeletalMeshToMeshDataflowNode_v2)
```

<a id="sym-267069"></a>

## FSkeletalMeshToMeshDataflowNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.cpp, строка 38 · function

```
void FSkeletalMeshToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST с фрагментами · строки 38–144

```
40 Объявляет — using namespace UE::MeshResizing;
41 Если (Out->IsA(&Mesh))
43   Если (const USkeletalMesh* const InSkeletalMesh = GetValue(Context, &SkeletalMesh))
45     Ветка препроцессора — #if WITH_EDITORONLY_DATA
46       Если (bRecordImportedVertices)
48         Если (const FSkeletalMeshModel* const MeshModel = InSkeletalMesh->GetImportedModel())
50           Если (MeshModel->LODModels.IsValidIndex(LODLevel))
52             Объявляет — const FSkeletalMeshLODModel* const SkeletalMeshLODModel = &MeshModel->LODModels[LODLevel];
54             Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
55             Вызывает NewMesh->Reset()
57             Объявляет — UE::Geometry::FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
59             Объявляет — FSkeletalMeshLODModelToDynamicMesh Converter;
60             Объявляет — constexpr bool bCopyTangentsTrue = true;
61             Вызывает Converter.Convert(SkeletalMeshLODModel, DynMesh, bCopyTangentsTrue)
64             Объявляет — TArray<int32> VertexToImportedVertexIDMap;
65             Вызывает VertexToImportedVertexIDMap.SetNumUninitialized(DynMesh.VertexCount())
66             Объявляет — TArray<int32> VertexToRawPointIndicesMap;
67             Вызывает VertexToRawPointIndicesMap.SetNumUninitialized(DynMesh.VertexCount())
68             Вызывает check(DynMesh.VertexCount() == Converter.VertIDMap.Num())
70             Объявляет — const TArray<int32>& LODModelToImportVertexMap = SkeletalMeshLODModel->MeshToImportVertexMap;
71             Объявляет — const TArray<uint32>& RawPointIndices = SkeletalMeshLODModel->GetRawPointIndices();
73             Цикл — for (int32 DynMeshVertexIdx = 0; DynMeshVertexIdx < DynMesh.VertexCount(); ++DynMeshVertexIdx)
75               Объявляет — const int32 LODModelVertexIdx = Converter.VertIDMap[DynMeshVertexIdx];
76               Объявляет — const int32 ImportVertexIdx = LODModelToImportVertexMap[LODModelVertexIdx];
77               Объявляет — const int32 RawPointIdx = RawPointIndices[LODModelVertexIdx];
78               Записывает в VertexToImportedVertexIDMap[DynMeshVertexIdx] значение ImportVertexIdx
79               Записывает в VertexToRawPointIndicesMap[DynMeshVertexIdx] значение RawPointIdx
81             Вызывает FBaseBodyTools::AttachVertexMappingData(FBaseBodyTools::ImportedVertexVIDsAttrName, VertexToImportedVertexIDMap, DynMesh)
82             Вызывает FBaseBodyTools::AttachVertexMappingData(FBaseBodyTools::RawPointIndicesVIDsAttrName, VertexToRawPointIndicesMap, DynMesh)
84             Вызывает SetValue(Context, NewMesh, &Mesh)
85             Завершает вызов без значения
89       Иначе
89         Если (bUseMeshDescription)
91           Если (const FMeshDescription* const MeshDescription = InSkeletalMesh->GetMeshDescription(LODLevel))
93             Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
94             Вызывает NewMesh->Reset()
96             Объявляет — UE::Geometry::FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
97             Объявляет — FMeshDescriptionToDynamicMesh Converter;
98             Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение true
99             Вызывает Converter.Convert(MeshDescription, DynMesh, true)
101             Вызывает SetValue(Context, NewMesh, &Mesh)
102             Завершает вызов без значения
105       Фрагмент с неоднозначным синтаксисом — else
108     Если (const FSkeletalMeshRenderData* const RenderData = InSkeletalMesh->GetResourceForRendering())
110       Если (RenderData->LODRenderData.IsValidIndex(LODLevel))
112         Объявляет — const FSkeletalMeshLODRenderData* const SkeletalMeshLODRenderData = &RenderData->LODRenderData[LODLevel];
114         Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
115         Вызывает NewMesh->Reset()
117         Объявляет — UE::Geometry::FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
119         Объявляет — UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::ConversionOptions ConversionOptions;
120         Вызывает UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::Convert(SkeletalMeshLODRenderData, InSkeletalMesh->GetRefSkeleton(), ConversionOptions, DynMesh)
122         Вызывает SetValue(Context, NewMesh, &Mesh)
123         Завершает вызов без значения
128   Вызывает SetValue(Context, TObjectPtr<UDynamicMesh>(NewObject<UDynamicMesh>()), &Mesh)
130 Иначе
130   Если (Out->IsA(&MaterialArray))
132     Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterials;
133     Если (const USkeletalMesh* const InSkeletalMesh = GetValue(Context, &SkeletalMesh))
135       Объявляет — const TArray<FSkeletalMaterial>& InMaterials = InSkeletalMesh->GetMaterials();
136       Вызывает OutMaterials.Reserve(InMaterials.Num())
137       Перебор — for (const FSkeletalMaterial& Material : InMaterials)
139         Вызывает OutMaterials.Emplace(Material.MaterialInterface)
142     Вызывает SetValue(Context, OutMaterials, &MaterialArray)
```

<a id="sym-267070"></a>

## FSkeletalMeshToMeshDataflowNode_v2::FSkeletalMeshToMeshDataflowNode_v2

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.cpp, строка 148 · function

```
FSkeletalMeshToMeshDataflowNode_v2::FSkeletalMeshToMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 148–153

```
149 Инициализирует — : FDataflowNode(InParam, InGuid)
151 Вызывает RegisterInputConnection(&SkeletalMesh)
152 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-267071"></a>

## FSkeletalMeshToMeshDataflowNode_v2::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.cpp, строка 155 · function

```
void FSkeletalMeshToMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST с фрагментами · строки 155–270

```
157 Объявляет — using namespace UE::MeshResizing;
158 Если (Out->IsA(&Mesh))
160   Если (const USkeletalMesh* const InSkeletalMesh = GetValue(Context, &SkeletalMesh))
163     Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterials;
165     Объявляет — const TArray<FSkeletalMaterial>& InMaterials = InSkeletalMesh->GetMaterials();
166     Вызывает OutMaterials.Reserve(InMaterials.Num())
167     Перебор — for (const FSkeletalMaterial& Material : InMaterials)
169       Вызывает OutMaterials.Emplace(Material.MaterialInterface)
172     Ветка препроцессора — #if WITH_EDITORONLY_DATA
173       Если (bRecordImportedVertices)
175         Если (const FSkeletalMeshModel* const MeshModel = InSkeletalMesh->GetImportedModel())
177           Если (MeshModel->LODModels.IsValidIndex(LODLevel))
179             Объявляет — const FSkeletalMeshLODModel* const SkeletalMeshLODModel = &MeshModel->LODModels[LODLevel];
181             Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
182             Вызывает NewMesh->Reset()
184             Объявляет — UE::Geometry::FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
186             Объявляет — FSkeletalMeshLODModelToDynamicMesh Converter;
187             Объявляет — constexpr bool bCopyTangentsTrue = true;
188             Вызывает Converter.Convert(SkeletalMeshLODModel, DynMesh, bCopyTangentsTrue)
191             Объявляет — TArray<int32> VertexToImportedVertexIDMap;
192             Вызывает VertexToImportedVertexIDMap.SetNumUninitialized(DynMesh.VertexCount())
193             Объявляет — TArray<int32> VertexToRawPointIndicesMap;
194             Вызывает VertexToRawPointIndicesMap.SetNumUninitialized(DynMesh.VertexCount())
195             Вызывает check(DynMesh.VertexCount() == Converter.VertIDMap.Num())
197             Объявляет — const TArray<int32>& LODModelToImportVertexMap = SkeletalMeshLODModel->MeshToImportVertexMap;
198             Объявляет — const TArray<uint32>& RawPointIndices = SkeletalMeshLODModel->GetRawPointIndices();
200             Цикл — for (int32 DynMeshVertexIdx = 0; DynMeshVertexIdx < DynMesh.VertexCount(); ++DynMeshVertexIdx)
202               Объявляет — const int32 LODModelVertexIdx = Converter.VertIDMap[DynMeshVertexIdx];
203               Объявляет — const int32 ImportVertexIdx = LODModelToImportVertexMap[LODModelVertexIdx];
204               Объявляет — const int32 RawPointIdx = RawPointIndices[LODModelVertexIdx];
205               Записывает в VertexToImportedVertexIDMap[DynMeshVertexIdx] значение ImportVertexIdx
206               Записывает в VertexToRawPointIndicesMap[DynMeshVertexIdx] значение RawPointIdx
208             Вызывает FBaseBodyTools::AttachVertexMappingData(FBaseBodyTools::ImportedVertexVIDsAttrName, VertexToImportedVertexIDMap, DynMesh)
209             Вызывает FBaseBodyTools::AttachVertexMappingData(FBaseBodyTools::RawPointIndicesVIDsAttrName, VertexToRawPointIndicesMap, DynMesh)
211             Объявляет — TObjectPtr<UDataflowMesh> NewDataflowMesh = NewObject<UDataflowMesh>();
212             Вызывает NewDataflowMesh->SetDynamicMesh(DynMesh)
213             Вызывает NewDataflowMesh->SetMaterials(OutMaterials)
215             Вызывает SetValue(Context, NewDataflowMesh, &Mesh)
216             Завершает вызов без значения
220       Иначе
220         Если (bUseMeshDescription)
222           Если (const FMeshDescription* const MeshDescription = InSkeletalMesh->GetMeshDescription(LODLevel))
224             Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
225             Вызывает NewMesh->Reset()
227             Объявляет — UE::Geometry::FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
228             Объявляет — FMeshDescriptionToDynamicMesh Converter;
229             Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение true
230             Вызывает Converter.Convert(MeshDescription, DynMesh, true)
232             Объявляет — TObjectPtr<UDataflowMesh> NewDataflowMesh = NewObject<UDataflowMesh>();
233             Вызывает NewDataflowMesh->SetDynamicMesh(DynMesh)
234             Вызывает NewDataflowMesh->SetMaterials(OutMaterials)
236             Вызывает SetValue(Context, NewDataflowMesh, &Mesh)
237             Завершает вызов без значения
240       Фрагмент с неоднозначным синтаксисом — else
243     Если (const FSkeletalMeshRenderData* const RenderData = InSkeletalMesh->GetResourceForRendering())
245       Если (RenderData->LODRenderData.IsValidIndex(LODLevel))
247         Объявляет — const FSkeletalMeshLODRenderData* const SkeletalMeshLODRenderData = &RenderData->LODRenderData[LODLevel];
249         Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
250         Вызывает NewMesh->Reset()
252         Объявляет — UE::Geometry::FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
254         Объявляет — UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::ConversionOptions ConversionOptions;
255         Вызывает UE::Geometry::FSkeletalMeshLODRenderDataToDynamicMesh::Convert(SkeletalMeshLODRenderData, InSkeletalMesh->GetRefSkeleton(), ConversionOptions, DynMesh)
257         Объявляет — TObjectPtr<UDataflowMesh> NewDataflowMesh = NewObject<UDataflowMesh>();
258         Вызывает NewDataflowMesh->SetDynamicMesh(DynMesh)
259         Вызывает NewDataflowMesh->SetMaterials(OutMaterials)
261         Вызывает SetValue(Context, NewDataflowMesh, &Mesh)
262         Завершает вызов без значения
268   Вызывает SetValue(Context, TObjectPtr<UDataflowMesh>(NewObject<UDataflowMesh>()), &Mesh)
```

<a id="sym-267072"></a>

## FGenerateResizableProxyDataflowNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.cpp, строка 274 · function

```
void FGenerateResizableProxyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 274–306

```
276 Если (Out->IsA(&TargetProxyMesh))
278   Если (TObjectPtr<UDynamicMesh> InSourceMesh = GetValue<TObjectPtr<UDynamicMesh>>(Context, &SourceMesh))
280     Если (TObjectPtr<UDynamicMesh> InTargetMesh = GetValue<TObjectPtr<UDynamicMesh>>(Context, &TargetMesh))
282       Объявляет — const UE::Geometry::FDynamicMesh3& SourceDynMesh = InSourceMesh->GetMeshRef();
283       Объявляет — const UE::Geometry::FDynamicMesh3& TargetDynMesh = InTargetMesh->GetMeshRef();
285       Объявляет — TObjectPtr<UDynamicMesh> NewTargetMesh = NewObject<UDynamicMesh>();
286       Вызывает NewTargetMesh->Reset()
287       Объявляет — UE::Geometry::FDynamicMesh3& NewTargetDynMesh = NewTargetMesh->GetMeshRef();
289       Если (UE::MeshResizing::FBaseBodyTools::GenerateResizableProxyFromVertexMappingData(SourceDynMesh, FName(*SourceMappingData), TargetDynMesh, FName(*TargetMappingData), NewTargetDynMesh))
291         Вызывает SetValue(Context, NewTargetMesh, &TargetProxyMesh)
292         Завершает вызов без значения
296   Вызывает SetValue(Context, TObjectPtr<UDynamicMesh>(NewObject<UDynamicMesh>()), &TargetProxyMesh)
298 Иначе
298   Если (Out->IsA(&SourceProxyMesh))
300     Вызывает SafeForwardInput(Context, &SourceMesh, &SourceProxyMesh)
302   Иначе
302     Если (Out->IsA(&ProxyMaterialArray))
304       Вызывает SafeForwardInput(Context, &SourceMaterialArray, &ProxyMaterialArray)
```

<a id="sym-267073"></a>

## FGenerateInterpolatedProxyDataflowNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.cpp, строка 308 · function

```
void FGenerateInterpolatedProxyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 308–347

```
310 Если (Out->IsA(&ProxyMesh))
312   Если (BlendAlpha == 0.f)
314     Вызывает SafeForwardInput(Context, &SourceMesh, &ProxyMesh)
316   Иначе
316     Если (BlendAlpha == 1.f)
318       Вызывает SafeForwardInput(Context, &TargetMesh, &ProxyMesh)
320     Иначе
322       Если (TObjectPtr<UDynamicMesh> InSourceMesh = GetValue<TObjectPtr<UDynamicMesh>>(Context, &SourceMesh))
324         Если (TObjectPtr<UDynamicMesh> InTargetMesh = GetValue<TObjectPtr<UDynamicMesh>>(Context, &TargetMesh))
326           Объявляет — const UE::Geometry::FDynamicMesh3& SourceDynMesh = InSourceMesh->GetMeshRef();
327           Объявляет — const UE::Geometry::FDynamicMesh3& TargetDynMesh = InTargetMesh->GetMeshRef();
329           Объявляет — TObjectPtr<UDynamicMesh> NewTargetMesh = NewObject<UDynamicMesh>();
330           Вызывает NewTargetMesh->Reset()
331           Объявляет — UE::Geometry::FDynamicMesh3& NewTargetDynMesh = NewTargetMesh->GetMeshRef();
333           Если (UE::MeshResizing::FBaseBodyTools::InterpolateResizableProxy(SourceDynMesh, TargetDynMesh, BlendAlpha, NewTargetDynMesh))
335             Вызывает SetValue(Context, NewTargetMesh, &ProxyMesh)
336             Завершает вызов без значения
340       Вызывает SetValue(Context, TObjectPtr<UDynamicMesh>(NewObject<UDynamicMesh>()), &ProxyMesh)
343 Иначе
343   Если (Out->IsA(&ProxyMaterialArray))
345     Вызывает SafeForwardInput(Context, &SourceMaterialArray, &ProxyMaterialArray)
```

<a id="sym-267074"></a>

## FSkeletalMeshToMeshDataflowNode::FSkeletalMeshToMeshDataflowNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 41 · function

```
FSkeletalMeshToMeshDataflowNode::FSkeletalMeshToMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 41–47

```
42 Инициализирует — : FDataflowNode(InParam, InGuid)
44 Вызывает RegisterInputConnection(&SkeletalMesh)
45 Вызывает RegisterOutputConnection(&Mesh)
46 Вызывает RegisterOutputConnection(&MaterialArray)
```

<a id="sym-267075"></a>

## FSkeletalMeshToMeshDataflowNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 51 · prototype

```
void FSkeletalMeshToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267069)

<a id="sym-267076"></a>

## FGenerateResizableProxyDataflowNode::FGenerateResizableProxyDataflowNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 110 · function

```
FGenerateResizableProxyDataflowNode::FGenerateResizableProxyDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 110–119

```
111 Инициализирует — : FDataflowNode(InParam, InGuid)
113 Вызывает RegisterInputConnection(&SourceMesh)
114 Вызывает RegisterInputConnection(&SourceMaterialArray)
115 Вызывает RegisterInputConnection(&TargetMesh)
116 Вызывает RegisterOutputConnection(&SourceProxyMesh, &SourceMesh)
117 Вызывает RegisterOutputConnection(&TargetProxyMesh, &SourceMesh)
118 Вызывает RegisterOutputConnection(&ProxyMaterialArray, &SourceMaterialArray)
```

<a id="sym-267077"></a>

## FGenerateResizableProxyDataflowNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 131 · prototype

```
void FGenerateResizableProxyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267072)

<a id="sym-267078"></a>

## FGenerateInterpolatedProxyDataflowNode::FGenerateInterpolatedProxyDataflowNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 169 · function

```
FGenerateInterpolatedProxyDataflowNode::FGenerateInterpolatedProxyDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 169–177

```
170 Инициализирует — : FDataflowNode(InParam, InGuid)
172 Вызывает RegisterInputConnection(&SourceMesh)
173 Вызывает RegisterInputConnection(&SourceMaterialArray)
174 Вызывает RegisterInputConnection(&TargetMesh)
175 Вызывает RegisterOutputConnection(&ProxyMesh, &SourceMesh)
176 Вызывает RegisterOutputConnection(&ProxyMaterialArray, &SourceMaterialArray)
```

<a id="sym-267079"></a>

## FGenerateInterpolatedProxyDataflowNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 185 · prototype

```
void FGenerateInterpolatedProxyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267073)

<a id="sym-267080"></a>

## FSkeletalMeshToMeshDataflowNode_v2::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 209 · prototype

```
void FSkeletalMeshToMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267071)

<a id="sym-267081"></a>

## FSkeletalMeshToMeshDataflowNode_v2::FSkeletalMeshToMeshDataflowNode_v2

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 226 · prototype

```
FSkeletalMeshToMeshDataflowNode_v2::FSkeletalMeshToMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0268.md#sym-267070)

<a id="sym-267082"></a>

## UE::MeshResizing::RegisterBaseBodyDataflowNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/BaseBodyDataflowNodes.h, строка 231 · prototype

```
void UE::MeshResizing::RegisterBaseBodyDataflowNodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267068)

<a id="sym-267083"></a>

## UE::MeshResizing::RegisterMeshConstraintDataflowNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 15 · function

```
void UE::MeshResizing::RegisterMeshConstraintDataflowNodes()
```

AST · строки 15–20

```
17 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshConstrainedDeformationNode)
```

<a id="sym-267084"></a>

## UE::MeshResizing::Private::Solve

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 26 · function

```
void UE::MeshResizing::Private::Solve(UE::Geometry::FDynamicMesh3 & ResizedMesh,const UE::Geometry::FDynamicMesh3 & InitialResizedMesh,const UE::Geometry::FDynamicMesh3 & BaseMesh,int32 Iterations,const TArray<ApplyConstraintFunc> & Constraints)
```

AST · строки 26–40

```
29 Если (Constraints.IsEmpty())
31   Завершает вызов без значения
33 Цикл — for (int32 Iteration = 0; Iteration < Iterations; ++Iteration)
35   Перебор — for (const ApplyConstraintFunc& Constraint : Constraints)
37     Вызывает Constraint(ResizedMesh, InitialResizedMesh, BaseMesh, Iteration)
```

<a id="sym-267085"></a>

## FMeshConstrainedDeformationNode::FMeshConstrainedDeformationNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 44 · function

```
FMeshConstrainedDeformationNode::FMeshConstrainedDeformationNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 44–52

```
45 Инициализирует — : FDataflowNode(InParam, InGuid)
47 Вызывает RegisterInputConnection(&ResizingMesh)
48 Вызывает RegisterInputConnection(&BaseMesh)
49 Вызывает RegisterInputConnection(&InvMass)
50 Вызывает RegisterInputConnection(&EdgeConstraintWeights)
51 Вызывает RegisterOutputConnection(&ResizingMesh, &ResizingMesh)
```

<a id="sym-267086"></a>

## FMeshConstrainedDeformationNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 54 · function

```
void FMeshConstrainedDeformationNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 54–137

```
57 Объявляет — using namespace UE::Geometry;
58 Объявляет — using namespace UE::MeshResizing;
59 Объявляет — using namespace Chaos::Softs;
61 Если (Out->IsA(&ResizingMesh))
63   Если (TObjectPtr<UDataflowMesh> InResizingMesh = GetValue(Context, &ResizingMesh))
65     Если (TObjectPtr<UDataflowMesh> InBaseMesh = GetValue(Context, &BaseMesh))
67       Если (InResizingMesh->GetDynamicMesh() && InBaseMesh->GetDynamicMesh())
69         Объявляет — FDynamicMesh3 ResizedMesh;
70         Вызывает ResizedMesh.Copy(InResizingMesh->GetDynamicMeshRef())
72         Объявляет — TArray<Private::ApplyConstraintFunc> Constraints;
74         Объявляет — TArray<FVector3d> ExternalForce;
75         Вызывает ExternalForce.Init(Gravity, ResizedMesh.MaxVertexID())
76         Объявляет — UE::MeshResizing::FExternalForceConstraint ExternalForceConstraint(ExternalForce, ResizedMesh.MaxVertexID());
78         Объявляет — TArray<float> ShearConstraintWeights;
79         Вызывает ShearConstraintWeights.Init(1.f, ResizedMesh.MaxVertexID())
80         Объявляет — const TArray<float> ParticleInvMass = GetValue(Context, &InvMass);
81         Объявляет — UE::MeshResizing::FShearConstraint ShearConstraint(ShearConstraintStrength, ShearConstraintWeights, ResizedMesh.MaxVertexID());
82         Объявляет — UE::MeshResizing::FEdgeConstraint EdgeConstraint(EdgeConstraintStrength, GetValue(Context, &EdgeConstraintWeights), ResizedMesh.MaxVertexID());
84         Объявляет — TArray<float> BendingConstraintWeights;
85         Вызывает BendingConstraintWeights.Init(1.f, ResizedMesh.MaxVertexID())
86         Объявляет — UE::MeshResizing::FBendingConstraint BendingConstraint(InBaseMesh->GetDynamicMeshRef(), BendingConstraintStrength, BendingConstraintWeights, ResizedMesh.MaxVertexID());
89         Вызывает Constraints.Add( [&ExternalForceConstraint, &ParticleInvMass](UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration) { ExternalForceConstraint.Apply(InResizedMesh, ParticleInvMass); } )
95         Если (bEnableShearConstraint)
97           Вызывает Constraints.Add( [&ShearConstraint, &ParticleInvMass](UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration) { ShearConstraint.Apply(InResizedMesh, InInitialResizedMesh, InBaseMesh, ParticleInvMass); } )
105         Если (bEnableBendingConstraint)
107           Вызывает Constraints.Add( [&BendingConstraint, &ParticleInvMass](UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration) { BendingConstraint.Apply(InResizedMesh, ParticleInvMass); } )
115         Если (bEnableEdgeConstraint)
117           Вызывает Constraints.Add( [&EdgeConstraint, &ParticleInvMass](UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration) { EdgeConstraint.Apply(InResizedMesh, InInitialResizedMesh, InBaseMesh, ParticleInvMass); } )
125         Вызывает UE::MeshResizing::Private::Solve(ResizedMesh, InResizingMesh->GetDynamicMeshRef(), InBaseMesh->GetDynamicMeshRef(), Iterations, Constraints)
127         Объявляет — TObjectPtr<UDataflowMesh> OutResizedMesh = NewObject<UDataflowMesh>();
128         Вызывает OutResizedMesh->SetDynamicMesh(MoveTemp(ResizedMesh))
129         Вызывает OutResizedMesh->SetMaterials(InResizingMesh->GetMaterials())
130         Вызывает SetValue(Context, OutResizedMesh, &ResizingMesh)
131         Завершает вызов без значения
135   Вызывает SafeForwardInput(Context, &ResizingMesh, &ResizingMesh)
```

<a id="sym-267087"></a>

## FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70102

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 91 · function

```
FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70102(UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&ExternalForceConstraint, &ParticleInvMass]
92 Вызывает ExternalForceConstraint.Apply(InResizedMesh, ParticleInvMass)
```

<a id="sym-267088"></a>

## FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70202

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 99 · function

```
FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70202(UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&ShearConstraint, &ParticleInvMass]
100 Вызывает ShearConstraint.Apply(InResizedMesh, InInitialResizedMesh, InBaseMesh, ParticleInvMass)
```

<a id="sym-267089"></a>

## FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70302

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 109 · function

```
FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70302(UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&BendingConstraint, &ParticleInvMass]
110 Вызывает BendingConstraint.Apply(InResizedMesh, ParticleInvMass)
```

<a id="sym-267090"></a>

## FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70402

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.cpp, строка 119 · function

```
FMeshConstrainedDeformationNode::Evaluate::__anon0aedfda70402(UE::Geometry::FDynamicMesh3& InResizedMesh, const UE::Geometry::FDynamicMesh3& InInitialResizedMesh, const UE::Geometry::FDynamicMesh3& InBaseMesh, int32 Iteration)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&EdgeConstraint, &ParticleInvMass]
120 Вызывает EdgeConstraint.Apply(InResizedMesh, InInitialResizedMesh, InBaseMesh, ParticleInvMass)
```

<a id="sym-267091"></a>

## FMeshConstrainedDeformationNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.h, строка 61 · prototype

```
void FMeshConstrainedDeformationNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267086)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267092"></a>

## UE::MeshResizing::RegisterMeshConstraintDataflowNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshConstraintNodes.h, строка 67 · prototype

```
void UE::MeshResizing::RegisterMeshConstraintDataflowNodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267083)

<a id="sym-267093"></a>

## UE::MeshResizing::Private::RegisterDataflowNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingDataflowNodesModule.cpp, строка 28 · function

```
void UE::MeshResizing::Private::RegisterDataflowNodes()
```

AST · строки 28–44

```
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("MeshResizing", FColorScheme::NodeHeader, FColorScheme::NodeBody)
32 Вызывает RegisterBaseBodyDataflowNodes()
33 Вызывает RegisterMeshConstraintDataflowNodes()
34 Вызывает RegisterMeshWrapNodes()
35 Вызывает RegisterUVUnwrapNodes()
36 Вызывает RegisterUVMeshTransformNodes()
37 Вызывает RegisterAlignUVMeshNodes()
38 Вызывает RegisterTextureNodes()
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshWarpNode)
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateRBFResizingWeightsNode)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FApplyRBFResizingNode)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUVResizeControllerNode)
```

<a id="sym-267094"></a>

## UE::MeshResizing::FMeshResizingDataflowNodesModule::StartupModule

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingDataflowNodesModule.cpp, строка 51 · function

```
void UE::MeshResizing::FMeshResizingDataflowNodesModule::StartupModule()
```

Передаёт управление Private::RegisterDataflowNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Private::RegisterDataflowNodes()
```

<a id="sym-267095"></a>

## UE::MeshResizing::FMeshResizingDataflowNodesModule::ShutdownModule

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingDataflowNodesModule.cpp, строка 56 · function

```
void UE::MeshResizing::FMeshResizingDataflowNodesModule::ShutdownModule()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-267096"></a>

## UE::MeshResizing::RegisterTextureNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 13 · function

```
void UE::MeshResizing::RegisterTextureNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FMeshResizingGrowTileRegionNode. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshResizingGrowTileRegionNode)
```

<a id="sym-267097"></a>

## UE::MeshResizing::Private::InternalRasterizeTriangle

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 23 · function

```
void UE::MeshResizing::Private::InternalRasterizeTriangle(TArray64<uint8> & RenderTarget,int32 RenderTargetWidth,int32 RenderTargetHeight,const FVector2f Points[3])
```

AST · строки 23–98

```
25 Объявляет — const FVector2f HalfPixel(0.5f, 0.5f);
26 Объявляет — FVector2f p0 = Points[0] - HalfPixel;
27 Объявляет — FVector2f p1 = Points[1] - HalfPixel;
28 Объявляет — FVector2f p2 = Points[2] - HalfPixel;
31 Объявляет — float Facing = (p0.X - p1.X) * (p2.Y - p0.Y) - (p0.Y - p1.Y) * (p2.X - p0.X);
32 Если (Facing < 0.0f)
34   Вызывает Swap(p0, p2)
38 Объявляет — const int32 X0 = (int32)(16.0f * p0.X + 0.5f);
39 Объявляет — const int32 X1 = (int32)(16.0f * p1.X + 0.5f);
40 Объявляет — const int32 X2 = (int32)(16.0f * p2.X + 0.5f);
42 Объявляет — const int32 Y0 = (int32)(16.0f * p0.Y + 0.5f);
43 Объявляет — const int32 Y1 = (int32)(16.0f * p1.Y + 0.5f);
44 Объявляет — const int32 Y2 = (int32)(16.0f * p2.Y + 0.5f);
47 Объявляет — int32 MinX = (FMath::Min3(X0, X1, X2) - Dilate + 15) / 16;
48 Объявляет — int32 MaxX = (FMath::Max3(X0, X1, X2) + Dilate + 15) / 16;
49 Объявляет — int32 MinY = (FMath::Min3(Y0, Y1, Y2) - Dilate + 15) / 16;
50 Объявляет — int32 MaxY = (FMath::Max3(Y0, Y1, Y2) + Dilate + 15) / 16;
53 Записывает в MinX значение FMath::Clamp(MinX, 0, RenderTargetWidth)
54 Записывает в MaxX значение FMath::Clamp(MaxX, 0, RenderTargetWidth)
55 Записывает в MinY значение FMath::Clamp(MinY, 0, RenderTargetHeight)
56 Записывает в MaxY значение FMath::Clamp(MaxY, 0, RenderTargetHeight)
59 Объявляет — const int32 DX01 = X0 - X1;
60 Объявляет — const int32 DX12 = X1 - X2;
61 Объявляет — const int32 DX20 = X2 - X0;
63 Объявляет — const int32 DY01 = Y0 - Y1;
64 Объявляет — const int32 DY12 = Y1 - Y2;
65 Объявляет — const int32 DY20 = Y2 - Y0;
68 Объявляет — int32 C0 = DY01 * X0 - DX01 * Y0;
69 Объявляет — int32 C1 = DY12 * X1 - DX12 * Y1;
70 Объявляет — int32 C2 = DY20 * X2 - DX20 * Y2;
73 Обновляет C0 операцией += с (DY01 < 0 || (DY01 == 0 && DX01 > 0)) ? 0 : -1
74 Обновляет C1 операцией += с (DY12 < 0 || (DY12 == 0 && DX12 > 0)) ? 0 : -1
75 Обновляет C2 операцией += с (DY20 < 0 || (DY20 == 0 && DX20 > 0)) ? 0 : -1
78 Обновляет C0 операцией += с (abs(DX01) + abs(DY01)) * Dilate
79 Обновляет C1 операцией += с (abs(DX12) + abs(DY12)) * Dilate
80 Обновляет C2 операцией += с (abs(DX20) + abs(DY20)) * Dilate
82 Цикл — for (int32 y = MinY; y < MaxY; y++)
84   Цикл — for (int32 x = MinX; x < MaxX; x++)
87     Объявляет — int32 IsInside;
88     Записывает в IsInside значение C0 + (DX01 * y - DY01 * x) * 16
89     Обновляет IsInside операцией |= с C1 + (DX12 * y - DY12 * x) * 16
90     Обновляет IsInside операцией |= с C2 + (DX20 * y - DY20 * x) * 16
92     Если (IsInside >= 0)
94       Записывает в RenderTarget[y + x * RenderTargetHeight] значение 255
```

<a id="sym-267098"></a>

## UE::MeshResizing::Private::RasterizeUVMeshToMask

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 100 · function

```
void UE::MeshResizing::Private::RasterizeUVMeshToMask(TArray64<uint8> & RenderTarget,int32 RenderTargetWidth,int32 RenderTargetHeight,const UE::Geometry::FDynamicMeshUVOverlay & UVOverlay)
```

AST · строки 100–119

```
102 Вызывает RenderTarget.Init(0, RenderTargetWidth * RenderTargetHeight)
104 Перебор — for (int32 TID : UVOverlay.GetParentMesh()->TriangleIndicesItr())
106   Объявляет — FVector2f UVs[3];
107   Вызывает UVOverlay.GetTriElements(TID, UVs[0], UVs[1], UVs[2])
110   Цикл — for (int32 VID = 0; VID < 3; ++VID)
112     Объявляет — const FVector2f OldUVs = UVs[VID];
113     Записывает в UVs[VID][0] значение OldUVs[1] * RenderTargetHeight
114     Записывает в UVs[VID][1] значение OldUVs[0] * RenderTargetWidth
117   Вызывает InternalRasterizeTriangle<0>(RenderTarget, RenderTargetWidth, RenderTargetHeight, UVs)
```

<a id="sym-267099"></a>

## UE::MeshResizing::Private::TileIsValid

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 121 · function

```
bool UE::MeshResizing::Private::TileIsValid(const UE::Geometry::FIndex2i & TileStart,const UE::Geometry::FIndex2i & TileDim,const TArray64<uint8> & ValidMask,int32 ImageW,int32 ImageH)
```

AST · строки 121–141

```
123 Если (ValidMask.Num() < (TileStart[0] + TileDim[0]) * (TileStart[1] + TileDim[1]))
125   Возвращает false
128 Цикл — for (int32 X = TileStart[0]; X < TileStart[0] + TileDim[0]; ++X)
130   Цикл — for (int32 Y = TileStart[1]; Y < TileStart[1] + TileDim[1]; ++Y)
132     Объявляет — const bool bIsValid = (ValidMask[Y + ImageH * X] > 0);
133     Если (!bIsValid)
135       Возвращает false
140 Возвращает true
```

<a id="sym-267100"></a>

## UE::MeshResizing::Private::GetTileData

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 143 · function

```
void UE::MeshResizing::Private::GetTileData(TArray<FLinearColor> & OutTile,const UE::Geometry::FIndex2i & TileStart,const UE::Geometry::FIndex2i & TileDim,const FImage & FullImage)
```

AST · строки 143–159

```
145 Вызывает OutTile.Reserve(TileDim[0] * TileDim[1])
147 Объявляет — TArrayView64<const FLinearColor> ImageData = FullImage.AsRGBA32F();
149 Объявляет — const int32 MaxX = FMath::Min(TileStart[0] + TileDim[0], FullImage.GetWidth());
150 Объявляет — const int32 MaxY = FMath::Min(TileStart[1] + TileDim[1], FullImage.GetHeight());
152 Цикл — for (int32 X = TileStart[0]; X < MaxX; ++X)
154   Цикл — for (int32 Y = TileStart[1]; Y < MaxY; ++Y)
156     Вызывает OutTile.Add(ImageData[Y + X * FullImage.GetHeight()])
```

<a id="sym-267101"></a>

## UE::MeshResizing::Private::StampTileData

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 161 · function

```
void UE::MeshResizing::Private::StampTileData(TArray<FLinearColor> & ImageBuffer,int32 ImageW,int32 ImageH,const TArray<FLinearColor> & Tile,const UE::Geometry::FIndex2i & TileStart,const UE::Geometry::FIndex2i & TileDim)
```

AST · строки 161–173

```
163 Объявляет — const int32 MaxX = FMath::Min(TileDim[0], ImageW - TileStart[0]);
164 Объявляет — const int32 MaxY = FMath::Min(TileDim[1], ImageH - TileStart[1]);
166 Цикл — for (int32 X = 0; X < MaxX; ++X)
168   Цикл — for (int32 Y = 0; Y < MaxY; ++Y)
170     Записывает в ImageBuffer[(TileStart[1] + Y) + (TileStart[0] + X) * ImageH] значение Tile[Y + X * TileDim[1]]
```

<a id="sym-267102"></a>

## FMeshResizingGrowTileRegionNode::FMeshResizingGrowTileRegionNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 178 · function

```
FMeshResizingGrowTileRegionNode::FMeshResizingGrowTileRegionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 178–185

```
179 Инициализирует — : FDataflowNode(InParam, InGuid)
181 Вызывает RegisterInputConnection(&Image)
182 Вызывает RegisterInputConnection(&ValidRegionMesh)
183 Вызывает RegisterOutputConnection(&Image, &Image)
184 Вызывает RegisterOutputConnection(&MeshMask)
```

<a id="sym-267103"></a>

## FMeshResizingGrowTileRegionNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.cpp, строка 187 · function

```
void FMeshResizingGrowTileRegionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 187–298

```
189 Если (Out->IsA(&Image) || Out->IsA(&MeshMask))
191   Объявляет — const FDataflowImage InImage = GetValue(Context, &Image);
192   Объявляет — const int32 ImageW = InImage.GetWidth();
193   Объявляет — const int32 ImageH = InImage.GetHeight();
194   Объявляет — const TObjectPtr<const UDataflowMesh> Mesh = GetValue(Context, &ValidRegionMesh);
196   Если (Mesh)
198     Если (const UE::Geometry::FDynamicMesh3* const DynamicMesh = Mesh->GetDynamicMesh())
200       Если (DynamicMesh->HasAttributes() && DynamicMesh->Attributes()->NumUVLayers() > MeshUVLayer && MeshUVLayer >= 0)
202         Если (ImageW > 0 && ImageH > 0)
204           Объявляет — TArray64<uint8> ValidMask;
205           Вызывает UE::MeshResizing::Private::RasterizeUVMeshToMask(ValidMask, ImageW, ImageH, *DynamicMesh->Attributes()->GetUVLayer(MeshUVLayer))
207           Если (Out->IsA(&MeshMask))
210             Объявляет — FDataflowImage OutMaskImage;
211             Вызывает OutMaskImage.CreateRGBA32F(ImageW, ImageH)
212             Объявляет — const FImageView SrcImage(ValidMask.GetData(), ImageW, ImageH, /*NumSlices*/1, ERawImageFormat::Type::G8, EGammaSpace::Linear);
213             Вызывает FImageCore::CopyImage(SrcImage, OutMaskImage.GetImage())
214             Вызывает SetValue(Context, OutMaskImage, &MeshMask)
215             Завершает вызов без значения
218           Если (TileWidth > 0)
220             Объявляет — const UE::Geometry::FIndex2i TileSize(TileWidth, TileWidth);
222             Объявляет — const int32 NumTilesX = ImageW / TileWidth;
223             Объявляет — const int32 NumTilesY = ImageH / TileWidth;
225             Объявляет — UE::Geometry::FIndex2i CurrentTileStart(0, 0);
227             Объявляет — bool bFoundValidTile = false;
228             Цикл — for (int32 TileX = 0; TileX < NumTilesX; ++TileX)
230               Цикл — for (int32 TileY = 0; TileY < NumTilesY; ++TileY)
232                 Записывает в CurrentTileStart значение UE::Geometry::FIndex2i(TileX * TileWidth, TileY * TileWidth)
233                 Записывает в bFoundValidTile значение UE::MeshResizing::Private::TileIsValid(CurrentTileStart, TileSize, ValidMask, ImageW, ImageH)
235                 Если (bFoundValidTile)
237                   Выходит из ближайшего цикла или switch — break;
242             Если (bFoundValidTile)
244               Объявляет — TArray<FLinearColor> TileBuffer;
245               Вызывает UE::MeshResizing::Private::GetTileData(TileBuffer, CurrentTileStart, TileSize, InImage.GetImage())
247               Объявляет — TArray<FLinearColor> OutImageBuffer;
248               Вызывает OutImageBuffer.SetNumUninitialized(ImageW * ImageH)
250               Цикл — for (int32 TileX = 0; TileX < NumTilesX + 1; ++TileX)
252                 Цикл — for (int32 TileY = 0; TileY < NumTilesY + 1; ++TileY)
254                   Вызывает UE::MeshResizing::Private::StampTileData(OutImageBuffer, ImageW, ImageH, TileBuffer, UE::Geometry::FIndex2i(TileX * TileWidth, TileY * TileWidth), TileSize)
258               Объявляет — const FImageView OutImageView(OutImageBuffer.GetData(), ImageW, ImageH, /*NumSlices*/1, ERawImageFormat::Type::RGBA32F, EGammaSpace::Linear);
260               Объявляет — FDataflowImage OutImage;
261               Вызывает OutImage.CreateRGBA32F(ImageW, ImageH)
262               Вызывает FImageCore::CopyImage(OutImageView, OutImage.GetImage())
264               Вызывает SetValue(Context, OutImage, &Image)
265               Завершает вызов без значения
267             Иначе
269               Вызывает Context.Warning(TEXT("Did not find valid Tile of the specified size in the UV region specified by ValidRegionMesh"), this, Out)
272           Иначе
274             Вызывает Context.Warning(TEXT("TileWidth is zero"), this, Out)
277         Иначе
279           Вызывает Context.Warning(TEXT("Image has zero dimension"), this, Out)
282       Иначе
284         Вызывает Context.Warning(TEXT("ValidRegionMesh has no UV Layer corresponding to index MeshUVLayer"), this, Out)
287     Иначе
289       Вызывает Context.Warning(TEXT("ValidRegionMesh has no DynamicMesh object"), this, Out)
294 Объявляет — const FDataflowImage DefaultMaskImage;
295 Вызывает SetValue(Context, DefaultMaskImage, &MeshMask)
297 Вызывает SafeForwardInput(Context, &Image, &Image)
```

<a id="sym-267104"></a>

## FMeshResizingGrowTileRegionNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.h, строка 45 · prototype

```
void FMeshResizingGrowTileRegionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267103)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267105"></a>

## UE::MeshResizing::RegisterTextureNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshResizingTextureNodes.h, строка 51 · prototype

```
void UE::MeshResizing::RegisterTextureNodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267096)

<a id="sym-267106"></a>

## UE::MeshResizing::Private::BlendMesh

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWarpNode.cpp, строка 17 · function

```
void UE::MeshResizing::Private::BlendMesh(FDynamicMesh3 & OutMesh,const FDynamicMesh3 & SourceMesh,const FDynamicMesh3 & TargetMesh,float Alpha)
```

AST · строки 17–35

```
23 Вызывает OutMesh.Copy(SourceMesh)
25 Вызывает ensure(SourceMesh.VertexCount() == TargetMesh.VertexCount())
26 Вызывает ensure(SourceMesh.VertexCount() == OutMesh.VertexCount())
28 Перебор — for (const int32 VertexIndex : TargetMesh.VertexIndicesItr())
30   Объявляет — const FVector3d SourceVert = SourceMesh.GetVertex(VertexIndex);
31   Объявляет — const FVector3d TargetVert = TargetMesh.GetVertex(VertexIndex);
32   Объявляет — const FVector3d FinalPoint = (1.0 - Alpha) * SourceVert + Alpha * TargetVert;
33   Вызывает OutMesh.SetVertex(VertexIndex, FinalPoint)
```

<a id="sym-267107"></a>

## UE::MeshResizing::Private::ApplyRefitToMesh_WrapDeform

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWarpNode.cpp, строка 38 · function

```
void UE::MeshResizing::Private::ApplyRefitToMesh_WrapDeform(FDynamicMesh3 & ResizedMesh,const FDynamicMesh3 & SourceMesh,const FDynamicMesh3 & TargetMesh,float Alpha)
```

AST · строки 38–95

```
44 Объявляет — using namespace UE::Geometry;
46 Объявляет — FDynamicMeshAABBTree3 SourceTree(&SourceMesh);
48 Операция — struct FEmbeddingInfo { int ClosestTriangle; FVector4d Weights; }
54 Объявляет — TArray<FEmbeddingInfo> EmbeddingInfo;
55 Вызывает EmbeddingInfo.SetNum(ResizedMesh.VertexCount())
57 Перебор — for (const int32 VertexIndex : ResizedMesh.VertexIndicesItr())
59   Записывает в EmbeddingInfo[VertexIndex].ClosestTriangle значение INDEX_NONE
61   Объявляет — const FVector3d VertexLocation = ResizedMesh.GetVertex(VertexIndex);
63   Объявляет — double NearestDistSqr;
64   Объявляет — const int32 NearTriID = SourceTree.FindNearestTriangle(VertexLocation, NearestDistSqr);
65   Если (NearTriID >= 0)
67     Объявляет — const FVector3d Normal = SourceMesh.GetTriNormal(NearTriID);
68     Объявляет — FVector3d TriPointA, TriPointB, TriPointC;
69     Вызывает SourceMesh.GetTriVertices(NearTriID, TriPointA, TriPointB, TriPointC)
70     Объявляет — const FPlane3d TriPlane(Normal, TriPointA);
71     Объявляет — const double Dist = TriPlane.DistanceTo(VertexLocation);
72     Объявляет — const FVector3d PointOnPlane = VertexLocation - Dist * Normal;
73     Объявляет — const FVector Bary = VectorUtil::BarycentricCoords(PointOnPlane, TriPointA, TriPointB, TriPointC);
75     Записывает в EmbeddingInfo[VertexIndex].ClosestTriangle значение NearTriID
76     Записывает в EmbeddingInfo[VertexIndex].Weights значение { Bary, Dist }
80 Перебор — for (const int32 VertexIndex : ResizedMesh.VertexIndicesItr())
82   Если (EmbeddingInfo[VertexIndex].ClosestTriangle != INDEX_NONE)
84     Объявляет — const FVector3d Normal = TargetMesh.GetTriNormal(EmbeddingInfo[VertexIndex].ClosestTriangle);
85     Объявляет — FVector3d TriPointA, TriPointB, TriPointC;
86     Вызывает TargetMesh.GetTriVertices(EmbeddingInfo[VertexIndex].ClosestTriangle, TriPointA, TriPointB, TriPointC)
88     Объявляет — const FVector4d& Weights = EmbeddingInfo[VertexIndex].Weights;
89     Объявляет — const FVector PointOnPlane = Weights[0] * TriPointA + Weights[1] * TriPointB + Weights[2] * TriPointC;
90     Объявляет — const FVector FinalPoint = PointOnPlane + Weights[3] * Normal;
92     Вызывает ResizedMesh.SetVertex(VertexIndex, FinalPoint)
```

<a id="sym-267108"></a>

## UE::MeshResizing::Private::ApplyRefitToMesh_RBFInterpolate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWarpNode.cpp, строка 97 · function

```
void UE::MeshResizing::Private::ApplyRefitToMesh_RBFInterpolate(FDynamicMesh3 & ResizedMesh,const FDynamicMesh3 & SourceMesh,const FDynamicMesh3 & TargetMesh,int32 NumInterpolationPoints,bool bInterpolateNormals)
```

AST · строки 97–121

```
104 Если (ResizedMesh.VertexCount() == 0)
106   Завершает вызов без значения
109 Объявляет — FMeshResizingRBFInterpolationData InterpolationData;
110 Вызывает FRBFInterpolation::GenerateWeights(SourceMesh, NumInterpolationPoints, InterpolationData)
113 Объявляет — TArray<FVector3f> TargetSamplePoints;
114 Вызывает TargetSamplePoints.Reserve(InterpolationData.SampleIndices.Num())
115 Перебор — for (const uint32 SampleIndex : InterpolationData.SampleIndices)
117   Вызывает TargetSamplePoints.Emplace(FVector3f(TargetMesh.GetVertex(SampleIndex)))
120 Вызывает FRBFInterpolation::DeformPoints(TargetSamplePoints, InterpolationData, bInterpolateNormals, ResizedMesh)
```

<a id="sym-267109"></a>

## FMeshWarpNode::FMeshWarpNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWarpNode.cpp, строка 125 · function

```
FMeshWarpNode::FMeshWarpNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 125–134

```
125 Инициализирует — : FDataflowNode(InParam, InGuid)
128 Вызывает RegisterInputConnection(&MeshToResize)
129 Вызывает RegisterInputConnection(&SourceMesh)
130 Вызывает RegisterInputConnection(&TargetMesh)
132 Вызывает RegisterOutputConnection(&BlendedTargetMesh, &SourceMesh)
133 Вызывает RegisterOutputConnection(&ResizedMesh, &MeshToResize)
```

<a id="sym-267110"></a>

## FMeshWarpNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWarpNode.cpp, строка 136 · function

```
void FMeshWarpNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 136–181

```
138 Объявляет — using namespace UE::Geometry;
141 Если (TObjectPtr<UDataflowMesh> InMeshToResize = GetValue(Context, &MeshToResize))
143   Если (TObjectPtr<UDataflowMesh> InSourceMesh = GetValue(Context, &SourceMesh))
145     Если (TObjectPtr<UDataflowMesh> InTargetMesh = GetValue(Context, &TargetMesh))
147       Если (InMeshToResize->GetDynamicMesh() && InSourceMesh->GetDynamicMesh() && InTargetMesh->GetDynamicMesh())
149         Объявляет — TObjectPtr<UDataflowMesh> OutResizedMesh = NewObject<UDataflowMesh>();
150         Объявляет — TObjectPtr<UDataflowMesh> OutBlendedTargetMesh = NewObject<UDataflowMesh>();
151         Объявляет — FDynamicMesh3 BlendedTargetFMesh;
152         Вызывает UE::MeshResizing::Private::BlendMesh(BlendedTargetFMesh, InSourceMesh->GetDynamicMeshRef(), InTargetMesh->GetDynamicMeshRef(), Alpha)
154         Объявляет — FDynamicMesh3 ResizeMesh;
155         Вызывает ResizeMesh.Copy(InMeshToResize->GetDynamicMeshRef())
156         Выбор ветви — switch (WarpMethod)
158           Ветка EMeshResizingWarpMethod::RBFInterpolate
159           Ветка default
160             Вызывает UE::MeshResizing::Private::ApplyRefitToMesh_RBFInterpolate(ResizeMesh, InSourceMesh->GetDynamicMeshRef(), BlendedTargetFMesh, NumInterpolationPoints, bInterpolateNormals)
161             Выходит из ближайшего цикла или switch — break;
162           Ветка EMeshResizingWarpMethod::WrapDeform
163             Вызывает UE::MeshResizing::Private::ApplyRefitToMesh_WrapDeform(ResizeMesh, InSourceMesh->GetDynamicMeshRef(), BlendedTargetFMesh, 1.0f)
164             Выходит из ближайшего цикла или switch — break;
167         Вызывает OutBlendedTargetMesh->SetDynamicMesh(MoveTemp(BlendedTargetFMesh))
168         Вызывает OutResizedMesh->SetDynamicMesh(MoveTemp(ResizeMesh))
169         Вызывает OutBlendedTargetMesh->SetMaterials(InTargetMesh->GetMaterials())
170         Вызывает OutResizedMesh->SetMaterials(InMeshToResize->GetMaterials())
171         Вызывает SetValue(Context, OutBlendedTargetMesh, &BlendedTargetMesh)
172         Вызывает SetValue(Context, OutResizedMesh, &ResizedMesh)
173         Завершает вызов без значения
179 Вызывает SafeForwardInput(Context, &MeshToResize, &ResizedMesh)
180 Вызывает SafeForwardInput(Context, &SourceMesh, &BlendedTargetMesh)
```

<a id="sym-267111"></a>

## FMeshWarpNode::DATAFLOW_NODE_RENDER_TYPE_START

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWarpNode.h, строка 25 · prototype

```
FMeshWarpNode::DATAFLOW_NODE_RENDER_TYPE_START()
```

[Одноимённые определения макроса](macros.md#macro-224)

<a id="sym-267112"></a>

## FMeshWarpNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWarpNode.h, строка 65 · prototype

```
void FMeshWarpNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267110)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267113"></a>

## UE::MeshResizing::RegisterMeshWrapNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 23 · function

```
void UE::MeshResizing::RegisterMeshWrapNodes()
```

AST · строки 23–28

```
25 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshWrapNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshWrapLandmarksNode)
```

<a id="sym-267114"></a>

## UE::MeshResizing::Private::PseudoRandomColor

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 34 · function

```
FLinearColor UE::MeshResizing::Private::PseudoRandomColor(int32 NumColorRotations)
```

AST · строки 34–44

```
36 Объявляет — constexpr uint8 Spread = 157;
37 Объявляет — uint8 Seed = Spread;
38 Записывает в NumColorRotations значение FMath::Abs(NumColorRotations)
39 Цикл — for (int32 Rotation = 0; Rotation < NumColorRotations; ++Rotation)
41   Обновляет Seed операцией += с Spread
43 Возвращает FLinearColor::MakeFromHSV8(Seed, 180, 140)
```

<a id="sym-267115"></a>

## UE::MeshResizing::Private::MakeDynamicMeshComponent

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 47 · function

```
TObjectPtr<UDynamicMeshComponent> UE::MeshResizing::Private::MakeDynamicMeshComponent(const TObjectPtr<UDataflowMesh> Mesh,const FName & MeshName,const TObjectPtr<AActor> RootActor)
```

AST · строки 47–76

```
49 Объявляет — static UMaterial* DefaultMaterial = nullptr;
50 Если (!DefaultMaterial)
53   Записывает в DefaultMaterial значение Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Dataflow/DataflowTwoSidedVertexMaterial")))
56 Если (Mesh)
58   Если (Mesh->GetDynamicMesh())
60     Объявляет — FDynamicMesh3 WrappedMeshCopy;
61     Вызывает WrappedMeshCopy.Copy(Mesh->GetDynamicMeshRef())
62     Объявляет — TObjectPtr<UDynamicMeshComponent> DynamicMeshComponent = NewObject<UDynamicMeshComponent>(RootActor);
63     Вызывает DynamicMeshComponent->SetMesh(MoveTemp(WrappedMeshCopy))
64     Если (Mesh->GetMaterials().IsEmpty())
66       Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(DefaultMaterial)
68     Иначе
70       Вызывает DynamicMeshComponent->ConfigureMaterialSet(Mesh->GetMaterials())
72     Возвращает DynamicMeshComponent
75 Возвращает nullptr
```

<a id="sym-267116"></a>

## FMeshWrapLandmarksNode::FMeshWrapLandmarksNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 79 · function

```
FMeshWrapLandmarksNode::FMeshWrapLandmarksNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 79–85

```
79 Инициализирует — : FDataflowNode(InParam, InGuid)
82 Вызывает RegisterInputConnection(&Mesh)
83 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
84 Вызывает RegisterOutputConnection(&Landmarks)
```

<a id="sym-267117"></a>

## FMeshWrapLandmarksNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 87 · function

```
void FMeshWrapLandmarksNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 87–97

```
89 Если (Out->IsA(&Landmarks))
91   Вызывает SetValue(Context, Landmarks, &Landmarks)
93 Если (Out->IsA(&Mesh))
95   Вызывает SafeForwardInput(Context, &Mesh, &Mesh)
```

<a id="sym-267118"></a>

## FMeshWrapLandmarksNode::CanDebugDrawViewMode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 100 · function

```
bool FMeshWrapLandmarksNode::CanDebugDrawViewMode(const FName & ViewMode) const
```

Результат определяет оператор == для левого операнда ViewMode и правого операнда UE::Dataflow::FDataflowConstruction3DViewMode::Name.

AST · строки 100–103

```
102 Возвращает ViewMode == UE::Dataflow::FDataflowConstruction3DViewMode::Name
```

<a id="sym-267119"></a>

## FMeshWrapLandmarksNode::DebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 105 · function

```
void FMeshWrapLandmarksNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 105–135

```
107 Вызывает DataflowRenderingInterface.SetPointSize(PointSize)
108 Если (bCanDebugDraw && (DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned))
110   Если (TObjectPtr<UDataflowMesh> InMesh = GetValue(Context, &Mesh))
112     Если (InMesh->GetDynamicMesh())
114       Объявляет — const TArray<FMeshWrapLandmark>& OutLandmarks = GetOutputValue(Context, &Landmarks, Landmarks);
115       Вызывает DataflowRenderingInterface.ReservePoints(OutLandmarks.Num())
117       Цикл — for (int32 Index = 0; Index < OutLandmarks.Num(); ++Index)
119         Если (InMesh->GetDynamicMeshRef().IsVertex(OutLandmarks[Index].VertexIndex))
121           Вызывает DataflowRenderingInterface.SetColor(UE::MeshResizing::Private::PseudoRandomColor(Index))
122           Объявляет — const FVector3d& Point = InMesh->GetDynamicMeshRef().GetVertexRef(OutLandmarks[Index].VertexIndex);
123           Вызывает DataflowRenderingInterface.DrawPoint(Point)
124           Если (bShowIndex || bShowIdentifier)
126             Объявляет — const FString IndexString = bShowIndex ? FString::FromInt(Index) : FString();
128             Вызывает DataflowRenderingInterface.DrawText3d(IndexString + FString(" ") + OutLandmarks[Index].Identifier, Point)
```

<a id="sym-267120"></a>

## FMeshWrapLandmarksNode::FLandmarksNodeChange::FLandmarksNodeChange

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 142 · function

```
FMeshWrapLandmarksNode::FLandmarksNodeChange::FLandmarksNodeChange(const FMeshWrapLandmarksNode & Node)
```

AST · строки 142–145

```
143 Инициализирует — : NodeGuid(Node.GetGuid()) , SavedLandmarks(Node.Landmarks)
145 Пустое тело функции.
```

<a id="sym-267121"></a>

## FMeshWrapLandmarksNode::FLandmarksNodeChange::ToString

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 151 · function

```
FString FMeshWrapLandmarksNode::FLandmarksNodeChange::ToString() const
```

Возвращает результат TEXT с аргументами "MeshWrapLandmarksNodeChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает TEXT("MeshWrapLandmarksNodeChange")
```

<a id="sym-267122"></a>

## FMeshWrapLandmarksNode::FLandmarksNodeChange::Apply

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 153 · function

```
void FMeshWrapLandmarksNode::FLandmarksNodeChange::Apply(UObject * Object)
```

Передаёт управление SwapApplyRevert с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает SwapApplyRevert(Object)
```

<a id="sym-267123"></a>

## FMeshWrapLandmarksNode::FLandmarksNodeChange::Revert

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 154 · function

```
void FMeshWrapLandmarksNode::FLandmarksNodeChange::Revert(UObject * Object)
```

Передаёт управление SwapApplyRevert с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает SwapApplyRevert(Object)
```

<a id="sym-267124"></a>

## FMeshWrapLandmarksNode::FLandmarksNodeChange::SwapApplyRevert

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 156 · function

```
void FMeshWrapLandmarksNode::FLandmarksNodeChange::SwapApplyRevert(UObject * Object)
```

AST · строки 156–169

```
158 Если (UDataflow* const Dataflow = Cast<UDataflow>(Object))
160   Если (const TSharedPtr<FDataflowNode> BaseNode = Dataflow->GetDataflow()->FindBaseNode(NodeGuid))
162     Если (FMeshWrapLandmarksNode* const Node = BaseNode->AsType<FMeshWrapLandmarksNode>())
164       Вызывает Swap(Node->Landmarks, SavedLandmarks)
165       Вызывает Node->Invalidate()
```

<a id="sym-267125"></a>

## FMeshWrapLandmarksNode::MakeSelectedNodeChange

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 172 · function

```
TUniquePtr<class FToolCommandChange> FMeshWrapLandmarksNode::MakeSelectedNodeChange(const FMeshWrapLandmarksNode & Node)
```

AST · строки 172–175

```
174 Возвращает MakeUnique<FMeshWrapLandmarksNode::FLandmarksNodeChange>(Node)
```

<a id="sym-267126"></a>

## FMeshWrapNode::FMeshWrapNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 177 · function

```
FMeshWrapNode::FMeshWrapNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 177–187

```
177 Инициализирует — : FDataflowPrimitiveNode(InParam, InGuid)
180 Вызывает RegisterInputConnection(&SourceTopologyMesh)
181 Вызывает RegisterInputConnection(&TargetShapeMesh)
182 Вызывает RegisterInputConnection(&SourceTopologyLandmarks)
183 Вызывает RegisterInputConnection(&TargetShapeLandmarks)
185 Вызывает RegisterOutputConnection(&WrappedMesh, &SourceTopologyMesh)
186 Вызывает RegisterOutputConnection(&MatchedLandmarks)
```

<a id="sym-267127"></a>

## FMeshWrapNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 189 · function

```
void FMeshWrapNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 189–240

```
191 Объявляет — using namespace UE::Geometry;
193 Если (Out->IsA<TArray<FMeshWrapCorrespondence>>(&MatchedLandmarks))
195   Вызывает SetValue(Context, CalculateMatchedLandmarks(Context), &MatchedLandmarks)
196   Завершает вызов без значения
199 Если (Out->IsA(&WrappedMesh))
201   Если (TObjectPtr<UDataflowMesh> InSourceTopologyMesh = GetValue(Context, &SourceTopologyMesh))
203     Если (TObjectPtr<UDataflowMesh> InTargetShapeMesh = GetValue(Context, &TargetShapeMesh))
205       Если (InSourceTopologyMesh->GetDynamicMesh() && InTargetShapeMesh->GetDynamicMesh())
207         Объявляет — const TArray<FMeshWrapCorrespondence>& InMatchedLandmarks = GetOutputValue(Context, &MatchedLandmarks, TArray<FMeshWrapCorrespondence>());
208         Объявляет — TArray<FWrapMeshCorrespondence> Correspondences;
209         Вызывает Correspondences.Reserve(InMatchedLandmarks.Num())
210         Перебор — for (const FMeshWrapCorrespondence& MatchedLandmark : InMatchedLandmarks)
212           Вызывает Correspondences.Emplace(MatchedLandmark.SourceVertexIndex, MatchedLandmark.TargetVertexIndex)
214         Объявляет — TObjectPtr<UDataflowMesh> OutWrappedMesh = NewObject<UDataflowMesh>();
215         Объявляет — FDynamicMesh3 WrappedFMesh;
216         Объявляет — FWrapMesh MeshWrapper(nullptr);
217         Записывает в MeshWrapper.MaxNumOuterIterations значение MaxNumOuterIterations
218         Записывает в MeshWrapper.NumInnerIterations значение NumInnerIterations
219         Записывает в MeshWrapper.ProjectionTolerance значение ProjectionTolerance
220         Записывает в MeshWrapper.LaplacianStiffness значение LaplacianStiffness
221         Записывает в MeshWrapper.InitialProjectionStiffness значение InitialProjectionStiffness
222         Записывает в MeshWrapper.ProjectionStiffnessMuliplier значение ProjectionStiffnessMuliplier
223         Записывает в MeshWrapper.CorrespondenceStiffness значение CorrespondenceStiffness
224         Записывает в MeshWrapper.LaplacianType значение FWrapMesh::ELaplacianType::AffineInvariant
225         Вызывает MeshWrapper.SetMesh(InSourceTopologyMesh->GetDynamicMesh())
227         Вызывает MeshWrapper.WrapToTargetShape(InTargetShapeMesh->GetDynamicMeshRef(), Correspondences, WrappedFMesh)
228         Вызывает OutWrappedMesh->SetDynamicMesh(MoveTemp(WrappedFMesh))
229         Вызывает OutWrappedMesh->SetMaterials(InSourceTopologyMesh->GetMaterials())
230         Вызывает SetValue(Context, OutWrappedMesh, &WrappedMesh)
232         Завершает вызов без значения
238   Вызывает SafeForwardInput(Context, &SourceTopologyMesh, &WrappedMesh)
```

<a id="sym-267128"></a>

## FMeshWrapNode::CanDebugDrawViewMode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 243 · function

```
bool FMeshWrapNode::CanDebugDrawViewMode(const FName & ViewMode) const
```

Результат определяет оператор == для левого операнда ViewMode и правого операнда UE::Dataflow::FDataflowConstruction3DViewMode::Name.

AST · строки 243–246

```
245 Возвращает ViewMode == UE::Dataflow::FDataflowConstruction3DViewMode::Name
```

<a id="sym-267129"></a>

## FMeshWrapNode::DebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 248 · function

```
void FMeshWrapNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 248–299

```
250 Объявляет — constexpr float PointSize = 5.f;
251 Вызывает DataflowRenderingInterface.SetPointSize(PointSize)
252 Если (DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned)
254   Если (TObjectPtr<UDataflowMesh> OutWrappedMesh = GetOutputValue(Context, &WrappedMesh, WrappedMesh))
256     Если (TObjectPtr<UDataflowMesh> InTargetShapeMesh = GetValue(Context, &TargetShapeMesh))
258       Если (TObjectPtr<UDataflowMesh> InSourceTopologyMesh = GetValue(Context, &SourceTopologyMesh))
260         Если (OutWrappedMesh->GetDynamicMesh() && InTargetShapeMesh->GetDynamicMesh() && InSourceTopologyMesh->GetDynamicMesh())
262           Объявляет — const TArray<FMeshWrapCorrespondence>& InSourceTargetCorrespondences = GetOutputValue(Context, &MatchedLandmarks, TArray<FMeshWrapCorrespondence>());
263           Вызывает DataflowRenderingInterface.ReservePoints((2 + (bDisplaySource ? 1 : 0) + (bDisplayTarget ? 1 : 0)) * InSourceTargetCorrespondences.Num())
265           Цикл — for (int32 Index = 0; Index < InSourceTargetCorrespondences.Num(); ++Index)
267             Объявляет — const FMeshWrapCorrespondence& Correspondence = InSourceTargetCorrespondences[Index];
268             Если (OutWrappedMesh->GetDynamicMeshRef().IsVertex(Correspondence.SourceVertexIndex) && InTargetShapeMesh->GetDynamicMeshRef().IsVertex(Correspondence.TargetVertexIndex) && InSourceTopologyMesh->GetDynamicMeshRef().IsVertex(Correspondence.SourceVertexIndex))
270               Вызывает DataflowRenderingInterface.SetColor(UE::MeshResizing::Private::PseudoRandomColor(Index))
271               Объявляет — const FVector3d& WrappedPoint = OutWrappedMesh->GetDynamicMeshRef().GetVertexRef(Correspondence.SourceVertexIndex);
272               Объявляет — const FVector3d& TargetPoint = InTargetShapeMesh->GetDynamicMeshRef().GetVertexRef(Correspondence.TargetVertexIndex);
273               Вызывает DataflowRenderingInterface.DrawPoint(WrappedPoint)
274               Вызывает DataflowRenderingInterface.DrawPoint(TargetPoint)
275               Вызывает DataflowRenderingInterface.DrawLine(WrappedPoint, TargetPoint)
276               Объявляет — const FString IndexString = FString::FromInt(Index) + FString(" ") + Correspondence.Identifier;
277               Вызывает DataflowRenderingInterface.DrawText3d(IndexString, WrappedPoint)
279               Если (bDisplaySource)
281                 Объявляет — const FVector3d OffsetSourcePoint = InSourceTopologyMesh->GetDynamicMeshRef().GetVertexRef(Correspondence.SourceVertexIndex) + FVector3d(SourceDisplayOffset, 0., 0.);
282                 Вызывает DataflowRenderingInterface.DrawPoint(OffsetSourcePoint)
283                 Вызывает DataflowRenderingInterface.DrawText3d(IndexString, OffsetSourcePoint)
286               Если (bDisplayTarget)
288                 Объявляет — const FVector3d OffsetTargetPoint = TargetPoint + FVector3d(TargetDisplayOffset, 0., 0.);
289                 Вызывает DataflowRenderingInterface.DrawPoint(OffsetTargetPoint)
290                 Вызывает DataflowRenderingInterface.DrawText3d(IndexString, OffsetTargetPoint)
```

<a id="sym-267130"></a>

## FMeshWrapNode::AddPrimitiveComponents

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 302 · function

```
void FMeshWrapNode::AddPrimitiveComponents(UE::Dataflow::FContext & Context,const TSharedPtr<const FManagedArrayCollection> RenderCollection,TObjectPtr<UObject> NodeOwner,TObjectPtr<AActor> RootActor,TArray<TObjectPtr<UPrimitiveComponent>> & PrimitiveComponents)
```

AST · строки 302–324

```
305 Если (bDisplaySource)
307   Объявляет — static const FName SourceMeshName(TEXT("SourceTopologyMesh"));
308   Если (TObjectPtr<UDynamicMeshComponent> SourceComp = UE::MeshResizing::Private::MakeDynamicMeshComponent(GetValue(Context, &SourceTopologyMesh), SourceMeshName, RootActor))
310     Вызывает SourceComp->SetWorldTransform(FTransform(FVector3d(SourceDisplayOffset, 0., 0.)))
311     Вызывает PrimitiveComponents.Add(SourceComp)
315 Если (bDisplayTarget)
317   Объявляет — static const FName TargetMeshName(TEXT("TargetShapeMesh"));
318   Если (TObjectPtr<UDynamicMeshComponent> TargetComp = UE::MeshResizing::Private::MakeDynamicMeshComponent(GetValue(Context, &TargetShapeMesh), TargetMeshName, RootActor))
320     Вызывает TargetComp->SetWorldTransform(FTransform(FVector3d(TargetDisplayOffset, 0., 0.)))
321     Вызывает PrimitiveComponents.Add(TargetComp)
```

<a id="sym-267131"></a>

## FMeshWrapNode::CalculateMatchedLandmarks

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/MeshWrapNode.cpp, строка 326 · function

```
TArray<FMeshWrapCorrespondence> FMeshWrapNode::CalculateMatchedLandmarks(UE::Dataflow::FContext & Context) const
```

AST · строки 326–354

```
328 Объявляет — const TArray<FMeshWrapLandmark>& InSourceLandmarks = GetValue(Context, &SourceTopologyLandmarks);
329 Объявляет — const TArray<FMeshWrapLandmark>& InTargetLandmarks = GetValue(Context, &TargetShapeLandmarks);
332 Объявляет — TMap<FString, int32> SourceLandmarkMap;
333 Вызывает SourceLandmarkMap.Reserve(InSourceLandmarks.Num())
334 Перебор — for (const FMeshWrapLandmark& SourceLandmark : InSourceLandmarks)
336   Вызывает SourceLandmarkMap.Add(SourceLandmark.Identifier, SourceLandmark.VertexIndex)
339 Объявляет — TArray<FMeshWrapCorrespondence> Result;
340 Вызывает Result.Reserve(InSourceLandmarks.Num())
342 Перебор — for (const FMeshWrapLandmark& TargetLandmark : InTargetLandmarks)
344   Если (const int32* SourceVertex = SourceLandmarkMap.Find(TargetLandmark.Identifier))
346     Объявляет — FMeshWrapCorrespondence& Correspondence = Result.AddDefaulted_GetRef();
347     Записывает в Correspondence.Identifier значение TargetLandmark.Identifier
348     Записывает в Correspondence.SourceVertexIndex значение *SourceVertex
349     Записывает в Correspondence.TargetVertexIndex значение TargetLandmark.VertexIndex
353 Возвращает Result
```

<a id="sym-267132"></a>

## FGenerateRBFResizingWeightsNode::FGenerateRBFResizingWeightsNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.cpp, строка 22 · function

```
FGenerateRBFResizingWeightsNode::FGenerateRBFResizingWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 22–30

```
22 Инициализирует — : FDataflowNode(InParam, InGuid)
25 Вызывает RegisterInputConnection(&SourceMesh)
26 Вызывает RegisterInputConnection(&NumInterpolationPoints)
27 Вызывает RegisterInputConnection(&MeshToResize)
29 Вызывает RegisterOutputConnection(&InterpolationData)
```

<a id="sym-267133"></a>

## FGenerateRBFResizingWeightsNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.cpp, строка 32 · function

```
void FGenerateRBFResizingWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 32–48

```
34 Объявляет — using namespace UE::Geometry;
35 Если (Out->IsA<FMeshResizingRBFInterpolationData>(&InterpolationData))
37   Объявляет — FMeshResizingRBFInterpolationData Result;
38   Если (TObjectPtr<UDataflowMesh> InSourceMesh = GetValue(Context, &SourceMesh))
40     Если (InSourceMesh->GetDynamicMesh())
42       Вызывает UE::MeshResizing::FRBFInterpolation::GenerateWeights(InSourceMesh->GetDynamicMeshRef(), GetValue(Context, &NumInterpolationPoints), Result)
46   Вызывает SetValue(Context, MoveTemp(Result), &InterpolationData)
```

<a id="sym-267134"></a>

## FGenerateRBFResizingWeightsNode::CanDebugDrawViewMode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.cpp, строка 51 · function

```
bool FGenerateRBFResizingWeightsNode::CanDebugDrawViewMode(const FName & ViewMode) const
```

Результат определяет оператор == для левого операнда ViewMode и правого операнда UE::Dataflow::FDataflowConstruction3DViewMode::Name.

AST · строки 51–54

```
53 Возвращает ViewMode == UE::Dataflow::FDataflowConstruction3DViewMode::Name
```

<a id="sym-267135"></a>

## FGenerateRBFResizingWeightsNode::DebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.cpp, строка 56 · function

```
void FGenerateRBFResizingWeightsNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 56–73

```
58 Если (DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned)
60   Объявляет — const FMeshResizingRBFInterpolationData& OutInterpolationData = GetOutputValue(Context, &InterpolationData, InterpolationData);
61   Если (OutInterpolationData.SampleIndices.Num())
63     Вызывает DataflowRenderingInterface.SetColor(FLinearColor::Yellow)
64     Вызывает DataflowRenderingInterface.SetPointSize(2.f)
66     Вызывает DataflowRenderingInterface.ReservePoints(OutInterpolationData.SampleRestPositions.Num())
67     Перебор — for (const FVector3f& Pos : OutInterpolationData.SampleRestPositions)
69       Вызывает DataflowRenderingInterface.DrawPoint(FVector(Pos))
```

<a id="sym-267136"></a>

## FApplyRBFResizingNode::FApplyRBFResizingNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.cpp, строка 76 · function

```
FApplyRBFResizingNode::FApplyRBFResizingNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 76–86

```
76 Инициализирует — : FDataflowNode(InParam, InGuid)
79 Вызывает RegisterInputConnection(&MeshToResize)
80 Вызывает RegisterInputConnection(&TargetSkeletalMesh)
81 Вызывает RegisterInputConnection(&TargetSkeletalMeshLODIndex)
82 Вызывает RegisterInputConnection(&TargetMesh)
83 Вызывает RegisterInputConnection(&InterpolationData)
85 Вызывает RegisterOutputConnection(&ResizedMesh, &MeshToResize)
```

<a id="sym-267137"></a>

## FApplyRBFResizingNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.cpp, строка 89 · function

```
void FApplyRBFResizingNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST с фрагментами · строки 89–155

```
91 Если (Out->IsA<TObjectPtr<const UDataflowMesh>>(&ResizedMesh))
93   Если (TObjectPtr<const UDataflowMesh> InMeshToResize = GetValue(Context, &MeshToResize))
95     Ветка препроцессора — #if WITH_EDITORONLY_DATA
96       Если (bUseSkeletalMeshTarget)
98         Если (TObjectPtr<const USkeletalMesh> InTargetSKM = GetValue(Context, &TargetSkeletalMesh))
100           Объявляет — const int32 InLODIndex = GetValue(Context, &TargetSkeletalMeshLODIndex);
101           Если (const FMeshDescription* const MeshDescription = InTargetSKM->GetMeshDescription(InLODIndex))
103             Объявляет — const FMeshResizingRBFInterpolationData& InInterpolationData = GetValue(Context, &InterpolationData);
104             Если (InMeshToResize->GetDynamicMesh() && InInterpolationData.SampleIndices.Num())
106               Объявляет — TObjectPtr<UDataflowMesh> OutResizedMesh = NewObject<UDataflowMesh>();
107               Объявляет — FDynamicMesh3 ResizeMesh;
108               Вызывает ResizeMesh.Copy(InMeshToResize->GetDynamicMeshRef())
111               Вызывает UE::MeshResizing::FRBFInterpolation::DeformPoints(*MeshDescription, InInterpolationData, bInterpolateNormals, ResizeMesh)
112               Вызывает OutResizedMesh->SetDynamicMesh(MoveTemp(ResizeMesh))
113               Вызывает OutResizedMesh->SetMaterials(InMeshToResize->GetMaterials())
114               Вызывает SetValue<TObjectPtr<const UDataflowMesh>>(Context, OutResizedMesh, &ResizedMesh)
115               Завершает вызов без значения
120       Фрагмент с неоднозначным синтаксисом — else
123     Если (TObjectPtr<const UDataflowMesh> InTargetMesh = GetValue(Context, &TargetMesh))
125       Объявляет — const FMeshResizingRBFInterpolationData& InInterpolationData = GetValue(Context, &InterpolationData);
127       Если (InMeshToResize->GetDynamicMesh() && InTargetMesh->GetDynamicMesh() && InInterpolationData.SampleIndices.Num())
129         Объявляет — TObjectPtr<UDataflowMesh> OutResizedMesh = NewObject<UDataflowMesh>();
130         Объявляет — FDynamicMesh3 ResizeMesh;
131         Вызывает ResizeMesh.Copy(InMeshToResize->GetDynamicMeshRef())
133         Объявляет — const FDynamicMesh3& TargetMeshRef = InTargetMesh->GetDynamicMeshRef();
136         Объявляет — TArray<FVector3f> TargetSamplePoints;
137         Вызывает TargetSamplePoints.Reserve(InInterpolationData.SampleIndices.Num())
138         Перебор — for (const uint32 SampleIndex : InInterpolationData.SampleIndices)
140           Вызывает TargetSamplePoints.Emplace(FVector3f(TargetMeshRef.GetVertex(SampleIndex)))
143         Вызывает UE::MeshResizing::FRBFInterpolation::DeformPoints(TargetSamplePoints, InInterpolationData, bInterpolateNormals, ResizeMesh)
144         Вызывает OutResizedMesh->SetDynamicMesh(MoveTemp(ResizeMesh))
145         Вызывает OutResizedMesh->SetMaterials(InMeshToResize->GetMaterials())
146         Вызывает SetValue<TObjectPtr<const UDataflowMesh>>(Context, OutResizedMesh, &ResizedMesh)
147         Завершает вызов без значения
153   Вызывает SafeForwardInput(Context, &MeshToResize, &ResizedMesh)
```

<a id="sym-267138"></a>

## FGenerateRBFResizingWeightsNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.h, строка 47 · prototype

```
void FGenerateRBFResizingWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267133)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267139"></a>

## FGenerateRBFResizingWeightsNode::CanDebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.h, строка 49 · function

```
bool FGenerateRBFResizingWeightsNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-267140"></a>

## FGenerateRBFResizingWeightsNode::CanDebugDrawViewMode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.h, строка 53 · prototype

```
bool FGenerateRBFResizingWeightsNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267134)

<a id="sym-267141"></a>

## FGenerateRBFResizingWeightsNode::DebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.h, строка 54 · prototype

```
void FGenerateRBFResizingWeightsNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267135)

<a id="sym-267142"></a>

## FApplyRBFResizingNode::FApplyRBFResizingNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.h, строка 69 · prototype

```
FApplyRBFResizingNode::FApplyRBFResizingNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0268.md#sym-267136)

<a id="sym-267143"></a>

## FApplyRBFResizingNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/RBFInterpolationNodes.h, строка 110 · prototype

```
void FApplyRBFResizingNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267137)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267144"></a>

## UE::MeshResizing::RegisterUVMeshTransformNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVMeshTransformNode.cpp, строка 14 · function

```
void UE::MeshResizing::RegisterUVMeshTransformNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FUVMeshTransformNode. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUVMeshTransformNode)
```

<a id="sym-267145"></a>

## FUVMeshTransformNode::FUVMeshTransformNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVMeshTransformNode.cpp, строка 20 · function

```
FUVMeshTransformNode::FUVMeshTransformNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 20–27

```
21 Инициализирует — : FDataflowNode(InParam, InGuid)
23 Вызывает RegisterInputConnection(&Mesh)
24 Вызывает RegisterInputConnection(&UVChannelIndex)
25 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
26 Вызывает RegisterOutputConnection(&UVChannelIndex, &UVChannelIndex)
```

<a id="sym-267146"></a>

## FUVMeshTransformNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVMeshTransformNode.cpp, строка 29 · function

```
void FUVMeshTransformNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 29–85

```
31 Объявляет — using namespace UE::Geometry;
32 Объявляет — using namespace UE::MeshResizing;
34 Если (Out->IsA(&UVChannelIndex))
36   Вызывает SafeForwardInput(Context, &UVChannelIndex, &UVChannelIndex)
37   Завершает вызов без значения
39 Иначе
39   Если (Out->IsA(&Mesh))
41     Если (const TObjectPtr<const UDataflowMesh> InMesh = GetValue(Context, &Mesh))
43       Если (InMesh->GetDynamicMesh())
45         Объявляет — const int32 UVChannel = GetValue(Context, &UVChannelIndex);
47         Если (InMesh->GetDynamicMeshRef().HasAttributes() && InMesh->GetDynamicMeshRef().Attributes()->NumUVLayers() > UVChannel && UVChannel >= 0)
49           Объявляет — const FDynamicMeshUVOverlay* const InMeshUVOverlay = InMesh->GetDynamicMeshRef().Attributes()->GetUVLayer(UVChannel);
51           Объявляет — FDynamicMesh3 OutMesh;
52           Вызывает OutMesh.Copy(InMesh->GetDynamicMeshRef())
53           Объявляет — FDynamicMeshUVOverlay* const OutMeshUVOverlay = OutMesh.Attributes()->GetUVLayer(UVChannel);
55           Вызывает checkf(InMeshUVOverlay->ElementCount() == OutMeshUVOverlay->ElementCount(), TEXT("Newly created UV overlay doesn't have the same size as input UV overlay"))
57           Объявляет — const FTransform2f Transform = FTransform2f{ FScale2f(Scale) }.Concatenate(FTransform2f{ FQuat2f{FMath::DegreesToRadians(Rotation)}, Translation });
59           Перебор — for (int32 ElementIndex : InMeshUVOverlay->ElementIndicesItr())
61             Объявляет — const FVector2f NewUV = Transform.TransformPoint(InMeshUVOverlay->GetElement(ElementIndex));
62             Вызывает OutMeshUVOverlay->SetElement(ElementIndex, NewUV)
65           Объявляет — TObjectPtr<UDataflowMesh> OutDataflowMesh = NewObject<UDataflowMesh>();
66           Вызывает OutDataflowMesh->SetDynamicMesh(MoveTemp(OutMesh))
67           Вызывает OutDataflowMesh->SetMaterials(InMesh->GetMaterials())
68           Вызывает SetValue(Context, OutDataflowMesh, &Mesh)
69           Вызывает SetValue(Context, UVChannel, &UVChannelIndex)
70           Завершает вызов без значения
72         Иначе
74           Вызывает Context.Warning(TEXT("Invalid UVChannelIndex or the input mesh does not have an AttributeSet"), this, Out)
77       Иначе
79         Вызывает Context.Warning(TEXT("Input mesh does not have a DynamicMesh object"), this, Out)
83     Вызывает SafeForwardInput(Context, &Mesh, &Mesh)
```

<a id="sym-267147"></a>

## FUVMeshTransformNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVMeshTransformNode.h, строка 39 · prototype

```
void FUVMeshTransformNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267146)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267148"></a>

## UE::MeshResizing::RegisterUVMeshTransformNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVMeshTransformNode.h, строка 47 · prototype

```
void UE::MeshResizing::RegisterUVMeshTransformNodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267144)

<a id="sym-267149"></a>

## UE::Chaos::OutfitAsset::Private::GetNumUVLayers

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVResizeControllerNode.cpp, строка 17 · function

```
int32 UE::Chaos::OutfitAsset::Private::GetNumUVLayers(const TObjectPtr<const UDataflowMesh> DataflowMesh)
```

AST · строки 17–29

```
19 Объявляет — using namespace UE::Geometry;
21 Если (const FDynamicMesh3* const DynamicMesh = DataflowMesh->GetDynamicMesh())
23   Если (const FDynamicMeshAttributeSet* const Attributes = DynamicMesh->Attributes())
25     Возвращает Attributes->NumUVLayers()
28 Возвращает 0
```

<a id="sym-267150"></a>

## UE::Chaos::OutfitAsset::Private::FindUVChannelParameterNames

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVResizeControllerNode.cpp, строка 36 · function

```
TArray<FString> UE::Chaos::OutfitAsset::Private::FindUVChannelParameterNames(const TObjectPtr<const UMaterialInterface> & Material,const FString & TextureSuffix,const FString & UVChannelSuffix,const int32 NumUVLayers)
```

AST · строки 36–81

```
42 Объявляет — TArray<FString> UVChannelParameterNames;
44 Если (Material)
47   Объявляет — TArray<FMaterialParameterInfo> TextureParameterInfos;
48   Объявляет — TArray<FGuid> TextureParameterIds;
49   Вызывает Material->GetAllTextureParameterInfo(TextureParameterInfos, TextureParameterIds)
51   Перебор — for (const FMaterialParameterInfo& TextureParameterInfo : TextureParameterInfos)
54     Объявляет — const FString TextureParameterName = TextureParameterInfo.Name.ToString();
55     Если (TextureParameterName.EndsWith(TextureSuffix))
58       Объявляет — UTexture* Texture;
59       Если (Material->GetTextureParameterValue(TextureParameterInfo, Texture) && Texture)
61         Если (Texture->GetTextureAddressX() == TA_Wrap && Texture->GetTextureAddressY() == TA_Wrap)
65           Объявляет — const FString UVChannelParameterName = TextureParameterName.LeftChop(TextureSuffix.Len()) + UVChannelSuffix;
66           Объявляет — float Value;
67           Если (Material->GetScalarParameterValue(*UVChannelParameterName, Value))
69             Объявляет — const int32 UVChannelIndex = (int32)Value;
70             Если (UVChannelIndex < NumUVLayers)
72               Вызывает UVChannelParameterNames.Emplace(UVChannelParameterName)
80 Возвращает UVChannelParameterNames
```

<a id="sym-267151"></a>

## FUVResizeControllerNode::FUVResizeControllerNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVResizeControllerNode.cpp, строка 84 · function

```
FUVResizeControllerNode::FUVResizeControllerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 84–92

```
85 Инициализирует — : FDataflowNode(InParam, InGuid)
87 Вызывает RegisterInputConnection(&Mesh)
88 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
89 Вызывает RegisterOutputConnection(&UVChannelIndices)
90 Вызывает RegisterOutputConnection(&SourceUVChannelIndices)
91 Вызывает RegisterOutputConnection(&bHasUVChannelsToResize)
```

<a id="sym-267152"></a>

## FUVResizeControllerNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVResizeControllerNode.cpp, строка 94 · function

```
void FUVResizeControllerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 94–272

```
96 Объявляет — using namespace UE::Chaos::OutfitAsset;
98 Если (Out->IsA(&Mesh) || Out->IsA(&UVChannelIndices) || Out->IsA(&bHasUVChannelsToResize))
100   Объявляет — bool bOutHasUVChannelsToResize = false;
103   Если (const TObjectPtr<UDataflowMesh> InMesh = GetValue(Context, &Mesh))
105     Ветка препроцессора — #if WITH_EDITOR
106       Если (GIsEditor)
108         Объявляет — TArray<int32> UVChannelRemaps;
109         Вызывает UVChannelRemaps.Init(INDEX_NONE, MAX_TEXCOORDS)
111         Объявляет — const int32 NumUVLayers = Private::GetNumUVLayers(InMesh);
112         Если (NumUVLayers > 0 && NumUVLayers < Private::MaxUVChannelsForResizing)
114           Вызывает check(InMesh && InMesh->GetDynamicMesh() && InMesh->GetDynamicMesh()->Attributes())
117           Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
118           Вызывает DynamicMesh.Copy(*InMesh->GetDynamicMesh())
119           Вызывает DynamicMesh.EnableAttributes()
121           Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& InMaterials = InMesh->GetMaterials();
122           Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterials;
123           Вызывает OutMaterials.Reserve(InMaterials.Num())
125           Перебор — for (const TObjectPtr<UMaterialInterface>& Material : InMaterials)
127             Объявляет — const TArray<FString> UVChannelParameterNames = Private::FindUVChannelParameterNames(Material, TextureSuffix, UVChannelSuffix, NumUVLayers);
128             Если (UVChannelParameterNames.Num())
130               Вызывает check(Material)
133               Объявляет — TArray<float> UVChannelParameterIndices;
134               Вызывает UVChannelParameterIndices.SetNumZeroed(UVChannelParameterNames.Num())
136               Цикл — for (int32 ParameterIndex = 0; ParameterIndex < UVChannelParameterNames.Num(); ++ParameterIndex)
138                 Объявляет — const FString& UVChannelParameterName = UVChannelParameterNames[ParameterIndex];
140                 Объявляет — float Value;
141                 Если (ensure(Material->GetScalarParameterValue(*UVChannelParameterName, Value)))
143                   Объявляет — const int32 SourceUVChannelIndex = (int32)Value;
144                   Если (UVChannelRemaps.IsValidIndex(SourceUVChannelIndex))
146                     Объявляет — int32& UVChannelIndex = UVChannelRemaps[SourceUVChannelIndex];
147                     Если (UVChannelIndex == INDEX_NONE)
150                       Записывает в UVChannelIndex значение DynamicMesh.Attributes()->NumUVLayers()
151                       Вызывает DynamicMesh.Attributes()->SetNumUVLayers(UVChannelIndex + 1)
152                       Объявляет — const UE::Geometry::FDynamicMeshUVOverlay* const SourceUVLayer = DynamicMesh.Attributes()->GetUVLayer(SourceUVChannelIndex);
153                       Вызывает check(SourceUVLayer)
154                       Вызывает DynamicMesh.Attributes()->GetUVLayer(UVChannelIndex)->Copy(*SourceUVLayer)
156                     Записывает в UVChannelParameterIndices[ParameterIndex] значение (float)UVChannelIndex
162               Объявляет — UMaterialInstanceConstant* MaterialInstance;
163               Объявляет — const FString MaterialPackagePath = FPackageName::GetLongPackagePath(Material->GetOutermost()->GetName());
164               Объявляет — const FString MaterialName = Material->GetName() + TEXT("_UVResized_");
165               Объявляет — const FString MaterialPackageName = FPaths::Combine(MaterialPackagePath, MaterialName);
166               Объявляет — FString MaterialPackageNameNumbered;
168               Цикл — for (int32 Suffix = 0; ; ++Suffix)
171                 Записывает в MaterialPackageNameNumbered значение MaterialPackageName + FString::FromInt(Suffix)
173                 Если (const UPackage* const Package = FindPackage(nullptr, *MaterialPackageNameNumbered))
175                   Записывает в MaterialInstance значение Cast<UMaterialInstanceConstant>(Package->FindAssetInPackage())
177                 Иначе
179                   Записывает в MaterialInstance значение nullptr
180                   Выходит из ближайшего цикла или switch — break;
182                 Если (MaterialInstance && MaterialInstance->Parent == Material)
184                   Объявляет — bool bIsIdentical = true;
185                   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < UVChannelParameterNames.Num(); ++ParameterIndex)
187                     Объявляет — const FString& UVChannelParameterName = UVChannelParameterNames[ParameterIndex];
188                     Объявляет — float Value;
189                     Если (!MaterialInstance->GetScalarParameterValue(*UVChannelParameterName, Value) || Value != UVChannelParameterIndices[ParameterIndex])
192                       Записывает в bIsIdentical значение false
193                       Выходит из ближайшего цикла или switch — break;
196                   Если (bIsIdentical)
198                     Выходит из ближайшего цикла или switch — break;
203               Если (!MaterialInstance)
205                 Записывает в MaterialInstance значение Cast<UMaterialInstanceConstant>(Context.AddAsset(MaterialPackageNameNumbered, UMaterialInstanceConstant::StaticClass()))
207                 Если (ensure(MaterialInstance))
210                   Вызывает MaterialInstance->SetParentEditorOnly(Material)
212                   Цикл — for (int32 ParameterIndex = 0; ParameterIndex < UVChannelParameterNames.Num(); ++ParameterIndex)
214                     Объявляет — const FString& UVChannelParameterName = UVChannelParameterNames[ParameterIndex];
215                     Вызывает MaterialInstance->SetScalarParameterValueEditorOnly(*UVChannelParameterName, UVChannelParameterIndices[ParameterIndex])
219                   Вызывает MaterialInstance->PreEditChange(nullptr)
220                   Вызывает MaterialInstance->PostEditChange()
224               Вызывает OutMaterials.Emplace(MaterialInstance)
225               Переходит к следующей итерации — continue;
227             Вызывает OutMaterials.Emplace(Material)
231           Объявляет — TObjectPtr<UDataflowMesh> OutMesh = NewObject<UDataflowMesh>();
232           Вызывает OutMesh->SetDynamicMesh(MoveTemp(DynamicMesh))
233           Вызывает OutMesh->SetMaterials(OutMaterials)
234           Вызывает SetValue(Context, OutMesh, &Mesh)
236           Объявляет — TArray<int32> OutUVChannelIndices;
237           Объявляет — TArray<int32> OutSourceUVChannelIndices;
238           Цикл — for (int32 Index = 0; Index < UVChannelRemaps.Num(); ++Index)
240             Объявляет — const int32 UVChannelRemap = UVChannelRemaps[Index];
241             Если (UVChannelRemap != INDEX_NONE)
243               Вызывает OutUVChannelIndices.Emplace(UVChannelRemap)
244               Вызывает OutSourceUVChannelIndices.Emplace(Index)
247           Вызывает SetValue(Context, OutUVChannelIndices.Num() > 0, &bHasUVChannelsToResize)
248           Вызывает SetValue(Context, MoveTemp(OutUVChannelIndices), &UVChannelIndices)
249           Вызывает SetValue(Context, MoveTemp(OutSourceUVChannelIndices), &SourceUVChannelIndices)
251           Завершает вызов без значения
253         Иначе
255           Вызывает Context.Warning( FString::Printf(TEXT("[%s] isn't a valid mesh with at least %d free UV channels to allow for UV resizing operations."), *InMesh->GetName(), Private::MaxUVChannelsForResizing), this, Out)
265   Объявляет — TArray<int32> OutUVChannelIndices;
266   Объявляет — TArray<int32> OutSourceUVChannelIndices;
267   Вызывает SafeForwardInput(Context, &Mesh, &Mesh)
268   Вызывает SetValue(Context, MoveTemp(OutUVChannelIndices), &UVChannelIndices)
269   Вызывает SetValue(Context, MoveTemp(OutSourceUVChannelIndices), &SourceUVChannelIndices)
270   Вызывает SetValue(Context, false, &bHasUVChannelsToResize)
```

<a id="sym-267153"></a>

## FUVResizeControllerNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVResizeControllerNode.h, строка 50 · prototype

```
void FUVResizeControllerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267152)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267154"></a>

## UE::MeshResizing::RegisterUVUnwrapNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.cpp, строка 13 · function

```
void UE::MeshResizing::RegisterUVUnwrapNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FUVUnwrapNode. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUVUnwrapNode)
```

<a id="sym-267155"></a>

## UE::MeshResizing::Private::UVIslandArea

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.cpp, строка 20 · function

```
float UE::MeshResizing::Private::UVIslandArea(const TArray<int32> & TriangleIndices,const UE::Geometry::FDynamicMeshUVOverlay & UVOverlay)
```

AST · строки 20–31

```
22 Объявляет — float TotalArea = 0.0;
23 Перебор — for (const int32 TID : TriangleIndices)
25   Объявляет — FVector2f A, B, C;
26   Вызывает UVOverlay.GetTriElements(TID, A, B, C)
27   Объявляет — const float TriangleArea = 0.5 * FMath::Abs((B - A)[0] * (C - A)[1] - (B - A)[1] * (C - A)[0]);
28   Обновляет TotalArea операцией += с TriangleArea
30 Возвращает TotalArea
```

<a id="sym-267156"></a>

## UE::MeshResizing::Private::FirstNonZeroTriangleOrientation

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.cpp, строка 35 · function

```
int32 UE::MeshResizing::Private::FirstNonZeroTriangleOrientation(const TArray<int32> & TriangleIndices,const UE::Geometry::FDynamicMeshUVOverlay & UVOverlay)
```

AST · строки 35–48

```
37 Перебор — for (const int32 TID : TriangleIndices)
39   Объявляет — FVector2f A, B, C;
40   Вызывает UVOverlay.GetTriElements(TID, A, B, C)
41   Объявляет — const float TriOrientation = (B - A)[0] * (C - A)[1] - (B - A)[1] * (C - A)[0];
42   Если (FMath::Abs(TriOrientation) > UE_SMALL_NUMBER)
44     Возвращает TMathUtil<float>::SignAsInt(TriOrientation)
47 Возвращает 0
```

<a id="sym-267157"></a>

## UE::MeshResizing::Private::FlipUCoordinates

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.cpp, строка 50 · function

```
void UE::MeshResizing::Private::FlipUCoordinates(const TArray<int32> & TriangleIndices,UE::Geometry::FDynamicMeshUVOverlay & UVOverlay)
```

AST · строки 50–76

```
52 Объявляет — TSet<int32> ElementIndices;
53 Перебор — for (const int32 TriID : TriangleIndices)
55   Объявляет — const UE::Geometry::FIndex3i Elements = UVOverlay.GetTriangle(TriID);
56   Вызывает ElementIndices.Add(Elements[0])
57   Вызывает ElementIndices.Add(Elements[1])
58   Вызывает ElementIndices.Add(Elements[2])
61 Объявляет — float MinU = UE_BIG_NUMBER;
62 Объявляет — float MaxU = -UE_BIG_NUMBER;
63 Перебор — for (const int32 ElementID : ElementIndices)
65   Объявляет — const FVector2f Elem = UVOverlay.GetElement(ElementID);
66   Записывает в MinU значение FMath::Min(MinU, Elem[0])
67   Записывает в MaxU значение FMath::Max(MaxU, Elem[0])
70 Перебор — for (const int32 ElementID : ElementIndices)
72   Объявляет — FVector2f UV = UVOverlay.GetElement(ElementID);
73   Записывает в UV[0] значение MaxU - UV[0] + MinU
74   Вызывает UVOverlay.SetElement(ElementID, UV)
```

<a id="sym-267158"></a>

## FUVUnwrapNode::FUVUnwrapNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.cpp, строка 81 · function

```
FUVUnwrapNode::FUVUnwrapNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 81–88

```
82 Инициализирует — : FDataflowNode(InParam, InGuid)
84 Вызывает RegisterInputConnection(&Mesh)
85 Вызывает RegisterInputConnection(&UVChannelIndex)
86 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
87 Вызывает RegisterOutputConnection(&UVChannelIndex, &UVChannelIndex)
```

<a id="sym-267159"></a>

## FUVUnwrapNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.cpp, строка 92 · function

```
void FUVUnwrapNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 92–191

```
94 Объявляет — using namespace UE::Geometry;
95 Объявляет — using namespace UE::MeshResizing;
97 Если (Out->IsA(&UVChannelIndex))
99   Вызывает SafeForwardInput(Context, &UVChannelIndex, &UVChannelIndex)
100   Завершает вызов без значения
102 Иначе
102   Если (Out->IsA(&Mesh))
104     Если (TObjectPtr<UDataflowMesh> InOutMesh = GetValue(Context, &Mesh))
106       Если (InOutMesh->GetDynamicMesh() && InOutMesh->GetDynamicMesh()->HasAttributes())
108         Объявляет — const int32 UVChannel = GetValue(Context, &UVChannelIndex);
110         Объявляет — FDynamicMesh3 EditMesh;
111         Вызывает EditMesh.Copy(InOutMesh->GetDynamicMeshRef())
113         Если (UVChannel >= 0 && UVChannel < EditMesh.Attributes()->NumUVLayers())
115           Объявляет — constexpr bool bCreateIfMissing = false;
116           Объявляет — FDynamicMeshUVEditor UVEditor(&EditMesh, UVChannel, bCreateIfMissing);
118           Если (FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(UVChannel))
120             Объявляет — FMeshConnectedComponents UVIslands(&EditMesh);
121             Вызывает UVIslands.FindConnectedTriangles([UVOverlay](int32 Triangle0, int32 Triangle1) { return UVOverlay ? UVOverlay->AreTrianglesConnected(Triangle0, Triangle1) : false; })
126             Перебор — for (const FMeshConnectedComponents::FComponent& Island : UVIslands.Components)
128               Если (!ensure(Island.Indices.Num() > 0))
130                 Переходит к следующей итерации — continue;
133               Объявляет — const float IslandArea = Private::UVIslandArea(Island.Indices, *UVOverlay);
135               Если (IslandArea < UE_SMALL_NUMBER)
137                 Переходит к следующей итерации — continue;
140               Объявляет — const int32 InitialOrientation = Private::FirstNonZeroTriangleOrientation(Island.Indices, *UVOverlay);
142               Выбор ветви — switch (Method)
144                 Ветка EUVUnwrapMethod::ExponentialMap
145                   Вызывает UVEditor.SetTriangleUVsFromExpMap(Island.Indices)
146                   Выходит из ближайшего цикла или switch — break;
148                 Ветка EUVUnwrapMethod::ConformalFreeBoundary
149                   Вызывает UVEditor.SetTriangleUVsFromFreeBoundaryConformal(Island.Indices, /*bUseExistingUVTopology = */ true)
150                   Выходит из ближайшего цикла или switch — break;
152                 Ветка EUVUnwrapMethod::SpectralConformal
153                 Ветка default
154                   Вызывает UVEditor.SetTriangleUVsFromFreeBoundarySpectralConformal(Island.Indices, /*bUseExistingUVTopology = */ true, /*bPreserveIrregularity = */ true)
155                   Выходит из ближайшего цикла или switch — break;
158               Объявляет — const int32 NewOrientation = Private::FirstNonZeroTriangleOrientation(Island.Indices, *UVOverlay);
159               Если (InitialOrientation != NewOrientation)
161                 Вызывает Private::FlipUCoordinates(Island.Indices, *UVOverlay)
165             Вызывает UVEditor.QuickPack()
167             Объявляет — TObjectPtr<UDataflowMesh> OutMesh = NewObject<UDataflowMesh>();
168             Вызывает OutMesh->SetDynamicMesh(MoveTemp(EditMesh))
169             Вызывает OutMesh->SetMaterials(InOutMesh->GetMaterials())
170             Вызывает SetValue(Context, OutMesh, &Mesh)
171             Вызывает SetValue(Context, UVChannel, &UVChannelIndex)
172             Завершает вызов без значения
174           Иначе
176             Вызывает Context.Warning(TEXT("UVOverlay not found at given UVChannelIndex"), this, Out)
179         Иначе
181           Вызывает Context.Warning(TEXT("Invalid UVChannelIndex"), this, Out)
184       Иначе
186         Вызывает Context.Warning(TEXT("Mesh is missing DynamicMesh object or AttributeSet"), this, Out)
189     Вызывает SafeForwardInput(Context, &Mesh, &Mesh)
```

<a id="sym-267160"></a>

## FUVUnwrapNode::Evaluate::__anone93dc74a0102

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.cpp, строка 122 · function

```
FUVUnwrapNode::Evaluate::__anone93dc74a0102(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [UVOverlay]
123 Возвращает UVOverlay ? UVOverlay->AreTrianglesConnected(Triangle0, Triangle1) : false
```

<a id="sym-267161"></a>

## FUVUnwrapNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.h, строка 41 · prototype

```
void FUVUnwrapNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267159)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267162"></a>

## UE::MeshResizing::RegisterUVUnwrapNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Private/MeshResizing/UVUnwrapNode.h, строка 47 · prototype

```
void UE::MeshResizing::RegisterUVUnwrapNodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267154)

<a id="sym-267163"></a>

## FMeshWrapLandmark::GENERATED_USTRUCT_BODY

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 23 · prototype

```
FMeshWrapLandmark::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-267164"></a>

## FMeshWrapCorrespondence::GENERATED_USTRUCT_BODY

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 40 · prototype

```
FMeshWrapCorrespondence::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-267165"></a>

## FMeshWrapLandmarksNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 68 · prototype

```
void FMeshWrapLandmarksNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267117)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267166"></a>

## FMeshWrapLandmarksNode::CanDebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 70 · function

```
bool FMeshWrapLandmarksNode::CanDebugDraw() const
```

AST · строки 70–73

```
72 Возвращает bCanDebugDraw
```

<a id="sym-267167"></a>

## FMeshWrapLandmarksNode::CanDebugDrawViewMode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 74 · prototype

```
bool FMeshWrapLandmarksNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267118)

<a id="sym-267168"></a>

## FMeshWrapLandmarksNode::DebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 75 · prototype

```
void FMeshWrapLandmarksNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267119)

<a id="sym-267169"></a>

## FMeshWrapLandmarksNode::MakeSelectedNodeChange

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 82 · prototype

```
TUniquePtr<class FToolCommandChange> UE_API FMeshWrapLandmarksNode::MakeSelectedNodeChange(const FMeshWrapLandmarksNode & Node)
```

[Разбор связанной реализации](symbols-0268.md#sym-267125)

<a id="sym-267170"></a>

## FMeshWrapNode::FMeshWrapNode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 118 · prototype

```
FMeshWrapNode::FMeshWrapNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0268.md#sym-267126)

<a id="sym-267171"></a>

## FMeshWrapNode::Evaluate

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 199 · prototype

```
void FMeshWrapNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267127)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-267172"></a>

## FMeshWrapNode::CanDebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 201 · function

```
bool FMeshWrapNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–204

```
203 Возвращает true
```

<a id="sym-267173"></a>

## FMeshWrapNode::CanDebugDrawViewMode

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 205 · prototype

```
bool FMeshWrapNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267128)

<a id="sym-267174"></a>

## FMeshWrapNode::DebugDraw

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 206 · prototype

```
void FMeshWrapNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267129)

<a id="sym-267175"></a>

## FMeshWrapNode::HasRenderCollectionPrimitives

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 211 · function

```
bool FMeshWrapNode::HasRenderCollectionPrimitives() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 211–214

```
213 Возвращает false
```

<a id="sym-267176"></a>

## FMeshWrapNode::AddPrimitiveComponents

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 215 · prototype

```
void FMeshWrapNode::AddPrimitiveComponents(UE::Dataflow::FContext & Context,const TSharedPtr<const FManagedArrayCollection> RenderCollection,TObjectPtr<UObject> NodeOwner,TObjectPtr<AActor> RootActor,TArray<TObjectPtr<UPrimitiveComponent>> & PrimitiveComponents)
```

[Разбор связанной реализации](symbols-0268.md#sym-267130)

<a id="sym-267177"></a>

## FMeshWrapNode::CalculateMatchedLandmarks

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 219 · prototype

```
TArray<FMeshWrapCorrespondence> FMeshWrapNode::CalculateMatchedLandmarks(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267131)

<a id="sym-267178"></a>

## UE::MeshResizing::RegisterMeshWrapNodes

Plugins/Experimental/MeshResizing/Source/MeshResizingNodes/Public/MeshResizing/MeshWrapNode.h, строка 224 · prototype

```
void UE::MeshResizing::RegisterMeshWrapNodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267113)

<a id="sym-267179"></a>

## UE::MeshTerrain::BakeCustomizationLocals::GetValidEnumValues

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 84 · function

```
TArray<FName> UE::MeshTerrain::BakeCustomizationLocals::GetValidEnumValues(const FProperty * Property,const UEnum * InEnum)
```

AST · строки 84–99

```
86 Объявляет — TArray<FName> ValidEnumValues;
87 Объявляет — static const FName ValidEnumValuesName(TEXT("ValidEnumValues"));
88 Если (Property->HasMetaData(ValidEnumValuesName))
90   Объявляет — TArray<FString> ValidEnumValuesAsString;
91   Вызывает Property->GetMetaData(ValidEnumValuesName).ParseIntoArray(ValidEnumValuesAsString, TEXT(","))
92   Перебор — for(FString& Value : ValidEnumValuesAsString)
94     Вызывает Value.TrimStartInline()
95     Вызывает ValidEnumValues.Add(*InEnum->GenerateFullEnumName(*Value))
98 Возвращает ValidEnumValues
```

<a id="sym-267180"></a>

## UE::MeshTerrain::BakeCustomizationLocals::GetBitmaskEnum

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 108 · function

```
UEnum * UE::MeshTerrain::BakeCustomizationLocals::GetBitmaskEnum(const FProperty * Property)
```

AST · строки 108–118

```
110 Объявляет — UEnum* BitmaskEnum = nullptr;
111 Объявляет — static const FName BitmaskEnumFlagName(TEXT("BitmaskEnum"));
112 Объявляет — const FString& BitmaskEnumName = Property->GetMetaData(BitmaskEnumFlagName);
113 Если (!BitmaskEnumName.IsEmpty())
115   Записывает в BitmaskEnum значение UClass::TryFindTypeSlow<UEnum>(BitmaskEnumName)
117 Возвращает BitmaskEnum
```

<a id="sym-267181"></a>

## UE::MeshTerrain::BakeCustomizationLocals::GetBitmaskEnumFlags

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 138 · function

```
TArray<FBitmaskFlagInfo> UE::MeshTerrain::BakeCustomizationLocals::GetBitmaskEnumFlags(const FProperty * Property)
```

AST · строки 138–193

```
140 Объявляет — constexpr int32 BitmaskBitCount = sizeof(int) << 3;
142 Объявляет — TArray<FBitmaskFlagInfo> Result;
143 Вызывает Result.Empty(BitmaskBitCount)
144 Объявляет — const UEnum* BitmaskEnum = GetBitmaskEnum(Property);
145 Если (!BitmaskEnum)
147   Возвращает Result
150 Объявляет — auto AddNewBitmaskFlag = [&Result, BitmaskEnum](const int32 EnumIndex, const int64& EnumValue) { Result.Emplace(); FBitmaskFlagInfo* BitmaskFlag = &Result.Last(); BitmaskFlag->Value = EnumValue; BitmaskFlag->DisplayName = BitmaskEnum->GetDisplayNameTextByIndex(EnumIndex); BitmaskFlag->ToolTipText = BitmaskEnum->GetToolTipTextByIndex(EnumIndex); if (BitmaskFlag->ToolTipText.IsEmpty()) { BitmaskFlag->ToolTipText = FText::Format(LOCTEXT("BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName); } };
164 Объявляет — static const FName UseEnumValuesAsMaskValuesName(TEXT("UseEnumValuesAsMaskValuesInEditor"));
165 Объявляет — const bool bUseEnumValuesAsMaskValues = BitmaskEnum->GetBoolMetaData(UseEnumValuesAsMaskValuesName);
166 Объявляет — const TArray<FName> AllowedPropertyEnums = GetValidEnumValues(Property, BitmaskEnum);
169 Цикл — for (int32 BitmaskEnumIndex = 0; BitmaskEnumIndex < BitmaskEnum->NumEnums() - 1; ++BitmaskEnumIndex)
171   Объявляет — const int64 EnumValue = BitmaskEnum->GetValueByIndex(BitmaskEnumIndex);
172   Объявляет — bool bShouldBeHidden = BitmaskEnum->HasMetaData(TEXT("Hidden"), BitmaskEnumIndex);
173   Если (!bShouldBeHidden && AllowedPropertyEnums.Num() > 0)
175     Записывает в bShouldBeHidden значение AllowedPropertyEnums.Find(BitmaskEnum->GetNameByIndex(BitmaskEnumIndex)) == INDEX_NONE
177   Если (EnumValue >= 0 && !bShouldBeHidden)
179     Если (bUseEnumValuesAsMaskValues)
181       Если (EnumValue < MAX_int64 && FMath::IsPowerOfTwo(EnumValue))
183         Вызывает AddNewBitmaskFlag(BitmaskEnumIndex, EnumValue)
186     Иначе
186       Если (EnumValue < BitmaskBitCount)
188         Вызывает AddNewBitmaskFlag(BitmaskEnumIndex, static_cast<int64>(1) << EnumValue)
192 Возвращает Result
```

<a id="sym-267182"></a>

## UE::MeshTerrain::BakeCustomizationLocals::GetBitmaskEnumFlags::__anon019c5c990102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 151 · function

```
UE::MeshTerrain::BakeCustomizationLocals::GetBitmaskEnumFlags::__anon019c5c990102(const int32 EnumIndex, const int64& EnumValue)
```

Лямбда AST · строки 151–162

```
150 Захват лямбды — [&Result, BitmaskEnum]
152 Вызывает Result.Emplace()
153 Объявляет — FBitmaskFlagInfo* BitmaskFlag = &Result.Last();
155 Записывает в BitmaskFlag->Value значение EnumValue
156 Записывает в BitmaskFlag->DisplayName значение BitmaskEnum->GetDisplayNameTextByIndex(EnumIndex)
157 Записывает в BitmaskFlag->ToolTipText значение BitmaskEnum->GetToolTipTextByIndex(EnumIndex)
158 Если (BitmaskFlag->ToolTipText.IsEmpty())
160   Записывает в BitmaskFlag->ToolTipText значение FText::Format(LOCTEXT("BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), BitmaskFlag->DisplayName)
```

<a id="sym-267183"></a>

## UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 207 · function

```
void UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<IPropertyHandle> & MapTypesHandle,const bool bMultiSelect)
```

AST · строки 207–332

```
209 Если (!ensure(MapTypesHandle->IsValidHandle()))
211   Завершает вызов без значения
213 Объявляет — FProperty* MapTypesProperty = MapTypesHandle->GetProperty();
215 Объявляет — IDetailPropertyRow* DetailRow = DetailBuilder.EditDefaultProperty(MapTypesHandle);
216 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
217 Вызывает DetailRow->GetDefaultWidgets(NameWidget, ValueWidget)
220 Объявляет — TSharedPtr<SComboButton> ComboWidget;
221 Вызывает UE::ModelingUI::ProcessChildWidgetsByType( ValueWidget->AsShared(), TEXT("SComboButton"), [&ComboWidget](TSharedRef<SWidget> Widget)->bool { ComboWidget = StaticCastSharedPtr<SComboButton>(TSharedPtr<SWidget>(Widget)); // Stop processing after first occurrence return false; })
231 Если (!ComboWidget.IsValid())
233   Завершает вызов без значения
237 Вызывает ComboWidget->SetOnGetMenuContent(FOnGetContent::CreateLambda([MapTypesProperty, DetailRow, bMultiSelect]() { FMenuBuilder MenuBuilder(!bMultiSelect, nullptr); TArray<FBitmaskFlagInfo> BitmaskFlags = GetBitmaskEnumFlags(MapTypesProperty); TMap<int64, FBitmaskFlagInfo> BitmaskFlagMap; const int NumFlags = BitmaskFlags.Num(); for (int Idx = 0; Idx < NumFlags; ++Idx) { BitmaskFlagMap.Emplace(BitmaskFlags[Idx].Value, BitmaskFlags[Idx]); } auto AddMenuEntry = [DetailRow, &MenuBuilder, bMultiSelect](const FBitmaskFlagInfo& BitmaskFlag) { MenuBuilder.AddMenuEntry( BitmaskFlag.DisplayName, BitmaskFlag.ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([DetailRow, BitmaskFlag, bMultiSelect]() { const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle(); if (Property.IsValid()) { int32 Value; if (Property->GetValue(Value) == FPropertyAccess::Success) { bMultiSelect ? Property->SetValue(Value ^ BitmaskFlag.Value) : Property->SetValue(BitmaskFlag.Value); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([DetailRow, BitmaskFlag]() -> bool { const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle(); if (Property.IsValid()) { int32 Value; if (Property->GetValue(Value) == FPropertyAccess::Success) { return (Value & BitmaskFlag.Value) != 0; } } return false; }) ), NAME_None, EUserInterfaceActionType::Check); }; // Explicitly handle EBakeMapTypes::None to be at the head of the list if valid. if (const FBitmaskFlagInfo* BitmaskFlag = BitmaskFlagMap.Find(static_cast<int64>(EBakeMapType::None))) { AddMenuEntry(*BitmaskFlag); } constexpr int NumSections = static_cast<int>(EBakeMapTypeSections::MaxSections); for (int SectionIdx = 0; SectionIdx < NumSections; ++SectionIdx) { MenuBuilder.BeginSection(NAME_None, BakeMapTypeSectionNames[SectionIdx]); const int NumSectionData = BakeMapTypeSectionData[SectionIdx].Num(); for (int DataIdx = 0; DataIdx < NumSectionData; ++DataIdx) { const EBakeMapType DataType = BakeMapTypeSectionData[SectionIdx][DataIdx]; if (const FBitmaskFlagInfo* BitmaskFlag = BitmaskFlagMap.Find(static_cast<int64>(DataType))) { AddMenuEntry(*BitmaskFlag); } } MenuBuilder.EndSection(); } return MenuBuilder.MakeWidget(); }))
313 Операция — DetailRow->CustomWidget() .NameContent() [ NameWidget->AsShared() ] .ValueContent() [ // Fix the size of the SComboButton by setting a MaxWidth HBox. // This addresses the pop-up menu flickering when the parent SComboWidget // is resized while the menu remains visible after selection. SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .MaxWidth(125.0f) [ ValueWidget->AsShared() ] ]
```

<a id="sym-267184"></a>

## UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 225 · function

```
bool UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990202(TSharedRef<SWidget> Widget)
```

Лямбда AST · строки 225–229

```
224 Захват лямбды — [&ComboWidget]
226 Записывает в ComboWidget значение StaticCastSharedPtr<SComboButton>(TSharedPtr<SWidget>(Widget))
228 Возвращает false
```

<a id="sym-267185"></a>

## UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 238 · function

```
UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302()
```

Лямбда AST · строки 238–310

```
237 Захват лямбды — [MapTypesProperty, DetailRow, bMultiSelect]
239 Объявляет — FMenuBuilder MenuBuilder(!bMultiSelect, nullptr);
241 Объявляет — TArray<FBitmaskFlagInfo> BitmaskFlags = GetBitmaskEnumFlags(MapTypesProperty);
242 Объявляет — TMap<int64, FBitmaskFlagInfo> BitmaskFlagMap;
243 Объявляет — const int NumFlags = BitmaskFlags.Num();
244 Цикл — for (int Idx = 0; Idx < NumFlags; ++Idx)
246   Вызывает BitmaskFlagMap.Emplace(BitmaskFlags[Idx].Value, BitmaskFlags[Idx])
249 Объявляет — auto AddMenuEntry = [DetailRow, &MenuBuilder, bMultiSelect](const FBitmaskFlagInfo& BitmaskFlag) { MenuBuilder.AddMenuEntry( BitmaskFlag.DisplayName, BitmaskFlag.ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([DetailRow, BitmaskFlag, bMultiSelect]() { const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle(); if (Property.IsValid()) { int32 Value; if (Property->GetValue(Value) == FPropertyAccess::Success) { bMultiSelect ? Property->SetValue(Value ^ BitmaskFlag.Value) : Property->SetValue(BitmaskFlag.Value); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([DetailRow, BitmaskFlag]() -> bool { const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle(); if (Property.IsValid()) { int32 Value; if (Property->GetValue(Value) == FPropertyAccess::Success) { return (Value & BitmaskFlag.Value) != 0; } } return false; }) ), NAME_None, EUserInterfaceActionType::Check); };
289 Если (const FBitmaskFlagInfo* BitmaskFlag = BitmaskFlagMap.Find(static_cast<int64>(EBakeMapType::None)))
291   Вызывает AddMenuEntry(*BitmaskFlag)
294 Объявляет — constexpr int NumSections = static_cast<int>(EBakeMapTypeSections::MaxSections);
295 Цикл — for (int SectionIdx = 0; SectionIdx < NumSections; ++SectionIdx)
297   Вызывает MenuBuilder.BeginSection(NAME_None, BakeMapTypeSectionNames[SectionIdx])
298   Объявляет — const int NumSectionData = BakeMapTypeSectionData[SectionIdx].Num();
299   Цикл — for (int DataIdx = 0; DataIdx < NumSectionData; ++DataIdx)
301     Объявляет — const EBakeMapType DataType = BakeMapTypeSectionData[SectionIdx][DataIdx];
302     Если (const FBitmaskFlagInfo* BitmaskFlag = BitmaskFlagMap.Find(static_cast<int64>(DataType)))
304       Вызывает AddMenuEntry(*BitmaskFlag)
307   Вызывает MenuBuilder.EndSection()
309 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-267186"></a>

## UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302::__anon019c5c990402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 250 · function

```
UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302::__anon019c5c990402(const FBitmaskFlagInfo& BitmaskFlag)
```

Лямбда AST · строки 250–286

```
249 Захват лямбды — [DetailRow, &MenuBuilder, bMultiSelect]
251 Вызывает MenuBuilder.AddMenuEntry( BitmaskFlag.DisplayName, BitmaskFlag.ToolTipText, FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([DetailRow, BitmaskFlag, bMultiSelect]() { const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle(); if (Property.IsValid()) { int32 Value; if (Property->GetValue(Value) == FPropertyAccess::Success) { bMultiSelect ? Property->SetValue(Value ^ BitmaskFlag.Value) : Property->SetValue(BitmaskFlag.Value); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([DetailRow, BitmaskFlag]() -> bool { const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle(); if (Property.IsValid()) { int32 Value; if (Property->GetValue(Value) == FPropertyAccess::Success) { return (Value & BitmaskFlag.Value) != 0; } } return false; }) ), NAME_None, EUserInterfaceActionType::Check)
```

<a id="sym-267187"></a>

## UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302::__anon019c5c990402::__anon019c5c990502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 258 · function

```
UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302::__anon019c5c990402::__anon019c5c990502()
```

Лямбда AST · строки 258–268

```
257 Захват лямбды — [DetailRow, BitmaskFlag, bMultiSelect]
259 Объявляет — const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle();
260 Если (Property.IsValid())
262   Объявляет — int32 Value;
263   Если (Property->GetValue(Value) == FPropertyAccess::Success)
265     Операция — bMultiSelect ? Property->SetValue(Value ^ BitmaskFlag.Value) : Property->SetValue(BitmaskFlag.Value)
```

<a id="sym-267188"></a>

## UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302::__anon019c5c990402::__anon019c5c990602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 271 · function

```
bool UE::MeshTerrain::BakeCustomizationLocals::CustomizeMapTypesEnum::__anon019c5c990302::__anon019c5c990402::__anon019c5c990602()
```

Лямбда AST · строки 271–282

```
270 Захват лямбды — [DetailRow, BitmaskFlag]
272 Объявляет — const TSharedPtr<IPropertyHandle> Property = DetailRow->GetPropertyHandle();
273 Если (Property.IsValid())
275   Объявляет — int32 Value;
276   Если (Property->GetValue(Value) == FPropertyAccess::Success)
278     Возвращает (Value & BitmaskFlag.Value) != 0
281 Возвращает false
```

<a id="sym-267189"></a>

## UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 341 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBakeMeshAttributeMapsToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает MakeShareable(new FBakeMeshAttributeMapsToolDetails)
```

<a id="sym-267190"></a>

## UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 347 · function

```
void UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 347–351

```
349 Объявляет — const TSharedPtr<IPropertyHandle> MapTypesHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeMeshAttributeMapsToolProperties, MapTypes), UBakeMeshAttributeMapsToolProperties::StaticClass());
350 Вызывает BakeCustomizationLocals::CustomizeMapTypesEnum(DetailBuilder, MapTypesHandle, true)
```

<a id="sym-267191"></a>

## UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 359 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBakeMultiMeshAttributeMapsToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает MakeShareable(new FBakeMultiMeshAttributeMapsToolDetails)
```

<a id="sym-267192"></a>

## UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 365 · function

```
void UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 365–369

```
367 Объявляет — const TSharedPtr<IPropertyHandle> MapTypesHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeMultiMeshAttributeMapsToolProperties, MapTypes), UBakeMultiMeshAttributeMapsToolProperties::StaticClass());
368 Вызывает BakeCustomizationLocals::CustomizeMapTypesEnum(DetailBuilder, MapTypesHandle, true)
```

<a id="sym-267193"></a>

## UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 377 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBakeMeshAttributeVertexToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает MakeShareable(new FBakeMeshAttributeVertexToolDetails)
```

<a id="sym-267194"></a>

## UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.cpp, строка 383 · function

```
void UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 383–396

```
385 Объявляет — const TSharedPtr<IPropertyHandle> OutputTypeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeMeshAttributeVertexToolProperties, OutputType), UBakeMeshAttributeVertexToolProperties::StaticClass());
386 Вызывает BakeCustomizationLocals::CustomizeMapTypesEnum(DetailBuilder, OutputTypeHandle, false)
388 Объявляет — const TSharedPtr<IPropertyHandle> OutputTypeRHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeMeshAttributeVertexToolProperties, OutputTypeR), UBakeMeshAttributeVertexToolProperties::StaticClass());
389 Объявляет — const TSharedPtr<IPropertyHandle> OutputTypeGHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeMeshAttributeVertexToolProperties, OutputTypeG), UBakeMeshAttributeVertexToolProperties::StaticClass());
390 Объявляет — const TSharedPtr<IPropertyHandle> OutputTypeBHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeMeshAttributeVertexToolProperties, OutputTypeB), UBakeMeshAttributeVertexToolProperties::StaticClass());
391 Объявляет — const TSharedPtr<IPropertyHandle> OutputTypeAHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeMeshAttributeVertexToolProperties, OutputTypeA), UBakeMeshAttributeVertexToolProperties::StaticClass());
392 Вызывает BakeCustomizationLocals::CustomizeMapTypesEnum(DetailBuilder, OutputTypeRHandle, false)
393 Вызывает BakeCustomizationLocals::CustomizeMapTypesEnum(DetailBuilder, OutputTypeGHandle, false)
394 Вызывает BakeCustomizationLocals::CustomizeMapTypesEnum(DetailBuilder, OutputTypeBHandle, false)
395 Вызывает BakeCustomizationLocals::CustomizeMapTypesEnum(DetailBuilder, OutputTypeAHandle, false)
```

<a id="sym-267195"></a>

## UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267189)

<a id="sym-267196"></a>

## UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.h, строка 15 · prototype

```
void UE::MeshTerrain::FBakeMeshAttributeMapsToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267190)

<a id="sym-267197"></a>

## UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267191)

<a id="sym-267198"></a>

## UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.h, строка 23 · prototype

```
void UE::MeshTerrain::FBakeMultiMeshAttributeMapsToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267192)

<a id="sym-267199"></a>

## UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.h, строка 30 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267193)

<a id="sym-267200"></a>

## UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeMeshAttributeToolCustomizations.h, строка 31 · prototype

```
void UE::MeshTerrain::FBakeMeshAttributeVertexToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267194)

<a id="sym-267201"></a>

## UE::MeshTerrain::FBakeTransformToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeTransformToolCustomizations.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeTransformToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBakeTransformToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FBakeTransformToolDetails)
```

<a id="sym-267202"></a>

## UE::MeshTerrain::FBakeTransformToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeTransformToolCustomizations.cpp, строка 21 · function

```
void UE::MeshTerrain::FBakeTransformToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–36

```
23 Объявляет — TSharedRef<IPropertyHandle> AllowNoScale = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeTransformToolProperties, bAllowNoScale), UBakeTransformToolProperties::StaticClass());
24 Объявляет — TSharedRef<IPropertyHandle> BakeScaleHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBakeTransformToolProperties, BakeScale), UBakeTransformToolProperties::StaticClass());
25 Вызывает AllowNoScale->MarkHiddenByCustomization()
31 Объявляет — static FText RestrictReason = LOCTEXT("BakeScaleMethodRestrictionText", "cannot only bake rotation: selection includes meshes with both non-uniform scale and rotation");
32 Записывает в BakeScaleMethodEnumRestriction значение MakeShareable(new FPropertyRestriction(RestrictReason))
33 Вызывает BakeScaleHandle->AddRestriction(BakeScaleMethodEnumRestriction.ToSharedRef())
35 Вызывает EvaluateBakeScaleMethodRestrictions(AllowNoScale, BakeScaleHandle)
```

<a id="sym-267203"></a>

## UE::MeshTerrain::FBakeTransformToolDetails::EvaluateBakeScaleMethodRestrictions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeTransformToolCustomizations.cpp, строка 38 · function

```
void UE::MeshTerrain::FBakeTransformToolDetails::EvaluateBakeScaleMethodRestrictions(TSharedRef<IPropertyHandle> AllowNoScale,TSharedRef<IPropertyHandle> BakeScaleHandle)
```

AST · строки 38–62

```
40 Объявляет — bool bAllowNoScale = false;
41 Вызывает AllowNoScale->GetValue(bAllowNoScale)
43 Объявляет — UEnum* BakeScaleEnum = StaticEnum<EBakeScaleMethod>();
45 Вызывает BakeScaleMethodEnumRestriction->RemoveAll()
46 Если (!bAllowNoScale)
48   Объявляет — int32 EnumValue = BakeScaleEnum->GetValueByName("EBakeScaleMethod::DoNotBakeScale");
49   Вызывает BakeScaleMethodEnumRestriction->AddDisabledValue("DoNotBakeScale")
52   Объявляет — int32 Value = 0;
53   Вызывает BakeScaleHandle->GetValue(Value)
54   Если (Value == EnumValue)
56     Записывает в Value значение BakeScaleEnum->GetValueByName("EBakeScaleMethod::BakeNonuniformScale")
57     Вызывает BakeScaleHandle->SetValue(Value, EPropertyValueSetFlags::NotTransactable | EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-267204"></a>

## UE::MeshTerrain::FBakeTransformToolDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeTransformToolCustomizations.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBakeTransformToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267201)

<a id="sym-267205"></a>

## UE::MeshTerrain::FBakeTransformToolDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeTransformToolCustomizations.h, строка 18 · prototype

```
void UE::MeshTerrain::FBakeTransformToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267202)

<a id="sym-267206"></a>

## UE::MeshTerrain::FBakeTransformToolDetails::EvaluateBakeScaleMethodRestrictions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BakeTransformToolCustomizations.h, строка 21 · prototype

```
void UE::MeshTerrain::FBakeTransformToolDetails::EvaluateBakeScaleMethodRestrictions(TSharedRef<IPropertyHandle> AllowNoScale,TSharedRef<IPropertyHandle> BakeScaleHandle)
```

[Разбор связанной реализации](symbols-0268.md#sym-267203)

<a id="sym-267207"></a>

## FBrushBasePropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BrushBasePropertiesCustomizations.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FBrushBasePropertiesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBrushBasePropertiesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FBrushBasePropertiesDetails)
```

<a id="sym-267208"></a>

## FBrushBasePropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BrushBasePropertiesCustomizations.cpp, строка 25 · function

```
void FBrushBasePropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 25–115

```
27 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
28 Вызывает DetailBuilder.GetObjectsBeingCustomized((ObjectsBeingCustomized))
29 Вызывает check(ObjectsBeingCustomized.Num() > 0)
30 Объявляет — UBrushBaseProperties* BrushProperties = Cast<UBrushBaseProperties>(ObjectsBeingCustomized[0]);
36 Объявляет — const UInteractiveTool* OwningTool = BrushProperties ? Cast<UInteractiveTool>(BrushProperties->GetOuter()) : nullptr;
40 Объявляет — FString UIMinOverride, UIMaxOverride, ClampMinOverride, ClampMaxOverride;
41 Если (UE::MeshTerrain::GetBrushRadiusRangeOverride(OwningTool, UIMinOverride, UIMaxOverride, ClampMinOverride, ClampMaxOverride))
43   Объявляет — TSharedPtr<IPropertyHandle> BrushRadiusHandle = DetailBuilder.GetProperty( GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushRadius), UBrushBaseProperties::StaticClass());
46   Если (BrushRadiusHandle.IsValid() && BrushRadiusHandle->IsValidHandle())
48     Если (!UIMinOverride.IsEmpty())
48       Вызывает BrushRadiusHandle->SetInstanceMetaData(TEXT("UIMin"), UIMinOverride)
49     Если (!UIMaxOverride.IsEmpty())
49       Вызывает BrushRadiusHandle->SetInstanceMetaData(TEXT("UIMax"), UIMaxOverride)
50     Если (!ClampMinOverride.IsEmpty())
50       Вызывает BrushRadiusHandle->SetInstanceMetaData(TEXT("ClampMin"), ClampMinOverride)
51     Если (!ClampMaxOverride.IsEmpty())
51       Вызывает BrushRadiusHandle->SetInstanceMetaData(TEXT("ClampMax"), ClampMaxOverride)
56 Объявляет — TSharedPtr<IPropertyHandle> BrushSizeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushSize), UBrushBaseProperties::StaticClass());
57 Вызывает ensure (BrushSizeHandle->IsValidHandle())
59 Объявляет — TSharedPtr<IPropertyHandle> PressureSensitivityHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, bEnablePressureSensitivity), UBrushBaseProperties::StaticClass());
60 Вызывает ensure (PressureSensitivityHandle->IsValidHandle())
61 Вызывает PressureSensitivityHandle->MarkHiddenByCustomization()
64 Объявляет — IDetailPropertyRow* DetailRow = DetailBuilder.EditDefaultProperty(BrushSizeHandle);
65 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
66 Вызывает DetailRow->GetDefaultWidgets(NameWidget, ValueWidget)
68 Объявляет — TSharedPtr<SHorizontalBox> ValueContent;
70 Операция — DetailRow->CustomWidget() .NameContent() // property text [ NameWidget->AsShared() ] .ValueContent() // normal property widget and pressure sensitivity toggle [ SAssignNew(ValueContent, SHorizontalBox) ]
81 Операция — ValueContent->AddSlot() [ ValueWidget->AsShared() ]
87 Операция — ValueContent->AddSlot() .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(4, 2)) .ToolTipText(PressureSensitivityHandle->GetToolTipText()) .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([BrushProperties](const ECheckBoxState NewState) { BrushProperties->bEnablePressureSensitivity = NewState == ECheckBoxState::Checked; }) .IsChecked_Lambda([BrushProperties]() -> ECheckBoxState { return BrushProperties->bEnablePressureSensitivity ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(SImage) .Image(FModelingToolsEditorModeStyle::Get()->GetBrush("BrushIcons.PressureSensitivity.Small")) ] ] ]
```

<a id="sym-267209"></a>

## FBrushBasePropertiesDetails::CustomizeDetails::__anon9acfa9d30102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BrushBasePropertiesCustomizations.cpp, строка 96 · function

```
FBrushBasePropertiesDetails::CustomizeDetails::__anon9acfa9d30102(const ECheckBoxState NewState)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [BrushProperties]
97 Записывает в BrushProperties->bEnablePressureSensitivity значение NewState == ECheckBoxState::Checked
```

<a id="sym-267210"></a>

## FBrushBasePropertiesDetails::CustomizeDetails::__anon9acfa9d30202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BrushBasePropertiesCustomizations.cpp, строка 100 · function

```
ECheckBoxState FBrushBasePropertiesDetails::CustomizeDetails::__anon9acfa9d30202()
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [BrushProperties]
101 Возвращает BrushProperties->bEnablePressureSensitivity ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-267211"></a>

## UE::MeshTerrain::FBrushBasePropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BrushBasePropertiesCustomizations.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FBrushBasePropertiesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267207)

<a id="sym-267212"></a>

## UE::MeshTerrain::FBrushBasePropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/BrushBasePropertiesCustomizations.h, строка 14 · prototype

```
void UE::MeshTerrain::FBrushBasePropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267208)

<a id="sym-267213"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.cpp, строка 21 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshTopologySelectionMechanicPropertiesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает MakeShareable(new FMeshTopologySelectionMechanicPropertiesDetails)
```

<a id="sym-267214"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.cpp, строка 26 · function

```
void UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 26–160

```
29 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
30 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
31 Если (!ensure(ObjectsBeingCustomized.Num() > 0))
33   Завершает вызов без значения
35 Объявляет — UMeshTopologySelectionMechanicProperties* Properties = CastChecked<UMeshTopologySelectionMechanicProperties>(ObjectsBeingCustomized[0]);
38 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
39 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
41 Объявляет — FName ToolBarStyle = "PolyEd.SelectionToolbar";
42 Вызывает ToolbarBuilder.SetStyle(FMeshTerrainModeStyle::Get().Get(), ToolBarStyle)
43 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
46 Объявляет — auto AddToggleButtonForBool = [&ToolbarBuilder, Properties](TSharedPtr<IPropertyHandle> BoolPropertyHandle, FName IconName) { ToolbarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateWeakLambda(Properties, [BoolPropertyHandle]() { bool bCurrentValue; BoolPropertyHandle->GetValue(bCurrentValue); BoolPropertyHandle->SetValue(!bCurrentValue); }), FCanExecuteAction::CreateWeakLambda(Properties, [BoolPropertyHandle]() { return BoolPropertyHandle->IsEditable(); }), FIsActionChecked::CreateWeakLambda(Properties, [BoolPropertyHandle]() { bool bValue; BoolPropertyHandle->GetValue(bValue); return bValue; })), NAME_None, // Extension hook TAttribute<FText>(BoolPropertyHandle->GetPropertyDisplayName()), // Label TAttribute<FText>(BoolPropertyHandle->GetToolTipText()), // Tooltip TAttribute<FSlateIcon>(FSlateIcon(FMeshTerrainModeStyle::Get()->GetStyleSetName(), IconName)), EUserInterfaceActionType::ToggleButton); };
71 Вызывает ToolbarBuilder.BeginSection("SelectionFilter")
72 Вызывает ToolbarBuilder.BeginBlockGroup()
75 Объявляет — TSharedPtr<IPropertyHandle> FirstHandle = nullptr;
78 Объявляет — auto ProcessButtonForBool = [&FirstHandle, AddToggleButtonForBool](TSharedPtr<IPropertyHandle> PropertyHandle, bool bCanSelect, FName IconName, bool& bCurrentlySelecting) { if (bCanSelect) { if (FirstHandle == nullptr) { FirstHandle = PropertyHandle; } else { PropertyHandle->MarkHiddenByCustomization(); } AddToggleButtonForBool(PropertyHandle, IconName); } else { bCurrentlySelecting = false; PropertyHandle->MarkHiddenByCustomization(); } };
99 Вызывает ProcessButtonForBool(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectVertices), UMeshTopologySelectionMechanicProperties::StaticClass()), Properties->bCanSelectVertices, "PolyEd.SelectCorners", Properties->bSelectVertices)
104 Вызывает ProcessButtonForBool(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectEdges), UMeshTopologySelectionMechanicProperties::StaticClass()), Properties->bCanSelectEdges, "PolyEd.SelectEdges", Properties->bSelectEdges)
109 Вызывает ProcessButtonForBool(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectFaces), UMeshTopologySelectionMechanicProperties::StaticClass()), Properties->bCanSelectFaces, "PolyEd.SelectFaces", Properties->bSelectFaces)
115 Вызывает ToolbarBuilder.EndBlockGroup()
116 Вызывает ToolbarBuilder.EndSection()
118 Объявляет — TSharedPtr<IPropertyHandle> SelectEdgeLoopsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectEdgeLoops), UMeshTopologySelectionMechanicProperties::StaticClass());
120 Вызывает SelectEdgeLoopsHandle->MarkHiddenByCustomization()
122 Объявляет — TSharedPtr<IPropertyHandle> SelectEdgeRingsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshTopologySelectionMechanicProperties, bSelectEdgeRings), UMeshTopologySelectionMechanicProperties::StaticClass());
124 Вызывает SelectEdgeRingsHandle->MarkHiddenByCustomization()
126 Если (Properties->bDisplayPolygroupReliantControls)
128   Вызывает ToolbarBuilder.BeginSection("ExtraSelectionModes")
129   Вызывает ToolbarBuilder.BeginBlockGroup()
131   Вызывает AddToggleButtonForBool(SelectEdgeLoopsHandle, "PolyEd.SelectEdgeLoops")
132   Вызывает AddToggleButtonForBool(SelectEdgeRingsHandle, "PolyEd.SelectEdgeRings")
134   Вызывает ToolbarBuilder.EndBlockGroup()
135   Вызывает ToolbarBuilder.EndSection()
140 Если (FirstHandle)
142   Объявляет — IDetailPropertyRow* SelectionFilterRow = DetailBuilder.EditDefaultProperty(FirstHandle);
144   Объявляет — const FText SelectionFilterLabel = LOCTEXT("SelectionFilterLabel", "Selection Filter");
146   Операция — SelectionFilterRow->CustomWidget() .NameContent() [ FirstHandle->CreatePropertyNameWidget(SelectionFilterLabel, SelectionFilterLabel) ] .ValueContent() [ SNew(SBox) .Padding(FMargin(0, ModelingUIConstants::DetailRowVertPadding)) [ ToolbarBuilder.MakeWidget() ] ]
```

<a id="sym-267215"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.cpp, строка 47 · function

```
UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102(TSharedPtr<IPropertyHandle> BoolPropertyHandle, FName IconName)
```

Лямбда AST · строки 47–69

```
46 Захват лямбды — [&ToolbarBuilder, Properties]
48 Вызывает ToolbarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateWeakLambda(Properties, [BoolPropertyHandle]() { bool bCurrentValue; BoolPropertyHandle->GetValue(bCurrentValue); BoolPropertyHandle->SetValue(!bCurrentValue); }), FCanExecuteAction::CreateWeakLambda(Properties, [BoolPropertyHandle]() { return BoolPropertyHandle->IsEditable(); }), FIsActionChecked::CreateWeakLambda(Properties, [BoolPropertyHandle]() { bool bValue; BoolPropertyHandle->GetValue(bValue); return bValue; })), NAME_None, // Extension hook TAttribute<FText>(BoolPropertyHandle->GetPropertyDisplayName()), // Label TAttribute<FText>(BoolPropertyHandle->GetToolTipText()), // Tooltip TAttribute<FSlateIcon>(FSlateIcon(FMeshTerrainModeStyle::Get()->GetStyleSetName(), IconName)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-267216"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102::__anonfb293d9c0202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.cpp, строка 50 · function

```
UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102::__anonfb293d9c0202()
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [BoolPropertyHandle]
51 Объявляет — bool bCurrentValue;
52 Вызывает BoolPropertyHandle->GetValue(bCurrentValue)
53 Вызывает BoolPropertyHandle->SetValue(!bCurrentValue)
```

<a id="sym-267217"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102::__anonfb293d9c0302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.cpp, строка 55 · function

```
UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102::__anonfb293d9c0302()
```

Лямбда AST · строки 55–57

```
55 Захват лямбды — [BoolPropertyHandle]
56 Возвращает BoolPropertyHandle->IsEditable()
```

<a id="sym-267218"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102::__anonfb293d9c0402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.cpp, строка 59 · function

```
UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0102::__anonfb293d9c0402()
```

Лямбда AST · строки 59–63

```
58 Захват лямбды — [BoolPropertyHandle]
60 Объявляет — bool bValue;
61 Вызывает BoolPropertyHandle->GetValue(bValue)
62 Возвращает bValue
```

<a id="sym-267219"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.cpp, строка 79 · function

```
UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails::__anonfb293d9c0502(TSharedPtr<IPropertyHandle> PropertyHandle, bool bCanSelect, FName IconName, bool& bCurrentlySelecting)
```

Лямбда AST · строки 79–97

```
78 Захват лямбды — [&FirstHandle, AddToggleButtonForBool]
80 Если (bCanSelect)
82   Если (FirstHandle == nullptr)
84     Записывает в FirstHandle значение PropertyHandle
86   Иначе
88     Вызывает PropertyHandle->MarkHiddenByCustomization()
90   Вызывает AddToggleButtonForBool(PropertyHandle, IconName)
92 Иначе
94   Записывает в bCurrentlySelecting значение false
95   Вызывает PropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-267220"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267213)

<a id="sym-267221"></a>

## UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshTopologySelectionMechanicCustomization.h, строка 18 · prototype

```
void UE::MeshTerrain::FMeshTopologySelectionMechanicPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267214)

<a id="sym-267222"></a>

## UE::MeshTerrain::FSculptBrushPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 31 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FSculptBrushPropertiesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSculptBrushPropertiesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает MakeShareable(new FSculptBrushPropertiesDetails)
```

<a id="sym-267223"></a>

## UE::MeshTerrain::FSculptBrushPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 37 · function

```
void UE::MeshTerrain::FSculptBrushPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 37–110

```
39 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
40 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
41 Вызывает check(ObjectsBeingCustomized.Num() > 0)
42 Объявляет — USculptBrushProperties* BrushProperties = Cast<USculptBrushProperties>(ObjectsBeingCustomized[0]);
44 Объявляет — TSharedPtr<IPropertyHandle> FlowRateHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USculptBrushProperties, FlowRate), USculptBrushProperties::StaticClass());
45 Вызывает ensure(FlowRateHandle->IsValidHandle())
47 Объявляет — TSharedPtr<IPropertyHandle> SpacingHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USculptBrushProperties, Spacing), USculptBrushProperties::StaticClass());
48 Вызывает ensure(SpacingHandle->IsValidHandle())
49 Вызывает SpacingHandle->MarkHiddenByCustomization()
51 Объявляет — TSharedPtr<IPropertyHandle> FalloffHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USculptBrushProperties, BrushFalloffAmount), USculptBrushProperties::StaticClass());
52 Вызывает ensure(FalloffHandle->IsValidHandle())
53 Вызывает FalloffHandle->MarkHiddenByCustomization()
55 Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> FlowRateSource = SDynamicNumericEntry::MakeSimpleDataSource( FlowRateHandle, TInterval<float>(0.0f, 1.0f), TInterval<float>(0.0f, 1.0f));
58 Если ( BrushProperties->bShowSpacing )
60   Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> SpacingSource = SDynamicNumericEntry::MakeSimpleDataSource( SpacingHandle, TInterval<float>(0.0f, 1000.0f), TInterval<float>(0.0f, 4.0f));
63   Операция — DetailBuilder.EditDefaultProperty(FlowRateHandle)->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ MakeTwoWidgetDetailRowHBox( MakeFixedWidthLabelSliderHBox(FlowRateHandle, FlowRateSource, FSculptToolsUIConstants::SculptShortLabelWidth), MakeFixedWidthLabelSliderHBox(SpacingHandle, SpacingSource, FSculptToolsUIConstants::SculptShortLabelWidth) ) ]
73 Иначе
75   Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> FalloffSource = SDynamicNumericEntry::MakeSimpleDataSource( FalloffHandle, TInterval<float>(0.0f, 1.0f), TInterval<float>(0.0f, 1.0f));
78   Операция — DetailBuilder.EditDefaultProperty(FlowRateHandle)->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ MakeTwoWidgetDetailRowHBox( MakeFixedWidthLabelSliderHBox(FalloffHandle, FalloffSource, FSculptToolsUIConstants::SculptShortLabelWidth), MakeFixedWidthLabelSliderHBox(FlowRateHandle, FlowRateSource, FSculptToolsUIConstants::SculptShortLabelWidth) ) ]
89 Объявляет — TSharedPtr<IPropertyHandle> LazynessHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USculptBrushProperties, Lazyness), USculptBrushProperties::StaticClass());
90 Вызывает ensure(LazynessHandle->IsValidHandle())
92 Объявляет — TSharedPtr<IPropertyHandle> HitBackFacesHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USculptBrushProperties, bHitBackFaces), USculptBrushProperties::StaticClass());
93 Вызывает ensure(HitBackFacesHandle->IsValidHandle())
94 Вызывает HitBackFacesHandle->MarkHiddenByCustomization()
97 Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> LazynessSource = SDynamicNumericEntry::MakeSimpleDataSource( LazynessHandle, TInterval<float>(0.0f, 1.0f), TInterval<float>(0.0f, 1.0f));
100 Операция — DetailBuilder.EditDefaultProperty(LazynessHandle)->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ MakeTwoWidgetDetailRowHBox( MakeFixedWidthLabelSliderHBox(LazynessHandle, LazynessSource, FSculptToolsUIConstants::SculptShortLabelWidth), MakeBoolToggleButton(HitBackFacesHandle, LOCTEXT("HitBackFacesText", "Hit Back Faces") ) ) ]
```

<a id="sym-267224"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 113 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVertexBrushSculptPropertiesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает MakeShareable(new FVertexBrushSculptPropertiesDetails)
```

<a id="sym-267225"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::~FVertexBrushSculptPropertiesDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 118 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::~FVertexBrushSculptPropertiesDetails()
```

AST · строки 118–124

```
120 Если (TargetTool.IsValid())
122   Вызывает TargetTool.Get()->OnDetailsPanelRequestRebuild.Remove(FalloffTypeUpdateHandle)
```

<a id="sym-267226"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 126 · function

```
void UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 126–294

```
128 Объявляет — TSharedPtr<IPropertyHandle> BrushTypeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushSculptProperties, PrimaryBrushID), UVertexBrushSculptProperties::StaticClass());
129 Вызывает ensure(BrushTypeHandle->IsValidHandle())
131 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
132 Вызывает check(ObjectsBeingCustomized.Num() > 0)
133 Объявляет — UVertexBrushSculptProperties* BrushProperties = CastChecked<UVertexBrushSculptProperties>(ObjectsBeingCustomized[0]);
134 Объявляет — UMeshVertexSculptTool* Tool = BrushProperties->Tool.Get();
135 Записывает в TargetTool значение Tool
137 Объявляет — const TSet<UMeshSculptToolBase::FBrushTypeInfo> BrushTypeInfos = Tool->GetAvailableBrushTypes();
138 Объявляет — int32 CurrentBrushType = BrushProperties->PrimaryBrushID;
139 Объявляет — int32 CurrentBrushTypeIndex = 0;
141 Объявляет — TArray<TSharedPtr<SComboPanel::FComboPanelItem>> BrushTypeItems;
142 Перебор — for (const UMeshSculptToolBase::FBrushTypeInfo& BrushTypeInfo : BrushTypeInfos)
144   Объявляет — TSharedPtr<SComboPanel::FComboPanelItem> NewBrushTypeItem = MakeShared<SComboPanel::FComboPanelItem>();
145   Записывает в NewBrushTypeItem->Name значение BrushTypeInfo.Name
146   Записывает в NewBrushTypeItem->Identifier значение BrushTypeInfo.Identifier
147   Объявляет — const FString* SourceBrushName = FTextInspector::GetSourceString(BrushTypeInfo.Name);
148   Записывает в NewBrushTypeItem->Icon значение FMeshTerrainModeStyle::Get()->GetBrush( FName(TEXT("BrushTypeIcons.") + (*SourceBrushName) ))
149   Если (NewBrushTypeItem->Identifier == CurrentBrushType)
151     Записывает в CurrentBrushTypeIndex значение BrushTypeItems.Num()
153   Вызывает BrushTypeItems.Add(NewBrushTypeItem)
156 Объявляет — float ComboIconSize = 60;
157 Объявляет — float FlyoutIconSize = 100;
158 Объявляет — float FlyoutWidth = 840;
160 Объявляет — TSharedPtr<SComboPanel> BrushTypeCombo = SNew(SComboPanel) .ToolTipText(BrushTypeHandle->GetToolTipText()) .ComboButtonTileSize(FVector2D(ComboIconSize, ComboIconSize)) .FlyoutTileSize(FVector2D(FlyoutIconSize, FlyoutIconSize)) .FlyoutSize(FVector2D(FlyoutWidth, 1)) .ListItems(BrushTypeItems) .OnSelectionChanged_Lambda([this](TSharedPtr<SComboPanel::FComboPanelItem> NewSelectedItem) { if ( TargetTool.IsValid() ) { TargetTool.Get()->SetActiveBrushType(NewSelectedItem->Identifier); } }) .FlyoutHeaderText(LOCTEXT("BrushesHeader", "Brush Types")) .InitialSelectionIndex(CurrentBrushTypeIndex);
176 Объявляет — TSharedPtr<IPropertyHandle> FalloffTypeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushSculptProperties, PrimaryFalloffType), UVertexBrushSculptProperties::StaticClass());
177 Вызывает ensure(FalloffTypeHandle->IsValidHandle())
179 Объявляет — const TArray<UMeshSculptToolBase::FFalloffTypeInfo>& FalloffTypeInfos = Tool->GetRegisteredPrimaryFalloffTypes();
180 Объявляет — int32 CurrentFalloffType = (int32)BrushProperties->PrimaryFalloffType;
181 Объявляет — int32 CurrentFalloffTypeIndex = 0;
183 Объявляет — TArray<TSharedPtr<SComboPanel::FComboPanelItem>> FalloffTypeItems;
184 Перебор — for (const UMeshSculptToolBase::FFalloffTypeInfo& FalloffTypeInfo : FalloffTypeInfos)
186   Объявляет — TSharedPtr<SComboPanel::FComboPanelItem> NewFalloffTypeItem = MakeShared<SComboPanel::FComboPanelItem>();
187   Записывает в NewFalloffTypeItem->Name значение FalloffTypeInfo.Name
188   Записывает в NewFalloffTypeItem->Identifier значение FalloffTypeInfo.Identifier
189   Записывает в NewFalloffTypeItem->Icon значение FMeshTerrainModeStyle::Get()->GetBrush( FName(TEXT("BrushFalloffIcons.") + FalloffTypeInfo.StringIdentifier) )
190   Если (NewFalloffTypeItem->Identifier == CurrentFalloffType)
192     Записывает в CurrentFalloffTypeIndex значение FalloffTypeItems.Num()
194   Вызывает FalloffTypeItems.Add(NewFalloffTypeItem)
197 Записывает в FalloffTypeCombo значение SNew(SComboPanel) .ToolTipText(FalloffTypeHandle->GetToolTipText()) .ComboButtonTileSize(FVector2D(18, 18)) .FlyoutTileSize(FVector2D(FlyoutIconSize, FlyoutIconSize)) .FlyoutSize(FVector2D(FlyoutWidth, 1)) .ListItems(FalloffTypeItems) .ComboDisplayType(SComboPanel::EComboDisplayType::IconAndLabel) .OnSelectionChanged_Lambda([this](TSharedPtr<SComboPanel::FComboPanelItem> NewSelectedFalloffTypeItem) { if ( TargetTool.IsValid() ) { TargetTool.Get()->SetActiveFalloffType(NewSelectedFalloffTypeItem->Identifier); } }) .FlyoutHeaderText(LOCTEXT("FalloffsHeader", "Falloff Types")) .InitialSelectionIndex(CurrentFalloffTypeIndex)
213 Записывает в FalloffTypeUpdateHandle значение TargetTool.Get()->OnDetailsPanelRequestRebuild.AddLambda([this]() { UVertexBrushSculptProperties* BrushProperties = CastChecked<UVertexBrushSculptProperties>(ObjectsBeingCustomized[0]); const TArray<UMeshSculptToolBase::FFalloffTypeInfo>& FalloffTypeInfos = TargetTool->GetRegisteredPrimaryFalloffTypes(); int32 CurrentFalloffType = (int32)BrushProperties->PrimaryFalloffType; FalloffTypeCombo->SetSelectionIndex(CurrentFalloffType); })
221 Вызывает FalloffTypeHandle->MarkHiddenByCustomization()
224 Объявляет — TSharedPtr<IPropertyHandle> BrushFilterHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushSculptProperties, BrushFilter), UVertexBrushSculptProperties::StaticClass());
225 Вызывает BrushFilterHandle->MarkHiddenByCustomization()
227 Объявляет — TSharedPtr<IPropertyHandle> FreezeTargetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushSculptProperties, bFreezeTarget), UVertexBrushSculptProperties::StaticClass());
228 Вызывает FreezeTargetHandle->MarkHiddenByCustomization()
231 Операция — DetailBuilder.EditDefaultProperty(BrushTypeHandle)->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, ModelingUIConstants::DetailRowVertPadding)) .AutoWidth() [ SNew(SBox) .HeightOverride(ComboIconSize+14) [ BrushTypeCombo->AsShared() ] ] + SHorizontalBox::Slot() .Padding(FMargin(ModelingUIConstants::MultiWidgetRowHorzPadding,ModelingUIConstants::DetailRowVertPadding,0,ModelingUIConstants::MultiWidgetRowHorzPadding)) .FillWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ WrapInFixedWidthBox(FalloffTypeHandle->CreatePropertyNameWidget(), FSculptToolsUIConstants::SculptShortLabelWidth) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ FalloffTypeCombo->AsShared() ] ] + SVerticalBox::Slot() .Padding(FMargin(0, ModelingUIConstants::DetailRowVertPadding, 0, 0)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ WrapInFixedWidthBox(BrushFilterHandle->CreatePropertyNameWidget(), FSculptToolsUIConstants::SculptShortLabelWidth) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ MakeRegionFilterWidget()->AsShared() ] ] + SVerticalBox::Slot() .Padding(FMargin(0, ModelingUIConstants::DetailRowVertPadding, 0, 0)) .AutoHeight() [ MakeFreezeTargetWidget()->AsShared() ] ] ]
```

<a id="sym-267227"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails::__anon83cc37eb0102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 166 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails::__anon83cc37eb0102(TSharedPtr<SComboPanel::FComboPanelItem> NewSelectedItem)
```

Лямбда AST · строки 166–171

```
166 Захват лямбды — [this]
167 Если ( TargetTool.IsValid() )
169   Вызывает TargetTool.Get()->SetActiveBrushType(NewSelectedItem->Identifier)
```

<a id="sym-267228"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails::__anon83cc37eb0202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 204 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails::__anon83cc37eb0202(TSharedPtr<SComboPanel::FComboPanelItem> NewSelectedFalloffTypeItem)
```

Лямбда AST · строки 204–209

```
204 Захват лямбды — [this]
205 Если ( TargetTool.IsValid() )
207   Вызывает TargetTool.Get()->SetActiveFalloffType(NewSelectedFalloffTypeItem->Identifier)
```

<a id="sym-267229"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails::__anon83cc37eb0302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 213 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails::__anon83cc37eb0302()
```

Лямбда AST · строки 213–218

```
213 Захват лямбды — [this]
214 Объявляет — UVertexBrushSculptProperties* BrushProperties = CastChecked<UVertexBrushSculptProperties>(ObjectsBeingCustomized[0]);
215 Объявляет — const TArray<UMeshSculptToolBase::FFalloffTypeInfo>& FalloffTypeInfos = TargetTool->GetRegisteredPrimaryFalloffTypes();
216 Объявляет — int32 CurrentFalloffType = (int32)BrushProperties->PrimaryFalloffType;
217 Вызывает FalloffTypeCombo->SetSelectionIndex(CurrentFalloffType)
```

<a id="sym-267230"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 297 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget()
```

AST · строки 297–358

```
299 Объявляет — static const FText RegionFilterLabels[] = { LOCTEXT("RegionFilterNone", "Vol"), LOCTEXT("RegionFilterComponent", "Cmp"), LOCTEXT("RegionFilterPolyGroup", "Grp") };
304 Объявляет — static const FText RegionFilterTooltips[] = { LOCTEXT("RegionFilterNoneTooltip", "Do not filter brush area, include all triangles in brush sphere"), LOCTEXT("RegionFilterComponentTooltip", "Only apply brush to triangles in the same connected mesh component/island"), LOCTEXT("RegionFilterPolygroupTooltip", "Only apply brush to triangles with the same PolyGroup"), };
310 Объявляет — auto MakeRegionFilterButton = [this](EMeshVertexSculptBrushFilterType FilterType) { return SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(2, 2)) .HAlign(HAlign_Center) .ToolTipText( RegionFilterTooltips[(int32)FilterType] ) .OnCheckStateChanged_Lambda([this, FilterType](ECheckBoxState State) { if (TargetTool.IsValid() && State == ECheckBoxState::Checked) { TargetTool.Get()->SetRegionFilterType( static_cast<int32>(FilterType) ); } }) .IsChecked_Lambda([this, FilterType]() { return (TargetTool.IsValid() && TargetTool.Get()->SculptProperties->BrushFilter == FilterType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text( RegionFilterLabels[(int32)FilterType] ) ] ]; };
342 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ MakeRegionFilterButton(EMeshVertexSculptBrushFilterType::None) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ MakeRegionFilterButton(EMeshVertexSculptBrushFilterType::Component) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ MakeRegionFilterButton(EMeshVertexSculptBrushFilterType::PolyGroup) ]
```

<a id="sym-267231"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget::__anon83cc37eb0402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 311 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget::__anon83cc37eb0402(EMeshVertexSculptBrushFilterType FilterType)
```

Лямбда AST · строки 311–339

```
310 Захват лямбды — [this]
312 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(2, 2)) .HAlign(HAlign_Center) .ToolTipText( RegionFilterTooltips[(int32)FilterType] ) .OnCheckStateChanged_Lambda([this, FilterType](ECheckBoxState State) { if (TargetTool.IsValid() && State == ECheckBoxState::Checked) { TargetTool.Get()->SetRegionFilterType( static_cast<int32>(FilterType) ); } }) .IsChecked_Lambda([this, FilterType]() { return (TargetTool.IsValid() && TargetTool.Get()->SculptProperties->BrushFilter == FilterType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text( RegionFilterLabels[(int32)FilterType] ) ] ]
```

<a id="sym-267232"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget::__anon83cc37eb0402::__anon83cc37eb0502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 317 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget::__anon83cc37eb0402::__anon83cc37eb0502(ECheckBoxState State)
```

Лямбда AST · строки 317–322

```
317 Захват лямбды — [this, FilterType]
318 Если (TargetTool.IsValid() && State == ECheckBoxState::Checked)
320   Вызывает TargetTool.Get()->SetRegionFilterType( static_cast<int32>(FilterType) )
```

<a id="sym-267233"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget::__anon83cc37eb0402::__anon83cc37eb0602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 323 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget::__anon83cc37eb0402::__anon83cc37eb0602()
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — [this, FilterType]
324 Возвращает (TargetTool.IsValid() && TargetTool.Get()->SculptProperties->BrushFilter == FilterType) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-267234"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 361 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget()
```

AST · строки 361–383

```
363 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(0, 4)) .ToolTipText(LOCTEXT("FreezeTargetTooltip", "When Freeze Target is toggled on, the Brush Target Surface will be Frozen in its current state, until toggled off. Brush strokes will be applied relative to the Target Surface, for applicable Brushes")) .HAlign(HAlign_Center) .OnCheckStateChanged(this, &FVertexBrushSculptPropertiesDetails::OnSetFreezeTarget) .IsChecked_Lambda([this] { return IsFreezeTargetEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text_Lambda( [this] { return IsFreezeTargetEnabled() ? LOCTEXT("UnFreezeTarget", "UnFreeze Target") : LOCTEXT("FreezeTarget", "Freeze Target"); } ) ] ]
```

<a id="sym-267235"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget::__anon83cc37eb0702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 369 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget::__anon83cc37eb0702
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [this]
369 Возвращает IsFreezeTargetEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-267236"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget::__anon83cc37eb0802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 380 · function

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget::__anon83cc37eb0802
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [this]
380 Возвращает IsFreezeTargetEnabled() ? LOCTEXT("UnFreezeTarget", "UnFreeze Target") : LOCTEXT("FreezeTarget", "Freeze Target")
```

<a id="sym-267237"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnToggledFreezeTarget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 388 · function

```
FReply UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnToggledFreezeTarget()
```

AST · строки 388–395

```
390 Если ( TargetTool.IsValid() )
392   Записывает в TargetTool.Get()->SculptProperties->bFreezeTarget значение !TargetTool.Get()->SculptProperties->bFreezeTarget
394 Возвращает FReply::Handled()
```

<a id="sym-267238"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnSetFreezeTarget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 397 · function

```
void UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnSetFreezeTarget(ECheckBoxState State)
```

AST · строки 397–403

```
399 Если ( TargetTool.IsValid() )
401   Записывает в TargetTool.Get()->SculptProperties->bFreezeTarget значение (State == ECheckBoxState::Checked)
```

<a id="sym-267239"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::IsFreezeTargetEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 405 · function

```
bool UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::IsFreezeTargetEnabled()
```

AST · строки 405–408

```
407 Возвращает (TargetTool.IsValid()) ? TargetTool.Get()->SculptProperties->bFreezeTarget : false
```

<a id="sym-267240"></a>

## UE::MeshTerrain::FRecentAlphasProvider::GetRecentAssetsList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 423 · function

```
TArray<FAssetData> UE::MeshTerrain::FRecentAlphasProvider::GetRecentAssetsList()
```

AST · строки 423–426

```
425 Возвращает RecentAssets
```

<a id="sym-267241"></a>

## UE::MeshTerrain::FRecentAlphasProvider::NotifyNewAsset

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 427 · function

```
void UE::MeshTerrain::FRecentAlphasProvider::NotifyNewAsset(const FAssetData & NewAsset)
```

AST · строки 427–450

```
429 Если (NewAsset.GetAsset() == nullptr)
431   Завершает вызов без значения
433 Цикл — for (int32 k = 0; k < RecentAssets.Num(); ++k)
435   Если (RecentAssets[k] == NewAsset)
437     Если (k == 0)
439       Завершает вызов без значения
441     Вызывает RecentAssets.RemoveAt(k, EAllowShrinking::No)
444 Вызывает RecentAssets.Insert(NewAsset, 0)
446 Если (RecentAssets.Num() > 10)
448   Вызывает RecentAssets.SetNum(10, EAllowShrinking::No)
```

<a id="sym-267242"></a>

## UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 455 · function

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVertexBrushAlphaPropertiesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает MakeShareable(new FVertexBrushAlphaPropertiesDetails)
```

<a id="sym-267243"></a>

## UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::~FVertexBrushAlphaPropertiesDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 460 · function

```
UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::~FVertexBrushAlphaPropertiesDetails()
```

AST · строки 460–466

```
462 Если (TargetTool.IsValid())
464   Вызывает TargetTool.Get()->OnDetailsPanelRequestRebuild.Remove(AlphaTextureUpdateHandle)
```

<a id="sym-267244"></a>

## UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 468 · function

```
void UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 468–578

```
471 Операция — struct FRecentAlphasContainer { TSharedPtr<FRecentAlphasProvider> RecentAlphas; }
475 Объявляет — static FRecentAlphasContainer RecentAlphasStatic;
476 Если (RecentAlphasStatic.RecentAlphas.IsValid() == false)
478   Записывает в RecentAlphasStatic.RecentAlphas значение MakeShared<FRecentAlphasProvider>()
480 Записывает в RecentAlphasProvider значение RecentAlphasStatic.RecentAlphas
482 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
483 Вызывает check(ObjectsBeingCustomized.Num() > 0)
484 Объявляет — UVertexBrushAlphaProperties* AlphaProperties = CastChecked<UVertexBrushAlphaProperties>(ObjectsBeingCustomized[0]);
485 Объявляет — UMeshVertexSculptTool* Tool = AlphaProperties->Tool.Get();
486 Записывает в TargetTool значение Tool
489 Объявляет — TSharedPtr<IPropertyHandle> AlphaHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushAlphaProperties, Alpha), UVertexBrushAlphaProperties::StaticClass());
490 Вызывает ensure(AlphaHandle->IsValidHandle())
492 Объявляет — TSharedPtr<IPropertyHandle> RotationAngleHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushAlphaProperties, RotationAngle), UVertexBrushAlphaProperties::StaticClass());
493 Вызывает ensure(RotationAngleHandle->IsValidHandle())
494 Вызывает RotationAngleHandle->MarkHiddenByCustomization()
496 Объявляет — TSharedPtr<IPropertyHandle> bRandomizeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushAlphaProperties, bRandomize), UVertexBrushAlphaProperties::StaticClass());
497 Вызывает ensure(bRandomizeHandle->IsValidHandle())
498 Вызывает bRandomizeHandle->MarkHiddenByCustomization()
500 Объявляет — TSharedPtr<IPropertyHandle> RandomRangeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UVertexBrushAlphaProperties, RandomRange), UVertexBrushAlphaProperties::StaticClass());
501 Вызывает ensure(RandomRangeHandle->IsValidHandle())
502 Вызывает RandomRangeHandle->MarkHiddenByCustomization()
504 Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> RotationAngleSource = SDynamicNumericEntry::MakeSimpleDataSource( RotationAngleHandle, TInterval<float>(-180.0f, 180.0f), TInterval<float>(-180.0f, 180.0f));
506 Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> RandomRangeSource = SDynamicNumericEntry::MakeSimpleDataSource( RandomRangeHandle, TInterval<float>(0.0f, 180.0f), TInterval<float>(0.0f, 180.0f));
509 Объявляет — float ComboIconSize = 60;
511 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
512 Объявляет — TArray<SToolInputAssetComboPanel::FNamedCollectionList> BrushAlphasLists;
513 Перебор — for (const FMeshTerrainModeAssetCollectionSet& AlphasCollectionSet : UISettings->BrushAlphaSets)
515   Объявляет — SToolInputAssetComboPanel::FNamedCollectionList CollectionSet;
516   Записывает в CollectionSet.Name значение AlphasCollectionSet.Name
517   Перебор — for (FCollectionReference CollectionRef : AlphasCollectionSet.Collections)
519     Вызывает CollectionSet.Collections.Emplace( FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), CollectionRef.CollectionName, ECollectionShareType::CST_Local)
524   Вызывает BrushAlphasLists.Add(CollectionSet)
527 Записывает в AlphaAssetPicker значение SNew(SToolInputAssetComboPanel) .AssetClassType(UTexture2D::StaticClass()) // can infer from property... .Property(AlphaHandle) .ComboButtonTileSize(FVector2D(ComboIconSize, ComboIconSize)) .FlyoutTileSize(FVector2D(80, 80)) .FlyoutSize(FVector2D(1000, 600)) .RecentAssetsProvider(RecentAlphasProvider) .CollectionSets(BrushAlphasLists)
536 Записывает в AlphaTextureUpdateHandle значение TargetTool.Get()->OnDetailsPanelRequestRebuild.AddLambda([this]() { AlphaAssetPicker->RefreshThumbnailFromProperty(); })
540 Операция — DetailBuilder.EditDefaultProperty(AlphaHandle)->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, ModelingUIConstants::DetailRowVertPadding)) .AutoWidth() [ SNew(SBox) .HeightOverride(ComboIconSize+14) [ AlphaAssetPicker->AsShared() ] ] + SHorizontalBox::Slot() .Padding(FMargin(ModelingUIConstants::MultiWidgetRowHorzPadding,ModelingUIConstants::DetailRowVertPadding,0,ModelingUIConstants::MultiWidgetRowHorzPadding)) .FillWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0)) .AutoHeight() [ MakeFixedWidthLabelSliderHBox(RotationAngleHandle, RotationAngleSource, FSculptToolsUIConstants::SculptShortLabelWidth) ] + SVerticalBox::Slot() .Padding(FMargin(0, ModelingUIConstants::DetailRowVertPadding)) .AutoHeight() [ MakeToggleSliderHBox(bRandomizeHandle, LOCTEXT("RandomizeLabel", "Rand"), RandomRangeSource, FSculptToolsUIConstants::SculptShortLabelWidth) ] ] ]
```

<a id="sym-267245"></a>

## UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::CustomizeDetails::__anon83cc37eb0902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.cpp, строка 536 · function

```
UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::CustomizeDetails::__anon83cc37eb0902()
```

Лямбда AST · строки 536–538

```
536 Захват лямбды — [this]
537 Вызывает AlphaAssetPicker->RefreshThumbnailFromProperty()
```

<a id="sym-267246"></a>

## UE::MeshTerrain::FSculptBrushPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 32 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FSculptBrushPropertiesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267222)

<a id="sym-267247"></a>

## UE::MeshTerrain::FSculptBrushPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 33 · prototype

```
void UE::MeshTerrain::FSculptBrushPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267223)

<a id="sym-267248"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::~FVertexBrushSculptPropertiesDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 42 · prototype

```
UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::~FVertexBrushSculptPropertiesDetails()
```

[Разбор связанной реализации](symbols-0268.md#sym-267225)

<a id="sym-267249"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 44 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267224)

<a id="sym-267250"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 45 · prototype

```
void UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267226)

<a id="sym-267251"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 50 · prototype

```
TSharedPtr<SWidget> UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeRegionFilterWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267230)

<a id="sym-267252"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 51 · prototype

```
TSharedPtr<SWidget> UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::MakeFreezeTargetWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267234)

<a id="sym-267253"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnToggledFreezeTarget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 54 · prototype

```
FReply UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnToggledFreezeTarget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267237)

<a id="sym-267254"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnSetFreezeTarget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 55 · prototype

```
void UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::OnSetFreezeTarget(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0268.md#sym-267238)

<a id="sym-267255"></a>

## UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::IsFreezeTargetEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 56 · prototype

```
bool UE::MeshTerrain::FVertexBrushSculptPropertiesDetails::IsFreezeTargetEnabled()
```

[Разбор связанной реализации](symbols-0268.md#sym-267239)

<a id="sym-267256"></a>

## UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::~FVertexBrushAlphaPropertiesDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 70 · prototype

```
UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::~FVertexBrushAlphaPropertiesDetails()
```

[Разбор связанной реализации](symbols-0268.md#sym-267243)

<a id="sym-267257"></a>

## UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 72 · prototype

```
TSharedRef<IDetailCustomization> UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267242)

<a id="sym-267258"></a>

## UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::CustomizeDetails

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/MeshVertexSculptToolCustomizations.h, строка 73 · prototype

```
void UE::MeshTerrain::FVertexBrushAlphaPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267244)

<a id="sym-267259"></a>

## UE::MeshTerrain::FModelingToolsAxisFilterCustomization::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolPropertyCustomizations.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::MeshTerrain::FModelingToolsAxisFilterCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267265)

<a id="sym-267260"></a>

## UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolPropertyCustomizations.h, строка 18 · prototype

```
void UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0268.md#sym-267266)

<a id="sym-267261"></a>

## UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeChildren

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolPropertyCustomizations.h, строка 19 · prototype

```
void UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0268.md#sym-267267)

<a id="sym-267262"></a>

## UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolPropertyCustomizations.h, строка 27 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267282)

<a id="sym-267263"></a>

## UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolPropertyCustomizations.h, строка 29 · prototype

```
void UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0268.md#sym-267283)

<a id="sym-267264"></a>

## UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeChildren

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolPropertyCustomizations.h, строка 30 · prototype

```
void UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0268.md#sym-267284)

<a id="sym-267265"></a>

## UE::MeshTerrain::FModelingToolsAxisFilterCustomization::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsAxisFilterCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MeshTerrain::FModelingToolsAxisFilterCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FModelingToolsAxisFilterCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable(new FModelingToolsAxisFilterCustomization)
```

<a id="sym-267266"></a>

## UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsAxisFilterCustomization.cpp, строка 23 · function

```
void UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–95

```
25 Объявляет — const float XYZPadding = 10.f;
27 Объявляет — TSharedPtr<IPropertyHandle> bAxisX = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FModelingToolsAxisFilter, bAxisX));
28 Вызывает bAxisX->MarkHiddenByCustomization()
30 Объявляет — TSharedPtr<IPropertyHandle> bAxisY = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FModelingToolsAxisFilter, bAxisY));
31 Вызывает bAxisY->MarkHiddenByCustomization()
33 Объявляет — TSharedPtr<IPropertyHandle> bAxisZ = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FModelingToolsAxisFilter, bAxisZ));
34 Вызывает bAxisZ->MarkHiddenByCustomization()
36 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bAxisX->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bAxisX->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bAxisY->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bAxisY->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bAxisZ->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bAxisZ->CreatePropertyValueWidget() ] ] ]
```

<a id="sym-267267"></a>

## UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeChildren

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsAxisFilterCustomization.cpp, строка 97 · function

```
void UE::MeshTerrain::FModelingToolsAxisFilterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-267268"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MeshTerrain::FModelingToolsBrushSizeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FModelingToolsBrushSizeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает MakeShareable(new FModelingToolsBrushSizeCustomization)
```

<a id="sym-267269"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 29 · function

```
void UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 29–149

```
31 Объявляет — TSharedPtr<IPropertyHandle> SizeType = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBrushToolRadius, SizeType));
32 Вызывает SizeType->MarkHiddenByCustomization()
34 Объявляет — TSharedPtr<IPropertyHandle> AdaptiveSize = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBrushToolRadius, AdaptiveSize));
35 Вызывает AdaptiveSize->MarkHiddenByCustomization()
37 Объявляет — TSharedPtr<IPropertyHandle> WorldRadius = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBrushToolRadius, WorldRadius));
38 Вызывает WorldRadius->MarkHiddenByCustomization()
43 Объявляет — TArray<UObject*> OuterObjects;
44 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
45 Объявляет — const UInteractiveTool* OwningTool = (OuterObjects.Num() > 0 && OuterObjects[0]) ? Cast<UInteractiveTool>(OuterObjects[0]->GetOuter()) : nullptr;
49 Объявляет — auto GetCurrentSizeType = [SizeType]() -> EBrushToolSizeType { uint8 SizeTypeInt = 0; SizeType->GetValue(SizeTypeInt); return (SizeTypeInt == (uint8)EBrushToolSizeType::World) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive; };
55 Объявляет — auto GetSizeHandle = [SizeType, AdaptiveSize, WorldRadius]() -> TSharedPtr<IPropertyHandle> { uint8 SizeTypeInt = 0; SizeType->GetValue(SizeTypeInt); return (SizeTypeInt == (uint8)EBrushToolSizeType::World) ? WorldRadius : AdaptiveSize; };
62 Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> NumericSource = MakeShared<SDynamicNumericEntry::FDataSource>();
63 Записывает в NumericSource->SetValue значение [GetSizeHandle](float NewSize, EPropertyValueSetFlags::Type Flags) { GetSizeHandle()->SetValue(NewSize, Flags); }
67 Записывает в NumericSource->GetValue значение [GetSizeHandle]() -> float { float Size; GetSizeHandle()->GetValue(Size); return Size; }
73 Записывает в NumericSource->GetValueRange значение [GetCurrentSizeType, OwningTool]() -> TInterval<float> { TInterval<float> UI, Value; UE::MeshTerrain::GetSculptBrushSizeRange(OwningTool, GetCurrentSizeType(), UI, Value); return Value; }
79 Записывает в NumericSource->GetUIRange значение [GetCurrentSizeType, OwningTool]() -> TInterval<float> { TInterval<float> UI, Value; UE::MeshTerrain::GetSculptBrushSizeRange(OwningTool, GetCurrentSizeType(), UI, Value); return UI; }
86 Операция — HeaderRow .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .WholeRowContent() [ SNew(SHorizontalBox) // name + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0,4)) [ WrapInFixedWidthBox(AdaptiveSize->CreatePropertyNameWidget(), FSculptToolsUIConstants::SculptShortLabelWidth) ] // slider + SHorizontalBox::Slot() .Padding(ModelingUIConstants::LabelWidgetMinPadding, 0,0,0) .FillWidth(10.0f) [ SNew(SDynamicNumericEntry) .Source(NumericSource) ] // toggle + SHorizontalBox::Slot() .AutoWidth() //.FillWidth(0.5f) .Padding(FMargin(ModelingUIConstants::MultiWidgetRowHorzPadding, ModelingUIConstants::DetailRowVertPadding, 0, ModelingUIConstants::DetailRowVertPadding)) .HAlign(HAlign_Right) [ SNew(SBox) .WidthOverride(50) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(4, 2)) .HAlign(HAlign_Center) .ToolTipText( LOCTEXT("WorldToggleTooltip", "Specify Brush Size in World Units") ) .OnCheckStateChanged_Lambda([this, SizeType](ECheckBoxState State) { SizeType->SetValue( static_cast<uint8>( (State == ECheckBoxState::Checked) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive ) ); }) .IsChecked_Lambda([this, SizeType]() { uint8 CurValueInt; SizeType->GetValue(CurValueInt); return (CurValueInt == static_cast<uint8>(EBrushToolSizeType::World)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text( LOCTEXT("World", "World") ) ] ] ] ] ]
```

<a id="sym-267270"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 50 · function

```
EBrushToolSizeType UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930102()
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [SizeType]
51 Объявляет — uint8 SizeTypeInt = 0;
52 Вызывает SizeType->GetValue(SizeTypeInt)
53 Возвращает (SizeTypeInt == (uint8)EBrushToolSizeType::World) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive
```

<a id="sym-267271"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 56 · function

```
TSharedPtr<IPropertyHandle> UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930202()
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — [SizeType, AdaptiveSize, WorldRadius]
57 Объявляет — uint8 SizeTypeInt = 0;
58 Вызывает SizeType->GetValue(SizeTypeInt)
59 Возвращает (SizeTypeInt == (uint8)EBrushToolSizeType::World) ? WorldRadius : AdaptiveSize
```

<a id="sym-267272"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 64 · function

```
UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930302(float NewSize, EPropertyValueSetFlags::Type Flags)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [GetSizeHandle]
65 Вызывает GetSizeHandle()->SetValue(NewSize, Flags)
```

<a id="sym-267273"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 68 · function

```
float UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930402()
```

Лямбда AST · строки 68–72

```
67 Захват лямбды — [GetSizeHandle]
69 Объявляет — float Size;
70 Вызывает GetSizeHandle()->GetValue(Size)
71 Возвращает Size
```

<a id="sym-267274"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 74 · function

```
TInterval<float> UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930502()
```

Лямбда AST · строки 74–78

```
73 Захват лямбды — [GetCurrentSizeType, OwningTool]
75 Объявляет — TInterval<float> UI, Value;
76 Вызывает UE::MeshTerrain::GetSculptBrushSizeRange(OwningTool, GetCurrentSizeType(), UI, Value)
77 Возвращает Value
```

<a id="sym-267275"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 80 · function

```
TInterval<float> UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930602()
```

Лямбда AST · строки 80–84

```
79 Захват лямбды — [GetCurrentSizeType, OwningTool]
81 Объявляет — TInterval<float> UI, Value;
82 Вызывает UE::MeshTerrain::GetSculptBrushSizeRange(OwningTool, GetCurrentSizeType(), UI, Value)
83 Возвращает UI
```

<a id="sym-267276"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 124 · function

```
UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930702(ECheckBoxState State)
```

Лямбда AST · строки 124–126

```
124 Захват лямбды — [this, SizeType]
125 Вызывает SizeType->SetValue( static_cast<uint8>( (State == ECheckBoxState::Checked) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive ) )
```

<a id="sym-267277"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 127 · function

```
UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader::__anonc238c0930802()
```

Лямбда AST · строки 127–131

```
127 Захват лямбды — [this, SizeType]
128 Объявляет — uint8 CurValueInt;
129 Вызывает SizeType->GetValue(CurValueInt)
130 Возвращает (CurValueInt == static_cast<uint8>(EBrushToolSizeType::World)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-267278"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeChildren

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.cpp, строка 152 · function

```
void UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-267279"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.h, строка 26 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::MeshTerrain::FModelingToolsBrushSizeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267268)

<a id="sym-267280"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.h, строка 28 · prototype

```
void UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0268.md#sym-267269)

<a id="sym-267281"></a>

## UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeChildren

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsBrushSizeCustomization.h, строка 29 · prototype

```
void UE::MeshTerrain::FModelingToolsBrushSizeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0268.md#sym-267278)

<a id="sym-267282"></a>

## UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsColorChannelFilterCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FModelingToolsColorChannelFilterCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FModelingToolsColorChannelFilterCustomization)
```

<a id="sym-267283"></a>

## UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsColorChannelFilterCustomization.cpp, строка 21 · function

```
void UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–113

```
23 Объявляет — const float XYZPadding = 10.f;
25 Объявляет — TSharedPtr<IPropertyHandle> bColorChannelR = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FModelingToolsColorChannelFilter, bRed));
26 Вызывает bColorChannelR->MarkHiddenByCustomization()
28 Объявляет — TSharedPtr<IPropertyHandle> bColorChannelG = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FModelingToolsColorChannelFilter, bGreen));
29 Вызывает bColorChannelG->MarkHiddenByCustomization()
31 Объявляет — TSharedPtr<IPropertyHandle> bColorChannelB = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FModelingToolsColorChannelFilter, bBlue));
32 Вызывает bColorChannelB->MarkHiddenByCustomization()
34 Объявляет — TSharedPtr<IPropertyHandle> bColorChannelA = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FModelingToolsColorChannelFilter, bAlpha));
35 Вызывает bColorChannelA->MarkHiddenByCustomization()
37 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelR->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelR->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelG->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelG->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelB->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelB->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelA->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ bColorChannelA->CreatePropertyValueWidget() ] ] ]
```

<a id="sym-267284"></a>

## UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeChildren

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/ModelingToolsColorChannelFilterCustomization.cpp, строка 115 · function

```
void UE::MeshTerrain::FModelingToolsColorChannelFilterCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-267285"></a>

## FSculptBrushPropertiesCustomizations::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 15 · function

```
TSharedRef<IMeshTerrainPropertyCustomization> FSculptBrushPropertiesCustomizations::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSculptBrushPropertiesCustomizations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FSculptBrushPropertiesCustomizations)
```

<a id="sym-267286"></a>

## FSculptBrushPropertiesCustomizations::GetCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 20 · function

```
TMap<FName,FMeshTerrainCustomizationData> FSculptBrushPropertiesCustomizations::GetCustomizationData()
```

AST · строки 20–29

```
22 Объявляет — TMap<FName, FMeshTerrainCustomizationData> Customizations;
24 Объявляет — const FMeshTerrainCustomizationData CustomizationData = FMeshTerrainCustomizationData(FGetMeshTerrainDetailCustomization::CreateStatic(&FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget));
26 Вызывает Customizations.Add("BrushSize", CustomizationData)
28 Возвращает Customizations
```

<a id="sym-267287"></a>

## FSculptBrushPropertiesCustomizations::GetEditConditionData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 31 · function

```
TMap<FName,FMeshTerrainEditConditionData> FSculptBrushPropertiesCustomizations::GetEditConditionData()
```

AST · строки 31–76

```
33 Объявляет — TMap<FName, FMeshTerrainEditConditionData> EditConditions;
35 Объявляет — const FMeshTerrainEditConditionData BrushFalloffAmountEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner); return PropertySet->bShowFalloff; }));
41 Вызывает EditConditions.Add("BrushFalloffAmount", BrushFalloffAmountEditCondition)
43 Объявляет — const FMeshTerrainEditConditionData DepthEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner); return PropertySet->bShowPerBrushProps; }));
49 Вызывает EditConditions.Add("Depth", DepthEditCondition)
51 Объявляет — const FMeshTerrainEditConditionData FlowRateEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner); return PropertySet->bShowFlowRate && PropertySet->StrokeType == EMeshSculptStrokeType::Airbrush; }));
57 Вызывает EditConditions.Add("FlowRate", FlowRateEditCondition)
59 Объявляет — const FMeshTerrainEditConditionData SpacingEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner); return PropertySet->bShowSpacing && PropertySet->StrokeType == EMeshSculptStrokeType::Spacing; }));
65 Вызывает EditConditions.Add("Spacing", SpacingEditCondition)
67 Объявляет — const FMeshTerrainEditConditionData LazynessEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner); return PropertySet->bShowLazyness; }));
73 Вызывает EditConditions.Add("Lazyness", LazynessEditCondition)
75 Возвращает EditConditions
```

<a id="sym-267288"></a>

## FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 37 · function

```
FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10102(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — []
38 Объявляет — const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner);
39 Возвращает PropertySet->bShowFalloff
```

<a id="sym-267289"></a>

## FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 45 · function

```
FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10202(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — []
46 Объявляет — const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner);
47 Возвращает PropertySet->bShowPerBrushProps
```

<a id="sym-267290"></a>

## FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 53 · function

```
FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10302(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — []
54 Объявляет — const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner);
55 Возвращает PropertySet->bShowFlowRate && PropertySet->StrokeType == EMeshSculptStrokeType::Airbrush
```

<a id="sym-267291"></a>

## FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 61 · function

```
FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10402(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — []
62 Объявляет — const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner);
63 Возвращает PropertySet->bShowSpacing && PropertySet->StrokeType == EMeshSculptStrokeType::Spacing
```

<a id="sym-267292"></a>

## FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 69 · function

```
FSculptBrushPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10502(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — []
70 Объявляет — const USculptBrushProperties* PropertySet = Cast<USculptBrushProperties>(PropListOwner);
71 Возвращает PropertySet->bShowLazyness
```

<a id="sym-267293"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 78 · function

```
TSharedRef<SWidget> FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget(FProperty * BrushSizeProperty,UObject * PropListOwner)
```

AST · строки 78–206

```
81 Объявляет — TFunction<FBrushToolRadius()> GetCurBrushSizeProp = [BrushSizeProperty, PropListOwner]() { FBrushToolRadius PropValue; BrushSizeProperty->GetValue_InContainer(PropListOwner, &PropValue); return PropValue; };
89 Объявляет — TFunction<EBrushToolSizeType()> GetCurrentSizeType = [GetCurBrushSizeProp]() { const FBrushToolRadius PropValue = GetCurBrushSizeProp(); return (PropValue.SizeType == EBrushToolSizeType::World) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive; };
96 Объявляет — TFunction<void(bool)> ToggleCurrentSizeType = [BrushSizeProperty, PropListOwner, GetCurBrushSizeProp] (bool bIsChecked) { const EBrushToolSizeType NewType = bIsChecked ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive; FBrushToolRadius PropValue = GetCurBrushSizeProp(); PropValue.SizeType = NewType; BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue); FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
107 Объявляет — const TFunction<float()> SliderValueFunc = [GetCurrentSizeType, GetCurBrushSizeProp]() { const FBrushToolRadius PropValue = GetCurBrushSizeProp(); float Value = -1; if (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) { Value = PropValue.AdaptiveSize; } else if (GetCurrentSizeType() == EBrushToolSizeType::World) { Value = PropValue.WorldRadius; } return Value; };
123 Объявляет — const TFunction<void(float, unsigned)> SetSliderValueFunc = [GetCurrentSizeType, BrushSizeProperty, PropListOwner, GetCurBrushSizeProp](const float NewValue, EPropertyValueSetFlags::Type Flags) { FBrushToolRadius PropValue = GetCurBrushSizeProp(); if (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) { PropValue.AdaptiveSize = NewValue; } else if (GetCurrentSizeType() == EBrushToolSizeType::World) { PropValue.WorldRadius = NewValue; } BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue); FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
142 Объявляет — TSharedPtr<SDynamicNumericEntry::FDataSource> NumericSource = MakeShared<SDynamicNumericEntry::FDataSource>();
143 Записывает в NumericSource->SetValue значение SetSliderValueFunc
144 Записывает в NumericSource->GetValue значение SliderValueFunc
145 Записывает в NumericSource->GetValueRange значение [GetCurrentSizeType]() -> TInterval<float> { return (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) ? TInterval<float>(0.0f, 10.0f) : TInterval<float>(0.01f, 50000.0f); }
149 Записывает в NumericSource->GetUIRange значение [GetCurrentSizeType]() -> TInterval<float> { return (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) ? TInterval<float>(0.0f, 1.0f) : TInterval<float>(1.0f, 1000.0f); }
155 Объявляет — SHorizontalBox::FArguments BrushSizePropArgs;
158 Операция — BrushSizePropArgs // slider + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(75.f) [ SNew(SDynamicNumericEntry) .Source(NumericSource) ] ] // adaptive/world toggle + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickProperties.RoundButton") .Padding(FMargin(4, 2)) .HAlign(HAlign_Center) .ToolTipText( LOCTEXT("WorldToggleTooltip", "Specify Brush Size in World Units") ) .OnCheckStateChanged_Lambda([ToggleCurrentSizeType](ECheckBoxState State) { ToggleCurrentSizeType( State == ECheckBoxState::Checked ); }) .IsChecked_Lambda([GetCurrentSizeType]() { return (GetCurrentSizeType() == (EBrushToolSizeType::World)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("EditorViewport.RelativeCoordinateSystem_World")) ] ] ] ]
205 Возвращает SArgumentNew(BrushSizePropArgs, SHorizontalBox)
```

<a id="sym-267294"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 82 · function

```
FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10602()
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [BrushSizeProperty, PropListOwner]
83 Объявляет — FBrushToolRadius PropValue;
84 Вызывает BrushSizeProperty->GetValue_InContainer(PropListOwner, &PropValue)
85 Возвращает PropValue
```

<a id="sym-267295"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 90 · function

```
FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10702()
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [GetCurBrushSizeProp]
91 Объявляет — const FBrushToolRadius PropValue = GetCurBrushSizeProp();
92 Возвращает (PropValue.SizeType == EBrushToolSizeType::World) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive
```

<a id="sym-267296"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 97 · function

```
FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10802(bool bIsChecked)
```

Лямбда AST · строки 97–104

```
96 Захват лямбды — [BrushSizeProperty, PropListOwner, GetCurBrushSizeProp]
98 Объявляет — const EBrushToolSizeType NewType = bIsChecked ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive;
99 Объявляет — FBrushToolRadius PropValue = GetCurBrushSizeProp();
100 Записывает в PropValue.SizeType значение NewType
101 Вызывает BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue)
102 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet);
103 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-267297"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 108 · function

```
FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10902()
```

Лямбда AST · строки 108–120

```
107 Захват лямбды — [GetCurrentSizeType, GetCurBrushSizeProp]
109 Объявляет — const FBrushToolRadius PropValue = GetCurBrushSizeProp();
110 Объявляет — float Value = -1;
111 Если (GetCurrentSizeType() == EBrushToolSizeType::Adaptive)
113   Записывает в Value значение PropValue.AdaptiveSize
115 Иначе
115   Если (GetCurrentSizeType() == EBrushToolSizeType::World)
117     Записывает в Value значение PropValue.WorldRadius
119 Возвращает Value
```

<a id="sym-267298"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 125 · function

```
FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10a02(const float NewValue, EPropertyValueSetFlags::Type Flags)
```

Лямбда AST · строки 125–139

```
124 Захват лямбды — [GetCurrentSizeType, BrushSizeProperty, PropListOwner, GetCurBrushSizeProp]
126 Объявляет — FBrushToolRadius PropValue = GetCurBrushSizeProp();
128 Если (GetCurrentSizeType() == EBrushToolSizeType::Adaptive)
130   Записывает в PropValue.AdaptiveSize значение NewValue
132 Иначе
132   Если (GetCurrentSizeType() == EBrushToolSizeType::World)
134     Записывает в PropValue.WorldRadius значение NewValue
136 Вызывает BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue)
137 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet);
138 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-267299"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 146 · function

```
TInterval<float> FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10b02()
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [GetCurrentSizeType]
147 Возвращает (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) ? TInterval<float>(0.0f, 10.0f) : TInterval<float>(0.01f, 50000.0f)
```

<a id="sym-267300"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 150 · function

```
TInterval<float> FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10c02()
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [GetCurrentSizeType]
151 Возвращает (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) ? TInterval<float>(0.0f, 1.0f) : TInterval<float>(1.0f, 1000.0f)
```

<a id="sym-267301"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 184 · function

```
FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10d02(ECheckBoxState State)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [ToggleCurrentSizeType]
185 Вызывает ToggleCurrentSizeType( State == ECheckBoxState::Checked )
```

<a id="sym-267302"></a>

## FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 188 · function

```
FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget::__anonc63bbfb10e02()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [GetCurrentSizeType]
189 Возвращает (GetCurrentSizeType() == (EBrushToolSizeType::World)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-267303"></a>

## FMeshEditingViewPropertiesCustomizations::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 210 · function

```
TSharedRef<IMeshTerrainPropertyCustomization> FMeshEditingViewPropertiesCustomizations::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshEditingViewPropertiesCustomizations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает MakeShareable(new FMeshEditingViewPropertiesCustomizations)
```

<a id="sym-267304"></a>

## FMeshEditingViewPropertiesCustomizations::GetEditConditionData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 215 · function

```
TMap<FName,FMeshTerrainEditConditionData> FMeshEditingViewPropertiesCustomizations::GetEditConditionData()
```

AST · строки 215–283

```
217 Объявляет — TMap<FName, FMeshTerrainEditConditionData> EditConditions;
219 Объявляет — const FMeshTerrainEditConditionData FlatShadingEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner); const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode; return MaterialMode != EMeshEditingMaterialModes::ExistingMaterial && MaterialMode != EMeshEditingMaterialModes::Transparent && MaterialMode != EMeshEditingMaterialModes::Custom; }));
229 Вызывает EditConditions.Add("bFlatShading", FlatShadingEditCondition)
231 Объявляет — const FMeshTerrainEditConditionData ColorEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner); const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode; return MaterialMode == EMeshEditingMaterialModes::Diffuse; }));
239 Вызывает EditConditions.Add("Color", ColorEditCondition)
241 Объявляет — const FMeshTerrainEditConditionData ImageEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner); const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode; return MaterialMode == EMeshEditingMaterialModes::CustomImage; }));
249 Вызывает EditConditions.Add("Image", ImageEditCondition)
251 Объявляет — FGetMeshTerrainEditCondition TransparentMaterialModeLambda = FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner); const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode; return MaterialMode == EMeshEditingMaterialModes::Transparent; });
260 Объявляет — const FMeshTerrainEditConditionData OpacityEditCondition = FMeshTerrainEditConditionData(true, TransparentMaterialModeLambda);
262 Вызывает EditConditions.Add("Opacity", OpacityEditCondition)
264 Объявляет — const FMeshTerrainEditConditionData TransparentMaterialColorEditCondition = FMeshTerrainEditConditionData(true, TransparentMaterialModeLambda);
266 Вызывает EditConditions.Add("TransparentMaterialColor", TransparentMaterialColorEditCondition)
268 Объявляет — const FMeshTerrainEditConditionData TwoSidedEditCondition = FMeshTerrainEditConditionData(true, TransparentMaterialModeLambda);
270 Вызывает EditConditions.Add("bTwoSided", TwoSidedEditCondition)
272 Объявляет — const FMeshTerrainEditConditionData CustomMaterialEditCondition = FMeshTerrainEditConditionData(true, FGetMeshTerrainEditCondition::CreateLambda([](FProperty* Property, UObject* PropListOwner) { const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner); const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode; return MaterialMode == EMeshEditingMaterialModes::Custom; }));
280 Вызывает EditConditions.Add("CustomMaterial", CustomMaterialEditCondition)
282 Возвращает EditConditions
```

<a id="sym-267305"></a>

## FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 221 · function

```
FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb10f02(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 221–228

```
220 Захват лямбды — []
222 Объявляет — const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner);
223 Объявляет — const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode;
225 Возвращает MaterialMode != EMeshEditingMaterialModes::ExistingMaterial && MaterialMode != EMeshEditingMaterialModes::Transparent && MaterialMode != EMeshEditingMaterialModes::Custom
```

<a id="sym-267306"></a>

## FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 233 · function

```
FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11002(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 233–238

```
232 Захват лямбды — []
234 Объявляет — const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner);
235 Объявляет — const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode;
237 Возвращает MaterialMode == EMeshEditingMaterialModes::Diffuse
```

<a id="sym-267307"></a>

## FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 243 · function

```
FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11102(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 243–248

```
242 Захват лямбды — []
244 Объявляет — const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner);
245 Объявляет — const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode;
247 Возвращает MaterialMode == EMeshEditingMaterialModes::CustomImage
```

<a id="sym-267308"></a>

## FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 253 · function

```
FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11202(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 253–258

```
252 Захват лямбды — []
254 Объявляет — const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner);
255 Объявляет — const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode;
257 Возвращает MaterialMode == EMeshEditingMaterialModes::Transparent
```

<a id="sym-267309"></a>

## FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.cpp, строка 274 · function

```
FMeshEditingViewPropertiesCustomizations::GetEditConditionData::__anonc63bbfb11302(FProperty* Property, UObject* PropListOwner)
```

Лямбда AST · строки 274–279

```
273 Захват лямбды — []
275 Объявляет — const UMeshEditingViewProperties* PropertySet = Cast<UMeshEditingViewProperties>(PropListOwner);
276 Объявляет — const EMeshEditingMaterialModes MaterialMode = PropertySet->MaterialMode;
278 Возвращает MaterialMode == EMeshEditingMaterialModes::Custom
```

<a id="sym-267310"></a>

## UE::MeshTerrain::FSculptBrushPropertiesCustomizations::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.h, строка 15 · prototype

```
TSharedRef<IMeshTerrainPropertyCustomization> UE::MeshTerrain::FSculptBrushPropertiesCustomizations::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267285)

<a id="sym-267311"></a>

## UE::MeshTerrain::FSculptBrushPropertiesCustomizations::GetCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.h, строка 16 · prototype

```
TMap<FName,FMeshTerrainCustomizationData> UE::MeshTerrain::FSculptBrushPropertiesCustomizations::GetCustomizationData()
```

[Разбор связанной реализации](symbols-0268.md#sym-267286)

<a id="sym-267312"></a>

## UE::MeshTerrain::FSculptBrushPropertiesCustomizations::GetEditConditionData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.h, строка 17 · prototype

```
TMap<FName,FMeshTerrainEditConditionData> UE::MeshTerrain::FSculptBrushPropertiesCustomizations::GetEditConditionData()
```

[Разбор связанной реализации](symbols-0268.md#sym-267287)

<a id="sym-267313"></a>

## UE::MeshTerrain::FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.h, строка 19 · prototype

```
TSharedRef<SWidget> UE::MeshTerrain::FSculptBrushPropertiesCustomizations::MakeBrushSizeWidget(FProperty * BrushSizeProperty,UObject * PropListOwner)
```

[Разбор связанной реализации](symbols-0268.md#sym-267293)

<a id="sym-267314"></a>

## UE::MeshTerrain::FMeshEditingViewPropertiesCustomizations::MakeInstance

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.h, строка 25 · prototype

```
TSharedRef<IMeshTerrainPropertyCustomization> UE::MeshTerrain::FMeshEditingViewPropertiesCustomizations::MakeInstance()
```

[Разбор связанной реализации](symbols-0268.md#sym-267303)

<a id="sym-267315"></a>

## UE::MeshTerrain::FMeshEditingViewPropertiesCustomizations::GetEditConditionData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/DetailsCustomizations/SculptSubmodeCustomizations.h, строка 26 · prototype

```
TMap<FName,FMeshTerrainEditConditionData> UE::MeshTerrain::FMeshEditingViewPropertiesCustomizations::GetEditConditionData()
```

[Разбор связанной реализации](symbols-0268.md#sym-267304)

<a id="sym-267316"></a>

## FMeshTerrainDetailCustomizations::Get

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.cpp, строка 16 · function

```
FMeshTerrainDetailCustomizations * FMeshTerrainDetailCustomizations::Get()
```

AST · строки 16–23

```
18 Если (!Instance)
20   Записывает в Instance значение new FMeshTerrainDetailCustomizations()
22 Возвращает Instance
```

<a id="sym-267317"></a>

## FMeshTerrainDetailCustomizations::RegisterCustomization

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.cpp, строка 25 · function

```
void FMeshTerrainDetailCustomizations::RegisterCustomization(const FName & SectionName,TSharedRef<IMeshTerrainPropertyCustomization> InDelegate)
```

AST · строки 25–29

```
27 Вызывает Customizations.Add(SectionName, InDelegate->GetCustomizationData())
28 Вызывает EditConditions.Add(SectionName, InDelegate->GetEditConditionData())
```

<a id="sym-267318"></a>

## FMeshTerrainDetailCustomizations::GetCustomizedWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.cpp, строка 31 · function

```
const TMap<FName,FMeshTerrainCustomizationData> * FMeshTerrainDetailCustomizations::GetCustomizedWidgets(const FName & SectionName)
```

AST · строки 31–38

```
33 Если (const TMap<FName, FMeshTerrainCustomizationData>* WidgetCustomizationsMap = Customizations.Find( FName(SectionName.GetPlainNameString())))
35   Возвращает WidgetCustomizationsMap
37 Возвращает nullptr
```

<a id="sym-267319"></a>

## FMeshTerrainDetailCustomizations::GetCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.cpp, строка 40 · function

```
const FMeshTerrainCustomizationData * FMeshTerrainDetailCustomizations::GetCustomizationData(const UObject * PropOwner,const FProperty * Property)
```

AST · строки 40–53

```
42 Объявляет — const TMap<FName, FMeshTerrainCustomizationData>* WidgetCustomizationsMap = GetCustomizedWidgets(PropOwner->GetFName());
44 Если (!WidgetCustomizationsMap)
46   Возвращает nullptr
48 Если (const FMeshTerrainCustomizationData* WidgetData = WidgetCustomizationsMap->Find(Property->GetFName()))
50   Возвращает WidgetData
52 Возвращает nullptr
```

<a id="sym-267320"></a>

## FMeshTerrainDetailCustomizations::GetEditConditionData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.cpp, строка 55 · function

```
const TMap<FName,FMeshTerrainEditConditionData> * FMeshTerrainDetailCustomizations::GetEditConditionData(const FName & SectionName)
```

AST · строки 55–62

```
57 Если (const TMap<FName, FMeshTerrainEditConditionData>* EditConditionMap = EditConditions.Find(FName(SectionName.GetPlainNameString())))
59   Возвращает EditConditionMap
61 Возвращает nullptr
```

<a id="sym-267321"></a>

## FMeshTerrainDetailCustomizations::GetEditCondition

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.cpp, строка 64 · function

```
const FMeshTerrainEditConditionData * FMeshTerrainDetailCustomizations::GetEditCondition(const UObject * PropOwner,const FProperty * Property)
```

AST · строки 64–76

```
66 Объявляет — const TMap<FName, FMeshTerrainEditConditionData>* EditConditionMap = GetEditConditionData(PropOwner->GetFName());
67 Если (!EditConditionMap)
69   Возвращает nullptr
71 Если (const FMeshTerrainEditConditionData* EditCondition = EditConditionMap->Find(Property->GetFName()))
73   Возвращает EditCondition
75 Возвращает nullptr
```

<a id="sym-267322"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 9 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FGetMeshTerrainDetailCustomization,FProperty *,UObject *)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetMeshTerrainDetailCustomization,FProperty *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-267323"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 10 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FGetMeshTerrainEditCondition,FProperty *,UObject *)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetMeshTerrainEditCondition,FProperty *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-267324"></a>

## UE::MeshTerrain::FMeshTerrainCustomizationData::FMeshTerrainCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 27 · function

```
UE::MeshTerrain::FMeshTerrainCustomizationData::FMeshTerrainCustomizationData()
```

AST · строки 27–27

```
27 Инициализирует — : DetailCustomization(nullptr), Type(EMeshTerrainCustomizationType::None)
27 Пустое тело функции.
```

<a id="sym-267325"></a>

## UE::MeshTerrain::FMeshTerrainCustomizationData::FMeshTerrainCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 28 · function

```
UE::MeshTerrain::FMeshTerrainCustomizationData::FMeshTerrainCustomizationData(FGetMeshTerrainDetailCustomization InDetailsCustomization)
```

AST · строки 28–29

```
29 Инициализирует — : DetailCustomization(InDetailsCustomization), Type(EMeshTerrainCustomizationType::WidgetOnly)
29 Пустое тело функции.
```

<a id="sym-267326"></a>

## UE::MeshTerrain::FMeshTerrainCustomizationData::FMeshTerrainCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 30 · function

```
UE::MeshTerrain::FMeshTerrainCustomizationData::FMeshTerrainCustomizationData(const FGetMeshTerrainDetailCustomization & InDetailsCustomization,EMeshTerrainCustomizationType InType)
```

AST · строки 30–31

```
31 Инициализирует — : DetailCustomization(InDetailsCustomization), Type(InType)
31 Пустое тело функции.
```

<a id="sym-267327"></a>

## UE::MeshTerrain::IMeshTerrainPropertyCustomization::~IMeshTerrainPropertyCustomization

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 43 · function

```
UE::MeshTerrain::IMeshTerrainPropertyCustomization::~IMeshTerrainPropertyCustomization()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-267328"></a>

## UE::MeshTerrain::IMeshTerrainPropertyCustomization::GetCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 45 · function

```
TMap<FName,FMeshTerrainCustomizationData> UE::MeshTerrain::IMeshTerrainPropertyCustomization::GetCustomizationData()
```

AST · строки 45–45

```
45 Возвращает TMap<FName, FMeshTerrainCustomizationData>()
```

<a id="sym-267329"></a>

## UE::MeshTerrain::IMeshTerrainPropertyCustomization::GetEditConditionData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 46 · function

```
TMap<FName,FMeshTerrainEditConditionData> UE::MeshTerrain::IMeshTerrainPropertyCustomization::GetEditConditionData()
```

AST · строки 46–46

```
46 Возвращает TMap<FName, FMeshTerrainEditConditionData>()
```

<a id="sym-267330"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::Get

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 53 · prototype

```
FMeshTerrainDetailCustomizations * UE::MeshTerrain::FMeshTerrainDetailCustomizations::Get()
```

[Разбор связанной реализации](symbols-0268.md#sym-267316)

<a id="sym-267331"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::RegisterCustomization

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 55 · prototype

```
void UE::MeshTerrain::FMeshTerrainDetailCustomizations::RegisterCustomization(const FName & SectionName,TSharedRef<IMeshTerrainPropertyCustomization> InDelegate)
```

[Разбор связанной реализации](symbols-0268.md#sym-267317)

<a id="sym-267332"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetCustomizedWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 58 · prototype

```
const TMap<FName,FMeshTerrainCustomizationData> * UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetCustomizedWidgets(const FName & SectionName)
```

[Разбор связанной реализации](symbols-0268.md#sym-267318)

Комментарий исходника

```
Retrieve the map of all PropertyNames to their CustomizationData which fall in the given section
```

<a id="sym-267333"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetCustomizationData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 61 · prototype

```
const FMeshTerrainCustomizationData * UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetCustomizationData(const UObject * PropOwner,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0268.md#sym-267319)

Комментарий исходника

```
Retrieve the customization data matching the provided PropertyOwner and Property. Return null if none exists
```

<a id="sym-267334"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetEditConditionData

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 64 · prototype

```
const TMap<FName,FMeshTerrainEditConditionData> * UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetEditConditionData(const FName & SectionName)
```

[Разбор связанной реализации](symbols-0268.md#sym-267320)

Комментарий исходника

```
Retrieve the map of all PropertyNames to their EditCondition data which fall in the given section
```

<a id="sym-267335"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetEditCondition

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 67 · prototype

```
const FMeshTerrainEditConditionData * UE::MeshTerrain::FMeshTerrainDetailCustomizations::GetEditCondition(const UObject * PropOwner,const FProperty * Property)
```

[Разбор связанной реализации](symbols-0268.md#sym-267321)

Комментарий исходника

```
Retrieve the edit condition data matching the provided PropertyOwner and Property. Return null if none exists
```

<a id="sym-267336"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::FMeshTerrainDetailCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 70 · function

```
UE::MeshTerrain::FMeshTerrainDetailCustomizations::FMeshTerrainDetailCustomizations()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-267337"></a>

## UE::MeshTerrain::FMeshTerrainDetailCustomizations::~FMeshTerrainDetailCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailCustomizations.h, строка 71 · function

```
UE::MeshTerrain::FMeshTerrainDetailCustomizations::~FMeshTerrainDetailCustomizations()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-267338"></a>

## FMeshTerrainDetailsSections::Get

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 8 · function

```
FMeshTerrainDetailsSections * FMeshTerrainDetailsSections::Get()
```

AST · строки 8–11

```
10 Возвращает Instance
```

<a id="sym-267339"></a>

## FMeshTerrainDetailsSections::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 13 · function

```
void FMeshTerrainDetailsSections::Initialize()
```

AST · строки 13–19

```
15 Если (!Instance)
17   Записывает в Instance значение new FMeshTerrainDetailsSections()
```

<a id="sym-267340"></a>

## FMeshTerrainDetailsSections::GetSectionMappings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 21 · function

```
TMap<FName,FName> FMeshTerrainDetailsSections::GetSectionMappings(const FName & SectionName)
```

AST · строки 21–28

```
23 Если (TMap<FName, FName>* CategoryToSectionMap = AllSectionMappings.Find(SectionName))
25   Возвращает *CategoryToSectionMap
27 Возвращает TMap<FName, FName>()
```

<a id="sym-267341"></a>

## FMeshTerrainDetailsSections::FMeshTerrainDetailsSections

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 30 · function

```
FMeshTerrainDetailsSections::FMeshTerrainDetailsSections()
```

AST · строки 30–37

```
32 Вызывает RegisterSculptSubmodeTabs()
33 Вызывает RegisterShapeSubmodeTabs()
34 Вызывает RegisterEditSubmodeTabs()
35 Вызывает RegisterCreateSubmodeTabs()
36 Вызывает RegisterPaintSubmodeTabs()
```

<a id="sym-267342"></a>

## FMeshTerrainDetailsSections::RegisterSculptSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 39 · function

```
void FMeshTerrainDetailsSections::RegisterSculptSubmodeTabs()
```

AST · строки 39–126

```
42 Объявляет — TMap<FName, FName> SculptToolBrushTab;
43 Вызывает SculptToolBrushTab.Add("Stroke", "Brush")
44 Вызывает SculptToolBrushTab.Add("Brush", "Brush")
45 Вызывает AllSectionMappings.Add(FName("SculptBrushProperties"), SculptToolBrushTab)
47 Объявляет — TMap<FName, FName> SculptToolSculptBrushTab;
48 Вызывает SculptToolSculptBrushTab.Add("SculptBrush", "Brush")
49 Вызывает AllSectionMappings.Add(FName("StandardSculptBrushOpProps"), SculptToolSculptBrushTab)
51 Объявляет — TMap<FName, FName> SculptToolMoveBrushTab;
52 Вызывает SculptToolMoveBrushTab.Add("MoveBrush", "Brush")
53 Вызывает AllSectionMappings.Add(FName("MoveBrushOpProps"), SculptToolMoveBrushTab)
55 Объявляет — TMap<FName, FName> SculptToolSmoothBrushTab;
56 Вызывает SculptToolSmoothBrushTab.Add("SmoothBrush", "Brush")
57 Вызывает AllSectionMappings.Add(FName("SmoothBrushOpProps"), SculptToolSmoothBrushTab)
59 Объявляет — TMap<FName, FName> SculptToolPinchBrushTab;
60 Вызывает SculptToolPinchBrushTab.Add("PinchBrush", "Brush")
61 Вызывает AllSectionMappings.Add(FName("PinchBrushOpProps"), SculptToolPinchBrushTab)
63 Объявляет — TMap<FName, FName> SculptToolFlattenBrushTab;
64 Вызывает SculptToolFlattenBrushTab.Add("FlattenBrush", "Brush")
65 Вызывает AllSectionMappings.Add(FName("FlattenBrushOpProps"), SculptToolFlattenBrushTab)
67 Объявляет — TMap<FName, FName> SculptToolEraseSculptLayerBrushTab;
68 Вызывает SculptToolEraseSculptLayerBrushTab.Add("EraseSculptLayerBrush", "Brush")
69 Вызывает AllSectionMappings.Add(FName("EraseSculptLayerBrushOpProps"), SculptToolEraseSculptLayerBrushTab)
71 Объявляет — TMap<FName, FName> SculptToolBrushOpBrushTab;
72 Вызывает SculptToolBrushOpBrushTab.Add("BrushOp", "Brush")
73 Вызывает AllSectionMappings.Add(FName("MeshSculptBrushOpProps"), SculptToolBrushOpBrushTab)
75 Объявляет — TMap<FName, FName> SculptToolSculptingBrushTab;
76 Вызывает SculptToolSculptingBrushTab.Add("Sculpting", "Brush")
77 Вызывает AllSectionMappings.Add(FName("VertexBrushSculptProperties"), SculptToolSculptingBrushTab)
79 Объявляет — TMap<FName, FName> SculptToolAlphaBrushTab;
80 Вызывает SculptToolAlphaBrushTab.Add("Alpha", "Brush")
81 Вызывает AllSectionMappings.Add(FName("VertexBrushAlphaProperties"), SculptToolAlphaBrushTab)
83 Объявляет — TMap<FName, FName> SculptToolSecondarySmoothBrushTab;
84 Вызывает SculptToolSecondarySmoothBrushTab.Add("ShiftSmoothBrush", "Brush")
85 Вызывает AllSectionMappings.Add(FName("SecondarySmoothBrushOpProps"), SculptToolSecondarySmoothBrushTab)
87 Объявляет — TMap<FName, FName> SculptToolRenderingTab;
88 Вызывает SculptToolRenderingTab.Add("Rendering", "Rendering")
89 Вызывает AllSectionMappings.Add(FName("MeshEditingViewProperties"), SculptToolRenderingTab)
91 Объявляет — TMap<FName, FName> SculptToolMeshLayersTab;
92 Вызывает SculptToolMeshLayersTab.Add("MeshLayers", "Sculpting")
93 Вызывает AllSectionMappings.Add(FName("MeshSculptLayerProperties"), SculptToolMeshLayersTab)
95 Объявляет — TMap<FName, FName> SculptToolSymmetry;
96 Вызывает SculptToolSymmetry.Add("Symmetry", "Brush")
97 Вызывает AllSectionMappings.Add(FName("MeshSymmetryProperties"), SculptToolSymmetry)
101 Объявляет — TMap<FName, FName> HSculptToolHeightSculptBrushTab;
102 Вызывает HSculptToolHeightSculptBrushTab.Add("HeightSculptOptions", "Brush")
103 Вызывает AllSectionMappings.Add(FName("HeightSculptToolProperties"), HSculptToolHeightSculptBrushTab)
105 Объявляет — TMap<FName, FName> HSculptToolHeightFlattenBrushTab;
106 Вызывает HSculptToolHeightFlattenBrushTab.Add("HeightBrush", "Brush")
107 Вызывает AllSectionMappings.Add(FName("MeshHeightSculptFlattenBrushOpProps"), HSculptToolHeightFlattenBrushTab)
109 Объявляет — TMap<FName, FName> HSculptToolHeightEraseBrushTab;
110 Вызывает HSculptToolHeightEraseBrushTab.Add("HeightBrush", "Brush")
111 Вызывает AllSectionMappings.Add(FName("MeshHeightSculptEraseBrushOpProps"), HSculptToolHeightEraseBrushTab)
113 Объявляет — TMap<FName, FName> HSculptToolSlopeErodeBrushTab;
114 Вызывает HSculptToolSlopeErodeBrushTab.Add("HeightBrush", "Brush")
115 Вызывает AllSectionMappings.Add(FName("MeshHeightSculptSlopeErodeBrushOpProps"), HSculptToolSlopeErodeBrushTab)
117 Объявляет — TMap<FName, FName> HSculptToolHeightBrushTab;
118 Вызывает HSculptToolHeightBrushTab.Add("HeightBrush", "Brush")
119 Вызывает AllSectionMappings.Add(FName("MeshHeightSculptBrushOpProps"), HSculptToolHeightBrushTab)
121 Объявляет — TMap<FName, FName> HSculptToolTargetPlaneBrushTab;
122 Вызывает HSculptToolTargetPlaneBrushTab.Add("TargetPlane", "Brush")
123 Вызывает AllSectionMappings.Add(FName("WorkPlaneProperties"), HSculptToolTargetPlaneBrushTab)
124 Вызывает AllSectionMappings.Add(FName("HeightSculptWorkPlaneProperties"), HSculptToolTargetPlaneBrushTab)
```

<a id="sym-267343"></a>

## FMeshTerrainDetailsSections::RegisterShapeSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 128 · function

```
void FMeshTerrainDetailsSections::RegisterShapeSubmodeTabs()
```

AST · строки 128–186

```
131 Объявляет — TMap<FName, FName> BoxToolOutputShapeTab;
132 Вызывает BoxToolOutputShapeTab.Add("OutputType", "Shape")
133 Вызывает AllSectionMappings.Add(FName("CreateMeshObjectTypeProperties"), BoxToolOutputShapeTab)
135 Объявляет — TMap<FName, FName> ShapeToolShapeTab;
136 Вызывает ShapeToolShapeTab.Add("Shape", "Shape")
137 Вызывает ShapeToolShapeTab.Add("Positioning", "Position")
138 Вызывает AllSectionMappings.Add(FName("ShapeSettings"), ShapeToolShapeTab)
140 Объявляет — TMap<FName, FName> BoxToolShapeTab;
141 Вызывает BoxToolShapeTab.Add("Shape", "Shape")
142 Вызывает AllSectionMappings.Add(FName("ProceduralBoxToolProperties"), BoxToolShapeTab)
144 Объявляет — TMap<FName, FName> RectangleToolShapeTab;
145 Вызывает RectangleToolShapeTab.Add("Shape", "Shape")
146 Вызывает AllSectionMappings.Add(FName("ProceduralRectangleToolProperties"), RectangleToolShapeTab)
148 Объявляет — TMap<FName, FName> DiscToolShapeTab;
149 Вызывает DiscToolShapeTab.Add("Shape", "Shape")
150 Вызывает AllSectionMappings.Add(FName("ProceduralDiscToolProperties"), DiscToolShapeTab)
152 Объявляет — TMap<FName, FName> TorusToolShapeTab;
153 Вызывает TorusToolShapeTab.Add("Shape", "Shape")
154 Вызывает AllSectionMappings.Add(FName("ProceduralTorusToolProperties"), TorusToolShapeTab)
156 Объявляет — TMap<FName, FName> CylinderToolShapeTab;
157 Вызывает CylinderToolShapeTab.Add("Shape", "Shape")
158 Вызывает AllSectionMappings.Add(FName("ProceduralCylinderToolProperties"), CylinderToolShapeTab)
160 Объявляет — TMap<FName, FName> ConeToolShapeTab;
161 Вызывает ConeToolShapeTab.Add("Shape", "Shape")
162 Вызывает AllSectionMappings.Add(FName("ProceduralConeToolProperties"), ConeToolShapeTab)
164 Объявляет — TMap<FName, FName> ArrowToolShapeTab;
165 Вызывает ArrowToolShapeTab.Add("Shape", "Shape")
166 Вызывает AllSectionMappings.Add(FName("ProceduralArrowToolProperties"), ArrowToolShapeTab)
168 Объявляет — TMap<FName, FName> SphereToolShapeTab;
169 Вызывает SphereToolShapeTab.Add("Shape", "Shape")
170 Вызывает AllSectionMappings.Add(FName("ProceduralSphereToolProperties"), SphereToolShapeTab)
172 Объявляет — TMap<FName, FName> CapsuleToolShapeTab;
173 Вызывает CapsuleToolShapeTab.Add("Shape", "Shape")
174 Вызывает AllSectionMappings.Add(FName("ProceduralCapsuleToolProperties"), CapsuleToolShapeTab)
176 Объявляет — TMap<FName, FName> StairsToolShapeTab;
177 Вызывает StairsToolShapeTab.Add("Shape", "Shape")
178 Вызывает AllSectionMappings.Add(FName("ProceduralStairsToolProperties"), StairsToolShapeTab)
182 Объявляет — TMap<FName, FName> AddPrimitiveToolMaterialTab;
183 Вызывает AddPrimitiveToolMaterialTab.Add("Material", "Materials")
184 Вызывает AllSectionMappings.Add(FName("NewMeshMaterialProperties"), AddPrimitiveToolMaterialTab)
```

<a id="sym-267344"></a>

## FMeshTerrainDetailsSections::RegisterEditSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 188 · function

```
void FMeshTerrainDetailsSections::RegisterEditSubmodeTabs()
```

AST · строки 188–320

```
191 Объявляет — TMap<FName, FName> ConvertToolSplit;
192 Вызывает ConvertToolSplit.Add("Split", "GeneralOptions")
193 Вызывает AllSectionMappings.Add(FName("SplitProperties"), ConvertToolSplit)
195 Объявляет — TMap<FName, FName> ConvertToolAdd;
196 Вызывает ConvertToolAdd.Add("Add", "GeneralOptions")
197 Вызывает AllSectionMappings.Add(FName("CreateProperties"), ConvertToolAdd)
201 Объявляет — TMap<FName, FName> ExpandToolTabs;
202 Вызывает ExpandToolTabs.Add("Settings", "GeneralOptions")
203 Вызывает ExpandToolTabs.Add("Mirror", "GeneralOptions")
204 Вызывает ExpandToolTabs.Add("Visualization", "GeneralOptions")
205 Вызывает ExpandToolTabs.Add("Extrude", "Extrude")
206 Вызывает AllSectionMappings.Add(FName("ExpandToolProperties"), ExpandToolTabs)
210 Объявляет — TMap<FName, FName> SplitToolBrushTab;
211 Вызывает SplitToolBrushTab.Add("Brush", "Brush")
212 Вызывает AllSectionMappings.Add(FName("Brush"), SplitToolBrushTab)
214 Объявляет — TMap<FName, FName> SplitToolVisualizationTab;
215 Вызывает SplitToolVisualizationTab.Add("MeshElementVisualization", "Visualization")
216 Вызывает AllSectionMappings.Add(FName("MeshElementsVisualizerProperties"), SplitToolVisualizationTab)
220 Объявляет — TMap<FName, FName> StitchToolActions;
221 Вызывает StitchToolActions.Add("None", "GeneralOptions")
222 Вызывает AllSectionMappings.Add(FName("StitchToolActions"), StitchToolActions)
226 Объявляет — TMap<FName, FName> MergeToolTab;
227 Вызывает MergeToolTab.Add("Merge", "GeneralOptions")
228 Вызывает AllSectionMappings.Add(FName("MergeToolProperties"), MergeToolTab)
232 Объявляет — TMap<FName, FName> ResectionToolTab;
233 Вызывает ResectionToolTab.Add("Merge", "GeneralOptions")
234 Вызывает ResectionToolTab.Add("Sections", "GeneralOptions")
235 Вызывает AllSectionMappings.Add(FName("MeshPartitionResectionToolProperties"), ResectionToolTab)
239 Объявляет — TMap<FName, FName> DuplicateToolOutputObj;
240 Вызывает DuplicateToolOutputObj.Add("OutputObject", "GeneralOptions")
241 Вызывает AllSectionMappings.Add(FName("CombineMeshesToolProperties"), DuplicateToolOutputObj)
243 Объявляет — TMap<FName, FName> DuplicateToolOutputType;
244 Вызывает DuplicateToolOutputType.Add("OutputType", "GeneralOptions")
245 Вызывает AllSectionMappings.Add(FName("CreateMeshObjectTypeProperties"), DuplicateToolOutputType)
247 Объявляет — TMap<FName, FName> DuplicateToolOnToolAccept;
248 Вызывает DuplicateToolOnToolAccept.Add("OnToolAccept", "GeneralOptions")
249 Вызывает AllSectionMappings.Add(FName("OnAcceptHandleSourcesProperties"), DuplicateToolOnToolAccept)
251 Объявляет — TMap<FName, FName> DuplicateToolOnToolAcceptSingle;
252 Вызывает DuplicateToolOnToolAcceptSingle.Add("OnToolAccept", "GeneralOptions")
253 Вызывает AllSectionMappings.Add(FName("OnAcceptHandleSourcesPropertiesSingle"), DuplicateToolOnToolAcceptSingle)
256 Объявляет — TMap<FName, FName> EditPivotToolSnappingTab;
257 Вызывает EditPivotToolSnappingTab.Add("Options", "Snapping")
258 Вызывает EditPivotToolSnappingTab.Add("SnapDragging", "Snapping")
259 Вызывает AllSectionMappings.Add(FName("EditPivotToolProperties"), EditPivotToolSnappingTab)
261 Объявляет — TMap<FName, FName> EditPivotToolBoxPosnTab;
262 Вызывает EditPivotToolBoxPosnTab.Add("BoxPositions", "Position")
263 Вызывает AllSectionMappings.Add(FName("EditPivotToolActionPropertySet"), EditPivotToolBoxPosnTab)
266 Объявляет — TMap<FName, FName> BakeTransformToolTab;
267 Вызывает BakeTransformToolTab.Add("Options", "GeneralOptions")
268 Вызывает AllSectionMappings.Add(FName("BakeTransformToolProperties"), BakeTransformToolTab)
271 Объявляет — TMap<FName, FName> EditAttribToolNormalsTab;
272 Вызывает EditAttribToolNormalsTab.Add("None", "Normals")
273 Вызывает AllSectionMappings.Add(FName("AttributeEditorNormalsActions"), EditAttribToolNormalsTab)
275 Объявляет — TMap<FName, FName> EditAttribToolUVsTab;
276 Вызывает EditAttribToolUVsTab.Add("UVs", "UVs")
277 Вызывает AllSectionMappings.Add(FName("AttributeEditorUVActions"), EditAttribToolUVsTab)
279 Объявляет — TMap<FName, FName> EditAttribToolLightmapUVsTab;
280 Вызывает EditAttribToolLightmapUVsTab.Add("LightmapUVs", "UVs")
281 Вызывает AllSectionMappings.Add(FName("AttributeEditorLightmapUVActions"), EditAttribToolLightmapUVsTab)
283 Объявляет — TMap<FName, FName> EditAttribToolNewAttributesTab;
284 Вызывает EditAttribToolNewAttributesTab.Add("NewAttribute", "Attributes")
285 Вызывает AllSectionMappings.Add(FName("AttributeEditorNewAttributeActions"), EditAttribToolNewAttributesTab)
287 Объявляет — TMap<FName, FName> EditAttribToolModifyAttributesTab;
288 Вызывает EditAttribToolModifyAttributesTab.Add("ModifyAttribute", "Attributes")
289 Вызывает AllSectionMappings.Add(FName("AttributeEditorModifyAttributeActions"), EditAttribToolModifyAttributesTab)
291 Объявляет — TMap<FName, FName> EditAttribToolCopyAttributesTab;
292 Вызывает EditAttribToolCopyAttributesTab.Add("CopyAttribute", "Attributes")
293 Вызывает AllSectionMappings.Add(FName("AttributeEditorCopyAttributeActions"), EditAttribToolCopyAttributesTab)
295 Объявляет — TMap<FName, FName> EditAttribToolAttribInspectorTab;
296 Вызывает EditAttribToolAttribInspectorTab.Add("AttributesInspector", "AttributeInspector")
297 Вызывает AllSectionMappings.Add(FName("AttributeEditorAttribProperties"), EditAttribToolAttribInspectorTab)
300 Объявляет — TMap<FName, FName> InspectToolOptionsTab;
301 Вызывает InspectToolOptionsTab.Add("Options", "GeneralOptions")
302 Вызывает AllSectionMappings.Add(FName("MeshInspectorProperties"), InspectToolOptionsTab)
304 Объявляет — TMap<FName, FName> InspectToolPolyGroupLayer;
305 Вызывает InspectToolPolyGroupLayer.Add("PolyGroup Layer", "Polygroups")
306 Вызывает AllSectionMappings.Add(FName("PolygroupLayersProperties"), InspectToolPolyGroupLayer)
308 Объявляет — TMap<FName, FName> InspectToolPolyGroupPrevMaterial;
309 Вызывает InspectToolPolyGroupPrevMaterial.Add("PreviewMaterial", "Polygroups")
310 Вызывает AllSectionMappings.Add(FName("MeshInspectorMaterialProperties"), InspectToolPolyGroupPrevMaterial)
312 Объявляет — TMap<FName, FName> InspectToolStatistics;
313 Вызывает InspectToolStatistics.Add("MeshStatistics", "Inspect")
314 Вызывает AllSectionMappings.Add(FName("MeshStatisticsProperties"), InspectToolStatistics)
316 Объявляет — TMap<FName, FName> InspectToolAnalysis;
317 Вызывает InspectToolAnalysis.Add("MeshAnalysis", "Inspect")
318 Вызывает AllSectionMappings.Add(FName("MeshAnalysisProperties"), InspectToolAnalysis)
```

<a id="sym-267345"></a>

## FMeshTerrainDetailsSections::RegisterCreateSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 322 · function

```
void FMeshTerrainDetailsSections::RegisterCreateSubmodeTabs()
```

AST · строки 322–379

```
325 Объявляет — TMap<FName, FName> MMRectangleToolMesh;
326 Вызывает MMRectangleToolMesh.Add("Mesh", "Shape")
327 Вызывает MMRectangleToolMesh.Add("Sections", "Shape")
328 Вызывает AllSectionMappings.Add(FName("CreateRectangleToolProperties"), MMRectangleToolMesh)
330 Объявляет — TMap<FName, FName> MMRectangleToolPlacement;
331 Вызывает MMRectangleToolPlacement.Add("Positioning", "Position")
332 Вызывает MMRectangleToolPlacement.Add("Snapping", "Position")
333 Вызывает AllSectionMappings.Add(FName("PlacementProperties"), MMRectangleToolPlacement)
335 Объявляет — TMap<FName, FName> MMCreateProps;
336 Вызывает MMCreateProps.Add("Add", "Shape")
337 Вызывает AllSectionMappings.Add(FName("CreateProperties"), MMCreateProps)
340 Объявляет — TMap<FName, FName> ImportHeightmapTool;
341 Вызывает ImportHeightmapTool.Add("Heightmap", "Import")
342 Вызывает ImportHeightmapTool.Add("Mesh", "Import")
343 Вызывает ImportHeightmapTool.Add("Sections", "Import")
344 Вызывает ImportHeightmapTool.Add("LocationVolumes", "Import")
345 Вызывает AllSectionMappings.Add(FName("HeightmapImportPropertySet"), ImportHeightmapTool)
348 Объявляет — TMap<FName, FName> PatternToolGeneralTab;
349 Вызывает PatternToolGeneralTab.Add("General", "GeneralOptions")
350 Вызывает PatternToolGeneralTab.Add("Shape", "Pattern")
351 Вызывает AllSectionMappings.Add(FName("PatternToolSettings"), PatternToolGeneralTab)
353 Объявляет — TMap<FName, FName> PatternToolLinear;
354 Вызывает PatternToolLinear.Add("LinearPattern", "Pattern")
355 Вызывает AllSectionMappings.Add(FName("PatternTool_LinearSettings"), PatternToolLinear)
357 Объявляет — TMap<FName, FName> PatternToolRotation;
358 Вызывает PatternToolRotation.Add("Rotation", "Position")
359 Вызывает AllSectionMappings.Add(FName("PatternTool_RotationSettings"), PatternToolRotation)
361 Объявляет — TMap<FName, FName> PatternToolTranslation;
362 Вызывает PatternToolTranslation.Add("Translation", "Position")
363 Вызывает AllSectionMappings.Add(FName("PatternTool_TranslationSettings"), PatternToolTranslation)
365 Объявляет — TMap<FName, FName> PatternToolScale;
366 Вызывает PatternToolScale.Add("Scale", "Position")
367 Вызывает AllSectionMappings.Add(FName("PatternTool_ScaleSettings"), PatternToolScale)
369 Объявляет — TMap<FName, FName> PatternToolOutput;
370 Вызывает PatternToolOutput.Add("Output", "Output")
371 Вызывает AllSectionMappings.Add(FName("PatternTool_OutputSettings"), PatternToolOutput)
374 Объявляет — TMap<FName, FName> DrawSplineTool;
375 Вызывает DrawSplineTool.Add("Spline", "Spline")
376 Вызывает DrawSplineTool.Add("RaycastTargets", "Raycast")
377 Вызывает AllSectionMappings.Add(FName("DrawSplineToolProperties"), DrawSplineTool)
```

<a id="sym-267346"></a>

## FMeshTerrainDetailsSections::RegisterPaintSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSection.cpp, строка 381 · function

```
void FMeshTerrainDetailsSections::RegisterPaintSubmodeTabs()
```

AST · строки 381–432

```
384 Объявляет — TMap<FName, FName> GroupPaintToolFilterProps;
385 Вызывает GroupPaintToolFilterProps.Add("ActionType", "Polygroups")
386 Вызывает GroupPaintToolFilterProps.Add("Filters", "Filters")
387 Вызывает GroupPaintToolFilterProps.Add("Visualization", "Filters")
388 Вызывает AllSectionMappings.Add(FName("GroupPaintBrushFilterProperties"), GroupPaintToolFilterProps)
390 Объявляет — TMap<FName, FName> GroupPaintToolOperations;
391 Вызывает GroupPaintToolOperations.Add("None", "Operations")
392 Вызывает AllSectionMappings.Add(FName("MeshGroupPaintToolFreezeActions"), GroupPaintToolOperations)
395 Объявляет — TMap<FName, FName> VertexColorsToolBrushTab;
396 Вызывает VertexColorsToolBrushTab.Add("Settings", "Brush")
397 Вызывает AllSectionMappings.Add(FName("VertexPaintBasicProperties"), VertexColorsToolBrushTab)
399 Объявляет — TMap<FName, FName> VertexColorsToolFiltersTab;
400 Вызывает VertexColorsToolFiltersTab.Add("Filters", "Filters")
401 Вызывает VertexColorsToolFiltersTab.Add("Visualization", "Filters")
402 Вызывает AllSectionMappings.Add(FName("VertexPaintBrushFilterProperties"), VertexColorsToolFiltersTab)
404 Объявляет — TMap<FName, FName> VertexColorsQuickActions;
405 Вызывает VertexColorsQuickActions.Add("None", "Operations")
406 Вызывает AllSectionMappings.Add(FName("MeshVertexPaintToolQuickActions"), VertexColorsQuickActions)
408 Объявляет — TMap<FName, FName> VertexColorsUtilityOperations;
409 Вызывает VertexColorsUtilityOperations.Add("None", "Operations")
410 Вызывает AllSectionMappings.Add(FName("MeshVertexPaintToolUtilityActions"), VertexColorsUtilityOperations)
413 Объявляет — TMap<FName, FName> PaintMapsToolAttributeOps;
414 Вызывает PaintMapsToolAttributeOps.Add("Attribute", "GeneralOptions")
415 Вызывает AllSectionMappings.Add(FName("MeshAttributePaintBrushOperationProperties"), PaintMapsToolAttributeOps)
417 Объявляет — TMap<FName, FName> PaintMapsToolMeshAttributes;
418 Вызывает PaintMapsToolMeshAttributes.Add("Attribute", "GeneralOptions")
419 Вызывает AllSectionMappings.Add(FName("MeshAttributePaintToolProperties"), PaintMapsToolMeshAttributes)
421 Объявляет — TMap<FName, FName> PaintMapsToolMMAttributes;
422 Вызывает PaintMapsToolMMAttributes.Add("None", "Brush")
423 Вызывает PaintMapsToolMMAttributes.Add("Mega Mesh Channels", "Operations")
424 Вызывает PaintMapsToolMMAttributes.Add("Name", "Operations")
425 Вызывает PaintMapsToolMMAttributes.Add("WeightChannelName", "Operations")
426 Вызывает AllSectionMappings.Add(FName("AttributePaintToolAddChannelProperties"), PaintMapsToolMMAttributes)
428 Объявляет — TMap<FName, FName> PaintMapsToolVisualization;
429 Вызывает PaintMapsToolVisualization.Add("Rendering", "Rendering")
430 Вызывает AllSectionMappings.Add(FName("MeshAttributePaintToolVisualizationProperties"), PaintMapsToolVisualization)
```

<a id="sym-267347"></a>

## FMeshTerrainDetailsSections::Get

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 10 · prototype

```
FMeshTerrainDetailsSections * FMeshTerrainDetailsSections::Get()
```

[Разбор связанной реализации](symbols-0268.md#sym-267338)

<a id="sym-267348"></a>

## FMeshTerrainDetailsSections::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 11 · prototype

```
void FMeshTerrainDetailsSections::Initialize()
```

[Разбор связанной реализации](symbols-0268.md#sym-267339)

<a id="sym-267349"></a>

## FMeshTerrainDetailsSections::GetSectionMappings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 13 · prototype

```
TMap<FName,FName> FMeshTerrainDetailsSections::GetSectionMappings(const FName & SectionName)
```

[Разбор связанной реализации](symbols-0268.md#sym-267340)

<a id="sym-267350"></a>

## FMeshTerrainDetailsSections::FMeshTerrainDetailsSections

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 15 · prototype

```
FMeshTerrainDetailsSections::FMeshTerrainDetailsSections()
```

[Разбор связанной реализации](symbols-0268.md#sym-267341)

<a id="sym-267351"></a>

## FMeshTerrainDetailsSections::~FMeshTerrainDetailsSections

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 16 · function

```
FMeshTerrainDetailsSections::~FMeshTerrainDetailsSections()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-267352"></a>

## FMeshTerrainDetailsSections::RegisterSculptSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 18 · prototype

```
void FMeshTerrainDetailsSections::RegisterSculptSubmodeTabs()
```

[Разбор связанной реализации](symbols-0268.md#sym-267342)

<a id="sym-267353"></a>

## FMeshTerrainDetailsSections::RegisterShapeSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 19 · prototype

```
void FMeshTerrainDetailsSections::RegisterShapeSubmodeTabs()
```

[Разбор связанной реализации](symbols-0268.md#sym-267343)

<a id="sym-267354"></a>

## FMeshTerrainDetailsSections::RegisterEditSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 20 · prototype

```
void FMeshTerrainDetailsSections::RegisterEditSubmodeTabs()
```

[Разбор связанной реализации](symbols-0268.md#sym-267344)

<a id="sym-267355"></a>

## FMeshTerrainDetailsSections::RegisterCreateSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 21 · prototype

```
void FMeshTerrainDetailsSections::RegisterCreateSubmodeTabs()
```

[Разбор связанной реализации](symbols-0268.md#sym-267345)

<a id="sym-267356"></a>

## FMeshTerrainDetailsSections::RegisterPaintSubmodeTabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainDetailsSections.h, строка 22 · prototype

```
void FMeshTerrainDetailsSections::RegisterPaintSubmodeTabs()
```

[Разбор связанной реализации](symbols-0268.md#sym-267346)

<a id="sym-267357"></a>

## UE::MeshTerrain::MeshTerrainModeLocals::GetToolName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 209 · function

```
FString UE::MeshTerrain::MeshTerrainModeLocals::GetToolName(const UInteractiveTool & Tool)
```

AST · строки 209–213

```
211 Объявляет — const FString* ToolName = FTextInspector::GetSourceString(Tool.GetToolInfo().ToolDisplayName);
212 Возвращает ToolName ? *ToolName : FString(TEXT("<Invalid ToolName>"))
```

<a id="sym-267358"></a>

## UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 222 · function

```
UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode()
```

AST · строки 222–230

```
224 Записывает в Info значение FEditorModeInfo( EM_MeshTerrainEditorModeId, LOCTEXT("MeshTerrainModeName", "Mesh Terrain"), FSlateIcon("MeshTerrainModeStyle", "LevelEditor.MeshTerrainMode", "LevelEditor.MeshTerrainMode.Small"), true, 5020)
```

<a id="sym-267359"></a>

## UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 232 · function

```
UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode(FVTableHelper & Helper)
```

AST · строки 232–235

```
233 Инициализирует — : UBaseLegacyWidgetEdMode(Helper)
234 Пустое тело функции.
```

<a id="sym-267360"></a>

## UE::MeshTerrain::UMeshTerrainMode::~UMeshTerrainMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 237 · function

```
UE::MeshTerrain::UMeshTerrainMode::~UMeshTerrainMode()
```

AST · строки 237–239

```
238 Пустое тело функции.
```

<a id="sym-267361"></a>

## UE::MeshTerrain::UMeshTerrainMode::ProcessEditDelete

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 241 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::ProcessEditDelete()
```

AST · строки 241–266

```
243 Если (GetSelectionManager() && GetSelectionManager()->HasSelection())
245   Если ( UDeleteGeometrySelectionCommand* DeleteCommand = Cast<UDeleteGeometrySelectionCommand>(ModelingModeCommands[0]) )
247     Вызывает GetSelectionManager()->ExecuteSelectionCommand(DeleteCommand)
248     Возвращает true
252 Если (UEdMode::ProcessEditDelete())
254   Возвращает true
258 Если ( GetToolManager()->HasAnyActiveTool() && GetToolManager()->GetActiveTool(EToolSide::Mouse)->HasAccept() )
260   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("CannotDeleteWarning", "Cannot delete objects while this Tool is active"), EToolMessageLevel::UserWarning)
262   Возвращает true
265 Возвращает false
```

<a id="sym-267362"></a>

## UE::MeshTerrain::UMeshTerrainMode::ProcessEditCut

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 269 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::ProcessEditCut()
```

AST · строки 269–280

```
272 Если (GetToolManager()->HasAnyActiveTool() && GetToolManager()->GetActiveTool(EToolSide::Mouse)->HasAccept())
274   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("CannotCutWarning", "Cannot cut objects while this Tool is active"), EToolMessageLevel::UserWarning)
276   Возвращает true
279 Возвращает false
```

<a id="sym-267363"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetActionEditDuplicate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 283 · function

```
EEditAction::Type UE::MeshTerrain::UMeshTerrainMode::GetActionEditDuplicate()
```

AST · строки 283–304

```
286 Если (!GetToolManager()->HasAnyActiveTool() || ActiveToolTargetActors.IsEmpty())
288   Возвращает EEditAction::Skip
291 Если (USelection* const SelectedActors = GEditor->GetSelectedActors())
293   Объявляет — TArray<AActor*> Selected;
294   Вызывает SelectedActors->GetSelectedObjects<AActor>(Selected)
295   Перебор — for (AActor* const Actor : Selected)
297     Если (ActiveToolTargetActors.Contains(Actor))
299       Возвращает EEditAction::Halt
303 Возвращает EEditAction::Skip
```

<a id="sym-267364"></a>

## UE::MeshTerrain::UMeshTerrainMode::ActorSelectionChangeNotify

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 307 · function

```
void UE::MeshTerrain::UMeshTerrainMode::ActorSelectionChangeNotify()
```

AST · строки 307–311

```
308 Пустое тело функции.
```

<a id="sym-267365"></a>

## UE::MeshTerrain::UMeshTerrainMode::CanAutoSave

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 314 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::CanAutoSave() const
```

AST · строки 314–318

```
317 Возвращает GetToolManager()->HasAnyActiveTool() == false
```

<a id="sym-267366"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShouldDrawWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 320 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::ShouldDrawWidget() const
```

AST · строки 320–377

```
323 Если (GetInteractiveToolsContext() != nullptr && GetToolManager()->HasAnyActiveTool())
325   Объявляет — IInteractiveToolEditorGizmoAPI* GizmoAPI = Cast<IInteractiveToolEditorGizmoAPI>(GetToolManager()->GetActiveTool(EToolSide::Left));
326   Если (!GizmoAPI || !GizmoAPI->GetAllowStandardEditorGizmos())
328     Возвращает false
334   Если (GEditor)
336     Объявляет — TArray<UE::MeshPartition::UModifierComponent*> SelectedModifiers;
337     Вызывает GEditor->GetSelectedComponents()->GetSelectedObjects<UE::MeshPartition::UModifierComponent>(SelectedModifiers)
338     Если (SelectedModifiers.Num() > 0)
340       Возвращает false
343     Объявляет — TArray<UE::MeshPartition::AModifierActor*> SelectedModifierActors;
344     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<UE::MeshPartition::AModifierActor>(SelectedModifierActors)
345     Если (SelectedModifierActors.Num() > 0)
347       Возвращает false
350     Объявляет — TArray<UE::MeshPartition::AMeshPartition*> SelectedPartitionActors;
351     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<UE::MeshPartition::AMeshPartition>(SelectedPartitionActors)
352     Если (SelectedPartitionActors.Num() > 0)
354       Возвращает false
358     Объявляет — TArray<AActor*> SelectedActors;
359     Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
360     Перебор — for (const AActor* const SelectedActor : SelectedActors)
362       Если (SelectedActor && SelectedActor->FindComponentByClass<UE::MeshPartition::UModifierComponent>())
364         Возвращает false
371 Если (GetSelectionManager() && (GetSelectionManager()->HasSelection() && GetSelectionManager()->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None))
373   Возвращает false
376 Возвращает UBaseLegacyWidgetEdMode::ShouldDrawWidget()
```

<a id="sym-267367"></a>

## UE::MeshTerrain::UMeshTerrainMode::HandleClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 379 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::HandleClick(FEditorViewportClient * ViewportClient,HHitProxy * HitProxy,const FViewportClick & InClick)
```

AST · строки 379–525

```
381 Если (InClick.GetKey() == EKeys::RightMouseButton)
386   Если (!ViewportClient || !ViewportClient->Viewport)
388     Возвращает false
391   Объявляет — const UWorld* World = ViewportClient->GetWorld();
392   Если (!World)
394     Возвращает false
397   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) );
403   Объявляет — const FSceneView* SceneView = ViewportClient->CalcSceneView(&ViewFamily);
404   Если (!SceneView)
406     Возвращает false
409   Объявляет — const FVector2D ScreenPos(InClick.GetClickPos().X, InClick.GetClickPos().Y);
410   Объявляет — FVector RayOrigin, RayDirection;
411   Вызывает SceneView->DeprojectFVector2D(ScreenPos, RayOrigin, RayDirection)
413   Объявляет — constexpr float TraceDistance = 10000.0f;
414   Объявляет — const FVector TraceStart = RayOrigin;
415   Объявляет — const FVector TraceEnd = TraceStart + (RayDirection * TraceDistance);
417   Объявляет — FHitResult HitResult;
418   Вызывает World->LineTraceSingleByChannel(HitResult, TraceStart, TraceEnd, ECC_Visibility)
421   Если (FMeshTerrainModeToolkit* ModelingToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get()))
423     Объявляет — bool bClickHandled = false;
426     Объявляет — auto BuildMenuWrapper = [ModelingToolkit, &bClickHandled](const TFunctionRef<bool(FMenuBuilder&)>& BuildMenuFunc) { if (bClickHandled) { return; } FMenuBuilder MenuBuilder(true, ModelingToolkit->GetToolkitCommands()); if (BuildMenuFunc(MenuBuilder)) { FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetActiveTopLevelWindow().ToSharedRef(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::None) ); bClickHandled = true; } };
459     Объявляет — auto BuildMenu = [&HitResult, ModelingToolkit](FMenuBuilder& InBuilder) { FClickContext ClickContext; ClickContext.HitResult = &HitResult; ClickContext.Builder = &InBuilder; return ModelingToolkit->HandleClick(ClickContext); };
468     Вызывает BuildMenuWrapper(BuildMenu)
472     Если (SelectionManager && SelectionManager->HasActiveTargets())
474       Объявляет — auto BuildMenu = [this, TraceStart, RayDirection](FMenuBuilder& InBuilder) { const FRay3d WorldRay(TraceStart, RayDirection); FInputRayHit OutResult; // Note: This hit test is not against anything in the world, just against the current selection targets. if (SelectionManager->RayHitTest(WorldRay, OutResult)) { // todo: this should probably be refactored into some shared function which populates a menu with MES options InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_NoSelection); InBuilder.AddSeparator(); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshVertices); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshEdges); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshTriangles); InBuilder.AddSeparator(); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupCorners); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupEdges); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupFaces); return true; } return false; };
499       Вызывает BuildMenuWrapper(BuildMenu)
503     Если (SelectionManager && SelectionManager->HasSelection())
505       Объявляет — auto BuildMenu = [](FMenuBuilder& InBuilder) { InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Extrude); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Offset); InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().BeginPolyModelTool_Bevel); return true; };
514       Вызывает BuildMenuWrapper(BuildMenu)
517     Если (bClickHandled)
519       Возвращает true
524 Возвращает UBaseLegacyWidgetEdMode::HandleClick(ViewportClient, HitProxy, InClick)
```

<a id="sym-267368"></a>

## UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 427 · function

```
UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10102(const TFunctionRef<bool(FMenuBuilder&)>& BuildMenuFunc)
```

Лямбда AST · строки 427–447

```
426 Захват лямбды — [ModelingToolkit, &bClickHandled]
428 Если (bClickHandled)
430   Завершает вызов без значения
433 Объявляет — FMenuBuilder MenuBuilder(true, ModelingToolkit->GetToolkitCommands());
435 Если (BuildMenuFunc(MenuBuilder))
437   Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetActiveTopLevelWindow().ToSharedRef(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::None) )
445   Записывает в bClickHandled значение true
```

<a id="sym-267369"></a>

## UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 460 · function

```
UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10202(FMenuBuilder& InBuilder)
```

Лямбда AST · строки 460–466

```
459 Захват лямбды — [&HitResult, ModelingToolkit]
461 Объявляет — FClickContext ClickContext;
462 Записывает в ClickContext.HitResult значение &HitResult
463 Записывает в ClickContext.Builder значение &InBuilder
465 Возвращает ModelingToolkit->HandleClick(ClickContext)
```

<a id="sym-267370"></a>

## UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 475 · function

```
UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10302(FMenuBuilder& InBuilder)
```

Лямбда AST · строки 475–497

```
474 Захват лямбды — [this, TraceStart, RayDirection]
476 Объявляет — const FRay3d WorldRay(TraceStart, RayDirection);
477 Объявляет — FInputRayHit OutResult;
480 Если (SelectionManager->RayHitTest(WorldRay, OutResult))
483   Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_NoSelection)
484   Вызывает InBuilder.AddSeparator()
485   Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshVertices)
486   Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshEdges)
487   Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshTriangles)
488   Вызывает InBuilder.AddSeparator()
489   Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupCorners)
490   Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupEdges)
491   Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupFaces)
493   Возвращает true
496 Возвращает false
```

<a id="sym-267371"></a>

## UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 506 · function

```
UE::MeshTerrain::UMeshTerrainMode::HandleClick::__anone93432c10402(FMenuBuilder& InBuilder)
```

Лямбда AST · строки 506–512

```
505 Захват лямбды — []
507 Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Extrude)
508 Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Offset)
509 Вызывает InBuilder.AddMenuEntry(FMeshTerrainModeManagerCommands::Get().BeginPolyModelTool_Bevel)
511 Возвращает true
```

<a id="sym-267372"></a>

## UE::MeshTerrain::UMeshTerrainMode::Tick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 527 · function

```
void UE::MeshTerrain::UMeshTerrainMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 527–543

```
529 Вызывает Super::Tick(ViewportClient, DeltaTime)
531 Если (Toolkit.IsValid())
533   Объявляет — FMeshTerrainModeToolkit* ModelingToolkit = (FMeshTerrainModeToolkit*)Toolkit.Get();
534   Вызывает ModelingToolkit->ShowRealtimeAndModeWarnings(ViewportClient->IsRealtime() == false)
538 Если (SelectionManager && !SelectionManager->ValidateSelectionState())
540   Вызывает SelectionManager->ClearSelection()
541   Вызывает SelectionManager->ClearActiveTargets()
```

<a id="sym-267373"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 547 · function

```
void UE::MeshTerrain::UMeshTerrainMode::Enter()
```

AST · строки 547–1266

```
549 Объявляет — using namespace MeshTerrainModeLocals;
551 Вызывает UEdMode::Enter()
553 Вызывает Owner->OnEditorModeIDChanged().AddUObject(this, &UMeshTerrainMode::OnEditorModeIDChanged)
555 Объявляет — UMeshTerrainModeSettings* ModelingModeSettings = GetMutableDefault<UMeshTerrainModeSettings>();
556 Объявляет — const UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetDefault<UMeshTerrainModeCustomizationSettings>();
559 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UStaticMeshComponentToolTargetFactory>(GetToolManager()))
560 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UVolumeComponentToolTargetFactory>(GetToolManager()))
561 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UE::MeshPartition::UMultiSectionToolTargetFactory>(GetToolManager()))
562 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UE::MeshPartition::USectionToolTargetFactory>(GetToolManager()))
563 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UE::MeshPartition::UMeshPartitionToolTargetFactory>(GetToolManager()))
564 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UE::MeshPartition::UModifierToolTargetFactory>(GetToolManager()))
565 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UE::MeshPartition::UEditableModifierToolTargetFactory>(GetToolManager()))
566 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UDynamicMeshComponentToolTargetFactory>(GetToolManager()))
568 Вызывает GetInteractiveToolsContext()->TargetManager->SetInputFilterFunction([](const UObject* InputObject)->bool { if (bAllowNonEditableTargets) { return true; } // This check for editability is pretty much the same as the filtering that happens for component outliner in // ShouldAddInstancedActorComponent inside SSCSEditor::BuildSubTreeForActorNode const UActorComponent* ActorComp = Cast<UActorComponent>(InputObject); const USceneComponent* SceneComp = Cast<USceneComponent>(ActorComp); const USceneComponent* ParentSceneComp = SceneComp != nullptr ? SceneComp->GetAttachParent() : nullptr; // Only consider the attach parent for the editability check if it's on the same actor, not for the actor-attached-to-actor case if (ParentSceneComp != nullptr && ActorComp != nullptr && ParentSceneComp->GetOwner() != ActorComp->GetOwner()) { ParentSceneComp = nullptr; } if (FComponentEditorUtils::CanEditComponentInstance(ActorComp, ParentSceneComp,/*bAllowUserContructionScript*/ true)) { return true; } return false; })
594 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<USkeletalMeshComponentReadOnlyToolTargetFactory>(GetToolManager()))
597 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UPrimitiveComponentToolTargetFactory>(GetToolManager()))
600 Вызывает GetToolManager()->OnToolPostBuild.AddUObject(this, &UMeshTerrainMode::OnToolPostBuild)
603 Вызывает GetToolManager()->OnToolShutdownRequest.BindLambda([this](UInteractiveToolManager*, UInteractiveTool* Tool, EToolShutdownType ShutdownType) { GetInteractiveToolsContext()->EndTool(ShutdownType); return true; })
610 Вызывает GetInteractiveToolsContext()->OnRender.AddUObject(this, &UMeshTerrainMode::OnToolsContextRender)
611 Вызывает GetInteractiveToolsContext()->OnDrawHUD.AddUObject(this, &UMeshTerrainMode::OnToolsContextDrawHUD)
614 Объявляет — IToolStylusStateProviderAPI* StylusAPI = nullptr;
615 Если (ensure(Toolkit.IsValid()))
617   Записывает в StylusAPI значение ((FMeshTerrainModeToolkit*)Toolkit.Get())->GetStylusStateProviderAPI()
621 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(GetInteractiveToolsContext())
623 Если (ModelingModeSettings)
625   Вызывает GetInteractiveToolsContext()->SetForceCombinedGizmoMode(ModelingModeSettings->bRespectLevelEditorGizmoMode == false)
626   Вызывает GetInteractiveToolsContext()->SetAbsoluteWorldSnappingEnabled(ModelingModeSettings->bEnableAbsoluteWorldSnapping)
630 Если (ensure(Toolkit.IsValid()))
632   Вызывает ((FMeshTerrainModeToolkit*)Toolkit.Get())->BindGizmoNumericalUI()
636 Вызывает UE::Geometry::RegisterSceneSnappingManager(GetInteractiveToolsContext())
637 Записывает в SceneSnappingManager значение UE::Geometry::FindModelingSceneSnappingManager(GetToolManager())
640 Если (ensure(Toolkit.IsValid()))
642   Вызывает UMeshTerrainModeHostCustomizationAPI::Register(GetInteractiveToolsContext(), StaticCastSharedRef<FMeshTerrainModeToolkit>(Toolkit.ToSharedRef()))
647 Объявляет — FEditorModeTools& ModeManager = GLevelEditorModeTools();
648 Если (ModeManager.GetFocusedViewportClient() == nullptr && GEditor)
650   Если (FViewport* ActiveViewport = GEditor->GetActiveViewport())
652     Вызывает ModeManager.ReceivedFocus(static_cast<FEditorViewportClient*>(ActiveViewport->GetClient()), ActiveViewport)
657 Записывает в LevelObjectsObserver значение MakeShared<FLevelObjectsObserver>()
658 Вызывает LevelObjectsObserver->OnActorAdded.AddLambda([this](AActor* Actor) { if (SceneSnappingManager) { SceneSnappingManager->OnActorAdded(Actor, [](UPrimitiveComponent*) { return true; }); } })
665 Вызывает LevelObjectsObserver->OnActorRemoved.AddLambda([this](AActor* Actor) { if (SceneSnappingManager) { SceneSnappingManager->OnActorRemoved(Actor); } })
673 Вызывает LevelObjectsObserver->Initialize(GetWorld())
676 Вызывает GetInteractiveToolsContext()->SetEnableRenderingDuringHitProxyPass(false)
679 Объявляет — UEditorModelingObjectsCreationAPI* ModelCreationAPI = UEditorModelingObjectsCreationAPI::Register(GetInteractiveToolsContext());
680 Если (ModelCreationAPI)
682   Вызывает ModelCreationAPI->GetNewAssetPathNameCallback.BindLambda([](const FString& BaseName, const UWorld* TargetWorld, FString SuggestedFolder) { return UE::MeshTerrain::GetNewAssetPathName(BaseName, TargetWorld, SuggestedFolder); })
686   Записывает в MeshCreatedEventHandle значение ModelCreationAPI->OnModelingMeshCreated.AddLambda([this](const FCreateMeshObjectResult& CreatedInfo) { if (CreatedInfo.NewAsset != nullptr) { UE::MeshTerrain::OnNewAssetCreated(CreatedInfo.NewAsset); // If we are creating a new asset or component, it should be initially unlocked in the Selection system. // Currently have no generic way to do this, the Selection Manager does not necessarily support Static Meshes // or Brush Components. So doing it here... if (UStaticMesh* StaticMesh = Cast<UStaticMesh>(CreatedInfo.NewAsset)) { FStaticMeshSelector::SetAssetUnlockedOnCreation(StaticMesh); } } if ( UBrushComponent* BrushComponent = Cast<UBrushComponent>(CreatedInfo.NewComponent) ) { FVolumeSelector::SetComponentUnlockedOnCreation(BrushComponent); } })
704   Записывает в TextureCreatedEventHandle значение ModelCreationAPI->OnModelingTextureCreated.AddLambda([](const FCreateTextureObjectResult& CreatedInfo) { if (CreatedInfo.NewAsset != nullptr) { UE::MeshTerrain::OnNewAssetCreated(CreatedInfo.NewAsset); } })
711   Записывает в MaterialCreatedEventHandle значение ModelCreationAPI->OnModelingMaterialCreated.AddLambda([](const FCreateMaterialObjectResult& CreatedInfo) { if (CreatedInfo.NewAsset != nullptr) { UE::MeshTerrain::OnNewAssetCreated(CreatedInfo.NewAsset); } })
720 Объявляет — const FMeshTerrainModeManagerCommands& ToolManagerCommands = FMeshTerrainModeManagerCommands::Get();
727 Объявляет — auto RegisterPrimitiveToolFunc = [this](TSharedPtr<FUICommandInfo> UICommand, FString&& ToolIdentifier, UAddPrimitiveToolBuilder::EMakeMeshShapeType ShapeTypeIn) { auto AddPrimitiveToolBuilder = NewObject<UAddPrimitiveToolBuilder>(); AddPrimitiveToolBuilder->ShapeType = ShapeTypeIn; RegisterTool(UICommand, ToolIdentifier, AddPrimitiveToolBuilder); };
736 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddBoxPrimitiveTool, TEXT("BeginAddBoxPrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Box)
739 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddCylinderPrimitiveTool, TEXT("BeginAddCylinderPrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Cylinder)
742 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddCapsulePrimitiveTool, TEXT("BeginAddCapsulePrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Capsule)
745 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddConePrimitiveTool, TEXT("BeginAddConePrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Cone)
748 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddArrowPrimitiveTool, TEXT("BeginAddArrowPrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Arrow)
751 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddRectanglePrimitiveTool, TEXT("BeginAddRectanglePrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Rectangle)
754 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddDiscPrimitiveTool, TEXT("BeginAddDiscPrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Disc)
757 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddTorusPrimitiveTool, TEXT("BeginAddTorusPrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Torus)
760 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddSpherePrimitiveTool, TEXT("BeginAddSpherePrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Sphere)
763 Вызывает RegisterPrimitiveToolFunc(ToolManagerCommands.BeginAddStairsPrimitiveTool, TEXT("BeginAddStairsPrimitiveTool"), UAddPrimitiveToolBuilder::EMakeMeshShapeType::Stairs)
770 Объявляет — auto AddPatchToolBuilder = NewObject<UAddPatchToolBuilder>();
771 Вызывает RegisterTool(ToolManagerCommands.BeginAddPatchTool, TEXT("BeginAddPatchTool"), AddPatchToolBuilder)
773 Объявляет — auto RevolveBoundaryToolBuilder = NewObject<URevolveBoundaryToolBuilder>();
774 Вызывает RegisterTool(ToolManagerCommands.BeginRevolveBoundaryTool, TEXT("BeginRevolveBoundaryTool"), RevolveBoundaryToolBuilder)
776 Объявляет — auto DrawPolygonToolBuilder = NewObject<UDrawPolygonToolBuilder>();
777 Вызывает RegisterTool(ToolManagerCommands.BeginDrawPolygonTool, TEXT("BeginDrawPolygonTool"), DrawPolygonToolBuilder)
779 Объявляет — auto DrawPolyPathToolBuilder = NewObject<UDrawPolyPathToolBuilder>();
780 Вызывает RegisterTool(ToolManagerCommands.BeginDrawPolyPathTool, TEXT("BeginDrawPolyPathTool"), DrawPolyPathToolBuilder)
782 Объявляет — auto DrawAndRevolveToolBuilder = NewObject<UDrawAndRevolveToolBuilder>();
783 Вызывает RegisterTool(ToolManagerCommands.BeginDrawAndRevolveTool, TEXT("BeginDrawAndRevolveTool"), DrawAndRevolveToolBuilder)
785 Объявляет — auto RevolveSplineToolBuilder = NewObject<URevolveSplineToolBuilder>();
786 Вызывает RegisterTool(ToolManagerCommands.BeginRevolveSplineTool, TEXT("BeginRevolveSplineTool"), RevolveSplineToolBuilder)
788 Объявляет — auto ShapeSprayToolBuilder = NewObject<UShapeSprayToolBuilder>();
789 Вызывает RegisterTool(ToolManagerCommands.BeginShapeSprayTool, TEXT("BeginShapeSprayTool"), ShapeSprayToolBuilder)
791 Объявляет — auto CubeGridToolBuilder = NewObject<UCubeGridToolBuilder>();
792 Вызывает RegisterTool(ToolManagerCommands.BeginCubeGridTool, TEXT("BeginCubeGridTool"), CubeGridToolBuilder)
794 Объявляет — auto DrawSplineToolBuilder = NewObject<UDrawSplineToolBuilder>();
795 Вызывает RegisterTool(ToolManagerCommands.BeginDrawSplineTool, TEXT("BeginDrawSplineTool"), DrawSplineToolBuilder)
797 Объявляет — auto TriangulateSplinesToolBuilder = NewObject<UTriangulateSplinesToolBuilder>();
798 Вызывает RegisterTool(ToolManagerCommands.BeginTriangulateSplinesTool, TEXT("BeginTriangulateSplinesTool"), TriangulateSplinesToolBuilder)
804 Объявляет — auto MoveVerticesToolBuilder = NewObject<UE::MeshPartition::UHeightSculptToolBuilder>();
805 Записывает в MoveVerticesToolBuilder->StylusAPI значение StylusAPI
806 Вызывает RegisterTool(ToolManagerCommands.BeginSculptMeshTool, TEXT("BeginSculptMeshTool"), MoveVerticesToolBuilder)
808 Объявляет — auto MeshGroupPaintToolBuilder = NewObject<UMeshGroupPaintToolBuilder>();
809 Записывает в MeshGroupPaintToolBuilder->StylusAPI значение StylusAPI
810 Вызывает RegisterTool(ToolManagerCommands.BeginMeshGroupPaintTool, TEXT("BeginMeshGroupPaintTool"), MeshGroupPaintToolBuilder)
811 Объявляет — UMeshVertexPaintToolBuilder* MeshVertexPaintToolBuilder = NewObject<UMeshVertexPaintToolBuilder>();
812 Записывает в MeshVertexPaintToolBuilder->StylusAPI значение StylusAPI
813 Вызывает RegisterTool(ToolManagerCommands.BeginMeshVertexPaintTool, TEXT("BeginMeshVertexPaintTool"), MeshVertexPaintToolBuilder)
816 Объявляет — auto RegisterHeightSculptBrushTool = [this, StylusAPI](const TSharedPtr<FUICommandInfo>& CommandInfo, const FString& ToolIdentifier, int32 BrushID, const TFunction<bool(UInteractiveToolManager*, EToolSide)>& CanExecuteAction = nullptr) { UE::MeshPartition::UHeightSculptToolBuilder* SculptBrushToolBuilder = NewObject<UE::MeshPartition::UHeightSculptToolBuilder>(); SculptBrushToolBuilder->DefaultPrimaryBrushID = BrushID; SculptBrushToolBuilder->StylusAPI = StylusAPI; RegisterCustomTool( CommandInfo, ToolIdentifier, SculptBrushToolBuilder, // ExecuteAction [this, ToolIdentifier, BrushID](UInteractiveToolManager* ToolManager, EToolSide ToolSide) { if (ToolManager) { // If the active tool is a MeshPartition::UHeightSculptTool, change the active brush type instead of launching a new tool instance. if (UE::MeshPartition::UHeightSculptTool* BrushTool = ExactCast<UE::MeshPartition::UHeightSculptTool>(ToolManager->GetActiveTool(ToolSide))) { ToolManager->SelectActiveToolType(EToolSide::Left, ToolIdentifier); BrushTool->SetActiveBrushType(BrushID); LastToolIdentifier = ToolIdentifier; return true; } } return false; }, CanExecuteAction, nullptr // IsActionChecked ); };
847 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshMoveBrushTool, TEXT("BeginSculptMeshMoveBrushTool"), (int32)EMeshVertexSculptBrushType::Move)
848 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshPullKelvinBrushTool, TEXT("BeginSculptMeshPullKelvinBrushTool"), (int32)EMeshVertexSculptBrushType::PullKelvin)
849 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshPullSharpKelvinBrushTool, TEXT("BeginSculptMeshPullSharpKelvinBrushTool"), (int32)EMeshVertexSculptBrushType::PullSharpKelvin)
850 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshSmoothBrushTool, TEXT("BeginSculptMeshSmoothBrushTool"), (int32)EMeshVertexSculptBrushType::Smooth)
851 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshSmoothFillBrushTool, TEXT("BeginSculptMeshSmoothFillBrushTool"), (int32)EMeshVertexSculptBrushType::SmoothFill)
852 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshOffsetBrushTool, TEXT("BeginSculptMeshOffsetBrushTool"), (int32)EMeshVertexSculptBrushType::Offset)
853 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshSculptViewBrushTool, TEXT("BeginSculptMeshSculptViewBrushTool"), (int32)EMeshVertexSculptBrushType::SculptView)
854 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshSculptMaxBrushTool, TEXT("BeginSculptMeshSculptMaxBrushTool"), (int32)EMeshVertexSculptBrushType::SculptMax)
855 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshInflateBrushTool, TEXT("BeginSculptMeshInflateBrushTool"), (int32)EMeshVertexSculptBrushType::Inflate)
856 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshScaleKelvinBrushTool, TEXT("BeginSculptMeshScaleKelvinBrushTool"), (int32)EMeshVertexSculptBrushType::ScaleKelvin)
857 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshPinchBrushTool, TEXT("BeginSculptMeshPinchBrushTool"), (int32)EMeshVertexSculptBrushType::Pinch)
858 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshTwistKelvinBrushTool, TEXT("BeginSculptMeshTwistKelvinBrushTool"), (int32)EMeshVertexSculptBrushType::TwistKelvin)
859 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshFlattenBrushTool, TEXT("BeginSculptMeshFlattenBrushTool"), (int32)EMeshVertexSculptBrushType::Flatten)
860 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshPlaneBrushTool, TEXT("BeginSculptMeshPlaneBrushTool"), (int32)EMeshVertexSculptBrushType::Plane)
861 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshPlaneViewAlignedBrushTool, TEXT("BeginSculptMeshPlaneViewAlignedBrushTool"), (int32)EMeshVertexSculptBrushType::PlaneViewAligned)
862 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshFixedPlaneBrushTool, TEXT("BeginSculptMeshFixedPlaneBrushTool"), (int32)EMeshVertexSculptBrushType::FixedPlane)
864 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSculptMeshEraseLayerTool, TEXT("BeginSculptMeshEraseLayerTool"), (int32)EMeshVertexSculptBrushType::EraseSculptLayer, [](UInteractiveToolManager* ToolManager, EToolSide ToolSide) -> bool { if (!ToolManager) { return false; } if (UMeshVertexSculptTool* BrushTool = ExactCast<UMeshVertexSculptTool>(ToolManager->GetActiveTool(ToolSide))) { return BrushTool->DoesTargetHaveSculptLayers(); } if (!ToolManager->CanActivateTool(ToolSide, TEXT("BeginSculptMeshEraseLayerTool"))) { return false; } if (!ToolManager->GetContextQueriesAPI()) { return false; } FToolBuilderState BuilderState; ToolManager->GetContextQueriesAPI()->GetCurrentSelectionState(BuilderState); int32 Count = ToolBuilderUtil::CountComponents(BuilderState, [](UActorComponent* Component) { if (IMeshSculptLayersManager* SculptLayersManager = Cast<IMeshSculptLayersManager>(Component)) { return SculptLayersManager->HasSculptLayers(); } return false; }); return Count == 1; })
898 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginHeightSculptBrushTool, TEXT("BeginHeightSculptBrushTool"), (int32)UE::MeshPartition::UHeightSculptTool::EBrushType::HeightSculpt)
899 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginHeightSmoothBrushTool, TEXT("BeginHeightSmoothBrushTool"), (int32)UE::MeshPartition::UHeightSculptTool::EBrushType::HeightSmooth)
900 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginHeightFlattenBrushTool, TEXT("BeginHeightFlattenBrushTool"), (int32)UE::MeshPartition::UHeightSculptTool::EBrushType::HeightFlatten)
901 Вызывает RegisterHeightSculptBrushTool(ToolManagerCommands.BeginSlopeErodeBrushTool, TEXT("BeginSlopeErodeBrushTool"), (int32)UE::MeshPartition::UHeightSculptTool::EBrushType::SlopeErode)
903 Вызывает RegisterTool(ToolManagerCommands.BeginPolyEditTool, TEXT("BeginPolyEditTool"), NewObject<UEditMeshPolygonsToolBuilder>())
904 Объявляет — UEditMeshPolygonsToolBuilder* TriEditBuilder = NewObject<UEditMeshPolygonsToolBuilder>();
905 Записывает в TriEditBuilder->bTriangleMode значение true
906 Вызывает RegisterTool(ToolManagerCommands.BeginTriEditTool, TEXT("BeginTriEditTool"), TriEditBuilder)
907 Вызывает RegisterTool(ToolManagerCommands.BeginPolyDeformTool, TEXT("BeginPolyDeformTool"), NewObject<UDeformMeshPolygonsToolBuilder>())
908 Вызывает RegisterTool(ToolManagerCommands.BeginSmoothMeshTool, TEXT("BeginSmoothMeshTool"), NewObject<USmoothMeshToolBuilder>())
909 Вызывает RegisterTool(ToolManagerCommands.BeginOffsetMeshTool, TEXT("BeginOffsetMeshTool"), NewObject<UOffsetMeshToolBuilder>())
910 Вызывает RegisterTool(ToolManagerCommands.BeginDisplaceMeshTool, TEXT("BeginDisplaceMeshTool"), NewObject<UDisplaceMeshToolBuilder>())
911 Вызывает RegisterTool(ToolManagerCommands.BeginMeshSpaceDeformerTool, TEXT("BeginMeshSpaceDeformerTool"), NewObject<UMeshSpaceDeformerToolBuilder>())
912 Вызывает RegisterTool(ToolManagerCommands.BeginTransformMeshesTool, TEXT("BeginTransformMeshesTool"), NewObject<UTransformMeshesToolBuilder>())
913 Вызывает RegisterTool(ToolManagerCommands.BeginAddPivotActorTool, TEXT("BeginAddPivotActorTool"), NewObject<UAddPivotActorToolBuilder>())
914 Вызывает RegisterTool(ToolManagerCommands.BeginEditPivotTool, TEXT("BeginEditPivotTool"), NewObject<UEditPivotToolBuilder>())
915 Вызывает RegisterTool(ToolManagerCommands.BeginAlignObjectsTool, TEXT("BeginAlignObjectsTool"), NewObject<UAlignObjectsToolBuilder>())
916 Вызывает RegisterTool(ToolManagerCommands.BeginTransferMeshTool, TEXT("BeginTransferMeshTool"), NewObject<UTransferMeshToolBuilder>())
917 Вызывает RegisterTool(ToolManagerCommands.BeginConvertMeshesTool, TEXT("BeginConvertMeshesTool"), NewObject<UConvertMeshesToolBuilder>())
918 Вызывает RegisterTool(ToolManagerCommands.BeginSplitMeshesTool, TEXT("BeginSplitMeshesTool"), NewObject<USplitMeshesToolBuilder>())
919 Вызывает RegisterTool(ToolManagerCommands.BeginBakeTransformTool, TEXT("BeginBakeTransformTool"), NewObject<UBakeTransformToolBuilder>())
920 Вызывает RegisterTool(ToolManagerCommands.BeginTransformUVIslandsTool, TEXT("BeginTransformUVIslandsTool"), NewObject<UEditUVIslandsToolBuilder>())
921 Вызывает RegisterTool(ToolManagerCommands.BeginLatticeDeformerTool, TEXT("BeginLatticeDeformerTool"), NewObject<ULatticeDeformerToolBuilder>())
922 Вызывает RegisterTool(ToolManagerCommands.BeginSubdividePolyTool, TEXT("BeginSubdividePolyTool"), NewObject<USubdividePolyToolBuilder>())
925 Объявляет — TSharedPtr<UE::MeshTerrain::FModelingQuickPropertyCustomizations> QuickSettingsCustomizations = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get())->GetQuickSettingsCustomizations();
926 Вызывает QuickSettingsCustomizations->RegisterQuickPropertyCustomization(UMeshVertexSculptTool::StaticClass(), FGetQuickPropertyCustomization::CreateUObject(this, &UMeshTerrainMode::CreateVSculptToolWidgets))
927 Вызывает QuickSettingsCustomizations->RegisterQuickPropertyCustomization(UE::MeshPartition::UHeightSculptTool::StaticClass(), FGetQuickPropertyCustomization::CreateUObject(this, &UMeshTerrainMode::CreateVSculptToolWidgets))
928 Вызывает QuickSettingsCustomizations->RegisterQuickPropertyCustomization(UE::MeshPartition::UAttributePaintTool::StaticClass(), FGetQuickPropertyCustomization::CreateUObject(this, &UMeshTerrainMode::CreatePaintWeightsToolWidgets))
929 Вызывает QuickSettingsCustomizations->RegisterQuickPropertyStructTypeCustomization(UE::MeshPartition::FChannelName::StaticStruct(), FGetQuickPropertyCustomization::CreateStatic(&UE::MeshTerrain::CreateChannelNameWidget))
932 Объявляет — TSharedPtr<UE::MeshTerrain::FModelingQuickPropertyCustomizations> QuickEditCustomizations = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get())->GetQuickEditCustomizations();
933 Вызывает QuickEditCustomizations->RegisterQuickPropertyCustomization(UMeshVertexSculptTool::StaticClass(), FGetQuickPropertyCustomization::CreateUObject(this, &UMeshTerrainMode::CreateVSculptToolWidgets))
934 Вызывает QuickEditCustomizations->RegisterQuickPropertyCustomization(UE::MeshPartition::UHeightSculptTool::StaticClass(), FGetQuickPropertyCustomization::CreateUObject(this, &UMeshTerrainMode::CreateVSculptToolWidgets))
935 Вызывает QuickEditCustomizations->RegisterQuickPropertyStructTypeCustomization(UE::MeshPartition::FChannelName::StaticStruct(), FGetQuickPropertyCustomization::CreateStatic(&UE::MeshTerrain::CreateChannelNameWidget))
937 Объявляет — UPatternToolBuilder* PatternToolBuilder = NewObject<UPatternToolBuilder>();
938 Записывает в PatternToolBuilder->bEnableCreateISMCs значение true
939 Вызывает RegisterTool(ToolManagerCommands.BeginPatternTool, TEXT("BeginPatternTool"), PatternToolBuilder)
940 Вызывает RegisterTool(ToolManagerCommands.BeginHarvestInstancesTool, TEXT("BeginHarvestInstancesTool"), NewObject<UHarvestInstancesToolBuilder>())
942 Объявляет — UCombineMeshesToolBuilder* CombineMeshesToolBuilder = NewObject<UCombineMeshesToolBuilder>();
943 Вызывает RegisterTool(ToolManagerCommands.BeginCombineMeshesTool, TEXT("BeginCombineMeshesTool"), CombineMeshesToolBuilder)
945 Объявляет — UCombineMeshesToolBuilder* DuplicateMeshesToolBuilder = NewObject<UCombineMeshesToolBuilder>();
946 Записывает в DuplicateMeshesToolBuilder->bIsDuplicateTool значение true
947 Вызывает RegisterTool(ToolManagerCommands.BeginDuplicateMeshesTool, TEXT("BeginDuplicateMeshesTool"), DuplicateMeshesToolBuilder)
950 Объявляет — ULODManagerToolBuilder* LODManagerToolBuilder = NewObject<ULODManagerToolBuilder>();
951 Вызывает RegisterTool(ToolManagerCommands.BeginLODManagerTool, TEXT("BeginLODManagerTool"), LODManagerToolBuilder)
953 Объявляет — UGenerateStaticMeshLODAssetToolBuilder* GenerateSMLODToolBuilder = NewObject<UGenerateStaticMeshLODAssetToolBuilder>();
954 Записывает в GenerateSMLODToolBuilder->bInRestrictiveMode значение ModelingModeSettings && ModelingModeSettings->InRestrictiveMode()
955 Вызывает RegisterTool(ToolManagerCommands.BeginGenerateStaticMeshLODAssetTool, TEXT("BeginGenerateStaticMeshLODAssetTool"), GenerateSMLODToolBuilder)
957 Объявляет — UISMEditorToolBuilder* ISMEditorToolBuilder = NewObject<UISMEditorToolBuilder>();
958 Вызывает RegisterTool(ToolManagerCommands.BeginISMEditorTool, TEXT("BeginISMEditorTool"), ISMEditorToolBuilder)
964 Объявляет — auto DynaSculptToolBuilder = NewObject<UDynamicMeshSculptToolBuilder>();
965 Записывает в DynaSculptToolBuilder->bEnableRemeshing значение true
966 Записывает в DynaSculptToolBuilder->StylusAPI значение StylusAPI
967 Вызывает RegisterTool(ToolManagerCommands.BeginRemeshSculptMeshTool, TEXT("BeginRemeshSculptMeshTool"), DynaSculptToolBuilder)
969 Вызывает RegisterTool(ToolManagerCommands.BeginRemeshMeshTool, TEXT("BeginRemeshMeshTool"), NewObject<URemeshMeshToolBuilder>())
970 Вызывает RegisterTool(ToolManagerCommands.BeginProjectToTargetTool, TEXT("BeginProjectToTargetTool"), NewObject<UProjectToTargetToolBuilder>())
971 Вызывает RegisterTool(ToolManagerCommands.BeginSimplifyMeshTool, TEXT("BeginSimplifyMeshTool"), NewObject<USimplifyMeshToolBuilder>())
973 Объявляет — auto EditNormalsToolBuilder = NewObject<UEditNormalsToolBuilder>();
974 Вызывает RegisterTool(ToolManagerCommands.BeginEditNormalsTool, TEXT("BeginEditNormalsTool"), EditNormalsToolBuilder)
976 Вызывает RegisterTool(ToolManagerCommands.BeginEditTangentsTool, TEXT("BeginEditTangentsTool"), NewObject<UMeshTangentsToolBuilder>())
978 Объявляет — auto RemoveOccludedTrianglesToolBuilder = NewObject<URemoveOccludedTrianglesToolBuilder>();
979 Вызывает RegisterTool(ToolManagerCommands.BeginRemoveOccludedTrianglesTool, TEXT("BeginRemoveOccludedTrianglesTool"), RemoveOccludedTrianglesToolBuilder)
981 Вызывает RegisterTool(ToolManagerCommands.BeginHoleFillTool, TEXT("BeginHoleFillTool"), NewObject<UHoleFillToolBuilder>())
983 Объявляет — auto UVProjectionToolBuilder = NewObject<UUVProjectionToolBuilder>();
984 Вызывает RegisterTool(ToolManagerCommands.BeginUVProjectionTool, TEXT("BeginUVProjectionTool"), UVProjectionToolBuilder)
986 Объявляет — auto UVLayoutToolBuilder = NewObject<UUVLayoutToolBuilder>();
987 Вызывает RegisterTool(ToolManagerCommands.BeginUVLayoutTool, TEXT("BeginUVLayoutTool"), UVLayoutToolBuilder)
989 Ветка препроцессора — #if WITH_PROXYLOD
990   Объявляет — auto MergeMeshesToolBuilder = NewObject<UMergeMeshesToolBuilder>();
991   Вызывает RegisterTool(ToolManagerCommands.BeginVoxelMergeTool, TEXT("BeginVoxelMergeTool"), MergeMeshesToolBuilder)
993   Объявляет — auto VoxelCSGMeshesToolBuilder = NewObject<UVoxelCSGMeshesToolBuilder>();
994   Вызывает RegisterTool(ToolManagerCommands.BeginVoxelBooleanTool, TEXT("BeginVoxelBooleanTool"), VoxelCSGMeshesToolBuilder)
997 Объявляет — auto VoxelSolidifyMeshesToolBuilder = NewObject<UVoxelSolidifyMeshesToolBuilder>();
998 Вызывает RegisterTool(ToolManagerCommands.BeginVoxelSolidifyTool, TEXT("BeginVoxelSolidifyTool"), VoxelSolidifyMeshesToolBuilder)
1000 Объявляет — auto VoxelBlendMeshesToolBuilder = NewObject<UVoxelBlendMeshesToolBuilder>();
1001 Вызывает RegisterTool(ToolManagerCommands.BeginVoxelBlendTool, TEXT("BeginVoxelBlendTool"), VoxelBlendMeshesToolBuilder)
1003 Объявляет — auto VoxelMorphologyMeshesToolBuilder = NewObject<UVoxelMorphologyMeshesToolBuilder>();
1004 Вызывает RegisterTool(ToolManagerCommands.BeginVoxelMorphologyTool, TEXT("BeginVoxelMorphologyTool"), VoxelMorphologyMeshesToolBuilder)
1006 Объявляет — auto SelfUnionMeshesToolBuilder = NewObject<USelfUnionMeshesToolBuilder>();
1007 Вызывает RegisterTool(ToolManagerCommands.BeginSelfUnionTool, TEXT("BeginSelfUnionTool"), SelfUnionMeshesToolBuilder)
1009 Объявляет — auto CSGMeshesToolBuilder = NewObject<UCSGMeshesToolBuilder>();
1010 Вызывает RegisterTool(ToolManagerCommands.BeginMeshBooleanTool, TEXT("BeginMeshBooleanTool"), CSGMeshesToolBuilder)
1012 Объявляет — auto CutMeshWithMeshToolBuilder = NewObject<UCutMeshWithMeshToolBuilder>();
1013 Вызывает RegisterTool(ToolManagerCommands.BeginCutMeshWithMeshTool, TEXT("BeginCutMeshWithMeshTool"), CutMeshWithMeshToolBuilder)
1015 Объявляет — auto TrimMeshesToolBuilder = NewObject<UCSGMeshesToolBuilder>();
1016 Записывает в TrimMeshesToolBuilder->bTrimMode значение true
1017 Вызывает RegisterTool(ToolManagerCommands.BeginMeshTrimTool, TEXT("BeginMeshTrimTool"), TrimMeshesToolBuilder)
1020 Если (ToolManagerCommands.BeginBspConversionTool)
1022   Вызывает RegisterTool(ToolManagerCommands.BeginBspConversionTool, TEXT("BeginBspConversionTool"), NewObject<UBspConversionToolBuilder>())
1025 Объявляет — auto MeshToVolumeToolBuilder = NewObject<UMeshToVolumeToolBuilder>();
1026 Вызывает RegisterTool(ToolManagerCommands.BeginMeshToVolumeTool, TEXT("BeginMeshToVolumeTool"), MeshToVolumeToolBuilder)
1028 Объявляет — auto VolumeToMeshToolBuilder = NewObject<UVolumeToMeshToolBuilder>();
1029 Вызывает RegisterTool(ToolManagerCommands.BeginVolumeToMeshTool, TEXT("BeginVolumeToMeshTool"), VolumeToMeshToolBuilder)
1031 Объявляет — auto PlaneCutToolBuilder = NewObject<UPlaneCutToolBuilder>();
1032 Вызывает RegisterTool(ToolManagerCommands.BeginPlaneCutTool, TEXT("BeginPlaneCutTool"), PlaneCutToolBuilder)
1034 Объявляет — auto MirrorToolBuilder = NewObject<UMirrorToolBuilder>();
1035 Вызывает RegisterTool(ToolManagerCommands.BeginMirrorTool, TEXT("BeginMirrorTool"), MirrorToolBuilder)
1037 Объявляет — auto PolygonCutToolBuilder = NewObject<UPolygonOnMeshToolBuilder>();
1038 Вызывает RegisterTool(ToolManagerCommands.BeginPolygonCutTool, TEXT("BeginPolygonCutTool"), PolygonCutToolBuilder)
1040 Объявляет — auto GlobalUVGenerateToolBuilder = NewObject<UParameterizeMeshToolBuilder>();
1041 Вызывает RegisterTool(ToolManagerCommands.BeginGlobalUVGenerateTool, TEXT("BeginGlobalUVGenerateTool"), GlobalUVGenerateToolBuilder)
1043 Объявляет — auto RecomputeUVsToolBuilder = NewObject<URecomputeUVsToolBuilder>();
1044 Вызывает RegisterTool(ToolManagerCommands.BeginGroupUVGenerateTool, TEXT("BeginGroupUVGenerateTool"), RecomputeUVsToolBuilder)
1046 Вызывает RegisterTool(ToolManagerCommands.BeginUVSeamEditTool, TEXT("BeginUVSeamEditTool"), NewObject< USeamSculptToolBuilder>())
1048 Вызывает RegisterUVEditor()
1050 Объявляет — auto MeshSelectionToolBuilder = NewObject<UMeshSelectionToolBuilder>();
1051 Вызывает RegisterTool(ToolManagerCommands.BeginMeshSelectionTool, TEXT("BeginMeshSelectionTool"), MeshSelectionToolBuilder)
1053 Объявляет — auto EditMeshMaterialsToolBuilder = NewObject<UEditMeshMaterialsToolBuilder>();
1054 Вызывает RegisterTool(ToolManagerCommands.BeginEditMeshMaterialsTool, TEXT("BeginEditMeshMaterialsTool"), EditMeshMaterialsToolBuilder)
1056 Объявляет — auto MeshAttributePaintToolBuilder = NewObject<UE::MeshPartition::UAttributePaintToolBuilder>();
1057 Записывает в MeshAttributePaintToolBuilder->StylusAPI значение StylusAPI
1058 Вызывает RegisterTool(ToolManagerCommands.BeginMeshAttributePaintTool, TEXT("BeginMeshAttributePaintTool"), MeshAttributePaintToolBuilder)
1060 Объявляет — auto BakeMeshAttributeMapsToolBuilder = NewObject<UBakeMeshAttributeMapsToolBuilder>();
1061 Вызывает RegisterTool(ToolManagerCommands.BeginBakeMeshAttributeMapsTool, TEXT("BeginBakeMeshAttributeMapsTool"), BakeMeshAttributeMapsToolBuilder)
1063 Объявляет — auto BakeMultiMeshAttributeMapsToolBuilder = NewObject<UBakeMultiMeshAttributeMapsToolBuilder>();
1064 Вызывает RegisterTool(ToolManagerCommands.BeginBakeMultiMeshAttributeMapsTool, TEXT("BeginBakeMultiMeshAttributeMapsTool"), BakeMultiMeshAttributeMapsToolBuilder)
1066 Объявляет — auto BakeRenderCaptureToolBuilder = NewObject<UBakeRenderCaptureToolBuilder>();
1067 Вызывает RegisterTool(ToolManagerCommands.BeginBakeRenderCaptureTool, TEXT("BeginBakeRenderCaptureTool"), BakeRenderCaptureToolBuilder)
1069 Объявляет — auto BakeMeshAttributeVertexToolBuilder = NewObject<UBakeMeshAttributeVertexToolBuilder>();
1070 Вызывает RegisterTool(ToolManagerCommands.BeginBakeMeshAttributeVertexTool, TEXT("BeginBakeMeshAttributeVertexTool"), BakeMeshAttributeVertexToolBuilder)
1074 Вызывает RegisterTool(ToolManagerCommands.BeginMeshInspectorTool, TEXT("BeginMeshInspectorTool"), NewObject<UMeshInspectorToolBuilder>())
1075 Вызывает RegisterTool(ToolManagerCommands.BeginWeldEdgesTool, TEXT("BeginWeldEdgesTool"), NewObject<UWeldMeshEdgesToolBuilder>())
1076 Вызывает RegisterTool(ToolManagerCommands.BeginPolyGroupsTool, TEXT("BeginPolyGroupsTool"), NewObject<UConvertToPolygonsToolBuilder>())
1077 Вызывает RegisterTool(ToolManagerCommands.BeginAttributeEditorTool, TEXT("BeginAttributeEditorTool"), NewObject<UAttributeEditorToolBuilder>())
1082 Вызывает RegisterTool(ToolManagerCommands.BeginPhysicsInspectorTool, TEXT("BeginPhysicsInspectorTool"), NewObject<UPhysicsInspectorToolBuilder>())
1083 Вызывает RegisterTool(ToolManagerCommands.BeginSimpleCollisionEditorTool, TEXT("BeginSimpleCollisionEditorTool"), NewObject<USimpleCollisionEditorToolBuilder>())
1084 Вызывает RegisterTool(ToolManagerCommands.BeginSetCollisionGeometryTool, TEXT("BeginSetCollisionGeometryTool"), NewObject<USetCollisionGeometryToolBuilder>())
1086 Объявляет — auto ExtractCollisionGeoToolBuilder = NewObject<UExtractCollisionGeometryToolBuilder>();
1087 Вызывает RegisterTool(ToolManagerCommands.BeginExtractCollisionGeometryTool, TEXT("BeginExtractCollisionGeometryTool"), ExtractCollisionGeoToolBuilder)
1091 Вызывает RegisterTool(ToolManagerCommands.BeginConvertMegaMeshTool, TEXT("BeginConvertMegaMeshTool"), NewObject<UE::MeshPartition::UConvertToolBuilder>())
1092 Вызывает RegisterTool(ToolManagerCommands.BeginSplitMegaMeshTool, TEXT("BeginSplitMegaMeshTool"), NewObject<UE::MeshPartition::USplitToolBuilder>())
1093 Вызывает RegisterTool(ToolManagerCommands.BeginMergeMegaMeshTool, TEXT("BeginMergeMegaMeshTool"), NewObject<UE::MeshPartition::UMergeToolBuilder>())
1094 Вызывает RegisterTool(ToolManagerCommands.BeginResectionMeshTool, TEXT("BeginResectionMeshTool"), NewObject<UE::MeshPartition::UMeshPartitionResectionToolBuilder>())
1095 Вызывает RegisterTool(ToolManagerCommands.BeginStitchMegaMeshTool, TEXT("BeginStitchMegaMeshTool"), NewObject<UE::MeshPartition::UStitchToolBuilder>())
1096 Вызывает RegisterTool(ToolManagerCommands.BeginHeightmapImport, TEXT("BeginHeightmapImport"), NewObject<UE::MeshPartition::UHeightmapImportToolBuilder>())
1097 Объявляет — TObjectPtr<UE::MeshPartition::UHeightSculptToolBuilder> HeightSculptToolBuilder = NewObject<UE::MeshPartition::UHeightSculptToolBuilder>();
1098 Записывает в HeightSculptToolBuilder->StylusAPI значение StylusAPI
1099 Вызывает RegisterTool(ToolManagerCommands.BeginHeightSculptTool, TEXT("BeginHeightSculptTool"), HeightSculptToolBuilder)
1100 Объявляет — TObjectPtr<UE::MeshPartition::UCreateMeshToolBuilder> CreateMegaMeshRectangleToolBuilder = NewObject<UE::MeshPartition::UCreateMeshToolBuilder>();
1101 Записывает в CreateMegaMeshRectangleToolBuilder->ShapeType значение UE::MeshPartition::UCreateMeshToolBuilder::EMakeMeshShapeType::Rectangle
1102 Вызывает RegisterTool(ToolManagerCommands.BeginCreateMegaMeshRectangleTool, TEXT("BeginCreateMegaMeshRectangleTool"), CreateMegaMeshRectangleToolBuilder)
1103 Вызывает RegisterTool(ToolManagerCommands.BeginAddModifierTool, TEXT("BeginAddModifierTool"), NewObject<UE::MeshPartition::UPlaceModifierToolBuilder>())
1104 Вызывает RegisterTool(ToolManagerCommands.BeginExpandMegaMeshTool, TEXT("BeginExpandMegaMeshTool"), NewObject<UE::MeshPartition::UExpandToolBuilder>())
1106 Объявляет — auto RegisterPlaceModifierTool = [this](const TSharedPtr<FUICommandInfo>& CommandInfo, const FString& ToolIdentifier, const int32 ModifierTypeID) { UE::MeshPartition::UPlaceModifierToolBuilder* PlaceModifierToolBuilder = NewObject<UE::MeshPartition::UPlaceModifierToolBuilder>(); PlaceModifierToolBuilder->DefaultModifierTypeID = ModifierTypeID; RegisterCustomTool( CommandInfo, ToolIdentifier, PlaceModifierToolBuilder, // ExecuteAction [this, ToolIdentifier](UInteractiveToolManager* ToolManager, EToolSide ToolSide) { if (UInteractiveToolsContext* ToolContext = GetInteractiveToolsContext()) { ToolContext->StartTool(ToolSide, ToolIdentifier); ToolContext->EndTool(ToolSide, EToolShutdownType::Accept); } return false; }, nullptr, // CanExecuteAction nullptr // IsActionChecked ); };
1129 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddRemeshModifierTool, TEXT("BeginAddRemeshModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::Remesh))
1130 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddPatchModifierTool, TEXT("BeginAddPatchModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::Patch))
1131 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddProjectModifierTool, TEXT("BeginAddProjectModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::Project))
1132 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddInstancedPatchModifierTool, TEXT("BeginAddInstancedPatchModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::InstancedPatch))
1133 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddTexturePatchModifierTool, TEXT("BeginAddTexturePatchModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::TexturePatch))
1134 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddSplineModifierTool, TEXT("BeginAddSplineModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::Spline))
1135 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddMeshLayerModifierTool, TEXT("BeginAddMeshLayerModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::MeshLayer))
1136 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddNoiseModifierTool, TEXT("BeginAddNoiseModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::Noise))
1137 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddBooleanModifierTool, TEXT("BeginAddBooleanModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::Boolean))
1138 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddLatticeModifierTool, TEXT("BeginAddLatticeModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::Lattice))
1139 Вызывает RegisterPlaceModifierTool(ToolManagerCommands.BeginAddSplineRemeshModifierTool, TEXT("BeginAddSplineRemeshModifierTool"), static_cast<int>(UE::MeshPartition::EModifierClassType::SplineRemesh))
1142 Объявляет — TArray<IMeshTerrainModeToolExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<IMeshTerrainModeToolExtension>( IMeshTerrainModeToolExtension::GetModularFeatureName());
1144 Если (Extensions.Num() > 0)
1146   Объявляет — FExtensionToolQueryInfo ExtensionQueryInfo;
1147   Записывает в ExtensionQueryInfo.ToolsContext значение GetInteractiveToolsContext()
1148   Записывает в ExtensionQueryInfo.AssetAPI значение nullptr
1149   Записывает в ExtensionQueryInfo.StylusAPI значение StylusAPI
1151   Вызывает UE_LOGF(LogTemp, Log, "MeshTerrainMode: Found %d Tool Extension Modules", Extensions.Num())
1152   Цикл — for (int32 k = 0; k < Extensions.Num(); ++k)
1155     Объявляет — FText ExtensionName = Extensions[k]->GetExtensionName();
1156     Объявляет — FString ExtensionPrefix = FString::Printf(TEXT("[%d][%s]"), k, *ExtensionName.ToString());
1158     Объявляет — TArray<FExtensionToolDescription> ToolSet;
1159     Вызывает Extensions[k]->GetExtensionTools(ExtensionQueryInfo, ToolSet)
1160     Перебор — for (const FExtensionToolDescription& ToolInfo : ToolSet)
1162       Вызывает UE_LOGF(LogTemp, Log, "%ls - Registering Tool [%ls]", *ExtensionPrefix, *ToolInfo.ToolName.ToString())
1164       Вызывает RegisterTool(ToolInfo.ToolCommand, ToolInfo.ToolName.ToString(), ToolInfo.ToolBuilder)
1167     Объявляет — TArray<FExtensionCustomToolDescription> CustomToolSet;
1168     Вызывает Extensions[k]->GetExtensionCustomTools(ExtensionQueryInfo, CustomToolSet)
1169     Перебор — for (const FExtensionCustomToolDescription& ToolInfo : CustomToolSet)
1171       Вызывает UE_LOGF(LogTemp, Log, "%ls - Registering custom Tool [%ls]", *ExtensionPrefix, *ToolInfo.ToolName.ToString())
1173       Вызывает RegisterCustomTool( ToolInfo.ToolCommand, ToolInfo.ToolName.ToString(), ToolInfo.ToolBuilder, ToolInfo.ExecuteAction, ToolInfo.CanExecuteAction, ToolInfo.IsActionChecked)
1182     Объявляет — TArray<TSubclassOf<UToolTargetFactory>> ExtensionToolTargetFactoryClasses;
1183     Если (Extensions[k]->GetExtensionToolTargets(ExtensionToolTargetFactoryClasses))
1185       Перебор — for (const TSubclassOf<UToolTargetFactory>& ExtensionTargetFactoryClass : ExtensionToolTargetFactoryClasses)
1187         Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UToolTargetFactory>(GetToolManager(), ExtensionTargetFactoryClass.Get()))
1194 Вызывает GetToolManager()->SelectActiveToolType(EToolSide::Left, TEXT("DynaSculptTool"))
1198 Вызывает FMeshTerrainModeActionCommands::RegisterCommandBindings(Toolkit->GetToolkitCommands(), [this](EMeshTerrainModeActionCommands Command) { ModelingModeShortcutRequested(Command); })
1203 Вызывает ConfigureRealTimeViewportsOverride(true)
1210 Если (FEngineAnalytics::IsAvailable())
1212   Записывает в LastModeStartTimestamp значение FDateTime::UtcNow()
1214   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1215   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), LastModeStartTimestamp.ToString()))
1217   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.Enter"), Attributes)
1221 Вызывает GetToolManager()->OnToolStarted.AddLambda([this](UInteractiveToolManager* Manager, UInteractiveTool* Tool) { if (FEngineAnalytics::IsAvailable()) { LastToolStartTimestamp = FDateTime::UtcNow(); TArray<FAnalyticsEventAttribute> Attributes; Attributes.Add(FAnalyticsEventAttribute(TEXT("ToolName"), GetToolName(*Tool))); Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), LastToolStartTimestamp.ToString())); FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.ToolStarted"), Attributes); } })
1236 Вызывает GetToolManager()->OnToolEnded.AddLambda([this](UInteractiveToolManager* Manager, UInteractiveTool* Tool) { if (FEngineAnalytics::IsAvailable()) { const FDateTime Now = FDateTime::UtcNow(); const FTimespan ToolUsageDuration = Now - LastToolStartTimestamp; TArray<FAnalyticsEventAttribute> Attributes; Attributes.Add(FAnalyticsEventAttribute(TEXT("ToolName"), GetToolName(*Tool))); Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), Now.ToString())); Attributes.Add(FAnalyticsEventAttribute(TEXT("Duration.Seconds"), static_cast<float>(ToolUsageDuration.GetTotalSeconds()))); FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.ToolEnded"), Attributes); } })
1252 Вызывает InitializeGeometrySelection()
1253 Вызывает ModelingModeSettings->OnModified.AddLambda([this](UObject*, FProperty*) { InitializeGeometrySelection(); })
1259 Если (Toolkit.IsValid())
1261   Объявляет — FMeshTerrainModeToolkit* ModelingToolkit = (FMeshTerrainModeToolkit*)Toolkit.Get();
1262   Вызывает ModelingToolkit->InitializeAfterModeSetup()
1265 Записывает в EditorClosedEventHandle значение GEditor->OnEditorClose().AddUObject(this, &UMeshTerrainMode::OnEditorClosed)
```

<a id="sym-267374"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 569 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10502(const UObject* InputObject)
```

Лямбда AST · строки 569–590

```
568 Захват лямбды — []
570 Если (bAllowNonEditableTargets)
572   Возвращает true
577 Объявляет — const UActorComponent* ActorComp = Cast<UActorComponent>(InputObject);
578 Объявляет — const USceneComponent* SceneComp = Cast<USceneComponent>(ActorComp);
579 Объявляет — const USceneComponent* ParentSceneComp = SceneComp != nullptr ? SceneComp->GetAttachParent() : nullptr;
581 Если (ParentSceneComp != nullptr && ActorComp != nullptr && ParentSceneComp->GetOwner() != ActorComp->GetOwner())
583   Записывает в ParentSceneComp значение nullptr
585 Если (FComponentEditorUtils::CanEditComponentInstance(ActorComp, ParentSceneComp,/*bAllowUserContructionScript*/ true))
587   Возвращает true
589 Возвращает false
```

<a id="sym-267375"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 604 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10602(UInteractiveToolManager*, UInteractiveTool* Tool, EToolShutdownType ShutdownType)
```

Лямбда AST · строки 604–607

```
603 Захват лямбды — [this]
605 Вызывает GetInteractiveToolsContext()->EndTool(ShutdownType)
606 Возвращает true
```

<a id="sym-267376"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 659 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10702(AActor* Actor)
```

Лямбда AST · строки 659–664

```
658 Захват лямбды — [this]
660 Если (SceneSnappingManager)
662   Вызывает SceneSnappingManager->OnActorAdded(Actor, [](UPrimitiveComponent*) { return true; })
```

<a id="sym-267377"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10702::__anone93432c10802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 662 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10702::__anone93432c10802(UPrimitiveComponent*)
```

Лямбда AST · строки 662–662

```
662 Захват лямбды — []
662 Возвращает true
```

<a id="sym-267378"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 666 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10902(AActor* Actor)
```

Лямбда AST · строки 666–671

```
665 Захват лямбды — [this]
667 Если (SceneSnappingManager)
669   Вызывает SceneSnappingManager->OnActorRemoved(Actor)
```

<a id="sym-267379"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 683 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10a02(const FString& BaseName, const UWorld* TargetWorld, FString SuggestedFolder)
```

Лямбда AST · строки 683–685

```
682 Захват лямбды — []
684 Возвращает UE::MeshTerrain::GetNewAssetPathName(BaseName, TargetWorld, SuggestedFolder)
```

<a id="sym-267380"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 687 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10b02(const FCreateMeshObjectResult& CreatedInfo)
```

Лямбда AST · строки 687–703

```
686 Захват лямбды — [this]
688 Если (CreatedInfo.NewAsset != nullptr)
690   Вызывает UE::MeshTerrain::OnNewAssetCreated(CreatedInfo.NewAsset)
694   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(CreatedInfo.NewAsset))
696     Вызывает FStaticMeshSelector::SetAssetUnlockedOnCreation(StaticMesh)
699 Если ( UBrushComponent* BrushComponent = Cast<UBrushComponent>(CreatedInfo.NewComponent) )
701   Вызывает FVolumeSelector::SetComponentUnlockedOnCreation(BrushComponent)
```

<a id="sym-267381"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 705 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10c02(const FCreateTextureObjectResult& CreatedInfo)
```

Лямбда AST · строки 705–710

```
704 Захват лямбды — []
706 Если (CreatedInfo.NewAsset != nullptr)
708   Вызывает UE::MeshTerrain::OnNewAssetCreated(CreatedInfo.NewAsset)
```

<a id="sym-267382"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 712 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10d02(const FCreateMaterialObjectResult& CreatedInfo)
```

Лямбда AST · строки 712–717

```
711 Захват лямбды — []
713 Если (CreatedInfo.NewAsset != nullptr)
715   Вызывает UE::MeshTerrain::OnNewAssetCreated(CreatedInfo.NewAsset)
```

<a id="sym-267383"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 731 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10e02(TSharedPtr<FUICommandInfo> UICommand, FString&& ToolIdentifier, UAddPrimitiveToolBuilder::EMakeMeshShapeType ShapeTypeIn)
```

Лямбда AST · строки 731–735

```
728 Захват лямбды — [this]
732 Объявляет — auto AddPrimitiveToolBuilder = NewObject<UAddPrimitiveToolBuilder>();
733 Записывает в AddPrimitiveToolBuilder->ShapeType значение ShapeTypeIn
734 Вызывает RegisterTool(UICommand, ToolIdentifier, AddPrimitiveToolBuilder)
```

<a id="sym-267384"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 818 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10f02(const TSharedPtr<FUICommandInfo>& CommandInfo, const FString& ToolIdentifier, int32 BrushID, const TFunction<bool(UInteractiveToolManager*, EToolSide)>& CanExecuteAction = nullptr)
```

Лямбда AST · строки 818–845

```
816 Захват лямбды — [this, StylusAPI]
819 Объявляет — UE::MeshPartition::UHeightSculptToolBuilder* SculptBrushToolBuilder = NewObject<UE::MeshPartition::UHeightSculptToolBuilder>();
820 Записывает в SculptBrushToolBuilder->DefaultPrimaryBrushID значение BrushID
821 Записывает в SculptBrushToolBuilder->StylusAPI значение StylusAPI
822 Вызывает RegisterCustomTool( CommandInfo, ToolIdentifier, SculptBrushToolBuilder, // ExecuteAction [this, ToolIdentifier, BrushID](UInteractiveToolManager* ToolManager, EToolSide ToolSide) { if (ToolManager) { // If the active tool is a MeshPartition::UHeightSculptTool, change the active brush type instead of launching a new tool instance. if (UE::MeshPartition::UHeightSculptTool* BrushTool = ExactCast<UE::MeshPartition::UHeightSculptTool>(ToolManager->GetActiveTool(ToolSide))) { ToolManager->SelectActiveToolType(EToolSide::Left, ToolIdentifier); BrushTool->SetActiveBrushType(BrushID); LastToolIdentifier = ToolIdentifier; return true; } } return false; }, CanExecuteAction, nullptr // IsActionChecked )
```

<a id="sym-267385"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10f02::__anone93432c11002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 828 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c10f02::__anone93432c11002(UInteractiveToolManager* ToolManager, EToolSide ToolSide)
```

Лямбда AST · строки 828–841

```
827 Захват лямбды — [this, ToolIdentifier, BrushID]
829 Если (ToolManager)
832   Если (UE::MeshPartition::UHeightSculptTool* BrushTool = ExactCast<UE::MeshPartition::UHeightSculptTool>(ToolManager->GetActiveTool(ToolSide)))
834     Вызывает ToolManager->SelectActiveToolType(EToolSide::Left, ToolIdentifier)
835     Вызывает BrushTool->SetActiveBrushType(BrushID)
836     Записывает в LastToolIdentifier значение ToolIdentifier
837     Возвращает true
840 Возвращает false
```

<a id="sym-267386"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 866 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11102(UInteractiveToolManager* ToolManager, EToolSide ToolSide)
```

Лямбда AST · строки 866–897

```
865 Захват лямбды — []
867 Если (!ToolManager)
869   Возвращает false
871 Если (UMeshVertexSculptTool* BrushTool = ExactCast<UMeshVertexSculptTool>(ToolManager->GetActiveTool(ToolSide)))
873   Возвращает BrushTool->DoesTargetHaveSculptLayers()
876 Если (!ToolManager->CanActivateTool(ToolSide, TEXT("BeginSculptMeshEraseLayerTool")))
878   Возвращает false
880 Если (!ToolManager->GetContextQueriesAPI())
882   Возвращает false
885 Объявляет — FToolBuilderState BuilderState;
886 Вызывает ToolManager->GetContextQueriesAPI()->GetCurrentSelectionState(BuilderState)
888 Объявляет — int32 Count = ToolBuilderUtil::CountComponents(BuilderState, [](UActorComponent* Component) { if (IMeshSculptLayersManager* SculptLayersManager = Cast<IMeshSculptLayersManager>(Component)) { return SculptLayersManager->HasSculptLayers(); } return false; });
896 Возвращает Count == 1
```

<a id="sym-267387"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11102::__anone93432c11202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 889 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11102::__anone93432c11202(UActorComponent* Component)
```

Лямбда AST · строки 889–895

```
888 Захват лямбды — []
890 Если (IMeshSculptLayersManager* SculptLayersManager = Cast<IMeshSculptLayersManager>(Component))
892   Возвращает SculptLayersManager->HasSculptLayers()
894 Возвращает false
```

<a id="sym-267388"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1107 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11302(const TSharedPtr<FUICommandInfo>& CommandInfo, const FString& ToolIdentifier, const int32 ModifierTypeID)
```

Лямбда AST · строки 1107–1127

```
1106 Захват лямбды — [this]
1108 Объявляет — UE::MeshPartition::UPlaceModifierToolBuilder* PlaceModifierToolBuilder = NewObject<UE::MeshPartition::UPlaceModifierToolBuilder>();
1109 Записывает в PlaceModifierToolBuilder->DefaultModifierTypeID значение ModifierTypeID
1110 Вызывает RegisterCustomTool( CommandInfo, ToolIdentifier, PlaceModifierToolBuilder, // ExecuteAction [this, ToolIdentifier](UInteractiveToolManager* ToolManager, EToolSide ToolSide) { if (UInteractiveToolsContext* ToolContext = GetInteractiveToolsContext()) { ToolContext->StartTool(ToolSide, ToolIdentifier); ToolContext->EndTool(ToolSide, EToolShutdownType::Accept); } return false; }, nullptr, // CanExecuteAction nullptr // IsActionChecked )
```

<a id="sym-267389"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11302::__anone93432c11402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1116 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11302::__anone93432c11402(UInteractiveToolManager* ToolManager, EToolSide ToolSide)
```

Лямбда AST · строки 1116–1123

```
1115 Захват лямбды — [this, ToolIdentifier]
1117 Если (UInteractiveToolsContext* ToolContext = GetInteractiveToolsContext())
1119   Вызывает ToolContext->StartTool(ToolSide, ToolIdentifier)
1120   Вызывает ToolContext->EndTool(ToolSide, EToolShutdownType::Accept)
1122 Возвращает false
```

<a id="sym-267390"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1198 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11502(EMeshTerrainModeActionCommands Command)
```

Лямбда AST · строки 1198–1200

```
1198 Захват лямбды — [this]
1199 Вызывает ModelingModeShortcutRequested(Command)
```

<a id="sym-267391"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1222 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11602(UInteractiveToolManager* Manager, UInteractiveTool* Tool)
```

Лямбда AST · строки 1222–1233

```
1221 Захват лямбды — [this]
1223 Если (FEngineAnalytics::IsAvailable())
1225   Записывает в LastToolStartTimestamp значение FDateTime::UtcNow()
1227   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1228   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ToolName"), GetToolName(*Tool)))
1229   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), LastToolStartTimestamp.ToString()))
1231   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.ToolStarted"), Attributes)
```

<a id="sym-267392"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1237 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11702(UInteractiveToolManager* Manager, UInteractiveTool* Tool)
```

Лямбда AST · строки 1237–1250

```
1236 Захват лямбды — [this]
1238 Если (FEngineAnalytics::IsAvailable())
1240   Объявляет — const FDateTime Now = FDateTime::UtcNow();
1241   Объявляет — const FTimespan ToolUsageDuration = Now - LastToolStartTimestamp;
1243   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1244   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ToolName"), GetToolName(*Tool)))
1245   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), Now.ToString()))
1246   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Duration.Seconds"), static_cast<float>(ToolUsageDuration.GetTotalSeconds())))
1248   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.ToolEnded"), Attributes)
```

<a id="sym-267393"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1254 · function

```
UE::MeshTerrain::UMeshTerrainMode::Enter::__anone93432c11802(UObject*, FProperty*)
```

Лямбда AST · строки 1254–1256

```
1253 Захват лямбды — [this]
1255 Вызывает InitializeGeometrySelection()
```

<a id="sym-267394"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1268 · function

```
void UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor()
```

AST · строки 1268–1327

```
1270 Объявляет — IUVEditorModularFeature* UVEditorAPI = nullptr;
1273 Если (IModularFeatures::Get().IsModularFeatureAvailable(IUVEditorModularFeature::GetModularFeatureName()))
1275   Записывает в UVEditorAPI значение static_cast<IUVEditorModularFeature*>(IModularFeatures::Get().GetModularFeatureImplementation(IUVEditorModularFeature::GetModularFeatureName(), 0))
1278 Если (UVEditorAPI)
1280   Объявляет — const FMeshTerrainModeManagerCommands& ToolManagerCommands = FMeshTerrainModeManagerCommands::Get();
1281   Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
1282   Вызывает CommandList->MapAction(ToolManagerCommands.LaunchUVEditor, FExecuteAction::CreateLambda([this, UVEditorAPI]() { if (UVEditorAPI) { EToolsContextScope ToolScope = GetDefaultToolScope(); UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext(ToolScope); if (ensure(UseToolsContext != nullptr) == false) { return; } TArray<UObject*> SelectedActors, SelectedComponents; TArray<TObjectPtr<UObject>> SelectedObjects; UseToolsContext->GetParentEditorModeManager()->GetSelectedActors()->GetSelectedObjects(SelectedActors); UseToolsContext->GetParentEditorModeManager()->GetSelectedComponents()->GetSelectedObjects(SelectedComponents); SelectedObjects.Append(SelectedActors); SelectedObjects.Append(SelectedComponents); UVEditorAPI->LaunchUVEditor(SelectedObjects); } }), FCanExecuteAction::CreateLambda([this, UVEditorAPI]() { if (UVEditorAPI) { EToolsContextScope ToolScope = GetDefaultToolScope(); UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext(ToolScope); if (ensure(UseToolsContext != nullptr) == false) { return false; } TArray<UObject*> SelectedActors, SelectedComponents; TArray<TObjectPtr<UObject>> SelectedObjects; UseToolsContext->GetParentEditorModeManager()->GetSelectedActors()->GetSelectedObjects(SelectedActors); UseToolsContext->GetParentEditorModeManager()->GetSelectedComponents()->GetSelectedObjects(SelectedComponents); SelectedObjects.Append(SelectedActors); SelectedObjects.Append(SelectedComponents); return UVEditorAPI->CanLaunchUVEditor(SelectedObjects); } return false; }) )
```

<a id="sym-267395"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor::__anone93432c11902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1284 · function

```
UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor::__anone93432c11902()
```

Лямбда AST · строки 1284–1302

```
1283 Захват лямбды — [this, UVEditorAPI]
1285 Если (UVEditorAPI)
1287   Объявляет — EToolsContextScope ToolScope = GetDefaultToolScope();
1288   Объявляет — UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext(ToolScope);
1289   Если (ensure(UseToolsContext != nullptr) == false)
1291     Завершает вызов без значения
1294   Объявляет — TArray<UObject*> SelectedActors, SelectedComponents;
1295   Объявляет — TArray<TObjectPtr<UObject>> SelectedObjects;
1296   Вызывает UseToolsContext->GetParentEditorModeManager()->GetSelectedActors()->GetSelectedObjects(SelectedActors)
1297   Вызывает UseToolsContext->GetParentEditorModeManager()->GetSelectedComponents()->GetSelectedObjects(SelectedComponents)
1298   Вызывает SelectedObjects.Append(SelectedActors)
1299   Вызывает SelectedObjects.Append(SelectedComponents)
1300   Вызывает UVEditorAPI->LaunchUVEditor(SelectedObjects)
```

<a id="sym-267396"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor::__anone93432c11a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1304 · function

```
UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor::__anone93432c11a02()
```

Лямбда AST · строки 1304–1323

```
1303 Захват лямбды — [this, UVEditorAPI]
1305 Если (UVEditorAPI)
1307   Объявляет — EToolsContextScope ToolScope = GetDefaultToolScope();
1308   Объявляет — UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext(ToolScope);
1309   Если (ensure(UseToolsContext != nullptr) == false)
1311     Возвращает false
1314   Объявляет — TArray<UObject*> SelectedActors, SelectedComponents;
1315   Объявляет — TArray<TObjectPtr<UObject>> SelectedObjects;
1316   Вызывает UseToolsContext->GetParentEditorModeManager()->GetSelectedActors()->GetSelectedObjects(SelectedActors)
1317   Вызывает UseToolsContext->GetParentEditorModeManager()->GetSelectedComponents()->GetSelectedObjects(SelectedComponents)
1318   Вызывает SelectedObjects.Append(SelectedActors)
1319   Вызывает SelectedObjects.Append(SelectedComponents)
1320   Возвращает UVEditorAPI->CanLaunchUVEditor(SelectedObjects)
1322 Возвращает false
```

<a id="sym-267397"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1329 · function

```
void UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection()
```

AST · строки 1329–1709

```
1331 Объявляет — const UMeshTerrainModeSettings* ModelingModeSettings = GetDefault<UMeshTerrainModeSettings>();
1332 Объявляет — const bool bNewSelectionSystemEnabled = ModelingModeSettings->GetMeshSelectionsEnabled();
1333 Если (bNewSelectionSystemEnabled == bSelectionSystemEnabled)
1335   Завершает вызов без значения
1338 Если (bSelectionSystemEnabled)
1340   Вызывает ShutdownGeometrySelection()
1341   Завершает вызов без значения
1344 Объявляет — const UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetDefault<UMeshTerrainModeCustomizationSettings>();
1345 Объявляет — const FMeshTerrainModeManagerCommands& ToolManagerCommands = FMeshTerrainModeManagerCommands::Get();
1348 Записывает в SelectionManager значение NewObject<UGeometrySelectionManager>(GetToolManager())
1349 Вызывает SelectionManager->Initialize(GetInteractiveToolsContext(), GetToolManager()->GetContextTransactionsAPI())
1350 Вызывает SelectionManager->RegisterSelectorFactory(MakeUnique<FDynamicMeshComponentSelectorFactory>())
1351 Вызывает SelectionManager->RegisterSelectorFactory(MakeUnique<FBrushComponentSelectorFactory>())
1352 Вызывает SelectionManager->RegisterSelectorFactory(MakeUnique<FStaticMeshComponentSelectorFactory>())
1355 Вызывает GetInteractiveToolsContext()->ContextObjectStore->AddContextObject(SelectionManager)
1358 Записывает в SelectionInteraction значение NewObject<UMeshTerrainModeSelectionInteraction>(GetToolManager())
1359 Вызывает SelectionInteraction->Initialize(SelectionManager, [this]() { return GetGeometrySelectionChangesAllowed(); }, [this](const FInputDeviceRay& DeviceRay) { return TestForEditorGizmoHit(DeviceRay); })
1362 Вызывает GetInteractiveToolsContext()->InputRouter->RegisterSource(SelectionInteraction)
1364 Вызывает SelectionInteraction->OnTransformBegin.AddLambda([this]() { // Disable the SnappingManager while the SelectionInteraction is editing a mesh via transform gizmo SceneSnappingManager->PauseSceneGeometryUpdates(); // If the transform is happening via the gizmo numerical UI, then we can run into the same slate // throttling issues as tools. We need to continue receiving render/tick while user scrubs the slate values. FSlateThrottleManager::Get().DisableThrottle(true); })
1373 Вызывает SelectionInteraction->OnTransformEnd.AddLambda([this]() { FSlateThrottleManager::Get().DisableThrottle(false); SceneSnappingManager->UnPauseSceneGeometryUpdates(); })
1379 Объявляет — constexpr bool bAlwaysShowAllSelectionCommands = true;
1382 Объявляет — auto RegisterSelectionTool = [this, bAlwaysShowAllSelectionCommands](TSharedPtr<FUICommandInfo> UICommand, FString ToolIdentifier, UInteractiveToolBuilder* Builder, bool bRequiresActiveTarget, bool bRequiresSelection) { UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext(EToolsContextScope::EdMode); const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands(); UseToolsContext->ToolManager->RegisterToolType(ToolIdentifier, Builder); CommandList->MapAction(UICommand, FExecuteAction::CreateUObject(UseToolsContext, &UEdModeInteractiveToolsContext::StartTool, ToolIdentifier), FCanExecuteAction::CreateWeakLambda(UseToolsContext, [this, ToolIdentifier, UseToolsContext, bRequiresActiveTarget, bRequiresSelection, bAlwaysShowAllSelectionCommands]() { return ShouldToolStartBeAllowed(ToolIdentifier) && ( GetSelectionManager()->HasActiveTargets() || bRequiresActiveTarget == false) && ( GetSelectionManager()->HasSelection() || bRequiresSelection == false ) && ( GetSelectionManager()->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None || bAlwaysShowAllSelectionCommands ) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier); }), FIsActionChecked::CreateUObject(UseToolsContext, &UEdModeInteractiveToolsContext::IsToolActive, EToolSide::Mouse, ToolIdentifier), //FIsActionButtonVisible::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::HasSelection), FIsActionButtonVisible::CreateWeakLambda(UseToolsContext, [this, bRequiresActiveTarget, bRequiresSelection, bAlwaysShowAllSelectionCommands]() { return (bAlwaysShowAllSelectionCommands) ? true : ( ( GetSelectionManager()->HasActiveTargets() || bRequiresActiveTarget == false) && ( GetSelectionManager()->HasSelection() || bRequiresSelection == false ) && ( GetSelectionManager()->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None ) ); }), EUIActionRepeatMode::RepeatDisabled); RegisteredSelectionTools.Add(ToolIdentifier); };
1409 Вызывает RegisterSelectionTool(ToolManagerCommands.BeginSelectionAction_Extrude, TEXT("BeginSelectionExtrudeTool"), NewObject<UExtrudeMeshSelectionToolBuilder>(), true, true)
1410 Вызывает RegisterSelectionTool(ToolManagerCommands.BeginSelectionAction_Offset, TEXT("BeginSelectionOffsetTool"), NewObject<UOffsetMeshSelectionToolBuilder>(), true, true)
1412 Вызывает RegisterSelectionTool(ToolManagerCommands.BeginPolyModelTool_PolyEd, TEXT("BeginSelectionPolyEdTool"), NewObject<UEditMeshPolygonsSelectionModeToolBuilder>(), true, false)
1413 Вызывает RegisterSelectionTool(ToolManagerCommands.BeginPolyModelTool_TriSel, TEXT("BeginSelectionTriEdTool"), NewObject<UMeshSelectionToolBuilder>(), true, false)
1416 Объявляет — auto RegisterPolyModelActionTool = [&](EEditMeshPolygonsToolActions Action, TSharedPtr<FUICommandInfo> UICommand, FString StringName, bool bRequiresSelection) { UEditMeshPolygonsActionModeToolBuilder* ActionModeBuilder = NewObject<UEditMeshPolygonsActionModeToolBuilder>(); ActionModeBuilder->StartupAction = Action; RegisterSelectionTool(UICommand, StringName, ActionModeBuilder, true, bRequiresSelection); };
1422 Вызывает RegisterPolyModelActionTool(EEditMeshPolygonsToolActions::Inset, ToolManagerCommands.BeginPolyModelTool_Inset, TEXT("PolyEdit_Inset"), true)
1423 Вызывает RegisterPolyModelActionTool(EEditMeshPolygonsToolActions::Outset, ToolManagerCommands.BeginPolyModelTool_Outset, TEXT("PolyEdit_Outset"), true)
1424 Вызывает RegisterPolyModelActionTool(EEditMeshPolygonsToolActions::CutFaces, ToolManagerCommands.BeginPolyModelTool_CutFaces, TEXT("PolyEdit_CutFaces"), true)
1425 Вызывает RegisterPolyModelActionTool(EEditMeshPolygonsToolActions::InsertEdgeLoop, ToolManagerCommands.BeginPolyModelTool_InsertEdgeLoop, TEXT("PolyEdit_InsertEdgeLoop"), false)
1426 Вызывает RegisterPolyModelActionTool(EEditMeshPolygonsToolActions::ExtrudeEdges, ToolManagerCommands.BeginPolyModelTool_ExtrudeEdges, TEXT("PolyEdit_ExtrudeEdges"), true)
1427 Вызывает RegisterPolyModelActionTool(EEditMeshPolygonsToolActions::PushPull, ToolManagerCommands.BeginPolyModelTool_PushPull, TEXT("PolyEdit_PushPull"), true)
1428 Вызывает RegisterPolyModelActionTool(EEditMeshPolygonsToolActions::BevelAuto, ToolManagerCommands.BeginPolyModelTool_Bevel, TEXT("PolyEdit_Bevel"), true)
1433 Объявляет — auto RegisterSelectionMode = [this](UGeometrySelectionManager::EMeshTopologyMode TopoMode, UE::Geometry::EGeometryElementType ElementMode, TSharedPtr<FUICommandInfo> UICommand) { Toolkit->GetToolkitCommands()->MapAction(UICommand, FExecuteAction::CreateLambda([this, TopoMode, ElementMode]() { if ( GetToolManager() && GetToolManager()->GetContextTransactionsAPI() && GetSelectionManager() ) { GetToolManager()->GetContextTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ChangeSelectionMode", "Selection Mode")); GetSelectionManager()->SetMeshSelectionTypeAndMode(ElementMode, TopoMode, TopoMode != UGeometrySelectionManager::EMeshTopologyMode::None); GetToolManager()->GetContextTransactionsAPI()->EndUndoTransaction(); if (UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>()) { ModelingEditorSettings->LastMeshSelectionTopologyMode = static_cast<int>(TopoMode); ModelingEditorSettings->LastMeshSelectionElementType = static_cast<int>(ElementMode); ModelingEditorSettings->SaveConfig(); } } }), FCanExecuteAction::CreateLambda([this]() { // necessary due to Exit()->RemoveModelingModeViewportToolbarExtensions->UnregisterOwnerByName->RefreshAllWidgets on next tick // otherwise, this GetToolManager will cause crash because ModeToolsContext is null (after exit) if (!GetInteractiveToolsContext()) { return false; } return (GetToolManager() != nullptr && GetToolManager()->HasAnyActiveTool() == false) && GetMeshElementSelectionSystemEnabled() ? true : false; }), FIsActionChecked::CreateLambda([this, TopoMode, ElementMode]() { return (GetSelectionManager() != nullptr && GetSelectionManager()->GetMeshTopologyMode() == TopoMode && GetSelectionManager()->GetSelectionElementType() == ElementMode); }), EUIActionRepeatMode::RepeatDisabled); };
1463 Если (GetSelectionManager() != nullptr)
1465   Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::None, UGeometrySelectionManager::EGeometryElementType::Face, ToolManagerCommands.MeshSelectionModeAction_NoSelection)
1466   Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Triangle, UGeometrySelectionManager::EGeometryElementType::Face, ToolManagerCommands.MeshSelectionModeAction_MeshTriangles)
1467   Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Triangle, UGeometrySelectionManager::EGeometryElementType::Vertex, ToolManagerCommands.MeshSelectionModeAction_MeshVertices)
1468   Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Triangle, UGeometrySelectionManager::EGeometryElementType::Edge, ToolManagerCommands.MeshSelectionModeAction_MeshEdges)
1469   Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Polygroup, UGeometrySelectionManager::EGeometryElementType::Face, ToolManagerCommands.MeshSelectionModeAction_GroupFaces)
1470   Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Polygroup, UGeometrySelectionManager::EGeometryElementType::Vertex, ToolManagerCommands.MeshSelectionModeAction_GroupCorners)
1471   Вызывает RegisterSelectionMode(UGeometrySelectionManager::EMeshTopologyMode::Polygroup, UGeometrySelectionManager::EGeometryElementType::Edge, ToolManagerCommands.MeshSelectionModeAction_GroupEdges)
1476 Объявляет — auto MakeDragModeOptionAction = [this](EMeshTerrainModeSelectionInteraction_DragMode DragMode) { return FUIAction( FExecuteAction::CreateLambda([this, DragMode] { SelectionInteraction->SetActiveDragMode(DragMode); UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); ModelingEditorSettings->LastMeshSelectionDragMode = static_cast<int>(DragMode); ModelingEditorSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, DragMode]() { return SelectionInteraction->GetActiveDragMode() == DragMode; })); };
1493 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
1496 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionDragMode_None, MakeDragModeOptionAction(EMeshTerrainModeSelectionInteraction_DragMode::NoDragInteraction))
1498 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionDragMode_Path, MakeDragModeOptionAction(EMeshTerrainModeSelectionInteraction_DragMode::PathInteraction))
1503 Объявляет — FUIAction ToggleVolumesAction( FExecuteAction::CreateLambda([this] { bEnableVolumeElementSelection = !bEnableVolumeElementSelection; UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); ModelingEditorSettings->bLastMeshSelectionVolumeToggle = bEnableVolumeElementSelection; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bEnableVolumeElementSelection; }));
1516 Объявляет — FUIAction ToggleStaticMeshesAction( FExecuteAction::CreateLambda([this] { bEnableStaticMeshElementSelection = !bEnableStaticMeshElementSelection; UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); ModelingEditorSettings->bLastMeshSelectionStaticMeshToggle = bEnableStaticMeshElementSelection; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bEnableStaticMeshElementSelection; }));
1530 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionMeshTypes_Volumes, ToggleVolumesAction)
1531 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionMeshTypes_StaticMeshes, ToggleStaticMeshesAction)
1535 Объявляет — auto ToggleFromGeometryAction = [this](EMeshTerrainModeSelectionInteraction_LocalFrameMode LocalFrameMode) { return FUIAction( FExecuteAction::CreateLambda([this, LocalFrameMode] { SelectionInteraction->SetLocalFrameMode(LocalFrameMode); UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); ModelingEditorSettings->LastMeshSelectionLocalFrameMode = static_cast<int>(LocalFrameMode); ModelingEditorSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, LocalFrameMode]() { return (SelectionInteraction->GetLocalFrameMode() == LocalFrameMode); })); };
1552 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionLocalFrameMode_Geometry, ToggleFromGeometryAction(EMeshTerrainModeSelectionInteraction_LocalFrameMode::FromGeometry))
1554 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionLocalFrameMode_Object, ToggleFromGeometryAction( EMeshTerrainModeSelectionInteraction_LocalFrameMode::FromObject))
1558 Вызывает SelectionManager->SetSelectionColors(ModelingEditorSettings->UnselectedColor, ModelingEditorSettings->HoverOverSelectedColor, ModelingEditorSettings->HoverOverUnselectedColor, ModelingEditorSettings->GeometrySelectedColor, ModelingEditorSettings->GeometrySoftSelectedColor)
1561 Объявляет — auto RegisterSelectionCommand = [this, &CommandList](UGeometrySelectionEditCommand* Command, TSharedPtr<FUICommandInfo> UICommand, bool bAlwaysVisible) { ModelingModeCommands.Add(Command); CommandList->MapAction(UICommand, FExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::ExecuteSelectionCommand, Command), FCanExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), FIsActionChecked(), (bAlwaysVisible) ? FIsActionButtonVisible() : FIsActionButtonVisible::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), EUIActionRepeatMode::RepeatDisabled); };
1574 Вызывает RegisterSelectionCommand(NewObject<UDeleteGeometrySelectionCommand>(), ToolManagerCommands.BeginSelectionAction_Delete, bAlwaysShowAllSelectionCommands)
1575 Вызывает RegisterSelectionCommand(NewObject<UDisconnectGeometrySelectionCommand>(), ToolManagerCommands.BeginSelectionAction_Disconnect, bAlwaysShowAllSelectionCommands)
1576 Вызывает RegisterSelectionCommand(NewObject<URetriangulateGeometrySelectionCommand>(), ToolManagerCommands.BeginSelectionAction_Retriangulate, bAlwaysShowAllSelectionCommands)
1577 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand>(), ToolManagerCommands.BeginSelectionAction_SelectAll, true)
1578 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_Invert>(), ToolManagerCommands.BeginSelectionAction_Invert, true)
1579 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_ExpandToConnected>(), ToolManagerCommands.BeginSelectionAction_ExpandToConnected, true)
1580 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_InvertConnected>(), ToolManagerCommands.BeginSelectionAction_InvertConnected, true)
1581 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_Expand>(), ToolManagerCommands.BeginSelectionAction_Expand, true)
1582 Вызывает RegisterSelectionCommand(NewObject<UModifyGeometrySelectionCommand_Contract>(), ToolManagerCommands.BeginSelectionAction_Contract, true)
1585 Объявляет — FUIAction ToggleSelectionLocking( FExecuteAction::CreateLambda([this] { SelectionManager->SetCurrentTargetsLockState(!SelectionManager->GetAnyCurrentTargetsLocked()); }), FCanExecuteAction::CreateLambda([this] { return Toolkit.IsValid() && StaticCast<FMeshTerrainModeToolkit*>(Toolkit.Get())->IsInActiveTool() == false && SelectionManager->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None && SelectionManager->GetAnyCurrentTargetsLockable(); }), FIsActionChecked::CreateLambda([this]() { return SelectionManager->GetAnyCurrentTargetsLocked(); }) );
1602 Вызывает CommandList->MapAction(ToolManagerCommands.SelectionLocking, ToggleSelectionLocking)
1605 Вызывает GetToolManager()->OnToolEndedWithStatus.AddLambda([this](UInteractiveToolManager* Manager, UInteractiveTool* Tool, EToolShutdownType ShutdownType) { bool bCanRestore = (ShutdownType == EToolShutdownType::Cancel); if (IInteractiveToolManageGeometrySelectionAPI* ManageSelectionTool = Cast<IInteractiveToolManageGeometrySelectionAPI>(Tool)) { bCanRestore = bCanRestore || ManageSelectionTool->IsInputSelectionValidOnOutput(); } if (bCanRestore) { GetSelectionManager()->RestoreSavedSelection(); } else { GetSelectionManager()->DiscardSavedSelection(); } ensureMsgf(!GetSelectionManager()->HasSavedSelection(), TEXT("Selection manager's saved selection should be cleared on tool end.")); })
1626 Записывает в SelectionModifiedEventHandle значение GetModeManager()->GetSelectedActors()->SelectionChangedEvent.AddLambda( [this](const UObject* Object) { UpdateSelectionManagerOnEditorSelectionChange(); } )
1630 Если (GetSelectionManager())
1632   Объявляет — UE::Geometry::EGeometryElementType LastElementType = static_cast<UE::Geometry::EGeometryElementType>(ModelingEditorSettings->LastMeshSelectionElementType);
1633   Если (LastElementType == UE::Geometry::EGeometryElementType::Edge || LastElementType == UE::Geometry::EGeometryElementType::Face || LastElementType == UE::Geometry::EGeometryElementType::Vertex)
1635     Вызывает GetSelectionManager()->SetSelectionElementType(LastElementType)
1637   Объявляет — UGeometrySelectionManager::EMeshTopologyMode LastTopologyMode = static_cast<UGeometrySelectionManager::EMeshTopologyMode>(ModelingEditorSettings->LastMeshSelectionTopologyMode);
1638   Если (LastTopologyMode == UGeometrySelectionManager::EMeshTopologyMode::None || LastTopologyMode == UGeometrySelectionManager::EMeshTopologyMode::Triangle || LastTopologyMode == UGeometrySelectionManager::EMeshTopologyMode::Polygroup)
1640     Вызывает GetSelectionManager()->SetMeshTopologyMode(LastTopologyMode)
1643   Записывает в bEnableStaticMeshElementSelection значение ModelingEditorSettings->bLastMeshSelectionStaticMeshToggle
1644   Записывает в bEnableVolumeElementSelection значение ModelingEditorSettings->bLastMeshSelectionVolumeToggle
1646 Если ( SelectionInteraction )
1648   Объявляет — EMeshTerrainModeSelectionInteraction_DragMode LastDragMode = static_cast<EMeshTerrainModeSelectionInteraction_DragMode>(ModelingEditorSettings->LastMeshSelectionDragMode);
1649   Если ( LastDragMode == EMeshTerrainModeSelectionInteraction_DragMode::NoDragInteraction || LastDragMode == EMeshTerrainModeSelectionInteraction_DragMode::PathInteraction )
1651     Вызывает SelectionInteraction->SetActiveDragMode(LastDragMode)
1654   Объявляет — EMeshTerrainModeSelectionInteraction_LocalFrameMode LastLocalFrameMode = static_cast<EMeshTerrainModeSelectionInteraction_LocalFrameMode>(ModelingEditorSettings->LastMeshSelectionLocalFrameMode);
1656   Если ( LastLocalFrameMode == EMeshTerrainModeSelectionInteraction_LocalFrameMode::FromGeometry || LastLocalFrameMode == EMeshTerrainModeSelectionInteraction_LocalFrameMode::FromObject )
1658     Вызывает SelectionInteraction->SetLocalFrameMode(LastLocalFrameMode)
1663 Вызывает UpdateSelectionManagerOnEditorSelectionChange(true)
1669 Если (GlobalModelingWorldTeardownEventHandle.IsValid() == false)
1671   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
1672   Записывает в GlobalModelingWorldTeardownEventHandle значение LevelEditor.OnMapChanged().AddLambda([](UWorld* World, EMapChangeType ChangeType) { if (ChangeType == EMapChangeType::TearDownWorld) { FVolumeSelector::ResetUnlockedBrushComponents(); FStaticMeshSelector::ResetUnlockedStaticMeshAssets(); } })
1682 Записывает в BlueprintPreCompileHandle значение GEditor->OnBlueprintPreCompile().AddUObject(this, &UMeshTerrainMode::OnBlueprintPreCompile)
1688 Вызывает FWorldDelegates::PreLevelRemovedFromWorld.AddWeakLambda(this, [this](ULevel*, UWorld*) { // The ideal solution would be to just exit the mode, but we don't have a way to do that- we
		// can only request a mode switch on next tick.Since this is too late to prevent a crash, we
		// hand-clean up temporary actors here.
		if (SelectionInteraction)
		{
			SelectionInteraction->Shutdown();
		}

		// Since we're doing this hand-cleanup above, we could actually register to OnCurrentLevelChanged and // reinstate the temporary actors to stay in the mode. That seems a bit brittle, though, and there // is still some hope that we can someday exit the mode instead of having to keep track of what is // in danger of being garbage collected, so we might as well keep the workflow the same (i.e. exit // mode). GetModeManager()->ActivateDefaultMode(); })
1706 Вызывает PopulateModelingModeViewportToolbar("LevelEditor.ViewportToolbar", Toolkit->GetToolkitCommands())
1708 Записывает в bSelectionSystemEnabled значение true
```

<a id="sym-267398"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1360 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11b02()
```

Лямбда AST · строки 1360–1360

```
1360 Захват лямбды — [this]
1360 Возвращает GetGeometrySelectionChangesAllowed()
```

<a id="sym-267399"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1361 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11c02(const FInputDeviceRay& DeviceRay)
```

Лямбда AST · строки 1361–1361

```
1361 Захват лямбды — [this]
1361 Возвращает TestForEditorGizmoHit(DeviceRay)
```

<a id="sym-267400"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1365 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11d02()
```

Лямбда AST · строки 1365–1372

```
1364 Захват лямбды — [this]
1367 Вызывает SceneSnappingManager->PauseSceneGeometryUpdates()
1371 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
```

<a id="sym-267401"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1374 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11e02()
```

Лямбда AST · строки 1374–1377

```
1373 Захват лямбды — [this]
1375 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
1376 Вызывает SceneSnappingManager->UnPauseSceneGeometryUpdates()
```

<a id="sym-267402"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1383 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11f02(TSharedPtr<FUICommandInfo> UICommand, FString ToolIdentifier, UInteractiveToolBuilder* Builder, bool bRequiresActiveTarget, bool bRequiresSelection)
```

Лямбда AST · строки 1383–1406

```
1382 Захват лямбды — [this, bAlwaysShowAllSelectionCommands]
1384 Объявляет — UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext(EToolsContextScope::EdMode);
1385 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
1386 Вызывает UseToolsContext->ToolManager->RegisterToolType(ToolIdentifier, Builder)
1387 Вызывает CommandList->MapAction(UICommand, FExecuteAction::CreateUObject(UseToolsContext, &UEdModeInteractiveToolsContext::StartTool, ToolIdentifier), FCanExecuteAction::CreateWeakLambda(UseToolsContext, [this, ToolIdentifier, UseToolsContext, bRequiresActiveTarget, bRequiresSelection, bAlwaysShowAllSelectionCommands]() { return ShouldToolStartBeAllowed(ToolIdentifier) && ( GetSelectionManager()->HasActiveTargets() || bRequiresActiveTarget == false) && ( GetSelectionManager()->HasSelection() || bRequiresSelection == false ) && ( GetSelectionManager()->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None || bAlwaysShowAllSelectionCommands ) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier); }), FIsActionChecked::CreateUObject(UseToolsContext, &UEdModeInteractiveToolsContext::IsToolActive, EToolSide::Mouse, ToolIdentifier), //FIsActionButtonVisible::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::HasSelection), FIsActionButtonVisible::CreateWeakLambda(UseToolsContext, [this, bRequiresActiveTarget, bRequiresSelection, bAlwaysShowAllSelectionCommands]() { return (bAlwaysShowAllSelectionCommands) ? true : ( ( GetSelectionManager()->HasActiveTargets() || bRequiresActiveTarget == false) && ( GetSelectionManager()->HasSelection() || bRequiresSelection == false ) && ( GetSelectionManager()->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None ) ); }), EUIActionRepeatMode::RepeatDisabled)
1405 Вызывает RegisteredSelectionTools.Add(ToolIdentifier)
```

<a id="sym-267403"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11f02::__anone93432c12002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1389 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11f02::__anone93432c12002()
```

Лямбда AST · строки 1389–1395

```
1389 Захват лямбды — [this, ToolIdentifier, UseToolsContext, bRequiresActiveTarget, bRequiresSelection, bAlwaysShowAllSelectionCommands]
1390 Возвращает ShouldToolStartBeAllowed(ToolIdentifier) && ( GetSelectionManager()->HasActiveTargets() || bRequiresActiveTarget == false) && ( GetSelectionManager()->HasSelection() || bRequiresSelection == false ) && ( GetSelectionManager()->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None || bAlwaysShowAllSelectionCommands ) && UseToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier)
```

<a id="sym-267404"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11f02::__anone93432c12102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1398 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c11f02::__anone93432c12102()
```

Лямбда AST · строки 1398–1403

```
1398 Захват лямбды — [this, bRequiresActiveTarget, bRequiresSelection, bAlwaysShowAllSelectionCommands]
1399 Возвращает (bAlwaysShowAllSelectionCommands) ? true : ( ( GetSelectionManager()->HasActiveTargets() || bRequiresActiveTarget == false) && ( GetSelectionManager()->HasSelection() || bRequiresSelection == false ) && ( GetSelectionManager()->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None ) )
```

<a id="sym-267405"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1417 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12202(EEditMeshPolygonsToolActions Action, TSharedPtr<FUICommandInfo> UICommand, FString StringName, bool bRequiresSelection)
```

Лямбда AST · строки 1417–1421

```
1416 Захват лямбды — [&]
1418 Объявляет — UEditMeshPolygonsActionModeToolBuilder* ActionModeBuilder = NewObject<UEditMeshPolygonsActionModeToolBuilder>();
1419 Записывает в ActionModeBuilder->StartupAction значение Action
1420 Вызывает RegisterSelectionTool(UICommand, StringName, ActionModeBuilder, true, bRequiresSelection)
```

<a id="sym-267406"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1434 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302(UGeometrySelectionManager::EMeshTopologyMode TopoMode, UE::Geometry::EGeometryElementType ElementMode, TSharedPtr<FUICommandInfo> UICommand)
```

Лямбда AST · строки 1434–1462

```
1433 Захват лямбды — [this]
1435 Вызывает Toolkit->GetToolkitCommands()->MapAction(UICommand, FExecuteAction::CreateLambda([this, TopoMode, ElementMode]() { if ( GetToolManager() && GetToolManager()->GetContextTransactionsAPI() && GetSelectionManager() ) { GetToolManager()->GetContextTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ChangeSelectionMode", "Selection Mode")); GetSelectionManager()->SetMeshSelectionTypeAndMode(ElementMode, TopoMode, TopoMode != UGeometrySelectionManager::EMeshTopologyMode::None); GetToolManager()->GetContextTransactionsAPI()->EndUndoTransaction(); if (UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>()) { ModelingEditorSettings->LastMeshSelectionTopologyMode = static_cast<int>(TopoMode); ModelingEditorSettings->LastMeshSelectionElementType = static_cast<int>(ElementMode); ModelingEditorSettings->SaveConfig(); } } }), FCanExecuteAction::CreateLambda([this]() { // necessary due to Exit()->RemoveModelingModeViewportToolbarExtensions->UnregisterOwnerByName->RefreshAllWidgets on next tick // otherwise, this GetToolManager will cause crash because ModeToolsContext is null (after exit) if (!GetInteractiveToolsContext()) { return false; } return (GetToolManager() != nullptr && GetToolManager()->HasAnyActiveTool() == false) && GetMeshElementSelectionSystemEnabled() ? true : false; }), FIsActionChecked::CreateLambda([this, TopoMode, ElementMode]() { return (GetSelectionManager() != nullptr && GetSelectionManager()->GetMeshTopologyMode() == TopoMode && GetSelectionManager()->GetSelectionElementType() == ElementMode); }), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-267407"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302::__anone93432c12402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1436 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302::__anone93432c12402()
```

Лямбда AST · строки 1436–1449

```
1436 Захват лямбды — [this, TopoMode, ElementMode]
1437 Если ( GetToolManager() && GetToolManager()->GetContextTransactionsAPI() && GetSelectionManager() )
1439   Вызывает GetToolManager()->GetContextTransactionsAPI()->BeginUndoTransaction(LOCTEXT("ChangeSelectionMode", "Selection Mode"))
1440   Вызывает GetSelectionManager()->SetMeshSelectionTypeAndMode(ElementMode, TopoMode, TopoMode != UGeometrySelectionManager::EMeshTopologyMode::None)
1441   Вызывает GetToolManager()->GetContextTransactionsAPI()->EndUndoTransaction()
1442   Если (UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>())
1444     Записывает в ModelingEditorSettings->LastMeshSelectionTopologyMode значение static_cast<int>(TopoMode)
1445     Записывает в ModelingEditorSettings->LastMeshSelectionElementType значение static_cast<int>(ElementMode)
1446     Вызывает ModelingEditorSettings->SaveConfig()
```

<a id="sym-267408"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302::__anone93432c12502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1451 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302::__anone93432c12502()
```

Лямбда AST · строки 1451–1459

```
1450 Захват лямбды — [this]
1454 Если (!GetInteractiveToolsContext())
1456   Возвращает false
1458 Возвращает (GetToolManager() != nullptr && GetToolManager()->HasAnyActiveTool() == false) && GetMeshElementSelectionSystemEnabled() ? true : false
```

<a id="sym-267409"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302::__anone93432c12602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1460 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12302::__anone93432c12602()
```

Лямбда AST · строки 1460–1460

```
1460 Захват лямбды — [this, TopoMode, ElementMode]
1460 Возвращает (GetSelectionManager() != nullptr && GetSelectionManager()->GetMeshTopologyMode() == TopoMode && GetSelectionManager()->GetSelectionElementType() == ElementMode)
```

<a id="sym-267410"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1477 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12702(EMeshTerrainModeSelectionInteraction_DragMode DragMode)
```

Лямбда AST · строки 1477–1491

```
1476 Захват лямбды — [this]
1478 Возвращает FUIAction( FExecuteAction::CreateLambda([this, DragMode] { SelectionInteraction->SetActiveDragMode(DragMode); UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); ModelingEditorSettings->LastMeshSelectionDragMode = static_cast<int>(DragMode); ModelingEditorSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, DragMode]() { return SelectionInteraction->GetActiveDragMode() == DragMode; }))
```

<a id="sym-267411"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12702::__anone93432c12802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1480 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12702::__anone93432c12802
```

Лямбда AST · строки 1480–1485

```
1479 Захват лямбды — [this, DragMode]
1481 Вызывает SelectionInteraction->SetActiveDragMode(DragMode)
1482 Объявляет — UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1483 Записывает в ModelingEditorSettings->LastMeshSelectionDragMode значение static_cast<int>(DragMode)
1484 Вызывает ModelingEditorSettings->SaveConfig()
```

<a id="sym-267412"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12702::__anone93432c12902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1488 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12702::__anone93432c12902()
```

Лямбда AST · строки 1488–1490

```
1487 Захват лямбды — [this, DragMode]
1489 Возвращает SelectionInteraction->GetActiveDragMode() == DragMode
```

<a id="sym-267413"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1505 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12a02
```

Лямбда AST · строки 1505–1510

```
1504 Захват лямбды — [this]
1506 Записывает в bEnableVolumeElementSelection значение !bEnableVolumeElementSelection
1508 Объявляет — UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1509 Записывает в ModelingEditorSettings->bLastMeshSelectionVolumeToggle значение bEnableVolumeElementSelection
```

<a id="sym-267414"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1513 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12b02()
```

Лямбда AST · строки 1513–1515

```
1512 Захват лямбды — [this]
1514 Возвращает bEnableVolumeElementSelection
```

<a id="sym-267415"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1518 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12c02
```

Лямбда AST · строки 1518–1522

```
1517 Захват лямбды — [this]
1518 Записывает в bEnableStaticMeshElementSelection значение !bEnableStaticMeshElementSelection
1520 Объявляет — UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1521 Записывает в ModelingEditorSettings->bLastMeshSelectionStaticMeshToggle значение bEnableStaticMeshElementSelection
```

<a id="sym-267416"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1525 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12d02()
```

Лямбда AST · строки 1525–1527

```
1524 Захват лямбды — [this]
1526 Возвращает bEnableStaticMeshElementSelection
```

<a id="sym-267417"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1536 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12e02(EMeshTerrainModeSelectionInteraction_LocalFrameMode LocalFrameMode)
```

Лямбда AST · строки 1536–1550

```
1535 Захват лямбды — [this]
1537 Возвращает FUIAction( FExecuteAction::CreateLambda([this, LocalFrameMode] { SelectionInteraction->SetLocalFrameMode(LocalFrameMode); UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); ModelingEditorSettings->LastMeshSelectionLocalFrameMode = static_cast<int>(LocalFrameMode); ModelingEditorSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, LocalFrameMode]() { return (SelectionInteraction->GetLocalFrameMode() == LocalFrameMode); }))
```

<a id="sym-267418"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12e02::__anone93432c12f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1539 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12e02::__anone93432c12f02
```

Лямбда AST · строки 1539–1544

```
1538 Захват лямбды — [this, LocalFrameMode]
1540 Вызывает SelectionInteraction->SetLocalFrameMode(LocalFrameMode)
1541 Объявляет — UMeshTerrainModeCustomizationSettings* ModelingEditorSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1542 Записывает в ModelingEditorSettings->LastMeshSelectionLocalFrameMode значение static_cast<int>(LocalFrameMode)
1543 Вызывает ModelingEditorSettings->SaveConfig()
```

<a id="sym-267419"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12e02::__anone93432c13002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1547 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c12e02::__anone93432c13002()
```

Лямбда AST · строки 1547–1549

```
1546 Захват лямбды — [this, LocalFrameMode]
1548 Возвращает (SelectionInteraction->GetLocalFrameMode() == LocalFrameMode)
```

<a id="sym-267420"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1562 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13102(UGeometrySelectionEditCommand* Command, TSharedPtr<FUICommandInfo> UICommand, bool bAlwaysVisible)
```

Лямбда AST · строки 1562–1571

```
1561 Захват лямбды — [this, &CommandList]
1563 Вызывает ModelingModeCommands.Add(Command)
1564 Вызывает CommandList->MapAction(UICommand, FExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::ExecuteSelectionCommand, Command), FCanExecuteAction::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), FIsActionChecked(), (bAlwaysVisible) ? FIsActionButtonVisible() : FIsActionButtonVisible::CreateUObject(GetSelectionManager(), &UGeometrySelectionManager::CanExecuteSelectionCommand, Command), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-267421"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1587 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13202
```

Лямбда AST · строки 1587–1589

```
1586 Захват лямбды — [this]
1588 Вызывает SelectionManager->SetCurrentTargetsLockState(!SelectionManager->GetAnyCurrentTargetsLocked())
```

<a id="sym-267422"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1591 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13302
```

Лямбда AST · строки 1591–1596

```
1590 Захват лямбды — [this]
1592 Возвращает Toolkit.IsValid() && StaticCast<FMeshTerrainModeToolkit*>(Toolkit.Get())->IsInActiveTool() == false && SelectionManager->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None && SelectionManager->GetAnyCurrentTargetsLockable()
```

<a id="sym-267423"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1598 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13402()
```

Лямбда AST · строки 1598–1600

```
1597 Захват лямбды — [this]
1599 Возвращает SelectionManager->GetAnyCurrentTargetsLocked()
```

<a id="sym-267424"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1606 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13502(UInteractiveToolManager* Manager, UInteractiveTool* Tool, EToolShutdownType ShutdownType)
```

Лямбда AST · строки 1606–1621

```
1605 Захват лямбды — [this]
1607 Объявляет — bool bCanRestore = (ShutdownType == EToolShutdownType::Cancel);
1608 Если (IInteractiveToolManageGeometrySelectionAPI* ManageSelectionTool = Cast<IInteractiveToolManageGeometrySelectionAPI>(Tool))
1610   Записывает в bCanRestore значение bCanRestore || ManageSelectionTool->IsInputSelectionValidOnOutput()
1612 Если (bCanRestore)
1614   Вызывает GetSelectionManager()->RestoreSavedSelection()
1616 Иначе
1618   Вызывает GetSelectionManager()->DiscardSavedSelection()
1620 Вызывает ensureMsgf(!GetSelectionManager()->HasSavedSelection(), TEXT("Selection manager's saved selection should be cleared on tool end."))
```

<a id="sym-267425"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1627 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13602(const UObject* Object)
```

Лямбда AST · строки 1627–1627

```
1627 Захват лямбды — [this]
1627 Вызывает UpdateSelectionManagerOnEditorSelectionChange()
```

<a id="sym-267426"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1673 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13702(UWorld* World, EMapChangeType ChangeType)
```

Лямбда AST · строки 1673–1679

```
1672 Захват лямбды — []
1674 Если (ChangeType == EMapChangeType::TearDownWorld)
1676   Вызывает FVolumeSelector::ResetUnlockedBrushComponents()
1677   Вызывает FStaticMeshSelector::ResetUnlockedStaticMeshAssets()
```

<a id="sym-267427"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1688 · function

```
UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection::__anone93432c13802(ULevel*, UWorld*)
```

Лямбда AST · строки 1688–1703

```
1688 Захват лямбды — [this]
1692 Если (SelectionInteraction)
1694   Вызывает SelectionInteraction->Shutdown()
1702 Вызывает GetModeManager()->ActivateDefaultMode()
```

<a id="sym-267428"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShutdownGeometrySelection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1711 · function

```
void UE::MeshTerrain::UMeshTerrainMode::ShutdownGeometrySelection()
```

AST · строки 1711–1767

```
1714 Вызывает RemoveModelingModeViewportToolbarExtensions()
1716 Вызывает FWorldDelegates::PreLevelRemovedFromWorld.RemoveAll(this)
1717 Если (BlueprintPreCompileHandle.IsValid())
1719   Вызывает GEditor->OnBlueprintPreCompile().Remove(BlueprintPreCompileHandle)
1723 Если (SelectionInteraction != nullptr)
1725   Вызывает SelectionInteraction->Shutdown()
1726   Вызывает GetInteractiveToolsContext()->InputRouter->DeregisterSource(SelectionInteraction)
1727   Записывает в SelectionInteraction значение nullptr
1731 Если (SelectionModifiedEventHandle.IsValid() && UObjectInitialized() && GetModeManager() && ( GetModeManager()->GetSelectedActors() != nullptr) )
1734   Вызывает GetModeManager()->GetSelectedActors()->SelectionChangedEvent.Remove(SelectionModifiedEventHandle)
1738 Если (UInteractiveTool* ActiveTool = GetToolManager()->GetActiveTool(EToolSide::Left))
1740   Если (Cast<IInteractiveToolExclusiveToolAPI>(ActiveTool))
1742     Вызывает GetToolManager()->DeactivateTool(EToolSide::Left, EToolShutdownType::Cancel)
1748 Если (SelectionManager != nullptr)
1750   Вызывает SelectionManager->OnSelectionModified.Remove(SelectionManager_SelectionModifiedHandle)
1751   Вызывает SelectionManager->ClearSelection()
1752   Вызывает SelectionManager->Shutdown()
1755   Вызывает GetInteractiveToolsContext()->ContextObjectStore->RemoveContextObject(SelectionManager)
1757   Записывает в SelectionManager значение nullptr
1761 Перебор — for (const FString& RegisteredTool : RegisteredSelectionTools)
1763   Вызывает GetToolManager()->UnregisterToolType(RegisteredTool)
1766 Записывает в bSelectionSystemEnabled значение false
```

<a id="sym-267429"></a>

## UE::MeshTerrain::UMeshTerrainMode::Exit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1770 · function

```
void UE::MeshTerrain::UMeshTerrainMode::Exit()
```

AST · строки 1770–1828

```
1772 Вызывает ShutdownGeometrySelection()
1778 Если (FEngineAnalytics::IsAvailable())
1780   Объявляет — const FTimespan ModeUsageDuration = FDateTime::UtcNow() - LastModeStartTimestamp;
1782   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1783   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
1784   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Duration.Seconds"), static_cast<float>(ModeUsageDuration.GetTotalSeconds())))
1786   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.Exit"), Attributes)
1789 Вызывает UMeshTerrainModeHostCustomizationAPI::Deregister(GetInteractiveToolsContext())
1796 Вызывает LevelObjectsObserver->Shutdown()
1797 Вызывает LevelObjectsObserver.Reset()
1798 Вызывает UE::Geometry::DeregisterSceneSnappingManager(GetInteractiveToolsContext())
1799 Записывает в SceneSnappingManager значение nullptr
1803 Объявляет — UEditorModelingObjectsCreationAPI* ObjectCreationAPI = UEditorModelingObjectsCreationAPI::Find(GetInteractiveToolsContext());
1804 Если (ObjectCreationAPI)
1806   Вызывает ObjectCreationAPI->GetNewAssetPathNameCallback.Unbind()
1807   Вызывает ObjectCreationAPI->OnModelingMeshCreated.Remove(MeshCreatedEventHandle)
1808   Вызывает ObjectCreationAPI->OnModelingTextureCreated.Remove(TextureCreatedEventHandle)
1809   Вызывает ObjectCreationAPI->OnModelingMaterialCreated.Remove(MaterialCreatedEventHandle)
1813 Вызывает FMeshTerrainModeActionCommands::UnRegisterCommandBindings(Toolkit->GetToolkitCommands())
1816 Вызывает ConfigureRealTimeViewportsOverride(false)
1819 Вызывает GetInteractiveToolsContext()->SetEnableRenderingDuringHitProxyPass(true)
1822 Вызывает LastTargetComponents.Empty()
1823 Вызывает LastToolIdentifier.Empty()
1824 Записывает в LastSubmodeName значение NAME_None
1827 Вызывает UEdMode::Exit()
```

<a id="sym-267430"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnEditorClosed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1830 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnEditorClosed()
```

AST · строки 1830–1859

```
1835 Если (SelectionManager != nullptr)
1837   Вызывает SelectionManager->ClearSelection()
1838   Вызывает SelectionManager->ClearActiveTargets()
1841 Если (GetModeManager() != nullptr && GetInteractiveToolsContext() != nullptr && GetToolManager() != nullptr && GetToolManager()->HasAnyActiveTool())
1846   Вызывает GetToolManager()->DeactivateTool(EToolSide::Mouse, EToolShutdownType::Cancel)
1849 Если (EditorClosedEventHandle.IsValid() && GEditor)
1851   Вызывает GEditor->OnEditorClose().Remove(EditorClosedEventHandle)
1855 Если (Toolkit.IsValid())
1857   Вызывает static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get())->DisconnectStylusStateProviderAPI()
```

<a id="sym-267431"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnBlueprintPreCompile

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1862 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

AST · строки 1862–1875

```
1870 Если (SelectionManager != nullptr)
1872   Вызывает SelectionManager->ClearSelection()
1873   Вызывает SelectionManager->ClearActiveTargets()
```

<a id="sym-267432"></a>

## UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1877 · function

```
void UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar(const FName InMenuName,const TSharedPtr<const FUICommandList> & InCommandList)
```

AST · строки 1877–1992

```
1879 Объявляет — using namespace MeshTerrainModeLocals;
1881 Объявляет — FToolMenuOwnerScoped ScopeOwner(MeshTerrainModeOwnerName);
1882 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(InMenuName);
1885 Объявляет — FToolMenuSection& MeshElementSelectionMenu = Menu->FindOrAddSection("Left");
1886 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Mesh Element Selection", LOCTEXT("MeshElementSelectionSubmenuLabel", "Mesh Element Selection"), LOCTEXT("MeshElementSelectionSubmenuTooltip", "Mesh Element Selection settings in the viewport"), FNewToolMenuDelegate::CreateLambda([ WeakCommandList = InCommandList.ToWeakPtr()](UToolMenu* Submenu) -> void { FToolMenuSection& MeshElementSelectionOptionsSection = Submenu->FindOrAddSection("Element Selection", LOCTEXT("ElementSelectionLabel", "Element Selection")); if (const TSharedPtr<const FUICommandList>& CommandList = WeakCommandList.Pin()) { auto CreateToolMenuEntry = [&CommandList, &MeshElementSelectionOptionsSection](const TSharedPtr<FUICommandInfo>& Command) { FToolMenuEntry MESMode = FToolMenuEntry::InitMenuEntryWithCommandList( Command, CommandList ); MESMode.SetShowInToolbarTopLevel(true); // add button to toolbar MeshElementSelectionOptionsSection.AddEntry(MESMode); }; // add all Mesh Element Selection modes CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_NoSelection); MeshElementSelectionOptionsSection.AddSeparator(NAME_None); CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshVertices); CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshEdges); CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshTriangles); MeshElementSelectionOptionsSection.AddSeparator(NAME_None); CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupCorners); CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupEdges); CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupFaces); // Section for Selection Edits { FToolMenuSection& SelectionEditsSection = Submenu->FindOrAddSection("SelectionEdits", LOCTEXT("SelectionEditsLabel", "Selection Edits")); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_SelectAll, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_ExpandToConnected, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Invert, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_InvertConnected, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Expand, CommandList)); SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Contract, CommandList)); } // Section for Drag Mode setting { FToolMenuSection& DragModeSection = Submenu->FindOrAddSection("Drag Mode", LOCTEXT("DragModeLabel", "Drag Mode")); DragModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionDragMode_None, CommandList)); DragModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionDragMode_Path, CommandList)); } // Section for Mesh Types { FToolMenuSection& MeshTypesSection = Submenu->FindOrAddSection("Selectable Mesh Types", LOCTEXT("SelectableMeshTypesLabel", "Selectable Mesh Types")); MeshTypesSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionMeshTypes_Volumes, CommandList)); MeshTypesSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionMeshTypes_StaticMeshes, CommandList)); } // Section for Local Frame Mode setting { FToolMenuSection& LocalFrameModeSection = Submenu->FindOrAddSection("Local Frame Mode", LOCTEXT("LocalFrameModeLabel", "Local Frame Mode")); LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionLocalFrameMode_Geometry, CommandList)); LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionLocalFrameMode_Object, CommandList)); } // Section for locking/unlocking target { FToolMenuSection& LockingSection = Submenu->FindOrAddSection("Locking Section", FText()); LockingSection.AddSeparator(NAME_None); LockingSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionLocking, CommandList)); } } }) );
1987 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 950
1988 Записывает в Entry.ToolBarData.LabelOverride значение FText()
1989 Записывает в Entry.InsertPosition значение FToolMenuInsert("Transform", EToolMenuInsertType::After)
1990 Записывает в Entry.Icon значение FSlateIcon(FMeshTerrainModeStyle::GetStyleSetName(), "MeshTerrainModeManagerCommands.MeshElementSelection")
1991 Вызывает MeshElementSelectionMenu.AddEntry(Entry)
```

<a id="sym-267433"></a>

## UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar::__anone93432c13902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1891 · function

```
void UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar::__anone93432c13902(UToolMenu* Submenu)
```

Лямбда AST · строки 1891–1984

```
1890 Захват лямбды — [ WeakCommandList = InCommandList.ToWeakPtr()]
1892 Объявляет — FToolMenuSection& MeshElementSelectionOptionsSection = Submenu->FindOrAddSection("Element Selection", LOCTEXT("ElementSelectionLabel", "Element Selection"));
1894 Если (const TSharedPtr<const FUICommandList>& CommandList = WeakCommandList.Pin())
1896   Объявляет — auto CreateToolMenuEntry = [&CommandList, &MeshElementSelectionOptionsSection](const TSharedPtr<FUICommandInfo>& Command) { FToolMenuEntry MESMode = FToolMenuEntry::InitMenuEntryWithCommandList( Command, CommandList ); MESMode.SetShowInToolbarTopLevel(true); // add button to toolbar MeshElementSelectionOptionsSection.AddEntry(MESMode); };
1903   Вызывает CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_NoSelection)
1904   Вызывает MeshElementSelectionOptionsSection.AddSeparator(NAME_None)
1905   Вызывает CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshVertices)
1906   Вызывает CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshEdges)
1907   Вызывает CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_MeshTriangles)
1908   Вызывает MeshElementSelectionOptionsSection.AddSeparator(NAME_None)
1909   Вызывает CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupCorners)
1910   Вызывает CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupEdges)
1911   Вызывает CreateToolMenuEntry(FMeshTerrainModeManagerCommands::Get().MeshSelectionModeAction_GroupFaces)
1915   Объявляет — FToolMenuSection& SelectionEditsSection = Submenu->FindOrAddSection("SelectionEdits", LOCTEXT("SelectionEditsLabel", "Selection Edits"));
1917   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_SelectAll, CommandList))
1920   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_ExpandToConnected, CommandList))
1923   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Invert, CommandList))
1926   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_InvertConnected, CommandList))
1929   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Expand, CommandList))
1932   Вызывает SelectionEditsSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().BeginSelectionAction_Contract, CommandList))
1939   Объявляет — FToolMenuSection& DragModeSection = Submenu->FindOrAddSection("Drag Mode", LOCTEXT("DragModeLabel", "Drag Mode"));
1941   Вызывает DragModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionDragMode_None, CommandList))
1944   Вызывает DragModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionDragMode_Path, CommandList))
1951   Объявляет — FToolMenuSection& MeshTypesSection = Submenu->FindOrAddSection("Selectable Mesh Types", LOCTEXT("SelectableMeshTypesLabel", "Selectable Mesh Types"));
1953   Вызывает MeshTypesSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionMeshTypes_Volumes, CommandList))
1956   Вызывает MeshTypesSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionMeshTypes_StaticMeshes, CommandList))
1963   Объявляет — FToolMenuSection& LocalFrameModeSection = Submenu->FindOrAddSection("Local Frame Mode", LOCTEXT("LocalFrameModeLabel", "Local Frame Mode"));
1965   Вызывает LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionLocalFrameMode_Geometry, CommandList))
1968   Вызывает LocalFrameModeSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionLocalFrameMode_Object, CommandList))
1975   Объявляет — FToolMenuSection& LockingSection = Submenu->FindOrAddSection("Locking Section", FText());
1977   Вызывает LockingSection.AddSeparator(NAME_None)
1978   Вызывает LockingSection.AddEntry( FToolMenuEntry::InitMenuEntryWithCommandList( FMeshTerrainModeManagerCommands::Get().SelectionLocking, CommandList))
```

<a id="sym-267434"></a>

## UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar::__anone93432c13902::__anone93432c13a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1897 · function

```
UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar::__anone93432c13902::__anone93432c13a02(const TSharedPtr<FUICommandInfo>& Command)
```

Лямбда AST · строки 1897–1901

```
1896 Захват лямбды — [&CommandList, &MeshElementSelectionOptionsSection]
1898 Объявляет — FToolMenuEntry MESMode = FToolMenuEntry::InitMenuEntryWithCommandList( Command, CommandList );
1899 Вызывает MESMode.SetShowInToolbarTopLevel(true)
1900 Вызывает MeshElementSelectionOptionsSection.AddEntry(MESMode)
```

<a id="sym-267435"></a>

## UE::MeshTerrain::UMeshTerrainMode::RemoveModelingModeViewportToolbarExtensions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1994 · function

```
void UE::MeshTerrain::UMeshTerrainMode::RemoveModelingModeViewportToolbarExtensions()
```

AST · строки 1994–1997

```
1996 Вызывает UToolMenus::Get()->UnregisterOwnerByName(MeshTerrainModeLocals::MeshTerrainModeOwnerName)
```

<a id="sym-267436"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShowPressureSensitivityControls

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 1999 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::ShowPressureSensitivityControls() const
```

AST · строки 1999–2009

```
2001 Если (const FMeshTerrainModeToolkit* const ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get()))
2003   Если (ModeToolkit->StylusInputHandler)
2005     Возвращает ModeToolkit->StylusInputHandler->AnyContextSupportsPressure()
2008 Возвращает false
```

<a id="sym-267437"></a>

## UE::MeshTerrain::UMeshTerrainMode::CreateVSculptToolWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2011 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::CreateVSculptToolWidgets(FProperty * Prop,UObject * PropListOwner,TArray<UE::MeshTerrain::FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const UE::MeshTerrain::EQuickPropertyDisplay DisplayType)
```

AST · строки 2011–2041

```
2014 Если (Prop->GetFName() == FName("BrushSize"))
2016   Возвращает UE::MeshTerrain::CreateBrushSizeToggleWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType, FIsActionButtonVisible::CreateUObject(this, &UMeshTerrainMode::ShowPressureSensitivityControls))
2019 Если (Prop->GetFName() == FName("PrimaryFalloffType"))
2021   Возвращает UE::MeshTerrain::CreateFalloffWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType)
2023 Если (Prop->GetFName() == FName("Alpha"))
2025   Возвращает UE::MeshTerrain::CreateAlphaWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType)
2027 Если (Prop->GetFName() == FName("Strength"))
2029   Возвращает UE::MeshTerrain::CreateStrengthWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType, FIsActionButtonVisible::CreateUObject(this, &UMeshTerrainMode::ShowPressureSensitivityControls))
2032 Если (Prop->GetFName() == FName("bAllowEditorGizmo"))
2034   Возвращает UE::MeshTerrain::CreateEditorGizmoToggleWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType)
2036 Если (Prop->GetFName() == FName("bShowGizmo"))
2038   Возвращает UE::MeshTerrain::CreateShowGizmoToggleWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType)
2040 Возвращает false
```

<a id="sym-267438"></a>

## UE::MeshTerrain::UMeshTerrainMode::CreatePaintWeightsToolWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2043 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::CreatePaintWeightsToolWidgets(FProperty * Prop,UObject * PropListOwner,TArray<UE::MeshTerrain::FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const UE::MeshTerrain::EQuickPropertyDisplay DisplayType)
```

AST · строки 2043–2056

```
2046 Если (Prop->GetFName() == FName("BrushRadius"))
2048   Возвращает UE::MeshTerrain::CreateBrushRadiusWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType)
2050 Если (Prop->GetFName() == FName("BrushSize"))
2052   Возвращает UE::MeshTerrain::CreateBrushSizeWidget(Prop, PropListOwner, WidgetsToAdd, Tool, DisplayType, FIsActionButtonVisible::CreateUObject(this, &UMeshTerrainMode::ShowPressureSensitivityControls))
2055 Возвращает false
```

<a id="sym-267439"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolsContextRender

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2058 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolsContextRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2058–2074

```
2060 Если (SelectionInteraction)
2062   Вызывает SelectionInteraction->Render(RenderAPI)
2066   Вызывает SelectionInteraction->ApplyPendingTransformInteractions()
2069 Если (GetSelectionManager())
2072   Вызывает GetSelectionManager()->DebugRender(RenderAPI)
```

<a id="sym-267440"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolsContextDrawHUD

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2076 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolsContextDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2076–2082

```
2078 Если (SelectionInteraction)
2080   Вызывает SelectionInteraction->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-267441"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShouldToolStartBeAllowed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2084 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

AST · строки 2084–2098

```
2086 Если (UInteractiveToolManager* Manager = GetToolManager())
2088   Если (UInteractiveTool* Tool = Manager->GetActiveTool(EToolSide::Left))
2090     Объявляет — IInteractiveToolExclusiveToolAPI* ExclusiveAPI = Cast<IInteractiveToolExclusiveToolAPI>(Tool);
2091     Если (ExclusiveAPI)
2093       Возвращает false
2097 Возвращает Super::ShouldToolStartBeAllowed(ToolIdentifier)
```

<a id="sym-267442"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetGeometrySelectionChangesAllowed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2101 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::GetGeometrySelectionChangesAllowed() const
```

AST · строки 2101–2115

```
2104 Если (GetMeshElementSelectionSystemEnabled() == false)
2106   Возвращает false
2110 Если ( GetToolManager() && GetToolManager()->HasAnyActiveTool() )
2112   Возвращает false
2114 Возвращает true
```

<a id="sym-267443"></a>

## UE::MeshTerrain::UMeshTerrainMode::TestForEditorGizmoHit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2117 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::TestForEditorGizmoHit(const FInputDeviceRay & ClickPos) const
```

AST · строки 2117–2133

```
2121 Если ( ShouldDrawWidget() )
2123   Если (FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport())
2125     Объявляет — HHitProxy* HitResult = FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y);
2126     Если (HitResult && HitResult->IsA(HWidgetAxis::StaticGetType()))
2128       Возвращает true
2132 Возвращает false
```

<a id="sym-267444"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetMeshElementSelectionSystemEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2136 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::GetMeshElementSelectionSystemEnabled() const
```

AST · строки 2136–2139

```
2138 Возвращает bSelectionSystemEnabled
```

<a id="sym-267445"></a>

## UE::MeshTerrain::UMeshTerrainMode::NotifySelectionSystemEnabledStateModified

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2141 · function

```
void UE::MeshTerrain::UMeshTerrainMode::NotifySelectionSystemEnabledStateModified()
```

AST · строки 2141–2169

```
2143 Объявляет — UMeshTerrainModeSettings* Settings = GetMutableDefault<UMeshTerrainModeSettings>();
2144 Объявляет — const bool bNewState = Settings->GetMeshSelectionsEnabled();
2145 Если (bNewState != bSelectionSystemEnabled)
2147   Если (bNewState == true)
2149     Вызывает UpdateSelectionManagerOnEditorSelectionChange(true)
2151   Иначе
2153     Если (SelectionManager && (SelectionManager->HasSelection() || SelectionManager->HasActiveTargets()))
2155       Вызывает GetToolManager()->GetContextTransactionsAPI()->BeginUndoTransaction(LOCTEXT("InitializeSelection", "Initialize Selection"))
2157       Вызывает SelectionManager->SynchronizeActiveTargets(TArray<FGeometryIdentifier>(), [this]() { SelectionManager->ClearSelection(); })
2160       Вызывает GetToolManager()->GetContextTransactionsAPI()->EndUndoTransaction()
2166   Записывает в bSelectionSystemEnabled значение bNewState
2167   Вызывает GetInteractiveToolsContext()->PostInvalidation()
```

<a id="sym-267446"></a>

## UE::MeshTerrain::UMeshTerrainMode::NotifySelectionSystemEnabledStateModified::__anone93432c13b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2158 · function

```
UE::MeshTerrain::UMeshTerrainMode::NotifySelectionSystemEnabledStateModified::__anone93432c13b02()
```

Лямбда AST · строки 2158–2158

```
2158 Захват лямбды — [this]
2158 Вызывает SelectionManager->ClearSelection()
```

<a id="sym-267447"></a>

## UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2172 · function

```
void UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange(bool bEnteringMode)
```

AST · строки 2172–2280

```
2174 Если (GetMeshElementSelectionSystemEnabled() == false || SelectionManager == nullptr)
2174   Завершает вызов без значения
2178 Если (GIsTransacting)
2180   Завершает вызов без значения
2187 Объявляет — TArray<UDynamicMeshComponent*> SelectedDynamicMeshComponents;
2188 Объявляет — TArray<UStaticMeshComponent*> SelectedStaticMeshComponents;
2189 Объявляет — TArray<UBrushComponent*> SelectedBrushComponents;
2191 Если (GEditor->GetSelectedComponents()->Num() > 0)
2195   Вызывает GEditor->GetSelectedComponents()->GetSelectedObjects<UDynamicMeshComponent>(SelectedDynamicMeshComponents)
2196   Вызывает GEditor->GetSelectedComponents()->GetSelectedObjects<UStaticMeshComponent>(SelectedStaticMeshComponents)
2197   Вызывает GEditor->GetSelectedComponents()->GetSelectedObjects<UBrushComponent>(SelectedBrushComponents)
2202 Если (SelectedDynamicMeshComponents.Num() == 0 && SelectedStaticMeshComponents.Num() == 0 && SelectedBrushComponents.Num() == 0)
2205   Объявляет — TArray<AActor*> SelectedActors;
2206   Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
2207   Перебор — for (AActor* Actor : SelectedActors)
2209     Вызывает Actor->ForEachComponent(false, [&](UActorComponent* Component) { if (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component)) { SelectedDynamicMeshComponents.Add(DynamicMeshComponent); } if (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component)) { SelectedStaticMeshComponents.Add(StaticMeshComponent); } if (UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component)) { SelectedBrushComponents.Add(BrushComponent); } })
2228 Вызывает SelectedDynamicMeshComponents.SetNum(Algo::RemoveIf(SelectedDynamicMeshComponents, [](UDynamicMeshComponent* DMC)->bool {return !DMC->IsEditable() || !DMC->AllowsGeometrySelection(); }))
2231 Объявляет — TArray<FGeometryIdentifier> ValidIdentifiers;
2232 Перебор — for (UDynamicMeshComponent* DynamicMeshComponent : SelectedDynamicMeshComponents)
2234   Вызывает ValidIdentifiers.Add(FGeometryIdentifier::PrimitiveComponent(DynamicMeshComponent, FGeometryIdentifier::EObjectType::DynamicMeshComponent))
2236 Если (bEnableStaticMeshElementSelection)
2238   Перебор — for (UStaticMeshComponent* StaticMeshComponent : SelectedStaticMeshComponents)
2240     Вызывает ValidIdentifiers.Add(FGeometryIdentifier::PrimitiveComponent(StaticMeshComponent, FGeometryIdentifier::EObjectType::StaticMeshComponent))
2243 Если (bEnableVolumeElementSelection)
2245   Перебор — for (UBrushComponent* BrushComponent : SelectedBrushComponents)
2247     Вызывает ValidIdentifiers.Add(FGeometryIdentifier::PrimitiveComponent(BrushComponent, FGeometryIdentifier::EObjectType::BrushComponent))
2255 Объявляет — bool bPendingCloseTransaction = false;
2256 Если (bEnteringMode && ValidIdentifiers.Num() > 0)
2258   Вызывает GetToolManager()->GetContextTransactionsAPI()->BeginUndoTransaction(LOCTEXT("InitializeSelection", "Initialize Selection"))
2259   Записывает в bPendingCloseTransaction значение true
2266 Объявляет — bool bCreatingTransaction = (GUndo != nullptr);
2267 Если (bCreatingTransaction)
2269   Вызывает SelectionManager->SynchronizeActiveTargets(ValidIdentifiers, [this]() { SelectionManager->ClearSelection(); })
2276 Если (bPendingCloseTransaction)
2278   Вызывает GetToolManager()->GetContextTransactionsAPI()->EndUndoTransaction()
```

<a id="sym-267448"></a>

## UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange::__anone93432c13c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2210 · function

```
UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange::__anone93432c13c02(UActorComponent* Component)
```

Лямбда AST · строки 2210–2223

```
2209 Захват лямбды — [&]
2211 Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
2213   Вызывает SelectedDynamicMeshComponents.Add(DynamicMeshComponent)
2215 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
2217   Вызывает SelectedStaticMeshComponents.Add(StaticMeshComponent)
2219 Если (UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
2221   Вызывает SelectedBrushComponents.Add(BrushComponent)
```

<a id="sym-267449"></a>

## UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange::__anone93432c13d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2228 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange::__anone93432c13d02(UDynamicMeshComponent* DMC)
```

Лямбда AST · строки 2228–2228

```
2228 Захват лямбды — []
2228 Возвращает !DMC->IsEditable() || !DMC->AllowsGeometrySelection()
```

<a id="sym-267450"></a>

## UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange::__anone93432c13e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2270 · function

```
UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange::__anone93432c13e02()
```

Лямбда AST · строки 2270–2272

```
2270 Захват лямбды — [this]
2271 Вызывает SelectionManager->ClearSelection()
```

<a id="sym-267451"></a>

## UE::MeshTerrain::UMeshTerrainMode::BoxSelect

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2283 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::BoxSelect(FBox & InBox,bool InSelect)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2283–2287

```
2286 Возвращает false
```

<a id="sym-267452"></a>

## UE::MeshTerrain::UMeshTerrainMode::FrustumSelect

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2289 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

AST · строки 2289–2316

```
2291 Если (GetMeshElementSelectionSystemEnabled() && SelectionManager && SelectionManager->HasActiveTargets() && SelectionManager->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None)
2296   Объявляет — UE::Geometry::FGeometrySelectionUpdateConfig UpdateConfig;
2297   Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Replace
2298   Если ( InViewportClient->IsShiftPressed() )
2300     Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Add
2302   Иначе
2302     Если ( InViewportClient->IsCtrlPressed() && InViewportClient->IsAltPressed() == false )
2304       Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Remove
2307   Объявляет — UE::Geometry::FGeometrySelectionUpdateResult Result;
2308   Вызывает SelectionManager->UpdateSelectionViaConvex( InFrustum, UpdateConfig, Result)
2311   Возвращает true
2315 Возвращает false
```

<a id="sym-267453"></a>

## UE::MeshTerrain::UMeshTerrainMode::CreateToolkit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2320 · function

```
void UE::MeshTerrain::UMeshTerrainMode::CreateToolkit()
```

AST · строки 2320–2323

```
2322 Записывает в Toolkit значение MakeShareable(new FMeshTerrainModeToolkit)
```

<a id="sym-267454"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolPostBuild

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2325 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

AST · строки 2325–2346

```
2330 Вызывает ActiveToolTargetActors.Reset()
2331 Перебор — for (AActor* const Actor : ToolState.SelectedActors)
2333   Если (Actor)
2335     Вызывает ActiveToolTargetActors.Add(Actor)
2341 Если (GetSelectionManager() && GetSelectionManager()->HasSelection())
2343   Вызывает ensureMsgf(!GetSelectionManager()->HasSavedSelection(), TEXT("Selection manager should not already have a saved selection before we save-on-clear here in tool setup."))
2344   Вызывает GetSelectionManager()->ClearSelection(/*bSaveSelectionBeforeClear*/ true)
```

<a id="sym-267455"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolStarted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2348 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 2348–2442

```
2350 Объявляет — using namespace MeshTerrainModeLocals;
2356 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
2358 Записывает в bIsToolActive значение true
2360 Вызывает FMeshTerrainModeToolActionCommands::UpdateToolCommandBinding(Tool, Toolkit->GetToolkitCommands(), false)
2362 Если ( FEngineAnalytics::IsAvailable() )
2364   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.ToolStarted"), TEXT("ToolName"), GetToolName(*Tool))
2372 Если (USingleSelectionTool* const SingleSelectionTool = Cast<USingleSelectionTool>(Tool))
2374   Объявляет — UToolTarget* const Target = SingleSelectionTool->GetTarget();
2377   Объявляет — const auto RecordLastTool = [this, Manager](TArray<TWeakObjectPtr<USceneComponent>>&& Components) { LastTargetComponents = MoveTemp(Components); LastToolIdentifier = Manager->GetActiveToolName(EToolSide::Mouse); if (const FMeshTerrainModeToolkit* const ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get())) { LastSubmodeName = ModeToolkit->ActiveSubmode ? ModeToolkit->ActiveSubmode->GetName() : NAME_None; } };
2387   Если (const UE::MeshPartition::UModifierToolTarget* const ModifierTarget = Cast<UE::MeshPartition::UModifierToolTarget>(Target))
2390     Объявляет — UE::MeshPartition::UEditableModifierBase* const Modifier = Cast<UE::MeshPartition::UEditableModifierBase>(ModifierTarget->GetOwnerSceneComponent());
2392     Если (Modifier)
2394       Вызывает RecordLastTool({ Modifier })
2397   Иначе
2397     Если (const UE::MeshPartition::UMultiSectionToolTarget* const MultiTarget = Cast<UE::MeshPartition::UMultiSectionToolTarget>(Target))
2400       Объявляет — TArray<TWeakObjectPtr<USceneComponent>> Components;
2401       Перебор — for (const TWeakObjectPtr<UE::MeshPartition::UMeshProviderModifier>& Section : MultiTarget->GetBaseSections())
2403         Если (Section.IsValid())
2405           Вызывает Components.Add(Section.Get())
2408       Если (!Components.IsEmpty())
2410         Вызывает RecordLastTool(MoveTemp(Components))
2413     Иначе
2413       Если (const UE::MeshPartition::USectionToolTarget* const SectionTarget = Cast<UE::MeshPartition::USectionToolTarget>(Target))
2416         Если (USceneComponent* const OwnerComponent = Cast<USceneComponent>(SectionTarget->GetOwnerComponent()))
2418           Объявляет — UE::MeshPartition::UMeshProviderModifier* const BaseSection = Cast<UE::MeshPartition::UMeshProviderModifier>(OwnerComponent->GetAttachParent());
2420           Если (BaseSection)
2422             Вызывает RecordLastTool({ BaseSection })
2426       Иначе
2426         Если (const UE::MeshPartition::UMeshPartitionToolTarget* const PartitionTarget = Cast<UE::MeshPartition::UMeshPartitionToolTarget>(Target))
2429           Если (USceneComponent* const EditorComponent = PartitionTarget->GetOwnerSceneComponent())
2431             Вызывает RecordLastTool({ EditorComponent })
2436 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
2437 Объявляет — UToolsContextCursorAPI* ToolsContextCursorAPI = ContextStore->FindContext<UToolsContextCursorAPI>();
2438 Если (ToolsContextCursorAPI)
2440   Вызывает ToolsContextCursorAPI->ClearCursorOverride()
```

<a id="sym-267456"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolStarted::__anone93432c13f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2378 · function

```
UE::MeshTerrain::UMeshTerrainMode::OnToolStarted::__anone93432c13f02(TArray<TWeakObjectPtr<USceneComponent>>&& Components)
```

Лямбда AST · строки 2378–2385

```
2377 Захват лямбды — [this, Manager]
2379 Записывает в LastTargetComponents значение MoveTemp(Components)
2380 Записывает в LastToolIdentifier значение Manager->GetActiveToolName(EToolSide::Mouse)
2381 Если (const FMeshTerrainModeToolkit* const ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get()))
2383   Записывает в LastSubmodeName значение ModeToolkit->ActiveSubmode ? ModeToolkit->ActiveSubmode->GetName() : NAME_None
```

<a id="sym-267457"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolEnded

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2444 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 2444–2474

```
2446 Объявляет — using namespace MeshTerrainModeLocals;
2448 Вызывает ActiveToolTargetActors.Reset()
2451 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
2453 Записывает в bIsToolActive значение false
2455 Вызывает FMeshTerrainModeToolActionCommands::UpdateToolCommandBinding(Tool, Toolkit->GetToolkitCommands(), true)
2459 Вызывает GUnrealEd->UpdatePivotLocationForSelection()
2461 Если ( FEngineAnalytics::IsAvailable() )
2463   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MeshTerrainMode.ToolEnded"), TEXT("ToolName"), GetToolName(*Tool))
2468 Объявляет — UContextObjectStore* ContextStore = GetInteractiveToolsContext()->ToolManager->GetContextObjectStore();
2469 Объявляет — UToolsContextCursorAPI* ToolsContextCursorAPI = ContextStore->FindContext<UToolsContextCursorAPI>();
2470 Если (ToolsContextCursorAPI)
2472   Вызывает ToolsContextCursorAPI->ClearCursorOverride()
```

<a id="sym-267458"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2476 · function

```
void UE::MeshTerrain::UMeshTerrainMode::BindCommands()
```

AST · строки 2476–2541

```
2478 Вызывает Super::BindCommands()
2480 Объявляет — const FMeshTerrainModeManagerCommands& ToolManagerCommands = FMeshTerrainModeManagerCommands::Get();
2481 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
2483 Вызывает CommandList->MapAction( ToolManagerCommands.AcceptActiveTool, FExecuteAction::CreateLambda([this]() { GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanAcceptActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->ActiveToolHasAccept(); }), EUIActionRepeatMode::RepeatDisabled )
2494 Вызывает CommandList->MapAction( ToolManagerCommands.CancelActiveTool, FExecuteAction::CreateLambda([this]() { GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCancelActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->ActiveToolHasAccept(); }), EUIActionRepeatMode::RepeatDisabled )
2503 Вызывает CommandList->MapAction( ToolManagerCommands.CompleteActiveTool, FExecuteAction::CreateLambda([this]() { GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCompleteActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() {return GetInteractiveToolsContext()->CanCompleteActiveTool(); }), EUIActionRepeatMode::RepeatDisabled )
2513 Вызывает CommandList->MapAction( ToolManagerCommands.AcceptOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { AcceptActiveToolActionOrTool(); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
2523 Вызывает CommandList->MapAction( ToolManagerCommands.CancelOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { OnEscapeKey(); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
2535 Вызывает CommandList->MapAction( ToolManagerCommands.RelaunchLastTool, FExecuteAction::CreateLambda([this]() { ExecuteRelaunchLastTool(); }), FCanExecuteAction::CreateLambda([this]() { return !LastTargetComponents.IsEmpty() && !LastToolIdentifier.IsEmpty(); }))
```

<a id="sym-267459"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2485 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14002()
```

Лямбда AST · строки 2485–2487

```
2485 Захват лямбды — [this]
2486 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
```

<a id="sym-267460"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2488 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14102()
```

Лямбда AST · строки 2488–2488

```
2488 Захват лямбды — [this]
2488 Возвращает GetInteractiveToolsContext()->CanAcceptActiveTool()
```

<a id="sym-267461"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2490 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14202()
```

Лямбда AST · строки 2490–2490

```
2490 Захват лямбды — [this]
2490 Возвращает GetInteractiveToolsContext()->ActiveToolHasAccept()
```

<a id="sym-267462"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2496 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14302()
```

Лямбда AST · строки 2496–2496

```
2496 Захват лямбды — [this]
2496 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
```

<a id="sym-267463"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2497 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14402()
```

Лямбда AST · строки 2497–2497

```
2497 Захват лямбды — [this]
2497 Возвращает GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-267464"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2499 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14502()
```

Лямбда AST · строки 2499–2499

```
2499 Захват лямбды — [this]
2499 Возвращает GetInteractiveToolsContext()->ActiveToolHasAccept()
```

<a id="sym-267465"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2505 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14602()
```

Лямбда AST · строки 2505–2505

```
2505 Захват лямбды — [this]
2505 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
```

<a id="sym-267466"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2506 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14702()
```

Лямбда AST · строки 2506–2506

```
2506 Захват лямбды — [this]
2506 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-267467"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2508 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14802()
```

Лямбда AST · строки 2508–2508

```
2508 Захват лямбды — [this]
2508 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-267468"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2515 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14902()
```

Лямбда AST · строки 2515–2515

```
2515 Захват лямбды — [this]
2515 Вызывает AcceptActiveToolActionOrTool()
```

<a id="sym-267469"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2516 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14a02()
```

Лямбда AST · строки 2516–2518

```
2516 Захват лямбды — [this]
2517 Возвращает GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-267470"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2525 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14b02()
```

Лямбда AST · строки 2525–2525

```
2525 Захват лямбды — [this]
2525 Вызывает OnEscapeKey()
```

<a id="sym-267471"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2526 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14c02()
```

Лямбда AST · строки 2526–2528

```
2526 Захват лямбды — [this]
2527 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-267472"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2537 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14d02()
```

Лямбда AST · строки 2537–2537

```
2537 Захват лямбды — [this]
2537 Вызывает ExecuteRelaunchLastTool()
```

<a id="sym-267473"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2538 · function

```
UE::MeshTerrain::UMeshTerrainMode::BindCommands::__anone93432c14e02()
```

Лямбда AST · строки 2538–2540

```
2538 Захват лямбды — [this]
2539 Возвращает !LastTargetComponents.IsEmpty() && !LastToolIdentifier.IsEmpty()
```

<a id="sym-267474"></a>

## UE::MeshTerrain::UMeshTerrainMode::AcceptActiveToolActionOrTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2544 · function

```
void UE::MeshTerrain::UMeshTerrainMode::AcceptActiveToolActionOrTool()
```

AST · строки 2544–2563

```
2547 Если (GetToolManager()->HasAnyActiveTool())
2549   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
2550   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
2551   Если (CancelAPI && CancelAPI->SupportsNestedAcceptCommand() && CancelAPI->CanCurrentlyNestedAccept())
2553     Объявляет — bool bAccepted = CancelAPI->ExecuteNestedAcceptCommand();
2554     Если (bAccepted)
2556       Завершает вызов без значения
2561 Объявляет — const EToolShutdownType ShutdownType = GetInteractiveToolsContext()->CanAcceptActiveTool() ? EToolShutdownType::Accept : EToolShutdownType::Completed;
2562 Вызывает GetInteractiveToolsContext()->EndTool(ShutdownType)
```

<a id="sym-267475"></a>

## UE::MeshTerrain::UMeshTerrainMode::CancelActiveToolActionOrTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2566 · function

```
void UE::MeshTerrain::UMeshTerrainMode::CancelActiveToolActionOrTool()
```

AST · строки 2566–2585

```
2569 Если (GetToolManager()->HasAnyActiveTool())
2571   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
2572   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
2573   Если (CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel())
2575     Объявляет — bool bCancelled = CancelAPI->ExecuteNestedCancelCommand();
2576     Если (bCancelled)
2578       Завершает вызов без значения
2583 Объявляет — const EToolShutdownType ShutdownType = GetInteractiveToolsContext()->CanCancelActiveTool() ? EToolShutdownType::Cancel : EToolShutdownType::Completed;
2584 Вызывает GetInteractiveToolsContext()->EndTool(ShutdownType)
```

<a id="sym-267476"></a>

## UE::MeshTerrain::UMeshTerrainMode::ExecuteRelaunchLastTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2587 · function

```
void UE::MeshTerrain::UMeshTerrainMode::ExecuteRelaunchLastTool()
```

AST · строки 2587–2694

```
2589 Если (LastTargetComponents.IsEmpty() || LastToolIdentifier.IsEmpty())
2591   Завершает вызов без значения
2594 Объявляет — UEditorInteractiveToolsContext* const ToolsContext = GetInteractiveToolsContext();
2595 Если (!ToolsContext || !ToolsContext->ToolManager)
2597   Завершает вызов без значения
2601 Если (ToolsContext->ToolManager->HasAnyActiveTool())
2603   Объявляет — FNotificationInfo NotifyInfo(LOCTEXT("RelaunchToolBusy", "Accept or cancel the current tool before relaunching"));
2604   Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)
2605   Завершает вызов без значения
2609 Если (GIsTransacting || !ShouldToolStartBeAllowed(LastToolIdentifier))
2611   Завершает вызов без значения
2613 Если (ToolsContext->InputRouter && ToolsContext->InputRouter->HasActiveMouseCapture())
2615   Завершает вызов без значения
2619 Вызывает LastTargetComponents.RemoveAll([](const TWeakObjectPtr<USceneComponent>& Ptr) { return !Ptr.IsValid(); })
2620 Если (LastTargetComponents.IsEmpty())
2622   Объявляет — FNotificationInfo NotifyInfo(LOCTEXT("RelaunchToolTargetsGone", "Last target(s) no longer exist"));
2623   Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)
2624   Вызывает LastToolIdentifier.Empty()
2625   Записывает в LastSubmodeName значение NAME_None
2626   Завершает вызов без значения
2630 Если (LastTargetComponents.Num() == 1)
2632   Если (UE::MeshPartition::UEditableModifierBase* const Modifier = Cast<UE::MeshPartition::UEditableModifierBase>(LastTargetComponents[0].Get()))
2635     Если (!Modifier->SupportsToolEditing())
2637       Объявляет — FNotificationInfo NotifyInfo(LOCTEXT("RelaunchToolNotEditable", "Last modifier no longer supports tool editing"));
2638       Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)
2639       Завершает вызов без значения
2645 Перебор — for (const TWeakObjectPtr<USceneComponent>& ComponentPtr : LastTargetComponents)
2647   Объявляет — const AActor* const OwnerActor = ComponentPtr->GetOwner();
2648   Если (!OwnerActor || OwnerActor->GetWorld() != GetWorld())
2650     Объявляет — FNotificationInfo NotifyInfo(LOCTEXT("RelaunchToolInvalidOwner", "Last target is no longer in the current level"));
2651     Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)
2652     Вызывает LastTargetComponents.Empty()
2653     Вызывает LastToolIdentifier.Empty()
2654     Записывает в LastSubmodeName значение NAME_None
2655     Завершает вызов без значения
2661 Если (!LastSubmodeName.IsNone())
2663   Если (FMeshTerrainModeToolkit* const ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Get()))
2665     Объявляет — const FName ActiveName = ModeToolkit->ActiveSubmode ? ModeToolkit->ActiveSubmode->GetName() : NAME_None;
2666     Если (ActiveName != LastSubmodeName)
2668       Если (const TSharedPtr<UE::MeshTerrain::FSubmode>* const FoundSubmode = ModeToolkit->Submodes.Find(LastSubmodeName))
2670         Вызывает ModeToolkit->ActivateSubmode(*FoundSubmode)
2677 Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true)
2678 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < LastTargetComponents.Num(); ++ComponentIndex)
2680   Объявляет — const bool bNotify = (ComponentIndex == LastTargetComponents.Num() - 1);
2681   Вызывает GEditor->SelectComponent(LastTargetComponents[ComponentIndex].Get(), /*bInSelected=*/true, bNotify)
2685 Если (ToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, LastToolIdentifier))
2687   Вызывает ToolsContext->StartTool(LastToolIdentifier)
2689 Иначе
2691   Объявляет — FNotificationInfo NotifyInfo(LOCTEXT("RelaunchToolCannotActivate", "Cannot start the last tool on this target"));
2692   Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)
```

<a id="sym-267477"></a>

## UE::MeshTerrain::UMeshTerrainMode::ExecuteRelaunchLastTool::__anone93432c14f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2619 · function

```
UE::MeshTerrain::UMeshTerrainMode::ExecuteRelaunchLastTool::__anone93432c14f02(const TWeakObjectPtr<USceneComponent>& Ptr)
```

Лямбда AST · строки 2619–2619

```
2619 Захват лямбды — []
2619 Возвращает !Ptr.IsValid()
```

<a id="sym-267478"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnEscapeKey

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2696 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnEscapeKey()
```

AST · строки 2696–2706

```
2698 Если (GetDefault<UMeshTerrainModeCustomizationSettings>()->bEscapeAcceptsToolResult)
2700   Вызывает AcceptActiveToolActionOrTool()
2702 Иначе
2704   Вызывает CancelActiveToolActionOrTool()
```

<a id="sym-267479"></a>

## UE::MeshTerrain::UMeshTerrainMode::ModelingModeShortcutRequested

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2708 · function

```
void UE::MeshTerrain::UMeshTerrainMode::ModelingModeShortcutRequested(EMeshTerrainModeActionCommands Command)
```

AST · строки 2708–2728

```
2710 Если (Command == EMeshTerrainModeActionCommands::FocusViewToCursor)
2712   Вызывает FocusCameraAtCursorHotkey()
2714 Иначе
2714   Если (Command == EMeshTerrainModeActionCommands::ToggleSelectionLockState)
2716     Если (SelectionManager)
2718       Если (SelectionManager->GetAnyCurrentTargetsLocked())
2720         Вызывает SelectionManager->SetCurrentTargetsLockState(false)
2722       Иначе
2724         Вызывает SelectionManager->SetCurrentTargetsLockState(true)
```

<a id="sym-267480"></a>

## UE::MeshTerrain::UMeshTerrainMode::FocusCameraAtCursorHotkey

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2731 · function

```
void UE::MeshTerrain::UMeshTerrainMode::FocusCameraAtCursorHotkey()
```

AST · строки 2731–2771

```
2733 Объявляет — FRay Ray = GetInteractiveToolsContext()->GetLastWorldRay();
2735 Объявляет — double NearestHitDist = (double)HALF_WORLD_MAX;
2736 Объявляет — FVector HitPoint = FVector::ZeroVector;
2739 Объявляет — FHitResult WorldHitResult;
2740 Если (ToolSceneQueriesUtil::FindNearestVisibleObjectHit( USceneSnappingManager::Find(GetToolManager()), WorldHitResult, Ray) )
2742   Записывает в HitPoint значение WorldHitResult.ImpactPoint
2743   Записывает в NearestHitDist значение (double)Ray.GetParameter(HitPoint)
2747 Если (GetToolManager()->HasAnyActiveTool())
2749   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
2750   Объявляет — IInteractiveToolCameraFocusAPI* FocusAPI = Cast<IInteractiveToolCameraFocusAPI>(Tool);
2751   Если (FocusAPI && FocusAPI->SupportsWorldSpaceFocusPoint())
2753     Объявляет — FVector ToolHitPoint;
2754     Если (FocusAPI->GetWorldSpaceFocusPoint(Ray, ToolHitPoint))
2756       Объявляет — double HitDepth = (double)Ray.GetParameter(ToolHitPoint);
2757       Если (HitDepth < NearestHitDist)
2759         Записывает в NearestHitDist значение HitDepth
2760         Записывает в HitPoint значение ToolHitPoint
2767 Если (NearestHitDist < (double)HALF_WORLD_MAX && GCurrentLevelEditingViewportClient)
2769   Вызывает GCurrentLevelEditingViewportClient->CenterViewportAtPoint(HitPoint, false)
```

<a id="sym-267481"></a>

## UE::MeshTerrain::UMeshTerrainMode::ComputeCustomViewportFocus

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2774 · function

```
FBox UE::MeshTerrain::UMeshTerrainMode::ComputeCustomViewportFocus() const
```

AST · строки 2774–2802

```
2777 Объявляет — auto ProcessFocusBoxFunc = [](FBox& FocusBoxInOut) { double MaxDimension = FocusBoxInOut.GetExtent().GetMax(); FocusBoxInOut = FocusBoxInOut.ExpandBy(MaxDimension * 0.2); };
2783 Объявляет — FBox FocusBox = Super::ComputeCustomViewportFocus();
2784 Если (FocusBox.IsValid)
2786   Вызывает ProcessFocusBoxFunc(FocusBox)
2787   Возвращает FocusBox
2791 Если (GetSelectionManager() && GetSelectionManager()->HasSelection())
2793   Объявляет — UE::Geometry::FGeometrySelectionBounds SelectionBounds;
2794   Вызывает GetSelectionManager()->GetSelectionBounds(SelectionBounds)
2795   Записывает в FocusBox значение (FBox)SelectionBounds.WorldBounds
2796   Вызывает ProcessFocusBoxFunc(FocusBox)
2797   Возвращает FocusBox
2801 Возвращает FBox()
```

<a id="sym-267482"></a>

## UE::MeshTerrain::UMeshTerrainMode::ComputeCustomViewportFocus::__anone93432c15002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2778 · function

```
UE::MeshTerrain::UMeshTerrainMode::ComputeCustomViewportFocus::__anone93432c15002(FBox& FocusBoxInOut)
```

Лямбда AST · строки 2778–2781

```
2777 Захват лямбды — []
2779 Объявляет — double MaxDimension = FocusBoxInOut.GetExtent().GetMax();
2780 Записывает в FocusBoxInOut значение FocusBoxInOut.ExpandBy(MaxDimension * 0.2)
```

<a id="sym-267483"></a>

## UE::MeshTerrain::UMeshTerrainMode::HasCustomViewportFocus

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2804 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::HasCustomViewportFocus() const
```

AST · строки 2804–2819

```
2806 Если (Super::HasCustomViewportFocus())
2808   Возвращает true
2812 Если (GetSelectionManager() && GetSelectionManager()->HasSelection())
2814   Возвращает true
2818 Возвращает false
```

<a id="sym-267484"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetPivotForOrbit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2822 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::GetPivotForOrbit(FVector & OutPivot) const
```

AST · строки 2822–2830

```
2824 Если (GCurrentLevelEditingViewportClient)
2826   Записывает в OutPivot значение GCurrentLevelEditingViewportClient->GetViewTransform().GetLookAt()
2827   Возвращает true
2829 Возвращает false
```

<a id="sym-267485"></a>

## UE::MeshTerrain::UMeshTerrainMode::ConfigureRealTimeViewportsOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2834 · function

```
void UE::MeshTerrain::UMeshTerrainMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

AST · строки 2834–2858

```
2836 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
2837 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
2838 Если (LevelEditor.IsValid())
2840   Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
2841   Перебор — for (const TSharedPtr<SLevelViewport>& ViewportWindow : Viewports)
2843     Если (ViewportWindow.IsValid())
2845       Объявляет — FEditorViewportClient& Viewport = ViewportWindow->GetAssetViewportClient();
2846       Объявляет — const FText SystemDisplayName = LOCTEXT("RealtimeOverrideMessage_MeshTerrainMode", "Mesh Terrain Mode");
2847       Если (bEnable)
2849         Вызывает Viewport.AddRealtimeOverride(bEnable, SystemDisplayName)
2851       Иначе
2853         Вызывает Viewport.RemoveRealtimeOverride(SystemDisplayName, false)
```

<a id="sym-267486"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnEditorModeIDChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2860 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnEditorModeIDChanged(const FEditorModeID & InID,bool bIsActive)
```

AST · строки 2860–2873

```
2862 Если (InID == GetID())
2864   Если (bIsActive)
2866     Вызывает OnActivate()
2868   Иначе
2870     Вызывает OnDeactivate()
```

<a id="sym-267487"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnActivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2876 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnActivate()
```

AST · строки 2876–2879

```
2877 Пустое тело функции.
```

<a id="sym-267488"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnDeactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2882 · function

```
void UE::MeshTerrain::UMeshTerrainMode::OnDeactivate()
```

AST · строки 2882–2888

```
2884 Если (Toolkit.IsValid())
2886   Вызывает ((FMeshTerrainModeToolkit*)Toolkit.Get())->UninitializeOnModeDeactivate()
```

<a id="sym-267489"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2891 · function

```
void UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder,const TFunction<bool (UInteractiveToolManager *,EToolSide)> & ExecuteAction,const TFunction<bool (UInteractiveToolManager *,EToolSide)> & CanExecuteAction,const TFunction<bool (UInteractiveToolManager *,EToolSide)> & IsActionChecked)
```

AST · строки 2891–2957

```
2899 Если (!Toolkit.IsValid())
2901   Завершает вызов без значения
2904 Объявляет — constexpr EToolsContextScope ToolScope = EToolsContextScope::EdMode;
2905 Объявляет — UEditorInteractiveToolsContext* UseToolsContext = GetInteractiveToolsContext(ToolScope);
2906 Если (ensure(UseToolsContext != nullptr) == false)
2908   Завершает вызов без значения
2911 Объявляет — constexpr EToolSide ToolSide = EToolSide::Left;
2912 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
2913 Вызывает UseToolsContext->ToolManager->RegisterToolType(ToolIdentifier, Builder)
2914 Вызывает CommandList->MapAction(UICommand, FExecuteAction::CreateWeakLambda(UseToolsContext, [this, ToolIdentifier, UseToolsContext, ExecuteAction] { if (!ExecuteAction || !ExecuteAction(UseToolsContext->ToolManager, ToolSide)) { UseToolsContext->StartTool(ToolIdentifier); } else { // TODO : revisit this ((FMeshTerrainModeToolkit*)Toolkit.Get())->RebuildQuickSettingsWidget(); ((FMeshTerrainModeToolkit*)Toolkit.Get())->RebuildSectionedDetailsOverlayWidget(); } }), FCanExecuteAction::CreateWeakLambda(UseToolsContext, [this, ToolIdentifier, UseToolsContext, CanExecuteAction]() { bool bResult = false; if (ShouldToolStartBeAllowed(ToolIdentifier)) { bResult = CanExecuteAction ? CanExecuteAction(UseToolsContext->ToolManager, ToolSide) : UseToolsContext->ToolManager->CanActivateTool(ToolSide, ToolIdentifier); } return bResult; }), FIsActionChecked::CreateWeakLambda(UseToolsContext, [this, ToolIdentifier, UseToolsContext, IsActionChecked]() { if (IsActionChecked) { return IsActionChecked(UseToolsContext->ToolManager, ToolSide); } if (UseToolsContext->ToolManager->GetActiveTool(ToolSide)) { // Read the ActiveToolType rather than the ActiveToolName so that clients can leverage // that storage on the ToolsContext through SelectActiveToolType to notify of changes // in the active tool without actually requiring a tool change. const FString& ActiveToolIdentifier = UseToolsContext->ToolManager->GetActiveToolType(ToolSide); return ActiveToolIdentifier == ToolIdentifier; } return false; }), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-267490"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool::__anone93432c15102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2916 · function

```
UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool::__anone93432c15102
```

Лямбда AST · строки 2916–2927

```
2915 Захват лямбды — [this, ToolIdentifier, UseToolsContext, ExecuteAction]
2917 Если (!ExecuteAction || !ExecuteAction(UseToolsContext->ToolManager, ToolSide))
2919   Вызывает UseToolsContext->StartTool(ToolIdentifier)
2921 Иначе
2924   Вызывает ((FMeshTerrainModeToolkit*)Toolkit.Get())->RebuildQuickSettingsWidget()
2925   Вызывает ((FMeshTerrainModeToolkit*)Toolkit.Get())->RebuildSectionedDetailsOverlayWidget()
```

<a id="sym-267491"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool::__anone93432c15202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2929 · function

```
UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool::__anone93432c15202()
```

Лямбда AST · строки 2929–2938

```
2928 Захват лямбды — [this, ToolIdentifier, UseToolsContext, CanExecuteAction]
2930 Объявляет — bool bResult = false;
2931 Если (ShouldToolStartBeAllowed(ToolIdentifier))
2933   Записывает в bResult значение CanExecuteAction ? CanExecuteAction(UseToolsContext->ToolManager, ToolSide) : UseToolsContext->ToolManager->CanActivateTool(ToolSide, ToolIdentifier)
2937 Возвращает bResult
```

<a id="sym-267492"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool::__anone93432c15302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.cpp, строка 2940 · function

```
UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool::__anone93432c15302()
```

Лямбда AST · строки 2940–2955

```
2939 Захват лямбды — [this, ToolIdentifier, UseToolsContext, IsActionChecked]
2941 Если (IsActionChecked)
2943   Возвращает IsActionChecked(UseToolsContext->ToolManager, ToolSide)
2946 Если (UseToolsContext->ToolManager->GetActiveTool(ToolSide))
2951   Объявляет — const FString& ActiveToolIdentifier = UseToolsContext->ToolManager->GetActiveToolType(ToolSide);
2952   Возвращает ActiveToolIdentifier == ToolIdentifier
2954 Возвращает false
```

<a id="sym-267493"></a>

## UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 44 · prototype

```
UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode()
```

[Разбор связанной реализации](symbols-0268.md#sym-267358)

<a id="sym-267494"></a>

## UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 45 · prototype

```
UE::MeshTerrain::UMeshTerrainMode::UMeshTerrainMode(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0268.md#sym-267359)

<a id="sym-267495"></a>

## UE::MeshTerrain::UMeshTerrainMode::~UMeshTerrainMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 46 · prototype

```
UE::MeshTerrain::UMeshTerrainMode::~UMeshTerrainMode()
```

[Разбор связанной реализации](symbols-0268.md#sym-267360)

<a id="sym-267496"></a>

## UE::MeshTerrain::UMeshTerrainMode::HandleClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 52 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::HandleClick(FEditorViewportClient * ViewportClient,HHitProxy * HitProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0268.md#sym-267367)

<a id="sym-267497"></a>

## UE::MeshTerrain::UMeshTerrainMode::Tick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 54 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0268.md#sym-267372)

<a id="sym-267498"></a>

## UE::MeshTerrain::UMeshTerrainMode::ActorSelectionChangeNotify

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 56 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0268.md#sym-267364)

<a id="sym-267499"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShouldDrawWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 58 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267366)

<a id="sym-267500"></a>

## UE::MeshTerrain::UMeshTerrainMode::ProcessEditDelete

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 59 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::ProcessEditDelete()
```

[Разбор связанной реализации](symbols-0268.md#sym-267361)

<a id="sym-267501"></a>

## UE::MeshTerrain::UMeshTerrainMode::ProcessEditCut

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 60 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::ProcessEditCut()
```

[Разбор связанной реализации](symbols-0268.md#sym-267362)

<a id="sym-267502"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetActionEditDuplicate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 61 · prototype

```
EEditAction::Type UE::MeshTerrain::UMeshTerrainMode::GetActionEditDuplicate()
```

[Разбор связанной реализации](symbols-0268.md#sym-267363)

<a id="sym-267503"></a>

## UE::MeshTerrain::UMeshTerrainMode::CanAutoSave

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 63 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::CanAutoSave() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267365)

<a id="sym-267504"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetPivotForOrbit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 65 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267484)

<a id="sym-267505"></a>

## UE::MeshTerrain::UMeshTerrainMode::RequiresLegacyViewportInteractions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 67 · function

```
bool UE::MeshTerrain::UMeshTerrainMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-267506"></a>

## UE::MeshTerrain::UMeshTerrainMode::Enter

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 74 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::Enter()
```

[Разбор связанной реализации](symbols-0268.md#sym-267373)

Комментарий исходника

```
called when we "start" this editor mode (ie switch to this tab)
```

<a id="sym-267507"></a>

## UE::MeshTerrain::UMeshTerrainMode::Exit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 77 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::Exit()
```

[Разбор связанной реализации](symbols-0268.md#sym-267429)

Комментарий исходника

```
called when we "end" this editor mode (ie switch to another tab)
```

<a id="sym-267508"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShouldToolStartBeAllowed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 79 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267441)

<a id="sym-267509"></a>

## UE::MeshTerrain::UMeshTerrainMode::BoxSelect

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 87 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::BoxSelect(FBox & InBox,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0268.md#sym-267451)

Комментарий исходника

```
ILegacyEdModeSelectInterface
```

<a id="sym-267510"></a>

## UE::MeshTerrain::UMeshTerrainMode::FrustumSelect

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 88 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

[Разбор связанной реализации](symbols-0268.md#sym-267452)

<a id="sym-267511"></a>

## UE::MeshTerrain::UMeshTerrainMode::HasCustomViewportFocus

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 92 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::HasCustomViewportFocus() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267483)

Комментарий исходника

```
Manage viewport focus
```

<a id="sym-267512"></a>

## UE::MeshTerrain::UMeshTerrainMode::ComputeCustomViewportFocus

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 93 · prototype

```
FBox UE::MeshTerrain::UMeshTerrainMode::ComputeCustomViewportFocus() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267481)

<a id="sym-267513"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetSelectionManager

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 101 · function

```
UGeometrySelectionManager * UE::MeshTerrain::UMeshTerrainMode::GetSelectionManager() const
```

AST · строки 101–104

```
103 Возвращает SelectionManager
```

<a id="sym-267514"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetSelectionInteraction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 105 · function

```
UMeshTerrainModeSelectionInteraction * UE::MeshTerrain::UMeshTerrainMode::GetSelectionInteraction() const
```

AST · строки 105–108

```
107 Возвращает SelectionInteraction
```

<a id="sym-267515"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetMeshElementSelectionSystemEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 116 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::GetMeshElementSelectionSystemEnabled() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267444)

<a id="sym-267516"></a>

## UE::MeshTerrain::UMeshTerrainMode::NotifySelectionSystemEnabledStateModified

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 117 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::NotifySelectionSystemEnabledStateModified()
```

[Разбор связанной реализации](symbols-0268.md#sym-267445)

<a id="sym-267517"></a>

## UE::MeshTerrain::UMeshTerrainMode::BindCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 120 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::BindCommands()
```

[Разбор связанной реализации](symbols-0268.md#sym-267458)

<a id="sym-267518"></a>

## UE::MeshTerrain::UMeshTerrainMode::CreateToolkit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 121 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0268.md#sym-267453)

<a id="sym-267519"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolStarted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 122 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0268.md#sym-267455)

<a id="sym-267520"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolEnded

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 123 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0268.md#sym-267457)

<a id="sym-267521"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolPostBuild

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 125 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolPostBuild(UInteractiveToolManager * InToolManager,EToolSide InSide,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & ToolState)
```

[Разбор связанной реализации](symbols-0268.md#sym-267454)

<a id="sym-267522"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 128 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::RegisterUVEditor()
```

[Разбор связанной реализации](symbols-0268.md#sym-267394)

Комментарий исходника

```
Method to optionally register the UV Editor launcher in the Modeling Mode UV category if the plugin is available.
```

<a id="sym-267523"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnEditorClosed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 136 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnEditorClosed()
```

[Разбор связанной реализации](symbols-0268.md#sym-267430)

<a id="sym-267524"></a>

## UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 143 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::InitializeGeometrySelection()
```

[Разбор связанной реализации](symbols-0268.md#sym-267397)

<a id="sym-267525"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShutdownGeometrySelection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 144 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::ShutdownGeometrySelection()
```

[Разбор связанной реализации](symbols-0268.md#sym-267428)

<a id="sym-267526"></a>

## UE::MeshTerrain::UMeshTerrainMode::GetGeometrySelectionChangesAllowed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 156 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::GetGeometrySelectionChangesAllowed() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267442)

<a id="sym-267527"></a>

## UE::MeshTerrain::UMeshTerrainMode::TestForEditorGizmoHit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 157 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::TestForEditorGizmoHit(const FInputDeviceRay &) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267443)

<a id="sym-267528"></a>

## UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 162 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::UpdateSelectionManagerOnEditorSelectionChange(bool bEnteringMode=false)
```

[Разбор связанной реализации](symbols-0268.md#sym-267447)

<a id="sym-267529"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolsContextRender

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 164 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolsContextRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0268.md#sym-267439)

<a id="sym-267530"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnToolsContextDrawHUD

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 165 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnToolsContextDrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0268.md#sym-267440)

<a id="sym-267531"></a>

## UE::MeshTerrain::UMeshTerrainMode::ModelingModeShortcutRequested

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 167 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::ModelingModeShortcutRequested(EMeshTerrainModeActionCommands Command)
```

[Разбор связанной реализации](symbols-0268.md#sym-267479)

<a id="sym-267532"></a>

## UE::MeshTerrain::UMeshTerrainMode::FocusCameraAtCursorHotkey

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 168 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::FocusCameraAtCursorHotkey()
```

[Разбор связанной реализации](symbols-0268.md#sym-267480)

<a id="sym-267533"></a>

## UE::MeshTerrain::UMeshTerrainMode::AcceptActiveToolActionOrTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 170 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::AcceptActiveToolActionOrTool()
```

[Разбор связанной реализации](symbols-0268.md#sym-267474)

<a id="sym-267534"></a>

## UE::MeshTerrain::UMeshTerrainMode::CancelActiveToolActionOrTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 171 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::CancelActiveToolActionOrTool()
```

[Разбор связанной реализации](symbols-0268.md#sym-267475)

<a id="sym-267535"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnEscapeKey

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 172 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnEscapeKey()
```

[Разбор связанной реализации](symbols-0268.md#sym-267478)

<a id="sym-267536"></a>

## UE::MeshTerrain::UMeshTerrainMode::ConfigureRealTimeViewportsOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 174 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::ConfigureRealTimeViewportsOverride(bool bEnable)
```

[Разбор связанной реализации](symbols-0268.md#sym-267485)

<a id="sym-267537"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnBlueprintPreCompile

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 177 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnBlueprintPreCompile(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0268.md#sym-267431)

<a id="sym-267538"></a>

## UE::MeshTerrain::UMeshTerrainMode::ExecuteRelaunchLastTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 196 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::ExecuteRelaunchLastTool()
```

[Разбор связанной реализации](symbols-0268.md#sym-267476)

Комментарий исходника

```
Re-select the last target(s) and restart the last tool.
```

<a id="sym-267539"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnEditorModeIDChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 211 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnEditorModeIDChanged(const FEditorModeID & InID,bool bIsActive)
```

[Разбор связанной реализации](symbols-0268.md#sym-267486)

<a id="sym-267540"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnActivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 212 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnActivate()
```

[Разбор связанной реализации](symbols-0268.md#sym-267487)

<a id="sym-267541"></a>

## UE::MeshTerrain::UMeshTerrainMode::OnDeactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 213 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::OnDeactivate()
```

[Разбор связанной реализации](symbols-0268.md#sym-267488)

<a id="sym-267542"></a>

## UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 216 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::PopulateModelingModeViewportToolbar(const FName InMenuName,const TSharedPtr<const FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0268.md#sym-267432)

Комментарий исходника

```
add modeling-mode-specific portion of new viewport toolbar
```

<a id="sym-267543"></a>

## UE::MeshTerrain::UMeshTerrainMode::RemoveModelingModeViewportToolbarExtensions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 218 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::RemoveModelingModeViewportToolbarExtensions()
```

[Разбор связанной реализации](symbols-0268.md#sym-267435)

Комментарий исходника

```
remove modeling-mode-specific portion of new viewport toolbar
```

<a id="sym-267544"></a>

## UE::MeshTerrain::UMeshTerrainMode::CreateVSculptToolWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 221 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::CreateVSculptToolWidgets(FProperty * Prop,UObject * PropListOwner,TArray<UE::MeshTerrain::FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const UE::MeshTerrain::EQuickPropertyDisplay DisplayType=UE::MeshTerrain::EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0268.md#sym-267437)

Комментарий исходника

```
appends all customized Widgets connected to the MeshVertexSculptTool to the provided Array
```

<a id="sym-267545"></a>

## UE::MeshTerrain::UMeshTerrainMode::CreatePaintWeightsToolWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 225 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::CreatePaintWeightsToolWidgets(FProperty * Prop,UObject * PropListOwner,TArray<UE::MeshTerrain::FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const UE::MeshTerrain::EQuickPropertyDisplay DisplayType=UE::MeshTerrain::EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0268.md#sym-267438)

Комментарий исходника

```
appends all customized Widgets connected to the AttributePaintTool to the provided Array
```

<a id="sym-267546"></a>

## UE::MeshTerrain::UMeshTerrainMode::ShowPressureSensitivityControls

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 228 · prototype

```
bool UE::MeshTerrain::UMeshTerrainMode::ShowPressureSensitivityControls() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267436)

<a id="sym-267547"></a>

## UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainMode.h, строка 230 · prototype

```
void UE::MeshTerrain::UMeshTerrainMode::RegisterCustomTool(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder,const TFunction<bool (UInteractiveToolManager *,EToolSide)> & ExecuteAction,const TFunction<bool (UInteractiveToolManager *,EToolSide)> & CanExecuteAction,const TFunction<bool (UInteractiveToolManager *,EToolSide)> & IsActionChecked)
```

[Разбор связанной реализации](symbols-0268.md#sym-267489)

<a id="sym-267548"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::FMeshTerrainModeActionCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 30 · function

```
UE::MeshTerrain::FMeshTerrainModeActionCommands::FMeshTerrainModeActionCommands()
```

AST · строки 30–38

```
30 Инициализирует — : TCommands<FMeshTerrainModeActionCommands>( "MeshTerrainModeCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "MeshTerrainModeCommands", "Mesh Terrain Mode"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
37 Пустое тело функции.
```

<a id="sym-267549"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 41 · function

```
void UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommands()
```

AST · строки 41–45

```
43 Вызывает UI_COMMAND(FocusViewCommand, "Focus View at Cursor", "Focuses the camera at the scene hit location under the cursor", EUserInterfaceActionType::None, FInputChord(EKeys::C))
44 Вызывает UI_COMMAND(ToggleSelectionLockStateCommand, "Toggle Selection Lock State", "Toggles the Locked/Unlocked state of the active Selection Target", EUserInterfaceActionType::None, FInputChord(EKeys::U))
```

<a id="sym-267550"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 48 · function

```
void UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings(TSharedPtr<FUICommandList> UICommandList,TFunction<void (EMeshTerrainModeActionCommands)> OnCommandExecuted)
```

AST · строки 48–59

```
50 Объявляет — const FMeshTerrainModeActionCommands& Commands = FMeshTerrainModeActionCommands::Get();
52 Вызывает UICommandList->MapAction( Commands.FocusViewCommand, FExecuteAction::CreateLambda([OnCommandExecuted]() { OnCommandExecuted(EMeshTerrainModeActionCommands::FocusViewToCursor); }))
56 Вызывает UICommandList->MapAction( Commands.ToggleSelectionLockStateCommand, FExecuteAction::CreateLambda([OnCommandExecuted]() { OnCommandExecuted(EMeshTerrainModeActionCommands::ToggleSelectionLockState); }))
```

<a id="sym-267551"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings::__anonab4391920102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 54 · function

```
UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings::__anonab4391920102()
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [OnCommandExecuted]
54 Вызывает OnCommandExecuted(EMeshTerrainModeActionCommands::FocusViewToCursor)
```

<a id="sym-267552"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings::__anonab4391920202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 58 · function

```
UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings::__anonab4391920202()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [OnCommandExecuted]
58 Вызывает OnCommandExecuted(EMeshTerrainModeActionCommands::ToggleSelectionLockState)
```

<a id="sym-267553"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::UnRegisterCommandBindings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 61 · function

```
void UE::MeshTerrain::FMeshTerrainModeActionCommands::UnRegisterCommandBindings(TSharedPtr<FUICommandList> UICommandList)
```

AST · строки 61–66

```
63 Объявляет — const FMeshTerrainModeActionCommands& Commands = FMeshTerrainModeActionCommands::Get();
64 Вызывает UICommandList->UnmapAction(Commands.FocusViewCommand)
65 Вызывает UICommandList->UnmapAction(Commands.ToggleSelectionLockStateCommand)
```

<a id="sym-267554"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::FMeshTerrainModeToolActionCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 70 · function

```
UE::MeshTerrain::FMeshTerrainModeToolActionCommands::FMeshTerrainModeToolActionCommands()
```

AST · строки 70–78

```
70 Инициализирует — : TInteractiveToolCommands<FMeshTerrainModeToolActionCommands>( "MeshTerrainModeToolCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "MeshTerrainModeToolCommands", "Mesh Terrain - Shared Shortcuts"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
77 Пустое тело функции.
```

<a id="sym-267555"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::GetToolDefaultObjectList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 81 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 81–89

```
83 Вызывает ToolCDOs.Add(GetMutableDefault<UMeshInspectorTool>())
86 Вызывает ToolCDOs.Add(GetMutableDefault<UMeshSpaceDeformerTool>())
87 Вызывает ToolCDOs.Add(GetMutableDefault<UShapeSprayTool>())
```

<a id="sym-267556"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::RegisterAllToolActions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 93 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::RegisterAllToolActions()
```

AST · строки 93–110

```
95 Вызывает FMeshTerrainModeToolActionCommands::Register()
96 Вызывает FSculptToolActionCommands::Register()
97 Вызывает FVertexSculptToolActionCommands::Register()
98 Вызывает FMeshGroupPaintToolActionCommands::Register()
99 Вызывает FMeshVertexPaintToolActionCommands::Register()
100 Вызывает FMeshAttributePaintToolActionCommands::Register()
101 Вызывает FDrawPolygonToolActionCommands::Register()
102 Вызывает FTransformToolActionCommands::Register()
103 Вызывает FMeshSelectionToolActionCommands::Register()
104 Вызывает FEditMeshMaterialsToolActionCommands::Register()
105 Вызывает FMeshPlaneCutToolActionCommands::Register()
106 Вызывает FCubeGridToolActionCommands::Register()
107 Вызывает FEditMeshPolygonsToolActionCommands::Register()
108 Вызывает FDrawAndRevolveToolActionCommands::Register()
109 Вызывает FMegaMeshHeightSculptToolCommands::Register()
```

<a id="sym-267557"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UnregisterAllToolActions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 112 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UnregisterAllToolActions()
```

AST · строки 112–129

```
114 Вызывает FMeshTerrainModeToolActionCommands::Unregister()
115 Вызывает FSculptToolActionCommands::Unregister()
116 Вызывает FVertexSculptToolActionCommands::Unregister()
117 Вызывает FMeshGroupPaintToolActionCommands::Unregister()
118 Вызывает FMeshVertexPaintToolActionCommands::Unregister()
119 Вызывает FMeshAttributePaintToolActionCommands::Unregister()
120 Вызывает FDrawPolygonToolActionCommands::Unregister()
121 Вызывает FTransformToolActionCommands::Unregister()
122 Вызывает FMeshSelectionToolActionCommands::Unregister()
123 Вызывает FEditMeshMaterialsToolActionCommands::Unregister()
124 Вызывает FMeshPlaneCutToolActionCommands::Unregister()
125 Вызывает FCubeGridToolActionCommands::Unregister()
126 Вызывает FEditMeshPolygonsToolActionCommands::Unregister()
127 Вызывает FDrawAndRevolveToolActionCommands::Unregister()
128 Вызывает FMegaMeshHeightSculptToolCommands::Unregister()
```

<a id="sym-267558"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UpdateToolCommandBinding

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.cpp, строка 133 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind)
```

AST · строки 133–198

```
135 Операция — #define UPDATE_BINDING(CommandsType) if (!bUnbind) CommandsType::Get().BindCommandsForCurrentTool(UICommandList, Tool); else CommandsType::Get().UnbindActiveCommands(UICommandList);
138 Если (ExactCast<UTransformMeshesTool>(Tool) != nullptr)
140   Вызывает UPDATE_BINDING(FTransformToolActionCommands)
142 Иначе
142   Если (ExactCast<UDynamicMeshSculptTool>(Tool) != nullptr)
144     Вызывает UPDATE_BINDING(FSculptToolActionCommands)
146   Иначе
146     Если (ExactCast<UMeshVertexSculptTool>(Tool) != nullptr)
148       Вызывает UPDATE_BINDING(FVertexSculptToolActionCommands)
150     Иначе
150       Если (ExactCast<UMeshGroupPaintTool>(Tool) != nullptr)
152         Вызывает UPDATE_BINDING(FMeshGroupPaintToolActionCommands)
154       Иначе
154         Если (ExactCast<UMeshVertexPaintTool>(Tool) != nullptr)
156           Вызывает UPDATE_BINDING(FMeshVertexPaintToolActionCommands)
158         Иначе
158           Если (ExactCast<UE::MeshPartition::UAttributePaintTool>(Tool) != nullptr)
160             Вызывает UPDATE_BINDING(FMeshAttributePaintToolActionCommands)
162           Иначе
162             Если (ExactCast<UDrawPolygonTool>(Tool) != nullptr)
164               Вызывает UPDATE_BINDING(FDrawPolygonToolActionCommands)
166             Иначе
166               Если (ExactCast<UMeshSelectionTool>(Tool) != nullptr)
168                 Вызывает UPDATE_BINDING(FMeshSelectionToolActionCommands)
170               Иначе
170                 Если (ExactCast<UEditMeshMaterialsTool>(Tool) != nullptr)
172                   Вызывает UPDATE_BINDING(FEditMeshMaterialsToolActionCommands)
174                 Иначе
174                   Если (ExactCast<UPlaneCutTool>(Tool) != nullptr)
176                     Вызывает UPDATE_BINDING(FMeshPlaneCutToolActionCommands)
178                   Иначе
178                     Если (ExactCast<UCubeGridTool>(Tool) != nullptr)
180                       Вызывает UPDATE_BINDING(FCubeGridToolActionCommands)
182                     Иначе
182                       Если (ExactCast<UEditMeshPolygonsTool>(Tool) != nullptr)
184                         Вызывает UPDATE_BINDING(FEditMeshPolygonsToolActionCommands)
186                       Иначе
186                         Если (ExactCast<UDrawAndRevolveTool>(Tool) != nullptr)
188                           Вызывает UPDATE_BINDING(FDrawAndRevolveToolActionCommands)
190                         Иначе
190                           Если (ExactCast<UE::MeshPartition::UHeightSculptTool>(Tool) != nullptr)
192                             Вызывает UPDATE_BINDING(FMegaMeshHeightSculptToolCommands)
194                           Иначе
196                             Вызывает UPDATE_BINDING(FMeshTerrainModeToolActionCommands)
```

<a id="sym-267559"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::FMeshTerrainModeActionCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 21 · prototype

```
UE::MeshTerrain::FMeshTerrainModeActionCommands::FMeshTerrainModeActionCommands()
```

[Разбор связанной реализации](symbols-0268.md#sym-267548)

<a id="sym-267560"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 23 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0268.md#sym-267549)

<a id="sym-267561"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 28 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeActionCommands::RegisterCommandBindings(TSharedPtr<FUICommandList> UICommandList,TFunction<void (EMeshTerrainModeActionCommands)> OnCommandExecuted)
```

[Разбор связанной реализации](symbols-0268.md#sym-267550)

<a id="sym-267562"></a>

## UE::MeshTerrain::FMeshTerrainModeActionCommands::UnRegisterCommandBindings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 29 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeActionCommands::UnRegisterCommandBindings(TSharedPtr<FUICommandList> UICommandList)
```

[Разбор связанной реализации](symbols-0268.md#sym-267553)

<a id="sym-267563"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::FMeshTerrainModeToolActionCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 40 · prototype

```
UE::MeshTerrain::FMeshTerrainModeToolActionCommands::FMeshTerrainModeToolActionCommands()
```

[Разбор связанной реализации](symbols-0268.md#sym-267554)

<a id="sym-267564"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::GetToolDefaultObjectList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 42 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

[Разбор связанной реализации](symbols-0268.md#sym-267555)

<a id="sym-267565"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::RegisterAllToolActions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 51 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::RegisterAllToolActions()
```

[Разбор связанной реализации](symbols-0268.md#sym-267556)

Комментарий исходника

```
Register all Tool command sets. Call this in module startup
```

<a id="sym-267566"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UnregisterAllToolActions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 56 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UnregisterAllToolActions()
```

[Разбор связанной реализации](symbols-0268.md#sym-267557)

Комментарий исходника

```
Unregister all Tool command sets. Call this from module shutdown.
```

<a id="sym-267567"></a>

## UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UpdateToolCommandBinding

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 63 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind=false)
```

[Разбор связанной реализации](symbols-0268.md#sym-267558)

Комментарий исходника

```
Add or remove commands relevant to Tool to the given UICommandList.
Call this when the active tool changes (eg on ToolManager.OnToolStarted / OnToolEnded)
@param bUnbind if true, commands are removed, otherwise added
```

<a id="sym-267568"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 81 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FSculptToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267569"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 82 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FVertexSculptToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267570"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 83 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FMeshGroupPaintToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267571"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 84 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FMeshVertexPaintToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267572"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 85 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FMeshAttributePaintToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267573"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 86 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FTransformToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267574"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 87 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FDrawPolygonToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267575"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 88 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FMeshSelectionToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267576"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 89 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FEditMeshMaterialsToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267577"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 90 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FMeshPlaneCutToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267578"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 91 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FCubeGridToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267579"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 92 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FEditMeshPolygonsToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267580"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 93 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FDrawAndRevolveToolActionCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267581"></a>

## UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeActions.h, строка 94 · prototype

```
UE::MeshTerrain::DECLARE_TOOL_ACTION_COMMANDS(FMegaMeshHeightSculptToolCommands)
```

[Одноимённые определения макроса](macros.md#macro-371)

<a id="sym-267582"></a>

## UE::MeshTerrain::Local::GetActiveAssetFolderPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 31 · function

```
FString UE::MeshTerrain::Local::GetActiveAssetFolderPath()
```

AST · строки 31–36

```
33 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
34 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
35 Возвращает CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : FString()
```

<a id="sym-267583"></a>

## UE::MeshTerrain::Local::MakeUniqueAssetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 39 · function

```
FString UE::MeshTerrain::Local::MakeUniqueAssetName(const FString & FolderPath,const FString & AssetBaseName)
```

AST · строки 39–46

```
41 Объявляет — FString UniquePackageName, UniqueAssetName;
42 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
43 Вызывает AssetToolsModule.Get().CreateUniqueAssetName( FolderPath + TEXT("/") + AssetBaseName, TEXT(""), UniquePackageName, UniqueAssetName)
45 Возвращает UniqueAssetName
```

<a id="sym-267584"></a>

## UE::MeshTerrain::Local::InteractiveSelectAssetPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 49 · function

```
FString UE::MeshTerrain::Local::InteractiveSelectAssetPath(const FString & DefaultAssetName,const FText & DialogTitleMessage)
```

AST · строки 49–65

```
51 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
53 Объявляет — FString UseDefaultAssetName = DefaultAssetName;
54 Объявляет — FString CurrentPath = GetActiveAssetFolderPath();
55 Если (CurrentPath.IsEmpty() == false)
57   Записывает в UseDefaultAssetName значение MakeUniqueAssetName(CurrentPath, DefaultAssetName)
60 Объявляет — FSaveAssetDialogConfig Config;
61 Записывает в Config.DefaultAssetName значение UseDefaultAssetName
62 Записывает в Config.DialogTitleOverride значение DialogTitleMessage
63 Записывает в Config.DefaultPath значение CurrentPath
64 Возвращает ContentBrowser.CreateModalSaveAssetDialog(Config)
```

<a id="sym-267585"></a>

## UE::MeshTerrain::Local::SanitizeObjectNameToAlphaNumeric

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 69 · function

```
void UE::MeshTerrain::Local::SanitizeObjectNameToAlphaNumeric(FString & ObjectName)
```

AST · строки 69–78

```
71 Перебор — for (TCHAR& Character : ObjectName)
73   Если (!FChar::IsAlnum(Character))
75     Записывает в Character значение TEXT('_')
```

<a id="sym-267586"></a>

## UE::MeshTerrain::GetWorldRelativeAssetRootPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 85 · function

```
FString UE::MeshTerrain::GetWorldRelativeAssetRootPath(const UWorld * World)
```

Границы Ctags · строки 85–100

```
87 Если (World == nullptr)
89   Записывает в World значение GEditor->bIsSimulatingInEditor ? GEditor->GetPIEWorldContext()->World() : GEditor->GetEditorWorldContext().World()
92 Если (ensure(World->GetPackage() != nullptr) == false)
94   Возвращает GetGlobalAssetRootPath()
97 Объявляет — const FString WorldPackageName = World->GetPackage()->GetName();
98 Объявляет — const FString WorldPackageFolder = FPackageName::GetLongPackagePath(WorldPackageName);
99 Возвращает WorldPackageFolder
```

<a id="sym-267587"></a>

## UE::MeshTerrain::GetGlobalAssetRootPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 102 · function

```
FString UE::MeshTerrain::GetGlobalAssetRootPath()
```

Границы Ctags · строки 102–117

```
107 Объявляет — const FString RootFilePath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::MAX);
108 Если (FString RootRelativePath, FailureReason; FPackageName::TryConvertFilenameToLongPackageName(RootFilePath, RootRelativePath, &FailureReason))
110   Возвращает RootRelativePath
112 Иначе
114   Вызывает UE_LOGF(LogTemp, Error, "Could not create global asset root path. Faiure Reason: %ls", *FailureReason)
115   Возвращает {}
```

<a id="sym-267588"></a>

## UE::MeshTerrain::GetNewAssetPathName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 119 · function

```
FString UE::MeshTerrain::GetNewAssetPathName(const FString & BaseNameIn,const UWorld * TargetWorld,FString SuggestedFolder)
```

Границы Ctags · строки 119–244

```
121 Объявляет — const UMeshTerrainModeSettings* Settings = GetDefault<UMeshTerrainModeSettings>();
122 Объявляет — const EMeshTerrainModeAssetGenerationBehavior AutoGenMode = Settings->GetAssetGenerationMode();
124 Объявляет — FString PackageFolderPath = GetGlobalAssetRootPath();
125 Объявляет — bool bFallBackToInteractiveSave = false;
127 Если (SuggestedFolder.Len() > 0 && SuggestedFolder.StartsWith("/") )
130   Записывает в PackageFolderPath значение SuggestedFolder
132 Иначе
135   Если (Settings->GetAssetGenerationLocation() == EMeshTerrainModeAssetGenerationLocation::AutoGeneratedWorldRelativeAssetPath)
137     Записывает в PackageFolderPath значение GetWorldRelativeAssetRootPath(TargetWorld)
143   Если (PackageFolderPath.StartsWith("/Temp"))
145     Если (Settings->InRestrictiveMode())
148       Записывает в bFallBackToInteractiveSave значение true
150     Иначе
154       Если (Settings->bStoreUnsavedLevelAssetsInTopLevelGameFolder)
156         Записывает в PackageFolderPath значение GetGlobalAssetRootPath()
161   Если (Settings->InRestrictiveMode())
164     Объявляет — const FString RestrictiveModeAutogenAssetPath = Settings->GetRestrictiveModeAutoGeneratedAssetPath();
165     Если (RestrictiveModeAutogenAssetPath.Len() > 0)
167       Записывает в PackageFolderPath значение FPaths::Combine(PackageFolderPath, RestrictiveModeAutogenAssetPath)
170   Иначе
173     Если (Settings->AutoGeneratedAssetPath.Len() > 0)
175       Записывает в PackageFolderPath значение FPaths::Combine(PackageFolderPath, Settings->AutoGeneratedAssetPath)
179     Если (Settings->bUsePerUserAutogenSubfolder)
181       Объявляет — FString UsernameString = Settings->AutogenSubfolderUserNameOverride.TrimStartAndEnd();
182       Если (UsernameString.IsEmpty())
184         Записывает в UsernameString значение FPlatformProcess::UserName()
186       Если (!UsernameString.IsEmpty())
188         Записывает в PackageFolderPath значение FPaths::Combine(PackageFolderPath, UsernameString)
194   Если (Settings->GetAssetGenerationLocation() == EMeshTerrainModeAssetGenerationLocation::CurrentAssetBrowserPathIfAvailable)
196     Объявляет — FString CurrentAssetPath = Local::GetActiveAssetFolderPath();
197     Если (CurrentAssetPath.IsEmpty() == false)
199       Записывает в PackageFolderPath значение CurrentAssetPath
204 Объявляет — FString ObjectBaseName = BaseNameIn;
208 Если (AutoGenMode == EMeshTerrainModeAssetGenerationBehavior::InteractivePromptToSave || bFallBackToInteractiveSave)
210   Объявляет — const FString SelectedPath = Local::InteractiveSelectAssetPath( ObjectBaseName, LOCTEXT("GenerateStaticMeshActorPathDialogWarning", "Choose Folder Path and Name for New Asset. Cancel to Discard New Asset."));
212   Если (SelectedPath.IsEmpty() == false)
214     Записывает в PackageFolderPath значение FPaths::GetPath(SelectedPath)
215     Записывает в ObjectBaseName значение FPaths::GetBaseFilename(SelectedPath, true)
217   Иначе
219     Возвращает FString()
223 Объявляет — FString UseBaseName = ObjectBaseName;
225 Если (Settings->InRestrictiveMode())
227   Вызывает Local::SanitizeObjectNameToAlphaNumeric(UseBaseName)
230 Если (Settings->bAppendRandomStringToName)
232   Объявляет — FString GuidString = UE::Modeling::GenerateRandomShortHexString();
233   Записывает в UseBaseName значение FString::Printf(TEXT("%s_%s"), *UseBaseName, *GuidString)
237 Объявляет — FString PackageNameOut, AssetNameOut;
238 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
239 Вызывает AssetToolsModule.Get().CreateUniqueAssetName( FPaths::Combine(PackageFolderPath, UseBaseName), TEXT(""), PackageNameOut, AssetNameOut)
243 Возвращает PackageNameOut
```

<a id="sym-267589"></a>

## UE::MeshTerrain::AutoSaveAsset

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 248 · function

```
bool UE::MeshTerrain::AutoSaveAsset(UObject * Asset)
```

Границы Ctags · строки 248–267

```
250 Объявляет — UPackage* AssetPackage = Asset->GetPackage();
251 Если (ensure(AssetPackage) == false)
253   Возвращает false
256 Вызывает Asset->MarkPackageDirty()
257 Вызывает FAssetRegistryModule::AssetCreated(Asset)
259 Объявляет — TArray<UPackage*> PackagesToSave;
260 Вызывает PackagesToSave.Add(AssetPackage)
262 Объявляет — bool bCheckDirty = true;
263 Объявляет — bool bPromptToSave = false;
264 Объявляет — FEditorFileUtils::EPromptReturnCode Result = FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave);
265 Вызывает ensure(Result == FEditorFileUtils::PR_Success)
266 Возвращает (Result == FEditorFileUtils::PR_Success)
```

<a id="sym-267590"></a>

## UE::MeshTerrain::OnNewAssetCreated

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.cpp, строка 273 · function

```
void UE::MeshTerrain::OnNewAssetCreated(UObject * Asset)
```

Границы Ctags · строки 273–290

```
275 Объявляет — const UMeshTerrainModeSettings* Settings = GetDefault<UMeshTerrainModeSettings>();
276 Объявляет — EMeshTerrainModeAssetGenerationBehavior AutoGenMode = Settings->GetAssetGenerationMode();
280 Если (AutoGenMode == EMeshTerrainModeAssetGenerationBehavior::AutoGenerateAndAutosave || AutoGenMode == EMeshTerrainModeAssetGenerationBehavior::InteractivePromptToSave)
283   Вызывает AutoSaveAsset(Asset)
285 Иначе
285   Если (AutoGenMode == EMeshTerrainModeAssetGenerationBehavior::AutoGenerateButDoNotAutosave)
287     Вызывает Asset->MarkPackageDirty()
288     Вызывает FAssetRegistryModule::AssetCreated(Asset)
```

<a id="sym-267591"></a>

## UE::MeshTerrain::GetNewAssetPathName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.h, строка 28 · prototype

```
FString UE::MeshTerrain::GetNewAssetPathName(const FString & BaseName,const UWorld * TargetWorld,FString SuggestedFolder)
```

[Разбор связанной реализации](symbols-0268.md#sym-267588)

Комментарий исходника

```
Determines path and name for a new Asset based on current mode settings, etc
@param BaseName desired initial string for the name
@param TargetWorld World the new Asset will be used in, which can determine its generated path based on various settings
@param SuggestedFolder a suggested path for the asset, ignored if empty
@return Path+Name for the new Asset (package)
```

<a id="sym-267592"></a>

## UE::MeshTerrain::GetWorldRelativeAssetRootPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.h, строка 35 · prototype

```
FString UE::MeshTerrain::GetWorldRelativeAssetRootPath(const UWorld * World)
```

[Разбор связанной реализации](symbols-0268.md#sym-267586)

Комментарий исходника

```
Determines the world relative asset root path.
@param World World the new Asset will be used in; if this is a nullptr then it will be set using the current world context.
@return Asset root path relative to the world.
```

<a id="sym-267593"></a>

## UE::MeshTerrain::GetGlobalAssetRootPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.h, строка 41 · prototype

```
FString UE::MeshTerrain::GetGlobalAssetRootPath()
```

[Разбор связанной реализации](symbols-0268.md#sym-267587)

Комментарий исходника

```
Determines the global asset root path.
@return Global asset root path.
```

<a id="sym-267594"></a>

## UE::MeshTerrain::OnNewAssetCreated

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.h, строка 48 · prototype

```
void UE::MeshTerrain::OnNewAssetCreated(UObject * Asset)
```

[Разбор связанной реализации](symbols-0268.md#sym-267590)

Комментарий исходника

```
Utility function that may auto-save a newly created asset depending on current mode settings,
and posts notifications for the Editor
@param Asset the new asset object (eg UStaticMesh, UTexture2D, etc)
```

<a id="sym-267595"></a>

## UE::MeshTerrain::AutoSaveAsset

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeAssetUtils.h, строка 55 · prototype

```
bool UE::MeshTerrain::AutoSaveAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0268.md#sym-267589)

Комментарий исходника

```
Utility function that will attempt to auto-save an asset, and post Editor change notifications
@param Asset the  asset object (eg UStaticMesh, UTexture2D, etc)
```

<a id="sym-267596"></a>

## UMeshTerrainModeEditableToolPaletteConfig::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.cpp, строка 7 · function

```
void UMeshTerrainModeEditableToolPaletteConfig::Initialize()
```

AST · строки 7–14

```
9 Если (!Instance)
11   Записывает в Instance значение NewObject<UMeshTerrainModeEditableToolPaletteConfig>()
12   Вызывает Instance->AddToRoot()
```

<a id="sym-267597"></a>

## UMeshTerrainModeEditableToolPaletteConfig::GetMutablePaletteConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.cpp, строка 16 · function

```
FEditableToolPaletteSettings * UMeshTerrainModeEditableToolPaletteConfig::GetMutablePaletteConfig(const FName & InstanceName)
```

AST · строки 16–24

```
18 Если (InstanceName.IsNone())
20   Возвращает nullptr
23 Возвращает &EditableToolPalettes.FindOrAdd(InstanceName)
```

<a id="sym-267598"></a>

## UMeshTerrainModeEditableToolPaletteConfig::GetConstPaletteConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.cpp, строка 26 · function

```
const FEditableToolPaletteSettings * UMeshTerrainModeEditableToolPaletteConfig::GetConstPaletteConfig(const FName & InstanceName)
```

AST · строки 26–34

```
28 Если (InstanceName.IsNone())
30   Возвращает nullptr
33 Возвращает EditableToolPalettes.Find(InstanceName)
```

<a id="sym-267599"></a>

## UMeshTerrainModeEditableToolPaletteConfig::SavePaletteConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.cpp, строка 36 · function

```
void UMeshTerrainModeEditableToolPaletteConfig::SavePaletteConfig(const FName &)
```

Передаёт управление SaveEditorConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает SaveEditorConfig()
```

<a id="sym-267600"></a>

## UMeshTerrainModeEditableToolPaletteConfig::GetMutablePaletteConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.h, строка 23 · prototype

```
FEditableToolPaletteSettings * UMeshTerrainModeEditableToolPaletteConfig::GetMutablePaletteConfig(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-0268.md#sym-267597)

Комментарий исходника

```
IEditableToolPaletteConfigManager Interface
```

<a id="sym-267601"></a>

## UMeshTerrainModeEditableToolPaletteConfig::GetConstPaletteConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.h, строка 24 · prototype

```
const FEditableToolPaletteSettings * UMeshTerrainModeEditableToolPaletteConfig::GetConstPaletteConfig(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-0268.md#sym-267598)

<a id="sym-267602"></a>

## UMeshTerrainModeEditableToolPaletteConfig::SavePaletteConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.h, строка 25 · prototype

```
void UMeshTerrainModeEditableToolPaletteConfig::SavePaletteConfig(const FName & InstanceName)
```

[Разбор связанной реализации](symbols-0268.md#sym-267599)

<a id="sym-267603"></a>

## UMeshTerrainModeEditableToolPaletteConfig::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.h, строка 27 · prototype

```
void UMeshTerrainModeEditableToolPaletteConfig::Initialize()
```

[Разбор связанной реализации](symbols-0268.md#sym-267596)

<a id="sym-267604"></a>

## UMeshTerrainModeEditableToolPaletteConfig::Get

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.h, строка 28 · function

```
UMeshTerrainModeEditableToolPaletteConfig * UMeshTerrainModeEditableToolPaletteConfig::Get()
```

AST · строки 28–28

```
28 Возвращает Instance
```

<a id="sym-267605"></a>

## UMeshTerrainModeEditableToolPaletteConfig::GetAsConfigManager

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeEditablePaletteConfig.h, строка 29 · function

```
IEditableToolPaletteConfigManager * UMeshTerrainModeEditableToolPaletteConfig::GetAsConfigManager()
```

AST · строки 29–29

```
29 Возвращает Instance
```

<a id="sym-267606"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestAcceptCancelButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.cpp, строка 12 · function

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestAcceptCancelButtonOverride(FAcceptCancelButtonOverrideParams & Params)
```

AST · строки 12–19

```
14 Если (TSharedPtr<FMeshTerrainModeToolkit> ToolkitPinned = Toolkit.Pin())
16   Возвращает ToolkitPinned->RequestAcceptCancelButtonOverride(Params)
18 Возвращает false
```

<a id="sym-267607"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestCompleteButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.cpp, строка 21 · function

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestCompleteButtonOverride(FCompleteButtonOverrideParams & Params)
```

AST · строки 21–28

```
23 Если (TSharedPtr<FMeshTerrainModeToolkit> ToolkitPinned = Toolkit.Pin())
25   Возвращает ToolkitPinned->RequestCompleteButtonOverride(Params)
27 Возвращает false
```

<a id="sym-267608"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::ClearButtonOverrides

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.cpp, строка 30 · function

```
void UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::ClearButtonOverrides()
```

AST · строки 30–36

```
32 Если (TSharedPtr<FMeshTerrainModeToolkit> ToolkitPinned = Toolkit.Pin())
34   Вызывает ToolkitPinned->ClearButtonOverrides()
```

<a id="sym-267609"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Register

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.cpp, строка 38 · function

```
UMeshTerrainModeHostCustomizationAPI * UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Register(UInteractiveToolsContext * ToolsContext,TSharedRef<FMeshTerrainModeToolkit> Toolkit)
```

AST · строки 38–64

```
41 Если (!ensure(ToolsContext && ToolsContext->ContextObjectStore))
43   Возвращает nullptr
46 Объявляет — UMeshTerrainModeHostCustomizationAPI* Found = ToolsContext->ContextObjectStore->FindContext<UMeshTerrainModeHostCustomizationAPI>();
47 Если (Found)
49   Если (!ensureMsgf(Found->Toolkit == Toolkit, TEXT("UMeshTerrainModeHostCustomizationAPI already registered, but with different toolkit. " "Do not expect multiple toolkits to provide tool overlays to customize.")))
53     Записывает в Found->Toolkit значение Toolkit
55   Возвращает Found
57 Иначе
59   Объявляет — UMeshTerrainModeHostCustomizationAPI* Instance = NewObject<UMeshTerrainModeHostCustomizationAPI>();
60   Записывает в Instance->Toolkit значение Toolkit
61   Вызывает ensure(ToolsContext->ContextObjectStore->AddContextObject(Instance))
62   Возвращает Instance
```

<a id="sym-267610"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Deregister

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.cpp, строка 66 · function

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Deregister(UInteractiveToolsContext * ToolsContext)
```

AST · строки 66–75

```
68 Если (!ensure(ToolsContext && ToolsContext->ContextObjectStore))
70   Возвращает false
73 Вызывает ToolsContext->ContextObjectStore->RemoveContextObjectsOfType(UMeshTerrainModeHostCustomizationAPI::StaticClass())
74 Возвращает true
```

<a id="sym-267611"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::SupportsAcceptCancelButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.h, строка 28 · function

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::SupportsAcceptCancelButtonOverride()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-267612"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestAcceptCancelButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.h, строка 29 · prototype

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestAcceptCancelButtonOverride(FAcceptCancelButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0268.md#sym-267606)

<a id="sym-267613"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::SupportsCompleteButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.h, строка 31 · function

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::SupportsCompleteButtonOverride()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-267614"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestCompleteButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.h, строка 32 · prototype

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::RequestCompleteButtonOverride(FCompleteButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0268.md#sym-267607)

<a id="sym-267615"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::ClearButtonOverrides

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.h, строка 34 · prototype

```
void UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::ClearButtonOverrides()
```

[Разбор связанной реализации](symbols-0268.md#sym-267608)

<a id="sym-267616"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Register

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.h, строка 37 · prototype

```
UMeshTerrainModeHostCustomizationAPI * UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Register(UInteractiveToolsContext * ToolsContext,TSharedRef<FMeshTerrainModeToolkit> Toolkit)
```

[Разбор связанной реализации](symbols-0268.md#sym-267609)

Комментарий исходника

```
Helper to create, initialize, and register a UModelingToolsHostCustomizationAPI object with the context store
```

<a id="sym-267617"></a>

## UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Deregister

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeHostCustomizationAPI.h, строка 41 · prototype

```
bool UE::MeshTerrain::UMeshTerrainModeHostCustomizationAPI::Deregister(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0268.md#sym-267610)

Комментарий исходника

```
Helper to deregister the UModelingToolsHostCustomizationAPI from the context store
```

<a id="sym-267618"></a>

## FMeshTerrainModeManagerCommands::FMeshTerrainModeManagerCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.cpp, строка 12 · function

```
FMeshTerrainModeManagerCommands::FMeshTerrainModeManagerCommands()
```

AST · строки 12–20

```
12 Инициализирует — : TCommands<FMeshTerrainModeManagerCommands>( "MeshTerrainModeManagerCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "MeshTerrainModeManagerCommands", "Modeling Mode - Tools"), // Localized context name for displaying NAME_None, // Parent FMeshTerrainModeStyle::Get()->GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-267619"></a>

## FMeshTerrainModeManagerCommands::FindToolByName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.cpp, строка 24 · function

```
TSharedPtr<FUICommandInfo> FMeshTerrainModeManagerCommands::FindToolByName(FString Name,bool & bFound) const
```

AST · строки 24–37

```
26 Записывает в bFound значение false
27 Перебор — for (const FStartToolCommand& Command : RegisteredTools)
29   Если (Command.ToolUIName.Equals(Name, ESearchCase::IgnoreCase) || (Command.ToolCommand.IsValid() && Command.ToolCommand->GetLabel().ToString().Equals(Name, ESearchCase::IgnoreCase)))
32     Записывает в bFound значение true
33     Возвращает Command.ToolCommand
36 Возвращает TSharedPtr<FUICommandInfo>()
```

<a id="sym-267620"></a>

## FMeshTerrainModeManagerCommands::GetCommandLabel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.cpp, строка 39 · function

```
FText FMeshTerrainModeManagerCommands::GetCommandLabel(TSharedPtr<const FUICommandInfo> Command,bool bShortName) const
```

AST · строки 39–53

```
41 Если (!ensure(Command.IsValid()))
43   Возвращает FText()
45 Если (const int32* Index = CommandToRegisteredToolsIndex.Find(Command.Get()))
47   Если (RegisteredTools.IsValidIndex(*Index) && !RegisteredTools[*Index].ShortName.IsEmpty())
49     Возвращает RegisteredTools[*Index].ShortName
52 Возвращает Command->GetLabel()
```

<a id="sym-267621"></a>

## FMeshTerrainModeManagerCommands::RegisterCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.cpp, строка 56 · function

```
void FMeshTerrainModeManagerCommands::RegisterCommands()
```

AST · строки 56–356

```
58 Объявляет — const UMeshTerrainModeSettings* Settings = GetDefault<UMeshTerrainModeSettings>();
71 Операция — #define REGISTER_MODELING_TOOL_COMMAND(ToolCommandInfo, ToolName, ToolTip) \ UI_COMMAND(ToolCommandInfo, ToolName, ToolTip, EUserInterfaceActionType::ToggleButton, FInputChord()); \ RegisteredTools.Add(FStartToolCommand{ ToolName, ToolCommandInfo });
74 Операция — #define REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(ToolCommandInfo, ToolName, ShortNameFText, ToolTip) \ UI_COMMAND(ToolCommandInfo, ToolName, ToolTip, EUserInterfaceActionType::ToggleButton, FInputChord()); \ RegisteredTools.Add(FStartToolCommand{ ToolName, ToolCommandInfo, ShortNameFText });
77 Операция — #define REGISTER_MODELING_TOOL_COMMAND_RADIO(ToolCommandInfo, ToolName, ToolTip) \ UI_COMMAND(ToolCommandInfo, ToolName, ToolTip, EUserInterfaceActionType::RadioButton, FInputChord()); \ RegisteredTools.Add(FStartToolCommand{ ToolName, ToolCommandInfo });
80 Операция — #define REGISTER_MODELING_ACTION_COMMAND(ToolCommandInfo, ToolName, ToolTip) \ UI_COMMAND(ToolCommandInfo, ToolName, ToolTip, EUserInterfaceActionType::Button, FInputChord()); \ RegisteredTools.Add(FStartToolCommand{ ToolName, ToolCommandInfo });
83 Операция — #define REGISTER_MODELING_ACTION_COMMAND_WITH_SHORTNAME(ToolCommandInfo, ToolName, ShortNameFText, ToolTip) \ UI_COMMAND(ToolCommandInfo, ToolName, ToolTip, EUserInterfaceActionType::Button, FInputChord()); \ RegisteredTools.Add(FStartToolCommand{ ToolName, ToolCommandInfo, ShortNameFText });
88 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddBoxPrimitiveTool, "Box", "Create new box objects")
89 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddSpherePrimitiveTool, "Sphere", "Create new sphere objects")
90 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddConePrimitiveTool, "Cone", "Create new cone objects")
91 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddTorusPrimitiveTool, "Torus", "Create new torus objects")
92 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddArrowPrimitiveTool, "Arrow", "Create new arrow objects")
93 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddDiscPrimitiveTool, "Disc", "Create new disc objects")
94 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddStairsPrimitiveTool, "Stairs", "Create new stairs objects")
95 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddCapsulePrimitiveTool, "Capsule", "Create new capsule objects")
96 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginAddCylinderPrimitiveTool, "Cylinder", LOCTEXT("BeginAddCylinderPrimitiveTool_short", "Cyl"), "Create new cylinder objects")
97 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginAddRectanglePrimitiveTool, "Rectangle", LOCTEXT("BeginAddRectanglePrimitiveTool_short", "Rect"), "Create new rectangle objects")
101 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginDrawPolygonTool, "Extrude Polygon", LOCTEXT("BeginDrawPolygonTool_short", "PolyExt"), "Draw and extrude 2D Polygons to create new objects")
102 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginDrawPolyPathTool, "Extrude Path", LOCTEXT("BeginDrawPolyPathTool_short", "PathExt"), "Draw and extrude 2D Paths to create new objects")
103 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginDrawAndRevolveTool, "Revolve Path", LOCTEXT("BeginDrawAndRevolveTool_short", "PathRev"), "Draw and revolve 2D Paths to create new objects")
104 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginRevolveSplineTool, "Revolve Spline", LOCTEXT("BeginRevolveSplineTool_short", "SplnRev"), "Revolve splines to create new objects")
105 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginRevolveBoundaryTool, "Revolve Boundary", LOCTEXT("BeginRevolveBoundaryTool_short", "BdryRev"), "Revolve Mesh boundary loops to create new objects")
106 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginCombineMeshesTool, "Merge", "Merge multiple Meshes to create new objects")
107 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginDuplicateMeshesTool, "Duplicate", LOCTEXT("BeginDuplicateMeshesTool_short", "Dupe"), "Duplicate single Meshes to create new objects")
108 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginDrawSplineTool, "Draw Spline", LOCTEXT("BeginDrawSplineTool_short", "DrwSpln"), "Draw a spline in the level")
109 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginTriangulateSplinesTool, "Mesh Splines", LOCTEXT("BeginTriangulateSplinesTool_short", "MshSpln"), "Triangulate the Spline Components of selected actors to create new objects")
112 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPolyEditTool, "PolyGroup Edit", LOCTEXT("BeginPolyEditTool_short", "PolyEd"), "Edit Meshes via PolyGroups")
113 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPolyDeformTool, "Deform PolyGroups", LOCTEXT("BeginPolyDeformTool_short", "PolyDef"), "Deform Meshes via PolyGroups")
114 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginCubeGridTool, "CubeGrid", LOCTEXT("BeginCubeGridTool_short", "CubeGr"), "Create block out Meshes using a repositionable grid")
115 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginMeshBooleanTool, "Boolean", LOCTEXT("BeginMeshBooleanTool_short", "MshBool"), "Apply Boolean operations to the two selected Meshes")
116 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginCutMeshWithMeshTool, "Mesh Cut", LOCTEXT("BeginCutMeshWithMeshTool_short", "MshCut"), "Split one Mesh into parts using a second Mesh")
117 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSubdividePolyTool, "Subdivide", LOCTEXT("BeginSubdividePolyTool_short", "SubDiv"), "Subdivide the selected Mesh via PolyGroups or triangles")
120 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginMeshSelectionTool, "Tri Select", LOCTEXT("BeginMeshSelectionTool_short", "TriSel"), "Select and edit Mesh triangles with a brush interface")
121 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginTriEditTool, "Triangle Edit", LOCTEXT("BeginTriEditTool_short", "TriEd"), "Select and Edit the Mesh vertices, edges, and triangles")
122 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginHoleFillTool, "Fill Holes", LOCTEXT("BeginHoleFillTool_short", "HFill"), "Fill holes in the selected Mesh")
123 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPlaneCutTool, "Plane Cut", LOCTEXT("BeginPlaneCutTool_short", "PlnCut"), "Cut the selected Meshes with a 3D plane")
124 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginMirrorTool, "Mirror", "Mirror the selected Meshes")
125 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginPolygonCutTool, "PolyCut", "Cut the selected Mesh with an extruded polygon")
126 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginMeshTrimTool, "Trim", "Trim/Cut the selected Mesh with the second selected Mesh")
129 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshTool, "Vertex Sculpt", LOCTEXT("BeginSculptMeshTool_short", "VSclpt"), "Vertex sculpting")
130 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginRemeshSculptMeshTool, "Dynamic Sculpt", LOCTEXT("BeginRemeshSculptMeshTool_short", "DSclpt"), "Dynamic mesh sculpting")
131 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginDisplaceMeshTool, "Displace", LOCTEXT("BeginDisplaceMeshTool_short", "Displce"), "Tessellate and Displace the selected Mesh")
132 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSmoothMeshTool, "Smooth", "Smooth the shape of the selected Mesh")
133 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginOffsetMeshTool, "Offset", "Offset the surface of the selected Mesh")
134 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginMeshSpaceDeformerTool, "Warp", "Reshape the selected Mesh using space deformers")
135 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginLatticeDeformerTool, "Lattice", "Deform the selected Mesh using a 3D lattice/grid")
138 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshMoveBrushTool, "Move", LOCTEXT("BeginSculptMeshMoveBrushTool_short", "VSclptMove"), "Move Brush")
139 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshPullKelvinBrushTool, "Grab", LOCTEXT("BeginSculptMeshPullKelvinBrushTool_short", "VSclptGrab"), "Kelvin Grab Brush")
140 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshPullSharpKelvinBrushTool, "GrabSharp", LOCTEXT("BeginSculptMeshPullSharpKelvinBrushTool_short", "VSclptSharpGrab"), "Kelvin Sharp Grab Brush")
141 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshSmoothBrushTool, "Smooth", LOCTEXT("BeginSculptMeshSmoothBrushTool_short", "VSclptSmooth"), "Smooth Brush")
142 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshSmoothFillBrushTool, "SmoothFill", LOCTEXT("BeginSculptMeshSmoothFillBrushTool_short", "VSclptSmoothFill"), "Smooth Fill Brush")
143 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshOffsetBrushTool, "SculptN", LOCTEXT("BeginSculptMeshOffsetBrushTool_short", "VSclptOffset"), "Sculpt Brush")
144 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshSculptViewBrushTool, "SculptV", LOCTEXT("BeginSculptMeshSculptViewBrushTool_short", "VSclptSculptV"), "Sculpt to View Brush")
145 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshSculptMaxBrushTool, "SculptMx", LOCTEXT("BeginSculptMeshSculptMaxBrushTool_short", "VSclptSculptMx"), "Sculpt Max Brush")
146 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshInflateBrushTool, "Inflate", LOCTEXT("BeginSculptMeshInflateBrushTool_short", "VSclptInflate"), "Inflate Brush")
147 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshScaleKelvinBrushTool, "Scale", LOCTEXT("BeginSculptMeshScaleKelvinBrushTool_short", "VSclptScaleK"), "Kelvin Scale Brush")
148 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshPinchBrushTool, "Pinch", LOCTEXT("BeginSculptMeshPinchBrushTool_short", "VSclptPinch"), "Pinch Brush")
149 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshTwistKelvinBrushTool, "Twist", LOCTEXT("BeginSculptMeshTwistKelvinBrushTool_short", "VSclptKTwist"), "Kelvin Twist Brush")
150 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshFlattenBrushTool, "Flatten", LOCTEXT("BeginSculptMeshFlattenBrushTool_short", "VSclptFlatten"), "Flatten Brush")
151 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshPlaneBrushTool, "PlaneN", LOCTEXT("BeginSculptMeshPlaneBrushTool_short", "VSclptPlaneN"), "Plane Brush")
152 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshPlaneViewAlignedBrushTool, "PlaneV", LOCTEXT("BeginSculptMeshPlaneViewAlignedBrushTool_short", "VSclptPlaneV"), "View Plane Brush")
153 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshFixedPlaneBrushTool, "PlaneW", LOCTEXT("BeginSculptMeshFixedPlaneBrushTool_short", "VSclptFixedPlane"), "Fixed Plane Brush")
154 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSculptMeshEraseLayerTool, "Erase", LOCTEXT("BeginSculptMeshEraseLayerTool_short", "Layer Erase"), "Erase Sculpt Layer")
157 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginTransformMeshesTool, "Transform", LOCTEXT("BeginTransformMeshesTool_short", "XForm"), "Transform the selected Meshes")
158 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginEditPivotTool, "Edit Pivot", LOCTEXT("BeginEditPivotTool_short", "Pivot"), "Edit the pivot points of the selected Meshes")
159 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginAddPivotActorTool, "Pivot Actor", LOCTEXT("BeginAddPivotActorTool_short", "PivotAct"), "Add actor to act as a pivot for child components")
160 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginBakeTransformTool, "Bake Transform", LOCTEXT("BeginBakeTransformTool_short", "BakeRS"), "Bake rotation and scale into the selected Meshes")
161 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAlignObjectsTool, "Align", "Align the selected Objects")
162 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginTransferMeshTool, "Transfer", "Copy the first selected Mesh to the second selected Mesh")
163 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginConvertMeshesTool, "Convert", "Convert the selected Meshes to a different type of Mesh Object")
164 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSplitMeshesTool, "Split", "Split the selected Meshes into separate parts based on connectivity, selection, material ID or PolyGroup")
165 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginPatternTool, "Pattern", "Create patterns of Meshes")
166 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginHarvestInstancesTool, "Harvest Instances", "Extract a set of InstancedStaticMeshComponents from a set of Actors")
170 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSimplifyMeshTool, "Simplify", LOCTEXT("BeginSimplifyMeshTool_short", "Simplfy"), "Simplify the selected Mesh")
171 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginRemeshMeshTool, "Remesh", "Re-triangulate the selected Mesh")
172 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginWeldEdgesTool, "Weld", "Weld overlapping Mesh edges")
173 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginRemoveOccludedTrianglesTool, "Jacket", "Remove hidden triangles from the selected Meshes")
174 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSelfUnionTool, "Union", "Boolean Union the selected Meshes, including Self-Union to resolve self-intersections")
175 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginProjectToTargetTool, "Project", "Map/re-mesh the first selected Mesh onto the second selected Mesh")
179 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginVoxelSolidifyTool, "Voxel Wrap", LOCTEXT("BeginVoxelSolidifyTool_short", "VoxWrap"), "Wrap the selected Meshes using SDFs/voxels")
180 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginVoxelBlendTool, "Voxel Blend", LOCTEXT("BeginVoxelBlendTool_short", "VoxBlnd"), "Blend the selected Meshes using SDFs/voxels")
181 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginVoxelMorphologyTool, "Voxel Offset", LOCTEXT("BeginVoxelMorphologyTool_short", "VoxMrph"), "Offset/Inset the selected Meshes using SDFs/voxels")
182 Ветка препроцессора — #if WITH_PROXYLOD
184   Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginVoxelBooleanTool, "Voxel Boolean", LOCTEXT("BeginVoxelBooleanTool_short", "VoxBool"), "Boolean the selected Meshes using SDFs/voxels")
185   Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginVoxelMergeTool, "Voxel Merge", LOCTEXT("BeginVoxelMergeTool_short", "VoxMrg"), "Merge the selected Meshes using SDFs/voxels")
189 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginMeshInspectorTool, "Inspect", LOCTEXT("BeginMeshInspectorTool_short", "Inspct"), "Inspect Mesh attributes")
190 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginEditNormalsTool, "Normals", LOCTEXT("BeginEditNormalsTool_short", "Nrmls"), "Recompute or Repair Normals")
191 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginEditTangentsTool, "Tangents", LOCTEXT("BeginEditTangentsTool_short", "Tngnts"), "Recompute Tangents")
192 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPolyGroupsTool, "Generate PolyGroups", LOCTEXT("BeginPolyGroupsTool_short", "GrpGen"), "Generate new PolyGroups")
193 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginMeshGroupPaintTool, "Paint PolyGroups", LOCTEXT("BeginMeshGroupPaintTool_short", "GrpPnt"), "Paint new PolyGroups")
194 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginMeshVertexPaintTool, "Paint Vertex Colors", LOCTEXT("BeginMeshVertexPaintTool_short", "VtxPnt"), "Paint Mesh Vertex Colors")
195 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginAttributeEditorTool, "Edit Attributes", LOCTEXT("BeginAttributeEditorTool_short", "AttrEd"), "Edit/configure Mesh attributes")
196 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginMeshAttributePaintTool, "Paint Maps", LOCTEXT("BeginMeshAttributePaintTool_short", "MapPnt"), "Paint attribute maps")
197 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginEditMeshMaterialsTool, "Edit Materials", LOCTEXT("BeginEditMeshMaterialsTool_short", "MatEd"), "Assign materials to selected triangles")
200 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginGlobalUVGenerateTool, "AutoUV", "Automatically unwrap and pack UVs")
202 Вызывает UI_COMMAND(LaunchUVEditor, "UVEditor", "Launch UV asset editor", EUserInterfaceActionType::Button, FInputChord())
203 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginGroupUVGenerateTool, "UV Unwrap", LOCTEXT("BeginGroupUVGenerateTool_short", "Unwrap"), "Recompute UVs for existing UV islands or PolyGroups")
204 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginUVProjectionTool, "Project UVs", LOCTEXT("BeginUVProjectionTool_short", "Project"), "Compute UVs via projecting to simple shapes")
205 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginUVSeamEditTool, "Edit UV Seams", LOCTEXT("BeginUVSeamEditTool_short", "SeamEd"), "Add UV seams")
206 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginTransformUVIslandsTool, "Transform UVs", LOCTEXT("BeginTransformUVIslandsTool_short", "XFormUV"), "Transform UV islands in UV space")
207 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginUVLayoutTool, "Layout UVs", LOCTEXT("BeginUVLayoutTool_short", "Layout"), "Transform and Repack existing UVs")
210 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginBakeMeshAttributeMapsTool, "Bake Textures", LOCTEXT("BeginBakeMeshAttributeMapsTool_short", "BakeTx"), "Bake textures for a target Mesh")
211 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginBakeMultiMeshAttributeMapsTool, "Bake All", LOCTEXT("BeginBakeMultiMeshAttributeMapsTool_short", "BakeAll"), "Bake textures for a target Mesh from multiple source Meshes")
212 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginBakeMeshAttributeVertexTool, "Bake Vertex Colors", LOCTEXT("BeginBakeMeshAttributeVertexTool_short", "BakeVtx"), "Bake vertex colors for a target Mesh")
213 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginBakeRenderCaptureTool, "Bake RC", LOCTEXT("BeginBakeRenderCaptureTool_short", "BakeRC"), "Bake renders into new textures for a target Mesh from multiple source Meshes")
216 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginVolumeToMeshTool, "Volume To Mesh", LOCTEXT("BeginVolumeToMeshTool_short", "Vol2Msh"), "Convert a Volume to a new Mesh Object")
217 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginMeshToVolumeTool, "Mesh To Volume", LOCTEXT("BeginMeshToVolumeTool_short", "Msh2Vol"), "Convert a Mesh to a Volume")
218 Если (!Settings->InRestrictiveMode())
220   Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginBspConversionTool, "Convert BSPs", LOCTEXT("BeginBspConversionTool_short", "BSPConv"), "Convert BSP to a new Mesh Object")
222 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPhysicsInspectorTool, "Inspect Collision", LOCTEXT("BeginPhysicsInspectorTool_short", "PInspct"), "Inspect the physics/collision geometry for selected Meshes")
223 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSimpleCollisionEditorTool, "Simple Collision Editor", LOCTEXT("BeginSimpleCollisionEditorTool_short", "SCollEdit"), "Edit the simple collision shapes for the selected Mesh")
224 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginSetCollisionGeometryTool, "Mesh To Collision", LOCTEXT("BeginSetCollisionGeometryTool_short", "Msh2Coll"), "Convert selected Meshes to Simple Collision Geometry (for last selected)")
225 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginExtractCollisionGeometryTool, "Collision To Mesh", LOCTEXT("BeginExtractCollisionGeometryTool_short", "Coll2Msh"), "Convert Simple Collision Geometry to a new Mesh Object")
228 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginLODManagerTool, "LOD Manager", LOCTEXT("BeginLODManagerTool_short", "LODMgr"), "Inspect the LODs of a Static Mesh Asset")
229 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginGenerateStaticMeshLODAssetTool, "AutoLOD", "Automatically generate a simplified LOD with baked Textures/Materials for a Mesh")
230 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginISMEditorTool, "ISM Editor", LOCTEXT("BeginISMEditorTool_short", "ISMEd"), "Edit the Instances of Instanced Static Mesh Components")
232 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginAddPatchTool, "Patch", "Add Patch")
233 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginShapeSprayTool, "Spray", "Shape Spray")
234 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginEditCollisionGeometryTool, "EditPhys", "Edit Simple Collision Geometry for selected Mesh")
236 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSkinWeightsPaintTool, "Edit Weights", "Tune the per-vertex skin weights.")
237 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSkinWeightsBindingTool, "Bind Skin", "Create default weights by binding the skin to bones.")
239 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSkeletonEditingTool, "Edit Skeleton", "Add, Remove, Reparent, Move and Rename bones.")
241 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginPolyModelTool_Inset, "Inset", "Inset the current Selected Faces")
242 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginPolyModelTool_Outset, "Outset", "Outset the current Selected Faces")
243 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginPolyModelTool_CutFaces, "Cut", "Cut the current Selected Faces")
244 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPolyModelTool_ExtrudeEdges, "Extrude Edges", LOCTEXT("BeginPolyModelTool_ExtrudeEdges_short", "ExtEdg"), "Extrude selected boundary edges.")
245 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginPolyModelTool_PushPull, "PushPull", "Push/Pull the current Selected Faces")
246 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginPolyModelTool_Bevel, "Bevel", "Bevel the current Mesh Selection (Edges or Faces)")
247 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPolyModelTool_InsertEdgeLoop, "Insert Loops", LOCTEXT("BeginPolyModelTool_InsertEdgeLoop_short", "ELoop"), "Insert Edge Loops into the Selected Mesh")
249 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPolyModelTool_PolyEd, "PolyGroup Edit", LOCTEXT("BeginPolyModelTool_PolyEd_short", "PolyEd"), "Select / Edit the current Mesh via PolyGroups")
250 Вызывает REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME(BeginPolyModelTool_TriSel, "Tri Select", LOCTEXT("BeginPolyModelTool_TriSel_short", "TriSel"), "Select / Edit the current Mesh triangles with a brush interface")
252 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(MeshSelectionModeAction_NoSelection, "Object", "Disable Mesh Element Selection (Select Objects Only)")
253 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(MeshSelectionModeAction_MeshTriangles, "Mesh Triangles", "Select Mesh Triangles")
254 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(MeshSelectionModeAction_MeshVertices, "Mesh Vertices", "Select Mesh Vertices")
255 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(MeshSelectionModeAction_MeshEdges, "Mesh Edges", "Select Mesh Edges")
256 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(MeshSelectionModeAction_GroupFaces, "PolyGroups", "Select Mesh PolyGroups")
257 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(MeshSelectionModeAction_GroupCorners, "PolyGroup Corners", "Select Mesh PolyGroup Corners/Vertices")
258 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(MeshSelectionModeAction_GroupEdges, "PolyGroup Borders", "Select Mesh PolyGroup Borders/Edges")
260 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_Delete, "Delete", "Delete the current Mesh Selection")
261 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_Retriangulate, "Clean", "Retriangulate the current Mesh or Mesh Selection")
262 Вызывает REGISTER_MODELING_ACTION_COMMAND_WITH_SHORTNAME(BeginSelectionAction_Disconnect, "Disconnect", LOCTEXT("BeginSelectionAction_Disconnect_short", "Discon"), "Disconnect the current Mesh Selection")
263 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSelectionAction_Extrude, "Extrude", "Extrude the current Mesh Selection")
264 Вызывает REGISTER_MODELING_TOOL_COMMAND(BeginSelectionAction_Offset, "Offset", "Offset the current Mesh Selection")
266 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_SelectAll, "Select All", "Select All Elements")
267 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_ExpandToConnected, "Expand To Connected", "Expand Selection to Geometrically-Connected Elements")
268 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_Invert, "Invert Selection", "Invert the current Selection")
269 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_InvertConnected, "Invert Connected", "Invert the current Selection to Geometrically-Connected Elements")
270 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_Expand, "Expand Selection", "Expand the current Selection by a ring of elements")
271 Вызывает REGISTER_MODELING_ACTION_COMMAND(BeginSelectionAction_Contract, "Contract Selection", "Contract the current Selection by a ring of elements")
273 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(SelectionDragMode_None, "None", "No drag input")
274 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(SelectionDragMode_Path, "Path", "Path drag input")
275 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(SelectionLocalFrameMode_Geometry, "From Geometry", "Gizmo orientation based on selected geometry")
276 Вызывает REGISTER_MODELING_TOOL_COMMAND_RADIO(SelectionLocalFrameMode_Object, "From Object", "Gizmo orientation based on object")
277 Вызывает REGISTER_MODELING_TOOL_COMMAND(SelectionMeshTypes_Volumes, "Volumes", "Toggle whether Volume mesh elements can be selected in the Viewport")
278 Вызывает REGISTER_MODELING_TOOL_COMMAND(SelectionMeshTypes_StaticMeshes, "Static Meshes", "Toggle whether Static Mesh mesh elements can be selected in the Viewport")
280 Вызывает REGISTER_MODELING_TOOL_COMMAND(SelectionLocking, "Lock Target", "Click to Toggle locking on the Selected Object and disallow/allow Mesh Selections")
282 Вызывает UI_COMMAND(AddToFavorites, "Add to Favorites", "Add to Favorites", EUserInterfaceActionType::Button, FInputChord())
283 Вызывает UI_COMMAND(RemoveFromFavorites, "Remove from Favorites", "Remove from Favorites", EUserInterfaceActionType::Button, FInputChord())
284 Вызывает UI_COMMAND(LoadFavoritesTools, "Faves", "Favorites", EUserInterfaceActionType::RadioButton, FInputChord())
285 Вызывает UI_COMMAND(LoadSelectionTools, "Select", "Edit Mesh Selections", EUserInterfaceActionType::RadioButton, FInputChord())
286 Вызывает UI_COMMAND(LoadShapesTools, "Shapes", "Shapes", EUserInterfaceActionType::RadioButton, FInputChord())
287 Вызывает UI_COMMAND(LoadCreateTools, "Create", "Create New Shapes", EUserInterfaceActionType::RadioButton, FInputChord())
288 Вызывает UI_COMMAND(LoadPolyTools, "Model", "Shape Modeling", EUserInterfaceActionType::RadioButton, FInputChord())
289 Вызывает UI_COMMAND(LoadTriTools, "Process", "Mesh Processing", EUserInterfaceActionType::RadioButton, FInputChord())
290 Вызывает UI_COMMAND(LoadDeformTools, "Deform", "Deformations", EUserInterfaceActionType::RadioButton, FInputChord())
291 Вызывает UI_COMMAND(LoadTransformTools, "XForm", "Transforms & Conversion", EUserInterfaceActionType::RadioButton, FInputChord())
292 Вызывает UI_COMMAND(LoadMeshOpsTools, "Mesh", "Mesh Processing", EUserInterfaceActionType::RadioButton, FInputChord())
293 Вызывает UI_COMMAND(LoadVoxOpsTools, "Voxel", "Voxel Processing", EUserInterfaceActionType::RadioButton, FInputChord())
294 Вызывает UI_COMMAND(LoadAttributesTools, "Attribs", "Mesh Attributes", EUserInterfaceActionType::RadioButton, FInputChord())
295 Вызывает UI_COMMAND(LoadUVsTools, "UVs", "Create & Edit UVs", EUserInterfaceActionType::RadioButton, FInputChord())
296 Вызывает UI_COMMAND(LoadBakingTools, "Bake", "Bake Textures & Colors", EUserInterfaceActionType::RadioButton, FInputChord())
297 Вызывает UI_COMMAND(LoadVolumeTools, "Volumes", "Volumes", EUserInterfaceActionType::RadioButton, FInputChord())
298 Вызывает UI_COMMAND(LoadLodsTools, "Misc", "Additional Utility Tools", EUserInterfaceActionType::RadioButton, FInputChord())
299 Вызывает UI_COMMAND(LoadSkinTools, "Skin", "Edit Skin Weights", EUserInterfaceActionType::RadioButton, FInputChord())
300 Вызывает UI_COMMAND(LoadSkeletonTools, "Skeleton", "Edit Bones", EUserInterfaceActionType::RadioButton, FInputChord())
303 Вызывает UI_COMMAND(BeginConvertMegaMeshTool, "Convert", "Convert the target mesh into a new Mega Mesh actor", EUserInterfaceActionType::ToggleButton, FInputChord())
304 Вызывает UI_COMMAND(BeginSplitMegaMeshTool, "Split", "Split a mesh into multiple Mega Mesh section actors", EUserInterfaceActionType::ToggleButton, FInputChord())
305 Вызывает UI_COMMAND(BeginMergeMegaMeshTool, "Merge", "Merges multiple Mega Mesh sections into a single section actor", EUserInterfaceActionType::ToggleButton, FInputChord())
306 Вызывает UI_COMMAND(BeginResectionMeshTool, "Resection", "Merge and then re-split selected sections", EUserInterfaceActionType::ToggleButton, FInputChord())
307 Вызывает UI_COMMAND(BeginStitchMegaMeshTool, "Stitch", "Stitch a regular mesh into a Mega Mesh section", EUserInterfaceActionType::ToggleButton, FInputChord())
308 Вызывает UI_COMMAND(BeginHeightmapImport, "Import Heightmap", "Create a new Mega Mesh from a heightmap", EUserInterfaceActionType::ToggleButton, FInputChord())
309 Вызывает UI_COMMAND(BeginHeightSculptTool, "Height Sculpt", "Sculpt height based on a reference surface", EUserInterfaceActionType::ToggleButton, FInputChord())
310 Вызывает UI_COMMAND(BeginExpandMegaMeshTool, "Expand", "Insert new Mega Mesh sections at section boundaries", EUserInterfaceActionType::ToggleButton, FInputChord())
312 Вызывает UI_COMMAND(BeginHeightSculptBrushTool, "Height Sculpt", "Height Sculpt", EUserInterfaceActionType::ToggleButton, FInputChord())
313 Вызывает UI_COMMAND(BeginHeightSmoothBrushTool, "Height Smooth", "Height Smooth", EUserInterfaceActionType::ToggleButton, FInputChord())
314 Вызывает UI_COMMAND(BeginHeightFlattenBrushTool, "Height Flatten", "Height Flatten", EUserInterfaceActionType::ToggleButton, FInputChord())
315 Вызывает UI_COMMAND(BeginSlopeErodeBrushTool, "Slope Erode", "Slope Erode", EUserInterfaceActionType::ToggleButton, FInputChord())
317 Вызывает UI_COMMAND(BeginCreateMegaMeshRectangleTool, "Create Rectangle", "Create a new rectangular Mega Mesh", EUserInterfaceActionType::ToggleButton, FInputChord())
318 Вызывает UI_COMMAND(BeginAddModifierTool, "Add Modifier", "Create a new Mega Mesh modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
320 Вызывает UI_COMMAND(BeginAddRemeshModifierTool, "Remesh", "Add Remesh Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
321 Вызывает UI_COMMAND(BeginAddPatchModifierTool, "Patch", "Add Patch Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
322 Вызывает UI_COMMAND(BeginAddProjectModifierTool, "Project", "Add Project Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
323 Вызывает UI_COMMAND(BeginAddInstancedPatchModifierTool, "Instanced Patch", "Add Instanced Patch Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
324 Вызывает UI_COMMAND(BeginAddTexturePatchModifierTool, "Texture Patch", "Add Texture Patch Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
325 Вызывает UI_COMMAND(BeginAddSplineModifierTool, "Spline", "Add Spline Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
326 Вызывает UI_COMMAND(BeginAddMeshLayerModifierTool, "Mesh Layer", "Add Mesh Layer Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
327 Вызывает UI_COMMAND(BeginAddNoiseModifierTool, "Noise", "Add Noise Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
328 Вызывает UI_COMMAND(BeginAddBooleanModifierTool, "Boolean", "Add Boolean Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
329 Вызывает UI_COMMAND(BeginAddLatticeModifierTool, "Lattice", "Add Lattice Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
330 Вызывает UI_COMMAND(BeginAddSplineRemeshModifierTool, "Spline Remesh", "Add Spline Remesh Modifier", EUserInterfaceActionType::ToggleButton, FInputChord())
331 Вызывает UI_COMMAND(RelaunchLastTool, "Relaunch Last MeshTerrain Tool", "Re-select the last target and restart the last tool", EUserInterfaceActionType::Button, FInputChord())
333 Вызывает UI_COMMAND(EnterShapesSubmode, "Shapes", "Shapes", EUserInterfaceActionType::ToggleButton, FInputChord())
334 Вызывает UI_COMMAND(EnterCreateSubmode, "Create", "Create", EUserInterfaceActionType::ToggleButton, FInputChord())
335 Вызывает UI_COMMAND(EnterEditSubmode, "Edit", "Edit", EUserInterfaceActionType::ToggleButton, FInputChord())
336 Вызывает UI_COMMAND(EnterSculptSubmode, "Sculpt", "Sculpt", EUserInterfaceActionType::ToggleButton, FInputChord())
337 Вызывает UI_COMMAND(EnterPaintSubmode, "Paint", "Paint", EUserInterfaceActionType::ToggleButton, FInputChord())
338 Вызывает UI_COMMAND(EnterModifiersSubmode, "Modifiers", "Modifiers", EUserInterfaceActionType::ToggleButton, FInputChord())
340 Вызывает UI_COMMAND(AcceptActiveTool, "Accept", "Accept the active Tool", EUserInterfaceActionType::Button, FInputChord())
341 Вызывает UI_COMMAND(CancelActiveTool, "Cancel", "Cancel the active Tool", EUserInterfaceActionType::Button, FInputChord())
342 Вызывает UI_COMMAND(CompleteActiveTool, "Done", "Complete the active Tool", EUserInterfaceActionType::Button, FInputChord())
345 Вызывает UI_COMMAND(AcceptOrCompleteActiveTool, "Accept or Complete", "Accept or Complete the active Tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter))
346 Вызывает UI_COMMAND(CancelOrCompleteActiveTool, "Cancel or Complete", "Cancel or Complete the active Tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
348 Цикл — for (int32 i = 0; i < RegisteredTools.Num(); ++i)
350   Вызывает CommandToRegisteredToolsIndex.Add(RegisteredTools[i].ToolCommand.Get(), i)
352 Операция — #undef REGISTER_MODELING_TOOL_COMMAND
353 Операция — #undef REGISTER_MODELING_TOOL_COMMAND_WITH_SHORTNAME
354 Операция — #undef REGISTER_MODELING_ACTION_COMMAND
355 Операция — #undef REGISTER_MODELING_ACTION_COMMAND_WITH_SHORTNAME
```

<a id="sym-267622"></a>

## FMeshTerrainModeManagerCommands::RegisterExtensionPaletteCommand

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.cpp, строка 359 · function

```
TSharedPtr<FUICommandInfo> FMeshTerrainModeManagerCommands::RegisterExtensionPaletteCommand(FName Name,const FText & Label,const FText & Tooltip,const FSlateIcon & Icon)
```

AST · строки 359–394

```
365 Если (IsRegistered())
367   Объявляет — TSharedPtr<FMeshTerrainModeManagerCommands> Commands = GetInstance().Pin();
369   Перебор — for (FDynamicExtensionCommand& ExtensionCommand : Commands->ExtensionPaletteCommands)
371     Если (ExtensionCommand.RegistrationName == Name)
373       Возвращает ExtensionCommand.Command
377   Объявляет — TSharedPtr<FUICommandInfo> NewCommandInfo;
379   Вызывает FUICommandInfo::MakeCommandInfo( Commands->AsShared(), NewCommandInfo, Name, Label, Tooltip, Icon, EUserInterfaceActionType::RadioButton, FInputChord() )
386   Объявляет — FDynamicExtensionCommand NewExtensionCommand;
387   Записывает в NewExtensionCommand.RegistrationName значение Name
388   Записывает в NewExtensionCommand.Command значение NewCommandInfo
389   Вызывает Commands->ExtensionPaletteCommands.Add(NewExtensionCommand)
390   Возвращает NewCommandInfo
391 Операция — ;
393 Возвращает TSharedPtr<FUICommandInfo>()
```

<a id="sym-267623"></a>

## FMeshTerrainModeManagerCommands::FMeshTerrainModeManagerCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.h, строка 14 · prototype

```
FMeshTerrainModeManagerCommands::FMeshTerrainModeManagerCommands()
```

[Разбор связанной реализации](symbols-0268.md#sym-267618)

<a id="sym-267624"></a>

## FMeshTerrainModeManagerCommands::FindToolByName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.h, строка 38 · prototype

```
TSharedPtr<FUICommandInfo> FMeshTerrainModeManagerCommands::FindToolByName(FString Name,bool & bFound) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267619)

Комментарий исходника

```
Find Tool start-command below by registered name (tool icon name in Mode palette)
```

<a id="sym-267625"></a>

## FMeshTerrainModeManagerCommands::GetCommandLabel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.h, строка 44 · prototype

```
FText FMeshTerrainModeManagerCommands::GetCommandLabel(TSharedPtr<const FUICommandInfo> Command,bool bShortName) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267620)

Комментарий исходника

```
Helper that gets the regular command label (result of GetLabel) or a shortened version
 if one was registered and bShortName is true.
```

<a id="sym-267626"></a>

## FMeshTerrainModeManagerCommands::RegisterCommands

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.h, строка 299 · prototype

```
void FMeshTerrainModeManagerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0268.md#sym-267621)

Комментарий исходника

```
Initialize above commands
```

<a id="sym-267627"></a>

## FMeshTerrainModeManagerCommands::RegisterExtensionPaletteCommand

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeManagerActions.h, строка 307 · prototype

```
TSharedPtr<FUICommandInfo> FMeshTerrainModeManagerCommands::RegisterExtensionPaletteCommand(FName Name,const FText & Label,const FText & Tooltip,const FSlateIcon & Icon)
```

[Разбор связанной реализации](symbols-0268.md#sym-267622)

Комментарий исходника

```
Dynamically register a new UI Command based on the given Name/Label/Tooltip/Icon.
This is intended to be used outside of RegisterCommands(), eg by Modeling Mode extensions
loaded when the Toolkit is created.
```

<a id="sym-267628"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::StartupModule

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.cpp, строка 25 · function

```
void UE::MeshTerrain::FMeshTerrainModeModule::StartupModule()
```

AST · строки 25–31

```
27 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMeshTerrainModeModule::OnPostEngineInit)
29 Вызывает FMeshTerrainDetailsSections::Initialize()
30 Вызывает RegisterCustomizations()
```

<a id="sym-267629"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::ShutdownModule

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.cpp, строка 33 · function

```
void UE::MeshTerrain::FMeshTerrainModeModule::ShutdownModule()
```

AST · строки 33–57

```
35 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
37 Вызывает FMeshTerrainModeToolActionCommands::UnregisterAllToolActions()
38 Вызывает FMeshTerrainModeManagerCommands::Unregister()
39 Вызывает FMeshTerrainModeActionCommands::Unregister()
42 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
43 Если (PropertyEditorModule)
45   Перебор — for (FName ClassName : ClassesToUnregisterOnShutdown)
47     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
49   Перебор — for (FName PropertyName : PropertiesToUnregisterOnShutdown)
51     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(PropertyName)
56 Вызывает FMeshTerrainModeStyle::Shutdown()
```

<a id="sym-267630"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::OnPostEngineInit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.cpp, строка 60 · function

```
void UE::MeshTerrain::FMeshTerrainModeModule::OnPostEngineInit()
```

AST · строки 60–79

```
63 Вызывает FMeshTerrainModeStyle::Initialize()
65 Вызывает FMeshTerrainModeToolActionCommands::RegisterAllToolActions()
66 Вызывает FMeshTerrainModeManagerCommands::Register()
67 Вызывает FMeshTerrainModeActionCommands::Register()
69 Вызывает PropertiesToUnregisterOnShutdown.Reset()
70 Вызывает ClassesToUnregisterOnShutdown.Reset()
72 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
74 Вызывает PropertyModule.RegisterCustomClassLayout("BrushBaseProperties", FOnGetDetailCustomizationInstance::CreateStatic(&UE::MeshTerrain::FBrushBasePropertiesDetails::MakeInstance))
75 Вызывает ClassesToUnregisterOnShutdown.Add(UBrushBaseProperties::StaticClass()->GetFName())
77 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("BrushToolRadius", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::MeshTerrain::FModelingToolsBrushSizeCustomization::MakeInstance))
78 Вызывает PropertiesToUnregisterOnShutdown.Add(FBrushToolRadius::StaticStruct()->GetFName())
```

<a id="sym-267631"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::RegisterCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.cpp, строка 81 · function

```
void UE::MeshTerrain::FMeshTerrainModeModule::RegisterCustomizations()
```

AST · строки 81–90

```
83 Объявляет — UE::MeshTerrain::FMeshTerrainDetailCustomizations* Customizations = UE::MeshTerrain::FMeshTerrainDetailCustomizations::Get();
86 Вызывает Customizations->RegisterCustomization(FName("SculptBrushProperties"), UE::MeshTerrain::FSculptBrushPropertiesCustomizations::MakeInstance())
88 Вызывает Customizations->RegisterCustomization(FName("MeshEditingViewProperties"), UE::MeshTerrain::FMeshEditingViewPropertiesCustomizations::MakeInstance())
```

<a id="sym-267632"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::StartupModule

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.h, строка 18 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0268.md#sym-267628)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-267633"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::ShutdownModule

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.h, строка 19 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0268.md#sym-267629)

<a id="sym-267634"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::OnPostEngineInit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.h, строка 21 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0268.md#sym-267630)

<a id="sym-267635"></a>

## UE::MeshTerrain::FMeshTerrainModeModule::RegisterCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeModule.h, строка 28 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0268.md#sym-267631)

<a id="sym-267636"></a>

## UMeshTerrainModeSelectionInteraction::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 24 · function

```
void UMeshTerrainModeSelectionInteraction::Initialize(TObjectPtr<UGeometrySelectionManager> SelectionManagerIn,TUniqueFunction<bool ()> CanChangeSelectionCallbackIn,TUniqueFunction<bool (const FInputDeviceRay &)> ExternalHitCaptureCallbackIn)
```

AST · строки 24–82

```
29 Записывает в SelectionManager значение SelectionManagerIn
31 Записывает в CanChangeSelectionCallback значение MoveTemp(CanChangeSelectionCallbackIn)
32 Записывает в ExternalHitCaptureCallback значение MoveTemp(ExternalHitCaptureCallbackIn)
35 Записывает в RectangleMarqueeInteraction значение NewObject<URectangleMarqueeInteraction>(this)
36 Вызывает RectangleMarqueeInteraction->OnDragRectangleFinished.AddUObject(this, &UMeshTerrainModeSelectionInteraction::OnMarqueeRectangleFinished)
39 Записывает в PathSelectionInteraction значение NewObject<UMeshTerrainModePathSelectionInteraction>(this)
40 Вызывает PathSelectionInteraction->Setup(this)
43 Записывает в ClickOrDragBehavior значение NewObject<USingleClickOrDragInputBehavior>()
44 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(AddToSelectionModifier, FInputDeviceState::IsShiftKeyDown)
45 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(ToggleSelectionModifier, FInputDeviceState::IsCtrlKeyDown)
46 Записывает в ClickOrDragBehavior->bBeginDragIfClickTargetNotHit значение false
47 Вызывает ClickOrDragBehavior->Initialize(this, PathSelectionInteraction)
49 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>(this)
50 Вызывает HoverBehavior->Initialize(this)
52 Записывает в BehaviorSet значение NewObject<UInputBehaviorSet>()
53 Вызывает BehaviorSet->Add(ClickOrDragBehavior, this)
54 Вызывает BehaviorSet->Add(HoverBehavior, this)
57 Вызывает UpdateActiveDragMode()
59 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
60 Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo( SelectionManager->GetToolsContext()->GizmoManager, ETransformGizmoSubElements::FullTranslateRotateScale, this, TEXT("ModelingSelectionInteraction") )
63 Вызывает TransformGizmo->SetIsNonUniformScaleAllowedFunction([]() {return true;})
64 Вызывает TransformGizmo->SetActiveTarget(TransformProxy, SelectionManager->GetToolsContext()->GizmoManager)
65 Вызывает TransformGizmo->SetVisibility(false)
67 Записывает в DragAlignmentInteraction значение NewObject<UDragAlignmentInteraction>(this)
68 Вызывает DragAlignmentInteraction->Setup( USceneSnappingManager::Find(SelectionManager->GetToolsContext()->GizmoManager) )
70 Записывает в DragAlignmentToggleBehavior значение NewObject<UKeyAsModifierInputBehavior>(this)
71 Вызывает DragAlignmentInteraction->RegisterAsBehaviorTarget(DragAlignmentToggleBehavior)
72 Вызывает BehaviorSet->Add(DragAlignmentToggleBehavior, this)
73 Вызывает DragAlignmentInteraction->AddToGizmo(TransformGizmo)
76 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UMeshTerrainModeSelectionInteraction::OnGizmoTransformChanged)
77 Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UMeshTerrainModeSelectionInteraction::OnBeginGizmoTransform)
78 Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UMeshTerrainModeSelectionInteraction::OnEndGizmoTransform)
81 Записывает в OnSelectionModifiedDelegate значение SelectionManager->OnSelectionModified.AddUObject(this, &UMeshTerrainModeSelectionInteraction::OnSelectionManager_SelectionModified)
```

<a id="sym-267637"></a>

## UMeshTerrainModeSelectionInteraction::Initialize::__anonb80e25670102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 63 · function

```
UMeshTerrainModeSelectionInteraction::Initialize::__anonb80e25670102()
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает true
```

<a id="sym-267638"></a>

## UMeshTerrainModeSelectionInteraction::Shutdown

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 84 · function

```
void UMeshTerrainModeSelectionInteraction::Shutdown()
```

AST · строки 84–96

```
86 Если (IsValid(SelectionManager))
88   Вызывает SelectionManager->OnSelectionModified.Remove(OnSelectionModifiedDelegate)
91 Если (TransformGizmo)
93   Вызывает SelectionManager->GetToolsContext()->GizmoManager->DestroyGizmo(TransformGizmo)
94   Записывает в TransformGizmo значение nullptr
```

<a id="sym-267639"></a>

## UMeshTerrainModeSelectionInteraction::Render

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 98 · function

```
void UMeshTerrainModeSelectionInteraction::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 98–104

```
100 Если (DragAlignmentInteraction)
102   Вызывает DragAlignmentInteraction->Render(RenderAPI)
```

<a id="sym-267640"></a>

## UMeshTerrainModeSelectionInteraction::DrawHUD

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 106 · function

```
void UMeshTerrainModeSelectionInteraction::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 106–112

```
108 Если (RectangleMarqueeInteraction)
110   Вызывает RectangleMarqueeInteraction->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-267641"></a>

## UMeshTerrainModeSelectionInteraction::SetActiveDragMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 114 · function

```
void UMeshTerrainModeSelectionInteraction::SetActiveDragMode(EMeshTerrainModeSelectionInteraction_DragMode NewMode)
```

AST · строки 114–121

```
116 Если (ActiveDragMode != NewMode)
118   Записывает в ActiveDragMode значение NewMode
119   Вызывает UpdateActiveDragMode()
```

<a id="sym-267642"></a>

## UMeshTerrainModeSelectionInteraction::SetLocalFrameMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 123 · function

```
void UMeshTerrainModeSelectionInteraction::SetLocalFrameMode(EMeshTerrainModeSelectionInteraction_LocalFrameMode NewLocalFrameMode)
```

AST · строки 123–130

```
125 Если (LocalFrameMode != NewLocalFrameMode)
127   Записывает в LocalFrameMode значение NewLocalFrameMode
128   Вызывает UpdateGizmoOnSelectionChange()
```

<a id="sym-267643"></a>

## UMeshTerrainModeSelectionInteraction::UpdateActiveDragMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 132 · function

```
void UMeshTerrainModeSelectionInteraction::UpdateActiveDragMode()
```

AST · строки 132–146

```
134 Если (ActiveDragMode == EMeshTerrainModeSelectionInteraction_DragMode::PathInteraction)
136   Вызывает ClickOrDragBehavior->SetDragTarget(PathSelectionInteraction)
138 Иначе
138   Если (ActiveDragMode == EMeshTerrainModeSelectionInteraction_DragMode::RectangleMarqueeInteraction)
140     Вызывает ClickOrDragBehavior->SetDragTarget(RectangleMarqueeInteraction)
142   Иначе
144     Вызывает ClickOrDragBehavior->SetDragTarget(nullptr)
```

<a id="sym-267644"></a>

## UMeshTerrainModeSelectionInteraction::OnUpdateModifierState

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 149 · function

```
void UMeshTerrainModeSelectionInteraction::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 149–160

```
152 Если (ModifierID == AddToSelectionModifier)
154   Записывает в bAddToSelectionEnabled значение bIsOn
156 Иначе
156   Если (ModifierID == ToggleSelectionModifier)
158     Записывает в bToggleSelectionEnabled значение bIsOn
```

<a id="sym-267645"></a>

## UMeshTerrainModeSelectionInteraction::ComputeSceneHits

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 163 · function

```
void UMeshTerrainModeSelectionInteraction::ComputeSceneHits(const FInputDeviceRay & ClickPos,bool & bHitActiveObjects,FInputRayHit & ActiveObjectHit,bool & bHitInactiveObjectFirst,FInputRayHit & InactiveObjectHit)
```

AST · строки 163–198

```
167 Записывает в ActiveObjectHit значение FInputRayHit()
168 Записывает в bHitActiveObjects значение SelectionManager->RayHitTest(ClickPos.WorldRay, ActiveObjectHit)
174 Записывает в bHitInactiveObjectFirst значение false
175 Записывает в InactiveObjectHit значение FInputRayHit()
176 Если (bHitActiveObjects)
178   Объявляет — TArray<const UPrimitiveComponent*> IgnoreComponents;
179   Если (ActiveObjectHit.HitObject.IsValid())
181     Если (UPrimitiveComponent* SelectionComponent = Cast<UPrimitiveComponent>(ActiveObjectHit.HitObject.Get()) )
183       Вызывает IgnoreComponents.Add(SelectionComponent)
186   Объявляет — FHitResult HitResultOut;
187   Если (ToolSceneQueriesUtil::FindNearestVisibleObjectHit(USceneSnappingManager::Find(SelectionManager->GetToolsContext()->ToolManager), HitResultOut, ClickPos.WorldRay, &IgnoreComponents, nullptr))
190     Если (HitResultOut.Distance < ActiveObjectHit.HitDepth)
192       Записывает в bHitInactiveObjectFirst значение true
193       Записывает в InactiveObjectHit.HitDepth значение HitResultOut.Distance
194       Записывает в InactiveObjectHit.bHit значение true
```

<a id="sym-267646"></a>

## UMeshTerrainModeSelectionInteraction::IsHitByClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 201 · function

```
FInputRayHit UMeshTerrainModeSelectionInteraction::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 201–261

```
204 Если ( (SelectionManager->GetMeshTopologyMode() == UGeometrySelectionManager::EMeshTopologyMode::None) || (CanChangeSelectionCallback() == false) || ExternalHitCaptureCallback(ClickPos) )
208   Возвращает FInputRayHit()
211 Объявляет — bool bHitActiveObjects, bHitInactiveObjectFirst;
212 Объявляет — FInputRayHit ActiveObjectHit, InactiveObjectHit;
213 Вызывает ComputeSceneHits(ClickPos, bHitActiveObjects, ActiveObjectHit, bHitInactiveObjectFirst, InactiveObjectHit)
231 Записывает в bClearSelectionOnClicked значение false
232 Если (SelectionManager->HasSelection())
234   Если (bHitInactiveObjectFirst)
238     Возвращает FInputRayHit()
240   Иначе
240     Если (bHitActiveObjects)
242       Возвращает ActiveObjectHit
244     Иначе
249       Возвращает FInputRayHit()
252 Иначе
254   Если (bHitActiveObjects && bHitInactiveObjectFirst == false)
256     Возвращает ActiveObjectHit
260 Возвращает FInputRayHit()
```

<a id="sym-267647"></a>

## UMeshTerrainModeSelectionInteraction::OnClicked

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 265 · function

```
void UMeshTerrainModeSelectionInteraction::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 265–282

```
268 Если (bClearSelectionOnClicked)
270   Вызывает SelectionManager->ClearSelection()
271   Записывает в bClearSelectionOnClicked значение false
272   Завершает вызов без значения
275 Объявляет — FGeometrySelectionUpdateConfig UpdateConfig = GetActiveSelectionUpdateConfig();
277 Объявляет — FGeometrySelectionUpdateResult Result;
278 Вызывает SelectionManager->UpdateSelectionViaRaycast( ClickPos.WorldRay, UpdateConfig, Result)
```

<a id="sym-267648"></a>

## UMeshTerrainModeSelectionInteraction::GetActiveSelectionUpdateConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 285 · function

```
FGeometrySelectionUpdateConfig UMeshTerrainModeSelectionInteraction::GetActiveSelectionUpdateConfig() const
```

AST · строки 285–298

```
287 Объявляет — FGeometrySelectionUpdateConfig UpdateConfig;
288 Записывает в UpdateConfig.ChangeType значение EGeometrySelectionChangeType::Replace
289 Если (bAddToSelectionEnabled)
291   Записывает в UpdateConfig.ChangeType значение EGeometrySelectionChangeType::Add
293 Иначе
293   Если (bToggleSelectionEnabled)
295     Записывает в UpdateConfig.ChangeType значение EGeometrySelectionChangeType::Remove
297 Возвращает UpdateConfig
```

<a id="sym-267649"></a>

## UMeshTerrainModeSelectionInteraction::BeginHoverSequenceHitTest

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 302 · function

```
FInputRayHit UMeshTerrainModeSelectionInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 302–320

```
304 Если ((SelectionManager->GetMeshTopologyMode() == UGeometrySelectionManager::EMeshTopologyMode::None) || (CanChangeSelectionCallback() == false) || ExternalHitCaptureCallback(PressPos))
308   Возвращает FInputRayHit()
311 Объявляет — bool bHitActiveObjects, bHitInactiveObjectFirst;
312 Объявляет — FInputRayHit ActiveObjectHit, InactiveObjectHit;
313 Вызывает ComputeSceneHits(PressPos, bHitActiveObjects, ActiveObjectHit, bHitInactiveObjectFirst, InactiveObjectHit)
315 Если (bHitActiveObjects && bHitInactiveObjectFirst == false)
317   Возвращает ActiveObjectHit
319 Возвращает FInputRayHit()
```

<a id="sym-267650"></a>

## UMeshTerrainModeSelectionInteraction::OnBeginHover

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 322 · function

```
void UMeshTerrainModeSelectionInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление SelectionManager->UpdateSelectionPreviewViaRaycast с аргументами DevicePos.WorldRay. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает SelectionManager->UpdateSelectionPreviewViaRaycast(DevicePos.WorldRay)
```

<a id="sym-267651"></a>

## UMeshTerrainModeSelectionInteraction::OnUpdateHover

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 327 · function

```
bool UMeshTerrainModeSelectionInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

Возвращает результат SelectionManager->UpdateSelectionPreviewViaRaycast с аргументами DevicePos.WorldRay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает SelectionManager->UpdateSelectionPreviewViaRaycast(DevicePos.WorldRay)
```

<a id="sym-267652"></a>

## UMeshTerrainModeSelectionInteraction::OnEndHover

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 332 · function

```
void UMeshTerrainModeSelectionInteraction::OnEndHover()
```

Передаёт управление SelectionManager->ClearSelectionPreview без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает SelectionManager->ClearSelectionPreview()
```

<a id="sym-267653"></a>

## UMeshTerrainModeSelectionInteraction::UpdateGizmoOnSelectionChange

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 340 · function

```
void UMeshTerrainModeSelectionInteraction::UpdateGizmoOnSelectionChange()
```

AST · строки 340–361

```
342 Если (SelectionManager->HasSelection() == false)
344   Вызывает TransformGizmo->SetVisibility(false)
346 Иначе
348   Вызывает TransformGizmo->SetVisibility(true)
350   Объявляет — FFrame3d SelectionFrame;
351   Если (LocalFrameMode == EMeshTerrainModeSelectionInteraction_LocalFrameMode::FromGeometry)
353     Вызывает SelectionManager->GetSelectionWorldFrame(SelectionFrame)
355   Иначе
357     Вызывает SelectionManager->GetTargetWorldFrame(SelectionFrame)
359   Вызывает TransformGizmo->ReinitializeGizmoTransform( SelectionFrame.ToFTransform() )
```

<a id="sym-267654"></a>

## UMeshTerrainModeSelectionInteraction::OnSelectionManager_SelectionModified

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 364 · function

```
void UMeshTerrainModeSelectionInteraction::OnSelectionManager_SelectionModified()
```

Передаёт управление UpdateGizmoOnSelectionChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает UpdateGizmoOnSelectionChange()
```

<a id="sym-267655"></a>

## UMeshTerrainModeSelectionInteraction::OnBeginGizmoTransform

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 371 · function

```
void UMeshTerrainModeSelectionInteraction::OnBeginGizmoTransform(UTransformProxy * Proxy)
```

AST · строки 371–384

```
373 Объявляет — FTransform Transform = Proxy->GetTransform();
374 Записывает в InitialGizmoFrame значение FFrame3d(Transform)
375 Записывает в InitialGizmoScale значение FVector3d(Transform.GetScale3D())
377 Записывает в LastTranslationDelta значение FVector3d::Zero()
378 Записывает в LastRotateDelta значение FVector4d::Zero()
379 Записывает в LastScaleDelta значение FVector3d::Zero()
381 Записывает в bInActiveTransform значение SelectionManager->BeginTransformation()
383 Вызывает OnTransformBegin.Broadcast()
```

<a id="sym-267656"></a>

## UMeshTerrainModeSelectionInteraction::OnEndGizmoTransform

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 386 · function

```
void UMeshTerrainModeSelectionInteraction::OnEndGizmoTransform(UTransformProxy * Proxy)
```

AST · строки 386–413

```
388 Если (bInActiveTransform)
393   Если (bGizmoUpdatePending)
395     Вызывает ApplyPendingTransformInteractions()
404   Записывает в bInActiveTransform значение false
406   Вызывает SelectionManager->EndTransformation()
409   Вызывает TransformGizmo->SetNewChildScale(FVector::One())
411   Вызывает OnTransformEnd.Broadcast()
```

<a id="sym-267657"></a>

## UMeshTerrainModeSelectionInteraction::OnGizmoTransformChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 415 · function

```
void UMeshTerrainModeSelectionInteraction::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 415–423

```
417 Если (bInActiveTransform)
419   Записывает в LastUpdateGizmoFrame значение FFrame3d(Transform)
420   Записывает в LastUpdateGizmoScale значение FVector3d(Transform.GetScale3D())
421   Записывает в bGizmoUpdatePending значение true
```

<a id="sym-267658"></a>

## UMeshTerrainModeSelectionInteraction::ApplyPendingTransformInteractions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 426 · function

```
void UMeshTerrainModeSelectionInteraction::ApplyPendingTransformInteractions()
```

AST · строки 426–456

```
428 Если (bInActiveTransform == false || bGizmoUpdatePending == false)
430   Завершает вызов без значения
433 Объявляет — FFrame3d CurFrame = LastUpdateGizmoFrame;
434 Объявляет — FVector3d CurScale = LastUpdateGizmoScale;
435 Объявляет — FVector3d TranslationDelta = CurFrame.Origin - InitialGizmoFrame.Origin;
436 Объявляет — FQuaterniond RotateDelta = CurFrame.Rotation - InitialGizmoFrame.Rotation;
437 Объявляет — FVector3d CurScaleDelta = CurScale - InitialGizmoScale;
439 Объявляет — bool bTransformInWorldFrame = TransformGizmo->CurrentCoordinateSystem == EToolContextCoordinateSystem::World;
442 Если ( (TranslationDelta - LastTranslationDelta).SizeSquared() > FMathf::ZeroTolerance || ((FVector4d)RotateDelta - LastRotateDelta).SizeSquared() > FMathf::ZeroTolerance || (CurScaleDelta- LastScaleDelta).SizeSquared() > FMathf::ZeroTolerance)
446   Записывает в LastTranslationDelta значение TranslationDelta
447   Записывает в LastRotateDelta значение (FVector4d)RotateDelta
448   Записывает в LastScaleDelta значение CurScaleDelta
450   Объявляет — FQuat RotationDelta = FQuat(CurFrame.Rotation * InitialGizmoFrame.Rotation.Inverse());
452   Вызывает SelectionManager->UpdateTransformation(InitialGizmoFrame.ToFTransform(), TranslationDelta, RotationDelta, CurScaleDelta, bTransformInWorldFrame)
455 Записывает в bGizmoUpdatePending значение false
```

<a id="sym-267659"></a>

## UMeshTerrainModeSelectionInteraction::OnMarqueeRectangleFinished

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 460 · function

```
void UMeshTerrainModeSelectionInteraction::OnMarqueeRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

AST · строки 460–463

```
461 Пустое тело функции.
```

<a id="sym-267660"></a>

## UMeshTerrainModePathSelectionInteraction::Setup

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 468 · function

```
void UMeshTerrainModePathSelectionInteraction::Setup(UMeshTerrainModeSelectionInteraction * SelectionInteractionIn)
```

Выполняет присваивание SelectionInteraction из SelectionInteractionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 468–472

```
471 Записывает в SelectionInteraction значение SelectionInteractionIn
```

<a id="sym-267661"></a>

## UMeshTerrainModePathSelectionInteraction::CanBeginClickDragSequence

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 475 · function

```
FInputRayHit UMeshTerrainModePathSelectionInteraction::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 475–482

```
477 Если (SelectionInteraction->GetSelectionManager()->CanBeginTrackedSelectionChange())
479   Возвращает SelectionInteraction->IsHitByClick(PressPos)
481 Возвращает FInputRayHit()
```

<a id="sym-267662"></a>

## UMeshTerrainModePathSelectionInteraction::OnClickPress

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 484 · function

```
void UMeshTerrainModePathSelectionInteraction::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 484–501

```
486 Объявляет — FGeometrySelectionUpdateConfig UpdateConfig = SelectionInteraction->GetActiveSelectionUpdateConfig();
487 Объявляет — UGeometrySelectionManager* SelectionManager = SelectionInteraction->GetSelectionManager();
489 Объявляет — bool bInitialClear = false;
490 Если (UpdateConfig.ChangeType == EGeometrySelectionChangeType::Replace)
492   Записывает в bInitialClear значение true
493   Записывает в UpdateConfig.ChangeType значение EGeometrySelectionChangeType::Add
496 Если (SelectionManager->BeginTrackedSelectionChange(UpdateConfig, bInitialClear))
498   Объявляет — FGeometrySelectionUpdateResult Result;
499   Вызывает SelectionManager->AccumulateSelectionUpdate_Raycast(PressPos.WorldRay, Result)
```

<a id="sym-267663"></a>

## UMeshTerrainModePathSelectionInteraction::OnClickDrag

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 503 · function

```
void UMeshTerrainModePathSelectionInteraction::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 503–511

```
505 Объявляет — UGeometrySelectionManager* SelectionManager = SelectionInteraction->GetSelectionManager();
506 Если (SelectionManager->IsInTrackedSelectionChange())
508   Объявляет — FGeometrySelectionUpdateResult Result;
509   Вызывает SelectionManager->AccumulateSelectionUpdate_Raycast(DragPos.WorldRay, Result)
```

<a id="sym-267664"></a>

## UMeshTerrainModePathSelectionInteraction::OnClickRelease

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 513 · function

```
void UMeshTerrainModePathSelectionInteraction::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 513–520

```
515 Объявляет — UGeometrySelectionManager* SelectionManager = SelectionInteraction->GetSelectionManager();
516 Если (SelectionManager->IsInTrackedSelectionChange())
518   Вызывает SelectionManager->EndTrackedSelectionChange()
```

<a id="sym-267665"></a>

## UMeshTerrainModePathSelectionInteraction::OnTerminateDragSequence

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.cpp, строка 522 · function

```
void UMeshTerrainModePathSelectionInteraction::OnTerminateDragSequence()
```

AST · строки 522–529

```
524 Объявляет — UGeometrySelectionManager* SelectionManager = SelectionInteraction->GetSelectionManager();
525 Если (SelectionManager->IsInTrackedSelectionChange())
527   Вызывает SelectionManager->EndTrackedSelectionChange()
```

<a id="sym-267666"></a>

## UMeshTerrainModeSelectionInteraction::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 74 · prototype

```
void UMeshTerrainModeSelectionInteraction::Initialize(TObjectPtr<UGeometrySelectionManager> SelectionManager,TUniqueFunction<bool ()> CanChangeSelectionCallbackIn,TUniqueFunction<bool (const FInputDeviceRay &)> ExternalHitCaptureCallbackIn)
```

[Разбор связанной реализации](symbols-0268.md#sym-267636)

Комментарий исходника

```
Set up the Interaction, creates and registers Behaviors/etc. 
@param CanChangeSelectionCallbackIn this function will be called to determine if the current Selection is allowed to be modified (for example, when a Tool is active, we may wish to lock selection)
```

<a id="sym-267667"></a>

## UMeshTerrainModeSelectionInteraction::Shutdown

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 79 · prototype

```
void UMeshTerrainModeSelectionInteraction::Shutdown()
```

[Разбор связанной реализации](symbols-0268.md#sym-267638)

<a id="sym-267668"></a>

## UMeshTerrainModeSelectionInteraction::GetSelectionManager

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 81 · function

```
UGeometrySelectionManager * UMeshTerrainModeSelectionInteraction::GetSelectionManager()
```

AST · строки 81–81

```
81 Возвращает SelectionManager
```

<a id="sym-267669"></a>

## UMeshTerrainModeSelectionInteraction::GetActiveSelectionUpdateConfig

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 82 · prototype

```
UE::Geometry::FGeometrySelectionUpdateConfig UMeshTerrainModeSelectionInteraction::GetActiveSelectionUpdateConfig() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267648)

<a id="sym-267670"></a>

## UMeshTerrainModeSelectionInteraction::Render

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 84 · prototype

```
void UMeshTerrainModeSelectionInteraction::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0268.md#sym-267639)

<a id="sym-267671"></a>

## UMeshTerrainModeSelectionInteraction::DrawHUD

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 85 · prototype

```
void UMeshTerrainModeSelectionInteraction::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0268.md#sym-267640)

<a id="sym-267672"></a>

## UMeshTerrainModeSelectionInteraction::GetActiveDragMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 92 · function

```
EMeshTerrainModeSelectionInteraction_DragMode UMeshTerrainModeSelectionInteraction::GetActiveDragMode() const
```

AST · строки 92–92

```
92 Возвращает ActiveDragMode
```

<a id="sym-267673"></a>

## UMeshTerrainModeSelectionInteraction::SetActiveDragMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 93 · prototype

```
void UMeshTerrainModeSelectionInteraction::SetActiveDragMode(EMeshTerrainModeSelectionInteraction_DragMode NewMode)
```

[Разбор связанной реализации](symbols-0268.md#sym-267641)

<a id="sym-267674"></a>

## UMeshTerrainModeSelectionInteraction::ApplyPendingTransformInteractions

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 100 · prototype

```
void UMeshTerrainModeSelectionInteraction::ApplyPendingTransformInteractions()
```

[Разбор связанной реализации](symbols-0268.md#sym-267658)

Комментарий исходника

```
this needs to be called from EdMode tick or rendering, to avoid mouse-interrupt priority issues
```

<a id="sym-267675"></a>

## UMeshTerrainModeSelectionInteraction::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 102 · prototype

```
UMeshTerrainModeSelectionInteraction::DECLARE_MULTICAST_DELEGATE(FOnBeginTransformInteraction)
```

Явное объявление · строки 102–102

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBeginTransformInteraction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-267676"></a>

## UMeshTerrainModeSelectionInteraction::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 105 · prototype

```
UMeshTerrainModeSelectionInteraction::DECLARE_MULTICAST_DELEGATE(FOnEndTransformInteraction)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndTransformInteraction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-267677"></a>

## UMeshTerrainModeSelectionInteraction::GetLocalFrameMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 111 · function

```
EMeshTerrainModeSelectionInteraction_LocalFrameMode UMeshTerrainModeSelectionInteraction::GetLocalFrameMode() const
```

AST · строки 111–111

```
111 Возвращает LocalFrameMode
```

<a id="sym-267678"></a>

## UMeshTerrainModeSelectionInteraction::SetLocalFrameMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 112 · prototype

```
void UMeshTerrainModeSelectionInteraction::SetLocalFrameMode(EMeshTerrainModeSelectionInteraction_LocalFrameMode NewLocalFrameMode)
```

[Разбор связанной реализации](symbols-0268.md#sym-267642)

<a id="sym-267679"></a>

## UMeshTerrainModeSelectionInteraction::GetInputBehaviors

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 131 · function

```
const UInputBehaviorSet * UMeshTerrainModeSelectionInteraction::GetInputBehaviors() const
```

AST · строки 131–134

```
133 Возвращает BehaviorSet
```

<a id="sym-267680"></a>

## UMeshTerrainModeSelectionInteraction::IsHitByClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 139 · prototype

```
FInputRayHit UMeshTerrainModeSelectionInteraction::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267646)

Комментарий исходника

```

IClickBehaviorTarget implementation
```

<a id="sym-267681"></a>

## UMeshTerrainModeSelectionInteraction::OnClicked

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 140 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267647)

<a id="sym-267682"></a>

## UMeshTerrainModeSelectionInteraction::BeginHoverSequenceHitTest

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 146 · prototype

```
FInputRayHit UMeshTerrainModeSelectionInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267649)

Комментарий исходника

```

IHoverBehaviorTarget implementation
```

<a id="sym-267683"></a>

## UMeshTerrainModeSelectionInteraction::OnBeginHover

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 147 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267650)

<a id="sym-267684"></a>

## UMeshTerrainModeSelectionInteraction::OnUpdateHover

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 148 · prototype

```
bool UMeshTerrainModeSelectionInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267651)

<a id="sym-267685"></a>

## UMeshTerrainModeSelectionInteraction::OnEndHover

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 149 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnEndHover()
```

[Разбор связанной реализации](symbols-0268.md#sym-267652)

<a id="sym-267686"></a>

## UMeshTerrainModeSelectionInteraction::OnUpdateModifierState

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 154 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0268.md#sym-267644)

Комментарий исходника

```

IModifierToggleBehaviorTarget implementation
```

<a id="sym-267687"></a>

## UMeshTerrainModeSelectionInteraction::__anon26b8c8cc0102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 160 · function

```
UMeshTerrainModeSelectionInteraction::__anon26b8c8cc0102()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает true
```

<a id="sym-267688"></a>

## UMeshTerrainModeSelectionInteraction::__anon26b8c8cc0202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 163 · function

```
UMeshTerrainModeSelectionInteraction::__anon26b8c8cc0202(const FInputDeviceRay&)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — []
163 Возвращает false
```

<a id="sym-267689"></a>

## UMeshTerrainModeSelectionInteraction::ComputeSceneHits

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 165 · prototype

```
void UMeshTerrainModeSelectionInteraction::ComputeSceneHits(const FInputDeviceRay & ClickPos,bool & bHitActiveObjects,FInputRayHit & ActiveObjectHit,bool & bHitInactiveObjectFirst,FInputRayHit & InactiveObjectHit)
```

[Разбор связанной реализации](symbols-0268.md#sym-267645)

<a id="sym-267690"></a>

## UMeshTerrainModeSelectionInteraction::OnSelectionManager_SelectionModified

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 184 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnSelectionManager_SelectionModified()
```

[Разбор связанной реализации](symbols-0268.md#sym-267654)

<a id="sym-267691"></a>

## UMeshTerrainModeSelectionInteraction::UpdateGizmoOnSelectionChange

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 210 · prototype

```
void UMeshTerrainModeSelectionInteraction::UpdateGizmoOnSelectionChange()
```

[Разбор связанной реализации](symbols-0268.md#sym-267653)

<a id="sym-267692"></a>

## UMeshTerrainModeSelectionInteraction::OnBeginGizmoTransform

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 213 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnBeginGizmoTransform(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0268.md#sym-267655)

<a id="sym-267693"></a>

## UMeshTerrainModeSelectionInteraction::OnEndGizmoTransform

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 214 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnEndGizmoTransform(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0268.md#sym-267656)

<a id="sym-267694"></a>

## UMeshTerrainModeSelectionInteraction::OnGizmoTransformChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 215 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0268.md#sym-267657)

<a id="sym-267695"></a>

## UMeshTerrainModeSelectionInteraction::UpdateActiveDragMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 220 · prototype

```
void UMeshTerrainModeSelectionInteraction::UpdateActiveDragMode()
```

[Разбор связанной реализации](symbols-0268.md#sym-267643)

<a id="sym-267696"></a>

## UMeshTerrainModeSelectionInteraction::OnMarqueeRectangleFinished

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 227 · prototype

```
void UMeshTerrainModeSelectionInteraction::OnMarqueeRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

[Разбор связанной реализации](symbols-0268.md#sym-267659)

<a id="sym-267697"></a>

## UMeshTerrainModePathSelectionInteraction::Setup

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 246 · prototype

```
void UMeshTerrainModePathSelectionInteraction::Setup(UMeshTerrainModeSelectionInteraction * SelectionInteraction)
```

[Разбор связанной реализации](symbols-0268.md#sym-267660)

<a id="sym-267698"></a>

## UMeshTerrainModePathSelectionInteraction::CanBeginClickDragSequence

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 252 · prototype

```
FInputRayHit UMeshTerrainModePathSelectionInteraction::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267661)

<a id="sym-267699"></a>

## UMeshTerrainModePathSelectionInteraction::OnClickPress

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 253 · prototype

```
void UMeshTerrainModePathSelectionInteraction::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267662)

<a id="sym-267700"></a>

## UMeshTerrainModePathSelectionInteraction::OnClickDrag

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 254 · prototype

```
void UMeshTerrainModePathSelectionInteraction::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267663)

<a id="sym-267701"></a>

## UMeshTerrainModePathSelectionInteraction::OnClickRelease

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 255 · prototype

```
void UMeshTerrainModePathSelectionInteraction::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0268.md#sym-267664)

<a id="sym-267702"></a>

## UMeshTerrainModePathSelectionInteraction::OnTerminateDragSequence

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSelectionInteraction.h, строка 256 · prototype

```
void UMeshTerrainModePathSelectionInteraction::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0268.md#sym-267665)

<a id="sym-267703"></a>

## UMeshTerrainModeSettings::GetSectionText

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.cpp, строка 11 · function

```
FText UMeshTerrainModeSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "MeshTerrainModeSettingsName", "Mesh Terrain Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("MeshTerrainModeSettingsName", "Mesh Terrain Mode")
```

<a id="sym-267704"></a>

## UMeshTerrainModeSettings::GetSectionDescription

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.cpp, строка 16 · function

```
FText UMeshTerrainModeSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "MeshTerrainModeSettingsDescription", "Configure the Mesh Terrain Editor Mode plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("MeshTerrainModeSettingsDescription", "Configure the Mesh Terrain Editor Mode plugin")
```

<a id="sym-267705"></a>

## UMeshTerrainModeCustomizationSettings::GetSectionText

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.cpp, строка 22 · function

```
FText UMeshTerrainModeCustomizationSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "MeshTerrainModeSettingsName", "Mesh Terrain Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("MeshTerrainModeSettingsName", "Mesh Terrain Mode")
```

<a id="sym-267706"></a>

## UMeshTerrainModeCustomizationSettings::GetSectionDescription

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.cpp, строка 27 · function

```
FText UMeshTerrainModeCustomizationSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "MeshTerrainModeSettingsDescription", "Configure the Mesh Terrain Editor Mode plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("MeshTerrainModeSettingsDescription", "Configure the Mesh Terrain Editor Mode plugin")
```

<a id="sym-267707"></a>

## UMeshTerrainModeSettings::GetContainerName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 69 · function

```
FName UMeshTerrainModeSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FName("Project")
```

<a id="sym-267708"></a>

## UMeshTerrainModeSettings::GetCategoryName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 70 · function

```
FName UMeshTerrainModeSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает FName("Plugins")
```

<a id="sym-267709"></a>

## UMeshTerrainModeSettings::GetSectionName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 71 · function

```
FName UMeshTerrainModeSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "MeshTerrainMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FName("MeshTerrainMode")
```

<a id="sym-267710"></a>

## UMeshTerrainModeSettings::GetSectionText

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 73 · prototype

```
UE_API FText UMeshTerrainModeSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267703)

<a id="sym-267711"></a>

## UMeshTerrainModeSettings::GetSectionDescription

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 74 · prototype

```
UE_API FText UMeshTerrainModeSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267704)

<a id="sym-267712"></a>

## UMeshTerrainModeSettings::GetAssetGenerationLocation

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 92 · function

```
EMeshTerrainModeAssetGenerationLocation UMeshTerrainModeSettings::GetAssetGenerationLocation() const
```

Выбирает возвращаемое выражение по условию bRestrictiveMode. При истинном условии вычисляется EMeshTerrainModeAssetGenerationLocation::AutoGeneratedGlobalAssetPath, при ложном — AssetGenerationLocation.

AST · строки 92–97

```
94 Возвращает bRestrictiveMode ? EMeshTerrainModeAssetGenerationLocation::AutoGeneratedGlobalAssetPath : AssetGenerationLocation
```

<a id="sym-267713"></a>

## UMeshTerrainModeSettings::SetAssetGenerationLocation

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 99 · function

```
void UMeshTerrainModeSettings::SetAssetGenerationLocation(const EMeshTerrainModeAssetGenerationLocation Location)
```

Выполняет присваивание AssetGenerationLocation из Location. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в AssetGenerationLocation значение Location
```

<a id="sym-267714"></a>

## UMeshTerrainModeSettings::GetAssetGenerationMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 104 · function

```
EMeshTerrainModeAssetGenerationBehavior UMeshTerrainModeSettings::GetAssetGenerationMode() const
```

Выбирает возвращаемое выражение по условию bRestrictiveMode. При истинном условии вычисляется EMeshTerrainModeAssetGenerationBehavior::AutoGenerateButDoNotAutosave, при ложном — AssetGenerationMode.

AST · строки 104–109

```
106 Возвращает bRestrictiveMode ? EMeshTerrainModeAssetGenerationBehavior::AutoGenerateButDoNotAutosave : AssetGenerationMode
```

<a id="sym-267715"></a>

## UMeshTerrainModeSettings::SetAssetGenerationMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 111 · function

```
void UMeshTerrainModeSettings::SetAssetGenerationMode(const EMeshTerrainModeAssetGenerationBehavior Mode)
```

Выполняет присваивание AssetGenerationMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в AssetGenerationMode значение Mode
```

<a id="sym-267716"></a>

## UMeshTerrainModeSettings::GetMeshSelectionsEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 156 · function

```
bool UMeshTerrainModeSettings::GetMeshSelectionsEnabled() const
```

AST · строки 156–159

```
158 Возвращает bEnableMeshSelections
```

<a id="sym-267717"></a>

## UMeshTerrainModeSettings::SetMeshSelectionsEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 161 · function

```
void UMeshTerrainModeSettings::SetMeshSelectionsEnabled(const bool bEnabled)
```

Выполняет присваивание bEnableMeshSelections из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–164

```
163 Записывает в bEnableMeshSelections значение bEnabled
```

<a id="sym-267718"></a>

## UMeshTerrainModeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 167 · prototype

```
UMeshTerrainModeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(UMeshTerrainModeSettingsModified,UObject *,FProperty *)
```

Явное объявление · строки 167–167

```
Объявляет многоадресный делегат. Аргументы объявления — (UMeshTerrainModeSettingsModified,UObject *,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-267719"></a>

## UMeshTerrainModeSettings::PostEditChangeProperty

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 170 · function

```
void UMeshTerrainModeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 170–175

```
172 Вызывает OnModified.Broadcast(this, PropertyChangedEvent.Property)
174 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-267720"></a>

## UMeshTerrainModeSettings::InRestrictiveMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 181 · function

```
bool UMeshTerrainModeSettings::InRestrictiveMode() const
```

AST · строки 181–184

```
183 Возвращает bRestrictiveMode
```

<a id="sym-267721"></a>

## UMeshTerrainModeSettings::SetRestrictiveMode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 186 · function

```
void UMeshTerrainModeSettings::SetRestrictiveMode(bool bEnabled)
```

Выполняет присваивание bRestrictiveMode из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в bRestrictiveMode значение bEnabled
```

<a id="sym-267722"></a>

## UMeshTerrainModeSettings::GetRestrictiveModeAutoGeneratedAssetPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 191 · function

```
FString UMeshTerrainModeSettings::GetRestrictiveModeAutoGeneratedAssetPath() const
```

AST · строки 191–194

```
193 Возвращает bRestrictiveMode ? RestrictiveModeAutoGeneratedAssetPath : FString()
```

<a id="sym-267723"></a>

## UMeshTerrainModeSettings::SetRestrictiveModeAutoGeneratedAssetPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 196 · function

```
bool UMeshTerrainModeSettings::SetRestrictiveModeAutoGeneratedAssetPath(const FString & AssetPath)
```

AST · строки 196–204

```
198 Если (bRestrictiveMode)
200   Записывает в RestrictiveModeAutoGeneratedAssetPath значение AssetPath
201   Возвращает true
203 Возвращает false
```

<a id="sym-267724"></a>

## UMeshTerrainModeCustomizationSettings::GetContainerName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 299 · function

```
FName UMeshTerrainModeCustomizationSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает FName("Editor")
```

<a id="sym-267725"></a>

## UMeshTerrainModeCustomizationSettings::GetCategoryName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 300 · function

```
FName UMeshTerrainModeCustomizationSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает FName("Plugins")
```

<a id="sym-267726"></a>

## UMeshTerrainModeCustomizationSettings::GetSectionName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 301 · function

```
FName UMeshTerrainModeCustomizationSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "MeshTerrainMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает FName("MeshTerrainMode")
```

<a id="sym-267727"></a>

## UMeshTerrainModeCustomizationSettings::GetSectionText

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 303 · prototype

```
FText UMeshTerrainModeCustomizationSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267705)

<a id="sym-267728"></a>

## UMeshTerrainModeCustomizationSettings::GetSectionDescription

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeSettings.h, строка 304 · prototype

```
FText UMeshTerrainModeCustomizationSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267706)

<a id="sym-267729"></a>

## FMeshTerrainModeStyle::InContent

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.cpp, строка 23 · function

```
FString FMeshTerrainModeStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 23–27

```
25 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MeshTerrainMode"))->GetContentDir();
26 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-267730"></a>

## FMeshTerrainModeStyle::Get

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.cpp, строка 30 · function

```
TSharedPtr<class ISlateStyle> FMeshTerrainModeStyle::Get()
```

AST · строки 30–30

```
30 Возвращает StyleSet
```

<a id="sym-267731"></a>

## FMeshTerrainModeStyle::GetStyleSetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.cpp, строка 32 · function

```
FName FMeshTerrainModeStyle::GetStyleSetName()
```

AST · строки 32–36

```
34 Объявляет — static FName MeshTerrainModeStyleName(TEXT("MeshTerrainModeStyle"));
35 Возвращает MeshTerrainModeStyleName
```

<a id="sym-267732"></a>

## FMeshTerrainModeStyle::GetBrush

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.cpp, строка 38 · function

```
const FSlateBrush * FMeshTerrainModeStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier)
```

AST · строки 38–41

```
40 Возвращает Get()->GetBrush(PropertyName, Specifier)
```

<a id="sym-267733"></a>

## FMeshTerrainModeStyle::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.cpp, строка 46 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMeshTerrainModeStyle::Initialize()
```

AST · строки 46–849

```
48 Объявляет — using namespace UE::Geometry;
51 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
52 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
53 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
54 Объявляет — const FVector2D Icon28x28(28.0f, 28.0f);
55 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
56 Объявляет — const FVector2D Icon120(120.0f, 120.0f);
59 Если (StyleSet.IsValid())
61   Завершает вызов без значения
64 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
67 Вызывает StyleSet->SetParentStyleName("EditorStyle")
69 Объявляет — const FString PluginContentDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("MeshTerrainMode"))->GetBaseDir(), TEXT("Content"));
70 Вызывает StyleSet->SetContentRoot(PluginContentDir)
71 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
73 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
93 Вызывает StyleSet->Set("LevelEditor.MeshTerrainMode", new IMAGE_BRUSH_SVG("Starship/geometry", FVector2D(20.0f, 20.0f)))
95 Вызывает StyleSet->Set("MeshTerrainMode.DefaultSettings", new FSlateImageBrush(StyleSet->RootToCoreContentDir(TEXT("../Editor/Slate/Icons/GeneralTools/Settings_40x.png")), Icon20x20))
96 Вызывает StyleSet->Set("MeshTerrainMode.SubToolArrow", new FSlateImageBrush(StyleSet->RootToCoreContentDir( // This arrow is 25x13, but 20x13 looks better TEXT("../Editor/Slate/Persona/BlendSpace/arrow_right_12x.png")), FVector2D(20,13)))
101 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.CancelActiveTool", new IMAGE_PLUGIN_BRUSH("Icons/icon_ActiveTool_Cancel_40x", Icon20x20))
102 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.CancelActiveTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_ActiveTool_Cancel_40x", Icon20x20))
103 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.AcceptActiveTool", new IMAGE_PLUGIN_BRUSH("Icons/icon_ActiveTool_Accept_40x", Icon20x20))
104 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.AcceptActiveTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_ActiveTool_Accept_40x", Icon20x20))
105 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.CompleteActiveTool", new IMAGE_PLUGIN_BRUSH("Icons/icon_ActiveTool_Accept_40x", Icon20x20))
106 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.CompleteActiveTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_ActiveTool_Accept_40x", Icon20x20))
108 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadFavoritesTools", new IMAGE_BRUSH_SVG( "Icons/LoadFavoritesTools", Icon20x20 ) )
109 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadSelectionTools", new IMAGE_BRUSH_SVG("Icons/ModSelectionObject_16", Icon20x20 ) )
110 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadShapesTools", new IMAGE_BRUSH_SVG( "Icons/LoadShapesTools", Icon20x20 ) )
111 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadCreateTools", new IMAGE_BRUSH_SVG( "Icons/LoadCreateTools", Icon20x20 ) )
112 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadPolyTools", new IMAGE_BRUSH_SVG( "Icons/LoadPolyTools", Icon20x20 ) )
113 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadTriTools", new IMAGE_BRUSH_SVG( "Icons/LoadTriTools", Icon20x20 ) )
114 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadDeformTools", new IMAGE_BRUSH_SVG( "Icons/LoadDeformTools", Icon20x20 ) )
115 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadTransformTools", new IMAGE_BRUSH_SVG( "Icons/LoadTransformTools", Icon20x20 ) )
116 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadMeshOpsTools", new IMAGE_BRUSH_SVG( "Icons/LoadMeshOpsTools", Icon20x20 ) )
117 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadVoxOpsTools", new IMAGE_BRUSH_SVG( "Icons/LoadVoxOpsTools", Icon20x20 ) )
118 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadAttributesTools", new IMAGE_BRUSH_SVG( "Icons/LoadAttributesTools", Icon20x20 ) )
119 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadUVsTools", new IMAGE_BRUSH_SVG( "Icons/LoadUVsTools", Icon20x20 ) )
120 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadBakingTools", new IMAGE_BRUSH_SVG( "Icons/LoadBakingTools", Icon20x20 ) )
121 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadVolumeTools", new IMAGE_BRUSH_SVG( "Icons/LoadVolumeTools", Icon20x20 ) )
122 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadLodsTools", new IMAGE_BRUSH_SVG( "Icons/LoadLodsTools", Icon20x20 ) )
124 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.EnterShapesSubmode", new IMAGE_BRUSH_SVG( "Icons/LoadShapesTools", Icon20x20 ) )
125 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.EnterCreateSubmode", new IMAGE_BRUSH_SVG( "Icons/LoadCreateTools", Icon20x20 ) )
126 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.EnterEditSubmode", new IMAGE_BRUSH_SVG( "Icons/LoadTriTools", Icon20x20 ) )
127 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.EnterModifiersSubmode", new IMAGE_BRUSH_SVG( "Icons/Modifier_20", Icon20x20))
128 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.EnterSculptSubmode", new IMAGE_BRUSH_SVG( "Icons/LoadDeformTools", Icon20x20 ) )
129 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.EnterPaintSubmode", new IMAGE_BRUSH_SVG( "Icons/GroupPaint", Icon20x20 ) )
131 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadSkinTools", new IMAGE_BRUSH_SVG( "Icons/Skin", Icon20x20 ) )
132 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LoadSkeletonTools", new IMAGE_BRUSH_SVG( "Icons/SkeletalEditor_20", Icon20x20 ) )
134 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginShapeSprayTool", new IMAGE_PLUGIN_BRUSH("Icons/ShapeSpray_40x", Icon20x20))
135 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginShapeSprayTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ShapeSpray_40x", Icon20x20))
138 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolygonOnMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/icon_Tool_PolygonOnMesh_40x", Icon20x20))
139 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolygonOnMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_Tool_PolygonOnMesh_40x", Icon20x20))
140 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginParameterizeMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/icon_Tool_UVGenerate_40x", Icon20x20))
141 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginParameterizeMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_Tool_UVGenerate_40x", Icon20x20))
142 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyGroupsTool", new IMAGE_PLUGIN_BRUSH("Icons/icon_Tool_PolyGroups_40x", Icon20x20))
143 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyGroupsTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/icon_Tool_PolyGroups_40x", Icon20x20))
147 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddBoxPrimitiveTool", new IMAGE_BRUSH_SVG("Icons/ModelingBox", Icon20x20))
148 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddBoxPrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingBox", Icon20x20))
149 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddCapsulePrimitiveTool", new IMAGE_BRUSH_SVG("Icons/ModelingCapsule", Icon20x20))
150 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddCapsulePrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingCapsule", Icon20x20))
151 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddCylinderPrimitiveTool", new IMAGE_BRUSH_SVG("Icons/ModelingCylinder", Icon20x20))
152 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddCylinderPrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingCylinder", Icon20x20))
153 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddConePrimitiveTool", new IMAGE_BRUSH_SVG("Icons/ModelingCone", Icon20x20))
154 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddConePrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingCone", Icon20x20))
155 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddArrowPrimitiveTool", new IMAGE_BRUSH_SVG("Icons/ModelingArrow", Icon20x20))
156 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddArrowPrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingArrow", Icon20x20))
157 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddRectanglePrimitiveTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingRectangle_x20", Icon20x20))
158 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddRectanglePrimitiveTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingRectangle_x40", Icon20x20))
159 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddDiscPrimitiveTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingDisc_x20", Icon20x20))
160 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddDiscPrimitiveTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingDisc_x40", Icon20x20))
161 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddTorusPrimitiveTool", new IMAGE_BRUSH_SVG("Icons/ModelingTorus", Icon20x20))
162 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddTorusPrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingTorus", Icon20x20))
163 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddSpherePrimitiveTool", new IMAGE_BRUSH_SVG("Icons/ModelingSphere", Icon20x20))
164 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddSpherePrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingSphere", Icon20x20))
165 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddStairsPrimitiveTool", new IMAGE_BRUSH_SVG("Icons/Staircase", Icon20x20))
166 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddStairsPrimitiveTool.Small", new IMAGE_BRUSH_SVG("Icons/Staircase", Icon20x20))
167 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawSplineTool", new IMAGE_BRUSH_SVG("Icons/GeometryDrawSpline", Icon20x20))
168 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawSplineTool.Small", new IMAGE_BRUSH_SVG("Icons/GeometryDrawSpline", Icon20x20))
170 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawPolygonTool", new IMAGE_PLUGIN_BRUSH("Icons/DrawPolygon_40x", Icon20x20))
171 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawPolygonTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/DrawPolygon_40x", Icon20x20))
172 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddPatchTool", new IMAGE_PLUGIN_BRUSH("Icons/Patch_40x", Icon20x20))
173 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddPatchTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Patch_40x", Icon20x20))
175 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSmoothMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingSmooth_x40", Icon20x20))
176 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSmoothMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingSmooth_x40", Icon20x20))
177 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/Sculpt_40x", Icon20x20))
178 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Sculpt_40x", Icon20x20))
179 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyEditTool", new IMAGE_PLUGIN_BRUSH("Icons/PolyEdit_40x", Icon20x20))
180 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyEditTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PolyEdit_40x", Icon20x20))
181 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSubdividePolyTool", new IMAGE_BRUSH_SVG("Icons/ModelingSubD", Icon20x20))
182 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSubdividePolyTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingSubD", Icon20x20))
183 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTriEditTool", new IMAGE_PLUGIN_BRUSH("Icons/TriEdit_40x", Icon20x20))
184 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTriEditTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/TriEdit_40x", Icon20x20))
187 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDisplaceMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/Displace_40x", Icon20x20))
188 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDisplaceMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Displace_40x", Icon20x20))
189 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTransformMeshesTool", new IMAGE_PLUGIN_BRUSH("Icons/Transform_40x", Icon20x20))
190 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTransformMeshesTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Transform_40x", Icon20x20))
192 Объявляет — constexpr int VertexSculptColorIdx = 0;
193 Объявляет — const FLinearColor VertexSculptColor = LinearColors::SelectColor<FLinearColor>(VertexSculptColorIdx);
194 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshMoveBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushMove", Icon40x40, VertexSculptColor))
195 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshMoveBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushMove", Icon20x20, VertexSculptColor))
196 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPullKelvinBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushGrab", Icon40x40, VertexSculptColor))
197 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPullKelvinBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushGrab", Icon20x20, VertexSculptColor))
198 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPullSharpKelvinBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushGrabSharp", Icon40x40, VertexSculptColor))
199 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPullSharpKelvinBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushGrabSharp", Icon20x20, VertexSculptColor))
200 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSmoothBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSmooth", Icon40x40, VertexSculptColor))
201 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSmoothBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSmooth", Icon20x20, VertexSculptColor))
202 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSmoothFillBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSmoothFill", Icon40x40, VertexSculptColor))
203 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSmoothFillBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSmoothFill", Icon20x20, VertexSculptColor))
204 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshOffsetBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSculptN", Icon40x40, VertexSculptColor))
205 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshOffsetBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSculptN", Icon20x20, VertexSculptColor))
206 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSculptViewBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSculptV", Icon40x40, VertexSculptColor))
207 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSculptViewBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSculptV", Icon20x20, VertexSculptColor))
208 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSculptMaxBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSculptMX", Icon40x40, VertexSculptColor))
209 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshSculptMaxBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushSculptMX", Icon20x20, VertexSculptColor))
210 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshInflateBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushInflate", Icon40x40, VertexSculptColor))
211 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshInflateBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushInflate", Icon20x20, VertexSculptColor))
212 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshScaleKelvinBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushScale", Icon40x40, VertexSculptColor))
213 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshScaleKelvinBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushScale", Icon20x20, VertexSculptColor))
214 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPinchBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPinch", Icon40x40, VertexSculptColor))
215 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPinchBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPinch", Icon20x20, VertexSculptColor))
216 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshTwistKelvinBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushTwist", Icon40x40, VertexSculptColor))
217 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshTwistKelvinBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushTwist", Icon20x20, VertexSculptColor))
218 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshFlattenBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushFlatten", Icon40x40, VertexSculptColor))
219 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshFlattenBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushFlatten", Icon20x20, VertexSculptColor))
220 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPlaneBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPlaneN", Icon40x40, VertexSculptColor))
221 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPlaneBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPlaneN", Icon20x20, VertexSculptColor))
222 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPlaneViewAlignedBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPlaneV", Icon40x40, VertexSculptColor))
223 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshPlaneViewAlignedBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPlaneV", Icon20x20, VertexSculptColor))
224 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshFixedPlaneBrushTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPlaneW", Icon40x40, VertexSculptColor))
225 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshFixedPlaneBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushPlaneW", Icon20x20, VertexSculptColor))
226 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshEraseLayerTool", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushErase", Icon40x40, VertexSculptColor))
227 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSculptMeshEraseLayerTool.Small", new IMAGE_BRUSH_SVG("Icons/BrushToolIcons/BrushErase", Icon20x20, VertexSculptColor))
229 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRemeshSculptMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/DynaSculpt_40x", Icon20x20))
230 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRemeshSculptMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/DynaSculpt_40x", Icon20x20))
231 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRemeshMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/Remesh_40x", Icon20x20))
232 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRemeshMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Remesh_40x", Icon20x20))
233 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginProjectToTargetTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingRemeshToTarget_x40", Icon20x20))
234 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginProjectToTargetTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingRemeshToTarget_x40", Icon20x20))
237 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSimplifyMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/Simplify_40x", Icon20x20))
238 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSimplifyMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Simplify_40x", Icon20x20))
239 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditNormalsTool", new IMAGE_PLUGIN_BRUSH("Icons/Normals_40x", Icon20x20))
240 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditNormalsTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Normals_40x", Icon20x20))
241 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditTangentsTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingTangents_x40", Icon20x20))
242 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditTangentsTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingTangents_x40", Icon20x20))
243 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginUVSeamEditTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingUVSeamEdit_x40", Icon20x20))
244 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginUVSeamEditTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingUVSeamEdit_x40", Icon20x20))
245 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeMeshAttributeMapsTool", new IMAGE_BRUSH_SVG("Icons/BakeTexture", Icon20x20))
246 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeMeshAttributeMapsTool.Small", new IMAGE_BRUSH_SVG("Icons/BakeTexture", Icon20x20))
247 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeMultiMeshAttributeMapsTool", new IMAGE_BRUSH_SVG("Icons/BakeAll", Icon20x20))
248 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeMultiMeshAttributeMapsTool.Small", new IMAGE_BRUSH_SVG("Icons/BakeAll", Icon20x20))
249 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeRenderCaptureTool", new IMAGE_BRUSH_SVG("Icons/BakeRenderCapture", Icon20x20))
250 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeRenderCaptureTool.Small", new IMAGE_BRUSH_SVG("Icons/BakeRenderCapture", Icon20x20))
251 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeMeshAttributeVertexTool", new IMAGE_BRUSH_SVG("Icons/BakeVertex", Icon20x20))
252 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeMeshAttributeVertexTool.Small", new IMAGE_BRUSH_SVG("Icons/BakeVertex", Icon20x20))
255 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHoleFillTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingHoleFill_x40", Icon20x20))
256 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHoleFillTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingHoleFill_x40", Icon20x20))
257 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginUVProjectionTool", new IMAGE_PLUGIN_BRUSH("Icons/UVProjection_40x", Icon20x20))
258 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginUVProjectionTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/UVProjection_40x", Icon20x20))
261 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelMergeTool", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon20x20))
262 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelMergeTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon20x20))
263 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelBooleanTool", new IMAGE_PLUGIN_BRUSH("Icons/VoxBoolean_40x", Icon20x20))
264 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelBooleanTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/VoxBoolean_40x", Icon20x20))
269 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPlaneCutTool", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon20x20))
270 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPlaneCutTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon20x20))
271 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMirrorTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMirror_x40", Icon20x20))
272 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMirrorTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMirror_x40", Icon20x20))
273 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginOffsetMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingOffset_x40", Icon20x20))
274 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginOffsetMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingOffset_x40", Icon20x20))
275 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDisplaceMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingDisplace_x40", Icon20x20))
276 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDisplaceMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingDisplace_x40", Icon20x20))
277 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshSelectionTool", new IMAGE_PLUGIN_BRUSH("Icons/MeshSelect_40x", Icon20x20))
278 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshSelectionTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/MeshSelect_40x", Icon20x20))
280 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshInspectorTool", new IMAGE_PLUGIN_BRUSH("Icons/Inspector_40x", Icon20x20))
281 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshInspectorTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Inspector_40x", Icon20x20))
282 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginWeldEdgesTool", new IMAGE_PLUGIN_BRUSH("Icons/WeldEdges_40x", Icon20x20))
283 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginWeldEdgesTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/WeldEdges_40x", Icon20x20))
284 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAttributeEditorTool", new IMAGE_PLUGIN_BRUSH("Icons/AttributeEditor_40x", Icon20x20))
285 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAttributeEditorTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/AttributeEditor_40x", Icon20x20))
287 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAlignObjectsTool", new FSlateImageBrush(StyleSet->RootToCoreContentDir(TEXT("../Editor/Slate/Icons/GeneralTools/Align_40x.png")), Icon20x20))
288 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAlignObjectsTool.Small", new FSlateImageBrush(StyleSet->RootToCoreContentDir(TEXT("../Editor/Slate/Icons/GeneralTools/Align_40x.png")), Icon20x20))
289 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTransferMeshTool", new FSlateImageBrush(StyleSet->RootToCoreContentDir(TEXT("../Editor/Slate/Icons/GeneralTools/Next_40x.png")), Icon20x20))
290 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTransferMeshTool.Small", new FSlateImageBrush(StyleSet->RootToCoreContentDir(TEXT("../Editor/Slate/Icons/GeneralTools/Next_40x.png")), Icon20x20))
291 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGlobalUVGenerateTool", new IMAGE_PLUGIN_BRUSH("Icons/AutoUnwrap_40x", Icon20x20))
292 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGlobalUVGenerateTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/AutoUnwrap_40x", Icon20x20))
293 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeTransformTool", new IMAGE_BRUSH_SVG("Icons/GeometryBakeXForm", Icon20x20))
294 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBakeTransformTool.Small", new IMAGE_BRUSH_SVG("Icons/GeometryBakeXForm", Icon20x20))
295 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCombineMeshesTool", new IMAGE_BRUSH_SVG("Icons/GeometryCombine", Icon20x20))
296 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCombineMeshesTool.Small", new IMAGE_BRUSH_SVG("Icons/GeometryCombine", Icon20x20))
297 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDuplicateMeshesTool", new IMAGE_PLUGIN_BRUSH("Icons/Duplicate_40x", Icon20x20))
298 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDuplicateMeshesTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Duplicate_40x", Icon20x20))
299 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditMeshMaterialsTool", new IMAGE_PLUGIN_BRUSH("Icons/EditMats_40x", Icon20x20))
300 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditMeshMaterialsTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/EditMats_40x", Icon20x20))
301 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditPivotTool", new IMAGE_PLUGIN_BRUSH("Icons/EditPivot_40x", Icon20x20))
302 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginEditPivotTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/EditPivot_40x", Icon20x20))
303 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddPivotActorTool", new IMAGE_BRUSH_SVG("Icons/Pivot", Icon20x20))
304 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddPivotActorTool.Small", new IMAGE_BRUSH_SVG("Icons/Pivot", Icon20x20))
305 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGroupUVGenerateTool", new IMAGE_PLUGIN_BRUSH("Icons/GroupUnwrap_40x", Icon20x20))
306 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGroupUVGenerateTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/GroupUnwrap_40x", Icon20x20))
307 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRemoveOccludedTrianglesTool", new IMAGE_PLUGIN_BRUSH("Icons/Jacketing_40x", Icon20x20))
308 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRemoveOccludedTrianglesTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Jacketing_40x", Icon20x20))
309 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolygonCutTool", new IMAGE_PLUGIN_BRUSH("Icons/PolyCut_40x", Icon20x20))
310 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolygonCutTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PolyCut_40x", Icon20x20))
311 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyDeformTool", new IMAGE_PLUGIN_BRUSH("Icons/PolyDeform_40x", Icon20x20))
312 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyDeformTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PolyDeform_40x", Icon20x20))
313 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyGroupsTool", new IMAGE_PLUGIN_BRUSH("Icons/PolyGroups_40x", Icon20x20))
314 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyGroupsTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PolyGroups_40x", Icon20x20))
315 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawPolyPathTool", new IMAGE_PLUGIN_BRUSH("Icons/PolyPath_40x", Icon20x20))
316 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawPolyPathTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PolyPath_40x", Icon20x20))
317 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawAndRevolveTool", new IMAGE_BRUSH_SVG("Icons/ModelingDrawAndRevolve", Icon20x20))
318 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginDrawAndRevolveTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingDrawAndRevolve", Icon20x20))
319 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRevolveBoundaryTool", new IMAGE_BRUSH_SVG("Icons/ModelingRevolveBoundary", Icon20x20))
320 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRevolveBoundaryTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingRevolveBoundary", Icon20x20))
321 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRevolveSplineTool", new IMAGE_BRUSH_SVG("Icons/ModelingRevolveSpline", Icon20x20))
322 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginRevolveSplineTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingRevolveSpline", Icon20x20))
323 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTriangulateSplinesTool", new IMAGE_BRUSH_SVG("Icons/ModelingTriangulateSpline", Icon20x20))
324 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTriangulateSplinesTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingTriangulateSpline", Icon20x20))
325 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginISMEditorTool", new IMAGE_BRUSH_SVG("Icons/ModelingISMEditor", Icon20x20))
326 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginISMEditorTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingISMEditor", Icon20x20))
327 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCubeGridTool", new IMAGE_BRUSH_SVG("Icons/CubeGrid", Icon20x20))
328 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCubeGridTool.Small", new IMAGE_BRUSH_SVG("Icons/CubeGrid", Icon20x20))
329 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshBooleanTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMeshBoolean_x40", Icon20x20))
330 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshBooleanTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMeshBoolean_x20", Icon20x20))
331 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshTrimTool", new IMAGE_BRUSH_SVG("Icons/ModelingTrim", Icon20x20))
332 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshTrimTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingTrim", Icon20x20))
333 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCutMeshWithMeshTool", new IMAGE_BRUSH_SVG("Icons/ModelingMeshCut", Icon20x20))
334 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCutMeshWithMeshTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingMeshCut", Icon20x20))
335 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelfUnionTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingSelfUnion_x40", Icon20x20))
336 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelfUnionTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingSelfUnion_x20", Icon20x20))
337 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelSolidifyTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVoxSolidify_x40", Icon20x20))
338 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelSolidifyTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVoxSolidify_x20", Icon20x20))
339 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelBlendTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVoxBlend_x40", Icon20x20))
340 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelBlendTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVoxBlend_x20", Icon20x20))
341 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelMorphologyTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVoxMorphology_x40", Icon20x20))
342 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVoxelMorphologyTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVoxMorphology_x20", Icon20x20))
343 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshSpaceDeformerTool", new IMAGE_PLUGIN_BRUSH("Icons/SpaceDeform_40x", Icon20x20))
344 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshSpaceDeformerTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/SpaceDeform_40x", Icon20x20))
345 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshAttributePaintTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingAttributePaint_x40", Icon20x20))
346 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshAttributePaintTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingAttributePaint_x40", Icon20x20))
347 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTransformUVIslandsTool", new IMAGE_PLUGIN_BRUSH("Icons/TransformUVs_40x", Icon20x20))
348 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginTransformUVIslandsTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/TransformUVs_40x", Icon20x20))
349 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginUVLayoutTool", new IMAGE_PLUGIN_BRUSH("Icons/UVLayout_40x", Icon20x20))
350 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginUVLayoutTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/UVLayout_40x", Icon20x20))
351 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LaunchUVEditor", new IMAGE_BRUSH_SVG("Icons/UVEditor", Icon20x20))
352 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.LaunchUVEditor.Small", new IMAGE_BRUSH_SVG("Icons/UVEditor", Icon20x20))
354 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshGroupPaintTool", new IMAGE_BRUSH_SVG("Icons/GroupPaint", Icon20x20))
355 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshGroupPaintTool.Small", new IMAGE_BRUSH_SVG("Icons/GroupPaint", Icon20x20))
356 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginLatticeDeformerTool", new IMAGE_BRUSH_SVG("Icons/LatticeDeformation", Icon20x20))
357 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginLatticeDeformerTool.Small", new IMAGE_BRUSH_SVG("Icons/LatticeDeformation", Icon20x20))
358 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginConvertMeshesTool", new IMAGE_BRUSH_SVG("Icons/Convert_20", Icon20x20))
359 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginConvertMeshesTool.Small", new IMAGE_BRUSH_SVG("Icons/Convert_20", Icon20x20))
360 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSplitMeshesTool", new IMAGE_BRUSH_SVG("Icons/GeometrySplit", Icon20x20))
361 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSplitMeshesTool.Small", new IMAGE_BRUSH_SVG("Icons/GeometrySplit", Icon20x20))
362 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPatternTool", new IMAGE_BRUSH_SVG("Icons/ModelingPattern", Icon20x20))
363 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPatternTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingPattern", Icon20x20))
364 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHarvestInstancesTool", new IMAGE_BRUSH_SVG("Icons/HarvestInstances", Icon20x20))
365 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHarvestInstancesTool.Small", new IMAGE_BRUSH_SVG("Icons/HarvestInstances", Icon20x20))
366 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshVertexPaintTool", new IMAGE_BRUSH_SVG("Icons/PaintVertexColors", Icon20x20))
367 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshVertexPaintTool.Small", new IMAGE_BRUSH_SVG("Icons/PaintVertexColors", Icon20x20))
370 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVolumeToMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVol2Mesh_x40", Icon20x20))
371 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginVolumeToMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingVol2Mesh_x40", Icon20x20))
372 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshToVolumeTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMesh2Vol_x40", Icon20x20))
373 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMeshToVolumeTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMesh2Vol_x40", Icon20x20))
374 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBspConversionTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingBSPConversion_x40", Icon20x20))
375 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginBspConversionTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingBSPConversion_x40", Icon20x20))
376 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPhysicsInspectorTool", new IMAGE_BRUSH_SVG("Icons/InspectCollision", Icon20x20))
377 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPhysicsInspectorTool.Small", new IMAGE_BRUSH_SVG("Icons/InspectCollision", Icon20x20))
378 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSetCollisionGeometryTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMeshToCollision_x40", Icon20x20))
379 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSetCollisionGeometryTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/ModelingMeshToCollision_x40", Icon20x20))
380 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginExtractCollisionGeometryTool", new IMAGE_PLUGIN_BRUSH("Icons/ModelingCollisionToMesh_x40", Icon20x20))
381 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginExtractCollisionGeometryTool.Small",new IMAGE_PLUGIN_BRUSH("Icons/ModelingCollisionToMesh_x40", Icon20x20))
382 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSimpleCollisionEditorTool", new IMAGE_BRUSH_SVG("Icons/SimpleCollisionEditor", Icon20x20))
383 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSimpleCollisionEditorTool.Small", new IMAGE_BRUSH_SVG("Icons/SimpleCollisionEditor", Icon20x20))
385 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGenerateStaticMeshLODAssetTool", new IMAGE_BRUSH_SVG("Icons/AutoLOD", Icon20x20))
386 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGenerateStaticMeshLODAssetTool.Small", new IMAGE_BRUSH_SVG("Icons/AutoLOD", Icon20x20))
387 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginLODManagerTool", new IMAGE_BRUSH_SVG("Icons/ModelingLODManager", Icon20x20))
388 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginLODManagerTool.Small", new IMAGE_BRUSH_SVG("Icons/ModelingLODManager", Icon20x20))
390 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGroomCardsEditorTool", new IMAGE_BRUSH_SVG("Icons/CardsEditor", Icon20x20))
391 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGroomCardsEditorTool.Small", new IMAGE_BRUSH_SVG("Icons/CardsEditor", Icon20x20))
392 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGenerateLODMeshesTool", new IMAGE_BRUSH_SVG("Icons/GenLODs", Icon20x20))
393 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGenerateLODMeshesTool.Small", new IMAGE_BRUSH_SVG("Icons/GenLODs", Icon20x20))
394 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGroomToMeshTool", new IMAGE_BRUSH_SVG("Icons/HairHelmet", Icon20x20))
395 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginGroomToMeshTool.Small", new IMAGE_BRUSH_SVG("Icons/HairHelmet", Icon20x20))
397 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSkeletonEditingTool", new IMAGE_BRUSH_SVG("Icons/SkeletalEditor_20", Icon20x20))
398 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSkinWeightsBindingTool", new IMAGE_BRUSH_SVG("Icons/BindSkin", Icon20x20))
399 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSkinWeightsPaintTool", new IMAGE_BRUSH_SVG("Icons/EditWeights", Icon20x20))
400 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSkinWeightsPaintTool.Small", new IMAGE_BRUSH_SVG("Icons/EditWeights", Icon20x20))
402 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshSelectionModeAction_NoSelection", new IMAGE_BRUSH_SVG("Icons/ModSelectionObject_16", Icon20x20))
403 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshSelectionModeAction_MeshTriangles", new IMAGE_BRUSH_SVG("Icons/ModSelectionPolys_16", Icon20x20))
404 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshSelectionModeAction_MeshVertices", new IMAGE_BRUSH_SVG("Icons/ModSelectionVerts_16", Icon20x20))
405 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshSelectionModeAction_MeshEdges", new IMAGE_BRUSH_SVG("Icons/ModSelectionEdges_16", Icon20x20))
406 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshSelectionModeAction_GroupFaces", new IMAGE_BRUSH_SVG("Icons/ModSelectionPolygroupFaces_16", Icon20x20))
407 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshSelectionModeAction_GroupCorners", new IMAGE_BRUSH_SVG("Icons/ModSelectionPolygroupVerts_16", Icon20x20))
408 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshSelectionModeAction_GroupEdges", new IMAGE_BRUSH_SVG("Icons/ModSelectionPolygroupEdges_16", Icon20x20))
410 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.MeshElementSelection", new IMAGE_BRUSH_SVG("Icons/MeshSelect_16", Icon20x20))
412 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_SelectAll", new IMAGE_BRUSH_SVG("Icons/ModSelectionAll_16", Icon20x20))
413 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Invert", new IMAGE_BRUSH_SVG("Icons/ModSelectionInverse_16", Icon20x20))
414 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_ExpandToConnected", new IMAGE_BRUSH_SVG("Icons/ModSelectionConnected_16", Icon20x20))
415 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_InvertConnected", new IMAGE_BRUSH_SVG("Icons/ModSelectionConnectedInverse_16", Icon20x20))
416 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Expand", new IMAGE_BRUSH_SVG("Icons/ModSelectionExpand_16", Icon20x20))
417 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Contract", new IMAGE_BRUSH_SVG("Icons/ModSelectionShrink_16", Icon20x20))
419 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Delete", new IMAGE_BRUSH_SVG("Icons/Delete", Icon20x20))
420 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Delete.Small", new IMAGE_BRUSH_SVG("Icons/Delete", Icon20x20))
421 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Extrude", new IMAGE_BRUSH_SVG("Icons/Extrude", Icon20x20))
422 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Extrude.Small", new IMAGE_BRUSH_SVG("Icons/Extrude", Icon20x20))
423 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Offset", new IMAGE_BRUSH_SVG("Icons/Offset", Icon20x20))
424 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Offset.Small", new IMAGE_BRUSH_SVG("Icons/Offset", Icon20x20))
425 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_PolyEd", new IMAGE_BRUSH_SVG("Icons/PolyEdit", Icon20x20))
426 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_PolyEd.Small", new IMAGE_BRUSH_SVG("Icons/PolyEdit", Icon20x20))
427 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_TriSel", new IMAGE_BRUSH_SVG("Icons/TriSelect", Icon20x20))
428 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_TriSel.Small", new IMAGE_BRUSH_SVG("Icons/TriSelect", Icon20x20))
429 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_Inset", new IMAGE_BRUSH_SVG("Icons/Inset", Icon20x20))
430 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_Inset.Small", new IMAGE_BRUSH_SVG("Icons/Inset", Icon20x20))
431 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_Outset", new IMAGE_BRUSH_SVG("Icons/Outset", Icon20x20))
432 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_Outset.Small", new IMAGE_BRUSH_SVG("Icons/Outset", Icon20x20))
433 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_CutFaces", new IMAGE_BRUSH_SVG("Icons/CutFaces", Icon20x20))
434 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_CutFaces.Small", new IMAGE_BRUSH_SVG("Icons/CutFaces", Icon20x20))
435 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_InsertEdgeLoop", new IMAGE_BRUSH_SVG("Icons/EdgeLoop", Icon20x20))
436 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_InsertEdgeLoop.Small", new IMAGE_BRUSH_SVG("Icons/EdgeLoop", Icon20x20))
437 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_ExtrudeEdges", new IMAGE_BRUSH_SVG("Icons/ExtrudeEdge", Icon20x20))
438 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_ExtrudeEdges.Small", new IMAGE_BRUSH_SVG("Icons/ExtrudeEdge", Icon20x20))
439 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_PushPull", new IMAGE_BRUSH_SVG("Icons/PushPull", Icon20x20))
440 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_PushPull.Small", new IMAGE_BRUSH_SVG("Icons/PushPull", Icon20x20))
441 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_Bevel", new IMAGE_BRUSH_SVG("Icons/Bevel", Icon20x20))
442 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginPolyModelTool_Bevel.Small", new IMAGE_BRUSH_SVG("Icons/Bevel", Icon20x20))
443 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Retriangulate", new IMAGE_BRUSH_SVG("Icons/Clean", Icon20x20))
444 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSelectionAction_Retriangulate.Small", new IMAGE_BRUSH_SVG("Icons/Clean", Icon20x20))
446 Вызывает StyleSet->Set("MeshTerrainModeSelection.More_Right", new IMAGE_BRUSH_SVG("Icons/SelectionToolbar_More", Icon20x20))
447 Вызывает StyleSet->Set("MeshTerrainModeSelection.Edits_Right", new IMAGE_BRUSH_SVG("Icons/SelectionToolbar_Edits", Icon20x20))
452 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCreateMegaMeshRectangleTool", new IMAGE_PLUGIN_BRUSH( "Icons/ModelingRectangle_x40", Icon40x40))
453 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginCreateMegaMeshRectangleTool.Small", new IMAGE_PLUGIN_BRUSH( "Icons/ModelingRectangle_x40", Icon20x20))
454 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginConvertMegaMeshTool", new IMAGE_BRUSH_SVG("Icons/ConvertMesh", Icon40x40))
455 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginConvertMegaMeshTool.Small", new IMAGE_BRUSH_SVG("Icons/ConvertMesh", Icon20x20))
456 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSplitMegaMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon40x40))
457 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSplitMegaMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/PlaneCut_40x", Icon20x20))
458 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMergeMegaMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon40x40))
459 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginMergeMegaMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon20x20))
460 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginResectionMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon40x40))
461 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginResectionMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/VoxMerge_40x", Icon20x20))
462 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginExpandMegaMeshTool", new IMAGE_BRUSH_SVG("Icons/ExtrudeEdge", Icon40x40))
463 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginExpandMegaMeshTool.Small", new IMAGE_BRUSH_SVG("Icons/ExtrudeEdge", Icon20x20))
464 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginStitchMegaMeshTool", new IMAGE_PLUGIN_BRUSH("Icons/StitchMesh_40x", Icon40x40))
465 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginStitchMegaMeshTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/StitchMesh_40x", Icon20x20))
466 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightmapImport", new IMAGE_BRUSH_SVG("Icons/HeightmapImport", Icon40x40))
467 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightmapImport.Small", new IMAGE_BRUSH_SVG("Icons/HeightmapImport", Icon20x20))
468 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightSculptTool", new IMAGE_PLUGIN_BRUSH("Icons/HeightSculpt_40x", Icon40x40))
469 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightSculptTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/HeightSculpt_40x", Icon20x20))
470 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddModifierTool", new IMAGE_PLUGIN_BRUSH("Icons/Displace_40x", Icon40x40))
471 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddModifierTool.Small", new IMAGE_PLUGIN_BRUSH("Icons/Displace_40x", Icon20x20))
475 Вызывает StyleSet->Set("SectionHeader.Position", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingPosition_16", Icon16x16))
476 Вызывает StyleSet->Set("SectionHeader.Shape", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingShape_16", Icon16x16))
477 Вызывает StyleSet->Set("SectionHeader.Materials", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingMaterial_16", Icon16x16))
478 Вызывает StyleSet->Set("SectionHeader.GeneralOptions", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingGeneralOptions_16", Icon16x16))
479 Вызывает StyleSet->Set("SectionHeader.ALL_SECTIONS", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingAll_16", Icon16x16))
480 Вызывает StyleSet->Set("SectionHeader.Pattern", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingPattern_16", Icon16x16))
481 Вызывает StyleSet->Set("SectionHeader.Spline", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingSpline_16", Icon16x16))
482 Вызывает StyleSet->Set("SectionHeader.Output", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingOutput_16", Icon16x16))
483 Вызывает StyleSet->Set("SectionHeader.Raycast", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingRaycast_16", Icon16x16))
484 Вызывает StyleSet->Set("SectionHeader.Inspect", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingInspect_16", Icon16x16))
485 Вызывает StyleSet->Set("SectionHeader.Normals", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingNormals_16", Icon16x16))
486 Вызывает StyleSet->Set("SectionHeader.UVs", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingUVs_16", Icon16x16))
487 Вызывает StyleSet->Set("SectionHeader.Snapping", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingSnapping_16", Icon16x16))
488 Вызывает StyleSet->Set("SectionHeader.Brush", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingBrush_16", Icon16x16))
489 Вызывает StyleSet->Set("SectionHeader.Rendering", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingRendering_16", Icon16x16))
490 Вызывает StyleSet->Set("SectionHeader.Sculpting", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingSculpting_16", Icon16x16))
491 Вызывает StyleSet->Set("SectionHeader.Filters", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingFilters_16", Icon16x16))
492 Вызывает StyleSet->Set("SectionHeader.Operations", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingActions_16", Icon16x16))
493 Вызывает StyleSet->Set("SectionHeader.UtilityOps", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingUtilityOps_16", Icon16x16))
494 Вызывает StyleSet->Set("SectionHeader.Extrude", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingExtrude_16", Icon16x16))
495 Вызывает StyleSet->Set("SectionHeader.Visualization", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingVisualization_16", Icon16x16))
496 Вызывает StyleSet->Set("SectionHeader.Import", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingImport_16", Icon16x16))
497 Вызывает StyleSet->Set("SectionHeader.Attributes", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingAttribute_16", Icon16x16))
498 Вызывает StyleSet->Set("SectionHeader.AttributeInspector", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingAttributeInspector_16", Icon16x16))
499 Вызывает StyleSet->Set("SectionHeader.Polygroups", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingPolygroups_16", Icon16x16))
500 Вызывает StyleSet->Set("SectionHeader.Lattice", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingLattice_16", Icon16x16))
501 Вызывает StyleSet->Set("SectionHeader.Tessellate", new IMAGE_BRUSH_SVG("Icons/DetailsViewTabIcons/PagingTessellation_16", Icon16x16))
504 Вызывает StyleSet->Set("ToolShutdown.Accept", new IMAGE_BRUSH_SVG("Icons/Check_20", Icon20x20, FStyleColors::Success))
505 Вызывает StyleSet->Set("ToolShutdown.AcceptDisabled", new IMAGE_BRUSH_SVG("Icons/CheckDisabled_20", Icon20x20, FStyleColors::White))
506 Вызывает StyleSet->Set("ToolShutdown.Cancel", new IMAGE_BRUSH_SVG("Icons/Close_20", Icon20x20, FStyleColors::Error))
507 Вызывает StyleSet->Set("ToolShutdown.Close", new IMAGE_BRUSH_SVG("Icons/Close_20", Icon20x20))
510 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddRemeshModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierRemesh_16", Icon40x40))
511 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddRemeshModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierRemesh_16", Icon20x20))
512 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddPatchModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierPatch_16", Icon40x40))
513 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddPatchModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierPatch_16", Icon20x20))
514 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddProjectModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierProjection_16", Icon40x40))
515 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddProjectModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierProjection_16", Icon20x20))
516 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddInstancedPatchModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierPatchInstance_16", Icon40x40))
517 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddInstancedPatchModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierPatchInstance_16", Icon20x20))
518 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddTexturePatchModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierTexturePatch_16", Icon40x40))
519 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddTexturePatchModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierTexturePatch_16", Icon20x20))
520 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddSplineModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierPath_16", Icon40x40))
521 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddSplineModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierPath_16", Icon20x20))
522 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddMeshLayerModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierSculpt_16", Icon40x40))
523 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddMeshLayerModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierSculpt_16", Icon20x20))
524 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddNoiseModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierNoise_16", Icon40x40))
525 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddNoiseModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierNoise_16", Icon20x20))
526 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddBooleanModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierBoolean_16", Icon40x40))
527 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddBooleanModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierBoolean_16", Icon20x20))
528 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddLatticeModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierLattice_16", Icon40x40))
529 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddLatticeModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierLattice_16", Icon20x20))
530 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddSplineRemeshModifierTool", new IMAGE_BRUSH_SVG("Icons/ModifierPath_16", Icon40x40))
531 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginAddSplineRemeshModifierTool.Small", new IMAGE_BRUSH_SVG("Icons/ModifierPath_16", Icon20x20))
533 Объявляет — constexpr int HeightSculptColorIdx = 0;
534 Объявляет — const FLinearColor HeightSculptColor = LinearColors::SelectColor<FLinearColor>(HeightSculptColorIdx);
535 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightSculptBrushTool", new IMAGE_BRUSH_SVG( "Icons/HeightSculptBrush", Icon40x40, HeightSculptColor))
536 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightSculptBrushTool.Small", new IMAGE_BRUSH_SVG( "Icons/HeightSculptBrush", Icon20x20, HeightSculptColor))
537 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightSmoothBrushTool", new IMAGE_BRUSH_SVG( "Icons/HeightSmoothBrush", Icon40x40, HeightSculptColor))
538 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightSmoothBrushTool.Small", new IMAGE_BRUSH_SVG( "Icons/HeightSmoothBrush", Icon20x20, HeightSculptColor))
539 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightFlattenBrushTool", new IMAGE_BRUSH_SVG( "Icons/HeightFlattenBrush", Icon40x40, HeightSculptColor))
540 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginHeightFlattenBrushTool.Small", new IMAGE_BRUSH_SVG( "Icons/HeightFlattenBrush", Icon20x20, HeightSculptColor))
541 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSlopeErodeBrushTool", new IMAGE_BRUSH_SVG("Icons/HeightErosionBrush", Icon40x40, HeightSculptColor))
542 Вызывает StyleSet->Set("MeshTerrainModeManagerCommands.BeginSlopeErodeBrushTool.Small", new IMAGE_BRUSH_SVG("Icons/HeightErosionBrush", Icon20x20, HeightSculptColor))
545 Вызывает StyleSet->Set("BrushIcons.PressureSensitivity", new IMAGE_BRUSH_SVG("Icons/PressureSensitivity", Icon20x20))
546 Вызывает StyleSet->Set("BrushIcons.PressureSensitivity.Small", new IMAGE_BRUSH_SVG("Icons/PressureSensitivity", Icon16x16))
549 Вызывает StyleSet->Set("QuickSettings.RelativeCoordinateSystem_World", new IMAGE_BRUSH_SVG("Icons/Globe_20", Icon20x20))
554 Вызывает StyleSet->Set("SelectionToolBarIcons.LockedTarget", new IMAGE_BRUSH_SVG("Icons/lock-red", Icon16x16))
555 Вызывает StyleSet->Set("SelectionToolBarIcons.UnlockedTarget", new IMAGE_BRUSH_SVG("Icons/lock-unlocked-green", Icon16x16))
557 Объявляет — FToolBarStyle SelectionToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar");
558 Вызывает StyleSet->Set("SelectionToolBar", SelectionToolbarStyle)
561 Объявляет — const FButtonStyle SelectionToolbarRedButton = FButtonStyle(SelectionToolbarStyle.ButtonStyle) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::AccentRed, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::AccentRed, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::AccentRed, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::SelectInactive, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetNormalForeground(FSlateColor::UseForeground()) .SetPressedForeground(FSlateColor::UseForeground()) .SetHoveredForeground(FSlateColor::UseForeground());
569 Вызывает SelectionToolbarStyle.SetButtonStyle(SelectionToolbarRedButton)
570 Вызывает StyleSet->Set("SelectionToolBar.RedButton", SelectionToolbarStyle)
573 Объявляет — const FButtonStyle SelectionToolbarGreenButton = FButtonStyle(SelectionToolbarStyle.ButtonStyle) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::AccentGreen, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::AccentGreen, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::AccentGreen, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::SelectInactive, 12.f, FLinearColor(0, 0, 0, .8f), 1.0)) .SetNormalForeground(FSlateColor::UseForeground()) .SetPressedForeground(FSlateColor::UseForeground()) .SetHoveredForeground(FSlateColor::UseForeground());
581 Вызывает SelectionToolbarStyle.SetButtonStyle(SelectionToolbarGreenButton)
582 Вызывает StyleSet->Set("SelectionToolBar.GreenButton", SelectionToolbarStyle)
587 Объявляет — static const FSlateColor SubmodeBackgroundColor = FSlateColor(EStyleColor::Background).GetSpecifiedColor() * FLinearColor(1.f, 1.f, 1.f, 0.25f);
588 Объявляет — static const FSlateColor SubmodeBorderColor = FSlateColor(EStyleColor::Background);
589 Объявляет — static const FSlateRoundedBoxBrush SubmodeBackground(SubmodeBackgroundColor, 8.f, SubmodeBorderColor, 0.f);
591 Объявляет — FToolBarStyle SubmodePaletteStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("PaletteToolBar");
592 Вызывает SubmodePaletteStyle.SetBackground(SubmodeBackground)
593 Вызывает SubmodePaletteStyle.SetShowLabels(true)
594 Вызывает SubmodePaletteStyle.SetBackgroundPadding( FMargin( 4 ) )
596 Вызывает SubmodePaletteStyle.SetIconPadding( FMargin(0, 4, 0, 4 ) )
597 Вызывает SubmodePaletteStyle.SetIconPaddingWithVisibleLabel( FMargin(4) )
598 Вызывает SubmodePaletteStyle.SetLabelPadding( FMargin(0, 0, 0, 0) )
599 Объявляет — FTextBlockStyle LabelTextStyle = FTextBlockStyle(NormalText) .SetOverflowPolicy(ETextOverflowPolicy::Ellipsis) .SetFont(DEFAULT_FONT("roboto", FCoreStyle::SmallTextSize));
602 Вызывает SubmodePaletteStyle.SetLabelStyle( LabelTextStyle )
603 Вызывает SubmodePaletteStyle.SetButtonPadding( FMargin( 0, 0, 0, 0 ) )
604 Вызывает StyleSet->Set("SubmodeToolBar.SubmodePalette", SubmodePaletteStyle)
606 Объявляет — FToolBarStyle SubmodeToolPaletteStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("PaletteToolBar");
607 Вызывает SubmodeToolPaletteStyle.SetBackground(SubmodeBackground)
608 Вызывает SubmodeToolPaletteStyle.SetShowLabels(false)
609 Вызывает SubmodeToolPaletteStyle.SetBackgroundPadding(FMargin(0, 0))
610 Вызывает SubmodeToolPaletteStyle.SetIconSize(FVector2D(20.0f, 20.0f))
611 Вызывает SubmodeToolPaletteStyle.SetIconPadding(FMargin(0, 0, 0, 0 ))
612 Вызывает SubmodeToolPaletteStyle.SetIconPaddingWithVisibleLabel( FMargin(0, 0, 0, 0 ) )
613 Вызывает SubmodeToolPaletteStyle.SetLabelPadding(FMargin(0, 0))
618 Вызывает StyleSet->Set("SubmodeToolBar.ToolPalette", SubmodeToolPaletteStyle)
619 Вызывает StyleSet->Set("SubmodeToolBar.MenuIndicator", new FSlateVectorImageBrush(StyleSet->RootToCoreContentDir(TEXT("Starship/Common/caret-down.svg")), Icon8x8))
622 Объявляет — FCheckBoxStyle DarkBackgroundToggleButton = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
623 Вызывает DarkBackgroundToggleButton.SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f))
624 Вызывает DarkBackgroundToggleButton.SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f))
625 Вызывает StyleSet->Set("ToolPaletteToggleButton", DarkBackgroundToggleButton)
628 Объявляет — FCheckBoxStyle LightBackgroundToggleButton = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
629 Вызывает LightBackgroundToggleButton.SetUncheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f))
630 Вызывает LightBackgroundToggleButton.SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::DropdownOutline, 4.0f))
631 Вызывает LightBackgroundToggleButton.SetHoveredForegroundColor(FStyleColors::ForegroundHover)
632 Вызывает LightBackgroundToggleButton.SetPressedForegroundColor(FStyleColors::ForegroundHover)
633 Вызывает LightBackgroundToggleButton.SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f))
634 Вызывает StyleSet->Set("SubmodePaletteToggleButton", LightBackgroundToggleButton)
637 Вызывает StyleSet->Set("DetailsViewToggleButton", LightBackgroundToggleButton)
640 Объявляет — FCheckBoxStyle QuickSettingsLargeButton = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
641 Вызывает QuickSettingsLargeButton.SetUncheckedImage(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f))
642 Вызывает QuickSettingsLargeButton.SetUncheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.0f))
643 Вызывает QuickSettingsLargeButton.SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f))
644 Вызывает StyleSet->Set("QuickSettingsLargeButton", QuickSettingsLargeButton)
647 Объявляет — FCheckBoxStyle IconHighlightOnlyToggleButton = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
648 Вызывает IconHighlightOnlyToggleButton.SetCheckedImage(FSlateNoResource())
649 Вызывает IconHighlightOnlyToggleButton.SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.0f))
650 Вызывает IconHighlightOnlyToggleButton.SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f))
651 Вызывает IconHighlightOnlyToggleButton.SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Header, 4.0f))
652 Вызывает IconHighlightOnlyToggleButton.SetForegroundColor(FStyleColors::Foreground)
653 Вызывает IconHighlightOnlyToggleButton.SetHoveredForegroundColor(FStyleColors::ForegroundHover)
654 Вызывает IconHighlightOnlyToggleButton.SetPressedForegroundColor(FStyleColors::Foreground)
655 Вызывает IconHighlightOnlyToggleButton.SetCheckedForegroundColor(FStyleColors::AccentBlue)
656 Вызывает IconHighlightOnlyToggleButton.SetCheckedHoveredForegroundColor(FStyleColors::AccentBlue)
657 Вызывает IconHighlightOnlyToggleButton.SetCheckedPressedForegroundColor(FStyleColors::AccentBlue)
658 Вызывает StyleSet->Set("QuickSettingsToggleButton", IconHighlightOnlyToggleButton)
661 Объявляет — FComboButtonStyle SmallMarginComboButton = FComboButtonStyle(FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton"));
662 Записывает в SmallMarginComboButton.ButtonStyle.NormalPadding.Left значение 4.f
663 Записывает в SmallMarginComboButton.ButtonStyle.NormalPadding.Right значение 0.f
664 Записывает в SmallMarginComboButton.ButtonStyle.PressedPadding.Left значение 4.f
665 Записывает в SmallMarginComboButton.ButtonStyle.PressedPadding.Right значение 0.f
666 Вызывает StyleSet->Set("QuickProperties.SmallMarginComboButton", SmallMarginComboButton)
669 Объявляет — FCheckBoxStyle QuickPropertiesRoundButton = FCheckBoxStyle(FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DetailsView.SectionButton")) .SetUncheckedImage(FSlateRoundedBoxBrush(FStyleColors::Header, 11.0f, FStyleColors::Input, 1.0f)) .SetUncheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 11.0f, FStyleColors::Input, 1.0f)) .SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 11.0f, FStyleColors::Input, 1.0f)) .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 11.0f, FStyleColors::Input, 1.0f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 11.0f, FStyleColors::Input, 1.0f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 11.0f, FStyleColors::Input, 1.0f)) .SetPadding(FMargin(16, 4));
677 Вызывает StyleSet->Set("QuickProperties.RoundButton", QuickPropertiesRoundButton)
680 Объявляет — FCheckBoxStyle DetailsViewTabButtons = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox");
681 Вызывает DetailsViewTabButtons.SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f))
682 Вызывает DetailsViewTabButtons.SetPadding(FMargin(4.0f,2.0f))
683 Вызывает StyleSet->Set("DetailsViewTabButton", DetailsViewTabButtons)
689 Вызывает StyleSet->Set("BrushFalloffIcons.Smooth", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_Smooth", Icon120))
690 Вызывает StyleSet->Set("BrushFalloffIcons.Linear", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_Linear", Icon120))
691 Вызывает StyleSet->Set("BrushFalloffIcons.Inverse", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_Inverse", Icon120))
692 Вызывает StyleSet->Set("BrushFalloffIcons.Round", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_Round", Icon120))
693 Вызывает StyleSet->Set("BrushFalloffIcons.BoxSmooth", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_BoxSmooth", Icon120))
694 Вызывает StyleSet->Set("BrushFalloffIcons.BoxLinear", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_BoxLinear", Icon120))
695 Вызывает StyleSet->Set("BrushFalloffIcons.BoxInverse", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_BoxInverse", Icon120))
696 Вызывает StyleSet->Set("BrushFalloffIcons.BoxRound", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Falloff_BoxRound", Icon120))
701 Вызывает StyleSet->Set("FalloffQuickSettings.Smooth", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_Smooth_16", Icon16x16))
702 Вызывает StyleSet->Set("FalloffQuickSettings.Linear", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_Linear_16", Icon16x16))
703 Вызывает StyleSet->Set("FalloffQuickSettings.Inverse", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_Inverse_16", Icon16x16))
704 Вызывает StyleSet->Set("FalloffQuickSettings.Round", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_Round_16", Icon16x16))
705 Вызывает StyleSet->Set("FalloffQuickSettings.BoxSmooth", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_BoxSmooth_16", Icon16x16))
706 Вызывает StyleSet->Set("FalloffQuickSettings.BoxLinear", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_BoxLinear_16", Icon16x16))
707 Вызывает StyleSet->Set("FalloffQuickSettings.BoxInverse", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_BoxInverse_16", Icon16x16))
708 Вызывает StyleSet->Set("FalloffQuickSettings.BoxRound", new IMAGE_BRUSH_SVG("Icons/BrushIcons/QS_Falloff_BoxRound_16", Icon16x16))
715 Вызывает StyleSet->Set("BrushTypeIcons.Smooth", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Smooth", Icon120))
716 Вызывает StyleSet->Set("BrushTypeIcons.SmoothFill", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_SmoothFill", Icon120))
717 Вызывает StyleSet->Set("BrushTypeIcons.Move", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Move", Icon120))
718 Вызывает StyleSet->Set("BrushTypeIcons.SculptN", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_SculptN", Icon120))
719 Вызывает StyleSet->Set("BrushTypeIcons.SculptV", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_SculptV", Icon120))
720 Вызывает StyleSet->Set("BrushTypeIcons.SculptMx", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_SculptMx", Icon120))
721 Вызывает StyleSet->Set("BrushTypeIcons.Inflate", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Inflate", Icon120))
722 Вызывает StyleSet->Set("BrushTypeIcons.Pinch", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Pinch", Icon120))
723 Вызывает StyleSet->Set("BrushTypeIcons.Flatten", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Flatten", Icon120))
724 Вызывает StyleSet->Set("BrushTypeIcons.PlaneN", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_PlaneN", Icon120))
725 Вызывает StyleSet->Set("BrushTypeIcons.PlaneV", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_PlaneV", Icon120))
726 Вызывает StyleSet->Set("BrushTypeIcons.PlaneW", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_PlaneW", Icon120))
727 Вызывает StyleSet->Set("BrushTypeIcons.Scale", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Scale", Icon120))
728 Вызывает StyleSet->Set("BrushTypeIcons.Grab", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Grab", Icon120))
729 Вызывает StyleSet->Set("BrushTypeIcons.GrabSharp", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_GrabSharp", Icon120))
730 Вызывает StyleSet->Set("BrushTypeIcons.Twist", new IMAGE_BRUSH_SVG("Icons/BrushIcons/Brush_Twist", Icon120))
736 Вызывает StyleSet->Set("PolyEd.SelectCorners", new IMAGE_BRUSH_SVG("Icons/SelectionVertices", Icon20x20))
737 Вызывает StyleSet->Set("PolyEd.SelectEdges", new IMAGE_BRUSH_SVG("Icons/SelectionBorderEdges", Icon20x20))
738 Вызывает StyleSet->Set("PolyEd.SelectFaces", new IMAGE_BRUSH_SVG("Icons/SelectionTriangles3", Icon20x20))
739 Вызывает StyleSet->Set("PolyEd.SelectEdgeLoops", new IMAGE_BRUSH_SVG("Icons/ModelingEdgeLoopSelection", Icon20x20))
740 Вызывает StyleSet->Set("PolyEd.SelectEdgeRings", new IMAGE_BRUSH_SVG("Icons/ModelingEdgeRingSelection", Icon20x20))
743 Вызывает StyleSet->Set("PolyEd.InsertGroupEdge", new IMAGE_PLUGIN_BRUSH("Icons/ModelingGroupEdgeInsert_x40", Icon20x20))
744 Вызывает StyleSet->Set("PolyEd.InsertEdgeLoop", new IMAGE_PLUGIN_BRUSH("Icons/ModelingEdgeLoopInsert_x40", Icon20x20))
745 Вызывает StyleSet->Set("PolyEd.Extrude", new IMAGE_BRUSH_SVG("Icons/Extrude", Icon20x20))
746 Вызывает StyleSet->Set("PolyEd.Offset", new IMAGE_BRUSH_SVG("Icons/Offset", Icon20x20))
747 Вызывает StyleSet->Set("PolyEd.PushPull", new IMAGE_BRUSH_SVG("Icons/PushPull", Icon20x20))
748 Вызывает StyleSet->Set("PolyEd.Inset", new IMAGE_BRUSH_SVG("Icons/Inset", Icon20x20))
749 Вызывает StyleSet->Set("PolyEd.Outset", new IMAGE_BRUSH_SVG("Icons/Outset", Icon20x20))
750 Вызывает StyleSet->Set("PolyEd.CutFaces", new IMAGE_BRUSH_SVG("Icons/CutFaces", Icon20x20))
751 Вызывает StyleSet->Set("PolyEd.ProjectUVs", new IMAGE_PLUGIN_BRUSH("Icons/UVProjection_40x", Icon20x20))
752 Вызывает StyleSet->Set("PolyEd.Bevel", new IMAGE_BRUSH_SVG("Icons/Bevel", Icon20x20))
753 Вызывает StyleSet->Set("PolyEd.ExtrudeEdge", new IMAGE_BRUSH_SVG("Icons/ExtrudeEdge", Icon20x20))
759 Вызывает StyleSet->Set("PolyEd.SelectionToolbar", FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar"))
762 Объявляет — FCheckBoxStyle ToggleButtonStart = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Start");
763 Вызывает ToggleButtonStart.SetPadding(FMargin(9, 7, 6, 7))
764 Вызывает StyleSet->Set("PolyEd.SelectionToolbar.ToggleButton.Start", ToggleButtonStart)
766 Объявляет — FCheckBoxStyle ToggleButtonMiddle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Middle");
767 Вызывает ToggleButtonMiddle.SetPadding(FMargin(9, 7, 6, 7))
768 Вызывает StyleSet->Set("PolyEd.SelectionToolbar.ToggleButton.Middle", ToggleButtonMiddle)
770 Объявляет — FCheckBoxStyle ToggleButtonEnd = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.End");
771 Вызывает ToggleButtonEnd.SetPadding(FMargin(7, 7, 8, 7))
772 Вызывает StyleSet->Set("PolyEd.SelectionToolbar.ToggleButton.End", ToggleButtonEnd)
778 Объявляет — FVector4 HeaderRadii(4, 4, 0, 0);
779 Объявляет — const FSlateBrush* BaseBrush = FAppStyle::Get().GetBrush("PaletteToolbar.ExpandableAreaHeader");
780 Если (BaseBrush != nullptr)
782   Записывает в HeaderRadii значение BaseBrush->OutlineSettings.CornerRadii
784 Вызывает StyleSet->Set("MeshTerrainMode.WhiteExpandableAreaHeader", new FSlateRoundedBoxBrush(FSlateColor(FLinearColor::White), HeaderRadii))
788 Вызывает StyleSet->Set("MeshTerrainMode.OpaqueOverlayBrush", new FSlateRoundedBoxBrush(FStyleColors::Panel.GetSpecifiedColor(), 8.0, FStyleColors::Dropdown, 1.0))
792 Объявляет — FLinearColor ViewportOverlayColor = FStyleColors::Panel.GetSpecifiedColor();
793 Вызывает StyleSet->Set("MeshTerrainMode.OpaqueOverlayBrushNoOutline", new FSlateRoundedBoxBrush(ViewportOverlayColor, 8.0f, FStyleColors::Dropdown, 0.0))
796 Объявляет — FLinearColor TransparentBackgroundColor = FStyleColors::Transparent.GetSpecifiedColor();
797 Записывает в TransparentBackgroundColor.A значение 0.0f
798 Вызывает StyleSet->Set("MeshTerrainMode.TransparentBackgroundBrush", new FSlateRoundedBoxBrush(TransparentBackgroundColor, 8.0f, FStyleColors::Transparent, 0.0))
802 Объявляет — const FLinearColor SubmodePaletteColor = FStyleColors::Dropdown.GetSpecifiedColor();
803 Вызывает StyleSet->Set("MeshTerrainMode.SubmodePaletteLighterBrush", new FSlateRoundedBoxBrush(SubmodePaletteColor, 6.0f, FColor(85, 85, 85), 1.0))
806 Объявляет — const FLinearColor SubmodeToolsPaletteColor = FStyleColors::Panel.GetSpecifiedColor();
807 Вызывает StyleSet->Set("MeshTerrainMode.SubmodePaletteDarkerBrush", new FSlateRoundedBoxBrush(SubmodeToolsPaletteColor, 6.0, FColor(85, 85, 85), 1.0))
811 Объявляет — FSlateFontInfo ToolPanelFont = FAppStyle::Get().GetFontStyle("NormalFont");
812 Записывает в ToolPanelFont.Size значение 8.0f
813 Вызывает StyleSet->Set("ToolPanel.Font", ToolPanelFont)
815 Объявляет — FSlateBrush* ToolPanelSeparatorBrush = new FSlateBrush();
816 Записывает в ToolPanelSeparatorBrush->DrawAs значение ESlateBrushDrawType::Box
817 Записывает в ToolPanelSeparatorBrush->TintColor значение FStyleColors::Hover
818 Вызывает StyleSet->Set("ToolPanel.SeparatorBrush", ToolPanelSeparatorBrush)
821 Объявляет — FLinearColor SectionedDetailsViewHeaderColor = FStyleColors::Dropdown.GetSpecifiedColor();
822 Вызывает StyleSet->Set("MeshTerrainMode.SectionedDetailsViewHeaderBrush", new FSlateRoundedBoxBrush(SectionedDetailsViewHeaderColor, 8.0f, FLinearColor(FColor(85, 85, 85)), 1.0))
825 Объявляет — FToolBarStyle EditorViewportToolBar = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar");
826 Объявляет — const FButtonStyle ToolShutdownButtons = FButtonStyle(EditorViewportToolBar.ButtonStyle) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.f, FStyleColors::Panel, 1.0)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Recessed, 4.f, FStyleColors::Panel, 1.0)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.f, FStyleColors::Panel, 1.0)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.f, FStyleColors::Header, 1.0)) .SetNormalForeground(FStyleColors::Foreground) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::White);
835 Вызывает StyleSet->Set("MeshTerrainMode.DetailsViewToolShutdown", ToolShutdownButtons)
837 Объявляет — const FButtonStyle CloseDetailsViewButton = FButtonStyle(EditorViewportToolBar.ButtonStyle) .SetNormal(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.f, FStyleColors::Dropdown, 0.0)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Recessed, 4.f, FStyleColors::Recessed, 0.0)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.f, FStyleColors::Hover, 0.0)) .SetDisabled(FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.f, FStyleColors::Dropdown, 0.0)) .SetNormalForeground(FStyleColors::Foreground) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::White);
846 Вызывает StyleSet->Set("MeshTerrainMode.DetailsViewClose", CloseDetailsViewButton)
848 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-267734"></a>

## FMeshTerrainModeStyle::Shutdown

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.cpp, строка 858 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMeshTerrainModeStyle::Shutdown()
```

AST · строки 858–866

```
860 Если (StyleSet.IsValid())
862   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
863   Вызывает ensure(StyleSet.IsUnique())
864   Вызывает StyleSet.Reset()
```

<a id="sym-267735"></a>

## FMeshTerrainModeStyle::Initialize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.h, строка 12 · prototype

```
void FMeshTerrainModeStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-0268.md#sym-267630)

<a id="sym-267736"></a>

## FMeshTerrainModeStyle::Shutdown

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.h, строка 14 · prototype

```
void FMeshTerrainModeStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 56](symbols-0268.md#sym-267629)

<a id="sym-267737"></a>

## FMeshTerrainModeStyle::Get

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.h, строка 16 · prototype

```
TSharedPtr<class ISlateStyle> FMeshTerrainModeStyle::Get()
```

[Разбор связанной реализации](symbols-0268.md#sym-267730)

<a id="sym-267738"></a>

## FMeshTerrainModeStyle::GetStyleSetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.h, строка 18 · prototype

```
FName FMeshTerrainModeStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0268.md#sym-267731)

<a id="sym-267739"></a>

## FMeshTerrainModeStyle::GetBrush

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.h, строка 21 · prototype

```
const FSlateBrush * FMeshTerrainModeStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

[Разбор связанной реализации](symbols-0268.md#sym-267732)

Комментарий исходника

```
use to access icons defined by the style set by name, eg GetBrush("BrushFalloffIcons.Smooth")
```

<a id="sym-267740"></a>

## FMeshTerrainModeStyle::InContent

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStyle.h, строка 24 · prototype

```
FString FMeshTerrainModeStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0268.md#sym-267729)

<a id="sym-267741"></a>

## FStylusInputHandler::FStylusInputHandler

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 13 · function

```
FStylusInputHandler::FStylusInputHandler()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-267742"></a>

## FStylusInputHandler::~FStylusInputHandler

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 17 · function

```
FStylusInputHandler::~FStylusInputHandler()
```

AST · строки 17–25

```
19 Перебор — for (TPair<TSharedPtr<SWindow>, IStylusInputInstance*> Pair : StylusInputInstances)
21   Объявляет — IStylusInputInstance* InputInstance = Pair.Value;
22   Вызывает InputInstance->RemoveEventHandler(this)
23   Вызывает ReleaseInstance(InputInstance)
```

<a id="sym-267743"></a>

## FStylusInputHandler::RegisterWindow

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 27 · function

```
bool FStylusInputHandler::RegisterWindow(const TSharedRef<SWidget> & Widget)
```

AST · строки 27–49

```
29 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(Widget);
30 Если (!Window)
32   Возвращает false
35 Если (StylusInputInstances.Contains(Window))
37   Возвращает false
40 Объявляет — IStylusInputInstance* InputInstance = CreateInstance(*Window);
41 Если (!InputInstance)
43   Возвращает false
46 Вызывает InputInstance->AddEventHandler(this, EEventHandlerThread::OnGameThread)
47 Вызывает StylusInputInstances.Add(Window, InputInstance)
48 Возвращает true
```

<a id="sym-267744"></a>

## FStylusInputHandler::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 51 · function

```
FString FStylusInputHandler::GetName()
```

AST · строки 51–54

```
53 Возвращает "MeshTerrainModeStylusInputHandler"
```

<a id="sym-267745"></a>

## FStylusInputHandler::OnPacket

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 56 · function

```
void FStylusInputHandler::OnPacket(const FStylusInputPacket & Packet,IStylusInputInstance * Instance)
```

AST · строки 56–68

```
58 Если (Packet.Type != EPacketType::Invalid && Packet.Type != EPacketType::AboveDigitizer)
61   Вызывает ProcessPacket(Packet, Instance)
63 Иначе
63   Если (Packet.Type == EPacketType::AboveDigitizer)
66     Вызывает GetTabletContext(Instance, Packet.TabletContextID)
```

<a id="sym-267746"></a>

## FStylusInputHandler::ProcessPacket

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 70 · function

```
void FStylusInputHandler::ProcessPacket(const FStylusInputPacket & Packet,IStylusInputInstance * Instance)
```

AST · строки 70–81

```
72 Объявляет — const IStylusInputTabletContext* TabletContext = GetTabletContext(Instance, Packet.TabletContextID);
73 Если (!TabletContext)
75   Записывает в ActivePressure значение 1.0f
76   Завершает вызов без значения
78 Объявляет — const ETabletSupportedProperties SupportedProperties = TabletContext->GetSupportedProperties();
79 Объявляет — const bool bSupportsNormalPressure = (SupportedProperties & ETabletSupportedProperties::NormalPressure) != ETabletSupportedProperties::None;
80 Записывает в ActivePressure значение bSupportsNormalPressure ? Packet.NormalPressure : 1.0f
```

<a id="sym-267747"></a>

## FStylusInputHandler::GetTabletContext

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 83 · function

```
const IStylusInputTabletContext * FStylusInputHandler::GetTabletContext(IStylusInputInstance * Instance,uint32 TabletContextID)
```

AST · строки 83–101

```
85 Если (!Instance)
87   Возвращает nullptr
90 Объявляет — const TSharedPtr<IStylusInputTabletContext>* TabletContext = TabletContexts.Find(TabletContextID);
91 Если (!TabletContext)
93   Если (const TSharedPtr<IStylusInputTabletContext>& NewTabletContext = Instance->GetTabletContext(TabletContextID))
96     Записывает в TabletContext значение &TabletContexts.Emplace(TabletContextID, NewTabletContext)
100 Возвращает TabletContext ? TabletContext->Get() : nullptr
```

<a id="sym-267748"></a>

## FStylusInputHandler::AnyContextSupportsPressure

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.cpp, строка 103 · function

```
bool FStylusInputHandler::AnyContextSupportsPressure() const
```

AST · строки 103–118

```
105 Перебор — for (const TPair<uint32, TSharedPtr<IStylusInputTabletContext>>& Entry : TabletContexts)
107   Если (!Entry.Value)
109     Переходит к следующей итерации — continue;
111   Объявляет — const ETabletSupportedProperties SupportedProperties = Entry.Value->GetSupportedProperties();
112   Если ((SupportedProperties & ETabletSupportedProperties::NormalPressure) != ETabletSupportedProperties::None)
114     Возвращает true
117 Возвращает false
```

<a id="sym-267749"></a>

## UE::MeshTerrain::FStylusInputHandler::FStylusInputHandler

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 29 · prototype

```
UE::MeshTerrain::FStylusInputHandler::FStylusInputHandler()
```

[Разбор связанной реализации](symbols-0268.md#sym-267741)

<a id="sym-267750"></a>

## UE::MeshTerrain::FStylusInputHandler::RegisterWindow

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 39 · prototype

```
bool UE::MeshTerrain::FStylusInputHandler::RegisterWindow(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0268.md#sym-267743)

Комментарий исходника

```
Registers the window containing the given Widget for Stylus input handling.
Registered windows persist for the lifetime of the StylusInputHandler.

@param Widget The widget whose window is to be registered.
@return True if the window was registered, false if the window was invalid or was previously registered.
```

<a id="sym-267751"></a>

## UE::MeshTerrain::FStylusInputHandler::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 43 · prototype

```
FString UE::MeshTerrain::FStylusInputHandler::GetName()
```

[Разбор связанной реализации](symbols-0268.md#sym-267744)

Комментарий исходника

```
IStylusInputEventHandler implementation
```

<a id="sym-267752"></a>

## UE::MeshTerrain::FStylusInputHandler::OnPacket

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 44 · prototype

```
void UE::MeshTerrain::FStylusInputHandler::OnPacket(const UE::StylusInput::FStylusInputPacket & Packet,UE::StylusInput::IStylusInputInstance * Instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-267753"></a>

## UE::MeshTerrain::FStylusInputHandler::GetCurrentPressure

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 48 · function

```
float UE::MeshTerrain::FStylusInputHandler::GetCurrentPressure() const
```

AST · строки 48–51

```
50 Возвращает ActivePressure
```

<a id="sym-267754"></a>

## UE::MeshTerrain::FStylusInputHandler::AnyContextSupportsPressure

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 57 · prototype

```
bool UE::MeshTerrain::FStylusInputHandler::AnyContextSupportsPressure() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267748)

Комментарий исходника

```
Query if any active contexts supports pressure
@return True if an active contexts supports pressure
```

<a id="sym-267755"></a>

## UE::MeshTerrain::FStylusInputHandler::ProcessPacket

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 60 · prototype

```
void UE::MeshTerrain::FStylusInputHandler::ProcessPacket(const UE::StylusInput::FStylusInputPacket & Packet,UE::StylusInput::IStylusInputInstance * Instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-267756"></a>

## UE::MeshTerrain::FStylusInputHandler::GetTabletContext

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeStylusInputHandler.h, строка 61 · prototype

```
const UE::StylusInput::IStylusInputTabletContext * UE::MeshTerrain::FStylusInputHandler::GetTabletContext(UE::StylusInput::IStylusInputInstance * Instance,uint32 TabletContextID)
```

Реализация для этой записи пока не установлена.

<a id="sym-267757"></a>

## FExtensionSubmodeAddon::FExtensionSubmodeAddon

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolExtensions.h, строка 21 · function

```
FExtensionSubmodeAddon::FExtensionSubmodeAddon(FName Name,const UE::MeshTerrain::FSubmodeToolPalette & Palette)
```

AST · строки 21–24

```
22 Инициализирует — : SubmodeName(Name) , ToolPalette(Palette)
24 Пустое тело функции.
```

<a id="sym-267758"></a>

## FExtensionSubmodeAddon::FExtensionSubmodeAddon

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolExtensions.h, строка 26 · function

```
FExtensionSubmodeAddon::FExtensionSubmodeAddon(const FExtensionSubmodeAddon & Other)
```

AST · строки 26–29

```
27 Инициализирует — : SubmodeName(Other.SubmodeName) , ToolPalette(Other.ToolPalette)
29 Пустое тело функции.
```

<a id="sym-267759"></a>

## IMeshTerrainModeToolExtension::~IMeshTerrainModeToolExtension

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolExtensions.h, строка 77 · function

```
IMeshTerrainModeToolExtension::~IMeshTerrainModeToolExtension()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-267760"></a>

## IMeshTerrainModeToolExtension::GetExtensionSubmodeAddons

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolExtensions.h, строка 82 · function

```
void IMeshTerrainModeToolExtension::GetExtensionSubmodeAddons(TArray<FExtensionSubmodeAddon> & AddonsOut)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-267761"></a>

## IMeshTerrainModeToolExtension::GetExtensionSubmodes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolExtensions.h, строка 87 · function

```
void IMeshTerrainModeToolExtension::GetExtensionSubmodes(TArray<FExtensionSubmodeDescription> & SubmodesOut)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-267762"></a>

## IMeshTerrainModeToolExtension::GetExtensionCustomTools

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolExtensions.h, строка 92 · function

```
void IMeshTerrainModeToolExtension::GetExtensionCustomTools(const FExtensionToolQueryInfo & QueryInfo,TArray<FExtensionCustomToolDescription> & OutTools)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-267763"></a>

## IMeshTerrainModeToolExtension::GetModularFeatureName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolExtensions.h, строка 94 · function

```
FName IMeshTerrainModeToolExtension::GetModularFeatureName()
```

AST · строки 94–98

```
96 Объявляет — static FName FeatureName = FName(TEXT("MeshTerrainModeToolExtension"));
97 Возвращает FeatureName
```

<a id="sym-267764"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkitLocals::ExecuteWithPreset

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 96 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkitLocals::ExecuteWithPreset(const FSoftObjectPath & PresetPath,PresetOnlyFunc Function)
```

AST · строки 96–117

```
98 Объявляет — UInteractiveToolsPresetCollectionAsset* Preset = nullptr;
100 Объявляет — UToolPresetAssetSubsystem* PresetAssetSubsystem = GEditor->GetEditorSubsystem<UToolPresetAssetSubsystem>();
102 Если (PresetPath.IsNull() && ensure(PresetAssetSubsystem))
104   Записывает в Preset значение PresetAssetSubsystem->GetDefaultCollection()
106 Если (PresetPath.IsAsset())
108   Записывает в Preset значение Cast<UInteractiveToolsPresetCollectionAsset>(PresetPath.TryLoad())
110 Если (!Preset)
112   Завершает вызов без значения
114 Вызывает Function(*Preset)
```

<a id="sym-267765"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 119 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool(UEdMode & EdMode,EToolSide ToolSide,const FSoftObjectPath & PresetPath,PresetAndToolFunc Function)
```

AST · строки 119–139

```
121 Объявляет — UInteractiveToolsPresetCollectionAsset* Preset = nullptr;
122 Объявляет — UInteractiveTool* Tool = EdMode.GetToolManager()->GetActiveTool(EToolSide::Left);
124 Объявляет — UToolPresetAssetSubsystem* PresetAssetSubsystem = GEditor->GetEditorSubsystem<UToolPresetAssetSubsystem>();
126 Если (PresetPath.IsNull() && ensure(PresetAssetSubsystem))
128   Записывает в Preset значение PresetAssetSubsystem->GetDefaultCollection()
130 Если (PresetPath.IsAsset())
132   Записывает в Preset значение Cast<UInteractiveToolsPresetCollectionAsset>(PresetPath.TryLoad())
134 Если (!Preset || !Tool)
136   Завершает вызов без значения
138 Вызывает Function(*Preset, *Tool)
```

<a id="sym-267766"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 141 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool(UEdMode & EdMode,EToolSide ToolSide,UInteractiveToolsPresetCollectionAsset & Preset,PresetAndToolFunc Function)
```

AST · строки 141–150

```
143 Объявляет — UInteractiveTool* Tool = EdMode.GetToolManager()->GetActiveTool(EToolSide::Left);
145 Если (!Tool)
147   Завершает вызов без значения
149 Вызывает Function(Preset, *Tool)
```

<a id="sym-267767"></a>

## UE::MeshTerrain::FRecentPresetCollectionProvider::GetRecentAssetsList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 157 · function

```
TArray<FAssetData> UE::MeshTerrain::FRecentPresetCollectionProvider::GetRecentAssetsList()
```

AST · строки 157–157

```
157 Возвращает RecentPresetCollectionList
```

<a id="sym-267768"></a>

## UE::MeshTerrain::FRecentPresetCollectionProvider::NotifyNewAsset

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 158 · function

```
void UE::MeshTerrain::FRecentPresetCollectionProvider::NotifyNewAsset(const FAssetData & NewAsset)
```

Передаёт управление RecentPresetCollectionList.AddUnique с аргументами NewAsset. Сам вызов записан как отдельная инструкция.

AST · строки 158–160

```
159 Вызывает RecentPresetCollectionList.AddUnique(NewAsset)
```

<a id="sym-267769"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::FMeshTerrainModeToolkit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 166 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::FMeshTerrainModeToolkit()
```

AST · строки 166–186

```
168 Вызывает UMeshTerrainModeEditableToolPaletteConfig::Initialize()
169 Вызывает UMeshTerrainModeEditableToolPaletteConfig::Get()->LoadEditorConfig()
171 Вызывает UToolPresetUserSettings::Initialize()
172 Вызывает UToolPresetUserSettings::Get()->LoadEditorConfig()
174 Записывает в RecentPresetCollectionProvider значение MakeShared< FRecentPresetCollectionProvider>()
175 Записывает в CurrentPreset значение MakeShared<FAssetData>()
177 Записывает в QuickEditCustomizations значение MakeShared<UE::MeshTerrain::FModelingQuickPropertyCustomizations>(UE::MeshTerrain::FModelingQuickPropertyCustomizations())
179 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
181   Если (!GUsingNullRHI)
183     Записывает в StylusInputHandler значение MakeUnique<UE::MeshTerrain::FStylusInputHandler>()
```

<a id="sym-267770"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::~FMeshTerrainModeToolkit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 188 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::~FMeshTerrainModeToolkit()
```

AST · строки 188–227

```
190 Если (IsHosted())
192   Если (GizmoNumericalUIOverlayWidget.IsValid())
194     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(GizmoNumericalUIOverlayWidget.ToSharedRef())
195     Вызывает GizmoNumericalUIOverlayWidget.Reset()
198   Если (SubmodeToolPanelOverlay.IsValid())
200     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(SubmodeToolPanelOverlay.ToSharedRef())
201     Вызывает SubmodeToolPanelOverlay.Reset()
204   Если (SubmodePaletteOverlay.IsValid())
206     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(SubmodePaletteOverlay.ToSharedRef())
207     Вызывает SubmodePaletteOverlay.Reset()
210   Если (DetailsOverlayWidget.IsValid())
212     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
213     Вызывает DetailsOverlayWidget.Reset()
215   Если (QuickSettingsOverlayWidget.IsValid())
217     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(QuickSettingsOverlayWidget.ToSharedRef())
218     Вызывает QuickSettingsOverlayWidget.Reset()
221 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.RemoveAll(this)
222 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.RemoveAll(this)
224 Записывает в RecentPresetCollectionProvider значение nullptr
226 Вызывает DeactivateSubmode()
```

<a id="sym-267771"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::CustomizeModeDetailsViewArgs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 230 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

AST · строки 230–233

```
231 Пустое тело функции.
```

<a id="sym-267772"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetInlineContent

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 236 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::GetInlineContent() const
```

AST · строки 236–245

```
238 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Fill) [ ToolkitWidget.ToSharedRef() ]
```

<a id="sym-267773"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RegisterPalettes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 247 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RegisterPalettes()
```

AST · строки 247–296

```
249 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
250 Объявляет — const TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
252 Объявляет — UEdMode* ScriptableMode = GetScriptableEditorMode().Get();
253 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
254 Объявляет — UMeshTerrainModeSettings* ModelingModeSettings = GetMutableDefault<UMeshTerrainModeSettings>();
255 Вызывает UISettings->OnSettingChanged().AddSP(SharedThis(this), &FMeshTerrainModeToolkit::UpdateCategoryButtonLabelVisibility)
257 Записывает в ToolkitSections значение MakeShared<FToolkitSections>()
258 Объявляет — FToolkitBuilderArgs ToolkitBuilderArgs(ScriptableMode->GetModeInfo().ToolbarCustomizationName);
259 Записывает в ToolkitBuilderArgs.ToolkitCommandList значение GetToolkitCommands()
260 Записывает в ToolkitBuilderArgs.ToolkitSections значение ToolkitSections
261 Записывает в ToolkitBuilderArgs.SelectedCategoryTitleVisibility значение EVisibility::Collapsed
263 Записывает в ToolkitBuilderArgs.CategoryReclickBehavior значение FToolkitBuilder::ECategoryReclickBehavior::TreatAsChanged
264 Записывает в ToolkitBuilder значение MakeShared<FToolkitBuilder>(ToolkitBuilderArgs)
265 Вызывает ToolkitBuilder->SetCategoryButtonLabelVisibility(UISettings->bShowCategoryButtonLabels)
268 Объявляет — FGetEditableToolPaletteConfigManager GetConfigManager = FGetEditableToolPaletteConfigManager::CreateStatic(&UMeshTerrainModeEditableToolPaletteConfig::GetAsConfigManager);
270 Если (CVarToolPaletteMode.GetValueOnGameThread() == 0)
272   Перебор — for (const TPair<FName, TSharedPtr<FSubmode>>& Submode : Submodes)
275     Объявляет — TArray<TSharedPtr<FUICommandInfo>> PaletteItems;
276     Объявляет — TSharedPtr<FToolPalette> Palette = MakeShared<FToolPalette>(Submode.Value->GetEnterSubmodeAction(), PaletteItems);
277     Вызывает ToolkitBuilder->AddPalette( Palette )
280   Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Collapsed)
281   Если (TSharedPtr<UE::MeshTerrain::FSubmode> DefaultSubmode = GetDefaultSubmode())
283     Вызывает ToolkitBuilder->SetActivePaletteOnLoad(DefaultSubmode->GetEnterSubmodeAction().Get())
287   Записывает в ActivePaletteChangedHandle значение ToolkitBuilder->OnActivePaletteChanged.AddLambda([this]() { const FName ActivePalette = ToolkitBuilder->GetActivePaletteName(); if (TSharedPtr<FSubmode> Submode = Submodes.FindRef(ActivePalette)) { ActivateSubmode(Submode); } })
```

<a id="sym-267774"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RegisterPalettes::__anon007a76e70102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 288 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::RegisterPalettes::__anon007a76e70102()
```

Лямбда AST · строки 288–294

```
287 Захват лямбды — [this]
289 Объявляет — const FName ActivePalette = ToolkitBuilder->GetActivePaletteName();
290 Если (TSharedPtr<FSubmode> Submode = Submodes.FindRef(ActivePalette))
292   Вызывает ActivateSubmode(Submode)
```

<a id="sym-267775"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::Init

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 299 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 299–518

```
301 Записывает в bUsesToolkitBuilder значение true
308 Объявляет — const TSharedPtr<SVerticalBox> ToolkitWidgetVBox = SNew(SVerticalBox);
310 Если ( !bUsesToolkitBuilder )
312   Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(4) [ ToolkitWidgetVBox->AsShared() ]
320 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
323 Если ( CVarDetailsViewStyle.GetValueOnGameThread() == 0 )
325   Объявляет — FDetailsViewArgs SectionedDetailsViewArgs;
326   Записывает в SectionedDetailsViewArgs.bAllowSearch значение false
327   Записывает в SectionedDetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
328   Записывает в SectionedDetailsViewArgs.bHideSelectionTip значение true
329   Записывает в SectionedDetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
330   Записывает в SectionedDetailsViewArgs.bShowOptions значение false
331   Записывает в SectionedDetailsViewArgs.bAllowMultipleTopLevelObjects значение true
332   Вызывает SectionedDetailsViewArgs.ShouldForceHideProperty.BindLambda([this](const TSharedRef<IPropertyHandle>& PropertyNode) { if (!SectionedDetailsViewWidget.IsValid()) { return true; } const TSharedPtr<TSet<FProperty*>> ActiveProperties = SectionedDetailsViewWidget->GetActiveProperties(); if (!ActiveProperties) { return true; } if (ActiveProperties->Contains(PropertyNode->GetProperty())) { return false; } TSharedPtr<IPropertyHandle> Parent = PropertyNode->GetParentHandle(); // check all parents of Property while (Parent && Parent->GetProperty()) { if (ActiveProperties->Contains(Parent->GetProperty())) { return false; } Parent = Parent->GetParentHandle(); } return true; })
365   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
366   Вызывает CustomizeModeDetailsViewArgs(SectionedDetailsViewArgs)
367   Записывает в SectionedDetailsView значение PropertyEditor.CreateDetailView(SectionedDetailsViewArgs)
370 Вызывает GetToolkitHost()->OnActiveViewportChanged().AddSP(this, &FMeshTerrainModeToolkit::OnActiveViewportChanged)
372 Вызывает InitializeSubmodes()
374 Записывает в ModeWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
378 Вызывает ModeWarningArea->SetText(FText::GetEmpty())
379 Вызывает ModeWarningArea->SetVisibility(EVisibility::Collapsed)
381 Записывает в ModeHeaderArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12))
384 Вызывает ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
385 Вызывает ModeHeaderArea->SetJustification(ETextJustify::Center)
388 Записывает в ToolWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
392 Вызывает ToolWarningArea->SetText(FText::GetEmpty())
394 Записывает в ToolPresetArea значение MakePresetPanel()
397 Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ToolPresetArea->AsShared() ]
401 Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ModeWarningArea->AsShared() ]
406 Если (bUsesToolkitBuilder)
408   Вызывает RegisterPalettes()
410 Иначе
412   Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ModeHeaderArea->AsShared() ]
416   Операция — ToolkitWidgetVBox->AddSlot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ToolWarningArea->AsShared() ]
420   Операция — ToolkitWidgetVBox->AddSlot().HAlign(HAlign_Fill).FillHeight(1.f) [ ModeDetailsView->AsShared() ]
427 Вызывает ClearNotification()
428 Вызывает ClearWarning()
430 Если (HasToolkitBuilder())
432   Записывает в ToolkitSections->ModeWarningArea значение ModeWarningArea
433   Записывает в ToolkitSections->ToolPresetArea значение ToolPresetArea
434   Записывает в ToolkitSections->DetailsView значение ModeDetailsView
435   Записывает в ToolkitSections->ToolWarningArea значение ToolWarningArea
437   Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ToolkitBuilder->GenerateWidget()->AsShared() ]
446 Записывает в ActiveToolName значение FText::GetEmpty()
447 Записывает в ActiveToolMessage значение FText::GetEmpty()
449 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolNotificationMessage.AddSP(this, &FMeshTerrainModeToolkit::PostNotification)
450 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->OnToolWarningMessage.AddSP(this, &FMeshTerrainModeToolkit::PostWarning)
452 Вызывает MakeToolShutdownOverlayWidget()
456 Вызывает MakeGizmoNumericalUIOverlayWidget()
458 Если (CVarToolPaletteMode.GetValueOnGameThread() == 0)
460   Вызывает MakeSubmodeToolPanelOverlayWidget()
461   Вызывает GetToolkitHost()->AddViewportOverlayWidget(SubmodeToolPanelOverlay.ToSharedRef())
463 Иначе
465   Вызывает MakeSubmodePaletteOverlayWidget()
466   Вызывает GetToolkitHost()->AddViewportOverlayWidget(SubmodePaletteOverlay.ToSharedRef())
469 Вызывает MakeDetailsOverlayWidget()
471 Вызывает MakeQuickSettingsOverlayWidget()
473 Если (SectionedDetailsView.IsValid())
475   Вызывает SectionedDetailsViewWidget->OnSectionedDetailsPanelRequestRebuild.BindLambda([this]() { SectionedDetailsView->RequestForceRefresh(); })
481 Вызывает QuickSettingsWidget->OnPropertiesButtonPressed.BindLambda([this](const bool bDisplayDetailsView) { if (DetailsOverlayWidget.IsValid()) { if (bDisplayDetailsView) { if (SectionedDetailsView.IsValid()) { RebuildSectionedDetailsOverlayWidget(); } else { GetToolkitHost()->AddViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef()); } } else { GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef()); } } })
503 Записывает в CurrentPresetPath значение FSoftObjectPath()
505 Объявляет — UMeshTerrainModeCustomizationSettings* ModelingCustomizationSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
506 Вызывает ModelingCustomizationSettings->OnSettingChanged().AddSP(SharedThis(this), &FMeshTerrainModeToolkit::UpdateSelectionColors)
507 Вызывает ModelingCustomizationSettings->OnSettingChanged().AddSP(SharedThis(this), &FMeshTerrainModeToolkit::UpdateOverlayWidgets)
510 Записывает в UCreateMeshObjectTypeProperties::bEnableDynamicMeshActorSupport значение true
512 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
513   Если (StylusInputHandler && InitToolkitHost)
515     Вызывает StylusInputHandler->RegisterWindow(InitToolkitHost->GetParentWidget())
```

<a id="sym-267776"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::Init::__anon007a76e70202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 333 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::Init::__anon007a76e70202(const TSharedRef<IPropertyHandle>& PropertyNode)
```

Лямбда AST · строки 333–363

```
332 Захват лямбды — [this]
334 Если (!SectionedDetailsViewWidget.IsValid())
336   Возвращает true
339 Объявляет — const TSharedPtr<TSet<FProperty*>> ActiveProperties = SectionedDetailsViewWidget->GetActiveProperties();
341 Если (!ActiveProperties)
343   Возвращает true
346 Если (ActiveProperties->Contains(PropertyNode->GetProperty()))
348   Возвращает false
351 Объявляет — TSharedPtr<IPropertyHandle> Parent = PropertyNode->GetParentHandle();
354 Цикл с условием — while (Parent && Parent->GetProperty())
356   Если (ActiveProperties->Contains(Parent->GetProperty()))
358     Возвращает false
360   Записывает в Parent значение Parent->GetParentHandle()
362 Возвращает true
```

<a id="sym-267777"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::Init::__anon007a76e70302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 476 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::Init::__anon007a76e70302()
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [this]
477 Вызывает SectionedDetailsView->RequestForceRefresh()
```

<a id="sym-267778"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::Init::__anon007a76e70402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 482 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::Init::__anon007a76e70402(const bool bDisplayDetailsView)
```

Лямбда AST · строки 482–501

```
481 Захват лямбды — [this]
483 Если (DetailsOverlayWidget.IsValid())
485   Если (bDisplayDetailsView)
487     Если (SectionedDetailsView.IsValid())
489       Вызывает RebuildSectionedDetailsOverlayWidget()
491     Иначе
493       Вызывает GetToolkitHost()->AddViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
496   Иначе
498     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
```

<a id="sym-267779"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RequestModeUITabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 520 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RequestModeUITabs()
```

AST · строки 520–526

```
522 Если (CVarToolPaletteMode.GetValueOnGameThread() == 0)
524   Вызывает FModeToolkit::RequestModeUITabs()
```

<a id="sym-267780"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 528 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget()
```

AST · строки 528–764

```
530 Объявляет — const FSlateBrush* OverlayBrush = FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush");
534 Если (!GetEditorModeManager().IsOnlyActiveMode(UMeshTerrainMode::EM_MeshTerrainEditorModeId))
536   Записывает в OverlayBrush значение FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.OpaqueOverlayBrush")
540 Объявляет — auto GetSubActionIcon = [this]() -> const FSlateBrush* { if (AcceptCancelButtonParams.IsSet()) { if (AcceptCancelButtonParams->IconName.IsSet()) { return FMeshTerrainModeStyle::Get()->GetOptionalBrush(AcceptCancelButtonParams->IconName.GetValue(), nullptr, nullptr); } } else if (CompleteButtonParams.IsSet() && CompleteButtonParams->IconName.IsSet()) { return FMeshTerrainModeStyle::Get()->GetOptionalBrush(CompleteButtonParams->IconName.GetValue(), nullptr, nullptr); } return nullptr; };
555 Объявляет — auto GetSubActionIconVisibility = [this]() { if (AcceptCancelButtonParams.IsSet()) { if (AcceptCancelButtonParams->IconName.IsSet() && FMeshTerrainModeStyle::Get()->GetOptionalBrush(AcceptCancelButtonParams->IconName.GetValue(), nullptr, nullptr)) { return EVisibility::Visible; } } else if (CompleteButtonParams.IsSet() && CompleteButtonParams->IconName.IsSet() && FMeshTerrainModeStyle::Get()->GetOptionalBrush(CompleteButtonParams->IconName.GetValue(), nullptr, nullptr)) { return EVisibility::Visible; } return EVisibility::Collapsed; };
572 Объявляет — auto GetSubActionLabel = [this]() { return AcceptCancelButtonParams.IsSet() ? AcceptCancelButtonParams->Label : CompleteButtonParams.IsSet() ? CompleteButtonParams->Label : FText::GetEmpty(); };
578 Объявляет — auto GetSubActionLabelVisibility = [this]() { return (AcceptCancelButtonParams.IsSet() || CompleteButtonParams.IsSet()) ? EVisibility::Visible : EVisibility::Collapsed; };
583 Объявляет — auto GetAcceptButtonText = [this]() { return AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideAcceptButtonText.IsSet() ? AcceptCancelButtonParams->OverrideAcceptButtonText.GetValue() : LOCTEXT("OverlayAccept", "Accept"); };
588 Объявляет — auto GetAcceptButtonTooltip = [this]() { return AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideAcceptButtonTooltip.IsSet() ? AcceptCancelButtonParams->OverrideAcceptButtonTooltip.GetValue() : LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]"); };
594 Объявляет — auto GetAcceptButtonEnabled = [this]() { return AcceptCancelButtonParams.IsSet() ? AcceptCancelButtonParams->CanAccept() : GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanAcceptActiveTool(); };
599 Объявляет — auto GetAcceptCancelButtonVisibility = [this]() { if (AcceptCancelButtonParams.IsSet() || (!CompleteButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept())) { return EVisibility::Visible; } return EVisibility::Collapsed; };
609 Объявляет — auto GetCancelButtonText = [this]() { return AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideCancelButtonText.IsSet() ? AcceptCancelButtonParams->OverrideCancelButtonText.GetValue() : LOCTEXT("OverlayCancel", "Cancel"); };
614 Объявляет — auto GetCancelButtonTooltip = [this]() { if (AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideCancelButtonTooltip.IsSet()) { return AcceptCancelButtonParams->OverrideCancelButtonTooltip.GetValue(); } return GetDefault<UMeshTerrainModeCustomizationSettings>()->bEscapeAcceptsToolResult ? LOCTEXT("OverlayCancelTooltip_NoEsc", "Cancel the active Tool") : LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]"); };
624 Объявляет — auto GetCancelButtonEnabled = [this]() { return AcceptCancelButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCancelActiveTool(); };
629 Объявляет — auto GetCompleteButtonText = [this]() { return CompleteButtonParams.IsSet() && CompleteButtonParams->OverrideCompleteButtonText.IsSet() ? CompleteButtonParams->OverrideCompleteButtonText.GetValue() : LOCTEXT("OverlayComplete", "Complete"); };
634 Объявляет — auto GetCompleteButtonTooltip = [this]() { return CompleteButtonParams.IsSet() && CompleteButtonParams->OverrideCompleteButtonTooltip.IsSet() ? CompleteButtonParams->OverrideCompleteButtonTooltip.GetValue() : LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]"); };
640 Объявляет — auto GetCompleteButtonEnabled = [this]() { return CompleteButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool(); };
645 Объявляет — auto GetCompleteButtonVisibility = [this]() { if (CompleteButtonParams.IsSet() || (!AcceptCancelButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool())) { return EVisibility::Visible; } return EVisibility::Collapsed; };
656 Операция — SAssignNew(ToolShutdownViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(OverlayBrush) .Padding(8.f) [ SNew(SHorizontalBox) // Tool icon and name +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FMeshTerrainModeToolkit::GetActiveToolDisplayName) ] // Optional: "-> [icon] SubtoolAction" // arrow +SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(FMargin(0., 0.f, 8.f, 0.f)) [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.SubToolArrow")) .ColorAndOpacity(FSlateColor::UseForeground()) .Visibility_Lambda(GetSubActionLabelVisibility) ] // subaction icon +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda(GetSubActionIcon) .Visibility_Lambda(GetSubActionIconVisibility) ] // subaction label +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text_Lambda(GetSubActionLabel) .Visibility_Lambda(GetSubActionLabelVisibility) ] // Buttons: // Accept +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SPrimaryButton) .Text_Lambda(GetAcceptButtonText) .ToolTipText_Lambda(GetAcceptButtonTooltip) .OnClicked_Raw(this, &FMeshTerrainModeToolkit::HandleAcceptCancelClick, true) .IsEnabled_Lambda(GetAcceptButtonEnabled) .Visibility_Lambda(GetAcceptCancelButtonVisibility) ] // Cancel +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .Text_Lambda(GetCancelButtonText) .ToolTipText_Lambda(GetCancelButtonTooltip) .HAlign(HAlign_Center) .OnClicked_Raw(this, &FMeshTerrainModeToolkit::HandleAcceptCancelClick, false) .IsEnabled_Lambda(GetCancelButtonEnabled) .Visibility_Lambda(GetAcceptCancelButtonVisibility) ] // Complete +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SPrimaryButton) .Text_Lambda(GetCompleteButtonText) .ToolTipText_Lambda(GetCompleteButtonTooltip) .OnClicked_Raw(this, &FMeshTerrainModeToolkit::HandleCompleteClick) .IsEnabled_Lambda(GetCompleteButtonEnabled) .Visibility_Lambda(GetCompleteButtonVisibility) ] ] ]
```

<a id="sym-267781"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 541 · function

```
const FSlateBrush * UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70502()
```

Лямбда AST · строки 541–554

```
540 Захват лямбды — [this]
542 Если (AcceptCancelButtonParams.IsSet())
544   Если (AcceptCancelButtonParams->IconName.IsSet())
546     Возвращает FMeshTerrainModeStyle::Get()->GetOptionalBrush(AcceptCancelButtonParams->IconName.GetValue(), nullptr, nullptr)
549 Иначе
549   Если (CompleteButtonParams.IsSet() && CompleteButtonParams->IconName.IsSet())
551     Возвращает FMeshTerrainModeStyle::Get()->GetOptionalBrush(CompleteButtonParams->IconName.GetValue(), nullptr, nullptr)
553 Возвращает nullptr
```

<a id="sym-267782"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 556 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70602()
```

Лямбда AST · строки 556–571

```
555 Захват лямбды — [this]
557 Если (AcceptCancelButtonParams.IsSet())
559   Если (AcceptCancelButtonParams->IconName.IsSet() && FMeshTerrainModeStyle::Get()->GetOptionalBrush(AcceptCancelButtonParams->IconName.GetValue(), nullptr, nullptr))
562     Возвращает EVisibility::Visible
565 Иначе
565   Если (CompleteButtonParams.IsSet() && CompleteButtonParams->IconName.IsSet() && FMeshTerrainModeStyle::Get()->GetOptionalBrush(CompleteButtonParams->IconName.GetValue(), nullptr, nullptr))
568     Возвращает EVisibility::Visible
570 Возвращает EVisibility::Collapsed
```

<a id="sym-267783"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 573 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70702()
```

Лямбда AST · строки 573–577

```
572 Захват лямбды — [this]
574 Возвращает AcceptCancelButtonParams.IsSet() ? AcceptCancelButtonParams->Label : CompleteButtonParams.IsSet() ? CompleteButtonParams->Label : FText::GetEmpty()
```

<a id="sym-267784"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 579 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70802()
```

Лямбда AST · строки 579–582

```
578 Захват лямбды — [this]
580 Возвращает (AcceptCancelButtonParams.IsSet() || CompleteButtonParams.IsSet()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-267785"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 584 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70902()
```

Лямбда AST · строки 584–587

```
583 Захват лямбды — [this]
585 Возвращает AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideAcceptButtonText.IsSet() ? AcceptCancelButtonParams->OverrideAcceptButtonText.GetValue() : LOCTEXT("OverlayAccept", "Accept")
```

<a id="sym-267786"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 589 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70a02()
```

Лямбда AST · строки 589–593

```
588 Захват лямбды — [this]
590 Возвращает AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideAcceptButtonTooltip.IsSet() ? AcceptCancelButtonParams->OverrideAcceptButtonTooltip.GetValue() : LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")
```

<a id="sym-267787"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 595 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70b02()
```

Лямбда AST · строки 595–598

```
594 Захват лямбды — [this]
596 Возвращает AcceptCancelButtonParams.IsSet() ? AcceptCancelButtonParams->CanAccept() : GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanAcceptActiveTool()
```

<a id="sym-267788"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 600 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70c02()
```

Лямбда AST · строки 600–608

```
599 Захват лямбды — [this]
601 Если (AcceptCancelButtonParams.IsSet() || (!CompleteButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept()))
605   Возвращает EVisibility::Visible
607 Возвращает EVisibility::Collapsed
```

<a id="sym-267789"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 610 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70d02()
```

Лямбда AST · строки 610–613

```
609 Захват лямбды — [this]
611 Возвращает AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideCancelButtonText.IsSet() ? AcceptCancelButtonParams->OverrideCancelButtonText.GetValue() : LOCTEXT("OverlayCancel", "Cancel")
```

<a id="sym-267790"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 615 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70e02()
```

Лямбда AST · строки 615–623

```
614 Захват лямбды — [this]
616 Если (AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideCancelButtonTooltip.IsSet())
618   Возвращает AcceptCancelButtonParams->OverrideCancelButtonTooltip.GetValue()
620 Возвращает GetDefault<UMeshTerrainModeCustomizationSettings>()->bEscapeAcceptsToolResult ? LOCTEXT("OverlayCancelTooltip_NoEsc", "Cancel the active Tool") : LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")
```

<a id="sym-267791"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 625 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e70f02()
```

Лямбда AST · строки 625–628

```
624 Захват лямбды — [this]
626 Возвращает AcceptCancelButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCancelActiveTool()
```

<a id="sym-267792"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 630 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71002()
```

Лямбда AST · строки 630–633

```
629 Захват лямбды — [this]
631 Возвращает CompleteButtonParams.IsSet() && CompleteButtonParams->OverrideCompleteButtonText.IsSet() ? CompleteButtonParams->OverrideCompleteButtonText.GetValue() : LOCTEXT("OverlayComplete", "Complete")
```

<a id="sym-267793"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 635 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71102()
```

Лямбда AST · строки 635–639

```
634 Захват лямбды — [this]
636 Возвращает CompleteButtonParams.IsSet() && CompleteButtonParams->OverrideCompleteButtonTooltip.IsSet() ? CompleteButtonParams->OverrideCompleteButtonTooltip.GetValue() : LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")
```

<a id="sym-267794"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 641 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71202()
```

Лямбда AST · строки 641–644

```
640 Захват лямбды — [this]
642 Возвращает CompleteButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool()
```

<a id="sym-267795"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 646 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71302()
```

Лямбда AST · строки 646–654

```
645 Захват лямбды — [this]
647 Если (CompleteButtonParams.IsSet() || (!AcceptCancelButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool()))
651   Возвращает EVisibility::Visible
653 Возвращает EVisibility::Collapsed
```

<a id="sym-267796"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 676 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget::__anon007a76e71402()
```

Лямбда AST · строки 676–676

```
676 Захват лямбды — [this]
676 Возвращает ActiveToolIcon
```

<a id="sym-267797"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeGizmoNumericalUIOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 767 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeGizmoNumericalUIOverlayWidget()
```

AST · строки 767–774

```
769 Записывает в GizmoNumericalUIOverlayWidget значение SNew(STransformGizmoNumericalUIOverlay) .DefaultLeftPadding(15) // Position above the little axis visualization .DefaultVerticalPadding(75) .bPositionRelativeToBottom(true)
```

<a id="sym-267798"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetComboWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 777 · function

```
TSharedRef<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 777–782

```
779 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-267799"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetPanel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 784 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetPanel()
```

AST · строки 784–836

```
786 Объявляет — const TSharedPtr<SVerticalBox> Content = SNew(SVerticalBox);
787 Объявляет — UMeshTerrainModeSettings* Settings = GetMutableDefault<UMeshTerrainModeSettings>();
789 Объявляет — bool bEnableToolPresets = (CVarEnableToolPresets.GetValueOnGameThread() > 0);
790 Если (!bEnableToolPresets || Settings->InRestrictiveMode())
792   Возвращает SNew(SVerticalBox)
795 Объявляет — const TSharedPtr<SHorizontalBox> NewContent = SNew(SHorizontalBox);
797 Объявляет — auto IsToolActive = [this]() { if (this->OwningEditorMode.IsValid()) { return this->OwningEditorMode->GetToolManager()->GetActiveTool(EToolSide::Left) != nullptr ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; };
805 Операция — NewContent->AddSlot().HAlign(HAlign_Right) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FMeshTerrainModeToolkit::GetPresetCreateButtonContent) .HasDownArrow(true) .Visibility_Lambda(IsToolActive) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ModelingPresetPanelHeader", "Presets")) .Justification(ETextJustify::Center) .Font(FAppStyle::Get().GetFontStyle("EditorModesPanel.CategoryFontStyle")) ] ] ]
829 Объявляет — TSharedPtr<SHorizontalBox> AssetConfigPanel = SNew(SHorizontalBox) + SHorizontalBox::Slot() [ NewContent->AsShared() ];
835 Возвращает AssetConfigPanel
```

<a id="sym-267800"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetPanel::__anon007a76e71502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 797 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetPanel::__anon007a76e71502()
```

Лямбда AST · строки 797–803

```
797 Захват лямбды — [this]
798 Если (this->OwningEditorMode.IsValid())
800   Возвращает this->OwningEditorMode->GetToolManager()->GetActiveTool(EToolSide::Left) != nullptr ? EVisibility::Visible : EVisibility::Collapsed
802 Возвращает EVisibility::Collapsed
```

<a id="sym-267801"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::IsPresetEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 838 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::IsPresetEnabled() const
```

Возвращает результат CurrentPresetPath.IsAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–841

```
840 Возвращает CurrentPresetPath.IsAsset()
```

<a id="sym-267802"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 844 · function

```
TSharedRef<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent()
```

AST · строки 844–1040

```
846 Вызывает RebuildPresetListForTool(false)
848 Объявляет — auto OpenNewPresetDialog = [this]() { NewPresetLabel.Empty(); NewPresetTooltip.Empty(); // Set the result if they just click Ok SGenericDialogWidget::FArguments FolderDialogArguments; FolderDialogArguments.OnOkPressed_Lambda([this]() { CreateNewPresetInCollection(NewPresetLabel, CurrentPresetPath, NewPresetTooltip, NewPresetIcon); }); // Present the Dialog SGenericDialogWidget::OpenDialog(LOCTEXT("ToolPresets_CreatePreset", "Create new preset from active tool's settings"), SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("ToolPresets_CreatePresetLabel", "Label")) ] + SHorizontalBox::Slot() .MaxWidth(300) [ SNew(SEditableTextBox) // Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips
					.OnTextCommitted_Lambda([this](const FText& NewLabel, const ETextCommit::Type&) { NewPresetLabel = NewLabel.ToString().Left(255); })
					.OverflowPolicy(ETextOverflowPolicy::Ellipsis)
					.ToolTipText(LOCTEXT("ToolPresets_CreatePresetLabel_Tooltip", "A short, descriptive identifier for the new preset."))
				]
			]
		+ SVerticalBox::Slot()
			.AutoHeight()
			.Padding(5.0f)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot()
				[
					SNew(STextBlock)
					.Text(LOCTEXT("ToolPresets_CreatePresetTooltip", "Tooltip"))
				]
				+ SHorizontalBox::Slot()
				.MaxWidth(300)
				[
					SNew(SBox)
					.MinDesiredHeight(44.f)
					.MaxDesiredHeight(44.0f)
					[
						SNew(SMultiLineEditableTextBox)
						// Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips .OnTextCommitted_Lambda([this](const FText& NewToolTip, const ETextCommit::Type&) { NewPresetTooltip = NewToolTip.ToString().Left(2048); }) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .AllowMultiLine(false) .AutoWrapText(true) .WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ToolTipText(LOCTEXT("ToolPresets_CreatePresetTooltip_Tooltip", "A descriptive tooltip for the new preset.")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SToolInputAssetComboPanel) .AssetClassType(UInteractiveToolsPresetCollectionAsset::StaticClass()) .OnSelectionChanged(this, &FMeshTerrainModeToolkit::HandlePresetAssetChanged) .ToolTipText(LOCTEXT("ToolPresets_CreatePresetCollection_Tooltip", "The asset in which to store this new preset.")) //.RecentAssetsProvider(RecentPresetCollectionProvider) // TODO: Improve this widget before enabling this feature .InitiallySelectedAsset(*CurrentPreset) .FlyoutTileSize(FVector2D(80, 80)) .ComboButtonTileSize(FVector2D(80, 80)) .AssetThumbnailLabel(EThumbnailLabel::AssetName) .bForceShowPluginContent(true) .bForceShowEngineContent(true) .AssetViewType(EAssetViewType::List) ] + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10, 5) [ SNew(STextBlock) .Text(LOCTEXT("ToolPresets_CreatePresetCollection", "Collection")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(),12, "Bold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(10, 5) [ SNew(STextBlock) .Text_Lambda([this](){ if (CurrentPresetLabel.IsEmpty()) { return LOCTEXT("NewPresetNoCollectionSpecifiedMessage", "None - Preset will be added to the default Personal Presets Collection."); } else { return CurrentPresetLabel; }}) ] ] ], FolderDialogArguments, true); };
967 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = true;
968 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, nullptr);
970 Объявляет — constexpr bool bNoIndent = false;
971 Объявляет — constexpr bool bSearchable = false;
972 Объявляет — static const FName NoExtensionHook = NAME_None;
976 Объявляет — FMenuEntryParams MenuEntryParams;
978 Операция — typedef TMap<FString, TArray<TSharedPtr<FToolPresetOption>>> FPresetsByNameMap;
979 Объявляет — FPresetsByNameMap PresetsByCollectionName;
980 Перебор — for (TSharedPtr<FToolPresetOption> ToolPresetOption : AvailablePresetsForTool)
982   Вызывает FMeshTerrainModeToolkitLocals::ExecuteWithPreset(ToolPresetOption->PresetCollection, [this, &PresetsByCollectionName, &ToolPresetOption](UInteractiveToolsPresetCollectionAsset& Preset) { PresetsByCollectionName.FindOrAdd(Preset.CollectionLabel.ToString()).Add(ToolPresetOption); })
988 Цикл — for (FPresetsByNameMap::TConstIterator Iterator = PresetsByCollectionName.CreateConstIterator(); Iterator; ++Iterator)
990   Вызывает MenuBuilder.BeginSection(NoExtensionHook, FText::FromString(Iterator.Key()))
991   Перебор — for (const TSharedPtr<FToolPresetOption>& ToolPresetOption : Iterator.Value())
993     Объявляет — FUIAction ApplyPresetAction;
994     Записывает в ApplyPresetAction.ExecuteAction значение FExecuteAction::CreateLambda([this, ToolPresetOption]() { LoadPresetFromCollection(ToolPresetOption->PresetIndex, ToolPresetOption->PresetCollection); })
999     Записывает в ApplyPresetAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([this, ToolPresetOption]() { return this->OwningEditorMode->GetToolManager()->GetActiveTool(EToolSide::Left) != nullptr; })
1004     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(ToolPresetOption->PresetLabel), FText::FromString(ToolPresetOption->PresetTooltip), ToolPresetOption->PresetIcon, ApplyPresetAction)
1010   Вызывает MenuBuilder.EndSection()
1013 Вызывает MenuBuilder.BeginSection(NoExtensionHook, LOCTEXT("ModelingPresetPanelHeaderManagePresets", "Manage Presets"))
1016 Объявляет — FUIAction CreateNewPresetAction;
1017 Записывает в CreateNewPresetAction.ExecuteAction значение FExecuteAction::CreateLambda(OpenNewPresetDialog)
1018 Вызывает MenuBuilder.AddMenuEntry( FText(LOCTEXT("ModelingPresetPanelCreateNewPreset", "Create New Preset")), FText(LOCTEXT("ModelingPresetPanelCreateNewPresetTooltip", "Create New Preset in specified Collection")), FSlateIcon( FAppStyle::Get().GetStyleSetName(), "Icons.Plus"), CreateNewPresetAction)
1025 Объявляет — FUIAction OpenPresetManangerAction;
1026 Записывает в OpenPresetManangerAction.ExecuteAction значение FExecuteAction::CreateLambda([this]() { IToolPresetEditorModule::Get().ExecuteOpenPresetEditor(); })
1029 Вызывает MenuBuilder.AddMenuEntry( FText(LOCTEXT("ModelingPresetPanelOpenPresetMananger", "Manage Presets...")), FText(LOCTEXT("ModelingPresetPanelOpenPresetManagerTooltip", "Open Preset Manager to manage presets and their collections")), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings"), OpenPresetManangerAction)
1035 Вызывает MenuBuilder.EndSection()
1039 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-267803"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 849 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602()
```

Лямбда AST · строки 849–965

```
848 Захват лямбды — [this]
850 Вызывает NewPresetLabel.Empty()
851 Вызывает NewPresetTooltip.Empty()
854 Объявляет — SGenericDialogWidget::FArguments FolderDialogArguments;
855 Вызывает FolderDialogArguments.OnOkPressed_Lambda([this]() { CreateNewPresetInCollection(NewPresetLabel, CurrentPresetPath, NewPresetTooltip, NewPresetIcon); })
864 Вызывает SGenericDialogWidget::OpenDialog(LOCTEXT("ToolPresets_CreatePreset", "Create new preset from active tool's settings"), SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("ToolPresets_CreatePresetLabel", "Label")) ] + SHorizontalBox::Slot() .MaxWidth(300) [ SNew(SEditableTextBox) // Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips
					.OnTextCommitted_Lambda([this](const FText& NewLabel, const ETextCommit::Type&) { NewPresetLabel = NewLabel.ToString().Left(255); })
					.OverflowPolicy(ETextOverflowPolicy::Ellipsis)
					.ToolTipText(LOCTEXT("ToolPresets_CreatePresetLabel_Tooltip", "A short, descriptive identifier for the new preset."))
				]
			]
		+ SVerticalBox::Slot()
			.AutoHeight()
			.Padding(5.0f)
			[
				SNew(SHorizontalBox)
				+ SHorizontalBox::Slot()
				[
					SNew(STextBlock)
					.Text(LOCTEXT("ToolPresets_CreatePresetTooltip", "Tooltip"))
				]
				+ SHorizontalBox::Slot()
				.MaxWidth(300)
				[
					SNew(SBox)
					.MinDesiredHeight(44.f)
					.MaxDesiredHeight(44.0f)
					[
						SNew(SMultiLineEditableTextBox)
						// Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips .OnTextCommitted_Lambda([this](const FText& NewToolTip, const ETextCommit::Type&) { NewPresetTooltip = NewToolTip.ToString().Left(2048); }) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .AllowMultiLine(false) .AutoWrapText(true) .WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ToolTipText(LOCTEXT("ToolPresets_CreatePresetTooltip_Tooltip", "A descriptive tooltip for the new preset.")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SToolInputAssetComboPanel) .AssetClassType(UInteractiveToolsPresetCollectionAsset::StaticClass()) .OnSelectionChanged(this, &FMeshTerrainModeToolkit::HandlePresetAssetChanged) .ToolTipText(LOCTEXT("ToolPresets_CreatePresetCollection_Tooltip", "The asset in which to store this new preset.")) //.RecentAssetsProvider(RecentPresetCollectionProvider) // TODO: Improve this widget before enabling this feature .InitiallySelectedAsset(*CurrentPreset) .FlyoutTileSize(FVector2D(80, 80)) .ComboButtonTileSize(FVector2D(80, 80)) .AssetThumbnailLabel(EThumbnailLabel::AssetName) .bForceShowPluginContent(true) .bForceShowEngineContent(true) .AssetViewType(EAssetViewType::List) ] + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10, 5) [ SNew(STextBlock) .Text(LOCTEXT("ToolPresets_CreatePresetCollection", "Collection")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(),12, "Bold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(10, 5) [ SNew(STextBlock) .Text_Lambda([this](){ if (CurrentPresetLabel.IsEmpty()) { return LOCTEXT("NewPresetNoCollectionSpecifiedMessage", "None - Preset will be added to the default Personal Presets Collection."); } else { return CurrentPresetLabel; }}) ] ] ], FolderDialogArguments, true)
```

<a id="sym-267804"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 856 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71702()
```

Лямбда AST · строки 856–861

```
855 Захват лямбды — [this]
857 Вызывает CreateNewPresetInCollection(NewPresetLabel, CurrentPresetPath, NewPresetTooltip, NewPresetIcon)
```

<a id="sym-267805"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 881 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71802(const FText& NewLabel, const ETextCommit::Type&)
```

Лямбда AST · строки 881–881

```
881 Захват лямбды — [this]
881 Записывает в NewPresetLabel значение NewLabel.ToString().Left(255)
```

<a id="sym-267806"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 905 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71902(const FText& NewToolTip, const ETextCommit::Type&)
```

Лямбда AST · строки 905–905

```
905 Захват лямбды — [this]
905 Записывает в NewPresetTooltip значение NewToolTip.ToString().Left(2048)
```

<a id="sym-267807"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 952 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71602::__anon007a76e71a02()
```

Лямбда AST · строки 952–959

```
952 Захват лямбды — [this]
953 Если (CurrentPresetLabel.IsEmpty())
955   Возвращает LOCTEXT("NewPresetNoCollectionSpecifiedMessage", "None - Preset will be added to the default Personal Presets Collection.")
957 Иначе
958   Возвращает CurrentPresetLabel
```

<a id="sym-267808"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 983 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71b02(UInteractiveToolsPresetCollectionAsset& Preset)
```

Лямбда AST · строки 983–985

```
983 Захват лямбды — [this, &PresetsByCollectionName, &ToolPresetOption]
984 Вызывает PresetsByCollectionName.FindOrAdd(Preset.CollectionLabel.ToString()).Add(ToolPresetOption)
```

<a id="sym-267809"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 995 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71c02()
```

Лямбда AST · строки 995–997

```
994 Захват лямбды — [this, ToolPresetOption]
996 Вызывает LoadPresetFromCollection(ToolPresetOption->PresetIndex, ToolPresetOption->PresetCollection)
```

<a id="sym-267810"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1000 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71d02()
```

Лямбда AST · строки 1000–1002

```
999 Захват лямбды — [this, ToolPresetOption]
1001 Возвращает this->OwningEditorMode->GetToolManager()->GetActiveTool(EToolSide::Left) != nullptr
```

<a id="sym-267811"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1026 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent::__anon007a76e71e02()
```

Лямбда AST · строки 1026–1028

```
1026 Захват лямбды — [this]
1027 Вызывает IToolPresetEditorModule::Get().ExecuteOpenPresetEditor()
```

<a id="sym-267812"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearPresetComboList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1042 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearPresetComboList()
```

Передаёт управление AvailablePresetsForTool.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1042–1045

```
1044 Вызывает AvailablePresetsForTool.Empty()
```

<a id="sym-267813"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildPresetListForTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1047 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildPresetListForTool(bool bSettingsOpened)
```

AST · строки 1047–1124

```
1049 Объявляет — TObjectPtr<UToolPresetUserSettings> UserSettings = UToolPresetUserSettings::Get();
1050 Вызывает UserSettings->LoadEditorConfig()
1053 Объявляет — const UToolPresetProjectSettings* ProjectSettings = GetDefault<UToolPresetProjectSettings>();
1054 Объявляет — TSet<FSoftObjectPath> AllUserPresets;
1056 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1058 Объявляет — TArray<FAssetData> AssetData;
1059 Объявляет — FARFilter Filter;
1060 Вызывает Filter.ClassPaths.Add(UInteractiveToolsPresetCollectionAsset::StaticClass()->GetClassPathName())
1061 Вызывает Filter.PackagePaths.Add(FName("/ToolPresets"))
1062 Записывает в Filter.bRecursiveClasses значение false
1063 Записывает в Filter.bRecursivePaths значение true
1064 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
1066 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetData)
1067 Цикл — for (int i = 0; i < AssetData.Num(); i++)
1068   Объявляет — UInteractiveToolsPresetCollectionAsset* Object = Cast<UInteractiveToolsPresetCollectionAsset>(AssetData[i].GetAsset());
1069   Если (Object)
1071     Вызывает AllUserPresets.Add(Object->GetPathName())
1075 Объявляет — TSet<FSoftObjectPath> AvailablePresetCollections = UserSettings->EnabledPresetCollections.Intersect( ProjectSettings->LoadedPresetCollections.Union(AllUserPresets));
1076 Если (UserSettings->bDefaultCollectionEnabled)
1078   Вызывает AvailablePresetCollections.Add(FSoftObjectPath())
1082 Вызывает AvailablePresetsForTool.Empty()
1083 Перебор — for (const FSoftObjectPath& PresetCollection : AvailablePresetCollections)
1085   Вызывает FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool(*OwningEditorMode, EToolSide::Left, PresetCollection, [this, PresetCollection](UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool) { if (!Preset.PerToolPresets.Contains(Tool.GetClass()->GetName())) { return; } AvailablePresetsForTool.Reserve(Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num()); for (int32 PresetIndex = 0; PresetIndex < Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num(); ++PresetIndex) { const FInteractiveToolPresetDefinition& PresetDef = Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets[PresetIndex]; if (!PresetDef.IsValid()) { continue; } TSharedPtr<FToolPresetOption> NewOption = MakeShared<FToolPresetOption>(); if (PresetDef.Label.Len() > 50) { NewOption->PresetLabel = PresetDef.Label.Left(50) + FString("..."); } else { NewOption->PresetLabel = PresetDef.Label; } if (PresetDef.Tooltip.Len() > 2048) { NewOption->PresetTooltip = PresetDef.Tooltip.Left(2048) + FString("..."); } else { NewOption->PresetTooltip = PresetDef.Tooltip; } NewOption->PresetIndex = PresetIndex; NewOption->PresetCollection = PresetCollection; AvailablePresetsForTool.Add(NewOption); } })
```

<a id="sym-267814"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildPresetListForTool::__anon007a76e71f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1086 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildPresetListForTool::__anon007a76e71f02(UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool)
```

Лямбда AST · строки 1086–1122

```
1086 Захват лямбды — [this, PresetCollection]
1088 Если (!Preset.PerToolPresets.Contains(Tool.GetClass()->GetName()))
1090   Завершает вызов без значения
1092 Вызывает AvailablePresetsForTool.Reserve(Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num())
1093 Цикл — for (int32 PresetIndex = 0; PresetIndex < Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num(); ++PresetIndex)
1095   Объявляет — const FInteractiveToolPresetDefinition& PresetDef = Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets[PresetIndex];
1096   Если (!PresetDef.IsValid())
1098     Переходит к следующей итерации — continue;
1100   Объявляет — TSharedPtr<FToolPresetOption> NewOption = MakeShared<FToolPresetOption>();
1101   Если (PresetDef.Label.Len() > 50)
1103     Записывает в NewOption->PresetLabel значение PresetDef.Label.Left(50) + FString("...")
1105   Иначе
1107     Записывает в NewOption->PresetLabel значение PresetDef.Label
1109   Если (PresetDef.Tooltip.Len() > 2048)
1111     Записывает в NewOption->PresetTooltip значение PresetDef.Tooltip.Left(2048) + FString("...")
1113   Иначе
1115     Записывает в NewOption->PresetTooltip значение PresetDef.Tooltip
1117   Записывает в NewOption->PresetIndex значение PresetIndex
1118   Записывает в NewOption->PresetCollection значение PresetCollection
1120   Вызывает AvailablePresetsForTool.Add(NewOption)
```

<a id="sym-267815"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandlePresetAssetChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1126 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::HandlePresetAssetChanged(const FAssetData & InAssetData)
```

AST · строки 1126–1142

```
1128 Вызывает CurrentPresetPath.SetPath(InAssetData.GetObjectPathString())
1129 Записывает в CurrentPresetLabel значение FText()
1130 Записывает в *CurrentPreset значение InAssetData
1132 Объявляет — UInteractiveToolsPresetCollectionAsset* Preset = nullptr;
1133 Если (CurrentPresetPath.IsAsset())
1135   Записывает в Preset значение Cast<UInteractiveToolsPresetCollectionAsset>(CurrentPresetPath.TryLoad())
1137 Если (Preset)
1139   Записывает в CurrentPresetLabel значение Preset->CollectionLabel
```

<a id="sym-267816"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleFilterPresetAsset

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1144 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::HandleFilterPresetAsset(const FAssetData & InAssetData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1144–1147

```
1146 Возвращает false
```

<a id="sym-267817"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1149 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection(const int32 PresetIndex,FSoftObjectPath CollectionPath)
```

AST · строки 1149–1173

```
1151 Вызывает FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool(*OwningEditorMode, EToolSide::Left, CollectionPath, [this, PresetIndex](UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool) { TArray<UObject*> PropertySets = Tool.GetToolProperties(); // We only want to load the properties that are actual property sets, since the tool might have added other types of objects we don't // want to deserialize. PropertySets.RemoveAll([this](UObject* Object) { return Cast<UInteractiveToolPropertySet>(Object) == nullptr; }); if (!Preset.PerToolPresets.Contains(Tool.GetClass()->GetName())) { return; } if(PresetIndex < 0 || PresetIndex >= Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num()) { return; } Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets[PresetIndex].LoadStoredPropertyData(PropertySets); })
```

<a id="sym-267818"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection::__anon007a76e72002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1152 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection::__anon007a76e72002(UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool)
```

Лямбда AST · строки 1152–1172

```
1152 Захват лямбды — [this, PresetIndex]
1153 Объявляет — TArray<UObject*> PropertySets = Tool.GetToolProperties();
1157 Вызывает PropertySets.RemoveAll([this](UObject* Object) { return Cast<UInteractiveToolPropertySet>(Object) == nullptr; })
1161 Если (!Preset.PerToolPresets.Contains(Tool.GetClass()->GetName()))
1163   Завершает вызов без значения
1165 Если (PresetIndex < 0 || PresetIndex >= Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num())
1167   Завершает вызов без значения
1170 Вызывает Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets[PresetIndex].LoadStoredPropertyData(PropertySets)
```

<a id="sym-267819"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection::__anon007a76e72002::__anon007a76e72102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1157 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection::__anon007a76e72002::__anon007a76e72102(UObject* Object)
```

Лямбда AST · строки 1157–1159

```
1157 Захват лямбды — [this]
1158 Возвращает Cast<UInteractiveToolPropertySet>(Object) == nullptr
```

<a id="sym-267820"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1175 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection(const FString & PresetLabel,FSoftObjectPath CollectionPath,const FString & ToolTip,FSlateIcon Icon)
```

AST · строки 1175–1227

```
1177 Вызывает FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool(*OwningEditorMode, EToolSide::Left, CurrentPresetPath, [this, PresetLabel, ToolTip, Icon, CollectionPath](UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool) { TArray<UObject*> PropertySets = Tool.GetToolProperties(); // We only want to add the properties that are actual property sets, since the tool might have added other types of objects we don't
		// want to serialize.
		PropertySets.RemoveAll([this](UObject* Object) {
			return Cast<UInteractiveToolPropertySet>(Object) == nullptr;
		});

		Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).ToolLabel = ActiveToolName;
		if (ensure(ActiveToolIcon))
		{
			Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).ToolIcon = *ActiveToolIcon;
		}
		FInteractiveToolPresetDefinition PresetValuesToCreate;
		if (PresetLabel.IsEmpty())
		{
			PresetValuesToCreate.Label = FString::Printf(TEXT("Unnamed_Preset-%d"), Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets.Num()+1);
		}
		else
		{
			PresetValuesToCreate.Label = PresetLabel;
		}
		PresetValuesToCreate.Tooltip = ToolTip;
		//PresetValuesToCreate.Icon = Icon;

		PresetValuesToCreate.SetStoredPropertyData(PropertySets);


		Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Add(PresetValuesToCreate);
		Preset.MarkPackageDirty();

		// Finally add this to the current tool's preset list, since we know it should be there. TSharedPtr<FToolPresetOption> NewOption = MakeShared<FToolPresetOption>(); NewOption->PresetLabel = PresetLabel; NewOption->PresetTooltip = ToolTip; NewOption->PresetIndex = Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num() - 1; NewOption->PresetCollection = CollectionPath; AvailablePresetsForTool.Add(NewOption); })
1222 Объявляет — UToolPresetAssetSubsystem* PresetAssetSubsystem = GEditor->GetEditorSubsystem<UToolPresetAssetSubsystem>();
1223 Если (CollectionPath.IsNull() && ensure(PresetAssetSubsystem))
1225   Вызывает ensure(PresetAssetSubsystem->SaveDefaultCollection())
```

<a id="sym-267821"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection::__anon007a76e72202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1178 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection::__anon007a76e72202(UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool)
```

Лямбда AST · строки 1178–1220

```
1178 Захват лямбды — [this, PresetLabel, ToolTip, Icon, CollectionPath]
1180 Объявляет — TArray<UObject*> PropertySets = Tool.GetToolProperties();
1184 Вызывает PropertySets.RemoveAll([this](UObject* Object) { return Cast<UInteractiveToolPropertySet>(Object) == nullptr; })
1188 Записывает в Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).ToolLabel значение ActiveToolName
1189 Если (ensure(ActiveToolIcon))
1191   Записывает в Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).ToolIcon значение *ActiveToolIcon
1193 Объявляет — FInteractiveToolPresetDefinition PresetValuesToCreate;
1194 Если (PresetLabel.IsEmpty())
1196   Записывает в PresetValuesToCreate.Label значение FString::Printf(TEXT("Unnamed_Preset-%d"), Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets.Num()+1)
1198 Иначе
1200   Записывает в PresetValuesToCreate.Label значение PresetLabel
1202 Записывает в PresetValuesToCreate.Tooltip значение ToolTip
1205 Вызывает PresetValuesToCreate.SetStoredPropertyData(PropertySets)
1208 Вызывает Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Add(PresetValuesToCreate)
1209 Вызывает Preset.MarkPackageDirty()
1212 Объявляет — TSharedPtr<FToolPresetOption> NewOption = MakeShared<FToolPresetOption>();
1213 Записывает в NewOption->PresetLabel значение PresetLabel
1214 Записывает в NewOption->PresetTooltip значение ToolTip
1215 Записывает в NewOption->PresetIndex значение Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num() - 1
1216 Записывает в NewOption->PresetCollection значение CollectionPath
1218 Вызывает AvailablePresetsForTool.Add(NewOption)
```

<a id="sym-267822"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection::__anon007a76e72202::__anon007a76e72302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1184 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection::__anon007a76e72202::__anon007a76e72302(UObject* Object)
```

Лямбда AST · строки 1184–1186

```
1184 Захват лямбды — [this]
1185 Возвращает Cast<UInteractiveToolPropertySet>(Object) == nullptr
```

<a id="sym-267823"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1229 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection(const FToolPresetOption & PresetToEditIn,bool bUpdateStoredPresetValues)
```

AST · строки 1229–1268

```
1231 Вызывает FMeshTerrainModeToolkitLocals::ExecuteWithPresetAndTool(*OwningEditorMode, EToolSide::Left, PresetToEditIn.PresetCollection, [this, PresetToEditIn, bUpdateStoredPresetValues](UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool) { TArray<UObject*> PropertySets = Tool.GetToolProperties(); // We only want to add the properties that are actual property sets, since the tool might have added other types of objects we don't // want to serialize. PropertySets.RemoveAll([this](UObject* Object) { return Cast<UInteractiveToolPropertySet>(Object) == nullptr; }); if (!Preset.PerToolPresets.Contains(Tool.GetClass()->GetName())) { return; } if (PresetToEditIn.PresetIndex < 0 || PresetToEditIn.PresetIndex >= Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num() ) { return; } if (bUpdateStoredPresetValues) { Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets[PresetToEditIn.PresetIndex].SetStoredPropertyData(PropertySets); Preset.MarkPackageDirty(); } Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets[PresetToEditIn.PresetIndex].Label = PresetToEditIn.PresetLabel; Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets[PresetToEditIn.PresetIndex].Tooltip = PresetToEditIn.PresetTooltip; })
1261 Вызывает RebuildPresetListForTool(false)
1263 Объявляет — UToolPresetAssetSubsystem* PresetAssetSubsystem = GEditor->GetEditorSubsystem<UToolPresetAssetSubsystem>();
1264 Если (PresetToEditIn.PresetCollection.IsNull() && ensure(PresetAssetSubsystem))
1266   Вызывает ensure(PresetAssetSubsystem->SaveDefaultCollection())
```

<a id="sym-267824"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection::__anon007a76e72402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1232 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection::__anon007a76e72402(UInteractiveToolsPresetCollectionAsset& Preset, UInteractiveTool& Tool)
```

Лямбда AST · строки 1232–1259

```
1232 Захват лямбды — [this, PresetToEditIn, bUpdateStoredPresetValues]
1233 Объявляет — TArray<UObject*> PropertySets = Tool.GetToolProperties();
1237 Вызывает PropertySets.RemoveAll([this](UObject* Object) { return Cast<UInteractiveToolPropertySet>(Object) == nullptr; })
1241 Если (!Preset.PerToolPresets.Contains(Tool.GetClass()->GetName()))
1243   Завершает вызов без значения
1245 Если (PresetToEditIn.PresetIndex < 0 || PresetToEditIn.PresetIndex >= Preset.PerToolPresets[Tool.GetClass()->GetName()].NamedPresets.Num() )
1247   Завершает вызов без значения
1250 Если (bUpdateStoredPresetValues)
1252   Вызывает Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets[PresetToEditIn.PresetIndex].SetStoredPropertyData(PropertySets)
1253   Вызывает Preset.MarkPackageDirty()
1256 Записывает в Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets[PresetToEditIn.PresetIndex].Label значение PresetToEditIn.PresetLabel
1257 Записывает в Preset.PerToolPresets.FindOrAdd(Tool.GetClass()->GetName()).NamedPresets[PresetToEditIn.PresetIndex].Tooltip значение PresetToEditIn.PresetTooltip
```

<a id="sym-267825"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection::__anon007a76e72402::__anon007a76e72502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1237 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection::__anon007a76e72402::__anon007a76e72502(UObject* Object)
```

Лямбда AST · строки 1237–1239

```
1237 Захват лямбды — [this]
1238 Возвращает Cast<UInteractiveToolPropertySet>(Object) == nullptr
```

<a id="sym-267826"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeAfterModeSetup

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1273 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeAfterModeSetup()
```

AST · строки 1273–1279

```
1275 Если (bFirstInitializeAfterModeSetup)
1277   Записывает в bFirstInitializeAfterModeSetup значение false
```

<a id="sym-267827"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UninitializeOnModeDeactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1281 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UninitializeOnModeDeactivate()
```

AST · строки 1281–1294

```
1284 Если (TSharedPtr<SSplitter> Splitter = LevelViewportSplitter.Pin())
1286   Если (Splitter->IsValidSlotIndex(LevelViewportSplitterSlot))
1288     Вызывает Splitter->SlotAt(LevelViewportSplitterSlot).SetSizingRule(SSplitter::FractionOfParent)
1289     Вызывает Splitter->SlotAt(LevelViewportSplitterSlot).SetResizable(true)
1292 Записывает в LevelViewportSplitterSlot значение INDEX_NONE
1293 Вызывает LevelViewportSplitter.Reset()
```

<a id="sym-267828"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateActiveToolProperties

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1297 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateActiveToolProperties()
```

AST · строки 1297–1332

```
1299 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
1300 Если (CurTool == nullptr)
1302   Завершает вызов без значения
1309 Объявляет — TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetKeyboardFocusedWidget();
1310 Если (FocusedWidget != ModeDetailsView)
1313   Объявляет — TSharedPtr<SWidget> CurrentWidget = FocusedWidget;
1314   Цикл с условием — while (CurrentWidget.IsValid())
1316     Если (CurrentWidget == ModeDetailsView)
1319       Вызывает FSlateApplication::Get().SetKeyboardFocus(ModeDetailsView)
1320       Выходит из ближайшего цикла или switch — break;
1323     Записывает в CurrentWidget значение CurrentWidget->GetParentWidget()
1327 Вызывает ModeDetailsView->SetObjects(CurTool->GetToolProperties(true))
1328 Если (SectionedDetailsView.IsValid())
1330   Вызывает SectionedDetailsView->SetObjects(CurTool->GetToolProperties(true))
```

<a id="sym-267829"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvalidateCachedDetailPanelState

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1334 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

Передаёт управление ModeDetailsView->InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1334–1337

```
1336 Вызывает ModeDetailsView->InvalidateCachedState()
```

<a id="sym-267830"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::PostNotification

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1340 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::PostNotification(const FText & Message)
```

AST · строки 1340–1351

```
1342 Вызывает ClearNotification()
1344 Записывает в ActiveToolMessage значение Message
1346 Если (ModeUILayer.IsValid())
1348   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
1349   Записывает в ActiveToolMessageHandle значение GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PushStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessage)
```

<a id="sym-267831"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearNotification

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1353 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearNotification()
```

AST · строки 1353–1363

```
1355 Записывает в ActiveToolMessage значение FText::GetEmpty()
1357 Если (ModeUILayer.IsValid())
1359   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
1360   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PopStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessageHandle)
1362 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-267832"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::PostWarning

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1366 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::PostWarning(const FText & Message)
```

AST · строки 1366–1370

```
1368 Вызывает ToolWarningArea->SetText(Message)
1369 Вызывает ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-267833"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearWarning

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1372 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearWarning()
```

AST · строки 1372–1376

```
1374 Вызывает ToolWarningArea->SetText(FText())
1375 Вызывает ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-267834"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolkitFName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1378 · function

```
FName UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "ModelingToolsEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1378–1381

```
1380 Возвращает FName("ModelingToolsEditorMode")
```

<a id="sym-267835"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetBaseToolkitName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1383 · function

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "ModelingToolsEditorModeToolkit", "DisplayName", "ModelingToolsEditorMode Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1383–1386

```
1385 Возвращает NSLOCTEXT("ModelingToolsEditorModeToolkit", "DisplayName", "ModelingToolsEditorMode Tool")
```

<a id="sym-267836"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteNames

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1411 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

AST · строки 1411–1459

```
1413 Записывает в PaletteNames значение PaletteNames_Standard
1415 Объявляет — TArray<FName> ExistingNames;
1416 Перебор — for ( FName Name : PaletteNames )
1418   Вызывает ExistingNames.Add(Name)
1421 Объявляет — const UMeshTerrainModeSettings* ModelingModeSettings = GetDefault<UMeshTerrainModeSettings>();
1422 Объявляет — bool bEnableSelectionUI = ModelingModeSettings && ModelingModeSettings->GetMeshSelectionsEnabled();
1423 Если (bEnableSelectionUI)
1425   Если (bShowActiveSelectionActions)
1427     Вызывает PaletteNames.Insert(SelectionActionsTabName, 0)
1428     Вызывает ExistingNames.Add(SelectionActionsTabName)
1432 Если (IModularFeatures::Get().IsModularFeatureAvailable(IMeshTerrainModeToolExtension::GetModularFeatureName()))
1434   Объявляет — TArray<IMeshTerrainModeToolExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<IMeshTerrainModeToolExtension>( IMeshTerrainModeToolExtension::GetModularFeatureName());
1436   Цикл — for (int32 k = 0; k < Extensions.Num(); ++k)
1438     Объявляет — FText ExtensionName = Extensions[k]->GetExtensionName();
1439     Объявляет — FText SectionName = Extensions[k]->GetToolSectionName();
1440     Объявляет — FName SectionIndex(SectionName.ToString());
1441     Если (ExistingNames.Contains(SectionIndex))
1443       Вызывает UE_LOGF(LogTemp, Warning, "Modeling Mode Extension [%ls] uses existing Section Name [%ls] - buttons may not be visible", *ExtensionName.ToString(), *SectionName.ToString())
1445     Иначе
1447       Вызывает PaletteNames.Add(SectionIndex)
1448       Вызывает ExistingNames.Add(SectionIndex)
1454 Если (FavoritesPalette && FavoritesPalette->GetPaletteCommandNames().Num() > 0)
1456   Вызывает PaletteNames.Insert(ModelingFavoritesTabName, 0)
```

<a id="sym-267837"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteDisplayName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1462 · function

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

Возвращает результат FText::FromName с аргументами Palette. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1462–1465

```
1464 Возвращает FText::FromName(Palette)
```

<a id="sym-267838"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1468 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI()
```

AST · строки 1468–1556

```
1470 Вызывает FModeToolkit::InvokeUI()
1476 Если (InlineContentHolder.IsValid())
1478   Вызывает InlineContentHolder->SetContent(GetInlineContent().ToSharedRef())
1481 Если (CVarToolPaletteMode.GetValueOnGameThread() == 0)
1484   Если (TSharedPtr<SWidget> MainContentWidget = ToolkitSections->ModeWarningArea->GetParentWidget())
1486     Вызывает MainContentWidget->SetVisibility(EVisibility::Collapsed)
1490   Если (TSharedPtr<SDockTab> PrimaryTabPtr = PrimaryTab.Pin())
1492     Объявляет — const TSharedPtr<SDockingTabStack> PrimaryTabStack = PrimaryTabPtr->GetParentDockTabStack();
1493     Если (PrimaryTabStack)
1495       Объявляет — auto FindParentWidgetByPredicate = [](const TSharedPtr<SWidget>& Widget, TFunctionRef<bool(const TSharedPtr<SWidget>&)> Predicate) -> TSharedPtr<SWidget> { auto FindParentWidgetByPredicateImpl = [](const auto& Self, const TSharedPtr<SWidget>& Widget, TFunctionRef<bool(const TSharedPtr<SWidget>&)> Predicate) -> TSharedPtr<SWidget> { if (!Widget) { return nullptr; } TSharedPtr<SWidget> ParentWidget = Widget->GetParentWidget(); return Predicate(ParentWidget) ? ParentWidget : Self(Self, ParentWidget, Predicate); }; return FindParentWidgetByPredicateImpl(FindParentWidgetByPredicateImpl, Widget, Predicate); };
1510       Объявляет — auto DockingTabStackPredicate = [](const TSharedPtr<SWidget>& Widget) -> bool { const FName DockingTabStackType("SDockingTabStack"); const FName WidgetType = Widget ? Widget->GetType() : NAME_None; return WidgetType == DockingTabStackType; };
1517       Если (TSharedPtr<SWidget> ParentTabStack = FindParentWidgetByPredicate(PrimaryTabPtr, DockingTabStackPredicate))
1519         Объявляет — TSharedPtr<SWidget> LastSplitterChild = ParentTabStack;
1520         Объявляет — auto HorizontalSplitterTabStackPredicate = [&LastSplitterChild](const TSharedPtr<SWidget>& Widget) -> bool { const FName SplitterType("SSplitter"); const FName WidgetType = Widget ? Widget->GetType() : NAME_None; if (WidgetType == SplitterType) { TSharedPtr<SSplitter> Splitter = StaticCastSharedPtr<SSplitter>(Widget); return Splitter->GetOrientation() == Orient_Horizontal; } LastSplitterChild = Widget; return false; };
1533         Если (TSharedPtr<SWidget> LevelViewportSplitterWidget = FindParentWidgetByPredicate(ParentTabStack, HorizontalSplitterTabStackPredicate))
1535           Объявляет — TSharedPtr<SSplitter> Splitter = StaticCastSharedPtr<SSplitter>(LevelViewportSplitterWidget);
1537           Объявляет — FChildren* SplitterChildren = Splitter->GetChildren();
1538           Цикл — for (int Id = 0; Id < SplitterChildren->Num(); ++Id)
1540             Если (LastSplitterChild == SplitterChildren->GetChildAt(Id))
1542               Если (Splitter->IsValidSlotIndex(Id))
1544                 Вызывает Splitter->SlotAt(Id).SetSizingRule(SSplitter::SizeToContent)
1545                 Вызывает Splitter->SlotAt(Id).SetResizable(false)
1546                 Записывает в LevelViewportSplitterSlot значение Id
1550           Записывает в LevelViewportSplitter значение Splitter
```

<a id="sym-267839"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1496 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72602(const TSharedPtr<SWidget>& Widget, TFunctionRef<bool(const TSharedPtr<SWidget>&)> Predicate)
```

Лямбда AST · строки 1496–1508

```
1495 Захват лямбды — []
1497 Объявляет — auto FindParentWidgetByPredicateImpl = [](const auto& Self, const TSharedPtr<SWidget>& Widget, TFunctionRef<bool(const TSharedPtr<SWidget>&)> Predicate) -> TSharedPtr<SWidget> { if (!Widget) { return nullptr; } TSharedPtr<SWidget> ParentWidget = Widget->GetParentWidget(); return Predicate(ParentWidget) ? ParentWidget : Self(Self, ParentWidget, Predicate); };
1507 Возвращает FindParentWidgetByPredicateImpl(FindParentWidgetByPredicateImpl, Widget, Predicate)
```

<a id="sym-267840"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72602::__anon007a76e72702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1498 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72602::__anon007a76e72702(const auto& Self, const TSharedPtr<SWidget>& Widget, TFunctionRef<bool(const TSharedPtr<SWidget>&)> Predicate)
```

Лямбда AST · строки 1498–1506

```
1497 Захват лямбды — []
1499 Если (!Widget)
1501   Возвращает nullptr
1504 Объявляет — TSharedPtr<SWidget> ParentWidget = Widget->GetParentWidget();
1505 Возвращает Predicate(ParentWidget) ? ParentWidget : Self(Self, ParentWidget, Predicate)
```

<a id="sym-267841"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1511 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72802(const TSharedPtr<SWidget>& Widget)
```

Лямбда AST · строки 1511–1515

```
1510 Захват лямбды — []
1512 Объявляет — const FName DockingTabStackType("SDockingTabStack");
1513 Объявляет — const FName WidgetType = Widget ? Widget->GetType() : NAME_None;
1514 Возвращает WidgetType == DockingTabStackType
```

<a id="sym-267842"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1521 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI::__anon007a76e72902(const TSharedPtr<SWidget>& Widget)
```

Лямбда AST · строки 1521–1531

```
1520 Захват лямбды — [&LastSplitterChild]
1522 Объявляет — const FName SplitterType("SSplitter");
1523 Объявляет — const FName WidgetType = Widget ? Widget->GetType() : NAME_None;
1524 Если (WidgetType == SplitterType)
1526   Объявляет — TSharedPtr<SSplitter> Splitter = StaticCastSharedPtr<SSplitter>(Widget);
1527   Возвращает Splitter->GetOrientation() == Orient_Horizontal
1529 Записывает в LastSplitterChild значение Widget
1530 Возвращает false
```

<a id="sym-267843"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ShutdownUI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1558 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ShutdownUI()
```

AST · строки 1558–1577

```
1567 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1568 Если (UISettings->bExitModeAcceptsToolResult)
1570   Если (UInteractiveToolManager* ToolManager = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode); ToolManager && ToolManager->HasActiveTool(EToolSide::Left))
1573     Объявляет — const EToolShutdownType ShutdownType = UE::GetIsEditorLoadingPackage() ? EToolShutdownType::Cancel : EToolShutdownType::Accept;
1574     Вызывает ToolManager->DeactivateTool(EToolSide::Left, ShutdownType)
```

<a id="sym-267844"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::BindGizmoNumericalUI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1579 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::BindGizmoNumericalUI()
```

AST · строки 1579–1585

```
1581 Если (ensure(GizmoNumericalUIOverlayWidget.IsValid()))
1583   Вызывает ensure(GizmoNumericalUIOverlayWidget->BindToGizmoContextObject(GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)))
```

<a id="sym-267845"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetMeshSelectionManager

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1588 · function

```
UGeometrySelectionManager * UE::MeshTerrain::FMeshTerrainModeToolkit::GetMeshSelectionManager()
```

AST · строки 1588–1595

```
1590 Если (CachedSelectionManager == nullptr)
1592   Записывает в CachedSelectionManager значение Cast<UMeshTerrainMode>(GetScriptableEditorMode())->GetSelectionManager()
1594 Возвращает CachedSelectionManager
```

<a id="sym-267846"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolPaletteChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1598 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

AST · строки 1598–1600

```
1599 Пустое тело функции.
```

<a id="sym-267847"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ExperimentalToolsEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1603 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::ExperimentalToolsEnabled() const
```

AST · строки 1603–1606

```
1605 Возвращает CVarEnableExperimentalTools.GetValueOnGameThread() == 1
```

<a id="sym-267848"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ShowRealtimeAndModeWarnings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1609 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ShowRealtimeAndModeWarnings(bool bShowRealtimeWarning)
```

AST · строки 1609–1640

```
1611 Объявляет — FText WarningText{};
1612 Если (GEditor->bIsSimulatingInEditor)
1614   Записывает в WarningText значение LOCTEXT("ModelingModeToolkitSimulatingWarning", "Cannot use Modeling Tools while simulating.")
1616 Иначе
1616   Если (GEditor->PlayWorld != NULL)
1618     Записывает в WarningText значение LOCTEXT("ModelingModeToolkitPIEWarning", "Cannot use Modeling Tools in PIE.")
1620   Иначе
1620     Если (bShowRealtimeWarning)
1622       Записывает в WarningText значение LOCTEXT("ModelingModeToolkitRealtimeWarning", "Realtime Mode is required for Modeling Tools to work correctly. Please enable Realtime Mode in the Viewport Options or with the Ctrl+r hotkey.")
1624     Иначе
1624       Если (UEdMode* EdMode = GetScriptableEditorMode().Get())
1626         Если (UWorld* World = EdMode->GetWorld())
1628           Если (!World->GetWorldPartition())
1630             Записывает в WarningText значение LOCTEXT("MeshTerrainModeWorldPartitionWarning", "Mesh Terrain Mode tools require World Partition to be enabled.")
1634 Если (!WarningText.IdenticalTo(ActiveWarning))
1636   Записывает в ActiveWarning значение WarningText
1637   Вызывает ModeWarningArea->SetVisibility(ActiveWarning.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
1638   Вызывает ModeWarningArea->SetText(ActiveWarning)
```

<a id="sym-267849"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolStarted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1642 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 1642–1727

```
1645 Если (UInteractiveToolManager* EdModeToolManager = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode); !EdModeToolManager || EdModeToolManager != Manager || EdModeToolManager->GetActiveTool(EToolSide::Left) != Tool)
1648   Завершает вызов без значения
1651 Записывает в bInActiveTool значение true
1653 Вызывает UpdateActiveToolProperties()
1655 Вызывает Tool->OnPropertySetsModified.AddSP(this, &FMeshTerrainModeToolkit::UpdateActiveToolProperties)
1656 Вызывает Tool->OnPropertyModifiedDirectlyByTool.AddSP(this, &FMeshTerrainModeToolkit::InvalidateCachedDetailPanelState)
1658 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Collapsed)
1659 Записывает в ActiveToolName значение Tool->GetToolInfo().ToolDisplayName
1661 Если (HasToolkitBuilder())
1663   Вызывает ToolkitBuilder->SetActiveToolDisplayName(ActiveToolName)
1664   Если (const UMeshTerrainModeCustomizationSettings* Settings = GetDefault<UMeshTerrainModeCustomizationSettings>())
1666     Если (Settings->bAlwaysShowToolButtons == false)
1668       Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Collapsed)
1674 Объявляет — FString ActiveToolIdentifier = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveToolName(EToolSide::Left);
1675 Вызывает ActiveToolIdentifier.InsertAt(0, ".")
1676 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FMeshTerrainModeManagerCommands::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifier));
1677 Записывает в ActiveToolIcon значение FMeshTerrainModeStyle::Get()->GetOptionalBrush(ActiveToolIconName)
1679 Если (ActiveSubmode)
1681   Вызывает ActiveSubmode->OnToolStarted(Tool)
1685 Если (!SectionedDetailsView.IsValid() && !bShowQuickSettingsOverlayWidget)
1687   Вызывает GetToolkitHost()->AddViewportOverlayWidget(ToolShutdownViewportOverlayWidget.ToSharedRef())
1690 Вызывает RebuildSectionedDetailsOverlayWidget()
1691 Вызывает RebuildQuickSettingsWidget(Tool)
1693 Если (GizmoNumericalUIOverlayWidget.IsValid() && bShowNumericalUIOverlayWidget)
1695   Вызывает GetToolkitHost()->AddViewportOverlayWidget(GizmoNumericalUIOverlayWidget.ToSharedRef())
1698 Если (DetailsOverlayWidget.IsValid() && !SectionedDetailsView.IsValid())
1700   Если (bShowDetailsOverlayWidget || QuickSettingsWidget->ShowingDetailsView())
1702     Вызывает UpdateDetailsOverlayWidget()
1703     Вызывает GetToolkitHost()->AddViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
1709 Если (GIsEditor)
1711   Перебор — for (FLevelEditorViewportClient* Viewport : GEditor->GetLevelViewportClients())
1713     Вызывает Viewport->Invalidate()
1716 Вызывает RebuildPresetListForTool(false)
1718 Записывает в GetActiveToolPropertiesImpl значение [this, Tool]() { if (bInActiveTool && Tool) { return Tool->GetToolProperties(true); } return TArray<UObject*>(); }
```

<a id="sym-267850"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolStarted::__anon007a76e72a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1719 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolStarted::__anon007a76e72a02()
```

Лямбда AST · строки 1719–1726

```
1718 Захват лямбды — [this, Tool]
1720 Если (bInActiveTool && Tool)
1722   Возвращает Tool->GetToolProperties(true)
1725 Возвращает TArray<UObject*>()
```

<a id="sym-267851"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolEnded

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1729 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 1729–1791

```
1732 Если (UInteractiveToolManager* EdModeToolManager = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode); !EdModeToolManager || EdModeToolManager != Manager || EdModeToolManager->GetActiveTool(EToolSide::Left) != nullptr)
1735   Завершает вызов без значения
1738 Записывает в bInActiveTool значение false
1740 Если (IsHosted())
1742   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ToolShutdownViewportOverlayWidget.ToSharedRef())
1744   Если (GizmoNumericalUIOverlayWidget.IsValid())
1746     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(GizmoNumericalUIOverlayWidget.ToSharedRef())
1749   Если (DetailsOverlayWidget.IsValid())
1751     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
1754   Если (QuickSettingsOverlayWidget.IsValid())
1756     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(QuickSettingsOverlayWidget.ToSharedRef())
1760 Вызывает ModeDetailsView->SetObject(nullptr)
1761 Если (SectionedDetailsView)
1763   Вызывает SectionedDetailsView->SetObject(nullptr)
1765 Записывает в ActiveToolName значение FText::GetEmpty()
1766 Если (HasToolkitBuilder())
1768   Вызывает ToolkitBuilder->SetActiveToolDisplayName(FText::GetEmpty())
1769   Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
1772 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Visible)
1773 Вызывает ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
1774 Вызывает ClearNotification()
1775 Вызывает ClearWarning()
1776 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
1777 Если ( CurTool )
1779   Вызывает CurTool->OnPropertySetsModified.RemoveAll(this)
1780   Вызывает CurTool->OnPropertyModifiedDirectlyByTool.RemoveAll(this)
1783 Вызывает ClearPresetComboList()
1785 Если (ActiveSubmode)
1787   Вызывает ActiveSubmode->OnToolEnded(Tool)
1790 Вызывает GetActiveToolPropertiesImpl.Reset()
```

<a id="sym-267852"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnActiveViewportChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1793 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnActiveViewportChanged(TSharedPtr<IAssetViewport> OldViewport,TSharedPtr<IAssetViewport> NewViewport)
```

AST · строки 1793–1879

```
1795 Если (bInActiveTool)
1798   Если (OldViewport)
1800     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ToolShutdownViewportOverlayWidget.ToSharedRef(), OldViewport)
1802     Если (GizmoNumericalUIOverlayWidget.IsValid())
1804       Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(GizmoNumericalUIOverlayWidget.ToSharedRef(), OldViewport)
1807     Если (DetailsOverlayWidget.IsValid())
1809       Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef(), OldViewport)
1812     Если (QuickSettingsOverlayWidget.IsValid())
1814       Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(QuickSettingsOverlayWidget.ToSharedRef(), OldViewport)
1815       Если (QuickSettingsWidget->ShowingDetailsView())
1817         Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef(), OldViewport)
1823   Если (!SectionedDetailsView.IsValid() && !bShowQuickSettingsOverlayWidget)
1825     Вызывает GetToolkitHost()->AddViewportOverlayWidget(ToolShutdownViewportOverlayWidget.ToSharedRef(), NewViewport)
1828   Если (GizmoNumericalUIOverlayWidget.IsValid() && bShowNumericalUIOverlayWidget)
1830     Вызывает GetToolkitHost()->AddViewportOverlayWidget(GizmoNumericalUIOverlayWidget.ToSharedRef(), NewViewport)
1833   Если (DetailsOverlayWidget.IsValid() && bShowDetailsOverlayWidget)
1835     Вызывает UpdateDetailsOverlayWidget()
1836     Вызывает GetToolkitHost()->AddViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef(), NewViewport)
1839   Если (QuickSettingsOverlayWidget.IsValid() && bShowQuickSettingsOverlayWidget)
1841     Вызывает GetToolkitHost()->AddViewportOverlayWidget(QuickSettingsOverlayWidget.ToSharedRef(), NewViewport)
1842     Если (QuickSettingsWidget->ShowingDetailsView())
1844       Вызывает UpdateDetailsOverlayWidget()
1845       Вызывает GetToolkitHost()->AddViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef(), NewViewport)
1850 Если (OldViewport)
1852   Если (SubmodeToolPanelOverlay.IsValid())
1854     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(SubmodeToolPanelOverlay.ToSharedRef(), OldViewport)
1857   Если (SubmodePaletteOverlay.IsValid())
1859     Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(SubmodePaletteOverlay.ToSharedRef(), OldViewport)
1863 Если (SubmodeToolPanelOverlay.IsValid())
1865   Вызывает GetToolkitHost()->AddViewportOverlayWidget(SubmodeToolPanelOverlay.ToSharedRef(), NewViewport)
1868 Если (SubmodePaletteOverlay.IsValid())
1870   Вызывает GetToolkitHost()->AddViewportOverlayWidget(SubmodePaletteOverlay.ToSharedRef(), NewViewport)
1873 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
1874   Если (StylusInputHandler && NewViewport.IsValid())
1876     Вызывает StylusInputHandler->RegisterWindow(NewViewport->AsWidget())
```

<a id="sym-267853"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateCategoryButtonLabelVisibility

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1881 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateCategoryButtonLabelVisibility(UObject * Obj,FPropertyChangedEvent & ChangeEvent)
```

AST · строки 1881–1886

```
1883 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1884 Вызывает ToolkitBuilder->SetCategoryButtonLabelVisibility(UISettings != nullptr ? UISettings->bShowCategoryButtonLabels : true)
1885 Вызывает ToolkitBuilder->RefreshCategoryToolbarWidget()
```

<a id="sym-267854"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateSelectionColors

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1888 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateSelectionColors(UObject * Obj,FPropertyChangedEvent & ChangeEvent) const
```

AST · строки 1888–1895

```
1890 Если (CachedSelectionManager)
1892   Объявляет — const UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1893   Вызывает CachedSelectionManager->SetSelectionColors(UISettings->UnselectedColor, UISettings->HoverOverSelectedColor, UISettings->HoverOverUnselectedColor, UISettings->GeometrySelectedColor,UISettings->GeometrySoftSelectedColor)
```

<a id="sym-267855"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateOverlayWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1897 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateOverlayWidgets(UObject * Obj,FPropertyChangedEvent & ChangeEvent) const
```

AST · строки 1897–1916

```
1899 Объявляет — auto UpdateSubmodePanels = [this]() { UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); FVector2f SavedWidth = UISettings->SubmodeToolPanelSize; if (SubmodePaletteOverlay.IsValid()) { SubmodePaletteOverlay->SetWidthOverride(SavedWidth.X > 0.f ? SavedWidth.X : TOptional<float>()); } if (SubmodeToolPanelOverlay.IsValid()) { SubmodeToolPanelOverlay->SetWidthOverride(SavedWidth.X > 0.f ? SavedWidth.X : TOptional<float>()); } };
1913 Вызывает UpdateSubmodePanels()
1914 Вызывает UpdateDetailsOverlayWidget()
1915 Вызывает UpdateQuickSettingsOverlayWidget()
```

<a id="sym-267856"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateOverlayWidgets::__anon007a76e72b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1900 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateOverlayWidgets::__anon007a76e72b02()
```

Лямбда AST · строки 1900–1911

```
1899 Захват лямбды — [this]
1901 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
1902 Объявляет — FVector2f SavedWidth = UISettings->SubmodeToolPanelSize;
1903 Если (SubmodePaletteOverlay.IsValid())
1905   Вызывает SubmodePaletteOverlay->SetWidthOverride(SavedWidth.X > 0.f ? SavedWidth.X : TOptional<float>())
1907 Если (SubmodeToolPanelOverlay.IsValid())
1909   Вызывает SubmodeToolPanelOverlay->SetWidthOverride(SavedWidth.X > 0.f ? SavedWidth.X : TOptional<float>())
```

<a id="sym-267857"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetRestrictiveModeAutoGeneratedAssetPathText

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1918 · function

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetRestrictiveModeAutoGeneratedAssetPathText() const
```

AST · строки 1918–1922

```
1920 Объявляет — const UMeshTerrainModeSettings* Settings = GetDefault<UMeshTerrainModeSettings>();
1921 Возвращает FText::FromString(Settings->GetRestrictiveModeAutoGeneratedAssetPath())
```

<a id="sym-267858"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnRestrictiveModeAutoGeneratedAssetPathTextCommitted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1924 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnRestrictiveModeAutoGeneratedAssetPathTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit) const
```

AST · строки 1924–1928

```
1926 Объявляет — UMeshTerrainModeSettings* Settings = GetMutableDefault<UMeshTerrainModeSettings>();
1927 Вызывает Settings->SetRestrictiveModeAutoGeneratedAssetPath(InNewText.ToString())
```

<a id="sym-267859"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::NotifySelectionSystemEnabledStateModified

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1930 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::NotifySelectionSystemEnabledStateModified()
```

AST · строки 1930–1949

```
1932 Если (UMeshTerrainMode* ModelingMode = Cast<UMeshTerrainMode>(GetScriptableEditorMode()))
1934   Вызывает ModelingMode->NotifySelectionSystemEnabledStateModified()
1944 Объявляет — FNotificationInfo Info(LOCTEXT("ChangeSelectionEnabledToast", "You should exit and re-enter Modeling Mode after toggling Mesh Element Selection Support to fully update the UI"));
1946 Записывает в Info.ExpireDuration значение 5.0f
1947 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-267860"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RequestAcceptCancelButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1951 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::RequestAcceptCancelButtonOverride(IToolHostCustomizationAPI::FAcceptCancelButtonOverrideParams & Params)
```

AST · строки 1951–1968

```
1953 Если (!Params.OnAcceptCancelTriggered || !Params.CanAccept || Params.Label.IsEmpty())
1955   Вызывает UE_LOGF(LogGeometry, Warning, "FMeshTerrainModeToolkit::RequestAcceptCancelButtonOverride received request with insufficient parameters.")
1956   Возвращает false
1959 Записывает в AcceptCancelButtonParams значение Params
1960 Вызывает CompleteButtonParams.Reset()
1961 Записывает в bCurrentOverrideButtonsWereClicked значение false
1963 Если (ToolShutdownViewportOverlayWidget)
1965   Вызывает ToolShutdownViewportOverlayWidget->Invalidate(EInvalidateWidgetReason::Layout)
1967 Возвращает true
```

<a id="sym-267861"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RequestCompleteButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1969 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::RequestCompleteButtonOverride(IToolHostCustomizationAPI::FCompleteButtonOverrideParams & Params)
```

AST · строки 1969–1986

```
1971 Если (!Params.OnCompleteTriggered || Params.Label.IsEmpty())
1973   Вызывает UE_LOGF(LogGeometry, Warning, "FMeshTerrainModeToolkit::RequestCompleteButtonOverride received request with insufficient parameters.")
1974   Возвращает false
1977 Записывает в CompleteButtonParams значение Params
1978 Вызывает AcceptCancelButtonParams.Reset()
1979 Записывает в bCurrentOverrideButtonsWereClicked значение false
1981 Если (ToolShutdownViewportOverlayWidget)
1983   Вызывает ToolShutdownViewportOverlayWidget->Invalidate(EInvalidateWidgetReason::Layout)
1985 Возвращает true
```

<a id="sym-267862"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearButtonOverrides

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1987 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearButtonOverrides()
```

AST · строки 1987–1995

```
1989 Вызывает AcceptCancelButtonParams.Reset()
1990 Вызывает CompleteButtonParams.Reset()
1991 Если (ToolShutdownViewportOverlayWidget)
1993   Вызывает ToolShutdownViewportOverlayWidget->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-267863"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleAcceptCancelClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 1998 · function

```
FReply UE::MeshTerrain::FMeshTerrainModeToolkit::HandleAcceptCancelClick(bool bAccept)
```

AST · строки 1998–2020

```
2000 Если (AcceptCancelButtonParams.IsSet())
2002   Записывает в bCurrentOverrideButtonsWereClicked значение true
2003   Если (ensure(AcceptCancelButtonParams->OnAcceptCancelTriggered))
2005     Вызывает AcceptCancelButtonParams->OnAcceptCancelTriggered(bAccept)
2009   Если (bCurrentOverrideButtonsWereClicked)
2011     Вызывает ClearButtonOverrides()
2014 Иначе
2016   Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool( bAccept ? EToolShutdownType::Accept : EToolShutdownType::Cancel)
2019 Возвращает FReply::Handled()
```

<a id="sym-267864"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleCompleteClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2021 · function

```
FReply UE::MeshTerrain::FMeshTerrainModeToolkit::HandleCompleteClick()
```

AST · строки 2021–2043

```
2023 Если (CompleteButtonParams.IsSet())
2025   Записывает в bCurrentOverrideButtonsWereClicked значение true
2026   Если (ensure(CompleteButtonParams->OnCompleteTriggered))
2028     Вызывает CompleteButtonParams->OnCompleteTriggered()
2032   Если (bCurrentOverrideButtonsWereClicked)
2034     Вызывает ClearButtonOverrides()
2037 Иначе
2039   Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->EndTool(EToolShutdownType::Completed)
2042 Возвращает FReply::Handled()
```

<a id="sym-267865"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::DisconnectStylusStateProviderAPI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2045 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::DisconnectStylusStateProviderAPI()
```

AST · строки 2045–2054

```
2047 Ветка препроцессора — #if ENABLE_STYLUS_SUPPORT
2048   Если (StylusInputHandler)
2051     Записывает в StylusInputHandler значение MakeUnique<UE::MeshTerrain::FStylusInputHandler>()
```

<a id="sym-267866"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetStylusStateProviderAPI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2056 · function

```
IToolStylusStateProviderAPI * UE::MeshTerrain::FMeshTerrainModeToolkit::GetStylusStateProviderAPI() const
```

Возвращает результат StylusInputHandler.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2056–2059

```
2058 Возвращает StylusInputHandler.Get()
```

<a id="sym-267867"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2061 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::HandleClick(FClickContext & InOutContext)
```

AST · строки 2061–2162

```
2063 Объявляет — using namespace UE::MeshTerrain;
2065 Если (ActiveSubmode)
2068   Если (ActiveSubmode->HandleClick(InOutContext))
2070     Возвращает true
2074   Если (UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left))
2078     Объявляет — TMap<int, TArray<FPropertyWidget>> PriorityToWidgets;
2081     Объявляет — auto DefaultHandleQuickEditProps = [this](FProperty* Property, UObject* PropertySet, TArray<FPropertyWidget>& Widgets) { // collect widgets for float props (represented by slider/SSpinBox) if (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property)) { AddSliderWidget(FloatProperty, PropertySet, Widgets, EQuickPropertyDisplay::WidgetOnly); } // collect widgets for bool props (represented by checkbox) else if (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property)) { AddBoolWidget(BoolProperty, PropertySet, Widgets, QuickEditCustomizations->GetBoolCustomizations(), EQuickPropertyDisplay::WidgetOnly, EBoolPropertyDisplay::CheckBox); } // collect widgets for enum props (represented by drop down menu) else if (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property)) { AddEnumWidget(EnumProperty, PropertySet, Widgets, EQuickPropertyDisplay::WidgetOnly); } // collect widgets for all other prop types using their ISinglePropertyView representations else { FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor")); FSinglePropertyParams SinglePropertyParams; SinglePropertyParams.bHideResetToDefault = true; SinglePropertyParams.NamePlacement = EPropertyNamePlacement::Hidden; const TSharedRef<ISinglePropertyView> SinglePropertyView = PropertyEditor.CreateSingleProperty(PropertySet, Property->GetFName(), SinglePropertyParams).ToSharedRef(); Widgets.Add(FPropertyWidget(Property->GetDisplayNameText(), SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) [ SinglePropertyView ])); } };
2121     Объявляет — const TArray<UObject*> PropertySets = GetActiveToolProperties();
2124     Перебор — for (UObject* PropertySet : PropertySets)
2126       Если (!PropertySet)
2126         Переходит к следующей итерации — continue;
2128       Цикл — for (TFieldIterator<FProperty> PropertyIterator(PropertySet->GetClass()); PropertyIterator; ++PropertyIterator)
2130         Объявляет — FProperty* Property = *PropertyIterator;
2132         Вызывает CollectTaggedWidgetsRecursive(Property, PropertySet, TEXT("ModelingQuickEdit"), CurTool, PriorityToWidgets, DefaultHandleQuickEditProps, QuickEditCustomizations->GetCustomizations(), EQuickPropertyDisplay::WidgetOnly, QuickEditCustomizations->GetStructTypeCustomizations())
2139     Если (!PriorityToWidgets.IsEmpty())
2142       Вызывает PriorityToWidgets.KeySort(TLess<int>())
2144       Объявляет — TArray<TArray<FPropertyWidget>> SortedWidgetArrays;
2145       Вызывает PriorityToWidgets.GenerateValueArray(SortedWidgetArrays)
2148       Перебор — for (TArray<FPropertyWidget> WidgetArray : SortedWidgetArrays)
2150         Перебор — for (const FPropertyWidget &Widget : WidgetArray)
2152           Вызывает InOutContext.Builder->AddWidget(CreateQuickEditPropertyRow(Widget), FText(), false, true, Widget.PropertyName)
2156       Возвращает true
2161 Возвращает false
```

<a id="sym-267868"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleClick::__anon007a76e72c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2082 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::HandleClick::__anon007a76e72c02(FProperty* Property, UObject* PropertySet, TArray<FPropertyWidget>& Widgets)
```

Лямбда AST · строки 2082–2119

```
2081 Захват лямбды — [this]
2084 Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
2086   Вызывает AddSliderWidget(FloatProperty, PropertySet, Widgets, EQuickPropertyDisplay::WidgetOnly)
2089 Иначе
2089   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
2091     Вызывает AddBoolWidget(BoolProperty, PropertySet, Widgets, QuickEditCustomizations->GetBoolCustomizations(), EQuickPropertyDisplay::WidgetOnly, EBoolPropertyDisplay::CheckBox)
2095   Иначе
2095     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
2097       Вызывает AddEnumWidget(EnumProperty, PropertySet, Widgets, EQuickPropertyDisplay::WidgetOnly)
2100     Иначе
2102       Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
2103       Объявляет — FSinglePropertyParams SinglePropertyParams;
2104       Записывает в SinglePropertyParams.bHideResetToDefault значение true
2105       Записывает в SinglePropertyParams.NamePlacement значение EPropertyNamePlacement::Hidden
2107       Объявляет — const TSharedRef<ISinglePropertyView> SinglePropertyView = PropertyEditor.CreateSingleProperty(PropertySet, Property->GetFName(), SinglePropertyParams).ToSharedRef();
2110       Вызывает Widgets.Add(FPropertyWidget(Property->GetDisplayNameText(), SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) [ SinglePropertyView ]))
```

<a id="sym-267869"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolProperties

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2164 · function

```
TArray<UObject * > UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolProperties() const
```

AST · строки 2164–2167

```
2166 Возвращает GetActiveToolPropertiesImpl ? GetActiveToolPropertiesImpl() : TArray<UObject*>()
```

<a id="sym-267870"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2169 · function

```
TSharedPtr<UE::MeshTerrain::FModelingQuickPropertyCustomizations> UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsCustomizations() const
```

AST · строки 2169–2176

```
2171 Если (QuickSettingsWidget.IsValid())
2173   Возвращает QuickSettingsWidget->GetCustomizations()
2175 Возвращает nullptr
```

<a id="sym-267871"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickEditCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2178 · function

```
TSharedPtr<UE::MeshTerrain::FModelingQuickPropertyCustomizations> UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickEditCustomizations() const
```

AST · строки 2178–2181

```
2180 Возвращает QuickEditCustomizations
```

<a id="sym-267872"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2183 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons()
```

AST · строки 2183–2309

```
2186 Объявляет — TFunction<FText()> GetAcceptButtonTooltip = [this]() { return AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideAcceptButtonTooltip.IsSet() ? AcceptCancelButtonParams->OverrideAcceptButtonTooltip.GetValue() : LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]"); };
2192 Объявляет — TFunction<bool()> GetAcceptButtonEnabled = [this]() { return AcceptCancelButtonParams.IsSet() ? AcceptCancelButtonParams->CanAccept() : GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanAcceptActiveTool(); };
2198 Объявляет — TFunction<FText()> GetCancelButtonTooltip = [this]() { if (AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideCancelButtonTooltip.IsSet()) { return AcceptCancelButtonParams->OverrideCancelButtonTooltip.GetValue(); } return GetDefault<UMeshTerrainModeCustomizationSettings>()->bEscapeAcceptsToolResult ? LOCTEXT("OverlayCancelTooltip_NoEsc", "Cancel the active Tool") : LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]"); };
2208 Объявляет — TFunction<bool()> GetCancelButtonEnabled = [this]() { return AcceptCancelButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCancelActiveTool(); };
2214 Объявляет — TFunction<EVisibility()> GetAcceptCancelButtonVisibility = [this]() { if (AcceptCancelButtonParams.IsSet() || (!CompleteButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept())) { return EVisibility::Visible; } return EVisibility::Collapsed; };
2226 Объявляет — TFunction<FText()> GetCompleteButtonTooltip = [this]() { return CompleteButtonParams.IsSet() && CompleteButtonParams->OverrideCompleteButtonTooltip.IsSet() ? CompleteButtonParams->OverrideCompleteButtonTooltip.GetValue() : LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]"); };
2232 Объявляет — TFunction<bool()> GetCompleteButtonEnabled = [this]() { return CompleteButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool(); };
2237 Объявляет — TFunction<EVisibility()> GetCompleteButtonVisibility = [this]() { if (CompleteButtonParams.IsSet() || (!AcceptCancelButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool())) { return EVisibility::Visible; } return EVisibility::Collapsed; };
2248 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ // accept button SNew(SButton) .ToolTipText_Lambda([GetAcceptButtonTooltip](){ return GetAcceptButtonTooltip(); }) .OnClicked_Raw(this, &FMeshTerrainModeToolkit::HandleAcceptCancelClick, true) .IsEnabled_Lambda([GetAcceptButtonEnabled](){ return GetAcceptButtonEnabled(); }) .Visibility_Lambda([GetAcceptCancelButtonVisibility](){return GetAcceptCancelButtonVisibility(); }) .ButtonStyle(&FMeshTerrainModeStyle::Get()->GetWidgetStyle<FButtonStyle>("MeshTerrainMode.DetailsViewToolShutdown")) [ SNew(SImage) .Image_Lambda([GetAcceptButtonEnabled]() { return GetAcceptButtonEnabled() ? FMeshTerrainModeStyle::Get()->GetBrush("ToolShutdown.Accept") : FMeshTerrainModeStyle::Get()->GetBrush("ToolShutdown.AcceptDisabled"); }) .DesiredSizeOverride(FVector2D(20, 20)) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(8.f, 0.f, 4.f, 0.f) [ // cancel button SNew(SButton) .ToolTipText_Lambda([GetCancelButtonTooltip](){return GetCancelButtonTooltip(); }) .HAlign(HAlign_Center) .OnClicked_Raw(this, &FMeshTerrainModeToolkit::HandleAcceptCancelClick, false) .IsEnabled_Lambda([GetCancelButtonEnabled]() { return GetCancelButtonEnabled(); }) .Visibility_Lambda([GetAcceptCancelButtonVisibility](){ return GetAcceptCancelButtonVisibility(); }) .ContentPadding(FMargin(2.f)) .ButtonStyle(&FMeshTerrainModeStyle::Get()->GetWidgetStyle<FButtonStyle>("MeshTerrainMode.DetailsViewToolShutdown")) [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("ToolShutdown.Cancel")) .DesiredSizeOverride(FVector2D(20, 20)) ] ] // Complete +SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(8.f, 0.f, 4.f, 0.f) [ SNew(SButton) .ToolTipText_Lambda([GetCompleteButtonTooltip](){ return GetCompleteButtonTooltip(); }) .OnClicked_Raw(this, &FMeshTerrainModeToolkit::HandleCompleteClick) .IsEnabled_Lambda([GetCompleteButtonEnabled]() { return GetCompleteButtonEnabled(); }) .Visibility_Lambda([GetCompleteButtonVisibility](){ return GetCompleteButtonVisibility(); }) .ButtonStyle(&FMeshTerrainModeStyle::Get()->GetWidgetStyle<FButtonStyle>("MeshTerrainMode.DetailsViewToolShutdown")) [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainModeManagerCommands.AcceptActiveTool")) .DesiredSizeOverride(FVector2D(20, 20)) ] ] ]
```

<a id="sym-267873"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e72d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2187 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e72d02()
```

Лямбда AST · строки 2187–2191

```
2186 Захват лямбды — [this]
2188 Возвращает AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideAcceptButtonTooltip.IsSet() ? AcceptCancelButtonParams->OverrideAcceptButtonTooltip.GetValue() : LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")
```

<a id="sym-267874"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e72e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2193 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e72e02()
```

Лямбда AST · строки 2193–2196

```
2192 Захват лямбды — [this]
2194 Возвращает AcceptCancelButtonParams.IsSet() ? AcceptCancelButtonParams->CanAccept() : GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanAcceptActiveTool()
```

<a id="sym-267875"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e72f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2199 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e72f02()
```

Лямбда AST · строки 2199–2207

```
2198 Захват лямбды — [this]
2200 Если (AcceptCancelButtonParams.IsSet() && AcceptCancelButtonParams->OverrideCancelButtonTooltip.IsSet())
2202   Возвращает AcceptCancelButtonParams->OverrideCancelButtonTooltip.GetValue()
2204 Возвращает GetDefault<UMeshTerrainModeCustomizationSettings>()->bEscapeAcceptsToolResult ? LOCTEXT("OverlayCancelTooltip_NoEsc", "Cancel the active Tool") : LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")
```

<a id="sym-267876"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2209 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73002()
```

Лямбда AST · строки 2209–2212

```
2208 Захват лямбды — [this]
2210 Возвращает AcceptCancelButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCancelActiveTool()
```

<a id="sym-267877"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2215 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73102()
```

Лямбда AST · строки 2215–2223

```
2214 Захват лямбды — [this]
2216 Если (AcceptCancelButtonParams.IsSet() || (!CompleteButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->ActiveToolHasAccept()))
2220   Возвращает EVisibility::Visible
2222 Возвращает EVisibility::Collapsed
```

<a id="sym-267878"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2227 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73202()
```

Лямбда AST · строки 2227–2231

```
2226 Захват лямбды — [this]
2228 Возвращает CompleteButtonParams.IsSet() && CompleteButtonParams->OverrideCompleteButtonTooltip.IsSet() ? CompleteButtonParams->OverrideCompleteButtonTooltip.GetValue() : LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")
```

<a id="sym-267879"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2233 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73302()
```

Лямбда AST · строки 2233–2236

```
2232 Захват лямбды — [this]
2234 Возвращает CompleteButtonParams.IsSet() || GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool()
```

<a id="sym-267880"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2238 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73402()
```

Лямбда AST · строки 2238–2246

```
2237 Захват лямбды — [this]
2239 Если (CompleteButtonParams.IsSet() || (!AcceptCancelButtonParams.IsSet() && GetScriptableEditorMode()->GetInteractiveToolsContext(EToolsContextScope::EdMode)->CanCompleteActiveTool()))
2243   Возвращает EVisibility::Visible
2245 Возвращает EVisibility::Collapsed
```

<a id="sym-267881"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2257 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73502()
```

Лямбда AST · строки 2257–2257

```
2257 Захват лямбды — [GetAcceptButtonTooltip]
2257 Возвращает GetAcceptButtonTooltip()
```

<a id="sym-267882"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2259 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73602()
```

Лямбда AST · строки 2259–2259

```
2259 Захват лямбды — [GetAcceptButtonEnabled]
2259 Возвращает GetAcceptButtonEnabled()
```

<a id="sym-267883"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2260 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73702()
```

Лямбда AST · строки 2260–2260

```
2260 Захват лямбды — [GetAcceptCancelButtonVisibility]
2260 Возвращает GetAcceptCancelButtonVisibility()
```

<a id="sym-267884"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2265 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73802()
```

Лямбда AST · строки 2265–2268

```
2264 Захват лямбды — [GetAcceptButtonEnabled]
2266 Возвращает GetAcceptButtonEnabled() ? FMeshTerrainModeStyle::Get()->GetBrush("ToolShutdown.Accept") : FMeshTerrainModeStyle::Get()->GetBrush("ToolShutdown.AcceptDisabled")
```

<a id="sym-267885"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2278 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73902()
```

Лямбда AST · строки 2278–2278

```
2278 Захват лямбды — [GetCancelButtonTooltip]
2278 Возвращает GetCancelButtonTooltip()
```

<a id="sym-267886"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2281 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73a02()
```

Лямбда AST · строки 2281–2281

```
2281 Захват лямбды — [GetCancelButtonEnabled]
2281 Возвращает GetCancelButtonEnabled()
```

<a id="sym-267887"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2282 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73b02()
```

Лямбда AST · строки 2282–2282

```
2282 Захват лямбды — [GetAcceptCancelButtonVisibility]
2282 Возвращает GetAcceptCancelButtonVisibility()
```

<a id="sym-267888"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2297 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73c02()
```

Лямбда AST · строки 2297–2297

```
2297 Захват лямбды — [GetCompleteButtonTooltip]
2297 Возвращает GetCompleteButtonTooltip()
```

<a id="sym-267889"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2299 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73d02()
```

Лямбда AST · строки 2299–2299

```
2299 Захват лямбды — [GetCompleteButtonEnabled]
2299 Возвращает GetCompleteButtonEnabled()
```

<a id="sym-267890"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.cpp, строка 2300 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons::__anon007a76e73e02()
```

Лямбда AST · строки 2300–2300

```
2300 Захват лямбды — [GetCompleteButtonVisibility]
2300 Возвращает GetCompleteButtonVisibility()
```

<a id="sym-267891"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::FMeshTerrainModeToolkit

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 56 · prototype

```
UE::MeshTerrain::FMeshTerrainModeToolkit::FMeshTerrainModeToolkit()
```

[Разбор связанной реализации](symbols-0268.md#sym-267769)

<a id="sym-267892"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::Init

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 60 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0268.md#sym-267775)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-267893"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RequestModeUITabs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 61 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-0268.md#sym-267779)

<a id="sym-267894"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 62 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0268.md#sym-267838)

<a id="sym-267895"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ShutdownUI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 63 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ShutdownUI()
```

[Разбор связанной реализации](symbols-0268.md#sym-267843)

<a id="sym-267896"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolkitFName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 66 · prototype

```
FName UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267834)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-267897"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetBaseToolkitName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 67 · prototype

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267835)

<a id="sym-267898"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetInlineContent

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 68 · prototype

```
TSharedPtr<class SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267772)

<a id="sym-267899"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeAfterModeSetup

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 71 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeAfterModeSetup()
```

[Разбор связанной реализации](symbols-0268.md#sym-267826)

Комментарий исходника

```
initialize toolkit widgets that need to wait until mode is initialized/entered
```

<a id="sym-267900"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UninitializeOnModeDeactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 72 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UninitializeOnModeDeactivate()
```

[Разбор связанной реализации](symbols-0268.md#sym-267827)

<a id="sym-267901"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::PostNotification

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 75 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0268.md#sym-267830)

Комментарий исходника

```
set/clear notification message area
```

<a id="sym-267902"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearNotification

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 76 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0268.md#sym-267831)

<a id="sym-267903"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::PostWarning

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 79 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0268.md#sym-267832)

Комментарий исходника

```
set/clear warning message area
```

<a id="sym-267904"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearWarning

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 80 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0268.md#sym-267833)

<a id="sym-267905"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteNames

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 83 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267836)

Комментарий исходника

```
Returns the Mode specific tabs in the mode toolbar *
```

<a id="sym-267906"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteDisplayName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 84 · prototype

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267837)

<a id="sym-267907"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolPaletteChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 85 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-0268.md#sym-267846)

<a id="sym-267908"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HasIntegratedToolPalettes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 86 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-267909"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HasExclusiveToolPalettes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 87 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-267910"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolDisplayName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 89 · function

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 89–89

```
89 Возвращает ActiveToolName
```

<a id="sym-267911"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolMessage

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 90 · function

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolMessage() const
```

AST · строки 90–90

```
90 Возвращает ActiveToolMessage
```

<a id="sym-267912"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ShowRealtimeAndModeWarnings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 92 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ShowRealtimeAndModeWarnings(bool bShowRealtimeWarning)
```

[Разбор связанной реализации](symbols-0268.md#sym-267848)

<a id="sym-267913"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolStarted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 94 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0268.md#sym-267849)

<a id="sym-267914"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolEnded

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 95 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0268.md#sym-267851)

<a id="sym-267915"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::CustomizeModeDetailsViewArgs

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 97 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

[Разбор связанной реализации](symbols-0268.md#sym-267771)

<a id="sym-267916"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnActiveViewportChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 99 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnActiveViewportChanged(TSharedPtr<IAssetViewport>,TSharedPtr<IAssetViewport>)
```

[Разбор связанной реализации](symbols-0268.md#sym-267852)

<a id="sym-267917"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RequestAcceptCancelButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 101 · prototype

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::RequestAcceptCancelButtonOverride(IToolHostCustomizationAPI::FAcceptCancelButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0268.md#sym-267860)

<a id="sym-267918"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RequestCompleteButtonOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 102 · prototype

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::RequestCompleteButtonOverride(IToolHostCustomizationAPI::FCompleteButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0268.md#sym-267861)

<a id="sym-267919"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearButtonOverrides

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 103 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearButtonOverrides()
```

[Разбор связанной реализации](symbols-0268.md#sym-267862)

<a id="sym-267920"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetRestrictiveModeAutoGeneratedAssetPathText

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 106 · prototype

```
FText UE::MeshTerrain::FMeshTerrainModeToolkit::GetRestrictiveModeAutoGeneratedAssetPathText() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267857)

Комментарий исходника

```
Read and write Autogen Subfolder quick setting in restrictive mode.
```

<a id="sym-267921"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::OnRestrictiveModeAutoGeneratedAssetPathTextCommitted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 107 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::OnRestrictiveModeAutoGeneratedAssetPathTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267858)

<a id="sym-267922"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::BindGizmoNumericalUI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 111 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::BindGizmoNumericalUI()
```

[Разбор связанной реализации](symbols-0268.md#sym-267844)

Комментарий исходника

```
The mode is expected to call this after setting up the gizmo context object so that any subsequently
created gizmos are bound to the numerical UI.
```

<a id="sym-267923"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetMeshSelectionManager

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 114 · prototype

```
UGeometrySelectionManager * UE::MeshTerrain::FMeshTerrainModeToolkit::GetMeshSelectionManager()
```

[Разбор связанной реализации](symbols-0268.md#sym-267845)

Комментарий исходника

```
get cached UGeometrySelectionManager pointer for the current Mode
```

<a id="sym-267924"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::IsInActiveTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 117 · function

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::IsInActiveTool() const
```

AST · строки 117–117

```
117 Возвращает bInActiveTool
```

<a id="sym-267925"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetGizmoNumericalUIOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 121 · function

```
TSharedPtr<STransformGizmoNumericalUIOverlay> UE::MeshTerrain::FMeshTerrainModeToolkit::GetGizmoNumericalUIOverlayWidget()
```

AST · строки 121–121

```
121 Возвращает GizmoNumericalUIOverlayWidget
```

<a id="sym-267926"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::NotifySelectionSystemEnabledStateModified

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 123 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::NotifySelectionSystemEnabledStateModified()
```

[Разбор связанной реализации](symbols-0268.md#sym-267859)

<a id="sym-267927"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::DisconnectStylusStateProviderAPI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 126 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::DisconnectStylusStateProviderAPI()
```

[Разбор связанной реализации](symbols-0268.md#sym-267865)

Комментарий исходника

```
Tells the stylus API to clean up any active tracked windows / contexts
```

<a id="sym-267928"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetStylusStateProviderAPI

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 128 · prototype

```
IToolStylusStateProviderAPI * UE::MeshTerrain::FMeshTerrainModeToolkit::GetStylusStateProviderAPI() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267866)

<a id="sym-267929"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 130 · prototype

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::HandleClick(FClickContext & InOutContext)
```

[Разбор связанной реализации](symbols-0268.md#sym-267867)

<a id="sym-267930"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 133 · prototype

```
TSharedPtr<UE::MeshTerrain::FModelingQuickPropertyCustomizations> UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsCustomizations() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267870)

Комментарий исходника

```
Gets the Modeling Quick Settings customizations
```

<a id="sym-267931"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickEditCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 136 · prototype

```
TSharedPtr<UE::MeshTerrain::FModelingQuickPropertyCustomizations> UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickEditCustomizations() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267871)

Комментарий исходника

```
Gets the Modeling Quick Edit customizations
```

<a id="sym-267932"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildQuickSettingsWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 139 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildQuickSettingsWidget(UInteractiveTool * Tool=nullptr) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268005)

Комментарий исходника

```
Rebuild the QuickSettings widget to reflect the provided tool. If no tool is provided, uses the currently active tool
```

<a id="sym-267933"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildSectionedDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 142 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildSectionedDetailsOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267991)

Комментарий исходника

```
Rebuild the sectioned DetailsOverlay widget to reflect the provided tool. If none is provided, will use the active tool
```

<a id="sym-267934"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ShowQuickSettingsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 144 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ShowQuickSettingsOverlayWidget(bool bVisible)
```

Выполняет присваивание bShowQuickSettingsOverlayWidget из bVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–144

```
144 Записывает в bShowQuickSettingsOverlayWidget значение bVisible
```

<a id="sym-267935"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ShowDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 145 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ShowDetailsOverlayWidget(bool bVisible)
```

Выполняет присваивание bShowDetailsOverlayWidget из bVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–145

```
145 Записывает в bShowDetailsOverlayWidget значение bVisible
```

<a id="sym-267936"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ShowNumericalUIOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 146 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ShowNumericalUIOverlayWidget(bool bVisible)
```

Выполняет присваивание bShowNumericalUIOverlayWidget из bVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в bShowNumericalUIOverlayWidget значение bVisible
```

<a id="sym-267937"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ExperimentalToolsEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 148 · prototype

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::ExperimentalToolsEnabled() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267847)

<a id="sym-267938"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleAcceptCancelClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 165 · prototype

```
FReply UE::MeshTerrain::FMeshTerrainModeToolkit::HandleAcceptCancelClick(bool bAccept)
```

[Разбор связанной реализации](symbols-0268.md#sym-267863)

<a id="sym-267939"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleCompleteClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 166 · prototype

```
FReply UE::MeshTerrain::FMeshTerrainModeToolkit::HandleCompleteClick()
```

[Разбор связанной реализации](symbols-0268.md#sym-267864)

<a id="sym-267940"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateActiveToolProperties

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 171 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateActiveToolProperties()
```

[Разбор связанной реализации](symbols-0268.md#sym-267828)

<a id="sym-267941"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InvalidateCachedDetailPanelState

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 172 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-0268.md#sym-267829)

<a id="sym-267942"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RegisterPalettes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 175 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RegisterPalettes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267773)

Комментарий исходника

```
A utility function to register the tool palettes with the ToolkitBuilder
```

<a id="sym-267943"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 179 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267780)

<a id="sym-267944"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodeToolPanelOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 183 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodeToolPanelOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267995)

<a id="sym-267945"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 186 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267992)

<a id="sym-267946"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeSubmodes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 189 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeSubmodes()
```

[Разбор связанной реализации](symbols-0268.md#sym-267997)

<a id="sym-267947"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetDefaultSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 190 · prototype

```
TSharedPtr<UE::MeshTerrain::FSubmode> UE::MeshTerrain::FMeshTerrainModeToolkit::GetDefaultSubmode() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267999)

<a id="sym-267948"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ActivateSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 194 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ActivateSubmode(TSharedPtr<UE::MeshTerrain::FSubmode> Submode)
```

[Разбор связанной реализации](symbols-0268.md#sym-268000)

Комментарий исходника

```
activates and deactivates submodes
```

<a id="sym-267949"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::DeactivateSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 195 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::DeactivateSubmode()
```

[Разбор связанной реализации](symbols-0269.md#sym-268001)

<a id="sym-267950"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeQuickSettingsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 198 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeQuickSettingsOverlayWidget()
```

[Разбор связанной реализации](symbols-0269.md#sym-268003)

Комментарий исходника

```
ModelingQuickSettings widget
```

<a id="sym-267951"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 206 · prototype

```
TSharedPtr<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::MakeToolShutdownButtons()
```

[Разбор связанной реализации](symbols-0268.md#sym-267872)

<a id="sym-267952"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlayPosition

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 208 · prototype

```
FToolWidget_DragBoxPosition UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlayPosition() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267978)

<a id="sym-267953"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlaySize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 209 · prototype

```
TOptional<FVector2f> UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlaySize() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267979)

<a id="sym-267954"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsOverlayPosition

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 210 · prototype

```
FToolWidget_DragBoxPosition UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsOverlayPosition() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268002)

<a id="sym-267955"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 212 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeDetailsOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267980)

<a id="sym-267956"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 215 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267981)

Комментарий исходника

```
the two different types of details views that can be built
```

<a id="sym-267957"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 216 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267987)

<a id="sym-267958"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 218 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateDetailsOverlayWidget() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267986)

<a id="sym-267959"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateQuickSettingsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 219 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateQuickSettingsOverlayWidget() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268006)

<a id="sym-267960"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeGizmoNumericalUIOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 223 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeGizmoNumericalUIOverlayWidget()
```

[Разбор связанной реализации](symbols-0268.md#sym-267797)

<a id="sym-267961"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeMenu_ModelingModeConfigSettings

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 231 · prototype

```
TSharedRef<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::MakeMenu_ModelingModeConfigSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-267962"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetPanel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 244 · prototype

```
TSharedPtr<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetPanel()
```

[Разбор связанной реализации](symbols-0268.md#sym-267799)

<a id="sym-267963"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 257 · prototype

```
TSharedRef<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::GetPresetCreateButtonContent()
```

[Разбор связанной реализации](symbols-0268.md#sym-267802)

<a id="sym-267964"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 259 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::CreateNewPresetInCollection(const FString & PresetLabel,FSoftObjectPath CollectionPath,const FString & ToolTip,FSlateIcon Icon)
```

[Разбор связанной реализации](symbols-0268.md#sym-267820)

<a id="sym-267965"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 260 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::LoadPresetFromCollection(const int32 PresetIndex,FSoftObjectPath CollectionPath)
```

[Разбор связанной реализации](symbols-0268.md#sym-267817)

<a id="sym-267966"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 261 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdatePresetInCollection(const FToolPresetOption & PresetToEditIn,bool bUpdateStoredPresetValues)
```

[Разбор связанной реализации](symbols-0268.md#sym-267823)

<a id="sym-267967"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetCurrentPresetPath

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 263 · function

```
FString UE::MeshTerrain::FMeshTerrainModeToolkit::GetCurrentPresetPath() const
```

Возвращает результат CurrentPresetPath.GetAssetPathString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает CurrentPresetPath.GetAssetPathString()
```

<a id="sym-267968"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandlePresetAssetChanged

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 264 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::HandlePresetAssetChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0268.md#sym-267815)

<a id="sym-267969"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::HandleFilterPresetAsset

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 265 · prototype

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::HandleFilterPresetAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0268.md#sym-267816)

<a id="sym-267970"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildPresetListForTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 267 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildPresetListForTool(bool bSettingsOpened)
```

[Разбор связанной реализации](symbols-0268.md#sym-267813)

<a id="sym-267971"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetComboWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 268 · prototype

```
TSharedRef<SWidget> UE::MeshTerrain::FMeshTerrainModeToolkit::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0268.md#sym-267798)

<a id="sym-267972"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::IsPresetEnabled

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 269 · prototype

```
bool UE::MeshTerrain::FMeshTerrainModeToolkit::IsPresetEnabled() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267801)

<a id="sym-267973"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ClearPresetComboList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 270 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ClearPresetComboList()
```

[Разбор связанной реализации](symbols-0268.md#sym-267812)

<a id="sym-267974"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateCategoryButtonLabelVisibility

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 275 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateCategoryButtonLabelVisibility(UObject * Obj,FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-0268.md#sym-267853)

Комментарий исходника

```
Updates the category button labels' visibility based off of the current editor preference for it
```

<a id="sym-267975"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateSelectionColors

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 280 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateSelectionColors(UObject * Obj,FPropertyChangedEvent & ChangeEvent) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267854)

Комментарий исходника

```
Updates the mesh element selection colors based off of the current editor preference for it
```

<a id="sym-267976"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateOverlayWidgets

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 282 · prototype

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateOverlayWidgets(UObject * Obj,FPropertyChangedEvent & ChangeEvent) const
```

[Разбор связанной реализации](symbols-0268.md#sym-267855)

<a id="sym-267977"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolProperties

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit.h, строка 294 · prototype

```
TArray<UObject * > UE::MeshTerrain::FMeshTerrainModeToolkit::GetActiveToolProperties() const
```

[Разбор связанной реализации](symbols-0268.md#sym-267869)

Комментарий исходника

```
This is sort of temporary, I imagine there is a better way.
```

<a id="sym-267978"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlayPosition

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 28 · function

```
FToolWidget_DragBoxPosition UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlayPosition() const
```

AST · строки 28–75

```
30 Объявляет — TSharedPtr<UE::ToolWidgets::SDraggableBoxOverlay> OverlayWidget;
31 Объявляет — TSharedPtr<SWidget> PaletteWidget;
32 Если (SubmodeToolPanel.IsValid())
34   Записывает в OverlayWidget значение SubmodeToolPanelOverlay
35   Записывает в PaletteWidget значение SubmodeToolPanel
37 Иначе
37   Если (SubmodePalette.IsValid())
39     Записывает в OverlayWidget значение SubmodePaletteOverlay
40     Записывает в PaletteWidget значение SubmodePalette
43 Объявляет — FVector2f AlignmentOffset(0.f, 0.f);
44 Если (OverlayWidget.IsValid())
46   Записывает в AlignmentOffset значение OverlayWidget->GetBoxAlignmentOffset()
48   Объявляет — float SubmodePaletteWidth = 0.f;
49   Объявляет — TOptional<float> OverlayWidthOverride = OverlayWidget->GetWidthOverride();
50   Объявляет — TOptional<float> OverlayMaxWidth = OverlayWidget->GetMaximumBoxWidth();
51   Если (OverlayWidthOverride.IsSet())
53     Записывает в SubmodePaletteWidth значение OverlayWidthOverride.GetValue()
55   Иначе
55     Если (OverlayMaxWidth.IsSet())
57       Записывает в SubmodePaletteWidth значение OverlayMaxWidth.GetValue()
59     Иначе
62       Записывает в SubmodePaletteWidth значение PaletteWidget->GetPaintSpaceGeometry().GetLocalSize().X
64   Обновляет SubmodePaletteWidth операцией += с (2 * SubmodePalettePadding)
65   Обновляет AlignmentOffset.X операцией += с SubmodePaletteWidth
68 Объявляет — FToolWidget_DragBoxPosition OverlayPosition{ AlignmentOffset, HAlign_Left, VAlign_Top };
69 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
70 Если (UISettings->DetailsOverlayPosition != FToolWidget_DragBoxPosition())
72   Записывает в OverlayPosition значение UISettings->DetailsOverlayPosition
74 Возвращает OverlayPosition
```

<a id="sym-267979"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlaySize

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 77 · function

```
TOptional<FVector2f> UE::MeshTerrain::FMeshTerrainModeToolkit::GetDetailsOverlaySize() const
```

AST · строки 77–86

```
79 Объявляет — TOptional<FVector2f> OverlaySize;
80 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
81 Если (UISettings->DetailsOverlaySize != FVector2f::ZeroVector)
83   Записывает в OverlaySize значение UISettings->DetailsOverlaySize
85 Возвращает OverlaySize
```

<a id="sym-267980"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 88 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeDetailsOverlayWidget()
```

AST · строки 88–98

```
90 Если (SectionedDetailsView)
92   Вызывает MakeSectionedDetailsOverlayWidget()
94 Иначе
96   Вызывает MakeFullDetailsOverlayWidget()
```

<a id="sym-267981"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 100 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget()
```

AST · строки 100–199

```
102 Объявляет — FToolWidget_DragBoxPosition OverlayPosition = GetDetailsOverlayPosition();
103 Объявляет — const FSlateBrush* OverlayBrush = FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.OpaqueOverlayBrushNoOutline");
104 Объявляет — const FSlateBrush* OverlayBackgroundBrush = FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.TransparentBackgroundBrush");
105 Объявляет — static const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 12);
107 Операция — SAssignNew(DetailsOverlayWidget, UE::ToolWidgets::SDraggableBoxOverlay) .HAlign(OverlayPosition.HAlign) .VAlign(OverlayPosition.VAlign) .InitialAlignmentOffset(OverlayPosition.RelativeOffset) .OnUserDraggedToNewPosition_Lambda([this]() { UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); UISettings->DetailsOverlayPosition = DetailsOverlayWidget->GetDragBoxPosition(); UISettings->SaveConfig(); }) .Visibility(EVisibility::SelfHitTestInvisible) .Resizable(ToolWidgets::EResizeEdges::Right | ToolWidgets::EResizeEdges::Bottom) .ResizeHandleThickness(6.f) .MinimumBoxWidth(300.f) .MinimumBoxHeight(400.f) .OnUserResized_Lambda([this]() { UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); UISettings->DetailsOverlaySize.X = DetailsOverlayWidget->GetWidthOverride().Get(0.f); UISettings->DetailsOverlaySize.Y = DetailsOverlayWidget->GetHeightOverride().Get(0.f); UISettings->SaveConfig(); }) .Content() [ SNew(SBorder) .BorderImage(OverlayBrush) .Padding(2.f, 4.f, 2.f, 2.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBox) .WidthOverride(300.f) .MaxDesiredHeight(400.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.f, 0.f, 4.f) .VAlign(VAlign_Bottom) [ SNew(SImage) .Image_Lambda([this]() { return ActiveToolIcon; }) .DesiredSizeOverride(FVector2D(16.f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ SNew(STextBlock) .Font(TitleFont) .Text_Lambda([this]() { return ActiveToolName; }) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ConsumeMouseWheel(EConsumeMouseWheel::Always) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 0.f, 0.f, 0.f) [ ToolWarningArea.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ ModeDetailsView.ToSharedRef() ] ] ] ] ] ]
```

<a id="sym-267982"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 112 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0102()
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [this]
113 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
114 Записывает в UISettings->DetailsOverlayPosition значение DetailsOverlayWidget->GetDragBoxPosition()
115 Вызывает UISettings->SaveConfig()
```

<a id="sym-267983"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 123 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0202()
```

Лямбда AST · строки 123–128

```
122 Захват лямбды — [this]
124 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
125 Записывает в UISettings->DetailsOverlaySize.X значение DetailsOverlayWidget->GetWidthOverride().Get(0.f)
126 Записывает в UISettings->DetailsOverlaySize.Y значение DetailsOverlayWidget->GetHeightOverride().Get(0.f)
127 Вызывает UISettings->SaveConfig()
```

<a id="sym-267984"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 154 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0302()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this]
155 Возвращает ActiveToolIcon
```

<a id="sym-267985"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 169 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeFullDetailsOverlayWidget::__anon4c7089ec0402()
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [this]
170 Возвращает ActiveToolName
```

<a id="sym-267986"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 201 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateDetailsOverlayWidget() const
```

AST · строки 201–220

```
203 Если (DetailsOverlayWidget.IsValid())
205   Объявляет — const FToolWidget_DragBoxPosition OverlayPosition = GetDetailsOverlayPosition();
206   Вызывает DetailsOverlayWidget->SetDragBoxPosition(OverlayPosition)
208   Объявляет — const TOptional<FVector2f> OverlaySize = GetDetailsOverlaySize();
209   Если (OverlaySize.IsSet())
211     Вызывает DetailsOverlayWidget->SetWidthOverride(OverlaySize->X)
212     Вызывает DetailsOverlayWidget->SetHeightOverride(OverlaySize->Y)
214   Иначе
216     Вызывает DetailsOverlayWidget->SetWidthOverride(TOptional<float>())
217     Вызывает DetailsOverlayWidget->SetHeightOverride(TOptional<float>())
```

<a id="sym-267987"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 222 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget()
```

AST · строки 222–301

```
224 Объявляет — FToolWidget_DragBoxPosition OverlayPosition = GetDetailsOverlayPosition();
226 Объявляет — const TSharedPtr<SWidget> CloseButton = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(2.f) .OnClicked_Lambda([this]() { GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef()); QuickSettingsWidget->SetShowingDetailsView(false); return FReply::Handled(); }) .ButtonStyle(&FMeshTerrainModeStyle::Get()->GetWidgetStyle<FButtonStyle>("MeshTerrainMode.DetailsViewClose")) [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("ToolShutdown.Close")) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ];
248 Операция — SAssignNew(DetailsOverlayWidget, UE::ToolWidgets::SDraggableBoxOverlay) .Draggable(true) .Cursor(EMouseCursor::Default) .HAlign(OverlayPosition.HAlign) .VAlign(OverlayPosition.VAlign) .InitialAlignmentOffset(OverlayPosition.RelativeOffset) .OnUserDraggedToNewPosition_Lambda([this]() { UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); UISettings->DetailsOverlayPosition = DetailsOverlayWidget->GetDragBoxPosition(); UISettings->SaveConfig(); }) .Visibility(EVisibility::SelfHitTestInvisible) .Resizable(ToolWidgets::EResizeEdges::Right | ToolWidgets::EResizeEdges::Bottom) .ResizeHandleThickness(6.f) .MinimumBoxWidth(300.f) .MinimumBoxHeight(400.f) .OnUserResized_Lambda([this]() { UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); UISettings->DetailsOverlaySize.X = DetailsOverlayWidget->GetWidthOverride().Get(0.f); UISettings->DetailsOverlaySize.Y = DetailsOverlayWidget->GetHeightOverride().Get(0.f); UISettings->SaveConfig(); }) .Content() [ SNew(SBorder) .BorderImage(FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.SectionedDetailsViewHeaderBrush")) [ SNew(SBox) // TODO : get exact max dimensions .WidthOverride(250.f) .MaxDesiredHeight(300.f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ConsumeMouseWheel(EConsumeMouseWheel::Always) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .AutoHeight() [ SAssignNew(SectionedDetailsViewWidget, UE::MeshTerrain::SSectionedDetailsViewWidget) .ToolShutdownButtons(MakeToolShutdownButtons()) .CloseDetailsViewButton(CloseButton) ] ] ] ] ]
```

<a id="sym-267988"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget::__anon4c7089ec0502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 234 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget::__anon4c7089ec0502()
```

Лямбда AST · строки 234–238

```
233 Захват лямбды — [this]
235 Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
236 Вызывает QuickSettingsWidget->SetShowingDetailsView(false)
237 Возвращает FReply::Handled()
```

<a id="sym-267989"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget::__anon4c7089ec0602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 255 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget::__anon4c7089ec0602()
```

Лямбда AST · строки 255–259

```
254 Захват лямбды — [this]
256 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
257 Записывает в UISettings->DetailsOverlayPosition значение DetailsOverlayWidget->GetDragBoxPosition()
258 Вызывает UISettings->SaveConfig()
```

<a id="sym-267990"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget::__anon4c7089ec0702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 266 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSectionedDetailsOverlayWidget::__anon4c7089ec0702()
```

Лямбда AST · строки 266–271

```
265 Захват лямбды — [this]
267 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
268 Записывает в UISettings->DetailsOverlaySize.X значение DetailsOverlayWidget->GetWidthOverride().Get(0.f)
269 Записывает в UISettings->DetailsOverlaySize.Y значение DetailsOverlayWidget->GetHeightOverride().Get(0.f)
270 Вызывает UISettings->SaveConfig()
```

<a id="sym-267991"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildSectionedDetailsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Details.cpp, строка 303 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildSectionedDetailsOverlayWidget()
```

AST · строки 303–336

```
305 Если (!bInActiveTool || !SectionedDetailsView.IsValid())
307   Завершает вызов без значения
311 Если (SectionedDetailsViewWidget.IsValid() && (bShowDetailsOverlayWidget || QuickSettingsWidget->ShowingDetailsView()))
313   Объявляет — UInteractiveTool* Tool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left);
314   Вызывает ensure(Tool)
316   Операция — (bShowQuickSettingsOverlayWidget && QuickSettingsWidget->ShowingDetailsView()) ? SectionedDetailsViewWidget->SetActiveTool(Tool, ActiveToolIcon, ActiveToolName, false) : SectionedDetailsViewWidget->SetActiveTool(Tool, ActiveToolIcon, ActiveToolName)
320   Если (CVarDetailsViewConstructionType.GetValueOnGameThread() == 0)
322     Вызывает SectionedDetailsViewWidget->SetDetailsView(SectionedDetailsView)
327 Если (DetailsOverlayWidget.IsValid())
329   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
330   Если (bShowDetailsOverlayWidget || QuickSettingsWidget->ShowingDetailsView())
332     Вызывает UpdateDetailsOverlayWidget()
333     Вызывает GetToolkitHost()->AddViewportOverlayWidget(DetailsOverlayWidget.ToSharedRef())
```

<a id="sym-267992"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 28 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget()
```

AST · строки 28–99

```
30 Объявляет — using namespace UE::MeshTerrain;
32 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
33 Объявляет — FVector2f SavedWidth = UISettings->SubmodeToolPanelSize;
35 Объявляет — const FSlateBrush* OverlayBrush = FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.TransparentBackgroundBrush");
36 Объявляет — static const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 12);
38 Операция — SAssignNew(SubmodePaletteOverlay, UE::ToolWidgets::SDraggableBoxOverlay) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .InitialAlignmentOffset(FVector2f(16.0f, 16.0f)) .Cursor(EMouseCursor::Default) .Draggable(false) .Resizable(ToolWidgets::EResizeEdges::Right) .WidthOverride(SavedWidth.X > 0.f ? SavedWidth.X : TOptional<float>()) .MinimumBoxWidth(104.f) .MaximumBoxWidth(200.f) .OnUserResized_Lambda([this]() { // Clamp the width override to the maximum width of the content to keep // our overlay resize handles affixed to the bounds of the content. UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); UISettings->SubmodeToolPanelSize.X = SubmodePaletteOverlay->GetWidthOverride().Get(0.f); UISettings->SubmodeToolPanelSize.Y = 0.f; UISettings->SaveConfig(); }) .Visibility(EVisibility::SelfHitTestInvisible) .Content() [ SNew(SBorder) .BorderImage(OverlayBrush) .Padding(0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SAssignNew(SubmodePalette, SSubmodePalette) .Width(200.f) .ToolPanelFont(FMeshTerrainModeStyle::Get()->GetFontStyle("ToolPanel.Font")) ] ]
73 Вызывает SubmodePalette->SetToolCommandList(GetToolkitCommands())
75 Перебор — for (const TPair<FName, TSharedPtr<FSubmode>>& SubmodePair : Submodes)
77   Объявляет — const TSharedPtr<FSubmode>& SubmodePtr = SubmodePair.Value;
78   Если (!SubmodePtr)
80     Переходит к следующей итерации — continue;
83   Объявляет — FSubmode& Submode = *SubmodePtr;
84   Объявляет — const TSharedPtr<FUICommandList> SubmodePaletteCmdList = SubmodePalette->GetSubmodePaletteCommandList();
85   Вызывает SubmodePaletteCmdList.Get()->MapAction( Submode.GetEnterSubmodeAction(), FExecuteAction::CreateSP(SharedThis(this), &FMeshTerrainModeToolkit::ActivateSubmode, SubmodePtr), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, &SubmodePtr]() {return ActiveSubmode == SubmodePtr; }))
92   Вызывает SubmodePalette->AddSubmode(SubmodePtr)
95 Вызывает SubmodePalette->CreateSubmodesPalette()
98 Вызывает ActivateSubmode(Submodes.FindRef(FCreateSubmode::GetStaticName()))
```

<a id="sym-267993"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget::__anon417ade280102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 49 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget::__anon417ade280102()
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — [this]
52 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
53 Записывает в UISettings->SubmodeToolPanelSize.X значение SubmodePaletteOverlay->GetWidthOverride().Get(0.f)
54 Записывает в UISettings->SubmodeToolPanelSize.Y значение 0.f
55 Вызывает UISettings->SaveConfig()
```

<a id="sym-267994"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget::__anon417ade280202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 89 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodePaletteOverlayWidget::__anon417ade280202()
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [this, &SubmodePtr]
89 Возвращает ActiveSubmode == SubmodePtr
```

<a id="sym-267995"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodeToolPanelOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 101 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodeToolPanelOverlayWidget()
```

AST · строки 101–146

```
103 Объявляет — using namespace UE::MeshTerrain;
105 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
106 Объявляет — FVector2f SavedWidth = UISettings->SubmodeToolPanelSize;
108 Объявляет — static const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 12);
110 Операция — SAssignNew(SubmodeToolPanelOverlay, UE::ToolWidgets::SDraggableBoxOverlay) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .InitialAlignmentOffset(FVector2f(16.0f, 16.0f)) .Cursor(EMouseCursor::Default) .Draggable(false) .Resizable(ToolWidgets::EResizeEdges::Right) .WidthOverride(SavedWidth.X > 0.f ? SavedWidth.X : TOptional<float>()) .MinimumBoxWidth(48.f) .MaximumBoxWidth(140.f) .OnUserResized_Lambda([this]() { UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); UISettings->SubmodeToolPanelSize.X = SubmodeToolPanelOverlay->GetWidthOverride().Get(0.f); UISettings->SubmodeToolPanelSize.Y = 0.f; UISettings->SaveConfig(); }) .Visibility(EVisibility::SelfHitTestInvisible) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SAssignNew(SubmodeToolPanel, SSubmodeToolPanel) .Font(FMeshTerrainModeStyle::Get()->GetFontStyle("ToolPanel.Font")) ] ]
142 Вызывает SubmodeToolPanel->SetToolCommandList(GetToolkitCommands())
145 Вызывает ActivateSubmode(Submodes.FindRef(FCreateSubmode::GetStaticName()))
```

<a id="sym-267996"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodeToolPanelOverlayWidget::__anon417ade280302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 121 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeSubmodeToolPanelOverlayWidget::__anon417ade280302()
```

Лямбда AST · строки 121–126

```
120 Захват лямбды — [this]
122 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
123 Записывает в UISettings->SubmodeToolPanelSize.X значение SubmodeToolPanelOverlay->GetWidthOverride().Get(0.f)
124 Записывает в UISettings->SubmodeToolPanelSize.Y значение 0.f
125 Вызывает UISettings->SaveConfig()
```

<a id="sym-267997"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeSubmodes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 148 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeSubmodes()
```

AST · строки 148–204

```
150 Объявляет — using namespace UE::MeshTerrain;
152 Объявляет — const FName SubmodesToolbarName = "MeshTerrainModeSubmodes.SubmodesToolbar";
153 Если (!UToolMenus::Get()->IsMenuRegistered(SubmodesToolbarName))
155   Вызывает UToolMenus::Get()->RegisterMenu(SubmodesToolbarName, NAME_None, EMultiBoxType::VerticalToolBar)
158 Объявляет — auto RegisterSubmode = [this](TSharedPtr<FSubmode> Submode) { Submodes.Add(Submode->GetName(), Submode); };
164 Вызывает RegisterSubmode(MakeShared<FCreateSubmode>(SharedThis(this)))
165 Вызывает RegisterSubmode(MakeShared<FEditSubmode>(SharedThis(this)))
166 Вызывает RegisterSubmode(MakeShared<FModifiersSubmode>(SharedThis(this)))
167 Вызывает RegisterSubmode(MakeShared<FSculptSubmode>(SharedThis(this)))
168 Вызывает RegisterSubmode(MakeShared<FPaintSubmode>(SharedThis(this)))
169 Вызывает RegisterSubmode(MakeShared<FShapesSubmode>(SharedThis(this)))
171 Объявляет — TArray<IMeshTerrainModeToolExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<IMeshTerrainModeToolExtension>( IMeshTerrainModeToolExtension::GetModularFeatureName());
173 Если (Extensions.Num() > 0)
175   Цикл — for (int32 k = 0; k < Extensions.Num(); ++k)
177     Объявляет — TArray<FExtensionSubmodeDescription> ExtSubmodes;
178     Вызывает Extensions[k]->GetExtensionSubmodes(ExtSubmodes)
180     Перебор — for (const FExtensionSubmodeDescription& SubmodeDesc : ExtSubmodes)
182       Если (SubmodeDesc.MakeNewSubmode)
184         Вызывает RegisterSubmode(SubmodeDesc.MakeNewSubmode())
190   Цикл — for (int32 k = 0; k < Extensions.Num(); ++k)
192     Объявляет — TArray<FExtensionSubmodeAddon> ExtSubmodeAddons;
193     Вызывает Extensions[k]->GetExtensionSubmodeAddons(ExtSubmodeAddons)
195     Перебор — for (const FExtensionSubmodeAddon& Addon : ExtSubmodeAddons)
197       Если (TSharedPtr<FSubmode> Submode = Submodes.FindRef(Addon.SubmodeName))
199         Вызывает Submode->AddToolPalette(Addon.ToolPalette)
```

<a id="sym-267998"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeSubmodes::__anon417ade280402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 159 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::InitializeSubmodes::__anon417ade280402(TSharedPtr<FSubmode> Submode)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Вызывает Submodes.Add(Submode->GetName(), Submode)
```

<a id="sym-267999"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetDefaultSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 206 · function

```
TSharedPtr<UE::MeshTerrain::FSubmode> UE::MeshTerrain::FMeshTerrainModeToolkit::GetDefaultSubmode() const
```

AST · строки 206–209

```
208 Возвращает Submodes.FindRef(UE::MeshTerrain::FCreateSubmode::GetStaticName())
```

<a id="sym-268000"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::ActivateSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 211 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::ActivateSubmode(TSharedPtr<UE::MeshTerrain::FSubmode> SubmodePtr)
```

AST · строки 211–229

```
213 Если (SubmodePtr)
216   Вызывает DeactivateSubmode()
218   Записывает в ActiveSubmode значение SubmodePtr
219   Если (SubmodeToolPanel)
221     Вызывает SubmodeToolPanel->SetActiveSubmode(SubmodePtr)
223   Если (SubmodePalette)
225     Вызывает SubmodePalette->EnterSubmode(SubmodePtr)
227   Вызывает ActiveSubmode->Activate()
```

