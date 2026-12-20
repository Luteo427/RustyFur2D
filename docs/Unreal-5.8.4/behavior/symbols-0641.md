# Записи 640001–641000

[По модулям](README.md) · [Предыдущий том](symbols-0640.md) · [Следующий том](symbols-0642.md)

<a id="sym-640001"></a>

## UE::Geometry::FGeometrySelection::GetSoftSelectedVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 208 · function

```
FGeometrySelection UE::Geometry::FGeometrySelection::GetSoftSelectedVertices() const
```

AST · строки 208–217

```
210 Объявляет — FGeometrySelection Result;
211 Записывает в Result.TopologyType значение TopologyType
212 Записывает в Result.ElementType значение EGeometryElementType::Vertex
214 Вызывает SoftSelectedVertices.GetKeys(Result.Selection)
216 Возвращает Result
```

<a id="sym-640002"></a>

## UE::Geometry::FGeometrySelectionDelta::IsEmpty

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 288 · function

```
bool UE::Geometry::FGeometrySelectionDelta::IsEmpty() const
```

AST · строки 288–288

```
288 Возвращает Removed.Num() == 0 && Added.Num() == 0
```

<a id="sym-640003"></a>

## UE::Geometry::FGeometrySelectionElements::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 312 · function

```
void UE::Geometry::FGeometrySelectionElements::Reset()
```

AST · строки 312–317

```
314 Вызывает Triangles.Reset()
315 Вызывает Segments.Reset()
316 Вызывает Points.Reset()
```

<a id="sym-640004"></a>

## UE::Geometry::FGeometrySelectionEditor::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 353 · prototype

```
UE_API void UE::Geometry::FGeometrySelectionEditor::Initialize(FGeometrySelection * TargetSelectionIn,const FGeometrySelectionHitQueryConfig & QueryConfigIn,bool bEnableTopologyIDFiltering)
```

[Разбор связанной реализации](symbols-0638.md#sym-637904)

Комментарий исходника

```
Initialize the Editor with the given Selection. The
TargetSelectionIn must live longer than the FGeometrySelectionEditor
```

<a id="sym-640005"></a>

## UE::Geometry::FGeometrySelectionEditor::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 362 · prototype

```
UE_API void UE::Geometry::FGeometrySelectionEditor::Initialize(FGeometrySelection * TargetSelectionIn,bool bEnableTopologyIDFiltering)
```

[Разбор связанной реализации](symbols-0638.md#sym-637905)

Комментарий исходника

```
Initialize the Editor with the given Selection. The
TargetSelectionIn must live longer than the FGeometrySelectionEditor
```

<a id="sym-640006"></a>

## UE::Geometry::FGeometrySelectionEditor::GetElementType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 367 · function

```
EGeometryElementType UE::Geometry::FGeometrySelectionEditor::GetElementType() const
```

AST · строки 367–367

```
367 Возвращает TargetSelection->ElementType
```

<a id="sym-640007"></a>

## UE::Geometry::FGeometrySelectionEditor::GetTopologyType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 369 · function

```
EGeometryTopologyType UE::Geometry::FGeometrySelectionEditor::GetTopologyType() const
```

AST · строки 369–369

```
369 Возвращает TargetSelection->TopologyType
```

<a id="sym-640008"></a>

## UE::Geometry::FGeometrySelectionEditor::GetQueryConfig

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 372 · function

```
const FGeometrySelectionHitQueryConfig & UE::Geometry::FGeometrySelectionEditor::GetQueryConfig() const
```

Границы Ctags · строки 372–372

```
372 Возвращает QueryConfig
```

<a id="sym-640009"></a>

## UE::Geometry::FGeometrySelectionEditor::GetIsTopologyIDFilteringEnabled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 374 · function

```
bool UE::Geometry::FGeometrySelectionEditor::GetIsTopologyIDFilteringEnabled() const
```

AST · строки 374–374

```
374 Возвращает bEnableTopologyIDFiltering
```

<a id="sym-640010"></a>

## UE::Geometry::FGeometrySelectionEditor::UpdateQueryConfig

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 381 · prototype

```
UE_API void UE::Geometry::FGeometrySelectionEditor::UpdateQueryConfig(const FGeometrySelectionHitQueryConfig & NewConfig,bool bEnableTopologyIDFilteringIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637906)

Комментарий исходника

```
Update the active QueryConfig for this SelectionEditor. This is necessary to keep it in sync w/ the TargetSelection, if
the ElementType or TopologyType are modified. This perhaps should be revisited as they basically
always need to be the same...
```

<a id="sym-640011"></a>

## UE::Geometry::FGeometrySelectionEditor::IsSelected

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 384 · prototype

```
UE_API bool UE::Geometry::FGeometrySelectionEditor::IsSelected(uint64 ID) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637908)

Комментарий исходника

```
@return true if the given ID is currently selected in the Target Selection
```

<a id="sym-640012"></a>

## UE::Geometry::FGeometrySelectionEditor::ClearSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 387 · prototype

```
UE_API void UE::Geometry::FGeometrySelectionEditor::ClearSelection(FGeometrySelectionDelta & DeltaOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637907)

Комментарий исходника

```
Clear the Target Selection and return change information in DeltaOut
```

<a id="sym-640013"></a>

## UE::Geometry::FGeometrySelectionEditor::RemoveFromSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 390 · prototype

```
UE_API bool UE::Geometry::FGeometrySelectionEditor::RemoveFromSelection(uint64 ID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637909)

Комментарий исходника

```
Remove ID from Selection
```

<a id="sym-640014"></a>

## UE::Geometry::FGeometrySelectionEditor::GetSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 393 · function

```
const FGeometrySelection & UE::Geometry::FGeometrySelectionEditor::GetSelection() const
```

Границы Ctags · строки 393–393

```
393 Возвращает *TargetSelection
```

<a id="sym-640015"></a>

## UE::Geometry::FGeometrySelectionEditor::Select

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 396 · function

```
bool UE::Geometry::FGeometrySelectionEditor::Select(uint64 ID)
```

AST · строки 396–404

```
398 Если (IsSelected(ID) == false)
400   Вызывает TargetSelection->Selection.Add(ID)
401   Возвращает true
403 Возвращает false
```

<a id="sym-640016"></a>

## UE::Geometry::FGeometrySelectionEditor::Select

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 408 · function

```
bool UE::Geometry::FGeometrySelectionEditor::Select(const ListType & List,FGeometrySelectionDelta & DeltaOut)
```

AST · строки 408–421

```
410 Объявляет — int32 NumAdded = 0;
411 Перебор — for (uint64 ID : List)
413   Если (IsSelected(ID) == false)
415     Вызывает TargetSelection->Selection.Add(ID)
416     Вызывает DeltaOut.Added.Add(ID)
417     Операция — NumAdded++
420 Возвращает (NumAdded > 0)
```

<a id="sym-640017"></a>

## UE::Geometry::FGeometrySelectionEditor::Deselect

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 425 · function

```
bool UE::Geometry::FGeometrySelectionEditor::Deselect(const ListType & List,FGeometrySelectionDelta & DeltaOut)
```

AST · строки 425–437

```
427 Объявляет — int32 TotalRemoved = 0;
428 Перебор — for (uint64 ID : List)
430   Если (RemoveFromSelection(ID))
432     Вызывает DeltaOut.Removed.Add(ID)
433     Операция — TotalRemoved++
436 Возвращает (TotalRemoved > 0)
```

<a id="sym-640018"></a>

## UE::Geometry::FGeometrySelectionEditor::Replace

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 440 · prototype

```
UE_API bool UE::Geometry::FGeometrySelectionEditor::Replace(const FGeometrySelection & NewSelection,FGeometrySelectionDelta & DeltaOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637912)

Комментарий исходника

```
Replace the current set of selected items with those in the NewSelection, and return change information in DeltaOut
```

<a id="sym-640019"></a>

## UE::Geometry::FGeometrySelectionEditor::RemapToExistingTopologyID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 448 · prototype

```
UE_API uint64 UE::Geometry::FGeometrySelectionEditor::RemapToExistingTopologyID(uint64 ID,bool & bFoundOut) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637910)

<a id="sym-640020"></a>

## UE::Geometry::FGeometrySelectionPreview::FGeometrySelectionPreview

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 464 · function

```
UE::Geometry::FGeometrySelectionPreview::FGeometrySelectionPreview(const FGeometrySelectionEditor & ActiveEditor)
```

AST · строки 464–468

```
466 Вызывает PreviewSelection.InitializeTypes(ActiveEditor.GetSelection())
467 Вызывает Initialize(&PreviewSelection, ActiveEditor.GetQueryConfig(), ActiveEditor.GetIsTopologyIDFilteringEnabled())
```

<a id="sym-640021"></a>

## UE::Geometry::FGeometrySelectionPreview::IsEmpty

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 470 · function

```
bool UE::Geometry::FGeometrySelectionPreview::IsEmpty() const
```

Возвращает результат PreviewSelection.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает PreviewSelection.IsEmpty()
```

<a id="sym-640022"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 11 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-640023"></a>

## UE::Geometry::ENUM_CLASS_FLAGS

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 31 · prototype

```
UE::Geometry::ENUM_CLASS_FLAGS(EEnumerateSelectionMapping)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-640024"></a>

## UE::Geometry::AreSelectionsIdentical

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 46 · prototype

```
bool UE::Geometry::AreSelectionsIdentical(const FGeometrySelection & SelectionA,const FGeometrySelection & SelectionB)
```

[Разбор связанной реализации](symbols-0638.md#sym-637917)

Комментарий исходника

```
Test if SelectionA and SelectionB are the same selection.
This is currently relatively expensive on Polygroup selections due to how they are encoded
@return true if the selections are iddentical
```

<a id="sym-640025"></a>

## UE::Geometry::FindInSelectionByTopologyID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 58 · prototype

```
bool UE::Geometry::FindInSelectionByTopologyID(const FGeometrySelection & GeometrySelection,uint32 TopologyID,uint64 & FoundValue)
```

[Разбор связанной реализации](symbols-0638.md#sym-637919)

Комментарий исходника

```
Assuming that the uint64 values in the GeometrySelection are encoded FGeoSelectionID's, 
find the item that has a matching TopologyID, ignoring the GeometryID.
@param FoundValue the hash value found 
@return true if an item was found
```

<a id="sym-640026"></a>

## UE::Geometry::UpdateTriangleSelectionViaRaycast

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 70 · prototype

```
void UE::Geometry::UpdateTriangleSelectionViaRaycast(const FColliderMesh * ColliderMesh,FGeometrySelectionEditor * Editor,const FRay3d & LocalRay,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637921)

Комментарий исходника

```
Update a FGeometrySelection (via the Editor) of mesh vertices/edges/triangles
based on a raycast
@param UpdateConfig type of update (add/remove/replace) and other update controls
@param ResultOut selection delta and information on hit/miss are returned here
```

<a id="sym-640027"></a>

## UE::Geometry::UpdateGroupSelectionViaRaycast

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 83 · prototype

```
void UE::Geometry::UpdateGroupSelectionViaRaycast(const FColliderMesh * ColliderMesh,const FGroupTopology * GroupTopology,FGeometrySelectionEditor * Editor,const FRay3d & LocalRay,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637923)

Комментарий исходника

```
Update a FGeometrySelection (via the Editor) of mesh polygroup faces/edges/corners,
based on a raycast
@param UpdateConfig type of update (add/remove/replace) and other update controls
@param ResultOut selection delta and information on hit/miss are returned here
```

<a id="sym-640028"></a>

## UE::Geometry::UpdateSelectionWithNewElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 98 · prototype

```
bool UE::Geometry::UpdateSelectionWithNewElements(FGeometrySelectionEditor * Editor,EGeometrySelectionChangeType ChangeType,const TArray<uint64> & NewIDs,FGeometrySelectionDelta * DeltaOut=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637925)

Комментарий исходника

```
Update a FGeometrySelection (via the Editor)
@param ChangeType type of change to make (add/remove/replace)
@param NewIDs set of new IDs to use to update the selection
@param Delta selection delta will be stored here, if non-nullptr is provided
```

<a id="sym-640029"></a>

## UE::Geometry::EnumerateTriangleSelectionVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 110 · prototype

```
bool UE::Geometry::EnumerateTriangleSelectionVertices(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const FTransform & ApplyTransform,TFunctionRef<void (uint64,const FVector3d &)> VertexFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637926)

<a id="sym-640030"></a>

## UE::Geometry::EnumerateTriangleSelectionVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 125 · prototype

```
bool UE::Geometry::EnumerateTriangleSelectionVertices(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const FTransform * ApplyTransform,TFunctionRef<void (uint64,const FVector3d &)> VertexFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637927)

Комментарий исходника

```
Call VertexFunc for each selected Mesh element (vertex/edge/tri) in MeshSelection.
ApplyTransform will be applied to Vertex Positions before calling VertexFunc

For Triangles: includes all 3 points which make up each selected triangle
For Edges: includes both vertex endpoints of each selected edge
For Vertices: includes each selected vertex
```

<a id="sym-640031"></a>

## UE::Geometry::EnumeratePolygroupSelectionVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 143 · prototype

```
bool UE::Geometry::EnumeratePolygroupSelectionVertices(const FGeometrySelection & GroupSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FTransform & ApplyTransform,TFunctionRef<void (uint64,const FVector3d &)> VertexFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637928)

Комментарий исходника

```
Call VertexFunc for each selected Mesh element (vertex/edge/tri) in the set
of polygroup faces/edges/corners specified by GroupSelection (relative to GroupTopology parameter)
ApplyTransform will be applied to Vertex Positions before calling VertexFunc

For Faces: enumerates all vertices in the selected polygroup(s), including internal, non-Corner vertices
For Edges/Boundaries: enumerates the TriVerts which make up the selected PolyEdge(s)
For Verts/Corners: returns the TriVert that corresponds to the selected Corner(s)

For rendering purposes, use EnumeratePolygroupSelectionElements
```

<a id="sym-640032"></a>

## UE::Geometry::EnumerateSelectionTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 159 · prototype

```
bool UE::Geometry::EnumerateSelectionTriangles(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32)> TriangleFunc,const UE::Geometry::FPolygroupSet * UseGroupSet=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637929)

Комментарий исходника

```
Call TriangleFunc for each mesh TriangleID included in MeshSelection.
TriangleFunc may be called multiple times for the same TriangleID.
This will forward to EnumerateTriangleSelectionTriangles() or 
EnumeratePolygroupSelectionTriangles() depending on the selection topology type.
If UseGroupSet and MeshSelection is for polygroups, the default Mesh group layer will be used.
```

<a id="sym-640033"></a>

## UE::Geometry::EnumerateTriangleSelectionTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 170 · prototype

```
bool UE::Geometry::EnumerateTriangleSelectionTriangles(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32)> TriangleFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637930)

Комментарий исходника

```
Call TriangleFunc for each mesh TriangleID included in MeshSelection.
For Edges, both connected edges are included.
For Vertices, all triangles in the vertex one-ring are included.
```

<a id="sym-640034"></a>

## UE::Geometry::EnumeratePolygroupSelectionTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 181 · prototype

```
bool UE::Geometry::EnumeratePolygroupSelectionTriangles(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FPolygroupSet & GroupSet,TFunctionRef<void (int32)> TriangleFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637933)

Комментарий исходника

```
Call TriangleFunc for each mesh TriangleID included in MeshSelection, where MeshSelection has polygroup topology.
For Polygroup Faces, all triangles in the face are included.
For Polygroup Edges, currently all triangles in any group adjacent to the edge
For Polygroup Corners, currently all triangles in any group touching the corner
```

<a id="sym-640035"></a>

## UE::Geometry::EnumerateSelectionEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 195 · prototype

```
bool UE::Geometry::EnumerateSelectionEdges(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32)> EdgeFunc,const UE::Geometry::FPolygroupSet * UseGroupSet=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637937)

Комментарий исходника

```
Call EdgeFunc for each mesh EdgeID included in MeshSelection.
EdgeFunc may be called multiple times for the same EdgeID.
This will forward to EnumerateTriangleSelectionEdges() or 
EnumeratePolygroupSelectionEdges() depending on the selection topology type.
If UseGroupSet and MeshSelection is for polygroups, the default Mesh group layer will be used.
For polygroups - all edges and vertices within the polygroup are included, not exclusively Group Boundaries or Group Corners
```

<a id="sym-640036"></a>

## UE::Geometry::EnumerateTriangleSelectionEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 207 · prototype

```
bool UE::Geometry::EnumerateTriangleSelectionEdges(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32)> EdgeFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637938)

Комментарий исходника

```
Call EdgeFunc for each mesh EdgeID included in MeshSelection.
For Triangles, all 3 edges are included.
For Edges, all selected edges are included
For Vertices, all edges touching each selected vertex are included.
```

<a id="sym-640037"></a>

## UE::Geometry::EnumeratePolygroupSelectionEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 220 · prototype

```
bool UE::Geometry::EnumeratePolygroupSelectionEdges(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FPolygroupSet & GroupSet,TFunctionRef<void (int32)> EdgeFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637940)

Комментарий исходника

```
Call EdgeFunc for each mesh EdgeID included in MeshSelection, where MeshSelection has polygroup topology.
For Polygroup Faces, all edges (including internal, non-border edges) in the polygroup are included.
For Polygroup Borders, includes all mesh edges which are a part of the selected GroupEdge(s)/BorderEdge(s)
For Polygroup Corners, includes all mesh edges in all GroupEdge(s) which touch the selected Corner(s)

For rendering purposes, use EnumeratePolygroupSelectionElements
```

<a id="sym-640038"></a>

## UE::Geometry::EnumeratePolygroupSelectionEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 235 · prototype

```
bool UE::Geometry::EnumeratePolygroupSelectionEdges(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FGroupTopology & GroupTopology,TFunctionRef<void (int32)> EdgeFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637946)

Комментарий исходника

```
Version of EnumeratePolygroupSelectionEdges which uses GroupTopology

Call EdgeFunc for each mesh EdgeID included in MeshSelection, where MeshSelection has polygroup topology.
For Polygroup Faces, all edges (including internal, non-border edges) in the polygroup are included.
For Polygroup Borders, includes all mesh edges which are a part of the selected GroupEdge(s)/BorderEdge(s)
For Polygroup Corners, includes all mesh edges in all GroupEdge(s) which touch the selected Corner(s)
```

<a id="sym-640039"></a>

## UE::Geometry::EnumerateTriangleSelectionElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 243 · prototype

```
bool UE::Geometry::EnumerateTriangleSelectionElements(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32,const FVector3d &)> VertexFunc,TFunctionRef<void (int32,const FSegment3d &)> EdgeFunc,TFunctionRef<void (int32,const FTriangle3d &)> TriangleFunc,const FTransform * ApplyTransform=nullptr,const bool bMapFacesToEdgeLoops=false)
```

[Разбор связанной реализации](symbols-0638.md#sym-637948)

Комментарий исходника

```
Prefer EnumerateTriangleSelectionElements with Flags parameter.
```

<a id="sym-640040"></a>

## UE::Geometry::EnumerateTriangleSelectionElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 270 · prototype

```
bool UE::Geometry::EnumerateTriangleSelectionElements(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,TFunctionRef<void (int32,const FVector3d &)> VertexFunc,TFunctionRef<void (int32,const FSegment3d &)> EdgeFunc,TFunctionRef<void (int32,const FTriangle3d &)> TriangleFunc,const FTransform * ApplyTransform=nullptr,const EEnumerateSelectionMapping Flags=EEnumerateSelectionMapping::Default)
```

[Разбор связанной реализации](symbols-0638.md#sym-637949)

Комментарий исходника

```
Enumerates the renderable geometry for a given MeshSelection when in Triangle Topology mode.

Calls VertexFunc/EdgeFunc/TriangleFunc for the vertices/edges/triangles
identified by MeshSelection. Since a MeshSelection only stores vertices
edges, or triangles, but not combined, only one of these functions will be
invoked during a call to this function.

This function employs the component specific variants (ex.
EnumerateTriangleSelectionTriangles) but the overall intention of this function
is to collect the renderable geometry representations of the selection.
In triangle topology mode only, there is not a difference between 
all selection elements and the desired rendered elements. However, this function
is still used for render representation for consistency and clarity.
@param ApplyTransform if non-null, transform is applied to the 3D geometry
```

<a id="sym-640041"></a>

## UE::Geometry::EnumeratePolygroupSelectionElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 281 · prototype

```
bool UE::Geometry::EnumeratePolygroupSelectionElements(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,TFunctionRef<void (int32,const FVector3d &)> VertexFunc,TFunctionRef<void (int32,const FSegment3d &)> EdgeFunc,TFunctionRef<void (int32,const FTriangle3d &)> TriangleFunc,const FTransform * ApplyTransform=nullptr,const bool bMapFacesToEdgeLoops=false)
```

[Разбор связанной реализации](symbols-0638.md#sym-637953)

Комментарий исходника

```
Prefer EnumeratePolygroupSelectionElements with Flags parameter.
```

<a id="sym-640042"></a>

## UE::Geometry::EnumeratePolygroupSelectionElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 307 · prototype

```
bool UE::Geometry::EnumeratePolygroupSelectionElements(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,TFunctionRef<void (int32,const FVector3d &)> VertexFunc,TFunctionRef<void (int32,const FSegment3d &)> EdgeFunc,TFunctionRef<void (int32,const FTriangle3d &)> TriangleFunc,const FTransform * ApplyTransform=nullptr,const EEnumerateSelectionMapping Flags=EEnumerateSelectionMapping::Default)
```

[Разбор связанной реализации](symbols-0638.md#sym-637954)

Комментарий исходника

```
Enumerates the renderable geometry for a given MeshSelection when in Polygroup Topology mode.

Calls VertexFunc/EdgeFunc/TriangleFunc for the vertices/edges/triangles
identified by MeshSelection. Since a MeshSelection only stores vertices
edges, or triangles, but not combined, only one of these functions will be
invoked during a call to this function.

This function differs from the component specific variants (ex.
EnumeratePolygroupSelectionTriangles) by only collecting the renderable
geometry representations of the selection. For instance, a polygroup
face may only want to render the triangles and border edges, while
EnumeratePolygroupSelectionTriangles would collect all triangles and
edges within that polygroup face. This is the difference between render
representation and component conversion.
```

<a id="sym-640043"></a>

## UE::Geometry::ConvertPolygroupSelectionToTopologySelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 322 · prototype

```
bool UE::Geometry::ConvertPolygroupSelectionToTopologySelection(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,FGroupTopologySelection & TopologySelectionOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637956)

Комментарий исходника

```
Convert a MeshSelection with Polygroup topology type to a FGroupTopologySelection
```

<a id="sym-640044"></a>

## UE::Geometry::InitializeSelectionFromTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 333 · prototype

```
bool UE::Geometry::InitializeSelectionFromTriangles(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,TArrayView<const int> Triangles,FGeometrySelection & SelectionOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637957)

Комментарий исходника

```
Convert Triangle IDs to target Selection type
```

<a id="sym-640045"></a>

## UE::Geometry::ConvertSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 376 · prototype

```
bool UE::Geometry::ConvertSelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FGeometrySelection & FromSelectionIn,FGeometrySelection & ToSelectionOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637959)

Комментарий исходника

```
Convert Selection from one type to another, based on geometry/topology types in FromSelectionIn and ToSelectionOut.

The following table describes the conversions, the FromSelectionIn/ToSelectionOut type are rows/columns respectively:

  ================================================================
                To:    Triangle               Polygroup           
  From:                Vertex  Edge    Face   Vertex  Edge    Face
  ----------------------------------------------------------------
  Triangle Vertex      1       1       7      4#      7#       7#   
  Triangle Edge        1       1       8      4#      1#       8#   
  Triangle Face        1       1       1      4#      3#       2#  
  Polygroup Vertex     6#      9#      9      1       7#       7#   
  Polygroup Edge       5#      1#      8      1#      1        8#   
  Polygroup Face       1#      1#      1      1#      1#       1   
  ================================================================

  Key:
  .  These conversions are not implemented... yet? GroupTopology is ignored
  1  - The implementation is obvious/unambiguous
  2  - Polygroup faces containing any input triangle are selected
  3  - Polygroup edges containing any input triangle edge are selected, but
                polygroup edges containing only input triangle vertices are not.
  4  - Polygroup corners coinciding with any input triangle face/edge/vertex are selected
  5  - All mesh vertices along the polygroup edge are selected
  6  - All mesh vertices coinciding with polygroup corners are selected
  7  - All Elements which immediately touch any input vertex/corner are selected
  8  - All triangles or faces on either side of the any input edge are selected
		PolyEdge->TriFace includes all triangles in both groups which the edge borders
  9  - All edges in each PolyEdge with touch any input Corner are selected
	  All triangles in each PolyFace which touch any input Corner are selected
  #  indicates GroupTopology must not be null for this combination. If this symbol is missing GroupTopology is ignored

@return true if conversion is supported and was computed successfully, return false otherwise
```

<a id="sym-640046"></a>

## UE::Geometry::ConvertSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 382 · prototype

```
bool UE::Geometry::ConvertSelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FGeometrySelection & FromSelectionIn,FGeometrySelection & ToSelectionOut,const EEnumerateSelectionConversionParams ConversionParams)
```

[Разбор связанной реализации](symbols-0638.md#sym-637960)

<a id="sym-640047"></a>

## UE::Geometry::ConvertTriangleSelectionToOverlaySelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 402 · prototype

```
bool UE::Geometry::ConvertTriangleSelectionToOverlaySelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGeometrySelection & MeshSelection,TSet<int> & TrianglesOut,TSet<int> & VerticesOut,FGeometrySelection * TriangleVertexSelectionIncidentToEdgeSelection=nullptr)
```

Комментарий исходника

```
Convert the given MeshSelection to a list of Triangles and Vertices into the Mesh,
which can be used to represent a selection of overlay elements. This is always possible
since any FGeometrySelection can be represented as an overlay element selection because
any overlay element can be represented as a (Triangle,Vertex) pair.

If TriangleVertexSelectionIncidentToEdgeSelection is not null and MeshSelection is an Edge Selection it will
be set to a Vertex selection with Triangle Topology corresponding to the vertices touched by the edge selection. This
is useful when users expect an edge selection to behave similarly to the incident vertex selection.

@note it is not necessarily the case that all vertices of triangles in TrianglesOut will be in VerticesOut.
@return false if the MeshSelection topology type is not Triangle and true otherwise
```

<a id="sym-640048"></a>

## UE::Geometry::ConvertPolygroupSelectionToOverlaySelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 423 · prototype

```
bool UE::Geometry::ConvertPolygroupSelectionToOverlaySelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FPolygroupSet & GroupSet,const FGeometrySelection & MeshSelection,TSet<int> & TrianglesOut,TSet<int> & VerticesOut)
```

Комментарий исходника

```
Convert the given MeshSelection to a list of Triangles and Vertices into the Mesh,
which can be used to represent a selection of overlay elements. This is always possible
since any FGeometrySelection can be represented as an overlay element selection because
any overlay element can be represented as a (Triangle,Vertex) pair.

For Polygroup Faces, all triangles in the face are included.
For Polygroup Edges, all triangles in any group adjacent to the edge are included.
For Polygroup Corners, all triangles in any group touching the corner are included.
See ConvertPolygroupSelectionToIncidentOverlaySelection for a similar function which only includes triangles
immediately incident to the polygroup element

@return false if the MeshSelection topology type is not Polygroup and true otherwise
```

<a id="sym-640049"></a>

## UE::Geometry::ConvertPolygroupSelectionToIncidentOverlaySelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 441 · prototype

```
bool UE::Geometry::ConvertPolygroupSelectionToIncidentOverlaySelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology & GroupTopology,const FGeometrySelection & MeshSelection,TSet<int> & TrianglesOut,TSet<int> & VerticesOut,FGeometrySelection * TriangleVertexSelectionIncidentToEdgeOrVertexSelection=nullptr)
```

Комментарий исходника

```
Like ConvertPolygroupSelectionToOverlaySelection but only includes overlay elements that are immediately incident to
Polygroup Vertices/Edges.

If TriangleVertexSelectionIncidentToEdgeOrVertexSelection is not null and MeshSelection is an Edge or Vertex
selection it will be set to a Vertex selection with Triangle Topology corresponding to the vertices touched by the
edge selection. This is useful when users expect an edge selection to behave similarly to the incident vertex
selection.

@return false if the MeshSelection topology type is not Polygroup and true otherwise
```

<a id="sym-640050"></a>

## UE::Geometry::MakeSelectAllSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 457 · prototype

```
bool UE::Geometry::MakeSelectAllSelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,TFunctionRef<bool (FGeoSelectionID)> SelectionIDPredicate,FGeometrySelection & AllSelection)
```

[Разбор связанной реализации](symbols-0638.md#sym-637992)

Комментарий исходника

```
Select all elements of the provided Mesh and GroupTopology that pass the provided SelectionIDPredicate, 
and store in the output AllSelection. The type of elements selected is defined by the existing configured
type of the AllSelection parameter. 
@param GroupTopology precomputed group topology for Mesh, can be passed as null for EGeometryTopologyType::Triangle selections
@return true if AllSelection had a known geometry/topology type pair and was populated
```

<a id="sym-640051"></a>

## UE::Geometry::MakeSelectAllConnectedSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 471 · prototype

```
bool UE::Geometry::MakeSelectAllConnectedSelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FGeometrySelection & ReferenceSelection,TFunctionRef<bool (FGeoSelectionID)> SelectionIDPredicate,TFunctionRef<bool (FGeoSelectionID A,FGeoSelectionID B)> IsConnectedPredicate,FGeometrySelection & AllConnectedSelection)
```

Комментарий исходника

```
Expand the input ReferenceSelection to include all "connected" elements and return in AllConnectedSelection.
The type of selected element is defined by ReferenceSelection.
@param GroupTopology precomputed group topology for Mesh, can be passed as null for EGeometryTopologyType::Triangle selections
@param SelectionIDPredicate only elements that pass this filter will be expanded "to"  (but elements of ReferenceSelection that fail the filter will still be included in output)
@param IsConnectedPredicate this function determines if "A" should be considered connected to "B", ie can "expand" along that connection
@return true if ReferenceSelection had a known geometry/topology type pair and AllConnectedSelection was populated
```

<a id="sym-640052"></a>

## UE::Geometry::MakeBoundaryConnectedSelection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 490 · prototype

```
bool UE::Geometry::MakeBoundaryConnectedSelection(const UE::Geometry::FDynamicMesh3 & Mesh,const FGroupTopology * GroupTopology,const FGeometrySelection & ReferenceSelection,TFunctionRef<bool (FGeoSelectionID)> SelectionIDPredicate,FGeometrySelection & BoundaryConnectedSelection)
```

[Разбор связанной реализации](symbols-0639.md#sym-638010)

Комментарий исходника

```
Create a selection of the elements adjacent to the "Border" of the given ReferenceSelection and return in BoundaryConnectedSelection.
The type of selected element is defined by ReferenceSelection.
Currently "adjacency" is defined as "included in the one-ring of the boundary vertices of the ReferenceSelection", ie first the 
vertices on boundary edges are found, and then their one-rings are enumerated. Note that this will include "inside" and "outside" adjacent elements,
and for vertices, the boundary vertices will still also be included. The main purpose of this function is to implement expand/contract selection
operations, which would typically involve first finding the boundary-connected set and then using CombineSelectionInPlace to modify the original selection.
@param GroupTopology precomputed group topology for Mesh, can be passed as null for EGeometryTopologyType::Triangle selections
@param SelectionIDPredicate only elements that pass this filter will be expanded "to"  (but elements of ReferenceSelection that fail the filter will still be included in output)
@return true if ReferenceSelection had a known geometry/topology type pair and BoundaryConnectedSelection was populated
```

<a id="sym-640053"></a>

## UE::Geometry::GetSelectionBoundaryVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 517 · prototype

```
bool UE::Geometry::GetSelectionBoundaryVertices(const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FGroupTopology * GroupTopology,const UE::Geometry::FGeometrySelection & ReferenceSelection,TSet<int32> & BorderVidsOut,TSet<int32> & CurVerticesOut)
```

Комментарий исходника

```
Given a selection, return the vertex IDs of the vertices on the boundary of this selection. A selected vertex 
is considered to be on the boundary either if it is on the actual mesh boundary (for an open mesh) or it is
connected to a triangle element that is not part of the selection (i.e. if the vertex has a neighbor vertex 
not in selection for a selection of type EGeometryElementType::Vertex, or an adjacent edge not in selection
for a selection of type EGeometryElementType::Edge, an adjacent triangle not in the selection for a selection 
of type EGeometryElementType::Face).

For selections of type EGeometryTopologyType::Polygroup, the results are equivalent to first converting the
selection to corresponding EGeometryTopologyType::Triangle selection and then finding the boundary vertices.
This gives the intuitive result for face selections, but may or may not be what is desired for polygroup 
vertex/edge selections, because vertices/edges that seem to be on the interior of the polygroup selection 
may be considered border vertices if the tesselation is such that they are adjacent to unselected triangle
vertices/edges.

@param GroupTopology Must not be null for selections of type EGeometryTopologyType::Polygroup
@param BorderVidsOut Output vertex IDs of border vertices
@param CurVerticesOut Output vertex IDs of all vertices in the current selection
@return true if successful. For instance, could fail if GroupTopology was null for a EGeometryTopologyType::Polygroup selection
```

<a id="sym-640054"></a>

## UE::Geometry::GetSelectionBoundaryCorners

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 538 · prototype

```
bool UE::Geometry::GetSelectionBoundaryCorners(const UE::Geometry::FDynamicMesh3 & Mesh,const UE::Geometry::FGroupTopology * GroupTopology,const UE::Geometry::FGeometrySelection & ReferenceSelection,TSet<int32> & BorderCornerIDsOut,TSet<int32> & CurCornerIDsOut)
```

Комментарий исходника

```
Given a EGeometryTopologyType::Polygroup selection, return the corner IDs of the polygroup corners on the
boundary of the selection. A selected corner is considered to be on the boundary either if it is on the actual 
mesh boundary (for an open mesh) or it is connected to an element that is not part of the selection (i.e. if
there is a neighbor corner not in the selection for a selection of type EGeometryElementType::Vertex, or an
adjoining edge not in the selection for a selection of type EGeometryElementType::Edge, or an adjoining group not
in the selection for a selection of type EGeometryElementType::Face).

Selection must be of type EGeometryTopologyType::Polygroup, and GroupTopology must not be null.

@param GroupTopology Must not be null
@param BorderCornerIDsOut Output corner IDs of border corners
@param CurCornerIDsOut Output corner IDs of all corners included in the current selection
@return true if successful. For instance, could fail if GroupTopology was null
```

<a id="sym-640055"></a>

## UE::Geometry::CombineSelectionInPlace

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 558 · prototype

```
bool UE::Geometry::CombineSelectionInPlace(FGeometrySelection & SelectionA,const FGeometrySelection & SelectionB,EGeometrySelectionCombineModes CombineMode)
```

[Разбор связанной реализации](symbols-0639.md#sym-638015)

Комментарий исходника

```
Combine the elements of SelectionA and SelectionB using the provided CombineMode, and store the result in SelectionA.
@return true if the selectins were compatible (ie both the same type) and of supported geometry/topology type.
```

<a id="sym-640056"></a>

## UE::Geometry::GetTriangleSelectionFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 569 · prototype

```
bool UE::Geometry::GetTriangleSelectionFrame(const FGeometrySelection & MeshSelection,const UE::Geometry::FDynamicMesh3 & Mesh,FFrame3d & SelectionFrameOut)
```

[Разбор связанной реализации](symbols-0639.md#sym-638016)

Комментарий исходника

```
Compute a 3D Frame suitable for use as a 3D transform gizmo position/orientation
for the given MeshSelection
```

<a id="sym-640057"></a>

## UE::Geometry::TaperPerTriangleValues

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelectionUtil.h, строка 588 · prototype

```
void UE::Geometry::TaperPerTriangleValues(const UE::Geometry::FDynamicMesh3 & Mesh,const TSet<int32> & TriangleROI,TFunction<int32 (int32)> ValueForTriangleFunc,TArray<int> & OutTriangleValues)
```

[Разбор связанной реализации](symbols-0639.md#sym-638017)

Комментарий исходника

```
Computes and smooths per-triangle integer values across a specified region of a mesh.

Each triangle in the mesh is assigned an initial value via the user-provided `ValueForTriangleFunc`.
Triangles that are on the boundary of the mesh or on the boundary of the specified `InsideTriangles` region are assigned a value of zero.
Triangle values are then adjusted within the region to ensure that each triangle's value does not exceed one more than the minimum value of its neighboring triangles.
This produces a smoothly varying integer field that respects the boundary constraints.
Note the field varies with topological distance (triangle connectivity), not distance along the surface or Euclidean distance

@param TriangleROI          Triangles to consider
@param LevelForTriangleFunc Function that takes a triangle ID and returns the maximum value for that triangle
@param OutTriangleLevels    Output array of triangle values
```

<a id="sym-640058"></a>

## UE::Geometry::FQuadGridPatch::NumVertexCols

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 42 · function

```
int UE::Geometry::FQuadGridPatch::NumVertexCols() const
```

AST · строки 42–42

```
42 Возвращает NumVertexColsU
```

<a id="sym-640059"></a>

## UE::Geometry::FQuadGridPatch::NumVertexRows

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 43 · function

```
int UE::Geometry::FQuadGridPatch::NumVertexRows() const
```

AST · строки 43–43

```
43 Возвращает NumVertexRowsV
```

<a id="sym-640060"></a>

## UE::Geometry::FQuadGridPatch::NumQuadCols

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 44 · function

```
int UE::Geometry::FQuadGridPatch::NumQuadCols() const
```

AST · строки 44–44

```
44 Возвращает NumVertexColsU-1
```

<a id="sym-640061"></a>

## UE::Geometry::FQuadGridPatch::NumQuadRows

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 45 · function

```
int UE::Geometry::FQuadGridPatch::NumQuadRows() const
```

AST · строки 45–45

```
45 Возвращает NumVertexRowsV-1
```

<a id="sym-640062"></a>

## UE::Geometry::FQuadGridPatch::IsEmpty

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 47 · function

```
bool UE::Geometry::FQuadGridPatch::IsEmpty() const
```

AST · строки 47–47

```
47 Возвращает NumVertexColsU == 0 || NumVertexRowsV == 0
```

<a id="sym-640063"></a>

## UE::Geometry::FQuadGridPatch::InitializeFromQuadStrip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 52 · prototype

```
UE_API void UE::Geometry::FQuadGridPatch::InitializeFromQuadStrip(const FDynamicMesh3 & Mesh,const TArray<FIndex2i> & SequentialQuadsIn,const TArray<int32> & FirstVertexSpan)
```

[Разбор связанной реализации](symbols-0639.md#sym-638019)

Комментарий исходника

```
Initialize an Nx1 grid from a list of quads (represented as a pair of triangles) and the row of vertices on the "bottom" (ie first span)
```

<a id="sym-640064"></a>

## UE::Geometry::FQuadGridPatch::InitializeFromQuadPatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 59 · prototype

```
UE_API bool UE::Geometry::FQuadGridPatch::InitializeFromQuadPatch(const FDynamicMesh3 & Mesh,const TArray<TArray<FIndex2i>> & QuadRowsIn,const TArray<TArray<int32>> & VertexSpansIn)
```

[Разбор связанной реализации](symbols-0639.md#sym-638020)

Комментарий исходника

```
Initialize an NxM grid from a list of quads (represented as a pair of triangles) and corresponding rows of vertices. 
For N quad-rows, there must be N+1 vertex spans. 
@return false if the input data is detected to be invalid, in this case the patch is also cleared
```

<a id="sym-640065"></a>

## UE::Geometry::FQuadGridPatch::ReverseRows

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 64 · prototype

```
UE_API void UE::Geometry::FQuadGridPatch::ReverseRows()
```

[Разбор связанной реализации](symbols-0639.md#sym-638021)

Комментарий исходника

```
Reverse the order of the vertex/quad rows, ie "flip" vertically
```

<a id="sym-640066"></a>

## UE::Geometry::FQuadGridPatch::AppendQuadPatchRows

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 74 · prototype

```
UE_API bool UE::Geometry::FQuadGridPatch::AppendQuadPatchRows(FQuadGridPatch && NextPatch,bool bChecked)
```

[Разбор связанной реализации](symbols-0639.md#sym-638022)

Комментарий исходника

```
Append the rows of NextPatch to the rows of the current QuadGrid.
NextPatch must have the same number of vertex-columns as this Patch.
Requires that the last vertex-row of this Patch be the same as the first
vertex-row of NextPatch. 
@param bChecked if true, function verifies requirements and returns false if a mismatch is detected
@return true if append succeeded
```

<a id="sym-640067"></a>

## UE::Geometry::FQuadGridPatch::GetNumQuads

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 78 · function

```
int32 UE::Geometry::FQuadGridPatch::GetNumQuads() const
```

AST · строки 78–78

```
78 Возвращает (NumVertexRowsV-1) * (NumVertexColsU-1)
```

<a id="sym-640068"></a>

## UE::Geometry::FQuadGridPatch::GetAllTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 81 · prototype

```
UE_API void UE::Geometry::FQuadGridPatch::GetAllTriangles(TArray<int32> & AllTrianglesOut) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638023)

Комментарий исходника

```
@return a list of all the triangles in the grid
```

<a id="sym-640069"></a>

## UE::Geometry::FQuadGridPatch::EncodeRowColumnIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 86 · function

```
int32 UE::Geometry::FQuadGridPatch::EncodeRowColumnIndex(int32 Row,int32 Column) const
```

AST · строки 86–89

```
88 Возвращает (Row << 20) | Column
```

<a id="sym-640070"></a>

## UE::Geometry::FQuadGridPatch::DecodeRowColumnIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 93 · function

```
FIndex2i UE::Geometry::FQuadGridPatch::DecodeRowColumnIndex(int32 Encoded) const
```

AST · строки 93–96

```
95 Возвращает FIndex2i( (Encoded >> 20), Encoded & 0xFFFFF )
```

<a id="sym-640071"></a>

## UE::Geometry::FQuadGridPatch::GetQuadTriMappedToSpanIndices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 111 · prototype

```
UE_API FIndex3i UE::Geometry::FQuadGridPatch::GetQuadTriMappedToSpanIndices(const FDynamicMesh3 & Mesh,int QuadRow,int QuadIndex,int TriIndex) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638024)

Комментарий исходника

```
In cases like assigning UVs or Normals to a QuadGridPatch, we want to assign a unique element
to each of the vertices in the grid, and then generate "element triangles" that index into those
new elements. To do this we need to know the (row,column) pair ("Vertex Span Index") for each triangle vertex. 
This function returns a 3-tuple of vertex span indices for a given quad triangle.
The function EncodeRowColumnIndex() is used to map the (row,column) to a single integer, 
and callers can use DecodeRowColumnIndex() to recover the (row,column)

@param QuadRow the row of quads the requested triangle is in
@param QuadIndex the "column" index of the quad containing the request triangle
@param TriIndex the index of the triangle in the quad, only 0 and 1 are valid
@return tuple of encoded (row,column) vertex span indices, in the same ordering as the identified triangle
```

<a id="sym-640072"></a>

## UE::Geometry::FQuadGridPatch::ForEachQuad

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 117 · function

```
void UE::Geometry::FQuadGridPatch::ForEachQuad(TFunctionRef<void (int32 QuadRow,int32 QuadCol,FIndex2i QuadTris)> ApplyFunc) const
```

AST · строки 117–126

```
119 Цикл — for ( int32 Row = 0; Row < NumVertexRowsV-1; ++Row )
121   Цикл — for (int32 Column = 0; Column < NumVertexColsU - 1; ++Column)
123     Вызывает ApplyFunc(Row, Column, QuadTriangles[Row][Column])
```

<a id="sym-640073"></a>

## UE::Geometry::FQuadGridPatch::GetVertexColumn

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 131 · prototype

```
UE_API bool UE::Geometry::FQuadGridPatch::GetVertexColumn(int32 ColumnIndex,TArray<int32> & VerticesOut) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638025)

Комментарий исходника

```
Return vertices in specified Column
```

<a id="sym-640074"></a>

## UE::Geometry::FQuadGridPatch::FindColumnIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 136 · prototype

```
UE_API int32 UE::Geometry::FQuadGridPatch::FindColumnIndex(int32 VertexID) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638026)

Комментарий исходника

```
Find column that contains vertex, or InvalidID
```

<a id="sym-640075"></a>

## UE::Geometry::FQuadGridPatch::GetSubPatchByQuadRange

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 143 · prototype

```
UE_API void UE::Geometry::FQuadGridPatch::GetSubPatchByQuadRange(int StartQuadRow,int EndQuadRow,int StartQuadCol,int EndQuadCol,FQuadGridPatch & PatchOut) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638027)

Комментарий исходника

```
Construct a new QuadGridPatch that is a subset of the current QuadGridPatch
The values (Start|End)Quad(Row|Col) define the sub-patch, the values are inclusive,
so passing (1,2,1,2) defines a 2x2 quad patch
```

<a id="sym-640076"></a>

## UE::Geometry::FQuadGridPatch::SplitColumnsByPredicate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 150 · prototype

```
UE_API void UE::Geometry::FQuadGridPatch::SplitColumnsByPredicate(TFunctionRef<bool (int32 QuadColumn0,int32 QuadColumn1)> PredicateFunc,TArray<FQuadGridPatch> & SplitPatchesOut) const
```

Комментарий исходника

```
Split the Columns of the QuadGridPatch into new QuadGridPatches where the columns
are grouped via the PredicateFunc.
```

<a id="sym-640077"></a>

## UE::Geometry::FQuadGridPatch::GetQuadOpeningAngleDeg

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/QuadGridPatch.h, строка 162 · prototype

```
UE_API double UE::Geometry::FQuadGridPatch::GetQuadOpeningAngleDeg(const FDynamicMesh3 & Mesh,int32 Column0,int32 Column1,int32 Row) const
```

[Разбор связанной реализации](symbols-0639.md#sym-638029)

Комментарий исходника

```
Compute the opening angle between the two quads in Column0 and Column1 of the given Row.
This is based on the face normals of the two triangles connected to the edge between Column0 and Column1,
so any non-planarity of the quads is ignored.
@return unsigned opening angle in degrees in range [0,180], where 0 means quads are parallel
```

<a id="sym-640078"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::InitializeSourceMeshes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 120 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::InitializeSourceMeshes(const TArray<const FDynamicMesh3 * > & InputMeshSet)
```

[Разбор связанной реализации](symbols-0639.md#sym-638032)

Комментарий исходника

```
Initialize internal mesh sets. This also detects/caches the precise simple shape fits controlled
by bDetectSpheres/etc above, so those cannot be modified without calling InitializeSourceMeshes() again.
The TSharedPtrs are stored, rather than making a copy of the input meshes
@param bIsParallelSafe if true
```

<a id="sym-640079"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_AlignedBoxes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 130 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_AlignedBoxes(FSimpleShapeSet3d & ShapeSetOut)
```

[Разбор связанной реализации](symbols-0639.md#sym-638039)

Комментарий исходника

```
Fit containing axis-aligned boxes to each input mesh and store in ShapeSetOut
```

<a id="sym-640080"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_OrientedBoxes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 135 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_OrientedBoxes(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638041)

Комментарий исходника

```
Fit containing minimal-volume oriented boxes to each input mesh and store in ShapeSetOut
```

<a id="sym-640081"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_MinimalSpheres

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 140 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_MinimalSpheres(FSimpleShapeSet3d & ShapeSetOut)
```

[Разбор связанной реализации](symbols-0639.md#sym-638043)

Комментарий исходника

```
Fit containing minimal-volume spheres to each input mesh and store in ShapeSetOut
```

<a id="sym-640082"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_Capsules

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 146 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_Capsules(FSimpleShapeSet3d & ShapeSetOut)
```

[Разбор связанной реализации](symbols-0639.md#sym-638045)

Комментарий исходника

```
Fit containing approximate-minimum-volume capsules to each input mesh and store in ShapeSetOut
@warning the capsule is fit by first fitting a line to the vertices, and then containing the points, so the fit can deviate quite a bit from a truly "minimal" capsule
```

<a id="sym-640083"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_ConvexHulls

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 152 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_ConvexHulls(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638047)

Комментарий исходника

```
Calculate 3D Convex Hulls for each input mesh and store in ShapeSetOut.
Each convex hull is stored as a triangle mesh, and optionally simplified if bSimplifyHulls=true
```

<a id="sym-640084"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 158 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_ConvexHullDecompositions(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638049)

Комментарий исходника

```
Calculate multiple 3D Convex Hulls for each input mesh and store in ShapeSetOut.
Each convex hull is stored as a triangle mesh, and optionally simplified if bSimplifyHulls=true
```

<a id="sym-640085"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_ProjectedHulls

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 183 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_ProjectedHulls(FSimpleShapeSet3d & ShapeSetOut,EProjectedHullAxisMode AxisMode)
```

[Разбор связанной реализации](symbols-0639.md#sym-638052)

Комментарий исходника

```
Calculate Projected Convex Hulls for each input mesh and store in ShapeSetOut.
A Projected Hull is computed by first projecting all the mesh vertices to a plane, computing a 2D convex hull polygon,
and then sweeping the polygon in 3D to contain all the mesh vertices. The 2D convex hull polygons
are optionally simplified if bSimplifyHulls=true.
@param AxisMode which axis to use for the planar projection
```

<a id="sym-640086"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_LevelSets

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 185 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_LevelSets(FSimpleShapeSet3d & ShapeSetOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638054)

<a id="sym-640087"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::Generate_MinVolume

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 192 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::Generate_MinVolume(FSimpleShapeSet3d & ShapeSetOut)
```

[Разбор связанной реализации](symbols-0639.md#sym-638056)

Комментарий исходника

```
Fit containing axis-aligned box, oriented box, capsule, and sphere to each input mesh, and
store the one with smallest volume in ShapeSetOut
```

<a id="sym-640088"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::DetectAndCacheSimpleShapeType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 210 · prototype

```
UE_API void UE::Geometry::FMeshSimpleShapeApproximation::DetectAndCacheSimpleShapeType(const FDynamicMesh3 * SourceMesh,FSourceMeshCache & CacheOut)
```

[Разбор связанной реализации](symbols-0639.md#sym-638031)

<a id="sym-640089"></a>

## UE::Geometry::FMeshSimpleShapeApproximation::GetDetectedSimpleShape

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/MeshSimpleShapeApproximation.h, строка 211 · prototype

```
UE_API bool UE::Geometry::FMeshSimpleShapeApproximation::GetDetectedSimpleShape(const FSourceMeshCache & Cache,FSimpleShapeSet3d & ShapeSetOut,FCriticalSection & ShapeSetLock)
```

[Разбор связанной реализации](symbols-0639.md#sym-638034)

<a id="sym-640090"></a>

## UE::Geometry::IsSphereMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/ShapeDetection3.h, строка 24 · prototype

```
bool UE::Geometry::IsSphereMesh(const FDynamicMesh3 & Mesh,FSphere3d & SphereOut,double RelativeDeviationTol=0.025,double MaxAngleRangeDegrees=72)
```

[Разбор связанной реализации](symbols-0639.md#sym-638058)

Комментарий исходника

```
Detect if input Mesh is a meshed approximation of an analytic Sphere, and if so return best guess in SphereOut.
Fits a sphere to input points with several rounds of incremental improvement, then measures chordal deviation of edge midpoints.
@param RelativeDeviationTol Scaled by sphere diameter. The allowed difference in the distance from edge midpoints to the surface of the sphere vs the ideal distance for an edge of the same length.
@param MaxAngleRangeDegrees Maximum angle difference in vectors from center of sphere to the endpoints of any surface edge. Controls how coarsely tessellated a sphere can be before it is not considered a sphere.
@return true if mesh is a Sphere and SphereOut is initialized
```

<a id="sym-640091"></a>

## UE::Geometry::IsBoxMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/ShapeDetection3.h, строка 35 · prototype

```
bool UE::Geometry::IsBoxMesh(const FDynamicMesh3 & Mesh,FOrientedBox3d & BoxOut,double AngleToleranceDeg=0.1,double PlaneDistanceTolerance=1e-2)
```

[Разбор связанной реализации](symbols-0639.md#sym-638059)

Комментарий исходника

```
Detect if input Mesh is a meshed box, and if so return analytic box in BoxOut.
Clusters face planes, looking to find 6 unique planes with normals grouped into 3 opposite-direction pairs.
If this configuraiton is found, computing minimal box is trivial.
@param AngleToleranceDeg normals are allowed to deviate by this amount and still be considered coplanar
@param PlaneDistanceTolerance planes with the same normal are allowed to be this far apart and still be considered coplanar
@return true if mesh is a Box and BoxOut is initialized
```

<a id="sym-640092"></a>

## UE::Geometry::IsCapsuleMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/ShapeDetection3.h, строка 45 · prototype

```
bool UE::Geometry::IsCapsuleMesh(const FDynamicMesh3 & Mesh,FCapsule3d & CapsuleOut,double RelativeDeviationTol=0.025,double MaxAngleRangeDegrees=72)
```

[Разбор связанной реализации](symbols-0639.md#sym-638061)

Комментарий исходника

```
Detect if input Mesh is a meshed approximation of an analytic Capsule, and if so return best guess in CapsuleOut.
Fits a capsule to input points, then measures chordal deviation of edge midpoints.
@param RelativeDeviationTol Scaled by capsule diameter. The allowed difference in the distance from edge midpoints to the surface of the capsule vs the ideal distance for an edge of the same length.
@param MaxAngleRangeDegrees Maximum angle range an edge can cover over the cylinder or the spherical endcaps. Controls how coarsely tessellated a capsule can be before it is not considered a capsule.
@return true if mesh is a Capsule and CapsuleOut is initialized
```

<a id="sym-640093"></a>

## UE::Geometry::ENUM_CLASS_FLAGS

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 34 · prototype

```
UE::Geometry::ENUM_CLASS_FLAGS(ESimpleShapeType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-640094"></a>

## UE::Geometry::FSphereShape3d::FSphereShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 45 · prototype

```
UE::Geometry::FSphereShape3d::FSphereShape3d()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640095"></a>

## UE::Geometry::FSphereShape3d::FSphereShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 47 · function

```
UE::Geometry::FSphereShape3d::FSphereShape3d(const FSphere3d & SphereIn)
```

AST · строки 47–50

```
48 Инициализирует — : Sphere(SphereIn)
49 Пустое тело функции.
```

<a id="sym-640096"></a>

## UE::Geometry::FSphereShape3d::GetShapeType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 52 · function

```
ESimpleShapeType UE::Geometry::FSphereShape3d::GetShapeType() const
```

AST · строки 52–52

```
52 Возвращает ESimpleShapeType::Sphere
```

<a id="sym-640097"></a>

## UE::Geometry::FBoxShape3d::FBoxShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 63 · prototype

```
UE::Geometry::FBoxShape3d::FBoxShape3d()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640098"></a>

## UE::Geometry::FBoxShape3d::FBoxShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 65 · function

```
UE::Geometry::FBoxShape3d::FBoxShape3d(const FOrientedBox3d & BoxIn)
```

AST · строки 65–68

```
66 Инициализирует — : Box(BoxIn)
67 Пустое тело функции.
```

<a id="sym-640099"></a>

## UE::Geometry::FBoxShape3d::GetShapeType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 70 · function

```
ESimpleShapeType UE::Geometry::FBoxShape3d::GetShapeType() const
```

AST · строки 70–70

```
70 Возвращает ESimpleShapeType::Box
```

<a id="sym-640100"></a>

## UE::Geometry::FCapsuleShape3d::FCapsuleShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 81 · prototype

```
UE::Geometry::FCapsuleShape3d::FCapsuleShape3d()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640101"></a>

## UE::Geometry::FCapsuleShape3d::FCapsuleShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 83 · function

```
UE::Geometry::FCapsuleShape3d::FCapsuleShape3d(const FCapsule3d & CapsuleIn)
```

AST · строки 83–86

```
84 Инициализирует — : Capsule(CapsuleIn)
85 Пустое тело функции.
```

<a id="sym-640102"></a>

## UE::Geometry::FCapsuleShape3d::GetShapeType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 88 · function

```
ESimpleShapeType UE::Geometry::FCapsuleShape3d::GetShapeType() const
```

AST · строки 88–88

```
88 Возвращает ESimpleShapeType::Capsule
```

<a id="sym-640103"></a>

## UE::Geometry::FConvexShape3d::FConvexShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 99 · prototype

```
UE::Geometry::FConvexShape3d::FConvexShape3d()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640104"></a>

## UE::Geometry::FConvexShape3d::FConvexShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 101 · function

```
UE::Geometry::FConvexShape3d::FConvexShape3d(const FDynamicMesh3 & MeshIn)
```

AST · строки 101–104

```
102 Инициализирует — : Mesh(MeshIn)
103 Пустое тело функции.
```

<a id="sym-640105"></a>

## UE::Geometry::FConvexShape3d::FConvexShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 106 · function

```
UE::Geometry::FConvexShape3d::FConvexShape3d(FDynamicMesh3 && MeshIn)
```

AST · строки 106–109

```
107 Инициализирует — : Mesh(MoveTemp(MeshIn))
108 Пустое тело функции.
```

<a id="sym-640106"></a>

## UE::Geometry::FConvexShape3d::GetShapeType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 111 · function

```
ESimpleShapeType UE::Geometry::FConvexShape3d::GetShapeType() const
```

AST · строки 111–111

```
111 Возвращает ESimpleShapeType::Convex
```

<a id="sym-640107"></a>

## UE::Geometry::FLevelSetShape3d::FLevelSetShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 124 · prototype

```
UE::Geometry::FLevelSetShape3d::FLevelSetShape3d()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640108"></a>

## UE::Geometry::FLevelSetShape3d::FLevelSetShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 126 · function

```
UE::Geometry::FLevelSetShape3d::FLevelSetShape3d(const FTransform3d & GridTransform,const FDenseGrid3f & Grid,float CellSize)
```

AST · строки 126–131

```
126 Инициализирует — : GridTransform(GridTransform), Grid(Grid), CellSize(CellSize)
130 Пустое тело функции.
```

<a id="sym-640109"></a>

## UE::Geometry::FLevelSetShape3d::FLevelSetShape3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 133 · function

```
UE::Geometry::FLevelSetShape3d::FLevelSetShape3d(FTransform3d && GridTransform,FDenseGrid3f && Grid,float CellSize)
```

AST · строки 133–138

```
133 Инициализирует — : GridTransform(MoveTemp(GridTransform)), Grid(MoveTemp(Grid)), CellSize(CellSize)
137 Пустое тело функции.
```

<a id="sym-640110"></a>

## UE::Geometry::FLevelSetShape3d::GetShapeType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 140 · function

```
ESimpleShapeType UE::Geometry::FLevelSetShape3d::GetShapeType() const
```

AST · строки 140–140

```
140 Возвращает ESimpleShapeType::LevelSet
```

<a id="sym-640111"></a>

## UE::Geometry::FLevelSetShape3d::GetGridBox

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 142 · function

```
FOrientedBox3d UE::Geometry::FLevelSetShape3d::GetGridBox() const
```

AST · строки 142–148

```
144 Объявляет — const UE::Geometry::FVector3i& Dims = Grid.GetDimensions();
145 Объявляет — const FVector3d BoxExtents = (0.5 * CellSize) * FVector3d(Dims[0], Dims[1], Dims[2]);
146 Объявляет — const FFrame3d BoxFrame(GridTransform.GetTranslation(), GridTransform.GetRotation());
147 Возвращает FOrientedBox3d(BoxFrame, BoxExtents)
```

<a id="sym-640112"></a>

## UE::Geometry::FSimpleShapeSet3d::TotalElementsNum

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 165 · function

```
int32 UE::Geometry::FSimpleShapeSet3d::TotalElementsNum() const
```

AST · строки 165–165

```
165 Возвращает Spheres.Num() + Boxes.Num() + Capsules.Num() + Convexes.Num() + LevelSets.Num()
```

<a id="sym-640113"></a>

## UE::Geometry::FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 170 · prototype

```
UE_API void UE::Geometry::FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet)
```

[Разбор связанной реализации](symbols-0639.md#sym-638083)

Комментарий исходника

```
Append elements of another shape set
```

<a id="sym-640114"></a>

## UE::Geometry::FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 176 · prototype

```
UE_API void UE::Geometry::FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet,const FTransform3d & Transform)
```

[Разбор связанной реализации](symbols-0639.md#sym-638084)

Комментарий исходника

```
Append elements of another shape set with given transform applied
```

<a id="sym-640115"></a>

## UE::Geometry::FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 182 · prototype

```
UE_API void UE::Geometry::FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet,const TArray<FTransform3d> & TransformSequence)
```

[Разбор связанной реализации](symbols-0639.md#sym-638085)

Комментарий исходника

```
Append elements of another shape set with given transforms applied
```

<a id="sym-640116"></a>

## UE::Geometry::FSimpleShapeSet3d::Append

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 187 · prototype

```
UE_API void UE::Geometry::FSimpleShapeSet3d::Append(const FSimpleShapeSet3d & OtherShapeSet,const FTransformSequence3d & TransformSequence)
```

[Разбор связанной реализации](symbols-0639.md#sym-638086)

Комментарий исходника

```
Append elements of another shape set with given transforms applied
```

<a id="sym-640117"></a>

## UE::Geometry::FSimpleShapeSet3d::RemoveContainedGeometry

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 192 · prototype

```
UE_API void UE::Geometry::FSimpleShapeSet3d::RemoveContainedGeometry()
```

[Разбор связанной реализации](symbols-0639.md#sym-638074)

Комментарий исходника

```
Remove any of the elements that are fully contained in larger elements
```

<a id="sym-640118"></a>

## UE::Geometry::FSimpleShapeSet3d::FilterByVolume

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 197 · prototype

```
UE_API void UE::Geometry::FSimpleShapeSet3d::FilterByVolume(int32 MaximumCount)
```

[Разбор связанной реализации](symbols-0639.md#sym-638087)

Комментарий исходника

```
Sort the elements by volume and then discard all but the largest MaximumCount elements
```

<a id="sym-640119"></a>

## UE::Geometry::FSimpleShapeSet3d::MergeShapes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 212 · prototype

```
UE_API bool UE::Geometry::FSimpleShapeSet3d::MergeShapes(int32 MergeAboveCount,const FMergeShapesSettings & MergeSettings)
```

[Разбор связанной реализации](symbols-0639.md#sym-638089)

Комментарий исходника

```
Attempt to reduce the number of simple collision shapes by merging neighboring shapes, while still optionally protecting negative space
```

<a id="sym-640120"></a>

## UE::Geometry::FSimpleShapeSet3d::ApplyTransform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ShapeApproximation/SimpleShapeSet3.h, строка 217 · prototype

```
UE_API void UE::Geometry::FSimpleShapeSet3d::ApplyTransform(const FTransform3d & Transform)
```

[Разбор связанной реализации](symbols-0639.md#sym-638088)

Комментарий исходника

```
Transform shape elements. This will be a best-effort as if there is non-uniform scaling only Convexes can be transformed correctly
```

<a id="sym-640121"></a>

## UE::MeshDeformation::ConstructConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshDeformer.h, строка 59 · prototype

```
TUniquePtr<UE::Solvers::IConstrainedMeshSolver> UE::MeshDeformation::ConstructConstrainedMeshDeformer(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & DynamicMesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638098)

Комментарий исходника

```
Solves the linear system for p_vec

        ( Transpose(L) * L   + (0  0      )  ) p_vec = source_vec + ( 0              )
	  (                      (0 lambda^2)  )                      ( lambda^2 c_vec )

  where:  L := laplacian for the mesh,
          source_vec := Transpose(L)*L mesh_vertex_positions
          lambda := weights
          c_vec := constrained positions

Expected Use:

  // Create Deformation Solver from Mesh
  TUniquePtr<IConstrainedMeshSolver>  MeshDeformer = ConstructConstrainedMeshDeformer(ELaplacianWeightScheme::ClampedCotangent, DynamicMesh);

  // Add constraints.
  for..
  {
  	int32 VtxId = ..; double Weight = ..; FVector3d TargetPos = ..;  bool bPostFix = ...;
  	MeshDeformer->AddConstraint(VtxId, Weight, TargetPos, bPostFix);
  }

  // Solve for new mesh vertex locations
  TArray<FVector3d> PositionBuffer;
  MeshDeformer->Deform(PositionBuffer);

  // Update Mesh? for (int32 VtxId : DynamicMesh.VertexIndices()) DynamicMesh.SetVertex(VtxId, PositionBuffer[VtxId]);
  ...

  // Update constraint positions.
  for ..
  {
  	int32 VtxId = ..;  FVector3d TargetPos = ..; bool bPostFix = ...;
    MeshDeformer->UpdateConstraintPosition(VtxId, TargetPos, bPostFix);
  }

  // Solve for new vertex locations.
  MeshDeformer->Deform(PositionBuffer);
  // Update Mesh?
```

<a id="sym-640122"></a>

## UE::MeshDeformation::ConstructUniformConstrainedMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshDeformer.h, строка 88 · prototype

```
TUniquePtr<UE::Solvers::IConstrainedMeshSolver> UE::MeshDeformation::ConstructUniformConstrainedMeshDeformer(const FDynamicGraph3d & Graph)
```

Комментарий исходника

```
Construct a Mesh Deformer object for the given generic mesh that uses Biharmonic Laplacian Mesh Deformation 
to solve for the deformed vertex positions.

Similar to ConstructConstrainedMeshDeformer() however a uniform-weighted Laplacian is always used.
This allows for the solution of deformation problems on a more generic mesh type (triangles or faces are
not required.)
```

<a id="sym-640123"></a>

## UE::MeshDeformation::ConstructSoftMeshDeformer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshDeformer.h, строка 101 · prototype

```
TUniquePtr<UE::Solvers::IConstrainedLaplacianMeshSolver> UE::MeshDeformation::ConstructSoftMeshDeformer(const FDynamicMesh3 & DynamicMesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638100)

Комментарий исходника

```
Construct a Mesh Deformer object for the given mesh that uses Biharmonic Laplacian Mesh Deformation to solve
for the deformed vertex positions.

Similar to ConstructConstrainedMeshDeformer() however (1) a Voronoi-Area Weighted Clamped Cotangent Laplacian 
is always used and (2) the boundary positions are included in the system. This allows for the solution of
deformation problems where the boundary also moves, however it also means that constraints should be added
for all boundary vertices or the deformation may be unstable.
```

<a id="sym-640124"></a>

## UE::MeshDeformation::ConstructConstrainedMeshSmoother

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSmoother.h, строка 30 · prototype

```
TUniquePtr<UE::Solvers::IConstrainedMeshSolver> UE::MeshDeformation::ConstructConstrainedMeshSmoother(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & DynamicMesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638101)

Комментарий исходника

```
Solves the linear system for p_vec

        ( Transpose(L) * L   + (0  0      )  ) p_vec = ( 0              )
	  (                      (0 lambda^2)  )         ( lambda^2 c_vec )

  where:  L := laplacian for the mesh,
          lambda := weights
          c_vec := constrained positions

Expected Use: same as the ConstrainedMeshDeformer above.
```

<a id="sym-640125"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 8 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-640126"></a>

## UE::Solvers::IConstrainedMeshSolver::~IConstrainedMeshSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 23 · prototype

```
UE::Solvers::IConstrainedMeshSolver::~IConstrainedMeshSolver()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640127"></a>

## UE::Solvers::IConstrainedMeshSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 27 · prototype

```
void UE::Solvers::IConstrainedMeshSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector3d & Position,const bool bPostFix)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640128"></a>

## UE::Solvers::IConstrainedMeshSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 31 · prototype

```
bool UE::Solvers::IConstrainedMeshSolver::UpdateConstraintPosition(const int32 VtxId,const FVector3d & Position,const bool bPostFix)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640129"></a>

## UE::Solvers::IConstrainedMeshSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 35 · prototype

```
bool UE::Solvers::IConstrainedMeshSolver::UpdateConstraintWeight(const int32 VtxId,const double Weight)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640130"></a>

## UE::Solvers::IConstrainedMeshSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 38 · prototype

```
void UE::Solvers::IConstrainedMeshSolver::ClearConstraints()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640131"></a>

## UE::Solvers::IConstrainedMeshSolver::ClearConstraintWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 41 · prototype

```
void UE::Solvers::IConstrainedMeshSolver::ClearConstraintWeights()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640132"></a>

## UE::Solvers::IConstrainedMeshSolver::ClearConstraintPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 44 · prototype

```
void UE::Solvers::IConstrainedMeshSolver::ClearConstraintPositions()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640133"></a>

## UE::Solvers::IConstrainedMeshSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 48 · prototype

```
bool UE::Solvers::IConstrainedMeshSolver::IsConstrained(const int32 VtxId) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640134"></a>

## UE::Solvers::IConstrainedMeshSolver::Deform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 52 · prototype

```
bool UE::Solvers::IConstrainedMeshSolver::Deform(TArray<FVector3d> & PositionBuffer)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640135"></a>

## UE::Solvers::IConstrainedLaplacianMeshSolver::~IConstrainedLaplacianMeshSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 63 · prototype

```
UE::Solvers::IConstrainedLaplacianMeshSolver::~IConstrainedLaplacianMeshSolver()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640136"></a>

## UE::Solvers::IConstrainedLaplacianMeshSolver::UpdateLaplacianScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 66 · prototype

```
void UE::Solvers::IConstrainedLaplacianMeshSolver::UpdateLaplacianScale(double UniformScale)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640137"></a>

## UE::Solvers::IConstrainedMeshUVSolver::~IConstrainedMeshUVSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 77 · prototype

```
UE::Solvers::IConstrainedMeshUVSolver::~IConstrainedMeshUVSolver()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640138"></a>

## UE::Solvers::IConstrainedMeshUVSolver::AddConstraint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 81 · prototype

```
void UE::Solvers::IConstrainedMeshUVSolver::AddConstraint(const int32 VtxId,const double Weight,const FVector2d & Position,const bool bPostFix)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640139"></a>

## UE::Solvers::IConstrainedMeshUVSolver::UpdateConstraintPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 85 · prototype

```
bool UE::Solvers::IConstrainedMeshUVSolver::UpdateConstraintPosition(const int32 VtxId,const FVector2d & Position,const bool bPostFix)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640140"></a>

## UE::Solvers::IConstrainedMeshUVSolver::UpdateConstraintWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 89 · prototype

```
bool UE::Solvers::IConstrainedMeshUVSolver::UpdateConstraintWeight(const int32 VtxId,const double Weight)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640141"></a>

## UE::Solvers::IConstrainedMeshUVSolver::ClearConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 92 · prototype

```
void UE::Solvers::IConstrainedMeshUVSolver::ClearConstraints()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640142"></a>

## UE::Solvers::IConstrainedMeshUVSolver::IsConstrained

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 95 · prototype

```
bool UE::Solvers::IConstrainedMeshUVSolver::IsConstrained(const int32 VtxId) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640143"></a>

## UE::Solvers::IConstrainedMeshUVSolver::SolveUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/ConstrainedMeshSolver.h, строка 99 · prototype

```
bool UE::Solvers::IConstrainedMeshUVSolver::SolveUVs(const FDynamicMesh3 * DynamicMesh,TArray<FVector2d> & UVBuffer)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-640144"></a>

## UE::MeshDeformation::ConstructUniformLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 44 · prototype

```
void UE::MeshDeformation::ConstructUniformLaplacian(const MeshType & Mesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

[Разбор связанной реализации](symbols-0641.md#sym-640153)

Комментарий исходника

```
Construct a sparse matrix representation of a uniform weighted Laplacian.
The uniform weighted Laplacian is defined solely in terms of the connectivity
of the mesh.  Note, by construction this should be a symmetric matrix.

The mesh itself is assumed to have N interior vertices, and M boundary vertices.

Row i represents the Laplacian at vert_i, the non-zero entries correspond to
the incident one-ring vertices vert_j.

L_{ij} = 1                      if vert_j is in the one-ring of vert_i
L_{ii} = -Sum{ L_{ij}, j != i}


@param DynamicMesh        The triangle mesh
@param VertexMap          On return, Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param LaplacianInterior  On return, the laplacian operator that acts on the interior vertices: sparse  N x N matrix
@param LaplacianBoundary  On return, the portion of the operator that acts on the boundary vertices: sparse  N x M matrix

  LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts = Full Laplacian applied to interior vertices.
```

<a id="sym-640145"></a>

## UE::MeshDeformation::ConstructUmbrellaLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 72 · prototype

```
void UE::MeshDeformation::ConstructUmbrellaLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

[Разбор связанной реализации](symbols-0641.md#sym-640154)

Комментарий исходника

```
Construct a sparse matrix representation of an umbrella weighted Laplacian.
This Laplacian is defined solely in terms of the connectivity
of the mesh.  Note, there is no expectation that the resulting matrix will be symmetric.

The mesh itself is assumed to have N interior vertices, and M boundary vertices.

Row i represents the Laplacian at vert_i, the non-zero entries correspond to
the incident one-ring vertices vert_j.

L_{ij} = 1 / valence(of i)                      if vert_j is in the one-ring of vert_i
L_{ii} = -Sum{ L_{ij}, j != i} = -1


@param DynamicMesh        The triangle mesh
@param VertexMap          Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param LaplacianInterior  On return, the laplacian operator that acts on the interior vertices: sparse  N x N matrix
@param LaplacianBoundary  On return, the portion of the operator that acts on the boundary vertices: sparse  N x M matrix

  LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts = Full Laplacian applied to interior vertices.
```

<a id="sym-640146"></a>

## UE::MeshDeformation::ConstructValenceWeightedLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 98 · prototype

```
void UE::MeshDeformation::ConstructValenceWeightedLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

[Разбор связанной реализации](symbols-0641.md#sym-640155)

Комментарий исходника

```
Construct a sparse matrix representation of a valence-weighted Laplacian.
The valence weighted Laplacian is defined solely in terms of the connectivity
of the mesh.  Note, by construction this should be a symmetric matrix.

The mesh itself is assumed to have N interior vertices, and M boundary vertices.

Row i represents the Laplacian at vert_i, the non-zero entries correspond to
the incident one-ring vertices vert_j.

L_{ij} = 1/\sqrt(valence(i) + valence(j))   if vert_j is in the one-ring of vert_i
L_{ii} = -Sum{ L_{ij}, j != i}

@param DynamicMesh        The triangle mesh
@param VertexMap          Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param LaplacianInterior  On return, the laplacian operator that acts on the interior vertices: sparse  N x N matrix
@param LaplacianBoundary  On return, the portion of the operator that acts on the boundary vertices: sparse  N x M matrix

  LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts = Full Laplacian applied to interior vertices.
```

<a id="sym-640147"></a>

## UE::MeshDeformation::ConstructMeanValueWeightLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 117 · prototype

```
void UE::MeshDeformation::ConstructMeanValueWeightLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

[Разбор связанной реализации](symbols-0641.md#sym-640156)

Комментарий исходника

```
Construct a sparse matrix representation using a meanvalue-weighted  Laplacian.
NB: there is no reason to expect this to be a symmetric matrix.

The mesh itself is assumed to have N interior vertices, and M boundary vertices.

@param DynamicMesh        The triangle mesh
@param VertexMap          Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param LaplacianInterior  On return, the laplacian operator that acts on the interior vertices: sparse  N x N matrix
@param LaplacianBoundary  On return, the portion of the operator that acts on the boundary vertices: sparse  N x M matrix

  LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts = Full Laplacian applied to interior vertices.
```

<a id="sym-640148"></a>

## UE::MeshDeformation::ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 141 · prototype

```
void UE::MeshDeformation::ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & AreaMatrix,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

[Разбор связанной реализации](symbols-0641.md#sym-640157)

Комментарий исходника

```
Construct a sparse matrix representation using a cotangent-weighted  Laplacian.
but returns the result in two symmetric parts.

The mesh itself is assumed to have N interior vertices, and M boundary vertices.

 (AreaMatrix^{-1}) * L_hat  = Cotangent weighted Laplacian.


@param DynamicMesh        The triangle mesh
@param VertexMap          Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param AreaMatrix         On return, the mass matrix for the internal vertices.  sparse N x N matrix
@param LaplacianInterior  On return, the laplacian operator that acts on the interior vertices: sparse  N x N matrix - symmetric
@param LaplacianBoundary  On return, the portion of the operator that acts on the boundary vertices: sparse  N x M matrix

  AreaMatrix^{-1} * ( LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts) = Full Laplacian applied to interior vertices.
```

<a id="sym-640149"></a>

## UE::MeshDeformation::ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 166 · prototype

```
void UE::MeshDeformation::ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary,const bool bClampWeights)
```

[Разбор связанной реализации](symbols-0641.md#sym-640158)

Комментарий исходника

```
Construct a sparse matrix representation using a pre-multiplied cotangent-weighted Laplacian.
NB: there is no reason to expect this to be a symmetric matrix.

This computes the laplacian scaled by the average area A_ave:  ie.  LScaled =   A_ave/(2A_i) ( Cot alpha_ij + Cot beta_ij )

The mesh itself is assumed to have N interior vertices, and M boundary vertices.

@param DynamicMesh        The triangle mesh
@param VertexMap          Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param LaplacianInterior  On return, scaled laplacian operator that acts on the interior vertices: sparse  N x N matrix
@param LaplacianBoundary  On return, scaled portion of the operator that acts on the boundary vertices: sparse  N x M matrix
@param bClampAreas        Indicates if (A_ave / A_i) should be clamped to (0.5, 5) range.
                          in practice this is desirable when creating the biharmonic operator, but not the mean curvature flow operator

  LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts = Full Laplacian applied to interior vertices.
```

<a id="sym-640150"></a>

## UE::MeshDeformation::ConstructIDTCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 190 · prototype

```
void UE::MeshDeformation::ConstructIDTCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary,const bool bClampWeights)
```

[Разбор связанной реализации](symbols-0641.md#sym-640159)

Комментарий исходника

```
Construct a sparse matrix representation using a pre-multiplied cotangent-weighted Laplacian, using an intrinsic Delaunay mesh internally 
NB: there is no reason to expect this to be a symmetric matrix.

This computes the laplacian scaled by the average area A_ave:  ie.  LScaled =   A_ave/(2A_i) ( Cot alpha_ij + Cot beta_ij )

The mesh itself is assumed to have N interior vertices, and M boundary vertices.

@param DynamicMesh        The triangle mesh
@param VertexMap          Additional arrays used to map between vertexID and offset in a linear array (i.e. the row).
                          The vertices are ordered so that last M ( = VertexMap.NumBoundaryVerts() )  correspond to those on the boundary.
@param LaplacianInterior  On return, scaled laplacian operator that acts on the interior vertices: sparse  N x N matrix
@param LaplacianBoundary  On return, scaled portion of the operator that acts on the boundary vertices: sparse  N x M matrix
@param bClampAreas        Indicates if (A_ave / A_i) should be clamped to (0.5, 5) range.
                          in practice this is desirable when creating the biharmonic operator, but not the mean curvature flow operator

  LaplacianInterior * Vector_InteriorVerts + LaplacianBoundary * Vector_BoundaryVerts = Full Laplacian applied to interior vertices.
```

<a id="sym-640151"></a>

## UE::MeshDeformation::ConstructFullCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 234 · prototype

```
void UE::MeshDeformation::ConstructFullCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianMatrix,ECotangentWeightMode WeightMode=ECotangentWeightMode::ClampedMagnitude,ECotangentAreaMode AreaMode=ECotangentAreaMode::NoArea)
```

[Разбор связанной реализации](symbols-0641.md#sym-640160)

Комментарий исходника

```
Construct sparse Cotangent Laplacian matrix.
This variant combines the N interior and M boundary vertices into a single (N+M) matrix and does not do any special treatment of boundaries,
they just get standard Cotan weights

If you don't want to move the boundary vertices to the end, then initialize the VertexMap with bRemapBoundary 
set to false.


Example usage:

If you want to get the standard cotangent weight matrix for a mesh with no boundary reordering:

FDynamicMesh3 DynamicMesh;
const bool bRemapBoundary = false;
FVertexLinearization VertexMap(DynamicMesh, bRemapBoundary);
ConstructFullCotangentLaplacian(DynamicMesh, VertexMap, ECotangentWeightMode::Default, ECotangentAreaMode::NoArea);
```

<a id="sym-640152"></a>

## UE::MeshDeformation::ConstructFullIDTCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 244 · prototype

```
void UE::MeshDeformation::ConstructFullIDTCotangentLaplacian(const FDynamicMesh3 & Mesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianMatrix,ECotangentWeightMode WeightMode=ECotangentWeightMode::ClampedMagnitude,ECotangentAreaMode AreaMode=ECotangentAreaMode::NoArea)
```

[Разбор связанной реализации](symbols-0641.md#sym-640164)

Комментарий исходника

```
Use intrinsic Delaunay mesh to construct sparse Cotangent Laplacian matrix.
This variant combines the N interior and M boundary vertices into a single (N+M) matrix and does not do any special treatment of boundaries,
they just get standard Cotan weights.
```

<a id="sym-640153"></a>

## UE::MeshDeformation::ConstructUniformLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 265 · function

```
void UE::MeshDeformation::ConstructUniformLaplacian(const MeshType & Mesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

Границы Ctags · строки 265–310

```
271 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
272 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
273 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
274 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
275 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
278 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(Mesh, ToMeshV);
279 Вызывает LaplacianInterior.ReserveEntriesFunc(NumMatrixEntries)
283 Цикл — for (int32 i = 0; i < NumInteriorVerts; ++i)
285   Объявляет — const int32 VertId = ToMeshV[i];
286   Объявляет — RealType CenterWeight = RealType(0);
288   Вызывает checkSlow(!Mesh.IsBoundaryVertex(VertId))
290   Перебор — for (int32 NeighborVertId : Mesh.VtxVerticesItr(VertId))
292     Объявляет — const int32 j = ToIndex[NeighborVertId];
293     Объявляет — RealType NeighborWeight = RealType(1);
294     Обновляет CenterWeight операцией += с NeighborWeight
296     Если (j < NumInteriorVerts)
299       Вызывает LaplacianInterior.AddEntryFunc(i, j, NeighborWeight)
301     Иначе
303       Объявляет — int32 jBoundary = j - NumInteriorVerts;
304       Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, NeighborWeight)
308   Вызывает LaplacianInterior.AddEntryFunc(i, i, -CenterWeight)
```

<a id="sym-640154"></a>

## UE::MeshDeformation::ConstructUmbrellaLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 316 · function

```
void UE::MeshDeformation::ConstructUmbrellaLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

Границы Ctags · строки 316–372

```
321 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
322 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
323 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
324 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
325 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
328 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(DynamicMesh, ToMeshV);
329 Вызывает LaplacianInterior.ReserveEntriesFunc(NumMatrixEntries)
333 Объявляет — TArray<int32> OneRingSize;
335 Вызывает OneRingSize.SetNumUninitialized(NumVerts)
336 Цикл — for (int32 i = 0; i < NumVerts; ++i)
338   Объявляет — const int32 VertId = ToMeshV[i];
339   Записывает в OneRingSize[i] значение DynamicMesh.GetVtxEdgeCount(VertId)
345 Цикл — for (int32 i = 0; i < NumInteriorVerts; ++i)
347   Объявляет — const int32 VertId = ToMeshV[i];
348   Объявляет — const int32 Valence = OneRingSize[i];
349   Объявляет — RealType InvValence = (Valence != 0) ? (RealType)1.0 / RealType(Valence) : 0.;
351   Вызывает checkSlow(!DynamicMesh.IsBoundaryVertex(VertId))
353   Перебор — for (int32 NeighborVertId : DynamicMesh.VtxVerticesItr(VertId))
355     Объявляет — const int32 j = ToIndex[NeighborVertId];
358     Если (j < NumInteriorVerts)
360       Вызывает LaplacianInterior.AddEntryFunc(i, j, InvValence)
362     Иначе
364       Объявляет — int32 jBoundary = j - NumInteriorVerts;
365       Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, InvValence)
369   Вызывает LaplacianInterior.AddEntryFunc(i, i, -RealType(1))
```

<a id="sym-640155"></a>

## UE::MeshDeformation::ConstructValenceWeightedLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 381 · function

```
void UE::MeshDeformation::ConstructValenceWeightedLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

Границы Ctags · строки 381–437

```
385 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
386 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
387 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
388 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
389 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
392 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(DynamicMesh, ToMeshV);
393 Вызывает LaplacianInterior.ReserveEntriesFunc(NumMatrixEntries)
397 Объявляет — TArray<int32> OneRingSize;
399 Вызывает OneRingSize.SetNumUninitialized(NumVerts)
401 Цикл — for (int32 i = 0; i < NumVerts; ++i)
403   Объявляет — const int32 VertId = ToMeshV[i];
404   Записывает в OneRingSize[i] значение DynamicMesh.GetVtxEdgeCount(VertId)
409 Цикл — for (int32 i = 0; i < NumInteriorVerts; ++i)
411   Объявляет — const int32 VertId = ToMeshV[i];
412   Объявляет — const int32 IOneRingSize = OneRingSize[i];
414   Объявляет — RealType CenterWeight = RealType(0);
415   Перебор — for (int32 NeighborVertId : DynamicMesh.VtxVerticesItr(VertId))
417     Объявляет — const int32 j = ToIndex[NeighborVertId];
418     Объявляет — const int32 JOneRingSize = OneRingSize[j];
420     Объявляет — RealType NeighborWeight = RealType(1) / TMathUtil<RealType>::Sqrt(IOneRingSize + JOneRingSize);
421     Обновляет CenterWeight операцией += с NeighborWeight
423     Если (j < NumInteriorVerts)
426       Вызывает LaplacianInterior.AddEntryFunc(i, j, NeighborWeight)
428     Иначе
430       Объявляет — int32 jBoundary = j - NumInteriorVerts;
431       Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, NeighborWeight)
435   Вызывает LaplacianInterior.AddEntryFunc(i, i, -CenterWeight)
```

<a id="sym-640156"></a>

## UE::MeshDeformation::ConstructMeanValueWeightLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 443 · function

```
void UE::MeshDeformation::ConstructMeanValueWeightLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

Границы Ctags · строки 443–508

```
447 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
448 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
449 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
450 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
451 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
454 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(DynamicMesh, ToMeshV);
455 Вызывает LaplacianInterior.ReserveEntriesFunc(NumMatrixEntries)
458 Объявляет — FTriangleLinearization TriangleMap(DynamicMesh);
459 Объявляет — const TArray<int32>& ToMeshTri = TriangleMap.ToId();
460 Объявляет — const TArray<int32>& ToTriIdx = TriangleMap.ToIndex();
461 Объявляет — const int32 NumTris = TriangleMap.NumTris();
464 Объявляет — TArray<MeanValueTriangleData> TriangleDataArray;
465 Вызывает ConstructTriangleDataArray<MeanValueTriangleData>(DynamicMesh, TriangleMap, TriangleDataArray)
469 Цикл — for (int32 i = 0; i < NumInteriorVerts; ++i)
471   Объявляет — const int32 IVertId = ToMeshV[i];
472   Объявляет — double WeightII = 0.;
475   Перебор — for (int32 EdgeId : DynamicMesh.VtxEdgesItr(IVertId))
478     Объявляет — const FDynamicMesh3::FEdge Edge = DynamicMesh.GetEdge(EdgeId);
481     Объявляет — const int32 JVertId = (Edge.Vert[0] == IVertId) ? Edge.Vert[1] : Edge.Vert[0];
484     Объявляет — const int32 Tri0Idx = ToTriIdx[Edge.Tri[0]];
485     Объявляет — const auto& Tri0Data = TriangleDataArray[Tri0Idx];
486     Объявляет — double TanHalfAngleSum = Tri0Data.GetTanHalfAngle(IVertId);
487     Объявляет — double EdgeLength = FMathd::Max(1.e-5, Tri0Data.GetEdgeLength(EdgeId));
490     Обновляет TanHalfAngleSum операцией += с (Edge.Tri[1] != FDynamicMesh3::InvalidID) ? TriangleDataArray[ToTriIdx[Edge.Tri[1]]].GetTanHalfAngle(IVertId) : 0.
492     Объявляет — double WeightIJ = TanHalfAngleSum / EdgeLength;
493     Обновляет WeightII операцией += с WeightIJ
495     Объявляет — const int32 j = ToIndex[JVertId];
496     Если (j < NumInteriorVerts)
498       Вызывает LaplacianInterior.AddEntryFunc(i, j, (RealType)WeightIJ)
500     Иначе
502       Объявляет — int32 jBoundary = j - NumInteriorVerts;
503       Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, (RealType)WeightIJ)
506   Вызывает LaplacianInterior.AddEntryFunc(i, i, (RealType)-WeightII)
```

<a id="sym-640157"></a>

## UE::MeshDeformation::ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 515 · function

```
void UE::MeshDeformation::ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & AreaMatrix,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary)
```

Границы Ctags · строки 515–609

```
520 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
521 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
522 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
523 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
524 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
527 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(DynamicMesh, ToMeshV);
528 Вызывает LaplacianInterior.ReserveEntriesFunc(NumMatrixEntries)
531 Объявляет — FTriangleLinearization TriangleMap(DynamicMesh);
532 Объявляет — const TArray<int32>& ToMeshTri = TriangleMap.ToId();
533 Объявляет — const TArray<int32>& ToTriIdx = TriangleMap.ToIndex();
534 Объявляет — const int32 NumTris = TriangleMap.NumTris();
537 Вызывает AreaMatrix.ReserveEntriesFunc(NumVerts)
540 Объявляет — TArray<CotanTriangleData> CotangentTriangleDataArray;
541 Вызывает ConstructTriangleDataArray<CotanTriangleData>(DynamicMesh, TriangleMap, CotangentTriangleDataArray)
545 Цикл — for (int32 i = 0; i < NumInteriorVerts; ++i)
547   Объявляет — const int32 IVertId = ToMeshV[i];
550   Объявляет — double WeightArea = 0.;
551   Перебор — for (int32 TriId : DynamicMesh.VtxTrianglesItr(IVertId))
553     Объявляет — const int32 TriIdx = ToTriIdx[TriId];
554     Объявляет — const CotanTriangleData& TriData = CotangentTriangleDataArray[TriIdx];
557     Объявляет — const FIndex3i TriVertIds = DynamicMesh.GetTriangle(TriId);
560     Объявляет — int32 Offset = 0;
561     Цикл с условием — while (TriVertIds[Offset] != IVertId)
563       Операция — Offset++
564       Вызывает checkSlow(Offset < 3)
567     Обновляет WeightArea операцией += с TriData.VoronoiArea[Offset]
570   Объявляет — double WeightII = 0.;
573   Перебор — for (int32 EdgeId : DynamicMesh.VtxEdgesItr(IVertId))
576     Объявляет — const FDynamicMesh3::FEdge Edge = DynamicMesh.GetEdge(EdgeId);
580     Объявляет — const int32 JVertId = (Edge.Vert[0] == IVertId) ? Edge.Vert[1] : Edge.Vert[0];
582     Вызывает checkSlow(JVertId != IVertId)
585     Объявляет — const int32 Tri0Idx = ToTriIdx[Edge.Tri[0]];
586     Объявляет — const CotanTriangleData& Tri0Data = CotangentTriangleDataArray[Tri0Idx];
587     Объявляет — const double CotanAlpha = Tri0Data.GetOpposingCotangent(EdgeId);
590     Объявляет — const double CotanBeta = (Edge.Tri[1] != FDynamicMesh3::InvalidID) ? CotangentTriangleDataArray[ToTriIdx[Edge.Tri[1]]].GetOpposingCotangent(EdgeId) : 0.;
592     Объявляет — double WeightIJ = 0.5 * (CotanAlpha + CotanBeta);
593     Обновляет WeightII операцией += с WeightIJ
595     Объявляет — const int32 j = ToIndex[JVertId];
596     Если (j < NumInteriorVerts)
598       Вызывает LaplacianInterior.AddEntryFunc(i, j, (RealType)WeightIJ)
600     Иначе
602       Объявляет — int32 jBoundary = j - NumInteriorVerts;
603       Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, (RealType)WeightIJ)
606   Вызывает LaplacianInterior.AddEntryFunc(i, i, (RealType)-WeightII)
607   Вызывает AreaMatrix.AddEntryFunc(i, i, (RealType)WeightArea)
```

<a id="sym-640158"></a>

## UE::MeshDeformation::ConstructCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 616 · function

```
void UE::MeshDeformation::ConstructCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary,const bool bClampWeights)
```

Границы Ctags · строки 616–709

```
621 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
622 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
623 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
624 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
625 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
628 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(DynamicMesh, ToMeshV);
629 Вызывает LaplacianInterior.ReserveEntriesFunc(NumMatrixEntries)
632 Объявляет — FTriangleLinearization TriangleMap(DynamicMesh);
633 Объявляет — const TArray<int32>& ToMeshTri = TriangleMap.ToId();
634 Объявляет — const TArray<int32>& ToTriIdx = TriangleMap.ToIndex();
635 Объявляет — const int32 NumTris = TriangleMap.NumTris();
638 Объявляет — TArray<CotanTriangleData> CotangentTriangleDataArray;
639 Вызывает ConstructTriangleDataArray<CotanTriangleData>(DynamicMesh, TriangleMap, CotangentTriangleDataArray)
643 Цикл — for (int32 i = 0; i < NumInteriorVerts; ++i)
645   Объявляет — const int32 IVertId = ToMeshV[i];
648   Объявляет — double WeightArea = 0.;
649   Перебор — for (int32 TriId : DynamicMesh.VtxTrianglesItr(IVertId))
651     Объявляет — const int32 TriIdx = ToTriIdx[TriId];
652     Объявляет — const CotanTriangleData& TriData = CotangentTriangleDataArray[TriIdx];
655     Объявляет — const FIndex3i TriVertIds = DynamicMesh.GetTriangle(TriId);
658     Объявляет — int32 Offset = 0;
659     Цикл с условием — while (TriVertIds[Offset] != IVertId)
661       Операция — Offset++
662       Вызывает checkSlow(Offset < 3)
665     Обновляет WeightArea операцией += с TriData.VoronoiArea[Offset]
668   Объявляет — double WeightII = 0.;
671   Перебор — for (int32 EdgeId : DynamicMesh.VtxEdgesItr(IVertId))
674     Объявляет — const FDynamicMesh3::FEdge Edge = DynamicMesh.GetEdge(EdgeId);
677     Объявляет — const int32 JVertId = (Edge.Vert[0] == IVertId) ? Edge.Vert[1] : Edge.Vert[0];
678     Вызывает checkSlow(JVertId != IVertId)
681     Объявляет — const int32 Tri0Idx = ToTriIdx[Edge.Tri[0]];
682     Объявляет — const CotanTriangleData& Tri0Data = CotangentTriangleDataArray[Tri0Idx];
683     Объявляет — const double CotanAlpha = Tri0Data.GetOpposingCotangent(EdgeId);
686     Объявляет — const double CotanBeta = (Edge.Tri[1] != FDynamicMesh3::InvalidID) ? CotangentTriangleDataArray[ToTriIdx[Edge.Tri[1]]].GetOpposingCotangent(EdgeId) : 0.;
688     Объявляет — double WeightIJ = 0.5 * (CotanAlpha + CotanBeta);
689     Если (bClampWeights)
691       Записывает в WeightIJ значение FMathd::Clamp(WeightIJ, -1.e5 * WeightArea, 1.e5 * WeightArea)
694     Обновляет WeightII операцией += с WeightIJ
696     Объявляет — const int32 j = ToIndex[JVertId];
697     Если (j < NumInteriorVerts)
699       Вызывает LaplacianInterior.AddEntryFunc(i, j, (RealType)(WeightIJ / WeightArea))
701     Иначе
703       Объявляет — int32 jBoundary = j - NumInteriorVerts;
704       Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, (RealType)(WeightIJ / WeightArea))
707   Вызывает LaplacianInterior.AddEntryFunc(i, i, (RealType)(-WeightII / WeightArea))
```

<a id="sym-640159"></a>

## UE::MeshDeformation::ConstructIDTCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 712 · function

```
void UE::MeshDeformation::ConstructIDTCotangentLaplacian(const FDynamicMesh3 & DynamicMesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianInterior,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianBoundary,const bool bClampWeights)
```

Границы Ctags · строки 712–850

```
717 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
718 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
719 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
720 Объявляет — const int32 NumBoundaryVerts = VertexMap.NumBoundaryVerts();
721 Объявляет — const int32 NumInteriorVerts = NumVerts - NumBoundaryVerts;
724 Объявляет — UE::Geometry::FSimpleIntrinsicEdgeFlipMesh IntrinsicMesh(DynamicMesh);
726 Объявляет — TSet<int32> Uncorrected;
727 Объявляет — const int32 NumFlips = UE::Geometry::FlipToDelaunay(IntrinsicMesh, Uncorrected);
730 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(IntrinsicMesh, ToMeshV);
731 Вызывает LaplacianInterior.ReserveEntriesFunc(NumMatrixEntries)
734 Объявляет — TArray<double> EdgeCotanWeights;
736 Объявляет — const int32 MaxEID = IntrinsicMesh.MaxEdgeID();
737 Вызывает EdgeCotanWeights.AddZeroed(MaxEID)
738 Цикл — for (int32 EdgeId = 0; EdgeId < MaxEID; ++EdgeId)
740   Если (!IntrinsicMesh.IsEdge(EdgeId))
742     Переходит к следующей итерации — continue;
744   Объявляет — const double CTWeight = IntrinsicMesh.EdgeCotanWeight(EdgeId);
745   Записывает в EdgeCotanWeights[EdgeId] значение FMathd::Max(0., CTWeight)
751 Цикл — for (int32 i = 0; i < NumInteriorVerts; ++i)
753   Объявляет — const int32 IVertId = ToMeshV[i];
758   Объявляет — double WeightArea = 0.0;
759   Объявляет — bool bUseUniform = false;
761   Перебор — for (int32 EdgeId : IntrinsicMesh.VtxEdgesItr(IVertId))
764     Объявляет — const double EdgeLength = IntrinsicMesh.GetEdgeLength(EdgeId);
765     Объявляет — const double CTWeight = EdgeCotanWeights[EdgeId];
766     Объявляет — const double CTWeightLSqr = CTWeight * EdgeLength * EdgeLength;
768     Если (Uncorrected.Contains(EdgeId))
770       Записывает в bUseUniform значение true
773     Обновляет WeightArea операцией += с CTWeightLSqr
775   Обновляет WeightArea операцией *= с 0.25
776   Записывает в WeightArea значение FMathd::Max(WeightArea, 1.e-5)
779   Объявляет — double WeightII = 0.;
781   Если (bUseUniform)
784     Перебор — for (int32 EdgeId : IntrinsicMesh.VtxEdgesItr(IVertId))
787       Объявляет — const FIndex2i EdgeV = IntrinsicMesh.GetEdgeV(EdgeId);
789       Объявляет — const int32 JVertId = (EdgeV[0] == IVertId) ? EdgeV[1] : EdgeV[0];
790       Объявляет — const int32 j = ToIndex[JVertId];
792       Объявляет — double WeightIJ = 1.;
793       Обновляет WeightII операцией += с WeightIJ
795       Если (j < NumInteriorVerts)
797         Вызывает LaplacianInterior.AddEntryFunc(i, j, (RealType)(WeightIJ))
799       Иначе
801         Объявляет — int32 jBoundary = j - NumInteriorVerts;
802         Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, (RealType)(WeightIJ))
805     Вызывает LaplacianInterior.AddEntryFunc(i, i, (RealType)(-WeightII))
807   Иначе
811     Перебор — for (int32 EdgeId : IntrinsicMesh.VtxEdgesItr(IVertId))
814       Объявляет — const FIndex2i EdgeV = IntrinsicMesh.GetEdgeV(EdgeId);
816       Если (EdgeV.A == EdgeV.B)
818         Переходит к следующей итерации — continue;
821       Объявляет — double WeightIJ = EdgeCotanWeights[EdgeId];
822       Если (bClampWeights)
824         Записывает в WeightIJ значение FMathd::Clamp(WeightIJ, -1.e5 * WeightArea, 1.e5 * WeightArea)
827       Объявляет — double Weight = (WeightIJ / WeightArea);
828       Обновляет WeightII операцией += с Weight
831       Объявляет — const int32 JVertId = (EdgeV[0] == IVertId) ? EdgeV[1] : EdgeV[0];
832       Объявляет — const int32 j = ToIndex[JVertId];
834       Если (j < NumInteriorVerts)
836         Вызывает LaplacianInterior.AddEntryFunc(i, j, (RealType)(Weight))
838       Иначе
840         Объявляет — int32 jBoundary = j - NumInteriorVerts;
841         Вызывает LaplacianBoundary.AddEntryFunc(i, jBoundary, (RealType)(Weight))
846     Вызывает LaplacianInterior.AddEntryFunc(i, i, (RealType)(-WeightII))
```

<a id="sym-640160"></a>

## UE::MeshDeformation::ConstructFullCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 855 · function

```
void UE::MeshDeformation::ConstructFullCotangentLaplacian(const FDynamicMesh3 & Mesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianMatrix,ECotangentWeightMode WeightMode,ECotangentAreaMode AreaMode)
```

Границы Ctags · строки 855–979

```
860 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
861 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
862 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
866 Объявляет — FTriangleLinearization TriangleMap(Mesh);
867 Объявляет — const TArray<int32>& ToTriIdx = TriangleMap.ToIndex();
868 Объявляет — const int32 NumTris = TriangleMap.NumTris();
870 Объявляет — const int32 NumTasks = FMath::Clamp(FTaskGraphInterface::Get().GetNumWorkerThreads()/2, 1, NumVerts);
871 Объявляет — constexpr int32 MinVerticesByTask = 60;
872 Объявляет — const int32 VerticesByTask = FMath::Max(FMath::DivideAndRoundUp(NumVerts, NumTasks), MinVerticesByTask);
873 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp(NumVerts, VerticesByTask);
874 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
875 Вызывает PendingTasks.Reserve(NumBatches+1)
877 Объявляет — UE::Tasks::FTask FirstPendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [&Mesh, &ToMeshV, &LaplacianMatrix]() { // pre-allocate space when possible const int32 NumMatrixEntries = ComputeNumMatrixElements(Mesh, ToMeshV); LaplacianMatrix.ReserveEntriesFunc(NumMatrixEntries); });
883 Вызывает PendingTasks.Add(FirstPendingTask)
886 Объявляет — TArray<CotanTriangleData> CotangentTriangleDataArray;
887 Вызывает ConstructTriangleDataArray<CotanTriangleData>(Mesh, TriangleMap, CotangentTriangleDataArray)
890 Операция — using MatrixEntry = typename UE::Solvers::TSparseMatrixAssembler<RealType>::FTupleData;
891 Объявляет — TArray<TArray<MatrixEntry>> TriplesBatches;
892 Вызывает TriplesBatches.SetNum(NumBatches)
894 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
896   Объявляет — const int32 StartIndex = BatchIndex * VerticesByTask;
897   Объявляет — int32 EndIndex = (BatchIndex + 1) * VerticesByTask;
898   Записывает в EndIndex значение BatchIndex == NumBatches - 1 ? FMath::Min(NumVerts, EndIndex) : EndIndex
900   Объявляет — TArray<MatrixEntry>& TriplesBatch = TriplesBatches[BatchIndex];
902   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, &ToMeshV, &ToIndex, &ToTriIdx, &CotangentTriangleDataArray, &Mesh, AreaMode, WeightMode, &TriplesBatch, &LaplacianMatrix]() { // Construct Laplacian Matrix: loop over verts constructing the corresponding matrix row. for (int32 i = StartIndex; i < EndIndex; ++i) { const int32 IVertId = ToMeshV[i]; // I - the row double WeightArea = 1.0; if (AreaMode == ECotangentAreaMode::VoronoiArea) { WeightArea = 0.0; Mesh.EnumerateVertexTriangles(IVertId, [&](int32 TriId) { const int32 TriIdx = ToTriIdx[TriId]; const CotanTriangleData& TriData = CotangentTriangleDataArray[TriIdx]; const FIndex3i TriVertIds = Mesh.GetTriangle(TriId); int32 TriVertIndex = IndexUtil::FindTriIndex(IVertId, TriVertIds); WeightArea += TriData.VoronoiArea[TriVertIndex]; }); } double WeightII = 0.; // accumulate to equal and opposite the sum of the neighbor weights for (int32 EdgeId : Mesh.VtxEdgesItr(IVertId)) { const FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EdgeId); // the other vert in the edge - identifies the matrix column const int32 JVertId = (Edge.Vert[0] == IVertId) ? Edge.Vert[1] : Edge.Vert[0]; // J - the column // Get the cotangents for this edge. const int32 Tri0Idx = ToTriIdx[Edge.Tri[0]]; const CotanTriangleData& Tri0Data = CotangentTriangleDataArray[Tri0Idx]; double CotanAlpha = Tri0Data.GetOpposingCotangent(EdgeId); // The second triangle will be invalid if this is an edge! double CotanBeta = (Edge.Tri[1] != FDynamicMesh3::InvalidID) ? CotangentTriangleDataArray[ToTriIdx[Edge.Tri[1]]].GetOpposingCotangent(EdgeId) : 0.0; if (WeightMode == ECotangentWeightMode::TriangleArea) { CotanAlpha /= Tri0Data.Area; if (Edge.Tri[1] != FDynamicMesh3::InvalidID) { const CotanTriangleData& Tri1Data = CotangentTriangleDataArray[ToTriIdx[Edge.Tri[1]]]; CotanBeta /= Tri1Data.Area; } } // do not need to multiply by 0.5 here... //double WeightIJ = 0.5 * (CotanAlpha + CotanBeta); double WeightIJ = (CotanAlpha + CotanBeta); if (WeightMode == ECotangentWeightMode::ClampedMagnitude) { WeightIJ = FMathd::Clamp(WeightIJ, -1.e5 * WeightArea, 1.e5 * WeightArea); } WeightII += WeightIJ; const int32 j = ToIndex[JVertId]; TriplesBatch.Emplace(i, j, (RealType)(WeightIJ / WeightArea)); } TriplesBatch.Emplace(i, i, (RealType)(-WeightII / WeightArea)); } });
969   Вызывает PendingTasks.Add(PendingTask)
972 Вызывает UE::Tasks::Wait(PendingTasks)
974 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
976   Объявляет — TArray <MatrixEntry>& Triplets = TriplesBatches[BatchIndex];
977   Вызывает LaplacianMatrix.AddEntriesFunc(Triplets.GetData(), Triplets.Num())
```

<a id="sym-640161"></a>

## UE::MeshDeformation::ConstructFullCotangentLaplacian::__anon275c7dbd0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 878 · function

```
UE::MeshDeformation::ConstructFullCotangentLaplacian::__anon275c7dbd0102()
```

Лямбда AST · строки 878–882

```
877 Захват лямбды — [&Mesh, &ToMeshV, &LaplacianMatrix]
880 Объявляет — const int32 NumMatrixEntries = ComputeNumMatrixElements(Mesh, ToMeshV);
881 Вызывает LaplacianMatrix.ReserveEntriesFunc(NumMatrixEntries)
```

<a id="sym-640162"></a>

## UE::MeshDeformation::ConstructFullCotangentLaplacian::__anon275c7dbd0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 904 · function

```
UE::MeshDeformation::ConstructFullCotangentLaplacian::__anon275c7dbd0202()
```

Лямбда AST · строки 904–968

```
902 Захват лямбды — [StartIndex, EndIndex, &ToMeshV, &ToIndex, &ToTriIdx, &CotangentTriangleDataArray, &Mesh, AreaMode, WeightMode, &TriplesBatch, &LaplacianMatrix]
906 Цикл — for (int32 i = StartIndex; i < EndIndex; ++i)
908   Объявляет — const int32 IVertId = ToMeshV[i];
910   Объявляет — double WeightArea = 1.0;
911   Если (AreaMode == ECotangentAreaMode::VoronoiArea)
913     Записывает в WeightArea значение 0.0
914     Вызывает Mesh.EnumerateVertexTriangles(IVertId, [&](int32 TriId) { const int32 TriIdx = ToTriIdx[TriId]; const CotanTriangleData& TriData = CotangentTriangleDataArray[TriIdx]; const FIndex3i TriVertIds = Mesh.GetTriangle(TriId); int32 TriVertIndex = IndexUtil::FindTriIndex(IVertId, TriVertIds); WeightArea += TriData.VoronoiArea[TriVertIndex]; })
923   Объявляет — double WeightII = 0.;
925   Перебор — for (int32 EdgeId : Mesh.VtxEdgesItr(IVertId))
927     Объявляет — const FDynamicMesh3::FEdge Edge = Mesh.GetEdge(EdgeId);
930     Объявляет — const int32 JVertId = (Edge.Vert[0] == IVertId) ? Edge.Vert[1] : Edge.Vert[0];
933     Объявляет — const int32 Tri0Idx = ToTriIdx[Edge.Tri[0]];
934     Объявляет — const CotanTriangleData& Tri0Data = CotangentTriangleDataArray[Tri0Idx];
935     Объявляет — double CotanAlpha = Tri0Data.GetOpposingCotangent(EdgeId);
938     Объявляет — double CotanBeta = (Edge.Tri[1] != FDynamicMesh3::InvalidID) ? CotangentTriangleDataArray[ToTriIdx[Edge.Tri[1]]].GetOpposingCotangent(EdgeId) : 0.0;
940     Если (WeightMode == ECotangentWeightMode::TriangleArea)
942       Обновляет CotanAlpha операцией /= с Tri0Data.Area
944       Если (Edge.Tri[1] != FDynamicMesh3::InvalidID)
946         Объявляет — const CotanTriangleData& Tri1Data = CotangentTriangleDataArray[ToTriIdx[Edge.Tri[1]]];
947         Обновляет CotanBeta операцией /= с Tri1Data.Area
953     Объявляет — double WeightIJ = (CotanAlpha + CotanBeta);
955     Если (WeightMode == ECotangentWeightMode::ClampedMagnitude)
957       Записывает в WeightIJ значение FMathd::Clamp(WeightIJ, -1.e5 * WeightArea, 1.e5 * WeightArea)
960     Обновляет WeightII операцией += с WeightIJ
962     Объявляет — const int32 j = ToIndex[JVertId];
964     Вызывает TriplesBatch.Emplace(i, j, (RealType)(WeightIJ / WeightArea))
966   Вызывает TriplesBatch.Emplace(i, i, (RealType)(-WeightII / WeightArea))
```

<a id="sym-640163"></a>

## UE::MeshDeformation::ConstructFullCotangentLaplacian::__anon275c7dbd0202::__anon275c7dbd0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 914 · function

```
UE::MeshDeformation::ConstructFullCotangentLaplacian::__anon275c7dbd0202::__anon275c7dbd0302(int32 TriId)
```

Лямбда AST · строки 914–920

```
914 Захват лямбды — [&]
915 Объявляет — const int32 TriIdx = ToTriIdx[TriId];
916 Объявляет — const CotanTriangleData& TriData = CotangentTriangleDataArray[TriIdx];
917 Объявляет — const FIndex3i TriVertIds = Mesh.GetTriangle(TriId);
918 Объявляет — int32 TriVertIndex = IndexUtil::FindTriIndex(IVertId, TriVertIds);
919 Обновляет WeightArea операцией += с TriData.VoronoiArea[TriVertIndex]
```

<a id="sym-640164"></a>

## UE::MeshDeformation::ConstructFullIDTCotangentLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/LaplacianMatrixAssembly.h, строка 983 · function

```
void UE::MeshDeformation::ConstructFullIDTCotangentLaplacian(const FDynamicMesh3 & Mesh,const FVertexLinearization & VertexMap,UE::Solvers::TSparseMatrixAssembler<RealType> & LaplacianMatrix,ECotangentWeightMode WeightMode,ECotangentAreaMode AreaMode)
```

Границы Ctags · строки 983–1076

```
988 Объявляет — const TArray<int32>& ToMeshV = VertexMap.ToId();
989 Объявляет — const TArray<int32>& ToIndex = VertexMap.ToIndex();
990 Объявляет — const int32 NumVerts = VertexMap.NumVerts();
993 Объявляет — UE::Geometry::FSimpleIntrinsicEdgeFlipMesh IntrinsicMesh(Mesh);
994 Объявляет — TSet<int32> Uncorrected;
995 Объявляет — const int32 NumFlips = UE::Geometry::FlipToDelaunay(IntrinsicMesh, Uncorrected);
998 Объявляет — int32 NumMatrixEntries = ComputeNumMatrixElements(IntrinsicMesh, ToMeshV);
999 Вызывает LaplacianMatrix.ReserveEntriesFunc(NumMatrixEntries)
1002 Объявляет — TArray<double> EdgeCotanWeights;
1004 Объявляет — const int32 MaxEID = IntrinsicMesh.MaxEdgeID();
1005 Вызывает EdgeCotanWeights.AddUninitialized(MaxEID)
1007 Цикл — for (int32 e = 0; e < MaxEID; ++e)
1009   Если (!IntrinsicMesh.IsEdge(e))
1011     Переходит к следующей итерации — continue;
1013   Записывает в EdgeCotanWeights[e] значение IntrinsicMesh.EdgeCotanWeight(e)
1018 Цикл — for (int32 i = 0; i < NumVerts; ++i)
1020   Объявляет — const int32 IVertId = ToMeshV[i];
1022   Объявляет — bool bUseUniform = false;
1023   Объявляет — double WeightArea = 1.0;
1024   Если (AreaMode == ECotangentAreaMode::VoronoiArea)
1028     Записывает в WeightArea значение 0.0
1029     Перебор — for (int32 EdgeId : IntrinsicMesh.VtxEdgesItr(IVertId))
1031       Объявляет — const double EdgeLength = IntrinsicMesh.GetEdgeLength(EdgeId);
1032       Объявляет — const double CTWeight = EdgeCotanWeights[EdgeId];
1033       Объявляет — const double CTWeightLSqr = CTWeight * EdgeLength * EdgeLength;
1035       Если (Uncorrected.Contains(EdgeId) || CTWeightLSqr < 1.e-1)
1037         Записывает в bUseUniform значение true
1040       Обновляет WeightArea операцией += с CTWeightLSqr
1042     Обновляет WeightArea операцией *= с 0.25
1044   Если (bUseUniform)
1046     Записывает в WeightArea значение 1.0
1049   Объявляет — double WeightII = 0.;
1051   Перебор — for (int32 EdgeId : IntrinsicMesh.VtxEdgesItr(IVertId))
1053     Объявляет — const FIndex2i EdgeV = IntrinsicMesh.GetEdgeV(EdgeId);
1054     Если (EdgeV.A == EdgeV.B)
1056       Переходит к следующей итерации — continue;
1059     Объявляет — const int32 JVertId = (EdgeV[0] == IVertId) ? EdgeV[1] : EdgeV[0];
1061     Объявляет — double WeightIJ = (bUseUniform) ? 1. : EdgeCotanWeights[EdgeId];
1063     Если (WeightMode == ECotangentWeightMode::ClampedMagnitude)
1065       Записывает в WeightIJ значение FMathd::Clamp(WeightIJ, -1.e5 * WeightArea, 1.e5 * WeightArea)
1068     Объявляет — double Weight = WeightIJ / WeightArea;
1069     Обновляет WeightII операцией += с Weight
1071     Объявляет — const int32 j = ToIndex[JVertId];
1072     Вызывает LaplacianMatrix.AddEntryFunc(i, j, (RealType)(Weight))
1074   Вызывает LaplacianMatrix.AddEntryFunc(i, i, (RealType)(-WeightII))
```

<a id="sym-640165"></a>

## LaplacianSchemeName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLaplacian.h, строка 35 · prototype

```
FString LaplacianSchemeName(const ELaplacianWeightScheme Scheme)
```

[Разбор связанной реализации](symbols-0639.md#sym-638421)

Комментарий исходника

```
Utility to map the enum names for debuging etc.
```

<a id="sym-640166"></a>

## bIsSymmetricLaplacian

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLaplacian.h, строка 41 · prototype

```
bool bIsSymmetricLaplacian(const ELaplacianWeightScheme Scheme)
```

[Разбор связанной реализации](symbols-0639.md#sym-638422)

Комментарий исходника

```
@return true if Laplacian scheme produces a symmetric matrix
```

<a id="sym-640167"></a>

## UE::Geometry::FVertexLinearization::FVertexLinearization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 25 · prototype

```
UE::Geometry::FVertexLinearization::FVertexLinearization()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640168"></a>

## UE::Geometry::FVertexLinearization::FVertexLinearization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 33 · function

```
UE::Geometry::FVertexLinearization::FVertexLinearization(const MeshType & Mesh,bool bRemapBoundary=true)
```

Передаёт управление Reset с аргументами Mesh, bRemapBoundary. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Reset(Mesh, bRemapBoundary)
```

<a id="sym-640169"></a>

## UE::Geometry::FVertexLinearization::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 39 · function

```
void UE::Geometry::FVertexLinearization::Reset(const MeshType & Mesh,bool bRemapBoundary=true)
```

AST · строки 39–48

```
41 Вызывает Empty()
42 Вызывает FElementLinearization::Populate(Mesh.MaxVertexID(), Mesh.VertexCount(), Mesh.VertexIndicesItr())
44 Если (bRemapBoundary)
46   Вызывает RemapBoundaryVerts(Mesh)
```

<a id="sym-640170"></a>

## UE::Geometry::FVertexLinearization::NumVerts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 50 · function

```
int32 UE::Geometry::FVertexLinearization::NumVerts() const
```

Возвращает результат FElementLinearization::NumIds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FElementLinearization::NumIds()
```

<a id="sym-640171"></a>

## UE::Geometry::FVertexLinearization::NumBoundaryVerts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 52 · function

```
int32 UE::Geometry::FVertexLinearization::NumBoundaryVerts() const
```

AST · строки 52–52

```
52 Возвращает NumBndryVerts
```

<a id="sym-640172"></a>

## UE::Geometry::FVertexLinearization::RemapBoundaryVerts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 58 · function

```
void UE::Geometry::FVertexLinearization::RemapBoundaryVerts(const MeshType & DynamicMesh)
```

AST · строки 58–103

```
60 Объявляет — int32 VertCount = NumVerts();
63 Объявляет — TArray<int32> BoundaryVertIds;
64 Объявляет — TArray<int32> TmpToIdMap;
65 Вызывает TmpToIdMap.Reserve(VertCount)
66 Цикл — for (int32 i = 0, I = ToIdMap.Num(); i < I; ++i)
68   Объявляет — int32 VtxId = ToIdMap[i];
71   Объявляет — bool bEmptyOneRing = DynamicMesh.GetVtxEdgeCount(VtxId) < 1;
73   Если (bEmptyOneRing || DynamicMesh.IsBoundaryVertex(VtxId))
75     Вызывает BoundaryVertIds.Add(VtxId)
77   Иначе
79     Вызывает TmpToIdMap.Add(VtxId)
84 Записывает в NumBndryVerts значение BoundaryVertIds.Num()
88 Вызывает TmpToIdMap.Append(BoundaryVertIds)
91 Цикл — for (int32 i = 0, I = ToIndexMap.Num(); i < I; ++i)
93   Записывает в ToIndexMap[i] значение FDynamicMesh3::InvalidID
95 Цикл — for (int32 i = 0, I = TmpToIdMap.Num(); i < I; ++i)
97   Объявляет — int32 Id = TmpToIdMap[i];
98   Записывает в ToIndexMap[Id] значение i
102 Вызывает Swap(TmpToIdMap, ToIdMap)
```

<a id="sym-640173"></a>

## UE::Geometry::FVertexLinearization::FVertexLinearization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 107 · prototype

```
UE::Geometry::FVertexLinearization::FVertexLinearization(const FVertexLinearization &)
```

Реализация для этой записи пока не установлена.

<a id="sym-640174"></a>

## UE::Geometry::FTriangleLinearization::FTriangleLinearization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 121 · prototype

```
UE::Geometry::FTriangleLinearization::FTriangleLinearization()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640175"></a>

## UE::Geometry::FTriangleLinearization::FTriangleLinearization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 123 · function

```
UE::Geometry::FTriangleLinearization::FTriangleLinearization(const FDynamicMesh3 & DynamicMesh)
```

Передаёт управление Reset с аргументами DynamicMesh. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Reset(DynamicMesh)
```

<a id="sym-640176"></a>

## UE::Geometry::FTriangleLinearization::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 128 · function

```
void UE::Geometry::FTriangleLinearization::Reset(const FDynamicMesh3 & DynamicMesh)
```

AST · строки 128–132

```
130 Вызывает Empty()
131 Вызывает FElementLinearization::Populate(DynamicMesh.MaxTriangleID(), DynamicMesh.TriangleCount(), DynamicMesh.TriangleIndicesItr())
```

<a id="sym-640177"></a>

## UE::Geometry::FTriangleLinearization::NumTris

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 134 · function

```
int32 UE::Geometry::FTriangleLinearization::NumTris() const
```

Возвращает результат FElementLinearization::NumIds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает FElementLinearization::NumIds()
```

<a id="sym-640178"></a>

## UE::Geometry::FTriangleLinearization::FTriangleLinearization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshLinearization.h, строка 138 · prototype

```
UE::Geometry::FTriangleLinearization::FTriangleLinearization(const FTriangleLinearization &)
```

Реализация для этой записи пока не установлена.

<a id="sym-640179"></a>

## UE::MeshDeformation::ConstructNaturalConformalParamSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshParameterizationSolvers.h, строка 20 · prototype

```
TUniquePtr<UE::Solvers::IConstrainedMeshUVSolver> UE::MeshDeformation::ConstructNaturalConformalParamSolver(const FDynamicMesh3 & DynamicMesh)
```

[Разбор связанной реализации](symbols-0639.md#sym-638423)

Комментарий исходника

```
Create solver for the Least Squares Conformal UV Parameterization for this mesh.
@warning Assumption is that mesh is a single connected component.
```

<a id="sym-640180"></a>

## UE::MeshDeformation::ConstructSpectralConformalParamSolver

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshParameterizationSolvers.h, строка 26 · prototype

```
TUniquePtr<UE::Solvers::IConstrainedMeshUVSolver> UE::MeshDeformation::ConstructSpectralConformalParamSolver(const FDynamicMesh3 & DynamicMesh,bool bPreserveIrregularity)
```

[Разбор связанной реализации](symbols-0639.md#sym-638424)

Комментарий исходника

```
Create solver for the Spectral Conformal UV Parameterization for this mesh.
@warning Assumption is that mesh is a single connected component.
```

<a id="sym-640181"></a>

## UE::MeshDeformation::ComputeSmoothing_BiHarmonic

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshSmoothing.h, строка 40 · prototype

```
void UE::MeshDeformation::ComputeSmoothing_BiHarmonic(const ELaplacianWeightScheme WeightingScheme,const FDynamicMesh3 & OriginalMesh,const double Speed,const double Weight,const int32 NumIterations,TArray<FVector3d> & PositionArray,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638425)

Комментарий исходника

```
This is equivalent to taking a single backward Euler time step of bi-harmonic diffusion
where L is the Laplacian (Del^2) , and L^T L is an approximation of the Del^4.

dp/dt = - k*k L^T L[p]

p^{n+1} + dt * k * k L^TL [p^{n+1}] = p^{n}

re-write as
L^TL[p^{n+1}] + weight * weight p^{n+1} = weight * weight p^{n}
with
weight = 1 / (k * Sqrt[dt] )

The result is returned in the PositionArray
Note: if canceled using the optional FProgressCancel, the results may be in an unusable state.
```

<a id="sym-640182"></a>

## UE::MeshDeformation::ComputeSmoothing_ImplicitBiHarmonicPCG

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshSmoothing.h, строка 43 · prototype

```
void UE::MeshDeformation::ComputeSmoothing_ImplicitBiHarmonicPCG(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & OriginalMesh,const double Speed,const double Weight,const int32 MaxIterations,TArray<FVector3d> & PositionArray)
```

[Разбор связанной реализации](symbols-0639.md#sym-638426)

<a id="sym-640183"></a>

## UE::MeshDeformation::ComputeSmoothing_Diffusion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshSmoothing.h, строка 58 · prototype

```
void UE::MeshDeformation::ComputeSmoothing_Diffusion(const ELaplacianWeightScheme WeightScheme,const FDynamicMesh3 & OriginalMesh,bool bForwardEuler,const double Speed,double Weight,const int32 NumIterations,TArray<FVector3d> & PositionArray,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0639.md#sym-638427)

Комментарий исходника

```
This is equivalent to forward or backward Euler time steps of the diffusion equation

dp/dt = L[p]

p^{n+1} = p^{n} + dt L[p^{n}]

with dt = Speed / Max(|w_ii|)

here w_ii are the diagonal values of L
Note: if canceled using the optional FProgressCancel, the results may be in an unusable state.
```

<a id="sym-640184"></a>

## UE::MeshDeformation::ComputeSmoothing_Forward

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/MeshSmoothing.h, строка 74 · prototype

```
void UE::MeshDeformation::ComputeSmoothing_Forward(bool bUniformWeightScheme,bool bSmoothBoundary,const FDynamicMesh3 & OriginalMesh,TFunctionRef<double (int VID,bool bBoundary)> GetSmoothingAlpha,const int32 NumIterations,TArray<FVector3d> & PositionArray,class FProgressCancel * Progress=nullptr)
```

Комментарий исходника

```
Simple iterative smoothing with an optional weight map
Each iteration Lerps towards the weighted neighbor centroid by the GetSmoothingAlpha amount

@param bUniformWeightScheme If true, uses uniform weights for centroid; else uses cotan weights
@param bSmoothBoundary If true, boundary vertices are smoothed (toward the centroid of neighboring boundary vertices); else boundary is fixed
@param OriginalMesh The source mesh, used for topology
@param GetSmoothingAlpha The amount to lerp each vertex towards the centroid, per iteration
@param NumIterations Number of iterations to smooth
@param PositionsArray Vertex positions (input and output)
@param Progress An optional interrupter that can terminate the iterations, leaving the results in an unusable state.
```

<a id="sym-640185"></a>

## UE::MeshDeformation::ComputeNumMatrixElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 20 · function

```
int32 UE::MeshDeformation::ComputeNumMatrixElements(const MeshT & DynamicMesh,const TArray<int32> & ToVtxId)
```

AST · строки 20–45

```
22 Объявляет — const int32 NumVerts = ToVtxId.Num();
23 Объявляет — TArray<int32> OneRingSize;
25 Вызывает OneRingSize.SetNumUninitialized(NumVerts)
27 Цикл — for (int32 i = 0; i < NumVerts; ++i)
29   Объявляет — const int32 VertId = ToVtxId[i];
30   Записывает в OneRingSize[i] значение DynamicMesh.GetVtxEdgeCount(VertId)
35 Объявляет — int32 NumMatrixEntries = 0;
37 Цикл — for (int32 i = 0; i < NumVerts; ++i)
39   Обновляет NumMatrixEntries операцией += с 1 + OneRingSize[i]
44 Возвращает NumMatrixEntries
```

<a id="sym-640186"></a>

## UE::MeshDeformation::CotanTriangleData::CotanTriangleData

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 58 · prototype

```
UE::MeshDeformation::CotanTriangleData::CotanTriangleData()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640187"></a>

## UE::MeshDeformation::CotanTriangleData::CotanTriangleData

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 60 · function

```
UE::MeshDeformation::CotanTriangleData::CotanTriangleData(const FDynamicMesh3 & DynamicMesh,int32 TriId)
```

Передаёт управление Initialize с аргументами DynamicMesh, TriId. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Initialize(DynamicMesh, TriId)
```

<a id="sym-640188"></a>

## UE::MeshDeformation::CotanTriangleData::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 65 · prototype

```
UE_API void UE::MeshDeformation::CotanTriangleData::Initialize(const FDynamicMesh3 & DynamicMesh,int32 SrcTriId)
```

[Разбор связанной реализации](symbols-0639.md#sym-638436)

<a id="sym-640189"></a>

## UE::MeshDeformation::CotanTriangleData::GetLocalEdgeIdx

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 67 · function

```
int32 UE::MeshDeformation::CotanTriangleData::GetLocalEdgeIdx(const int32 DynamicsMeshEdgeId) const
```

AST · строки 67–83

```
69 Объявляет — int32 Result = -1;
70 Если (DynamicsMeshEdgeId == OppositeEdge[0])
72   Записывает в Result значение 0
74 Иначе
74   Если (DynamicsMeshEdgeId == OppositeEdge[1])
76     Записывает в Result значение 1
78   Иначе
78     Если (DynamicsMeshEdgeId == OppositeEdge[2])
80       Записывает в Result значение 2
82 Возвращает Result
```

<a id="sym-640190"></a>

## UE::MeshDeformation::CotanTriangleData::GetOpposingCotangent

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 91 · function

```
double UE::MeshDeformation::CotanTriangleData::GetOpposingCotangent(const int32 DynamicsMeshEdgeId,bool & bValid) const
```

AST · строки 91–104

```
94 Объявляет — double OpposingCotangent = -1.;
95 Записывает в bValid значение false
96 Объявляет — int32 LocalEdgeIdx = GetLocalEdgeIdx(DynamicsMeshEdgeId);
97 Если (LocalEdgeIdx > -1)
99   Записывает в OpposingCotangent значение Cotangent[LocalEdgeIdx]
100   Записывает в bValid значение true
103 Возвращает OpposingCotangent
```

<a id="sym-640191"></a>

## UE::MeshDeformation::CotanTriangleData::GetOpposingCotangent

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 106 · function

```
double UE::MeshDeformation::CotanTriangleData::GetOpposingCotangent(const int32 DynamicsMeshEdgeId) const
```

AST · строки 106–112

```
108 Объявляет — bool bValid;
109 Объявляет — double OpposingCotangent = GetOpposingCotangent(DynamicsMeshEdgeId, bValid);
110 Вызывает checkSlow(bValid)
111 Возвращает OpposingCotangent
```

<a id="sym-640192"></a>

## UE::MeshDeformation::CotanTriangleData::bIsObtuse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 114 · function

```
bool UE::MeshDeformation::CotanTriangleData::bIsObtuse() const
```

AST · строки 114–117

```
116 Возвращает (Cotangent[0] < 0.f || Cotangent[1] < 0.f || Cotangent[2] < 0.f)
```

<a id="sym-640193"></a>

## UE::MeshDeformation::MeanValueTriangleData::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 160 · prototype

```
UE_API void UE::MeshDeformation::MeanValueTriangleData::Initialize(const FDynamicMesh3 & DynamicMesh,int32 SrcTriId)
```

[Разбор связанной реализации](symbols-0639.md#sym-638437)

<a id="sym-640194"></a>

## UE::MeshDeformation::MeanValueTriangleData::GetTanHalfAngle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 163 · function

```
double UE::MeshDeformation::MeanValueTriangleData::GetTanHalfAngle(int32 VtxId) const
```

AST · строки 163–174

```
165 Объявляет — int32 Offset = 0;
167 Цикл с условием — while (VtxId != TriVtxIds[Offset])
169   Операция — Offset++
170   Вызывает checkSlow(Offset < 3)
173 Возвращает TanHalfAngle[Offset]
```

<a id="sym-640195"></a>

## UE::MeshDeformation::MeanValueTriangleData::GetEdgeLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 177 · function

```
double UE::MeshDeformation::MeanValueTriangleData::GetEdgeLength(int32 EdgeId) const
```

AST · строки 177–188

```
179 Объявляет — int32 Offset = 0;
181 Цикл с условием — while (EdgeId != TriEdgeIds[Offset])
183   Операция — Offset++
184   Вызывает checkSlow(Offset < 3)
187 Возвращает EdgeLength[Offset]
```

<a id="sym-640196"></a>

## UE::MeshDeformation::ConstructTriangleDataArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 208 · function

```
void UE::MeshDeformation::ConstructTriangleDataArray(const FDynamicMesh3 & DynamicMesh,const FTriangleLinearization & TriangleLinearization,TArray<TriangleDataType> & TriangleDataArray)
```

AST · строки 208–241

```
210 Объявляет — const int32 NumTris = TriangleLinearization.NumTris();
211 Вызывает TriangleDataArray.SetNumUninitialized(NumTris)
213 Объявляет — const auto& ToTriId = TriangleLinearization.ToId();
215 Объявляет — const int32 NumTasks = FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads()/2, NumTris), 1);
216 Объявляет — constexpr int32 MinTrianglesByTask = 60;
217 Объявляет — const int32 TrianglesByTask = FMath::Max(FMath::Max(FMath::DivideAndRoundUp(NumTris, NumTasks), MinTrianglesByTask), 1);
218 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp(NumTris, TrianglesByTask);
219 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
220 Вызывает PendingTasks.Reserve(NumBatches)
221 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
223   Объявляет — const int32 StartIndex = BatchIndex * TrianglesByTask;
224   Объявляет — int32 EndIndex = (BatchIndex + 1) * TrianglesByTask;
225   Записывает в EndIndex значение BatchIndex == NumBatches - 1 ? FMath::Min(NumTris, EndIndex) : EndIndex
227   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, &ToTriId, &TriangleDataArray, &DynamicMesh]() { for (int32 i = StartIndex; i < EndIndex; ++i) { // Current triangle const int32 TriId = ToTriId[i]; // Compute all the geometric data needed for this triangle. TriangleDataArray[i].Initialize(DynamicMesh, TriId); } });
238   Вызывает PendingTasks.Add(PendingTask)
240 Вызывает UE::Tasks::Wait(PendingTasks)
```

<a id="sym-640197"></a>

## UE::MeshDeformation::ConstructTriangleDataArray::__anon47ec1b7a0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 228 · function

```
UE::MeshDeformation::ConstructTriangleDataArray::__anon47ec1b7a0102()
```

Лямбда AST · строки 228–237

```
227 Захват лямбды — [StartIndex, EndIndex, &ToTriId, &TriangleDataArray, &DynamicMesh]
229 Цикл — for (int32 i = StartIndex; i < EndIndex; ++i)
232   Объявляет — const int32 TriId = ToTriId[i];
235   Вызывает TriangleDataArray[i].Initialize(DynamicMesh, TriId)
```

<a id="sym-640198"></a>

## UE::MeshDeformation::ConstructEdgeCotanWeightsDataArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Solvers/PrecomputedMeshWeightData.h, строка 248 · prototype

```
void UE::MeshDeformation::ConstructEdgeCotanWeightsDataArray(const FDynamicMesh3 & Mesh,TArray<double> & EdgeWeightsDataArray,double ClampMin=-1.e5,double ClampMax=1.e5)
```

[Разбор связанной реализации](symbols-0639.md#sym-638438)

Комментарий исходника

```
@return Edge cotanget weights.
@todo Add an option to return the weights computed on an intrinsic mesh.
```

<a id="sym-640199"></a>

## UE::Geometry::FSubRegionRemesher::FSubRegionRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 72 · function

```
UE::Geometry::FSubRegionRemesher::FSubRegionRemesher(FDynamicMesh3 * Mesh)
```

AST · строки 72–77

```
72 Инициализирует — : FRemesher(Mesh)
74 Записывает в VertexControlF значение [this](int vid) { return this->VertexFilter(vid); }
```

<a id="sym-640200"></a>

## UE::Geometry::FSubRegionRemesher::FSubRegionRemesher::__anon86e3572f0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 74 · function

```
UE::Geometry::FSubRegionRemesher::FSubRegionRemesher::__anon86e3572f0102(int vid)
```

Лямбда AST · строки 74–76

```
74 Захват лямбды — [this]
75 Возвращает this->VertexFilter(vid)
```

<a id="sym-640201"></a>

## UE::Geometry::FSubRegionRemesher::~FSubRegionRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 80 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FSubRegionRemesher::~FSubRegionRemesher()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-640202"></a>

## UE::Geometry::FSubRegionRemesher::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 83 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Geometry::FSubRegionRemesher::Reset()
```

AST · строки 83–92

```
85 Вызывает VertexROI.Reset()
86 Вызывает EdgeROI.Reset()
87 Вызывает TriangleROI.Reset()
88 Вызывает Edges.Reset()
89 Вызывает RemovedLastPassTris.Reset()
90 Записывает в CurEdge значение -1
91 Записывает в LastUpdateROICounter значение LastRemeshPassCounter = 0
```

<a id="sym-640203"></a>

## UE::Geometry::FSubRegionRemesher::SetInitialVertexROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 95 · function

```
void UE::Geometry::FSubRegionRemesher::SetInitialVertexROI(const TSet<int> & Vertices)
```

Выполняет присваивание VertexROI из Vertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в VertexROI значение Vertices
```

<a id="sym-640204"></a>

## UE::Geometry::FSubRegionRemesher::SetInitialVertexROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 100 · function

```
void UE::Geometry::FSubRegionRemesher::SetInitialVertexROI(TSet<int> && Vertices)
```

AST · строки 100–103

```
102 Записывает в VertexROI значение MoveTemp(Vertices)
```

<a id="sym-640205"></a>

## UE::Geometry::FSubRegionRemesher::SetInitialVertexROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 105 · function

```
void UE::Geometry::FSubRegionRemesher::SetInitialVertexROI(const TArray<int> & Vertices)
```

AST · строки 105–113

```
107 Вызывает VertexROI.Reset()
108 Вызывает VertexROI.Reserve(Vertices.Num())
109 Перебор — for (int32 tid : Vertices)
111   Вызывает VertexROI.Add(tid)
```

<a id="sym-640206"></a>

## UE::Geometry::FSubRegionRemesher::InitializeFromVertexROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 119 · function

```
void UE::Geometry::FSubRegionRemesher::InitializeFromVertexROI()
```

AST · строки 119–162

```
121 Объявляет — const FDynamicMesh3* UseMesh = GetMesh();
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeFromVertexROI_1Init)
125 Вызывает EdgeROI.Reset()
126 Вызывает TriangleROI.Reset()
129 Перебор — for (int VertIdx : VertexROI)
131   Вызывает UseMesh->EnumerateVertexEdges(VertIdx, [this, UseMesh, VertIdx](int32 eid) { FIndex2i EdgeV = UseMesh->GetEdgeV(eid); int32 OtherVid = IndexUtil::FindEdgeOtherVertex(EdgeV, VertIdx); if (VertexROI.Contains(OtherVid)) { EdgeROI.Add(eid); } })
141 Вызывает UpdateROI()
145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitializeFromVertexROI_4Triangles)
150 Вызывает InitialROITriangles.Initialize(UseMesh->MaxTriangleID())
151 Перебор — for (int vid : VertexROI)
153   Вызывает UseMesh->EnumerateVertexEdges(vid, [this](int32 eid) { FIndex2i EdgeT = Mesh->GetEdgeT(eid); InitialROITriangles.Add(EdgeT.A); if (EdgeT.B != IndexConstants::InvalidID) InitialROITriangles.Add(EdgeT.B); })
160 Вызывает InitialROITriangles.Collect(TriangleROI)
```

<a id="sym-640207"></a>

## UE::Geometry::FSubRegionRemesher::InitializeFromVertexROI::__anon86e3572f0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 132 · function

```
UE::Geometry::FSubRegionRemesher::InitializeFromVertexROI::__anon86e3572f0202(int32 eid)
```

Лямбда AST · строки 132–139

```
131 Захват лямбды — [this, UseMesh, VertIdx]
133 Объявляет — FIndex2i EdgeV = UseMesh->GetEdgeV(eid);
134 Объявляет — int32 OtherVid = IndexUtil::FindEdgeOtherVertex(EdgeV, VertIdx);
135 Если (VertexROI.Contains(OtherVid))
137   Вызывает EdgeROI.Add(eid)
```

<a id="sym-640208"></a>

## UE::Geometry::FSubRegionRemesher::InitializeFromVertexROI::__anon86e3572f0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 154 · function

```
UE::Geometry::FSubRegionRemesher::InitializeFromVertexROI::__anon86e3572f0302(int32 eid)
```

Лямбда AST · строки 154–158

```
153 Захват лямбды — [this]
155 Объявляет — FIndex2i EdgeT = Mesh->GetEdgeT(eid);
156 Вызывает InitialROITriangles.Add(EdgeT.A)
157 Если (EdgeT.B != IndexConstants::InvalidID)
157   Вызывает InitialROITriangles.Add(EdgeT.B)
```

<a id="sym-640209"></a>

## UE::Geometry::FSubRegionRemesher::InitializeFromTriangleROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 164 · function

```
void UE::Geometry::FSubRegionRemesher::InitializeFromTriangleROI(const TSet<int> & InTriangleROI)
```

AST · строки 164–182

```
166 Вызывает EdgeROI.Reset()
167 Вызывает VertexROI.Reset()
168 Записывает в TriangleROI значение InTriangleROI
170 Перебор — for (int TriangleIndex : TriangleROI)
172   Объявляет — FIndex3i Vertices = Mesh->GetTriangle(TriangleIndex);
173   Вызывает VertexROI.Add(Vertices[0])
174   Вызывает VertexROI.Add(Vertices[1])
175   Вызывает VertexROI.Add(Vertices[2])
177   Объявляет — FIndex3i TriEdges = Mesh->GetTriEdges(TriangleIndex);
178   Вызывает EdgeROI.Add(TriEdges[0])
179   Вызывает EdgeROI.Add(TriEdges[1])
180   Вызывает EdgeROI.Add(TriEdges[2])
```

<a id="sym-640210"></a>

## UE::Geometry::FSubRegionRemesher::UpdateROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 188 · function

```
void UE::Geometry::FSubRegionRemesher::UpdateROI()
```

AST · строки 188–196

```
190 Вызывает Edges.Reset(EdgeROI.Num())
191 Перебор — for (int eid : EdgeROI)
193   Вызывает Edges.Add(eid)
195 Операция — LastUpdateROICounter++
```

<a id="sym-640211"></a>

## UE::Geometry::FSubRegionRemesher::BeginTrackRemovedTrisInPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 201 · function

```
void UE::Geometry::FSubRegionRemesher::BeginTrackRemovedTrisInPass()
```

AST · строки 201–205

```
203 Вызывает RemovedLastPassTris.Reset()
204 Записывает в bTrackRemoved значение true
```

<a id="sym-640212"></a>

## UE::Geometry::FSubRegionRemesher::EndTrackRemovedTrisInPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 211 · function

```
const TSet<int32> & UE::Geometry::FSubRegionRemesher::EndTrackRemovedTrisInPass()
```

Границы Ctags · строки 211–215

```
213 Записывает в bTrackRemoved значение false
214 Возвращает RemovedLastPassTris
```

<a id="sym-640213"></a>

## UE::Geometry::FSubRegionRemesher::BasicRemeshPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 222 · function

```
void UE::Geometry::FSubRegionRemesher::BasicRemeshPass()
```

AST · строки 222–228

```
224 Вызывает check(LastRemeshPassCounter != LastUpdateROICounter)
225 Записывает в LastRemeshPassCounter значение LastUpdateROICounter
227 Вызывает FRemesher::BasicRemeshPass()
```

<a id="sym-640214"></a>

## UE::Geometry::FSubRegionRemesher::SaveActiveROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 236 · function

```
void UE::Geometry::FSubRegionRemesher::SaveActiveROI(FDynamicMeshChangeTracker * Change)
```

AST · строки 236–242

```
238 Перебор — for (int tid : TriangleROI)
240   Вызывает Change->SaveTriangle(tid, true)
```

<a id="sym-640215"></a>

## UE::Geometry::FSubRegionRemesher::GetCurrentVertexROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 247 · function

```
const TSet<int> & UE::Geometry::FSubRegionRemesher::GetCurrentVertexROI() const
```

Границы Ctags · строки 247–250

```
249 Возвращает VertexROI
```

<a id="sym-640216"></a>

## UE::Geometry::FSubRegionRemesher::GetCurrentTriangleROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 255 · function

```
const TSet<int> & UE::Geometry::FSubRegionRemesher::GetCurrentTriangleROI() const
```

Границы Ctags · строки 255–258

```
257 Возвращает TriangleROI
```

<a id="sym-640217"></a>

## UE::Geometry::FSubRegionRemesher::GetCurrentEdgeROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 263 · function

```
const TSet<int> & UE::Geometry::FSubRegionRemesher::GetCurrentEdgeROI() const
```

Границы Ctags · строки 263–266

```
265 Возвращает EdgeROI
```

<a id="sym-640218"></a>

## UE::Geometry::FSubRegionRemesher::GetCurrentEdgeArray

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 272 · function

```
const TArray<int> & UE::Geometry::FSubRegionRemesher::GetCurrentEdgeArray() const
```

Границы Ctags · строки 272–275

```
274 Возвращает Edges
```

<a id="sym-640219"></a>

## UE::Geometry::FSubRegionRemesher::ExtractFinalTriangleROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 284 · function

```
TSet<int> && UE::Geometry::FSubRegionRemesher::ExtractFinalTriangleROI()
```

Границы Ctags · строки 284–289

```
286 Вызывает EdgeROI.Reset()
287 Вызывает VertexROI.Reset()
288 Возвращает MoveTemp(TriangleROI)
```

<a id="sym-640220"></a>

## UE::Geometry::FSubRegionRemesher::StartEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 296 · function

```
int UE::Geometry::FSubRegionRemesher::StartEdges()
```

AST · строки 296–300

```
298 Записывает в CurEdge значение 0
299 Возвращает (Edges.Num() > 0) ? Edges[CurEdge] : IndexConstants::InvalidID
```

<a id="sym-640221"></a>

## UE::Geometry::FSubRegionRemesher::GetNextEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 302 · function

```
int UE::Geometry::FSubRegionRemesher::GetNextEdge(int CurEdgeID,bool & bDone)
```

AST · строки 302–321

```
304 Операция — CurEdge++
306 Цикл с условием — while ((CurEdge < Edges.Num()) && (!EdgeROI.Contains(Edges[CurEdge]))) // EdgeROI may have lost some edges due to earlier operations
308   Операция — ++CurEdge
311 Если (CurEdge >= Edges.Num())
313   Записывает в bDone значение true
314   Возвращает -1
316 Иначе
318   Записывает в bDone значение false
319   Возвращает Edges[CurEdge]
```

<a id="sym-640222"></a>

## UE::Geometry::FSubRegionRemesher::OnEdgeSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 326 · function

```
void UE::Geometry::FSubRegionRemesher::OnEdgeSplit(int EdgeID,int VertexA,int VertexB,const FDynamicMesh3::FEdgeSplitInfo & SplitInfo)
```

AST · строки 326–351

```
328 Вызывает VertexROI.Add(SplitInfo.NewVertex)
329 Вызывает EdgeROI.Add(SplitInfo.NewEdges.A)
334 Вызывает EdgeROI.Add(SplitInfo.NewEdges.B)
335 Вызывает AddEdgeToTriangleROI(SplitInfo.NewEdges.B)
336 Если (SplitInfo.NewEdges.C != FDynamicMesh3::InvalidID)
338   Вызывает EdgeROI.Add(SplitInfo.NewEdges.C)
339   Вызывает AddEdgeToTriangleROI(SplitInfo.NewEdges.C)
343 Вызывает TriangleROI.Add(SplitInfo.NewTriangles.A)
344 Если (SplitInfo.NewTriangles.B != FDynamicMesh3::InvalidID)
346   Вызывает TriangleROI.Add(SplitInfo.NewTriangles.B)
```

<a id="sym-640223"></a>

## UE::Geometry::FSubRegionRemesher::OnEdgeCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 354 · function

```
void UE::Geometry::FSubRegionRemesher::OnEdgeCollapse(int EdgeID,int VertexA,int VertexB,const FDynamicMesh3::FEdgeCollapseInfo & CollapseInfo)
```

AST · строки 354–383

```
357 Вызывает TriangleROI.Remove(CollapseInfo.RemovedTris.A)
358 Если (bTrackRemoved)
360   Вызывает RemovedLastPassTris.Add(CollapseInfo.RemovedTris.A)
362 Если (CollapseInfo.RemovedTris.B != FDynamicMesh3::InvalidID)
364   Вызывает TriangleROI.Remove(CollapseInfo.RemovedTris.B)
365   Если (bTrackRemoved)
367     Вызывает RemovedLastPassTris.Add(CollapseInfo.RemovedTris.B)
372 Вызывает VertexROI.Remove(CollapseInfo.RemovedVertex)
375 Вызывает EdgeROI.Remove(CollapseInfo.CollapsedEdge)
376 Вызывает EdgeROI.Remove(CollapseInfo.RemovedEdges.A)
377 Если (CollapseInfo.RemovedEdges.B != FDynamicMesh3::InvalidID)
379   Вызывает EdgeROI.Remove(CollapseInfo.RemovedEdges.B)
```

<a id="sym-640224"></a>

## UE::Geometry::FSubRegionRemesher::OnEdgeFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 386 · function

```
void UE::Geometry::FSubRegionRemesher::OnEdgeFlip(int EdgeID,const FDynamicMesh3::FEdgeFlipInfo & FlipInfo)
```

AST · строки 386–396

```
390 Объявляет — FIndex2i EdgeV = GetMesh()->GetEdgeV(EdgeID);
391 Вызывает VertexROI.Add(EdgeV.A)
392 Вызывает VertexROI.Add(EdgeV.B)
394 Вызывает AddVertexToTriangleROI(EdgeV.A)
395 Вызывает AddVertexToTriangleROI(EdgeV.B)
```

<a id="sym-640225"></a>

## UE::Geometry::FSubRegionRemesher::AddVertexToTriangleROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 400 · function

```
void UE::Geometry::FSubRegionRemesher::AddVertexToTriangleROI(int VertexID)
```

AST · строки 400–406

```
402 Вызывает GetMesh()->EnumerateVertexTriangles(VertexID, [this](int tid) { TriangleROI.Add(tid); })
```

<a id="sym-640226"></a>

## UE::Geometry::FSubRegionRemesher::AddVertexToTriangleROI::__anon86e3572f0402

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 403 · function

```
UE::Geometry::FSubRegionRemesher::AddVertexToTriangleROI::__anon86e3572f0402(int tid)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [this]
404 Вызывает TriangleROI.Add(tid)
```

<a id="sym-640227"></a>

## UE::Geometry::FSubRegionRemesher::AddEdgeToTriangleROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 408 · function

```
void UE::Geometry::FSubRegionRemesher::AddEdgeToTriangleROI(int EdgeID)
```

AST · строки 408–413

```
410 Объявляет — FIndex2i EdgeV = GetMesh()->GetEdgeV(EdgeID);
411 Вызывает AddVertexToTriangleROI(EdgeV.A)
412 Вызывает AddVertexToTriangleROI(EdgeV.B)
```

<a id="sym-640228"></a>

## UE::Geometry::FSubRegionRemesher::VertexFilter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 417 · function

```
EVertexControl UE::Geometry::FSubRegionRemesher::VertexFilter(int VertexID)
```

AST · строки 417–420

```
419 Возвращает (VertexROI.Contains(VertexID) == false) ? EVertexControl::NoMovement : EVertexControl::AllowAll
```

<a id="sym-640229"></a>

## UE::Geometry::FSubRegionRemesher::FullSmoothPass_Buffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 433 · function

```
void UE::Geometry::FSubRegionRemesher::FullSmoothPass_Buffer(bool bParallel)
```

AST · строки 433–463

```
435 Вызывает SmoothIndices.Reset()
436 Вызывает SmoothIndices.Reserve(VertexROI.Num())
437 Перебор — for (int32 vid : VertexROI)
439   Вызывает SmoothIndices.Add(vid)
441 Объявляет — int32 NumVertices = SmoothIndices.Num();
443 Вызывает SmoothedPositions.SetNum(NumVertices, EAllowShrinking::No)
445 Объявляет — TFunction<FVector3d(const FDynamicMesh3&, int, double)> UseSmoothFunc = GetSmoothFunction();
447 Вызывает ParallelFor(NumVertices, [&](int32 i) { int32 VertIdx = SmoothIndices[i]; bool bModified = false; SmoothedPositions[i] = ComputeSmoothedVertexPos(VertIdx, UseSmoothFunc, bModified); SmoothIndices[i] = (bModified) ? SmoothIndices[i] : -1; })
455 Вызывает ParallelFor(NumVertices, [&](int32 i) { if (SmoothIndices[i] >= 0) { Mesh->SetVertex(SmoothIndices[i], SmoothedPositions[i], false); } })
462 Вызывает Mesh->UpdateChangeStamps(true, false)
```

<a id="sym-640230"></a>

## UE::Geometry::FSubRegionRemesher::FullSmoothPass_Buffer::__anon86e3572f0502

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 448 · function

```
UE::Geometry::FSubRegionRemesher::FullSmoothPass_Buffer::__anon86e3572f0502(int32 i)
```

Лямбда AST · строки 448–453

```
447 Захват лямбды — [&]
449 Объявляет — int32 VertIdx = SmoothIndices[i];
450 Объявляет — bool bModified = false;
451 Записывает в SmoothedPositions[i] значение ComputeSmoothedVertexPos(VertIdx, UseSmoothFunc, bModified)
452 Записывает в SmoothIndices[i] значение (bModified) ? SmoothIndices[i] : -1
```

<a id="sym-640231"></a>

## UE::Geometry::FSubRegionRemesher::FullSmoothPass_Buffer::__anon86e3572f0602

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 456 · function

```
UE::Geometry::FSubRegionRemesher::FullSmoothPass_Buffer::__anon86e3572f0602(int32 i)
```

Лямбда AST · строки 456–461

```
455 Захват лямбды — [&]
457 Если (SmoothIndices[i] >= 0)
459   Вызывает Mesh->SetVertex(SmoothIndices[i], SmoothedPositions[i], false)
```

<a id="sym-640232"></a>

## UE::Geometry::FRestrictedSubRegionRemesher::FRestrictedSubRegionRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 478 · function

```
UE::Geometry::FRestrictedSubRegionRemesher::FRestrictedSubRegionRemesher(FDynamicMesh3 * Mesh,const TSet<int> & InTriangleROI)
```

AST · строки 478–482

```
478 Инициализирует — : FSubRegionRemesher(Mesh)
481 Вызывает InitializeFromTriangleROI(InTriangleROI)
```

<a id="sym-640233"></a>

## UE::Geometry::FRestrictedSubRegionRemesher::OnEdgeSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 485 · function

```
void UE::Geometry::FRestrictedSubRegionRemesher::OnEdgeSplit(int EdgeID,int VertexA,int VertexB,const FDynamicMesh3::FEdgeSplitInfo & SplitInfo)
```

AST · строки 485–517

```
487 Вызывает check(EdgeROI.Contains(EdgeID))
489 Вызывает VertexROI.Add(SplitInfo.NewVertex)
490 Вызывает EdgeROI.Add(SplitInfo.NewEdges.A)
492 Объявляет — bool bSplitEdgeIsROIBoundary = EdgeIsROIBoundary(EdgeID);
496 Если (EdgeVerticesAreInVertexROI(SplitInfo.NewEdges.B))
498   Вызывает EdgeROI.Add(SplitInfo.NewEdges.B)
501 Если (SplitInfo.NewEdges.C != FDynamicMesh3::InvalidID)
503   Если (EdgeVerticesAreInVertexROI(SplitInfo.NewEdges.C))
505     Вызывает EdgeROI.Add(SplitInfo.NewEdges.C)
510 Перебор — for (int NewTID : { SplitInfo.NewTriangles.A, SplitInfo.NewTriangles.B })
512   Если (Mesh->IsTriangle(NewTID) && TriangleEdgesAreInEdgeROI(NewTID))
514     Вызывает TriangleROI.Add(NewTID)
```

<a id="sym-640234"></a>

## UE::Geometry::FRestrictedSubRegionRemesher::OnEdgeFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 520 · function

```
void UE::Geometry::FRestrictedSubRegionRemesher::OnEdgeFlip(int EdgeID,const FDynamicMesh3::FEdgeFlipInfo & FlipInfo)
```

AST · строки 520–533

```
523 Вызывает check(VertexROI.Contains(GetMesh()->GetEdgeV(EdgeID).A))
524 Вызывает check(VertexROI.Contains(GetMesh()->GetEdgeV(EdgeID).B))
526 Вызывает check(Mesh->IsEdge(FlipInfo.EdgeID))
527 Вызывает EdgeROI.Add(FlipInfo.EdgeID)
529 Вызывает check(Mesh->IsTriangle(FlipInfo.Triangles[0]))
530 Вызывает check(Mesh->IsTriangle(FlipInfo.Triangles[1]))
531 Вызывает TriangleROI.Add(FlipInfo.Triangles[0])
532 Вызывает TriangleROI.Add(FlipInfo.Triangles[1])
```

<a id="sym-640235"></a>

## UE::Geometry::FRestrictedSubRegionRemesher::EdgeVerticesAreInVertexROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 537 · function

```
bool UE::Geometry::FRestrictedSubRegionRemesher::EdgeVerticesAreInVertexROI(int EdgeID) const
```

AST · строки 537–541

```
539 Объявляет — FIndex2i EdgeVertices = Mesh->GetEdgeV(EdgeID);
540 Возвращает VertexROI.Contains(EdgeVertices[0]) && VertexROI.Contains(EdgeVertices[1])
```

<a id="sym-640236"></a>

## UE::Geometry::FRestrictedSubRegionRemesher::TriangleEdgesAreInEdgeROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 543 · function

```
bool UE::Geometry::FRestrictedSubRegionRemesher::TriangleEdgesAreInEdgeROI(int TriangleID) const
```

AST · строки 543–547

```
545 Объявляет — FIndex3i TriEdges = Mesh->GetTriEdges(TriangleID);
546 Возвращает EdgeROI.Contains(TriEdges[0]) && EdgeROI.Contains(TriEdges[1]) && EdgeROI.Contains(TriEdges[2])
```

<a id="sym-640237"></a>

## UE::Geometry::FRestrictedSubRegionRemesher::EdgeIsROIBoundary

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 549 · function

```
bool UE::Geometry::FRestrictedSubRegionRemesher::EdgeIsROIBoundary(int EdgeID) const
```

AST · строки 549–553

```
551 Объявляет — FIndex2i EdgeTriangles = Mesh->GetEdgeT(EdgeID);
552 Возвращает (TriangleROI.Contains(EdgeTriangles[0]) != TriangleROI.Contains(EdgeTriangles[1]))
```

<a id="sym-640238"></a>

## UE::Geometry::FRestrictedSubRegionRemesher::InitializeFromTriangleROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/SubRegionRemesher.h, строка 555 · function

```
void UE::Geometry::FRestrictedSubRegionRemesher::InitializeFromTriangleROI(const TSet<int> & InTriangleROI)
```

AST · строки 555–573

```
557 Вызывает EdgeROI.Reset()
558 Вызывает VertexROI.Reset()
559 Записывает в TriangleROI значение InTriangleROI
561 Перебор — for (int TriangleIndex : TriangleROI)
563   Объявляет — FIndex3i Vertices = Mesh->GetTriangle(TriangleIndex);
564   Вызывает VertexROI.Add(Vertices[0])
565   Вызывает VertexROI.Add(Vertices[1])
566   Вызывает VertexROI.Add(Vertices[2])
568   Объявляет — FIndex3i TriEdges = Mesh->GetTriEdges(TriangleIndex);
569   Вызывает EdgeROI.Add(TriEdges[0])
570   Вызывает EdgeROI.Add(TriEdges[1])
571   Вызывает EdgeROI.Add(TriEdges[2])
```

<a id="sym-640239"></a>

## UE::Geometry::ApplyAdaptiveDisplacement

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/AdaptiveDisplacement.h, строка 31 · prototype

```
bool UE::Geometry::ApplyAdaptiveDisplacement(FDynamicMesh3 & Mesh,FDynamicMeshUVOverlay * UVOverlay,const FDisplacementMap & DisplacementMap,const FAdaptiveTessellatorOptions & Options,const float FeatureSensitivity,FMeshConstraints & MeshConstraints,TBitArray<> & ActiveTriangles,const bool bApplyPostOptimization=true)
```

[Разбор связанной реализации](symbols-0639.md#sym-638447)

<a id="sym-640240"></a>

## UE::Geometry::FDynamicMesh3Policy::NextEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 23 · function

```
int32 UE::Geometry::FDynamicMesh3Policy::NextEdge(int32 e)
```

AST · строки 23–23

```
23 Возвращает (e+1)%3
```

<a id="sym-640241"></a>

## UE::Geometry::FDynamicMesh3Policy::PrevEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 24 · function

```
int32 UE::Geometry::FDynamicMesh3Policy::PrevEdge(int32 e)
```

AST · строки 24–24

```
24 Возвращает (e+2)%3
```

<a id="sym-640242"></a>

## UE::Geometry::FDynamicMesh3Policy::FDynamicMesh3Policy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 31 · function

```
UE::Geometry::FDynamicMesh3Policy::FDynamicMesh3Policy(FDynamicMesh3 & InMesh,FMeshConstraints & InConstraints)
```

AST · строки 31–38

```
34 Инициализирует — : Mesh(InMesh) , Constraints(InConstraints) , bHasEdgeConstraints(!InConstraints.GetEdgeConstraints().IsEmpty())
37 Пустое тело функции.
```

<a id="sym-640243"></a>

## UE::Geometry::FDynamicMesh3Policy::GetVertexIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 40 · function

```
int32 UE::Geometry::FDynamicMesh3Policy::GetVertexIndex(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 40–43

```
42 Возвращает Mesh.GetTriangle(TriIndex)[TriEdgeIndex]
```

<a id="sym-640244"></a>

## UE::Geometry::FDynamicMesh3Policy::GetTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 45 · function

```
FIndex3i UE::Geometry::FDynamicMesh3Policy::GetTriangle(const int32 TriIndex) const
```

Возвращает результат Mesh.GetTriangle с аргументами TriIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Mesh.GetTriangle(TriIndex)
```

<a id="sym-640245"></a>

## UE::Geometry::FDynamicMesh3Policy::GetVertexPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 50 · function

```
FVector3d UE::Geometry::FDynamicMesh3Policy::GetVertexPosition(const int TriIndex,const int TriEdgeIndex) const
```

Возвращает результат Mesh.GetTriVertex с аргументами TriIndex, TriEdgeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Mesh.GetTriVertex(TriIndex, TriEdgeIndex)
```

<a id="sym-640246"></a>

## UE::Geometry::FDynamicMesh3Policy::GetVertexPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 55 · function

```
FVector3d UE::Geometry::FDynamicMesh3Policy::GetVertexPosition(const int32 VertexIndex) const
```

Возвращает результат Mesh.GetVertex с аргументами VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Mesh.GetVertex(VertexIndex)
```

<a id="sym-640247"></a>

## UE::Geometry::FDynamicMesh3Policy::SetVertexPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 60 · function

```
void UE::Geometry::FDynamicMesh3Policy::SetVertexPosition(const int32 VertexIndex,const FVector3d Position) const
```

AST · строки 60–63

```
62 Возвращает Mesh.SetVertex(VertexIndex, FVector3d(Position))
```

<a id="sym-640248"></a>

## UE::Geometry::FDynamicMesh3Policy::GetTriVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 65 · function

```
void UE::Geometry::FDynamicMesh3Policy::GetTriVertices(int TriIndex,FVector3d & P0,FVector3d & P1,FVector3d & P2) const
```

Передаёт управление Mesh.GetTriVertices с аргументами TriIndex, P0, P1, P2. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Mesh.GetTriVertices(TriIndex, P0, P1, P2)
```

<a id="sym-640249"></a>

## UE::Geometry::FDynamicMesh3Policy::MaxVertexID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 70 · function

```
int32 UE::Geometry::FDynamicMesh3Policy::MaxVertexID() const
```

Возвращает результат Mesh.MaxVertexID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Mesh.MaxVertexID()
```

<a id="sym-640250"></a>

## UE::Geometry::FDynamicMesh3Policy::IsValidVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 75 · function

```
bool UE::Geometry::FDynamicMesh3Policy::IsValidVertex(int32 VertexID) const
```

Возвращает результат Mesh.IsVertex с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Mesh.IsVertex(VertexID)
```

<a id="sym-640251"></a>

## UE::Geometry::FDynamicMesh3Policy::TriangleCount2

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 80 · function

```
int32 UE::Geometry::FDynamicMesh3Policy::TriangleCount2() const
```

Возвращает результат Mesh.MaxTriangleID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Mesh.MaxTriangleID()
```

<a id="sym-640252"></a>

## UE::Geometry::FDynamicMesh3Policy::MaxTriID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 85 · function

```
int32 UE::Geometry::FDynamicMesh3Policy::MaxTriID() const
```

Возвращает результат Mesh.MaxTriangleID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Mesh.MaxTriangleID()
```

<a id="sym-640253"></a>

## UE::Geometry::FDynamicMesh3Policy::IsValidTri

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 90 · function

```
bool UE::Geometry::FDynamicMesh3Policy::IsValidTri(int32 TriIndex) const
```

Возвращает результат Mesh.IsTriangle с аргументами TriIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Mesh.IsTriangle(TriIndex)
```

<a id="sym-640254"></a>

## UE::Geometry::FDynamicMesh3Policy::GetAdjTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 95 · function

```
int32 UE::Geometry::FDynamicMesh3Policy::GetAdjTriangle(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 95–105

```
97 Вызывает check(Mesh.IsTriangle(TriIndex))
98 Вызывает check(TriEdgeIndex >= 0 && TriEdgeIndex < 3)
100 Объявляет — const int EdgeIndex = Mesh.GetTriEdge(TriIndex, TriEdgeIndex);
101 Объявляет — const auto& edge = Mesh.GetEdgeRef(EdgeIndex);
103 Вызывает check(edge.Tri[0] == TriIndex || edge.Tri[1] == TriIndex)
104 Возвращает edge.Tri[0] == TriIndex ? edge.Tri[1] : edge.Tri[0]
```

<a id="sym-640255"></a>

## UE::Geometry::FDynamicMesh3Policy::GetAdjEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 108 · function

```
TPair<int32,int32> UE::Geometry::FDynamicMesh3Policy::GetAdjEdge(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 108–145

```
110 Вызывает check(Mesh.IsTriangle(TriIndex))
111 Вызывает check(TriEdgeIndex >= 0 && TriEdgeIndex < 3)
113 Объявляет — const int EdgeIndex = Mesh.GetTriEdge(TriIndex, TriEdgeIndex);
114 Объявляет — const auto& edge = Mesh.GetEdgeRef(EdgeIndex);
116 Вызывает check(edge.Tri[0] == TriIndex || edge.Tri[1] == TriIndex)
117 Объявляет — const int32 AdjTriIndex = (edge.Tri[0] == TriIndex) ? edge.Tri[1] : edge.Tri[0];
119 Если (AdjTriIndex < 0)
121   Возвращает { IndexConstants::InvalidID, IndexConstants::InvalidID }
124 Объявляет — const FIndex3i& AdjEdges = Mesh.GetTriEdgesRef(AdjTriIndex);
126 Объявляет — int32 AdjEdgeIndex = 0;
127 Если (AdjEdges[0] == EdgeIndex)
129   Записывает в AdjEdgeIndex значение 0
131 Иначе
131   Если (AdjEdges[1] == EdgeIndex)
133     Записывает в AdjEdgeIndex значение 1
135   Иначе
137     Вызывает check(AdjEdges[2] == EdgeIndex)
138     Записывает в AdjEdgeIndex значение 2
141 Вызывает check( Mesh.GetTriangle(TriIndex)[TriEdgeIndex] == Mesh.GetTriangle(AdjTriIndex)[NextEdge(AdjEdgeIndex)] )
142 Вызывает check( Mesh.GetTriangle(TriIndex)[NextEdge(TriEdgeIndex)] == Mesh.GetTriangle(AdjTriIndex)[AdjEdgeIndex] )
144 Возвращает { AdjTriIndex, AdjEdgeIndex }
```

<a id="sym-640256"></a>

## UE::Geometry::FDynamicMesh3Policy::EdgeManifoldCheck

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 147 · function

```
bool UE::Geometry::FDynamicMesh3Policy::EdgeManifoldCheck(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 147–153

```
149 Объявляет — const TPair<int32,int32> AdjEdge = GetAdjEdge(TriIndex, TriEdgeIndex);
150 Вызывает check( Mesh.GetTriangle(TriIndex)[TriEdgeIndex] == Mesh.GetTriangle(AdjEdge.Get<0>())[NextEdge(AdjEdge.Get<1>())] )
151 Вызывает check( Mesh.GetTriangle(TriIndex)[NextEdge(TriEdgeIndex)] == Mesh.GetTriangle(AdjEdge.Get<0>())[AdjEdge.Get<1>()])
152 Возвращает true
```

<a id="sym-640257"></a>

## UE::Geometry::FDynamicMesh3Policy::AllowEdgeFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 155 · function

```
bool UE::Geometry::FDynamicMesh3Policy::AllowEdgeFlip(const int32 TriIndex,const int32 TriEdgeIndex,const int32 AdjTriIndex) const
```

AST · строки 155–166

```
157 Если (!bHasEdgeConstraints)
159   Возвращает true
162 Объявляет — const int EdgeID = Mesh.GetTriEdge(TriIndex, TriEdgeIndex);
163 Объявляет — UE::Geometry::FEdgeConstraint EdgeConstraint = Constraints.GetEdgeConstraint(EdgeID);
165 Возвращает EdgeConstraint.CanFlip()
```

<a id="sym-640258"></a>

## UE::Geometry::FDynamicMesh3Policy::AllowEdgeSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 168 · function

```
bool UE::Geometry::FDynamicMesh3Policy::AllowEdgeSplit(const int32 TriIndex,const int32 TriEdgeIndex) const
```

AST · строки 168–179

```
170 Если (!bHasEdgeConstraints)
172   Возвращает true
175 Объявляет — const int EdgeID = Mesh.GetTriEdge(TriIndex, TriEdgeIndex);
176 Объявляет — UE::Geometry::FEdgeConstraint EdgeConstraint = Constraints.GetEdgeConstraint(EdgeID);
178 Возвращает EdgeConstraint.CanSplit()
```

<a id="sym-640259"></a>

## UE::Geometry::FDynamicMesh3Policy::GetTriangleNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 181 · function

```
FVector3d UE::Geometry::FDynamicMesh3Policy::GetTriangleNormal(const int32 TriIndex) const
```

AST · строки 181–191

```
183 Вызывает check(Mesh.IsTriangle(TriIndex))
185 Объявляет — FVector3d V0, V1, V2;
186 Вызывает Mesh.GetTriVertices(TriIndex, V0, V1, V2)
187 Возвращает Normalized(VectorUtil::NormalDirection(V0, V1, V2))
```

<a id="sym-640260"></a>

## UE::Geometry::FDynamicMesh3Policy::SplitEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 193 · function

```
UE::Geometry::FEdgeSplitInfo UE::Geometry::FDynamicMesh3Policy::SplitEdge(const int32 TriIndex,const int32 TriEdgeIndex,const double SplitWeight)
```

AST · строки 193–229

```
195 Объявляет — const int EdgeID = Mesh.GetTriEdge(TriIndex, TriEdgeIndex);
197 Объявляет — const FIndex3i Tri = Mesh.GetTriangle(TriIndex);
200 Объявляет — const int32 vA = Tri[TriEdgeIndex];
201 Объявляет — const int32 vB = Tri[NextEdge(TriEdgeIndex)];
203 Объявляет — const double Weight = (vA < vB) ? SplitWeight : (1. - SplitWeight);
205 Объявляет — FDynamicMesh3::FEdgeSplitInfo EdgeSplitInfo;
206 Объявляет — const UE::Geometry::EMeshResult Result = Mesh.SplitEdge(EdgeID, EdgeSplitInfo, Weight);
208 Объявляет — UE::Geometry::FEdgeSplitInfo SplitInfoResult;
209 Если (Result != UE::Geometry::EMeshResult::Ok)
211   Записывает в SplitInfoResult.NewTriIndex[0] значение IndexConstants::InvalidID
212   Возвращает SplitInfoResult
215 Если (bHasEdgeConstraints)
220   Вызывает Constraints.SetOrUpdateEdgeConstraint(EdgeSplitInfo.NewEdges[0], Constraints.GetEdgeConstraint(EdgeID))
223 Записывает в SplitInfoResult.OldTriIndex значение EdgeSplitInfo.OriginalTriangles
224 Записывает в SplitInfoResult.NewTriIndex значение EdgeSplitInfo.NewTriangles
225 Записывает в SplitInfoResult.NewVertIndex[0] значение EdgeSplitInfo.NewVertex
226 Записывает в SplitInfoResult.NewVertIndex[1] значение EdgeSplitInfo.NewVertex
228 Возвращает SplitInfoResult
```

<a id="sym-640261"></a>

## UE::Geometry::FDynamicMesh3Policy::PokeTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 231 · function

```
UE::Geometry::FPokeInfo UE::Geometry::FDynamicMesh3Policy::PokeTriangle(const int32 TriIndex,const FVector3d Barycentrics)
```

AST · строки 231–273

```
233 Вызывает check(Mesh.IsTriangle(TriIndex))
235 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
237 Объявляет — FDynamicMesh3::FPokeTriangleInfo PokeTriangleInfo;
239 Объявляет — UE::Geometry::FPokeInfo PokeInfoResult;
241 Объявляет — const UE::Geometry::EMeshResult Result = Mesh.PokeTriangle(TriIndex, FVector3d(Barycentrics), PokeTriangleInfo);
242 Если (Result != UE::Geometry::EMeshResult::Ok)
244   Записывает в PokeInfoResult.NewTriIndex[0] значение IndexConstants::InvalidID
245   Возвращает PokeInfoResult
248 Записывает в PokeInfoResult.NewTriIndex значение { TriIndex, PokeTriangleInfo.NewTriangles[0], PokeTriangleInfo.NewTriangles[1] }
249 Записывает в PokeInfoResult.EdgeIndex значение { 0, 0, 0 }
251 Ветка препроцессора — #if DO_CHECK
253   Цикл — for (int32 e = 0; e < 3; ++e)
255     Объявляет — const int Edge = Mesh.GetTriEdge(PokeInfoResult.NewTriIndex[e], PokeInfoResult.EdgeIndex[e] );
256     Вызывает check(Mesh.GetEdge(Edge).Vert[0] == FMath::Min(Triangle[e], Triangle[(e+1)%3]))
257     Вызывает check(Mesh.GetEdge(Edge).Vert[1] == FMath::Max(Triangle[e], Triangle[(e+1)%3]))
260     Объявляет — const int NextEdge = Mesh.GetTriEdge(PokeInfoResult.NewTriIndex[e], (PokeInfoResult.EdgeIndex[e]+1)%3);
261     Вызывает check(Mesh.GetEdge(NextEdge).Vert[0] == FMath::Min(PokeTriangleInfo.NewVertex, Triangle[(e+1)%3]))
262     Вызывает check(Mesh.GetEdge(NextEdge).Vert[1] == FMath::Max(PokeTriangleInfo.NewVertex, Triangle[(e+1)%3]))
264     Объявляет — const int PrevEdge = Mesh.GetTriEdge(PokeInfoResult.NewTriIndex[e], (PokeInfoResult.EdgeIndex[e]+2)%3);
265     Вызывает check(Mesh.GetEdge(PrevEdge).Vert[0] == FMath::Min(PokeTriangleInfo.NewVertex, Triangle[e]))
266     Вызывает check(Mesh.GetEdge(PrevEdge).Vert[1] == FMath::Max(PokeTriangleInfo.NewVertex, Triangle[e]))
270 Записывает в PokeInfoResult.NewVertIndex значение PokeTriangleInfo.NewVertex
272 Возвращает PokeInfoResult
```

<a id="sym-640262"></a>

## UE::Geometry::FDynamicMesh3Policy::FlipEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 275 · function

```
UE::Geometry::FFlipEdgeInfo UE::Geometry::FDynamicMesh3Policy::FlipEdge(const int32 TriIndex,const int32 TriEdgeIndex)
```

AST · строки 275–312

```
277 Объявляет — FDynamicMesh3::FEdgeFlipInfo DMEdgeFlipInfo;
279 Объявляет — const auto EdgeID = Mesh.GetTriEdge(TriIndex, TriEdgeIndex);
281 Вызывает check(!bHasEdgeConstraints || Constraints.GetEdgeConstraint(EdgeID).CanFlip())
283 Объявляет — UE::Geometry::FFlipEdgeInfo FlipEdgeInfo;
285 Объявляет — const UE::Geometry::EMeshResult Result = Mesh.FlipEdge(EdgeID, DMEdgeFlipInfo);
287 Если (Result != UE::Geometry::EMeshResult::Ok)
289   Записывает в FlipEdgeInfo.Triangles значение FIndex2i(IndexConstants::InvalidID, IndexConstants::InvalidID)
290   Возвращает FlipEdgeInfo
296 Если (bHasEdgeConstraints)
298   Вызывает Constraints.ClearEdgeConstraint(EdgeID)
301 Объявляет — const auto FlippedEdge = Mesh.GetEdge(DMEdgeFlipInfo.EdgeID);
302 Вызывает check(FlippedEdge.Vert[0] == FMath::Min(DMEdgeFlipInfo.OpposingVerts[0], DMEdgeFlipInfo.OpposingVerts[1]))
303 Вызывает check(FlippedEdge.Vert[1] == FMath::Max(DMEdgeFlipInfo.OpposingVerts[0], DMEdgeFlipInfo.OpposingVerts[1]))
306 Записывает в FlipEdgeInfo.Triangles значение DMEdgeFlipInfo.Triangles
309 Записывает в FlipEdgeInfo.SharedEdge значение FIndex2i(0, 0)
311 Возвращает FlipEdgeInfo
```

<a id="sym-640263"></a>

## UE::Geometry::FDynamicMesh3Policy::IsTriangleSoup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Tessellation/DynamicMeshPolicy.h, строка 314 · function

```
bool UE::Geometry::FDynamicMesh3Policy::IsTriangleSoup()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 314–314

```
314 Возвращает false
```

<a id="sym-640264"></a>

## FGeometricObjectsModule::StartupModule

Plugins/Runtime/GeometryProcessing/Source/GeometricObjects/Public/GeometricObjectsModule.h, строка 13 · prototype

```
void FGeometricObjectsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-640265"></a>

## FGeometricObjectsModule::ShutdownModule

Plugins/Runtime/GeometryProcessing/Source/GeometricObjects/Public/GeometricObjectsModule.h, строка 14 · prototype

```
void FGeometricObjectsModule::ShutdownModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-640266"></a>

## __anonfb8bc2db0111::DumpGraphForDebug

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 16 · function

```
void __anonfb8bc2db0111::DumpGraphForDebug(const FDynamicGraph2d & Graph,const FString & PathBase)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-640267"></a>

## __anonfb8bc2db0111::DumpGraphForDebugAsOBJ

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 19 · function

```
void __anonfb8bc2db0111::DumpGraphForDebugAsOBJ(const FDynamicGraph2d & Graph,const FString & PathBase)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-640268"></a>

## __anonfb8bc2db0111::DumpTriangulationForDebug

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 22 · function

```
void __anonfb8bc2db0111::DumpTriangulationForDebug(const FDynamicGraph2d & Graph,const TArray<FIntVector> & Triangles,const FString & PathBase)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-640269"></a>

## FArrangement2d::AttemptTriangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 86 · function

```
bool FArrangement2d::AttemptTriangulate(TArray<FIntVector> & Triangles,TArray<int32> & SkippedEdges,int32 BoundaryEdgeGroupID)
```

AST · строки 86–98

```
90 Объявляет — TArray<FIndex3i> TrianglesInd3i;
91 Объявляет — bool bResult = TriangulateInternal(TrianglesInd3i, true, BoundaryEdgeGroupID, false, -1, true, &SkippedEdges);
92 Вызывает Triangles.SetNumUninitialized(TrianglesInd3i.Num())
93 Цикл — for (int32 Idx = 0; Idx < TrianglesInd3i.Num(); Idx++)
95   Записывает в Triangles[Idx] значение (FIntVector)TrianglesInd3i[Idx]
97 Возвращает bResult
```

<a id="sym-640270"></a>

## FArrangement2d::TriangulateInternal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 100 · function

```
bool FArrangement2d::TriangulateInternal(TArray<FIndex3i> & Triangles,bool bHasBoundaryGroupID,int32 BoundaryEdgeGroupID,bool bHasHoleGroupID,int32 HoleEdgeGroupID,bool bLegacyKeepTrianglesIfBoundaryNotFound,TArray<int32> * SkippedEdges)
```

AST · строки 100–226

```
102 Вызывает Triangles.Empty()
105 Объявляет — TArray<FVector2d> InputVertices;
108 Объявляет — bool bNeedsRemap = Graph.MaxVertexID() != Graph.VertexCount();
109 Объявляет — TArray<int> InputIndices, OutputIndices;
110 Если (bNeedsRemap)
112   Вызывает InputIndices.SetNumZeroed(Graph.MaxVertexID())
113   Вызывает OutputIndices.SetNumZeroed(Graph.VertexCount())
114   Объявляет — int TotalOffset = 0;
115   Цикл — for (int i = 0; i < Graph.MaxVertexID(); i++)
117     Если (Graph.IsVertex(i))
119       Записывает в OutputIndices[i - TotalOffset] значение i
120       Записывает в InputIndices[i] значение i - TotalOffset
121       Объявляет — FVector2d Vertex = Graph.GetVertex(i);
122       Вызывает InputVertices.Add(Vertex)
124     Иначе
126       Записывает в InputIndices[i] значение -1
127       Операция — TotalOffset++
131 Иначе
133   Цикл — for (int i = 0; i < Graph.MaxVertexID(); i++)
135     Объявляет — FVector2d Vertex = Graph.GetVertex(i);
136     Вызывает InputVertices.Add(Vertex)
140 Объявляет — FDelaunay2 Delaunay;
141 Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение false
143 Если (!Delaunay.Triangulate(InputVertices))
145   Возвращает false
148 Записывает в Delaunay.bValidateEdges значение false
149 Записывает в Delaunay.bKeepFastEdgeAdjacencyData значение true
151 Объявляет — bool bInsertConstraintFailure = false;
152 Объявляет — bool bBoundaryTrackingFailure = false;
154 Объявляет — TArray<FIndex2i> AllEdges, BoundaryEdges, HoleEdges;
156 Перебор — for (int EdgeIdx : Graph.EdgeIndices())
158   Объявляет — FDynamicGraph::FEdge Edge = Graph.GetEdge(EdgeIdx);
159   Если (bNeedsRemap)
161     Записывает в Edge.A значение InputIndices[Edge.A]
162     Записывает в Edge.B значение InputIndices[Edge.B]
164   Объявляет — FIndex2i& AddedEdge = AllEdges.Emplace_GetRef(Edge.A, Edge.B);
165   Если (bHasBoundaryGroupID && Edge.Group == BoundaryEdgeGroupID)
167     Вызывает BoundaryEdges.Add(AddedEdge)
169   Если (bHasHoleGroupID && Edge.Group == HoleEdgeGroupID)
171     Вызывает HoleEdges.Add(AddedEdge)
175 Вызывает Delaunay.ConstrainEdges(InputVertices, AllEdges)
178 Перебор — for (int EdgeIdx : Graph.EdgeIndices())
180   Объявляет — FDynamicGraph::FEdge Edge = Graph.GetEdge(EdgeIdx);
181   Если (bNeedsRemap)
183     Записывает в Edge.A значение InputIndices[Edge.A]
184     Записывает в Edge.B значение InputIndices[Edge.B]
186   Если (!Delaunay.HasEdge(FIndex2i(Edge.A, Edge.B), false))
188     Записывает в bInsertConstraintFailure значение true
189     Если (SkippedEdges)
191       Вызывает SkippedEdges->Add(EdgeIdx)
193     Если (Edge.Group == BoundaryEdgeGroupID)
195       Записывает в bBoundaryTrackingFailure значение true
200 Если (bHasBoundaryGroupID && (!bLegacyKeepTrianglesIfBoundaryNotFound || (!bBoundaryTrackingFailure && BoundaryEdges.Num() > 0)))
202   Если (bHasHoleGroupID)
204     Вызывает Delaunay.GetFilledTriangles(Triangles, BoundaryEdges, HoleEdges)
206   Иначе
208     Записывает в Triangles значение Delaunay.GetFilledTriangles(BoundaryEdges, FDelaunay2::EFillMode::Solid)
211 Иначе
213   Записывает в Triangles значение Delaunay.GetTriangles()
216 Если (bNeedsRemap)
218   Перебор — for (FIndex3i& Face : Triangles)
220     Записывает в Face.A значение OutputIndices[Face.A]
221     Записывает в Face.B значение OutputIndices[Face.B]
222     Записывает в Face.C значение OutputIndices[Face.C]
225 Возвращает !bInsertConstraintFailure
```

<a id="sym-640271"></a>

## FArrangement2d::AttemptTriangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 228 · function

```
bool FArrangement2d::AttemptTriangulate(TArray<FIndex3i> & Triangles,TArray<int32> & SkippedEdges,int32 BoundaryEdgeGroupID)
```

Возвращает результат TriangulateInternal с аргументами Triangles, true, BoundaryEdgeGroupID, false, -1, true, &SkippedEdges. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает TriangulateInternal(Triangles, true, BoundaryEdgeGroupID, false, -1, true, &SkippedEdges)
```

<a id="sym-640272"></a>

## FArrangement2d::TriangulateWithBoundaryAndHoles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 233 · function

```
bool FArrangement2d::TriangulateWithBoundaryAndHoles(TArray<FIndex3i> & Triangles,int32 BoundaryEdgeGroupID,int32 HoleEdgeGroupID)
```

Возвращает результат TriangulateInternal с аргументами Triangles, true, BoundaryEdgeGroupID, true, HoleEdgeGroupID, false, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает TriangulateInternal(Triangles, true, BoundaryEdgeGroupID, true, HoleEdgeGroupID, false, nullptr)
```

<a id="sym-640273"></a>

## FArrangement2d::TriangulateWithBoundary

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 238 · function

```
bool FArrangement2d::TriangulateWithBoundary(TArray<FIndex3i> & Triangles,int32 BoundaryEdgeGroupID)
```

Возвращает результат TriangulateInternal с аргументами Triangles, true, BoundaryEdgeGroupID, false, -1, false, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает TriangulateInternal(Triangles, true, BoundaryEdgeGroupID, false, -1, false, nullptr)
```

<a id="sym-640274"></a>

## FArrangement2d::Triangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Arrangement2d.cpp, строка 243 · function

```
bool FArrangement2d::Triangulate(TArray<FIndex3i> & Triangles)
```

Возвращает результат TriangulateInternal с аргументами Triangles, false, -1, false, -1, false, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает TriangulateInternal(Triangles, false, -1, false, -1, false, nullptr)
```

<a id="sym-640275"></a>

## AddOrderedEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 69 · function

```
void AddOrderedEdge(TMap<TPair<int,int>,bool> & EdgeMap,int VertA,int VertB)
```

AST · строки 69–77

```
71 Объявляет — bool bReversed = VertA > VertB;
72 Если (bReversed)
74   Вызывает Swap(VertA, VertB)
76 Вызывает EdgeMap.Add(TPair<int, int>(VertA, VertB), bReversed)
```

<a id="sym-640276"></a>

## WindingAcross

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 87 · function

```
int WindingAcross(const TMap<TPair<int,int>,bool> & EdgeMap,int VertA,int VertB)
```

AST · строки 87–102

```
89 Объявляет — bool bReversed = VertA > VertB;
90 Если (bReversed)
92   Вызывает Swap(VertA, VertB)
94 Объявляет — TPair<int, int> EdgeKey(VertA, VertB);
95 Объявляет — const bool *bFoundReversed = EdgeMap.Find(EdgeKey);
96 Если (!bFoundReversed)
98   Возвращает 0
100 Объявляет — bool bSameDir = bReversed == *bFoundReversed;
101 Возвращает bSameDir ? 1 : -1
```

<a id="sym-640277"></a>

## HasUnorderedEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 112 · function

```
bool HasUnorderedEdge(const TMap<TPair<int,int>,bool> & EdgeMap,int VertA,int VertB)
```

AST · строки 112–115

```
114 Возвращает EdgeMap.Contains(TPair<int, int>(FMath::Min(VertA, VertB), FMath::Max(VertA, VertB)))
```

<a id="sym-640278"></a>

## ConstrainedDelaunay2Internal::SplitBowtiesHelper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 120 · function

```
void ConstrainedDelaunay2Internal::SplitBowtiesHelper(TArray<TPair<int,int>> & NeedUpdates,TArray<TVector2<RealType>> & Vertices,TArray<int8> & Keep,const TArray<FIndex3i> & Indices,const TArray<FIndex3i> & Adj)
```

AST · строки 120–238

```
122 Объявляет — int TriNum = Adj.Num();
123 Объявляет — int32 OrigNumVertices = Vertices.Num();
125 Объявляет — auto OtherEdgeOnTri = [&Indices](int VertID, int TriID, int EdgeIdx) { int StepNext = 1; if (Indices[TriID][EdgeIdx] == VertID) { StepNext = 2; } return (EdgeIdx + StepNext) % 3; };
134 Объявляет — auto CrossEdge = [&Adj](int FromTriID, int ToTriID) { for (int AdjEdgeIdx = 0; AdjEdgeIdx < 3; AdjEdgeIdx++) { if (Adj[ToTriID][AdjEdgeIdx] == FromTriID) { return AdjEdgeIdx; } } checkSlow(false); return -1; };
146 Объявляет — auto GetVertSubIdx = [&Indices](int VertID, int TriID) { for (int VertSubIdx = 0; VertSubIdx < 3; VertSubIdx++) { if (Indices[TriID][VertSubIdx] == VertID) { return VertSubIdx; } } checkSlow(false); return -1; };
158 Объявляет — auto Walk = [&Adj, &OtherEdgeOnTri](int VertID, int TriID, int EdgeSubIdx) { int OtherEdgeSubIdx = OtherEdgeOnTri(VertID, TriID, EdgeSubIdx); int AdjTri = Adj[TriID][OtherEdgeSubIdx]; return AdjTri; };
164 Объявляет — TArray<bool> Seen, SeenSource;
164 Вызывает Seen.SetNumZeroed(TriNum * 3)
164 Вызывает SeenSource.SetNumZeroed(Vertices.Num())
165 Цикл — for (int TriID = 0; TriID < TriNum; TriID++)
167   Если (Keep[TriID] != 1)
169     Переходит к следующей итерации — continue;
171   Цикл — for (int SubIdx = 0, OtherSubIdx = 2; SubIdx < 3; OtherSubIdx = SubIdx++)
173     Объявляет — int WedgeIdx = TriID * 3 + SubIdx;
174     Объявляет — int VertID = Indices[TriID][SubIdx];
176     Если (Seen[WedgeIdx])
178       Переходит к следующей итерации — continue;
182     Объявляет — bool bSeenSource = SeenSource[VertID];
184     Объявляет — int NewVertID = -1;
185     Если (bSeenSource)
187       Объявляет — TVector2<RealType> VertexToCopy = Vertices[VertID];
188       Записывает в NewVertID значение Vertices.Add(VertexToCopy)
192     Объявляет — auto WalkAll = [&TriNum, &Indices, &Seen, &SeenSource, &bSeenSource, &NeedUpdates, &NewVertID, &Keep, &CrossEdge, &GetVertSubIdx, &Walk](int WalkVertID, int WalkTriID, int WalkSubIdx) { int StartTriID = WalkTriID; int SafetyCounter = 0; while (true) { int VertSubIdx = GetVertSubIdx(WalkVertID, WalkTriID); int WalkWedgeIdx = WalkTriID * 3 + VertSubIdx; ensure(!Seen[WalkWedgeIdx]); checkSlow(Indices[WalkTriID][VertSubIdx] == WalkVertID); Seen[WalkWedgeIdx] = true; if (bSeenSource) { NeedUpdates.Add(TPair<int, int>(WalkWedgeIdx, NewVertID)); } int NextTriID = Walk(WalkVertID, WalkTriID, WalkSubIdx); if (NextTriID < 0 || Keep[NextTriID] != 1) { return false; } WalkSubIdx = CrossEdge(WalkTriID, NextTriID); WalkTriID = NextTriID; if (WalkTriID == StartTriID) { return true; } check(SafetyCounter++ < TriNum * 2); // infinite loop catcher } };
223     Объявляет — bool bLooped = WalkAll(VertID, TriID, SubIdx);
224     Если (!bLooped)
227       Объявляет — int OtherWayTriID = Walk(VertID, TriID, OtherSubIdx);
228       Если (OtherWayTriID >= 0 && Keep[OtherWayTriID] == 1)
230         Объявляет — int OtherWayTriSubIdx = CrossEdge(TriID, OtherWayTriID);
231         Вызывает ensure(!WalkAll(VertID, OtherWayTriID, OtherWayTriSubIdx))
235     Записывает в SeenSource[VertID] значение true
```

<a id="sym-640279"></a>

## ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 126 · function

```
ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300102(int VertID, int TriID, int EdgeIdx)
```

Лямбда AST · строки 126–132

```
125 Захват лямбды — [&Indices]
127 Объявляет — int StepNext = 1;
128 Если (Indices[TriID][EdgeIdx] == VertID)
129   Записывает в StepNext значение 2
131 Возвращает (EdgeIdx + StepNext) % 3
```

<a id="sym-640280"></a>

## ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 135 · function

```
ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300202(int FromTriID, int ToTriID)
```

Лямбда AST · строки 135–145

```
134 Захват лямбды — [&Adj]
136 Цикл — for (int AdjEdgeIdx = 0; AdjEdgeIdx < 3; AdjEdgeIdx++)
138   Если (Adj[ToTriID][AdjEdgeIdx] == FromTriID)
140     Возвращает AdjEdgeIdx
143 Вызывает checkSlow(false)
144 Возвращает -1
```

<a id="sym-640281"></a>

## ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 147 · function

```
ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300302(int VertID, int TriID)
```

Лямбда AST · строки 147–157

```
146 Захват лямбды — [&Indices]
148 Цикл — for (int VertSubIdx = 0; VertSubIdx < 3; VertSubIdx++)
150   Если (Indices[TriID][VertSubIdx] == VertID)
152     Возвращает VertSubIdx
155 Вызывает checkSlow(false)
156 Возвращает -1
```

<a id="sym-640282"></a>

## ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 159 · function

```
ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300402(int VertID, int TriID, int EdgeSubIdx)
```

Лямбда AST · строки 159–163

```
158 Захват лямбды — [&Adj, &OtherEdgeOnTri]
160 Объявляет — int OtherEdgeSubIdx = OtherEdgeOnTri(VertID, TriID, EdgeSubIdx);
161 Объявляет — int AdjTri = Adj[TriID][OtherEdgeSubIdx];
162 Возвращает AdjTri
```

<a id="sym-640283"></a>

## ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300502

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 194 · function

```
ConstrainedDelaunay2Internal::SplitBowtiesHelper::__anon79beb3300502(int WalkVertID, int WalkTriID, int WalkSubIdx)
```

Лямбда AST · строки 194–222

```
192 Захват лямбды — [&TriNum, &Indices, &Seen, &SeenSource, &bSeenSource, &NeedUpdates, &NewVertID, &Keep, &CrossEdge, &GetVertSubIdx, &Walk]
195 Объявляет — int StartTriID = WalkTriID;
196 Объявляет — int SafetyCounter = 0;
197 Цикл с условием — while (true)
199   Объявляет — int VertSubIdx = GetVertSubIdx(WalkVertID, WalkTriID);
200   Объявляет — int WalkWedgeIdx = WalkTriID * 3 + VertSubIdx;
201   Вызывает ensure(!Seen[WalkWedgeIdx])
202   Вызывает checkSlow(Indices[WalkTriID][VertSubIdx] == WalkVertID)
203   Записывает в Seen[WalkWedgeIdx] значение true
204   Если (bSeenSource)
206     Вызывает NeedUpdates.Add(TPair<int, int>(WalkWedgeIdx, NewVertID))
209   Объявляет — int NextTriID = Walk(WalkVertID, WalkTriID, WalkSubIdx);
210   Если (NextTriID < 0 || Keep[NextTriID] != 1)
212     Возвращает false
214   Записывает в WalkSubIdx значение CrossEdge(WalkTriID, NextTriID)
215   Записывает в WalkTriID значение NextTriID
216   Если (WalkTriID == StartTriID)
218     Возвращает true
220   Вызывает check(SafetyCounter++ < TriNum * 2)
```

<a id="sym-640284"></a>

## ConstrainedDelaunay2Internal::BuildFinalTriangles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 240 · function

```
void ConstrainedDelaunay2Internal::BuildFinalTriangles(TArray<FIndex3i> & Triangles,TArray<TPair<int,int>> & NeedUpdates,int & AddedVerticesStartIndex,TArray<int8> & Keep,const TArray<FIndex3i> & Indices,int OrigNumVertices,bool bOutputCCW)
```

AST · строки 240–278

```
242 Объявляет — int TriNum = Indices.Num();
246 Объявляет — auto BuildTriangles = [&Triangles, &TriNum, &Keep, &bOutputCCW](const TArray<FIndex3i>& IndicesIn) { for (int i = 0; i < TriNum; i++) { if (Keep[i] > 0) { FIndex3i& Tri = Triangles.Emplace_GetRef(IndicesIn[i].A, IndicesIn[i].B, IndicesIn[i].C); if (!bOutputCCW) { Swap(Tri.B, Tri.C); } } } };
260 Если (NeedUpdates.Num() > 0)
262   Объявляет — TArray<FIndex3i> UpdatedIndices = Indices;
263   Перебор — for (const TPair<int, int>& Update : NeedUpdates)
265     Объявляет — int TriID = (int)Update.Key / 3;
266     Объявляет — int SubIdx = Update.Key % 3;
267     Записывает в UpdatedIndices[TriID][SubIdx] значение Update.Value
270   Записывает в AddedVerticesStartIndex значение OrigNumVertices
272   Вызывает BuildTriangles(UpdatedIndices)
274 Иначе
276   Вызывает BuildTriangles(Indices)
```

<a id="sym-640285"></a>

## ConstrainedDelaunay2Internal::BuildFinalTriangles::__anon79beb3300602

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 247 · function

```
ConstrainedDelaunay2Internal::BuildFinalTriangles::__anon79beb3300602(const TArray<FIndex3i>& IndicesIn)
```

Лямбда AST · строки 247–259

```
246 Захват лямбды — [&Triangles, &TriNum, &Keep, &bOutputCCW]
248 Цикл — for (int i = 0; i < TriNum; i++)
250   Если (Keep[i] > 0)
252     Объявляет — FIndex3i& Tri = Triangles.Emplace_GetRef(IndicesIn[i].A, IndicesIn[i].B, IndicesIn[i].C);
253     Если (!bOutputCCW)
255       Вызывает Swap(Tri.B, Tri.C)
```

<a id="sym-640286"></a>

## TConstrainedDelaunay2::AddWithIntersectionResolution

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 282 · function

```
bool TConstrainedDelaunay2::AddWithIntersectionResolution(const TPolygon2<RealType> & Polygon)
```

AST · строки 282–286

```
284 Объявляет — TGeneralPolygon2<RealType> GPolygon(Polygon);
285 Возвращает AddWithIntersectionResolution(GPolygon)
```

<a id="sym-640287"></a>

## TConstrainedDelaunay2::AddWithIntersectionResolution

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 289 · function

```
bool TConstrainedDelaunay2::AddWithIntersectionResolution(const TGeneralPolygon2<RealType> & GPolygon)
```

AST · строки 289–302

```
291 Объявляет — TGeneralPolygon2<RealType> Empty;
292 Объявляет — TUnionPolygon2Polygon2<TGeneralPolygon2<RealType>, RealType> Union(GPolygon, Empty);
293 Объявляет — bool bResolveSuccess = Union.ComputeResult();
294 Если (bResolveSuccess)
296   Перебор — for (const TGeneralPolygon2<RealType>& ResultGPoly : Union.Result)
298     Вызывает Add(ResultGPoly)
301 Возвращает bResolveSuccess
```

<a id="sym-640288"></a>

## TConstrainedDelaunay2::Triangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 306 · function

```
bool TConstrainedDelaunay2::Triangulate(TFunctionRef<bool (const TArray<TVector2<RealType>> &,const FIndex3i &)> KeepTriangle)
```

AST · строки 306–344

```
308 Вызывает Triangles.Empty()
310 Объявляет — FDelaunay2 Delaunay;
311 Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение true
312 Если (!Delaunay.Triangulate(Vertices))
314   Возвращает false
316 Записывает в Delaunay.bKeepFastEdgeAdjacencyData значение true
317 Объявляет — bool bEdgesFailed = !Delaunay.ConstrainEdges(Vertices, Edges);
318 Объявляет — bool bHoleEdgesFailed = !Delaunay.ConstrainEdges(Vertices, HoleEdges);
319 Объявляет — bool bBoundaryTrackingFailure = bEdgesFailed || bHoleEdgesFailed;
321 Объявляет — TArray<FIndex3i> Indices, Adj;
322 Вызывает Delaunay.GetTrianglesAndAdjacency(Indices, Adj)
324 Объявляет — int TriNum = Adj.Num();
325 Объявляет — TArray<int8> Keep;
326 Вызывает Keep.SetNumZeroed(TriNum)
328 Вызывает ParallelFor(TriNum, [this, &KeepTriangle, &Indices, &Keep](int32 Index) { bool bKeepTri = KeepTriangle(Vertices, Indices[Index]); Keep[Index] = bKeepTri ? 1 : -1; })
334 Объявляет — TArray<TPair<int, int>> NeedUpdates;
335 Объявляет — int32 OrigNumVertices = Vertices.Num();
336 Если (bSplitBowties)
338   Вызывает ConstrainedDelaunay2Internal::SplitBowtiesHelper(NeedUpdates, Vertices, Keep, Indices, Adj)
341 Вызывает ConstrainedDelaunay2Internal::BuildFinalTriangles(Triangles, NeedUpdates, AddedVerticesStartIndex, Keep, Indices, OrigNumVertices, bOutputCCW)
343 Возвращает !bBoundaryTrackingFailure
```

<a id="sym-640289"></a>

## TConstrainedDelaunay2::Triangulate::__anon79beb3300702

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 329 · function

```
TConstrainedDelaunay2::Triangulate::__anon79beb3300702(int32 Index)
```

Лямбда AST · строки 329–332

```
328 Захват лямбды — [this, &KeepTriangle, &Indices, &Keep]
330 Объявляет — bool bKeepTri = KeepTriangle(Vertices, Indices[Index]);
331 Записывает в Keep[Index] значение bKeepTri ? 1 : -1
```

<a id="sym-640290"></a>

## TConstrainedDelaunay2::Triangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 347 · function

```
bool TConstrainedDelaunay2::Triangulate()
```

AST · строки 347–459

```
349 Вызывает Triangles.Empty()
351 Вызывает check(FillRule <= EFillRule::Odd || bOrientedEdges)
353 Объявляет — FDelaunay2 Delaunay;
354 Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение true
355 Если (!Delaunay.Triangulate(Vertices))
357   Возвращает false
360 Записывает в Delaunay.bKeepFastEdgeAdjacencyData значение true
361 Записывает в Delaunay.bValidateEdges значение false
362 Вызывает Delaunay.ConstrainEdges(Vertices, Edges)
363 Вызывает Delaunay.ConstrainEdges(Vertices, HoleEdges)
365 Объявляет — TMap<TPair<int, int>, bool> BoundaryMap, HoleMap;
366 Объявляет — TMap<TPair<int, int>, bool>* EdgeAndHoleMaps[2] = { &BoundaryMap, &HoleMap };
367 Объявляет — bool bBoundaryTrackingFailure = false;
369 Объявляет — TArray<FIndex2i>* InputEdgesAndHoles[2] = { &Edges, &HoleEdges };
370 Цикл — for (int EdgeOrHole = 0; EdgeOrHole < 2; EdgeOrHole++)
372   Объявляет — TArray<FIndex2i>& Input = *InputEdgesAndHoles[EdgeOrHole];
373   Объявляет — TMap<TPair<int, int>, bool>& InputMap = *EdgeAndHoleMaps[EdgeOrHole];
374   Перебор — for (FIndex2i Edge : Input)
376     Вызывает Delaunay.FixDuplicatesOnEdge(Edge)
377     Если (!Delaunay.HasEdge(Edge, false))
380       Записывает в bBoundaryTrackingFailure значение true
382     Иначе
384       Вызывает AddOrderedEdge(InputMap, Edge.A, Edge.B)
389 Объявляет — TArray<FIndex3i> Indices, Adj;
390 Вызывает Delaunay.GetTrianglesAndAdjacency(Indices, Adj)
392 Объявляет — int TriNum = Adj.Num();
393 Объявляет — TArray<int8> Keep;
394 Вызывает Keep.SetNumZeroed(TriNum)
396 Объявляет — TArray<TPair<int, int>> ToWalkQ;
399 Цикл — for (int TriIdx = 0; TriIdx < TriNum; TriIdx++)
401   Цикл — for (int SubIdx = 0, NextIdx = 2; SubIdx < 3; NextIdx = SubIdx++)
403     Если (Adj[TriIdx][NextIdx] < 0)
405       Объявляет — int VertA = Indices[TriIdx][SubIdx], VertB = Indices[TriIdx][NextIdx];
406       Если (HasUnorderedEdge(HoleMap, VertA, VertB))
408         Переходит к следующей итерации — continue;
411       Объявляет — int Winding = -WindingAcross(BoundaryMap, VertA, VertB);
412       Вызывает ToWalkQ.Add(TPair<int, int>(TriIdx, Winding))
413       Записывает в Keep[TriIdx] значение ClassifyFromRule(Winding) ? 1 : -1
414       Выходит из ближайшего цикла или switch — break;
419 Объявляет — int SelIdx = 0;
420 Цикл с условием — while (ToWalkQ.Num())
422   Записывает в SelIdx значение (SelIdx + 1) % ToWalkQ.Num()
423   Объявляет — TPair<int, int> TriWithWinding = ToWalkQ[SelIdx];
424   Вызывает ToWalkQ.RemoveAtSwap(SelIdx)
425   Объявляет — int TriIdx = TriWithWinding.Key;
426   Объявляет — int LastWinding = TriWithWinding.Value;
427   Цикл — for (int SubIdx = 0, NextIdx = 2; SubIdx < 3; NextIdx = SubIdx++)
429     Объявляет — int VertA = Indices[TriIdx][SubIdx], VertB = Indices[TriIdx][NextIdx];
430     Если (HasUnorderedEdge(HoleMap, VertA, VertB))
432       Переходит к следующей итерации — continue;
434     Объявляет — int AdjTri = Adj[TriIdx][NextIdx];
435     Если (AdjTri >= 0 && Keep[AdjTri] == 0)
437       Объявляет — int WindingChange = WindingAcross(BoundaryMap, VertA, VertB);
438       Объявляет — int Winding = LastWinding + WindingChange;
439       Вызывает ToWalkQ.Add(TPair<int, int>(AdjTri, Winding))
440       Записывает в Keep[AdjTri] значение ClassifyFromRule(Winding) ? 1 : -1
448 Объявляет — TArray<TPair<int, int>> NeedUpdates;
449 Объявляет — int32 OrigNumVertices = Vertices.Num();
450 Если (bSplitBowties)
452   Вызывает ConstrainedDelaunay2Internal::SplitBowtiesHelper(NeedUpdates, Vertices, Keep, Indices, Adj)
456 Вызывает ConstrainedDelaunay2Internal::BuildFinalTriangles(Triangles, NeedUpdates, AddedVerticesStartIndex, Keep, Indices, OrigNumVertices, bOutputCCW)
458 Возвращает !bBoundaryTrackingFailure
```

<a id="sym-640291"></a>

## UE::Geometry::ConstrainedDelaunayTriangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 462 · function

```
TArray<FIndex3i> UE::Geometry::ConstrainedDelaunayTriangulate(const TGeneralPolygon2<RealType> & GeneralPolygon)
```

Границы Ctags · строки 462–469

```
464 Объявляет — TConstrainedDelaunay2<RealType> Triangulation;
465 Записывает в Triangulation.FillRule значение TConstrainedDelaunay2<RealType>::EFillRule::Positive
466 Вызывает Triangulation.Add(GeneralPolygon)
467 Вызывает Triangulation.Triangulate()
468 Возвращает Triangulation.Triangles
```

<a id="sym-640292"></a>

## UE::Geometry::ConstrainedDelaunayTriangulateWithVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 471 · function

```
TArray<FIndex3i> UE::Geometry::ConstrainedDelaunayTriangulateWithVertices(const TGeneralPolygon2<RealType> & GeneralPolygon,TArray<TVector2<RealType>> & OutVertices)
```

Границы Ctags · строки 471–479

```
473 Объявляет — TConstrainedDelaunay2<RealType> Triangulation;
474 Записывает в Triangulation.FillRule значение TConstrainedDelaunay2<RealType>::EFillRule::Positive
475 Вызывает Triangulation.Add(GeneralPolygon)
476 Вызывает Triangulation.Triangulate()
477 Записывает в OutVertices значение MoveTemp(Triangulation.Vertices)
478 Возвращает Triangulation.Triangles
```

<a id="sym-640293"></a>

## UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 486 · prototype

```
TArray UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulate(const TGeneralPolygon2<double> & GeneralPolygon)
```

Реализация для этой записи пока не установлена.

<a id="sym-640294"></a>

## UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 487 · prototype

```
TArray UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulate(const TGeneralPolygon2<float> & GeneralPolygon)
```

Реализация для этой записи пока не установлена.

<a id="sym-640295"></a>

## UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulateWithVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 488 · prototype

```
TArray UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulateWithVertices(const TGeneralPolygon2<double> & GeneralPolygon,TArray<TVector2<double>> & Vertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-640296"></a>

## UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulateWithVertices

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ConstrainedDelaunay2.cpp, строка 489 · prototype

```
TArray UE::Geometry::UE::Geometry::ConstrainedDelaunayTriangulateWithVertices(const TGeneralPolygon2<float> & GeneralPolygon,TArray<TVector2<float>> & Vertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-640297"></a>

## UE::Geometry::SplineCurveFitUtils::HasValidParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/BSplineCurveFit.cpp, строка 14 · function

```
bool UE::Geometry::SplineCurveFitUtils::HasValidParameters(const int NumSamples,const int Degree,const int NumControlPoints)
```

AST · строки 14–32

```
16 Если (Degree < 1)
18   Возвращает false
21 Если (Degree >= NumControlPoints)
23   Возвращает false
26 Если (NumControlPoints > NumSamples)
28   Возвращает false
31 Возвращает true
```

<a id="sym-640298"></a>

## UE::Geometry::SplineCurveFitUtils::ScopedListener::ScopedListener

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/BSplineCurveFit.cpp, строка 38 · function

```
UE::Geometry::SplineCurveFitUtils::ScopedListener::ScopedListener(int flags=MyBase::LISTEN_FOR_ALL)
```

AST · строки 38–43

```
39 Инициализирует — : MyBase(flags) , bHasReport(false)
42 Вызывает gte::Logger::Subscribe(this)
```

<a id="sym-640299"></a>

## UE::Geometry::SplineCurveFitUtils::ScopedListener::~ScopedListener

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/BSplineCurveFit.cpp, строка 45 · function

```
UE::Geometry::SplineCurveFitUtils::ScopedListener::~ScopedListener()
```

Передаёт управление gte::Logger::Unsubscribe с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает gte::Logger::Unsubscribe(this)
```

<a id="sym-640300"></a>

## UE::Geometry::SplineCurveFitUtils::ScopedListener::HasReport

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/BSplineCurveFit.cpp, строка 50 · function

```
bool UE::Geometry::SplineCurveFitUtils::ScopedListener::HasReport() const
```

AST · строки 50–50

```
50 Возвращает bHasReport
```

<a id="sym-640301"></a>

## UE::Geometry::SplineCurveFitUtils::ScopedListener::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/BSplineCurveFit.cpp, строка 52 · function

```
void UE::Geometry::SplineCurveFitUtils::ScopedListener::Report(std::string const & message)
```

Выполняет присваивание bHasReport из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в bHasReport значение true
```

<a id="sym-640302"></a>

## UE::Geometry::BSplineCurveFit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/BSplineCurveFit.cpp, строка 62 · function

```
bool UE::Geometry::BSplineCurveFit(const TArray<FVector2f> & DataPoints,const int32 SplineDegree,const int32 NumControlPoints,TArray<FVector2f> & ControlPointsOut)
```

Границы Ctags · строки 62–104

```
64 Операция — typedef FVector2f VectorType;
65 Объявляет — bool bSuccess = false;
67 Операция — using FReal = float;
68 Объявляет — const int32 Dim = 2;
69 Объявляет — const int32 NumSamples = DataPoints.Num();
71 Если (!SplineCurveFitUtils::HasValidParameters(NumSamples, SplineDegree, NumControlPoints))
73   Возвращает bSuccess
76 Объявляет — TArray<float> Data;
77 Вызывает Data.SetNumUninitialized(DataPoints.Num()* Dim)
78 Цикл — for (int i = 0, I = DataPoints.Num(); i < I; ++i)
80   Записывает в Data[Dim * i] значение DataPoints[i].X
81   Записывает в Data[Dim * i + 1] значение DataPoints[i].Y
85 Объявляет — SplineCurveFitUtils::ScopedListener Listener;
88 Объявляет — gte::BSplineCurveFit<float> CurveFit(Dim, NumSamples, Data.GetData(), SplineDegree, NumControlPoints);
91 Если (!Listener.HasReport())
93   Записывает в bSuccess значение true
94   Объявляет — const float* ControlData = CurveFit.GetControlData();
96   Вызывает ControlPointsOut.SetNumUninitialized(NumControlPoints)
97   Цикл — for (int i = 0, I = NumControlPoints; i < I; ++i)
99     Записывает в ControlPointsOut[i] значение VectorType(ControlData[Dim * i] , ControlData[Dim * i + 1])
103 Возвращает bSuccess
```

<a id="sym-640303"></a>

## UE::Geometry::BSplineCurveFit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/BSplineCurveFit.cpp, строка 106 · function

```
bool UE::Geometry::BSplineCurveFit(const TArray<FVector3f> & DataPoints,const int32 SplineDegree,const int32 NumControlPoints,TArray<FVector3f> & ControlPointsOut)
```

Границы Ctags · строки 106–149

```
108 Операция — typedef FVector3f VectorType;
110 Объявляет — bool bSuccess = false;
112 Операция — using FReal = float;
113 Объявляет — const int32 Dim = 3;
114 Объявляет — const int32 NumSamples = DataPoints.Num();
116 Если (!SplineCurveFitUtils::HasValidParameters(NumSamples, SplineDegree, NumControlPoints))
118   Возвращает bSuccess
121 Объявляет — TArray<float> Data;
122 Вызывает Data.SetNumUninitialized(DataPoints.Num() * Dim)
123 Цикл — for (int i = 0, I = DataPoints.Num(); i < I; ++i)
125   Записывает в Data[Dim * i] значение DataPoints[i].X
126   Записывает в Data[Dim * i + 1] значение DataPoints[i].Y
127   Записывает в Data[Dim * i + 2] значение DataPoints[i].Z
131 Объявляет — SplineCurveFitUtils::ScopedListener Listener;
133 Объявляет — gte::BSplineCurveFit<float> CurveFit(Dim, NumSamples, Data.GetData(), SplineDegree, NumControlPoints);
136 Если (!Listener.HasReport())
138   Записывает в bSuccess значение true
140   Объявляет — const float* ControlData = CurveFit.GetControlData();
142   Вызывает ControlPointsOut.SetNumUninitialized(NumControlPoints)
143   Цикл — for (int i = 0, I = NumControlPoints; i < I; ++i)
145     Записывает в ControlPointsOut[i] значение VectorType(ControlData[Dim * i], ControlData[Dim * i + 1], ControlData[Dim * i + 2])
148 Возвращает bSuccess
```

<a id="sym-640304"></a>

## UE::Geometry::Private::PackVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 22 · prototype

```
Clipper2Lib::Point<OutputType> UE::Geometry::Private::PackVector(const TVector2<RealType> InVector,const TVector2<RealType> & InMin,const RealType & InRange)
```

[Разбор связанной реализации](symbols-0641.md#sym-640315)

<a id="sym-640305"></a>

## UE::Geometry::Private::UnpackVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 25 · prototype

```
TVector2<RealType> UE::Geometry::Private::UnpackVector(const Clipper2Lib::Point<InputType> & InPoint,const TVector2<RealType> & InMin,const RealType & InRange)
```

[Разбор связанной реализации](symbols-0641.md#sym-640316)

<a id="sym-640306"></a>

## UE::Geometry::Private::ConvertPolygonToPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 28 · prototype

```
Clipper2Lib::Path<OutputType> UE::Geometry::Private::ConvertPolygonToPath(const TPolygon2<RealType> & InPolygon,const TVector2<RealType> & InMin={},const RealType & InRange={})
```

[Разбор связанной реализации](symbols-0641.md#sym-640317)

<a id="sym-640307"></a>

## UE::Geometry::Private::ConvertPolygonToPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 31 · prototype

```
Clipper2Lib::Path<OutputType> UE::Geometry::Private::ConvertPolygonToPath(const TArrayView<UE::Math::TVector2<RealType>> & InPolygon,const TVector2<RealType> & InMin={},const RealType & InRange={})
```

[Разбор связанной реализации](symbols-0641.md#sym-640318)

<a id="sym-640308"></a>

## UE::Geometry::Private::ConvertPolygonsToPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 34 · prototype

```
Clipper2Lib::Paths<OutputType> UE::Geometry::Private::ConvertPolygonsToPaths(const TArray<TArrayView<UE::Math::TVector2<RealType>>> & InPolygons,const TVector2<RealType> & InMin={},const RealType & InRange={})
```

[Разбор связанной реализации](symbols-0641.md#sym-640319)

<a id="sym-640309"></a>

## UE::Geometry::Private::ConvertGeneralizedPolygonToPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 37 · prototype

```
Clipper2Lib::Paths<OutputType> UE::Geometry::Private::ConvertGeneralizedPolygonToPath(const UE::Geometry::TGeneralPolygon2<RealType> & InPolygon,const TVector2<RealType> & InMin={},const RealType & InRange={})
```

[Разбор связанной реализации](symbols-0641.md#sym-640321)

<a id="sym-640310"></a>

## UE::Geometry::Private::AddGeneralizedPolygonToPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 40 · prototype

```
void UE::Geometry::Private::AddGeneralizedPolygonToPaths(Clipper2Lib::Paths<OutputType> & OutPaths,const UE::Geometry::TGeneralPolygon2<RealType> & InPolygon,const TVector2<RealType> & InMin={},const RealType & InRange={})
```

[Разбор связанной реализации](symbols-0641.md#sym-640320)

<a id="sym-640311"></a>

## UE::Geometry::Private::ConvertPathToPolygon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 43 · prototype

```
TPolygon2<RealType> UE::Geometry::Private::ConvertPathToPolygon(const Clipper2Lib::Path<InputType> & InPath,const TVector2<RealType> & InMin={},const RealType & InRange={})
```

[Разбор связанной реализации](symbols-0641.md#sym-640322)

<a id="sym-640312"></a>

## UE::Geometry::Private::ConvertPolyTreeToPolygons

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 46 · prototype

```
void UE::Geometry::Private::ConvertPolyTreeToPolygons(const Clipper2Lib::PolyPath<InputType> * InPaths,TArray<UE::Geometry::TGeneralPolygon2<RealType>> & OutPolygons,const TVector2<RealType> & InMin={} ,const RealType & InRange={},int ParentPolygonIdx=-1)
```

[Разбор связанной реализации](symbols-0641.md#sym-640323)

<a id="sym-640313"></a>

## UE::Geometry::Private::ConvertPathToUEPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 49 · prototype

```
TArray<TVector2<RealType>> UE::Geometry::Private::ConvertPathToUEPath(const Clipper2Lib::Path<InputType> & InPath,const TVector2<RealType> & InMin,const RealType & InRange)
```

[Разбор связанной реализации](symbols-0641.md#sym-640324)

<a id="sym-640314"></a>

## UE::Geometry::Private::ConvertPathsToUEPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.h, строка 52 · prototype

```
TArray<TArray<TVector2<RealType>>> UE::Geometry::Private::ConvertPathsToUEPaths(const Clipper2Lib::Paths<InputType> & InPaths,const TVector2<RealType> & InMin,const RealType & InRange)
```

[Разбор связанной реализации](symbols-0641.md#sym-640325)

<a id="sym-640315"></a>

## UE::Geometry::Private::PackVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 10 · function

```
Clipper2Lib::Point<OutputType> UE::Geometry::Private::PackVector(const TVector2<RealType> InVector,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 10–20

```
12 Объявляет — constexpr RealType RealTypeRange = static_cast<RealType>(IntRange);
13 Объявляет — constexpr RealType RealTypeMin = static_cast<RealType>(IntMin);
15 Возвращает Clipper2Lib::Point<OutputType>{ static_cast<OutputType>((((InVector.X - InMin.X) / InRange) * RealTypeRange) + RealTypeMin), static_cast<OutputType>((((InVector.Y - InMin.Y) / InRange) * RealTypeRange) + RealTypeMin) }
```

<a id="sym-640316"></a>

## UE::Geometry::Private::UnpackVector

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 23 · function

```
TVector2<RealType> UE::Geometry::Private::UnpackVector(const Clipper2Lib::Point<InputType> & InPoint,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 23–34

```
25 Объявляет — const Clipper2Lib::Point<RealType> RealTypePoint(static_cast<RealType>(InPoint.x), static_cast<RealType>(InPoint.y));
26 Объявляет — constexpr RealType RealTypeRange = static_cast<RealType>(IntRange);
27 Объявляет — constexpr RealType RealTypeMin = static_cast<RealType>(IntMin);
29 Возвращает { (((static_cast<RealType>(RealTypePoint.x - RealTypeMin) / RealTypeRange) * InRange) + InMin.X), (((static_cast<RealType>(RealTypePoint.y - RealTypeMin) / RealTypeRange) * InRange) + InMin.Y) }
```

<a id="sym-640317"></a>

## UE::Geometry::Private::ConvertPolygonToPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 37 · function

```
Clipper2Lib::Path<OutputType> UE::Geometry::Private::ConvertPolygonToPath(const TPolygon2<RealType> & InPolygon,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 37–54

```
39 Объявляет — Clipper2Lib::Path<OutputType> Path;
40 Вызывает Path.reserve(InPolygon.VertexCount())
41 Цикл — for(int32 Idx = 0; Idx < InPolygon.VertexCount(); ++Idx)
44   Если (TIsIntegral<OutputType>::Value)
46     Вызывает Path.emplace_back(PackVector<RealType, OutputType>(InPolygon[Idx], InMin, InRange))
48   Иначе
48     Если (TIsFloatingPoint<OutputType>::Value)
50       Вызывает Path.emplace_back(InPolygon[Idx].X, InPolygon[Idx].Y)
53 Возвращает Path
```

<a id="sym-640318"></a>

## UE::Geometry::Private::ConvertPolygonToPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 57 · function

```
Clipper2Lib::Path<OutputType> UE::Geometry::Private::ConvertPolygonToPath(const TArrayView<UE::Math::TVector2<RealType>> & InPolygon,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 57–74

```
59 Объявляет — Clipper2Lib::Path<OutputType> Path;
60 Вызывает Path.reserve(InPolygon.Num())
61 Цикл — for(int32 Idx = 0; Idx < InPolygon.Num(); ++Idx)
64   Если (TIsIntegral<OutputType>::Value)
66     Вызывает Path.emplace_back(PackVector<RealType, OutputType>(InPolygon[Idx], InMin, InRange))
68   Иначе
68     Если (TIsFloatingPoint<OutputType>::Value)
70       Вызывает Path.emplace_back(InPolygon[Idx].X, InPolygon[Idx].Y)
73 Возвращает Path
```

<a id="sym-640319"></a>

## UE::Geometry::Private::ConvertPolygonsToPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 77 · function

```
Clipper2Lib::Paths<OutputType> UE::Geometry::Private::ConvertPolygonsToPaths(const TArray<TArrayView<UE::Math::TVector2<RealType>>> & InPolygons,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 77–86

```
79 Объявляет — Clipper2Lib::Paths<OutputType> Paths;
80 Вызывает Paths.reserve(InPolygons.Num())
81 Перебор — for(const TArrayView<UE::Math::TVector2<RealType>>& Polygon : InPolygons)
83   Вызывает Paths.push_back(ConvertPolygonToPath<RealType, OutputType>(Polygon, InMin, InRange))
85 Возвращает Paths
```

<a id="sym-640320"></a>

## UE::Geometry::Private::AddGeneralizedPolygonToPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 89 · function

```
void UE::Geometry::Private::AddGeneralizedPolygonToPaths(Clipper2Lib::Paths<OutputType> & OutPaths,const UE::Geometry::TGeneralPolygon2<RealType> & InPolygon,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 89–97

```
91 Вызывает OutPaths.reserve(OutPaths.size() + 1 + InPolygon.GetHoles().Num())
92 Вызывает OutPaths.push_back(ConvertPolygonToPath<RealType, OutputType>(InPolygon.GetOuter(), InMin, InRange))
93 Перебор — for(const TPolygon2<RealType>& HolePath : InPolygon.GetHoles())
95   Вызывает OutPaths.push_back(ConvertPolygonToPath<RealType, OutputType>(HolePath, InMin, InRange))
```

<a id="sym-640321"></a>

## UE::Geometry::Private::ConvertGeneralizedPolygonToPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 99 · function

```
Clipper2Lib::Paths<OutputType> UE::Geometry::Private::ConvertGeneralizedPolygonToPath(const UE::Geometry::TGeneralPolygon2<RealType> & InPolygon,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 99–104

```
101 Объявляет — Clipper2Lib::Paths<OutputType> Paths;
102 Вызывает AddGeneralizedPolygonToPaths(Paths, InPolygon, InMin, InRange)
103 Возвращает Paths
```

<a id="sym-640322"></a>

## UE::Geometry::Private::ConvertPathToPolygon

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 107 · function

```
TPolygon2<RealType> UE::Geometry::Private::ConvertPathToPolygon(const Clipper2Lib::Path<InputType> & InPath,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 107–123

```
109 Объявляет — TPolygon2<RealType> Polygon;
110 Цикл — for(int32 PointIdx = 0; PointIdx < InPath.size(); ++PointIdx)
112   Объявляет — const Clipper2Lib::Point<InputType> Point = InPath[PointIdx];
113   Если (TIsIntegral<InputType>::Value)
115     Вызывает Polygon.AppendVertex(UnpackVector<InputType, RealType>(Point, InMin, InRange))
117   Иначе
117     Если (TIsFloatingPoint<InputType>::Value)
119       Вызывает Polygon.AppendVertex({static_cast<RealType>(Point.x), static_cast<RealType>(Point.y)})
122 Возвращает Polygon
```

<a id="sym-640323"></a>

## UE::Geometry::Private::ConvertPolyTreeToPolygons

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 127 · function

```
void UE::Geometry::Private::ConvertPolyTreeToPolygons(const Clipper2Lib::PolyPath<InputType> * InPaths,TArray<UE::Geometry::TGeneralPolygon2<RealType>> & OutPolygons,const TVector2<RealType> & InMin,const RealType & InRange,int ParentPolygonIdx)
```

AST · строки 127–153

```
129 Если (OutPolygons.IsEmpty())
131   Записывает в ParentPolygonIdx значение -1
134 Объявляет — const Clipper2Lib::Path<InputType>& InputPolygon = InPaths->Polygon();
135 Объявляет — TPolygon2<RealType> OutputPolygon = ConvertPathToPolygon<InputType, RealType>(InputPolygon, InMin, InRange);
137 Если (OutputPolygon.VertexCount() > 0)
139   Если (InPaths->IsHole() && ensure(OutPolygons.IsValidIndex(ParentPolygonIdx)))
141     Вызывает OutPolygons[ParentPolygonIdx].AddHole(OutputPolygon, false, false)
143   Иначе
145     Записывает в ParentPolygonIdx значение OutPolygons.Emplace(OutputPolygon)
149 Перебор — for(const Clipper2Lib::PolyPath<InputType>* const ChildPath : *InPaths)
151   Вызывает ConvertPolyTreeToPolygons<InputType, RealType>(ChildPath, OutPolygons, InMin, InRange, ParentPolygonIdx)
```

<a id="sym-640324"></a>

## UE::Geometry::Private::ConvertPathToUEPath

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 156 · function

```
TArray<TVector2<RealType>> UE::Geometry::Private::ConvertPathToUEPath(const Clipper2Lib::Path<InputType> & InPath,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 156–173

```
158 Объявляет — TArray<TVector2<RealType>> Path;
159 Вызывает Path.Reserve(InPath.size())
160 Перебор — for (const Clipper2Lib::Point<InputType>& Point : InPath)
162   Если (TIsIntegral<InputType>::Value)
164     Вызывает Path.Add(UnpackVector<InputType, RealType>(Point, InMin, InRange))
166   Иначе
166     Если (TIsFloatingPoint<InputType>::Value)
168       Вызывает Path.Add({ static_cast<RealType>(Point.x), static_cast<RealType>(Point.y) })
172 Возвращает Path
```

<a id="sym-640325"></a>

## UE::Geometry::Private::ConvertPathsToUEPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/ClipperUtils.inl, строка 176 · function

```
TArray<TArray<TVector2<RealType>>> UE::Geometry::Private::ConvertPathsToUEPaths(const Clipper2Lib::Paths<InputType> & InPaths,const TVector2<RealType> & InMin,const RealType & InRange)
```

AST · строки 176–186

```
178 Объявляет — TArray<TArray<TVector2<RealType>>> Paths;
179 Вызывает Paths.Reserve(InPaths.size())
180 Перебор — for (const Clipper2Lib::Path<InputType>& InPath : InPaths)
182   Вызывает Paths.Add(ConvertPathToUEPath<InputType, RealType>(InPath, InMin, InRange))
185 Возвращает Paths
```

<a id="sym-640326"></a>

## UE::Geometry::Private::Clip

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 12 · function

```
bool UE::Geometry::Private::Clip(const Clipper2Lib::ClipType & InClipType,const UE::Geometry::TGeneralPolygon2<RealType> & InPolygonA,const UE::Geometry::TGeneralPolygon2<RealType> & InPolygonB,TArray<UE::Geometry::TGeneralPolygon2<RealType>> & OutResult)
```

AST · строки 12–42

```
19 Объявляет — TAxisAlignedBox2<RealType> InputBounds = InPolygonA.GetOuter().Bounds();
20 Объявляет — TAxisAlignedBox2<RealType> InputBoundsB = InPolygonB.GetOuter().Bounds();
21 Вызывает InputBounds.Contain(InputBoundsB)
23 Объявляет — RealType InputRange = (InputBounds.Extents() * 2).GetMax();
25 Объявляет — const Clipper2Lib::Paths<IntegralType> PathsA = ConvertGeneralizedPolygonToPath<RealType, IntegralType>(InPolygonA, InputBounds.Min, InputRange);
26 Объявляет — const Clipper2Lib::Paths<IntegralType> PathsB = ConvertGeneralizedPolygonToPath<RealType, IntegralType>(InPolygonB, InputBounds.Min, InputRange);
28 Объявляет — Clipper2Lib::Clipper64 Clipper;
29 Вызывает Clipper.AddSubject(PathsA)
30 Вызывает Clipper.AddClip(PathsB)
32 Объявляет — Clipper2Lib::PolyTree<IntegralType> ResultTree;
33 Объявляет — Clipper2Lib::Paths64 ResultOpenPaths;
34 Объявляет — const bool bExecuteResult = Clipper.Execute(InClipType, Clipper2Lib::FillRule::NonZero, ResultTree, ResultOpenPaths);
36 Если (bExecuteResult)
38   Вызывает ConvertPolyTreeToPolygons<IntegralType, RealType>(&ResultTree, OutResult, InputBounds.Min, InputRange)
41 Возвращает bExecuteResult
```

<a id="sym-640327"></a>

## UE::Geometry::Private::ClipArrays

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 46 · function

```
bool UE::Geometry::Private::ClipArrays(const Clipper2Lib::ClipType & InClipType,TArrayView<const FGeneralPolygon2d> SubjPolygons,TArrayView<const FGeneralPolygon2d> ClipPolygons,TArray<FGeneralPolygon2d> & ResultOut)
```

AST · строки 46–84

```
52 Объявляет — TAxisAlignedBox2<RealType> InputBounds;
53 Перебор — for (const FGeneralPolygon2d& Polygon : SubjPolygons)
55   Вызывает InputBounds.Contain(Polygon.GetOuter().Bounds())
57 Перебор — for (const FGeneralPolygon2d& Polygon : ClipPolygons)
59   Вызывает InputBounds.Contain(Polygon.GetOuter().Bounds())
61 Объявляет — RealType InputRange = (InputBounds.Extents() * 2).GetMax();
63 Объявляет — Clipper2Lib::Clipper64 Clipper;
64 Перебор — for (const FGeneralPolygon2d& Polygon : SubjPolygons)
66   Вызывает Clipper.AddSubject(ConvertGeneralizedPolygonToPath<RealType, IntegralType>(Polygon, InputBounds.Min, InputRange))
68 Перебор — for (const FGeneralPolygon2d& Polygon : ClipPolygons)
70   Вызывает Clipper.AddClip(ConvertGeneralizedPolygonToPath<RealType, IntegralType>(Polygon, InputBounds.Min, InputRange))
73 Объявляет — Clipper2Lib::PolyTree<IntegralType> ResultTree;
74 Объявляет — Clipper2Lib::Paths64 ResultOpenPaths;
75 Объявляет — const bool bExecuteResult = Clipper.Execute(InClipType, Clipper2Lib::FillRule::NonZero, ResultTree, ResultOpenPaths);
77 Если (bExecuteResult)
79   Вызывает ResultOut.Reset()
80   Вызывает ConvertPolyTreeToPolygons<IntegralType, RealType>(&ResultTree, ResultOut, InputBounds.Min, InputRange)
83 Возвращает bExecuteResult
```

<a id="sym-640328"></a>

## UE::Geometry::Private::ClipPaths

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 88 · function

```
bool UE::Geometry::Private::ClipPaths(const Clipper2Lib::ClipType & InClipType,const TArray<TArrayView<FVector2D>> & SubjPaths,TArrayView<const FGeneralPolygon2d> ClipPolygons,TArray<TArray<FVector2D>> & ResultOut)
```

AST · строки 88–124

```
94 Объявляет — TAxisAlignedBox2<RealType> InputBounds;
95 Перебор — for (TArrayView<FVector2D> Path : SubjPaths)
97   Вызывает InputBounds.Contain(Path)
99 Перебор — for (const FGeneralPolygon2d& Polygon : ClipPolygons)
101   Вызывает InputBounds.Contain(Polygon.GetOuter().Bounds())
103 Объявляет — RealType InputRange = (InputBounds.Extents() * 2).GetMax();
105 Объявляет — Clipper2Lib::Clipper64 Clipper;
107 Вызывает Clipper.AddOpenSubject(ConvertPolygonsToPaths<RealType, IntegralType>(SubjPaths, InputBounds.Min, InputRange))
109 Перебор — for (const FGeneralPolygon2d& Polygon : ClipPolygons)
111   Вызывает Clipper.AddClip(ConvertGeneralizedPolygonToPath<RealType, IntegralType>(Polygon, InputBounds.Min, InputRange))
114 Объявляет — Clipper2Lib::PolyTree<IntegralType> ResultTree;
115 Объявляет — Clipper2Lib::Paths64 ResultOpenPaths;
116 Объявляет — const bool bExecuteResult = Clipper.Execute(InClipType, Clipper2Lib::FillRule::NonZero, ResultTree, ResultOpenPaths);
118 Если (bExecuteResult)
120   Записывает в ResultOut значение ConvertPathsToUEPaths(ResultOpenPaths, InputBounds.Min, InputRange)
123 Возвращает bExecuteResult
```

<a id="sym-640329"></a>

## UE::Geometry::PolygonsUnion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 132 · function

```
bool UE::Geometry::PolygonsUnion(TArrayView<const FGeneralPolygon2d> Polygons,TArray<FGeneralPolygon2d> & ResultOut,bool bCopyInputOnFailure)
```

AST · строки 132–143

```
135 Объявляет — bool bResult = Private::ClipArrays<double>(Clipper2Lib::ClipType::Union, Polygons, TArrayView<const FGeneralPolygon2d>(), ResultOut);
137 Если (bCopyInputOnFailure && !bResult && ResultOut.GetData() != Polygons.GetData())
139   Вызывает ResultOut.Reset(Polygons.Num())
140   Вызывает ResultOut.Append(Polygons)
142 Возвращает bResult
```

<a id="sym-640330"></a>

## UE::Geometry::PolygonsDifference

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 144 · function

```
bool UE::Geometry::PolygonsDifference(TArrayView<const FGeneralPolygon2d> SubjPolygons,TArrayView<const FGeneralPolygon2d> ClipPolygons,TArray<FGeneralPolygon2d> & ResultOut)
```

AST · строки 144–147

```
146 Возвращает Private::ClipArrays<double>(Clipper2Lib::ClipType::Difference, SubjPolygons, ClipPolygons, ResultOut)
```

<a id="sym-640331"></a>

## UE::Geometry::PolygonsIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 148 · function

```
bool UE::Geometry::PolygonsIntersection(TArrayView<const FGeneralPolygon2d> SubjPolygons,TArrayView<const FGeneralPolygon2d> ClipPolygons,TArray<FGeneralPolygon2d> & ResultOut)
```

AST · строки 148–151

```
150 Возвращает Private::ClipArrays<double>(Clipper2Lib::ClipType::Intersection, SubjPolygons, ClipPolygons, ResultOut)
```

<a id="sym-640332"></a>

## UE::Geometry::PolygonsExclusiveOr

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 152 · function

```
bool UE::Geometry::PolygonsExclusiveOr(TArrayView<const FGeneralPolygon2d> SubjPolygons,TArrayView<const FGeneralPolygon2d> ClipPolygons,TArray<FGeneralPolygon2d> & ResultOut)
```

AST · строки 152–155

```
154 Возвращает Private::ClipArrays<double>(Clipper2Lib::ClipType::Xor, SubjPolygons, ClipPolygons, ResultOut)
```

<a id="sym-640333"></a>

## UE::Geometry::PathsIntersection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 156 · function

```
bool UE::Geometry::PathsIntersection(const TArray<TArrayView<FVector2d>> & SubjPaths,TArrayView<const FGeneralPolygon2d> ClipPolygons,TArray<TArray<FVector2d>> & PathsOut)
```

AST · строки 156–159

```
158 Возвращает Private::ClipPaths<double>(Clipper2Lib::ClipType::Intersection, SubjPaths, ClipPolygons, PathsOut)
```

<a id="sym-640334"></a>

## UE::Geometry::PathsDifference

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 160 · function

```
bool UE::Geometry::PathsDifference(const TArray<TArrayView<FVector2d>> & SubjPaths,TArrayView<const FGeneralPolygon2d> ClipPolygons,TArray<TArray<FVector2d>> & PathsOut)
```

AST · строки 160–163

```
162 Возвращает Private::ClipPaths<double>(Clipper2Lib::ClipType::Difference, SubjPaths, ClipPolygons, PathsOut)
```

<a id="sym-640335"></a>

## TBooleanPolygon2Polygon2::TBooleanPolygon2Polygon2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 170 · function

```
TBooleanPolygon2Polygon2::TBooleanPolygon2Polygon2(const GeometryType & InPolygonA,const GeometryType & InPolygonB)
```

AST · строки 170–177

```
173 Инициализирует — : PolygonA(InPolygonA) , PolygonB(InPolygonB) , Result()
176 Пустое тело функции.
```

<a id="sym-640336"></a>

## TBooleanPolygon2Polygon2::ComputeResult

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonIntersectionUtils.cpp, строка 180 · function

```
bool TBooleanPolygon2Polygon2::ComputeResult()
```

AST · строки 180–202

```
182 Если (OperationType == EPolygonBooleanOp::Union)
184   Возвращает Private::Clip<RealType>(Clipper2Lib::ClipType::Union, PolygonA, PolygonB, Result)
186 Иначе
186   Если (OperationType == EPolygonBooleanOp::Difference)
188     Возвращает Private::Clip<RealType>(Clipper2Lib::ClipType::Difference, PolygonA, PolygonB, Result)
190   Иначе
190     Если (OperationType == EPolygonBooleanOp::Intersect)
192       Возвращает Private::Clip<RealType>(Clipper2Lib::ClipType::Intersection, PolygonA, PolygonB, Result)
194     Иначе
194       Если (OperationType == EPolygonBooleanOp::ExclusiveOr)
196         Возвращает Private::Clip<RealType>(Clipper2Lib::ClipType::Xor, PolygonA, PolygonB, Result)
198       Иначе
200         Возвращает false
```

<a id="sym-640337"></a>

## UE::Geometry::Private::Offset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonOffsetUtils.cpp, строка 15 · function

```
bool UE::Geometry::Private::Offset(const TArray<TArrayView<TVector2<RealType>>> & InPolygons,const EPolygonOffsetJoinType & InJoinType,const EPolygonOffsetEndType & InEndType,const RealType & InOffset,const RealType & InMiterLimit,TArray<UE::Geometry::TGeneralPolygon2<RealType>> & OutResult,double MaxStepsPerRadian,double DefaultStepsPerRadianScale)
```

AST · строки 15–87

```
26 Объявляет — UE::Math::TBox2<RealType> InputBounds(EForceInit::ForceInitToZero);
27 Перебор — for(const TArrayView<TVector2<RealType>>& Polygon : InPolygons)
29   Если (!Polygon.IsEmpty())
31     Объявляет — UE::Math::TBox2<RealType> PolygonBounds(&Polygon[0], Polygon.Num());
32     Обновляет InputBounds операцией += с PolygonBounds
36 Объявляет — Clipper2Lib::ClipperOffset ClipperOffset;
38 Объявляет — bool bOneSidedOffset = InEndType == EPolygonOffsetEndType::Polygon;
40 Объявляет — RealType OffsetExpand = bOneSidedOffset ? FMath::Max(0, InOffset) : FMath::Abs(InOffset);
41 Объявляет — RealType MaxMiterExpand = InJoinType == EPolygonOffsetJoinType::Miter ? InMiterLimit : 0;
42 Записывает в InputBounds значение InputBounds.ExpandBy(OffsetExpand + MaxMiterExpand)
43 Объявляет — RealType InputRange = FMath::Max(TMathUtil<RealType>::ZeroTolerance, InputBounds.GetSize().GetMax());
44 Вызывает ClipperOffset.SetRoundScaleFactors(static_cast<double>(InputRange) / static_cast<double>(IntRange), DefaultStepsPerRadianScale, MaxStepsPerRadian)
46 Объявляет — const Clipper2Lib::Paths<IntegralType> Paths = ConvertPolygonsToPaths<RealType, IntegralType>(InPolygons, InputBounds.Min, InputRange);
48 Вызывает ClipperOffset.MergeGroups(false)
49 Вызывает ClipperOffset.AddPaths(Paths, static_cast<Clipper2Lib::JoinType>(InJoinType), static_cast<Clipper2Lib::EndType>(InEndType))
50 Вызывает ClipperOffset.MiterLimit(InMiterLimit)
52 Объявляет — RealType ScaledOffset = FMath::Floor(static_cast<RealType>((InOffset / InputRange) * static_cast<RealType>(IntRange)));
53 Объявляет — Clipper2Lib::Paths64 OffsetResultPaths = ClipperOffset.Execute(ScaledOffset);
55 Если (OffsetResultPaths.size() <= 0)
58   Вызывает OutResult.Reset()
59   Возвращает true
62 Объявляет — bool bExecuteResult = true;
63 Если (OffsetResultPaths.size() > 1)
66   Объявляет — Clipper2Lib::Clipper64 Clipper;
67   Записывает в Clipper.PreserveCollinear значение false
68   Вызывает Clipper.AddSubject(OffsetResultPaths)
70   Объявляет — Clipper2Lib::PolyTree64 UnionResultPolyTree;
71   Объявляет — Clipper2Lib::Paths64 UnionResultOpenPaths;
72   Записывает в bExecuteResult значение Clipper.Execute(Clipper2Lib::ClipType::Union, Clipper2Lib::FillRule::NonZero, UnionResultPolyTree, UnionResultOpenPaths)
74   Если (bExecuteResult)
76     Вызывает OutResult.Reset()
77     Вызывает ConvertPolyTreeToPolygons<IntegralType, RealType>(&UnionResultPolyTree, OutResult, InputBounds.Min, InputRange)
80 Иначе
82   Вызывает OutResult.Reset()
83   Вызывает OutResult.Add(ConvertPathToPolygon(OffsetResultPaths.back(), InputBounds.Min, InputRange))
86 Возвращает bExecuteResult
```

<a id="sym-640338"></a>

## UE::Geometry::Private::ApplyOffsetsToGeneralPolygons

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonOffsetUtils.cpp, строка 90 · function

```
bool UE::Geometry::Private::ApplyOffsetsToGeneralPolygons(const TArrayView<const UE::Geometry::TGeneralPolygon2<RealType>> InPolygons,const EPolygonOffsetJoinType & InJoinType,const EPolygonOffsetEndType & InEndType,TArrayView<const RealType> InOffsets,const RealType & InMiterLimit,TArray<UE::Geometry::TGeneralPolygon2<RealType>> & OutResult,bool bCopyInputOnFailure,double MaxStepsPerRadian,double DefaultStepsPerRadianScale)
```

AST · строки 90–179

```
102 Объявляет — FAxisAlignedBox2d AccumBounds = FAxisAlignedBox2d::Empty();
103 Перебор — for (const FGeneralPolygon2d& Polygon : InPolygons)
105   Вызывает AccumBounds.Contain(Polygon.Bounds())
108 Объявляет — bool bOneSidedOffset = InEndType == EPolygonOffsetEndType::Polygon;
110 Объявляет — RealType MaxExpandBounds = 0;
111 Перебор — for (const RealType& Offset : InOffsets)
113   Записывает в MaxExpandBounds значение FMath::Max(MaxExpandBounds, bOneSidedOffset ? FMath::Max(0, Offset) : FMath::Abs(Offset))
115 Объявляет — RealType MaxMiterExpand = InJoinType == EPolygonOffsetJoinType::Miter ? InMiterLimit : 0;
116 Вызывает AccumBounds.Expand(MaxExpandBounds + MaxMiterExpand)
117 Объявляет — RealType InputRange = FMath::Max(TMathUtil<RealType>::ZeroTolerance, (AccumBounds.Extents() * 2).GetMax());
119 Объявляет — Clipper2Lib::Paths64 CurrentPaths;
120 Перебор — for (const FGeneralPolygon2d& Polygon : InPolygons)
122   Вызывает AddGeneralizedPolygonToPaths<RealType, IntegralType>(CurrentPaths, Polygon, AccumBounds.Min, InputRange)
125 Объявляет — int NumOffsets = InOffsets.Num();
126 Цикл — for (int OffsetIdx = 0; OffsetIdx < NumOffsets; ++OffsetIdx)
128   Объявляет — Clipper2Lib::ClipperOffset ClipperOffset;
129   Вызывает ClipperOffset.SetRoundScaleFactors(static_cast<double>(InputRange) / static_cast<double>(IntRange), DefaultStepsPerRadianScale, MaxStepsPerRadian)
130   Вызывает ClipperOffset.MergeGroups(OffsetIdx + 1 != NumOffsets)
131   Вызывает ClipperOffset.AddPaths(CurrentPaths, static_cast<Clipper2Lib::JoinType>(InJoinType), static_cast<Clipper2Lib::EndType>(InEndType))
132   Вызывает ClipperOffset.MiterLimit(InMiterLimit)
134   Объявляет — RealType ScaledOffset = FMath::Floor(static_cast<RealType>((InOffsets[OffsetIdx] / InputRange) * static_cast<RealType>(IntRange)));
135   Записывает в CurrentPaths значение ClipperOffset.Execute(ScaledOffset)
137   Если (CurrentPaths.size() <= 0)
140     Вызывает OutResult.Reset()
141     Возвращает true
146 Объявляет — bool bExecuteResult = true;
147 Если (CurrentPaths.size() > 1)
150   Объявляет — Clipper2Lib::Clipper64 Clipper;
151   Записывает в Clipper.PreserveCollinear значение false
152   Вызывает Clipper.AddSubject(CurrentPaths)
154   Объявляет — Clipper2Lib::PolyTree64 UnionResultPolyTree;
155   Объявляет — Clipper2Lib::Paths64 UnionResultOpenPaths;
156   Записывает в bExecuteResult значение Clipper.Execute(Clipper2Lib::ClipType::Union, Clipper2Lib::FillRule::NonZero, UnionResultPolyTree, UnionResultOpenPaths)
158   Если (bExecuteResult)
160     Вызывает OutResult.Reset()
161     Вызывает ConvertPolyTreeToPolygons<IntegralType, RealType>(&UnionResultPolyTree, OutResult, AccumBounds.Min, InputRange)
163   Иначе
165     Если (bCopyInputOnFailure && OutResult.GetData() != InPolygons.GetData())
167       Вызывает OutResult.Reset()
168       Вызывает OutResult.Append(InPolygons)
172 Иначе
174   Вызывает OutResult.Reset()
175   Вызывает OutResult.Add(ConvertPathToPolygon(CurrentPaths.back(), AccumBounds.Min, InputRange))
178 Возвращает bExecuteResult
```

<a id="sym-640339"></a>

## TOffsetPolygon2::TOffsetPolygon2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonOffsetUtils.cpp, строка 183 · function

```
TOffsetPolygon2::TOffsetPolygon2(const TArray<GeometryType> & InPolygons)
```

AST · строки 183–188

```
185 Инициализирует — : Polygons(InPolygons) , Result()
187 Пустое тело функции.
```

<a id="sym-640340"></a>

## TOffsetPolygon2::ComputeResult

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonOffsetUtils.cpp, строка 191 · function

```
bool TOffsetPolygon2::ComputeResult()
```

AST · строки 191–195

```
193 Записывает в MiterLimit значение FMath::Max<RealType>(static_cast<RealType>(2.0), MiterLimit)
194 Возвращает Private::Offset<RealType>(Polygons, JoinType, EndType, Offset, MiterLimit, Result, MaxStepsPerRadian, DefaultStepsPerRadianScale)
```

<a id="sym-640341"></a>

## UE::Geometry::PolygonsOffset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonOffsetUtils.cpp, строка 203 · function

```
bool UE::Geometry::PolygonsOffset(double Offset,TArrayView<const FGeneralPolygon2d> Polygons,TArray<FGeneralPolygon2d> & ResultOut,bool bCopyInputOnFailure,double MiterLimit,EPolygonOffsetJoinType JoinType,EPolygonOffsetEndType EndType,double MaxStepsPerRadian,double DefaultStepsPerRadianScale)
```

AST · строки 203–218

```
212 Объявляет — using namespace UE::Geometry::Private;
214 Объявляет — TArrayView<const double> OffsetsView(&Offset, 1);
215 Объявляет — bool bSuccess = ApplyOffsetsToGeneralPolygons<double>(Polygons, JoinType, EndType, OffsetsView, MiterLimit, ResultOut, bCopyInputOnFailure, MaxStepsPerRadian, DefaultStepsPerRadianScale);
217 Возвращает bSuccess
```

<a id="sym-640342"></a>

## UE::Geometry::PolygonsOffsets

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Curve/PolygonOffsetUtils.cpp, строка 220 · function

```
bool UE::Geometry::PolygonsOffsets(double FirstOffset,double SecondOffset,TArrayView<const FGeneralPolygon2d> Polygons,TArray<FGeneralPolygon2d> & ResultOut,bool bCopyInputOnFailure,double MiterLimit,EPolygonOffsetJoinType JoinType,EPolygonOffsetEndType EndType,double MaxStepsPerRadian,double DefaultStepsPerRadianScale)
```

AST · строки 220–236

```
229 Объявляет — using namespace UE::Geometry::Private;
231 Объявляет — double Offsets[2]{ FirstOffset, SecondOffset };
232 Объявляет — TArrayView<const double> OffsetsView(Offsets, 2);
233 Объявляет — bool bSuccess = ApplyOffsetsToGeneralPolygons<double>(Polygons, JoinType, EndType, OffsetsView, MiterLimit, ResultOut, bCopyInputOnFailure, MaxStepsPerRadian, DefaultStepsPerRadianScale);
235 Возвращает bSuccess
```

<a id="sym-640343"></a>

## TDistLine3Circle3::ComputeResult

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Distance/DistLine3Circle3.cpp, строка 11 · function

```
Real TDistLine3Circle3::ComputeResult()
```

AST · строки 11–33

```
13 Если (DistanceSquared >= 0)
15   Возвращает DistanceSquared
18 Объявляет — gte::Line3<Real> gteLine = Convert(Line);
19 Объявляет — gte::Circle3<Real> gteCircle = Convert(Circle);
21 Объявляет — gte::DCPQuery<Real, gte::Line3<Real>, gte::Circle3<Real>> Query;
22 Объявляет — auto Result = Query(gteLine, gteCircle);
24 Записывает в DistanceSquared значение Result.sqrDistance
25 Записывает в NumClosestPairs значение Result.numClosestPairs
26 Записывает в LineClosest[0] значение Convert(Result.lineClosest[0])
27 Записывает в LineClosest[1] значение Convert(Result.lineClosest[1])
28 Записывает в CircleClosest[0] значение Convert(Result.circleClosest[0])
29 Записывает в CircleClosest[1] значение Convert(Result.circleClosest[1])
30 Записывает в bIsEquiDistant значение Result.equidistant
32 Возвращает DistanceSquared
```

<a id="sym-640344"></a>

## DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetNumFaces

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 29 · function

```
int DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetNumFaces(const SMikkTSpaceContext * Context)
```

AST · строки 29–33

```
31 Объявляет — const FDynamicMeshInfo* MeshInfo = (const FDynamicMeshInfo*)(Context->m_pUserData);
32 Возвращает MeshInfo->Mesh->MaxTriangleID()
```

<a id="sym-640345"></a>

## DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetNumVertsOfFace

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 35 · function

```
int DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetNumVertsOfFace(const SMikkTSpaceContext * Context,const int FaceIdx)
```

AST · строки 35–39

```
37 Объявляет — const FDynamicMeshInfo* MeshInfo = (const FDynamicMeshInfo*)(Context->m_pUserData);
38 Возвращает MeshInfo->Mesh->IsTriangle(FaceIdx) ? 3 : 0
```

<a id="sym-640346"></a>

## DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetPosition

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 41 · function

```
void DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetPosition(const SMikkTSpaceContext * Context,float Position[3],const int FaceIdx,const int VertIdx)
```

AST · строки 41–49

```
43 Объявляет — const FDynamicMeshInfo* MeshInfo = (const FDynamicMeshInfo*)(Context->m_pUserData);
44 Объявляет — FIndex3i Triangle = MeshInfo->Mesh->GetTriangle(FaceIdx);
45 Объявляет — FVector3d VertexPos = MeshInfo->Mesh->GetVertex(Triangle[VertIdx]);
46 Записывает в Position[0] значение (float)VertexPos.X
47 Записывает в Position[1] значение (float)VertexPos.Y
48 Записывает в Position[2] значение (float)VertexPos.Z
```

<a id="sym-640347"></a>

## DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetNormal

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 51 · function

```
void DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetNormal(const SMikkTSpaceContext * Context,float Normal[3],const int FaceIdx,const int VertIdx)
```

AST · строки 51–67

```
53 Объявляет — const FDynamicMeshInfo* MeshInfo = (const FDynamicMeshInfo*)(Context->m_pUserData);
54 Объявляет — FIndex3i NormTriangle = MeshInfo->NormalOverlay->GetTriangle(FaceIdx);
55 Объявляет — FVector3f Normalf;
56 Если (NormTriangle.A == IndexConstants::InvalidID)
58   Записывает в Normalf значение FVector3f::ZAxisVector
60 Иначе
62   Вызывает MeshInfo->NormalOverlay->GetElement(NormTriangle[VertIdx], Normalf)
64 Записывает в Normal[0] значение Normalf.X
65 Записывает в Normal[1] значение Normalf.Y
66 Записывает в Normal[2] значение Normalf.Z
```

<a id="sym-640348"></a>

## DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetTexCoord

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 69 · function

```
void DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkGetTexCoord(const SMikkTSpaceContext * Context,float UV[2],const int FaceIdx,const int VertIdx)
```

AST · строки 69–84

```
71 Объявляет — const FDynamicMeshInfo* MeshInfo = (const FDynamicMeshInfo*)(Context->m_pUserData);
72 Объявляет — FIndex3i UVTriangle = MeshInfo->UVOverlay->GetTriangle(FaceIdx);
73 Объявляет — FVector2f UVf;
74 Если (UVTriangle.A == IndexConstants::InvalidID)
76   Записывает в UV[0] значение UV[1] = 0.f
78 Иначе
80   Вызывает MeshInfo->UVOverlay->GetElement(UVTriangle[VertIdx], UVf)
81   Записывает в UV[0] значение UVf.X
82   Записывает в UV[1] значение UVf.Y
```

<a id="sym-640349"></a>

## DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkSetTSpaceBasic

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 86 · function

```
void DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkSetTSpaceBasic(const SMikkTSpaceContext * Context,const float Tangent[3],const float BitangentSign,const int FaceIdx,const int VertIdx)
```

AST · строки 86–95

```
88 Объявляет — FDynamicMeshInfo* MeshInfo = (FDynamicMeshInfo*)(Context->m_pUserData);
89 Объявляет — FVector3d Tangentd(Tangent[0], Tangent[1], Tangent[2]);
90 Объявляет — FIndex3i NormTriangle = MeshInfo->NormalOverlay->GetTriangle(FaceIdx);
91 Объявляет — FVector3d Normald = (NormTriangle.A != IndexConstants::InvalidID) ? (FVector3d)MeshInfo->NormalOverlay->GetElement(NormTriangle[VertIdx]) : FVector3d::ZAxisVector;
92 Объявляет — FVector3d Bitangentd = VectorUtil::Bitangent(Normald, Tangentd, -(double)BitangentSign);
94 Вызывает MeshInfo->TangentsOut->SetPerTriangleTangent(FaceIdx, VertIdx, Tangentd, Bitangentd)
```

<a id="sym-640350"></a>

## DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkSetTSpace

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 98 · function

```
void DynamicMeshMikkTWrapper::DynamicMeshMikkTInterface::MikkSetTSpace(const SMikkTSpaceContext * Context,const float Tangent[3],const float BiTangent[3],const float MagS,const float MagT,const tbool bIsOrientationPreserving,const int FaceIdx,const int VertIdx)
```

AST · строки 98–106

```
102 Объявляет — FDynamicMeshInfo* MeshInfo = (FDynamicMeshInfo*)(Context->m_pUserData);
103 Объявляет — FVector3d Tangentd(Tangent[0], Tangent[1], Tangent[2]);
104 Объявляет — FVector3d Bitangentd(BiTangent[0], BiTangent[1], BiTangent[2]);
105 Вызывает MeshInfo->TangentsOut->SetPerTriangleTangent(FaceIdx, VertIdx, Tangentd, Bitangentd)
```

<a id="sym-640351"></a>

## DynamicMeshMikkTWrapper::IsSupported

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 110 · function

```
bool DynamicMeshMikkTWrapper::IsSupported()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_MIKKTSPACE
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–113

```
112 Возвращает true
```

<a id="sym-640352"></a>

## DynamicMeshMikkTWrapper::ComputeTangents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 114 · function

```
bool DynamicMeshMikkTWrapper::ComputeTangents(FMeshTangentsd & MeshTangents,int32 TargetUVLayer)
```

AST · строки 114–153

```
116 Если (!MeshTangents.GetMesh())
118   Возвращает false
121 Объявляет — const FDynamicMesh3& SourceMesh = *MeshTangents.GetMesh();
122 Если (!SourceMesh.HasAttributes() || SourceMesh.Attributes()->NumNormalLayers() == 0 || TargetUVLayer < 0 || TargetUVLayer >= SourceMesh.Attributes()->NumUVLayers())
124   Возвращает false
127 Вызывает MeshTangents.InitializeTriVertexTangents(true)
129 Объявляет — DynamicMeshMikkTInterface::FDynamicMeshInfo MeshInfo;
130 Записывает в MeshInfo.Mesh значение &SourceMesh
131 Записывает в MeshInfo.NormalOverlay значение SourceMesh.Attributes()->PrimaryNormals()
132 Записывает в MeshInfo.UVOverlay значение SourceMesh.Attributes()->GetUVLayer(TargetUVLayer)
133 Записывает в MeshInfo.TangentsOut значение &MeshTangents
135 Объявляет — SMikkTSpaceInterface MikkTInterface;
136 Записывает в MikkTInterface.m_getNormal значение DynamicMeshMikkTInterface::MikkGetNormal
137 Записывает в MikkTInterface.m_getNumFaces значение DynamicMeshMikkTInterface::MikkGetNumFaces
138 Записывает в MikkTInterface.m_getNumVerticesOfFace значение DynamicMeshMikkTInterface::MikkGetNumVertsOfFace
139 Записывает в MikkTInterface.m_getPosition значение DynamicMeshMikkTInterface::MikkGetPosition
140 Записывает в MikkTInterface.m_getTexCoord значение DynamicMeshMikkTInterface::MikkGetTexCoord
141 Записывает в MikkTInterface.m_setTSpaceBasic значение DynamicMeshMikkTInterface::MikkSetTSpaceBasic
142 Записывает в MikkTInterface.m_setTSpace значение nullptr
144 Объявляет — SMikkTSpaceContext MikkTContext;
145 Записывает в MikkTContext.m_pInterface значение &MikkTInterface
146 Записывает в MikkTContext.m_pUserData значение (void*)(&MeshInfo)
147 Записывает в MikkTContext.m_bIgnoreDegenerates значение false
150 Вызывает genTangSpaceDefault(&MikkTContext)
152 Возвращает true
```

<a id="sym-640353"></a>

## DynamicMeshMikkTWrapper::IsSupported

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 159 · function

```
bool DynamicMeshMikkTWrapper::IsSupported()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_MIKKTSPACE → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–162

```
161 Возвращает false
```

<a id="sym-640354"></a>

## DynamicMeshMikkTWrapper::ComputeTangents

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/DynamicMeshMikkTWrapper.cpp, строка 163 · function

```
bool DynamicMeshMikkTWrapper::ComputeTangents(UE::Geometry::FMeshTangentsd & ComputedTangents,int32 UVLayer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–166

```
165 Возвращает false
```

<a id="sym-640355"></a>

## UE::Geometry::FTetWild::__anonc0f4fbd50111::ConvertParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/FTetWildWrapper.cpp, строка 41 · function

```
floatTetWild::Parameters UE::Geometry::FTetWild::__anonc0f4fbd50111::ConvertParameters(const FTetMeshParameters & InParams)
```

AST · строки 41–96

```
43 Объявляет — floatTetWild::Parameters Params;
44 Записывает в Params.apply_sizing_field значение InParams.bApplySizing
45 Если (Params.apply_sizing_field)
47   Вызывает Params.V_sizing_field.resize(InParams.SizingFieldVertices.Num() * 3, 1)
48   Вызывает Params.T_sizing_field.resize(InParams.SizingFieldTets.Num() * 4, 1)
49   Вызывает Params.values_sizing_field.resize(InParams.SizingFieldValues.Num(), 1)
50   Цикл — for (int32 Idx = 0; Idx < InParams.SizingFieldVertices.Num(); ++Idx)
52     Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
54       Записывает в Params.V_sizing_field(Idx * 3 + SubIdx) значение InParams.SizingFieldVertices[Idx][SubIdx]
57   Цикл — for (int32 Idx = 0; Idx < InParams.SizingFieldTets.Num(); ++Idx)
59     Цикл — for (int32 SubIdx = 0; SubIdx < 4; ++SubIdx)
61       Записывает в Params.T_sizing_field(Idx * 4 + SubIdx) значение InParams.SizingFieldTets[Idx][SubIdx]
64   Цикл — for (int32 Idx = 0; Idx < InParams.SizingFieldValues.Num(); ++Idx)
66     Записывает в Params.values_sizing_field[Idx] значение InParams.SizingFieldValues[Idx]
69 Записывает в Params.ideal_edge_length_rel значение InParams.IdealEdgeLengthRel
70 Записывает в Params.eps_rel значение InParams.EpsRel
71 Записывает в Params.max_its значение InParams.MaxIts
72 Записывает в Params.stop_energy значение InParams.StopEnergy
73 Записывает в Params.coarsen значение InParams.bCoarsen
74 Записывает в Params.manifold_surface значение InParams.bExtractManifoldBoundarySurface
75 Выбор ветви — switch (InParams.OutsideFilterMethod)
77   Ветка EFilterOutsideMethod::None
78     Записывает в Params.disable_filtering значение true
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EFilterOutsideMethod::FloodFill
81     Записывает в Params.use_floodfill значение true
82     Выходит из ближайшего цикла или switch — break;
83   Ветка EFilterOutsideMethod::TrackedSurface
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EFilterOutsideMethod::InputSurface
87     Записывает в Params.use_input_for_wn значение true
88     Выходит из ближайшего цикла или switch — break;
89   Ветка EFilterOutsideMethod::SmoothOpenBoundary
90     Записывает в Params.smooth_open_boundary значение true
91     Выходит из ближайшего цикла или switch — break;
92   Ветка default
93     Вызывает ensure(false)
95 Возвращает Params
```

<a id="sym-640356"></a>

## UE::Geometry::FTetWild::__anonc0f4fbd50111::ConvertIndexMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/FTetWildWrapper.cpp, строка 98 · function

```
void UE::Geometry::FTetWild::__anonc0f4fbd50111::ConvertIndexMesh(const TArray<FVector> & InVertices,const TArray<FIntVector3> & InFaces,std::vector<floatTetWild::Vector3> & OutVertices,std::vector<floatTetWild::Vector3i> & OutTris)
```

AST · строки 98–111

```
101 Вызывает OutVertices.reserve(InVertices.Num())
102 Вызывает OutTris.reserve(InFaces.Num())
103 Перебор — for (const FVector& V : InVertices)
105   Вызывает OutVertices.emplace_back(V[0], V[1], V[2])
107 Перебор — for (const FIntVector3& F : InFaces)
109   Вызывает OutTris.emplace_back(F[0], F[1], F[2])
```

<a id="sym-640357"></a>

## UE::Geometry::FTetWild::ComputeTetMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/FTetWildWrapper.cpp, строка 114 · function

```
bool UE::Geometry::FTetWild::ComputeTetMesh(const FTetMeshParameters & InParams,const TArray<FVector> & InVertices,const TArray<FIntVector3> & InFaces,TArray<FVector> & OutVertices,TArray<FIntVector4> & OutTets,FProgressCancel * Progress)
```

AST · строки 114–128

```
122 Объявляет — floatTetWild::Parameters Params = ConvertParameters(InParams);
123 Объявляет — std::vector<floatTetWild::Vector3> Vertices;
124 Объявляет — std::vector<floatTetWild::Vector3i> Faces;
125 Объявляет — std::vector<int> Tags;
126 Вызывает ConvertIndexMesh(InVertices, InFaces, Vertices, Faces)
127 Возвращает floatTetWild::tetrahedralization(Vertices, Faces, Tags, Params, InParams.bInvertOutputTets, OutVertices, OutTets, nullptr, nullptr, -1, InParams.bSkipSimplification, Progress)
```

<a id="sym-640358"></a>

## TFitCapsule3::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/FitCapsule3.cpp, строка 11 · function

```
bool TFitCapsule3::Solve(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc)
```

AST · строки 11–40

```
13 Операция — using ComputeType = double;
15 Объявляет — TArray<gte::Vector3<ComputeType>> PointList;
16 Вызывает PointList.SetNum(NumPoints)
17 Цикл — for (int32 k = 0; k < NumPoints; ++k)
19   Объявляет — TVector<RealType> Point = GetPointFunc(k);
20   Записывает в PointList[k] значение { {(ComputeType)Point.X, (ComputeType)Point.Y, (ComputeType)Point.Z} }
23 Объявляет — gte::Capsule3<ComputeType> FitCapsule;
24 Записывает в bResultValid значение GetContainer(NumPoints, &PointList[0], FitCapsule)
25 Если (bResultValid)
27   Объявляет — gte::Vector3<ComputeType> Center, Direction;
28   Объявляет — ComputeType Extent;
29   Вызывает FitCapsule.segment.GetCenteredForm(Center, Direction, Extent)
31   Записывает в Capsule.Segment значение TSegment3<RealType>( TVector<RealType>((RealType)Center[0], (RealType)Center[1], (RealType)Center[2]), TVector<RealType>((RealType)Direction[0], (RealType)Direction[1], (RealType)Direction[2]), (RealType)Extent)
36   Записывает в Capsule.Radius значение (RealType)FitCapsule.radius
39 Возвращает bResultValid
```

<a id="sym-640359"></a>

## FGeometryAlgorithmsModule::StartupModule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GeometryAlgorithmsModule.cpp, строка 7 · function

```
void FGeometryAlgorithmsModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-640360"></a>

## FGeometryAlgorithmsModule::ShutdownModule

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GeometryAlgorithmsModule.cpp, строка 12 · function

```
void FGeometryAlgorithmsModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-640361"></a>

## UE::Geometry::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GteUtil.h, строка 22 · function

```
gte::Vector2<Real> UE::Geometry::Convert(const UE::Math::TVector2<Real> & Vec)
```

AST · строки 22–25

```
24 Возвращает gte::Vector2<Real>({ Vec.X, Vec.Y})
```

<a id="sym-640362"></a>

## UE::Geometry::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GteUtil.h, строка 28 · function

```
UE::Math::TVector2<Real> UE::Geometry::Convert(const gte::Vector2<Real> & Vec)
```

AST · строки 28–31

```
30 Возвращает UE::Math::TVector2<Real>(Vec[0], Vec[1])
```

<a id="sym-640363"></a>

## UE::Geometry::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GteUtil.h, строка 34 · function

```
gte::Vector3<Real> UE::Geometry::Convert(const UE::Math::TVector<Real> & Vec)
```

AST · строки 34–37

```
36 Возвращает gte::Vector3<Real>({ Vec.X, Vec.Y, Vec.Z })
```

<a id="sym-640364"></a>

## UE::Geometry::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GteUtil.h, строка 40 · function

```
UE::Math::TVector<Real> UE::Geometry::Convert(const gte::Vector3<Real> & Vec)
```

AST · строки 40–43

```
42 Возвращает UE::Math::TVector<Real>(Vec[0], Vec[1], Vec[2])
```

<a id="sym-640365"></a>

## UE::Geometry::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GteUtil.h, строка 46 · function

```
gte::Line3<Real> UE::Geometry::Convert(const TLine3<Real> & Line)
```

AST · строки 46–49

```
48 Возвращает gte::Line3<Real>(Convert(Line.Origin), Convert(Line.Direction))
```

<a id="sym-640366"></a>

## UE::Geometry::Convert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/GteUtil.h, строка 52 · function

```
gte::Circle3<Real> UE::Geometry::Convert(const TCircle3<Real> & Circle)
```

AST · строки 52–56

```
54 Возвращает gte::Circle3<Real>( Convert(Circle.Frame.Origin), Convert(Circle.GetNormal()), Circle.Radius)
```

<a id="sym-640367"></a>

## UE::Geometry::DoesCylinderIntersectBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Intersection/IntrCylinderBox3.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END bool UE::Geometry::DoesCylinderIntersectBox(const UE::Geometry::TAxisAlignedBox3<RealType> & Box,const UE::Geometry::TVector<RealType> & CylinderCenter,const UE::Geometry::TVector<RealType> & CylinderDirection,RealType CylinderRadius,RealType CylinderHeight)
```

Границы Ctags · строки 14–34

```
21 Объявляет — using namespace UE::Geometry;
23 Если (Box.IsEmpty())
25   Возвращает false
28 Операция — typedef gte::TIQuery<RealType, gte::AlignedBox3<RealType>, gte::Cylinder3<RealType>> QueryType;
29 Объявляет — QueryType Query;
30 Объявляет — struct QueryType::Result Output = Query( gte::AlignedBox3<RealType>(Convert(Box.Min), Convert(Box.Max)), gte::Cylinder3(gte::Line3<RealType>(Convert(CylinderCenter), Convert(CylinderDirection)), CylinderRadius, CylinderHeight));
33 Возвращает Output.intersect
```

<a id="sym-640368"></a>

## UE::Geometry::TMinVolumeBox3Internal::SetSolution

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 32 · function

```
void UE::Geometry::TMinVolumeBox3Internal::SetSolution(TOrientedBox3<RealType> ResultIn)
```

AST · строки 32–36

```
34 Записывает в Result значение ResultIn
35 Записывает в bSolutionOK значение true
```

<a id="sym-640369"></a>

## UE::Geometry::TMinVolumeBox3Internal::ComputeResult

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 38 · function

```
bool UE::Geometry::TMinVolumeBox3Internal::ComputeResult(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,FProgressCancel * Progress)
```

AST · строки 38–67

```
40 Если (bMostAccurateFit)
42   Записывает в Result значение FitOrientedBox3Points<RealType>(NumPoints, GetPointFunc, [](int32)->bool {return true;}, FitCriteria, SameNormalTolerance, Progress)
43   Если (Progress && Progress->Cancelled())
45     Возвращает false
48 Иначе
50   Объявляет — TOrientedBox3<RealType> InitialBox = ComputeOrientedBBox<RealType>(DiTODirections, NumPoints, GetPointFunc);
51   Записывает в Result значение OptimizeOrientedBox3Points<RealType>(InitialBox, OptimizeIterations, NumPoints, GetPointFunc, [](int32)->bool {return true;}, FitCriteria, Progress)
52   Если (Progress && Progress->Cancelled())
54     Возвращает false
59 Если (!FMathd::IsFinite(Result.Extents.SquaredLength()))
61   Записывает в bSolutionOK значение false
62   Возвращает false
65 Записывает в bSolutionOK значение true
66 Возвращает true
```

<a id="sym-640370"></a>

## UE::Geometry::TMinVolumeBox3Internal::ComputeResult::__anon748daa690102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 42 · function

```
bool UE::Geometry::TMinVolumeBox3Internal::ComputeResult::__anon748daa690102(int32)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает true
```

<a id="sym-640371"></a>

## UE::Geometry::TMinVolumeBox3Internal::ComputeResult::__anon748daa690202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 51 · function

```
bool UE::Geometry::TMinVolumeBox3Internal::ComputeResult::__anon748daa690202(int32)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает true
```

<a id="sym-640372"></a>

## TMinVolumeBox3::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 75 · function

```
bool TMinVolumeBox3::Solve(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,bool bMostAccurateFit,FProgressCancel * Progress)
```

AST · строки 75–81

```
77 Вызывает Initialize(bMostAccurateFit)
78 Вызывает check(Internal)
80 Возвращает Internal->ComputeResult(NumPoints, GetPointFunc, Progress)
```

<a id="sym-640373"></a>

## TMinVolumeBox3::SolveSubsample

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 85 · function

```
bool TMinVolumeBox3::SolveSubsample(int32 NumPoints,int32 MaxPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,bool bMostAccurateFit,FProgressCancel * Progress)
```

AST · строки 85–107

```
87 Если (NumPoints <= MaxPoints)
89   Возвращает Solve(NumPoints, GetPointFunc, bMostAccurateFit, Progress)
92 Вызывает Initialize(bMostAccurateFit)
93 Вызывает check(Internal)
95 Объявляет — int32 k = 0;
96 Объявляет — FModuloIteration Iter(NumPoints);
97 Объявляет — int32 Index;
98 Объявляет — TArray<TVector<RealType>> ReducedPoints;
99 Вызывает ReducedPoints.Reserve(NumPoints)
100 Цикл с условием — while (Iter.GetNextIndex(Index) && k < MaxPoints)
102   Объявляет — TVector<RealType> Point = GetPointFunc(Index);
103   Вызывает ReducedPoints.Add(Point)
106 Возвращает Internal->ComputeResult(ReducedPoints.Num(), [&ReducedPoints](int32 PtIdx) {return ReducedPoints[PtIdx];}, Progress)
```

<a id="sym-640374"></a>

## TMinVolumeBox3::SolveSubsample::__anon748daa690302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 106 · function

```
TMinVolumeBox3::SolveSubsample::__anon748daa690302(int32 PtIdx)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [&ReducedPoints]
106 Возвращает ReducedPoints[PtIdx]
```

<a id="sym-640375"></a>

## TMinVolumeBox3::IsSolutionAvailable

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 110 · function

```
bool TMinVolumeBox3::IsSolutionAvailable() const
```

AST · строки 110–113

```
112 Возвращает Internal && Internal->bSolutionOK
```

<a id="sym-640376"></a>

## TMinVolumeBox3::GetResult

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 116 · function

```
void TMinVolumeBox3::GetResult(TOrientedBox3<RealType> & BoxOut)
```

AST · строки 116–120

```
118 Вызывает ensure(IsSolutionAvailable())
119 Записывает в BoxOut значение Internal->Result
```

<a id="sym-640377"></a>

## TMinVolumeBox3::Initialize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeBox3.cpp, строка 124 · function

```
void TMinVolumeBox3::Initialize(bool bMostAccurateFit)
```

AST · строки 124–128

```
126 Записывает в Internal значение MakePimpl<TMinVolumeBox3Internal<RealType>>()
127 Записывает в Internal->bMostAccurateFit значение bMostAccurateFit
```

<a id="sym-640378"></a>

## UE::Geometry::TMinVolumeSphere3Internal::SetPoint

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeSphere3.cpp, строка 32 · function

```
void UE::Geometry::TMinVolumeSphere3Internal::SetPoint(int32 Index,const TVector<RealType> & Point)
```

AST · строки 32–35

```
34 Записывает в DoubleInput[Index] значение DVector3{ {(double)Point.X, (double)Point.Y, (double)Point.Z} }
```

<a id="sym-640379"></a>

## UE::Geometry::TMinVolumeSphere3Internal::ComputeResult

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeSphere3.cpp, строка 40 · function

```
bool UE::Geometry::TMinVolumeSphere3Internal::ComputeResult()
```

AST · строки 40–59

```
42 Объявляет — gte::Sphere3<double> MinimalSphere;
44 Если (bUseExact)
46   Записывает в bIsMinimalSphere значение PreciseCompute(DoubleInput.Num(), &DoubleInput[0], MinimalSphere)
47   Записывает в bSolutionOK значение true
49 Иначе
51   Записывает в bIsMinimalSphere значение DoubleCompute(DoubleInput.Num(), &DoubleInput[0], MinimalSphere)
52   Записывает в bSolutionOK значение true
55 Записывает в Center значение TVector<RealType>((RealType)MinimalSphere.center[0], (RealType)MinimalSphere.center[1], (RealType)MinimalSphere.center[2])
56 Записывает в Radius значение (RealType)MinimalSphere.radius
58 Возвращает true
```

<a id="sym-640380"></a>

## TMinVolumeSphere3::Solve

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeSphere3.cpp, строка 69 · function

```
bool TMinVolumeSphere3::Solve(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,bool bUseExactComputation)
```

AST · строки 69–81

```
71 Вызывает Initialize(NumPoints, bUseExactComputation)
72 Вызывает check(Internal)
74 Цикл — for (int32 k = 0; k < NumPoints; ++k)
76   Объявляет — TVector<RealType> Point = GetPointFunc(k);
77   Вызывает Internal->SetPoint(k, Point)
80 Возвращает Internal->ComputeResult()
```

<a id="sym-640381"></a>

## TMinVolumeSphere3::IsSolutionAvailable

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeSphere3.cpp, строка 84 · function

```
bool TMinVolumeSphere3::IsSolutionAvailable() const
```

AST · строки 84–87

```
86 Возвращает Internal && Internal->bSolutionOK
```

<a id="sym-640382"></a>

## TMinVolumeSphere3::GetResult

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeSphere3.cpp, строка 90 · function

```
void TMinVolumeSphere3::GetResult(TSphere3<RealType> & SphereOut)
```

AST · строки 90–95

```
92 Вызывает ensure(IsSolutionAvailable())
93 Записывает в SphereOut.Center значение Internal->Center
94 Записывает в SphereOut.Radius значение Internal->Radius
```

<a id="sym-640383"></a>

## TMinVolumeSphere3::Initialize

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/MinVolumeSphere3.cpp, строка 99 · function

```
void TMinVolumeSphere3::Initialize(int32 NumPoints,bool bUseExactComputation)
```

AST · строки 99–105

```
101 Записывает в Internal значение MakePimpl<TMinVolumeSphere3Internal<RealType>>()
103 Записывает в Internal->bUseExact значение bUseExactComputation
104 Вызывает Internal->DoubleInput.SetNum(NumPoints)
```

<a id="sym-640384"></a>

## UE::Private::PCAHelper::ComputePCA3Helper

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/PCA3.cpp, строка 47 · function

```
bool UE::Private::PCAHelper::ComputePCA3Helper(TConstArrayView<TVector<RealType>> Points,TVector<RealType> & OutMean,TStaticArray<TVector<RealType>,3> & OutEigenvectors,TVector<RealType> & OutEigenvalues,TVector<RealType> & OutScaleFactor,const FComputePCA3Options & Options)
```

AST · строки 47–114

```
52 Записывает в OutMean значение TVector<RealType>::Zero()
54 Если (Points.IsEmpty())
56   Возвращает false
59 Объявляет — TAxisAlignedBox3<RealType> Bounds;
61 Перебор — for (const TVector<RealType>& P : Points)
63   Обновляет OutMean операцией += с P
64   Вызывает Bounds.Contain(P)
66 Обновляет OutMean операцией /= с (RealType)Points.Num()
68 Объявляет — RealType Scale = (RealType)1.0;
69 Если (Options.bScaleDataToUnitCube)
72   Обновляет Scale операцией /= с FMath::Max(Bounds.MaxDim(), (RealType)UE_SMALL_NUMBER)
75 Записывает в OutScaleFactor значение TVector<RealType>(Scale)
77 Операция — using EigMatrix3 = Eigen::Matrix<RealType, 3, 3>;
78 Операция — using EigVec3 = Eigen::Vector<RealType, 3>;
80 Объявляет — Eigen::SelfAdjointEigenSolver<EigMatrix3> EigenSystem;
81 Объявляет — EigMatrix3 X = EigMatrix3::Zero();
82 Перебор — for (const TVector<RealType>& P : Points)
84   Объявляет — EigVec3 V((P.X - OutMean.X) * Scale, (P.Y - OutMean.Y) * Scale, (P.Z - OutMean.Z) * Scale);
85   Обновляет X операцией += с V.lazyProduct(V.transpose())
88 Вызывает EigenSystem.computeDirect(X)
90 Объявляет — const EigVec3& Eigenvalues = EigenSystem.eigenvalues();
94 Объявляет — FIndex3i Order = Options.bSortEigenvalues ? FIndex3i(2, 1, 0) : FIndex3i(0, 1, 2);
97 Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
99   Записывает в OutEigenvalues[SubIdx] значение Eigenvalues[Order[SubIdx]]
102 Объявляет — const EigMatrix3& Eigenvectors = EigenSystem.eigenvectors();
103 Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
105   Объявляет — int32 Col = Order[SubIdx];
106   Записывает в OutEigenvectors[SubIdx] значение TVector<RealType>( Eigenvectors.coeff(0, Col), Eigenvectors.coeff(1, Col), Eigenvectors.coeff(2, Col) )
113 Возвращает true
```

<a id="sym-640385"></a>

## UE::Geometry::TPCA3::Compute

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/PCA3.cpp, строка 120 · function

```
bool UE::Geometry::TPCA3::Compute(TConstArrayView<UE::Math::TVector<RealType>> Points,const FComputePCA3Options & Options)
```

AST · строки 120–123

```
122 Возвращает UE::Private::PCAHelper::ComputePCA3Helper<RealType>(Points, Mean, Eigenvectors, Eigenvalues, ScaleFactor, Options)
```

<a id="sym-640386"></a>

## UVMetricsLocals::Triangle2DArea

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 11 · function

```
double UVMetricsLocals::Triangle2DArea(FVector2f p1,FVector2f p2,FVector2f p3)
```

AST · строки 11–14

```
13 Возвращает FMath::Abs(((p2.X - p1.X) * (p3.Y - p1.Y) - (p3.X - p1.X) * (p2.Y - p1.Y)) / 2.0)
```

<a id="sym-640387"></a>

## UVMetricsLocals::Triangle3DArea

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 16 · function

```
double UVMetricsLocals::Triangle3DArea(FVector3d q1,FVector3d q2,FVector3d q3)
```

AST · строки 16–24

```
18 Объявляет — FVector3d Q1 = FVector3d(q2.X - q1.X, q2.Y - q1.Y, q2.Z - q1.Z);
19 Объявляет — FVector3d Q2 = FVector3d(q3.X - q1.X, q3.Y - q1.Y, q3.Z - q1.Z);
21 Объявляет — FVector3d U = Q1.Cross(Q2);
23 Возвращает U.Length() / 2.0
```

<a id="sym-640388"></a>

## UVMetricsLocals::Triangle2DPerimeter

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 26 · function

```
double UVMetricsLocals::Triangle2DPerimeter(FVector2f p1,FVector2f p2,FVector2f p3)
```

AST · строки 26–33

```
28 Объявляет — FVector2f Edge1 = p2 - p1;
29 Объявляет — FVector2f Edge2 = p3 - p1;
30 Объявляет — FVector2f Edge3 = p3 - p2;
31 Возвращает Edge1.Length() + Edge2.Length() + Edge3.Length()
```

<a id="sym-640389"></a>

## UVMetricsLocals::Triangle3DPerimeter

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 35 · function

```
double UVMetricsLocals::Triangle3DPerimeter(FVector3d q1,FVector3d q2,FVector3d q3)
```

AST · строки 35–41

```
37 Объявляет — FVector3d Edge1 = q2 - q1;
38 Объявляет — FVector3d Edge2 = q3 - q1;
39 Объявляет — FVector3d Edge3 = q3 - q2;
40 Возвращает Edge1.Length() + Edge2.Length() + Edge3.Length()
```

<a id="sym-640390"></a>

## UVMetricsLocals::GetTriangleSingularValues

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 43 · function

```
FVector2f UVMetricsLocals::GetTriangleSingularValues(FVector3d V1,FVector3d V2,FVector3d V3,FVector2f UV1,FVector2f UV2,FVector2f UV3)
```

AST · строки 43–64

```
45 Объявляет — FVector2f SingularValues;
46 Объявляет — FVector3d Ss, St;
47 Объявляет — double A;
49 Записывает в A значение Triangle2DArea(UV1, UV2, UV3)
50 Записывает в Ss значение (V1 * (UV2.Y - UV3.Y) + V2 * (UV3.Y - UV1.Y) + V3 * (UV1.Y - UV2.Y)) / A
51 Записывает в St значение (V1 * (UV3.X - UV2.X) + V2 * (UV1.X - UV3.X) + V3 * (UV2.X - UV1.X)) / A
53 Объявляет — double a, b, c;
54 Записывает в a значение Ss.Dot(Ss)
55 Записывает в b значение Ss.Dot(St)
56 Записывает в c значение St.Dot(St)
58 Объявляет — double Discriminant = FMath::Sqrt(FMath::Square(a - c) + 4 * FMath::Square(b));
60 Записывает в SingularValues.X значение (float)(FMath::Sqrt(0.5 * ((a + c) + Discriminant)))
61 Записывает в SingularValues.Y значение (float)(FMath::Sqrt(0.5 * ((a + c) - Discriminant)))
63 Возвращает SingularValues
```

<a id="sym-640391"></a>

## FUVMetrics::ReedBeta

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 68 · function

```
double FUVMetrics::ReedBeta(const FDynamicMesh3 & Mesh,int32 UVChannel,int32 Tid)
```

AST · строки 68–88

```
73 Объявляет — FVector3d V1, V2, V3;
74 Объявляет — FVector2f UV1, UV2, UV3;
75 Вызывает Mesh.GetTriVertices(Tid, V1, V2, V3)
76 Вызывает Mesh.Attributes()->GetUVLayer(UVChannel)->GetTriElements(Tid, UV1, UV2, UV3)
78 Объявляет — FVector2f SingularValues = UVMetricsLocals::GetTriangleSingularValues(V1, V2, V3, UV1, UV2, UV3);
79 Если (TMathUtil<double>::Abs(SingularValues.X) < TMathUtil<double>::Epsilon)
81   Возвращает 0
83 Иначе
85   Объявляет — double Eccentricity = FMath::Sqrt(1 - FMath::Square(SingularValues.Y / SingularValues.X));
86   Возвращает Eccentricity
```

<a id="sym-640392"></a>

## FUVMetrics::Sander

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 90 · function

```
double FUVMetrics::Sander(const FDynamicMesh3 & Mesh,int32 UVChannel,int32 Tid,bool bUseL2)
```

AST · строки 90–136

```
97 Объявляет — FVector3d q1, q2, q3;
98 Объявляет — FVector2f p1, p2, p3;
99 Вызывает Mesh.GetTriVertices(Tid, q1, q2, q3)
100 Вызывает Mesh.Attributes()->GetUVLayer(UVChannel)->GetTriElements(Tid, p1, p2, p3)
102 Объявляет — double GammaMax, GammaMin, L2_Norm, L_Inf;
103 Объявляет — double L2_Norm_Normalized, L_Inf_Normalized;
105 Объявляет — FVector3d Ss, St;
106 Объявляет — double A, Aq;
107 Записывает в A значение UVMetricsLocals::Triangle2DArea(p1, p2, p3)
108 Записывает в Aq значение UVMetricsLocals::Triangle3DArea(q1, q2, q3)
109 Записывает в Ss значение (q1 * (p2.Y - p3.Y) + q2 * (p3.Y - p1.Y) + q3 * (p1.Y - p2.Y)) / (2 * A)
110 Записывает в St значение (q1 * (p3.X - p2.X) + q2 * (p1.X - p3.X) + q3 * (p2.X - p1.X)) / (2 * A)
112 Объявляет — double a, b, c;
113 Записывает в a значение Ss.Dot(Ss)
114 Записывает в b значение Ss.Dot(St)
115 Записывает в c значение St.Dot(St)
117 Объявляет — double D = FMath::Sqrt(FMath::Square(a - c) + 4 * FMath::Square(b));
119 Записывает в GammaMax значение FMath::Sqrt(0.5 * ((a + c) + D))
120 Записывает в GammaMin значение FMath::Sqrt(0.5 * ((a + c) - D))
122 Записывает в L2_Norm значение FMath::Sqrt(0.5 * (a + c))
123 Записывает в L_Inf значение GammaMax
125 Записывает в L2_Norm_Normalized значение L2_Norm / FMath::Sqrt(Aq / A)
126 Записывает в L_Inf_Normalized значение L_Inf / FMath::Sqrt(Aq / A)
128 Если (bUseL2)
130   Возвращает L2_Norm_Normalized
132 Иначе
134   Возвращает L_Inf_Normalized
```

<a id="sym-640393"></a>

## FUVMetrics::TexelDensity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Parameterization/UVMetrics.cpp, строка 138 · function

```
double FUVMetrics::TexelDensity(const FDynamicMesh3 & Mesh,int32 UVChannel,int32 Tid,int32 MapSize)
```

AST · строки 138–151

```
141 Объявляет — FVector3d q1, q2, q3;
142 Объявляет — FVector2f p1, p2, p3;
143 Вызывает Mesh.GetTriVertices(Tid, q1, q2, q3)
144 Вызывает Mesh.Attributes()->GetUVLayer(UVChannel)->GetTriElements(Tid, p1, p2, p3)
146 Объявляет — double UVArea = UVMetricsLocals::Triangle2DArea(p1, p2, p3);
147 Объявляет — double WorldSpaceArea = UVMetricsLocals::Triangle3DArea(q1, q2, q3);
148 Объявляет — double Density = FMath::Sqrt(UVArea / WorldSpaceArea) * MapSize;
150 Возвращает Density
```

<a id="sym-640394"></a>

## MeshMedialAxisSamplingLocals::FSQEM::FSQEM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 51 · function

```
MeshMedialAxisSamplingLocals::FSQEM::FSQEM()
```

AST · строки 51–51

```
51 Инициализирует — : A(FEigMat4::Zero()), B(FEigVec4::Zero()), C(0)
51 Пустое тело функции.
```

<a id="sym-640395"></a>

## MeshMedialAxisSamplingLocals::FSQEM::FSQEM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 52 · function

```
MeshMedialAxisSamplingLocals::FSQEM::FSQEM(const FVector3d & Centroid,const FVector3d & Normal,double Wt)
```

AST · строки 52–59

```
54 Объявляет — FEigVec4 N_1(Normal.X, Normal.Y, Normal.Z, 1.);
55 Записывает в A значение (Wt * N_1) * N_1.transpose()
56 Объявляет — double NdP = Normal.Dot(Centroid);
57 Записывает в B значение N_1 * (2. * NdP * Wt)
58 Записывает в C значение NdP * NdP * Wt
```

<a id="sym-640396"></a>

## MeshMedialAxisSamplingLocals::FSQEM::SphereToEig

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 60 · function

```
FEigVec4 MeshMedialAxisSamplingLocals::FSQEM::SphereToEig(const FSphere & Sphere)
```

Возвращает результат FEigVec4 с аргументами Sphere.Center.X, Sphere.Center.Y, Sphere.Center.Z, Sphere.W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FEigVec4(Sphere.Center.X, Sphere.Center.Y, Sphere.Center.Z, Sphere.W)
```

<a id="sym-640397"></a>

## MeshMedialAxisSamplingLocals::FSQEM::Eval

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 64 · function

```
double MeshMedialAxisSamplingLocals::FSQEM::Eval(const FSphere & Sphere) const
```

AST · строки 64–67

```
66 Возвращает Eval(SphereToEig(Sphere))
```

<a id="sym-640398"></a>

## MeshMedialAxisSamplingLocals::FSQEM::Eval

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 68 · function

```
double MeshMedialAxisSamplingLocals::FSQEM::Eval(const FEigVec4 & EigSphere) const
```

AST · строки 68–74

```
71 Объявляет — double Aterm = EigSphere.dot(A * EigSphere);
72 Объявляет — double Bterm = EigSphere.dot(B);
73 Возвращает Aterm - Bterm + C
```

<a id="sym-640399"></a>

## MeshMedialAxisSamplingLocals::FSQEM::Add

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 75 · function

```
void MeshMedialAxisSamplingLocals::FSQEM::Add(const FSQEM & Other)
```

AST · строки 75–80

```
77 Обновляет A операцией += с Other.A
78 Обновляет B операцией += с Other.B
79 Обновляет C операцией += с Other.C
```

<a id="sym-640400"></a>

## MeshMedialAxisSamplingLocals::FSQEM::Add

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 81 · function

```
void MeshMedialAxisSamplingLocals::FSQEM::Add(const FSQEM & Other,double Wt)
```

AST · строки 81–86

```
83 Обновляет A операцией += с Other.A * Wt
84 Обновляет B операцией += с Other.B * Wt
85 Обновляет C операцией += с Other.C * Wt
```

<a id="sym-640401"></a>

## MeshMedialAxisSamplingLocals::FSQEM::AddRegularizationToSphere

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 88 · function

```
void MeshMedialAxisSamplingLocals::FSQEM::AddRegularizationToSphere(const FSphere & Sphere,double Wt)
```

AST · строки 88–92

```
90 Обновляет A операцией += с FEigMat4::Identity() * Wt
91 Обновляет B операцией += с SphereToEig(Sphere) * (2. * Wt)
```

<a id="sym-640402"></a>

## MeshMedialAxisSamplingLocals::FSQEM::AddCenterNormalQEM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 94 · function

```
void MeshMedialAxisSamplingLocals::FSQEM::AddCenterNormalQEM(const FVector3d & Point,const FVector3d & Normal,double Wt)
```

AST · строки 94–101

```
96 Объявляет — FEigVec4 N_0(Normal.X, Normal.Y, Normal.Z, 0.);
97 Обновляет A операцией += с (Wt * N_0) * N_0.transpose()
98 Объявляет — double NdP = Normal.Dot(Point);
99 Обновляет B операцией += с N_0 * (2. * NdP * Wt)
100 Обновляет C операцией += с NdP * NdP * Wt
```

<a id="sym-640403"></a>

## MeshMedialAxisSamplingLocals::FSQEM::AddCenterLineQEM

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 103 · function

```
void MeshMedialAxisSamplingLocals::FSQEM::AddCenterLineQEM(const FVector3d & Point,const FVector3d & NormalizedLineDir,double Wt)
```

AST · строки 103–109

```
105 Объявляет — FVector3d N1, N2;
106 Вызывает UE::Geometry::VectorUtil::MakePerpVectors(NormalizedLineDir, N1, N2)
107 Вызывает AddCenterNormalQEM(Point, N1, Wt * .5)
108 Вызывает AddCenterNormalQEM(Point, N2, Wt * .5)
```

<a id="sym-640404"></a>

## MeshMedialAxisSamplingLocals::FSQEM::SolveSphere

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 110 · function

```
bool MeshMedialAxisSamplingLocals::FSQEM::SolveSphere(FSphere & OutSphere,double MinRadius=FMathd::ZeroTolerance) const
```

AST · строки 110–125

```
112 Объявляет — Eigen::LDLT<FEigMat4> LDLT = A.ldlt();
113 Если (LDLT.info() != Eigen::Success)
115   Возвращает false
117 Объявляет — FEigVec4 EigSphere = LDLT.solve(.5 * B);
118 Если (!EigSphere.allFinite())
120   Возвращает false
122 Записывает в EigSphere[3] значение FMath::Max(MinRadius, EigSphere[3])
123 Записывает в OutSphere значение FSphere(FVector(EigSphere[0], EigSphere[1], EigSphere[2]), EigSphere[3])
124 Возвращает true
```

<a id="sym-640405"></a>

## MeshMedialAxisSamplingLocals::AsEdge

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 129 · function

```
UE::Geometry::FIndex2i MeshMedialAxisSamplingLocals::AsEdge(int32 A,int32 B)
```

AST · строки 129–133

```
131 Объявляет — UE::Geometry::FIndex2i Edge(A, B);
131 Вызывает Edge.Sort()
132 Возвращает Edge
```

<a id="sym-640406"></a>

## MeshMedialAxisSamplingLocals::AsTri

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 134 · function

```
UE::Geometry::FIndex3i MeshMedialAxisSamplingLocals::AsTri(int32 A,int32 B,int32 C)
```

AST · строки 134–138

```
136 Объявляет — UE::Geometry::FIndex3i Tri(A, B, C);
136 Вызывает Tri.Sort()
137 Возвращает Tri
```

<a id="sym-640407"></a>

## MeshMedialAxisSamplingLocals::LerpSphere

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 140 · function

```
FSphere MeshMedialAxisSamplingLocals::LerpSphere(const FSphere & A,const FSphere & B,double T)
```

AST · строки 140–146

```
142 Возвращает FSphere( FMath::Lerp(A.Center, B.Center, T), FMath::Lerp(A.W, B.W, T) )
```

<a id="sym-640408"></a>

## MeshMedialAxisSamplingLocals::FSplitEdgeInfo::FSplitEdgeInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 151 · function

```
MeshMedialAxisSamplingLocals::FSplitEdgeInfo::FSplitEdgeInfo(int32 InA,int32 InB)
```

AST · строки 151–151

```
151 Инициализирует — : A(InA), B(InB)
151 Пустое тело функции.
```

<a id="sym-640409"></a>

## MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 166 · function

```
void MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl(UE::Geometry::MedialAxis::FMedialSkeleton & Skeleton,TFunctionRef<void (const UE::Geometry::MedialAxis::FMedialSkeleton &,const TMap<UE::Geometry::FIndex2i,TArray<int32>> &,TArray<FEdgeSplitRequest> &)> CollectCandidates,int32 & OutStartNewClusters,TSet<int32> & OutClusterCanRemapVertices,TArray<FSplitEdgeInfo> * OutSplitEdges=nullptr)
```

AST · строки 166–294

```
173 Объявляет — using namespace UE::Geometry;
176 Объявляет — TMap<FIndex2i, TArray<int32>> EdgeToOppVerts;
177 Перебор — for (const FIndex3i& Tri : Skeleton.ClusterTriangles)
179   Цикл — for (int32 Idx = 0, Prev = 2, Next = 1; Idx < 3; Next = Prev, Prev = Idx++)
181     Вызывает EdgeToOppVerts.FindOrAdd(AsEdge(Tri[Next], Tri[Prev])).AddUnique(Tri[Idx])
187 Объявляет — auto ReplaceEdgeOppVert = [&EdgeToOppVerts](FIndex2i Edge, int32 OldV, int32 NewV) { if (TArray<int32>* OppVerts = EdgeToOppVerts.Find(Edge)) { int32 OldVIdx = OppVerts->Find(OldV); if (ensure(OldVIdx != INDEX_NONE)) { (*OppVerts)[OldVIdx] = NewV; } } };
200 Объявляет — auto AddEdge = [&Skeleton](int32 A, int32 B) { Skeleton.ClusterNeighbors[A].AddUnique(B); Skeleton.ClusterNeighbors[B].AddUnique(A); };
208 Объявляет — TSet<FIndex3i> TrianglesToRemove;
209 Объявляет — TArray<FIndex3i> TrianglesToAdd;
212 Объявляет — TArray<FEdgeSplitRequest> Candidates;
213 Вызывает CollectCandidates(Skeleton, EdgeToOppVerts, Candidates)
215 Записывает в OutStartNewClusters значение Skeleton.Spheres.Num()
218 Перебор — for (const FEdgeSplitRequest& Cand : Candidates)
220   Если (!ensure(!Cand.SplitTs.IsEmpty()))
222     Переходит к следующей итерации — continue;
224   Объявляет — const int32 A = Cand.Edge.A, B = Cand.Edge.B;
228   Объявляет — TArray<int32, TInlineAllocator<8>> ChainNodes;
229   Вызывает ChainNodes.Add(A)
230   Перебор — for (double T : Cand.SplitTs)
232     Объявляет — int32 I = Skeleton.Spheres.Add(LerpSphere(Skeleton.Spheres[A], Skeleton.Spheres[B], T));
233     Вызывает Skeleton.ClusterNeighbors.AddDefaulted()
234     Вызывает ChainNodes.Add(I)
236   Вызывает ChainNodes.Add(B)
239   Объявляет — TArray<int32> OppVerts;
240   Если (const TArray<int32>* OppVertsPtr = EdgeToOppVerts.Find(Cand.Edge))
242     Записывает в OppVerts значение *OppVertsPtr
246   Перебор — for (int32 Cx : OppVerts)
248     Вызывает TrianglesToRemove.Add(AsTri(A, B, Cx))
250     Цикл — for (int32 Seg = 0; Seg < ChainNodes.Num() - 1; ++Seg)
252       Вызывает TrianglesToAdd.Add(AsTri(ChainNodes[Seg], ChainNodes[Seg + 1], Cx))
255     Цикл — for (int32 Seg = 1; Seg < ChainNodes.Num() - 1; ++Seg)
257       Вызывает AddEdge(Cx, ChainNodes[Seg])
260     Вызывает ReplaceEdgeOppVert(AsEdge(A, Cx), B, ChainNodes[1])
261     Вызывает ReplaceEdgeOppVert(AsEdge(B, Cx), A, ChainNodes[ChainNodes.Num() - 2])
265   Вызывает Skeleton.ClusterNeighbors[A].Remove(B)
266   Вызывает Skeleton.ClusterNeighbors[B].Remove(A)
267   Цикл — for (int32 Seg = 0; Seg < ChainNodes.Num() - 1; ++Seg)
269     Вызывает AddEdge(ChainNodes[Seg], ChainNodes[Seg + 1])
272   Вызывает OutClusterCanRemapVertices.Add(A)
273   Вызывает OutClusterCanRemapVertices.Add(B)
274   Вызывает OutClusterCanRemapVertices.Append(OppVerts)
277   Если (OutSplitEdges)
279     Объявляет — FSplitEdgeInfo& Info = OutSplitEdges->Emplace_GetRef(A, B);
280     Цикл — for (int32 Seg = 1; Seg < ChainNodes.Num() - 1; ++Seg)
282       Вызывает Info.IntermediateNodes.Add(ChainNodes[Seg])
284     Вызывает Info.OppositeVerts.Append(OppVerts)
287   Вызывает EdgeToOppVerts.Remove(Cand.Edge)
291 Вызывает Skeleton.ClusterTriangles.SetNum(Algo::RemoveIf(Skeleton.ClusterTriangles, [&TrianglesToRemove](const FIndex3i& Tri) { return TrianglesToRemove.Contains(Tri); }), EAllowShrinking::No)
293 Вызывает Skeleton.ClusterTriangles.Append(TrianglesToAdd)
```

<a id="sym-640410"></a>

## MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl::__anone893616c0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 188 · function

```
MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl::__anone893616c0102(FIndex2i Edge, int32 OldV, int32 NewV)
```

Лямбда AST · строки 188–197

```
187 Захват лямбды — [&EdgeToOppVerts]
189 Если (TArray<int32>* OppVerts = EdgeToOppVerts.Find(Edge))
191   Объявляет — int32 OldVIdx = OppVerts->Find(OldV);
192   Если (ensure(OldVIdx != INDEX_NONE))
194     Записывает в (*OppVerts)[OldVIdx] значение NewV
```

<a id="sym-640411"></a>

## MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl::__anone893616c0202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 201 · function

```
MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl::__anone893616c0202(int32 A, int32 B)
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [&Skeleton]
202 Вызывает Skeleton.ClusterNeighbors[A].AddUnique(B)
203 Вызывает Skeleton.ClusterNeighbors[B].AddUnique(A)
```

<a id="sym-640412"></a>

## MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl::__anone893616c0302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 292 · function

```
MeshMedialAxisSamplingLocals::SplitSkeletonEdgesImpl::__anone893616c0302(const FIndex3i& Tri)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — [&TrianglesToRemove]
292 Возвращает TrianglesToRemove.Contains(Tri)
```

<a id="sym-640413"></a>

## MeshMedialAxisSamplingLocals::ReclusterVerticesAfterSplit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 298 · function

```
void MeshMedialAxisSamplingLocals::ReclusterVerticesAfterSplit(UE::Geometry::MedialAxis::FMedialSkeleton & Skeleton,const MeshType & Mesh,TConstArrayView<FSQEM> VtxSQEMs,TConstArrayView<float> VtxAreas,double PosErrorWt,int32 StartNewClusters,const TSet<int32> & ClusterCanRemapVertices)
```

AST · строки 298–344

```
307 Объявляет — const double UsePosErrorWt = FMath::Clamp(PosErrorWt, UE_DOUBLE_KINDA_SMALL_NUMBER, 1.0);
311 Объявляет — auto ClusterVertexError = [&Mesh, &VtxAreas, &VtxSQEMs, UsePosErrorWt](int32 VID, const FSphere& S) -> double { const double PosErr = (Mesh.GetVertex(VID) - S.Center).Length() - S.W; return UsePosErrorWt * VtxAreas[VID] * PosErr * PosErr + (1. - UsePosErrorWt) * VtxSQEMs[VID].Eval(S); };
317 Вызывает ParallelFor(Mesh.MaxVertexID(), [&Skeleton, &ClusterCanRemapVertices, &ClusterVertexError, StartNewClusters](int32 VID) { const int32 CurCluster = Skeleton.VIDtoClusterIndex[VID]; if (CurCluster == INDEX_NONE) { return; } if (ClusterCanRemapVertices.Contains(CurCluster)) { double BestClusterErr = ClusterVertexError(VID, Skeleton.Spheres[CurCluster]); int32 BestCluster = CurCluster; for (int32 NbrCluster : Skeleton.ClusterNeighbors[CurCluster]) { // Only consider remapping to new clusters (assume vertex was already mapped to the 'best' cluster of previously-existing ones) if (NbrCluster >= StartNewClusters) { double NbrClusterErr = ClusterVertexError(VID, Skeleton.Spheres[NbrCluster]); if (NbrClusterErr < BestClusterErr) { BestClusterErr = NbrClusterErr; BestCluster = NbrCluster; } } } Skeleton.VIDtoClusterIndex[VID] = BestCluster; } })
```

<a id="sym-640414"></a>

## MeshMedialAxisSamplingLocals::ReclusterVerticesAfterSplit::__anone893616c0402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 312 · function

```
double MeshMedialAxisSamplingLocals::ReclusterVerticesAfterSplit::__anone893616c0402(int32 VID, const FSphere& S)
```

Лямбда AST · строки 312–315

```
311 Захват лямбды — [&Mesh, &VtxAreas, &VtxSQEMs, UsePosErrorWt]
313 Объявляет — const double PosErr = (Mesh.GetVertex(VID) - S.Center).Length() - S.W;
314 Возвращает UsePosErrorWt * VtxAreas[VID] * PosErr * PosErr + (1. - UsePosErrorWt) * VtxSQEMs[VID].Eval(S)
```

<a id="sym-640415"></a>

## MeshMedialAxisSamplingLocals::ReclusterVerticesAfterSplit::__anone893616c0502

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 318 · function

```
MeshMedialAxisSamplingLocals::ReclusterVerticesAfterSplit::__anone893616c0502(int32 VID)
```

Лямбда AST · строки 318–343

```
317 Захват лямбды — [&Skeleton, &ClusterCanRemapVertices, &ClusterVertexError, StartNewClusters]
319 Объявляет — const int32 CurCluster = Skeleton.VIDtoClusterIndex[VID];
320 Если (CurCluster == INDEX_NONE)
322   Завершает вызов без значения
324 Если (ClusterCanRemapVertices.Contains(CurCluster))
326   Объявляет — double BestClusterErr = ClusterVertexError(VID, Skeleton.Spheres[CurCluster]);
327   Объявляет — int32 BestCluster = CurCluster;
328   Перебор — for (int32 NbrCluster : Skeleton.ClusterNeighbors[CurCluster])
331     Если (NbrCluster >= StartNewClusters)
333       Объявляет — double NbrClusterErr = ClusterVertexError(VID, Skeleton.Spheres[NbrCluster]);
334       Если (NbrClusterErr < BestClusterErr)
336         Записывает в BestClusterErr значение NbrClusterErr
337         Записывает в BestCluster значение NbrCluster
341   Записывает в Skeleton.VIDtoClusterIndex[VID] значение BestCluster
```

<a id="sym-640416"></a>

## MeshMedialAxisSamplingLocals::SplitThinSkeletonTriEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 348 · function

```
void MeshMedialAxisSamplingLocals::SplitThinSkeletonTriEdges(UE::Geometry::MedialAxis::FMedialSkeleton & Skeleton,TArray<FSplitEdgeInfo> & OutSplitEdges,const MeshType & Mesh,TConstArrayView<FSQEM> VtxSQEMs,TConstArrayView<float> VtxAreas,double AngleThresholdDeg,double PosErrorWt)
```

AST · строки 348–423

```
357 Объявляет — using namespace UE::Geometry;
359 Объявляет — const double UseCosAngleThreshold = FMath::Cos(FMath::Clamp(AngleThresholdDeg, 90. + FMathd::ZeroTolerance, 180. - FMathd::ZeroTolerance) * FMathd::DegToRad);
361 Объявляет — int32 StartNewClusters = 0;
362 Объявляет — TSet<int32> ClusterCanRemapVertices;
363 Вызывает SplitSkeletonEdgesImpl(Skeleton, [&UseCosAngleThreshold](const UE::Geometry::MedialAxis::FMedialSkeleton& InSkeleton, const TMap<FIndex2i, TArray<int32>>& EdgeToOppVerts, TArray<FEdgeSplitRequest>& OutRequests) { // Get candidate edges w/ attached skinny triangles to split struct FCandidateSplit { FIndex2i Edge; double CosAngle, ProjT; }; TArray<FCandidateSplit> RawCandidates; for (const auto& Entry : EdgeToOppVerts) { const FIndex2i& Edge = Entry.Key; const TArray<int32>& OppVerts = Entry.Value; const FVector3d& PA = InSkeleton.Spheres[Edge.A].Center; const FVector3d& PB = InSkeleton.Spheres[Edge.B].Center; const FVector3d AB = PB - PA; const double ABLenSq = AB.SquaredLength(); if (ABLenSq < FMathd::ZeroTolerance) { continue; } double MinCosAngle = UseCosAngleThreshold; int32 MinCosOppV = INDEX_NONE; for (int32 Cx : OppVerts) { const FVector3d& PC = InSkeleton.Spheres[Cx].Center; const double CosAngleAtCx = Normalized(PA - PC).Dot(Normalized(PB - PC)); if (CosAngleAtCx < MinCosAngle) { MinCosAngle = CosAngleAtCx; MinCosOppV = Cx; } } if (MinCosOppV != INDEX_NONE) { double ProjT = (InSkeleton.Spheres[MinCosOppV].Center - PA).Dot(AB) / ABLenSq; if (ProjT > FMathd::ZeroTolerance && ProjT < 1. - FMathd::ZeroTolerance) { RawCandidates.Add({ Edge, MinCosAngle, ProjT }); } } } // Process largest-angle (smallest cosine) triangles first, since split order can affect results RawCandidates.Sort([](const FCandidateSplit& A, const FCandidateSplit& B) { return A.CosAngle < B.CosAngle; }); OutRequests.Reserve(RawCandidates.Num()); for (const FCandidateSplit& Cand : RawCandidates) { FEdgeSplitRequest& Req = OutRequests.AddDefaulted_GetRef(); Req.Edge = Cand.Edge; Req.SplitTs.Add(Cand.ProjT); } }, StartNewClusters, ClusterCanRemapVertices, &OutSplitEdges)
422 Вызывает ReclusterVerticesAfterSplit(Skeleton, Mesh, VtxSQEMs, VtxAreas, PosErrorWt, StartNewClusters, ClusterCanRemapVertices)
```

<a id="sym-640417"></a>

## MeshMedialAxisSamplingLocals::SplitThinSkeletonTriEdges::__anone893616c0602

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 365 · function

```
MeshMedialAxisSamplingLocals::SplitThinSkeletonTriEdges::__anone893616c0602(const UE::Geometry::MedialAxis::FMedialSkeleton& InSkeleton, const TMap<FIndex2i, TArray<int32>>& EdgeToOppVerts, TArray<FEdgeSplitRequest>& OutRequests)
```

Лямбда AST · строки 365–417

```
364 Захват лямбды — [&UseCosAngleThreshold]
367 Операция — struct FCandidateSplit { FIndex2i Edge; double CosAngle, ProjT; }
372 Объявляет — TArray<FCandidateSplit> RawCandidates;
373 Перебор — for (const auto& Entry : EdgeToOppVerts)
375   Объявляет — const FIndex2i& Edge = Entry.Key;
376   Объявляет — const TArray<int32>& OppVerts = Entry.Value;
377   Объявляет — const FVector3d& PA = InSkeleton.Spheres[Edge.A].Center;
378   Объявляет — const FVector3d& PB = InSkeleton.Spheres[Edge.B].Center;
379   Объявляет — const FVector3d AB = PB - PA;
380   Объявляет — const double ABLenSq = AB.SquaredLength();
381   Если (ABLenSq < FMathd::ZeroTolerance)
383     Переходит к следующей итерации — continue;
385   Объявляет — double MinCosAngle = UseCosAngleThreshold;
386   Объявляет — int32 MinCosOppV = INDEX_NONE;
387   Перебор — for (int32 Cx : OppVerts)
389     Объявляет — const FVector3d& PC = InSkeleton.Spheres[Cx].Center;
390     Объявляет — const double CosAngleAtCx = Normalized(PA - PC).Dot(Normalized(PB - PC));
391     Если (CosAngleAtCx < MinCosAngle)
393       Записывает в MinCosAngle значение CosAngleAtCx
394       Записывает в MinCosOppV значение Cx
397   Если (MinCosOppV != INDEX_NONE)
399     Объявляет — double ProjT = (InSkeleton.Spheres[MinCosOppV].Center - PA).Dot(AB) / ABLenSq;
400     Если (ProjT > FMathd::ZeroTolerance && ProjT < 1. - FMathd::ZeroTolerance)
402       Вызывает RawCandidates.Add({ Edge, MinCosAngle, ProjT })
408 Вызывает RawCandidates.Sort([](const FCandidateSplit& A, const FCandidateSplit& B) { return A.CosAngle < B.CosAngle; })
410 Вызывает OutRequests.Reserve(RawCandidates.Num())
411 Перебор — for (const FCandidateSplit& Cand : RawCandidates)
413   Объявляет — FEdgeSplitRequest& Req = OutRequests.AddDefaulted_GetRef();
414   Записывает в Req.Edge значение Cand.Edge
415   Вызывает Req.SplitTs.Add(Cand.ProjT)
```

<a id="sym-640418"></a>

## MeshMedialAxisSamplingLocals::SplitThinSkeletonTriEdges::__anone893616c0602::__anone893616c0702

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 408 · function

```
MeshMedialAxisSamplingLocals::SplitThinSkeletonTriEdges::__anone893616c0602::__anone893616c0702(const FCandidateSplit& A, const FCandidateSplit& B)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — []
408 Возвращает A.CosAngle < B.CosAngle
```

<a id="sym-640419"></a>

## MeshMedialAxisSamplingLocals::CollectSubdivideCandidates

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 426 · function

```
void MeshMedialAxisSamplingLocals::CollectSubdivideCandidates(const UE::Geometry::MedialAxis::FMedialSkeleton & InSkeleton,const TMap<UE::Geometry::FIndex2i,TArray<int32>> & EdgeToOppVerts,TArray<FEdgeSplitRequest> & OutRequests,TFunctionRef<double (const FSphere &,const FSphere &)> GetTargetEdgeLength,bool bSubdivideOnSurfaces)
```

AST · строки 426–478

```
433 Объявляет — using namespace UE::Geometry;
435 Объявляет — const int32 NumClusters = InSkeleton.Spheres.Num();
436 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < NumClusters; ++ClusterIdx)
438   Перебор — for (int32 NbrIdx : InSkeleton.ClusterNeighbors[ClusterIdx])
440     Если (NbrIdx <= ClusterIdx)
442       Переходит к следующей итерации — continue;
444     Объявляет — FIndex2i Edge = AsEdge(ClusterIdx, NbrIdx);
446     Если (!bSubdivideOnSurfaces)
448       Объявляет — const TArray<int32>* OppVerts = EdgeToOppVerts.Find(Edge);
449       Если (OppVerts && OppVerts->Num() > 0)
451         Переходит к следующей итерации — continue;
455     Объявляет — const FSphere& SA = InSkeleton.Spheres[Edge.A];
456     Объявляет — const FSphere& SB = InSkeleton.Spheres[Edge.B];
457     Объявляет — const double EdgeLen = FVector3d::Dist(SA.Center, SB.Center);
458     Объявляет — const double TargetLen = GetTargetEdgeLength(SA, SB);
460     Если (TargetLen <= 0 || EdgeLen <= TargetLen)
462       Переходит к следующей итерации — continue;
465     Объявляет — const int32 N = FMath::CeilToInt32(EdgeLen / TargetLen);
466     Если (N > 1)
468       Объявляет — FEdgeSplitRequest& Req = OutRequests.AddDefaulted_GetRef();
469       Записывает в Req.Edge значение Edge
470       Вызывает Req.SplitTs.Reserve(N - 1)
471       Цикл — for (int32 Seg = 1; Seg < N; ++Seg)
473         Вызывает Req.SplitTs.Add((double)Seg / (double)N)
```

<a id="sym-640420"></a>

## MeshMedialAxisSamplingLocals::SubdivideSkeletonEdges

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 481 · function

```
bool MeshMedialAxisSamplingLocals::SubdivideSkeletonEdges(const UE::Geometry::MedialAxis::FSkeletonSubdivider & Subdivider,UE::Geometry::MedialAxis::FMedialSkeleton & Skeleton,int32 & OutStartNewClusters,TSet<int32> & OutClusterCanRemapVertices)
```

AST · строки 481–496

```
487 Вызывает SplitSkeletonEdgesImpl(Skeleton, [&Subdivider](const UE::Geometry::MedialAxis::FMedialSkeleton& InSkeleton, const TMap<UE::Geometry::FIndex2i, TArray<int32>>& EdgeToOppVerts, TArray<FEdgeSplitRequest>& OutRequests) { CollectSubdivideCandidates(InSkeleton, EdgeToOppVerts, OutRequests, Subdivider.GetTargetEdgeLength, Subdivider.bSubdivideOnSurfaces); }, OutStartNewClusters, OutClusterCanRemapVertices)
495 Возвращает OutStartNewClusters < Skeleton.Spheres.Num()
```

<a id="sym-640421"></a>

## MeshMedialAxisSamplingLocals::SubdivideSkeletonEdges::__anone893616c0802

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 489 · function

```
MeshMedialAxisSamplingLocals::SubdivideSkeletonEdges::__anone893616c0802(const UE::Geometry::MedialAxis::FMedialSkeleton& InSkeleton, const TMap<UE::Geometry::FIndex2i, TArray<int32>>& EdgeToOppVerts, TArray<FEdgeSplitRequest>& OutRequests)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [&Subdivider]
490 Вызывает CollectSubdivideCandidates(InSkeleton, EdgeToOppVerts, OutRequests, Subdivider.GetTargetEdgeLength, Subdivider.bSubdivideOnSurfaces)
```

<a id="sym-640422"></a>

## MeshMedialAxisSamplingLocals::AccumulateSkeletonDistanceQEMs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 500 · function

```
void MeshMedialAxisSamplingLocals::AccumulateSkeletonDistanceQEMs(const UE::Geometry::MedialAxis::FMedialSkeleton & Skeleton,TConstArrayView<double> ClusterAreas,int32 NumClusters,TFunctionRef<bool (const UE::Geometry::FIndex2i &)> EdgeHasTris,double SkeletonDistanceWt,TArrayView<FSQEM> ClusterSQEMs)
```

AST · строки 500–591

```
508 Объявляет — using namespace UE::Geometry;
511 Объявляет — TArray<double> NeighborFeatureAreaSums;
512 Вызывает NeighborFeatureAreaSums.SetNumZeroed(NumClusters)
514 Перебор — for (const FIndex3i& Tri : Skeleton.ClusterTriangles)
516   Цикл — for (int32 Idx = 0, Prev = 2, Next = 1; Idx < 3; Next = Prev, Prev = Idx++)
518     Обновляет NeighborFeatureAreaSums[Tri[Idx]] операцией += с ClusterAreas[Tri[Prev]] + ClusterAreas[Tri[Next]]
521 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < NumClusters; ++ClusterIdx)
523   Перебор — for (int32 NbrIdx : Skeleton.ClusterNeighbors[ClusterIdx])
525     Если (NbrIdx <= ClusterIdx)
527       Переходит к следующей итерации — continue;
529     Объявляет — FIndex2i Edge(ClusterIdx, NbrIdx);
530     Если (!EdgeHasTris(Edge))
532       Обновляет NeighborFeatureAreaSums[ClusterIdx] операцией += с ClusterAreas[NbrIdx]
533       Обновляет NeighborFeatureAreaSums[NbrIdx] операцией += с ClusterAreas[ClusterIdx]
539 Перебор — for (const FIndex3i& Tri : Skeleton.ClusterTriangles)
541   Объявляет — const FVector3d PA = Skeleton.Spheres[Tri.A].Center;
542   Объявляет — const FVector3d PB = Skeleton.Spheres[Tri.B].Center;
543   Объявляет — const FVector3d PC = Skeleton.Spheres[Tri.C].Center;
544   Объявляет — FVector3d Normal = VectorUtil::Normal(PA, PB, PC);
545   Объявляет — const FVector3d Centroid = (PA + PB + PC) / 3.0;
546   Цикл — for (int32 Idx = 0, Prev = 2, Next = 1; Idx < 3; Next = Prev, Prev = Idx++)
548     Объявляет — const int32 VID = Tri[Idx];
549     Если (NeighborFeatureAreaSums[VID] > 0.)
551       Объявляет — double OtherAreaSum = ClusterAreas[Tri[Prev]] + ClusterAreas[Tri[Next]];
552       Объявляет — const double W = (OtherAreaSum / NeighborFeatureAreaSums[VID]) * ClusterAreas[VID] * SkeletonDistanceWt;
553       Вызывает ClusterSQEMs[VID].AddCenterNormalQEM(Centroid, Normal, W)
558 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < NumClusters; ++ClusterIdx)
560   Перебор — for (int32 NbrIdx : Skeleton.ClusterNeighbors[ClusterIdx])
562     Если (NbrIdx <= ClusterIdx)
564       Переходит к следующей итерации — continue;
566     Объявляет — FIndex2i Edge(ClusterIdx, NbrIdx);
567     Если (EdgeHasTris(Edge))
569       Переходит к следующей итерации — continue;
571     Объявляет — const FVector3d PA = Skeleton.Spheres[ClusterIdx].Center;
572     Объявляет — const FVector3d PB = Skeleton.Spheres[NbrIdx].Center;
573     Объявляет — FVector3d EdgeDir = PB - PA;
574     Объявляет — const double EdgeLen = Normalize(EdgeDir);
575     Если (EdgeLen < FMathd::ZeroTolerance)
577       Переходит к следующей итерации — continue;
579     Если (NeighborFeatureAreaSums[ClusterIdx] > 0.)
581       Объявляет — const double WA = (ClusterAreas[NbrIdx] / NeighborFeatureAreaSums[ClusterIdx]) * ClusterAreas[ClusterIdx] * SkeletonDistanceWt;
582       Вызывает ClusterSQEMs[ClusterIdx].AddCenterLineQEM(PA, EdgeDir, WA)
584     Если (NeighborFeatureAreaSums[NbrIdx] > 0.)
586       Объявляет — const double WB = (ClusterAreas[ClusterIdx] / NeighborFeatureAreaSums[NbrIdx]) * ClusterAreas[NbrIdx] * SkeletonDistanceWt;
587       Вызывает ClusterSQEMs[NbrIdx].AddCenterLineQEM(PA, EdgeDir, WB)
```

<a id="sym-640423"></a>

## MeshMedialAxisSamplingLocals::EdgeIntersectsMesh

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 594 · function

```
bool MeshMedialAxisSamplingLocals::EdgeIntersectsMesh(const FVector3d EdgeA,const FVector3d EdgeB,const UE::Geometry::TMeshAABBTree3<MeshType> & MeshBVH)
```

AST · строки 594–611

```
596 Объявляет — using namespace UE::Geometry;
598 Объявляет — FVector3d EdgeVec = EdgeB - EdgeA;
599 Объявляет — double Len = Normalize(EdgeVec);
600 Если (Len > 0)
602   Объявляет — FRay3d Ray(EdgeA, EdgeVec);
603   Объявляет — IMeshSpatial::FQueryOptions Options;
604   Записывает в Options.MaxDistance значение Len
605   Если (MeshBVH.FindNearestHitTriangle(Ray, Options) != INDEX_NONE)
607     Возвращает true
610 Возвращает false
```

<a id="sym-640424"></a>

## MeshMedialAxisSamplingLocals::ComputeWeldIdx

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 616 · function

```
TArray<int32> MeshMedialAxisSamplingLocals::ComputeWeldIdx(const MeshType & Mesh,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold)
```

AST · строки 616–631

```
621 Объявляет — using namespace UE::Geometry;
622 Объявляет — TArray<int32> WeldIdx;
623 Если (ImplicitVertexNormalWeldThreshold > 0)
625   Объявляет — FVertexConnectedComponents WeldVerts(Mesh.MaxVertexID());
626   Вызывает WeldVerts.ConnectCloseFilteredVertices(Mesh, ImplicitVertexNormalWeldThreshold, OptionalBoundaryVertexFilter)
627   Вызывает WeldIdx.SetNumUninitialized(Mesh.MaxVertexID())
628   Вызывает ParallelFor(Mesh.MaxVertexID(), [&WeldIdx, &WeldVerts](int32 VID) { WeldIdx[VID] = WeldVerts.GetComponentThreadsafe(VID); })
630 Возвращает WeldIdx
```

<a id="sym-640425"></a>

## MeshMedialAxisSamplingLocals::ComputeWeldIdx::__anone893616c0902

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 628 · function

```
MeshMedialAxisSamplingLocals::ComputeWeldIdx::__anone893616c0902(int32 VID)
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — [&WeldIdx, &WeldVerts]
628 Записывает в WeldIdx[VID] значение WeldVerts.GetComponentThreadsafe(VID)
```

<a id="sym-640426"></a>

## MeshMedialAxisSamplingLocals::ComputeVertexAreasAndSQEMs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 636 · function

```
double MeshMedialAxisSamplingLocals::ComputeVertexAreasAndSQEMs(const MeshType & Mesh,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn,TArray<FVector3f> & OutTriNormals,TArray<float> & OutTriAreas,TArray<FSQEM> & OutVtxSQEMs,TArray<float> & OutVtxAreas)
```

AST · строки 636–671

```
644 Объявляет — using namespace UE::Geometry;
645 Вызывает OutTriNormals.SetNumUninitialized(Mesh.MaxTriangleID())
646 Вызывает OutTriAreas.SetNumUninitialized(Mesh.MaxTriangleID())
647 Вызывает OutVtxSQEMs.SetNumZeroed(Mesh.MaxVertexID())
648 Вызывает OutVtxAreas.SetNumZeroed(Mesh.MaxVertexID())
649 Объявляет — double TotalArea = 0;
650 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); ++TID)
652   Если (!Mesh.IsTriangle(TID))
654     Переходит к следующей итерации — continue;
656   Объявляет — FVector3d Centroid, Normal;
657   Объявляет — double Area;
658   Вызывает TMeshQueries<MeshType>::GetTriNormalAreaCentroid(Mesh, TID, Normal, Area, Centroid)
659   Обновляет TotalArea операцией += с Area
660   Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
661   Записывает в OutTriNormals[TID] значение (FVector3f)Normal
662   Записывает в OutTriAreas[TID] значение (float)Area
663   Цикл — for (int32 SubIdx = 0; SubIdx < 3; ++SubIdx)
666     Обновляет OutVtxAreas[VIDtoWeldVIDFn(Tri[SubIdx])] операцией += с OutTriAreas[TID]
667     Вызывает OutVtxSQEMs[VIDtoWeldVIDFn(Tri[SubIdx])].Add(FSQEM(Centroid, Normal, Area))
670 Возвращает TotalArea
```

<a id="sym-640427"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 673 · function

```
void MeshMedialAxisSamplingLocals::SkeletonSimplify(const UE::Geometry::MedialAxis::FSkeletonSimplifier & Simplifier,UE::Geometry::MedialAxis::FMedialSkeleton & Skeleton,const UE::Geometry::TMeshAABBTree3<MeshType> & MeshBVH,TConstArrayView<FSQEM> VtxSQEMs,TConstArrayView<float> VtxAreas)
```

AST · строки 673–1159

```
676 Объявляет — using namespace UE::Geometry;
678 Объявляет — const MeshType& Mesh = *MeshBVH.GetMesh();
681 Объявляет — TArray<FSplitEdgeInfo> SplitEdges;
682 Если (Simplifier.bSplitThinTriEdges)
684   Объявляет — const double UsePosErrorWt = FMath::Clamp(Simplifier.SplitThinTriEdgePosErrorWt, UE_DOUBLE_KINDA_SMALL_NUMBER, 1);
685   Вызывает SplitThinSkeletonTriEdges(Skeleton, SplitEdges, Mesh, VtxSQEMs, VtxAreas, Simplifier.SplitThinTriEdgeAngleThresholdDeg, UsePosErrorWt)
688 Объявляет — const int32 InitialNumClusters = Skeleton.Spheres.Num();
690 Операция — using FNbrTriArray = TArray<FIndex2i, TInlineAllocator<8>>;
691 Объявляет — TArray<FNbrTriArray> NbrTris;
692 Вызывает NbrTris.SetNum(InitialNumClusters)
693 Перебор — for (const FIndex3i& Tri : Skeleton.ClusterTriangles)
695   Цикл — for (int32 Idx = 0, Prev = 2, Next = 1; Idx < 3; Next = Prev, Prev = Idx++)
697     Объявляет — const int32 V = Tri[Idx];
698     Вызывает NbrTris[V].Add(AsEdge(Tri[Prev], Tri[Next]))
702 Объявляет — auto EdgeHasTris = [&NbrTris](const FIndex2i& Edge) -> bool { for (const FIndex2i& OppE : NbrTris[Edge.A]) { if (OppE.Contains(Edge.B)) { return true; } } return false; };
715 Объявляет — TArray<int32> ClusterMergeParent;
716 Вызывает ClusterMergeParent.SetNumUninitialized(InitialNumClusters)
717 Цикл — for (int32 Idx = 0; Idx < InitialNumClusters; ++Idx)
719   Записывает в ClusterMergeParent[Idx] значение Idx
723 Объявляет — TArray<int32> ClusterVersion;
724 Вызывает ClusterVersion.SetNumZeroed(InitialNumClusters)
726 Объявляет — TArray<FSQEM> ClusterSQEMs;
727 Вызывает ClusterSQEMs.SetNumZeroed(InitialNumClusters)
728 Объявляет — TArray<double> ClusterBaseErrors;
729 Вызывает ClusterBaseErrors.SetNumZeroed(InitialNumClusters)
730 Объявляет — TArray<double> ClusterAreas;
731 Вызывает ClusterAreas.SetNumZeroed(InitialNumClusters)
732 Объявляет — const int32 MeshMaxVID = Mesh.MaxVertexID();
734 Объявляет — double UseSkelDistWt = FMath::Clamp(Simplifier.ClusterSkeletonDistanceWt, 0., 1.);
735 Объявляет — double UseSphereWt = 1. - UseSkelDistWt;
736 Объявляет — double UseRegWt = Simplifier.ClusterRegularizeWeight;
738 Если (UseSphereWt < FMathd::ZeroTolerance)
740   Записывает в UseRegWt значение FMath::Max(FMathd::ZeroTolerance, UseRegWt)
743 Цикл — for (int32 VID = 0; VID < MeshMaxVID; ++VID)
745   Объявляет — int32 ClusterIdx = Skeleton.VIDtoClusterIndex[VID];
746   Если (ClusterIdx != INDEX_NONE)
748     Вызывает ClusterSQEMs[ClusterIdx].Add(VtxSQEMs[VID], UseSphereWt)
749     Обновляет ClusterAreas[ClusterIdx] операцией += с VtxAreas[VID]
752 Если (UseSkelDistWt > 0.)
754   Вызывает AccumulateSkeletonDistanceQEMs(Skeleton, ClusterAreas, InitialNumClusters, EdgeHasTris, UseSkelDistWt, ClusterSQEMs)
756 Если (UseRegWt > 0.)
758   Цикл — for (int32 ClusterIdx = 0; ClusterIdx < InitialNumClusters; ++ClusterIdx)
760     Вызывает ClusterSQEMs[ClusterIdx].AddRegularizationToSphere(Skeleton.Spheres[ClusterIdx], UseRegWt)
765 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < InitialNumClusters; ++ClusterIdx)
767   Записывает в ClusterBaseErrors[ClusterIdx] значение ClusterSQEMs[ClusterIdx].Eval(Skeleton.Spheres[ClusterIdx])
772 Объявляет — TSet<int32> CollapseInducedDeadEnds;
774 Объявляет — auto CollapseEdge = [&Simplifier, &ClusterMergeParent, &ClusterVersion, &ClusterSQEMs, &ClusterBaseErrors, &Skeleton, &NbrTris, &CollapseInducedDeadEnds](FIndex2i Edge, const FSphere& NewSphere) { ensure(ClusterMergeParent[Edge.A] == Edge.A && ClusterMergeParent[Edge.B] == Edge.B); // always sort and remove the higher vertex, so relative ordering from construction is approximately preserved through simplification Edge.Sort(); ClusterMergeParent[Edge.B] = Edge.A; ClusterVersion[Edge.A]++; ClusterVersion[Edge.B]++; ClusterSQEMs[Edge.A].Add(ClusterSQEMs[Edge.B]); ClusterBaseErrors[Edge.A] += ClusterBaseErrors[Edge.B]; Skeleton.Spheres[Edge.A] = NewSphere; // flag used for the 'CollapseInducedDeadEnds' tagging, below; // heuristically, if the triangle already looked kind of like a dead-end, it's more of a 'real' feature, so
			// we will get better results not tagging it as an 'induced'/collapsable edge.
			bool bAorBWasTerminal = Skeleton.ClusterNeighbors[Edge.A].Num() < 3 || Skeleton.ClusterNeighbors[Edge.B].Num() < 3;
			// Clear any dead-end tags on collapsed edge vertices
			CollapseInducedDeadEnds.Remove(Edge.A);
			CollapseInducedDeadEnds.Remove(Edge.B);

			// update neighbor lists of B's neighbors to (1) remove B, and (2) add A & A's back-ref (unless the neighbor was A itself)
			for (int32 BNbr : Skeleton.ClusterNeighbors[Edge.B])
			{
				Skeleton.ClusterNeighbors[BNbr].Remove(Edge.B);
				if (BNbr != Edge.A)
				{
					Skeleton.ClusterNeighbors[BNbr].AddUnique(Edge.A);
					Skeleton.ClusterNeighbors[Edge.A].AddUnique(BNbr);
				}
			}
			// update NbrTris of B
			for (int32 Idx = 0, Num = NbrTris[Edge.B].Num(); Idx < Num; ++Idx)
			{
				FIndex2i OppEdge = NbrTris[Edge.B][Idx];
				int32 ASubIdx = OppEdge.IndexOf(Edge.A);
				// tri includes AB edge, should be deleted by collapse
				if (ASubIdx != INDEX_NONE)
				{
					int32 OtherV = OppEdge[1 - ASubIdx];
					NbrTris[OtherV].Remove(Edge); // ok b/c edges canonically have vertices in sorted order
					FIndex2i EdgeFromA(Edge.B, OtherV); EdgeFromA.Sort();
					NbrTris[Edge.A].Remove(EdgeFromA); // (note: could do this in a separate pass if there may be a lot of tris on AB ...)
					// If cluster on OtherV has only one neighbor, it'll become a new 'dead end' branch -- conditionally tag it as such if (Simplifier.bOnlySimplifySurfaces && !bAorBWasTerminal && Skeleton.ClusterNeighbors[OtherV].Num() == 1) { CollapseInducedDeadEnds.Add(OtherV); } } else // tri not on AB edge, need to remap B to A and add to A's neighbors
				{
					NbrTris[Edge.A].Add(OppEdge);
					// remap the two copies of tri on edge's vertices for (int32 SubIdx = 0; SubIdx < 2; ++SubIdx) { FIndex2i ToUpdate(Edge.B, OppEdge[1 - SubIdx]); ToUpdate.Sort(); FIndex2i UpdateTo(Edge.A, OppEdge[1 - SubIdx]); UpdateTo.Sort(); for (FIndex2i& SearchEdge : NbrTris[OppEdge[SubIdx]]) { if (SearchEdge == ToUpdate) { SearchEdge = UpdateTo; break; } } } } } Skeleton.ClusterNeighbors[Edge.B].Empty(); NbrTris[Edge.B].Empty(); };
847 Операция — struct FEdgeInfo { FIndex2i Edge, Version; FSphere MergeSphere; float Error; bool operator<(const FEdgeInfo& Other) const { return Error < Other.Error; } FEdgeInfo(FIndex2i InEdge = FIndex2i::Invalid()) : Edge(InEdge), Version(0, 0) {} }
862 Объявляет — TArray<FEdgeInfo> EdgeQ;
864 Объявляет — auto ComputeMergeError = [&Skeleton, &ClusterSQEMs, &ClusterBaseErrors](const FIndex2i& Edge, FSphere& OutSphere) -> float { double BaseError = ClusterBaseErrors[Edge.A] + ClusterBaseErrors[Edge.B]; FSQEM SQEM = ClusterSQEMs[Edge.A]; SQEM.Add(ClusterSQEMs[Edge.B]); if (!SQEM.SolveSphere(OutSphere)) { OutSphere = LerpSphere(Skeleton.Spheres[Edge.A], Skeleton.Spheres[Edge.B], .5); } return (float)(SQEM.Eval(OutSphere) - BaseError); };
877 Объявляет — auto AddEdgeToQueue = [&Simplifier, &EdgeQ, &ComputeMergeError](const FIndex2i& Edge, bool bHeapPush = false, float ErrorFloor = -FMathf::MaxReal) -> bool { FEdgeInfo Info(Edge); Info.Error = FMath::Max(ComputeMergeError(Info.Edge, Info.MergeSphere), ErrorFloor); if (Simplifier.QEMErrorThreshold <= 0 || Info.Error <= Simplifier.QEMErrorThreshold) { if (bHeapPush) { EdgeQ.HeapPush(Info); } else { EdgeQ.Add(Info); } return true; } return false; };
896 Объявляет — double UseEdgeLengthThresholdSq = Simplifier.EdgeLengthThreshold * Simplifier.EdgeLengthThreshold;
897 Объявляет — auto ShouldSkipEdge = [&Simplifier, &Skeleton, UseEdgeLengthThresholdSq, &EdgeHasTris, &CollapseInducedDeadEnds](const FIndex2i& Edge) -> bool { if (Simplifier.bOnlySimplifySurfaces && !EdgeHasTris(Edge) && // Allow collapse if this dead-end was artificially introduced by a prior triangle collapse. !CollapseInducedDeadEnds.Contains(Edge.A) && !CollapseInducedDeadEnds.Contains(Edge.B)) { return true; } if (Simplifier.EdgeLengthThreshold > 0 && FVector3d::DistSquared(Skeleton.Spheres[Edge.A].Center, Skeleton.Spheres[Edge.B].Center) > UseEdgeLengthThresholdSq) { return true; } if (Simplifier.SphereRadiusThreshold > 0 && Skeleton.Spheres[Edge.A].W > Simplifier.SphereRadiusThreshold && Skeleton.Spheres[Edge.B].W > Simplifier.SphereRadiusThreshold) { return true; } if (Simplifier.SphereOverlapThreshold > 0) { double RadiusA = Skeleton.Spheres[Edge.A].W; double RadiusB = Skeleton.Spheres[Edge.B].W; double Dist = FVector3d::Dist(Skeleton.Spheres[Edge.A].Center, Skeleton.Spheres[Edge.B].Center); double OverlapDepth = RadiusA + RadiusB - Dist; if (OverlapDepth < 0) { return true; // Spheres don't touch at all
				}
				double MinRadius = FMath::Min(RadiusA, RadiusB);
				// Normalize by diameter of smaller sphere, or snap to fully-contained if diameter is 0
				double OverlapFraction = (MinRadius > 0) ? (OverlapDepth / (2.0 * MinRadius)) : 1.0;
				if (OverlapFraction < Simplifier.SphereOverlapThreshold)
				{
					return true; // Spheres don't overlap enough } } return false; };
939 Объявляет — TMap<FIndex2i, float> SplitSubEdgeErrorFloors;
940 Перебор — for (const FSplitEdgeInfo& Split : SplitEdges)
942   Вызывает checkSlow(Split.IntermediateNodes.Num() == 1)
943   Объявляет — const int32 I = Split.IntermediateNodes[0];
944   Объявляет — FSphere TmpSphere;
945   Объявляет — float ErrorFloor = ComputeMergeError(FIndex2i(Split.A, Split.B), TmpSphere);
946   Перебор — for (int32 C : Split.OppositeVerts)
948     Записывает в ErrorFloor значение FMath::Min(ErrorFloor, ComputeMergeError(AsEdge(I, C), TmpSphere) + UE_KINDA_SMALL_NUMBER)
950   Вызывает SplitSubEdgeErrorFloors.Add(AsEdge(Split.A, I), ErrorFloor)
951   Вызывает SplitSubEdgeErrorFloors.Add(AsEdge(Split.B, I), ErrorFloor)
954 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < InitialNumClusters; ++ClusterIdx)
956   Перебор — for (int32 NbrIdx : Skeleton.ClusterNeighbors[ClusterIdx])
958     Если (NbrIdx <= ClusterIdx)
960       Переходит к следующей итерации — continue;
962     Объявляет — FIndex2i Edge(ClusterIdx, NbrIdx);
963     Если (ShouldSkipEdge(Edge))
965       Переходит к следующей итерации — continue;
967     Объявляет — float UseErrorFloor = -FMathf::MaxReal;
968     Если (const float* ErrorFloor = SplitSubEdgeErrorFloors.Find(Edge))
970       Записывает в UseErrorFloor значение *ErrorFloor
972     Вызывает AddEdgeToQueue(Edge, false, UseErrorFloor)
976 Объявляет — auto UpdateClusterIndexFromMerge = [&ClusterMergeParent](int32& Parent) -> void { while (ClusterMergeParent[Parent] != Parent) { ClusterMergeParent[Parent] = ClusterMergeParent[ClusterMergeParent[Parent]]; Parent = ClusterMergeParent[Parent]; } };
985 Вызывает EdgeQ.Heapify()
986 Объявляет — int32 NumClusters = InitialNumClusters;
988 Объявляет — auto ProcessEdgeQueue = [&EdgeQ, &NumClusters, &Simplifier, &ClusterVersion, &ClusterMergeParent, &ShouldSkipEdge, &UpdateClusterIndexFromMerge, &ComputeMergeError, &Skeleton, &MeshBVH, &CollapseEdge]() { while (!EdgeQ.IsEmpty() && NumClusters > Simplifier.MinSpheres) { FEdgeInfo EdgeInfo; EdgeQ.HeapPop(EdgeInfo, EAllowShrinking::No); FIndex2i& Edge = EdgeInfo.Edge; FIndex2i& Version = EdgeInfo.Version; const bool bIsStale = (ClusterVersion[Edge.A] > Version.A || ClusterVersion[Edge.B] > Version.B); if (bIsStale) { UpdateClusterIndexFromMerge(Edge.A); UpdateClusterIndexFromMerge(Edge.B); if (Edge.A == Edge.B) { // edge was merged away, skip continue; } if (ShouldSkipEdge(Edge)) { continue; } Version.A = ClusterVersion[Edge.A]; Version.B = ClusterVersion[Edge.B]; EdgeInfo.Error = ComputeMergeError(Edge, EdgeInfo.MergeSphere); if (Simplifier.QEMErrorThreshold > 0 && EdgeInfo.Error > Simplifier.QEMErrorThreshold) { continue; } if (!EdgeQ.IsEmpty() && EdgeQ.HeapTop().Error < EdgeInfo.Error) { // after updating error, there's a cheaper edge on top of heap -- // need just re-insert this one and continue to pick up the smaller edge instead EdgeQ.HeapPush(EdgeInfo); continue; } } else { if (ShouldSkipEdge(Edge)) { continue; } } if (Simplifier.bPreventEdgeSurfaceIntersections) { bool bFoundHit = false; for (int32 SubIdx = 0; !bFoundHit && SubIdx < 2; ++SubIdx) { int32 SrcClusterIdx = Edge[SubIdx]; int32 OtherIdx = Edge[1 - SubIdx]; FVector3d SrcPos = EdgeInfo.MergeSphere.Center; for (int32 ToClusterIdx : Skeleton.ClusterNeighbors[SrcClusterIdx]) { if (ToClusterIdx != OtherIdx) { FVector3d DestPos = Skeleton.Spheres[ToClusterIdx].Center; if (EdgeIntersectsMesh(SrcPos, DestPos, MeshBVH)) { bFoundHit = true; break; } } } } if (bFoundHit) { continue; } } CollapseEdge(EdgeInfo.Edge, EdgeInfo.MergeSphere); NumClusters--; } };
1066 Вызывает ProcessEdgeQueue()
1069 Если (NumClusters > Simplifier.MinSpheres)
1071   Объявляет — bool bAddedEdges = false;
1072   Перебор — for (const FSplitEdgeInfo& Split : SplitEdges)
1074     Вызывает checkSlow(Split.IntermediateNodes.Num() == 1)
1075     Перебор — for (int32 EndV : {Split.A, Split.B})
1077       Объявляет — int32 InterV = Split.IntermediateNodes[0];
1078       Вызывает UpdateClusterIndexFromMerge(EndV)
1079       Вызывает UpdateClusterIndexFromMerge(InterV)
1080       Если (EndV == InterV)
1082         Переходит к следующей итерации — continue;
1084       Объявляет — FIndex2i EdgeEI = AsEdge(EndV, InterV);
1085       Если (!ShouldSkipEdge(EdgeEI))
1087         Обновляет bAddedEdges операцией |= с AddEdgeToQueue(EdgeEI, true)
1091   Если (bAddedEdges)
1093     Вызывает ProcessEdgeQueue()
1098 Объявляет — TArray<int32> RemapClusterIDs;
1099 Объявляет — int32 FinalNumClusters = 0;
1100 Вызывает RemapClusterIDs.SetNumUninitialized(InitialNumClusters)
1101 Цикл — for (int32 Idx = 0; Idx < InitialNumClusters; ++Idx)
1103   Если (ClusterMergeParent[Idx] == Idx)
1105     Объявляет — int32 NewIdx = FinalNumClusters++;
1106     Записывает в RemapClusterIDs[Idx] значение NewIdx
1107     Если (Idx != NewIdx)
1109       Вызывает ensure(Idx > NewIdx)
1110       Записывает в Skeleton.Spheres[NewIdx] значение Skeleton.Spheres[Idx]
1113   Иначе
1115     Вызывает ensure(ClusterMergeParent[Idx] < Idx)
1116     Записывает в RemapClusterIDs[Idx] значение RemapClusterIDs[ClusterMergeParent[Idx]]
1119 Вызывает Skeleton.Spheres.SetNum(FinalNumClusters)
1120 Цикл — for (int32 Idx = 0; Idx < InitialNumClusters; ++Idx)
1122   Объявляет — int32 NewIdx = RemapClusterIDs[Idx];
1123   Если (ClusterMergeParent[Idx] != Idx)
1125     Переходит к следующей итерации — continue;
1127   Если (NewIdx != Idx)
1129     Записывает в Skeleton.ClusterNeighbors[NewIdx] значение MoveTemp(Skeleton.ClusterNeighbors[Idx])
1131   Перебор — for (int32& Nbr : Skeleton.ClusterNeighbors[NewIdx])
1133     Записывает в Nbr значение RemapClusterIDs[Nbr]
1136 Вызывает Skeleton.ClusterNeighbors.SetNum(FinalNumClusters)
1137 Вызывает ParallelFor(MeshMaxVID, [&Skeleton, &RemapClusterIDs](int32 VID) { int32& ClusterIdx = Skeleton.VIDtoClusterIndex[VID]; if (ClusterIdx != INDEX_NONE) { ClusterIdx = RemapClusterIDs[ClusterIdx]; } })
1145 Вызывает Skeleton.ClusterTriangles.Empty()
1146 Объявляет — TSet<FIndex3i> NewTriSet;
1147 Цикл — for (int32 Idx = 0; Idx < InitialNumClusters; ++Idx)
1149   Перебор — for (const FIndex2i& OppE : NbrTris[Idx])
1151     Вызывает NewTriSet.Add(AsTri( RemapClusterIDs[OppE.A], RemapClusterIDs[OppE.B], RemapClusterIDs[Idx]) )
1158 Записывает в Skeleton.ClusterTriangles значение NewTriSet.Array()
```

<a id="sym-640428"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0a02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 703 · function

```
bool MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0a02(const FIndex2i& Edge)
```

Лямбда AST · строки 703–712

```
702 Захват лямбды — [&NbrTris]
704 Перебор — for (const FIndex2i& OppE : NbrTris[Edge.A])
706   Если (OppE.Contains(Edge.B))
708     Возвращает true
711 Возвращает false
```

<a id="sym-640429"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0b02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 775 · function

```
MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0b02(FIndex2i Edge, const FSphere& NewSphere)
```

Лямбда AST · строки 775–845

```
774 Захват лямбды — [&Simplifier, &ClusterMergeParent, &ClusterVersion, &ClusterSQEMs, &ClusterBaseErrors, &Skeleton, &NbrTris, &CollapseInducedDeadEnds]
776 Вызывает ensure(ClusterMergeParent[Edge.A] == Edge.A && ClusterMergeParent[Edge.B] == Edge.B)
778 Вызывает Edge.Sort()
779 Записывает в ClusterMergeParent[Edge.B] значение Edge.A
780 Операция — ClusterVersion[Edge.A]++
781 Операция — ClusterVersion[Edge.B]++
782 Вызывает ClusterSQEMs[Edge.A].Add(ClusterSQEMs[Edge.B])
783 Обновляет ClusterBaseErrors[Edge.A] операцией += с ClusterBaseErrors[Edge.B]
784 Записывает в Skeleton.Spheres[Edge.A] значение NewSphere
789 Объявляет — bool bAorBWasTerminal = Skeleton.ClusterNeighbors[Edge.A].Num() < 3 || Skeleton.ClusterNeighbors[Edge.B].Num() < 3;
791 Вызывает CollapseInducedDeadEnds.Remove(Edge.A)
792 Вызывает CollapseInducedDeadEnds.Remove(Edge.B)
795 Перебор — for (int32 BNbr : Skeleton.ClusterNeighbors[Edge.B])
797   Вызывает Skeleton.ClusterNeighbors[BNbr].Remove(Edge.B)
798   Если (BNbr != Edge.A)
800     Вызывает Skeleton.ClusterNeighbors[BNbr].AddUnique(Edge.A)
801     Вызывает Skeleton.ClusterNeighbors[Edge.A].AddUnique(BNbr)
805 Цикл — for (int32 Idx = 0, Num = NbrTris[Edge.B].Num(); Idx < Num; ++Idx)
807   Объявляет — FIndex2i OppEdge = NbrTris[Edge.B][Idx];
808   Объявляет — int32 ASubIdx = OppEdge.IndexOf(Edge.A);
810   Если (ASubIdx != INDEX_NONE)
812     Объявляет — int32 OtherV = OppEdge[1 - ASubIdx];
813     Вызывает NbrTris[OtherV].Remove(Edge)
814     Объявляет — FIndex2i EdgeFromA(Edge.B, OtherV);
814     Вызывает EdgeFromA.Sort()
815     Вызывает NbrTris[Edge.A].Remove(EdgeFromA)
817     Если (Simplifier.bOnlySimplifySurfaces && !bAorBWasTerminal && Skeleton.ClusterNeighbors[OtherV].Num() == 1)
819       Вызывает CollapseInducedDeadEnds.Add(OtherV)
822   Иначе
824     Вызывает NbrTris[Edge.A].Add(OppEdge)
826     Цикл — for (int32 SubIdx = 0; SubIdx < 2; ++SubIdx)
828       Объявляет — FIndex2i ToUpdate(Edge.B, OppEdge[1 - SubIdx]);
829       Вызывает ToUpdate.Sort()
830       Объявляет — FIndex2i UpdateTo(Edge.A, OppEdge[1 - SubIdx]);
831       Вызывает UpdateTo.Sort()
832       Перебор — for (FIndex2i& SearchEdge : NbrTris[OppEdge[SubIdx]])
834         Если (SearchEdge == ToUpdate)
836           Записывает в SearchEdge значение UpdateTo
837           Выходит из ближайшего цикла или switch — break;
843 Вызывает Skeleton.ClusterNeighbors[Edge.B].Empty()
844 Вызывает NbrTris[Edge.B].Empty()
```

<a id="sym-640430"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::FEdgeInfo::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 853 · function

```
bool MeshMedialAxisSamplingLocals::SkeletonSimplify::FEdgeInfo::operator <(const FEdgeInfo & Other) const
```

Результат определяет оператор < для левого операнда Error и правого операнда Other.Error.

AST · строки 853–856

```
855 Возвращает Error < Other.Error
```

<a id="sym-640431"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::FEdgeInfo::FEdgeInfo

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 858 · function

```
MeshMedialAxisSamplingLocals::SkeletonSimplify::FEdgeInfo::FEdgeInfo(FIndex2i InEdge=FIndex2i::Invalid ())
```

AST · строки 858–859

```
859 Инициализирует — : Edge(InEdge), Version(0, 0)
859 Пустое тело функции.
```

<a id="sym-640432"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0c02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 865 · function

```
float MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0c02(const FIndex2i& Edge, FSphere& OutSphere)
```

Лямбда AST · строки 865–874

```
864 Захват лямбды — [&Skeleton, &ClusterSQEMs, &ClusterBaseErrors]
866 Объявляет — double BaseError = ClusterBaseErrors[Edge.A] + ClusterBaseErrors[Edge.B];
867 Объявляет — FSQEM SQEM = ClusterSQEMs[Edge.A];
868 Вызывает SQEM.Add(ClusterSQEMs[Edge.B])
869 Если (!SQEM.SolveSphere(OutSphere))
871   Записывает в OutSphere значение LerpSphere(Skeleton.Spheres[Edge.A], Skeleton.Spheres[Edge.B], .5)
873 Возвращает (float)(SQEM.Eval(OutSphere) - BaseError)
```

<a id="sym-640433"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0d02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 878 · function

```
bool MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0d02(const FIndex2i& Edge, bool bHeapPush = false, float ErrorFloor = -FMathf::MaxReal)
```

Лямбда AST · строки 878–894

```
877 Захват лямбды — [&Simplifier, &EdgeQ, &ComputeMergeError]
879 Объявляет — FEdgeInfo Info(Edge);
880 Записывает в Info.Error значение FMath::Max(ComputeMergeError(Info.Edge, Info.MergeSphere), ErrorFloor)
881 Если (Simplifier.QEMErrorThreshold <= 0 || Info.Error <= Simplifier.QEMErrorThreshold)
883   Если (bHeapPush)
885     Вызывает EdgeQ.HeapPush(Info)
887   Иначе
889     Вызывает EdgeQ.Add(Info)
891   Возвращает true
893 Возвращает false
```

<a id="sym-640434"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0e02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 898 · function

```
bool MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0e02(const FIndex2i& Edge)
```

Лямбда AST · строки 898–934

```
897 Захват лямбды — [&Simplifier, &Skeleton, UseEdgeLengthThresholdSq, &EdgeHasTris, &CollapseInducedDeadEnds]
899 Если (Simplifier.bOnlySimplifySurfaces && !EdgeHasTris(Edge) && // Allow collapse if this dead-end was artificially introduced by a prior triangle collapse. !CollapseInducedDeadEnds.Contains(Edge.A) && !CollapseInducedDeadEnds.Contains(Edge.B))
903   Возвращает true
905 Если (Simplifier.EdgeLengthThreshold > 0 && FVector3d::DistSquared(Skeleton.Spheres[Edge.A].Center, Skeleton.Spheres[Edge.B].Center) > UseEdgeLengthThresholdSq)
908   Возвращает true
910 Если (Simplifier.SphereRadiusThreshold > 0 && Skeleton.Spheres[Edge.A].W > Simplifier.SphereRadiusThreshold && Skeleton.Spheres[Edge.B].W > Simplifier.SphereRadiusThreshold)
913   Возвращает true
915 Если (Simplifier.SphereOverlapThreshold > 0)
917   Объявляет — double RadiusA = Skeleton.Spheres[Edge.A].W;
918   Объявляет — double RadiusB = Skeleton.Spheres[Edge.B].W;
919   Объявляет — double Dist = FVector3d::Dist(Skeleton.Spheres[Edge.A].Center, Skeleton.Spheres[Edge.B].Center);
920   Объявляет — double OverlapDepth = RadiusA + RadiusB - Dist;
921   Если (OverlapDepth < 0)
923     Возвращает true
925   Объявляет — double MinRadius = FMath::Min(RadiusA, RadiusB);
927   Объявляет — double OverlapFraction = (MinRadius > 0) ? (OverlapDepth / (2.0 * MinRadius)) : 1.0;
928   Если (OverlapFraction < Simplifier.SphereOverlapThreshold)
930     Возвращает true
933 Возвращает false
```

<a id="sym-640435"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0f02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 977 · function

```
void MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c0f02(int32& Parent)
```

Лямбда AST · строки 977–983

```
976 Захват лямбды — [&ClusterMergeParent]
978 Цикл с условием — while (ClusterMergeParent[Parent] != Parent)
980   Записывает в ClusterMergeParent[Parent] значение ClusterMergeParent[ClusterMergeParent[Parent]]
981   Записывает в Parent значение ClusterMergeParent[Parent]
```

<a id="sym-640436"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c1002

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 989 · function

```
MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c1002()
```

Лямбда AST · строки 989–1065

```
988 Захват лямбды — [&EdgeQ, &NumClusters, &Simplifier, &ClusterVersion, &ClusterMergeParent, &ShouldSkipEdge, &UpdateClusterIndexFromMerge, &ComputeMergeError, &Skeleton, &MeshBVH, &CollapseEdge]
990 Цикл с условием — while (!EdgeQ.IsEmpty() && NumClusters > Simplifier.MinSpheres)
992   Объявляет — FEdgeInfo EdgeInfo;
993   Вызывает EdgeQ.HeapPop(EdgeInfo, EAllowShrinking::No)
995   Объявляет — FIndex2i& Edge = EdgeInfo.Edge;
996   Объявляет — FIndex2i& Version = EdgeInfo.Version;
997   Объявляет — const bool bIsStale = (ClusterVersion[Edge.A] > Version.A || ClusterVersion[Edge.B] > Version.B);
998   Если (bIsStale)
1000     Вызывает UpdateClusterIndexFromMerge(Edge.A)
1001     Вызывает UpdateClusterIndexFromMerge(Edge.B)
1002     Если (Edge.A == Edge.B)
1005       Переходит к следующей итерации — continue;
1007     Если (ShouldSkipEdge(Edge))
1009       Переходит к следующей итерации — continue;
1011     Записывает в Version.A значение ClusterVersion[Edge.A]
1012     Записывает в Version.B значение ClusterVersion[Edge.B]
1013     Записывает в EdgeInfo.Error значение ComputeMergeError(Edge, EdgeInfo.MergeSphere)
1014     Если (Simplifier.QEMErrorThreshold > 0 && EdgeInfo.Error > Simplifier.QEMErrorThreshold)
1016       Переходит к следующей итерации — continue;
1019     Если (!EdgeQ.IsEmpty() && EdgeQ.HeapTop().Error < EdgeInfo.Error)
1023       Вызывает EdgeQ.HeapPush(EdgeInfo)
1024       Переходит к следующей итерации — continue;
1027   Иначе
1029     Если (ShouldSkipEdge(Edge))
1031       Переходит к следующей итерации — continue;
1035   Если (Simplifier.bPreventEdgeSurfaceIntersections)
1037     Объявляет — bool bFoundHit = false;
1038     Цикл — for (int32 SubIdx = 0; !bFoundHit && SubIdx < 2; ++SubIdx)
1040       Объявляет — int32 SrcClusterIdx = Edge[SubIdx];
1041       Объявляет — int32 OtherIdx = Edge[1 - SubIdx];
1042       Объявляет — FVector3d SrcPos = EdgeInfo.MergeSphere.Center;
1043       Перебор — for (int32 ToClusterIdx : Skeleton.ClusterNeighbors[SrcClusterIdx])
1045         Если (ToClusterIdx != OtherIdx)
1047           Объявляет — FVector3d DestPos = Skeleton.Spheres[ToClusterIdx].Center;
1048           Если (EdgeIntersectsMesh(SrcPos, DestPos, MeshBVH))
1050             Записывает в bFoundHit значение true
1051             Выходит из ближайшего цикла или switch — break;
1056     Если (bFoundHit)
1058       Переходит к следующей итерации — continue;
1062   Вызывает CollapseEdge(EdgeInfo.Edge, EdgeInfo.MergeSphere)
1063   Операция — NumClusters--
```

<a id="sym-640437"></a>

## MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c1102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1138 · function

```
MeshMedialAxisSamplingLocals::SkeletonSimplify::__anone893616c1102(int32 VID)
```

Лямбда AST · строки 1138–1144

```
1137 Захват лямбды — [&Skeleton, &RemapClusterIDs]
1139 Объявляет — int32& ClusterIdx = Skeleton.VIDtoClusterIndex[VID];
1140 Если (ClusterIdx != INDEX_NONE)
1142   Записывает в ClusterIdx значение RemapClusterIDs[ClusterIdx]
```

<a id="sym-640438"></a>

## UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1164 · function

```
bool UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity(EValidityCheckFailMode FailMode) const
```

AST · строки 1164–1219

```
1166 Объявляет — bool bIsOk = true;
1167 Объявляет — TFunction<void(bool)> CheckOrFailF = [&bIsOk](bool b) { bIsOk = bIsOk && b; };
1168 Если (FailMode == EValidityCheckFailMode::Check)
1170   Записывает в CheckOrFailF значение [&bIsOk](bool b) { checkf(b, TEXT("FMedialSkeleton::CheckValidity failed!")); bIsOk = bIsOk && b; }
1176 Иначе
1176   Если (FailMode == EValidityCheckFailMode::Ensure)
1178     Записывает в CheckOrFailF значение [&bIsOk](bool b) { ensureMsgf(b, TEXT("FMedialSkeleton::CheckValidity failed!")); bIsOk = bIsOk && b; }
1186 Вызывает CheckOrFailF(ClusterNeighbors.Num() == Spheres.Num())
1189 Цикл — for (int32 Idx = 0; Idx < ClusterNeighbors.Num(); ++Idx)
1191   Перебор — for (int32 Nbr : ClusterNeighbors[Idx])
1193     Вызывает CheckOrFailF(Nbr != Idx)
1194     Вызывает CheckOrFailF(Nbr >= 0 && Nbr < ClusterNeighbors.Num())
1195     Если (Nbr >= 0 && Nbr < ClusterNeighbors.Num())
1197       Вызывает CheckOrFailF(ClusterNeighbors[Nbr].Contains(Idx))
1203 Перебор — for (const FIndex3i& Tri : ClusterTriangles)
1205   Цикл — for (int32 Prev = 2, Idx = 0; Idx < 3; Prev = Idx++)
1207     Вызывает CheckOrFailF(Tri[Prev] >= 0 && Tri[Prev] < ClusterNeighbors.Num())
1208     Вызывает CheckOrFailF(Tri[Idx] >= 0 && Tri[Idx] < ClusterNeighbors.Num())
1209     Если (Tri[Prev] >= 0 && Tri[Prev] < ClusterNeighbors.Num() && Tri[Idx] >= 0 && Tri[Idx] < ClusterNeighbors.Num())
1212       Вызывает CheckOrFailF(ClusterNeighbors[Tri[Prev]].Contains(Tri[Idx]))
1213       Вызывает CheckOrFailF(ClusterNeighbors[Tri[Idx]].Contains(Tri[Prev]))
1218 Возвращает bIsOk
```

<a id="sym-640439"></a>

## UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity::__anone893616c1202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1167 · function

```
UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity::__anone893616c1202(bool b)
```

Лямбда AST · строки 1167–1167

```
1167 Захват лямбды — [&bIsOk]
1167 Записывает в bIsOk значение bIsOk && b
```

<a id="sym-640440"></a>

## UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity::__anone893616c1302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1171 · function

```
UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity::__anone893616c1302(bool b)
```

Лямбда AST · строки 1171–1174

```
1170 Захват лямбды — [&bIsOk]
1172 Вызывает checkf(b, TEXT("FMedialSkeleton::CheckValidity failed!"))
1173 Записывает в bIsOk значение bIsOk && b
```

<a id="sym-640441"></a>

## UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity::__anone893616c1402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1179 · function

```
UE::Geometry::MedialAxis::FMedialSkeleton::CheckValidity::__anone893616c1402(bool b)
```

Лямбда AST · строки 1179–1182

```
1178 Захват лямбды — [&bIsOk]
1180 Вызывает ensureMsgf(b, TEXT("FMedialSkeleton::CheckValidity failed!"))
1181 Записывает в bIsOk значение bIsOk && b
```

<a id="sym-640442"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1222 · function

```
FMedialSkeleton UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton(const TMeshAABBTree3<MeshType> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn,const TFastWindingTree<MeshType> * MeshFWTree)
```

AST · строки 1222–1879

```
1228 Объявляет — using namespace MeshMedialAxisSamplingLocals;
1230 Объявляет — FMedialSkeleton Result;
1232 Объявляет — const MeshType& Mesh = *MeshBVH.GetMesh();
1233 Если (Mesh.TriangleCount() == 0)
1235   Возвращает Result
1239 Объявляет — TArray<TArray<int32, TInlineAllocator<8>>> VIDtoTIDs, VIDtoNbrVIDs;
1240 Вызывает VIDtoTIDs.SetNum(Mesh.MaxVertexID())
1241 Вызывает VIDtoNbrVIDs.SetNum(Mesh.MaxVertexID())
1242 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); ++TID)
1244   Если (Mesh.IsTriangle(TID))
1246     Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
1247     Записывает в Tri.A значение VIDtoWeldVIDFn(Tri.A)
1248     Записывает в Tri.B значение VIDtoWeldVIDFn(Tri.B)
1249     Записывает в Tri.C значение VIDtoWeldVIDFn(Tri.C)
1250     Цикл — for (int32 PrevIdx = 2, Idx = 0; Idx < 3; PrevIdx = Idx++)
1253       Вызывает VIDtoTIDs[Tri[Idx]].Add(TID)
1254       Вызывает VIDtoNbrVIDs[Tri[Idx]].AddUnique(Tri[PrevIdx])
1255       Вызывает VIDtoNbrVIDs[Tri[PrevIdx]].AddUnique(Tri[Idx])
1261 Операция — enum EVertexState : uint8 { // unreferenced / not valid Skip = 0, // valid but failed to find a plausible medial sphere, don't use as source NoMedialSphere, // fully valid, incl. with a medial sphere Valid }
1270 Объявляет — TArray<EVertexState> VertexState;
1271 Вызывает VertexState.SetNumZeroed(Mesh.MaxVertexID())
1273 Объявляет — TArray<bool> AddedVertexSphere;
1274 Вызывает AddedVertexSphere.SetNumZeroed(Mesh.MaxVertexID())
1276 Объявляет — TArray<FSphere> VtxMedialSpheres;
1277 Объявляет — double InitialRadius = MeshBVH.GetBoundingBox().MaxDim();
1280 Вызывает VtxMedialSpheres.SetNumUninitialized(Mesh.MaxVertexID())
1281 Объявляет — const double FailedMedialSphereThreshold = FMath::Max(FMathd::ZeroTolerance, ShrinkMedial.RadiusThreshold);
1282 Вызывает ParallelFor(Mesh.MaxVertexID(), [&MeshBVH, &Mesh, &VIDtoWeldVIDFn, &VIDtoNbrVIDs, this, &VtxMedialSpheres, &VertexState, InitialRadius, FailedMedialSphereThreshold, &GetVertexNormal] (int32 VID) { if (Mesh.IsVertex(VID) && VIDtoWeldVIDFn(VID) == VID && !VIDtoNbrVIDs[VID].IsEmpty()) { double LocalFindRadius = InitialRadius; FVector3d P = Mesh.GetVertex(VID), N = GetVertexNormal(VID); bool bHotStart = ShrinkMedial.FindLocalMinCurvatureRadius(Mesh, P, N, VIDtoNbrVIDs[VID], LocalFindRadius); VtxMedialSpheres[VID] = ShrinkMedial.FindWithImplicitWeld(MeshBVH, VID, VIDtoWeldVIDFn, P, N, bHotStart, LocalFindRadius); VertexState[VID] = VtxMedialSpheres[VID].W > FailedMedialSphereThreshold ? EVertexState::Valid : EVertexState::NoMedialSphere; } })
1296 Вызывает VIDtoNbrVIDs.Empty()
1299 Объявляет — int32 BiggestSphereIdx = INDEX_NONE;
1300 Объявляет — double BigSphereRad = -1;
1301 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID)
1303   Если (VertexState[VID] == EVertexState::Valid && VtxMedialSpheres[VID].W > BigSphereRad)
1305     Записывает в BigSphereRad значение VtxMedialSpheres[VID].W
1306     Записывает в BiggestSphereIdx значение VID
1310 Если (BiggestSphereIdx == INDEX_NONE)
1312   Возвращает Result
1316 Вызывает Result.Spheres.SetNum(1)
1317 Записывает в Result.Spheres[0] значение VtxMedialSpheres[BiggestSphereIdx]
1318 Вызывает Result.VIDtoClusterIndex.SetNumUninitialized(Mesh.MaxVertexID())
1319 Цикл — for (int32 VID = 0; VID < Result.VIDtoClusterIndex.Num(); ++VID)
1321   Записывает в Result.VIDtoClusterIndex[VID] значение VertexState[VID] == EVertexState::Skip ? INDEX_NONE : 0
1327 Объявляет — TArray<double> MaxErrInCluster;
1328 Объявляет — TArray<int32> MaxErrVertInCluster;
1329 Объявляет — TArray<int32> ClusterSize;
1330 Объявляет — TArray<int32> RemapClusters;
1331 Объявляет — TArray<int32> ClusterVertStarts, VertsByCluster, ClustersToUpdate;
1333 Объявляет — TArray<std::atomic<int8>> FullPassesToUpdateCluster;
1334 Вызывает FullPassesToUpdateCluster.SetNum(1)
1335 Записывает в FullPassesToUpdateCluster[0] значение OptimizeSpheresForIterationsPostClusterChange
1336 Вызывает VertsByCluster.SetNumUninitialized(Mesh.MaxVertexID())
1337 Вызывает Result.ClusterNeighbors.SetNum(1)
1338 Объявляет — TArray<int32> ClusterIndicesToSplitHeap;
1339 Объявляет — TArray<bool> HasSplitNbr;
1340 Объявляет — TArray<TArray<int32, TInlineAllocator<3>>> ShouldSplitClusterEdge;
1341 Объявляет — TArray<FMedialSkeleton::FNbrArray> ClusterNbrNbrs;
1345 Объявляет — auto UpdateClusterSize = [](const MeshType& Mesh, FMedialSkeleton& Result, TArray<int32>& OutClusterSize) { OutClusterSize.Reset(); OutClusterSize.SetNumZeroed(Result.Spheres.Num()); for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID) { // Note: Don't need to check Mesh.IsVertex(VID) here, because invalid vertices will already be mapped to the INDEX_NONE cluster index int32 ClusterIdx = Result.VIDtoClusterIndex[VID]; if (ClusterIdx != INDEX_NONE) { OutClusterSize[ClusterIdx]++; } } };
1360 Объявляет — auto BuildClusterNbrNbrs = [&Result, &ClusterNbrNbrs]() { ClusterNbrNbrs.Reset(); ClusterNbrNbrs.SetNum(Result.Spheres.Num()); // Cluster Neighbors must be already computed if (!ensure(Result.Spheres.Num() == Result.ClusterNeighbors.Num())) { return; } ParallelFor(Result.Spheres.Num(), [&Result, &ClusterNbrNbrs](int32 ClusterIdx) { ClusterNbrNbrs[ClusterIdx].Append(Result.ClusterNeighbors[ClusterIdx]); for (int32 Nbr : Result.ClusterNeighbors[ClusterIdx]) { for (int32 NbrNbr : Result.ClusterNeighbors[Nbr]) { if (NbrNbr != ClusterIdx) { ClusterNbrNbrs[ClusterIdx].AddUnique(NbrNbr); } } } }); };
1385 Объявляет — TArray<FVector3f> TriNormals;
1386 Объявляет — TArray<FSQEM> VtxSQEMs;
1387 Объявляет — TArray<float> TriAreas, VtxAreas;
1389 Объявляет — const double TotalArea = ComputeVertexAreasAndSQEMs(Mesh, VIDtoWeldVIDFn, TriNormals, TriAreas, VtxSQEMs, VtxAreas);
1392 Если (TotalArea == 0)
1394   Возвращает Result
1397 Записывает в PosErrorWt значение FMath::Clamp(PosErrorWt, 0., 1.)
1398 Объявляет — double NormalErrorWt = 1. - PosErrorWt;
1401 Объявляет — auto GetVertexAvgSquaredError = [&Mesh, &VtxSQEMs, &VtxAreas, this, NormalErrorWt](int32 VID, const FSphere& Sphere) -> double { FVector3d V = Mesh.GetVertex(VID); double PosErr = (V - Sphere.Center).Length() - Sphere.W; double PosErrContrib = PosErr * PosErr * PosErrorWt; double NormalErrContrib = VtxAreas[VID] > 0 ? NormalErrorWt * VtxSQEMs[VID].Eval(Sphere) / VtxAreas[VID] : 0.; return PosErrContrib + NormalErrContrib; };
1411 Объявляет — auto GetVertexAvgSquaredError_NoSQEM = [&Mesh, this, &VtxAreas, &TriNormals, &TriAreas, &VIDtoTIDs, NormalErrorWt] (int32 VID, const FSphere& Sphere) -> double { FVector3d V = Mesh.GetVertex(VID); double PosErr = (V - Sphere.Center).Length() - Sphere.W; double TotalErr = PosErr * PosErr * PosErrorWt; double AreaSum = VtxAreas[VID]; if (AreaSum > 0) { double NormalErrContrib = 0; for (int32 TID : VIDtoTIDs[VID]) { FVector3d N = (FVector3d)TriNormals[TID]; double SignedDist = N.Dot(V - Sphere.Center) - Sphere.W; NormalErrContrib += TriAreas[TID] * SignedDist * SignedDist; } TotalErr += NormalErrorWt * NormalErrContrib / AreaSum; } return TotalErr; };
1433 Объявляет — double LastAvgError = FMathd::MaxReal;
1434 Объявляет — const double MinClusterErrorToSplitSq = MinClusterErrorToSplit * MinClusterErrorToSplit;
1438 Объявляет — auto AssignVertexCluster = [&Result, &Mesh, &VertexState, &GetVertexAvgSquaredError, this, &FullPassesToUpdateCluster](int32 VID) { if (VertexState[VID] == EVertexState::Skip) { return; } int32 OrigCluster = Result.VIDtoClusterIndex[VID]; double BestErr = GetVertexAvgSquaredError(VID, Result.Spheres[0]); int32 BestSphere = 0; for (int32 ClusterIdx = 1; ClusterIdx < Result.Spheres.Num(); ++ClusterIdx) { double Err = GetVertexAvgSquaredError(VID, Result.Spheres[ClusterIdx]); if (Err < BestErr) { BestErr = Err; BestSphere = ClusterIdx; } } if (BestSphere != OrigCluster) { FullPassesToUpdateCluster[BestSphere] = OptimizeSpheresForIterationsPostClusterChange; if (OrigCluster != INDEX_NONE) { FullPassesToUpdateCluster[OrigCluster] = OptimizeSpheresForIterationsPostClusterChange; } } Result.VIDtoClusterIndex[VID] = BestSphere; };
1470 Объявляет — auto AssignVertexCluster_LocalSearch = [&Result, &Mesh, &VertexState, &GetVertexAvgSquaredError, this, &FullPassesToUpdateCluster, &ClusterNbrNbrs, &AssignVertexCluster](int32 VID) { checkSlow(ClusterNbrNbrs.Num() == Result.Spheres.Num()); if (VertexState[VID] == EVertexState::Skip) { return; } int32 OrigCluster = Result.VIDtoClusterIndex[VID]; // fall back to full search for unassigned or isolated clusters if (OrigCluster == INDEX_NONE || ClusterNbrNbrs[OrigCluster].IsEmpty()) { AssignVertexCluster(VID); return; } double BestErr = GetVertexAvgSquaredError(VID, Result.Spheres[OrigCluster]); int32 BestSphere = OrigCluster; for (int32 ClusterIdx : ClusterNbrNbrs[OrigCluster]) { double Err = GetVertexAvgSquaredError(VID, Result.Spheres[ClusterIdx]); if (Err < BestErr) { BestErr = Err; BestSphere = ClusterIdx; } } if (BestSphere != OrigCluster) { FullPassesToUpdateCluster[BestSphere] = OptimizeSpheresForIterationsPostClusterChange; if (OrigCluster != INDEX_NONE) { FullPassesToUpdateCluster[OrigCluster] = OptimizeSpheresForIterationsPostClusterChange; } } Result.VIDtoClusterIndex[VID] = BestSphere; };
1509 Объявляет — auto UpdateClusterAssignments = [&FullPassesToUpdateCluster, &Result, &Mesh, &AssignVertexCluster_LocalSearch, &AssignVertexCluster, &VIDtoWeldVIDFn, &BuildClusterNbrNbrs, this] (bool bStaleClusterNeighbors) { ensure(FullPassesToUpdateCluster.Num() == Result.Spheres.Num()); if (UseLocalClusterVertexReassignmentAtClusterCount >= 0 && Result.Spheres.Num() > UseLocalClusterVertexReassignmentAtClusterCount) { if (bStaleClusterNeighbors) { Result.ComputeClusterNeighbors(Mesh, VIDtoWeldVIDFn); } BuildClusterNbrNbrs(); ParallelFor(Mesh.MaxVertexID(), [&AssignVertexCluster_LocalSearch](int32 VID) { AssignVertexCluster_LocalSearch(VID); }); } else { ParallelFor(Mesh.MaxVertexID(), [&AssignVertexCluster](int32 VID) { AssignVertexCluster(VID); }); } };
1532 Объявляет — auto UpdateMaxError = [&VertexState, &AddedVertexSphere, &Result, &MaxErrInCluster, &MaxErrVertInCluster, &GetVertexAvgSquaredError] (int32 VID, double ErrorScaleFactor = 1., double ForcedMinError = 0.) { // Note this is skipping the vertices that have no associated sphere, // since we are looking for a high-error vertex that we can add a corresponding sphere for if (VertexState[VID] != EVertexState::Valid) { return; } // Heuristically, we only add the medial sphere of a given vertex once, to help the algorithm avoid 'fixating' on // single bad vertices and to avoid e.g. cases where the same vertex's medial sphere could be repeatedly added and removed.
			// This may not always be ideal, as the optimization could shift spheres s.t. we would want to re-add a vertex's medial sphere. // TODO: consider exposing this as a parameter, and/or revisiting the effect of this parameter across more inputs. constexpr bool bNeverReAddVertexMedialSpheres = true; if (bNeverReAddVertexMedialSpheres && AddedVertexSphere[VID]) { return; } int32 ClusterIdx = Result.VIDtoClusterIndex[VID]; double VtxErr = FMath::Max(ForcedMinError, GetVertexAvgSquaredError(VID, Result.Spheres[ClusterIdx]) * ErrorScaleFactor); if (VtxErr > MaxErrInCluster[ClusterIdx]) { MaxErrInCluster[ClusterIdx] = VtxErr; MaxErrVertInCluster[ClusterIdx] = VID; } };
1560 Объявляет — const FAxisAlignedBox3d MaxCenterBounds = MeshBVH.GetBoundingBox();
1561 Объявляет — const double MaxRadius = MaxCenterBounds.MaxDim();
1563 Объявляет — int32 ItersWithoutIncrease = 0;
1564 Объявляет — bool bHasSurfaceIntersections = false;
1565 Цикл с условием — while (Result.Spheres.Num() < MaxSpheres)
1567   Объявляет — int32 LastNumSpheres = Result.Spheres.Num();
1569   Вызывает MaxErrInCluster.Reset()
1569   Вызывает MaxErrInCluster.SetNumZeroed(Result.Spheres.Num())
1570   Вызывает HasSplitNbr.Reset()
1570   Вызывает HasSplitNbr.SetNumZeroed(Result.Spheres.Num())
1573   Вызывает MaxErrVertInCluster.Init(INDEX_NONE, Result.Spheres.Num())
1575   Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID)
1577     Вызывает UpdateMaxError(VID)
1580   Если (bSplitClustersIfEdgesIntersectSurface)
1582     Вызывает ShouldSplitClusterEdge.SetNum(Result.Spheres.Num())
1583     Цикл — for (int32 Idx = 0; Idx < ShouldSplitClusterEdge.Num(); ++Idx)
1585       Вызывает ShouldSplitClusterEdge[Idx].Reset()
1587     Вызывает ParallelFor(Result.Spheres.Num(), [&Result, &MeshBVH, &ShouldSplitClusterEdge](int32 ClusterIdx) { FVector3d ClusterCenter = Result.Spheres[ClusterIdx].Center; for (int32 NbrIdx : Result.ClusterNeighbors[ClusterIdx]) { if (NbrIdx > ClusterIdx) { FVector3d NbrCenter = Result.Spheres[NbrIdx].Center; FVector3d Dir = NbrCenter - ClusterCenter; double Len = Normalize(Dir); if (Len > 0) { FRay3d Ray(ClusterCenter, Dir); IMeshSpatial::FQueryOptions Options; Options.MaxDistance = Len; if (MeshBVH.FindNearestHitTriangle(Ray, Options) != INDEX_NONE) { ShouldSplitClusterEdge[ClusterIdx].Add(NbrIdx); } } } } })
1610     Записывает в bHasSurfaceIntersections значение false
1611     Цикл — for (int32 Idx = 0; Idx < ShouldSplitClusterEdge.Num(); ++Idx)
1613       Если (!ShouldSplitClusterEdge[Idx].IsEmpty())
1615         Записывает в bHasSurfaceIntersections значение true
1616         Выходит из ближайшего цикла или switch — break;
1619     Если (bHasSurfaceIntersections)
1621       Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); ++TID)
1623         Если (!Mesh.IsTriangle(TID))
1625           Переходит к следующей итерации — continue;
1627         Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
1628         Записывает в Tri.A значение VIDtoWeldVIDFn(Tri.A)
1629         Записывает в Tri.B значение VIDtoWeldVIDFn(Tri.B)
1630         Записывает в Tri.C значение VIDtoWeldVIDFn(Tri.C)
1631         Цикл — for (int32 Prev = 2, Idx = 0; Idx < 3; Prev = Idx++)
1633           Объявляет — FIndex2i EdgeV(Tri[Prev], Tri[Idx]);
1634           Объявляет — FIndex2i EdgeCluster( Result.VIDtoClusterIndex[EdgeV.A], Result.VIDtoClusterIndex[EdgeV.B]);
1637           Если (EdgeCluster.A == EdgeCluster.B || !ensure(EdgeCluster.A != INDEX_NONE && EdgeCluster.B != INDEX_NONE))
1640             Переходит к следующей итерации — continue;
1642           Вызывает EdgeCluster.Sort()
1643           Если (ShouldSplitClusterEdge[EdgeCluster.A].Contains(EdgeCluster.B))
1645             Вызывает UpdateMaxError(EdgeV.A, ErrorScaleNearEdgeSurfaceIntersection, MinClusterErrorToSplitSq + FMathd::ZeroTolerance)
1646             Вызывает UpdateMaxError(EdgeV.B, ErrorScaleNearEdgeSurfaceIntersection, MinClusterErrorToSplitSq + FMathd::ZeroTolerance)
1655   Вызывает ClusterIndicesToSplitHeap.Reset()
1656   Объявляет — auto MaxHeapPred = [&MaxErrInCluster](int32 A, int32 B) -> bool { return MaxErrInCluster[A] > MaxErrInCluster[B]; };
1657   Цикл — for (int32 Idx = 0; Idx < MaxErrInCluster.Num(); ++Idx)
1659     Если (MaxErrInCluster[Idx] > MinClusterErrorToSplitSq)
1661       Вызывает ClusterIndicesToSplitHeap.Add(Idx)
1664   Если (ClusterIndicesToSplitHeap.IsEmpty())
1666     Выходит из ближайшего цикла или switch — break;
1668   Вызывает ClusterIndicesToSplitHeap.Heapify(MaxHeapPred)
1669   Объявляет — int32 NumSplits = 0;
1670   Объявляет — double MinErrorToSplit = MaxErrInCluster[ClusterIndicesToSplitHeap.HeapTop()] * MinFractionOfMaxErrorToSplit;
1671   Объявляет — int32 MaxNumSplits = FMath::Max(MaxSplitPerIteration, FMath::CeilToInt32(Result.Spheres.Num() * MaxSplitFractionPerIteration));
1672   Если (MaxNumSplits <= 0)
1674     Записывает в MaxNumSplits значение ClusterIndicesToSplitHeap.Num()
1676   Цикл с условием — while (!ClusterIndicesToSplitHeap.IsEmpty() && NumSplits < MaxNumSplits)
1678     Объявляет — int32 ClusterToSplit;
1679     Вызывает ClusterIndicesToSplitHeap.HeapPop(ClusterToSplit, MaxHeapPred, EAllowShrinking::No)
1680     Если (MaxErrInCluster[ClusterToSplit] < MinErrorToSplit)
1682       Выходит из ближайшего цикла или switch — break;
1684     Если (!HasSplitNbr[ClusterToSplit])
1686       Объявляет — int32 ClusterSourceVID = MaxErrVertInCluster[ClusterToSplit];
1687       Записывает в AddedVertexSphere[ClusterSourceVID] значение true
1688       Объявляет — FSphere ToAdd = VtxMedialSpheres[ClusterSourceVID];
1689       Объявляет — int32 NewClusterIdx = Result.Spheres.Add(ToAdd);
1690       Вызывает FullPassesToUpdateCluster.Emplace(OptimizeSpheresForIterationsPostClusterChange)
1691       Вызывает checkSlow(FullPassesToUpdateCluster.Num() == Result.Spheres.Num())
1692       Операция — NumSplits++
1693       Перебор — for (int32 Nbr : Result.ClusterNeighbors[ClusterToSplit])
1695         Записывает в HasSplitNbr[Nbr] значение true
1699       Вызывает Result.ClusterNeighbors[ClusterToSplit].Add(NewClusterIdx)
1700       Вызывает Result.ClusterNeighbors.Emplace_GetRef().Add(ClusterToSplit)
1701       Вызывает check(Result.ClusterNeighbors.Num() == Result.Spheres.Num())
1706   Если (LastNumSpheres == Result.Spheres.Num())
1708     Выходит из ближайшего цикла или switch — break;
1711   Вызывает UpdateClusterAssignments(false /*bStaleClusterNeighbors, neighbors are already updated above so aren't stale here*/)
1715   Вызывает UpdateClusterSize(Mesh, Result, ClusterSize)
1716   Вызывает RemoveSmallClusters(Result, ClusterSize, RemapClusters, FullPassesToUpdateCluster, AssignVertexCluster)
1720   Если (Result.Spheres.Num() > LastNumSpheres)
1722     Записывает в ItersWithoutIncrease значение 0
1724   Иначе
1726     Операция — ItersWithoutIncrease++
1733   Вызывает ClusterVertStarts.Reset()
1733   Вызывает ClusterVertStarts.SetNumZeroed(Result.Spheres.Num())
1734   Вызывает ClustersToUpdate.Reset()
1735   Цикл — for (int32 ClusterIdx = 0, ClusterStart = 0; ClusterIdx < Result.Spheres.Num(); ++ClusterIdx)
1737     Если (FullPassesToUpdateCluster[ClusterIdx] > 0)
1739       Вызывает ClustersToUpdate.Add(ClusterIdx)
1740       Записывает в ClusterVertStarts[ClusterIdx] значение ClusterStart
1741       Обновляет ClusterStart операцией += с ClusterSize[ClusterIdx]
1742       Записывает в ClusterSize[ClusterIdx] значение 0
1746   Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID)
1748     Объявляет — int32 ClusterIdx = Result.VIDtoClusterIndex[VID];
1749     Если (ClusterIdx != INDEX_NONE && FullPassesToUpdateCluster[ClusterIdx])
1751       Записывает в VertsByCluster[ClusterVertStarts[ClusterIdx] + ClusterSize[ClusterIdx]++] значение VID
1756   Вызывает ParallelFor(ClustersToUpdate.Num(), [this, &MeshBVH, &MeshFWTree, &Mesh, &Result, &VIDtoTIDs, &TriAreas, &TriNormals, InitialRadius, &MaxCenterBounds, MaxRadius, &FullPassesToUpdateCluster, &ClustersToUpdate, &VtxSQEMs, &ClusterVertStarts, &ClusterSize, &VertsByCluster, NormalErrorWt](int32 ClustersToUpdateIdx) { int32 ClusterIdx = ClustersToUpdate[ClustersToUpdateIdx]; if (!ensure(FullPassesToUpdateCluster[ClusterIdx] > 0)) { return; } // optimization is not reliable if the cluster has very few vertices; better to leave the sphere as-is if (ClusterSize[ClusterIdx] < FMath::Max(2, MinClusterSizeToOptimize)) { return; } // the plane-error part of A is just an area-weighted outer product of [N 1] with itself, same as for the SQEM metric, // and doesn't depend on the sphere parameters, so we can compute it once outside of the newton iterations
				FEigMat4 A_SQEM = FEigMat4::Zero();
				for (int32 Idx = ClusterVertStarts[ClusterIdx], EndIdx = ClusterVertStarts[ClusterIdx] + ClusterSize[ClusterIdx]; Idx < EndIdx; ++Idx)
				{
					int32 VID = VertsByCluster[Idx];
					A_SQEM += VtxSQEMs[VID].A;
				}
				A_SQEM *= NormalErrorWt;
				for (int32 Iter = 0; Iter < MaxGaussNewtonIterations; ++Iter)
				{
					FEigMat4 A = FEigMat4::Zero();
					FEigVec4 B = FEigVec4::Zero();
					for (int32 Idx = ClusterVertStarts[ClusterIdx], EndIdx = ClusterVertStarts[ClusterIdx] + ClusterSize[ClusterIdx]; Idx < EndIdx; ++Idx)
					{
						int32 VID = VertsByCluster[Idx];
						checkSlow(Result.VIDtoClusterIndex[VID] == ClusterIdx);
						FVector3d VertPos = Mesh.GetVertex(VID);
						double AreaSum = 0;
						for (int32 TID : VIDtoTIDs[VID])
						{
							double AreaWt = (double)TriAreas[TID];
							AreaSum += AreaWt;
							FVector3d TriNormal = (FVector3d)TriNormals[TID];
							FEigVec4 N_1(TriNormal.X, TriNormal.Y, TriNormal.Z, 1.);
							// Plane-error contribution to A added below via A_SQEM
							B += N_1 * (NormalErrorWt * AreaWt * ((VertPos - Result.Spheres[ClusterIdx].Center).Dot((FVector3d)TriNormal) - Result.Spheres[ClusterIdx].W));
						}
						FVector3d FromCenterDir = (VertPos - Result.Spheres[ClusterIdx].Center);
						double FromCenterDist = Normalize(FromCenterDir);
						FEigVec4 D_1(FromCenterDir.X, FromCenterDir.Y, FromCenterDir.Z, 1.);
						A += D_1 * (D_1.transpose() * (AreaSum * PosErrorWt));
						B += D_1 * ((AreaSum * PosErrorWt) * (FromCenterDist - Result.Spheres[ClusterIdx].W));
					}
					A += A_SQEM;
					FEigVec4 Delta = A.ldlt().solve(B);
					if (!Delta.hasNaN())
					{
						FVector3d NewCenter = Result.Spheres[ClusterIdx].Center + FVector3d(Delta[0], Delta[1], Delta[2]);
						double NewRadius = Result.Spheres[ClusterIdx].W + Delta[3];
						
						// if the optimization starts sending the sphere off to a tiny/negative radius, a huge size or outside the input shape bounds, bail out of the optimization
						if (NewRadius <= UE_DOUBLE_SMALL_NUMBER || NewRadius > MaxRadius || !MaxCenterBounds.Contains(NewCenter))
						{
							break;
						}

						Result.Spheres[ClusterIdx].Center = NewCenter;
						Result.Spheres[ClusterIdx].W = NewRadius;

						if (Delta.squaredNorm() < GaussNewtonConvergenceThreshold * GaussNewtonConvergenceThreshold)
						{
							break;
						}
					}
					else // solve failed, stop running the optimization
					{
						break;
					}
				}
				// Project the optimized sphere to a medial sphere, via shrinking
				ShrinkMedial.Project(MeshBVH, Result.Spheres[ClusterIdx], InitialRadius, MeshFWTree);

				// Decrement the UpdatedCluster counter, so we can stop updating clusters that haven't changed recently if (--FullPassesToUpdateCluster[ClusterIdx] < 0) { FullPassesToUpdateCluster[ClusterIdx] = 0; } }, EParallelForFlags::Unbalanced)
1841   Вызывает UpdateClusterAssignments(true /*bStaleClusterNeighbors, they can be stale here b/c e.g. clusters could be deleted above*/)
1844   Вызывает Result.ComputeClusterNeighbors(Mesh, VIDtoWeldVIDFn)
1845   Если (ItersWithoutIncrease > 3)
1847     Выходит из ближайшего цикла или switch — break;
1854 Вызывает UpdateClusterAssignments(true /*bStaleClusterNeighbors*/)
1855 Вызывает UpdateClusterSize(Mesh, Result, ClusterSize)
1856 Вызывает RemoveSmallClusters(Result, ClusterSize, RemapClusters, FullPassesToUpdateCluster, AssignVertexCluster)
1857 Вызывает Result.ComputeClusterNeighbors(Mesh, VIDtoWeldVIDFn)
1858 Вызывает Result.ComputeClusterTriangles(Mesh, VIDtoWeldVIDFn)
1861 Цикл — for (int32 VID = 0; VID < Result.VIDtoClusterIndex.Num(); ++VID)
1863   Если (Result.VIDtoClusterIndex[VID] == INDEX_NONE)
1865     Объявляет — int32 WeldVID = VIDtoWeldVIDFn(VID);
1866     Если (Result.VIDtoClusterIndex.IsValidIndex(WeldVID) && WeldVID != VID)
1868       Записывает в Result.VIDtoClusterIndex[VID] значение Result.VIDtoClusterIndex[WeldVID]
1873 Если (Simplifier.IsSet())
1875   Вызывает SkeletonSimplify(*Simplifier, Result, MeshBVH, VtxSQEMs, VtxAreas)
1878 Возвращает Result
```

<a id="sym-640443"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1502

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1285 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1502(int32 VID)
```

Лямбда AST · строки 1285–1294

```
1283 Захват лямбды — [&MeshBVH, &Mesh, &VIDtoWeldVIDFn, &VIDtoNbrVIDs, this, &VtxMedialSpheres, &VertexState, InitialRadius, FailedMedialSphereThreshold, &GetVertexNormal]
1286 Если (Mesh.IsVertex(VID) && VIDtoWeldVIDFn(VID) == VID && !VIDtoNbrVIDs[VID].IsEmpty())
1288   Объявляет — double LocalFindRadius = InitialRadius;
1289   Объявляет — FVector3d P = Mesh.GetVertex(VID), N = GetVertexNormal(VID);
1290   Объявляет — bool bHotStart = ShrinkMedial.FindLocalMinCurvatureRadius(Mesh, P, N, VIDtoNbrVIDs[VID], LocalFindRadius);
1291   Записывает в VtxMedialSpheres[VID] значение ShrinkMedial.FindWithImplicitWeld(MeshBVH, VID, VIDtoWeldVIDFn, P, N, bHotStart, LocalFindRadius)
1292   Записывает в VertexState[VID] значение VtxMedialSpheres[VID].W > FailedMedialSphereThreshold ? EVertexState::Valid : EVertexState::NoMedialSphere
```

<a id="sym-640444"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1602

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1346 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1602(const MeshType& Mesh, FMedialSkeleton& Result, TArray<int32>& OutClusterSize)
```

Лямбда AST · строки 1346–1357

```
1345 Захват лямбды — []
1347 Вызывает OutClusterSize.Reset()
1347 Вызывает OutClusterSize.SetNumZeroed(Result.Spheres.Num())
1348 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); ++VID)
1351   Объявляет — int32 ClusterIdx = Result.VIDtoClusterIndex[VID];
1352   Если (ClusterIdx != INDEX_NONE)
1354     Операция — OutClusterSize[ClusterIdx]++
```

<a id="sym-640445"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1702

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1361 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1702()
```

Лямбда AST · строки 1361–1382

```
1360 Захват лямбды — [&Result, &ClusterNbrNbrs]
1362 Вызывает ClusterNbrNbrs.Reset()
1362 Вызывает ClusterNbrNbrs.SetNum(Result.Spheres.Num())
1364 Если (!ensure(Result.Spheres.Num() == Result.ClusterNeighbors.Num()))
1366   Завершает вызов без значения
1368 Вызывает ParallelFor(Result.Spheres.Num(), [&Result, &ClusterNbrNbrs](int32 ClusterIdx) { ClusterNbrNbrs[ClusterIdx].Append(Result.ClusterNeighbors[ClusterIdx]); for (int32 Nbr : Result.ClusterNeighbors[ClusterIdx]) { for (int32 NbrNbr : Result.ClusterNeighbors[Nbr]) { if (NbrNbr != ClusterIdx) { ClusterNbrNbrs[ClusterIdx].AddUnique(NbrNbr); } } } })
```

<a id="sym-640446"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1702::__anone893616c1802

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1369 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1702::__anone893616c1802(int32 ClusterIdx)
```

Лямбда AST · строки 1369–1381

```
1368 Захват лямбды — [&Result, &ClusterNbrNbrs]
1370 Вызывает ClusterNbrNbrs[ClusterIdx].Append(Result.ClusterNeighbors[ClusterIdx])
1371 Перебор — for (int32 Nbr : Result.ClusterNeighbors[ClusterIdx])
1373   Перебор — for (int32 NbrNbr : Result.ClusterNeighbors[Nbr])
1375     Если (NbrNbr != ClusterIdx)
1377       Вызывает ClusterNbrNbrs[ClusterIdx].AddUnique(NbrNbr)
```

<a id="sym-640447"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1902

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1402 · function

```
double UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1902(int32 VID, const FSphere& Sphere)
```

Лямбда AST · строки 1402–1408

```
1401 Захват лямбды — [&Mesh, &VtxSQEMs, &VtxAreas, this, NormalErrorWt]
1403 Объявляет — FVector3d V = Mesh.GetVertex(VID);
1404 Объявляет — double PosErr = (V - Sphere.Center).Length() - Sphere.W;
1405 Объявляет — double PosErrContrib = PosErr * PosErr * PosErrorWt;
1406 Объявляет — double NormalErrContrib = VtxAreas[VID] > 0 ? NormalErrorWt * VtxSQEMs[VID].Eval(Sphere) / VtxAreas[VID] : 0.;
1407 Возвращает PosErrContrib + NormalErrContrib
```

<a id="sym-640448"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1a02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1414 · function

```
double UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1a02(int32 VID, const FSphere& Sphere)
```

Лямбда AST · строки 1414–1431

```
1412 Захват лямбды — [&Mesh, this, &VtxAreas, &TriNormals, &TriAreas, &VIDtoTIDs, NormalErrorWt]
1415 Объявляет — FVector3d V = Mesh.GetVertex(VID);
1416 Объявляет — double PosErr = (V - Sphere.Center).Length() - Sphere.W;
1417 Объявляет — double TotalErr = PosErr * PosErr * PosErrorWt;
1418 Объявляет — double AreaSum = VtxAreas[VID];
1419 Если (AreaSum > 0)
1421   Объявляет — double NormalErrContrib = 0;
1422   Перебор — for (int32 TID : VIDtoTIDs[VID])
1424     Объявляет — FVector3d N = (FVector3d)TriNormals[TID];
1425     Объявляет — double SignedDist = N.Dot(V - Sphere.Center) - Sphere.W;
1426     Обновляет NormalErrContrib операцией += с TriAreas[TID] * SignedDist * SignedDist
1428   Обновляет TotalErr операцией += с NormalErrorWt * NormalErrContrib / AreaSum
1430 Возвращает TotalErr
```

<a id="sym-640449"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1b02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1439 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1b02(int32 VID)
```

Лямбда AST · строки 1439–1467

```
1438 Захват лямбды — [&Result, &Mesh, &VertexState, &GetVertexAvgSquaredError, this, &FullPassesToUpdateCluster]
1440 Если (VertexState[VID] == EVertexState::Skip)
1442   Завершает вызов без значения
1445 Объявляет — int32 OrigCluster = Result.VIDtoClusterIndex[VID];
1447 Объявляет — double BestErr = GetVertexAvgSquaredError(VID, Result.Spheres[0]);
1448 Объявляет — int32 BestSphere = 0;
1449 Цикл — for (int32 ClusterIdx = 1; ClusterIdx < Result.Spheres.Num(); ++ClusterIdx)
1451   Объявляет — double Err = GetVertexAvgSquaredError(VID, Result.Spheres[ClusterIdx]);
1452   Если (Err < BestErr)
1454     Записывает в BestErr значение Err
1455     Записывает в BestSphere значение ClusterIdx
1458 Если (BestSphere != OrigCluster)
1460   Записывает в FullPassesToUpdateCluster[BestSphere] значение OptimizeSpheresForIterationsPostClusterChange
1461   Если (OrigCluster != INDEX_NONE)
1463     Записывает в FullPassesToUpdateCluster[OrigCluster] значение OptimizeSpheresForIterationsPostClusterChange
1466 Записывает в Result.VIDtoClusterIndex[VID] значение BestSphere
```

<a id="sym-640450"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1c02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1471 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1c02(int32 VID)
```

Лямбда AST · строки 1471–1506

```
1470 Захват лямбды — [&Result, &Mesh, &VertexState, &GetVertexAvgSquaredError, this, &FullPassesToUpdateCluster, &ClusterNbrNbrs, &AssignVertexCluster]
1472 Вызывает checkSlow(ClusterNbrNbrs.Num() == Result.Spheres.Num())
1473 Если (VertexState[VID] == EVertexState::Skip)
1475   Завершает вызов без значения
1478 Объявляет — int32 OrigCluster = Result.VIDtoClusterIndex[VID];
1480 Если (OrigCluster == INDEX_NONE || ClusterNbrNbrs[OrigCluster].IsEmpty())
1482   Вызывает AssignVertexCluster(VID)
1483   Завершает вызов без значения
1486 Объявляет — double BestErr = GetVertexAvgSquaredError(VID, Result.Spheres[OrigCluster]);
1487 Объявляет — int32 BestSphere = OrigCluster;
1488 Перебор — for (int32 ClusterIdx : ClusterNbrNbrs[OrigCluster])
1490   Объявляет — double Err = GetVertexAvgSquaredError(VID, Result.Spheres[ClusterIdx]);
1491   Если (Err < BestErr)
1493     Записывает в BestErr значение Err
1494     Записывает в BestSphere значение ClusterIdx
1497 Если (BestSphere != OrigCluster)
1499   Записывает в FullPassesToUpdateCluster[BestSphere] значение OptimizeSpheresForIterationsPostClusterChange
1500   Если (OrigCluster != INDEX_NONE)
1502     Записывает в FullPassesToUpdateCluster[OrigCluster] значение OptimizeSpheresForIterationsPostClusterChange
1505 Записывает в Result.VIDtoClusterIndex[VID] значение BestSphere
```

<a id="sym-640451"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1d02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1512 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1d02(bool bStaleClusterNeighbors)
```

Лямбда AST · строки 1512–1527

```
1510 Захват лямбды — [&FullPassesToUpdateCluster, &Result, &Mesh, &AssignVertexCluster_LocalSearch, &AssignVertexCluster, &VIDtoWeldVIDFn, &BuildClusterNbrNbrs, this]
1513 Вызывает ensure(FullPassesToUpdateCluster.Num() == Result.Spheres.Num())
1514 Если (UseLocalClusterVertexReassignmentAtClusterCount >= 0 && Result.Spheres.Num() > UseLocalClusterVertexReassignmentAtClusterCount)
1516   Если (bStaleClusterNeighbors)
1518     Вызывает Result.ComputeClusterNeighbors(Mesh, VIDtoWeldVIDFn)
1520   Вызывает BuildClusterNbrNbrs()
1521   Вызывает ParallelFor(Mesh.MaxVertexID(), [&AssignVertexCluster_LocalSearch](int32 VID) { AssignVertexCluster_LocalSearch(VID); })
1523 Иначе
1525   Вызывает ParallelFor(Mesh.MaxVertexID(), [&AssignVertexCluster](int32 VID) { AssignVertexCluster(VID); })
```

<a id="sym-640452"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1d02::__anone893616c1e02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1521 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1d02::__anone893616c1e02(int32 VID)
```

Лямбда AST · строки 1521–1521

```
1521 Захват лямбды — [&AssignVertexCluster_LocalSearch]
1521 Вызывает AssignVertexCluster_LocalSearch(VID)
```

<a id="sym-640453"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1d02::__anone893616c1f02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1525 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c1d02::__anone893616c1f02(int32 VID)
```

Лямбда AST · строки 1525–1525

```
1525 Захват лямбды — [&AssignVertexCluster]
1525 Вызывает AssignVertexCluster(VID)
```

<a id="sym-640454"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2002

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1535 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2002(int32 VID, double ErrorScaleFactor = 1., double ForcedMinError = 0.)
```

Лямбда AST · строки 1535–1558

```
1533 Захват лямбды — [&VertexState, &AddedVertexSphere, &Result, &MaxErrInCluster, &MaxErrVertInCluster, &GetVertexAvgSquaredError]
1538 Если (VertexState[VID] != EVertexState::Valid)
1540   Завершает вызов без значения
1546 Объявляет — constexpr bool bNeverReAddVertexMedialSpheres = true;
1547 Если (bNeverReAddVertexMedialSpheres && AddedVertexSphere[VID])
1549   Завершает вызов без значения
1551 Объявляет — int32 ClusterIdx = Result.VIDtoClusterIndex[VID];
1552 Объявляет — double VtxErr = FMath::Max(ForcedMinError, GetVertexAvgSquaredError(VID, Result.Spheres[ClusterIdx]) * ErrorScaleFactor);
1553 Если (VtxErr > MaxErrInCluster[ClusterIdx])
1555   Записывает в MaxErrInCluster[ClusterIdx] значение VtxErr
1556   Записывает в MaxErrVertInCluster[ClusterIdx] значение VID
```

<a id="sym-640455"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1588 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2102(int32 ClusterIdx)
```

Лямбда AST · строки 1588–1609

```
1587 Захват лямбды — [&Result, &MeshBVH, &ShouldSplitClusterEdge]
1589 Объявляет — FVector3d ClusterCenter = Result.Spheres[ClusterIdx].Center;
1590 Перебор — for (int32 NbrIdx : Result.ClusterNeighbors[ClusterIdx])
1592   Если (NbrIdx > ClusterIdx)
1594     Объявляет — FVector3d NbrCenter = Result.Spheres[NbrIdx].Center;
1595     Объявляет — FVector3d Dir = NbrCenter - ClusterCenter;
1596     Объявляет — double Len = Normalize(Dir);
1597     Если (Len > 0)
1599       Объявляет — FRay3d Ray(ClusterCenter, Dir);
1600       Объявляет — IMeshSpatial::FQueryOptions Options;
1601       Записывает в Options.MaxDistance значение Len
1602       Если (MeshBVH.FindNearestHitTriangle(Ray, Options) != INDEX_NONE)
1604         Вызывает ShouldSplitClusterEdge[ClusterIdx].Add(NbrIdx)
```

<a id="sym-640456"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1656 · function

```
bool UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2202(int32 A, int32 B)
```

Лямбда AST · строки 1656–1656

```
1656 Захват лямбды — [&MaxErrInCluster]
1656 Возвращает MaxErrInCluster[A] > MaxErrInCluster[B]
```

<a id="sym-640457"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1759 · function

```
UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2302(int32 ClustersToUpdateIdx)
```

Лямбда AST · строки 1759–1839

```
1757 Захват лямбды — [this, &MeshBVH, &MeshFWTree, &Mesh, &Result, &VIDtoTIDs, &TriAreas, &TriNormals, InitialRadius, &MaxCenterBounds, MaxRadius, &FullPassesToUpdateCluster, &ClustersToUpdate, &VtxSQEMs, &ClusterVertStarts, &ClusterSize, &VertsByCluster, NormalErrorWt]
1760 Объявляет — int32 ClusterIdx = ClustersToUpdate[ClustersToUpdateIdx];
1761 Если (!ensure(FullPassesToUpdateCluster[ClusterIdx] > 0))
1763   Завершает вызов без значения
1767 Если (ClusterSize[ClusterIdx] < FMath::Max(2, MinClusterSizeToOptimize))
1769   Завершает вызов без значения
1773 Объявляет — FEigMat4 A_SQEM = FEigMat4::Zero();
1774 Цикл — for (int32 Idx = ClusterVertStarts[ClusterIdx], EndIdx = ClusterVertStarts[ClusterIdx] + ClusterSize[ClusterIdx]; Idx < EndIdx; ++Idx)
1776   Объявляет — int32 VID = VertsByCluster[Idx];
1777   Обновляет A_SQEM операцией += с VtxSQEMs[VID].A
1779 Обновляет A_SQEM операцией *= с NormalErrorWt
1780 Цикл — for (int32 Iter = 0; Iter < MaxGaussNewtonIterations; ++Iter)
1782   Объявляет — FEigMat4 A = FEigMat4::Zero();
1783   Объявляет — FEigVec4 B = FEigVec4::Zero();
1784   Цикл — for (int32 Idx = ClusterVertStarts[ClusterIdx], EndIdx = ClusterVertStarts[ClusterIdx] + ClusterSize[ClusterIdx]; Idx < EndIdx; ++Idx)
1786     Объявляет — int32 VID = VertsByCluster[Idx];
1787     Вызывает checkSlow(Result.VIDtoClusterIndex[VID] == ClusterIdx)
1788     Объявляет — FVector3d VertPos = Mesh.GetVertex(VID);
1789     Объявляет — double AreaSum = 0;
1790     Перебор — for (int32 TID : VIDtoTIDs[VID])
1792       Объявляет — double AreaWt = (double)TriAreas[TID];
1793       Обновляет AreaSum операцией += с AreaWt
1794       Объявляет — FVector3d TriNormal = (FVector3d)TriNormals[TID];
1795       Объявляет — FEigVec4 N_1(TriNormal.X, TriNormal.Y, TriNormal.Z, 1.);
1797       Обновляет B операцией += с N_1 * (NormalErrorWt * AreaWt * ((VertPos - Result.Spheres[ClusterIdx].Center).Dot((FVector3d)TriNormal) - Result.Spheres[ClusterIdx].W))
1799     Объявляет — FVector3d FromCenterDir = (VertPos - Result.Spheres[ClusterIdx].Center);
1800     Объявляет — double FromCenterDist = Normalize(FromCenterDir);
1801     Объявляет — FEigVec4 D_1(FromCenterDir.X, FromCenterDir.Y, FromCenterDir.Z, 1.);
1802     Обновляет A операцией += с D_1 * (D_1.transpose() * (AreaSum * PosErrorWt))
1803     Обновляет B операцией += с D_1 * ((AreaSum * PosErrorWt) * (FromCenterDist - Result.Spheres[ClusterIdx].W))
1805   Обновляет A операцией += с A_SQEM
1806   Объявляет — FEigVec4 Delta = A.ldlt().solve(B);
1807   Если (!Delta.hasNaN())
1809     Объявляет — FVector3d NewCenter = Result.Spheres[ClusterIdx].Center + FVector3d(Delta[0], Delta[1], Delta[2]);
1810     Объявляет — double NewRadius = Result.Spheres[ClusterIdx].W + Delta[3];
1813     Если (NewRadius <= UE_DOUBLE_SMALL_NUMBER || NewRadius > MaxRadius || !MaxCenterBounds.Contains(NewCenter))
1815       Выходит из ближайшего цикла или switch — break;
1818     Записывает в Result.Spheres[ClusterIdx].Center значение NewCenter
1819     Записывает в Result.Spheres[ClusterIdx].W значение NewRadius
1821     Если (Delta.squaredNorm() < GaussNewtonConvergenceThreshold * GaussNewtonConvergenceThreshold)
1823       Выходит из ближайшего цикла или switch — break;
1826   Иначе
1828     Выходит из ближайшего цикла или switch — break;
1832 Вызывает ShrinkMedial.Project(MeshBVH, Result.Spheres[ClusterIdx], InitialRadius, MeshFWTree)
1835 Если (--FullPassesToUpdateCluster[ClusterIdx] < 0)
1837   Записывает в FullPassesToUpdateCluster[ClusterIdx] значение 0
```

<a id="sym-640458"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1882 · function

```
FMedialSkeleton UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton(const TMeshAABBTree3<MeshType> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold,const TFastWindingTree<MeshType> * MeshFWTree)
```

AST · строки 1882–1901

```
1884 Объявляет — using namespace MeshMedialAxisSamplingLocals;
1885 Объявляет — const MeshType& Mesh = *MeshBVH.GetMesh();
1887 Объявляет — TArray<FVector3f> Normals;
1888 Вызывает Normals.SetNumUninitialized(Mesh.MaxVertexID())
1889 Объявляет — auto NormalFn = [&Normals](int32 VID) -> FVector3d { return (FVector3d)Normals[VID]; };
1890 Объявляет — TArray<int32> WeldIdx = ComputeWeldIdx(Mesh, OptionalBoundaryVertexFilter, ImplicitVertexNormalWeldThreshold);
1891 Если (WeldIdx.IsEmpty())
1893   Вызывает MeshNormals::ComputeVertexNormals(Mesh, Normals)
1894   Возвращает ComputeSkeleton(MeshBVH, NormalFn, [](int32 VID)->int32 {return VID;}, MeshFWTree)
1896 Иначе
1898   Вызывает MeshNormals::ComputeWeldedVertexNormals(Mesh, [&WeldIdx](int32 VID)->int32 {return WeldIdx[VID];}, Normals)
1899   Возвращает ComputeSkeleton(MeshBVH, NormalFn, [&WeldIdx](int32 VID)->int32 {return WeldIdx[VID];}, MeshFWTree)
```

<a id="sym-640459"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1889 · function

```
FVector3d UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2402(int32 VID)
```

Лямбда AST · строки 1889–1889

```
1889 Захват лямбды — [&Normals]
1889 Возвращает (FVector3d)Normals[VID]
```

<a id="sym-640460"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2502

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1894 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2502(int32 VID)
```

Лямбда AST · строки 1894–1894

```
1894 Захват лямбды — []
1894 Возвращает VID
```

<a id="sym-640461"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2602

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1898 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2602(int32 VID)
```

Лямбда AST · строки 1898–1898

```
1898 Захват лямбды — [&WeldIdx]
1898 Возвращает WeldIdx[VID]
```

<a id="sym-640462"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2702

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1899 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton::__anone893616c2702(int32 VID)
```

Лямбда AST · строки 1899–1899

```
1899 Захват лямбды — [&WeldIdx]
1899 Возвращает WeldIdx[VID]
```

<a id="sym-640463"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1904 · function

```
void UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify(FMedialSkeleton & Skeleton,const TMeshAABBTree3<MeshType> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn)
```

AST · строки 1904–1922

```
1910 Объявляет — using namespace MeshMedialAxisSamplingLocals;
1911 Объявляет — const MeshType& Mesh = *MeshBVH.GetMesh();
1912 Если (!ensure(Skeleton.IsCompatibleWithMesh(Mesh)))
1914   Завершает вызов без значения
1916 Объявляет — TArray<FVector3f> TriNormals;
1917 Объявляет — TArray<float> TriAreas;
1918 Объявляет — TArray<FSQEM> VtxSQEMs;
1919 Объявляет — TArray<float> VtxAreas;
1920 Вызывает ComputeVertexAreasAndSQEMs(Mesh, VIDtoWeldVIDFn, TriNormals, TriAreas, VtxSQEMs, VtxAreas)
1921 Вызывает SkeletonSimplify(*this, Skeleton, MeshBVH, VtxSQEMs, VtxAreas)
```

<a id="sym-640464"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1925 · function

```
void UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify(FMedialSkeleton & Skeleton,const TMeshAABBTree3<MeshType> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold)
```

AST · строки 1925–1951

```
1931 Объявляет — using namespace MeshMedialAxisSamplingLocals;
1932 Объявляет — const MeshType& Mesh = *MeshBVH.GetMesh();
1933 Если (!ensure(Skeleton.IsCompatibleWithMesh(Mesh)))
1935   Завершает вызов без значения
1937 Объявляет — TArray<FVector3f> Normals;
1938 Вызывает Normals.SetNumUninitialized(Mesh.MaxVertexID())
1939 Объявляет — auto NormalFn = [&Normals](int32 VID) -> FVector3d { return (FVector3d)Normals[VID]; };
1940 Объявляет — TArray<int32> WeldIdx = ComputeWeldIdx(Mesh, OptionalBoundaryVertexFilter, ImplicitVertexNormalWeldThreshold);
1941 Если (WeldIdx.IsEmpty())
1943   Вызывает MeshNormals::ComputeVertexNormals(Mesh, Normals)
1944   Вызывает Simplify(Skeleton, MeshBVH, NormalFn, [](int32 VID) -> int32 { return VID; })
1946 Иначе
1948   Вызывает MeshNormals::ComputeWeldedVertexNormals(Mesh, [&WeldIdx](int32 VID) -> int32 { return WeldIdx[VID]; }, Normals)
1949   Вызывает Simplify(Skeleton, MeshBVH, NormalFn, [&WeldIdx](int32 VID) -> int32 { return WeldIdx[VID]; })
```

<a id="sym-640465"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2802

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1939 · function

```
FVector3d UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2802(int32 VID)
```

Лямбда AST · строки 1939–1939

```
1939 Захват лямбды — [&Normals]
1939 Возвращает (FVector3d)Normals[VID]
```

<a id="sym-640466"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2902

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1944 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2902(int32 VID)
```

Лямбда AST · строки 1944–1944

```
1944 Захват лямбды — []
1944 Возвращает VID
```

<a id="sym-640467"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2a02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1948 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2a02(int32 VID)
```

Лямбда AST · строки 1948–1948

```
1948 Захват лямбды — [&WeldIdx]
1948 Возвращает WeldIdx[VID]
```

<a id="sym-640468"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2b02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1949 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify::__anone893616c2b02(int32 VID)
```

Лямбда AST · строки 1949–1949

```
1949 Захват лямбды — [&WeldIdx]
1949 Возвращает WeldIdx[VID]
```

<a id="sym-640469"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1954 · function

```
void UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide(FMedialSkeleton & Skeleton,const TMeshAABBTree3<MeshType> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn,const TFastWindingTree<MeshType> * MeshFWTree)
```

AST · строки 1954–1988

```
1961 Объявляет — using namespace MeshMedialAxisSamplingLocals;
1962 Объявляет — const MeshType& Mesh = *MeshBVH.GetMesh();
1963 Если (!ensure(Skeleton.IsCompatibleWithMesh(Mesh)))
1965   Завершает вызов без значения
1967 Вызывает check(GetTargetEdgeLength)
1968 Объявляет — TArray<FVector3f> TriNormals;
1969 Объявляет — TArray<float> TriAreas;
1970 Объявляет — TArray<FSQEM> VtxSQEMs;
1971 Объявляет — TArray<float> VtxAreas;
1972 Вызывает ComputeVertexAreasAndSQEMs(Mesh, VIDtoWeldVIDFn, TriNormals, TriAreas, VtxSQEMs, VtxAreas)
1974 Объявляет — int32 StartNewClusters = 0;
1975 Объявляет — TSet<int32> ClusterCanRemapVertices;
1976 Если (SubdivideSkeletonEdges(*this, Skeleton, StartNewClusters, ClusterCanRemapVertices))
1978   Если (bReprojectMedialSpheres)
1980     Объявляет — FShrinkMedialBall ShrinkMedial;
1981     Цикл — for (int32 Idx = StartNewClusters; Idx < Skeleton.Spheres.Num(); ++Idx)
1983       Вызывает ShrinkMedial.Project(MeshBVH, Skeleton.Spheres[Idx], -1.0, MeshFWTree, &VIDtoWeldVIDFn)
1986   Вызывает ReclusterVerticesAfterSplit(Skeleton, Mesh, VtxSQEMs, VtxAreas, ReassignClusterPosErrorWt, StartNewClusters, ClusterCanRemapVertices)
```

<a id="sym-640470"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 1991 · function

```
void UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide(FMedialSkeleton & Skeleton,const TMeshAABBTree3<MeshType> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold,const TFastWindingTree<MeshType> * MeshFWTree)
```

AST · строки 1991–2018

```
1998 Объявляет — using namespace MeshMedialAxisSamplingLocals;
1999 Объявляет — const MeshType& Mesh = *MeshBVH.GetMesh();
2000 Если (!ensure(Skeleton.IsCompatibleWithMesh(Mesh)))
2002   Завершает вызов без значения
2004 Объявляет — TArray<FVector3f> Normals;
2005 Вызывает Normals.SetNumUninitialized(Mesh.MaxVertexID())
2006 Объявляет — auto NormalFn = [&Normals](int32 VID) -> FVector3d { return (FVector3d)Normals[VID]; };
2007 Объявляет — TArray<int32> WeldIdx = ComputeWeldIdx(Mesh, OptionalBoundaryVertexFilter, ImplicitVertexNormalWeldThreshold);
2008 Если (WeldIdx.IsEmpty())
2010   Вызывает MeshNormals::ComputeVertexNormals(Mesh, Normals)
2011   Вызывает Subdivide(Skeleton, MeshBVH, NormalFn, [](int32 VID) -> int32 { return VID; }, MeshFWTree)
2013 Иначе
2015   Вызывает MeshNormals::ComputeWeldedVertexNormals(Mesh, [&WeldIdx](int32 VID) -> int32 { return WeldIdx[VID]; }, Normals)
2016   Вызывает Subdivide(Skeleton, MeshBVH, NormalFn, [&WeldIdx](int32 VID) -> int32 { return WeldIdx[VID]; }, MeshFWTree)
```

<a id="sym-640471"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2c02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2006 · function

```
FVector3d UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2c02(int32 VID)
```

Лямбда AST · строки 2006–2006

```
2006 Захват лямбды — [&Normals]
2006 Возвращает (FVector3d)Normals[VID]
```

<a id="sym-640472"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2d02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2011 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2d02(int32 VID)
```

Лямбда AST · строки 2011–2011

```
2011 Захват лямбды — []
2011 Возвращает VID
```

<a id="sym-640473"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2e02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2015 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2e02(int32 VID)
```

Лямбда AST · строки 2015–2015

```
2015 Захват лямбды — [&WeldIdx]
2015 Возвращает WeldIdx[VID]
```

<a id="sym-640474"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2f02

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2016 · function

```
int32 UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide::__anone893616c2f02(int32 VID)
```

Лямбда AST · строки 2016–2016

```
2016 Захват лямбды — [&WeldIdx]
2016 Возвращает WeldIdx[VID]
```

<a id="sym-640475"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2020 · function

```
void UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide(FMedialSkeleton & Skeleton)
```

AST · строки 2020–2030

```
2022 Объявляет — using namespace MeshMedialAxisSamplingLocals;
2023 Вызывает check(GetTargetEdgeLength)
2025 Объявляет — int32 StartNewClusters = 0;
2026 Объявляет — TSet<int32> ClusterCanRemapVertices;
2027 Вызывает SubdivideSkeletonEdges(*this, Skeleton, StartNewClusters, ClusterCanRemapVertices)
2029 Вызывает Skeleton.VIDtoClusterIndex.Empty()
```

<a id="sym-640476"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::RemoveSmallClusters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2032 · function

```
void UE::Geometry::MedialAxis::FSkeletonViaSampling::RemoveSmallClusters(FMedialSkeleton & Result,TArray<int32> & InOutClusterSize,TArray<int32> & OutRemapClusters,TArray<std::atomic<int8>> & OutUpdatedClusters,TFunctionRef<void (int32)> AssignVertexCluster)
```

AST · строки 2032–2088

```
2037 Объявляет — const int32 MinimumClusterSize = FMath::Max(MinClusterSizeToKeep, 0);
2038 Вызывает checkSlow(InOutClusterSize.Num() == Result.Spheres.Num())
2039 Вызывает OutRemapClusters.Init(INDEX_NONE, Result.Spheres.Num())
2040 Объявляет — int32 ValidClusters = 0, LargestClusterIdx = 0, LargestClusterSize = -1;
2041 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < Result.Spheres.Num(); ++ClusterIdx)
2043   Если (InOutClusterSize[ClusterIdx] > LargestClusterSize)
2045     Записывает в LargestClusterSize значение InOutClusterSize[ClusterIdx]
2046     Записывает в LargestClusterIdx значение ClusterIdx
2048   Если (InOutClusterSize[ClusterIdx] < MinimumClusterSize)
2050     Записывает в OutRemapClusters[ClusterIdx] значение INDEX_NONE
2052   Иначе
2054     Записывает в OutRemapClusters[ClusterIdx] значение ValidClusters++
2058 Если (ValidClusters == 0)
2060   Записывает в OutRemapClusters[LargestClusterIdx] значение ValidClusters++
2062 Цикл — for (int32 ClusterIdx = 0; ClusterIdx < Result.Spheres.Num(); ++ClusterIdx)
2064   Объявляет — int32 NewIdx = OutRemapClusters[ClusterIdx];
2065   Если (NewIdx != INDEX_NONE)
2067     Записывает в Result.Spheres[NewIdx] значение Result.Spheres[ClusterIdx]
2068     Записывает в InOutClusterSize[NewIdx] значение InOutClusterSize[ClusterIdx]
2069     Записывает в OutUpdatedClusters[NewIdx] значение OutUpdatedClusters[ClusterIdx].load()
2072 Вызывает Result.Spheres.SetNum(ValidClusters, EAllowShrinking::No)
2073 Вызывает InOutClusterSize.SetNum(ValidClusters, EAllowShrinking::No)
2074 Вызывает OutUpdatedClusters.SetNum(ValidClusters, EAllowShrinking::No)
2075 Цикл — for (int32 VID = 0; VID < Result.VIDtoClusterIndex.Num(); ++VID)
2077   Объявляет — int32& ClusterIdx = Result.VIDtoClusterIndex[VID];
2078   Если (ClusterIdx != INDEX_NONE)
2080     Записывает в ClusterIdx значение OutRemapClusters[ClusterIdx]
2081     Если (ClusterIdx == INDEX_NONE)
2083       Вызывает AssignVertexCluster(VID)
2084       Операция — InOutClusterSize[Result.VIDtoClusterIndex[VID]]++
```

<a id="sym-640477"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2091 · function

```
void UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy(const FMedialSkeleton & InMedialSkeleton,const TMeshAABBTree3<MeshType> * AvoidIntersectingMeshBVH,TArray<int32> & OutParent,TArray<FTransform> & OutTransform,FMedialSkeletonToTreeSkeletonOptions Options,int32 InRootIndex,TArray<int32> * OutBoneIndexToMedialIndex,TArray<int32> * OutMedialIndexToBoneIndex)
```

AST · строки 2091–2377

```
2094 Объявляет — using namespace UE::Geometry;
2095 Объявляет — using namespace MeshMedialAxisSamplingLocals;
2097 Объявляет — const int32 NumClusters = InMedialSkeleton.ClusterNeighbors.Num();
2098 Если (!ensureMsgf(NumClusters == InMedialSkeleton.Spheres.Num(), TEXT("Invalid medial skeleton data; %d spheres does not match %d cluster neighbors"), InMedialSkeleton.Spheres.Num(), NumClusters))
2100   Завершает вызов без значения
2104 Объявляет — TArray<int32> LocalIndexToMedial;
2105 Объявляет — TArray<int32>* UseIndexToMedial = OutBoneIndexToMedialIndex ? OutBoneIndexToMedialIndex : &LocalIndexToMedial;
2106 Вызывает UseIndexToMedial->Empty(NumClusters)
2107 Вызывает OutParent.Empty(NumClusters)
2108 Вызывает OutTransform.Empty(NumClusters)
2109 Если (OutMedialIndexToBoneIndex)
2111   Вызывает OutMedialIndexToBoneIndex->Empty(NumClusters)
2114 Если (NumClusters == 0)
2116   Завершает вызов без значения
2119 Объявляет — TArray<FIndex2i> Edges;
2120 Цикл — for (int32 Source = 0; Source < NumClusters; ++Source)
2122   Перебор — for (int32 Dest : InMedialSkeleton.ClusterNeighbors[Source])
2124     Если (!ensure(InMedialSkeleton.ClusterNeighbors.IsValidIndex(Dest)))
2126       Переходит к следующей итерации — continue;
2128     Если (Source < Dest)
2130       Вызывает Edges.Emplace(Source, Dest)
2136 Объявляет — int32 IsIntersectingStart = Edges.Num();
2137 Если (AvoidIntersectingMeshBVH)
2140   Записывает в IsIntersectingStart значение Algo::RemoveIf(Edges, [&](const FIndex2i& Edge) { return EdgeIntersectsMesh( InMedialSkeleton.Spheres[Edge.A].Center, InMedialSkeleton.Spheres[Edge.B].Center, *AvoidIntersectingMeshBVH ); })
2151 Цикл — for (int32 Range = 0; Range < 2; Range++)
2153   Объявляет — int32 Start = Range * IsIntersectingStart;
2154   Объявляет — int32 Count = (Range ? Edges.Num() : IsIntersectingStart) - Start;
2154   Операция — ;
2155   Объявляет — TConstArrayView<FIndex2i> EdgesView(Edges.GetData() + Start, Count);
2156   Если (EdgesView.IsEmpty())
2158     Переходит к следующей итерации — continue;
2160   Если (Options.EdgeWeightMethod == FMedialSkeletonToTreeSkeletonOptions::EEdgeWeightMethod::ArrayOrder)
2162     Вызывает EdgesView.Sort([](const FIndex2i& A, const FIndex2i& B) { return A.A + A.B < B.A + B.B; })
2164   Иначе
2164     Если (Options.EdgeWeightMethod == FMedialSkeletonToTreeSkeletonOptions::EEdgeWeightMethod::AvgRadius)
2166       Вызывает EdgesView.Sort([&InMedialSkeleton](const FIndex2i& A, const FIndex2i& B) { return InMedialSkeleton.Spheres[A.A].W + InMedialSkeleton.Spheres[A.B].W > // note: greater than, so we prefer connections between larger spheres InMedialSkeleton.Spheres[B.A].W + InMedialSkeleton.Spheres[B.B].W; } )
2173     Иначе
2175       Вызывает EdgesView.Sort([&InMedialSkeleton](const FIndex2i& A, const FIndex2i& B) { return FVector::DistSquared(InMedialSkeleton.Spheres[A.A].Center, InMedialSkeleton.Spheres[A.B].Center) < FVector::DistSquared(InMedialSkeleton.Spheres[B.A].Center, InMedialSkeleton.Spheres[B.B].Center); } )
2185 Объявляет — FSizedDisjointSet MedialForest;
2186 Вызывает MedialForest.Init(InMedialSkeleton.ClusterNeighbors.Num())
2189 Объявляет — TArray<TArray<int32, TInlineAllocator<8>>> KeptNbrs;
2190 Вызывает KeptNbrs.SetNum(NumClusters)
2191 Перебор — for (const FIndex2i& Edge : Edges)
2194   Если (MedialForest.Find(Edge.A) != MedialForest.Find(Edge.B))
2196     Вызывает MedialForest.Union(Edge.A, Edge.B)
2197     Вызывает KeptNbrs[Edge.A].Add(Edge.B)
2198     Вызывает KeptNbrs[Edge.B].Add(Edge.A)
2202 Объявляет — int32 RootIdx;
2203 Если (InMedialSkeleton.Spheres.IsValidIndex(InRootIndex))
2205   Записывает в RootIdx значение InRootIndex
2207 Иначе
2210   Объявляет — const TArray<FSphere>& Spheres = InMedialSkeleton.Spheres;
2211   Объявляет — const FSphere* Selected = nullptr;
2212   Выбор ветви — switch (Options.SelectRootMethod)
2214     Ветка ESelectRootMethod::ClosestToPoint
2215       Записывает в Selected значение Algo::MinElementBy(Spheres, [&](const FSphere& S) { return FVector3d::DistSquared(S.Center, Options.RootSelectionPoint); })
2216       Выходит из ближайшего цикла или switch — break;
2217     Ветка ESelectRootMethod::FarthestInDirection
2218       Записывает в Selected значение Algo::MaxElementBy(Spheres, [&](const FSphere& S) { return S.Center.Dot(Options.RootSelectionDirection); })
2219       Выходит из ближайшего цикла или switch — break;
2220     Ветка ESelectRootMethod::ClosestToBoundsCenter
2222       Объявляет — FAxisAlignedBox3d SkeletonBounds = FAxisAlignedBox3d::Empty();
2223       Перебор — for (const FSphere& S : Spheres)
2225         Вызывает SkeletonBounds.Contain(S.Center + FVector(S.W))
2226         Вызывает SkeletonBounds.Contain(S.Center - FVector(S.W))
2228       Объявляет — FVector3d BoundsCenter = SkeletonBounds.Center();
2229       Записывает в Selected значение Algo::MinElementBy(Spheres, [&](const FSphere& S) { return FVector3d::DistSquared(S.Center, BoundsCenter); })
2230       Выходит из ближайшего цикла или switch — break;
2232     Ветка ESelectRootMethod::LargestSphere
2233       Записывает в Selected значение Algo::MaxElementBy(Spheres, [](const FSphere& S) { return S.W; })
2234       Выходит из ближайшего цикла или switch — break;
2235     Ветка ESelectRootMethod::ArrayOrder
2236     Ветка default
2237       Выходит из ближайшего цикла или switch — break;
2239   Записывает в RootIdx значение Selected ? UE_PTRDIFF_TO_INT32(Selected - Spheres.GetData()) : 0
2242 Если (Options.MergeDisconnectedMethod == EMergeDisconnectedMethod::ConnectClosestBones)
2244   Объявляет — int32 IterLimit = NumClusters;
2245   Цикл с условием — while (MedialForest.GetSize(0) != NumClusters && ensure(IterLimit-- > 0))
2247     Объявляет — const int32 RootTree = MedialForest.Find(RootIdx);
2248     Операция — struct FLinkCandidate { double DistSq; FIndex2i Edge; }
2253     Объявляет — TMap<int32, FLinkCandidate> BestLinks;
2254     Цикл — for (int32 Idx = 0; Idx < NumClusters; ++Idx)
2256       Объявляет — const int32 IdxTree = MedialForest.Find(Idx);
2257       Если (IdxTree != RootTree)
2260         Объявляет — double ClosestDistSq = FMathd::MaxReal;
2261         Если (FLinkCandidate* BestLink = BestLinks.Find(IdxTree))
2263           Записывает в ClosestDistSq значение BestLink->DistSq
2266         Объявляет — int32 Closest = INDEX_NONE;
2267         Цикл — for (int32 NbrIdx = 0; NbrIdx < NumClusters; ++NbrIdx)
2270           Если (Idx != NbrIdx && MedialForest.Find(NbrIdx) != IdxTree)
2272             Объявляет — double DSq = FVector3d::DistSquared(InMedialSkeleton.Spheres[Idx].Center, InMedialSkeleton.Spheres[NbrIdx].Center);
2273             Если (DSq < ClosestDistSq)
2275               Записывает в ClosestDistSq значение DSq
2276               Записывает в Closest значение NbrIdx
2280         Если (Closest != INDEX_NONE)
2282           Вызывает BestLinks.Add(IdxTree, FLinkCandidate{ ClosestDistSq, FIndex2i(Idx, Closest) })
2286     Перебор — for (const TPair<int32, FLinkCandidate>& Link : BestLinks)
2288       Вызывает MedialForest.Union(Link.Value.Edge.A, Link.Value.Edge.B)
2289       Вызывает KeptNbrs[Link.Value.Edge.A].Add(Link.Value.Edge.B)
2290       Вызывает KeptNbrs[Link.Value.Edge.B].Add(Link.Value.Edge.A)
2296 Объявляет — FVector3d RootCenter = InMedialSkeleton.Spheres[RootIdx].Center;
2298 Объявляет — TArray<bool> Visited;
2299 Вызывает Visited.SetNumZeroed(NumClusters)
2302 Объявляет — bool bHasCustomRoot = Options.CustomRootPosition.IsSet();
2303 Объявляет — FVector3d VirtualRootPosition = bHasCustomRoot ? *Options.CustomRootPosition : FVector3d::ZeroVector;
2305 Объявляет — TArray<FIndex2i> MedialQueue;
2307 Объявляет — const bool bStillDisconnected = (MedialForest.GetSize(RootIdx) != NumClusters);
2309 Если (bStillDisconnected || bHasCustomRoot)
2311   Вызывает ensure(bHasCustomRoot || Options.MergeDisconnectedMethod == EMergeDisconnectedMethod::AddTopLevelRoot)
2314   Вызывает OutParent.Add(INDEX_NONE)
2315   Вызывает OutTransform.Add(FTransform(VirtualRootPosition))
2316   Вызывает UseIndexToMedial->Add(INDEX_NONE)
2318 Если (bStillDisconnected)
2320   Объявляет — TSet<int32> SeenTrees;
2321   Цикл — for (int32 Idx = 0; Idx < NumClusters; ++Idx)
2323     Объявляет — int32 TreeIdx = MedialForest.Find(Idx);
2324     Объявляет — bool bWasInSet = false;
2325     Вызывает SeenTrees.FindOrAdd(TreeIdx, &bWasInSet)
2326     Если (!bWasInSet)
2328       Вызывает MedialQueue.Emplace(Idx, 0)
2334 Если (MedialQueue.IsEmpty())
2336   Вызывает MedialQueue.Emplace(RootIdx, bHasCustomRoot ? 0 : INDEX_NONE)
2339 Цикл с условием — while (!MedialQueue.IsEmpty())
2341   Объявляет — FIndex2i SrcIdxOutParent = MedialQueue.Pop(EAllowShrinking::No);
2343   Если (!ensure(!Visited[SrcIdxOutParent.A]))
2345     Переходит к следующей итерации — continue;
2347   Записывает в Visited[SrcIdxOutParent.A] значение true
2348   Объявляет — int32 OutIdx = UseIndexToMedial->Add(SrcIdxOutParent.A);
2349   Вызывает OutParent.Add(SrcIdxOutParent.B)
2350   Объявляет — FVector3d ParentPos = VirtualRootPosition;
2351   Если (SrcIdxOutParent.B != INDEX_NONE && (*UseIndexToMedial)[SrcIdxOutParent.B] != INDEX_NONE)
2353     Записывает в ParentPos значение InMedialSkeleton.Spheres[(*UseIndexToMedial)[SrcIdxOutParent.B]].Center
2355   Вызывает OutTransform.Add(FTransform(InMedialSkeleton.Spheres[SrcIdxOutParent.A].Center - ParentPos))
2356   Перебор — for (int32 Nbr : KeptNbrs[SrcIdxOutParent.A])
2358     Если (!Visited[Nbr])
2360       Вызывает MedialQueue.Emplace(Nbr, OutIdx)
2365 Если (OutMedialIndexToBoneIndex)
2367   Вызывает OutMedialIndexToBoneIndex->Init(INDEX_NONE, NumClusters)
2368   Цикл — for (int32 BoneIdx = 0; BoneIdx < UseIndexToMedial->Num(); ++BoneIdx)
2370     Объявляет — int32 MedialIdx = (*UseIndexToMedial)[BoneIdx];
2371     Если (OutMedialIndexToBoneIndex->IsValidIndex(MedialIdx))
2373       Записывает в (*OutMedialIndexToBoneIndex)[MedialIdx] значение BoneIdx
```

<a id="sym-640478"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3002

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2141 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3002(const FIndex2i& Edge)
```

Лямбда AST · строки 2141–2147

```
2140 Захват лямбды — [&]
2142 Возвращает EdgeIntersectsMesh( InMedialSkeleton.Spheres[Edge.A].Center, InMedialSkeleton.Spheres[Edge.B].Center, *AvoidIntersectingMeshBVH )
```

<a id="sym-640479"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2162 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3102(const FIndex2i& A, const FIndex2i& B)
```

Лямбда AST · строки 2162–2162

```
2162 Захват лямбды — []
2162 Возвращает A.A + A.B < B.A + B.B
```

<a id="sym-640480"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2167 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3202(const FIndex2i& A, const FIndex2i& B)
```

Лямбда AST · строки 2167–2170

```
2166 Захват лямбды — [&InMedialSkeleton]
2168 Возвращает InMedialSkeleton.Spheres[A.A].W + InMedialSkeleton.Spheres[A.B].W > // note: greater than, so we prefer connections between larger spheres InMedialSkeleton.Spheres[B.A].W + InMedialSkeleton.Spheres[B.B].W
```

<a id="sym-640481"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3302

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2176 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3302(const FIndex2i& A, const FIndex2i& B)
```

Лямбда AST · строки 2176–2179

```
2175 Захват лямбды — [&InMedialSkeleton]
2177 Возвращает FVector::DistSquared(InMedialSkeleton.Spheres[A.A].Center, InMedialSkeleton.Spheres[A.B].Center) < FVector::DistSquared(InMedialSkeleton.Spheres[B.A].Center, InMedialSkeleton.Spheres[B.B].Center)
```

<a id="sym-640482"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3402

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2215 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3402(const FSphere& S)
```

Лямбда AST · строки 2215–2215

```
2215 Захват лямбды — [&]
2215 Возвращает FVector3d::DistSquared(S.Center, Options.RootSelectionPoint)
```

<a id="sym-640483"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3502

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2218 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3502(const FSphere& S)
```

Лямбда AST · строки 2218–2218

```
2218 Захват лямбды — [&]
2218 Возвращает S.Center.Dot(Options.RootSelectionDirection)
```

<a id="sym-640484"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3602

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2229 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3602(const FSphere& S)
```

Лямбда AST · строки 2229–2229

```
2229 Захват лямбды — [&]
2229 Возвращает FVector3d::DistSquared(S.Center, BoundsCenter)
```

<a id="sym-640485"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3702

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2233 · function

```
UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy::__anone893616c3702(const FSphere& S)
```

Лямбда AST · строки 2233–2233

```
2233 Захват лямбды — []
2233 Возвращает S.W
```

<a id="sym-640486"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2381 · prototype

```
FMedialSkeleton UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton(const TMeshAABBTree3<FDynamicMesh3> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn,const TFastWindingTree<FDynamicMesh3> * MeshFWTree)
```

Комментарий исходника

```
Instantiate templated ComputeSkeleton methods for the supported mesh types
```

<a id="sym-640487"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2382 · prototype

```
FMedialSkeleton UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton(const TMeshAABBTree3<FDynamicMesh3> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold,const TFastWindingTree<FDynamicMesh3> * MeshFWTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-640488"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2383 · prototype

```
FMedialSkeleton UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton(const TMeshAABBTree3<FTriangleMeshAdapterd> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn,const TFastWindingTree<FTriangleMeshAdapterd> * MeshFWTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-640489"></a>

## UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2384 · prototype

```
FMedialSkeleton UE::Geometry::MedialAxis::FSkeletonViaSampling::ComputeSkeleton(const TMeshAABBTree3<FTriangleMeshAdapterd> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold,const TFastWindingTree<FTriangleMeshAdapterd> * MeshFWTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-640490"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2386 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FDynamicMesh3> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn)
```

Реализация для этой записи пока не установлена.

<a id="sym-640491"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2387 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FTriangleMeshAdapterd> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn)
```

Реализация для этой записи пока не установлена.

<a id="sym-640492"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2388 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FDynamicMesh3> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-640493"></a>

## UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2389 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSimplifier::Simplify(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FTriangleMeshAdapterd> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-640494"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2391 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FDynamicMesh3> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn,const TFastWindingTree<FDynamicMesh3> * MeshFWTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-640495"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2392 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FTriangleMeshAdapterd> & MeshBVH,TFunctionRef<FVector3d (int32)> GetVertexNormal,TFunctionRef<int32 (int32)> VIDtoWeldVIDFn,const TFastWindingTree<FTriangleMeshAdapterd> * MeshFWTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-640496"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2393 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FDynamicMesh3> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold,const TFastWindingTree<FDynamicMesh3> * MeshFWTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-640497"></a>

## UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2394 · prototype

```
void UE::Geometry::MedialAxis::FSkeletonSubdivider::Subdivide(FMedialSkeleton & Skeleton,const TMeshAABBTree3<FTriangleMeshAdapterd> & MeshBVH,TFunctionRef<bool (int32)> OptionalBoundaryVertexFilter,double ImplicitVertexNormalWeldThreshold,const TFastWindingTree<FTriangleMeshAdapterd> * MeshFWTree)
```

Реализация для этой записи пока не установлена.

<a id="sym-640498"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2396 · prototype

```
void UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy(const FMedialSkeleton & InMedialSkeleton,const TMeshAABBTree3<FDynamicMesh3> * AvoidIntersectingMeshBVH,TArray<int32> & OutParent,TArray<FTransform> & OutTransform,FMedialSkeletonToTreeSkeletonOptions Options,int32 RootIndex,TArray<int32> * OutBoneIndexToMedialIndex,TArray<int32> * OutMedialIndexToBoneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-640499"></a>

## UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/Skeletonization/MeshMedialAxisSampling.cpp, строка 2397 · prototype

```
void UE::Geometry::MedialAxis::FMedialSkeletonToTreeSkeletonOptions::ToHierarchy(const FMedialSkeleton & InMedialSkeleton,const TMeshAABBTree3<FTriangleMeshAdapterd> * AvoidIntersectingMeshBVH,TArray<int32> & OutParent,TArray<FTransform> & OutTransform,FMedialSkeletonToTreeSkeletonOptions Options,int32 RootIndex,TArray<int32> * OutBoneIndexToMedialIndex,TArray<int32> * OutMedialIndexToBoneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-640500"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 28 · prototype

```
gte::Array2::Array2(size_t bound0,size_t bound1)
```

[Разбор связанной реализации](symbols-0641.md#sym-640513)

Комментарий исходника

```
Construction.  The first constructor generates an array of objects that
are owned by Array2.  The second constructor is given an array of
objects that are owned by the caller.  The array has bound0 columns and
bound1 rows.
```

<a id="sym-640501"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 29 · prototype

```
gte::Array2::Array2(size_t bound0,size_t bound1,T * objects)
```

[Разбор связанной реализации](symbols-0641.md#sym-640514)

<a id="sym-640502"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 34 · prototype

```
gte::Array2::Array2()
```

[Разбор связанной реализации](symbols-0641.md#sym-640515)

Комментарий исходника

```
Support for dynamic resizing, copying, or moving.  If 'other' does
not own the original 'objects', they are not copied by the assignment
operator.
```

<a id="sym-640503"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 35 · prototype

```
gte::Array2::Array2(Array2 const & other)
```

[Разбор связанной реализации](symbols-0641.md#sym-640516)

<a id="sym-640504"></a>

## gte::Array2::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 36 · prototype

```
Array2 & gte::Array2::operator =(Array2 const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-640505"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 37 · prototype

```
gte::Array2::Array2(Array2 && other)
```

[Разбор связанной реализации](symbols-0641.md#sym-640518)

<a id="sym-640506"></a>

## gte::Array2::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 38 · prototype

```
Array2 & gte::Array2::operator =(Array2 && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-640507"></a>

## gte::Array2::GetBound0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 44 · prototype

```
size_t gte::Array2::GetBound0() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640520)

Комментарий исходника

```
Access to the array.  Sample usage is
Array2<T> myArray(3, 2);
T* row1 = myArray[1];
T row1Col2 = myArray[1][2];
```

<a id="sym-640508"></a>

## gte::Array2::GetBound1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 45 · prototype

```
size_t gte::Array2::GetBound1() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640521)

<a id="sym-640509"></a>

## gte::Array2::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 46 · prototype

```
T const * gte::Array2::operator [] (int row) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640522)

<a id="sym-640510"></a>

## gte::Array2::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 47 · prototype

```
T * gte::Array2::operator [] (int row)
```

[Разбор связанной реализации](symbols-0641.md#sym-640523)

<a id="sym-640511"></a>

## gte::Array2::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 50 · prototype

```
void gte::Array2::SetPointers(T * objects)
```

[Разбор связанной реализации](symbols-0641.md#sym-640524)

<a id="sym-640512"></a>

## gte::Array2::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 51 · prototype

```
void gte::Array2::SetPointers(Array2 const & other)
```

[Разбор связанной реализации](symbols-0641.md#sym-640525)

<a id="sym-640513"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 59 · function

```
gte::Array2::Array2(size_t bound0,size_t bound1)
```

AST · строки 59–67

```
60 Инициализирует — : mBound0(bound0), mBound1(bound1), mObjects(bound0 * bound1), mIndirect1(bound1)
66 Вызывает SetPointers(mObjects.data())
```

<a id="sym-640514"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 70 · function

```
gte::Array2::Array2(size_t bound0,size_t bound1,T * objects)
```

AST · строки 70–77

```
71 Инициализирует — : mBound0(bound0), mBound1(bound1), mIndirect1(bound1)
76 Вызывает SetPointers(objects)
```

<a id="sym-640515"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 80 · function

```
gte::Array2::Array2()
```

AST · строки 80–85

```
81 Инициализирует — : mBound0(0), mBound1(0)
84 Пустое тело функции.
```

<a id="sym-640516"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 88 · function

```
gte::Array2::Array2(Array2 const & other)
```

AST · строки 88–91

```
90 Записывает в *this значение other
```

<a id="sym-640517"></a>

## gte::Array2::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 94 · function

```
Array2<T> & gte::Array2::operator =(Array2 const & other)
```

Границы Ctags · строки 94–100

```
97 Записывает в mObjects значение other.mObjects
98 Вызывает SetPointers(other)
99 Возвращает *this
```

<a id="sym-640518"></a>

## gte::Array2::Array2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 103 · function

```
gte::Array2::Array2(Array2 && other)
```

AST · строки 103–106

```
105 Записывает в *this значение std::move(other)
```

<a id="sym-640519"></a>

## gte::Array2::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 109 · function

```
Array2<T> & gte::Array2::operator =(Array2 && other)
```

Границы Ctags · строки 109–115

```
112 Записывает в mObjects значение std::move(other.mObjects)
113 Вызывает SetPointers(other)
114 Возвращает *this
```

<a id="sym-640520"></a>

## gte::Array2::GetBound0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 118 · function

```
size_t gte::Array2::GetBound0() const
```

AST · строки 118–121

```
120 Возвращает mBound0
```

<a id="sym-640521"></a>

## gte::Array2::GetBound1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 124 · function

```
size_t gte::Array2::GetBound1() const
```

AST · строки 124–127

```
126 Возвращает mBound1
```

<a id="sym-640522"></a>

## gte::Array2::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 130 · function

```
T const * gte::Array2::operator [] (int row) const
```

Возвращает результат индексирования mIndirect1 значением row. Проверка допустимости индекса внутри оператора [] зависит от типа mIndirect1.

AST · строки 130–133

```
132 Возвращает mIndirect1[row]
```

<a id="sym-640523"></a>

## gte::Array2::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 136 · function

```
T * gte::Array2::operator [] (int row)
```

Возвращает результат индексирования mIndirect1 значением row. Проверка допустимости индекса внутри оператора [] зависит от типа mIndirect1.

AST · строки 136–139

```
138 Возвращает mIndirect1[row]
```

<a id="sym-640524"></a>

## gte::Array2::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 142 · function

```
void gte::Array2::SetPointers(T * objects)
```

AST · строки 142–149

```
144 Цикл — for (size_t i1 = 0; i1 < mBound1; ++i1)
146   Объявляет — size_t j0 = mBound0 * i1;
147   Записывает в mIndirect1[i1] значение &objects[j0]
```

<a id="sym-640525"></a>

## gte::Array2::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray2.h, строка 152 · function

```
void gte::Array2::SetPointers(Array2 const & other)
```

AST · строки 152–169

```
154 Записывает в mBound0 значение other.mBound0
155 Записывает в mBound1 значение other.mBound1
156 Вызывает mIndirect1.resize(mBound1)
158 Если (mBound0 > 0)
161   Вызывает SetPointers(mObjects.data())
163 Иначе
163   Если (mIndirect1.size() > 0)
166     Вызывает SetPointers(other.mIndirect1[0])
```

<a id="sym-640526"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 28 · prototype

```
gte::Array3::Array3(size_t bound0,size_t bound1,size_t bound2)
```

[Разбор связанной реализации](symbols-0641.md#sym-640540)

Комментарий исходника

```
Construction.  The first constructor generates an array of objects that
are owned by Array3.  The second constructor is given an array of
objects that are owned by the caller.  The array has bound0 columns,
bound1 rows, and bound2 slices.
```

<a id="sym-640527"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 29 · prototype

```
gte::Array3::Array3(size_t bound0,size_t bound1,size_t bound2,T * objects)
```

[Разбор связанной реализации](symbols-0641.md#sym-640541)

<a id="sym-640528"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 34 · prototype

```
gte::Array3::Array3()
```

[Разбор связанной реализации](symbols-0641.md#sym-640542)

Комментарий исходника

```
Support for dynamic resizing, copying, or moving.  If 'other' does
not own the original 'objects', they are not copied by the assignment
operator.
```

<a id="sym-640529"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 35 · prototype

```
gte::Array3::Array3(Array3 const &)
```

[Разбор связанной реализации](symbols-0641.md#sym-640543)

<a id="sym-640530"></a>

## gte::Array3::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 36 · prototype

```
Array3 & gte::Array3::operator =(Array3 const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-640531"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 37 · prototype

```
gte::Array3::Array3(Array3 &&)
```

[Разбор связанной реализации](symbols-0641.md#sym-640545)

<a id="sym-640532"></a>

## gte::Array3::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 38 · prototype

```
Array3 & gte::Array3::operator =(Array3 &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-640533"></a>

## gte::Array3::GetBound0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 45 · prototype

```
size_t gte::Array3::GetBound0() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640547)

Комментарий исходника

```
Access to the array.  Sample usage is
Array3<T> myArray(4, 3, 2);
T** slice1 = myArray[1];
T* slice1row2 = myArray[1][2];
T slice1Row2Col3 = myArray[1][2][3];
```

<a id="sym-640534"></a>

## gte::Array3::GetBound1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 46 · prototype

```
size_t gte::Array3::GetBound1() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640548)

<a id="sym-640535"></a>

## gte::Array3::GetBound2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 47 · prototype

```
size_t gte::Array3::GetBound2() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640549)

<a id="sym-640536"></a>

## gte::Array3::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 48 · prototype

```
T * const * gte::Array3::operator [] (int slice) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640550)

<a id="sym-640537"></a>

## gte::Array3::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 49 · prototype

```
T ** gte::Array3::operator [] (int slice)
```

[Разбор связанной реализации](symbols-0641.md#sym-640551)

<a id="sym-640538"></a>

## gte::Array3::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 52 · prototype

```
void gte::Array3::SetPointers(T * objects)
```

[Разбор связанной реализации](symbols-0641.md#sym-640552)

<a id="sym-640539"></a>

## gte::Array3::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 53 · prototype

```
void gte::Array3::SetPointers(Array3 const & other)
```

[Разбор связанной реализации](symbols-0641.md#sym-640553)

<a id="sym-640540"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 62 · function

```
gte::Array3::Array3(size_t bound0,size_t bound1,size_t bound2)
```

AST · строки 62–72

```
63 Инициализирует — : mBound0(bound0), mBound1(bound1), mBound2(bound2), mObjects(bound0 * bound1 * bound2), mIndirect1(bound1 * bound2), mIndirect2(bound2)
71 Вызывает SetPointers(mObjects.data())
```

<a id="sym-640541"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 75 · function

```
gte::Array3::Array3(size_t bound0,size_t bound1,size_t bound2,T * objects)
```

AST · строки 75–84

```
76 Инициализирует — : mBound0(bound0), mBound1(bound1), mBound2(bound2), mIndirect1(bound1 * bound2), mIndirect2(bound2)
83 Вызывает SetPointers(objects)
```

<a id="sym-640542"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 87 · function

```
gte::Array3::Array3()
```

AST · строки 87–93

```
88 Инициализирует — : mBound0(0), mBound1(0), mBound2(0)
92 Пустое тело функции.
```

<a id="sym-640543"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 96 · function

```
gte::Array3::Array3(Array3 const & other)
```

AST · строки 96–99

```
98 Записывает в *this значение other
```

<a id="sym-640544"></a>

## gte::Array3::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 102 · function

```
Array3<T> & gte::Array3::operator =(Array3 const & other)
```

Границы Ctags · строки 102–108

```
105 Записывает в mObjects значение other.mObjects
106 Вызывает SetPointers(other)
107 Возвращает *this
```

<a id="sym-640545"></a>

## gte::Array3::Array3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 111 · function

```
gte::Array3::Array3(Array3 && other)
```

AST · строки 111–114

```
113 Записывает в *this значение std::move(other)
```

<a id="sym-640546"></a>

## gte::Array3::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 117 · function

```
Array3<T> & gte::Array3::operator =(Array3 && other)
```

Границы Ctags · строки 117–123

```
120 Записывает в mObjects значение std::move(other.mObjects)
121 Вызывает SetPointers(other)
122 Возвращает *this
```

<a id="sym-640547"></a>

## gte::Array3::GetBound0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 126 · function

```
size_t gte::Array3::GetBound0() const
```

AST · строки 126–129

```
128 Возвращает mBound0
```

<a id="sym-640548"></a>

## gte::Array3::GetBound1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 132 · function

```
size_t gte::Array3::GetBound1() const
```

AST · строки 132–135

```
134 Возвращает mBound1
```

<a id="sym-640549"></a>

## gte::Array3::GetBound2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 138 · function

```
size_t gte::Array3::GetBound2() const
```

AST · строки 138–141

```
140 Возвращает mBound2
```

<a id="sym-640550"></a>

## gte::Array3::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 144 · function

```
T * const * gte::Array3::operator [] (int slice) const
```

Возвращает результат индексирования mIndirect2 значением slice. Проверка допустимости индекса внутри оператора [] зависит от типа mIndirect2.

AST · строки 144–147

```
146 Возвращает mIndirect2[slice]
```

<a id="sym-640551"></a>

## gte::Array3::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 150 · function

```
T ** gte::Array3::operator [] (int slice)
```

Возвращает результат индексирования mIndirect2 значением slice. Проверка допустимости индекса внутри оператора [] зависит от типа mIndirect2.

AST · строки 150–153

```
152 Возвращает mIndirect2[slice]
```

<a id="sym-640552"></a>

## gte::Array3::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 156 · function

```
void gte::Array3::SetPointers(T * objects)
```

AST · строки 156–168

```
158 Цикл — for (size_t i2 = 0; i2 < mBound2; ++i2)
160   Объявляет — size_t j1 = mBound1 * i2;
161   Записывает в mIndirect2[i2] значение &mIndirect1[j1]
162   Цикл — for (size_t i1 = 0; i1 < mBound1; ++i1)
164     Объявляет — size_t j0 = mBound0 * (i1 + j1);
165     Записывает в mIndirect2[i2][i1] значение &objects[j0]
```

<a id="sym-640553"></a>

## gte::Array3::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray3.h, строка 171 · function

```
void gte::Array3::SetPointers(Array3 const & other)
```

AST · строки 171–190

```
173 Записывает в mBound0 значение other.mBound0
174 Записывает в mBound1 значение other.mBound1
175 Записывает в mBound2 значение other.mBound2
176 Вызывает mIndirect1.resize(mBound1 * mBound2)
177 Вызывает mIndirect2.resize(mBound2)
179 Если (mBound0 > 0)
182   Вызывает SetPointers(mObjects.data())
184 Иначе
184   Если (mIndirect1.size() > 0)
187     Вызывает SetPointers(other.mIndirect2[0][0])
```

<a id="sym-640554"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 28 · prototype

```
gte::Array4::Array4(size_t bound0,size_t bound1,size_t bound2,size_t bound3)
```

[Разбор связанной реализации](symbols-0641.md#sym-640569)

Комментарий исходника

```
Construction.  The first constructor generates an array of objects that
are owned by Array4.  The second constructor is given an array of
objects that are owned by the caller.  The array has bound0 columns,
bound1 rows, bound2 slices, and bound3 cuboids.
```

<a id="sym-640555"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 29 · prototype

```
gte::Array4::Array4(size_t bound0,size_t bound1,size_t bound2,size_t bound3,T * objects)
```

[Разбор связанной реализации](symbols-0641.md#sym-640570)

<a id="sym-640556"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 34 · prototype

```
gte::Array4::Array4()
```

[Разбор связанной реализации](symbols-0641.md#sym-640571)

Комментарий исходника

```
Support for dynamic resizing, copying, or moving.  If 'other' does
not own the original 'objects', they are not copied by the assignment
operator.
```

<a id="sym-640557"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 35 · prototype

```
gte::Array4::Array4(Array4 const &)
```

[Разбор связанной реализации](symbols-0641.md#sym-640572)

<a id="sym-640558"></a>

## gte::Array4::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 36 · prototype

```
Array4 & gte::Array4::operator =(Array4 const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-640559"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 37 · prototype

```
gte::Array4::Array4(Array4 &&)
```

[Разбор связанной реализации](symbols-0641.md#sym-640574)

<a id="sym-640560"></a>

## gte::Array4::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 38 · prototype

```
Array4 & gte::Array4::operator =(Array4 &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-640561"></a>

## gte::Array4::GetBound0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 46 · prototype

```
size_t gte::Array4::GetBound0() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640576)

Комментарий исходника

```
Access to the array.  Sample usage is
Array4<T> myArray(5, 4, 3, 2);
T*** cuboid1 = myArray[1];
T** cuboid1Slice2 = myArray[1][2];
T* cuboid1Slice2Row3 = myArray[1][2][3];
T cuboid1Slice2Row3Col4 = myArray[1][2][3][4];
```

<a id="sym-640562"></a>

## gte::Array4::GetBound1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 47 · prototype

```
size_t gte::Array4::GetBound1() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640577)

<a id="sym-640563"></a>

## gte::Array4::GetBound2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 48 · prototype

```
size_t gte::Array4::GetBound2() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640578)

<a id="sym-640564"></a>

## gte::Array4::GetBound3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 49 · prototype

```
size_t gte::Array4::GetBound3() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640579)

<a id="sym-640565"></a>

## gte::Array4::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 50 · prototype

```
T ** const * gte::Array4::operator [] (int cuboid) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640580)

<a id="sym-640566"></a>

## gte::Array4::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 51 · prototype

```
T *** gte::Array4::operator [] (int cuboid)
```

[Разбор связанной реализации](symbols-0641.md#sym-640581)

<a id="sym-640567"></a>

## gte::Array4::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 54 · prototype

```
void gte::Array4::SetPointers(T * objects)
```

[Разбор связанной реализации](symbols-0641.md#sym-640582)

<a id="sym-640568"></a>

## gte::Array4::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 55 · prototype

```
void gte::Array4::SetPointers(Array4 const & other)
```

[Разбор связанной реализации](symbols-0641.md#sym-640583)

<a id="sym-640569"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 65 · function

```
gte::Array4::Array4(size_t bound0,size_t bound1,size_t bound2,size_t bound3)
```

AST · строки 65–77

```
66 Инициализирует — : mBound0(bound0), mBound1(bound1), mBound2(bound2), mBound3(bound3), mObjects(bound0 * bound1 * bound2 * bound3), mIndirect1(bound1 * bound2 * bound3), mIndirect2(bound2 * bound3), mIndirect3(bound3)
76 Вызывает SetPointers(mObjects.data())
```

<a id="sym-640570"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 80 · function

```
gte::Array4::Array4(size_t bound0,size_t bound1,size_t bound2,size_t bound3,T * objects)
```

AST · строки 80–91

```
81 Инициализирует — : mBound0(bound0), mBound1(bound1), mBound2(bound2), mBound3(bound3), mIndirect1(bound1 * bound2 * bound3), mIndirect2(bound2 * bound3), mIndirect3(bound3)
90 Вызывает SetPointers(objects)
```

<a id="sym-640571"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 94 · function

```
gte::Array4::Array4()
```

AST · строки 94–101

```
95 Инициализирует — : mBound0(0), mBound1(0), mBound2(0), mBound3(0)
100 Пустое тело функции.
```

<a id="sym-640572"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 104 · function

```
gte::Array4::Array4(Array4 const & other)
```

AST · строки 104–107

```
106 Записывает в *this значение other
```

<a id="sym-640573"></a>

## gte::Array4::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 110 · function

```
Array4<T> & gte::Array4::operator =(Array4 const & other)
```

Границы Ctags · строки 110–116

```
113 Записывает в mObjects значение other.mObjects
114 Вызывает SetPointers(other)
115 Возвращает *this
```

<a id="sym-640574"></a>

## gte::Array4::Array4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 119 · function

```
gte::Array4::Array4(Array4 && other)
```

AST · строки 119–122

```
121 Записывает в *this значение std::move(other)
```

<a id="sym-640575"></a>

## gte::Array4::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 125 · function

```
Array4<T> & gte::Array4::operator =(Array4 && other)
```

Границы Ctags · строки 125–131

```
128 Записывает в mObjects значение std::move(other.mObjects)
129 Вызывает SetPointers(other)
130 Возвращает *this
```

<a id="sym-640576"></a>

## gte::Array4::GetBound0

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 134 · function

```
size_t gte::Array4::GetBound0() const
```

AST · строки 134–137

```
136 Возвращает mBound0
```

<a id="sym-640577"></a>

## gte::Array4::GetBound1

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 140 · function

```
size_t gte::Array4::GetBound1() const
```

AST · строки 140–143

```
142 Возвращает mBound1
```

<a id="sym-640578"></a>

## gte::Array4::GetBound2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 146 · function

```
size_t gte::Array4::GetBound2() const
```

AST · строки 146–149

```
148 Возвращает mBound2
```

<a id="sym-640579"></a>

## gte::Array4::GetBound3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 152 · function

```
size_t gte::Array4::GetBound3() const
```

AST · строки 152–155

```
154 Возвращает mBound3
```

<a id="sym-640580"></a>

## gte::Array4::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 158 · function

```
T ** const * gte::Array4::operator [] (int cuboid) const
```

Возвращает результат индексирования mIndirect3 значением cuboid. Проверка допустимости индекса внутри оператора [] зависит от типа mIndirect3.

AST · строки 158–161

```
160 Возвращает mIndirect3[cuboid]
```

<a id="sym-640581"></a>

## gte::Array4::operator [] 

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 164 · function

```
T *** gte::Array4::operator [] (int cuboid)
```

Возвращает результат индексирования mIndirect3 значением cuboid. Проверка допустимости индекса внутри оператора [] зависит от типа mIndirect3.

AST · строки 164–167

```
166 Возвращает mIndirect3[cuboid]
```

<a id="sym-640582"></a>

## gte::Array4::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 170 · function

```
void gte::Array4::SetPointers(T * objects)
```

AST · строки 170–187

```
172 Цикл — for (size_t i3 = 0; i3 < mBound3; ++i3)
174   Объявляет — size_t j2 = mBound2 * i3;
175   Записывает в mIndirect3[i3] значение &mIndirect2[j2]
176   Цикл — for (size_t i2 = 0; i2 < mBound2; ++i2)
178     Объявляет — size_t j1 = mBound1 * (i2 + j2);
179     Записывает в mIndirect3[i3][i2] значение &mIndirect1[j1]
180     Цикл — for (size_t i1 = 0; i1 < mBound1; ++i1)
182       Объявляет — size_t j0 = mBound0 * (i1 + j1);
183       Записывает в mIndirect3[i3][i2][i1] значение &objects[j0]
```

<a id="sym-640583"></a>

## gte::Array4::SetPointers

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteArray4.h, строка 190 · function

```
void gte::Array4::SetPointers(Array4 const & other)
```

AST · строки 190–211

```
192 Записывает в mBound0 значение other.mBound0
193 Записывает в mBound1 значение other.mBound1
194 Записывает в mBound2 значение other.mBound2
195 Записывает в mBound3 значение other.mBound3
196 Вызывает mIndirect1.resize(mBound1 * mBound2 * mBound3)
197 Вызывает mIndirect2.resize(mBound2 * mBound3)
198 Вызывает mIndirect3.resize(mBound3)
200 Если (mBound0 > 0)
203   Вызывает SetPointers(mObjects.data())
205 Иначе
205   Если (mIndirect1.size() > 0)
208     Вызывает SetPointers(other.mIndirect3[0][0][0])
```

<a id="sym-640584"></a>

## gte::AtomicMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteAtomicMinMax.h, строка 21 · prototype

```
T gte::AtomicMin(std::atomic<T> & v0,T const & v1)
```

[Разбор связанной реализации](symbols-0641.md#sym-640586)

<a id="sym-640585"></a>

## gte::AtomicMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteAtomicMinMax.h, строка 24 · prototype

```
T gte::AtomicMax(std::atomic<T> & v0,T const & v1)
```

[Разбор связанной реализации](symbols-0641.md#sym-640587)

<a id="sym-640586"></a>

## gte::AtomicMin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteAtomicMinMax.h, строка 28 · function

```
T gte::AtomicMin(std::atomic<T> & v0,T const & v1)
```

AST · строки 28–37

```
30 Объявляет — T vInitial, vMin;
31 Тело цикла — do
33   Записывает в vInitial значение v0
34   Записывает в vMin значение std::min(vInitial, v1)
31 Условие продолжения — (!std::atomic_compare_exchange_strong(&v0, &vInitial, vMin))
36 Возвращает vInitial
```

<a id="sym-640587"></a>

## gte::AtomicMax

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteAtomicMinMax.h, строка 40 · function

```
T gte::AtomicMax(std::atomic<T> & v0,T const & v1)
```

AST · строки 40–49

```
42 Объявляет — T vInitial, vMax;
43 Тело цикла — do
45   Записывает в vInitial значение v0
46   Записывает в vMax значение std::max(vInitial, v1)
43 Условие продолжения — (!std::atomic_compare_exchange_strong(&v0, &vInitial, vMax))
48 Возвращает vInitial
```

<a id="sym-640588"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 25 · prototype

```
gte::LexicoArray2::LexicoArray2(int numRows,int numCols,Real * matrix)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640608) · [вариант 2](symbols-0641.md#sym-640613)

<a id="sym-640589"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 27 · prototype

```
int gte::LexicoArray2::GetNumRows() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640609) · [вариант 2](symbols-0641.md#sym-640614) · [вариант 3](symbols-0641.md#sym-640619) · [вариант 4](symbols-0641.md#sym-640624)

<a id="sym-640590"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 28 · prototype

```
int gte::LexicoArray2::GetNumCols() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640610) · [вариант 2](symbols-0641.md#sym-640615) · [вариант 3](symbols-0641.md#sym-640620) · [вариант 4](symbols-0641.md#sym-640625)

<a id="sym-640591"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 29 · prototype

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640611) · [вариант 2](symbols-0641.md#sym-640616) · [вариант 3](symbols-0641.md#sym-640621) · [вариант 4](symbols-0641.md#sym-640626)

<a id="sym-640592"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 30 · prototype

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640612) · [вариант 2](symbols-0641.md#sym-640617) · [вариант 3](symbols-0641.md#sym-640622) · [вариант 4](symbols-0641.md#sym-640627)

<a id="sym-640593"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 41 · prototype

```
gte::LexicoArray2::LexicoArray2(int numRows,int numCols,Real * matrix)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640608) · [вариант 2](symbols-0641.md#sym-640613)

<a id="sym-640594"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 43 · prototype

```
int gte::LexicoArray2::GetNumRows() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640609) · [вариант 2](symbols-0641.md#sym-640614) · [вариант 3](symbols-0641.md#sym-640619) · [вариант 4](symbols-0641.md#sym-640624)

<a id="sym-640595"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 44 · prototype

```
int gte::LexicoArray2::GetNumCols() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640610) · [вариант 2](symbols-0641.md#sym-640615) · [вариант 3](symbols-0641.md#sym-640620) · [вариант 4](symbols-0641.md#sym-640625)

<a id="sym-640596"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 45 · prototype

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640611) · [вариант 2](symbols-0641.md#sym-640616) · [вариант 3](symbols-0641.md#sym-640621) · [вариант 4](symbols-0641.md#sym-640626)

<a id="sym-640597"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 46 · prototype

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640612) · [вариант 2](symbols-0641.md#sym-640617) · [вариант 3](symbols-0641.md#sym-640622) · [вариант 4](symbols-0641.md#sym-640627)

<a id="sym-640598"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 58 · prototype

```
gte::LexicoArray2::LexicoArray2(Real * matrix)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640618) · [вариант 2](symbols-0641.md#sym-640623)

<a id="sym-640599"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 60 · prototype

```
int gte::LexicoArray2::GetNumRows() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640609) · [вариант 2](symbols-0641.md#sym-640614) · [вариант 3](symbols-0641.md#sym-640619) · [вариант 4](symbols-0641.md#sym-640624)

<a id="sym-640600"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 61 · prototype

```
int gte::LexicoArray2::GetNumCols() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640610) · [вариант 2](symbols-0641.md#sym-640615) · [вариант 3](symbols-0641.md#sym-640620) · [вариант 4](symbols-0641.md#sym-640625)

<a id="sym-640601"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 62 · prototype

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640611) · [вариант 2](symbols-0641.md#sym-640616) · [вариант 3](symbols-0641.md#sym-640621) · [вариант 4](symbols-0641.md#sym-640626)

<a id="sym-640602"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 63 · prototype

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640612) · [вариант 2](symbols-0641.md#sym-640617) · [вариант 3](symbols-0641.md#sym-640622) · [вариант 4](symbols-0641.md#sym-640627)

<a id="sym-640603"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 73 · prototype

```
gte::LexicoArray2::LexicoArray2(Real * matrix)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640618) · [вариант 2](symbols-0641.md#sym-640623)

<a id="sym-640604"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 75 · prototype

```
int gte::LexicoArray2::GetNumRows() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640609) · [вариант 2](symbols-0641.md#sym-640614) · [вариант 3](symbols-0641.md#sym-640619) · [вариант 4](symbols-0641.md#sym-640624)

<a id="sym-640605"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 76 · prototype

```
int gte::LexicoArray2::GetNumCols() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640610) · [вариант 2](symbols-0641.md#sym-640615) · [вариант 3](symbols-0641.md#sym-640620) · [вариант 4](symbols-0641.md#sym-640625)

<a id="sym-640606"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 77 · prototype

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640611) · [вариант 2](symbols-0641.md#sym-640616) · [вариант 3](symbols-0641.md#sym-640621) · [вариант 4](symbols-0641.md#sym-640626)

<a id="sym-640607"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 78 · prototype

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0641.md#sym-640612) · [вариант 2](symbols-0641.md#sym-640617) · [вариант 3](symbols-0641.md#sym-640622) · [вариант 4](symbols-0641.md#sym-640627)

<a id="sym-640608"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 86 · function

```
gte::LexicoArray2::LexicoArray2(int numRows,int numCols,Real * matrix)
```

AST · строки 86–92

```
87 Инициализирует — : mNumRows(numRows), mNumCols(numCols), mMatrix(matrix)
91 Пустое тело функции.
```

<a id="sym-640609"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 95 · function

```
int gte::LexicoArray2::GetNumRows() const
```

AST · строки 95–98

```
97 Возвращает mNumRows
```

<a id="sym-640610"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 101 · function

```
int gte::LexicoArray2::GetNumCols() const
```

AST · строки 101–104

```
103 Возвращает mNumCols
```

<a id="sym-640611"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 107 · function

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Границы Ctags · строки 107–110

```
109 Возвращает mMatrix[c + mNumCols*r]
```

<a id="sym-640612"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 113 · function

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Границы Ctags · строки 113–116

```
115 Возвращает mMatrix[c + mNumCols*r]
```

<a id="sym-640613"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 121 · function

```
gte::LexicoArray2::LexicoArray2(int numRows,int numCols,Real * matrix)
```

AST · строки 121–127

```
122 Инициализирует — : mNumRows(numRows), mNumCols(numCols), mMatrix(matrix)
126 Пустое тело функции.
```

<a id="sym-640614"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 130 · function

```
int gte::LexicoArray2::GetNumRows() const
```

AST · строки 130–133

```
132 Возвращает mNumRows
```

<a id="sym-640615"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 136 · function

```
int gte::LexicoArray2::GetNumCols() const
```

AST · строки 136–139

```
138 Возвращает mNumCols
```

<a id="sym-640616"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 142 · function

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Границы Ctags · строки 142–145

```
144 Возвращает mMatrix[r + mNumRows*c]
```

<a id="sym-640617"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 148 · function

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Границы Ctags · строки 148–151

```
150 Возвращает mMatrix[r + mNumRows*c]
```

<a id="sym-640618"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 156 · function

```
gte::LexicoArray2::LexicoArray2(Real * matrix)
```

AST · строки 156–160

```
157 Инициализирует — : mMatrix(matrix)
159 Пустое тело функции.
```

<a id="sym-640619"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 163 · function

```
int gte::LexicoArray2::GetNumRows() const
```

AST · строки 163–166

```
165 Возвращает NumRows
```

<a id="sym-640620"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 169 · function

```
int gte::LexicoArray2::GetNumCols() const
```

AST · строки 169–172

```
171 Возвращает NumCols
```

<a id="sym-640621"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 175 · function

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Границы Ctags · строки 175–178

```
177 Возвращает mMatrix[c + NumCols*r]
```

<a id="sym-640622"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 181 · function

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Границы Ctags · строки 181–184

```
183 Возвращает mMatrix[c + NumCols*r]
```

<a id="sym-640623"></a>

## gte::LexicoArray2::LexicoArray2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 189 · function

```
gte::LexicoArray2::LexicoArray2(Real * matrix)
```

AST · строки 189–193

```
190 Инициализирует — : mMatrix(matrix)
192 Пустое тело функции.
```

<a id="sym-640624"></a>

## gte::LexicoArray2::GetNumRows

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 196 · function

```
int gte::LexicoArray2::GetNumRows() const
```

AST · строки 196–199

```
198 Возвращает NumRows
```

<a id="sym-640625"></a>

## gte::LexicoArray2::GetNumCols

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 202 · function

```
int gte::LexicoArray2::GetNumCols() const
```

AST · строки 202–205

```
204 Возвращает NumCols
```

<a id="sym-640626"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 208 · function

```
Real & gte::LexicoArray2::operator ()(int r,int c)
```

Границы Ctags · строки 208–211

```
210 Возвращает mMatrix[r + NumRows*c]
```

<a id="sym-640627"></a>

## gte::LexicoArray2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLexicoArray2.h, строка 214 · function

```
Real const & gte::LexicoArray2::operator ()(int r,int c) const
```

Границы Ctags · строки 214–217

```
216 Возвращает mMatrix[r + NumRows*c]
```

<a id="sym-640628"></a>

## LogReporter::~LogReporter

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogReporter.cpp, строка 12 · function

```
LogReporter::~LogReporter()
```

AST · строки 12–25

```
14 Если (mLogToStdout)
16   Вызывает Logger::Unsubscribe(mLogToStdout.get())
19 Если (mLogToFile)
21   Вызывает Logger::Unsubscribe(mLogToFile.get())
```

<a id="sym-640629"></a>

## LogReporter::LogReporter

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogReporter.cpp, строка 27 · function

```
LogReporter::LogReporter(std::string const & logFile,int logFileFlags,int logStdoutFlags)
```

AST · строки 27–47

```
29 Инициализирует — : mLogToFile(nullptr), mLogToStdout(nullptr)
34 Если (logFileFlags != Logger::Listener::LISTEN_FOR_NOTHING)
36   Записывает в mLogToFile значение std::make_unique<LogToFile>(logFile, logFileFlags)
37   Вызывает Logger::Subscribe(mLogToFile.get())
40 Если (logStdoutFlags != Logger::Listener::LISTEN_FOR_NOTHING)
42   Записывает в mLogToStdout значение std::make_unique<LogToStdout>(logStdoutFlags)
43   Вызывает Logger::Subscribe(mLogToStdout.get())
```

<a id="sym-640630"></a>

## gte::LogReporter::~LogReporter

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogReporter.h, строка 24 · prototype

```
gte::LogReporter::~LogReporter()
```

[Разбор связанной реализации](symbols-0641.md#sym-640628)

Комментарий исходника

```
Construction and destruction.  Create one of these objects in an
application for logging.  The GenerateProject tool creates such code.
If you do not want a particular logger, set the flags to
LISTEN_FOR_NOTHING and set logFile to "" if you do not want a file.
```

<a id="sym-640631"></a>

## gte::LogReporter::LogReporter

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogReporter.h, строка 26 · prototype

```
gte::LogReporter::LogReporter(std::string const & logFile,int logFileFlags,int logStdoutFlags)
```

[Разбор связанной реализации](symbols-0641.md#sym-640629)

<a id="sym-640632"></a>

## LogToFile::LogToFile

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToFile.cpp, строка 14 · function

```
LogToFile::LogToFile(std::string const & filename,int flags)
```

AST · строки 14–31

```
15 Инициализирует — : Logger::Listener(flags), mFilename(filename)
19 Объявляет — std::ofstream logFile(filename);
20 Если (logFile)
23   Вызывает logFile.close()
25 Иначе
29   Записывает в mFilename значение ""
```

<a id="sym-640633"></a>

## LogToFile::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToFile.cpp, строка 33 · function

```
void LogToFile::Report(std::string const & message)
```

AST · строки 33–52

```
35 Если (mFilename != "")
38   Объявляет — std::ofstream logFile(mFilename, std::ios_base::out | std::ios_base::app);
40   Если (logFile)
42     Операция — logFile << message.c_str()
43     Вызывает logFile.close()
45   Иначе
49     Записывает в mFilename значение ""
```

<a id="sym-640634"></a>

## gte::LogToFile::LogToFile

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToFile.h, строка 18 · prototype

```
gte::LogToFile::LogToFile(std::string const & filename,int flags)
```

[Разбор связанной реализации](symbols-0641.md#sym-640632)

<a id="sym-640635"></a>

## gte::LogToFile::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToFile.h, строка 21 · prototype

```
void gte::LogToFile::Report(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640633)

<a id="sym-640636"></a>

## LogToStdout::LogToStdout

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStdout.cpp, строка 14 · function

```
LogToStdout::LogToStdout(int flags)
```

AST · строки 14–18

```
15 Инициализирует — : Logger::Listener(flags)
17 Пустое тело функции.
```

<a id="sym-640637"></a>

## LogToStdout::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStdout.cpp, строка 20 · function

```
void LogToStdout::Report(std::string const & message)
```

AST · строки 20–23

```
22 Операция — std::cout << message.c_str() << std::flush
```

<a id="sym-640638"></a>

## gte::LogToStdout::LogToStdout

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStdout.h, строка 18 · prototype

```
gte::LogToStdout::LogToStdout(int flags)
```

[Разбор связанной реализации](symbols-0641.md#sym-640636)

<a id="sym-640639"></a>

## gte::LogToStdout::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStdout.h, строка 21 · prototype

```
void gte::LogToStdout::Report(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640637)

<a id="sym-640640"></a>

## LogToStringArray::LogToStringArray

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.cpp, строка 13 · function

```
LogToStringArray::LogToStringArray(std::string const & name,int flags)
```

AST · строки 13–18

```
14 Инициализирует — : Logger::Listener(flags), mName(name)
17 Пустое тело функции.
```

<a id="sym-640641"></a>

## LogToStringArray::GetName

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.cpp, строка 20 · function

```
std::string const & LogToStringArray::GetName() const
```

Границы Ctags · строки 20–23

```
22 Возвращает mName
```

<a id="sym-640642"></a>

## LogToStringArray::GetMessages

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.cpp, строка 25 · function

```
std::vector<std::string> const & LogToStringArray::GetMessages() const
```

Границы Ctags · строки 25–28

```
27 Возвращает mMessages
```

<a id="sym-640643"></a>

## LogToStringArray::GetMessages

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.cpp, строка 30 · function

```
std::vector<std::string> & LogToStringArray::GetMessages()
```

Границы Ctags · строки 30–33

```
32 Возвращает mMessages
```

<a id="sym-640644"></a>

## LogToStringArray::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.cpp, строка 35 · function

```
void LogToStringArray::Report(std::string const & message)
```

Передаёт управление mMessages.push_back с аргументами message. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает mMessages.push_back(message)
```

<a id="sym-640645"></a>

## gte::LogToStringArray::LogToStringArray

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.h, строка 19 · prototype

```
gte::LogToStringArray::LogToStringArray(std::string const & name,int flags)
```

[Разбор связанной реализации](symbols-0641.md#sym-640640)

<a id="sym-640646"></a>

## gte::LogToStringArray::GetName

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.h, строка 21 · prototype

```
std::string const & gte::LogToStringArray::GetName() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640641)

<a id="sym-640647"></a>

## gte::LogToStringArray::GetMessages

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.h, строка 22 · prototype

```
std::vector<std::string> const & gte::LogToStringArray::GetMessages() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640642)

<a id="sym-640648"></a>

## gte::LogToStringArray::GetMessages

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.h, строка 23 · prototype

```
std::vector<std::string> & gte::LogToStringArray::GetMessages()
```

[Разбор связанной реализации](symbols-0641.md#sym-640643)

<a id="sym-640649"></a>

## gte::LogToStringArray::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogToStringArray.h, строка 26 · prototype

```
void gte::LogToStringArray::Report(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640644)

<a id="sym-640650"></a>

## Logger::Logger

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 13 · function

```
Logger::Logger(char const * file,char const * function,int line,std::string const & message)
```

AST с фрагментами · строки 13–23

```
16 Записывает в mMessage значение "File: " + std::string(file) + "\n" + "Func: " + std::string(function) + "\n" + #ifdef _MSC_VER // std::to_string not available on some platforms "Line: " + std::to_string(line) + "\n" + #endif message + "\n\n"
```

<a id="sym-640651"></a>

## Logger::Assertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 25 · function

```
void Logger::Assertion()
```

AST · строки 25–36

```
27 Вызывает msMutex.lock()
28 Перебор — for (auto listener : msListeners)
30   Если (listener->GetFlags() & Listener::LISTEN_FOR_ASSERTION)
32     Вызывает listener->Assertion(mMessage)
35 Вызывает msMutex.unlock()
```

<a id="sym-640652"></a>

## Logger::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 38 · function

```
void Logger::Error()
```

AST · строки 38–49

```
40 Вызывает msMutex.lock()
41 Перебор — for (auto listener : msListeners)
43   Если (listener->GetFlags() & Listener::LISTEN_FOR_ERROR)
45     Вызывает listener->Error(mMessage)
48 Вызывает msMutex.unlock()
```

<a id="sym-640653"></a>

## Logger::Warning

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 51 · function

```
void Logger::Warning()
```

AST · строки 51–62

```
53 Вызывает msMutex.lock()
54 Перебор — for (auto listener : msListeners)
56   Если (listener->GetFlags() & Listener::LISTEN_FOR_WARNING)
58     Вызывает listener->Warning(mMessage)
61 Вызывает msMutex.unlock()
```

<a id="sym-640654"></a>

## Logger::Information

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 64 · function

```
void Logger::Information()
```

AST · строки 64–75

```
66 Вызывает msMutex.lock()
67 Перебор — for (auto listener : msListeners)
69   Если (listener->GetFlags() & Listener::LISTEN_FOR_INFORMATION)
71     Вызывает listener->Information(mMessage)
74 Вызывает msMutex.unlock()
```

<a id="sym-640655"></a>

## Logger::Subscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 77 · function

```
void Logger::Subscribe(Listener * listener)
```

AST · строки 77–82

```
79 Вызывает msMutex.lock()
80 Вызывает msListeners.insert(listener)
81 Вызывает msMutex.unlock()
```

<a id="sym-640656"></a>

## Logger::Unsubscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 84 · function

```
void Logger::Unsubscribe(Listener * listener)
```

AST · строки 84–89

```
86 Вызывает msMutex.lock()
87 Вызывает msListeners.erase(listener)
88 Вызывает msMutex.unlock()
```

<a id="sym-640657"></a>

## Logger::Listener::~Listener

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 95 · function

```
Logger::Listener::~Listener()
```

Границы Ctags · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-640658"></a>

## Logger::Listener::Listener

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 99 · function

```
Logger::Listener::Listener(int flags)
```

Границы Ctags · строки 99–103

```
102 Пустое тело функции.
```

<a id="sym-640659"></a>

## Logger::Listener::GetFlags

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 105 · function

```
int Logger::Listener::GetFlags() const
```

Границы Ctags · строки 105–108

```
107 Возвращает mFlags
```

<a id="sym-640660"></a>

## Logger::Listener::Assertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 110 · function

```
void Logger::Listener::Assertion(std::string const & message)
```

Передаёт управление Report с аргументами "\nGTE ASSERTION:\n" + message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 110–113

```
112 Вызывает Report("\nGTE ASSERTION:\n" + message)
```

<a id="sym-640661"></a>

## Logger::Listener::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 115 · function

```
void Logger::Listener::Error(std::string const & message)
```

Передаёт управление Report с аргументами "\nGTE ERROR:\n" + message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 115–118

```
117 Вызывает Report("\nGTE ERROR:\n" + message)
```

<a id="sym-640662"></a>

## Logger::Listener::Warning

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 120 · function

```
void Logger::Listener::Warning(std::string const & message)
```

Передаёт управление Report с аргументами "\nGTE WARNING:\n" + message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 120–123

```
122 Вызывает Report("\nGTE WARNING:\n" + message)
```

<a id="sym-640663"></a>

## Logger::Listener::Information

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 125 · function

```
void Logger::Listener::Information(std::string const & message)
```

Передаёт управление Report с аргументами "\nGTE INFORMATION:\n" + message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 125–128

```
127 Вызывает Report("\nGTE INFORMATION:\n" + message)
```

<a id="sym-640664"></a>

## Logger::Listener::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.cpp, строка 130 · function

```
void Logger::Listener::Report(std::string const &)
```

Границы Ctags · строки 130–133

```
131 Пустое тело функции.
```

<a id="sym-640665"></a>

## gte::Logger::Logger

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 29 · prototype

```
gte::Logger::Logger(char const * file,char const * function,int line,std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640650)

Комментарий исходника

```
Construction.  The Logger object is designed to exist only for a
single-line call.  A string is generated from the input parameters and
is used for reporting.
```

<a id="sym-640666"></a>

## gte::Logger::Assertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 33 · prototype

```
void gte::Logger::Assertion()
```

[Разбор связанной реализации](symbols-0641.md#sym-640651)

Комментарий исходника

```
Notify current listeners about the logged information.
```

<a id="sym-640667"></a>

## gte::Logger::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 34 · prototype

```
void gte::Logger::Error()
```

[Разбор связанной реализации](symbols-0641.md#sym-640652)

<a id="sym-640668"></a>

## gte::Logger::Warning

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 35 · prototype

```
void gte::Logger::Warning()
```

[Разбор связанной реализации](symbols-0641.md#sym-640653)

<a id="sym-640669"></a>

## gte::Logger::Information

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 36 · prototype

```
void gte::Logger::Information()
```

[Разбор связанной реализации](symbols-0641.md#sym-640654)

<a id="sym-640670"></a>

## gte::Logger::Listener::~Listener

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 53 · prototype

```
gte::Logger::Listener::~Listener()
```

[Разбор связанной реализации](symbols-0641.md#sym-640657)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-640671"></a>

## gte::Logger::Listener::Listener

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 54 · prototype

```
gte::Logger::Listener::Listener(int flags=LISTEN_FOR_NOTHING)
```

[Разбор связанной реализации](symbols-0641.md#sym-640658)

<a id="sym-640672"></a>

## gte::Logger::Listener::GetFlags

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 57 · prototype

```
int gte::Logger::Listener::GetFlags() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640659)

Комментарий исходника

```
What the listener wants to hear.
```

<a id="sym-640673"></a>

## gte::Logger::Listener::Assertion

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 60 · prototype

```
void gte::Logger::Listener::Assertion(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640660)

Комментарий исходника

```
Handlers for the messages received from the logger.
```

<a id="sym-640674"></a>

## gte::Logger::Listener::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 61 · prototype

```
void gte::Logger::Listener::Error(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640661)

<a id="sym-640675"></a>

## gte::Logger::Listener::Warning

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 62 · prototype

```
void gte::Logger::Listener::Warning(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640662)

<a id="sym-640676"></a>

## gte::Logger::Listener::Information

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 63 · prototype

```
void gte::Logger::Listener::Information(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640663)

<a id="sym-640677"></a>

## gte::Logger::Listener::Report

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 66 · prototype

```
void gte::Logger::Listener::Report(std::string const & message)
```

[Разбор связанной реализации](symbols-0641.md#sym-640664)

<a id="sym-640678"></a>

## gte::Logger::Subscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 71 · prototype

```
void gte::Logger::Subscribe(Listener * listener)
```

[Разбор связанной реализации](symbols-0641.md#sym-640655)

<a id="sym-640679"></a>

## gte::Logger::Unsubscribe

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteLogger.h, строка 72 · prototype

```
void gte::Logger::Unsubscribe(Listener * listener)
```

[Разбор связанной реализации](symbols-0641.md#sym-640656)

<a id="sym-640680"></a>

## gte::MinHeap::MinHeap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 90 · prototype

```
gte::MinHeap::MinHeap(MinHeap const & minHeap)
```

[Разбор связанной реализации](symbols-0641.md#sym-640691)

Комментарий исходника

```
Construction.  The record 'value' members are uninitialized for native
types chosen for ValueType.  If ValueType is of class type, then the
default constructor is used to set the 'value' members.
```

<a id="sym-640681"></a>

## gte::MinHeap::MinHeap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 91 · prototype

```
gte::MinHeap::MinHeap(int maxElements=0)
```

[Разбор связанной реализации](symbols-0641.md#sym-640690)

<a id="sym-640682"></a>

## gte::MinHeap::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 94 · prototype

```
MinHeap & gte::MinHeap::operator =(MinHeap const & minHeap)
```

Комментарий исходника

```
Assignment.
```

<a id="sym-640683"></a>

## gte::MinHeap::Reset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 99 · prototype

```
void gte::MinHeap::Reset(int maxElements)
```

[Разбор связанной реализации](symbols-0641.md#sym-640693)

Комментарий исходника

```
Clear the min-heap so that it has the specified max elements,
mNumElements is zero, and mPointers are set to the natural ordering
of mRecords.
```

<a id="sym-640684"></a>

## gte::MinHeap::GetNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 103 · prototype

```
int gte::MinHeap::GetNumElements() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640694)

Комментарий исходника

```
Get the remaining number of elements in the min-heap.  This number is
in the range {0..maxElements}.
```

<a id="sym-640685"></a>

## gte::MinHeap::GetMinimum

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 108 · prototype

```
bool gte::MinHeap::GetMinimum(KeyType & key,ValueType & value) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640695)

Комментарий исходника

```
Get the root of the min-heap.  The return value is 'true' whenever the
min-heap is not empty.  This function reads the root but does not
remove the element from the min-heap.
```

<a id="sym-640686"></a>

## gte::MinHeap::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 118 · prototype

```
Record * gte::MinHeap::Insert(KeyType const & key,ValueType const & value)
```

[Разбор связанной реализации](symbols-0641.md#sym-640696)

Комментарий исходника

```
Insert into the min-heap the 'value' that corresponds to the 'key'.
The return value is a pointer to the heap record that stores a copy of
'value', and the pointer value is constant for the life of the min-heap.
If you must update a member of the min-heap, say, as illustrated in the
polyline decimation example, pass the pointer to Update:
auto* valueRecord = minHeap.Insert(key, value);
<do whatever>;
minHeap.Update(valueRecord, newValue).
```

<a id="sym-640687"></a>

## gte::MinHeap::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 124 · prototype

```
bool gte::MinHeap::Remove(KeyType & key,ValueType & value)
```

[Разбор связанной реализации](symbols-0641.md#sym-640697)

Комментарий исходника

```
Remove the root of the heap and return its 'key' and 'value members.
The root contains the minimum value of all heap elements.  The return
value is 'true' whenever the min-heap was not empty before the Remove
call.
```

<a id="sym-640688"></a>

## gte::MinHeap::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 130 · prototype

```
void gte::MinHeap::Update(Record * record,ValueType const & value)
```

[Разбор связанной реализации](symbols-0641.md#sym-640698)

Комментарий исходника

```
The value of a heap record must be modified through this function call.
The side effect is that the heap is updated accordingly to restore the
data structure to a min-heap.  The input 'record' should be a pointer
returned by Insert(value); see the comments for the Insert() function.
```

<a id="sym-640689"></a>

## gte::MinHeap::IsValid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 134 · prototype

```
bool gte::MinHeap::IsValid() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640699)

Комментарий исходника

```
Support for debugging.  The functions test whether the data structure
is a valid min-heap.
```

<a id="sym-640690"></a>

## gte::MinHeap::MinHeap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 149 · function

```
gte::MinHeap::MinHeap(int maxElements)
```

Передаёт управление Reset с аргументами maxElements. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Reset(maxElements)
```

<a id="sym-640691"></a>

## gte::MinHeap::MinHeap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 155 · function

```
gte::MinHeap::MinHeap(MinHeap const & minHeap)
```

AST · строки 155–158

```
157 Записывает в *this значение minHeap
```

<a id="sym-640692"></a>

## gte::MinHeap::operator =

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 161 · function

```
MinHeap<KeyType,ValueType> & gte::MinHeap::operator =(MinHeap const & minHeap)
```

Границы Ctags · строки 161–171

```
163 Записывает в mNumElements значение minHeap.mNumElements
164 Записывает в mRecords значение minHeap.mRecords
165 Вызывает mPointers.resize(minHeap.mPointers.size())
166 Перебор — for (auto& record : mRecords)
168   Записывает в mPointers[record.index] значение &record
170 Возвращает *this
```

<a id="sym-640693"></a>

## gte::MinHeap::Reset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 174 · function

```
void gte::MinHeap::Reset(int maxElements)
```

AST · строки 174–192

```
176 Записывает в mNumElements значение 0
177 Если (maxElements > 0)
179   Вызывает mRecords.resize(maxElements)
180   Вызывает mPointers.resize(maxElements)
181   Цикл — for (int i = 0; i < maxElements; ++i)
183     Записывает в mPointers[i] значение &mRecords[i]
184     Записывает в mPointers[i]->index значение i
187 Иначе
189   Вызывает mRecords.clear()
190   Вызывает mPointers.clear()
```

<a id="sym-640694"></a>

## gte::MinHeap::GetNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 195 · function

```
int gte::MinHeap::GetNumElements() const
```

AST · строки 195–198

```
197 Возвращает mNumElements
```

<a id="sym-640695"></a>

## gte::MinHeap::GetMinimum

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 201 · function

```
bool gte::MinHeap::GetMinimum(KeyType & key,ValueType & value) const
```

AST · строки 201–213

```
203 Если (mNumElements > 0)
205   Записывает в key значение mPointers[0]->key
206   Записывает в value значение mPointers[0]->value
207   Возвращает true
209 Иначе
211   Возвращает false
```

<a id="sym-640696"></a>

## gte::MinHeap::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 217 · function

```
MinHeap<KeyType,ValueType>::Record * gte::MinHeap::Insert(KeyType const & key,ValueType const & value)
```

AST · строки 217–259

```
220 Если (mNumElements == static_cast<int>(mRecords.size()))
222   Возвращает nullptr
227 Объявляет — int child = mNumElements++;
228 Объявляет — Record * record = mPointers[child];
229 Записывает в record->key значение key
230 Записывает в record->value значение value
234 Цикл с условием — while (child > 0)
236   Объявляет — int parent = (child - 1) / 2;
237   Если (mPointers[parent]->value <= value)
241     Выходит из ближайшего цикла или switch — break;
248   Записывает в mPointers[child] значение mPointers[parent]
249   Записывает в mPointers[child]->index значение child
252   Записывает в mPointers[parent] значение record
253   Записывает в mPointers[parent]->index значение parent
255   Записывает в child значение parent
258 Возвращает mPointers[child]
```

<a id="sym-640697"></a>

## gte::MinHeap::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 262 · function

```
bool gte::MinHeap::Remove(KeyType & key,ValueType & value)
```

AST · строки 262–319

```
265 Если (mNumElements == 0)
267   Возвращает false
271 Объявляет — Record* root = mPointers[0];
272 Записывает в key значение root->key
273 Записывает в value значение root->value
278 Объявляет — int last = --mNumElements;
279 Объявляет — Record* record = mPointers[last];
280 Объявляет — int parent = 0, child = 1;
281 Цикл с условием — while (child <= last)
283   Если (child < last)
287     Объявляет — int childP1 = child + 1;
288     Если (mPointers[childP1]->value < mPointers[child]->value)
290       Записывает в child значение childP1
294   Если (record->value <= mPointers[child]->value)
297     Выходит из ближайшего цикла или switch — break;
301   Записывает в mPointers[parent] значение mPointers[child]
302   Записывает в mPointers[parent]->index значение parent
304   Записывает в parent значение child
305   Записывает в child значение 2 * child + 1
311 Записывает в mPointers[parent] значение record
312 Записывает в mPointers[parent]->index значение parent
316 Записывает в mPointers[last] значение root
317 Записывает в mPointers[last]->index значение last
318 Возвращает true
```

<a id="sym-640698"></a>

## gte::MinHeap::Update

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 322 · function

```
void gte::MinHeap::Update(Record * record,ValueType const & value)
```

AST · строки 322–417

```
325 Если (!record)
327   Завершает вызов без значения
330 Объявляет — int parent, child, childP1, maxChild;
332 Если (record->value < value)
334   Записывает в record->value значение value
338   Записывает в parent значение record->index
339   Записывает в child значение 2 * parent + 1
340   Цикл с условием — while (child < mNumElements)
343     Записывает в childP1 значение child + 1
344     Если (childP1 < mNumElements)
347       Если (mPointers[child]->value <= mPointers[childP1]->value)
349         Записывает в maxChild значение child
351       Иначе
353         Записывает в maxChild значение childP1
356     Иначе
359       Записывает в maxChild значение child
362     Если (value <= mPointers[maxChild]->value)
366       Выходит из ближайшего цикла или switch — break;
373     Записывает в mPointers[parent] значение mPointers[maxChild]
374     Записывает в mPointers[parent]->index значение parent
377     Записывает в mPointers[maxChild] значение record
378     Записывает в mPointers[maxChild]->index значение maxChild
380     Записывает в parent значение maxChild
381     Записывает в child значение 2 * parent + 1
384 Иначе
384   Если (value < record->value)
386     Записывает в record->value значение value
390     Записывает в child значение record->index
391     Цикл с условием — while (child > 0)
394       Записывает в parent значение (child - 1) / 2
396       Если (mPointers[parent]->value <= value)
400         Выходит из ближайшего цикла или switch — break;
407       Записывает в mPointers[child] значение mPointers[parent]
408       Записывает в mPointers[child]->index значение child
411       Записывает в mPointers[parent] значение record
412       Записывает в mPointers[parent]->index значение parent
414       Записывает в child значение parent
```

<a id="sym-640699"></a>

## gte::MinHeap::IsValid

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteMinHeap.h, строка 420 · function

```
bool gte::MinHeap::IsValid() const
```

AST · строки 420–440

```
422 Цикл — for (int child = 0; child < mNumElements; ++child)
424   Объявляет — int parent = (child - 1) / 2;
425   Если (parent > 0)
427     Если (mPointers[child]->value < mPointers[parent]->value)
429       Возвращает false
432     Если (mPointers[parent]->index != parent)
434       Возвращает false
439 Возвращает true
```

<a id="sym-640700"></a>

## gte::ReversalObject::ReversalObject

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteRangeIteration.h, строка 42 · function

```
gte::ReversalObject::ReversalObject(Iterator begin,Iterator end)
```

AST · строки 42–47

```
43 Инициализирует — : mBegin(begin), mEnd(end)
46 Пустое тело функции.
```

<a id="sym-640701"></a>

## gte::ReversalObject::begin

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteRangeIteration.h, строка 49 · function

```
Iterator gte::ReversalObject::begin() const
```

AST · строки 49–49

```
49 Возвращает mBegin
```

<a id="sym-640702"></a>

## gte::ReversalObject::end

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteRangeIteration.h, строка 50 · function

```
Iterator gte::ReversalObject::end() const
```

AST · строки 50–50

```
50 Возвращает mEnd
```

<a id="sym-640703"></a>

## gte::reverse

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteRangeIteration.h, строка 62 · function

```
ReversalObject<ReverseIterator> gte::reverse(Iterable && range)
```

AST · строки 62–67

```
64 Возвращает ReversalObject<ReverseIterator>( ReverseIterator(std::end(range)), ReverseIterator(std::begin(range)))
```

<a id="sym-640704"></a>

## gte::SharedPtrEQ::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteSharedPtrCompare.h, строка 31 · function

```
bool gte::SharedPtrEQ::operator ()(std::shared_ptr<T> const & sp0,std::shared_ptr<T> const & sp1) const
```

AST · строки 31–34

```
33 Возвращает (sp0 ? (sp1 ? *sp0 == *sp1 : false) : !sp1)
```

<a id="sym-640705"></a>

## gte::SharedPtrNEQ::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteSharedPtrCompare.h, строка 41 · function

```
bool gte::SharedPtrNEQ::operator ()(std::shared_ptr<T> const & sp0,std::shared_ptr<T> const & sp1) const
```

AST · строки 41–44

```
43 Возвращает !SharedPtrEQ<T>()(sp0, sp1)
```

<a id="sym-640706"></a>

## gte::SharedPtrLT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteSharedPtrCompare.h, строка 51 · function

```
bool gte::SharedPtrLT::operator ()(std::shared_ptr<T> const & sp0,std::shared_ptr<T> const & sp1) const
```

AST · строки 51–54

```
53 Возвращает (sp1 ? (!sp0 || *sp0 < *sp1) : false)
```

<a id="sym-640707"></a>

## gte::SharedPtrLTE::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteSharedPtrCompare.h, строка 61 · function

```
bool gte::SharedPtrLTE::operator ()(std::shared_ptr<T> const & sp0,std::shared_ptr<T> const & sp1) const
```

AST · строки 61–64

```
63 Возвращает !SharedPtrLT<T>()(sp1, sp0)
```

<a id="sym-640708"></a>

## gte::SharedPtrGT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteSharedPtrCompare.h, строка 71 · function

```
bool gte::SharedPtrGT::operator ()(std::shared_ptr<T> const & sp0,std::shared_ptr<T> const & sp1) const
```

AST · строки 71–74

```
73 Возвращает SharedPtrLT<T>()(sp1, sp0)
```

<a id="sym-640709"></a>

## gte::SharedPtrGTE::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteSharedPtrCompare.h, строка 81 · function

```
bool gte::SharedPtrGTE::operator ()(std::shared_ptr<T> const & sp0,std::shared_ptr<T> const & sp1) const
```

AST · строки 81–84

```
83 Возвращает !SharedPtrLT<T>()(sp0, sp1)
```

<a id="sym-640710"></a>

## gte::ThreadSafeMap::~ThreadSafeMap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 23 · prototype

```
gte::ThreadSafeMap::~ThreadSafeMap()
```

[Разбор связанной реализации](symbols-0641.md#sym-640719)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-640711"></a>

## gte::ThreadSafeMap::ThreadSafeMap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 24 · prototype

```
gte::ThreadSafeMap::ThreadSafeMap()
```

[Разбор связанной реализации](symbols-0641.md#sym-640720)

<a id="sym-640712"></a>

## gte::ThreadSafeMap::HasElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 27 · prototype

```
bool gte::ThreadSafeMap::HasElements() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640721)

Комментарий исходника

```
All the operations are thread-safe.
```

<a id="sym-640713"></a>

## gte::ThreadSafeMap::Exists

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 28 · prototype

```
bool gte::ThreadSafeMap::Exists(Key key) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640722)

<a id="sym-640714"></a>

## gte::ThreadSafeMap::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 29 · prototype

```
void gte::ThreadSafeMap::Insert(Key key,Value value)
```

[Разбор связанной реализации](symbols-0641.md#sym-640723)

<a id="sym-640715"></a>

## gte::ThreadSafeMap::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 30 · prototype

```
bool gte::ThreadSafeMap::Remove(Key key,Value & value)
```

[Разбор связанной реализации](symbols-0641.md#sym-640724)

<a id="sym-640716"></a>

## gte::ThreadSafeMap::RemoveAll

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 31 · prototype

```
void gte::ThreadSafeMap::RemoveAll()
```

[Разбор связанной реализации](symbols-0641.md#sym-640725)

<a id="sym-640717"></a>

## gte::ThreadSafeMap::Get

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 32 · prototype

```
bool gte::ThreadSafeMap::Get(Key key,Value & value) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640726)

<a id="sym-640718"></a>

## gte::ThreadSafeMap::GatherAll

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 33 · prototype

```
void gte::ThreadSafeMap::GatherAll(std::vector<Value> & values) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640727)

<a id="sym-640719"></a>

## gte::ThreadSafeMap::~ThreadSafeMap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 42 · function

```
gte::ThreadSafeMap::~ThreadSafeMap()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-640720"></a>

## gte::ThreadSafeMap::ThreadSafeMap

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 47 · function

```
gte::ThreadSafeMap::ThreadSafeMap()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-640721"></a>

## gte::ThreadSafeMap::HasElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 52 · function

```
bool gte::ThreadSafeMap::HasElements() const
```

AST · строки 52–61

```
54 Объявляет — bool hasElements;
55 Вызывает mMutex.lock()
57 Записывает в hasElements значение (mMap.size() > 0)
59 Вызывает mMutex.unlock()
60 Возвращает hasElements
```

<a id="sym-640722"></a>

## gte::ThreadSafeMap::Exists

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 64 · function

```
bool gte::ThreadSafeMap::Exists(Key key) const
```

AST · строки 64–73

```
66 Объявляет — bool exists;
67 Вызывает mMutex.lock()
69 Записывает в exists значение (mMap.find(key) != mMap.end())
71 Вызывает mMutex.unlock()
72 Возвращает exists
```

<a id="sym-640723"></a>

## gte::ThreadSafeMap::Insert

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 76 · function

```
void gte::ThreadSafeMap::Insert(Key key,Value value)
```

AST · строки 76–83

```
78 Вызывает mMutex.lock()
80 Записывает в mMap[key] значение value
82 Вызывает mMutex.unlock()
```

<a id="sym-640724"></a>

## gte::ThreadSafeMap::Remove

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 86 · function

```
bool gte::ThreadSafeMap::Remove(Key key,Value & value)
```

AST · строки 86–105

```
88 Объявляет — bool exists;
89 Вызывает mMutex.lock()
91 Объявляет — auto iter = mMap.find(key);
92 Если (iter != mMap.end())
94   Записывает в value значение iter->second
95   Вызывает mMap.erase(iter)
96   Записывает в exists значение true
98 Иначе
100   Записывает в exists значение false
103 Вызывает mMutex.unlock()
104 Возвращает exists
```

<a id="sym-640725"></a>

## gte::ThreadSafeMap::RemoveAll

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 108 · function

```
void gte::ThreadSafeMap::RemoveAll()
```

AST · строки 108–115

```
110 Вызывает mMutex.lock()
112 Вызывает mMap.clear()
114 Вызывает mMutex.unlock()
```

<a id="sym-640726"></a>

## gte::ThreadSafeMap::Get

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 118 · function

```
bool gte::ThreadSafeMap::Get(Key key,Value & value) const
```

AST · строки 118–136

```
120 Объявляет — bool exists;
121 Вызывает mMutex.lock()
123 Объявляет — auto iter = mMap.find(key);
124 Если (iter != mMap.end())
126   Записывает в value значение iter->second
127   Записывает в exists значение true
129 Иначе
131   Записывает в exists значение false
134 Вызывает mMutex.unlock()
135 Возвращает exists
```

<a id="sym-640727"></a>

## gte::ThreadSafeMap::GatherAll

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeMap.h, строка 139 · function

```
void gte::ThreadSafeMap::GatherAll(std::vector<Value> & values) const
```

AST · строки 139–158

```
141 Вызывает mMutex.lock()
143 Если (mMap.size() > 0)
145   Вызывает values.resize(mMap.size())
146   Объявляет — auto viter = values.begin();
147   Перебор — for (auto const& m : mMap)
149     Записывает в *viter++ значение m.second
152 Иначе
154   Вызывает values.clear()
157 Вызывает mMutex.unlock()
```

<a id="sym-640728"></a>

## gte::ThreadSafeQueue::~ThreadSafeQueue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 22 · prototype

```
gte::ThreadSafeQueue::~ThreadSafeQueue()
```

[Разбор связанной реализации](symbols-0641.md#sym-640734)

Комментарий исходника

```
Construction and destruction.
```

<a id="sym-640729"></a>

## gte::ThreadSafeQueue::ThreadSafeQueue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 23 · prototype

```
gte::ThreadSafeQueue::ThreadSafeQueue(size_t maxNumElements=0)
```

[Разбор связанной реализации](symbols-0641.md#sym-640735)

<a id="sym-640730"></a>

## gte::ThreadSafeQueue::GetMaxNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 26 · prototype

```
size_t gte::ThreadSafeQueue::GetMaxNumElements() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640736)

Комментарий исходника

```
All the operations are thread-safe.
```

<a id="sym-640731"></a>

## gte::ThreadSafeQueue::GetNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 27 · prototype

```
size_t gte::ThreadSafeQueue::GetNumElements() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640737)

<a id="sym-640732"></a>

## gte::ThreadSafeQueue::Push

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 28 · prototype

```
bool gte::ThreadSafeQueue::Push(Element const & element)
```

[Разбор связанной реализации](symbols-0641.md#sym-640738)

<a id="sym-640733"></a>

## gte::ThreadSafeQueue::Pop

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 29 · prototype

```
bool gte::ThreadSafeQueue::Pop(Element & element)
```

[Разбор связанной реализации](symbols-0641.md#sym-640739)

<a id="sym-640734"></a>

## gte::ThreadSafeQueue::~ThreadSafeQueue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 39 · function

```
gte::ThreadSafeQueue::~ThreadSafeQueue()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-640735"></a>

## gte::ThreadSafeQueue::ThreadSafeQueue

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 44 · function

```
gte::ThreadSafeQueue::ThreadSafeQueue(size_t maxNumElements)
```

AST · строки 44–48

```
45 Инициализирует — : mMaxNumElements(maxNumElements)
47 Пустое тело функции.
```

<a id="sym-640736"></a>

## gte::ThreadSafeQueue::GetMaxNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 51 · function

```
size_t gte::ThreadSafeQueue::GetMaxNumElements() const
```

AST · строки 51–60

```
53 Объявляет — size_t maxNumElements;
54 Вызывает mMutex.lock()
56 Записывает в maxNumElements значение mMaxNumElements
58 Вызывает mMutex.unlock()
59 Возвращает maxNumElements
```

<a id="sym-640737"></a>

## gte::ThreadSafeQueue::GetNumElements

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 63 · function

```
size_t gte::ThreadSafeQueue::GetNumElements() const
```

AST · строки 63–72

```
65 Объявляет — size_t numElements;
66 Вызывает mMutex.lock()
68 Записывает в numElements значение mQueue.size()
70 Вызывает mMutex.unlock()
71 Возвращает numElements
```

<a id="sym-640738"></a>

## gte::ThreadSafeQueue::Push

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 75 · function

```
bool gte::ThreadSafeQueue::Push(Element const & element)
```

AST · строки 75–92

```
77 Объявляет — bool pushed;
78 Вызывает mMutex.lock()
80 Если (mQueue.size() < mMaxNumElements)
82   Вызывает mQueue.push(element)
83   Записывает в pushed значение true
85 Иначе
87   Записывает в pushed значение false
90 Вызывает mMutex.unlock()
91 Возвращает pushed
```

<a id="sym-640739"></a>

## gte::ThreadSafeQueue::Pop

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteThreadSafeQueue.h, строка 95 · function

```
bool gte::ThreadSafeQueue::Pop(Element & element)
```

AST · строки 95–113

```
97 Объявляет — bool popped;
98 Вызывает mMutex.lock()
100 Если (mQueue.size() > 0)
102   Записывает в element значение mQueue.front()
103   Вызывает mQueue.pop()
104   Записывает в popped значение true
106 Иначе
108   Записывает в popped значение false
111 Вызывает mMutex.unlock()
112 Возвращает popped
```

<a id="sym-640740"></a>

## Timer::Timer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 17 · function

```
Timer::Timer()
```

AST · строки 17–29

```
18 Инициализирует — : mFrequency(0), mInitialTicks(0), mInvFrequency(0.0)
23 Объявляет — LARGE_INTEGER frequency = { 1 }, counter = { 0 };
24 Вызывает QueryPerformanceFrequency(&frequency)
25 Вызывает QueryPerformanceCounter(&counter)
26 Записывает в mFrequency значение static_cast<int64_t>(frequency.QuadPart)
27 Записывает в mInitialTicks значение static_cast<int64_t>(counter.QuadPart)
28 Записывает в mInvFrequency значение 1.0 / static_cast<double>(mFrequency)
```

<a id="sym-640741"></a>

## Timer::GetNanoseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 31 · function

```
int64_t Timer::GetNanoseconds() const
```

AST · строки 31–37

```
33 Объявляет — int64_t ticks = GetTicks();
34 Объявляет — double seconds = mInvFrequency * static_cast<double>(ticks);
35 Объявляет — int64_t nanoseconds = static_cast<int64_t>(std::ceil(1000000000.0 * seconds));
36 Возвращает nanoseconds
```

<a id="sym-640742"></a>

## Timer::GetMicroseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 39 · function

```
int64_t Timer::GetMicroseconds() const
```

AST · строки 39–45

```
41 Объявляет — int64_t ticks = GetTicks();
42 Объявляет — double seconds = mInvFrequency * static_cast<double>(ticks);
43 Объявляет — int64_t microseconds = static_cast<int64_t>(std::ceil(1000000.0 * seconds));
44 Возвращает microseconds
```

<a id="sym-640743"></a>

## Timer::GetMilliseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 47 · function

```
int64_t Timer::GetMilliseconds() const
```

AST · строки 47–53

```
49 Объявляет — int64_t ticks = GetTicks();
50 Объявляет — double seconds = mInvFrequency * static_cast<double>(ticks);
51 Объявляет — int64_t milliseconds = static_cast<int64_t>(std::ceil(1000.0 * seconds));
52 Возвращает milliseconds
```

<a id="sym-640744"></a>

## Timer::GetSeconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 55 · function

```
double Timer::GetSeconds() const
```

AST · строки 55–60

```
57 Объявляет — int64_t ticks = GetTicks();
58 Объявляет — double seconds = mInvFrequency * static_cast<double>(ticks);
59 Возвращает seconds
```

<a id="sym-640745"></a>

## Timer::Reset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 62 · function

```
void Timer::Reset()
```

AST · строки 62–67

```
64 Объявляет — LARGE_INTEGER counter = { 0 };
65 Вызывает QueryPerformanceCounter(&counter)
66 Записывает в mInitialTicks значение static_cast<int64_t>(counter.QuadPart)
```

<a id="sym-640746"></a>

## Timer::GetTicks

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 69 · function

```
int64_t Timer::GetTicks() const
```

AST · строки 69–74

```
71 Объявляет — LARGE_INTEGER counter = { 0 };
72 Вызывает QueryPerformanceCounter(&counter)
73 Возвращает static_cast<int64_t>(counter.QuadPart) - mInitialTicks
```

<a id="sym-640747"></a>

## Timer::Timer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 78 · function

```
Timer::Timer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Reset()
```

<a id="sym-640748"></a>

## Timer::GetNanoseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 83 · function

```
int64_t Timer::GetNanoseconds() const
```

AST · строки 83–88

```
85 Объявляет — auto currentTime = std::chrono::high_resolution_clock::now();
86 Возвращает std::chrono::duration_cast<std::chrono::nanoseconds>( currentTime - mInitialTime).count()
```

<a id="sym-640749"></a>

## Timer::GetMicroseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 90 · function

```
int64_t Timer::GetMicroseconds() const
```

AST · строки 90–95

```
92 Объявляет — auto currentTime = std::chrono::high_resolution_clock::now();
93 Возвращает std::chrono::duration_cast<std::chrono::microseconds>( currentTime - mInitialTime).count()
```

<a id="sym-640750"></a>

## Timer::GetMilliseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 97 · function

```
int64_t Timer::GetMilliseconds() const
```

AST · строки 97–102

```
99 Объявляет — auto currentTime = std::chrono::high_resolution_clock::now();
100 Возвращает std::chrono::duration_cast<std::chrono::milliseconds>( currentTime - mInitialTime).count()
```

<a id="sym-640751"></a>

## Timer::GetSeconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 104 · function

```
double Timer::GetSeconds() const
```

AST · строки 104–108

```
106 Объявляет — int64_t msecs = GetMilliseconds();
107 Возвращает static_cast<double>(msecs) / 1000.0
```

<a id="sym-640752"></a>

## Timer::Reset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.cpp, строка 110 · function

```
void Timer::Reset()
```

AST · строки 110–113

```
112 Записывает в mInitialTime значение std::chrono::high_resolution_clock::now()
```

<a id="sym-640753"></a>

## gte::Timer::Timer

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.h, строка 33 · prototype

```
gte::Timer::Timer()
```

Комментарий исходника

```
Construction of a high-resolution timer (64-bit).
```

<a id="sym-640754"></a>

## gte::Timer::GetNanoseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.h, строка 36 · prototype

```
int64_t gte::Timer::GetNanoseconds() const
```

Комментарий исходника

```
Get the current time relative to the initial time.
```

<a id="sym-640755"></a>

## gte::Timer::GetMicroseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.h, строка 37 · prototype

```
int64_t gte::Timer::GetMicroseconds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-640756"></a>

## gte::Timer::GetMilliseconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.h, строка 38 · prototype

```
int64_t gte::Timer::GetMilliseconds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-640757"></a>

## gte::Timer::GetSeconds

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.h, строка 39 · prototype

```
double gte::Timer::GetSeconds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-640758"></a>

## gte::Timer::Reset

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.h, строка 42 · prototype

```
void gte::Timer::Reset()
```

Комментарий исходника

```
Reset so that the current time is the initial time.
```

<a id="sym-640759"></a>

## gte::Timer::GetTicks

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteTimer.h, строка 47 · prototype

```
int64_t gte::Timer::GetTicks() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640746)

Комментарий исходника

```
Internally use QueryPerformanceCounter.
```

<a id="sym-640760"></a>

## gte::WeakPtrEQ::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWeakPtrCompare.h, строка 24 · function

```
bool gte::WeakPtrEQ::operator ()(std::weak_ptr<T> const & wp0,std::weak_ptr<T> const & wp1) const
```

AST · строки 24–28

```
26 Объявляет — auto sp0 = wp0.lock(), sp1 = wp1.lock();
27 Возвращает (sp0 ? (sp1 ? *sp0 == *sp1 : false) : !sp1)
```

<a id="sym-640761"></a>

## gte::WeakPtrNEQ::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWeakPtrCompare.h, строка 35 · function

```
bool gte::WeakPtrNEQ::operator ()(std::weak_ptr<T> const & wp0,std::weak_ptr<T> const & wp1) const
```

AST · строки 35–38

```
37 Возвращает !WeakPtrEQ<T>()(wp0, wp1)
```

<a id="sym-640762"></a>

## gte::WeakPtrLT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWeakPtrCompare.h, строка 45 · function

```
bool gte::WeakPtrLT::operator ()(std::weak_ptr<T> const & wp0,std::weak_ptr<T> const & wp1) const
```

AST · строки 45–49

```
47 Объявляет — auto sp0 = wp0.lock(), sp1 = wp1.lock();
48 Возвращает (sp1 ? (!sp0 || *sp0 < *sp1) : false)
```

<a id="sym-640763"></a>

## gte::WeakPtrLTE::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWeakPtrCompare.h, строка 56 · function

```
bool gte::WeakPtrLTE::operator ()(std::weak_ptr<T> const & wp0,std::weak_ptr<T> const & wp1) const
```

AST · строки 56–59

```
58 Возвращает !WeakPtrLT<T>()(wp1, wp0)
```

<a id="sym-640764"></a>

## gte::WeakPtrGT::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWeakPtrCompare.h, строка 66 · function

```
bool gte::WeakPtrGT::operator ()(std::weak_ptr<T> const & wp0,std::weak_ptr<T> const & wp1) const
```

AST · строки 66–69

```
68 Возвращает WeakPtrLT<T>()(wp1, wp0)
```

<a id="sym-640765"></a>

## gte::WeakPtrGTE::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWeakPtrCompare.h, строка 76 · function

```
bool gte::WeakPtrGTE::operator ()(std::weak_ptr<T> const & wp0,std::weak_ptr<T> const & wp1) const
```

AST · строки 76–79

```
78 Возвращает !WeakPtrLT<T>()(wp0, wp1)
```

<a id="sym-640766"></a>

## gte::Memcpy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWrapper.cpp, строка 16 · function

```
void gte::Memcpy(void * target,void const * source,size_t count)
```

AST · строки 16–24

```
18 Ветка препроцессора — #if defined(__MSWINDOWS__)
19   Объявляет — errno_t result = memcpy_s(target, count, source, count);
20   Операция — (void)result
21   Ветка препроцессора — #else
22     Вызывает memcpy(target, source, count)
```

<a id="sym-640767"></a>

## gte::Memcpy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWrapper.cpp, строка 26 · function

```
void gte::Memcpy(wchar_t * target,wchar_t const * source,size_t count)
```

AST · строки 26–34

```
28 Ветка препроцессора — #if defined(__MSWINDOWS__)
29   Объявляет — errno_t result = wmemcpy_s(target, count, source, count);
30   Операция — (void)result
31   Ветка препроцессора — #else
32     Вызывает wmemcpy(target, source, count)
```

<a id="sym-640768"></a>

## gte::Memcpy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWrapper.h, строка 18 · prototype

```
void gte::Memcpy(void * target,void const * source,size_t count)
```

[Разбор связанной реализации](symbols-0641.md#sym-640766)

<a id="sym-640769"></a>

## gte::Memcpy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/LowLevel/GteWrapper.h, строка 19 · prototype

```
void gte::Memcpy(wchar_t * target,wchar_t const * source,size_t count)
```

[Разбор связанной реализации](symbols-0641.md#sym-640767)

<a id="sym-640770"></a>

## gte::ACosEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 28 · prototype

```
Real gte::ACosEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640779)

Комментарий исходника

```
The input constraint is x in [0,1].  For example,
float x; // in [0,1]
float result = ACosEstimate<float>::Degree<3>(x);
```

<a id="sym-640771"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 34 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<1>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640780)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-640772"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 35 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<2>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640781)

<a id="sym-640773"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 36 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<3>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640782)

<a id="sym-640774"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 37 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<4>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640783)

<a id="sym-640775"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 38 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<5>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640784)

<a id="sym-640776"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 39 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<6>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640785)

<a id="sym-640777"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 40 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<7>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640786)

<a id="sym-640778"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 41 · prototype

```
Real gte::ACosEstimate::Evaluate(degree<8>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640787)

<a id="sym-640779"></a>

## gte::ACosEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 47 · function

```
Real gte::ACosEstimate::Degree(Real x)
```

AST · строки 47–50

```
49 Возвращает Evaluate(degree<D>(), x)
```

<a id="sym-640780"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 53 · function

```
Real gte::ACosEstimate::Evaluate(degree<1>,Real x)
```

AST · строки 53–60

```
55 Объявляет — Real poly;
56 Записывает в poly значение (Real)GTE_C_ACOS_DEG1_C1
57 Записывает в poly значение (Real)GTE_C_ACOS_DEG1_C0 + poly * x
58 Записывает в poly значение poly * std::sqrt((Real)1 - x)
59 Возвращает poly
```

<a id="sym-640781"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 63 · function

```
Real gte::ACosEstimate::Evaluate(degree<2>,Real x)
```

AST · строки 63–71

```
65 Объявляет — Real poly;
66 Записывает в poly значение (Real)GTE_C_ACOS_DEG2_C2
67 Записывает в poly значение (Real)GTE_C_ACOS_DEG2_C1 + poly * x
68 Записывает в poly значение (Real)GTE_C_ACOS_DEG2_C0 + poly * x
69 Записывает в poly значение poly * std::sqrt((Real)1 - x)
70 Возвращает poly
```

<a id="sym-640782"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 74 · function

```
Real gte::ACosEstimate::Evaluate(degree<3>,Real x)
```

AST · строки 74–83

```
76 Объявляет — Real poly;
77 Записывает в poly значение (Real)GTE_C_ACOS_DEG3_C3
78 Записывает в poly значение (Real)GTE_C_ACOS_DEG3_C2 + poly * x
79 Записывает в poly значение (Real)GTE_C_ACOS_DEG3_C1 + poly * x
80 Записывает в poly значение (Real)GTE_C_ACOS_DEG3_C0 + poly * x
81 Записывает в poly значение poly * std::sqrt((Real)1 - x)
82 Возвращает poly
```

<a id="sym-640783"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 86 · function

```
Real gte::ACosEstimate::Evaluate(degree<4>,Real x)
```

AST · строки 86–96

```
88 Объявляет — Real poly;
89 Записывает в poly значение (Real)GTE_C_ACOS_DEG4_C4
90 Записывает в poly значение (Real)GTE_C_ACOS_DEG4_C3 + poly * x
91 Записывает в poly значение (Real)GTE_C_ACOS_DEG4_C2 + poly * x
92 Записывает в poly значение (Real)GTE_C_ACOS_DEG4_C1 + poly * x
93 Записывает в poly значение (Real)GTE_C_ACOS_DEG4_C0 + poly * x
94 Записывает в poly значение poly * std::sqrt((Real)1 - x)
95 Возвращает poly
```

<a id="sym-640784"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 99 · function

```
Real gte::ACosEstimate::Evaluate(degree<5>,Real x)
```

AST · строки 99–110

```
101 Объявляет — Real poly;
102 Записывает в poly значение (Real)GTE_C_ACOS_DEG5_C5
103 Записывает в poly значение (Real)GTE_C_ACOS_DEG5_C4 + poly * x
104 Записывает в poly значение (Real)GTE_C_ACOS_DEG5_C3 + poly * x
105 Записывает в poly значение (Real)GTE_C_ACOS_DEG5_C2 + poly * x
106 Записывает в poly значение (Real)GTE_C_ACOS_DEG5_C1 + poly * x
107 Записывает в poly значение (Real)GTE_C_ACOS_DEG5_C0 + poly * x
108 Записывает в poly значение poly * std::sqrt((Real)1 - x)
109 Возвращает poly
```

<a id="sym-640785"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 113 · function

```
Real gte::ACosEstimate::Evaluate(degree<6>,Real x)
```

AST · строки 113–125

```
115 Объявляет — Real poly;
116 Записывает в poly значение (Real)GTE_C_ACOS_DEG6_C6
117 Записывает в poly значение (Real)GTE_C_ACOS_DEG6_C5 + poly * x
118 Записывает в poly значение (Real)GTE_C_ACOS_DEG6_C4 + poly * x
119 Записывает в poly значение (Real)GTE_C_ACOS_DEG6_C3 + poly * x
120 Записывает в poly значение (Real)GTE_C_ACOS_DEG6_C2 + poly * x
121 Записывает в poly значение (Real)GTE_C_ACOS_DEG6_C1 + poly * x
122 Записывает в poly значение (Real)GTE_C_ACOS_DEG6_C0 + poly * x
123 Записывает в poly значение poly * std::sqrt((Real)1 - x)
124 Возвращает poly
```

<a id="sym-640786"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 128 · function

```
Real gte::ACosEstimate::Evaluate(degree<7>,Real x)
```

AST · строки 128–141

```
130 Объявляет — Real poly;
131 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C7
132 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C6 + poly * x
133 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C5 + poly * x
134 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C4 + poly * x
135 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C3 + poly * x
136 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C2 + poly * x
137 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C1 + poly * x
138 Записывает в poly значение (Real)GTE_C_ACOS_DEG7_C0 + poly * x
139 Записывает в poly значение poly * std::sqrt((Real)1 - x)
140 Возвращает poly
```

<a id="sym-640787"></a>

## gte::ACosEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteACosEstimate.h, строка 144 · function

```
Real gte::ACosEstimate::Evaluate(degree<8>,Real x)
```

AST · строки 144–158

```
146 Объявляет — Real poly;
147 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C8
148 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C7 + poly * x
149 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C6 + poly * x
150 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C5 + poly * x
151 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C4 + poly * x
152 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C3 + poly * x
153 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C2 + poly * x
154 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C1 + poly * x
155 Записывает в poly значение (Real)GTE_C_ACOS_DEG8_C0 + poly * x
156 Записывает в poly значение poly * std::sqrt((Real)1 - x)
157 Возвращает poly
```

<a id="sym-640788"></a>

## gte::ASinEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteASinEstimate.h, строка 28 · prototype

```
Real gte::ASinEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640789)

Комментарий исходника

```
The input constraint is x in [0,1].  For example,
float x; // in [0,1]
float result = ASinEstimate<float>::Degree<3>(x);
```

<a id="sym-640789"></a>

## gte::ASinEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteASinEstimate.h, строка 34 · function

```
Real gte::ASinEstimate::Degree(Real x)
```

AST · строки 34–37

```
36 Возвращает (Real)GTE_C_HALF_PI - ACosEstimate<Real>::Degree<D>(x)
```

<a id="sym-640790"></a>

## gte::ATanEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 29 · prototype

```
Real gte::ATanEstimate::Degree(Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640798)

Комментарий исходника

```
The input constraint is x in [-1,1].  For example,
float x; // in [-1,1]
float result = ATanEstimate<float>::Degree<3>(x);
```

<a id="sym-640791"></a>

## gte::ATanEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 37 · prototype

```
Real gte::ATanEstimate::DegreeRR(Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640799)

Комментарий исходника

```
The input x can be any real number.  Range reduction is used via
the identities atan(x) = pi/2 - atan(1/x) for x > 0, and
atan(x) = -pi/2 - atan(1/x) for x < 0.  For example,
float x;  // x any real number
float result = ATanEstimate<float>::DegreeRR<3>(x);
```

<a id="sym-640792"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 43 · prototype

```
Real gte::ATanEstimate::Evaluate(degree<3>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640800)

Комментарий исходника

```
Metaprogramming and private implementation to allow specialization of
a template member function.
```

<a id="sym-640793"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 44 · prototype

```
Real gte::ATanEstimate::Evaluate(degree<5>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640801)

<a id="sym-640794"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 45 · prototype

```
Real gte::ATanEstimate::Evaluate(degree<7>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640802)

<a id="sym-640795"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 46 · prototype

```
Real gte::ATanEstimate::Evaluate(degree<9>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640803)

<a id="sym-640796"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 47 · prototype

```
Real gte::ATanEstimate::Evaluate(degree<11>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640804)

<a id="sym-640797"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 48 · prototype

```
Real gte::ATanEstimate::Evaluate(degree<13>,Real x)
```

[Разбор связанной реализации](symbols-0641.md#sym-640805)

<a id="sym-640798"></a>

## gte::ATanEstimate::Degree

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 54 · function

```
Real gte::ATanEstimate::Degree(Real x)
```

AST · строки 54–57

```
56 Возвращает Evaluate(degree<D>(), x)
```

<a id="sym-640799"></a>

## gte::ATanEstimate::DegreeRR

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 61 · function

```
Real gte::ATanEstimate::DegreeRR(Real x)
```

AST · строки 61–75

```
63 Если (std::abs(x) <= (Real)1)
65   Возвращает Degree<D>(x)
67 Иначе
67   Если (x > (Real)1)
69     Возвращает (Real)GTE_C_HALF_PI - Degree<D>((Real)1 / x)
71   Иначе
73     Возвращает (Real)-GTE_C_HALF_PI - Degree<D>((Real)1 / x)
```

<a id="sym-640800"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 78 · function

```
Real gte::ATanEstimate::Evaluate(degree<3>,Real x)
```

AST · строки 78–86

```
80 Объявляет — Real xsqr = x * x;
81 Объявляет — Real poly;
82 Записывает в poly значение (Real)GTE_C_ATAN_DEG3_C1
83 Записывает в poly значение (Real)GTE_C_ATAN_DEG3_C0 + poly * xsqr
84 Записывает в poly значение poly * x
85 Возвращает poly
```

<a id="sym-640801"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 89 · function

```
Real gte::ATanEstimate::Evaluate(degree<5>,Real x)
```

AST · строки 89–98

```
91 Объявляет — Real xsqr = x * x;
92 Объявляет — Real poly;
93 Записывает в poly значение (Real)GTE_C_ATAN_DEG5_C2
94 Записывает в poly значение (Real)GTE_C_ATAN_DEG5_C1 + poly * xsqr
95 Записывает в poly значение (Real)GTE_C_ATAN_DEG5_C0 + poly * xsqr
96 Записывает в poly значение poly * x
97 Возвращает poly
```

<a id="sym-640802"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 101 · function

```
Real gte::ATanEstimate::Evaluate(degree<7>,Real x)
```

AST · строки 101–111

```
103 Объявляет — Real xsqr = x * x;
104 Объявляет — Real poly;
105 Записывает в poly значение (Real)GTE_C_ATAN_DEG7_C3
106 Записывает в poly значение (Real)GTE_C_ATAN_DEG7_C2 + poly * xsqr
107 Записывает в poly значение (Real)GTE_C_ATAN_DEG7_C1 + poly * xsqr
108 Записывает в poly значение (Real)GTE_C_ATAN_DEG7_C0 + poly * xsqr
109 Записывает в poly значение poly * x
110 Возвращает poly
```

<a id="sym-640803"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 114 · function

```
Real gte::ATanEstimate::Evaluate(degree<9>,Real x)
```

AST · строки 114–125

```
116 Объявляет — Real xsqr = x * x;
117 Объявляет — Real poly;
118 Записывает в poly значение (Real)GTE_C_ATAN_DEG9_C4
119 Записывает в poly значение (Real)GTE_C_ATAN_DEG9_C3 + poly * xsqr
120 Записывает в poly значение (Real)GTE_C_ATAN_DEG9_C2 + poly * xsqr
121 Записывает в poly значение (Real)GTE_C_ATAN_DEG9_C1 + poly * xsqr
122 Записывает в poly значение (Real)GTE_C_ATAN_DEG9_C0 + poly * xsqr
123 Записывает в poly значение poly * x
124 Возвращает poly
```

<a id="sym-640804"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 128 · function

```
Real gte::ATanEstimate::Evaluate(degree<11>,Real x)
```

AST · строки 128–140

```
130 Объявляет — Real xsqr = x * x;
131 Объявляет — Real poly;
132 Записывает в poly значение (Real)GTE_C_ATAN_DEG11_C5
133 Записывает в poly значение (Real)GTE_C_ATAN_DEG11_C4 + poly * xsqr
134 Записывает в poly значение (Real)GTE_C_ATAN_DEG11_C3 + poly * xsqr
135 Записывает в poly значение (Real)GTE_C_ATAN_DEG11_C2 + poly * xsqr
136 Записывает в poly значение (Real)GTE_C_ATAN_DEG11_C1 + poly * xsqr
137 Записывает в poly значение (Real)GTE_C_ATAN_DEG11_C0 + poly * xsqr
138 Записывает в poly значение poly * x
139 Возвращает poly
```

<a id="sym-640805"></a>

## gte::ATanEstimate::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteATanEstimate.h, строка 143 · function

```
Real gte::ATanEstimate::Evaluate(degree<13>,Real x)
```

AST · строки 143–156

```
145 Объявляет — Real xsqr = x * x;
146 Объявляет — Real poly;
147 Записывает в poly значение (Real)GTE_C_ATAN_DEG13_C6
148 Записывает в poly значение (Real)GTE_C_ATAN_DEG13_C5 + poly * xsqr
149 Записывает в poly значение (Real)GTE_C_ATAN_DEG13_C4 + poly * xsqr
150 Записывает в poly значение (Real)GTE_C_ATAN_DEG13_C3 + poly * xsqr
151 Записывает в poly значение (Real)GTE_C_ATAN_DEG13_C2 + poly * xsqr
152 Записывает в poly значение (Real)GTE_C_ATAN_DEG13_C1 + poly * xsqr
153 Записывает в poly значение (Real)GTE_C_ATAN_DEG13_C0 + poly * xsqr
154 Записывает в poly значение poly * x
155 Возвращает poly
```

<a id="sym-640806"></a>

## gte::AlignedBox::AlignedBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 27 · prototype

```
gte::AlignedBox::AlignedBox()
```

[Разбор связанной реализации](symbols-0641.md#sym-640815)

Комментарий исходника

```
Construction and destruction.  The default constructor sets the
minimum values to -1 and the maximum values to +1.
```

<a id="sym-640807"></a>

## gte::AlignedBox::AlignedBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 30 · prototype

```
gte::AlignedBox::AlignedBox(Vector<N,Real> const & inMin,Vector<N,Real> const & inMax)
```

[Разбор связанной реализации](symbols-0641.md#sym-640816)

Комментарий исходника

```
Please ensure that inMin[i] <= inMax[i] for all i.
```

<a id="sym-640808"></a>

## gte::AlignedBox::GetCenteredForm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 36 · prototype

```
void gte::AlignedBox::GetCenteredForm(Vector<N,Real> & center,Vector<N,Real> & extent) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640817)

Комментарий исходника

```
Compute the centered representation.  NOTE:  If you set the minimum
and maximum values, compute C and extents, and then recompute the
minimum and maximum values, the numerical round-off errors can lead to
results different from what you started with.
```

<a id="sym-640809"></a>

## gte::AlignedBox::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 44 · prototype

```
bool gte::AlignedBox::operator ==(AlignedBox const & box) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640818)

Комментарий исходника

```
Comparisons to support sorted containers.
```

<a id="sym-640810"></a>

## gte::AlignedBox::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 45 · prototype

```
bool gte::AlignedBox::operator !=(AlignedBox const & box) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640819)

<a id="sym-640811"></a>

## gte::AlignedBox::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 46 · prototype

```
bool gte::AlignedBox::operator <(AlignedBox const & box) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640820)

<a id="sym-640812"></a>

## gte::AlignedBox::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 47 · prototype

```
bool gte::AlignedBox::operator <=(AlignedBox const & box) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640821)

<a id="sym-640813"></a>

## gte::AlignedBox::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 48 · prototype

```
bool gte::AlignedBox::operator >(AlignedBox const & box) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640822)

<a id="sym-640814"></a>

## gte::AlignedBox::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 49 · prototype

```
bool gte::AlignedBox::operator >=(AlignedBox const & box) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640823)

<a id="sym-640815"></a>

## gte::AlignedBox::AlignedBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 61 · function

```
gte::AlignedBox::AlignedBox()
```

AST · строки 61–68

```
63 Цикл — for (int i = 0; i < N; ++i)
65   Записывает в min[i] значение (Real)-1
66   Записывает в max[i] значение (Real)+1
```

<a id="sym-640816"></a>

## gte::AlignedBox::AlignedBox

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 71 · function

```
gte::AlignedBox::AlignedBox(Vector<N,Real> const & inMin,Vector<N,Real> const & inMax)
```

AST · строки 71–79

```
74 Цикл — for (int i = 0; i < N; ++i)
76   Записывает в min[i] значение inMin[i]
77   Записывает в max[i] значение inMax[i]
```

<a id="sym-640817"></a>

## gte::AlignedBox::GetCenteredForm

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 82 · function

```
void gte::AlignedBox::GetCenteredForm(Vector<N,Real> & center,Vector<N,Real> & extent) const
```

AST · строки 82–87

```
85 Записывает в center значение (max + min) * (Real)0.5
86 Записывает в extent значение (max - min) * (Real)0.5
```

<a id="sym-640818"></a>

## gte::AlignedBox::operator ==

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 90 · function

```
bool gte::AlignedBox::operator ==(AlignedBox const & box) const
```

AST · строки 90–93

```
92 Возвращает min == box.min && max == box.max
```

<a id="sym-640819"></a>

## gte::AlignedBox::operator !=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 96 · function

```
bool gte::AlignedBox::operator !=(AlignedBox const & box) const
```

AST · строки 96–99

```
98 Возвращает !operator==(box)
```

<a id="sym-640820"></a>

## gte::AlignedBox::operator <

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 102 · function

```
bool gte::AlignedBox::operator <(AlignedBox const & box) const
```

AST · строки 102–115

```
104 Если (min < box.min)
106   Возвращает true
109 Если (min > box.min)
111   Возвращает false
114 Возвращает max < box.max
```

<a id="sym-640821"></a>

## gte::AlignedBox::operator <=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 118 · function

```
bool gte::AlignedBox::operator <=(AlignedBox const & box) const
```

AST · строки 118–121

```
120 Возвращает operator<(box) || operator==(box)
```

<a id="sym-640822"></a>

## gte::AlignedBox::operator >

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 124 · function

```
bool gte::AlignedBox::operator >(AlignedBox const & box) const
```

AST · строки 124–127

```
126 Возвращает !operator<=(box)
```

<a id="sym-640823"></a>

## gte::AlignedBox::operator >=

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteAlignedBox.h, строка 130 · function

```
bool gte::AlignedBox::operator >=(AlignedBox const & box) const
```

AST · строки 130–133

```
132 Возвращает !operator<(box)
```

<a id="sym-640824"></a>

## gte::ApprCircle2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCircle2.h, строка 34 · prototype

```
unsigned int gte::ApprCircle2::operator ()(int numPoints,Vector2<Real> const * points,unsigned int maxIterations,bool initialCenterIsAverage,Circle2<Real> & circle)
```

[Разбор связанной реализации](symbols-0641.md#sym-640825)

<a id="sym-640825"></a>

## gte::ApprCircle2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCircle2.h, строка 41 · function

```
unsigned int gte::ApprCircle2::operator ()(int numPoints,Vector2<Real> const * points,unsigned int maxIterations,bool initialCenterIsAverage,Circle2<Real> & circle)
```

AST · строки 41–98

```
46 Объявляет — Vector2<Real> average = points[0];
47 Цикл — for (int i = 1; i < numPoints; ++i)
49   Обновляет average операцией += с points[i]
51 Объявляет — Real invNumPoints = ((Real)1) / static_cast<Real>(numPoints);
52 Обновляет average операцией *= с invNumPoints
55 Если (initialCenterIsAverage)
57   Записывает в circle.center значение average
59 Иначе
61   Вызывает ApprQuadraticCircle2<Real>()(numPoints, points, circle)
64 Объявляет — unsigned int iteration;
65 Цикл — for (iteration = 0; iteration < maxIterations; ++iteration)
68   Объявляет — Vector2<Real> current = circle.center;
71   Объявляет — Real lenAverage = (Real)0;
72   Объявляет — Vector2<Real> derLenAverage = Vector2<Real>::Zero();
73   Цикл — for (int i = 0; i < numPoints; ++i)
75     Объявляет — Vector2<Real> diff = points[i] - circle.center;
76     Объявляет — Real length = Length(diff);
77     Если (length >(Real)0)
79       Обновляет lenAverage операцией += с length
80       Объявляет — Real invLength = ((Real)1) / length;
81       Обновляет derLenAverage операцией -= с invLength * diff
84   Обновляет lenAverage операцией *= с invNumPoints
85   Обновляет derLenAverage операцией *= с invNumPoints
87   Записывает в circle.center значение average + lenAverage * derLenAverage
88   Записывает в circle.radius значение lenAverage
90   Объявляет — Vector2<Real> diff = circle.center - current;
91   Если (diff == Vector2<Real>::Zero())
93     Выходит из ближайшего цикла или switch — break;
97 Возвращает ++iteration
```

<a id="sym-640826"></a>

## gte::ApprCone3::ApprCone3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCone3.h, строка 42 · function

```
gte::ApprCone3::ApprCone3()
```

AST · строки 42–79

```
43 Инициализирует — : mNumPoints(0), mPoints(nullptr)
48 Записывает в mFFunction значение [this](GVector<Real> const& P, GVector<Real>& F) { Vector<3, Real> V = { P[0], P[1], P[2] }; Vector<3, Real> W = { P[3], P[4], P[5] }; for (int i = 0; i < mNumPoints; ++i) { Vector<3, Real> delta = V - mPoints[i]; Real deltaDotW = Dot(delta, W); F[i] = Dot(delta, delta) - deltaDotW * deltaDotW; } }
62 Записывает в mJFunction значение [this](GVector<Real> const& P, GMatrix<Real>& J) { Vector<3, Real> V = { P[0], P[1], P[2] }; Vector<3, Real> W = { P[3], P[4], P[5] }; for (int row = 0; row < mNumPoints; ++row) { Vector<3, Real> delta = V - mPoints[row]; Real deltaDotW = Dot(delta, W); Vector<3, Real> temp0 = delta - deltaDotW * W; Vector<3, Real> temp1 = deltaDotW * delta; for (int col = 0; col < 3; ++col) { J(row, col) = (Real)2 * temp0[col]; J(row, col + 3) = (Real)-2 * temp1[col]; } } }
```

<a id="sym-640827"></a>

## gte::ApprCone3::ApprCone3::__anon83ab81ba0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCone3.h, строка 49 · function

```
gte::ApprCone3::ApprCone3::__anon83ab81ba0102(GVector<Real> const& P, GVector<Real>& F)
```

Лямбда AST · строки 49–58

```
48 Захват лямбды — [this]
50 Объявляет — Vector<3, Real> V = { P[0], P[1], P[2] };
51 Объявляет — Vector<3, Real> W = { P[3], P[4], P[5] };
52 Цикл — for (int i = 0; i < mNumPoints; ++i)
54   Объявляет — Vector<3, Real> delta = V - mPoints[i];
55   Объявляет — Real deltaDotW = Dot(delta, W);
56   Записывает в F[i] значение Dot(delta, delta) - deltaDotW * deltaDotW
```

<a id="sym-640828"></a>

## gte::ApprCone3::ApprCone3::__anon83ab81ba0202

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCone3.h, строка 63 · function

```
gte::ApprCone3::ApprCone3::__anon83ab81ba0202(GVector<Real> const& P, GMatrix<Real>& J)
```

Лямбда AST · строки 63–78

```
62 Захват лямбды — [this]
64 Объявляет — Vector<3, Real> V = { P[0], P[1], P[2] };
65 Объявляет — Vector<3, Real> W = { P[3], P[4], P[5] };
66 Цикл — for (int row = 0; row < mNumPoints; ++row)
68   Объявляет — Vector<3, Real> delta = V - mPoints[row];
69   Объявляет — Real deltaDotW = Dot(delta, W);
70   Объявляет — Vector<3, Real> temp0 = delta - deltaDotW * W;
71   Объявляет — Vector<3, Real> temp1 = deltaDotW * delta;
72   Цикл — for (int col = 0; col < 3; ++col)
74     Записывает в J(row, col) значение (Real)2 * temp0[col]
75     Записывает в J(row, col + 3) значение (Real)-2 * temp1[col]
```

<a id="sym-640829"></a>

## gte::ApprCone3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCone3.h, строка 91 · function

```
GaussNewtonMinimizer<Real>::Result gte::ApprCone3::operator ()(int numPoints,Vector<3,Real> const * points,size_t maxIterations,Real updateLengthTolerance,Real errorDifferenceTolerance,bool useConeInputAsInitialGuess,Vector<3,Real> & coneVertex,Vector<3,Real> & coneAxis,Real & coneAngle)
```

AST · строки 91–144

```
96 Записывает в mNumPoints значение numPoints
97 Записывает в mPoints значение points
98 Объявляет — GaussNewtonMinimizer<Real> minimizer(6, mNumPoints, mFFunction, mJFunction);
100 Объявляет — Real coneCosAngle;
101 Если (useConeInputAsInitialGuess)
103   Вызывает Normalize(coneAxis)
104   Записывает в coneCosAngle значение std::cos(coneAngle)
106 Иначе
108   Вызывает ComputeInitialCone(coneVertex, coneAxis, coneCosAngle)
112 Объявляет — GVector<Real> initial(6);
113 Записывает в initial[0] значение coneVertex[0]
114 Записывает в initial[1] значение coneVertex[1]
115 Записывает в initial[2] значение coneVertex[2]
118 Записывает в initial[3] значение coneAxis[0] / coneCosAngle
119 Записывает в initial[4] значение coneAxis[1] / coneCosAngle
120 Записывает в initial[5] значение coneAxis[2] / coneCosAngle
122 Объявляет — auto result = minimizer(initial, maxIterations, updateLengthTolerance, errorDifferenceTolerance);
128 Цикл — for (int i = 0; i < 3; ++i)
130   Записывает в coneVertex[i] значение result.minLocation[i]
131   Записывает в coneAxis[i] значение result.minLocation[i + 3]
138 Записывает в coneCosAngle значение std::min((Real)1 / Normalize(coneAxis), (Real)1)
139 Записывает в coneAngle значение std::acos(coneCosAngle)
141 Записывает в mNumPoints значение 0
142 Записывает в mPoints значение nullptr
143 Возвращает result
```

<a id="sym-640830"></a>

## gte::ApprCone3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCone3.h, строка 152 · function

```
LevenbergMarquardtMinimizer<Real>::Result gte::ApprCone3::operator ()(int numPoints,Vector<3,Real> const * points,size_t maxIterations,Real updateLengthTolerance,Real errorDifferenceTolerance,Real lambdaFactor,Real lambdaAdjust,size_t maxAdjustments,bool useConeInputAsInitialGuess,Vector<3,Real> & coneVertex,Vector<3,Real> & coneAxis,Real & coneAngle)
```

AST · строки 152–206

```
158 Записывает в mNumPoints значение numPoints
159 Записывает в mPoints значение points
160 Объявляет — LevenbergMarquardtMinimizer<Real> minimizer(6, mNumPoints, mFFunction, mJFunction);
162 Объявляет — Real coneCosAngle;
163 Если (useConeInputAsInitialGuess)
165   Вызывает Normalize(coneAxis)
166   Записывает в coneCosAngle значение std::cos(coneAngle)
168 Иначе
170   Вызывает ComputeInitialCone(coneVertex, coneAxis, coneCosAngle)
174 Объявляет — GVector<Real> initial(6);
175 Записывает в initial[0] значение coneVertex[0]
176 Записывает в initial[1] значение coneVertex[1]
177 Записывает в initial[2] значение coneVertex[2]
180 Записывает в initial[3] значение coneAxis[0] / coneCosAngle
181 Записывает в initial[4] значение coneAxis[1] / coneCosAngle
182 Записывает в initial[5] значение coneAxis[2] / coneCosAngle
184 Объявляет — auto result = minimizer(initial, maxIterations, updateLengthTolerance, errorDifferenceTolerance, lambdaFactor, lambdaAdjust, maxAdjustments);
190 Цикл — for (int i = 0; i < 3; ++i)
192   Записывает в coneVertex[i] значение result.minLocation[i]
193   Записывает в coneAxis[i] значение result.minLocation[i + 3]
200 Записывает в coneCosAngle значение std::min((Real)1 / Normalize(coneAxis), (Real)1)
201 Записывает в coneAngle значение std::acos(coneCosAngle)
203 Записывает в mNumPoints значение 0
204 Записывает в mPoints значение nullptr
205 Возвращает result
```

<a id="sym-640831"></a>

## gte::ApprCone3::ComputeInitialCone

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCone3.h, строка 209 · function

```
void gte::ApprCone3::ComputeInitialCone(Vector<3,Real> & coneVertex,Vector<3,Real> & coneAxis,Real & coneCosAngle)
```

AST · строки 209–333

```
212 Объявляет — Vector<3, Real> center{ (Real)0, (Real)0, (Real)0 };
213 Объявляет — Real const invNumPoints = (Real)1 / (Real)mNumPoints;
214 Цикл — for (int i = 0; i < mNumPoints; ++i)
216   Обновляет center операцией += с mPoints[i]
218 Обновляет center операцией *= с invNumPoints
221 Записывает в coneAxis значение { (Real)0, (Real)0, (Real)0 }
222 Цикл — for (int i = 0; i < mNumPoints; ++i)
224   Объявляет — Vector<3, Real> diff = mPoints[i] - center;
225   Обновляет coneAxis операцией += с Dot(diff, diff) * diff
227 Обновляет coneAxis операцией *= с invNumPoints
228 Вызывает Normalize(coneAxis)
232 Объявляет — Real c10 = (Real)0, c20 = (Real)0, c30 = (Real)0, c01 = (Real)0;
233 Объявляет — Real c02 = (Real)0, c11 = (Real)0, c21 = (Real)0;
234 Цикл — for (int i = 0; i < mNumPoints; ++i)
236   Объявляет — Vector<3, Real> diff = mPoints[i] - center;
237   Объявляет — Real ai = Dot(coneAxis, diff);
238   Объявляет — Real aisqr = ai * ai;
239   Объявляет — Real bi = Dot(diff, diff);
240   Обновляет c10 операцией += с ai
241   Обновляет c20 операцией += с aisqr
242   Обновляет c30 операцией += с aisqr * ai
243   Обновляет c01 операцией += с bi
244   Обновляет c02 операцией += с bi * bi
245   Обновляет c11 операцией += с ai * bi
246   Обновляет c21 операцией += с aisqr * bi
248 Обновляет c10 операцией *= с invNumPoints
249 Обновляет c20 операцией *= с invNumPoints
250 Обновляет c30 операцией *= с invNumPoints
251 Обновляет c01 операцией *= с invNumPoints
252 Обновляет c02 операцией *= с invNumPoints
253 Обновляет c11 операцией *= с invNumPoints
254 Обновляет c21 операцией *= с invNumPoints
257 Объявляет — Real e0 = (Real)3 * c10;
258 Объявляет — Real e1 = (Real)2 * c20 + c01;
259 Объявляет — Real e2 = c11;
260 Объявляет — Real e3 = (Real)3 * c20;
261 Объявляет — Real e4 = c30;
264 Объявляет — Real g0 = c11 * c21 - c02 * c30;
265 Объявляет — Real g1 = c01 * c21 - (Real)3 * c02 * c20 + (Real)2 * (c20 * c21 - c11 * (c30 - c11));
266 Объявляет — Real g2 = (Real)3 * (c11 * (c01 - c20) + c10 * (c21 - c02));
267 Объявляет — Real g3 = c21 - c02 + c01 * (c01 + c20) + (Real)2 * (c10 * (c30 - c11) - c20 * c20);
268 Объявляет — Real g4 = c30 - c11 + c10 * (c01 - c20);
271 Объявляет — std::map<Real, int> rmMap;
272 Вызывает RootsPolynomial<Real>::SolveQuartic(g0, g1, g2, g3, g4, rmMap)
280 Объявляет — std::vector<std::array<Real, 3>> info;
281 Объявляет — Real s, t;
282 Перебор — for (auto const& element : rmMap)
284   Записывает в t значение element.first
285   Если (t > (Real)0)
287     Объявляет — Real p3 = e2 + t * (e1 + t * (e0 + t));
288     Если (p3 != (Real)0)
290       Объявляет — Real q3 = e4 + t * (e3 + t * (e0 + t));
291       Записывает в s значение q3 / p3
292       Если ((Real)0 < s && s < (Real)1)
294         Объявляет — Real error(0);
295         Цикл — for (int i = 0; i < mNumPoints; ++i)
297           Объявляет — Vector<3, Real> diff = mPoints[i] - center;
298           Объявляет — Real ai = Dot(coneAxis, diff);
299           Объявляет — Real bi = Dot(diff, diff);
300           Объявляет — Real tpai = t + ai;
301           Объявляет — Real Fi = s * (bi + t * ((Real)2 * ai + t)) - tpai * tpai;
302           Обновляет error операцией += с Fi * Fi
304         Обновляет error операцией *= с invNumPoints
305         Объявляет — std::array<Real, 3> item = {{ s, t, error }};
306         Вызывает info.push_back(item)
312 Объявляет — Real minError = std::numeric_limits<Real>::max();
313 Объявляет — std::array<Real, 3> minItem = {{ (Real)0, (Real)0, minError }};
314 Перебор — for (auto const& item : info)
316   Если (item[2] < minError)
318     Записывает в minItem значение item
322 Если (minItem[2] < std::numeric_limits<Real>::max())
325   Записывает в coneVertex значение center - minItem[1] * coneAxis
326   Записывает в coneCosAngle значение std::sqrt(minItem[0])
328 Иначе
330   Записывает в coneVertex значение center
331   Записывает в coneCosAngle значение (Real)GTE_C_INV_SQRT_2
```

<a id="sym-640832"></a>

## gte::ApprCylinder3::ApprCylinder3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 44 · function

```
gte::ApprCylinder3::ApprCylinder3(unsigned int numThreads,unsigned int numThetaSamples,unsigned int numPhiSamples)
```

AST · строки 44–54

```
45 Инициализирует — : mConstructorType(FIT_BY_HEMISPHERE_SEARCH), mNumThreads(numThreads), mNumThetaSamples(numThetaSamples), mNumPhiSamples(numPhiSamples), mEigenIndex(0), mInvNumPoints((Real)0)
53 Записывает в mCylinderAxis значение { (Real)0, (Real)0, (Real)0 }
```

<a id="sym-640833"></a>

## gte::ApprCylinder3::ApprCylinder3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 66 · function

```
gte::ApprCylinder3::ApprCylinder3(unsigned int eigenIndex)
```

AST · строки 66–76

```
67 Инициализирует — : mConstructorType(FIT_USING_COVARIANCE_EIGENVECTOR), mNumThreads(0), mNumThetaSamples(0), mNumPhiSamples(0), mEigenIndex(eigenIndex), mInvNumPoints((Real)0)
75 Записывает в mCylinderAxis значение { (Real)0, (Real)0, (Real)0 }
```

<a id="sym-640834"></a>

## gte::ApprCylinder3::ApprCylinder3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 83 · function

```
gte::ApprCylinder3::ApprCylinder3(Vector3<Real> const & cylinderAxis)
```

AST · строки 83–94

```
84 Инициализирует — : mConstructorType(FIT_USING_SPECIFIED_AXIS), mNumThreads(0), mNumThetaSamples(0), mNumPhiSamples(0), mEigenIndex(0), mCylinderAxis(cylinderAxis), mInvNumPoints((Real)0)
93 Вызывает Normalize(mCylinderAxis, true)
```

<a id="sym-640835"></a>

## gte::ApprCylinder3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 102 · function

```
Real gte::ApprCylinder3::operator ()(unsigned int numPoints,Vector3<Real> const * points,Cylinder3<Real> & cylinder)
```

AST · строки 102–194

```
104 Вызывает mX.clear()
105 Записывает в mInvNumPoints значение (Real)0
106 Записывает в cylinder.axis.origin значение Vector3<Real>::Zero()
107 Записывает в cylinder.axis.direction значение Vector3<Real>::Zero()
108 Записывает в cylinder.radius значение (Real)0
109 Записывает в cylinder.height значение (Real)0
112 Если (numPoints < 6 || !points)
114   Возвращает std::numeric_limits<Real>::max()
117 Объявляет — Vector3<Real> average;
118 Вызывает Preprocess(numPoints, points, average)
123 Объявляет — Vector3<Real> minPC, minW;
124 Объявляет — Real minRSqr, minError;
126 Если (mConstructorType == FIT_BY_HEMISPHERE_SEARCH)
129   Если (mNumThetaSamples == 0 || mNumPhiSamples == 0)
131     Возвращает std::numeric_limits<Real>::max()
136   Если (mNumThreads == 0)
139     Записывает в minError значение ComputeSingleThreaded(minPC, minW, minRSqr)
141   Иначе
144     Записывает в minError значение ComputeMultiThreaded(minPC, minW, minRSqr)
147 Иначе
147   Если (mConstructorType == FIT_USING_COVARIANCE_EIGENVECTOR)
150     Если (mEigenIndex >= 3)
152       Возвращает std::numeric_limits<Real>::max()
160     Записывает в minError значение ComputeUsingCovariance(minPC, minW, minRSqr)
162   Иначе
165     Если (mCylinderAxis == Vector3<Real>::Zero())
167       Возвращает std::numeric_limits<Real>::max()
170     Записывает в minError значение ComputeUsingDirection(minPC, minW, minRSqr)
174 Записывает в cylinder.axis.origin значение minPC + average
175 Записывает в cylinder.axis.direction значение minW
178 Записывает в cylinder.radius значение std::sqrt(minRSqr)
183 Объявляет — Real tmin = (Real)0, tmax = (Real)0;
184 Цикл — for (unsigned int i = 0; i < numPoints; ++i)
186   Объявляет — Real t = Dot(cylinder.axis.direction, points[i] - cylinder.axis.origin);
187   Записывает в tmin значение std::min(t, tmin)
188   Записывает в tmax значение std::max(t, tmax)
191 Обновляет cylinder.axis.origin операцией += с ((tmin + tmax) * (Real)0.5) * cylinder.axis.direction
192 Записывает в cylinder.height значение tmax - tmin
193 Возвращает minError
```

<a id="sym-640836"></a>

## gte::ApprCylinder3::Preprocess

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 204 · function

```
void gte::ApprCylinder3::Preprocess(unsigned int numPoints,Vector3<Real> const * points,Vector3<Real> & average)
```

AST · строки 204–268

```
206 Вызывает mX.resize(numPoints)
207 Записывает в mInvNumPoints значение (Real)1 / (Real)numPoints
210 Вызывает average.MakeZero()
211 Цикл — for (unsigned int i = 0; i < numPoints; ++i)
213   Обновляет average операцией += с points[i]
215 Обновляет average операцией *= с mInvNumPoints
216 Цикл — for (unsigned int i = 0; i < numPoints; ++i)
218   Записывает в mX[i] значение points[i] - average
221 Объявляет — Vector<6, Real> zero{ (Real)0 };
222 Объявляет — std::vector<Vector<6, Real>> products(mX.size(), zero);
223 Записывает в mMu значение zero
224 Цикл — for (size_t i = 0; i < mX.size(); ++i)
226   Записывает в products[i][0] значение mX[i][0] * mX[i][0]
227   Записывает в products[i][1] значение mX[i][0] * mX[i][1]
228   Записывает в products[i][2] значение mX[i][0] * mX[i][2]
229   Записывает в products[i][3] значение mX[i][1] * mX[i][1]
230   Записывает в products[i][4] значение mX[i][1] * mX[i][2]
231   Записывает в products[i][5] значение mX[i][2] * mX[i][2]
232   Обновляет mMu[0] операцией += с products[i][0]
233   Обновляет mMu[1] операцией += с (Real)2 * products[i][1]
234   Обновляет mMu[2] операцией += с (Real)2 * products[i][2]
235   Обновляет mMu[3] операцией += с products[i][3]
236   Обновляет mMu[4] операцией += с (Real)2 * products[i][4]
237   Обновляет mMu[5] операцией += с products[i][5]
239 Обновляет mMu операцией *= с mInvNumPoints
241 Вызывает mF0.MakeZero()
242 Вызывает mF1.MakeZero()
243 Вызывает mF2.MakeZero()
244 Цикл — for (size_t i = 0; i < mX.size(); ++i)
246   Объявляет — Vector<6, Real> delta;
247   Записывает в delta[0] значение products[i][0] - mMu[0]
248   Записывает в delta[1] значение (Real)2 * products[i][1] - mMu[1]
249   Записывает в delta[2] значение (Real)2 * products[i][2] - mMu[2]
250   Записывает в delta[3] значение products[i][3] - mMu[3]
251   Записывает в delta[4] значение (Real)2 * products[i][4] - mMu[4]
252   Записывает в delta[5] значение products[i][5] - mMu[5]
253   Обновляет mF0(0, 0) операцией += с products[i][0]
254   Обновляет mF0(0, 1) операцией += с products[i][1]
255   Обновляет mF0(0, 2) операцией += с products[i][2]
256   Обновляет mF0(1, 1) операцией += с products[i][3]
257   Обновляет mF0(1, 2) операцией += с products[i][4]
258   Обновляет mF0(2, 2) операцией += с products[i][5]
259   Обновляет mF1 операцией += с OuterProduct(mX[i], delta)
260   Обновляет mF2 операцией += с OuterProduct(delta, delta)
262 Обновляет mF0 операцией *= с mInvNumPoints
263 Записывает в mF0(1, 0) значение mF0(0, 1)
264 Записывает в mF0(2, 0) значение mF0(0, 2)
265 Записывает в mF0(2, 1) значение mF0(1, 2)
266 Обновляет mF1 операцией *= с mInvNumPoints
267 Обновляет mF2 операцией *= с mInvNumPoints
```

<a id="sym-640837"></a>

## gte::ApprCylinder3::ComputeUsingDirection

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 270 · function

```
Real gte::ApprCylinder3::ComputeUsingDirection(Vector3<Real> & minPC,Vector3<Real> & minW,Real & minRSqr)
```

AST · строки 270–274

```
272 Записывает в minW значение mCylinderAxis
273 Возвращает G(minW, minPC, minRSqr)
```

<a id="sym-640838"></a>

## gte::ApprCylinder3::ComputeUsingCovariance

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 276 · function

```
Real gte::ApprCylinder3::ComputeUsingCovariance(Vector3<Real> & minPC,Vector3<Real> & minW,Real & minRSqr)
```

AST · строки 276–291

```
278 Объявляет — Matrix3x3<Real> covar = Matrix3x3<Real>::Zero();
279 Перебор — for (auto const& X : mX)
281   Обновляет covar операцией += с OuterProduct(X, X)
283 Обновляет covar операцией *= с mInvNumPoints
284 Объявляет — std::array<Real, 3> eval;
285 Объявляет — std::array<std::array<Real, 3>, 3> evec;
286 Вызывает SymmetricEigensolver3x3<Real>()( covar(0, 0), covar(0, 1), covar(0, 2), covar(1, 1), covar(1, 2), covar(2, 2), true, +1, eval, evec)
289 Записывает в minW значение evec[mEigenIndex]
290 Возвращает G(minW, minPC, minRSqr)
```

<a id="sym-640839"></a>

## gte::ApprCylinder3::ComputeSingleThreaded

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 293 · function

```
Real gte::ApprCylinder3::ComputeSingleThreaded(Vector3<Real> & minPC,Vector3<Real> & minW,Real & minRSqr)
```

AST · строки 293–327

```
295 Объявляет — Real const iMultiplier = (Real)GTE_C_TWO_PI / (Real)mNumThetaSamples;
296 Объявляет — Real const jMultiplier = (Real)GTE_C_HALF_PI / (Real)mNumPhiSamples;
299 Записывает в minW значение { (Real)0, (Real)0, (Real)1 }
300 Объявляет — Real minError = G(minW, minPC, minRSqr);
302 Цикл — for (unsigned int j = 1; j <= mNumPhiSamples; ++j)
304   Объявляет — Real phi = jMultiplier * static_cast<Real>(j);
305   Объявляет — Real csphi = std::cos(phi);
306   Объявляет — Real snphi = std::sin(phi);
307   Цикл — for (unsigned int i = 0; i < mNumThetaSamples; ++i)
309     Объявляет — Real theta = iMultiplier * static_cast<Real>(i);
310     Объявляет — Real cstheta = std::cos(theta);
311     Объявляет — Real sntheta = std::sin(theta);
312     Объявляет — Vector3<Real> W{ cstheta * snphi, sntheta * snphi, csphi };
313     Объявляет — Vector3<Real> PC;
314     Объявляет — Real rsqr;
315     Объявляет — Real error = G(W, PC, rsqr);
316     Если (error < minError)
318       Записывает в minError значение error
319       Записывает в minRSqr значение rsqr
320       Записывает в minW значение W
321       Записывает в minPC значение PC
326 Возвращает minError
```

<a id="sym-640840"></a>

## gte::ApprCylinder3::ComputeMultiThreaded

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 329 · function

```
Real gte::ApprCylinder3::ComputeMultiThreaded(Vector3<Real> & minPC,Vector3<Real> & minW,Real & minRSqr)
```

AST · строки 329–409

```
331 Объявляет — Real const iMultiplier = (Real)GTE_C_TWO_PI / (Real)mNumThetaSamples;
332 Объявляет — Real const jMultiplier = (Real)GTE_C_HALF_PI / (Real)mNumPhiSamples;
335 Записывает в minW значение { (Real)0, (Real)0, (Real)1 }
336 Объявляет — Real minError = G(minW, minPC, minRSqr);
338 Операция — struct Local { Real error; Real rsqr; Vector3<Real> W; Vector3<Real> PC; unsigned int jmin; unsigned int jmax; }
348 Объявляет — std::vector<Local> local(mNumThreads);
349 Объявляет — unsigned int numPhiSamplesPerThread = mNumPhiSamples / mNumThreads;
350 Цикл — for (unsigned int t = 0; t < mNumThreads; ++t)
352   Записывает в local[t].error значение std::numeric_limits<Real>::max()
353   Записывает в local[t].rsqr значение (Real)0
354   Записывает в local[t].W значение Vector3<Real>::Zero()
355   Записывает в local[t].PC значение Vector3<Real>::Zero()
356   Записывает в local[t].jmin значение numPhiSamplesPerThread * t
357   Записывает в local[t].jmax значение numPhiSamplesPerThread * (t + 1)
359 Записывает в local[mNumThreads - 1].jmax значение mNumPhiSamples + 1
361 Объявляет — std::vector<std::thread> process(mNumThreads);
362 Цикл — for (unsigned int t = 0; t < mNumThreads; ++t)
364   Записывает в process[t] значение std::thread ( [this, t, iMultiplier, jMultiplier, &local]() { for (unsigned int j = local[t].jmin; j < local[t].jmax; ++j) { Real phi = jMultiplier * static_cast<Real>(j); // in [0,pi/2] Real csphi = std::cos(phi); Real snphi = std::sin(phi); for (unsigned int i = 0; i < mNumThetaSamples; ++i) { Real theta = iMultiplier * static_cast<Real>(i); // in [0,2*pi) Real cstheta = std::cos(theta); Real sntheta = std::sin(theta); Vector3<Real> W{ cstheta * snphi, sntheta * snphi, csphi }; Vector3<Real> PC; Real rsqr; Real error = G(W, PC, rsqr); if (error < local[t].error) { local[t].error = error; local[t].rsqr = rsqr; local[t].W = W; local[t].PC = PC; } } } } )
395 Цикл — for (unsigned int t = 0; t < mNumThreads; ++t)
397   Вызывает process[t].join()
399   Если (local[t].error < minError)
401     Записывает в minError значение local[t].error
402     Записывает в minRSqr значение local[t].rsqr
403     Записывает в minW значение local[t].W
404     Записывает в minPC значение local[t].PC
408 Возвращает minError
```

<a id="sym-640841"></a>

## gte::ApprCylinder3::ComputeMultiThreaded::__anonb8cd96ef0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 367 · function

```
gte::ApprCylinder3::ComputeMultiThreaded::__anonb8cd96ef0102()
```

Лямбда AST · строки 367–391

```
366 Захват лямбды — [this, t, iMultiplier, jMultiplier, &local]
368 Цикл — for (unsigned int j = local[t].jmin; j < local[t].jmax; ++j)
370   Объявляет — Real phi = jMultiplier * static_cast<Real>(j);
371   Объявляет — Real csphi = std::cos(phi);
372   Объявляет — Real snphi = std::sin(phi);
373   Цикл — for (unsigned int i = 0; i < mNumThetaSamples; ++i)
375     Объявляет — Real theta = iMultiplier * static_cast<Real>(i);
376     Объявляет — Real cstheta = std::cos(theta);
377     Объявляет — Real sntheta = std::sin(theta);
378     Объявляет — Vector3<Real> W{ cstheta * snphi, sntheta * snphi, csphi };
379     Объявляет — Vector3<Real> PC;
380     Объявляет — Real rsqr;
381     Объявляет — Real error = G(W, PC, rsqr);
382     Если (error < local[t].error)
384       Записывает в local[t].error значение error
385       Записывает в local[t].rsqr значение rsqr
386       Записывает в local[t].W значение W
387       Записывает в local[t].PC значение PC
```

<a id="sym-640842"></a>

## gte::ApprCylinder3::G

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprCylinder3.h, строка 411 · function

```
Real gte::ApprCylinder3::G(Vector3<Real> const & W,Vector3<Real> & PC,Real & rsqr)
```

AST · строки 411–434

```
413 Объявляет — Matrix3x3<Real> P = Matrix3x3<Real>::Identity() - OuterProduct(W, W);
414 Объявляет — Matrix3x3<Real> S { (Real)0, -W[2], W[1], W[2], (Real)0, -W[0], -W[1], W[0], (Real)0 };
421 Объявляет — Matrix<3, 3, Real> A = P * mF0 * P;
422 Объявляет — Matrix<3, 3, Real> hatA = -(S * A * S);
423 Объявляет — Matrix<3, 3, Real> hatAA = hatA * A;
424 Объявляет — Real trace = Trace(hatAA);
425 Объявляет — Matrix<3, 3, Real> Q = hatA / trace;
426 Объявляет — Vector<6, Real> pVec{ P(0, 0), P(0, 1), P(0, 2), P(1, 1), P(1, 2), P(2, 2) };
427 Объявляет — Vector<3, Real> alpha = mF1 * pVec;
428 Объявляет — Vector<3, Real> beta = Q * alpha;
429 Объявляет — Real G = (Dot(pVec, mF2 * pVec) - (Real)4 * Dot(alpha, beta) + (Real)4 * Dot(beta, mF0 * beta)) / (Real)mX.size();
431 Записывает в PC значение beta
432 Записывает в rsqr значение Dot(pVec, mMu) + Dot(PC, PC)
433 Возвращает G
```

<a id="sym-640843"></a>

## gte::ApprEllipse2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipse2.h, строка 34 · prototype

```
Real gte::ApprEllipse2::operator ()(int numPoints,Vector2<Real> const * points,Vector2<Real> & center,Matrix2x2<Real> & rotate,Real diagonal[2])
```

[Разбор связанной реализации](symbols-0641.md#sym-640845)

<a id="sym-640844"></a>

## gte::ApprEllipse2::Energy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipse2.h, строка 38 · prototype

```
Real gte::ApprEllipse2::Energy(int numPoints,Vector2<Real> const * points,Real const * input)
```

[Разбор связанной реализации](symbols-0641.md#sym-640847)

<a id="sym-640845"></a>

## gte::ApprEllipse2::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipse2.h, строка 44 · function

```
Real gte::ApprEllipse2::operator ()(int numPoints,Vector2<Real> const * points,Vector2<Real> & center,Matrix2x2<Real> & rotate,Real diagonal[2])
```

AST · строки 44–115

```
51 Объявляет — std::function<Real(Real const*)> energy = [numPoints, points](Real const* input) { return Energy(numPoints, points, input); };
57 Объявляет — MinimizeN<Real> minimizer(5, energy, 8, 8, 32);
61 Объявляет — OrientedBox2<Real> box;
62 Вызывает GetContainer(numPoints, points, box)
63 Записывает в center значение box.center
64 Цикл — for (int i = 0; i < 2; ++i)
66   Вызывает rotate.SetRow(i, box.axis[i])
67   Записывает в diagonal[i] значение box.extent[i]
70 Объявляет — Real angle = std::atan2(rotate(0, 1), rotate(0, 0));
71 Объявляет — Real e0 = diagonal[0] * std::abs(rotate(0, 0)) + diagonal[1] * std::abs(rotate(1, 0));
74 Объявляет — Real e1 = diagonal[0] * std::abs(rotate(0, 1)) + diagonal[1] * std::abs(rotate(1, 1));
78 Объявляет — Real v0[5] = { ((Real)0.5)*diagonal[0], ((Real)0.5)*diagonal[1], center[0] - e0, center[1] - e1, -(Real)GTE_C_PI };
87 Объявляет — Real v1[5] = { ((Real)2)*diagonal[0], ((Real)2)*diagonal[1], center[0] + e0, center[1] + e1, (Real)GTE_C_PI };
96 Объявляет — Real vInitial[5] = { diagonal[0], diagonal[1], center[0], center[1], angle };
105 Объявляет — Real vMin[5], error;
106 Вызывает minimizer.GetMinimum(v0, v1, vInitial, vMin, error)
108 Записывает в diagonal[0] значение vMin[0]
109 Записывает в diagonal[1] значение vMin[1]
110 Записывает в center[0] значение vMin[2]
111 Записывает в center[1] значение vMin[3]
112 Вызывает MakeRotation(-vMin[4], rotate)
114 Возвращает error
```

<a id="sym-640846"></a>

## gte::ApprEllipse2::operator ()::__anon481d77020102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipse2.h, строка 53 · function

```
gte::ApprEllipse2::operator ()::__anon481d77020102(Real const* input)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [numPoints, points]
54 Возвращает Energy(numPoints, points, input)
```

<a id="sym-640847"></a>

## gte::ApprEllipse2::Energy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipse2.h, строка 118 · function

```
Real gte::ApprEllipse2::Energy(int numPoints,Vector2<Real> const * points,Real const * input)
```

AST · строки 118–141

```
122 Объявляет — Matrix2x2<Real> rotate;
123 Вызывает MakeRotation(-input[4], rotate)
125 Объявляет — Ellipse2<Real> ellipse(Vector2<Real>::Zero(), { Vector2<Real>::Unit(0), Vector2<Real>::Unit(1) }, { input[0], input[1] });
130 Объявляет — DCPQuery<Real, Vector2<Real>, Ellipse2<Real>> peQuery;
131 Объявляет — Real energy = (Real)0;
132 Цикл — for (int i = 0; i < numPoints; ++i)
134   Объявляет — Vector2<Real> diff = points[i] - Vector2<Real>{ input[2], input[3] };
135   Объявляет — Vector2<Real> prod = rotate * diff;
136   Объявляет — Real dist = peQuery(prod, ellipse).distance;
137   Обновляет energy операцией += с dist
140 Возвращает energy
```

<a id="sym-640848"></a>

## gte::ApproximateEllipseByArcs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipseByArcs.h, строка 32 · prototype

```
bool gte::ApproximateEllipseByArcs(Real a,Real b,int numArcs,std::vector<Vector2<Real>> & points,std::vector<Vector2<Real>> & centers,std::vector<Real> & radii)
```

[Разбор связанной реализации](symbols-0641.md#sym-640849)

<a id="sym-640849"></a>

## gte::ApproximateEllipseByArcs

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipseByArcs.h, строка 38 · function

```
bool gte::ApproximateEllipseByArcs(Real a,Real b,int numArcs,std::vector<Vector2<Real>> & points,std::vector<Vector2<Real>> & centers,std::vector<Real> & radii)
```

AST · строки 38–125

```
42 Если (numArcs < 2 || a == b)
46   Вызывает points.clear()
47   Вызывает centers.clear()
48   Вызывает radii.clear()
49   Возвращает false
52 Вызывает points.resize(numArcs + 1)
53 Вызывает centers.resize(numArcs)
54 Вызывает radii.resize(numArcs)
57 Объявляет — Real a2 = a * a, b2 = b * b, ab = a * b;
58 Объявляет — Real invB2mA2 = ((Real)1) / (b2 - a2);
62 Записывает в points[0] значение { a, (Real)0 }
63 Записывает в points[numArcs] значение { (Real)0, b }
67 Объявляет — Real curv0 = a / b2;
68 Объявляет — Real curv1 = b / a2;
71 Объявляет — Real invNumArcs = ((Real)1) / numArcs;
72 Цикл — for (int i = 1; i < numArcs; ++i)
76   Объявляет — Real weight1 = static_cast<Real>(i) * invNumArcs;
77   Объявляет — Real weight0 = (Real)1 - weight1;
78   Объявляет — Real curv = weight0 * curv0 + weight1 * curv1;
81   Объявляет — Real tmp = std::pow(ab / curv, (Real)2 / (Real)3);
82   Записывает в points[i][0] значение a * std::sqrt(std::abs((tmp - a2) * invB2mA2))
83   Записывает в points[i][1] значение b * std::sqrt(std::abs((tmp - b2) * invB2mA2))
87 Объявляет — Circle2<Real> circle;
88 Объявляет — Vector2<Real> const& p0 = points[0];
89 Объявляет — Vector2<Real> const& p1 = points[1];
90 Если (!Circumscribe(Vector2<Real>{ p1[0], -p1[1] }, p0, p1, circle))
93   Вызывает points.clear()
94   Вызывает centers.clear()
95   Вызывает radii.clear()
96   Возвращает false
98 Записывает в centers[0] значение circle.center
99 Записывает в radii[0] значение circle.radius
102 Объявляет — int last = numArcs - 1;
103 Объявляет — Vector2<Real> const& pNm1 = points[last];
104 Объявляет — Vector2<Real> const& pN = points[numArcs];
105 Если (!Circumscribe(Vector2<Real>{ -pNm1[0], pNm1[1] }, pN, pNm1, circle))
108   Вызывает points.clear()
109   Вызывает centers.clear()
110   Вызывает radii.clear()
111   Возвращает false
114 Записывает в centers[last] значение circle.center
115 Записывает в radii[last] значение circle.radius
118 Цикл — for (int iM = 0, i = 1, iP = 2; i < last; ++iM, ++i, ++iP)
120   Вызывает Circumscribe(points[iM], points[i], points[iP], circle)
121   Записывает в centers[i] значение circle.center
122   Записывает в radii[i] значение circle.radius
124 Возвращает true
```

<a id="sym-640850"></a>

## gte::ApprEllipsoid3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 36 · prototype

```
Real gte::ApprEllipsoid3::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> & center,Matrix3x3<Real> & rotate,Real diagonal[3])
```

[Разбор связанной реализации](symbols-0641.md#sym-640854)

<a id="sym-640851"></a>

## gte::ApprEllipsoid3::MatrixToAngles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 40 · prototype

```
void gte::ApprEllipsoid3::MatrixToAngles(Matrix3x3<Real> const & rotate,Real angle[3])
```

[Разбор связанной реализации](symbols-0641.md#sym-640856)

<a id="sym-640852"></a>

## gte::ApprEllipsoid3::AnglesToMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 41 · prototype

```
void gte::ApprEllipsoid3::AnglesToMatrix(Real const angle[3],Matrix3x3<Real> & rotate)
```

[Разбор связанной реализации](symbols-0641.md#sym-640857)

<a id="sym-640853"></a>

## gte::ApprEllipsoid3::Energy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 42 · prototype

```
Real gte::ApprEllipsoid3::Energy(int numPoints,Vector3<Real> const * points,Real const * input)
```

[Разбор связанной реализации](symbols-0641.md#sym-640858)

<a id="sym-640854"></a>

## gte::ApprEllipsoid3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 48 · function

```
Real gte::ApprEllipsoid3::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> & center,Matrix3x3<Real> & rotate,Real diagonal[3])
```

AST · строки 48–143

```
55 Объявляет — std::function<Real(Real const*)> energy = [numPoints, points](Real const* input) { return Energy(numPoints, points, input); };
61 Объявляет — MinimizeN<Real> minimizer(9, energy, 8, 8, 32);
65 Объявляет — OrientedBox3<Real> box;
66 Вызывает GetContainer(numPoints, points, box)
67 Записывает в center значение box.center
68 Цикл — for (int i = 0; i < 3; ++i)
70   Вызывает rotate.SetRow(i, box.axis[i])
71   Записывает в diagonal[i] значение box.extent[i]
74 Объявляет — Real angle[3];
75 Вызывает MatrixToAngles(rotate, angle)
77 Объявляет — Real extent[3] = { diagonal[0] * std::abs(rotate(0, 0)) + diagonal[1] * std::abs(rotate(0, 1)) + diagonal[2] * std::abs(rotate(0, 2)), diagonal[0] * std::abs(rotate(1, 0)) + diagonal[1] * std::abs(rotate(1, 1)) + diagonal[2] * std::abs(rotate(1, 2)), diagonal[0] * std::abs(rotate(2, 0)) + diagonal[1] * std::abs(rotate(2, 1)) + diagonal[2] * std::abs(rotate(2, 2)) };
92 Объявляет — Real v0[9] = { ((Real)0.5)*diagonal[0], ((Real)0.5)*diagonal[1], ((Real)0.5)*diagonal[2], center[0] - extent[0], center[1] - extent[1], center[2] - extent[2], -(Real)GTE_C_PI, (Real)0, (Real)0 };
105 Объявляет — Real v1[9] = { ((Real)2)*diagonal[0], ((Real)2)*diagonal[1], ((Real)2)*diagonal[2], center[0] + extent[0], center[1] + extent[1], center[2] + extent[2], (Real)GTE_C_PI, (Real)GTE_C_PI, (Real)GTE_C_PI };
118 Объявляет — Real vInitial[9] = { diagonal[0], diagonal[1], diagonal[2], center[0], center[1], center[2], angle[0], angle[1], angle[2] };
131 Объявляет — Real vMin[9], error;
132 Вызывает minimizer.GetMinimum(v0, v1, vInitial, vMin, error)
134 Записывает в diagonal[0] значение vMin[0]
135 Записывает в diagonal[1] значение vMin[1]
136 Записывает в diagonal[2] значение vMin[2]
137 Записывает в center[0] значение vMin[3]
138 Записывает в center[1] значение vMin[4]
139 Записывает в center[2] значение vMin[5]
140 Вызывает AnglesToMatrix(&vMin[6], rotate)
142 Возвращает error
```

<a id="sym-640855"></a>

## gte::ApprEllipsoid3::operator ()::__anone0aadada0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 57 · function

```
gte::ApprEllipsoid3::operator ()::__anone0aadada0102(Real const* input)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [numPoints, points]
58 Возвращает Energy(numPoints, points, input)
```

<a id="sym-640856"></a>

## gte::ApprEllipsoid3::MatrixToAngles

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 146 · function

```
void gte::ApprEllipsoid3::MatrixToAngles(Matrix3x3<Real> const & rotate,Real angle[3])
```

AST · строки 146–174

```
152 Объявляет — Real const zero = (Real)0;
153 Объявляет — Real const one = (Real)1;
154 Объявляет — AxisAngle<3, Real> aa = Rotation<3, Real>(rotate);
156 Если (-one < aa.axis[2])
158   Если (aa.axis[2] < one)
160     Записывает в angle[0] значение std::atan2(aa.axis[1], aa.axis[0])
161     Записывает в angle[1] значение std::acos(aa.axis[2])
163   Иначе
165     Записывает в angle[0] значение zero
166     Записывает в angle[1] значение zero
169 Иначе
171   Записывает в angle[0] значение zero
172   Записывает в angle[1] значение (Real)GTE_C_PI
```

<a id="sym-640857"></a>

## gte::ApprEllipsoid3::AnglesToMatrix

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 177 · function

```
void gte::ApprEllipsoid3::AnglesToMatrix(Real const angle[3],Matrix3x3<Real> & rotate)
```

AST · строки 177–191

```
183 Объявляет — Real cs0 = std::cos(angle[0]);
184 Объявляет — Real sn0 = std::sin(angle[0]);
185 Объявляет — Real cs1 = std::cos(angle[1]);
186 Объявляет — Real sn1 = std::sin(angle[1]);
187 Объявляет — AxisAngle<3, Real> aa;
188 Записывает в aa.axis значение { cs0*sn1, sn0*sn1, cs1 }
189 Записывает в aa.angle значение angle[2]
190 Записывает в rotate значение Rotation<3, Real>(aa)
```

<a id="sym-640858"></a>

## gte::ApprEllipsoid3::Energy

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprEllipsoid3.h, строка 194 · function

```
Real gte::ApprEllipsoid3::Energy(int numPoints,Vector3<Real> const * points,Real const * input)
```

AST · строки 194–224

```
198 Объявляет — Matrix3x3<Real> rotate;
199 Вызывает AnglesToMatrix(&input[6], rotate)
203 Объявляет — Real maxValue = std::max(std::max(input[0], input[1]), input[2]);
204 Объявляет — Real invMax = ((Real)1) / maxValue;
205 Объявляет — Ellipsoid3<Real> ellipsoid(Vector3<Real>::Zero(), { Vector3<Real>::Unit(0), Vector3<Real>::Unit(1), Vector3<Real>::Unit(2) }, { invMax*input[0], invMax*input[1], invMax*input[2] });
211 Объявляет — DCPQuery<Real, Vector3<Real>, Ellipsoid3<Real>> peQuery;
212 Объявляет — Real energy = (Real)0;
213 Цикл — for (int i = 0; i < numPoints; ++i)
215   Объявляет — Vector3<Real> diff = points[i] - Vector3<Real>{ input[3], input[4], input[5] };
218   Объявляет — Vector3<Real> prod = invMax * (diff * rotate);
219   Объявляет — Real dist = peQuery(prod, ellipsoid).distance;
220   Обновляет energy операцией += с maxValue * dist
223 Возвращает energy
```

<a id="sym-640859"></a>

## gte::ApprGaussian2::ApprGaussian2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 31 · prototype

```
gte::ApprGaussian2::ApprGaussian2()
```

[Разбор связанной реализации](symbols-0641.md#sym-640865)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640860"></a>

## gte::ApprGaussian2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 34 · prototype

```
bool gte::ApprGaussian2::Fit(int numPoints,Vector2<Real> const * points)
```

[Разбор связанной реализации](symbols-0641.md#sym-640866)

Комментарий исходника

```
Basic fitting algorithm.
```

<a id="sym-640861"></a>

## gte::ApprGaussian2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 35 · prototype

```
OrientedBox2<Real> const & gte::ApprGaussian2::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640867)

<a id="sym-640862"></a>

## gte::ApprGaussian2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 39 · prototype

```
int gte::ApprGaussian2::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640868)

Комментарий исходника

```
Functions called by ApprQuery::RANSAC.  See GteApprQuery.h for a
detailed description.
```

<a id="sym-640863"></a>

## gte::ApprGaussian2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 40 · prototype

```
Real gte::ApprGaussian2::Error(Vector2<Real> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640870)

<a id="sym-640864"></a>

## gte::ApprGaussian2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 41 · prototype

```
bool gte::ApprGaussian2::Fit(std::vector<Vector2<Real>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640869)

<a id="sym-640865"></a>

## gte::ApprGaussian2::ApprGaussian2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 50 · function

```
gte::ApprGaussian2::ApprGaussian2()
```

AST · строки 50–56

```
52 Записывает в mParameters.center значение Vector2<Real>::Zero()
53 Записывает в mParameters.axis[0] значение Vector2<Real>::Zero()
54 Записывает в mParameters.axis[1] значение Vector2<Real>::Zero()
55 Записывает в mParameters.extent значение Vector2<Real>::Zero()
```

<a id="sym-640866"></a>

## gte::ApprGaussian2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 59 · function

```
bool gte::ApprGaussian2::Fit(int numPoints,Vector2<Real> const * points)
```

AST · строки 59–102

```
61 Если (numPoints >= GetMinimumRequired() && points)
64   Объявляет — Vector2<Real> mean = Vector2<Real>::Zero();
65   Цикл — for (int i = 0; i < numPoints; ++i)
67     Обновляет mean операцией += с points[i]
69   Объявляет — Real invSize = ((Real)1) / (Real)numPoints;
70   Обновляет mean операцией *= с invSize
73   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar11 = (Real)0;
74   Цикл — for (int i = 0; i < numPoints; ++i)
76     Объявляет — Vector2<Real> diff = points[i] - mean;
77     Обновляет covar00 операцией += с diff[0] * diff[0]
78     Обновляет covar01 операцией += с diff[0] * diff[1]
79     Обновляет covar11 операцией += с diff[1] * diff[1]
81   Обновляет covar00 операцией *= с invSize
82   Обновляет covar01 операцией *= с invSize
83   Обновляет covar11 операцией *= с invSize
86   Объявляет — SymmetricEigensolver2x2<Real> es;
87   Объявляет — std::array<Real, 2> eval;
88   Объявляет — std::array<std::array<Real, 2>, 2> evec;
89   Вызывает es(covar00, covar01, covar11, +1, eval, evec)
90   Записывает в mParameters.center значение mean
91   Записывает в mParameters.axis[0] значение evec[0]
92   Записывает в mParameters.axis[1] значение evec[1]
93   Записывает в mParameters.extent значение eval
94   Возвращает true
97 Записывает в mParameters.center значение Vector2<Real>::Zero()
98 Записывает в mParameters.axis[0] значение Vector2<Real>::Zero()
99 Записывает в mParameters.axis[1] значение Vector2<Real>::Zero()
100 Записывает в mParameters.extent значение Vector2<Real>::Zero()
101 Возвращает false
```

<a id="sym-640867"></a>

## gte::ApprGaussian2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 105 · function

```
OrientedBox2<Real> const & gte::ApprGaussian2::GetParameters() const
```

Границы Ctags · строки 105–108

```
107 Возвращает mParameters
```

<a id="sym-640868"></a>

## gte::ApprGaussian2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 111 · function

```
int gte::ApprGaussian2::GetMinimumRequired() const
```

AST · строки 111–114

```
113 Возвращает 2
```

<a id="sym-640869"></a>

## gte::ApprGaussian2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 117 · function

```
bool gte::ApprGaussian2::Fit(std::vector<Vector2<Real>> const & observations,std::vector<int> const & indices)
```

AST · строки 117–161

```
121 Если (static_cast<int>(indices.size()) >= GetMinimumRequired())
124   Объявляет — Vector2<Real> mean = Vector2<Real>::Zero();
125   Перебор — for (auto index : indices)
127     Обновляет mean операцией += с observations[index]
129   Объявляет — Real invSize = ((Real)1) / (Real)indices.size();
130   Обновляет mean операцией *= с invSize
133   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar11 = (Real)0;
134   Перебор — for (auto index : indices)
136     Объявляет — Vector2<Real> diff = observations[index] - mean;
137     Обновляет covar00 операцией += с diff[0] * diff[0]
138     Обновляет covar01 операцией += с diff[0] * diff[1]
139     Обновляет covar11 операцией += с diff[1] * diff[1]
141   Обновляет covar00 операцией *= с invSize
142   Обновляет covar01 операцией *= с invSize
143   Обновляет covar11 операцией *= с invSize
146   Объявляет — SymmetricEigensolver2x2<Real> es;
147   Объявляет — std::array<Real, 2> eval;
148   Объявляет — std::array<std::array<Real, 2>, 2> evec;
149   Вызывает es(covar00, covar01, covar11, +1, eval, evec)
150   Записывает в mParameters.center значение mean
151   Записывает в mParameters.axis[0] значение evec[0]
152   Записывает в mParameters.axis[1] значение evec[1]
153   Записывает в mParameters.extent значение eval
156 Записывает в mParameters.center значение Vector2<Real>::Zero()
157 Записывает в mParameters.axis[0] значение Vector2<Real>::Zero()
158 Записывает в mParameters.axis[1] значение Vector2<Real>::Zero()
159 Записывает в mParameters.extent значение Vector2<Real>::Zero()
160 Возвращает false
```

<a id="sym-640870"></a>

## gte::ApprGaussian2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian2.h, строка 164 · function

```
Real gte::ApprGaussian2::Error(Vector2<Real> const & observation) const
```

AST · строки 164–178

```
166 Объявляет — Vector2<Real> diff = observation - mParameters.center;
167 Объявляет — Real error = (Real)0;
168 Цикл — for (int i = 0; i < 2; ++i)
170   Если (mParameters.extent[i] >(Real)0)
172     Объявляет — Real ratio = Dot(diff, mParameters.axis[i]) / mParameters.extent[i];
174     Обновляет error операцией += с ratio * ratio
177 Возвращает error
```

<a id="sym-640871"></a>

## gte::ApprGaussian3::ApprGaussian3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 31 · prototype

```
gte::ApprGaussian3::ApprGaussian3()
```

[Разбор связанной реализации](symbols-0641.md#sym-640877)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640872"></a>

## gte::ApprGaussian3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 34 · prototype

```
bool gte::ApprGaussian3::Fit(int numPoints,Vector3<Real> const * points)
```

[Разбор связанной реализации](symbols-0641.md#sym-640878)

Комментарий исходника

```
Basic fitting algorithm.
```

<a id="sym-640873"></a>

## gte::ApprGaussian3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 35 · prototype

```
OrientedBox3<Real> const & gte::ApprGaussian3::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640879)

<a id="sym-640874"></a>

## gte::ApprGaussian3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 39 · prototype

```
int gte::ApprGaussian3::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640880)

Комментарий исходника

```
Functions called by ApprQuery::RANSAC.  See GteApprQuery.h for a
detailed description.
```

<a id="sym-640875"></a>

## gte::ApprGaussian3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 40 · prototype

```
Real gte::ApprGaussian3::Error(Vector3<Real> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640881)

<a id="sym-640876"></a>

## gte::ApprGaussian3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 41 · prototype

```
bool gte::ApprGaussian3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640882)

<a id="sym-640877"></a>

## gte::ApprGaussian3::ApprGaussian3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 50 · function

```
gte::ApprGaussian3::ApprGaussian3()
```

AST · строки 50–57

```
52 Записывает в mParameters.center значение Vector3<Real>::Zero()
53 Записывает в mParameters.axis[0] значение Vector3<Real>::Zero()
54 Записывает в mParameters.axis[1] значение Vector3<Real>::Zero()
55 Записывает в mParameters.axis[2] значение Vector3<Real>::Zero()
56 Записывает в mParameters.extent значение Vector3<Real>::Zero()
```

<a id="sym-640878"></a>

## gte::ApprGaussian3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 60 · function

```
bool gte::ApprGaussian3::Fit(int numPoints,Vector3<Real> const * points)
```

AST · строки 60–113

```
62 Если (numPoints >= GetMinimumRequired() && points)
65   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
66   Цикл — for (int i = 0; i < numPoints; ++i)
68     Обновляет mean операцией += с points[i]
70   Объявляет — Real invSize = ((Real)1) / (Real)numPoints;
71   Обновляет mean операцией *= с invSize
74   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
75   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0, covar22 = (Real)0;
76   Цикл — for (int i = 0; i < numPoints; ++i)
78     Объявляет — Vector3<Real> diff = points[i] - mean;
79     Обновляет covar00 операцией += с diff[0] * diff[0]
80     Обновляет covar01 операцией += с diff[0] * diff[1]
81     Обновляет covar02 операцией += с diff[0] * diff[2]
82     Обновляет covar11 операцией += с diff[1] * diff[1]
83     Обновляет covar12 операцией += с diff[1] * diff[2]
84     Обновляет covar22 операцией += с diff[2] * diff[2]
86   Обновляет covar00 операцией *= с invSize
87   Обновляет covar01 операцией *= с invSize
88   Обновляет covar02 операцией *= с invSize
89   Обновляет covar11 операцией *= с invSize
90   Обновляет covar12 операцией *= с invSize
91   Обновляет covar22 операцией *= с invSize
94   Объявляет — SymmetricEigensolver3x3<Real> es;
95   Объявляет — std::array<Real, 3> eval;
96   Объявляет — std::array<std::array<Real, 3>, 3> evec;
97   Вызывает es(covar00, covar01, covar02, covar11, covar12, covar22, false, +1, eval, evec)
99   Записывает в mParameters.center значение mean
100   Записывает в mParameters.axis[0] значение evec[0]
101   Записывает в mParameters.axis[1] значение evec[1]
102   Записывает в mParameters.axis[2] значение evec[2]
103   Записывает в mParameters.extent значение eval
104   Возвращает true
107 Записывает в mParameters.center значение Vector3<Real>::Zero()
108 Записывает в mParameters.axis[0] значение Vector3<Real>::Zero()
109 Записывает в mParameters.axis[1] значение Vector3<Real>::Zero()
110 Записывает в mParameters.axis[2] значение Vector3<Real>::Zero()
111 Записывает в mParameters.extent значение Vector3<Real>::Zero()
112 Возвращает false
```

<a id="sym-640879"></a>

## gte::ApprGaussian3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 116 · function

```
OrientedBox3<Real> const & gte::ApprGaussian3::GetParameters() const
```

Границы Ctags · строки 116–119

```
118 Возвращает mParameters
```

<a id="sym-640880"></a>

## gte::ApprGaussian3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 122 · function

```
int gte::ApprGaussian3::GetMinimumRequired() const
```

AST · строки 122–125

```
124 Возвращает 2
```

<a id="sym-640881"></a>

## gte::ApprGaussian3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 128 · function

```
Real gte::ApprGaussian3::Error(Vector3<Real> const & observation) const
```

AST · строки 128–142

```
130 Объявляет — Vector3<Real> diff = observation - mParameters.center;
131 Объявляет — Real error = (Real)0;
132 Цикл — for (int i = 0; i < 3; ++i)
134   Если (mParameters.extent[i] >(Real)0)
136     Объявляет — Real ratio = Dot(diff, mParameters.axis[i]) / mParameters.extent[i];
138     Обновляет error операцией += с ratio * ratio
141 Возвращает error
```

<a id="sym-640882"></a>

## gte::ApprGaussian3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGaussian3.h, строка 145 · function

```
bool gte::ApprGaussian3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

AST · строки 145–199

```
149 Если (static_cast<int>(indices.size()) >= GetMinimumRequired())
152   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
153   Перебор — for (auto index : indices)
155     Обновляет mParameters.center операцией += с observations[index]
157   Объявляет — Real invSize = ((Real)1) / (Real)indices.size();
158   Обновляет mean операцией *= с invSize
161   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
162   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0, covar22 = (Real)0;
163   Перебор — for (auto index : indices)
165     Объявляет — Vector3<Real> diff = observations[index] - mean;
166     Обновляет covar00 операцией += с diff[0] * diff[0]
167     Обновляет covar01 операцией += с diff[0] * diff[1]
168     Обновляет covar02 операцией += с diff[0] * diff[2]
169     Обновляет covar11 операцией += с diff[1] * diff[1]
170     Обновляет covar12 операцией += с diff[1] * diff[2]
171     Обновляет covar22 операцией += с diff[2] * diff[2]
173   Обновляет covar00 операцией *= с invSize
174   Обновляет covar01 операцией *= с invSize
175   Обновляет covar02 операцией *= с invSize
176   Обновляет covar11 операцией *= с invSize
177   Обновляет covar12 операцией *= с invSize
178   Обновляет covar22 операцией *= с invSize
181   Объявляет — SymmetricEigensolver3x3<Real> es;
182   Объявляет — std::array<Real, 3> eval;
183   Объявляет — std::array<std::array<Real, 3>, 3> evec;
184   Вызывает es(covar00, covar01, covar02, covar11, covar12, covar22, false, +1, eval, evec)
186   Записывает в mParameters.center значение mean
187   Записывает в mParameters.axis[0] значение evec[0]
188   Записывает в mParameters.axis[1] значение evec[1]
189   Записывает в mParameters.axis[2] значение evec[2]
190   Записывает в mParameters.extent значение eval
193 Записывает в mParameters.center значение Vector3<Real>::Zero()
194 Записывает в mParameters.axis[0] значение Vector3<Real>::Zero()
195 Записывает в mParameters.axis[1] значение Vector3<Real>::Zero()
196 Записывает в mParameters.axis[2] значение Vector3<Real>::Zero()
197 Записывает в mParameters.extent значение Vector3<Real>::Zero()
198 Возвращает false
```

<a id="sym-640883"></a>

## gte::ApprGreatCircle3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGreatCircle3.h, строка 27 · prototype

```
void gte::ApprGreatCircle3::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> & normal)
```

[Разбор связанной реализации](symbols-0641.md#sym-640885)

<a id="sym-640884"></a>

## gte::ApprGreatArc3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGreatCircle3.h, строка 44 · prototype

```
void gte::ApprGreatArc3::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> & normal,Vector3<Real> & arcEnd0,Vector3<Real> & arcEnd1)
```

[Разбор связанной реализации](symbols-0641.md#sym-640886)

<a id="sym-640885"></a>

## gte::ApprGreatCircle3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGreatCircle3.h, строка 51 · function

```
void gte::ApprGreatCircle3::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> & normal)
```

AST · строки 51–83

```
55 Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
56 Объявляет — Real covar11 = (Real)0, covar12 = (Real)0, covar22 = (Real)0;
57 Цикл — for (int i = 0; i < numPoints; i++)
59   Объявляет — Vector3<Real> diff = points[i];
60   Обновляет covar00 операцией += с diff[0] * diff[0]
61   Обновляет covar01 операцией += с diff[0] * diff[1]
62   Обновляет covar02 операцией += с diff[0] * diff[2]
63   Обновляет covar11 операцией += с diff[1] * diff[1]
64   Обновляет covar12 операцией += с diff[1] * diff[2]
65   Обновляет covar22 операцией += с diff[2] * diff[2]
68 Объявляет — Real invNumPoints = ((Real)1) / static_cast<Real>(numPoints);
69 Обновляет covar00 операцией *= с invNumPoints
70 Обновляет covar01 операцией *= с invNumPoints
71 Обновляет covar02 операцией *= с invNumPoints
72 Обновляет covar11 операцией *= с invNumPoints
73 Обновляет covar12 операцией *= с invNumPoints
74 Обновляет covar22 операцией *= с invNumPoints
77 Объявляет — SymmetricEigensolver3x3<Real> es;
78 Объявляет — std::array<Real, 3> eval;
79 Объявляет — std::array<std::array<Real, 3>, 3> evec;
80 Вызывает es(covar00, covar01, covar02, covar11, covar12, covar22, false, +1, eval, evec)
82 Записывает в normal значение evec[0]
```

<a id="sym-640886"></a>

## gte::ApprGreatArc3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGreatCircle3.h, строка 86 · function

```
void gte::ApprGreatArc3::operator ()(int numPoints,Vector3<Real> const * points,Vector3<Real> & normal,Vector3<Real> & arcEnd0,Vector3<Real> & arcEnd1)
```

AST · строки 86–138

```
92 Объявляет — Vector3<Real> basis[3];
93 Вызывает ApprGreatCircle3<Real>()(numPoints, points, basis[0])
94 Вызывает ComputeOrthogonalComplement(1, basis)
102 Объявляет — std::vector<std::array<Real, 3>> items(numPoints);
103 Цикл — for (int i = 0; i < numPoints; ++i)
105   Записывает в items[i][0] значение Dot(basis[1], points[i])
106   Записывает в items[i][1] значение Dot(basis[2], points[i])
107   Записывает в items[i][2] значение std::atan2(items[i][1], items[i][0])
109 Вызывает std::sort(items.begin(), items.end(), [](std::array<Real, 3> const& item0, std::array<Real, 3> const& item1) { return item0[2] < item1[2]; } )
119 Объявляет — int numPointsM1 = numPoints - 1;
120 Объявляет — Real maxDiff = (Real)GTE_C_TWO_PI + items[0][2] - items[numPointsM1][2];
121 Объявляет — int end0 = 0, end1 = numPointsM1;
122 Цикл — for (int i0 = 0, i1 = 1; i0 < numPointsM1; i0 = i1++)
124   Объявляет — Real diff = items[i1][2] - items[i0][2];
125   Если (diff > maxDiff)
127     Записывает в maxDiff значение diff
128     Записывает в end0 значение i1
129     Записывает в end1 значение i0
133 Записывает в normal значение basis[0]
134 Записывает в arcEnd0 значение items[end0][0] * basis[1] + items[end0][1] * basis[2]
135 Записывает в arcEnd1 значение items[end1][0] * basis[1] + items[end1][1] * basis[2]
136 Вызывает Normalize(arcEnd0)
137 Вызывает Normalize(arcEnd1)
```

<a id="sym-640887"></a>

## gte::ApprGreatArc3::operator ()::__anonede0419a0102

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprGreatCircle3.h, строка 111 · function

```
gte::ApprGreatArc3::operator ()::__anonede0419a0102(std::array<Real, 3> const& item0, std::array<Real, 3> const& item1)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Возвращает item0[2] < item1[2]
```

<a id="sym-640888"></a>

## gte::ApprHeightLine2::ApprHeightLine2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 30 · prototype

```
gte::ApprHeightLine2::ApprHeightLine2()
```

[Разбор связанной реализации](symbols-0641.md#sym-640894)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640889"></a>

## gte::ApprHeightLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 33 · prototype

```
bool gte::ApprHeightLine2::Fit(int numPoints,Vector2<Real> const * points)
```

[Разбор связанной реализации](symbols-0641.md#sym-640895)

Комментарий исходника

```
Basic fitting algorithm.
```

<a id="sym-640890"></a>

## gte::ApprHeightLine2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 34 · prototype

```
std::pair<Vector2<Real>,Vector2<Real>> const & gte::ApprHeightLine2::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640896)

<a id="sym-640891"></a>

## gte::ApprHeightLine2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 38 · prototype

```
int gte::ApprHeightLine2::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640897)

Комментарий исходника

```
Functions called by ApprQuery::RANSAC.  See GteApprQuery.h for a
detailed description.
```

<a id="sym-640892"></a>

## gte::ApprHeightLine2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 39 · prototype

```
Real gte::ApprHeightLine2::Error(Vector2<Real> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640898)

<a id="sym-640893"></a>

## gte::ApprHeightLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 40 · prototype

```
bool gte::ApprHeightLine2::Fit(std::vector<Vector2<Real>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640899)

<a id="sym-640894"></a>

## gte::ApprHeightLine2::ApprHeightLine2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 49 · function

```
gte::ApprHeightLine2::ApprHeightLine2()
```

AST · строки 49–53

```
51 Записывает в mParameters.first значение Vector2<Real>::Zero()
52 Записывает в mParameters.second значение Vector2<Real>::Zero()
```

<a id="sym-640895"></a>

## gte::ApprHeightLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 56 · function

```
bool gte::ApprHeightLine2::Fit(int numPoints,Vector2<Real> const * points)
```

AST · строки 56–90

```
58 Если (numPoints >= GetMinimumRequired() && points)
61   Объявляет — Vector2<Real> mean = Vector2<Real>::Zero();
62   Цикл — for (int i = 0; i < numPoints; ++i)
64     Обновляет mean операцией += с points[i]
66   Обновляет mean операцией /= с (Real)numPoints
69   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0;
70   Цикл — for (int i = 0; i < numPoints; ++i)
72     Объявляет — Vector2<Real> diff = points[i] - mean;
73     Обновляет covar00 операцией += с diff[0] * diff[0]
74     Обновляет covar01 операцией += с diff[0] * diff[1]
78   Если (covar00 >(Real)0)
80     Записывает в mParameters.first значение mean
81     Записывает в mParameters.second[0] значение covar01 / covar00
82     Записывает в mParameters.second[1] значение (Real)-1
83     Возвращает true
87 Записывает в mParameters.first значение Vector2<Real>::Zero()
88 Записывает в mParameters.second значение Vector2<Real>::Zero()
89 Возвращает false
```

<a id="sym-640896"></a>

## gte::ApprHeightLine2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 94 · function

```
std::pair<Vector2<Real>,Vector2<Real>> const & gte::ApprHeightLine2::GetParameters() const
```

AST · строки 94–97

```
96 Возвращает mParameters
```

<a id="sym-640897"></a>

## gte::ApprHeightLine2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 100 · function

```
int gte::ApprHeightLine2::GetMinimumRequired() const
```

AST · строки 100–103

```
102 Возвращает 2
```

<a id="sym-640898"></a>

## gte::ApprHeightLine2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 106 · function

```
Real gte::ApprHeightLine2::Error(Vector2<Real> const & observation) const
```

AST · строки 106–111

```
108 Объявляет — Real d = Dot(observation - mParameters.first, mParameters.second);
109 Объявляет — Real error = d*d;
110 Возвращает error
```

<a id="sym-640899"></a>

## gte::ApprHeightLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightLine2.h, строка 114 · function

```
bool gte::ApprHeightLine2::Fit(std::vector<Vector2<Real>> const & observations,std::vector<int> const & indices)
```

AST · строки 114–150

```
118 Если (static_cast<int>(indices.size()) >= GetMinimumRequired())
121   Объявляет — Vector2<Real> mean = Vector2<Real>::Zero();
122   Перебор — for (auto index : indices)
124     Обновляет mean операцией += с observations[index]
126   Обновляет mean операцией /= с (Real)indices.size()
129   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0;
130   Перебор — for (auto index : indices)
132     Объявляет — Vector2<Real> diff = observations[index] - mean;
133     Обновляет covar00 операцией += с diff[0] * diff[0]
134     Обновляет covar01 операцией += с diff[0] * diff[1]
138   Если (covar00 > (Real)0)
140     Записывает в mParameters.first значение mean
141     Записывает в mParameters.second[0] значение covar01 / covar00
142     Записывает в mParameters.second[1] значение (Real)-1
143     Возвращает true
147 Записывает в mParameters.first значение Vector2<Real>::Zero()
148 Записывает в mParameters.second значение Vector2<Real>::Zero()
149 Возвращает false
```

<a id="sym-640900"></a>

## gte::ApprHeightPlane3::ApprHeightPlane3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 30 · prototype

```
gte::ApprHeightPlane3::ApprHeightPlane3()
```

[Разбор связанной реализации](symbols-0641.md#sym-640906)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640901"></a>

## gte::ApprHeightPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 33 · prototype

```
bool gte::ApprHeightPlane3::Fit(int numPoints,Vector3<Real> const * points)
```

[Разбор связанной реализации](symbols-0641.md#sym-640907)

Комментарий исходника

```
Basic fitting algorithm.
```

<a id="sym-640902"></a>

## gte::ApprHeightPlane3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 34 · prototype

```
std::pair<Vector3<Real>,Vector3<Real>> const & gte::ApprHeightPlane3::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640908)

<a id="sym-640903"></a>

## gte::ApprHeightPlane3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 38 · prototype

```
int gte::ApprHeightPlane3::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640909)

Комментарий исходника

```
Functions called by ApprQuery::RANSAC.  See GteApprQuery.h for a
detailed description.
```

<a id="sym-640904"></a>

## gte::ApprHeightPlane3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 39 · prototype

```
Real gte::ApprHeightPlane3::Error(Vector3<Real> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640910)

<a id="sym-640905"></a>

## gte::ApprHeightPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 40 · prototype

```
bool gte::ApprHeightPlane3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640911)

<a id="sym-640906"></a>

## gte::ApprHeightPlane3::ApprHeightPlane3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 49 · function

```
gte::ApprHeightPlane3::ApprHeightPlane3()
```

AST · строки 49–53

```
51 Записывает в mParameters.first значение Vector3<Real>::Zero()
52 Записывает в mParameters.second значение Vector3<Real>::Zero()
```

<a id="sym-640907"></a>

## gte::ApprHeightPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 56 · function

```
bool gte::ApprHeightPlane3::Fit(int numPoints,Vector3<Real> const * points)
```

AST · строки 56–99

```
58 Если (numPoints >= GetMinimumRequired() && points)
61   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
62   Цикл — for (int i = 0; i < numPoints; ++i)
64     Обновляет mean операцией += с points[i]
66   Обновляет mean операцией /= с (Real)numPoints
69   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
70   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0;
71   Цикл — for (int i = 0; i < numPoints; ++i)
73     Объявляет — Vector3<Real> diff = points[i] - mean;
74     Обновляет covar00 операцией += с diff[0] * diff[0]
75     Обновляет covar01 операцией += с diff[0] * diff[1]
76     Обновляет covar02 операцией += с diff[0] * diff[2]
77     Обновляет covar11 операцией += с diff[1] * diff[1]
78     Обновляет covar12 операцией += с diff[1] * diff[2]
82   Объявляет — Real det = covar00*covar11 - covar01*covar01;
83   Если (det != (Real)0)
85     Объявляет — Real invDet = ((Real)1) / det;
86     Записывает в mParameters.first значение mean
87     Записывает в mParameters.second[0] значение (covar11*covar02 - covar01*covar12)*invDet
89     Записывает в mParameters.second[1] значение (covar00*covar12 - covar01*covar02)*invDet
91     Записывает в mParameters.second[2] значение (Real)-1
92     Возвращает true
96 Записывает в mParameters.first значение Vector3<Real>::Zero()
97 Записывает в mParameters.second значение Vector3<Real>::Zero()
98 Возвращает false
```

<a id="sym-640908"></a>

## gte::ApprHeightPlane3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 103 · function

```
std::pair<Vector3<Real>,Vector3<Real>> const & gte::ApprHeightPlane3::GetParameters() const
```

AST · строки 103–106

```
105 Возвращает mParameters
```

<a id="sym-640909"></a>

## gte::ApprHeightPlane3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 109 · function

```
int gte::ApprHeightPlane3::GetMinimumRequired() const
```

AST · строки 109–112

```
111 Возвращает 3
```

<a id="sym-640910"></a>

## gte::ApprHeightPlane3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 115 · function

```
Real gte::ApprHeightPlane3::Error(Vector3<Real> const & observation) const
```

AST · строки 115–120

```
117 Объявляет — Real d = Dot(observation - mParameters.first, mParameters.second);
118 Объявляет — Real error = d*d;
119 Возвращает error
```

<a id="sym-640911"></a>

## gte::ApprHeightPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprHeightPlane3.h, строка 123 · function

```
bool gte::ApprHeightPlane3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

AST · строки 123–168

```
127 Если (static_cast<int>(indices.size()) >= GetMinimumRequired())
130   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
131   Перебор — for (auto index : indices)
133     Обновляет mean операцией += с observations[index]
135   Обновляет mean операцией /= с (Real)indices.size()
138   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
139   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0;
140   Перебор — for (auto index : indices)
142     Объявляет — Vector3<Real> diff = observations[index] - mean;
143     Обновляет covar00 операцией += с diff[0] * diff[0]
144     Обновляет covar01 операцией += с diff[0] * diff[1]
145     Обновляет covar02 операцией += с diff[0] * diff[2]
146     Обновляет covar11 операцией += с diff[1] * diff[1]
147     Обновляет covar12 операцией += с diff[1] * diff[2]
151   Объявляет — Real det = covar00*covar11 - covar01*covar01;
152   Если (det != (Real)0)
154     Объявляет — Real invDet = ((Real)1) / det;
155     Записывает в mParameters.first значение mean
156     Записывает в mParameters.second[0] значение (covar11*covar02 - covar01*covar12)*invDet
158     Записывает в mParameters.second[1] значение (covar00*covar12 - covar01*covar02)*invDet
160     Записывает в mParameters.second[2] значение (Real)-1
161     Возвращает true
165 Записывает в mParameters.first значение Vector3<Real>::Zero()
166 Записывает в mParameters.second значение Vector3<Real>::Zero()
167 Возвращает false
```

<a id="sym-640912"></a>

## gte::ApprOrthogonalLine2::ApprOrthogonalLine2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 31 · prototype

```
gte::ApprOrthogonalLine2::ApprOrthogonalLine2()
```

[Разбор связанной реализации](symbols-0641.md#sym-640918)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640913"></a>

## gte::ApprOrthogonalLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 34 · prototype

```
bool gte::ApprOrthogonalLine2::Fit(int numPoints,Vector2<Real> const * points)
```

[Разбор связанной реализации](symbols-0641.md#sym-640919)

Комментарий исходника

```
Basic fitting algorithm.
```

<a id="sym-640914"></a>

## gte::ApprOrthogonalLine2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 35 · prototype

```
Line2<Real> const & gte::ApprOrthogonalLine2::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640920)

<a id="sym-640915"></a>

## gte::ApprOrthogonalLine2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 39 · prototype

```
int gte::ApprOrthogonalLine2::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640921)

Комментарий исходника

```
Functions called by ApprQuery::RANSAC.  See GteApprQuery.h for a
detailed description.
```

<a id="sym-640916"></a>

## gte::ApprOrthogonalLine2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 40 · prototype

```
Real gte::ApprOrthogonalLine2::Error(Vector2<Real> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640922)

<a id="sym-640917"></a>

## gte::ApprOrthogonalLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 41 · prototype

```
bool gte::ApprOrthogonalLine2::Fit(std::vector<Vector2<Real>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640923)

<a id="sym-640918"></a>

## gte::ApprOrthogonalLine2::ApprOrthogonalLine2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 50 · function

```
gte::ApprOrthogonalLine2::ApprOrthogonalLine2()
```

AST · строки 50–54

```
51 Инициализирует — : mParameters(Vector2<Real>::Zero(), Vector2<Real>::Zero())
53 Пустое тело функции.
```

<a id="sym-640919"></a>

## gte::ApprOrthogonalLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 57 · function

```
bool gte::ApprOrthogonalLine2::Fit(int numPoints,Vector2<Real> const * points)
```

AST · строки 57–98

```
60 Если (numPoints >= GetMinimumRequired() && points)
63   Объявляет — Vector2<Real> mean = Vector2<Real>::Zero();
64   Цикл — for (int i = 0; i < numPoints; ++i)
66     Обновляет mean операцией += с points[i]
68   Обновляет mean операцией /= с (Real)numPoints
71   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar11 = (Real)0;
72   Цикл — for (int i = 0; i < numPoints; ++i)
74     Объявляет — Vector2<Real> diff = points[i] - mean;
75     Обновляет covar00 операцией += с diff[0] * diff[0]
76     Обновляет covar01 операцией += с diff[0] * diff[1]
77     Обновляет covar11 операцией += с diff[1] * diff[1]
81   Объявляет — SymmetricEigensolver2x2<Real> es;
82   Объявляет — std::array<Real, 2> eval;
83   Объявляет — std::array<std::array<Real, 2>, 2> evec;
84   Вызывает es(covar00, covar01, covar11, +1, eval, evec)
88   Записывает в mParameters.origin значение mean
89   Записывает в mParameters.direction значение evec[1]
93   Возвращает eval[0] < eval[1]
96 Записывает в mParameters значение Line2<Real>(Vector2<Real>::Zero(), Vector2<Real>::Zero())
97 Возвращает false
```

<a id="sym-640920"></a>

## gte::ApprOrthogonalLine2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 101 · function

```
Line2<Real> const & gte::ApprOrthogonalLine2::GetParameters() const
```

Границы Ctags · строки 101–104

```
103 Возвращает mParameters
```

<a id="sym-640921"></a>

## gte::ApprOrthogonalLine2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 107 · function

```
int gte::ApprOrthogonalLine2::GetMinimumRequired() const
```

AST · строки 107–110

```
109 Возвращает 2
```

<a id="sym-640922"></a>

## gte::ApprOrthogonalLine2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 113 · function

```
Real gte::ApprOrthogonalLine2::Error(Vector2<Real> const & observation) const
```

AST · строки 113–120

```
115 Объявляет — Vector2<Real> diff = observation - mParameters.origin;
116 Объявляет — Real sqrlen = Dot(diff, diff);
117 Объявляет — Real dot = Dot(diff, mParameters.direction);
118 Объявляет — Real error = std::abs(sqrlen - dot*dot);
119 Возвращает error
```

<a id="sym-640923"></a>

## gte::ApprOrthogonalLine2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine2.h, строка 123 · function

```
bool gte::ApprOrthogonalLine2::Fit(std::vector<Vector2<Real>> const & observations,std::vector<int> const & indices)
```

AST · строки 123–166

```
127 Если (static_cast<int>(indices.size()) >= GetMinimumRequired())
130   Объявляет — Vector2<Real> mean = Vector2<Real>::Zero();
131   Перебор — for (auto index : indices)
133     Обновляет mean операцией += с observations[index]
135   Обновляет mean операцией /= с (Real)indices.size()
138   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar11 = (Real)0;
139   Перебор — for (auto index : indices)
141     Объявляет — Vector2<Real> diff = observations[index] - mean;
142     Обновляет covar00 операцией += с diff[0] * diff[0]
143     Обновляет covar01 операцией += с diff[0] * diff[1]
144     Обновляет covar11 операцией += с diff[1] * diff[1]
149   Объявляет — SymmetricEigensolver2x2<Real> es;
150   Объявляет — std::array<Real, 2> eval;
151   Объявляет — std::array<std::array<Real, 2>, 2> evec;
152   Вызывает es(covar00, covar01, covar11, +1, eval, evec)
156   Записывает в mParameters.origin значение mean
157   Записывает в mParameters.direction значение evec[1]
161   Возвращает eval[0] < eval[1]
164 Записывает в mParameters значение Line2<Real>(Vector2<Real>::Zero(), Vector2<Real>::Zero())
165 Возвращает false
```

<a id="sym-640924"></a>

## gte::ApprOrthogonalLine3::ApprOrthogonalLine3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 31 · prototype

```
gte::ApprOrthogonalLine3::ApprOrthogonalLine3()
```

[Разбор связанной реализации](symbols-0641.md#sym-640930)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640925"></a>

## gte::ApprOrthogonalLine3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 34 · prototype

```
bool gte::ApprOrthogonalLine3::Fit(int numPoints,Vector3<Real> const * points)
```

[Разбор связанной реализации](symbols-0641.md#sym-640931)

Комментарий исходника

```
Basic fitting algorithm.
```

<a id="sym-640926"></a>

## gte::ApprOrthogonalLine3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 35 · prototype

```
Line3<Real> const & gte::ApprOrthogonalLine3::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640932)

<a id="sym-640927"></a>

## gte::ApprOrthogonalLine3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 39 · prototype

```
int gte::ApprOrthogonalLine3::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640933)

Комментарий исходника

```
Functions called by ApprQuery::RANSAC.  See GteApprQuery.h for a
detailed description.
```

<a id="sym-640928"></a>

## gte::ApprOrthogonalLine3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 40 · prototype

```
Real gte::ApprOrthogonalLine3::Error(Vector3<Real> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640934)

<a id="sym-640929"></a>

## gte::ApprOrthogonalLine3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 41 · prototype

```
bool gte::ApprOrthogonalLine3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640935)

<a id="sym-640930"></a>

## gte::ApprOrthogonalLine3::ApprOrthogonalLine3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 50 · function

```
gte::ApprOrthogonalLine3::ApprOrthogonalLine3()
```

AST · строки 50–54

```
51 Инициализирует — : mParameters(Vector3<Real>::Zero(), Vector3<Real>::Zero())
53 Пустое тело функции.
```

<a id="sym-640931"></a>

## gte::ApprOrthogonalLine3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 57 · function

```
bool gte::ApprOrthogonalLine3::Fit(int numPoints,Vector3<Real> const * points)
```

AST · строки 57–109

```
59 Если (numPoints >= GetMinimumRequired() && points)
62   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
63   Цикл — for (int i = 0; i < numPoints; ++i)
65     Обновляет mean операцией += с points[i]
67   Объявляет — Real invSize = ((Real)1) / (Real)numPoints;
68   Обновляет mean операцией *= с invSize
71   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
72   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0, covar22 = (Real)0;
73   Цикл — for (int i = 0; i < numPoints; ++i)
75     Объявляет — Vector3<Real> diff = points[i] - mean;
76     Обновляет covar00 операцией += с diff[0] * diff[0]
77     Обновляет covar01 операцией += с diff[0] * diff[1]
78     Обновляет covar02 операцией += с diff[0] * diff[2]
79     Обновляет covar11 операцией += с diff[1] * diff[1]
80     Обновляет covar12 операцией += с diff[1] * diff[2]
81     Обновляет covar22 операцией += с diff[2] * diff[2]
83   Обновляет covar00 операцией *= с invSize
84   Обновляет covar01 операцией *= с invSize
85   Обновляет covar02 операцией *= с invSize
86   Обновляет covar11 операцией *= с invSize
87   Обновляет covar12 операцией *= с invSize
88   Обновляет covar22 операцией *= с invSize
91   Объявляет — SymmetricEigensolver3x3<Real> es;
92   Объявляет — std::array<Real, 3> eval;
93   Объявляет — std::array<std::array<Real, 3>, 3> evec;
94   Вызывает es(covar00, covar01, covar02, covar11, covar12, covar22, false, +1, eval, evec)
99   Записывает в mParameters.origin значение mean
100   Записывает в mParameters.direction значение evec[2]
104   Возвращает eval[1]< eval[2]
107 Записывает в mParameters значение Line3<Real>(Vector3<Real>::Zero(), Vector3<Real>::Zero())
108 Возвращает false
```

<a id="sym-640932"></a>

## gte::ApprOrthogonalLine3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 112 · function

```
Line3<Real> const & gte::ApprOrthogonalLine3::GetParameters() const
```

Границы Ctags · строки 112–115

```
114 Возвращает mParameters
```

<a id="sym-640933"></a>

## gte::ApprOrthogonalLine3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 118 · function

```
int gte::ApprOrthogonalLine3::GetMinimumRequired() const
```

AST · строки 118–121

```
120 Возвращает 2
```

<a id="sym-640934"></a>

## gte::ApprOrthogonalLine3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 124 · function

```
Real gte::ApprOrthogonalLine3::Error(Vector3<Real> const & observation) const
```

AST · строки 124–131

```
126 Объявляет — Vector3<Real> diff = observation - mParameters.origin;
127 Объявляет — Real sqrlen = Dot(diff, diff);
128 Объявляет — Real dot = Dot(diff, mParameters.direction);
129 Объявляет — Real error = std::abs(sqrlen - dot*dot);
130 Возвращает error
```

<a id="sym-640935"></a>

## gte::ApprOrthogonalLine3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalLine3.h, строка 134 · function

```
bool gte::ApprOrthogonalLine3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

AST · строки 134–188

```
138 Если (static_cast<int>(indices.size()) >= GetMinimumRequired())
141   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
142   Перебор — for (auto index : indices)
144     Обновляет mean операцией += с observations[index]
146   Объявляет — Real invSize = ((Real)1) / (Real)indices.size();
147   Обновляет mean операцией *= с invSize
150   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
151   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0, covar22 = (Real)0;
152   Перебор — for (auto index : indices)
154     Объявляет — Vector3<Real> diff = observations[index] - mean;
155     Обновляет covar00 операцией += с diff[0] * diff[0]
156     Обновляет covar01 операцией += с diff[0] * diff[1]
157     Обновляет covar02 операцией += с diff[0] * diff[2]
158     Обновляет covar11 операцией += с diff[1] * diff[1]
159     Обновляет covar12 операцией += с diff[1] * diff[2]
160     Обновляет covar22 операцией += с diff[2] * diff[2]
162   Обновляет covar00 операцией *= с invSize
163   Обновляет covar01 операцией *= с invSize
164   Обновляет covar02 операцией *= с invSize
165   Обновляет covar11 операцией *= с invSize
166   Обновляет covar12 операцией *= с invSize
167   Обновляет covar22 операцией *= с invSize
170   Объявляет — SymmetricEigensolver3x3<Real> es;
171   Объявляет — std::array<Real, 3> eval;
172   Объявляет — std::array<std::array<Real, 3>, 3> evec;
173   Вызывает es(covar00, covar01, covar02, covar11, covar12, covar22, false, +1, eval, evec)
178   Записывает в mParameters.origin значение mean
179   Записывает в mParameters.direction значение evec[2]
183   Возвращает eval[1]< eval[2]
186 Записывает в mParameters значение Line3<Real>(Vector3<Real>::Zero(), Vector3<Real>::Zero())
187 Возвращает false
```

<a id="sym-640936"></a>

## gte::ApprOrthogonalPlane3::ApprOrthogonalPlane3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 30 · prototype

```
gte::ApprOrthogonalPlane3::ApprOrthogonalPlane3()
```

[Разбор связанной реализации](symbols-0641.md#sym-640942)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640937"></a>

## gte::ApprOrthogonalPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 33 · prototype

```
bool gte::ApprOrthogonalPlane3::Fit(int numPoints,Vector3<Real> const * points)
```

[Разбор связанной реализации](symbols-0641.md#sym-640943)

Комментарий исходника

```
Basic fitting algorithm.
```

<a id="sym-640938"></a>

## gte::ApprOrthogonalPlane3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 34 · prototype

```
std::pair<Vector3<Real>,Vector3<Real>> const & gte::ApprOrthogonalPlane3::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640944)

<a id="sym-640939"></a>

## gte::ApprOrthogonalPlane3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 38 · prototype

```
int gte::ApprOrthogonalPlane3::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640945)

Комментарий исходника

```
Functions called by ApprQuery::RANSAC.  See GteApprQuery.h for a
detailed description.
```

<a id="sym-640940"></a>

## gte::ApprOrthogonalPlane3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 39 · prototype

```
Real gte::ApprOrthogonalPlane3::Error(Vector3<Real> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640946)

<a id="sym-640941"></a>

## gte::ApprOrthogonalPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 40 · prototype

```
bool gte::ApprOrthogonalPlane3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640947)

<a id="sym-640942"></a>

## gte::ApprOrthogonalPlane3::ApprOrthogonalPlane3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 49 · function

```
gte::ApprOrthogonalPlane3::ApprOrthogonalPlane3()
```

AST · строки 49–53

```
51 Записывает в mParameters.first значение Vector3<Real>::Zero()
52 Записывает в mParameters.second значение Vector3<Real>::Zero()
```

<a id="sym-640943"></a>

## gte::ApprOrthogonalPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 56 · function

```
bool gte::ApprOrthogonalPlane3::Fit(int numPoints,Vector3<Real> const * points)
```

AST · строки 56–103

```
59 Если (numPoints >= GetMinimumRequired() && points)
62   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
63   Цикл — for (int i = 0; i < numPoints; ++i)
65     Обновляет mean операцией += с points[i]
67   Обновляет mean операцией /= с (Real)numPoints
70   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
71   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0, covar22 = (Real)0;
72   Цикл — for (int i = 0; i < numPoints; ++i)
74     Объявляет — Vector3<Real> diff = points[i] - mean;
75     Обновляет covar00 операцией += с diff[0] * diff[0]
76     Обновляет covar01 операцией += с diff[0] * diff[1]
77     Обновляет covar02 операцией += с diff[0] * diff[2]
78     Обновляет covar11 операцией += с diff[1] * diff[1]
79     Обновляет covar12 операцией += с diff[1] * diff[2]
80     Обновляет covar22 операцией += с diff[2] * diff[2]
84   Объявляет — SymmetricEigensolver3x3<Real> es;
85   Объявляет — std::array<Real, 3> eval;
86   Объявляет — std::array<std::array<Real, 3>, 3> evec;
87   Вызывает es(covar00, covar01, covar02, covar11, covar12, covar22, false, +1, eval, evec)
92   Записывает в mParameters.first значение mean
93   Записывает в mParameters.second значение evec[0]
97   Возвращает eval[0] < eval[1]
100 Записывает в mParameters.first значение Vector3<Real>::Zero()
101 Записывает в mParameters.second значение Vector3<Real>::Zero()
102 Возвращает false
```

<a id="sym-640944"></a>

## gte::ApprOrthogonalPlane3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 107 · function

```
std::pair<Vector3<Real>,Vector3<Real>> const & gte::ApprOrthogonalPlane3::GetParameters() const
```

AST · строки 107–110

```
109 Возвращает mParameters
```

<a id="sym-640945"></a>

## gte::ApprOrthogonalPlane3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 113 · function

```
int gte::ApprOrthogonalPlane3::GetMinimumRequired() const
```

AST · строки 113–116

```
115 Возвращает 3
```

<a id="sym-640946"></a>

## gte::ApprOrthogonalPlane3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 119 · function

```
Real gte::ApprOrthogonalPlane3::Error(Vector3<Real> const & observation) const
```

AST · строки 119–127

```
122 Объявляет — Vector3<Real> diff = observation - mParameters.first;
123 Объявляет — Real sqrlen = Dot(diff, diff);
124 Объявляет — Real dot = Dot(diff, mParameters.second);
125 Объявляет — Real error = std::abs(sqrlen - dot*dot);
126 Возвращает error
```

<a id="sym-640947"></a>

## gte::ApprOrthogonalPlane3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprOrthogonalPlane3.h, строка 130 · function

```
bool gte::ApprOrthogonalPlane3::Fit(std::vector<Vector3<Real>> const & observations,std::vector<int> const & indices)
```

AST · строки 130–178

```
134 Если (static_cast<int>(indices.size()) >= GetMinimumRequired())
137   Объявляет — Vector3<Real> mean = Vector3<Real>::Zero();
138   Перебор — for (auto index : indices)
140     Обновляет mean операцией += с observations[index]
142   Обновляет mean операцией /= с (Real)indices.size()
145   Объявляет — Real covar00 = (Real)0, covar01 = (Real)0, covar02 = (Real)0;
146   Объявляет — Real covar11 = (Real)0, covar12 = (Real)0, covar22 = (Real)0;
147   Перебор — for (auto index : indices)
149     Объявляет — Vector3<Real> diff = observations[index] - mean;
150     Обновляет covar00 операцией += с diff[0] * diff[0]
151     Обновляет covar01 операцией += с diff[0] * diff[1]
152     Обновляет covar02 операцией += с diff[0] * diff[2]
153     Обновляет covar11 операцией += с diff[1] * diff[1]
154     Обновляет covar12 операцией += с diff[1] * diff[2]
155     Обновляет covar22 операцией += с diff[2] * diff[2]
159   Объявляет — SymmetricEigensolver3x3<Real> es;
160   Объявляет — std::array<Real, 3> eval;
161   Объявляет — std::array<std::array<Real, 3>, 3> evec;
162   Вызывает es(covar00, covar01, covar02, covar11, covar12, covar22, false, +1, eval, evec)
167   Записывает в mParameters.first значение mean
168   Записывает в mParameters.second значение evec[0]
172   Возвращает eval[0] < eval[1]
175 Записывает в mParameters.first значение Vector3<Real>::Zero()
176 Записывает в mParameters.second значение Vector3<Real>::Zero()
177 Возвращает false
```

<a id="sym-640948"></a>

## gte::ApprParaboloid3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprParaboloid3.h, строка 55 · prototype

```
bool gte::ApprParaboloid3::operator ()(int numPoints,Vector3<Real> const * points,Real coefficients[6])
```

[Разбор связанной реализации](symbols-0641.md#sym-640949)

<a id="sym-640949"></a>

## gte::ApprParaboloid3::operator ()

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprParaboloid3.h, строка 61 · function

```
bool gte::ApprParaboloid3::operator ()(int numPoints,Vector3<Real> const * points,Real coefficients[6])
```

AST · строки 61–133

```
64 Объявляет — Matrix<6, 6, Real> A;
65 Объявляет — Vector<6, Real> B;
66 Цикл — for (int i = 0; i < numPoints; i++)
68   Объявляет — Real x2 = points[i][0] * points[i][0];
69   Объявляет — Real xy = points[i][0] * points[i][1];
70   Объявляет — Real y2 = points[i][1] * points[i][1];
71   Объявляет — Real zx = points[i][2] * points[i][0];
72   Объявляет — Real zy = points[i][2] * points[i][1];
73   Объявляет — Real x3 = points[i][0] * x2;
74   Объявляет — Real x2y = x2*points[i][1];
75   Объявляет — Real xy2 = points[i][0] * y2;
76   Объявляет — Real y3 = points[i][1] * y2;
77   Объявляет — Real zx2 = points[i][2] * x2;
78   Объявляет — Real zxy = points[i][2] * xy;
79   Объявляет — Real zy2 = points[i][2] * y2;
80   Объявляет — Real x4 = x2*x2;
81   Объявляет — Real x3y = x3*points[i][1];
82   Объявляет — Real x2y2 = x2*y2;
83   Объявляет — Real xy3 = points[i][0] * y3;
84   Объявляет — Real y4 = y2*y2;
86   Обновляет A(0, 0) операцией += с x4
87   Обновляет A(0, 1) операцией += с x3y
88   Обновляет A(0, 2) операцией += с x2y2
89   Обновляет A(0, 3) операцией += с x3
90   Обновляет A(0, 4) операцией += с x2y
91   Обновляет A(0, 5) операцией += с x2
92   Обновляет A(1, 2) операцией += с xy3
93   Обновляет A(1, 4) операцией += с xy2
94   Обновляет A(1, 5) операцией += с xy
95   Обновляет A(2, 2) операцией += с y4
96   Обновляет A(2, 4) операцией += с y3
97   Обновляет A(2, 5) операцией += с y2
98   Обновляет A(3, 3) операцией += с x2
99   Обновляет A(3, 5) операцией += с points[i][0]
100   Обновляет A(4, 5) операцией += с points[i][1]
102   Обновляет B[0] операцией += с zx2
103   Обновляет B[1] операцией += с zxy
104   Обновляет B[2] операцией += с zy2
105   Обновляет B[3] операцией += с zx
106   Обновляет B[4] операцией += с zy
107   Обновляет B[5] операцией += с points[i][2]
110 Записывает в A(1, 0) значение A(0, 1)
111 Записывает в A(1, 1) значение A(0, 2)
112 Записывает в A(1, 3) значение A(0, 4)
113 Записывает в A(2, 0) значение A(0, 2)
114 Записывает в A(2, 1) значение A(1, 2)
115 Записывает в A(2, 3) значение A(1, 4)
116 Записывает в A(3, 0) значение A(0, 3)
117 Записывает в A(3, 1) значение A(1, 3)
118 Записывает в A(3, 2) значение A(2, 3)
119 Записывает в A(3, 4) значение A(1, 5)
120 Записывает в A(4, 0) значение A(0, 4)
121 Записывает в A(4, 1) значение A(1, 4)
122 Записывает в A(4, 2) значение A(2, 4)
123 Записывает в A(4, 3) значение A(3, 4)
124 Записывает в A(4, 4) значение A(2, 5)
125 Записывает в A(5, 0) значение A(0, 5)
126 Записывает в A(5, 1) значение A(1, 5)
127 Записывает в A(5, 2) значение A(2, 5)
128 Записывает в A(5, 3) значение A(3, 5)
129 Записывает в A(5, 4) значение A(4, 5)
130 Записывает в A(5, 5) значение static_cast<Real>(numPoints)
132 Возвращает LinearSystem<Real>().Solve(6, &A[0], &B[0], &coefficients[0])
```

<a id="sym-640950"></a>

## gte::ApprPolynomial2::ApprPolynomial2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 46 · prototype

```
gte::ApprPolynomial2::ApprPolynomial2(int degree)
```

[Разбор связанной реализации](symbols-0641.md#sym-640957)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640951"></a>

## gte::ApprPolynomial2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 49 · prototype

```
int gte::ApprPolynomial2::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640958)

Комментарий исходника

```
The minimum number of observations required to fit the model.
```

<a id="sym-640952"></a>

## gte::ApprPolynomial2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 53 · prototype

```
bool gte::ApprPolynomial2::Fit(std::vector<std::array<Real,2>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640959)

Комментарий исходника

```
Estimate the model parameters for all observations specified by the
indices.  This function is called by the base-class Fit(...) functions.
```

<a id="sym-640953"></a>

## gte::ApprPolynomial2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 59 · prototype

```
Real gte::ApprPolynomial2::Error(std::array<Real,2> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640960)

Комментарий исходника

```
Compute the model error for the specified observation for the current
model parameters.  The returned value for observation (x0,w0) is
|w(x0) - w0|, where w(x) is the fitted polynomial.
```

<a id="sym-640954"></a>

## gte::ApprPolynomial2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 62 · prototype

```
std::vector<Real> const & gte::ApprPolynomial2::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640961)

Комментарий исходника

```
Get the parameters of the model.
```

<a id="sym-640955"></a>

## gte::ApprPolynomial2::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 66 · prototype

```
std::array<Real,2> const & gte::ApprPolynomial2::GetXDomain() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640962)

Комментарий исходника

```
Evaluate the polynomial.  The domain interval is provided so you can
interpolate (x in domain) or extrapolate (x not in domain).
```

<a id="sym-640956"></a>

## gte::ApprPolynomial2::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 67 · prototype

```
Real gte::ApprPolynomial2::Evaluate(Real x) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640963)

<a id="sym-640957"></a>

## gte::ApprPolynomial2::ApprPolynomial2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 77 · function

```
gte::ApprPolynomial2::ApprPolynomial2(int degree)
```

AST · строки 77–86

```
78 Инициализирует — : mDegree(degree), mSize(degree + 1), mParameters(mSize)
83 Записывает в mXDomain[0] значение std::numeric_limits<Real>::max()
84 Записывает в mXDomain[1] значение -mXDomain[0]
85 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
```

<a id="sym-640958"></a>

## gte::ApprPolynomial2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 89 · function

```
int gte::ApprPolynomial2::GetMinimumRequired() const
```

AST · строки 89–92

```
91 Возвращает mSize
```

<a id="sym-640959"></a>

## gte::ApprPolynomial2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 95 · function

```
bool gte::ApprPolynomial2::Fit(std::vector<std::array<Real,2>> const & observations,std::vector<int> const & indices)
```

AST · строки 95–164

```
99 Если (indices.size() > 0)
101   Объявляет — int s, i0, i1;
104   Объявляет — int numSamples = static_cast<int>(indices.size());
105   Объявляет — int twoDegree = 2 * mDegree;
106   Объявляет — Array2<Real> xPower(twoDegree + 1, numSamples);
107   Цикл — for (s = 0; s < numSamples; ++s)
109     Объявляет — Real x = observations[indices[s]][0];
110     Записывает в mXDomain[0] значение std::min(x, mXDomain[0])
111     Записывает в mXDomain[1] значение std::max(x, mXDomain[1])
113     Записывает в xPower[s][0] значение (Real)1
114     Цикл — for (i0 = 1; i0 <= twoDegree; ++i0)
116       Записывает в xPower[s][i0] значение x * xPower[s][i0 - 1]
122   Объявляет — GMatrix<Real> A(mSize, mSize);
123   Объявляет — GVector<Real> B(mSize);
124   Цикл — for (i0 = 0; i0 <= mDegree; ++i0)
126     Объявляет — Real sum = (Real)0;
127     Цикл — for (s = 0; s < numSamples; ++s)
129       Объявляет — Real w = observations[indices[s]][1];
130       Обновляет sum операцией += с w * xPower[s][i0]
133     Записывает в B[i0] значение sum
135     Цикл — for (i1 = 0; i1 <= mDegree; ++i1)
137       Записывает в sum значение (Real)0
138       Цикл — for (s = 0; s < numSamples; ++s)
140         Обновляет sum операцией += с xPower[s][i0 + i1]
143       Записывает в A(i0, i1) значение sum
148   Объявляет — GVector<Real> coefficients = Inverse(A) * B;
149   Объявляет — bool hasNonzero = false;
150   Цикл — for (int i = 0; i < mSize; ++i)
152     Записывает в mParameters[i] значение coefficients[i]
153     Если (coefficients[i] != (Real)0)
155       Записывает в hasNonzero значение true
158   Возвращает hasNonzero
162 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
163 Возвращает false
```

<a id="sym-640960"></a>

## gte::ApprPolynomial2::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 167 · function

```
Real gte::ApprPolynomial2::Error(std::array<Real,2> const & observation) const
```

AST · строки 167–173

```
170 Объявляет — Real w = Evaluate(observation[0]);
171 Объявляет — Real error = std::abs(w - observation[1]);
172 Возвращает error
```

<a id="sym-640961"></a>

## gte::ApprPolynomial2::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 176 · function

```
std::vector<Real> const & gte::ApprPolynomial2::GetParameters() const
```

Границы Ctags · строки 176–179

```
178 Возвращает mParameters
```

<a id="sym-640962"></a>

## gte::ApprPolynomial2::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 182 · function

```
std::array<Real,2> const & gte::ApprPolynomial2::GetXDomain() const
```

Границы Ctags · строки 182–185

```
184 Возвращает mXDomain
```

<a id="sym-640963"></a>

## gte::ApprPolynomial2::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial2.h, строка 188 · function

```
Real gte::ApprPolynomial2::Evaluate(Real x) const
```

AST · строки 188–197

```
190 Объявляет — int i = mDegree;
191 Объявляет — Real w = mParameters[i];
192 Цикл с условием — while (--i >= 0)
194   Записывает в w значение mParameters[i] + w * x
196 Возвращает w
```

<a id="sym-640964"></a>

## gte::ApprPolynomial3::ApprPolynomial3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 50 · prototype

```
gte::ApprPolynomial3::ApprPolynomial3(int xDegree,int yDegree)
```

[Разбор связанной реализации](symbols-0641.md#sym-640972)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640965"></a>

## gte::ApprPolynomial3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 53 · prototype

```
int gte::ApprPolynomial3::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640973)

Комментарий исходника

```
The minimum number of observations required to fit the model.
```

<a id="sym-640966"></a>

## gte::ApprPolynomial3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 57 · prototype

```
bool gte::ApprPolynomial3::Fit(std::vector<std::array<Real,3>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640974)

Комментарий исходника

```
Estimate the model parameters for all observations specified by the
indices.  This function is called by the base-class Fit(...) functions.
```

<a id="sym-640967"></a>

## gte::ApprPolynomial3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 63 · prototype

```
Real gte::ApprPolynomial3::Error(std::array<Real,3> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640975)

Комментарий исходника

```
Compute the model error for the specified observation for the current
model parameters.  The returned value for observation (x0,y0,w0) is
|w(x0,y0) - w0|, where w(x,y) is the fitted polynomial.
```

<a id="sym-640968"></a>

## gte::ApprPolynomial3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 66 · prototype

```
std::vector<Real> const & gte::ApprPolynomial3::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640976)

Комментарий исходника

```
Get the parameters of the model.
```

<a id="sym-640969"></a>

## gte::ApprPolynomial3::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 70 · prototype

```
std::array<Real,2> const & gte::ApprPolynomial3::GetXDomain() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640977)

Комментарий исходника

```
Evaluate the polynomial.  The domain intervals are provided so you can
interpolate ((x,y) in domain) or extrapolate ((x,y) not in domain).
```

<a id="sym-640970"></a>

## gte::ApprPolynomial3::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 71 · prototype

```
std::array<Real,2> const & gte::ApprPolynomial3::GetYDomain() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640978)

<a id="sym-640971"></a>

## gte::ApprPolynomial3::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 72 · prototype

```
Real gte::ApprPolynomial3::Evaluate(Real x,Real y) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640979)

<a id="sym-640972"></a>

## gte::ApprPolynomial3::ApprPolynomial3

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 87 · function

```
gte::ApprPolynomial3::ApprPolynomial3(int xDegree,int yDegree)
```

AST · строки 87–103

```
88 Инициализирует — : mXDegree(xDegree), mYDegree(yDegree), mXDegreeP1(xDegree + 1), mYDegreeP1(yDegree + 1), mSize(mXDegreeP1 * mYDegreeP1), mParameters(mSize), mYCoefficient(mYDegreeP1)
97 Записывает в mXDomain[0] значение std::numeric_limits<Real>::max()
98 Записывает в mXDomain[1] значение -mXDomain[0]
99 Записывает в mYDomain[0] значение std::numeric_limits<Real>::max()
100 Записывает в mYDomain[1] значение -mYDomain[0]
101 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
102 Вызывает std::fill(mYCoefficient.begin(), mYCoefficient.end(), (Real)0)
```

<a id="sym-640973"></a>

## gte::ApprPolynomial3::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 106 · function

```
int gte::ApprPolynomial3::GetMinimumRequired() const
```

AST · строки 106–109

```
108 Возвращает mSize
```

<a id="sym-640974"></a>

## gte::ApprPolynomial3::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 112 · function

```
bool gte::ApprPolynomial3::Fit(std::vector<std::array<Real,3>> const & observations,std::vector<int> const & indices)
```

AST · строки 112–199

```
116 Если (indices.size() > 0)
118   Объявляет — int s, i0, j0, k0, i1, j1, k1;
121   Объявляет — int numSamples = static_cast<int>(indices.size());
122   Объявляет — int twoXDegree = 2 * mXDegree;
123   Объявляет — int twoYDegree = 2 * mYDegree;
124   Объявляет — Array2<Real> xPower(twoXDegree + 1, numSamples);
125   Объявляет — Array2<Real> yPower(twoYDegree + 1, numSamples);
126   Цикл — for (s = 0; s < numSamples; ++s)
128     Объявляет — Real x = observations[indices[s]][0];
129     Объявляет — Real y = observations[indices[s]][1];
130     Записывает в mXDomain[0] значение std::min(x, mXDomain[0])
131     Записывает в mXDomain[1] значение std::max(x, mXDomain[1])
132     Записывает в mYDomain[0] значение std::min(y, mYDomain[0])
133     Записывает в mYDomain[1] значение std::max(y, mYDomain[1])
135     Записывает в xPower[s][0] значение (Real)1
136     Цикл — for (i0 = 1; i0 <= twoXDegree; ++i0)
138       Записывает в xPower[s][i0] значение x * xPower[s][i0 - 1]
141     Записывает в yPower[s][0] значение (Real)1
142     Цикл — for (j0 = 1; j0 <= twoYDegree; ++j0)
144       Записывает в yPower[s][j0] значение y * yPower[s][j0 - 1]
150   Объявляет — GMatrix<Real> A(mSize, mSize);
151   Объявляет — GVector<Real> B(mSize);
152   Цикл — for (j0 = 0; j0 <= mYDegree; ++j0)
154     Цикл — for (i0 = 0; i0 <= mXDegree; ++i0)
156       Объявляет — Real sum = (Real)0;
157       Записывает в k0 значение i0 + mXDegreeP1 * j0
158       Цикл — for (s = 0; s < numSamples; ++s)
160         Объявляет — Real w = observations[indices[s]][2];
161         Обновляет sum операцией += с w * xPower[s][i0] * yPower[s][j0]
164       Записывает в B[k0] значение sum
166       Цикл — for (j1 = 0; j1 <= mYDegree; ++j1)
168         Цикл — for (i1 = 0; i1 <= mXDegree; ++i1)
170           Записывает в sum значение (Real)0
171           Записывает в k1 значение i1 + mXDegreeP1 * j1
172           Цикл — for (s = 0; s < numSamples; ++s)
174             Обновляет sum операцией += с xPower[s][i0 + i1] * yPower[s][j0 + j1]
177           Записывает в A(k0, k1) значение sum
184   Объявляет — GVector<Real> coefficients = Inverse(A) * B;
185   Объявляет — bool hasNonzero = false;
186   Цикл — for (int i = 0; i < mSize; ++i)
188     Записывает в mParameters[i] значение coefficients[i]
189     Если (coefficients[i] != (Real)0)
191       Записывает в hasNonzero значение true
194   Возвращает hasNonzero
197 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
198 Возвращает false
```

<a id="sym-640975"></a>

## gte::ApprPolynomial3::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 202 · function

```
Real gte::ApprPolynomial3::Error(std::array<Real,3> const & observation) const
```

AST · строки 202–208

```
205 Объявляет — Real w = Evaluate(observation[0], observation[1]);
206 Объявляет — Real error = std::abs(w - observation[2]);
207 Возвращает error
```

<a id="sym-640976"></a>

## gte::ApprPolynomial3::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 211 · function

```
std::vector<Real> const & gte::ApprPolynomial3::GetParameters() const
```

Границы Ctags · строки 211–214

```
213 Возвращает mParameters
```

<a id="sym-640977"></a>

## gte::ApprPolynomial3::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 217 · function

```
std::array<Real,2> const & gte::ApprPolynomial3::GetXDomain() const
```

Границы Ctags · строки 217–220

```
219 Возвращает mXDomain
```

<a id="sym-640978"></a>

## gte::ApprPolynomial3::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 223 · function

```
std::array<Real,2> const & gte::ApprPolynomial3::GetYDomain() const
```

Границы Ctags · строки 223–226

```
225 Возвращает mYDomain
```

<a id="sym-640979"></a>

## gte::ApprPolynomial3::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial3.h, строка 229 · function

```
Real gte::ApprPolynomial3::Evaluate(Real x,Real y) const
```

AST · строки 229–253

```
231 Объявляет — int i0, i1;
232 Объявляет — Real w;
234 Цикл — for (i1 = 0; i1 <= mYDegree; ++i1)
236   Записывает в i0 значение mXDegree
237   Записывает в w значение mParameters[i0 + mXDegreeP1 * i1]
238   Цикл с условием — while (--i0 >= 0)
240     Записывает в w значение mParameters[i0 + mXDegreeP1 * i1] + w * x
242   Записывает в mYCoefficient[i1] значение w
245 Записывает в i1 значение mYDegree
246 Записывает в w значение mYCoefficient[i1]
247 Цикл с условием — while (--i1 >= 0)
249   Записывает в w значение mYCoefficient[i1] + w * y
252 Возвращает w
```

<a id="sym-640980"></a>

## gte::ApprPolynomial4::ApprPolynomial4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 53 · prototype

```
gte::ApprPolynomial4::ApprPolynomial4(int xDegree,int yDegree,int zDegree)
```

[Разбор связанной реализации](symbols-0641.md#sym-640989)

Комментарий исходника

```
Initialize the model parameters to zero.
```

<a id="sym-640981"></a>

## gte::ApprPolynomial4::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 56 · prototype

```
int gte::ApprPolynomial4::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640990)

Комментарий исходника

```
The minimum number of observations required to fit the model.
```

<a id="sym-640982"></a>

## gte::ApprPolynomial4::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 60 · prototype

```
bool gte::ApprPolynomial4::Fit(std::vector<std::array<Real,4>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0641.md#sym-640991)

Комментарий исходника

```
Estimate the model parameters for all observations specified by the
indices.  This function is called by the base-class Fit(...) functions.
```

<a id="sym-640983"></a>

## gte::ApprPolynomial4::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 66 · prototype

```
Real gte::ApprPolynomial4::Error(std::array<Real,4> const & observation) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640992)

Комментарий исходника

```
Compute the model error for the specified observation for the current
model parameters.  The returned value for observation (x0,y0,z0,w0) is
|w(x0,y0,z0) - w0|, where w(x,y,z) is the fitted polynomial.
```

<a id="sym-640984"></a>

## gte::ApprPolynomial4::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 69 · prototype

```
std::vector<Real> const & gte::ApprPolynomial4::GetParameters() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640993)

Комментарий исходника

```
Get the parameters of the model.
```

<a id="sym-640985"></a>

## gte::ApprPolynomial4::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 73 · prototype

```
std::array<Real,2> const & gte::ApprPolynomial4::GetXDomain() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640994)

Комментарий исходника

```
Evaluate the polynomial.  The domain intervals are provided so you can
interpolate ((x,y,z) in domain) or extrapolate ((x,y,z) not in domain).
```

<a id="sym-640986"></a>

## gte::ApprPolynomial4::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 74 · prototype

```
std::array<Real,2> const & gte::ApprPolynomial4::GetYDomain() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640995)

<a id="sym-640987"></a>

## gte::ApprPolynomial4::GetZDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 75 · prototype

```
std::array<Real,2> const & gte::ApprPolynomial4::GetZDomain() const
```

[Разбор связанной реализации](symbols-0641.md#sym-640996)

<a id="sym-640988"></a>

## gte::ApprPolynomial4::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 76 · prototype

```
Real gte::ApprPolynomial4::Evaluate(Real x,Real y,Real z) const
```

[Разбор связанной реализации](symbols-0641.md#sym-640997)

<a id="sym-640989"></a>

## gte::ApprPolynomial4::ApprPolynomial4

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 93 · function

```
gte::ApprPolynomial4::ApprPolynomial4(int xDegree,int yDegree,int zDegree)
```

AST · строки 93–115

```
94 Инициализирует — : mXDegree(xDegree), mYDegree(yDegree), mZDegree(zDegree), mXDegreeP1(xDegree + 1), mYDegreeP1(yDegree + 1), mZDegreeP1(zDegree + 1), mSize(mXDegreeP1 * mYDegreeP1 * mZDegreeP1), mParameters(mSize), mYZCoefficient(mYDegreeP1 * mZDegreeP1), mZCoefficient(mZDegreeP1)
106 Записывает в mXDomain[0] значение std::numeric_limits<Real>::max()
107 Записывает в mXDomain[1] значение -mXDomain[0]
108 Записывает в mYDomain[0] значение std::numeric_limits<Real>::max()
109 Записывает в mYDomain[1] значение -mYDomain[0]
110 Записывает в mZDomain[0] значение std::numeric_limits<Real>::max()
111 Записывает в mZDomain[1] значение -mZDomain[0]
112 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
113 Вызывает std::fill(mYZCoefficient.begin(), mYZCoefficient.end(), (Real)0)
114 Вызывает std::fill(mZCoefficient.begin(), mZCoefficient.end(), (Real)0)
```

<a id="sym-640990"></a>

## gte::ApprPolynomial4::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 118 · function

```
int gte::ApprPolynomial4::GetMinimumRequired() const
```

AST · строки 118–121

```
120 Возвращает mSize
```

<a id="sym-640991"></a>

## gte::ApprPolynomial4::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 124 · function

```
bool gte::ApprPolynomial4::Fit(std::vector<std::array<Real,4>> const & observations,std::vector<int> const & indices)
```

AST · строки 124–231

```
128 Если (indices.size() > 0)
130   Объявляет — int s, i0, j0, k0, n0, i1, j1, k1, n1;
133   Объявляет — int numSamples = static_cast<int>(indices.size());
134   Объявляет — int twoXDegree = 2 * mXDegree;
135   Объявляет — int twoYDegree = 2 * mYDegree;
136   Объявляет — int twoZDegree = 2 * mZDegree;
137   Объявляет — Array2<Real> xPower(twoXDegree + 1, numSamples);
138   Объявляет — Array2<Real> yPower(twoYDegree + 1, numSamples);
139   Объявляет — Array2<Real> zPower(twoZDegree + 1, numSamples);
140   Цикл — for (s = 0; s < numSamples; ++s)
142     Объявляет — Real x = observations[indices[s]][0];
143     Объявляет — Real y = observations[indices[s]][1];
144     Объявляет — Real z = observations[indices[s]][2];
145     Записывает в mXDomain[0] значение std::min(x, mXDomain[0])
146     Записывает в mXDomain[1] значение std::max(x, mXDomain[1])
147     Записывает в mYDomain[0] значение std::min(y, mYDomain[0])
148     Записывает в mYDomain[1] значение std::max(y, mYDomain[1])
149     Записывает в mZDomain[0] значение std::min(z, mZDomain[0])
150     Записывает в mZDomain[1] значение std::max(z, mZDomain[1])
152     Записывает в xPower[s][0] значение (Real)1
153     Цикл — for (i0 = 1; i0 <= twoXDegree; ++i0)
155       Записывает в xPower[s][i0] значение x * xPower[s][i0 - 1]
158     Записывает в yPower[s][0] значение (Real)1
159     Цикл — for (j0 = 1; j0 <= twoYDegree; ++j0)
161       Записывает в yPower[s][j0] значение y * yPower[s][j0 - 1]
164     Записывает в zPower[s][0] значение (Real)1
165     Цикл — for (k0 = 1; k0 <= twoZDegree; ++k0)
167       Записывает в zPower[s][k0] значение z * zPower[s][k0 - 1]
173   Объявляет — GMatrix<Real> A(mSize, mSize);
174   Объявляет — GVector<Real> B(mSize);
175   Цикл — for (k0 = 0; k0 <= mZDegree; ++k0)
177     Цикл — for (j0 = 0; j0 <= mYDegree; ++j0)
179       Цикл — for (i0 = 0; i0 <= mXDegree; ++i0)
181         Объявляет — Real sum = (Real)0;
182         Записывает в n0 значение i0 + mXDegreeP1*(j0 + mYDegreeP1*k0)
183         Цикл — for (s = 0; s < numSamples; ++s)
185           Объявляет — Real w = observations[indices[s]][3];
186           Обновляет sum операцией += с w * xPower[s][i0] * yPower[s][j0] * zPower[s][k0]
190         Записывает в B[n0] значение sum
192         Цикл — for (k1 = 0; k1 <= mZDegree; ++k1)
194           Цикл — for (j1 = 0; j1 <= mYDegree; ++j1)
196             Цикл — for (i1 = 0; i1 <= mXDegree; ++i1)
198               Записывает в sum значение (Real)0
199               Записывает в n1 значение i1 + mXDegreeP1*(j1 + mYDegreeP1*k1)
200               Цикл — for (s = 0; s < numSamples; ++s)
202                 Обновляет sum операцией += с xPower[s][i0 + i1] * yPower[s][j0 + j1] * zPower[s][k0 + k1]
207               Записывает в A(n0, n1) значение sum
216   Объявляет — GVector<Real> coefficients = Inverse(A) * B;
217   Объявляет — bool hasNonzero = false;
218   Цикл — for (int i = 0; i < mSize; ++i)
220     Записывает в mParameters[i] значение coefficients[i]
221     Если (coefficients[i] != (Real)0)
223       Записывает в hasNonzero значение true
226   Возвращает hasNonzero
229 Вызывает std::fill(mParameters.begin(), mParameters.end(), (Real)0)
230 Возвращает false
```

<a id="sym-640992"></a>

## gte::ApprPolynomial4::Error

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 234 · function

```
Real gte::ApprPolynomial4::Error(std::array<Real,4> const & observation) const
```

AST · строки 234–240

```
237 Объявляет — Real w = Evaluate(observation[0], observation[1], observation[2]);
238 Объявляет — Real error = std::abs(w - observation[3]);
239 Возвращает error
```

<a id="sym-640993"></a>

## gte::ApprPolynomial4::GetParameters

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 243 · function

```
std::vector<Real> const & gte::ApprPolynomial4::GetParameters() const
```

Границы Ctags · строки 243–246

```
245 Возвращает mParameters
```

<a id="sym-640994"></a>

## gte::ApprPolynomial4::GetXDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 249 · function

```
std::array<Real,2> const & gte::ApprPolynomial4::GetXDomain() const
```

Границы Ctags · строки 249–252

```
251 Возвращает mXDomain
```

<a id="sym-640995"></a>

## gte::ApprPolynomial4::GetYDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 255 · function

```
std::array<Real,2> const & gte::ApprPolynomial4::GetYDomain() const
```

Границы Ctags · строки 255–258

```
257 Возвращает mYDomain
```

<a id="sym-640996"></a>

## gte::ApprPolynomial4::GetZDomain

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 261 · function

```
std::array<Real,2> const & gte::ApprPolynomial4::GetZDomain() const
```

Границы Ctags · строки 261–264

```
263 Возвращает mZDomain
```

<a id="sym-640997"></a>

## gte::ApprPolynomial4::Evaluate

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomial4.h, строка 267 · function

```
Real gte::ApprPolynomial4::Evaluate(Real x,Real y,Real z) const
```

AST · строки 267–307

```
269 Объявляет — int i0, i1, i2;
270 Объявляет — Real w;
272 Цикл — for (i2 = 0; i2 <= mZDegree; ++i2)
274   Цикл — for (i1 = 0; i1 <= mYDegree; ++i1)
276     Записывает в i0 значение mXDegree
277     Записывает в w значение mParameters[i0 + mXDegreeP1 * (i1 + mYDegreeP1 * i2)]
278     Цикл с условием — while (--i0 >= 0)
280       Записывает в w значение mParameters[i0 + mXDegreeP1 * (i1 + mYDegreeP1 * i2)] + w * x
284     Записывает в mYZCoefficient[i1 + mYDegree * i2] значение w
288 Цикл — for (i2 = 0; i2 <= mZDegree; ++i2)
290   Записывает в i1 значение mYDegree
291   Записывает в w значение mYZCoefficient[i1 + mYDegreeP1 * i2]
292   Цикл с условием — while (--i1 >= 0)
294     Записывает в w значение mParameters[i1 + mYDegreeP1 * i2] + w * y
296   Записывает в mZCoefficient[i2] значение w
299 Записывает в i2 значение mZDegree
300 Записывает в w значение mZCoefficient[i2]
301 Цикл с условием — while (--i2 >= 0)
303   Записывает в w значение mZCoefficient[i2] + w * z
306 Возвращает w
```

<a id="sym-640998"></a>

## gte::ApprPolynomialSpecial2::ApprPolynomialSpecial2

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 32 · prototype

```
gte::ApprPolynomialSpecial2::ApprPolynomialSpecial2(std::vector<int> const & degrees)
```

[Разбор связанной реализации](symbols-0642.md#sym-641007)

Комментарий исходника

```
Initialize the model parameters to zero.  The degrees must be
nonnegative and strictly increasing.
```

<a id="sym-640999"></a>

## gte::ApprPolynomialSpecial2::GetMinimumRequired

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 35 · prototype

```
int gte::ApprPolynomialSpecial2::GetMinimumRequired() const
```

[Разбор связанной реализации](symbols-0642.md#sym-641008)

Комментарий исходника

```
The minimum number of observations required to fit the model.
```

<a id="sym-641000"></a>

## gte::ApprPolynomialSpecial2::Fit

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/Private/ThirdParty/GTEngine/Mathematics/GteApprPolynomialSpecial2.h, строка 39 · prototype

```
bool gte::ApprPolynomialSpecial2::Fit(std::vector<std::array<Real,2>> const & observations,std::vector<int> const & indices)
```

[Разбор связанной реализации](symbols-0642.md#sym-641009)

Комментарий исходника

```
Estimate the model parameters for all observations specified by the
indices.  This function is called by the base-class Fit(...) functions.
```

