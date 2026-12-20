# Записи 1435001–1436000

[По модулям](README.md) · [Предыдущий том](symbols-1435.md) · [Следующий том](symbols-1437.md)

<a id="sym-1435001"></a>

## UE::Geometry::FDynamicMesh3::RemoveUnusedVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1338 · prototype

```
int32 UE::Geometry::FDynamicMesh3::RemoveUnusedVertices()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432854)

Комментарий исходника

```
Remove unused vertices. Note: Does not compact the remaining vertices.
@return number of removed vertices
```

<a id="sym-1435002"></a>

## UE::Geometry::FDynamicMesh3::HasUnusedVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1343 · prototype

```
bool UE::Geometry::FDynamicMesh3::HasUnusedVertices() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432855)

Комментарий исходника

```
@return true if any vertices are unused (not in any triangles)
```

<a id="sym-1435003"></a>

## UE::Geometry::FDynamicMesh3::ReverseOrientation

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1349 · prototype

```
void UE::Geometry::FDynamicMesh3::ReverseOrientation(bool bFlipNormals=true)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432861)

Комментарий исходника

```
Reverse the ccw/cw orientation of all triangles in the mesh, and
optionally flip the vertex normals if they exist
```

<a id="sym-1435004"></a>

## UE::Geometry::FDynamicMesh3::ReverseTriOrientation

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1354 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::ReverseTriOrientation(int TriangleID)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432859)

Комментарий исходника

```
Reverse the ccw/cw orientation of a triangle
```

<a id="sym-1435005"></a>

## UE::Geometry::FDynamicMesh3::RemoveVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1362 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::RemoveVertex(int VertexID,bool bPreserveManifold=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432862)

Комментарий исходника

```
Remove vertex VertexID and all connected triangles. 
Returns Failed_VertexStillReferenced if VertexID is still referenced by any triangles.
If bPreserveManifold is true, checks that we will not create a bowtie vertex first.
In this case, returns Failed_WouldCreateBowtie if removing the triangles would create a bowtie.
```

<a id="sym-1435006"></a>

## UE::Geometry::FDynamicMesh3::RemoveTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1371 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::RemoveTriangle(int TriangleID,bool bRemoveIsolatedVertices=true,bool bPreserveManifold=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432863)

Комментарий исходника

```
Remove a triangle from the mesh. Also removes any unreferenced edges after tri is removed.
If bRemoveIsolatedVertices is true, then if you remove all tris from a vert, that vert is also removed.
If bPreserveManifold, we check that you will not create a bow tie vertex (and return false).
If this check is not done, you have to make sure you don't create a bow tie, because other
code assumes we don't have bow ties, and will not handle it properly
```

<a id="sym-1435007"></a>

## UE::Geometry::FDynamicMesh3::SetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1378 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::SetTriangle(int TriangleID,const FIndex3i & NewVertices,bool bRemoveIsolatedVertices=true)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432864)

Комментарий исходника

```
Rewrite the triangle to reference the new tuple of vertices.

@todo this function currently does not guarantee that the returned mesh is well-formed. Only call if you know it's OK.
```

<a id="sym-1435008"></a>

## UE::Geometry::FDynamicMesh3::SplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1390 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::SplitEdge(int EdgeAB,FEdgeSplitInfo & SplitInfo,double SplitParameterT=0.5)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432865)

Комментарий исходника

```
Split an edge of the mesh by inserting a vertex. This creates a new triangle on either side of the edge (ie a 2-4 split).
If the original edge had vertices [a,b], with triangles t0=[a,b,c] and t1=[b,a,d],  then the split inserts new vertex f.
After the split t0=[a,f,c] and t1=[f,a,d], and we have t2=[f,b,c] and t3=[f,d,b]  (it's best to draw it out on paper...)

@param EdgeAB index of the edge to be split
@param SplitInfo returned information about new and modified mesh elements
@param SplitParameterT defines the position along the edge that we split at, must be between 0 and 1, and is assumed to be based on the order of vertices returned by GetEdgeV()
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435009"></a>

## UE::Geometry::FDynamicMesh3::SplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1399 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::SplitEdge(int EdgeVertA,int EdgeVertB,FEdgeSplitInfo & SplitInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432866)

Комментарий исходника

```
Splits the edge between two vertices at the midpoint, if this edge exists 
@param EdgeVertA index of first vertex
@param EdgeVertB index of second vertex
@param SplitInfo returned information about new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435010"></a>

## UE::Geometry::FDynamicMesh3::FlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1412 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::FlipEdge(int EdgeAB,FEdgeFlipInfo & FlipInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432867)

Комментарий исходника

```
Flip/Rotate an edge of the mesh. This does not change the number of edges, vertices, or triangles.
Boundary edges of the mesh cannot be flipped.

On success, the edges of the new triangles are ordered such that the shared edge is on index 0. i.e.,
GetTriEdge(FlipInfo.Triangles[0], 0) == GetTriEdge(FlipInfo.Triangles[1], 0)

@param EdgeAB index of edge to be flipped
@param FlipInfo returned information about new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435011"></a>

## UE::Geometry::FDynamicMesh3::FlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1420 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::FlipEdge(int EdgeVertA,int EdgeVertB,FEdgeFlipInfo & FlipInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432868)

Комментарий исходника

```
calls FlipEdge() on the edge between two vertices, if it exists
@param EdgeVertA index of first vertex
@param EdgeVertB index of second vertex
@param FlipInfo returned information about new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435012"></a>

## UE::Geometry::FDynamicMesh3::SplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1430 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::SplitVertex(int VertexID,const TArrayView<const int> & TrianglesToUpdate,FVertexSplitInfo & SplitInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432869)

Комментарий исходника

```
Clones the given vertex and updates any provided triangles to use the new vertex if/where they used the old one.
@param VertexID the vertex to split
@param TrianglesToUpdate triangles that should be updated to use the new vertex anywhere they previously had the old one
@param SplitInfo returned info about the new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435013"></a>

## UE::Geometry::FDynamicMesh3::SplitVertexWouldLeaveIsolated

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1439 · prototype

```
bool UE::Geometry::FDynamicMesh3::SplitVertexWouldLeaveIsolated(int VertexID,const TArrayView<const int> & TrianglesToUpdate)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432871)

Комментарий исходника

```
Tests whether splitting the given vertex with the given triangles would leave no triangles attached to the original vertex (creating an isolated vertex)
@param VertexID the vertex to split
@param TrianglesToUpdate triangles that should be updated to use the new vertex anywhere they previously had the old one
@return true if calling SplitVertex with these arguments would leave an isolated vertex at the original VertexID
```

<a id="sym-1435014"></a>

## UE::Geometry::FDynamicMesh3::CanCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1464 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::CanCollapseEdge(int vKeep,int vRemove,const FCollapseEdgeOptions & Options) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432875)

<a id="sym-1435015"></a>

## UE::Geometry::FDynamicMesh3::CanCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1474 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::CanCollapseEdge(int vKeep,int vRemove,double EdgeParameterT=0) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432874)

Комментарий исходника

```
Tests whether collapsing the specified edge using the CollapseEdge function would succeed.
 Equivalent to calling the options overload with default options.
@param KeepVertID index of the vertex that should be kept
@param RemoveVertID index of the vertex that should be removed
@param EdgeParameterT vKeep is moved to Lerp(KeepPos, RemovePos, EdgeParameterT). Note: Does not currently affect whether the edge is collapsable.
@return Ok if the edge can be collapsed, or enum value indicating why the operation cannot be applied
```

<a id="sym-1435016"></a>

## UE::Geometry::FDynamicMesh3::CollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1485 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::CollapseEdge(int KeepVertID,int RemoveVertID,double EdgeParameterT,const FCollapseEdgeOptions & Options,FEdgeCollapseInfo & CollapseInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432877)

Комментарий исходника

```
Collapse the edge between the two vertices, if topologically possible.
@param KeepVertID index of the vertex that should be kept
@param RemoveVertID index of the vertex that should be removed
@param EdgeParameterT vKeep is moved to Lerp(KeepPos, RemovePos, EdgeParameterT)
@param Options Sets options for the collapse
@param CollapseInfo returned information about new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435017"></a>

## UE::Geometry::FDynamicMesh3::CollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1492 · function

```
EMeshResult UE::Geometry::FDynamicMesh3::CollapseEdge(int KeepVertID,int RemoveVertID,const FCollapseEdgeOptions & Options,FEdgeCollapseInfo & CollapseInfo)
```

Возвращает результат CollapseEdge с аргументами KeepVertID, RemoveVertID, 0, Options, CollapseInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1492–1495

```
1494 Возвращает CollapseEdge(KeepVertID, RemoveVertID, 0, Options, CollapseInfo)
```

<a id="sym-1435018"></a>

## UE::Geometry::FDynamicMesh3::CollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1506 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::CollapseEdge(int KeepVertID,int RemoveVertID,double EdgeParameterT,FEdgeCollapseInfo & CollapseInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432876)

Комментарий исходника

```
Collapse the edge between the two vertices, if topologically possible. Equivalent to calling
 the options overload with default options.
@param KeepVertID index of the vertex that should be kept
@param RemoveVertID index of the vertex that should be removed
@param EdgeParameterT vKeep is moved to Lerp(KeepPos, RemovePos, EdgeParameterT)
@param CollapseInfo returned information about new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435019"></a>

## UE::Geometry::FDynamicMesh3::CollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1512 · function

```
EMeshResult UE::Geometry::FDynamicMesh3::CollapseEdge(int KeepVertID,int RemoveVertID,FEdgeCollapseInfo & CollapseInfo)
```

Возвращает результат CollapseEdge с аргументами KeepVertID, RemoveVertID, 0, CollapseInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1512–1515

```
1514 Возвращает CollapseEdge(KeepVertID, RemoveVertID, 0, CollapseInfo)
```

<a id="sym-1435020"></a>

## UE::Geometry::FDynamicMesh3::MergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1535 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::MergeEdges(int KeepEdgeID,int DiscardEdgeID,double InterpolationT,FMergeEdgesInfo & MergeInfo,bool bCheckValidOrientation=true)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432879)

Комментарий исходника

```
Given two edges of the mesh, weld both their vertices, so that one edge is removed.
This could result in one neighbour edge-pair attached to each vertex also collapsing,
so those cases are detected and handled (eg middle edge-pair in abysmal ascii drawing below)

  ._._._.    (dots are vertices)
   \._./

@param KeepEdgeID index of the edge that should be kept
@param DiscardEdgeID index of the edge that should be removed
@param InterpolationT each kept vertex is moved to Lerp(KeptPos, RemovePos, InterpolationT)
@param MergeInfo returned information about new and modified mesh elements
@param CheckValidOrientation perform edge consistency orientation checks before merging. Specifically,
 check that each discarded vertex is closer to the vertex it is being collapsed to than the other
 kept vertex (where the pairing is determined by the adjoining triangle winding). 
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435021"></a>

## UE::Geometry::FDynamicMesh3::MergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1541 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::MergeEdges(int KeepEdgeID,int DiscardEdgeID,FMergeEdgesInfo & MergeInfo,bool bCheckValidOrientation=true)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432878)

Комментарий исходника

```
Weld one edge to the other. Equivalent to calling the other overload with 0 for InterpolationT
 (i.e. the vertices stay at unmodified kept vertex positions).
```

<a id="sym-1435022"></a>

## UE::Geometry::FDynamicMesh3::MergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1566 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::MergeVertices(int KeepVid,int DiscardVid,double InterpolationT,const FMergeVerticesOptions & Options,FMergeVerticesInfo & MergeInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432881)

Комментарий исходника

```
Weld DiscardVid to KeepVid, if topologically possible and options allow. If the vertices are connected 
 by an existing edge, this resolves as a collapse of that edge, and therefore calls OnCollapseEdge in
 overlays. If not, but the two vertices share a vertex neighbor, this resolves as a weld of the intervening 
 edges (failing if the edges are not boundary edges, since that would create non-manifold edge), and therefore
 calls OnMergeEdges in the overlays. Otherwise, the merge resolves as bowtie creation, and calls OnMergeVertices
 in the overlays.
@param KeepVid vertex ID of the kept vertex
@param DiscardVid vertex ID of the vertex whose triangles are reattached to the kept vertex
@param InterpolationT the kept vertex is moved to Lerp(KeptPos, RemovePos, InterpolationT)
@param Options set the options for the merge
@param MergeInfo returned information about new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435023"></a>

## UE::Geometry::FDynamicMesh3::MergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1572 · function

```
EMeshResult UE::Geometry::FDynamicMesh3::MergeVertices(int KeepVid,int DiscardVid,double InterpolationT,FMergeVerticesInfo & MergeInfo)
```

AST · строки 1572–1575

```
1574 Возвращает MergeVertices(KeepVid, DiscardVid, InterpolationT, FMergeVerticesOptions(), MergeInfo)
```

<a id="sym-1435024"></a>

## UE::Geometry::FDynamicMesh3::MergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1580 · function

```
EMeshResult UE::Geometry::FDynamicMesh3::MergeVertices(int KeepVid,int DiscardVid,FMergeVerticesInfo & MergeInfo)
```

AST · строки 1580–1583

```
1582 Возвращает MergeVertices(KeepVid, DiscardVid, 0, FMergeVerticesOptions(), MergeInfo)
```

<a id="sym-1435025"></a>

## UE::Geometry::FDynamicMesh3::PokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1592 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::PokeTriangle(int TriangleID,const FVector3d & BaryCoordinates,FPokeTriangleInfo & PokeInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432882)

Комментарий исходника

```
Insert a new vertex inside a triangle, ie do a 1 to 3 triangle split
@param TriangleID index of triangle to poke
@param BaryCoordinates barycentric coordinates of poke position
@param PokeInfo returned information about new and modified mesh elements
@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-1435026"></a>

## UE::Geometry::FDynamicMesh3::PokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1595 · function

```
EMeshResult UE::Geometry::FDynamicMesh3::PokeTriangle(int TriangleID,FPokeTriangleInfo & PokeInfo)
```

AST · строки 1595–1598

```
1597 Возвращает PokeTriangle(TriangleID, FVector3d::One() / 3.0, PokeInfo)
```

<a id="sym-1435027"></a>

## UE::Geometry::FDynamicMesh3::MeshInfoString

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1607 · prototype

```
FString UE::Geometry::FDynamicMesh3::MeshInfoString() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432824)

Комментарий исходника

```
Returns a debug string that contains mesh statistics and other information
```

<a id="sym-1435028"></a>

## UE::Geometry::FDynamicMesh3::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1609 · prototype

```
SIZE_T UE::Geometry::FDynamicMesh3::GetByteCount() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432825)

<a id="sym-1435029"></a>

## UE::Geometry::FDynamicMesh3::FMeshDifferenceInfo::SetVID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1675 · function

```
void UE::Geometry::FDynamicMesh3::FMeshDifferenceInfo::SetVID(int32 VID,int32 OtherVID=InvalidID)
```

AST · строки 1675–1680

```
1677 Записывает в ID значение VID
1678 Записывает в OtherID значение OtherVID
1679 Записывает в IDType значение EIDType::Vertex
```

<a id="sym-1435030"></a>

## UE::Geometry::FDynamicMesh3::FMeshDifferenceInfo::SetTID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1681 · function

```
void UE::Geometry::FDynamicMesh3::FMeshDifferenceInfo::SetTID(int32 TID,int32 OtherTID=InvalidID)
```

AST · строки 1681–1686

```
1683 Записывает в ID значение TID
1684 Записывает в OtherID значение OtherTID
1685 Записывает в IDType значение EIDType::Triangle
```

<a id="sym-1435031"></a>

## UE::Geometry::FDynamicMesh3::FMeshDifferenceInfo::SetEID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1687 · function

```
void UE::Geometry::FDynamicMesh3::FMeshDifferenceInfo::SetEID(int32 EID,int32 OtherEID=InvalidID)
```

AST · строки 1687–1692

```
1689 Записывает в ID значение EID
1690 Записывает в OtherID значение OtherEID
1691 Записывает в IDType значение EIDType::Edge
```

<a id="sym-1435032"></a>

## UE::Geometry::FDynamicMesh3::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1699 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsSameAs(const FDynamicMesh3 & OtherMesh,const FSameAsOptions & Options) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432826)

Комментарий исходника

```
Check if another mesh is the same as this mesh. By default only checks
vertices and triangles, turn on other parameters w/ flags
```

<a id="sym-1435033"></a>

## UE::Geometry::FDynamicMesh3::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1705 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsSameAs(const FDynamicMesh3 & OtherMesh,const FSameAsOptions & Options,FMeshDifferenceInfo & OutMeshDifferenceInfo) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432827)

Комментарий исходника

```
Check if another mesh is the same as this mesh. By default only checks
vertices and triangles, turn on other parameters w/ flags
@param OutMeshDifferenceInfo If the meshes are not the same, this struct may provide additional info as to the source of difference. Note it will only indicate the first difference found, not a complete report of differences.
```

<a id="sym-1435034"></a>

## UE::Geometry::FDynamicMesh3::IsSameAs_Helper

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1707 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsSameAs_Helper(const FDynamicMesh3 & OtherMesh,const FSameAsOptions & Options,FMeshDifferenceInfo * OutMeshDifferenceInfo=nullptr) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432828)

<a id="sym-1435035"></a>

## UE::Geometry::FDynamicMesh3::FValidityOptions::FValidityOptions

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1721 · function

```
UE::Geometry::FDynamicMesh3::FValidityOptions::FValidityOptions(bool bAllowNonManifoldVertices=false,bool bAllowAdjacentFacesReverseOrientation=false)
```

AST · строки 1721–1724

```
1722 Инициализирует — : bAllowNonManifoldVertices(bAllowNonManifoldVertices) , bAllowAdjacentFacesReverseOrientation(bAllowAdjacentFacesReverseOrientation)
1724 Пустое тело функции.
```

<a id="sym-1435036"></a>

## UE::Geometry::FDynamicMesh3::FValidityOptions::Permissive

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1729 · function

```
FValidityOptions UE::Geometry::FDynamicMesh3::FValidityOptions::Permissive()
```

AST · строки 1729–1735

```
1731 Объявляет — FValidityOptions ToRet;
1732 Записывает в ToRet.bAllowAdjacentFacesReverseOrientation значение true
1733 Записывает в ToRet.bAllowNonManifoldVertices значение true
1734 Возвращает ToRet
```

<a id="sym-1435037"></a>

## UE::Geometry::FDynamicMesh3::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1741 · prototype

```
bool UE::Geometry::FDynamicMesh3::CheckValidity(FValidityOptions ValidityOptions=FValidityOptions (),EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432831)

Комментарий исходника

```
Checks that the mesh is well-formed, ie all internal data structures are consistent
```

<a id="sym-1435038"></a>

## UE::Geometry::FDynamicMesh3::SetTriangleInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1748 · function

```
void UE::Geometry::FDynamicMesh3::SetTriangleInternal(int TriangleID,int v0,int v1,int v2)
```

AST · строки 1748–1751

```
1750 Записывает в Triangles[TriangleID] значение FIndex3i(v0, v1, v2)
```

<a id="sym-1435039"></a>

## UE::Geometry::FDynamicMesh3::SetTriangleEdgesInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1752 · function

```
void UE::Geometry::FDynamicMesh3::SetTriangleEdgesInternal(int TriangleID,int e0,int e1,int e2)
```

AST · строки 1752–1755

```
1754 Записывает в TriangleEdges[TriangleID] значение FIndex3i(e0, e1, e2)
```

<a id="sym-1435040"></a>

## UE::Geometry::FDynamicMesh3::AddEdgeInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1757 · function

```
int UE::Geometry::FDynamicMesh3::AddEdgeInternal(int vA,int vB,int tA,int tB=InvalidID)
```

AST · строки 1757–1768

```
1759 Если (vB < vA)
1760   Объявляет — int t = vB;
1760   Записывает в vB значение vA
1760   Записывает в vA значение t
1762 Объявляет — int eid = EdgeRefCounts.Allocate();
1763 Вызывает Edges.InsertAt(FEdge{ {vA, vB},{tA, tB} }, eid)
1764 Вызывает VertexEdgeLists.Insert(vA, eid)
1765 Вызывает VertexEdgeLists.Insert(vB, eid)
1766 Возвращает eid
```

<a id="sym-1435041"></a>

## UE::Geometry::FDynamicMesh3::AddTriangleInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1769 · prototype

```
int UE::Geometry::FDynamicMesh3::AddTriangleInternal(int a,int b,int c,int e0,int e1,int e2)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432835)

<a id="sym-1435042"></a>

## UE::Geometry::FDynamicMesh3::ReplaceTriangleVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1771 · function

```
int UE::Geometry::FDynamicMesh3::ReplaceTriangleVertex(int TriangleID,int vOld,int vNew)
```

AST · строки 1771–1783

```
1773 Объявляет — FIndex3i& Triangle = Triangles[TriangleID];
1774 Перебор — for (int i : {0, 1, 2})
1776   Если (Triangle[i] == vOld)
1778     Записывает в Triangle[i] значение vNew
1779     Возвращает 0
1782 Возвращает -1
```

<a id="sym-1435043"></a>

## UE::Geometry::FDynamicMesh3::AllocateEdgesList

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1785 · function

```
void UE::Geometry::FDynamicMesh3::AllocateEdgesList(int VertexID)
```

AST · строки 1785–1792

```
1787 Если (VertexID < (int)VertexEdgeLists.Size())
1789   Вызывает VertexEdgeLists.Clear(VertexID)
1791 Вызывает VertexEdgeLists.AllocateAt(VertexID)
```

<a id="sym-1435044"></a>

## UE::Geometry::FDynamicMesh3::GetVertexEdgesList

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1795 · function

```
void UE::Geometry::FDynamicMesh3::GetVertexEdgesList(int VertexID,ArrayType & EdgesOut) const
```

AST · строки 1795–1801

```
1797 Перебор — for (int eid : VertexEdgeLists.Values(VertexID))
1799   Вызывает EdgesOut.Add(eid)
```

<a id="sym-1435045"></a>

## UE::Geometry::FDynamicMesh3::SetEdgeVerticesInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1803 · function

```
void UE::Geometry::FDynamicMesh3::SetEdgeVerticesInternal(int EdgeID,int a,int b)
```

AST · строки 1803–1811

```
1805 Если (a > b)
1807   Вызывает Swap(a,b)
1809 Записывает в Edges[EdgeID].Vert[0] значение a
1810 Записывает в Edges[EdgeID].Vert[1] значение b
```

<a id="sym-1435046"></a>

## UE::Geometry::FDynamicMesh3::SetEdgeTrianglesInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1813 · function

```
void UE::Geometry::FDynamicMesh3::SetEdgeTrianglesInternal(int EdgeID,int t0,int t1)
```

AST · строки 1813–1817

```
1815 Записывает в Edges[EdgeID].Tri[0] значение t0
1816 Записывает в Edges[EdgeID].Tri[1] значение t1
```

<a id="sym-1435047"></a>

## UE::Geometry::FDynamicMesh3::ReplaceEdgeVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1819 · prototype

```
int UE::Geometry::FDynamicMesh3::ReplaceEdgeVertex(int EdgeID,int vOld,int vNew)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432836)

<a id="sym-1435048"></a>

## UE::Geometry::FDynamicMesh3::ReplaceEdgeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1820 · prototype

```
int UE::Geometry::FDynamicMesh3::ReplaceEdgeTriangle(int EdgeID,int tOld,int tNew)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432837)

<a id="sym-1435049"></a>

## UE::Geometry::FDynamicMesh3::ReplaceTriangleEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1821 · prototype

```
int UE::Geometry::FDynamicMesh3::ReplaceTriangleEdge(int EdgeID,int eOld,int eNew)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432838)

<a id="sym-1435050"></a>

## UE::Geometry::FDynamicMesh3::TriangleHasVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1823 · function

```
bool UE::Geometry::FDynamicMesh3::TriangleHasVertex(int TriangleID,int VertexID) const
```

AST · строки 1823–1827

```
1825 Возвращает Triangles[TriangleID][0] == VertexID || Triangles[TriangleID][1] == VertexID || Triangles[TriangleID][2] == VertexID
```

<a id="sym-1435051"></a>

## UE::Geometry::FDynamicMesh3::TriHasNeighbourTri

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1829 · function

```
bool UE::Geometry::FDynamicMesh3::TriHasNeighbourTri(int CheckTriID,int NbrTriID) const
```

AST · строки 1829–1834

```
1831 Возвращает EdgeHasTriangle(TriangleEdges[CheckTriID][0], NbrTriID) || EdgeHasTriangle(TriangleEdges[CheckTriID][1], NbrTriID) || EdgeHasTriangle(TriangleEdges[CheckTriID][2], NbrTriID)
```

<a id="sym-1435052"></a>

## UE::Geometry::FDynamicMesh3::TriHasSequentialVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1836 · function

```
bool UE::Geometry::FDynamicMesh3::TriHasSequentialVertices(int TriangleID,int vA,int vB) const
```

AST · строки 1836–1840

```
1838 Объявляет — const FIndex3i& Tri = Triangles[TriangleID];
1839 Возвращает ((Tri.A == vA && Tri.B == vB) || (Tri.B == vA && Tri.C == vB) || (Tri.C == vA && Tri.A == vB))
```

<a id="sym-1435053"></a>

## UE::Geometry::FDynamicMesh3::FindTriangleEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1842 · prototype

```
int UE::Geometry::FDynamicMesh3::FindTriangleEdge(int TriangleID,int vA,int vB) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432839)

<a id="sym-1435054"></a>

## UE::Geometry::FDynamicMesh3::FindEdgeInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1844 · prototype

```
int32 UE::Geometry::FDynamicMesh3::FindEdgeInternal(int32 vA,int32 vB,bool & bIsBoundary) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432840)

<a id="sym-1435055"></a>

## UE::Geometry::FDynamicMesh3::EdgeHasVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1846 · function

```
bool UE::Geometry::FDynamicMesh3::EdgeHasVertex(int EdgeID,int VertexID) const
```

AST · строки 1846–1850

```
1848 Объявляет — const FIndex2i Verts = Edges[EdgeID].Vert;
1849 Возвращает (Verts[0] == VertexID) || (Verts[1] == VertexID)
```

<a id="sym-1435056"></a>

## UE::Geometry::FDynamicMesh3::EdgeHasTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1851 · function

```
bool UE::Geometry::FDynamicMesh3::EdgeHasTriangle(int EdgeID,int TriangleID) const
```

AST · строки 1851–1855

```
1853 Объявляет — const FIndex2i Tris = Edges[EdgeID].Tri;
1854 Возвращает (Tris[0] == TriangleID) || (Tris[1] == TriangleID)
```

<a id="sym-1435057"></a>

## UE::Geometry::FDynamicMesh3::GetOtherEdgeVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1857 · function

```
int UE::Geometry::FDynamicMesh3::GetOtherEdgeVertex(int EdgeID,int VertexID) const
```

AST · строки 1857–1861

```
1859 Объявляет — const FIndex2i Verts = Edges[EdgeID].Vert;
1860 Возвращает (Verts[0] == VertexID) ? Verts[1] : ((Verts[1] == VertexID) ? Verts[0] : InvalidID)
```

<a id="sym-1435058"></a>

## UE::Geometry::FDynamicMesh3::GetOtherEdgeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1862 · function

```
int UE::Geometry::FDynamicMesh3::GetOtherEdgeTriangle(int EdgeID,int TriangleID) const
```

AST · строки 1862–1866

```
1864 Объявляет — const FIndex2i Tris = Edges[EdgeID].Tri;
1865 Возвращает (Tris[0] == TriangleID) ? Tris[1] : ((Tris[1] == TriangleID) ? Tris[0] : InvalidID)
```

<a id="sym-1435059"></a>

## UE::Geometry::FDynamicMesh3::AddTriangleEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1868 · function

```
void UE::Geometry::FDynamicMesh3::AddTriangleEdge(int TriangleID,int v0,int v1,int j,int EdgeID)
```

AST · строки 1868–1880

```
1870 Объявляет — FIndex3i& TriEdges = TriangleEdges.ElementAt(TriangleID, FIndex3i(InvalidID, InvalidID, InvalidID));
1871 Если (EdgeID != InvalidID)
1873   Записывает в Edges[EdgeID].Tri[1] значение TriangleID
1874   Записывает в TriEdges[j] значение EdgeID
1876 Иначе
1878   Записывает в TriEdges[j] значение AddEdgeInternal(v0, v1, TriangleID)
```

<a id="sym-1435060"></a>

## UE::Geometry::FDynamicMesh3::GetOrderedOneRingEdgeTris

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1886 · function

```
FIndex2i UE::Geometry::FDynamicMesh3::GetOrderedOneRingEdgeTris(int VertexID,int EdgeID) const
```

AST · строки 1886–1895

```
1888 Объявляет — const FIndex2i Tris = Edges[EdgeID].Tri;
1890 Объявляет — int vOther = GetOtherEdgeVertex(EdgeID, VertexID);
1891 Объявляет — int et1 = Tris[1];
1892 Записывает в et1 значение (et1 != InvalidID && TriHasSequentialVertices(et1, VertexID, vOther)) ? et1 : InvalidID
1893 Объявляет — int et0 = Tris[0];
1894 Возвращает TriHasSequentialVertices(et0, VertexID, vOther) ? FIndex2i(et0, et1) : FIndex2i(et1, InvalidID)
```

<a id="sym-1435061"></a>

## UE::Geometry::FDynamicMesh3::ReverseTriOrientationInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1898 · prototype

```
void UE::Geometry::FDynamicMesh3::ReverseTriOrientationInternal(int TriangleID)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432860)

<a id="sym-1435062"></a>

## UE::Geometry::FDynamicMesh3::SerializeInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1906 · prototype

```
void UE::Geometry::FDynamicMesh3::SerializeInternal(FArchive & Ar,void * Ptr)
```

Комментарий исходника

```
Internal implementations for serialization to allow for better code separation between different versions and other implementation details.
@tparam Variant Identifier for a specific implementation, e.g. depending on the version and/or specific options.
@param Ptr Pointer to optional data, e.g. version specific options.
```

<a id="sym-1435063"></a>

## UE::Geometry::FDynamicMesh3::CanCollapseEdgeInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1909 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::CanCollapseEdgeInternal(int vKeep,int vRemove,double collapse_t,FEdgeCollapseInfo * OutCollapseInfo) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432872)

Комментарий исходника

```
We keep this version of CanCollapseEdge internal because the CollapseInfo struct may only be partially filled out by the function
```

<a id="sym-1435064"></a>

## UE::Geometry::FDynamicMesh3::CanCollapseEdgeInternal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1911 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::CanCollapseEdgeInternal(int vKeep,int vRemove,double collapse_t,const FCollapseEdgeOptions & Options,FEdgeCollapseInfo * OutCollapseInfo) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432873)

<a id="sym-1435065"></a>

## UE::Geometry::Debug::StashDebugMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1927 · prototype

```
void UE::Geometry::Debug::StashDebugMesh(const FDynamicMesh3 & Mesh,FString DebugMeshName)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432847)

Комментарий исходника

```
Store a copy of Mesh in a global Debug Meshes TMap<DebugMeshName, Mesh>.
The mesh will exist until the Engine exits, unless FetchDebugMesh or ClearAllDebugMeshes removes it
```

<a id="sym-1435066"></a>

## UE::Geometry::Debug::FetchDebugMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1933 · prototype

```
bool UE::Geometry::Debug::FetchDebugMesh(FString DebugMeshName,FDynamicMesh3 & MeshOut,bool bClear)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432848)

Комментарий исходника

```
If a mesh was previously stored via StashDebugMesh with the given DebugMeshName, 
copy it to MeshOut, and optionally remove it from the Debug Meshes map
```

<a id="sym-1435067"></a>

## UE::Geometry::Debug::ClearAllDebugMeshes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1938 · prototype

```
void UE::Geometry::Debug::ClearAllDebugMeshes()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432846)

Комментарий исходника

```
Discard all debug meshes stored in the global Debug Meshes map
```

<a id="sym-1435068"></a>

## UE::Geometry::FDynamicMeshAttributeSet::FDynamicMeshAttributeSet

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 86 · prototype

```
UE::Geometry::FDynamicMeshAttributeSet::FDynamicMeshAttributeSet(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432962)

<a id="sym-1435069"></a>

## UE::Geometry::FDynamicMeshAttributeSet::FDynamicMeshAttributeSet

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 88 · prototype

```
UE::Geometry::FDynamicMeshAttributeSet::FDynamicMeshAttributeSet(FDynamicMesh3 * Mesh,int32 NumUVLayers,int32 NumNormalLayers)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432963)

<a id="sym-1435070"></a>

## UE::Geometry::FDynamicMeshAttributeSet::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 92 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::Copy(const FDynamicMeshAttributeSet & Copy)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432965)

<a id="sym-1435071"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsCompact

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 95 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsCompact() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432966)

Комментарий исходника

```
returns true if the attached overlays/attributes are compact
```

<a id="sym-1435072"></a>

## UE::Geometry::FDynamicMeshAttributeSet::CompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 104 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::CompactCopy(const FCompactMaps & CompactMaps,const FDynamicMeshAttributeSet & Copy)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432967)

Комментарий исходника

```
Performs a CompactCopy of the attached overlays/attributes.
Called by the parent mesh CompactCopy function.

@param CompactMaps Maps indicating how vertices and triangles were changes in the parent
@param Copy The attribute set to be copied
```

<a id="sym-1435073"></a>

## UE::Geometry::FDynamicMeshAttributeSet::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 112 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::CompactInPlace(const FCompactMaps & CompactMaps)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432970)

Комментарий исходника

```
Compacts the attribute set in place
Called by the parent mesh CompactInPlace function

@param CompactMaps Maps of how the vertices and triangles were compacted in the parent
```

<a id="sym-1435074"></a>

## UE::Geometry::FDynamicMeshAttributeSet::SplitAllBowties

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 119 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::SplitAllBowties(bool bParallel=true)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432971)

Комментарий исходника

```
Split all bowtie vertices in all layers
@param bParallel if true, layers are processed in parallel
```

<a id="sym-1435075"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnableMatchingAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 129 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnableMatchingAttributes(const FDynamicMeshAttributeSet & ToMatch,bool bClearExisting=true,bool bDiscardExtraAttributes=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432974)

Комментарий исходника

```
Enable the matching attributes and overlay layers as the ToMatch set, but do not copy any data across.
If bClearExisting=true, all existing attributes are cleared, so after the function there is an exact match
but any existing attribute data is lost (!)
If bClearExisting=false, new attributes are added, but existing attributes and data are preserved
If bDiscardExtraAttributes=true and bClearExisting=false, then attributes in the current set but not in ToMatch are discarded, but existing attributes are not cleared/reset
```

<a id="sym-1435076"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetParentMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 132 · function

```
const FDynamicMesh3 * UE::Geometry::FDynamicMeshAttributeSet::GetParentMesh() const
```

AST · строки 132–132

```
132 Возвращает ParentMesh
```

<a id="sym-1435077"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetParentMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 134 · function

```
FDynamicMesh3 * UE::Geometry::FDynamicMeshAttributeSet::GetParentMesh()
```

AST · строки 134–134

```
134 Возвращает ParentMesh
```

<a id="sym-1435078"></a>

## UE::Geometry::FDynamicMeshAttributeSet::Reparent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 138 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::Reparent(FDynamicMesh3 * NewParent)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432975)

Комментарий исходника

```
@set the parent mesh for this overlay.  Only safe for use during FDynamicMesh move
```

<a id="sym-1435079"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSeamEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 143 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSeamEdge(int EdgeID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433006)

Комментарий исходника

```
@return true if the given edge is a seam edge in any overlay
```

<a id="sym-1435080"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSeamEndEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 146 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSeamEndEdge(int EdgeID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433007)

Комментарий исходника

```
@return true if the given edge is the termination of a seam in any overlay
```

<a id="sym-1435081"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSeamEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 150 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSeamEdge(int EdgeID,bool & bIsUVSeamOut,bool & bIsNormalSeamOut,bool & bIsColorSeamOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433008)

Комментарий исходника

```
@return true if the given edge is a seam edge in any overlay. This version considers tangent seams as a type of normal seam; to consider tangent seams separately, call the 4-argument IsSeamEdge instead.
```

<a id="sym-1435082"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSeamEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 153 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSeamEdge(int EdgeID,bool & bIsUVSeamOut,bool & bIsNormalSeamOut,bool & bIsColorSeamOut,bool & bIsTangentSeamOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433009)

Комментарий исходника

```
@return true if the given edge is a seam edge in any overlay
```

<a id="sym-1435083"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSeamVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 156 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSeamVertex(int VertexID,bool bBoundaryIsSeam=true) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433010)

Комментарий исходника

```
@return true if the given vertex is a seam vertex in any overlay
```

<a id="sym-1435084"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSeamIntersectionVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 159 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSeamIntersectionVertex(int32 VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433011)

Комментарий исходника

```
@return true if the given vertex is a seam intersection vertex in any overlay
```

<a id="sym-1435085"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsMaterialBoundaryEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 162 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsMaterialBoundaryEdge(int EdgeID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433012)

Комментарий исходника

```
@return true if the given edge is a material ID boundary
```

<a id="sym-1435086"></a>

## UE::Geometry::FDynamicMeshAttributeSet::NumUVLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 169 · function

```
int UE::Geometry::FDynamicMeshAttributeSet::NumUVLayers() const
```

Возвращает результат UVLayers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает UVLayers.Num()
```

<a id="sym-1435087"></a>

## UE::Geometry::FDynamicMeshAttributeSet::SetNumUVLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 175 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::SetNumUVLayers(int Num)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432976)

Комментарий исходника

```
Set number of UV (2-vector float overlay) layers
```

<a id="sym-1435088"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetUVLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 178 · function

```
FDynamicMeshUVOverlay * UE::Geometry::FDynamicMeshAttributeSet::GetUVLayer(int Index)
```

AST · строки 178–185

```
180 Если (Index < UVLayers.Num() && Index > -1)
182   Возвращает &UVLayers[Index]
184 Возвращает nullptr
```

<a id="sym-1435089"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetUVLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 188 · function

```
const FDynamicMeshUVOverlay * UE::Geometry::FDynamicMeshAttributeSet::GetUVLayer(int Index) const
```

AST · строки 188–195

```
190 Если (Index < UVLayers.Num() && Index > -1)
192   Возвращает &UVLayers[Index]
194 Возвращает nullptr
```

<a id="sym-1435090"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryUV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 198 · function

```
FDynamicMeshUVOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryUV()
```

Возвращает результат GetUVLayer с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает GetUVLayer(0)
```

<a id="sym-1435091"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryUV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 203 · function

```
const FDynamicMeshUVOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryUV() const
```

Возвращает результат GetUVLayer с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает GetUVLayer(0)
```

<a id="sym-1435092"></a>

## UE::Geometry::FDynamicMeshAttributeSet::NumNormalLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 214 · function

```
int UE::Geometry::FDynamicMeshAttributeSet::NumNormalLayers() const
```

Возвращает результат NormalLayers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает NormalLayers.Num()
```

<a id="sym-1435093"></a>

## UE::Geometry::FDynamicMeshAttributeSet::SetNumNormalLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 220 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::SetNumNormalLayers(int Num)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432979)

Комментарий исходника

```
Set number of Normals (3-vector float overlay) layers
```

<a id="sym-1435094"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnableTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 223 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnableTangents()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432977)

Комментарий исходника

```
Enable Tangents overlays (Tangent = Normal layer 1, Bitangent = Normal layer 2)
```

<a id="sym-1435095"></a>

## UE::Geometry::FDynamicMeshAttributeSet::DisableTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 226 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::DisableTangents()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432978)

Комментарий исходника

```
Disable Tangents overlays
```

<a id="sym-1435096"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetNormalLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 229 · function

```
FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::GetNormalLayer(int Index)
```

AST · строки 229–236

```
231 Если (Index < NormalLayers.Num() && Index > -1)
233   Возвращает &NormalLayers[Index]
235 Возвращает nullptr
```

<a id="sym-1435097"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetNormalLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 239 · function

```
const FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::GetNormalLayer(int Index) const
```

AST · строки 239–246

```
241 Если (Index < NormalLayers.Num() && Index > -1)
243   Возвращает &NormalLayers[Index]
245 Возвращает nullptr
```

<a id="sym-1435098"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 250 · function

```
FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryNormals()
```

Возвращает результат GetNormalLayer с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает GetNormalLayer(0)
```

<a id="sym-1435099"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 255 · function

```
const FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryNormals() const
```

Возвращает результат GetNormalLayer с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает GetNormalLayer(0)
```

<a id="sym-1435100"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 260 · function

```
FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryTangents()
```

Возвращает результат GetNormalLayer с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает GetNormalLayer(1)
```

<a id="sym-1435101"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 265 · function

```
const FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryTangents() const
```

Возвращает результат GetNormalLayer с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает GetNormalLayer(1)
```

<a id="sym-1435102"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryBiTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 270 · function

```
FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryBiTangents()
```

Возвращает результат GetNormalLayer с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает GetNormalLayer(2)
```

<a id="sym-1435103"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryBiTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 275 · function

```
const FDynamicMeshNormalOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryBiTangents() const
```

Возвращает результат GetNormalLayer с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает GetNormalLayer(2)
```

<a id="sym-1435104"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasTangentSpace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 281 · function

```
bool UE::Geometry::FDynamicMeshAttributeSet::HasTangentSpace() const
```

AST · строки 281–284

```
283 Возвращает (PrimaryNormals() != nullptr && PrimaryTangents() != nullptr && PrimaryBiTangents() != nullptr)
```

<a id="sym-1435105"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasPrimaryColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 286 · function

```
bool UE::Geometry::FDynamicMeshAttributeSet::HasPrimaryColors() const
```

AST · строки 286–289

```
288 Возвращает !!ColorLayer
```

<a id="sym-1435106"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 291 · function

```
FDynamicMeshColorOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryColors()
```

Возвращает результат ColorLayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает ColorLayer.Get()
```

<a id="sym-1435107"></a>

## UE::Geometry::FDynamicMeshAttributeSet::PrimaryColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 296 · function

```
const FDynamicMeshColorOverlay * UE::Geometry::FDynamicMeshAttributeSet::PrimaryColors() const
```

Возвращает результат ColorLayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает ColorLayer.Get()
```

<a id="sym-1435108"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnablePrimaryColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 301 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnablePrimaryColors()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432980)

<a id="sym-1435109"></a>

## UE::Geometry::FDynamicMeshAttributeSet::DisablePrimaryColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 303 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::DisablePrimaryColors()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432981)

<a id="sym-1435110"></a>

## UE::Geometry::FDynamicMeshAttributeSet::NumPolygroupLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 310 · prototype

```
int32 UE::Geometry::FDynamicMeshAttributeSet::NumPolygroupLayers() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432982)

Комментарий исходника

```
@return number of Polygroup layers
```

<a id="sym-1435111"></a>

## UE::Geometry::FDynamicMeshAttributeSet::SetNumPolygroupLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 313 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::SetNumPolygroupLayers(int32 Num)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432983)

Комментарий исходника

```
Set the number of Polygroup layers
```

<a id="sym-1435112"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetPolygroupLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 316 · prototype

```
FDynamicMeshPolygroupAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetPolygroupLayer(int Index)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432984)

Комментарий исходника

```
@return the Polygroup layer at the given Index
```

<a id="sym-1435113"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetPolygroupLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 319 · prototype

```
const FDynamicMeshPolygroupAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetPolygroupLayer(int Index) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432985)

Комментарий исходника

```
@return the Polygroup layer at the given Index
```

<a id="sym-1435114"></a>

## UE::Geometry::FDynamicMeshAttributeSet::NumWeightLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 326 · prototype

```
int32 UE::Geometry::FDynamicMeshAttributeSet::NumWeightLayers() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432986)

Комментарий исходника

```
@return number of weight layers
```

<a id="sym-1435115"></a>

## UE::Geometry::FDynamicMeshAttributeSet::SetNumWeightLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 329 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::SetNumWeightLayers(int32 Num)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432987)

Комментарий исходника

```
Set the number of weight layers
```

<a id="sym-1435116"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveWeightLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 332 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::RemoveWeightLayer(int32 Index)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432988)

Комментарий исходника

```
Remove a weight layer at the specified index
```

<a id="sym-1435117"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetWeightLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 335 · prototype

```
FDynamicMeshWeightAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetWeightLayer(int Index)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432989)

Комментарий исходника

```
@return the weight layer at the given Index
```

<a id="sym-1435118"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetWeightLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 338 · prototype

```
const FDynamicMeshWeightAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetWeightLayer(int Index) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432990)

Комментарий исходника

```
@return the weight layer at the given Index
```

<a id="sym-1435119"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnableMatchingWeightLayersByNames

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 346 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnableMatchingWeightLayersByNames(const FDynamicMeshAttributeSet * ToMatch,bool bDiscardUnmatched)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432991)

Комментарий исходника

```
Make the weight layers 1:1 with those of the ToMatch attribute set, 
adding any missing layers and re-ordering existing layers to match the reference name ordering 
@param ToMatch Reference attribute set whose weight layer names / ordering we must match
@param bDiscardUnmatched Whether to remove unmatched weight layers. Otherwise, they will be left at the end of the weight attribute array.
```

<a id="sym-1435120"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasMaterialID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 354 · function

```
bool UE::Geometry::FDynamicMeshAttributeSet::HasMaterialID() const
```

AST · строки 354–357

```
356 Возвращает !!MaterialIDAttrib
```

<a id="sym-1435121"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnableMaterialID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 360 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnableMaterialID()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432992)

<a id="sym-1435122"></a>

## UE::Geometry::FDynamicMeshAttributeSet::DisableMaterialID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 362 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::DisableMaterialID()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432993)

<a id="sym-1435123"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetMaterialID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 364 · function

```
FDynamicMeshMaterialAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetMaterialID()
```

Возвращает результат MaterialIDAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает MaterialIDAttrib.Get()
```

<a id="sym-1435124"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetMaterialID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 369 · function

```
const FDynamicMeshMaterialAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetMaterialID() const
```

Возвращает результат MaterialIDAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает MaterialIDAttrib.Get()
```

<a id="sym-1435125"></a>

## UE::Geometry::FDynamicMeshAttributeSet::AttachTriangleLabelAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 380 · prototype

```
UE_INTERNAL void UE::Geometry::FDynamicMeshAttributeSet::AttachTriangleLabelAttribute(FName InName,FDynamicMeshTriangleLabelAttribute * InAttribute)
```

Комментарий исходника

```
Attaches and registers the triangle label attribute with a given name.
If an attribute with this name already exists, the existing attribute will be deleted.
```

<a id="sym-1435126"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveTriangleLabelAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 383 · prototype

```
UE_INTERNAL void UE::Geometry::FDynamicMeshAttributeSet::RemoveTriangleLabelAttribute(FName InName)
```

Комментарий исходника

```
Remove a triangle label attribute matching the given name.
```

<a id="sym-1435127"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveAllTriangleLabelAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 386 · prototype

```
UE_INTERNAL void UE::Geometry::FDynamicMeshAttributeSet::RemoveAllTriangleLabelAttributes()
```

Комментарий исходника

```
Remove all triangle label attributes
```

<a id="sym-1435128"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasTriangleLabelAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 389 · prototype

```
UE_INTERNAL bool UE::Geometry::FDynamicMeshAttributeSet::HasTriangleLabelAttribute(FName InName) const
```

Комментарий исходника

```
Returns true if the list of triangle label attributes includes the given name.
```

<a id="sym-1435129"></a>

## UE::Geometry::FDynamicMeshAttributeSet::FindTriangleLabelAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 392 · prototype

```
UE_INTERNAL FDynamicMeshTriangleLabelAttribute * UE::Geometry::FDynamicMeshAttributeSet::FindTriangleLabelAttribute(FName InName) const
```

Комментарий исходника

```
Returns a pointer to the triangle label attribute of the given name or null ptr if it does not exist
```

<a id="sym-1435130"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetTriangleLabelAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 395 · prototype

```
UE_INTERNAL const TMap<FName,TUniquePtr<FDynamicMeshTriangleLabelAttribute>> & UE::Geometry::FDynamicMeshAttributeSet::GetTriangleLabelAttributes() const
```

Комментарий исходника

```
Returns the existing triangle label attributes.
```

<a id="sym-1435131"></a>

## UE::Geometry::FDynamicMeshAttributeSet::AttachSkinWeightsAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 401 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::AttachSkinWeightsAttribute(FName InProfileName,FDynamicMeshVertexSkinWeightsAttribute * InAttribute)
```

[Разбор связанной реализации](symbols-1433.md#sym-1433000)

Комментарий исходника

```
Create a new skin weights attribute with a given skin weights profile name. If an attribute already exists with
that name, that existing attribute will be deleted.
```

<a id="sym-1435132"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveSkinWeightsAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 404 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::RemoveSkinWeightsAttribute(FName InProfileName)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433001)

Комментарий исходника

```
Remove a skin weights attribute matching the given profile name.
```

<a id="sym-1435133"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveAllSkinWeightsAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 407 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::RemoveAllSkinWeightsAttributes()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433002)

Комментарий исходника

```
Remove all skin weights attributes
```

<a id="sym-1435134"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasSkinWeightsAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 410 · function

```
bool UE::Geometry::FDynamicMeshAttributeSet::HasSkinWeightsAttribute(FName InProfileName) const
```

Возвращает результат SkinWeightAttributes.Contains с аргументами InProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает SkinWeightAttributes.Contains(InProfileName)
```

<a id="sym-1435135"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetSkinWeightsAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 417 · function

```
FDynamicMeshVertexSkinWeightsAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetSkinWeightsAttribute(FName InProfileName) const
```

AST · строки 417–427

```
419 Если (SkinWeightAttributes.Contains(InProfileName))
421   Возвращает SkinWeightAttributes[InProfileName].Get()
423 Иначе
425   Возвращает nullptr
```

<a id="sym-1435136"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetSkinWeightsAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 430 · function

```
const TMap<FName,TUniquePtr<FDynamicMeshVertexSkinWeightsAttribute>> & UE::Geometry::FDynamicMeshAttributeSet::GetSkinWeightsAttributes() const
```

Границы Ctags · строки 430–433

```
432 Возвращает SkinWeightAttributes
```

<a id="sym-1435137"></a>

## UE::Geometry::FDynamicMeshAttributeSet::AttachMorphTargetAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 439 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::AttachMorphTargetAttribute(FName InMorphTargetName,FDynamicMeshMorphTargetAttribute * InAttribute)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433003)

Комментарий исходника

```
Create a new morph target attribute with a given name. If an attribute already exists with
that name, that existing attribute will be deleted.
```

<a id="sym-1435138"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveMorphTargetAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 442 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::RemoveMorphTargetAttribute(FName InMorphTargetName)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433004)

Комментарий исходника

```
Remove a morph target attribute matching the given name.
```

<a id="sym-1435139"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveAllMorphTargetAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 445 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::RemoveAllMorphTargetAttributes()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433005)

Комментарий исходника

```
Remove all morph target attributes
```

<a id="sym-1435140"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasMorphTargetAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 448 · function

```
bool UE::Geometry::FDynamicMeshAttributeSet::HasMorphTargetAttribute(FName InMorphTargetName) const
```

Возвращает результат MorphTargetAttributes.Contains с аргументами InMorphTargetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает MorphTargetAttributes.Contains(InMorphTargetName)
```

<a id="sym-1435141"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetMorphTargetAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 455 · function

```
FDynamicMeshMorphTargetAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetMorphTargetAttribute(FName InMorphTargetName) const
```

AST · строки 455–465

```
457 Если (const TUniquePtr<FDynamicMeshMorphTargetAttribute>* AttributePtr = MorphTargetAttributes.Find(InMorphTargetName))
459   Возвращает AttributePtr->Get()
461 Иначе
463   Возвращает nullptr
```

<a id="sym-1435142"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetMorphTargetAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 468 · function

```
const TMap<FName,TUniquePtr<FDynamicMeshMorphTargetAttribute>> & UE::Geometry::FDynamicMeshAttributeSet::GetMorphTargetAttributes() const
```

Границы Ctags · строки 468–471

```
470 Возвращает MorphTargetAttributes
```

<a id="sym-1435143"></a>

## UE::Geometry::FDynamicMeshAttributeSet::CopyBoneAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 480 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::CopyBoneAttributes(const FDynamicMeshAttributeSet & Copy)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433038)

Комментарий исходника

```
Copy all bone attributes from the given attribute set to this attribute set, removing any values that were there before. 
 @param Copy The attribute set to copy from.
```

<a id="sym-1435144"></a>

## UE::Geometry::FDynamicMeshAttributeSet::CopyBoneAttributesWithRemapping

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 490 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::CopyBoneAttributesWithRemapping(const FDynamicMeshAttributeSet & Copy,const TMap<FName,FName> & BoneHierarchy)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433039)

Комментарий исходника

```
Copy bone attributes from the given attribute set to this attribute set, removing any values that were there before, using
 the given bone hierarchy map to control which bones are copied, and how parent bone indices should be remapped. 
 @param Copy The attribute set to copy from.
 @param BoneHierarchy The hierarchy to use to copy. The key is the bone name to copy and value is the new parent name to
   assign to it upon copy. The order of the resulting values is the same as in the Copy. A parent name of NAME_None indicates
   that the bone is a root bone and will have a parent index of INDEX_NONE. If a parent name is not in the list of bones to
   copy, then that bone's parent index will also be set to INDEX_NONE.
```

<a id="sym-1435145"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnableMatchingBoneAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 492 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnableMatchingBoneAttributes(const FDynamicMeshAttributeSet & ToMatch,bool bClearExisting,bool bDiscardExtraAttributes)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433040)

<a id="sym-1435146"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSameBoneAttributesAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 495 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSameBoneAttributesAs(const FDynamicMeshAttributeSet & Other) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433043)

Комментарий исходника

```
@note Only compares bone names and parent indices.
```

<a id="sym-1435147"></a>

## UE::Geometry::FDynamicMeshAttributeSet::CheckBoneValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 501 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::CheckBoneValidity(EValidityCheckFailMode FailMode) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433045)

Комментарий исходника

```
The attribute is valid if either all attributes are empty or if the bone name attribute is not empty then all the other
attributes must be either empty or their size is equal to the bone name attribute size.
```

<a id="sym-1435148"></a>

## UE::Geometry::FDynamicMeshAttributeSet::AppendBonesUnique

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 511 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::AppendBonesUnique(const FDynamicMeshAttributeSet & Other)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433044)

Комментарий исходника

```
Append bone attributes from another set. When appending, the bone attributes in the Other set will only be 
appended if a bone with the same name does not exist in the current bone name attribute. Hence, the 
order of the bones in this set is preserved.

@return true, if append was successful
```

<a id="sym-1435149"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnableBones

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 514 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnableBones(const int InBonesNum)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433041)

Комментарий исходника

```
Enable all bone attributes and intialize their size to the given bone number.
```

<a id="sym-1435150"></a>

## UE::Geometry::FDynamicMeshAttributeSet::DisableBones

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 517 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::DisableBones()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433042)

Комментарий исходника

```
Disable all bone attributes.
```

<a id="sym-1435151"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetNumBones

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 520 · prototype

```
int32 UE::Geometry::FDynamicMeshAttributeSet::GetNumBones() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433037)

Комментарий исходника

```
Get number of bones.
```

<a id="sym-1435152"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasBones

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 522 · function

```
bool UE::Geometry::FDynamicMeshAttributeSet::HasBones() const
```

AST · строки 522–525

```
524 Возвращает !!BoneNameAttrib
```

<a id="sym-1435153"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBoneNames

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 527 · function

```
FDynamicMeshBoneNameAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBoneNames()
```

Возвращает результат BoneNameAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает BoneNameAttrib.Get()
```

<a id="sym-1435154"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBoneNames

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 532 · function

```
const FDynamicMeshBoneNameAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBoneNames() const
```

Возвращает результат BoneNameAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает BoneNameAttrib.Get()
```

<a id="sym-1435155"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBoneParentIndices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 537 · function

```
FDynamicMeshBoneParentIndexAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBoneParentIndices()
```

Возвращает результат BoneParentIndexAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает BoneParentIndexAttrib.Get()
```

<a id="sym-1435156"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBoneParentIndices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 542 · function

```
const FDynamicMeshBoneParentIndexAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBoneParentIndices() const
```

Возвращает результат BoneParentIndexAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает BoneParentIndexAttrib.Get()
```

<a id="sym-1435157"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBonePoses

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 547 · function

```
FDynamicMeshBonePoseAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBonePoses()
```

Возвращает результат BonePoseAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает BonePoseAttrib.Get()
```

<a id="sym-1435158"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBonePoses

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 552 · function

```
const FDynamicMeshBonePoseAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBonePoses() const
```

Возвращает результат BonePoseAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает BonePoseAttrib.Get()
```

<a id="sym-1435159"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBoneColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 557 · function

```
FDynamicMeshBoneColorAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBoneColors()
```

Возвращает результат BoneColorAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает BoneColorAttrib.Get()
```

<a id="sym-1435160"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetBoneColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 562 · function

```
const FDynamicMeshBoneColorAttribute * UE::Geometry::FDynamicMeshAttributeSet::GetBoneColors() const
```

Возвращает результат BoneColorAttrib.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает BoneColorAttrib.Get()
```

<a id="sym-1435161"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetSculptLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 567 · function

```
const FDynamicMeshSculptLayers * UE::Geometry::FDynamicMeshAttributeSet::GetSculptLayers() const
```

Применяет унарный оператор & к SculptLayers и возвращает результат.

AST · строки 567–570

```
569 Возвращает &SculptLayers
```

<a id="sym-1435162"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetSculptLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 572 · function

```
FDynamicMeshSculptLayers * UE::Geometry::FDynamicMeshAttributeSet::GetSculptLayers()
```

Применяет унарный оператор & к SculptLayers и возвращает результат.

AST · строки 572–575

```
574 Возвращает &SculptLayers
```

<a id="sym-1435163"></a>

## UE::Geometry::FDynamicMeshAttributeSet::NumSculptLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 578 · function

```
int32 UE::Geometry::FDynamicMeshAttributeSet::NumSculptLayers() const
```

Возвращает результат SculptLayers.Layers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает SculptLayers.Layers.Num()
```

<a id="sym-1435164"></a>

## UE::Geometry::FDynamicMeshAttributeSet::EnableSculptLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 585 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::EnableSculptLayers(int32 MinLayers)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433031)

Комментарий исходника

```
Enable sculpt layers on the mesh, if they are not already enabled.
@param MinLayers Number of layers to enabled. If more layers already exist, no layers will be removed.
```

<a id="sym-1435165"></a>

## UE::Geometry::FDynamicMeshAttributeSet::DiscardSculptLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 588 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::DiscardSculptLayers()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433032)

Комментарий исходника

```
Discard sculpt layer data from the mesh.
```

<a id="sym-1435166"></a>

## UE::Geometry::FDynamicMeshAttributeSet::AttachAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 592 · function

```
void UE::Geometry::FDynamicMeshAttributeSet::AttachAttribute(FName AttribName,FDynamicMeshAttributeBase * Attribute)
```

AST · строки 592–600

```
594 Если (GenericAttributes.Contains(AttribName))
596   Вызывает UnregisterExternalAttribute(GenericAttributes[AttribName].Get())
598 Вызывает GenericAttributes.Add(AttribName, TUniquePtr<FDynamicMeshAttributeBase>(Attribute))
599 Вызывает RegisterExternalAttribute(Attribute)
```

<a id="sym-1435167"></a>

## UE::Geometry::FDynamicMeshAttributeSet::RemoveAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 602 · function

```
void UE::Geometry::FDynamicMeshAttributeSet::RemoveAttribute(FName AttribName)
```

AST · строки 602–609

```
604 Если (GenericAttributes.Contains(AttribName))
606   Вызывает UnregisterExternalAttribute(GenericAttributes[AttribName].Get())
607   Вызывает GenericAttributes.Remove(AttribName)
```

<a id="sym-1435168"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetAttachedAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 611 · function

```
FDynamicMeshAttributeBase * UE::Geometry::FDynamicMeshAttributeSet::GetAttachedAttribute(FName AttribName)
```

AST · строки 611–618

```
613 Если (TUniquePtr<FDynamicMeshAttributeBase>* AttribPtrPtr = GenericAttributes.Find(AttribName))
615   Возвращает AttribPtrPtr->Get()
617 Возвращает nullptr
```

<a id="sym-1435169"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetAttachedAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 620 · function

```
const FDynamicMeshAttributeBase * UE::Geometry::FDynamicMeshAttributeSet::GetAttachedAttribute(FName AttribName) const
```

AST · строки 620–627

```
622 Если (const TUniquePtr<FDynamicMeshAttributeBase>* AttribPtrPtr = GenericAttributes.Find(AttribName))
624   Возвращает AttribPtrPtr->Get()
626 Возвращает nullptr
```

<a id="sym-1435170"></a>

## UE::Geometry::FDynamicMeshAttributeSet::NumAttachedAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 628 · function

```
int UE::Geometry::FDynamicMeshAttributeSet::NumAttachedAttributes() const
```

Возвращает результат GenericAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает GenericAttributes.Num()
```

<a id="sym-1435171"></a>

## UE::Geometry::FDynamicMeshAttributeSet::HasAttachedAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 633 · function

```
bool UE::Geometry::FDynamicMeshAttributeSet::HasAttachedAttribute(FName AttribName) const
```

Возвращает результат GenericAttributes.Contains с аргументами AttribName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–636

```
635 Возвращает GenericAttributes.Contains(AttribName)
```

<a id="sym-1435172"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetAttachedAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 638 · function

```
const TMap<FName,TUniquePtr<FDynamicMeshAttributeBase>> & UE::Geometry::FDynamicMeshAttributeSet::GetAttachedAttributes() const
```

Границы Ctags · строки 638–641

```
640 Возвращает GenericAttributes
```

<a id="sym-1435173"></a>

## UE::Geometry::FDynamicMeshAttributeSet::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 646 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::IsSameAs(const FDynamicMeshAttributeSet & Other,bool bIgnoreDataLayout) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433025)

Комментарий исходника

```
Returns true if this AttributeSet is the same as Other.
```

<a id="sym-1435174"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 655 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,FDynamicMeshAttributeSet & Set)
```

Границы Ctags · строки 655–659

```
657 Вызывает Set.Serialize(Ar, nullptr, false)
658 Возвращает Ar
```

<a id="sym-1435175"></a>

## UE::Geometry::FDynamicMeshAttributeSet::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 668 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::Serialize(FArchive & Ar,const FCompactMaps * CompactMaps,bool bUseCompression)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433029)

Комментарий исходника

```
Serialize to and from an archive.

@param Ar Archive to serialize with.
@param CompactMaps If this is not a null pointer, the mesh serialization compacted the vertex and/or triangle data using the provided mapping. 
@param bUseCompression Use compression for serializing bulk data.
```

<a id="sym-1435176"></a>

## UE::Geometry::FDynamicMeshAttributeSet::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 670 · prototype

```
SIZE_T UE::Geometry::FDynamicMeshAttributeSet::GetByteCount() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433030)

<a id="sym-1435177"></a>

## UE::Geometry::FDynamicMeshAttributeSet::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 717 · function

```
void UE::Geometry::FDynamicMeshAttributeSet::Initialize(int MaxVertexID,int MaxTriangleID)
```

AST · строки 717–727

```
719 Перебор — for (FDynamicMeshUVOverlay& UVLayer : UVLayers)
721   Вызывает UVLayer.InitializeTriangles(MaxTriangleID)
723 Перебор — for (FDynamicMeshNormalOverlay& NormalLayer : NormalLayers)
725   Вызывает NormalLayer.InitializeTriangles(MaxTriangleID)
```

<a id="sym-1435178"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnNewTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 732 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnNewTriangle(int TriangleID,bool bInserted)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433015)

Комментарий исходника

```
These functions are called by the FDynamicMesh3 to update the various
attributes when the parent mesh topology has been modified.
TODO: would it be better to register all the overlays and attributes with the base set and not overload these?  maybe!
```

<a id="sym-1435179"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnNewVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 733 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnNewVertex(int VertexID,bool bInserted)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433013)

<a id="sym-1435180"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnRemoveTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 734 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnRemoveTriangle(int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433016)

<a id="sym-1435181"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnRemoveVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 735 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnRemoveVertex(int VertexID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433014)

<a id="sym-1435182"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnReverseTriOrientation

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 736 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnReverseTriOrientation(int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433017)

<a id="sym-1435183"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnSplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 737 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnSplitEdge(const DynamicMeshInfo::FEdgeSplitInfo & splitInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1435184"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnFlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 738 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnFlipEdge(const DynamicMeshInfo::FEdgeFlipInfo & flipInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1435185"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 739 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnCollapseEdge(const DynamicMeshInfo::FEdgeCollapseInfo & collapseInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1435186"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnPokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 740 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnPokeTriangle(const DynamicMeshInfo::FPokeTriangleInfo & pokeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1435187"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnMergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 741 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnMergeEdges(const DynamicMeshInfo::FMergeEdgesInfo & mergeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1435188"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnMergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 742 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnMergeVertices(const DynamicMeshInfo::FMergeVerticesInfo & mergeInfo)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433023)

<a id="sym-1435189"></a>

## UE::Geometry::FDynamicMeshAttributeSet::OnSplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 743 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::OnSplitVertex(const DynamicMeshInfo::FVertexSplitInfo & SplitInfo,const TArrayView<const int> & TrianglesToUpdate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433024)

<a id="sym-1435190"></a>

## UE::Geometry::FDynamicMeshAttributeSet::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 751 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeSet::CheckValidity(bool bAllowNonmanifold,EValidityCheckFailMode FailMode) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433033)

Комментарий исходника

```
Check validity of attributes

@param bAllowNonmanifold Accept non-manifold topology as valid. Note that this should almost always be true for attributes; non-manifold overlays are generally valid.
@param FailMode Desired behavior if mesh is found invalid
```

<a id="sym-1435191"></a>

## UE::Geometry::FDynamicMeshAttributeSet::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 756 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::Append(const FDynamicMeshAttributeSet & ToAppend,const FDynamicMesh3::FAppendInfo & AppendInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432968)

Комментарий исходника

```
Called by FDynamicMesh3 during a mesh append, to append a corresponding attribute set
```

<a id="sym-1435192"></a>

## UE::Geometry::FDynamicMeshAttributeSet::AppendDefaulted

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshAttributeSet.h, строка 758 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSet::AppendDefaulted(const FDynamicMesh3::FAppendInfo & AppendInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432969)

Комментарий исходника

```
Called by FDynamicMesh3 during a mesh append, to defaulted attributes when the ToAppend mesh did not have an attribute set
```

<a id="sym-1435193"></a>

## UE::Geometry::FDynamicMeshBulkEdit::FDynamicMeshBulkEdit

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 18 · prototype

```
UE::Geometry::FDynamicMeshBulkEdit::FDynamicMeshBulkEdit(FDynamicMesh3 & EditMesh,bool bInBuildEdgeLists=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433046)

<a id="sym-1435194"></a>

## UE::Geometry::FDynamicMeshBulkEdit::~FDynamicMeshBulkEdit

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 19 · prototype

```
UE::Geometry::FDynamicMeshBulkEdit::~FDynamicMeshBulkEdit()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433047)

<a id="sym-1435195"></a>

## UE::Geometry::FDynamicMeshBulkEdit::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 31 · prototype

```
void UE::Geometry::FDynamicMeshBulkEdit::Initialize(int VertexCount,int TriangleCount,int EdgeCount)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433048)

Комментарий исходника

```
Set the vertex, triangle and edge count.

If EdgeCount is set > 0, SetTriEdgeIndices and SetEdge should be called for all triangles and edges respectively.

If EdgeCount is set to 0, these methods do not need to be called, the edge topology will be built in Finalize.

Providing edges explicitly, if available, is of course the faster option.

SetVertex, SetTriVertexIndices should be called exactly once per vertex/triangle.
```

<a id="sym-1435196"></a>

## UE::Geometry::FDynamicMeshBulkEdit::SetTriVertexIndices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 35 · function

```
void UE::Geometry::FDynamicMeshBulkEdit::SetTriVertexIndices(const int TriangleID,const FIndex3i & VertexIndices)
```

AST · строки 35–41

```
37 Записывает в Mesh.Triangles[TriangleID] значение VertexIndices
38 Вызывает Mesh.VertexRefCounts.Increment(VertexIndices.A)
39 Вызывает Mesh.VertexRefCounts.Increment(VertexIndices.B)
40 Вызывает Mesh.VertexRefCounts.Increment(VertexIndices.C)
```

<a id="sym-1435197"></a>

## UE::Geometry::FDynamicMeshBulkEdit::SetTriEdgeIndices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 44 · function

```
void UE::Geometry::FDynamicMeshBulkEdit::SetTriEdgeIndices(const int TriangleID,const FIndex3i & EdgeIndices)
```

AST · строки 44–47

```
46 Записывает в Mesh.TriangleEdges[TriangleID] значение EdgeIndices
```

<a id="sym-1435198"></a>

## UE::Geometry::FDynamicMeshBulkEdit::SetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 50 · function

```
void UE::Geometry::FDynamicMeshBulkEdit::SetVertex(const int VertexID,const FVector3d & Position)
```

AST · строки 50–53

```
52 Записывает в Mesh.Vertices[VertexID] значение Position
```

<a id="sym-1435199"></a>

## UE::Geometry::FDynamicMeshBulkEdit::SetEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 56 · function

```
void UE::Geometry::FDynamicMeshBulkEdit::SetEdge(const int EdgeID,const FDynamicMesh3::FEdge & Edge)
```

AST · строки 56–59

```
58 Записывает в Mesh.Edges[EdgeID] значение Edge
```

<a id="sym-1435200"></a>

## UE::Geometry::FDynamicMeshBulkEdit::Finalize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 64 · prototype

```
void UE::Geometry::FDynamicMeshBulkEdit::Finalize()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433049)

Комментарий исходника

```
Explicit finalization (also called in dtor), after which the DynamicMesh is usable.
At the minimum the vertices and vertex indices need to be provided (the topology will be built),
or, more efficiencly, the edges are provided directly.
```

<a id="sym-1435201"></a>

## UE::Geometry::FDynamicMeshBulkEdit::BuildTopology

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 68 · prototype

```
void UE::Geometry::FDynamicMeshBulkEdit::BuildTopology()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433050)

<a id="sym-1435202"></a>

## UE::Geometry::FDynamicMeshBulkEdit::BuildEdgeLists

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 70 · prototype

```
void UE::Geometry::FDynamicMeshBulkEdit::BuildEdgeLists()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433052)

<a id="sym-1435203"></a>

## UE::Geometry::BulkConvertToDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 79 · function

```
void UE::Geometry::BulkConvertToDynamicMesh3(FDynamicMesh3 & TargetMesh,int VertexCount,int TriangleCount,const VertexAccessFuncType & VertexAccessFunc,const TriangleVertexIndicesAccessFuncType & TriangleVertexIndicesAccessFunc)
```

AST · строки 79–99

```
86 Объявляет — FDynamicMeshBulkEdit DynamicMeshBulkEdit(TargetMesh);
87 Вызывает DynamicMeshBulkEdit.Initialize(VertexCount, TriangleCount, 0)
90 Цикл — for (int VID=0; VID < VertexCount; ++VID)
92   Вызывает DynamicMeshBulkEdit.SetVertex(VertexAccessFuncType(VID))
95 Цикл — for (int TID=0; TID < TriangleCount; ++TID)
97   Вызывает DynamicMeshBulkEdit.SetTriVertexIndices(TriangleVertexIndicesAccessFunc(TID))
```

<a id="sym-1435204"></a>

## UE::Geometry::BulkConvertToDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshBulkEdit.h, строка 105 · function

```
void UE::Geometry::BulkConvertToDynamicMesh3(FDynamicMesh3 & TargetMesh,int VertexCount,int TriangleCount,int EdgeCount,const VertexAccessFuncType & VertexAccessFunc,const TriangleVertexIndicesAccessFuncType & TriangleVertexIndicesAccessFunc,const TriangleEdgeIndicesAccessFuncType & TriangleEdgeIndicesAccessFunc,const EdgeAccessFuncType & EdgeAccessFunc)
```

AST · строки 105–134

```
115 Объявляет — FDynamicMeshBulkEdit DynamicMeshBulkEdit(TargetMesh);
116 Вызывает DynamicMeshBulkEdit.Initialize(VertexCount, TriangleCount, EdgeCount)
119 Цикл — for (int VID=0; VID < VertexCount; ++VID)
121   Вызывает DynamicMeshBulkEdit.SetVertex(VertexAccessFunc(VID))
124 Цикл — for (int TID=0; TID < TriangleCount; ++TID)
126   Вызывает DynamicMeshBulkEdit.SetTriVertexIndices(TriangleVertexIndicesAccessFunc(TID))
127   Вызывает DynamicMeshBulkEdit.SetTriEdgeIndices(TriangleEdgeIndicesAccessFunc(TID))
130 Цикл — for (int EID=0; EID < EdgeCount; ++EID)
132   Вызывает DynamicMeshBulkEdit.SetEdge(EID, EdgeAccessFunc(EID))
```

<a id="sym-1435205"></a>

## UE::Geometry::TDynamicMeshAttributeChange::SaveInitialElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 59 · prototype

```
void UE::Geometry::TDynamicMeshAttributeChange::SaveInitialElement(const TDynamicMeshOverlay<RealType,ElementSize> * Overlay,int ElementID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433053)

<a id="sym-1435206"></a>

## UE::Geometry::TDynamicMeshAttributeChange::SaveInitialTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 60 · prototype

```
void UE::Geometry::TDynamicMeshAttributeChange::SaveInitialTriangle(const TDynamicMeshOverlay<RealType,ElementSize> * Overlay,int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433054)

<a id="sym-1435207"></a>

## UE::Geometry::TDynamicMeshAttributeChange::StoreFinalElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 62 · prototype

```
void UE::Geometry::TDynamicMeshAttributeChange::StoreFinalElement(const TDynamicMeshOverlay<RealType,ElementSize> * Overlay,int ElementID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433055)

<a id="sym-1435208"></a>

## UE::Geometry::TDynamicMeshAttributeChange::StoreFinalTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 63 · prototype

```
void UE::Geometry::TDynamicMeshAttributeChange::StoreFinalTriangle(const TDynamicMeshOverlay<RealType,ElementSize> * Overlay,int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433056)

<a id="sym-1435209"></a>

## UE::Geometry::TDynamicMeshAttributeChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 65 · prototype

```
bool UE::Geometry::TDynamicMeshAttributeChange::Apply(TDynamicMeshOverlay<RealType,ElementSize> * Overlay,bool bRevert) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433057)

<a id="sym-1435210"></a>

## UE::Geometry::TDynamicMeshAttributeChange::ApplyReplaceChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 89 · prototype

```
void UE::Geometry::TDynamicMeshAttributeChange::ApplyReplaceChange(TDynamicMeshOverlay<RealType,ElementSize> * Overlay,const TArray<FChangeTriangle> & RemoveTris,const TArray<FChangeElement> & InsertElements,const TArray<RealType> & InsertElementData,const TArray<FChangeTriangle> & InsertTris) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433058)

<a id="sym-1435211"></a>

## UE::Geometry::FDynamicMeshAttributeChangeSet::UE_NONCOPYABLE

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 114 · prototype

```
UE::Geometry::FDynamicMeshAttributeChangeSet::UE_NONCOPYABLE(FDynamicMeshAttributeChangeSet)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1435212"></a>

## UE::Geometry::FDynamicMeshAttributeChangeSet::FDynamicMeshAttributeChangeSet

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 115 · prototype

```
UE::Geometry::FDynamicMeshAttributeChangeSet::FDynamicMeshAttributeChangeSet()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435213"></a>

## UE::Geometry::FDynamicMeshAttributeChangeSet::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 127 · prototype

```
bool UE::Geometry::FDynamicMeshAttributeChangeSet::Apply(FDynamicMeshAttributeSet * Attributes,bool bRevert) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433075)

Комментарий исходника

```
call ::Apply() on all the UV and Normal changes
```

<a id="sym-1435214"></a>

## UE::Geometry::FDynamicMeshChange::~FDynamicMeshChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 142 · prototype

```
UE::Geometry::FDynamicMeshChange::~FDynamicMeshChange()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433059)

<a id="sym-1435215"></a>

## UE::Geometry::FDynamicMeshChange::SaveInitialVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 145 · prototype

```
void UE::Geometry::FDynamicMeshChange::SaveInitialVertex(const FDynamicMesh3 * Mesh,int VertexID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433060)

Комментарий исходника

```
Store the initial state of a vertex
```

<a id="sym-1435216"></a>

## UE::Geometry::FDynamicMeshChange::SaveInitialTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 147 · prototype

```
void UE::Geometry::FDynamicMeshChange::SaveInitialTriangle(const FDynamicMesh3 * Mesh,int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433061)

Комментарий исходника

```
Store the initial state of a triangle
```

<a id="sym-1435217"></a>

## UE::Geometry::FDynamicMeshChange::StoreFinalVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 150 · prototype

```
void UE::Geometry::FDynamicMeshChange::StoreFinalVertex(const FDynamicMesh3 * Mesh,int VertexID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433062)

Комментарий исходника

```
Store the final state of a vertex
```

<a id="sym-1435218"></a>

## UE::Geometry::FDynamicMeshChange::StoreFinalTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 152 · prototype

```
void UE::Geometry::FDynamicMeshChange::StoreFinalTriangle(const FDynamicMesh3 * Mesh,int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433063)

Комментарий исходника

```
Store the final state of a triangle
```

<a id="sym-1435219"></a>

## UE::Geometry::FDynamicMeshChange::AttachAttributeChanges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 155 · function

```
void UE::Geometry::FDynamicMeshChange::AttachAttributeChanges(TUniquePtr<FDynamicMeshAttributeChangeSet> AttribChanges)
```

AST · строки 155–158

```
157 Записывает в this->AttributeChanges значение MoveTemp(AttribChanges)
```

<a id="sym-1435220"></a>

## UE::Geometry::FDynamicMeshChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 161 · prototype

```
bool UE::Geometry::FDynamicMeshChange::Apply(FDynamicMesh3 * Mesh,bool bRevert) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433064)

Комментарий исходника

```
Apply or Revert this change using the given Mesh
```

<a id="sym-1435221"></a>

## UE::Geometry::FDynamicMeshChange::VerifySaveState

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 164 · prototype

```
void UE::Geometry::FDynamicMeshChange::VerifySaveState() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433067)

Комментарий исходника

```
Do (limited) sanity checks on this MeshChange to ensure it is well-formed
```

<a id="sym-1435222"></a>

## UE::Geometry::FDynamicMeshChange::HasSavedVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 167 · prototype

```
bool UE::Geometry::FDynamicMeshChange::HasSavedVertex(int VertexID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433066)

Комментарий исходника

```
@return true if this vertex was saved. Uses linear search.
```

<a id="sym-1435223"></a>

## UE::Geometry::FDynamicMeshChange::GetSavedTriangleList

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 170 · prototype

```
void UE::Geometry::FDynamicMeshChange::GetSavedTriangleList(TArray<int> & TrianglesOut,bool bInitial) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433083)

Комментарий исходника

```
store IDs of saved triangles in TrianglesOut. if bInitial=true, old triangles are stored, otherwise new triangles
```

<a id="sym-1435224"></a>

## UE::Geometry::FDynamicMeshChange::GetAffectedVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 173 · prototype

```
void UE::Geometry::FDynamicMeshChange::GetAffectedVertices(TArray<int> & VerticesOut,bool bRevert) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433084)

Комментарий исходника

```
store IDs of affected vertices in VerticesOut -- both vertices on saved triangles, and directly saved vertices. if bRevert=true, returns old vertex IDs, otherwise new IDs are returned.
```

<a id="sym-1435225"></a>

## UE::Geometry::FDynamicMeshChange::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 176 · prototype

```
void UE::Geometry::FDynamicMeshChange::CheckValidity(EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433085)

Комментарий исходника

```
run self-validity checks on internal data structures to test if change is well-formed
```

<a id="sym-1435226"></a>

## UE::Geometry::FDynamicMeshChange::ApplyReplaceChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 202 · prototype

```
void UE::Geometry::FDynamicMeshChange::ApplyReplaceChange(FDynamicMesh3 * Mesh,const TArray<FChangeTriangle> & RemoveTris,const TArray<FChangeVertex> & InsertVerts,const TArray<FChangeTriangle> & InsertTris) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433065)

<a id="sym-1435227"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::FDynamicMeshAttributeSetChangeTracker

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 223 · prototype

```
UE::Geometry::FDynamicMeshAttributeSetChangeTracker::FDynamicMeshAttributeSetChangeTracker(const FDynamicMeshAttributeSet * Attribs)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433068)

<a id="sym-1435228"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::BeginChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 226 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSetChangeTracker::BeginChange()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433069)

Комментарий исходника

```
Start tracking a change
```

<a id="sym-1435229"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::EndChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 228 · prototype

```
TUniquePtr<FDynamicMeshAttributeChangeSet> UE::Geometry::FDynamicMeshAttributeSetChangeTracker::EndChange()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433070)

Комментарий исходника

```
End the change transaction and get the resulting change object
```

<a id="sym-1435230"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::SaveInitialTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 231 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSetChangeTracker::SaveInitialTriangle(int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433071)

Комментарий исходника

```
Store the initial state of a triangle
```

<a id="sym-1435231"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::StoreAllFinalTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 234 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSetChangeTracker::StoreAllFinalTriangles(const TArray<int> & TriangleIDs)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433073)

Комментарий исходника

```
store the final state of a set of triangles
```

<a id="sym-1435232"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::SaveInitialVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 237 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSetChangeTracker::SaveInitialVertex(int VertexID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433072)

Комментарий исходника

```
Store the initial state of a vertex
```

<a id="sym-1435233"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 241 · function

```
void UE::Geometry::FDynamicMeshAttributeSetChangeTracker::StoreAllFinalVertices(const TArray<int> & VertexIDs)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает ensure(false)
```

<a id="sym-1435234"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 245 · prototype

```
void UE::Geometry::FDynamicMeshAttributeSetChangeTracker::StoreAllFinalVertices(const TSet<int> & VertexIDs)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433074)

<a id="sym-1435235"></a>

## UE::Geometry::FDynamicMeshAttributeSetChangeTracker::SaveElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 264 · function

```
void UE::Geometry::FDynamicMeshAttributeSetChangeTracker::SaveElement(int ElementID,FElementState & State,const AttribOverlayType * Overlay,AttribChangeType & ChangeIn)
```

AST · строки 264–271

```
266 Если (ElementID < State.MaxElementID && State.ChangedElements[ElementID] == false && State.StartElements[ElementID] == true)
268   Вызывает ChangeIn.SaveInitialElement(Overlay, ElementID)
269   Записывает в State.ChangedElements[ElementID] значение true
```

<a id="sym-1435236"></a>

## UE::Geometry::FDynamicMeshChangeTracker::FDynamicMeshChangeTracker

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 298 · prototype

```
UE::Geometry::FDynamicMeshChangeTracker::FDynamicMeshChangeTracker(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433076)

<a id="sym-1435237"></a>

## UE::Geometry::FDynamicMeshChangeTracker::~FDynamicMeshChangeTracker

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 299 · prototype

```
UE::Geometry::FDynamicMeshChangeTracker::~FDynamicMeshChangeTracker()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433077)

<a id="sym-1435238"></a>

## UE::Geometry::FDynamicMeshChangeTracker::BeginChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 302 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::BeginChange()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433078)

Комментарий исходника

```
Initialize the change-tracking process
```

<a id="sym-1435239"></a>

## UE::Geometry::FDynamicMeshChangeTracker::EndChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 304 · prototype

```
TUniquePtr<FDynamicMeshChange> UE::Geometry::FDynamicMeshChangeTracker::EndChange()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433081)

Комментарий исходника

```
Construct a change object that represents the delta between the Begin and End states
```

<a id="sym-1435240"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 307 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveTriangle(int32 TriangleID,bool bSaveVertices)
```

Комментарий исходника

```
Save necessary information about a triangle before it is modified
```

<a id="sym-1435241"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 310 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveEdge(int32 EdgeID,bool bVertices)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435249)

Комментарий исходника

```
Save necessary information about an edge before it is modified
```

<a id="sym-1435242"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 314 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveTriangles(EnumerableType TriangleIDs,bool bSaveVertices)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435251)

Комментарий исходника

```
Save necessary information about a set of triangles before they are modified
```

<a id="sym-1435243"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveTrianglesAndNeighbourTris

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 318 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveTrianglesAndNeighbourTris(EnumerableType TriangleIDs,bool bSaveVertices)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435252)

Комментарий исходника

```
Save necessary information about a set of triangles before they are modified, and also include any direct triangle neighbours
```

<a id="sym-1435244"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 321 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles(int32 VertexID,bool bSaveVertices)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435253)

Комментарий исходника

```
Save necessary information about a set of triangles in one-ring of a vertex
```

<a id="sym-1435245"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 325 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles(EnumerableType VertexIDs,bool bSaveVertices)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435255)

Комментарий исходника

```
Save necessary information about a set of triangles in one-rings of a set of vertices
```

<a id="sym-1435246"></a>

## UE::Geometry::FDynamicMeshChangeTracker::VerifySaveState

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 328 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::VerifySaveState()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433082)

Комментарий исходника

```
Do (limited) sanity checking to make sure that the change is well-formed
```

<a id="sym-1435247"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 339 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveVertex(int32 VertexID)
```

Комментарий исходника

```
Save necessary information about a vertex before it is modified
```

<a id="sym-1435248"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 343 · prototype

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveVertices(EnumerableType VertexIDs)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435250)

Комментарий исходника

```
Save necessary information about a set of vertices before they are modified
```

<a id="sym-1435249"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 366 · function

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveEdge(int32 EdgeID,bool bVertices)
```

AST · строки 366–374

```
368 Объявляет — const FDynamicMesh3::FEdge Edge = Mesh->GetEdge(EdgeID);
369 Вызывает SaveTriangle(Edge.Tri[0], bVertices)
370 Если (Edge.Tri[1] != FDynamicMesh3::InvalidID)
372   Вызывает SaveTriangle(Edge.Tri[1], bVertices)
```

<a id="sym-1435250"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 377 · function

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveVertices(EnumerableType VertexIDs)
```

AST · строки 377–383

```
379 Перебор — for (int32 VertexID : VertexIDs)
381   Вызывает SaveVertex(VertexID)
```

<a id="sym-1435251"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 386 · function

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveTriangles(EnumerableType TriangleIDs,bool bSaveVertices)
```

AST · строки 386–392

```
388 Перебор — for (int32 TriangleID : TriangleIDs)
390   Вызывает SaveTriangle(TriangleID, bSaveVertices)
```

<a id="sym-1435252"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveTrianglesAndNeighbourTris

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 396 · function

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveTrianglesAndNeighbourTris(EnumerableType TriangleIDs,bool bSaveVertices)
```

AST · строки 396–411

```
398 Перебор — for (int32 TriangleID : TriangleIDs)
400   Вызывает SaveTriangle(TriangleID, bSaveVertices)
402   Объявляет — FIndex3i TriNbrs = Mesh->GetTriNeighbourTris(TriangleID);
403   Цикл — for (int32 j = 0; j < 3; ++j)
405     Если (TriNbrs[j] != FDynamicMesh3::InvalidID)
407       Вызывает SaveTriangle(TriNbrs[j], bSaveVertices)
```

<a id="sym-1435253"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 414 · function

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles(int32 VertexID,bool bSaveVertices)
```

AST · строки 414–420

```
416 Вызывает Mesh->EnumerateVertexTriangles(VertexID, [this, bSaveVertices](int32 TriangleID) { SaveTriangle(TriangleID, bSaveVertices); })
```

<a id="sym-1435254"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles::__anon428484250102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 417 · function

```
UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles::__anon428484250102(int32 TriangleID)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [this, bSaveVertices]
418 Вызывает SaveTriangle(TriangleID, bSaveVertices)
```

<a id="sym-1435255"></a>

## UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshChangeTracker.h, строка 423 · function

```
void UE::Geometry::FDynamicMeshChangeTracker::SaveVertexOneRingTriangles(EnumerableType VertexIDs,bool bSaveVertices)
```

AST · строки 423–429

```
425 Перебор — for (int32 VertexID : VertexIDs)
427   Вызывает SaveVertexOneRingTriangles(VertexID, bSaveVertices)
```

<a id="sym-1435256"></a>

## UE::Geometry::FDynamicMeshOctree3::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 44 · function

```
void UE::Geometry::FDynamicMeshOctree3::Initialize(const FDynamicMesh3 * MeshIn)
```

AST · строки 44–52

```
46 Записывает в this->Mesh значение MeshIn
48 Перебор — for (int tid : Mesh->TriangleIndicesItr())
50   Вызывает InsertTriangle(tid)
```

<a id="sym-1435257"></a>

## UE::Geometry::FDynamicMeshOctree3::ResetModifiedBounds

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 57 · function

```
void UE::Geometry::FDynamicMeshOctree3::ResetModifiedBounds()
```

AST · строки 57–60

```
59 Записывает в ModifiedBounds значение FAxisAlignedBox3d::Empty()
```

<a id="sym-1435258"></a>

## UE::Geometry::FDynamicMeshOctree3::InsertTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 65 · function

```
void UE::Geometry::FDynamicMeshOctree3::InsertTriangle(int32 TriangleID)
```

AST · строки 65–73

```
67 Если (Mesh->IsTriangle(TriangleID))
69   Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(TriangleID);
70   Вызывает ModifiedBounds.Contain(Bounds)
71   Вызывает InsertObject(TriangleID, Bounds)
```

<a id="sym-1435259"></a>

## UE::Geometry::FDynamicMeshOctree3::InsertTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 78 · function

```
void UE::Geometry::FDynamicMeshOctree3::InsertTriangles(const TArray<int> & Triangles)
```

AST · строки 78–90

```
80 Объявляет — int N = Triangles.Num();
81 Цикл — for (int i = 0; i < N; ++i)
83   Если (Mesh->IsTriangle(Triangles[i]))
85     Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(Triangles[i]);
86     Вызывает ModifiedBounds.Contain(Bounds)
87     Вызывает InsertObject(Triangles[i], Bounds)
```

<a id="sym-1435260"></a>

## UE::Geometry::FDynamicMeshOctree3::InsertTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 95 · function

```
void UE::Geometry::FDynamicMeshOctree3::InsertTriangles(const TSet<int> & Triangles)
```

AST · строки 95–106

```
97 Перебор — for (int TriangleID : Triangles)
99   Если (Mesh->IsTriangle(TriangleID))
101     Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(TriangleID);
102     Вызывает ModifiedBounds.Contain(Bounds)
103     Вызывает InsertObject(TriangleID, Bounds)
```

<a id="sym-1435261"></a>

## UE::Geometry::FDynamicMeshOctree3::RemoveTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 112 · function

```
bool UE::Geometry::FDynamicMeshOctree3::RemoveTriangle(int32 TriangleID)
```

AST · строки 112–120

```
114 Если (Mesh->IsTriangle(TriangleID))
116   Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(TriangleID);
117   Вызывает ModifiedBounds.Contain(Bounds)
119 Возвращает RemoveObject(TriangleID)
```

<a id="sym-1435262"></a>

## UE::Geometry::FDynamicMeshOctree3::RemoveTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 127 · function

```
void UE::Geometry::FDynamicMeshOctree3::RemoveTriangles(const EnumerableType & Triangles,bool bMarkModifiedBounds=true)
```

AST · строки 127–137

```
129 Перебор — for (int TriangleID : Triangles)
131   Если (RemoveObject(TriangleID) && bMarkModifiedBounds && Mesh->IsTriangle(TriangleID))
133     Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(TriangleID);
134     Вызывает ModifiedBounds.Contain(Bounds)
```

<a id="sym-1435263"></a>

## UE::Geometry::FDynamicMeshOctree3::ReinsertTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 144 · function

```
void UE::Geometry::FDynamicMeshOctree3::ReinsertTriangles(const EnumerableType & Triangles)
```

AST · строки 144–159

```
146 Перебор — for (int TriangleID : Triangles)
148   Если (Mesh->IsTriangle(TriangleID))
150     Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(TriangleID);
151     Вызывает ModifiedBounds.Contain(Bounds)
152     Вызывает ReinsertObject(TriangleID, Bounds)
154   Иначе
156     Вызывает RemoveObject(TriangleID)
```

<a id="sym-1435264"></a>

## UE::Geometry::FDynamicMeshOctree3::ReinsertTrianglesParallel

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 166 · function

```
void UE::Geometry::FDynamicMeshOctree3::ReinsertTrianglesParallel(const TArray<int32> & Triangles,TArray<uint32> & TempBuffer,TArray<bool> & TempFlagBuffer)
```

AST · строки 166–188

```
168 Объявляет — int32 NumTriangles = Triangles.Num();
169 Вызывает TempBuffer.SetNum(NumTriangles, EAllowShrinking::No)
170 Вызывает TempFlagBuffer.SetNum(NumTriangles, EAllowShrinking::No)
174 Вызывает ParallelFor(NumTriangles, [&](int k) { FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(Triangles[k]); TempFlagBuffer[k] = CheckIfObjectNeedsReinsert(Triangles[k], Bounds, TempBuffer[k]); })
181 Цикл — for (int32 k = 0; k < NumTriangles; ++k)
183   Если (TempFlagBuffer[k])
185     Вызывает ReinsertObject(Triangles[k], Mesh->GetTriBounds(Triangles[k]), TempBuffer[k])
```

<a id="sym-1435265"></a>

## UE::Geometry::FDynamicMeshOctree3::ReinsertTrianglesParallel::__anon27dbbd480102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 175 · function

```
UE::Geometry::FDynamicMeshOctree3::ReinsertTrianglesParallel::__anon27dbbd480102(int k)
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [&]
176 Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(Triangles[k]);
177 Записывает в TempFlagBuffer[k] значение CheckIfObjectNeedsReinsert(Triangles[k], Bounds, TempBuffer[k])
```

<a id="sym-1435266"></a>

## UE::Geometry::FDynamicMeshOctree3::NotifyPendingModification

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 195 · function

```
void UE::Geometry::FDynamicMeshOctree3::NotifyPendingModification(int TriangleID)
```

AST · строки 195–202

```
197 Если (Mesh->IsTriangle(TriangleID))
199   Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(TriangleID);
200   Вызывает ModifiedBounds.Contain(Bounds)
```

<a id="sym-1435267"></a>

## UE::Geometry::FDynamicMeshOctree3::NotifyPendingModification

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 208 · function

```
void UE::Geometry::FDynamicMeshOctree3::NotifyPendingModification(const EnumerableType & Triangles)
```

AST · строки 208–218

```
210 Перебор — for (int TriangleID : Triangles)
212   Если (Mesh->IsTriangle(TriangleID))
214     Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetTriBounds(TriangleID);
215     Вызывает ModifiedBounds.Contain(Bounds)
```

<a id="sym-1435268"></a>

## UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 224 · function

```
int32 UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject(const FRay3d & Ray,double MaxDistance=TNumericLimits<double>::Max ()) const
```

AST · строки 224–235

```
227 Возвращает FSparseDynamicOctree3::FindNearestHitObject(Ray, [&](int tid) {return Mesh->GetTriBounds(tid); }, [&](int tid, const FRay3d& Ray) { FIntrRay3Triangle3d Intr = TMeshQueries<FDynamicMesh3>::TriangleIntersection(*Mesh, tid, Ray); return (Intr.IntersectionType == EIntersectionType::Point) ? Intr.RayParameter : TNumericLimits<double>::Max(); }, MaxDistance)
```

<a id="sym-1435269"></a>

## UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480202

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 228 · function

```
UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480202(int tid)
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [&]
228 Возвращает Mesh->GetTriBounds(tid)
```

<a id="sym-1435270"></a>

## UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480302

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 229 · function

```
UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480302(int tid, const FRay3d& Ray)
```

Лямбда AST · строки 229–234

```
229 Захват лямбды — [&]
230 Объявляет — FIntrRay3Triangle3d Intr = TMeshQueries<FDynamicMesh3>::TriangleIntersection(*Mesh, tid, Ray);
231 Возвращает (Intr.IntersectionType == EIntersectionType::Point) ? Intr.RayParameter : TNumericLimits<double>::Max()
```

<a id="sym-1435271"></a>

## UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 242 · function

```
int32 UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject(const FRay3d & Ray,TFunctionRef<bool (int)> IncludeTriangleIDFunc,double MaxDistance=TNumericLimits<double>::Max ()) const
```

AST · строки 242–258

```
246 Возвращает FSparseDynamicOctree3::FindNearestHitObject(Ray, [&](int tid) {return Mesh->GetTriBounds(tid); }, [&](int tid, const FRay3d& Ray) { if (IncludeTriangleIDFunc(tid) == false) { return TNumericLimits<double>::Max(); } FIntrRay3Triangle3d Intr = TMeshQueries<FDynamicMesh3>::TriangleIntersection(*Mesh, tid, Ray); return (Intr.IntersectionType == EIntersectionType::Point) ? Intr.RayParameter : TNumericLimits<double>::Max(); }, MaxDistance)
```

<a id="sym-1435272"></a>

## UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480402

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 247 · function

```
UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480402(int tid)
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — [&]
247 Возвращает Mesh->GetTriBounds(tid)
```

<a id="sym-1435273"></a>

## UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480502

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 248 · function

```
UE::Geometry::FDynamicMeshOctree3::FindNearestHitObject::__anon27dbbd480502(int tid, const FRay3d& Ray)
```

Лямбда AST · строки 248–256

```
248 Захват лямбды — [&]
249 Если (IncludeTriangleIDFunc(tid) == false)
251   Возвращает TNumericLimits<double>::Max()
253 Объявляет — FIntrRay3Triangle3d Intr = TMeshQueries<FDynamicMesh3>::TriangleIntersection(*Mesh, tid, Ray);
254 Возвращает (Intr.IntersectionType == EIntersectionType::Point) ? Intr.RayParameter : TNumericLimits<double>::Max()
```

<a id="sym-1435274"></a>

## UE::Geometry::FDynamicMeshOctree3::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 264 · function

```
void UE::Geometry::FDynamicMeshOctree3::CheckValidity(EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check,bool bVerbose=false,bool bFailOnMissingObjects=false) const
```

AST · строки 264–273

```
269 Вызывает FSparseDynamicOctree3::CheckValidity( [&](int tid) {return Mesh->IsTriangle(tid); }, [&](int tid) {return Mesh->GetTriBounds(tid); }, FailMode, bVerbose, bFailOnMissingObjects)
```

<a id="sym-1435275"></a>

## UE::Geometry::FDynamicMeshOctree3::CheckValidity::__anon27dbbd480602

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 270 · function

```
UE::Geometry::FDynamicMeshOctree3::CheckValidity::__anon27dbbd480602(int tid)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [&]
270 Возвращает Mesh->IsTriangle(tid)
```

<a id="sym-1435276"></a>

## UE::Geometry::FDynamicMeshOctree3::CheckValidity::__anon27dbbd480702

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 271 · function

```
UE::Geometry::FDynamicMeshOctree3::CheckValidity::__anon27dbbd480702(int tid)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [&]
271 Возвращает Mesh->GetTriBounds(tid)
```

<a id="sym-1435277"></a>

## UE::Geometry::FDynamicMeshOctree3::BuildLevelCutSet

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 309 · function

```
FTreeCutSet UE::Geometry::FDynamicMeshOctree3::BuildLevelCutSet(uint32 CutLevel=5) const
```

AST · строки 309–327

```
311 Объявляет — FTreeCutSet CutSet;
312 Записывает в CutSet.FixedCutLevel значение CutLevel
314 Перебор — for (const FSparseOctreeCell& Cell : Cells)
316   Если (Cell.Level == CutSet.FixedCutLevel)
318     Объявляет — FCellReference CellRef;
319     Записывает в CellRef.CellID значение Cell.CellID
320     Вызывает CutSet.CutCells.Add(CellRef)
322     Вызывает CutSet.CutCellIDs.Add(Cell.CellID)
326 Возвращает CutSet
```

<a id="sym-1435278"></a>

## UE::Geometry::FDynamicMeshOctree3::UpdateLevelCutSet

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 336 · function

```
void UE::Geometry::FDynamicMeshOctree3::UpdateLevelCutSet(FTreeCutSet & CutSet,TArray<FCellReference> & NewCutCellsOut) const
```

AST · строки 336–352

```
338 Перебор — for (const FSparseOctreeCell& Cell : Cells)
340   Если (Cell.Level == CutSet.FixedCutLevel)
342     Если (CutSet.CutCellIDs.Contains(Cell.CellID) == false)
344       Объявляет — FCellReference CellRef;
345       Записывает в CellRef.CellID значение Cell.CellID
346       Вызывает CutSet.CutCells.Add(CellRef)
347       Вызывает CutSet.CutCellIDs.Add(Cell.CellID)
348       Вызывает NewCutCellsOut.Add(CellRef)
```

<a id="sym-1435279"></a>

## UE::Geometry::FDynamicMeshOctree3::TestCellIntersection

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 357 · function

```
bool UE::Geometry::FDynamicMeshOctree3::TestCellIntersection(const FCellReference & CellRef,const FAxisAlignedBox3d & Bounds) const
```

AST · строки 357–362

```
359 Вызывает check(CellRefCounts.IsValid(CellRef.CellID))
360 Объявляет — const FSparseOctreeCell& Cell = Cells[CellRef.CellID];
361 Возвращает GetCellBox(Cell, MaxExpandFactor).Intersects(Bounds)
```

<a id="sym-1435280"></a>

## UE::Geometry::FDynamicMeshOctree3::CollectTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 367 · function

```
void UE::Geometry::FDynamicMeshOctree3::CollectTriangles(const FCellReference & CellRef,TFunctionRef<void (int)> TriangleFunc) const
```

AST · строки 367–394

```
371 Вызывает check(CellRefCounts.IsValid(CellRef.CellID))
373 Объявляет — TArray<const FSparseOctreeCell*> Queue;
374 Вызывает Queue.Add(&Cells[CellRef.CellID])
375 Цикл с условием — while (Queue.Num() > 0)
377   Объявляет — const FSparseOctreeCell* CurCell = Queue.Pop(EAllowShrinking::No);
380   Перебор — for (int ObjectID : CellObjectLists.Values(CurCell->CellID))
382     Вызывает TriangleFunc(ObjectID)
385   Цикл — for (int k = 0; k < 8; ++k)
387     Если (CurCell->HasChild(k))
389       Объявляет — const FSparseOctreeCell* ChildCell = &Cells[CurCell->GetChildCellID(k)];
390       Вызывает Queue.Add(ChildCell)
```

<a id="sym-1435281"></a>

## UE::Geometry::FDynamicMeshOctree3::CollectRootTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 401 · function

```
void UE::Geometry::FDynamicMeshOctree3::CollectRootTriangles(const FTreeCutSet & CutSet,TFunctionRef<void (int)> TriangleFunc) const
```

AST · строки 401–436

```
404 Объявляет — TArray<const FSparseOctreeCell*> Queue;
407 Вызывает RootCells.AllocatedIteration([&](const uint32* RootCellID) { const FSparseOctreeCell* RootCell = &Cells[*RootCellID]; Queue.Add(&Cells[*RootCellID]); })
413 Цикл с условием — while (Queue.Num() > 0)
415   Объявляет — const FSparseOctreeCell* CurCell = Queue.Pop(EAllowShrinking::No);
416   Если (CutSet.CutCellIDs.Contains(CurCell->CellID))
418     Переходит к следующей итерации — continue;
422   Перебор — for (int TriangleID : CellObjectLists.Values(CurCell->CellID))
424     Вызывает TriangleFunc(TriangleID)
427   Цикл — for (int k = 0; k < 8; ++k)
429     Если (CurCell->HasChild(k))
431       Объявляет — const FSparseOctreeCell* ChildCell = &Cells[CurCell->GetChildCellID(k)];
432       Вызывает Queue.Add(ChildCell)
```

<a id="sym-1435282"></a>

## UE::Geometry::FDynamicMeshOctree3::CollectRootTriangles::__anon27dbbd480802

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 408 · function

```
UE::Geometry::FDynamicMeshOctree3::CollectRootTriangles::__anon27dbbd480802(const uint32* RootCellID)
```

Лямбда AST · строки 408–411

```
407 Захват лямбды — [&]
409 Объявляет — const FSparseOctreeCell* RootCell = &Cells[*RootCellID];
410 Вызывает Queue.Add(&Cells[*RootCellID])
```

<a id="sym-1435283"></a>

## UE::Geometry::FDynamicMeshOctree3::CollectSpillTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOctree3.h, строка 441 · function

```
void UE::Geometry::FDynamicMeshOctree3::CollectSpillTriangles(TFunctionRef<void (int)> TriangleFunc) const
```

AST · строки 441–448

```
444 Перебор — for (int tid : SpillObjectSet)
446   Вызывает TriangleFunc(tid)
```

<a id="sym-1435284"></a>

## UE::Geometry::TDynamicMeshOverlay::TDynamicMeshOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 89 · function

```
UE::Geometry::TDynamicMeshOverlay::TDynamicMeshOverlay()
```

Выполняет присваивание ParentMesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в ParentMesh значение nullptr
```

<a id="sym-1435285"></a>

## UE::Geometry::TDynamicMeshOverlay::TDynamicMeshOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 95 · function

```
UE::Geometry::TDynamicMeshOverlay::TDynamicMeshOverlay(FDynamicMesh3 * ParentMeshIn)
```

Выполняет присваивание ParentMesh из ParentMeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в ParentMesh значение ParentMeshIn
```

<a id="sym-1435286"></a>

## UE::Geometry::TDynamicMeshOverlay::Reparent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 101 · function

```
void UE::Geometry::TDynamicMeshOverlay::Reparent(FDynamicMesh3 * ParentMeshIn)
```

Выполняет присваивание ParentMesh из ParentMeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в ParentMesh значение ParentMeshIn
```

<a id="sym-1435287"></a>

## UE::Geometry::TDynamicMeshOverlay::GetParentMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 107 · function

```
const FDynamicMesh3 * UE::Geometry::TDynamicMeshOverlay::GetParentMesh() const
```

AST · строки 107–107

```
107 Возвращает ParentMesh
```

<a id="sym-1435288"></a>

## UE::Geometry::TDynamicMeshOverlay::GetParentMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 109 · function

```
FDynamicMesh3 * UE::Geometry::TDynamicMeshOverlay::GetParentMesh()
```

AST · строки 109–109

```
109 Возвращает ParentMesh
```

<a id="sym-1435289"></a>

## UE::Geometry::TDynamicMeshOverlay::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 112 · function

```
void UE::Geometry::TDynamicMeshOverlay::Copy(const TDynamicMeshOverlay<RealType,ElementSize> & Copy)
```

AST · строки 112–118

```
114 Записывает в ElementsRefCounts значение FRefCountVector(Copy.ElementsRefCounts)
115 Записывает в Elements значение Copy.Elements
116 Записывает в ParentVertices значение Copy.ParentVertices
117 Записывает в ElementTriangles значение Copy.ElementTriangles
```

<a id="sym-1435290"></a>

## UE::Geometry::TDynamicMeshOverlay::CompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 121 · function

```
void UE::Geometry::TDynamicMeshOverlay::CompactCopy(const FCompactMaps & CompactMaps,const TDynamicMeshOverlay<RealType,ElementSize> & Copy)
```

AST · строки 121–155

```
123 Вызывает ClearElements()
126 Объявляет — TArray<int> MapE;
126 Вызывает MapE.SetNumUninitialized(Copy.MaxElementID())
129 Объявляет — RealType Data[ElementSize];
130 Цикл — for (int EID = 0; EID < Copy.MaxElementID(); EID++)
132   Если (Copy.IsElement(EID))
134     Вызывает Copy.GetElement(EID, Data)
135     Записывает в MapE[EID] значение AppendElement(Data)
137   Иначе
139     Записывает в MapE[EID] значение -1
144 Вызывает check(CompactMaps.NumTriangleMappings() == Copy.GetParentMesh()->MaxTriangleID())
145 Перебор — for (int FromTID : Copy.GetParentMesh()->TriangleIndicesItr())
147   Если (!Copy.IsSetTriangle(FromTID))
149     Переходит к следующей итерации — continue;
151   Объявляет — const int ToTID = CompactMaps.GetTriangleMapping(FromTID);
152   Объявляет — FIndex3i FromTriElements = Copy.GetTriangle(FromTID);
153   Вызывает SetTriangle(ToTID, FIndex3i(MapE[FromTriElements.A], MapE[FromTriElements.B], MapE[FromTriElements.C]))
```

<a id="sym-1435291"></a>

## UE::Geometry::TDynamicMeshOverlay::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 158 · function

```
void UE::Geometry::TDynamicMeshOverlay::CompactInPlace(const FCompactMaps & CompactMaps)
```

AST · строки 158–248

```
160 Объявляет — int iLastE = MaxElementID() - 1, iCurE = 0;
161 Цикл с условием — while (iLastE >= 0 && ElementsRefCounts.IsValidUnsafe(iLastE) == false)
163   Операция — iLastE--
165 Цикл с условием — while (iCurE < iLastE && ElementsRefCounts.IsValidUnsafe(iCurE))
167   Операция — iCurE++
172 Объявляет — TArray<int> MapE;
172 Вызывает MapE.SetNumUninitialized(MaxElementID())
173 Цикл — for (int ID = 0; ID < MapE.Num(); ID++)
176   Записывает в MapE[ID] значение ID
178   Если (ParentVertices[ID] >= 0)
180     Записывает в ParentVertices[ID] значение CompactMaps.GetVertexMapping(ParentVertices[ID])
184 Объявляет — TDynamicVector<unsigned short>& ERef = ElementsRefCounts.GetRawRefCountsUnsafe();
185 Объявляет — RealType Data[ElementSize];
186 Цикл с условием — while (iCurE < iLastE)
189   Вызывает GetElement(iLastE, Data)
190   Вызывает SetElement(iCurE, Data)
191   Записывает в ParentVertices[iCurE] значение ParentVertices[iLastE]
192   Записывает в ERef[iCurE] значение ERef[iLastE]
193   Записывает в ERef[iLastE] значение FRefCountVector::INVALID_REF_COUNT
194   Записывает в MapE[iLastE] значение iCurE
197   Операция — iLastE--
197   Операция — iCurE++
198   Цикл с условием — while (iLastE >= 0 && ElementsRefCounts.IsValidUnsafe(iLastE) == false)
200     Операция — iLastE--
202   Цикл с условием — while (iCurE < iLastE && ElementsRefCounts.IsValidUnsafe(iCurE))
204     Операция — iCurE++
207 Вызывает ElementsRefCounts.Trim(ElementCount())
208 Вызывает Elements.Resize(ElementCount() * ElementSize)
209 Вызывает ParentVertices.Resize(ElementCount())
212 Объявляет — int32 MaxNewTID = -1;
213 Цикл — for (int TID = 0, OldMaxTID = ElementTriangles.Num() / 3; TID < OldMaxTID; TID++)
215   Объявляет — const int32 OldStart = TID * 3;
216   Объявляет — const int32 NewTID = CompactMaps.GetTriangleMapping(TID);
217   Если (NewTID == IndexConstants::InvalidID)
220     Переходит к следующей итерации — continue;
223   Записывает в MaxNewTID значение FMath::Max(NewTID, MaxNewTID)
225   Объявляет — const int32 NewStart = NewTID * 3;
226   Если (ElementTriangles[OldStart] == IndexConstants::InvalidID)
229     Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
231       Записывает в ElementTriangles[NewStart + SubIdx] значение IndexConstants::InvalidID
234   Иначе
236     Цикл — for (int SubIdx = 0; SubIdx < 3; SubIdx++)
238       Записывает в ElementTriangles[NewStart + SubIdx] значение MapE[ElementTriangles[OldStart + SubIdx]]
244 Вызывает checkSlow(ElementTriangles.Num() >= (MaxNewTID + 1) * 3)
245 Вызывает ElementTriangles.Resize((MaxNewTID + 1) * 3)
247 Вызывает checkSlow(IsCompact())
```

<a id="sym-1435292"></a>

## UE::Geometry::TDynamicMeshOverlay::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 250 · function

```
void UE::Geometry::TDynamicMeshOverlay::Append(const TDynamicMeshOverlay & ToAppend,const FDynamicMesh3::FAppendInfo & AppendInfo)
```

AST · строки 250–283

```
253 Если (!ensure(ElementTriangles.Num() == AppendInfo.TriangleOffset * 3))
255   Вызывает ElementTriangles.SetNum(AppendInfo.TriangleOffset * 3)
257 Вызывает check(ToAppend.ElementTriangles.Num() == AppendInfo.NumTriangle * 3)
259 Объявляет — int32 ElementIDOffset = ElementsRefCounts.GetMaxIndex();
260 Объявляет — int32 ElementTrianglesOffset = ElementTriangles.Num();
261 Вызывает ElementTriangles.Add(ToAppend.ElementTriangles)
262 Цикл — for (int32 Idx = ElementTrianglesOffset, N = ElementTriangles.Num(); Idx < N; ++Idx)
264   Объявляет — int32& ElID = ElementTriangles[Idx];
265   Если (ElID != IndexConstants::InvalidID)
267     Обновляет ElID операцией += с ElementIDOffset
271 Вызывает checkSlow(ElementIDOffset == ParentVertices.Num())
272 Вызывает ParentVertices.Add(ToAppend.ParentVertices)
273 Цикл — for (int32 Idx = 0; Idx < ToAppend.ParentVertices.Num(); ++Idx)
275   Объявляет — int32& Parent = ParentVertices[Idx + ElementIDOffset];
276   Если (Parent != IndexConstants::InvalidID)
278     Обновляет Parent операцией += с AppendInfo.VertexOffset
281 Вызывает ElementsRefCounts.Append(ToAppend.ElementsRefCounts)
282 Вызывает Elements.Add(ToAppend.Elements)
```

<a id="sym-1435293"></a>

## UE::Geometry::TDynamicMeshOverlay::AppendDefaulted

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 284 · function

```
void UE::Geometry::TDynamicMeshOverlay::AppendDefaulted(const FDynamicMesh3::FAppendInfo & AppendInfo)
```

AST · строки 284–289

```
287 Вызывает checkSlow(ElementTriangles.Num() == AppendInfo.TriangleOffset * 3)
288 Вызывает ElementTriangles.Resize(3 * (AppendInfo.TriangleOffset + AppendInfo.NumTriangle), IndexConstants::InvalidID)
```

<a id="sym-1435294"></a>

## UE::Geometry::TDynamicMeshOverlay::ClearElements

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 292 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::ClearElements()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433089)

Комментарий исходника

```
Discard all elements.
```

<a id="sym-1435295"></a>

## UE::Geometry::TDynamicMeshOverlay::ClearElements

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 296 · function

```
void UE::Geometry::TDynamicMeshOverlay::ClearElements(const EnumerableIntType & Triangles)
```

AST · строки 296–302

```
298 Перебор — for (int32 TriID : Triangles)
300   Вызывает UnsetTriangle(TriID)
```

<a id="sym-1435296"></a>

## UE::Geometry::TDynamicMeshOverlay::ElementCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 305 · function

```
int UE::Geometry::TDynamicMeshOverlay::ElementCount() const
```

AST · строки 305–305

```
305 Возвращает (int)ElementsRefCounts.GetCount()
```

<a id="sym-1435297"></a>

## UE::Geometry::TDynamicMeshOverlay::MaxElementID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 307 · function

```
int UE::Geometry::TDynamicMeshOverlay::MaxElementID() const
```

AST · строки 307–307

```
307 Возвращает (int)ElementsRefCounts.GetMaxIndex()
```

<a id="sym-1435298"></a>

## UE::Geometry::TDynamicMeshOverlay::IsElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 309 · function

```
bool UE::Geometry::TDynamicMeshOverlay::IsElement(int vID) const
```

Возвращает результат ElementsRefCounts.IsValid с аргументами vID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает ElementsRefCounts.IsValid(vID)
```

<a id="sym-1435299"></a>

## UE::Geometry::TDynamicMeshOverlay::IsCompact

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 312 · function

```
bool UE::Geometry::TDynamicMeshOverlay::IsCompact() const
```

Возвращает результат ElementsRefCounts.IsDense без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает ElementsRefCounts.IsDense()
```

<a id="sym-1435300"></a>

## UE::Geometry::TDynamicMeshOverlay::ElementIndicesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 318 · function

```
element_iterator UE::Geometry::TDynamicMeshOverlay::ElementIndicesItr() const
```

Возвращает результат ElementsRefCounts.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает ElementsRefCounts.Indices()
```

<a id="sym-1435301"></a>

## UE::Geometry::TDynamicMeshOverlay::AppendElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 322 · prototype

```
int UE::Geometry::TDynamicMeshOverlay::AppendElement(RealType ConstantValue)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433090)

Комментарий исходника

```
Allocate a new element with the given constant value
```

<a id="sym-1435302"></a>

## UE::Geometry::TDynamicMeshOverlay::AppendElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 324 · prototype

```
int UE::Geometry::TDynamicMeshOverlay::AppendElement(const RealType * Value)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433091)

Комментарий исходника

```
Allocate a new element with the given value
```

<a id="sym-1435303"></a>

## UE::Geometry::TDynamicMeshOverlay::SetParentVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 326 · function

```
void UE::Geometry::TDynamicMeshOverlay::SetParentVertex(int ElementIndex,int ParentVertexIndex)
```

AST · строки 326–329

```
328 Записывает в ParentVertices[ElementIndex] значение ParentVertexIndex
```

<a id="sym-1435304"></a>

## UE::Geometry::TDynamicMeshOverlay::InitializeTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 332 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::InitializeTriangles(int MaxTriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433105)

Комментарий исходника

```
Initialize the triangle list to the given size, and set all triangles to InvalidID
```

<a id="sym-1435305"></a>

## UE::Geometry::TDynamicMeshOverlay::SetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 342 · prototype

```
EMeshResult UE::Geometry::TDynamicMeshOverlay::SetTriangle(int TriangleID,const FIndex3i & TriElements,bool bAllowElementFreeing=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433106)

Комментарий исходника

```
Set the triangle to the given Element index tuple, and increment element reference counts 

@param bAllowElementFreeing If true, then any elements that were only referenced by this triangle
 become immediately unallocated if the triangle no longer references them. This can be set to false
 when remeshing across existing elements to avoid them being freed while temporarily unreferenced,
 but then it should eventually be followed by a call to FreeUnusedElements().
```

<a id="sym-1435306"></a>

## UE::Geometry::TDynamicMeshOverlay::FreeUnusedElements

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 351 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::FreeUnusedElements(const TSet<int> * ElementsToCheck=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433107)

Комментарий исходника

```
Goes through elements and frees any whose reference counts indicate that they are not being used. This
is usually not necessary since most operations that remove references will go ahead and do this, but
it may be used, for instance, after SetTriangle is called with bAllowElementFreeing set to false.

@param ElementsToCheck If provided, only these element ID's will be checked.
```

<a id="sym-1435307"></a>

## UE::Geometry::TDynamicMeshOverlay::UnsetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 360 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::UnsetTriangle(int TriangleID,bool bAllowElementFreeing=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433109)

Комментарий исходника

```
Set the triangle to have InvalidID element IDs, decrementing element reference counts if needed.

@param bAllowElementFreeing If true, then any elements that were only referenced by this triangle
 become immediately unallocated. This can be set to false as part of a remeshing, but then it 
 should eventually be followed by a call to FreeUnusedElements().
```

<a id="sym-1435308"></a>

## UE::Geometry::TDynamicMeshOverlay::IsSetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 363 · function

```
bool UE::Geometry::TDynamicMeshOverlay::IsSetTriangle(int TID) const
```

AST · строки 363–370

```
365 Объявляет — bool bIsSet = ElementTriangles[3 * TID] >= 0;
367 Вызывает checkSlow(ElementTriangles[3 * TID + 1] >= 0 == bIsSet)
368 Вызывает checkSlow(ElementTriangles[3 * TID + 2] >= 0 == bIsSet)
369 Возвращает bIsSet
```

<a id="sym-1435309"></a>

## UE::Geometry::TDynamicMeshOverlay::IsTriangleStorageValid

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 380 · function

```
bool UE::Geometry::TDynamicMeshOverlay::IsTriangleStorageValid() const
```

AST · строки 380–384

```
382 Возвращает ParentMesh != nullptr && static_cast<int32>(ElementTriangles.Num()) >= 3 * ParentMesh->MaxTriangleID()
```

<a id="sym-1435310"></a>

## UE::Geometry::TDynamicMeshOverlay::CreateFromPredicate

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 393 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::CreateFromPredicate(TFunctionRef<bool (int ParentVertexIdx,int TriIDA,int TriIDB)> TrisCanShareVertexPredicate,RealType InitElementValue)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433093)

Комментарий исходника

```
Build overlay topology from a predicate function, e.g. to build topology for sharp normals

@param TrisCanShareVertexPredicate Indicator function returns true if the given vertex can be shared for the given pair of triangles
								  Note if a vertex can be shared between tris A and B, and B and C, it will be shared between all three
@param InitElementValue Initial element value, copied into all created elements
```

<a id="sym-1435311"></a>

## UE::Geometry::TDynamicMeshOverlay::CreatePerVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 400 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::CreatePerVertex(RealType InitElementValue,bool bExactMapIDs=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433094)

Комментарий исходника

```
Build overlay topology with one element per vertex.
Note: Faster-but-equivalent-to calling CreateFromPredicate() with a CanShareVertex predicate that always returns true
@param bExactMapIDs If true, ElementIDs will be constructed to exactly match the corresponding vertex IDs, even if the mesh is non-compact.
```

<a id="sym-1435312"></a>

## UE::Geometry::TDynamicMeshOverlay::SplitVerticesWithPredicate

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 409 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::SplitVerticesWithPredicate(TFunctionRef<bool (int ElementIdx,int TriID)> ShouldSplitOutVertex,TFunctionRef<void (int ElementIdx,int TriID,RealType * FillVect)> GetNewElementValue)
```

Комментарий исходника

```
Refine an existing overlay topology.  For any element on a given triangle, if the predicate returns true, it gets topologically split out so it isn't shared by any other triangle.
Used for creating sharp vertices in the normals overlay.

@param ShouldSplitOutVertex predicate returns true of the element should be split out and not shared w/ any other triangle
@param GetNewElementValue function to assign a new value to any element that is split out
```

<a id="sym-1435313"></a>

## UE::Geometry::TDynamicMeshOverlay::MergeElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 418 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::MergeElement(int SourceElementID,int TargetElementID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433096)

Комментарий исходника

```
Collapse SourceElementID into TargetElementID, resulting in connecting any containing triangles and reducing the total elements in the overlay.

@param SourceElementID the element to merge away
@param TargetElementID the element to merge into
@return If the operation completed successfully, returns true
```

<a id="sym-1435314"></a>

## UE::Geometry::TDynamicMeshOverlay::SplitElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 428 · prototype

```
int UE::Geometry::TDynamicMeshOverlay::SplitElement(int ElementID,const TArrayView<const int> & TrianglesToUpdate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433098)

Комментарий исходника

```
Create a new copy of ElementID, and update connected triangles in the TrianglesToUpdate array to reference the copy of ElementID where they used to reference ElementID
(Note: This just calls "SplitElementWithNewParent" with the existing element's parent id.)

@param ElementID the element to copy
@param TrianglesToUpdate the triangles that should now reference the new element
@return the ID of the newly created element
```

<a id="sym-1435315"></a>

## UE::Geometry::TDynamicMeshOverlay::SplitElementWithNewParent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 439 · prototype

```
int UE::Geometry::TDynamicMeshOverlay::SplitElementWithNewParent(int ElementID,int SplitParentVertexID,const TArrayView<const int> & TrianglesToUpdate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433099)

Комментарий исходника

```
Create a new copy of ElementID, and update connected triangles in the TrianglesToUpdate array to reference the copy of ElementID where they used to reference ElementID.  The new element will have the given parent vertex ID.
Deletes any elements that are no longer used after the triangles are changed.

@param ElementID the element to copy
@param SplitParentVertexID the new parent vertex for copied elements
@param TrianglesToUpdate the triangles that should now reference the new element.  Note: this is allowed to include triangles that do not have the element at all; sometimes you may want to do so to avoid creating a new array for each call.
@return the ID of the newly created element
```

<a id="sym-1435316"></a>

## UE::Geometry::TDynamicMeshOverlay::SplitBowtiesAtVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 447 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::SplitBowtiesAtVertex(int32 Vid,TArray<int32> * NewElementIDs=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433102)

Комментарий исходника

```
Split any bowties at given vertex.

@param NewElementIDs If not null, newly created element IDs are placed here. Note that this array is
  intentionally not cleared before appending to it.
```

<a id="sym-1435317"></a>

## UE::Geometry::TDynamicMeshOverlay::SplitBowties

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 453 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::SplitBowties(bool bParallel=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433100)

Комментарий исходника

```
Refine an existing overlay topology by splitting any bowties
@param bParallel Whether to run bowtie detection in parallel
```

<a id="sym-1435318"></a>

## UE::Geometry::TDynamicMeshOverlay::BeginUnsafeElementsInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 465 · function

```
void UE::Geometry::TDynamicMeshOverlay::BeginUnsafeElementsInsert()
```

AST · строки 465–468

```
466 Пустое тело функции.
```

<a id="sym-1435319"></a>

## UE::Geometry::TDynamicMeshOverlay::EndUnsafeElementsInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 471 · function

```
void UE::Geometry::TDynamicMeshOverlay::EndUnsafeElementsInsert()
```

Передаёт управление ElementsRefCounts.RebuildFreeList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает ElementsRefCounts.RebuildFreeList()
```

<a id="sym-1435320"></a>

## UE::Geometry::TDynamicMeshOverlay::InsertElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 481 · prototype

```
EMeshResult UE::Geometry::TDynamicMeshOverlay::InsertElement(int ElementID,const RealType * Value,bool bUnsafe=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433092)

Комментарий исходника

```
Insert element at given index, assuming it is unused.
If bUnsafe, we use fast id allocation that does not update free list.
You should only be using this between BeginUnsafeElementsInsert() / EndUnsafeElementsInsert() calls
```

<a id="sym-1435321"></a>

## UE::Geometry::TDynamicMeshOverlay::GetElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 490 · function

```
void UE::Geometry::TDynamicMeshOverlay::GetElement(int ElementID,RealType * Data) const
```

AST · строки 490–497

```
492 Объявляет — int k = ElementID * ElementSize;
493 Цикл — for (int i = 0; i < ElementSize; ++i)
495   Записывает в Data[i] значение Elements[k + i]
```

<a id="sym-1435322"></a>

## UE::Geometry::TDynamicMeshOverlay::GetElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 501 · function

```
void UE::Geometry::TDynamicMeshOverlay::GetElement(int ElementID,AsType & Data) const
```

AST · строки 501–508

```
503 Объявляет — int k = ElementID * ElementSize;
504 Цикл — for (int i = 0; i < ElementSize; ++i)
506   Записывает в Data[i] значение Elements[k + i]
```

<a id="sym-1435323"></a>

## UE::Geometry::TDynamicMeshOverlay::GetElementAtVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 518 · function

```
void UE::Geometry::TDynamicMeshOverlay::GetElementAtVertex(int TriangleID,int VertexID,AsType & Data) const
```

AST · строки 518–527

```
520 Объявляет — int ElementID = GetElementIDAtVertex(TriangleID, VertexID);
522 Вызывает checkSlow(ElementID != IndexConstants::InvalidID)
523 Если (ElementID != IndexConstants::InvalidID)
525   Вызывает GetElement(ElementID, Data)
```

<a id="sym-1435324"></a>

## UE::Geometry::TDynamicMeshOverlay::GetParentVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 530 · function

```
int UE::Geometry::TDynamicMeshOverlay::GetParentVertex(int ElementID) const
```

Возвращает результат индексирования ParentVertices значением ElementID. Проверка допустимости индекса внутри оператора [] зависит от типа ParentVertices.

AST · строки 530–533

```
532 Возвращает ParentVertices[ElementID]
```

<a id="sym-1435325"></a>

## UE::Geometry::TDynamicMeshOverlay::GetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 537 · function

```
FIndex3i UE::Geometry::TDynamicMeshOverlay::GetTriangle(int TriangleID) const
```

AST · строки 537–541

```
539 Объявляет — int i = 3 * TriangleID;
540 Возвращает FIndex3i(ElementTriangles[i], ElementTriangles[i + 1], ElementTriangles[i + 2])
```

<a id="sym-1435326"></a>

## UE::Geometry::TDynamicMeshOverlay::GetTriangleIfValid

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 544 · function

```
bool UE::Geometry::TDynamicMeshOverlay::GetTriangleIfValid(int TriangleID,FIndex3i & TriangleOut) const
```

AST · строки 544–555

```
546 Объявляет — int i = 3 * TriangleID;
547 Объявляет — int a = ElementTriangles[i];
548 Если ( a >= 0 )
550   Записывает в TriangleOut значение FIndex3i(a, ElementTriangles[i+1], ElementTriangles[i+2])
551   Вызывает checkSlow(TriangleOut.B >= 0 && TriangleOut.C >= 0)
552   Возвращает true
554 Возвращает false
```

<a id="sym-1435327"></a>

## UE::Geometry::TDynamicMeshOverlay::SetElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 558 · function

```
void UE::Geometry::TDynamicMeshOverlay::SetElement(int ElementID,const RealType * Data)
```

AST · строки 558–565

```
560 Объявляет — int k = ElementID * ElementSize;
561 Цикл — for (int i = 0; i < ElementSize; ++i)
563   Записывает в Elements[k + i] значение Data[i]
```

<a id="sym-1435328"></a>

## UE::Geometry::TDynamicMeshOverlay::SetElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 569 · function

```
void UE::Geometry::TDynamicMeshOverlay::SetElement(int ElementID,const AsType & Data)
```

AST · строки 569–576

```
571 Объявляет — int k = ElementID * ElementSize;
572 Цикл — for (int i = 0; i < ElementSize; ++i)
574   Записывает в Elements[k + i] значение Data[i]
```

<a id="sym-1435329"></a>

## UE::Geometry::TDynamicMeshOverlay::TriangleHasElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 579 · function

```
bool UE::Geometry::TDynamicMeshOverlay::TriangleHasElement(int TriangleID,int ElementID) const
```

AST · строки 579–583

```
581 Объявляет — int i = 3 * TriangleID;
582 Возвращает (ElementTriangles[i] == ElementID || ElementTriangles[i+1] == ElementID || ElementTriangles[i+2] == ElementID)
```

<a id="sym-1435330"></a>

## UE::Geometry::TDynamicMeshOverlay::IsSeamEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 590 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::IsSeamEdge(int EdgeID,bool * bIsNonIntersectingOut=nullptr) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433112)

Комментарий исходника

```
Returns true if the parent-mesh edge is a "Seam" in this overlay.  
  If present, bIsNonIntersectingOut will be true only if this is a seam edge 
  that does not intersect with another seam or the end of the seam.
```

<a id="sym-1435331"></a>

## UE::Geometry::TDynamicMeshOverlay::IsSeamEndEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 592 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::IsSeamEndEdge(int EdgeID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433113)

Комментарий исходника

```
Returns true if the parent-mesh edge is a "Seam End" in this overlay, meaning the adjacent element triangles share one element, not two
```

<a id="sym-1435332"></a>

## UE::Geometry::TDynamicMeshOverlay::IsSeamVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 594 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::IsSeamVertex(int VertexID,bool bBoundaryIsSeam=true) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433115)

Комментарий исходника

```
Returns true if the parent-mesh vertex is connected to any seam edges
```

<a id="sym-1435333"></a>

## UE::Geometry::TDynamicMeshOverlay::IsSeamIntersectionVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 596 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::IsSeamIntersectionVertex(int32 VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433116)

Комментарий исходника

```
Returns true if the parent-mesh vertex is at a seam 'intersection' -- i.e., the end of a seam, or the intersection w/ another seam.
```

<a id="sym-1435334"></a>

## UE::Geometry::TDynamicMeshOverlay::IsBowtieInOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 603 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::IsBowtieInOverlay(int32 VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433117)

Комментарий исходника

```
Determines whether the base-mesh vertex has "bowtie" topology in the Overlay.
Bowtie topology means that one or more elements at the vertex are shared across disconnected UV-components.
@return true if the base-mesh vertex has "bowtie" topology in the overlay
```

<a id="sym-1435335"></a>

## UE::Geometry::TDynamicMeshOverlay::AreTrianglesConnected

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 606 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::AreTrianglesConnected(int TriangleID0,int TriangleID1) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433120)

Комментарий исходника

```
@return true if the two triangles are connected, ie shared edge exists and is not a seam edge
```

<a id="sym-1435336"></a>

## UE::Geometry::TDynamicMeshOverlay::GetVertexElements

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 609 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::GetVertexElements(int VertexID,TArray<int> & OutElements) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433121)

Комментарий исходника

```
find the elements associated with a given parent-mesh vertex
```

<a id="sym-1435337"></a>

## UE::Geometry::TDynamicMeshOverlay::CountVertexElements

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 611 · prototype

```
int UE::Geometry::TDynamicMeshOverlay::CountVertexElements(int VertexID,bool bBruteForce=false) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433123)

Комментарий исходника

```
Count the number of unique elements for a given parent-mesh vertex
```

<a id="sym-1435338"></a>

## UE::Geometry::TDynamicMeshOverlay::GetElementTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 614 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::GetElementTriangles(int ElementID,TArray<int> & OutTriangles) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433124)

Комментарий исходника

```
find the triangles connected to an element
```

<a id="sym-1435339"></a>

## UE::Geometry::TDynamicMeshOverlay::GetElementIDAtVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 621 · prototype

```
int UE::Geometry::TDynamicMeshOverlay::GetElementIDAtVertex(int TriangleID,int VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433125)

Комментарий исходника

```
Find the element ID at a vertex of a triangle. 

@return Returns the element ID or FDynamicMesh3::InvalidID if the vertex is not a parent of any element contained in the triangle.
```

<a id="sym-1435340"></a>

## UE::Geometry::TDynamicMeshOverlay::FindAnyElementIDAtVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 630 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::FindAnyElementIDAtVertex(int32 VertexID,int32 & OutElementID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433122)

Комментарий исходника

```
Find an element ID associated with the given VertexID

@param VertexID The vertex ID to search
@param OutElementID Will be set to the found element ID, or FDynamicMesh3::InvalidID if none found
@return true if an element ID was found, false otherwise
```

<a id="sym-1435341"></a>

## UE::Geometry::TDynamicMeshOverlay::HasInteriorSeamEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 633 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::HasInteriorSeamEdges() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433114)

Комментарий исходника

```
@return true if overlay has any interior seam edges. This requires an O(N) search unless it early-outs.
```

<a id="sym-1435342"></a>

## UE::Geometry::TDynamicMeshOverlay::GetTriBaryInterpolate

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 642 · function

```
void UE::Geometry::TDynamicMeshOverlay::GetTriBaryInterpolate(int32 TriangleID,const AsType * BaryCoords,AsType * DataOut) const
```

AST · строки 642–653

```
644 Объявляет — int32 TriIndex = 3 * TriangleID;
645 Объявляет — int32 ElemIndex0 = ElementTriangles[TriIndex] * ElementSize;
646 Объявляет — int32 ElemIndex1 = ElementTriangles[TriIndex+1] * ElementSize;
647 Объявляет — int32 ElemIndex2 = ElementTriangles[TriIndex+2] * ElementSize;
648 Объявляет — const AsType Bary0 = (AsType)BaryCoords[0], Bary1 = (AsType)BaryCoords[1], Bary2 = (AsType)BaryCoords[2];
649 Цикл — for (int32 i = 0; i < ElementSize; ++i)
651   Записывает в DataOut[i] значение Bary0*(AsType)Elements[ElemIndex0+i] + Bary1*(AsType)Elements[ElemIndex1+i] + Bary2*(AsType)Elements[ElemIndex2+i]
```

<a id="sym-1435343"></a>

## UE::Geometry::TDynamicMeshOverlay::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 658 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::CheckValidity(bool bAllowNonManifoldVertices=true,EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433139)

Комментарий исходника

```
Checks that the overlay mesh is well-formed, ie all internal data structures are consistent
```

<a id="sym-1435344"></a>

## UE::Geometry::TDynamicMeshOverlay::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 663 · prototype

```
bool UE::Geometry::TDynamicMeshOverlay::IsSameAs(const TDynamicMeshOverlay<RealType,ElementSize> & Other,bool bIgnoreDataLayout) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433143)

Комментарий исходника

```
Returns true if this overlay is the same as Other.
```

<a id="sym-1435345"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 672 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,TDynamicMeshOverlay<RealType,ElementSize> & Overlay)
```

Границы Ctags · строки 672–676

```
674 Вызывает Overlay.Serialize(Ar, nullptr, false)
675 Возвращает Ar
```

<a id="sym-1435346"></a>

## UE::Geometry::TDynamicMeshOverlay::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 685 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::Serialize(FArchive & Ar,const FCompactMaps * CompactMaps,bool bUseCompression)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433144)

Комментарий исходника

```
Serialize to and from an archive.

@param Ar Archive to serialize with.
@param CompactMaps If this is not a null pointer, the mesh serialization compacted the vertex and/or triangle data using the provided mapping. 
@param bUseCompression Use compression for serializing bulk data.
```

<a id="sym-1435347"></a>

## UE::Geometry::TDynamicMeshOverlay::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 687 · function

```
SIZE_T UE::Geometry::TDynamicMeshOverlay::GetByteCount() const
```

AST · строки 687–690

```
689 Возвращает ElementsRefCounts.GetByteCount() + Elements.GetByteCount() + ParentVertices.GetByteCount() + ElementTriangles.GetByteCount()
```

<a id="sym-1435348"></a>

## UE::Geometry::TDynamicMeshOverlay::InitializeNewTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 694 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::InitializeNewTriangle(int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433111)

Комментарий исходника

```
Set a triangle's element indices to InvalidID
```

<a id="sym-1435349"></a>

## UE::Geometry::TDynamicMeshOverlay::OnRemoveTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 696 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnRemoveTriangle(int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433126)

Комментарий исходника

```
Remove a triangle from the overlay
```

<a id="sym-1435350"></a>

## UE::Geometry::TDynamicMeshOverlay::OnReverseTriOrientation

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 698 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnReverseTriOrientation(int TriangleID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433127)

Комментарий исходника

```
Reverse the orientation of a triangle's elements
```

<a id="sym-1435351"></a>

## UE::Geometry::TDynamicMeshOverlay::OnSplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 700 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnSplitEdge(const DynamicMeshInfo::FEdgeSplitInfo & SplitInfo)
```

Комментарий исходника

```
Update the overlay to reflect an edge split in the parent mesh
```

<a id="sym-1435352"></a>

## UE::Geometry::TDynamicMeshOverlay::OnFlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 702 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnFlipEdge(const DynamicMeshInfo::FEdgeFlipInfo & FlipInfo)
```

Комментарий исходника

```
Update the overlay to reflect an edge flip in the parent mesh
```

<a id="sym-1435353"></a>

## UE::Geometry::TDynamicMeshOverlay::OnCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 704 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnCollapseEdge(const DynamicMeshInfo::FEdgeCollapseInfo & CollapseInfo)
```

Комментарий исходника

```
Update the overlay to reflect an edge collapse in the parent mesh
```

<a id="sym-1435354"></a>

## UE::Geometry::TDynamicMeshOverlay::OnPokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 706 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnPokeTriangle(const DynamicMeshInfo::FPokeTriangleInfo & PokeInfo)
```

Комментарий исходника

```
Update the overlay to reflect a face poke in the parent mesh
```

<a id="sym-1435355"></a>

## UE::Geometry::TDynamicMeshOverlay::OnMergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 708 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnMergeEdges(const DynamicMeshInfo::FMergeEdgesInfo & MergeInfo)
```

Комментарий исходника

```
Update the overlay to reflect an edge merge in the parent mesh
```

<a id="sym-1435356"></a>

## UE::Geometry::TDynamicMeshOverlay::OnMergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 710 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnMergeVertices(const DynamicMeshInfo::FMergeVerticesInfo & MergeInfo)
```

Комментарий исходника

```
Update the overlay to reflect a vertex merge in the parent mesh
```

<a id="sym-1435357"></a>

## UE::Geometry::TDynamicMeshOverlay::OnSplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 712 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::OnSplitVertex(const DynamicMeshInfo::FVertexSplitInfo & SplitInfo,const TArrayView<const int> & TrianglesToUpdate)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433135)

Комментарий исходника

```
Update the overlay to reflect a vertex split in the parent mesh
```

<a id="sym-1435358"></a>

## UE::Geometry::TDynamicMeshOverlay::SetElementFromLerp

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 716 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::SetElementFromLerp(int SetElement,int ElementA,int ElementB,double Alpha)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433136)

Комментарий исходника

```
Set the value at an Element to be a linear interpolation of two other Elements
```

<a id="sym-1435359"></a>

## UE::Geometry::TDynamicMeshOverlay::SetElementFromBary

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 718 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::SetElementFromBary(int SetElement,int ElementA,int ElementB,int ElementC,const FVector3d & BaryCoords)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433137)

Комментарий исходника

```
Set the value at an Element to be a barycentric interpolation of three other Elements
```

<a id="sym-1435360"></a>

## UE::Geometry::TDynamicMeshOverlay::InternalSetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 721 · prototype

```
void UE::Geometry::TDynamicMeshOverlay::InternalSetTriangle(int TriangleID,const FIndex3i & TriElements,bool bUpdateRefCounts,bool bAllowElementFreeing=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433110)

Комментарий исходника

```
updates the triangles array and optionally the element reference counts
```

<a id="sym-1435361"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::TDynamicMeshVectorOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 742 · function

```
UE::Geometry::TDynamicMeshVectorOverlay::TDynamicMeshVectorOverlay()
```

AST · строки 742–745

```
743 Инициализирует — : TDynamicMeshOverlay<RealType, ElementSize>()
744 Пустое тело функции.
```

<a id="sym-1435362"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::TDynamicMeshVectorOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 747 · function

```
UE::Geometry::TDynamicMeshVectorOverlay::TDynamicMeshVectorOverlay(FDynamicMesh3 * parentMesh)
```

AST · строки 747–750

```
748 Инициализирует — : TDynamicMeshOverlay<RealType, ElementSize>(parentMesh)
749 Пустое тело функции.
```

<a id="sym-1435363"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::AppendElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 755 · function

```
int UE::Geometry::TDynamicMeshVectorOverlay::AppendElement(const VectorType & Value)
```

Возвращает результат BaseType::AppendElement с аргументами &Value.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–761

```
760 Возвращает BaseType::AppendElement(&Value.X)
```

<a id="sym-1435364"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::AppendElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 766 · function

```
int UE::Geometry::TDynamicMeshVectorOverlay::AppendElement(const RealType * Value)
```

Возвращает результат BaseType::AppendElement с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает BaseType::AppendElement(Value)
```

<a id="sym-1435365"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::GetElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 774 · function

```
VectorType UE::Geometry::TDynamicMeshVectorOverlay::GetElement(int ElementID) const
```

AST · строки 774–779

```
776 Объявляет — VectorType V;
777 Вызывает BaseType::GetElement(ElementID, V)
778 Возвращает V
```

<a id="sym-1435366"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::GetElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 784 · function

```
void UE::Geometry::TDynamicMeshVectorOverlay::GetElement(int ElementID,VectorType & V) const
```

Передаёт управление BaseType::GetElement с аргументами ElementID, V. Сам вызов записан как отдельная инструкция.

AST · строки 784–787

```
786 Вызывает BaseType::GetElement(ElementID, V)
```

<a id="sym-1435367"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::GetElementAtVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 792 · function

```
VectorType UE::Geometry::TDynamicMeshVectorOverlay::GetElementAtVertex(int TriangleID,int VertexID) const
```

AST · строки 792–797

```
794 Объявляет — VectorType V;
795 Вызывает BaseType::GetElementAtVertex(TriangleID, VertexID, V)
796 Возвращает V
```

<a id="sym-1435368"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::GetElementAtVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 802 · function

```
void UE::Geometry::TDynamicMeshVectorOverlay::GetElementAtVertex(int TriangleID,int VertexID,VectorType & V) const
```

Передаёт управление BaseType::GetElementAtVertex с аргументами TriangleID, VertexID, V. Сам вызов записан как отдельная инструкция.

AST · строки 802–805

```
804 Вызывает BaseType::GetElementAtVertex(TriangleID, VertexID, V)
```

<a id="sym-1435369"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::GetTriElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 811 · function

```
void UE::Geometry::TDynamicMeshVectorOverlay::GetTriElement(int TriangleID,int32 TriVertexIndex,VectorType & Value) const
```

AST · строки 811–815

```
813 Вызывает checkSlow(TriVertexIndex >= 0 && TriVertexIndex <= 2)
814 Вызывает GetElement(BaseType::ElementTriangles[(3 * TriangleID) + TriVertexIndex], Value)
```

<a id="sym-1435370"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::GetTriElements

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 820 · function

```
void UE::Geometry::TDynamicMeshVectorOverlay::GetTriElements(int TriangleID,VectorType & A,VectorType & B,VectorType & C) const
```

AST · строки 820–826

```
822 Объявляет — int i = 3 * TriangleID;
823 Вызывает GetElement(BaseType::ElementTriangles[i], A)
824 Вызывает GetElement(BaseType::ElementTriangles[i+1], B)
825 Вызывает GetElement(BaseType::ElementTriangles[i+2], C)
```

<a id="sym-1435371"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::SetElement

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 832 · function

```
void UE::Geometry::TDynamicMeshVectorOverlay::SetElement(int ElementID,const VectorType & Value)
```

Передаёт управление BaseType::SetElement с аргументами ElementID, Value. Сам вызов записан как отдельная инструкция.

AST · строки 832–835

```
834 Вызывает BaseType::SetElement(ElementID, Value)
```

<a id="sym-1435372"></a>

## UE::Geometry::TDynamicMeshVectorOverlay::EnumerateVertexElements

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshOverlay.h, строка 844 · prototype

```
bool UE::Geometry::TDynamicMeshVectorOverlay::EnumerateVertexElements(int VertexID,TFunctionRef<bool (int TriangleID,int ElementID,const VectorType & Value)> ProcessFunc,bool bFindUniqueElements=true) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433138)

Комментарий исходника

```
Iterate through triangles connected to VertexID and call ProcessFunc for each per-triangle-vertex Element with its Value.
ProcessFunc must return true to continue the enumeration, or false to early-terminate it

@param bFindUniqueElements if true, ProcessFunc is only called once for each ElementID, otherwise it is called once for each Triangle
@return true if at least one valid Element was found, ie if ProcessFunc was called at least one time
```

<a id="sym-1435373"></a>

## UE::Geometry::FDynamicMeshSculptLayers::NumLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 25 · function

```
int32 UE::Geometry::FDynamicMeshSculptLayers::NumLayers() const
```

Возвращает результат Layers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Layers.Num()
```

<a id="sym-1435374"></a>

## UE::Geometry::FDynamicMeshSculptLayers::IsEnabled

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 30 · function

```
bool UE::Geometry::FDynamicMeshSculptLayers::IsEnabled() const
```

AST · строки 30–33

```
32 Возвращает !Layers.IsEmpty()
```

<a id="sym-1435375"></a>

## UE::Geometry::FDynamicMeshSculptLayers::GetActiveLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 35 · function

```
int32 UE::Geometry::FDynamicMeshSculptLayers::GetActiveLayer() const
```

AST · строки 35–38

```
37 Возвращает ActiveLayer
```

<a id="sym-1435376"></a>

## UE::Geometry::FDynamicMeshSculptLayers::SetActiveLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 42 · prototype

```
int32 UE::Geometry::FDynamicMeshSculptLayers::SetActiveLayer(int32 LayerIndex)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433146)

Комментарий исходника

```
Attempt to set the active sculpt layer to the requested index. Will clamp to a valid layer range. Note: If the requested layer has zero weight, will attempt to use a layer with non-zero weight instead.
@return The actual current active layer (may be different from the requested layer!)
```

<a id="sym-1435377"></a>

## UE::Geometry::FDynamicMeshSculptLayers::DiscardSculptLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 46 · prototype

```
bool UE::Geometry::FDynamicMeshSculptLayers::DiscardSculptLayer(int32 LayerIndex)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433147)

Комментарий исходника

```
Remove the given sculpt layer, discarding its contribution to the shape.
Note: Shifts all sculpt layers above this index downward, which may invalidate externally-held sculpt layer indices. May also change the active layer.
```

<a id="sym-1435378"></a>

## UE::Geometry::FDynamicMeshSculptLayers::MergeSculptLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 53 · prototype

```
bool UE::Geometry::FDynamicMeshSculptLayers::MergeSculptLayers(int32 StartIndex,int32 EndIndex,bool bUseWeights)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433149)

Комментарий исходника

```
Merge the contribution of a range of layers.
Note: Shifts all sculpt layers above this range downward, which may invalidate externally-held sculpt layer indices. May also change the active layer.
@param StartIndex Index of the first layer to merge
@param EndIndex Index of the last layer to merge
@param bUseWeights Whether to merge layers based on their current weight strength. Requires StartIndex have non-zero weight. If false, the mesh vertices may move after merge.
```

<a id="sym-1435379"></a>

## UE::Geometry::FDynamicMeshSculptLayers::UpdateLayerWeights

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 56 · prototype

```
void UE::Geometry::FDynamicMeshSculptLayers::UpdateLayerWeights(TConstArrayView<double> InLayerWeights)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433150)

Комментарий исходника

```
Set new sculpt layer weights
```

<a id="sym-1435380"></a>

## UE::Geometry::FDynamicMeshSculptLayers::MoveLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 59 · prototype

```
bool UE::Geometry::FDynamicMeshSculptLayers::MoveLayer(const int32 InitLayerIndex,const int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433148)

Комментарий исходника

```
moves the layer at the first provided index to the location given by the second provided index
```

<a id="sym-1435381"></a>

## UE::Geometry::FDynamicMeshSculptLayers::GetLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 62 · function

```
const FDynamicMeshSculptLayerAttribute * UE::Geometry::FDynamicMeshSculptLayers::GetLayer(int32 LayerIndex) const
```

AST · строки 62–65

```
64 Возвращает Layers.IsValidIndex(LayerIndex) ? &Layers[LayerIndex] : nullptr
```

<a id="sym-1435382"></a>

## UE::Geometry::FDynamicMeshSculptLayers::GetLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 69 · function

```
FDynamicMeshSculptLayerAttribute * UE::Geometry::FDynamicMeshSculptLayers::GetLayer(int32 LayerIndex)
```

AST · строки 69–72

```
71 Возвращает Layers.IsValidIndex(LayerIndex) ? &Layers[LayerIndex] : nullptr
```

<a id="sym-1435383"></a>

## UE::Geometry::FDynamicMeshSculptLayers::GetLayerWeights

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 75 · function

```
TConstArrayView<double> UE::Geometry::FDynamicMeshSculptLayers::GetLayerWeights() const
```

AST · строки 75–78

```
77 Возвращает TConstArrayView<double>(LayerWeights)
```

<a id="sym-1435384"></a>

## UE::Geometry::FDynamicMeshSculptLayers::RebuildMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 81 · function

```
void UE::Geometry::FDynamicMeshSculptLayers::RebuildMesh()
```

Передаёт управление UpdateMeshFromLayers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает UpdateMeshFromLayers()
```

<a id="sym-1435385"></a>

## UE::Geometry::FDynamicMeshSculptLayers::UpdateLayersFromMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 89 · prototype

```
bool UE::Geometry::FDynamicMeshSculptLayers::UpdateLayersFromMesh()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433158)

Комментарий исходника

```
Update the active layer's sculpt offsets so that the sum of sculpt layers w/ current weights gives the current mesh vertex positions.
Will fail if the active layer has zero weight, or if there are no sculpt layers.
@return true on success
```

<a id="sym-1435386"></a>

## UE::Geometry::FDynamicMeshSculptLayers::CopyThroughMapping

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 92 · prototype

```
void UE::Geometry::FDynamicMeshSculptLayers::CopyThroughMapping(const FDynamicMeshSculptLayers & Other,const FMeshIndexMappings & Mapping)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433156)

Комментарий исходника

```
Copy across sculpt layer data via a vertex mapping, for all layers that exist on both this and the other layers
```

<a id="sym-1435387"></a>

## UE::Geometry::FDynamicMeshSculptLayers::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 108 · prototype

```
void UE::Geometry::FDynamicMeshSculptLayers::Copy(FDynamicMeshAttributeSet * AttributeSet,const FDynamicMeshSculptLayers & Copy)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433153)

<a id="sym-1435388"></a>

## UE::Geometry::FDynamicMeshSculptLayers::CompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 109 · prototype

```
void UE::Geometry::FDynamicMeshSculptLayers::CompactCopy(FDynamicMeshAttributeSet * AttributeSet,const FCompactMaps & CompactMaps,const FDynamicMeshSculptLayers & Copy)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433154)

<a id="sym-1435389"></a>

## UE::Geometry::FDynamicMeshSculptLayers::EnableMatching

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 110 · prototype

```
void UE::Geometry::FDynamicMeshSculptLayers::EnableMatching(FDynamicMeshAttributeSet * AttributeSet,const FDynamicMeshSculptLayers & ToMatch,bool bClearExisting,bool bDiscardExtraAttributes)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433155)

<a id="sym-1435390"></a>

## UE::Geometry::FDynamicMeshSculptLayers::Enable

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 111 · prototype

```
void UE::Geometry::FDynamicMeshSculptLayers::Enable(FDynamicMeshAttributeSet * AttributeSet,int32 MinLayerCount=-1)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433151)

<a id="sym-1435391"></a>

## UE::Geometry::FDynamicMeshSculptLayers::Discard

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 112 · prototype

```
void UE::Geometry::FDynamicMeshSculptLayers::Discard(FDynamicMeshAttributeSet * AttributeSet)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433152)

<a id="sym-1435392"></a>

## UE::Geometry::FDynamicMeshSculptLayers::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 113 · prototype

```
bool UE::Geometry::FDynamicMeshSculptLayers::CheckValidity(const FDynamicMeshAttributeSet * AttributeSet,bool bAllowNonmanifold,EValidityCheckFailMode FailMode) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433157)

<a id="sym-1435393"></a>

## UE::Geometry::FDynamicMeshSculptLayers::UpdateMeshFromLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 114 · prototype

```
bool UE::Geometry::FDynamicMeshSculptLayers::UpdateMeshFromLayers()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433159)

<a id="sym-1435394"></a>

## UE::Geometry::FDynamicMeshSculptLayers::ValidateActiveLayer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 115 · prototype

```
bool UE::Geometry::FDynamicMeshSculptLayers::ValidateActiveLayer()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433160)

<a id="sym-1435395"></a>

## UE::Geometry::FDynamicMeshSculptLayers::HasValidLayers

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshSculptLayers.h, строка 117 · function

```
bool UE::Geometry::FDynamicMeshSculptLayers::HasValidLayers() const
```

AST · строки 117–120

```
119 Возвращает Layers.Num() == LayerWeights.Num() && Layers.IsValidIndex(ActiveLayer)
```

<a id="sym-1435396"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::FDynamicMeshTriangleAttributeChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 30 · function

```
UE::Geometry::FDynamicMeshTriangleAttributeChange::FDynamicMeshTriangleAttributeChange()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1435397"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::~FDynamicMeshTriangleAttributeChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 33 · prototype

```
UE::Geometry::FDynamicMeshTriangleAttributeChange::~FDynamicMeshTriangleAttributeChange()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435398"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::SaveInitialTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 35 · prototype

```
void UE::Geometry::FDynamicMeshTriangleAttributeChange::SaveInitialTriangle(const FDynamicMeshAttributeBase * Attribute,int TriangleID)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435444)

<a id="sym-1435399"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::StoreAllFinalTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 37 · prototype

```
void UE::Geometry::FDynamicMeshTriangleAttributeChange::StoreAllFinalTriangles(const FDynamicMeshAttributeBase * Attribute,const TArray<int> & TriangleIDs)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435445)

<a id="sym-1435400"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 39 · prototype

```
bool UE::Geometry::FDynamicMeshTriangleAttributeChange::Apply(FDynamicMeshAttributeBase * Attribute,bool bRevert) const
```

[Разбор связанной реализации](symbols-1436.md#sym-1435446)

<a id="sym-1435401"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::TDynamicMeshTriangleAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 69 · function

```
UE::Geometry::TDynamicMeshTriangleAttribute::TDynamicMeshTriangleAttribute()
```

Выполняет присваивание ParentMesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в ParentMesh значение nullptr
```

<a id="sym-1435402"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::TDynamicMeshTriangleAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 75 · function

```
UE::Geometry::TDynamicMeshTriangleAttribute::TDynamicMeshTriangleAttribute(FDynamicMesh3 * ParentMeshIn,bool bAutoInit=true)
```

AST · строки 75–82

```
77 Записывает в ParentMesh значение ParentMeshIn
78 Если (bAutoInit)
80   Вызывает Initialize()
```

<a id="sym-1435403"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::Reparent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 86 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::Reparent(FDynamicMesh3 * ParentMeshIn)
```

Выполняет присваивание ParentMesh из ParentMeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в ParentMesh значение ParentMeshIn
```

<a id="sym-1435404"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::GetParentMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 93 · function

```
const FDynamicMesh3 * UE::Geometry::TDynamicMeshTriangleAttribute::GetParentMesh() const
```

AST · строки 93–93

```
93 Возвращает ParentMesh
```

<a id="sym-1435405"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::GetParentMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 95 · function

```
FDynamicMesh3 * UE::Geometry::TDynamicMeshTriangleAttribute::GetParentMesh()
```

AST · строки 95–95

```
95 Возвращает ParentMesh
```

<a id="sym-1435406"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::MakeNew

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 97 · function

```
FDynamicMeshAttributeBase * UE::Geometry::TDynamicMeshTriangleAttribute::MakeNew(FDynamicMesh3 * ParentMeshIn) const
```

AST · строки 97–102

```
99 Объявляет — TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>* Matching = new TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>(ParentMeshIn);
100 Вызывает Matching->Initialize()
101 Возвращает Matching
```

<a id="sym-1435407"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::MakeCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 104 · function

```
FDynamicMeshAttributeBase * UE::Geometry::TDynamicMeshTriangleAttribute::MakeCopy(FDynamicMesh3 * ParentMeshIn) const
```

AST · строки 104–109

```
106 Объявляет — TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>* ToFill = new TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>(ParentMeshIn);
107 Вызывает ToFill->Copy(*this)
108 Возвращает ToFill
```

<a id="sym-1435408"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 112 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::Copy(const TDynamicMeshTriangleAttribute<AttribValueType,AttribDimension> & Copy)
```

AST · строки 112–116

```
114 Вызывает CopyParentClassData(Copy)
115 Записывает в AttribValues значение Copy.AttribValues
```

<a id="sym-1435409"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::MakeCompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 118 · function

```
FDynamicMeshAttributeBase * UE::Geometry::TDynamicMeshTriangleAttribute::MakeCompactCopy(const FCompactMaps & CompactMaps,FDynamicMesh3 * ParentMeshIn) const
```

AST · строки 118–124

```
120 Объявляет — TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>* ToFill = new TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>(ParentMeshIn);
121 Вызывает ToFill->Initialize()
122 Вызывает ToFill->CompactCopy(CompactMaps, *this)
123 Возвращает ToFill
```

<a id="sym-1435410"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 126 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::CompactInPlace(const FCompactMaps & CompactMaps)
```

AST · строки 126–141

```
128 Цикл — for (int TID = 0, NumTID = CompactMaps.NumTriangleMappings(); TID < NumTID; TID++)
130   Объявляет — const int ToTID = CompactMaps.GetTriangleMapping(TID);
131   Если (ToTID == FCompactMaps::InvalidID)
133     Переходит к следующей итерации — continue;
135   Если (ensure(ToTID <= TID))
137     Вызывает CopyValue(TID, ToTID)
140 Вызывает AttribValues.Resize(ParentMesh->MaxTriangleID() * AttribDimension)
```

<a id="sym-1435411"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::CompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 143 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::CompactCopy(const FCompactMaps & CompactMaps,const TDynamicMeshTriangleAttribute<AttribValueType,AttribDimension> & ToCopy)
```

AST · строки 143–158

```
145 Вызывает CopyParentClassData(ToCopy)
146 Вызывает check(CompactMaps.NumTriangleMappings() <= int(ToCopy.AttribValues.Num() / AttribDimension))
147 Объявляет — AttribValueType Data[AttribDimension];
148 Цикл — for (int TID = 0, NumTID = CompactMaps.NumTriangleMappings(); TID < NumTID; TID++)
150   Объявляет — const int ToTID = CompactMaps.GetTriangleMapping(TID);
151   Если (ToTID == FCompactMaps::InvalidID)
153     Переходит к следующей итерации — continue;
155   Вызывает ToCopy.GetValue(TID, Data)
156   Вызывает SetValue(ToTID, Data)
```

<a id="sym-1435412"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 162 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::Initialize(AttribValueType InitialValue)
```

AST · строки 162–167

```
164 Вызывает check(ParentMesh != nullptr)
165 Вызывает AttribValues.Resize(ParentMesh->MaxTriangleID() * AttribDimension)
166 Вызывает AttribValues.Fill(InitialValue)
```

<a id="sym-1435413"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 169 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::Initialize()
```

AST · строки 169–172

```
171 Вызывает Initialize(GetDefaultAttributeValue())
```

<a id="sym-1435414"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::SetNewValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 174 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::SetNewValue(int NewTriangleID,const AttribValueType * Data)
```

AST · строки 174–181

```
176 Объявляет — int k = NewTriangleID * AttribDimension;
177 Цикл — for (int i = 0; i < AttribDimension; ++i)
179   Вызывает AttribValues.InsertAt(Data[i], k + i)
```

<a id="sym-1435415"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::CopyThroughMapping

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 189 · function

```
bool UE::Geometry::TDynamicMeshTriangleAttribute::CopyThroughMapping(const TDynamicAttributeBase<FDynamicMesh3> * Source,const FMeshIndexMappings & Mapping)
```

AST · строки 189–202

```
191 Объявляет — AttribValueType BufferData[AttribDimension];
192 Объявляет — int BufferSize = sizeof(BufferData);
193 Перебор — for (const TPair<int32, int32>& MapTID : Mapping.GetTriangleMap().GetForwardMap())
195   Если (!ensure(Source->CopyOut(MapTID.Key, BufferData, BufferSize)))
197     Возвращает false
199   Вызывает SetValue(MapTID.Value, BufferData)
201 Возвращает true
```

<a id="sym-1435416"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 204 · function

```
bool UE::Geometry::TDynamicMeshTriangleAttribute::Append(const TDynamicAttributeBase & Source,const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 204–223

```
206 Объявляет — int32 NewMaxID = Info.NumTriangle + Info.TriangleOffset;
207 Если (NewMaxID * AttribDimension > AttribValues.Num())
209   Вызывает AttribValues.SetNum(NewMaxID * AttribDimension)
212 Объявляет — AttribValueType BufferData[AttribDimension];
213 Объявляет — int BufferSize = sizeof(BufferData);
214 Цикл — for (int32 Idx = 0; Idx < Info.NumTriangle; ++Idx)
216   Если (!ensure(Source.CopyOut(Idx, BufferData, BufferSize)))
218     Возвращает false
220   Вызывает SetValue(Idx + Info.TriangleOffset, BufferData)
222 Возвращает true
```

<a id="sym-1435417"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::AppendDefaulted

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 225 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::AppendDefaulted(const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 225–229

```
227 Объявляет — int32 NewMaxID = Info.NumTriangle + Info.TriangleOffset;
228 Вызывает AttribValues.SetMinimumSize(NewMaxID * AttribDimension, GetDefaultAttributeValue())
```

<a id="sym-1435418"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::CopyOut

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 231 · function

```
bool UE::Geometry::TDynamicMeshTriangleAttribute::CopyOut(int RawID,void * Buffer,int BufferSize) const
```

AST · строки 231–244

```
233 Если (sizeof(AttribValueType) * AttribDimension != BufferSize)
235   Возвращает false
237 Объявляет — AttribValueType* BufferData = static_cast<AttribValueType*>(Buffer);
238 Объявляет — int k = RawID * AttribDimension;
239 Цикл — for (int i = 0; i < AttribDimension; ++i)
241   Записывает в BufferData[i] значение AttribValues[k + i]
243 Возвращает true
```

<a id="sym-1435419"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::CopyIn

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 245 · function

```
bool UE::Geometry::TDynamicMeshTriangleAttribute::CopyIn(int RawID,void * Buffer,int BufferSize)
```

AST · строки 245–258

```
247 Если (sizeof(AttribValueType) * AttribDimension != BufferSize)
249   Возвращает false
251 Объявляет — AttribValueType* BufferData = static_cast<AttribValueType*>(Buffer);
252 Объявляет — int k = RawID * AttribDimension;
253 Цикл — for (int i = 0; i < AttribDimension; ++i)
255   Записывает в AttribValues[k + i] значение BufferData[i]
257 Возвращает true
```

<a id="sym-1435420"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 261 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::GetValue(int TriangleID,AttribValueType * Data) const
```

AST · строки 261–268

```
263 Объявляет — int k = TriangleID * AttribDimension;
264 Цикл — for (int i = 0; i < AttribDimension; ++i)
266   Записывает в Data[i] значение AttribValues[k + i]
```

<a id="sym-1435421"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 272 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::GetValue(int TriangleID,AsType & Data) const
```

AST · строки 272–279

```
274 Объявляет — int k = TriangleID * AttribDimension;
275 Цикл — for (int i = 0; i < AttribDimension; ++i)
277   Записывает в Data[i] значение AttribValues[k + i]
```

<a id="sym-1435422"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 283 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::SetValue(int TriangleID,const AttribValueType * Data)
```

AST · строки 283–290

```
285 Объявляет — int k = TriangleID * AttribDimension;
286 Цикл — for (int i = 0; i < AttribDimension; ++i)
288   Записывает в AttribValues[k + i] значение Data[i]
```

<a id="sym-1435423"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 294 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::SetValue(int TriangleID,const AsType & Data)
```

AST · строки 294–301

```
296 Объявляет — int k = TriangleID * AttribDimension;
297 Цикл — for (int i = 0; i < AttribDimension; ++i)
299   Записывает в AttribValues[k + i] значение Data[i]
```

<a id="sym-1435424"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::SetScalarValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 304 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::SetScalarValue(int TriangleID,const AttribValueType & SingleValue)
```

AST · строки 304–311

```
306 Объявляет — int k = TriangleID * AttribDimension;
307 Цикл — for (int i = 0; i < AttribDimension; ++i)
309   Записывает в AttribValues[k + i] значение SingleValue
```

<a id="sym-1435425"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::CopyValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 316 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::CopyValue(int FromTriangleID,int ToTriangleID)
```

AST · строки 316–324

```
318 Объявляет — int kA = FromTriangleID * AttribDimension;
319 Объявляет — int kB = ToTriangleID * AttribDimension;
320 Цикл — for (int i = 0; i < AttribDimension; ++i)
322   Вызывает AttribValues.InsertAt(AttribValues[kA+i], kB+i)
```

<a id="sym-1435426"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::IsBorderEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 328 · function

```
bool UE::Geometry::TDynamicMeshTriangleAttribute::IsBorderEdge(int EdgeID,bool bMeshBoundaryIsBorder=true) const
```

AST · строки 328–345

```
330 Объявляет — FIndex2i EdgeTris = ParentMesh->GetEdgeT(EdgeID);
331 Если (EdgeTris.B == FDynamicMesh3::InvalidID)
333   Возвращает bMeshBoundaryIsBorder
335 Объявляет — int kA = EdgeTris.A * AttribDimension;
336 Объявляет — int kB = EdgeTris.B * AttribDimension;
337 Цикл — for (int i = 0; i < AttribDimension; ++i)
339   Если (AttribValues[kA+i] != AttribValues[kB+i])
341     Возвращает true
344 Возвращает false
```

<a id="sym-1435427"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::NewBlankChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 348 · function

```
TUniquePtr<FDynamicMeshAttributeChangeBase> UE::Geometry::TDynamicMeshTriangleAttribute::NewBlankChange() const
```

AST · строки 348–351

```
350 Возвращает MakeUnique<FDynamicMeshTriangleAttributeChange<AttribValueType, AttribDimension>>()
```

<a id="sym-1435428"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnSplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 357 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnSplitEdge(const DynamicMeshInfo::FEdgeSplitInfo & SplitInfo)
```

AST · строки 357–364

```
359 Вызывает CopyValue(SplitInfo.OriginalTriangles.A, SplitInfo.NewTriangles.A)
360 Если (SplitInfo.OriginalTriangles.B != FDynamicMesh3::InvalidID)
362   Вызывает CopyValue(SplitInfo.OriginalTriangles.B, SplitInfo.NewTriangles.B)
```

<a id="sym-1435429"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnFlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 367 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnFlipEdge(const DynamicMeshInfo::FEdgeFlipInfo & FlipInfo)
```

AST · строки 367–370

```
368 Пустое тело функции.
```

<a id="sym-1435430"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 373 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnCollapseEdge(const DynamicMeshInfo::FEdgeCollapseInfo & CollapseInfo)
```

AST · строки 373–376

```
374 Пустое тело функции.
```

<a id="sym-1435431"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnPokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 379 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnPokeTriangle(const DynamicMeshInfo::FPokeTriangleInfo & PokeInfo)
```

AST · строки 379–383

```
381 Вызывает CopyValue(PokeInfo.OriginalTriangle, PokeInfo.NewTriangles.A)
382 Вызывает CopyValue(PokeInfo.OriginalTriangle, PokeInfo.NewTriangles.B)
```

<a id="sym-1435432"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnMergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 386 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnMergeEdges(const DynamicMeshInfo::FMergeEdgesInfo & MergeInfo)
```

AST · строки 386–389

```
387 Пустое тело функции.
```

<a id="sym-1435433"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnMergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 391 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnMergeVertices(const DynamicMeshInfo::FMergeVerticesInfo & MergeInfo)
```

AST · строки 391–395

```
392 Пустое тело функции.
```

<a id="sym-1435434"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnSplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 398 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnSplitVertex(const DynamicMeshInfo::FVertexSplitInfo & SplitInfo,const TArrayView<const int> & TrianglesToUpdate)
```

AST · строки 398–401

```
399 Пустое тело функции.
```

<a id="sym-1435435"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::GetDefaultAttributeValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 403 · function

```
AttribValueType UE::Geometry::TDynamicMeshTriangleAttribute::GetDefaultAttributeValue()
```

Возвращает результат AttribValueType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает AttribValueType()
```

<a id="sym-1435436"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::ResizeAttribStoreIfNeeded

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 408 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::ResizeAttribStoreIfNeeded(int TriangleID)
```

AST · строки 408–419

```
410 Если (!ensure(TriangleID >= 0))
412   Завершает вызов без значения
414 Объявляет — size_t NeededSize = (((size_t)TriangleID+1) * AttribDimension);
415 Если (NeededSize > AttribValues.Num())
417   Вызывает AttribValues.Resize(NeededSize, GetDefaultAttributeValue())
```

<a id="sym-1435437"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::OnNewTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 421 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::OnNewTriangle(int TriangleID,bool bInserted)
```

AST · строки 421–425

```
423 Вызывает ResizeAttribStoreIfNeeded(TriangleID)
424 Вызывает SetScalarValue(TriangleID, GetDefaultAttributeValue())
```

<a id="sym-1435438"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 431 · function

```
bool UE::Geometry::TDynamicMeshTriangleAttribute::IsSameAs(const TDynamicMeshTriangleAttribute<AttribValueType,AttribDimension> & Other,bool bIgnoreDataLayout) const
```

AST · строки 431–479

```
433 Если (!bIgnoreDataLayout)
435   Если (AttribValues.Num() != Other.AttribValues.Num())
437     Возвращает false
440   Цикл — for (int Idx = 0, NumValues = AttribValues.Num(); Idx < NumValues; Idx++)
442     Если (AttribValues[Idx] != Other.AttribValues[Idx])
444       Возвращает false
448 Иначе
450   Объявляет — FRefCountVector::IndexIterator ItTid = ParentMesh->GetTrianglesRefCounts().BeginIndices();
451   Объявляет — const FRefCountVector::IndexIterator ItTidEnd = ParentMesh->GetTrianglesRefCounts().EndIndices();
452   Объявляет — FRefCountVector::IndexIterator ItTidOther = Other.ParentMesh->GetTrianglesRefCounts().BeginIndices();
453   Объявляет — const FRefCountVector::IndexIterator ItTidEndOther = Other.ParentMesh->GetTrianglesRefCounts().EndIndices();
455   Цикл с условием — while (ItTid != ItTidEnd && ItTidOther != ItTidEndOther)
457     Цикл — for (int32 i = 0; i < AttribDimension; ++i)
459       Объявляет — const AttribValueType AttribValue = AttribValues[*ItTid * AttribDimension + i];
460       Объявляет — const AttribValueType AttribValueOther = Other.AttribValues[*ItTidOther * AttribDimension + i];
461       Если (AttribValue != AttribValueOther)
464         Возвращает false
467     Операция — ++ItTid
468     Операция — ++ItTidOther
471   Если (ItTid != ItTidEnd || ItTidOther != ItTidEndOther)
474     Возвращает false
478 Возвращает true
```

<a id="sym-1435439"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 487 · function

```
bool UE::Geometry::TDynamicMeshTriangleAttribute::CheckValidity(bool bAllowNonmanifold,EValidityCheckFailMode FailMode) const
```

AST · строки 487–506

```
490 Если (!ParentMesh || ParentMesh->MaxTriangleID() < 0 || static_cast<size_t>(ParentMesh->MaxTriangleID())*AttribDimension > AttribValues.Num())
492   Выбор ветви — switch (FailMode)
494     Ветка EValidityCheckFailMode::Check
495       Вызывает check(false)
496       Возвращает false
497     Ветка EValidityCheckFailMode::Ensure
498       Вызывает ensure(false)
499       Возвращает false
500     Ветка default
501       Возвращает false
505 Возвращает true
```

<a id="sym-1435440"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 515 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,TDynamicMeshTriangleAttribute<AttribValueType,AttribDimension> & Attr)
```

Границы Ctags · строки 515–519

```
517 Вызывает Attr.Serialize(Ar, nullptr, false)
518 Возвращает Ar
```

<a id="sym-1435441"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 528 · function

```
void UE::Geometry::TDynamicMeshTriangleAttribute::Serialize(FArchive & Ar,const FCompactMaps * CompactMaps,bool bUseCompression)
```

AST · строки 528–578

```
530 Вызывает Super::Serialize(Ar)
532 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
533 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::DynamicMeshCompactedSerialization)
535   Операция — Ar << AttribValues
537 Иначе
539   Объявляет — auto SerializeVector = [](FArchive& Ar, auto& Vector, bool bUseCompression) { if (bUseCompression) { Vector.template Serialize<true, true>(Ar); } else { Vector.template Serialize<true, false>(Ar); } };
551   Операция — Ar << bUseCompression
553   Если (CompactMaps == nullptr || !CompactMaps->TriangleMapIsSet())
555     Вызывает SerializeVector(Ar, AttribValues, bUseCompression)
557   Иначе
559     Объявляет — TDynamicVector<AttribValueType> AttribValuesCompact;
560     Вызывает AttribValuesCompact.SetNum(ParentMesh->TriangleCount() * AttribDimension)
562     Объявляет — int32 TidCompact = 0;
563     Цикл — for (int32 Tid = 0, Num = AttribValues.Num() / AttribDimension; Tid < Num; ++Tid)
565       Объявляет — const int32 TidMapping = CompactMaps->GetTriangleMapping(Tid);
566       Если (TidMapping != FCompactMaps::InvalidID)
568         Цикл — for (int32 i = 0; i < AttribDimension; ++i)
570           Записывает в AttribValuesCompact[TidCompact++] значение AttribValues[Tid * AttribDimension + i]
575     Вызывает SerializeVector(Ar, AttribValuesCompact, bUseCompression)
```

<a id="sym-1435442"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::Serialize::__anon97c15b7d0102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 540 · function

```
UE::Geometry::TDynamicMeshTriangleAttribute::Serialize::__anon97c15b7d0102(FArchive& Ar, auto& Vector, bool bUseCompression)
```

Лямбда AST · строки 540–549

```
539 Захват лямбды — []
541 Если (bUseCompression)
543   Вызывает Vector.template Serialize<true, true>(Ar)
545 Иначе
547   Вызывает Vector.template Serialize<true, false>(Ar)
```

<a id="sym-1435443"></a>

## UE::Geometry::TDynamicMeshTriangleAttribute::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 580 · function

```
SIZE_T UE::Geometry::TDynamicMeshTriangleAttribute::GetByteCount() const
```

Возвращает результат AttribValues.GetByteCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–583

```
582 Возвращает AttribValues.GetByteCount()
```

<a id="sym-1435444"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::SaveInitialTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 589 · function

```
void UE::Geometry::FDynamicMeshTriangleAttributeChange::SaveInitialTriangle(const FDynamicMeshAttributeBase * Attribute,int TriangleID)
```

AST · строки 589–595

```
591 Объявляет — FChangeTriangleAttribute& Change = OldTriangleAttributes.Emplace_GetRef();
592 Записывает в Change.TriangleID значение TriangleID
593 Объявляет — const TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>* AttribCast = static_cast<const TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>*>(Attribute);
594 Вызывает AttribCast->GetValue(TriangleID, Change.Data)
```

<a id="sym-1435445"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::StoreAllFinalTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 598 · function

```
void UE::Geometry::FDynamicMeshTriangleAttributeChange::StoreAllFinalTriangles(const FDynamicMeshAttributeBase * Attribute,const TArray<int> & TriangleIDs)
```

AST · строки 598–608

```
600 Объявляет — const TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>* AttribCast = static_cast<const TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>*>(Attribute);
601 Вызывает NewTriangleAttributes.Reserve(NewTriangleAttributes.Num() + TriangleIDs.Num())
602 Перебор — for (int TriangleID : TriangleIDs)
604   Объявляет — FChangeTriangleAttribute& Change = NewTriangleAttributes.Emplace_GetRef();
605   Записывает в Change.TriangleID значение TriangleID
606   Вызывает AttribCast->GetValue(TriangleID, Change.Data)
```

<a id="sym-1435446"></a>

## UE::Geometry::FDynamicMeshTriangleAttributeChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 611 · function

```
bool UE::Geometry::FDynamicMeshTriangleAttributeChange::Apply(FDynamicMeshAttributeBase * Attribute,bool bRevert) const
```

AST · строки 611–625

```
613 Объявляет — TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>* AttribCast = static_cast<TDynamicMeshTriangleAttribute<AttribValueType, AttribDimension>*>(Attribute);
614 Объявляет — const TArray<FChangeTriangleAttribute> *Changes = bRevert ? &OldTriangleAttributes : &NewTriangleAttributes;
615 Перебор — for (const FChangeTriangleAttribute& Change : *Changes)
617   Объявляет — bool bIsTriangle = AttribCast->GetParentMesh()->IsTriangle(Change.TriangleID);
618   Вызывает checkSlow(bIsTriangle)
619   Если (bIsTriangle)
621     Вызывает AttribCast->SetValue(Change.TriangleID, Change.Data)
624 Возвращает true
```

<a id="sym-1435447"></a>

## UE::Geometry::TDynamicMeshScalarTriangleAttribute::TDynamicMeshScalarTriangleAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 642 · function

```
UE::Geometry::TDynamicMeshScalarTriangleAttribute::TDynamicMeshScalarTriangleAttribute()
```

AST · строки 642–644

```
642 Инициализирует — : BaseType()
643 Пустое тело функции.
```

<a id="sym-1435448"></a>

## UE::Geometry::TDynamicMeshScalarTriangleAttribute::TDynamicMeshScalarTriangleAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 646 · function

```
UE::Geometry::TDynamicMeshScalarTriangleAttribute::TDynamicMeshScalarTriangleAttribute(FDynamicMesh3 * ParentMeshIn)
```

AST · строки 646–648

```
646 Инициализирует — : BaseType(ParentMeshIn)
647 Пустое тело функции.
```

<a id="sym-1435449"></a>

## UE::Geometry::TDynamicMeshScalarTriangleAttribute::SetNewValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 650 · function

```
void UE::Geometry::TDynamicMeshScalarTriangleAttribute::SetNewValue(int NewTriangleID,RealType Value)
```

Передаёт управление this->AttribValues.InsertAt с аргументами Value, NewTriangleID. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает this->AttribValues.InsertAt(Value, NewTriangleID)
```

<a id="sym-1435450"></a>

## UE::Geometry::TDynamicMeshScalarTriangleAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 655 · function

```
RealType UE::Geometry::TDynamicMeshScalarTriangleAttribute::GetValue(int TriangleID) const
```

Возвращает результат индексирования this->AttribValues значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа this->AttribValues.

AST · строки 655–658

```
657 Возвращает this->AttribValues[TriangleID]
```

<a id="sym-1435451"></a>

## UE::Geometry::TDynamicMeshScalarTriangleAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 660 · function

```
void UE::Geometry::TDynamicMeshScalarTriangleAttribute::SetValue(int TriangleID,RealType Value)
```

AST · строки 660–663

```
662 Записывает в this->AttribValues[TriangleID] значение Value
```

<a id="sym-1435452"></a>

## UE::Geometry::TDynamicMeshSingleTriangleAttribute::TDynamicMeshSingleTriangleAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 672 · prototype

```
UE::Geometry::TDynamicMeshSingleTriangleAttribute::TDynamicMeshSingleTriangleAttribute()
```

Явное объявление · строки 672–672

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435453"></a>

## UE::Geometry::TDynamicMeshSingleTriangleAttribute::TDynamicMeshSingleTriangleAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 674 · function

```
UE::Geometry::TDynamicMeshSingleTriangleAttribute::TDynamicMeshSingleTriangleAttribute(FDynamicMesh3 * ParentMeshIn,bool bAutoInit=true)
```

AST · строки 674–676

```
675 Инициализирует — : BaseType(ParentMeshIn, bAutoInit)
676 Пустое тело функции.
```

<a id="sym-1435454"></a>

## UE::Geometry::TDynamicMeshSingleTriangleAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 678 · function

```
AttribValueType UE::Geometry::TDynamicMeshSingleTriangleAttribute::GetValue(int TriangleID) const
```

Возвращает результат индексирования this->AttribValues значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа this->AttribValues.

AST · строки 678–681

```
680 Возвращает this->AttribValues[TriangleID]
```

<a id="sym-1435455"></a>

## UE::Geometry::TDynamicMeshSingleTriangleAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMeshTriangleAttribute.h, строка 683 · function

```
void UE::Geometry::TDynamicMeshSingleTriangleAttribute::SetValue(int TriangleID,const AttribValueType & Value)
```

AST · строки 683–686

```
685 Записывает в this->AttribValues[TriangleID] значение Value
```

<a id="sym-1435456"></a>

## UE::Geometry::TDynamicPointSet3::SetExternallyManagedAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 63 · function

```
void UE::Geometry::TDynamicPointSet3::SetExternallyManagedAttributes(TDynamicAttributeSetBase<TDynamicPointSet3<RealType>> * AttributeSet)
```

Выполняет присваивание BaseAttributeSet из AttributeSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в BaseAttributeSet значение AttributeSet
```

<a id="sym-1435457"></a>

## UE::Geometry::TDynamicPointSet3::GetBaseAttributeSet

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 68 · function

```
TDynamicAttributeSetBase<TDynamicPointSet3<RealType>> * UE::Geometry::TDynamicPointSet3::GetBaseAttributeSet() const
```

AST · строки 68–71

```
70 Возвращает BaseAttributeSet
```

<a id="sym-1435458"></a>

## UE::Geometry::TDynamicPointSet3::VertexCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 81 · function

```
int UE::Geometry::TDynamicPointSet3::VertexCount() const
```

AST · строки 81–84

```
83 Возвращает (int)VertexRefCounts.GetCount()
```

<a id="sym-1435459"></a>

## UE::Geometry::TDynamicPointSet3::MaxVertexID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 87 · function

```
int UE::Geometry::TDynamicPointSet3::MaxVertexID() const
```

AST · строки 87–90

```
89 Возвращает (int)VertexRefCounts.GetMaxIndex()
```

<a id="sym-1435460"></a>

## UE::Geometry::TDynamicPointSet3::IsVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 94 · function

```
bool UE::Geometry::TDynamicPointSet3::IsVertex(int VertexID) const
```

Возвращает результат VertexRefCounts.IsValid с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает VertexRefCounts.IsValid(VertexID)
```

<a id="sym-1435461"></a>

## UE::Geometry::TDynamicPointSet3::Clear

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 107 · function

```
void UE::Geometry::TDynamicPointSet3::Clear()
```

AST · строки 107–112

```
109 Вызывает Vertices.Clear()
110 Записывает в VertexRefCounts значение FRefCountVector()
111 Записывает в BaseAttributeSet значение nullptr
```

<a id="sym-1435462"></a>

## UE::Geometry::TDynamicPointSet3::AppendVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 116 · function

```
int UE::Geometry::TDynamicPointSet3::AppendVertex(const TVector<RealType> & Position)
```

AST · строки 116–130

```
118 Объявляет — int vid = VertexRefCounts.Allocate();
119 Объявляет — int i = 3 * vid;
120 Вызывает Vertices.InsertAt(Position[2], i + 2)
121 Вызывает Vertices.InsertAt(Position[1], i + 1)
122 Вызывает Vertices.InsertAt(Position[0], i)
124 Если (GetBaseAttributeSet() != nullptr)
126   Вызывает GetBaseAttributeSet()->OnNewVertex(vid, false)
129 Возвращает vid
```

<a id="sym-1435463"></a>

## UE::Geometry::TDynamicPointSet3::BeginUnsafeVerticesInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 133 · function

```
void UE::Geometry::TDynamicPointSet3::BeginUnsafeVerticesInsert()
```

AST · строки 133–136

```
134 Пустое тело функции.
```

<a id="sym-1435464"></a>

## UE::Geometry::TDynamicPointSet3::EndUnsafeVerticesInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 139 · function

```
void UE::Geometry::TDynamicPointSet3::EndUnsafeVerticesInsert()
```

Передаёт управление VertexRefCounts.RebuildFreeList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает VertexRefCounts.RebuildFreeList()
```

<a id="sym-1435465"></a>

## UE::Geometry::TDynamicPointSet3::InsertVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 149 · function

```
EMeshResult UE::Geometry::TDynamicPointSet3::InsertVertex(int VertexID,const TVector<RealType> & Position,bool bUnsafe=false)
```

AST · строки 149–173

```
151 Если (VertexRefCounts.IsValid(VertexID))
153   Возвращает EMeshResult::Failed_VertexAlreadyExists
156 Объявляет — bool bOK = (bUnsafe) ? VertexRefCounts.AllocateAtUnsafe(VertexID) : VertexRefCounts.AllocateAt(VertexID);
157 Если (bOK == false)
159   Возвращает EMeshResult::Failed_CannotAllocateVertex
162 Объявляет — int i = 3 * VertexID;
163 Вызывает Vertices.InsertAt(Position[2], i + 2)
164 Вызывает Vertices.InsertAt(Position[1], i + 1)
165 Вызывает Vertices.InsertAt(Position[0], i)
167 Если (GetBaseAttributeSet() != nullptr)
169   Вызывает GetBaseAttributeSet()->OnNewVertex(VertexID, true)
172 Возвращает EMeshResult::Ok
```

<a id="sym-1435466"></a>

## UE::Geometry::TDynamicPointSet3::GetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 183 · function

```
TVector<RealType> UE::Geometry::TDynamicPointSet3::GetVertex(int VertexID) const
```

AST · строки 183–188

```
185 Вызывает check(IsVertex(VertexID))
186 Объявляет — int i = 3 * VertexID;
187 Возвращает TVector<RealType>(Vertices[i], Vertices[i + 1], Vertices[i + 2])
```

<a id="sym-1435467"></a>

## UE::Geometry::TDynamicPointSet3::SetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 191 · function

```
void UE::Geometry::TDynamicPointSet3::SetVertex(int VertexID,const TVector<RealType> & vNewPos)
```

AST · строки 191–199

```
194 Вызывает check(IsVertex(VertexID))
195 Объявляет — int i = 3 * VertexID;
196 Записывает в Vertices[i] значение vNewPos.X
197 Записывает в Vertices[i + 1] значение vNewPos.Y
198 Записывает в Vertices[i + 2] значение vNewPos.Z
```

<a id="sym-1435468"></a>

## UE::Geometry::TDynamicPointSet3::VertexIndicesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 208 · function

```
FRefCountVector::IndexEnumerable UE::Geometry::TDynamicPointSet3::VertexIndicesItr() const
```

Возвращает результат VertexRefCounts.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает VertexRefCounts.Indices()
```

<a id="sym-1435469"></a>

## UE::Geometry::TDynamicPointSet3::VerticesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 214 · function

```
FRefCountVector::MappedEnumerable<TVector<RealType>> UE::Geometry::TDynamicPointSet3::VerticesItr() const
```

AST · строки 214–220

```
216 Возвращает VertexRefCounts.MappedIndices<TVector<RealType>>([this](int VertexID) { int i = 3 * VertexID; return TVector<RealType>(Vertices[i], Vertices[i + 1], Vertices[i + 2]); })
```

<a id="sym-1435470"></a>

## UE::Geometry::TDynamicPointSet3::VerticesItr::__anon1234bc2f0102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 216 · function

```
UE::Geometry::TDynamicPointSet3::VerticesItr::__anon1234bc2f0102(int VertexID)
```

Лямбда AST · строки 216–219

```
216 Захват лямбды — [this]
217 Объявляет — int i = 3 * VertexID;
218 Возвращает TVector<RealType>(Vertices[i], Vertices[i + 1], Vertices[i + 2])
```

<a id="sym-1435471"></a>

## UE::Geometry::TDynamicPointSet3::IsCompact

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 226 · function

```
bool UE::Geometry::TDynamicPointSet3::IsCompact() const
```

Возвращает результат VertexRefCounts.IsDense без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает VertexRefCounts.IsDense()
```

<a id="sym-1435472"></a>

## UE::Geometry::TDynamicPointSet3::CompactMetric

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 232 · function

```
RealType UE::Geometry::TDynamicPointSet3::CompactMetric() const
```

AST · строки 232–235

```
234 Возвращает ((RealType)VertexCount() / (RealType)MaxVertexID())
```

<a id="sym-1435473"></a>

## UE::Geometry::TDynamicPointSet3::GetBounds

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 243 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TDynamicPointSet3::GetBounds() const
```

AST · строки 243–252

```
245 Объявляет — TAxisAlignedBox3<RealType> Box = TAxisAlignedBox3<RealType>::Empty();
246 Перебор — for (int vi : VertexIndicesItr())
248   Объявляет — int k = 3 * vi;
249   Вызывает Box.Contain( TVector<RealType>(Vertices[k], Vertices[k + 1], Vertices[k + 2]) )
251 Возвращает Box
```

<a id="sym-1435474"></a>

## UE::Geometry::TDynamicPointSet3::GetVerticesBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 260 · function

```
const TDynamicVector<double> & UE::Geometry::TDynamicPointSet3::GetVerticesBuffer()
```

Границы Ctags · строки 260–263

```
262 Возвращает Vertices
```

<a id="sym-1435475"></a>

## UE::Geometry::TDynamicPointSet3::GetVerticesRefCounts

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 264 · function

```
const FRefCountVector & UE::Geometry::TDynamicPointSet3::GetVerticesRefCounts()
```

Границы Ctags · строки 264–267

```
266 Возвращает VertexRefCounts
```

<a id="sym-1435476"></a>

## UE::Geometry::TDynamicPointSet3::RemoveVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicPointSet3.h, строка 282 · function

```
EMeshResult UE::Geometry::TDynamicPointSet3::RemoveVertex(int VertexID)
```

AST · строки 282–297

```
284 Если (VertexRefCounts.IsValid(VertexID) == false)
286   Возвращает EMeshResult::Failed_NotAVertex
288 Вызывает VertexRefCounts.Decrement(VertexID)
289 Вызывает check(VertexRefCounts.IsValid(VertexID) == false)
291 Если (GetBaseAttributeSet() != nullptr)
293   Вызывает GetBaseAttributeSet()->OnRemoveVertex(VertexID)
296 Возвращает EMeshResult::Ok
```

<a id="sym-1435477"></a>

## UE::Geometry::TDynamicVertexAttributeChange::TDynamicVertexAttributeChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 30 · function

```
UE::Geometry::TDynamicVertexAttributeChange::TDynamicVertexAttributeChange()
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1435478"></a>

## UE::Geometry::TDynamicVertexAttributeChange::~TDynamicVertexAttributeChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 33 · prototype

```
UE::Geometry::TDynamicVertexAttributeChange::~TDynamicVertexAttributeChange()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435479"></a>

## UE::Geometry::TDynamicVertexAttributeChange::SaveInitialVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 35 · prototype

```
void UE::Geometry::TDynamicVertexAttributeChange::SaveInitialVertex(const TDynamicAttributeBase<ParentType> * Attribute,int VertexID)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435526)

<a id="sym-1435480"></a>

## UE::Geometry::TDynamicVertexAttributeChange::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 37 · prototype

```
void UE::Geometry::TDynamicVertexAttributeChange::StoreAllFinalVertices(const TDynamicAttributeBase<ParentType> * Attribute,const TSet<int> & VertexIDs)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435527)

<a id="sym-1435481"></a>

## UE::Geometry::TDynamicVertexAttributeChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 39 · prototype

```
bool UE::Geometry::TDynamicVertexAttributeChange::Apply(TDynamicAttributeBase<ParentType> * Attribute,bool bRevert) const
```

[Разбор связанной реализации](symbols-1436.md#sym-1435528)

<a id="sym-1435482"></a>

## UE::Geometry::TDynamicVertexAttribute::TDynamicVertexAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 63 · function

```
UE::Geometry::TDynamicVertexAttribute::TDynamicVertexAttribute()
```

AST · строки 63–65

```
63 Инициализирует — : Parent(nullptr)
64 Пустое тело функции.
```

<a id="sym-1435483"></a>

## UE::Geometry::TDynamicVertexAttribute::TDynamicVertexAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 68 · function

```
UE::Geometry::TDynamicVertexAttribute::TDynamicVertexAttribute(ParentType * ParentIn,bool bAutoInit=true)
```

AST · строки 68–74

```
68 Инициализирует — : Parent(ParentIn)
70 Если (bAutoInit)
72   Вызывает Initialize()
```

<a id="sym-1435484"></a>

## UE::Geometry::TDynamicVertexAttribute::~TDynamicVertexAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 76 · prototype

```
UE::Geometry::TDynamicVertexAttribute::~TDynamicVertexAttribute()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435485"></a>

## UE::Geometry::TDynamicVertexAttribute::GetParent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 79 · function

```
const ParentType * UE::Geometry::TDynamicVertexAttribute::GetParent() const
```

AST · строки 79–79

```
79 Возвращает Parent
```

<a id="sym-1435486"></a>

## UE::Geometry::TDynamicVertexAttribute::GetParent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 81 · function

```
ParentType * UE::Geometry::TDynamicVertexAttribute::GetParent()
```

AST · строки 81–81

```
81 Возвращает Parent
```

<a id="sym-1435487"></a>

## UE::Geometry::TDynamicVertexAttribute::Reparent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 83 · function

```
void UE::Geometry::TDynamicVertexAttribute::Reparent(ParentType * NewParent)
```

Выполняет присваивание Parent из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в Parent значение NewParent
```

<a id="sym-1435488"></a>

## UE::Geometry::TDynamicVertexAttribute::MakeNew

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 85 · function

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicVertexAttribute::MakeNew(ParentType * ParentIn) const
```

AST · строки 85–90

```
87 Объявляет — TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>* Matching = new TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>(ParentIn);
88 Вызывает Matching->Initialize()
89 Возвращает Matching
```

<a id="sym-1435489"></a>

## UE::Geometry::TDynamicVertexAttribute::MakeCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 91 · function

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicVertexAttribute::MakeCopy(ParentType * ParentIn) const
```

AST · строки 91–96

```
93 Объявляет — TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>* ToFill = new TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>(ParentIn);
94 Вызывает ToFill->Copy(*this)
95 Возвращает ToFill
```

<a id="sym-1435490"></a>

## UE::Geometry::TDynamicVertexAttribute::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 99 · function

```
void UE::Geometry::TDynamicVertexAttribute::Copy(const TDynamicVertexAttribute<AttribValueType,AttribDimension,ParentType> & Copy)
```

AST · строки 99–103

```
101 Вызывает TDynamicAttributeBase<ParentType>::CopyParentClassData(Copy)
102 Записывает в AttribValues значение Copy.AttribValues
```

<a id="sym-1435491"></a>

## UE::Geometry::TDynamicVertexAttribute::MakeCompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 105 · function

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicVertexAttribute::MakeCompactCopy(const FCompactMaps & CompactMaps,ParentType * ParentTypeIn) const
```

AST · строки 105–111

```
107 Объявляет — TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>* ToFill = new TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>(ParentTypeIn);
108 Вызывает ToFill->Initialize()
109 Вызывает ToFill->CompactCopy(CompactMaps, *this)
110 Возвращает ToFill
```

<a id="sym-1435492"></a>

## UE::Geometry::TDynamicVertexAttribute::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 113 · function

```
void UE::Geometry::TDynamicVertexAttribute::CompactInPlace(const FCompactMaps & CompactMaps)
```

AST · строки 113–128

```
115 Цикл — for (int VID = 0, NumVID = CompactMaps.NumVertexMappings(); VID < NumVID; VID++)
117   Объявляет — const int ToVID = CompactMaps.GetVertexMapping(VID);
118   Если (ToVID == FCompactMaps::InvalidID)
120     Переходит к следующей итерации — continue;
122   Если (ensure(ToVID <= VID))
124     Вызывает CopyValue(VID, ToVID)
127 Вызывает AttribValues.Resize(Parent->MaxVertexID() * AttribDimension)
```

<a id="sym-1435493"></a>

## UE::Geometry::TDynamicVertexAttribute::CompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 130 · function

```
void UE::Geometry::TDynamicVertexAttribute::CompactCopy(const FCompactMaps & CompactMaps,const TDynamicVertexAttribute<AttribValueType,AttribDimension,ParentType> & ToCopy)
```

AST · строки 130–146

```
132 Вызывает TDynamicAttributeBase<ParentType>::CopyParentClassData(ToCopy)
133 Вызывает check(CompactMaps.NumVertexMappings() <= int(ToCopy.AttribValues.Num() / AttribDimension))
135 Объявляет — AttribValueType Data[AttribDimension];
136 Цикл — for (int VID = 0, NumVID = CompactMaps.NumVertexMappings(); VID < NumVID; VID++)
138   Объявляет — int ToVID = CompactMaps.GetVertexMapping(VID);
139   Если (ToVID == FCompactMaps::InvalidID)
141     Переходит к следующей итерации — continue;
143   Вызывает ToCopy.GetValue(VID, Data)
144   Вызывает SetValue(ToVID, Data)
```

<a id="sym-1435494"></a>

## UE::Geometry::TDynamicVertexAttribute::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 149 · function

```
void UE::Geometry::TDynamicVertexAttribute::Initialize(AttribValueType InitialValue=(AttribValueType)0)
```

AST · строки 149–154

```
151 Вызывает check(Parent != nullptr)
152 Вызывает AttribValues.Resize(Parent->MaxVertexID() * AttribDimension)
153 Вызывает AttribValues.Fill(InitialValue)
```

<a id="sym-1435495"></a>

## UE::Geometry::TDynamicVertexAttribute::SetNewValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 156 · function

```
void UE::Geometry::TDynamicVertexAttribute::SetNewValue(int NewVertexID,const AttribValueType * Data)
```

AST · строки 156–163

```
158 Объявляет — int k = NewVertexID * AttribDimension;
159 Цикл — for (int i = 0; i < AttribDimension; ++i)
161   Вызывает AttribValues.InsertAt(Data[i], k + i)
```

<a id="sym-1435496"></a>

## UE::Geometry::TDynamicVertexAttribute::CopyThroughMapping

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 171 · function

```
bool UE::Geometry::TDynamicVertexAttribute::CopyThroughMapping(const TDynamicAttributeBase<ParentType> * Source,const FMeshIndexMappings & Mapping)
```

AST · строки 171–184

```
173 Объявляет — AttribValueType BufferData[AttribDimension];
174 Объявляет — int BufferSize = sizeof(BufferData);
175 Перебор — for (const TPair<int32, int32>& MapVID : Mapping.GetVertexMap().GetForwardMap())
177   Если (!ensure(Source->CopyOut(MapVID.Key, BufferData, BufferSize)))
179     Возвращает false
181   Вызывает SetValue(MapVID.Value, BufferData)
183 Возвращает true
```

<a id="sym-1435497"></a>

## UE::Geometry::TDynamicVertexAttribute::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 186 · function

```
bool UE::Geometry::TDynamicVertexAttribute::Append(const TDynamicAttributeBase<ParentType> & Source,const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 186–205

```
188 Объявляет — AttribValueType BufferData[AttribDimension];
189 Объявляет — int BufferSize = sizeof(BufferData);
191 Объявляет — int32 NewMaxID = Info.NumVertex + Info.VertexOffset;
192 Если (NewMaxID * AttribDimension > AttribValues.Num())
194   Вызывает AttribValues.SetNum(NewMaxID * AttribDimension)
196 Цикл — for (int32 Idx = 0; Idx < Info.NumVertex; ++Idx)
198   Если (!ensure(Source.CopyOut(Idx, BufferData, BufferSize)))
200     Возвращает false
202   Вызывает SetValue(Idx + Info.VertexOffset, BufferData)
204 Возвращает true
```

<a id="sym-1435498"></a>

## UE::Geometry::TDynamicVertexAttribute::AppendDefaulted

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 207 · function

```
void UE::Geometry::TDynamicVertexAttribute::AppendDefaulted(const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 207–210

```
209 Вызывает AttribValues.SetMinimumSize((Info.NumVertex + Info.VertexOffset) * AttribDimension, GetDefaultAttributeValue())
```

<a id="sym-1435499"></a>

## UE::Geometry::TDynamicVertexAttribute::CopyOut

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 212 · function

```
bool UE::Geometry::TDynamicVertexAttribute::CopyOut(int RawID,void * Buffer,int BufferSize) const
```

AST · строки 212–225

```
214 Если (sizeof(AttribValueType)*AttribDimension != BufferSize)
216   Возвращает false
218 Объявляет — AttribValueType* BufferData = static_cast<AttribValueType*>(Buffer);
219 Объявляет — int k = RawID * AttribDimension;
220 Цикл — for (int i = 0; i < AttribDimension; ++i)
222   Записывает в BufferData[i] значение AttribValues[k + i]
224 Возвращает true
```

<a id="sym-1435500"></a>

## UE::Geometry::TDynamicVertexAttribute::CopyIn

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 226 · function

```
bool UE::Geometry::TDynamicVertexAttribute::CopyIn(int RawID,void * Buffer,int BufferSize)
```

AST · строки 226–239

```
228 Если (sizeof(AttribValueType) * AttribDimension != BufferSize)
230   Возвращает false
232 Объявляет — AttribValueType* BufferData = static_cast<AttribValueType*>(Buffer);
233 Объявляет — int k = RawID * AttribDimension;
234 Цикл — for (int i = 0; i < AttribDimension; ++i)
236   Записывает в AttribValues[k + i] значение BufferData[i]
238 Возвращает true
```

<a id="sym-1435501"></a>

## UE::Geometry::TDynamicVertexAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 242 · function

```
void UE::Geometry::TDynamicVertexAttribute::GetValue(int VertexID,AttribValueType * Data) const
```

AST · строки 242–249

```
244 Объявляет — int k = VertexID * AttribDimension;
245 Цикл — for (int i = 0; i < AttribDimension; ++i)
247   Записывает в Data[i] значение AttribValues[k + i]
```

<a id="sym-1435502"></a>

## UE::Geometry::TDynamicVertexAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 253 · function

```
void UE::Geometry::TDynamicVertexAttribute::GetValue(int VertexID,AsType & Data) const
```

AST · строки 253–260

```
255 Объявляет — int k = VertexID * AttribDimension;
256 Цикл — for (int i = 0; i < AttribDimension; ++i)
258   Записывает в Data[i] значение AttribValues[k + i]
```

<a id="sym-1435503"></a>

## UE::Geometry::TDynamicVertexAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 264 · function

```
void UE::Geometry::TDynamicVertexAttribute::SetValue(int VertexID,const AttribValueType * Data)
```

AST · строки 264–271

```
266 Объявляет — int k = VertexID * AttribDimension;
267 Цикл — for (int i = 0; i < AttribDimension; ++i)
269   Записывает в AttribValues[k + i] значение Data[i]
```

<a id="sym-1435504"></a>

## UE::Geometry::TDynamicVertexAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 275 · function

```
void UE::Geometry::TDynamicVertexAttribute::SetValue(int VertexID,const AsType & Data)
```

AST · строки 275–282

```
277 Объявляет — int k = VertexID * AttribDimension;
278 Цикл — for (int i = 0; i < AttribDimension; ++i)
280   Записывает в AttribValues[k + i] значение Data[i]
```

<a id="sym-1435505"></a>

## UE::Geometry::TDynamicVertexAttribute::SetScalarValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 285 · function

```
void UE::Geometry::TDynamicVertexAttribute::SetScalarValue(int32 VertexID,const AttribValueType & SingleValue)
```

AST · строки 285–292

```
287 Объявляет — int k = VertexID * AttribDimension;
288 Цикл — for (int i = 0; i < AttribDimension; ++i)
290   Записывает в AttribValues[k + i] значение SingleValue
```

<a id="sym-1435506"></a>

## UE::Geometry::TDynamicVertexAttribute::CopyValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 297 · function

```
void UE::Geometry::TDynamicVertexAttribute::CopyValue(int FromVertexID,int ToVertexID)
```

AST · строки 297–305

```
299 Объявляет — int kA = FromVertexID * AttribDimension;
300 Объявляет — int kB = ToVertexID * AttribDimension;
301 Цикл — for (int i = 0; i < AttribDimension; ++i)
303   Вызывает AttribValues.InsertAt(AttribValues[kA+i], kB+i)
```

<a id="sym-1435507"></a>

## UE::Geometry::TDynamicVertexAttribute::OnSplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 311 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnSplitEdge(const FDynamicMesh3::FEdgeSplitInfo & SplitInfo)
```

AST · строки 311–315

```
313 Вызывает ResizeAttribStoreIfNeeded(SplitInfo.NewVertex)
314 Вызывает SetAttributeFromLerp(SplitInfo.NewVertex, SplitInfo.OriginalVertices.A, SplitInfo.OriginalVertices.B, SplitInfo.SplitT)
```

<a id="sym-1435508"></a>

## UE::Geometry::TDynamicVertexAttribute::OnFlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 318 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnFlipEdge(const FDynamicMesh3::FEdgeFlipInfo & FlipInfo)
```

AST · строки 318–321

```
319 Пустое тело функции.
```

<a id="sym-1435509"></a>

## UE::Geometry::TDynamicVertexAttribute::OnCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 324 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnCollapseEdge(const FDynamicMesh3::FEdgeCollapseInfo & CollapseInfo)
```

Передаёт управление SetAttributeFromLerp с аргументами CollapseInfo.KeptVertex, CollapseInfo.KeptVertex, CollapseInfo.RemovedVertex, CollapseInfo.CollapseT. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает SetAttributeFromLerp(CollapseInfo.KeptVertex, CollapseInfo.KeptVertex, CollapseInfo.RemovedVertex, CollapseInfo.CollapseT)
```

<a id="sym-1435510"></a>

## UE::Geometry::TDynamicVertexAttribute::GetDefaultAttributeValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 329 · function

```
AttribValueType UE::Geometry::TDynamicVertexAttribute::GetDefaultAttributeValue()
```

AST · строки 329–332

```
331 Возвращает (AttribValueType)0
```

<a id="sym-1435511"></a>

## UE::Geometry::TDynamicVertexAttribute::ResizeAttribStoreIfNeeded

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 334 · function

```
void UE::Geometry::TDynamicVertexAttribute::ResizeAttribStoreIfNeeded(int VertexID)
```

AST · строки 334–345

```
336 Если (!ensure(VertexID >= 0))
338   Завершает вызов без значения
340 Объявляет — size_t NeededSize = (size_t(VertexID)+1) * AttribDimension;
341 Если (NeededSize > AttribValues.Num())
343   Вызывает AttribValues.Resize(NeededSize, GetDefaultAttributeValue())
```

<a id="sym-1435512"></a>

## UE::Geometry::TDynamicVertexAttribute::OnNewVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 347 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnNewVertex(int VertexID,bool bInserted)
```

AST · строки 347–351

```
349 Вызывает ResizeAttribStoreIfNeeded(VertexID)
350 Вызывает SetScalarValue(VertexID, GetDefaultAttributeValue())
```

<a id="sym-1435513"></a>

## UE::Geometry::TDynamicVertexAttribute::OnPokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 354 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnPokeTriangle(const FDynamicMesh3::FPokeTriangleInfo & PokeInfo)
```

AST · строки 354–359

```
356 Объявляет — FIndex3i Tri = PokeInfo.TriVertices;
357 Вызывает ResizeAttribStoreIfNeeded(PokeInfo.NewVertex)
358 Вызывает SetAttributeFromBary(PokeInfo.NewVertex, Tri.A, Tri.B, Tri.C, PokeInfo.BaryCoords)
```

<a id="sym-1435514"></a>

## UE::Geometry::TDynamicVertexAttribute::OnMergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 362 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnMergeEdges(const FDynamicMesh3::FMergeEdgesInfo & MergeInfo)
```

AST · строки 362–373

```
365 Если (MergeInfo.RemovedVerts.A != FDynamicMesh3::InvalidID)
367   Вызывает SetAttributeFromLerp(MergeInfo.KeptVerts.A, MergeInfo.KeptVerts.A, MergeInfo.RemovedVerts.A, MergeInfo.InterpolationT)
369 Если (MergeInfo.RemovedVerts.B != FDynamicMesh3::InvalidID)
371   Вызывает SetAttributeFromLerp(MergeInfo.KeptVerts.B, MergeInfo.KeptVerts.B, MergeInfo.RemovedVerts.B, MergeInfo.InterpolationT)
```

<a id="sym-1435515"></a>

## UE::Geometry::TDynamicVertexAttribute::OnMergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 375 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnMergeVertices(const FDynamicMesh3::FMergeVerticesInfo & MergeInfo)
```

Передаёт управление SetAttributeFromLerp с аргументами MergeInfo.KeptVertex, MergeInfo.KeptVertex, MergeInfo.RemovedVertex, MergeInfo.InterpolationT. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает SetAttributeFromLerp(MergeInfo.KeptVertex, MergeInfo.KeptVertex, MergeInfo.RemovedVertex, MergeInfo.InterpolationT)
```

<a id="sym-1435516"></a>

## UE::Geometry::TDynamicVertexAttribute::OnSplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 381 · function

```
void UE::Geometry::TDynamicVertexAttribute::OnSplitVertex(const FDynamicMesh3::FVertexSplitInfo & SplitInfo,const TArrayView<const int> & TrianglesToUpdate)
```

Передаёт управление CopyValue с аргументами SplitInfo.OriginalVertex, SplitInfo.NewVertex. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает CopyValue(SplitInfo.OriginalVertex, SplitInfo.NewVertex)
```

<a id="sym-1435517"></a>

## UE::Geometry::TDynamicVertexAttribute::NewBlankChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 386 · function

```
TUniquePtr<TDynamicAttributeChangeBase<ParentType>> UE::Geometry::TDynamicVertexAttribute::NewBlankChange() const
```

AST · строки 386–389

```
388 Возвращает MakeUnique<TDynamicVertexAttributeChange<AttribValueType, AttribDimension, ParentType>>()
```

<a id="sym-1435518"></a>

## UE::Geometry::TDynamicVertexAttribute::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 397 · function

```
bool UE::Geometry::TDynamicVertexAttribute::CheckValidity(bool bAllowNonmanifold,EValidityCheckFailMode FailMode) const
```

AST · строки 397–414

```
400 Если (Parent->MaxVertexID() < 0 || static_cast<size_t>(Parent->MaxVertexID())*AttribDimension > AttribValues.Num())
402   Выбор ветви — switch (FailMode)
404     Ветка EValidityCheckFailMode::Check
405       Вызывает check(false)
406     Ветка EValidityCheckFailMode::Ensure
407       Вызывает ensure(false)
408     Ветка default
409       Возвращает false
413 Возвращает true
```

<a id="sym-1435519"></a>

## UE::Geometry::TDynamicVertexAttribute::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 420 · function

```
bool UE::Geometry::TDynamicVertexAttribute::IsSameAs(const TDynamicVertexAttribute<AttribValueType,AttribDimension,ParentType> & Other,bool bIgnoreDataLayout) const
```

AST · строки 420–470

```
422 Если (!bIgnoreDataLayout)
424   Если (AttribValues.Num() != Other.AttribValues.Num())
426     Возвращает false
429   Цикл — for (int Idx = 0, NumValues = AttribValues.Num(); Idx < NumValues; Idx++)
431     Если (AttribValues[Idx] != Other.AttribValues[Idx])
433       Возвращает false
437 Иначе
441   Объявляет — FRefCountVector::IndexIterator ItVid = Parent->GetVerticesRefCounts().BeginIndices();
442   Объявляет — const FRefCountVector::IndexIterator ItVidEnd = Parent->GetVerticesRefCounts().EndIndices();
443   Объявляет — FRefCountVector::IndexIterator ItVidOther = Other.Parent->GetVerticesRefCounts().BeginIndices();
444   Объявляет — const FRefCountVector::IndexIterator ItVidEndOther = Other.Parent->GetVerticesRefCounts().EndIndices();
446   Цикл с условием — while (ItVid != ItVidEnd && ItVidOther != ItVidEndOther)
448     Цикл — for (int32 i = 0; i < AttribDimension; ++i)
450       Объявляет — const AttribValueType AttribValue = AttribValues[*ItVid * AttribDimension + i];
451       Объявляет — const AttribValueType AttribValueOther = Other.AttribValues[*ItVidOther * AttribDimension + i];
452       Если (AttribValue != AttribValueOther)
455         Возвращает false
458     Операция — ++ItVid
459     Операция — ++ItVidOther
462   Если (ItVid != ItVidEnd || ItVidOther != ItVidEndOther)
465     Возвращает false
469 Возвращает true
```

<a id="sym-1435520"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 480 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,TDynamicVertexAttribute<AttribValueType,AttribDimension,ParentType> & Attr)
```

Границы Ctags · строки 480–484

```
482 Вызывает Attr.Serialize(Ar, nullptr, false)
483 Возвращает Ar
```

<a id="sym-1435521"></a>

## UE::Geometry::TDynamicVertexAttribute::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 493 · function

```
void UE::Geometry::TDynamicVertexAttribute::Serialize(FArchive & Ar,const FCompactMaps * CompactMaps,bool bUseCompression)
```

AST · строки 493–543

```
495 Вызывает Super::Serialize(Ar)
497 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
498 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::DynamicMeshCompactedSerialization)
500   Операция — Ar << AttribValues
502 Иначе
504   Объявляет — auto SerializeVector = [](FArchive& Ar, auto& Vector, bool bUseCompression) { if (bUseCompression) { Vector.template Serialize<true, true>(Ar); } else { Vector.template Serialize<true, false>(Ar); } };
516   Операция — Ar << bUseCompression
518   Если (CompactMaps == nullptr || !CompactMaps->VertexMapIsSet())
520     Вызывает SerializeVector(Ar, AttribValues, bUseCompression)
522   Иначе
524     Объявляет — TDynamicVector<AttribValueType> AttribValuesCompact;
525     Вызывает AttribValuesCompact.SetNum(Parent->VertexCount() * AttribDimension)
527     Объявляет — int32 VidCompact = 0;
528     Цикл — for (int32 Vid = 0, Num = AttribValues.Num() / AttribDimension; Vid < Num; ++Vid)
530       Объявляет — const int32 VidMapping = CompactMaps->GetVertexMapping(Vid);
531       Если (VidMapping != FCompactMaps::InvalidID)
533         Цикл — for (int32 i = 0; i < AttribDimension; ++i)
535           Записывает в AttribValuesCompact[VidCompact++] значение AttribValues[Vid * AttribDimension + i]
540     Вызывает SerializeVector(Ar, AttribValuesCompact, bUseCompression)
```

<a id="sym-1435522"></a>

## UE::Geometry::TDynamicVertexAttribute::Serialize::__anon228fe7d80102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 505 · function

```
UE::Geometry::TDynamicVertexAttribute::Serialize::__anon228fe7d80102(FArchive& Ar, auto& Vector, bool bUseCompression)
```

Лямбда AST · строки 505–514

```
504 Захват лямбды — []
506 Если (bUseCompression)
508   Вызывает Vector.template Serialize<true, true>(Ar)
510 Иначе
512   Вызывает Vector.template Serialize<true, false>(Ar)
```

<a id="sym-1435523"></a>

## UE::Geometry::TDynamicVertexAttribute::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 545 · function

```
SIZE_T UE::Geometry::TDynamicVertexAttribute::GetByteCount() const
```

Возвращает результат AttribValues.GetByteCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает AttribValues.GetByteCount()
```

<a id="sym-1435524"></a>

## UE::Geometry::TDynamicVertexAttribute::SetAttributeFromLerp

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 556 · function

```
void UE::Geometry::TDynamicVertexAttribute::SetAttributeFromLerp(int SetAttribute,int AttributeA,int AttributeB,double Alpha)
```

AST · строки 556–566

```
558 Объявляет — int IndexSet = AttribDimension * SetAttribute;
559 Объявляет — int IndexA = AttribDimension * AttributeA;
560 Объявляет — int IndexB = AttribDimension * AttributeB;
561 Объявляет — double Beta = (1. - Alpha);
562 Цикл — for (int i = 0; i < AttribDimension; ++i)
564   Записывает в AttribValues[IndexSet+i] значение AttribValueType(Beta*AttribValues[IndexA+i] + Alpha*AttribValues[IndexB+i])
```

<a id="sym-1435525"></a>

## UE::Geometry::TDynamicVertexAttribute::SetAttributeFromBary

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 569 · function

```
void UE::Geometry::TDynamicVertexAttribute::SetAttributeFromBary(int SetAttribute,int AttributeA,int AttributeB,int AttributeC,const FVector3d & BaryCoords)
```

AST · строки 569–580

```
571 Объявляет — int IndexSet = AttribDimension * SetAttribute;
572 Объявляет — int IndexA = AttribDimension * AttributeA;
573 Объявляет — int IndexB = AttribDimension * AttributeB;
574 Объявляет — int IndexC = AttribDimension * AttributeC;
575 Цикл — for (int i = 0; i < AttribDimension; ++i)
577   Записывает в AttribValues[IndexSet + i] значение AttribValueType( BaryCoords.X*AttribValues[IndexA+i] + BaryCoords.Y*AttribValues[IndexB+i] + BaryCoords.Z*AttribValues[IndexC+i])
```

<a id="sym-1435526"></a>

## UE::Geometry::TDynamicVertexAttributeChange::SaveInitialVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 590 · function

```
void UE::Geometry::TDynamicVertexAttributeChange::SaveInitialVertex(const TDynamicAttributeBase<ParentType> * Attribute,int VertexID)
```

AST · строки 590–596

```
592 Объявляет — FChangeVertexAttribute& Change = OldVertexAttributes.Emplace_GetRef();
593 Записывает в Change.VertexID значение VertexID
594 Объявляет — const TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>* AttribCast = static_cast<const TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>*>(Attribute);
595 Вызывает AttribCast->GetValue(VertexID, Change.Data)
```

<a id="sym-1435527"></a>

## UE::Geometry::TDynamicVertexAttributeChange::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 599 · function

```
void UE::Geometry::TDynamicVertexAttributeChange::StoreAllFinalVertices(const TDynamicAttributeBase<ParentType> * Attribute,const TSet<int> & VertexIDs)
```

AST · строки 599–609

```
601 Вызывает NewVertexAttributes.Reserve(NewVertexAttributes.Num() + VertexIDs.Num())
602 Объявляет — const TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>* AttribCast = static_cast<const TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>*>(Attribute);
603 Перебор — for (int VertexID : VertexIDs)
605   Объявляет — FChangeVertexAttribute& Change = NewVertexAttributes.Emplace_GetRef();
606   Записывает в Change.VertexID значение VertexID
607   Вызывает AttribCast->GetValue(VertexID, Change.Data)
```

<a id="sym-1435528"></a>

## UE::Geometry::TDynamicVertexAttributeChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexAttribute.h, строка 612 · function

```
bool UE::Geometry::TDynamicVertexAttributeChange::Apply(TDynamicAttributeBase<ParentType> * Attribute,bool bRevert) const
```

AST · строки 612–626

```
614 Объявляет — const TArray<FChangeVertexAttribute> *Changes = bRevert ? &OldVertexAttributes : &NewVertexAttributes;
615 Объявляет — TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>* AttribCast = static_cast<TDynamicVertexAttribute<AttribValueType, AttribDimension, ParentType>*>(Attribute);
616 Перебор — for (const FChangeVertexAttribute& Change : *Changes)
618   Объявляет — bool bIsVertex = AttribCast->GetParent()->IsVertex(Change.VertexID);
619   Вызывает check(bIsVertex)
620   Если (bIsVertex)
622     Вызывает AttribCast->SetValue(Change.VertexID, Change.Data)
625 Возвращает true
```

<a id="sym-1435529"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::TDynamicVertexSkinWeightsAttributeChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 30 · prototype

```
UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::TDynamicVertexSkinWeightsAttributeChange()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435530"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::~TDynamicVertexSkinWeightsAttributeChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 32 · prototype

```
UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::~TDynamicVertexSkinWeightsAttributeChange()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435531"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::SaveInitialVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 34 · prototype

```
void UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::SaveInitialVertex(const TDynamicAttributeBase<ParentType> * Attribute,int VertexID)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435579)

<a id="sym-1435532"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 36 · prototype

```
void UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::StoreAllFinalVertices(const TDynamicAttributeBase<ParentType> * Attribute,const TSet<int> & VertexIDs)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435580)

<a id="sym-1435533"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 38 · prototype

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::Apply(TDynamicAttributeBase<ParentType> * Attribute,bool bRevert) const
```

[Разбор связанной реализации](symbols-1436.md#sym-1435581)

<a id="sym-1435534"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::TDynamicVertexSkinWeightsAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 66 · prototype

```
UE::Geometry::TDynamicVertexSkinWeightsAttribute::TDynamicVertexSkinWeightsAttribute()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435535"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::TDynamicVertexSkinWeightsAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 69 · function

```
UE::Geometry::TDynamicVertexSkinWeightsAttribute::TDynamicVertexSkinWeightsAttribute(ParentType * ParentIn,bool bAutoInit=true)
```

AST · строки 69–76

```
69 Инициализирует — : Parent(ParentIn)
72 Если (bAutoInit)
74   Вызывает Initialize()
```

<a id="sym-1435536"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::~TDynamicVertexSkinWeightsAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 78 · prototype

```
UE::Geometry::TDynamicVertexSkinWeightsAttribute::~TDynamicVertexSkinWeightsAttribute()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435537"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetParent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 81 · function

```
const ParentType * UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetParent() const
```

AST · строки 81–81

```
81 Возвращает Parent
```

<a id="sym-1435538"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetParent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 83 · function

```
ParentType * UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetParent()
```

AST · строки 83–83

```
83 Возвращает Parent
```

<a id="sym-1435539"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::Reparent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 85 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::Reparent(ParentType * NewParent)
```

Выполняет присваивание Parent из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в Parent значение NewParent
```

<a id="sym-1435540"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::MakeNew

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 87 · function

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicVertexSkinWeightsAttribute::MakeNew(ParentType * ParentIn) const
```

AST · строки 87–92

```
89 Объявляет — TDynamicVertexSkinWeightsAttribute<ParentType>* Matching = new TDynamicVertexSkinWeightsAttribute<ParentType>(ParentIn);
90 Вызывает Matching->Initialize()
91 Возвращает Matching
```

<a id="sym-1435541"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::MakeCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 93 · function

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicVertexSkinWeightsAttribute::MakeCopy(ParentType * ParentIn) const
```

AST · строки 93–98

```
95 Объявляет — TDynamicVertexSkinWeightsAttribute<ParentType>* ToFill = new TDynamicVertexSkinWeightsAttribute<ParentType>(ParentIn);
96 Вызывает ToFill->Copy(*this)
97 Возвращает ToFill
```

<a id="sym-1435542"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 101 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::Copy(const TDynamicVertexSkinWeightsAttribute<ParentType> & Copy)
```

AST · строки 101–105

```
103 Вызывает TDynamicAttributeBase<ParentType>::CopyParentClassData(Copy)
104 Записывает в VertexBoneWeights значение Copy.VertexBoneWeights
```

<a id="sym-1435543"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::MakeCompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 107 · function

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicVertexSkinWeightsAttribute::MakeCompactCopy(const FCompactMaps & CompactMaps,ParentType * ParentTypeIn) const
```

AST · строки 107–113

```
109 Объявляет — TDynamicVertexSkinWeightsAttribute<ParentType>* ToFill = new TDynamicVertexSkinWeightsAttribute<ParentType>(ParentTypeIn);
110 Вызывает ToFill->Initialize()
111 Вызывает ToFill->CompactCopy(CompactMaps, *this)
112 Возвращает ToFill
```

<a id="sym-1435544"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 115 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::CompactInPlace(const FCompactMaps & CompactMaps)
```

AST · строки 115–130

```
117 Цикл — for (int32 VID = 0, NumVID = CompactMaps.NumVertexMappings(); VID < NumVID; VID++)
119   Объявляет — const int32 ToVID = CompactMaps.GetVertexMapping(VID);
120   Если (ToVID == FCompactMaps::InvalidID)
122     Переходит к следующей итерации — continue;
124   Если (ensure(ToVID <= VID))
126     Вызывает CopyValue(VID, ToVID)
129 Вызывает VertexBoneWeights.Resize(Parent->MaxVertexID())
```

<a id="sym-1435545"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::CompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 132 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::CompactCopy(const FCompactMaps & CompactMaps,const TDynamicVertexSkinWeightsAttribute<ParentType> & ToCopy)
```

AST · строки 132–147

```
134 Вызывает TDynamicAttributeBase<ParentType>::CopyParentClassData(ToCopy)
135 Вызывает check(CompactMaps.NumVertexMappings() >= VertexBoneWeights.Num())
136 Объявляет — FBoneWeights Data;
137 Цикл — for (int32 VID = 0, NumVID = CompactMaps.NumVertexMappings(); VID < NumVID; VID++)
139   Объявляет — const int32 ToVID = CompactMaps.GetVertexMapping(VID);
140   Если (ToVID == FCompactMaps::InvalidID)
142     Переходит к следующей итерации — continue;
144   Вызывает ToCopy.GetValue(VID, Data)
145   Вызывает SetValue(ToVID, Data)
```

<a id="sym-1435546"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 150 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::Initialize(const FBoneWeights InitialValue={})
```

AST · строки 150–155

```
152 Вызывает check(Parent != nullptr)
153 Вызывает VertexBoneWeights.Resize(Parent->MaxVertexID())
154 Вызывает VertexBoneWeights.Fill(InitialValue)
```

<a id="sym-1435547"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetNewValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 157 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetNewValue(int32 InNewVertexID,const FBoneWeights InBoneWeights)
```

Передаёт управление VertexBoneWeights.InsertAt с аргументами InBoneWeights, InNewVertexID. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает VertexBoneWeights.InsertAt(InBoneWeights, InNewVertexID)
```

<a id="sym-1435548"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::ReindexBoneIndicesToSkeleton

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 181 · function

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttribute::ReindexBoneIndicesToSkeleton(const TArray<FName> & FromRefSkeleton,const TArray<FName> & ToRefSkeleton)
```

AST · строки 181–253

```
183 Если (VertexBoneWeights.Num() == 0)
185   Возвращает true
188 Если (FromRefSkeleton == ToRefSkeleton)
190   Возвращает true
196 Объявляет — TMap<FName, int32> NameToIndex;
197 Вызывает NameToIndex.Reserve(ToRefSkeleton.Num())
198 Цикл — for (int BoneID = 0; BoneID < ToRefSkeleton.Num(); ++BoneID)
200   Объявляет — const FName& BoneName = ToRefSkeleton[BoneID];
201   Если (NameToIndex.Contains(BoneName))
203     Возвращает false
205   Вызывает NameToIndex.Add(BoneName, BoneID)
209 Объявляет — TDynamicVector<FBoneWeights> NewVertexBoneWeights;
210 Вызывает NewVertexBoneWeights.Resize(VertexBoneWeights.Num())
213 Объявляет — UE::AnimationCore::FBoneWeightsSettings BoneSettings;
214 Вызывает BoneSettings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::None)
217 Цикл — for (int VertexID = 0; VertexID < VertexBoneWeights.Num(); ++VertexID)
219   Объявляет — FBoneWeights BoneWeights = VertexBoneWeights[VertexID];
220   Если (BoneWeights.Num() == 0)
222     Переходит к следующей итерации — continue;
225   Объявляет — FBoneWeights NewWeights;
226   Цикл — for (int32 Idx = 0; Idx < BoneWeights.Num(); ++Idx)
228     Объявляет — const FBoneWeight& BoneWeight = BoneWeights[Idx];
229     Если (BoneWeight.GetBoneIndex() >= FromRefSkeleton.Num())
231       Возвращает false
234     Объявляет — const FName& FromName = FromRefSkeleton[BoneWeight.GetBoneIndex()];
235     Объявляет — const uint16 FromWeight = BoneWeight.GetRawWeight();
237     Объявляет — const int32* ToIdx = NameToIndex.Find(FromName);
238     Если (ToIdx)
240       Вызывает NewWeights.SetBoneWeight(FBoneWeight(static_cast<FBoneIndexType>(*ToIdx), FromWeight), BoneSettings)
241       Записывает в NewVertexBoneWeights[VertexID] значение NewWeights
243     Иначе
245       Возвращает false
250 Записывает в VertexBoneWeights значение MoveTemp(NewVertexBoneWeights)
252 Возвращает true
```

<a id="sym-1435549"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetBoundBoneIndices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 262 · function

```
TSet<int32> UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetBoundBoneIndices() const
```

AST · строки 262–278

```
264 Если (VertexBoneWeights.Num() == 0)
266   Возвращает {}
269 Объявляет — TSet<int32> UniqueBoneIndices;
270 Цикл — for (int VertexID = 0; VertexID < VertexBoneWeights.Num(); ++VertexID)
272   Перебор — for (FBoneWeight BoneWeight: VertexBoneWeights[VertexID])
274     Вызывает UniqueBoneIndices.Add(BoneWeight.GetBoneIndex())
277 Возвращает UniqueBoneIndices
```

<a id="sym-1435550"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyThroughMapping

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 280 · function

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyThroughMapping(const TDynamicAttributeBase<ParentType> * Source,const FMeshIndexMappings & Mapping)
```

AST · строки 280–295

```
284 Объявляет — constexpr int32 BufferSize = sizeof(FBoneWeights);
285 Объявляет — int8 BufferData[BufferSize];
286 Перебор — for (const TPair<int32, int32>& MapVID : Mapping.GetVertexMap().GetForwardMap())
288   Если (!ensure(Source->CopyOut(MapVID.Key, &BufferData, BufferSize)))
290     Возвращает false
292   Вызывает SetValue(MapVID.Value, *reinterpret_cast<FBoneWeights *>(BufferData))
294 Возвращает true
```

<a id="sym-1435551"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 297 · function

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttribute::Append(const TDynamicAttributeBase<ParentType> & Source,const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 297–318

```
301 Объявляет — constexpr int32 BufferSize = sizeof(FBoneWeights);
302 Объявляет — int8 BufferData[BufferSize];
304 Объявляет — int32 NewMaxID = Info.NumVertex + Info.VertexOffset;
305 Если (NewMaxID > VertexBoneWeights.Num())
307   Вызывает VertexBoneWeights.SetNum(NewMaxID)
309 Цикл — for (int32 Idx = 0; Idx < Info.NumVertex; ++Idx)
311   Если (!ensure(Source.CopyOut(Idx, BufferData, BufferSize)))
313     Возвращает false
315   Вызывает SetValue(Idx + Info.VertexOffset, *reinterpret_cast<FBoneWeights*>(BufferData))
317 Возвращает true
```

<a id="sym-1435552"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::AppendDefaulted

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 320 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::AppendDefaulted(const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 320–324

```
322 Объявляет — int32 NewMaxID = Info.NumVertex + Info.VertexOffset;
323 Вызывает VertexBoneWeights.SetMinimumSize(NewMaxID, FBoneWeights{})
```

<a id="sym-1435553"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyOut

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 326 · function

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyOut(int RawID,void * Buffer,int BufferSize) const
```

AST · строки 326–336

```
328 Если (sizeof(FBoneWeights) != BufferSize)
330   Возвращает false
334 Вызывает FMemory::Memcpy(Buffer, &VertexBoneWeights[RawID], sizeof(FBoneWeights))
335 Возвращает true
```

<a id="sym-1435554"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyIn

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 337 · function

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyIn(int RawID,void * Buffer,int BufferSize)
```

AST · строки 337–347

```
339 Если (sizeof(FBoneWeights) != BufferSize)
341   Возвращает false
345 Записывает в VertexBoneWeights[RawID] значение *static_cast<FBoneWeights*>(Buffer)
346 Возвращает true
```

<a id="sym-1435555"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 350 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetValue(int VertexID,FBoneWeights & Data) const
```

AST · строки 350–353

```
352 Записывает в Data значение VertexBoneWeights[VertexID]
```

<a id="sym-1435556"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 357 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetValue(int VertexID,AsType & Data) const
```

AST · строки 357–360

```
359 Записывает в Data значение VertexBoneWeights[VertexID]
```

<a id="sym-1435557"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 367 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetValue(int VertexID,TArray<BoneIndexType> & OutBones,TArray<BoneFloatWeightType> & OutWeights) const
```

AST · строки 367–382

```
369 Объявляет — FBoneWeights BoneWeights;
370 Вызывает GetValue(VertexID, BoneWeights)
372 Объявляет — const int32 NumEntries = BoneWeights.Num();
374 Вызывает OutBones.SetNum(NumEntries, EAllowShrinking::No)
375 Вызывает OutWeights.SetNum(NumEntries, EAllowShrinking::No)
377 Цикл — for (int32 BoneIdx = 0; BoneIdx < NumEntries; ++BoneIdx)
379   Записывает в OutBones[BoneIdx] значение static_cast<BoneIndexType>(BoneWeights[BoneIdx].GetBoneIndex())
380   Записывает в OutWeights[BoneIdx] значение static_cast<BoneFloatWeightType>(BoneWeights[BoneIdx].GetWeight())
```

<a id="sym-1435558"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 385 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetValue(int VertexID,const FBoneWeights & Data)
```

AST · строки 385–388

```
387 Записывает в VertexBoneWeights[VertexID] значение Data
```

<a id="sym-1435559"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 392 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetValue(int VertexID,const UE::AnimationCore::TBoneWeights<ContainerAdapter> & Data)
```

AST · строки 392–395

```
394 Записывает в VertexBoneWeights[VertexID] значение FBoneWeights::Create(Data)
```

<a id="sym-1435560"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 399 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetValue(int VertexID,const TArray<BoneIndexType> & InBones,const TArray<BoneFloatWeightType> & InWeights,int32 InNumEntries)
```

AST · строки 399–416

```
401 Вызывает checkSlow(InBones.Num() == InNumEntries && InWeights.Num() == InNumEntries)
403 Объявляет — TArray<FBoneIndexType, TMemStackAllocator<>> Bones;
404 Объявляет — TArray<float, TMemStackAllocator<>> Weights;
406 Вызывает Bones.SetNumUninitialized(InNumEntries)
407 Вызывает Weights.SetNumUninitialized(InNumEntries)
409 Цикл — for (int32 Idx = 0; Idx < InNumEntries; ++Idx)
411   Записывает в Bones[Idx] значение static_cast<FBoneIndexType>(InBones[Idx])
412   Записывает в Weights[Idx] значение static_cast<float>(InWeights[Idx])
415 Записывает в VertexBoneWeights[VertexID] значение FBoneWeights::Create(Bones.GetData(), Weights.GetData(), InNumEntries)
```

<a id="sym-1435561"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 421 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::CopyValue(int FromVertexID,int ToVertexID)
```

Передаёт управление VertexBoneWeights.InsertAt с аргументами VertexBoneWeights[FromVertexID], ToVertexID. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает VertexBoneWeights.InsertAt(VertexBoneWeights[FromVertexID], ToVertexID)
```

<a id="sym-1435562"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnSplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 430 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnSplitEdge(const FDynamicMesh3::FEdgeSplitInfo & SplitInfo)
```

AST · строки 430–434

```
432 Вызывает ResizeAttribStoreIfNeeded(SplitInfo.NewVertex)
433 Вызывает SetBoneWeightsFromLerp(SplitInfo.NewVertex, SplitInfo.OriginalVertices.A, SplitInfo.OriginalVertices.B, SplitInfo.SplitT)
```

<a id="sym-1435563"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnFlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 437 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnFlipEdge(const FDynamicMesh3::FEdgeFlipInfo & FlipInfo)
```

AST · строки 437–440

```
438 Пустое тело функции.
```

<a id="sym-1435564"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 443 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnCollapseEdge(const FDynamicMesh3::FEdgeCollapseInfo & CollapseInfo)
```

Передаёт управление SetBoneWeightsFromLerp с аргументами CollapseInfo.KeptVertex, CollapseInfo.KeptVertex, CollapseInfo.RemovedVertex, CollapseInfo.CollapseT. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает SetBoneWeightsFromLerp(CollapseInfo.KeptVertex, CollapseInfo.KeptVertex, CollapseInfo.RemovedVertex, CollapseInfo.CollapseT)
```

<a id="sym-1435565"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::ResizeAttribStoreIfNeeded

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 448 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::ResizeAttribStoreIfNeeded(int VertexID)
```

AST · строки 448–459

```
450 Если (!ensure(VertexID >= 0))
452   Завершает вызов без значения
454 Объявляет — size_t NeededSize = (size_t(VertexID)+1);
455 Если (NeededSize > VertexBoneWeights.Num())
457   Вызывает VertexBoneWeights.Resize(NeededSize, FBoneWeights{})
```

<a id="sym-1435566"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnNewVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 461 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnNewVertex(int VertexID,bool bInserted)
```

Передаёт управление ResizeAttribStoreIfNeeded с аргументами VertexID. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает ResizeAttribStoreIfNeeded(VertexID)
```

<a id="sym-1435567"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnPokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 467 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnPokeTriangle(const FDynamicMesh3::FPokeTriangleInfo & PokeInfo)
```

AST · строки 467–472

```
469 Объявляет — FIndex3i Tri = PokeInfo.TriVertices;
470 Вызывает ResizeAttribStoreIfNeeded(PokeInfo.NewVertex)
471 Вызывает SetBoneWeightsFromBary(PokeInfo.NewVertex, Tri.A, Tri.B, Tri.C, PokeInfo.BaryCoords)
```

<a id="sym-1435568"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnMergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 475 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnMergeEdges(const FDynamicMesh3::FMergeEdgesInfo & MergeInfo)
```

AST · строки 475–486

```
478 Если (MergeInfo.RemovedVerts.A != FDynamicMesh3::InvalidID)
480   Вызывает SetBoneWeightsFromLerp(MergeInfo.KeptVerts.A, MergeInfo.KeptVerts.A, MergeInfo.RemovedVerts.A, MergeInfo.InterpolationT)
482 Если (MergeInfo.RemovedVerts.B != FDynamicMesh3::InvalidID)
484   Вызывает SetBoneWeightsFromLerp(MergeInfo.KeptVerts.B, MergeInfo.KeptVerts.B, MergeInfo.RemovedVerts.B, MergeInfo.InterpolationT)
```

<a id="sym-1435569"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnMergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 489 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnMergeVertices(const FDynamicMesh3::FMergeVerticesInfo & MergeInfo)
```

Передаёт управление SetBoneWeightsFromLerp с аргументами MergeInfo.KeptVertex, MergeInfo.KeptVertex, MergeInfo.RemovedVertex, MergeInfo.InterpolationT. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает SetBoneWeightsFromLerp(MergeInfo.KeptVertex, MergeInfo.KeptVertex, MergeInfo.RemovedVertex, MergeInfo.InterpolationT)
```

<a id="sym-1435570"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnSplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 495 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::OnSplitVertex(const FDynamicMesh3::FVertexSplitInfo & SplitInfo,const TArrayView<const int> & TrianglesToUpdate)
```

Передаёт управление CopyValue с аргументами SplitInfo.OriginalVertex, SplitInfo.NewVertex. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает CopyValue(SplitInfo.OriginalVertex, SplitInfo.NewVertex)
```

<a id="sym-1435571"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::NewBlankChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 500 · function

```
TUniquePtr<TDynamicAttributeChangeBase<ParentType>> UE::Geometry::TDynamicVertexSkinWeightsAttribute::NewBlankChange() const
```

AST · строки 500–503

```
502 Возвращает MakeUnique<TDynamicVertexSkinWeightsAttributeChange<ParentType>>()
```

<a id="sym-1435572"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 511 · function

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttribute::CheckValidity(bool bAllowNonmanifold,EValidityCheckFailMode FailMode) const
```

AST · строки 511–528

```
514 Если (Parent->MaxVertexID() > VertexBoneWeights.Num())
516   Выбор ветви — switch (FailMode)
518     Ветка EValidityCheckFailMode::Check
519       Вызывает check(false)
520     Ветка EValidityCheckFailMode::Ensure
521       Вызывает ensure(false)
522     Ветка default
523       Возвращает false
527 Возвращает true
```

<a id="sym-1435573"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 530 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::Serialize(FArchive & Ar,const FCompactMaps * CompactMaps,bool bUseCompression)
```

AST · строки 530–667

```
532 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
534 Операция — Ar << bUseCompression
536 Объявляет — const bool bUseVertexCompactMap = CompactMaps && CompactMaps->VertexMapIsSet();
538 Если (!bUseCompression)
540   Если (Ar.IsLoading() || !bUseVertexCompactMap)
542     Вызывает VertexBoneWeights.Serialize<false, false>(Ar)
544   Иначе
546     Объявляет — TDynamicVector<FBoneWeights> VertexBoneWeightsCompact;
547     Вызывает VertexBoneWeightsCompact.Resize(Parent->VertexCount())
549     Цикл — for (int32 Vid = 0, Num = VertexBoneWeights.Num(); Vid < Num; ++Vid)
551       Объявляет — const int32 VidCompact = CompactMaps->GetVertexMapping(Vid);
552       Если (VidCompact != FCompactMaps::InvalidID)
554         Записывает в VertexBoneWeightsCompact[VidCompact] значение VertexBoneWeights[Vid]
558     Вызывает VertexBoneWeightsCompact.Serialize<false, false>(Ar)
561 Иначе
565   Объявляет — TArray<int32> Buffer;
567   Если (Ar.IsLoading())
570     Объявляет — int32 BufferSize;
571     Операция — Ar << BufferSize
572     Вызывает Buffer.SetNumUninitialized(BufferSize)
575     Вызывает Ar.SerializeCompressedNew(Buffer.GetData(), Buffer.Num() * sizeof(int32), NAME_Oodle, NAME_Oodle, COMPRESS_NoFlags, false, nullptr)
578     Объявляет — int32* BufferPtr = Buffer.GetData();
579     Вызывает VertexBoneWeights.Resize(*BufferPtr++)
580     Объявляет — AnimationCore::FBoneWeightsSettings BoneWeightsSettings;
581     Вызывает BoneWeightsSettings.SetNormalizeType(AnimationCore::EBoneWeightNormalizeType::None)
582     Перебор — for (FBoneWeights& BoneWeights : VertexBoneWeights)
584       Объявляет — const int32 Num = *BufferPtr++;
585       Цикл — for (int32 i = 0; i < Num; ++i)
587         Вызывает BoneWeights.SetBoneWeight(reinterpret_cast<AnimationCore::FBoneWeight&>(*BufferPtr++), BoneWeightsSettings)
590     Вызывает checkSlow(BufferPtr == Buffer.GetData() + Buffer.Num())
592   Иначе
596     Объявляет — auto CountBoneWeights = [](const FBoneWeights& BoneWeights, SIZE_T& NumBoneWeights) { NumBoneWeights += BoneWeights.Num(); };
601     Объявляет — SIZE_T NumBoneWeights = 0;
602     Если (!bUseVertexCompactMap)
604       Перебор — for (const FBoneWeights& BoneWeights : VertexBoneWeights)
606         Вызывает CountBoneWeights(BoneWeights, NumBoneWeights)
609     Иначе
611       Цикл — for (int32 Vid = 0, Num = VertexBoneWeights.Num(); Vid < Num; ++Vid)
613         Объявляет — const int32 VidCompact = CompactMaps->GetVertexMapping(Vid);
614         Если (VidCompact != FCompactMaps::InvalidID)
616           Вызывает CountBoneWeights(VertexBoneWeights[Vid], NumBoneWeights)
623     Объявляет — const uint32 NumVertexBoneWeightArrays = bUseVertexCompactMap ? Parent->VertexCount() : VertexBoneWeights.Num();
624     Объявляет — uint32 BufferSize = 1 + NumVertexBoneWeightArrays + IntCastChecked<uint32>(NumBoneWeights);
625     Вызывает Buffer.SetNumUninitialized(BufferSize)
626     Операция — Ar << BufferSize
630     Объявляет — auto WriteBoneWeights = [](const FBoneWeights& BoneWeights, int32*& BufferPtr) { const int32 Num = BoneWeights.Num(); *BufferPtr++ = Num; if (Num > 0) { FMemory::Memcpy(BufferPtr, &BoneWeights[0], Num * sizeof(int32)); BufferPtr += Num; } };
641     Объявляет — int32* BufferPtr = Buffer.GetData();
642     Записывает в *BufferPtr++ значение NumVertexBoneWeightArrays
643     Если (!bUseVertexCompactMap)
645       Перебор — for (const FBoneWeights& BoneWeights : VertexBoneWeights)
647         Вызывает WriteBoneWeights(BoneWeights, BufferPtr)
650     Иначе
652       Цикл — for (int32 Vid = 0, Num = VertexBoneWeights.Num(); Vid < Num; ++Vid)
654         Объявляет — const int32 VidCompact = CompactMaps->GetVertexMapping(Vid);
655         Если (VidCompact != FCompactMaps::InvalidID)
657           Вызывает WriteBoneWeights(VertexBoneWeights[Vid], BufferPtr)
661     Вызывает checkSlow(BufferPtr == Buffer.GetData() + Buffer.Num())
664     Вызывает Ar.SerializeCompressedNew(Buffer.GetData(), Buffer.Num() * sizeof(int32), NAME_Oodle, NAME_Oodle, COMPRESS_NoFlags, false, nullptr)
```

<a id="sym-1435574"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::Serialize::__anon6c361ee80102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 597 · function

```
UE::Geometry::TDynamicVertexSkinWeightsAttribute::Serialize::__anon6c361ee80102(const FBoneWeights& BoneWeights, SIZE_T& NumBoneWeights)
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — []
598 Обновляет NumBoneWeights операцией += с BoneWeights.Num()
```

<a id="sym-1435575"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::Serialize::__anon6c361ee80202

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 631 · function

```
UE::Geometry::TDynamicVertexSkinWeightsAttribute::Serialize::__anon6c361ee80202(const FBoneWeights& BoneWeights, int32*& BufferPtr)
```

Лямбда AST · строки 631–639

```
630 Захват лямбды — []
632 Объявляет — const int32 Num = BoneWeights.Num();
633 Записывает в *BufferPtr++ значение Num
634 Если (Num > 0)
636   Вызывает FMemory::Memcpy(BufferPtr, &BoneWeights[0], Num * sizeof(int32))
637   Обновляет BufferPtr операцией += с Num
```

<a id="sym-1435576"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 669 · function

```
SIZE_T UE::Geometry::TDynamicVertexSkinWeightsAttribute::GetByteCount() const
```

Возвращает результат VertexBoneWeights.GetByteCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает VertexBoneWeights.GetByteCount()
```

<a id="sym-1435577"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetBoneWeightsFromLerp

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 679 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetBoneWeightsFromLerp(int SetAttribute,int AttributeA,int AttributeB,double Alpha)
```

AST · строки 679–683

```
681 Записывает в Alpha значение FMath::Clamp(Alpha, 0.0, 1.0)
682 Записывает в VertexBoneWeights[SetAttribute] значение FBoneWeights::Blend(VertexBoneWeights[AttributeA], VertexBoneWeights[AttributeB], (float)Alpha)
```

<a id="sym-1435578"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetBoneWeightsFromBary

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 689 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttribute::SetBoneWeightsFromBary(int SetAttribute,int AttributeA,int AttributeB,int AttributeC,const FVector3d & BaryCoords)
```

AST · строки 689–725

```
691 Объявляет — const float BaryX = static_cast<float>(BaryCoords.X);
692 Объявляет — const float BaryY = static_cast<float>(BaryCoords.Y);
693 Объявляет — const float BaryZ = static_cast<float>(BaryCoords.Z);
695 Если (FMath::IsNearlyEqual(BaryX, 1.0f))
697   Если (SetAttribute != AttributeA)
699     Записывает в VertexBoneWeights[SetAttribute] значение VertexBoneWeights[AttributeA]
702 Иначе
702   Если (FMath::IsNearlyEqual(BaryY, 1.0f))
704     Если (SetAttribute != AttributeB)
706       Записывает в VertexBoneWeights[SetAttribute] значение VertexBoneWeights[AttributeB]
709   Иначе
709     Если (FMath::IsNearlyEqual(BaryZ, 1.0f))
711       Если (SetAttribute != AttributeC)
713         Записывает в VertexBoneWeights[SetAttribute] значение VertexBoneWeights[AttributeC]
716     Иначе
718       Записывает в VertexBoneWeights[SetAttribute] значение FBoneWeights::Blend(VertexBoneWeights[AttributeA], VertexBoneWeights[AttributeB], VertexBoneWeights[AttributeC], BaryX, BaryY, BaryZ)
```

<a id="sym-1435579"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::SaveInitialVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 734 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::SaveInitialVertex(const TDynamicAttributeBase<ParentType> * Attribute,int VertexID)
```

AST · строки 734–740

```
736 Объявляет — FChangeVertexBoneWeights& Change = OldVertexBoneWeights.Emplace_GetRef();
737 Записывает в Change.VertexID значение VertexID
738 Объявляет — const TDynamicVertexSkinWeightsAttribute<ParentType>* AttribCast = static_cast<const TDynamicVertexSkinWeightsAttribute<ParentType>*>(Attribute);
739 Вызывает AttribCast->GetValue(VertexID, Change.Weights)
```

<a id="sym-1435580"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 743 · function

```
void UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::StoreAllFinalVertices(const TDynamicAttributeBase<ParentType> * Attribute,const TSet<int> & VertexIDs)
```

AST · строки 743–753

```
745 Вызывает NewVertexBoneWeights.Reserve(NewVertexBoneWeights.Num() + VertexIDs.Num())
746 Объявляет — const TDynamicVertexSkinWeightsAttribute<ParentType>* AttribCast = static_cast<const TDynamicVertexSkinWeightsAttribute<ParentType>*>(Attribute);
747 Перебор — for (int VertexID : VertexIDs)
749   Объявляет — FChangeVertexBoneWeights& Change = NewVertexBoneWeights.Emplace_GetRef();
750   Записывает в Change.VertexID значение VertexID
751   Вызывает AttribCast->GetValue(VertexID, Change.Weights)
```

<a id="sym-1435581"></a>

## UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVertexSkinWeightsAttribute.h, строка 756 · function

```
bool UE::Geometry::TDynamicVertexSkinWeightsAttributeChange::Apply(TDynamicAttributeBase<ParentType> * Attribute,bool bRevert) const
```

AST · строки 756–766

```
758 Объявляет — const TArray<FChangeVertexBoneWeights> *Changes = bRevert ? &OldVertexBoneWeights : &NewVertexBoneWeights;
759 Объявляет — TDynamicVertexSkinWeightsAttribute<ParentType>* AttribCast = static_cast<TDynamicVertexSkinWeightsAttribute<ParentType>*>(Attribute);
760 Перебор — for (const FChangeVertexBoneWeights& Change : *Changes)
762   Вызывает check(AttribCast->GetParent()->IsVertex(Change.VertexID))
763   Вызывает AttribCast->SetValue(Change.VertexID, Change.Weights)
765 Возвращает true
```

<a id="sym-1435582"></a>

## UE::Geometry::TDynamicVerticesOctree3::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 49 · function

```
void UE::Geometry::TDynamicVerticesOctree3::Initialize(const SourceType * VertexSourceIn,bool bDynamicExpand)
```

AST · строки 49–74

```
51 Записывает в this->VertexSource значение VertexSourceIn
53 Записывает в HitSphereRadius значение VertexSourceIn->GetBounds().Diagonal().Length() * 0.001
55 Объявляет — int MaxVertexID = VertexSource->MaxVertexID();
56 Цикл — for ( int VertexID = 0; VertexID < MaxVertexID; VertexID++ )
58   Если (VertexSource->IsVertex(VertexID))
60     Если (bDynamicExpand)
62       Вызывает ModifiedBounds.Contain(VertexSource->GetVertex(VertexID))
63       Объявляет — const SourceType* VtxSource = VertexSource;
64       Вызывает FSparseDynamicPointOctree3::InsertPoint_DynamicExpand( VertexID, [VtxSource](int k) { return VtxSource->GetVertex(k); })
68     Иначе
70       Вызывает InsertVertex(VertexID)
```

<a id="sym-1435583"></a>

## UE::Geometry::TDynamicVerticesOctree3::Initialize::__anonde2512800102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 66 · function

```
UE::Geometry::TDynamicVerticesOctree3::Initialize::__anonde2512800102(int k)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [VtxSource]
66 Возвращает VtxSource->GetVertex(k)
```

<a id="sym-1435584"></a>

## UE::Geometry::TDynamicVerticesOctree3::ResetModifiedBounds

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 79 · function

```
void UE::Geometry::TDynamicVerticesOctree3::ResetModifiedBounds()
```

AST · строки 79–82

```
81 Записывает в ModifiedBounds значение FAxisAlignedBox3d::Empty()
```

<a id="sym-1435585"></a>

## UE::Geometry::TDynamicVerticesOctree3::InsertVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 87 · function

```
void UE::Geometry::TDynamicVerticesOctree3::InsertVertex(int32 VertexID)
```

AST · строки 87–92

```
89 Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
90 Вызывает ModifiedBounds.Contain(Point)
91 Вызывает FSparseDynamicPointOctree3::InsertPoint(VertexID, Point)
```

<a id="sym-1435586"></a>

## UE::Geometry::TDynamicVerticesOctree3::InsertVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 97 · function

```
void UE::Geometry::TDynamicVerticesOctree3::InsertVertices(const TArray<int> & Vertices)
```

AST · строки 97–106

```
99 Объявляет — int N = Vertices.Num();
100 Цикл — for (int i = 0; i < N; ++i)
102   Объявляет — FVector3d Point = VertexSource->GetVertex(Vertices[i]);
103   Вызывает ModifiedBounds.Contain(Point)
104   Вызывает FSparseDynamicPointOctree3::InsertPoint(Vertices[i], Point)
```

<a id="sym-1435587"></a>

## UE::Geometry::TDynamicVerticesOctree3::InsertVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 111 · function

```
void UE::Geometry::TDynamicVerticesOctree3::InsertVertices(const TSet<int> & Vertices)
```

AST · строки 111–119

```
113 Перебор — for (int VertexID : Vertices)
115   Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
116   Вызывает ModifiedBounds.Contain(Point)
117   Вызывает FSparseDynamicPointOctree3::InsertPoint(VertexID, Point)
```

<a id="sym-1435588"></a>

## UE::Geometry::TDynamicVerticesOctree3::RemovePoint

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 125 · function

```
bool UE::Geometry::TDynamicVerticesOctree3::RemovePoint(int32 VertexID)
```

AST · строки 125–130

```
127 Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
128 Вызывает ModifiedBounds.Contain(Point)
129 Возвращает FSparseDynamicPointOctree3::RemovePoint(VertexID)
```

<a id="sym-1435589"></a>

## UE::Geometry::TDynamicVerticesOctree3::RemoveVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 135 · function

```
void UE::Geometry::TDynamicVerticesOctree3::RemoveVertices(const TArray<int> & Vertices)
```

AST · строки 135–144

```
137 Объявляет — int N = Vertices.Num();
138 Цикл — for ( int i = 0; i < N; ++i )
140   Объявляет — FVector3d Point = VertexSource->GetVertex(Vertices[i]);
141   Вызывает ModifiedBounds.Contain(Point)
142   Вызывает FSparseDynamicPointOctree3::RemovePoint(Vertices[i])
```

<a id="sym-1435590"></a>

## UE::Geometry::TDynamicVerticesOctree3::RemoveVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 149 · function

```
void UE::Geometry::TDynamicVerticesOctree3::RemoveVertices(const TSet<int> & Vertices)
```

AST · строки 149–157

```
151 Перебор — for (int VertexID : Vertices)
153   Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
154   Вызывает ModifiedBounds.Contain(Point)
155   Вызывает FSparseDynamicPointOctree3::RemovePoint(VertexID)
```

<a id="sym-1435591"></a>

## UE::Geometry::TDynamicVerticesOctree3::ReinsertVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 164 · function

```
void UE::Geometry::TDynamicVerticesOctree3::ReinsertVertices(const EnumerableType & Vertices)
```

AST · строки 164–172

```
166 Перебор — for (int VertexID : Vertices)
168   Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
169   Вызывает ModifiedBounds.Contain(Point)
170   Вызывает FSparseDynamicPointOctree3::ReinsertPoint(VertexID, Point)
```

<a id="sym-1435592"></a>

## UE::Geometry::TDynamicVerticesOctree3::ReinsertFilteredVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 178 · function

```
void UE::Geometry::TDynamicVerticesOctree3::ReinsertFilteredVertices(const EnumerableType & Vertices,TFunctionRef<bool (int32)> ShouldSkip)
```

AST · строки 178–189

```
180 Перебор — for (int32 VertexID : Vertices)
182   Если (!ShouldSkip(VertexID))
184     Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
185     Вызывает ModifiedBounds.Contain(Point)
186     Вызывает FSparseDynamicPointOctree3::ReinsertPoint(VertexID, Point)
```

<a id="sym-1435593"></a>

## UE::Geometry::TDynamicVerticesOctree3::NotifyPendingModification

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 195 · function

```
void UE::Geometry::TDynamicVerticesOctree3::NotifyPendingModification(int VertexID)
```

AST · строки 195–199

```
197 Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
198 Вызывает ModifiedBounds.Contain(Point)
```

<a id="sym-1435594"></a>

## UE::Geometry::TDynamicVerticesOctree3::NotifyPendingModification

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 204 · function

```
void UE::Geometry::TDynamicVerticesOctree3::NotifyPendingModification(const TSet<int> & Vertices)
```

AST · строки 204–211

```
206 Перебор — for (int VertexID : Vertices)
208   Объявляет — FVector3d Point = VertexSource->GetVertex(VertexID);
209   Вызывает ModifiedBounds.Contain(Point)
```

<a id="sym-1435595"></a>

## UE::Geometry::TDynamicVerticesOctree3::FindNearestHitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 217 · function

```
int32 UE::Geometry::TDynamicVerticesOctree3::FindNearestHitVertex(const FRay3d & Ray,double MaxDistance=TNumericLimits<double>::Max ()) const
```

AST · строки 217–226

```
220 Возвращает FSparseDynamicPointOctree3::FindNearestHitPoint(Ray, [this](int vid, const FRay3d& Ray) { FVector3d Point = VertexSource->GetVertex(vid); FLinearIntersection Hit = IntersectionUtil::RaySphereIntersection(Ray.Origin, Ray.Direction, Point, HitSphereRadius); return (Hit.intersects) ? Hit.parameter.Min : TNumericLimits<double>::Max(); }, MaxDistance)
```

<a id="sym-1435596"></a>

## UE::Geometry::TDynamicVerticesOctree3::FindNearestHitVertex::__anonde2512800202

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 221 · function

```
UE::Geometry::TDynamicVerticesOctree3::FindNearestHitVertex::__anonde2512800202(int vid, const FRay3d& Ray)
```

Лямбда AST · строки 221–225

```
221 Захват лямбды — [this]
222 Объявляет — FVector3d Point = VertexSource->GetVertex(vid);
223 Объявляет — FLinearIntersection Hit = IntersectionUtil::RaySphereIntersection(Ray.Origin, Ray.Direction, Point, HitSphereRadius);
224 Возвращает (Hit.intersects) ? Hit.parameter.Min : TNumericLimits<double>::Max()
```

<a id="sym-1435597"></a>

## UE::Geometry::TDynamicVerticesOctree3::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 232 · function

```
void UE::Geometry::TDynamicVerticesOctree3::CheckValidity(EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check,bool bVerbose=false,bool bFailOnMissingPoints=false) const
```

AST · строки 232–241

```
237 Вызывает FSparseDynamicPointOctree3::CheckValidity( [&](int vid) { return VertexSource->IsVertex(vid); }, [this](int vid) { return VertexSource->GetVertex(vid); }, FailMode, bVerbose, bFailOnMissingPoints)
```

<a id="sym-1435598"></a>

## UE::Geometry::TDynamicVerticesOctree3::CheckValidity::__anonde2512800302

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 238 · function

```
UE::Geometry::TDynamicVerticesOctree3::CheckValidity::__anonde2512800302(int vid)
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [&]
238 Возвращает VertexSource->IsVertex(vid)
```

<a id="sym-1435599"></a>

## UE::Geometry::TDynamicVerticesOctree3::CheckValidity::__anonde2512800402

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicVerticesOctree3.h, строка 239 · function

```
UE::Geometry::TDynamicVerticesOctree3::CheckValidity::__anonde2512800402(int vid)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this]
239 Возвращает VertexSource->GetVertex(vid)
```

<a id="sym-1435600"></a>

## UE::Geometry::FVertexInfo::FVertexInfo

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 24 · prototype

```
UE::Geometry::FVertexInfo::FVertexInfo()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435601"></a>

## UE::Geometry::FVertexInfo::FVertexInfo

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 25 · function

```
UE::Geometry::FVertexInfo::FVertexInfo(const FVector3d & PositionIn)
```

AST · строки 25–26

```
26 Инициализирует — : Position{ PositionIn }
26 Пустое тело функции.
```

<a id="sym-1435602"></a>

## UE::Geometry::FVertexInfo::FVertexInfo

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 27 · function

```
UE::Geometry::FVertexInfo::FVertexInfo(const FVector3d & PositionIn,const FVector3f & NormalIn)
```

AST · строки 27–28

```
28 Инициализирует — : Position{ PositionIn }, Normal{ NormalIn }, bHaveN{ true }
28 Пустое тело функции.
```

<a id="sym-1435603"></a>

## UE::Geometry::FVertexInfo::FVertexInfo

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 29 · function

```
UE::Geometry::FVertexInfo::FVertexInfo(const FVector3d & PositionIn,const FVector3f & NormalIn,const FVector3f & ColorIn)
```

AST · строки 29–30

```
30 Инициализирует — : Position{ PositionIn }, Normal{ NormalIn }, Color{ ColorIn }, bHaveN{ true }, bHaveC{true}
30 Пустое тело функции.
```

<a id="sym-1435604"></a>

## UE::Geometry::FVertexInfo::FVertexInfo

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 31 · function

```
UE::Geometry::FVertexInfo::FVertexInfo(const FVector3d & PositionIn,const FVector3f & NormalIn,const FVector3f & ColorIn,const FVector2f & UVIn)
```

AST · строки 31–32

```
32 Инициализирует — : Position{ PositionIn }, Normal{ NormalIn }, Color{ ColorIn }, UV{ UVIn }, bHaveN{ true }, bHaveC{true}, bHaveUV{true}
32 Пустое тело функции.
```

<a id="sym-1435605"></a>

## UE::Geometry::FMeshTriEdgeID::FMeshTriEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 61 · function

```
UE::Geometry::FMeshTriEdgeID::FMeshTriEdgeID()
```

AST · строки 61–65

```
63 Записывает в TriEdgeIndex значение 0
64 Записывает в TriangleID значение 0
```

<a id="sym-1435606"></a>

## UE::Geometry::FMeshTriEdgeID::FMeshTriEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 71 · function

```
UE::Geometry::FMeshTriEdgeID::FMeshTriEdgeID(int32 TriangleIDIn,int32 EdgeIndexIn)
```

AST · строки 71–77

```
73 Вызывает checkSlow(EdgeIndexIn >= 0 && EdgeIndexIn <= 2)
74 Вызывает checkSlow(TriangleIDIn >= 0 && TriangleIDIn < (1<<30))
75 Записывает в TriEdgeIndex значение (unsigned int)EdgeIndexIn
76 Записывает в TriangleID значение (unsigned int)TriangleIDIn
```

<a id="sym-1435607"></a>

## UE::Geometry::FMeshTriEdgeID::FMeshTriEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 82 · function

```
UE::Geometry::FMeshTriEdgeID::FMeshTriEdgeID(uint32 EncodedEdgeKey)
```

AST · строки 82–86

```
84 Записывает в TriangleID значение EncodedEdgeKey & 0x8FFFFFFF
85 Записывает в TriEdgeIndex значение (EncodedEdgeKey & 0xC0000000) >> 30
```

<a id="sym-1435608"></a>

## UE::Geometry::FMeshTriEdgeID::Encoded

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 91 · function

```
uint32 UE::Geometry::FMeshTriEdgeID::Encoded() const
```

AST · строки 91–94

```
93 Возвращает (TriEdgeIndex << 30) | TriangleID
```

<a id="sym-1435609"></a>

## UE::Geometry::FMeshTriOrderedEdgeID::FMeshTriOrderedEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 124 · function

```
UE::Geometry::FMeshTriOrderedEdgeID::FMeshTriOrderedEdgeID()
```

AST · строки 124–129

```
126 Записывает в TriangleID значение IndexConstants::InvalidID
127 Записывает в VertIndexA значение 0
128 Записывает в VertIndexB значение 0
```

<a id="sym-1435610"></a>

## UE::Geometry::FMeshTriOrderedEdgeID::FMeshTriOrderedEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/InfoTypes.h, строка 131 · function

```
UE::Geometry::FMeshTriOrderedEdgeID::FMeshTriOrderedEdgeID(int32 TriangleIDIn,int32 VertexIndexA,int32 VertexIndexB)
```

AST · строки 131–138

```
133 Вызывает checkSlow(VertexIndexA >= 0 && VertexIndexA <= 2)
134 Вызывает checkSlow(VertexIndexB >= 0 && VertexIndexB <= 2)
135 Записывает в TriangleID значение TriangleIDIn
136 Записывает в VertIndexA значение VertexIndexA
137 Записывает в VertIndexB значение VertexIndexB
```

<a id="sym-1435611"></a>

## UE::Geometry::MakeTransformedDynamicMeshAdapter

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAdapterUtil.h, строка 24 · prototype

```
FTriangleMeshAdapterd UE::Geometry::MakeTransformedDynamicMeshAdapter(const FDynamicMesh3 * Mesh,FTransform3d Transform)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433196)

Комментарий исходника

```
@return Transformed adapter of a FDynamicMesh
```

<a id="sym-1435612"></a>

## UE::Geometry::MakeDynamicMeshAdapter

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAdapterUtil.h, строка 29 · prototype

```
FTriangleMeshAdapterd UE::Geometry::MakeDynamicMeshAdapter(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433198)

Комментарий исходника

```
@return 1:1 adapter of a FDynamicMesh; can be used as a starting point to create other adapters
```

<a id="sym-1435613"></a>

## UE::Geometry::MakeVerticesAdapter

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAdapterUtil.h, строка 34 · prototype

```
FPointSetAdapterd UE::Geometry::MakeVerticesAdapter(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433168)

Комментарий исходника

```
@return Mesh vertices as a point set
```

<a id="sym-1435614"></a>

## UE::Geometry::MakePointsAdapter

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAdapterUtil.h, строка 39 · prototype

```
FPointSetAdapterd UE::Geometry::MakePointsAdapter(const FDynamicPointSet3d * PointSet)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433161)

Комментарий исходника

```
@return PointSet points as a point set
```

<a id="sym-1435615"></a>

## UE::Geometry::MakeTriCentroidsAdapter

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAdapterUtil.h, строка 44 · prototype

```
FPointSetAdapterd UE::Geometry::MakeTriCentroidsAdapter(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433175)

Комментарий исходника

```
@return Mesh triangle centroids as a point set
```

<a id="sym-1435616"></a>

## UE::Geometry::MakeEdgeMidpointsAdapter

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAdapterUtil.h, строка 49 · prototype

```
FPointSetAdapterd UE::Geometry::MakeEdgeMidpointsAdapter(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433182)

Комментарий исходника

```
@return mesh edge midpoints as a point set
```

<a id="sym-1435617"></a>

## UE::Geometry::MakeBoundaryEdgeMidpointsAdapter

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAdapterUtil.h, строка 54 · prototype

```
FPointSetAdapterd UE::Geometry::MakeBoundaryEdgeMidpointsAdapter(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433189)

Комментарий исходника

```
@return Mesh boundary edge midpoints as a point set
```

<a id="sym-1435618"></a>

## UE::Geometry::CompactAttributeValues

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAttributeUtil.h, строка 35 · prototype

```
bool UE::Geometry::CompactAttributeValues(const FDynamicMesh3 & Mesh,TDynamicMeshScalarTriangleAttribute<int32> & TriangleAttrib,FInterval1i & OldMaxAttributeRangeOut,int & NewMaxAttributeValueOut,TArray<int32> & OldToNewMapOut,TArray<int32> & NewToOldMapOut,bool & bWasCompactOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433208)

Комментарий исходника

```
Compact the values of an integer Triangle Attribute, ie so that the attribute values are dense in range 0..N.
Useful for (eg) compacting MaterialIDs or Polygroups.
Note that this function cannot tell if values were removed from the "end" of the attribute value list. Some care must 
be taken in calling code to handle this case if using this function to determine whether compaction of other data structures is needed.
Currently OldToNewMapOut and NewToOldMapOut are always populated even if the input is compact. 
@param OldMaxAttributeRangeOut min and max input attribute values, ie pre-compaction
@param NewMaxAttributeValueOut new max attribute value after compacting.
@param OldToNewMapOut generated mapping from previous IDs to new IDs (ie size is maximum input attrib value (+1), will contain InvalidID for any compacted values )
@param NewToOldMapOut generated mapping from new IDs to previous IDs (ie size is maximum output attribute value (+1), no invalid values)
@param bWasCompactOut set to true if the attribute set was already compact, IE was not modified by the operation
@return true on success (including if already compact). false if any Attribute Values were negative/InvalidID, cannot compact in this case
```

<a id="sym-1435619"></a>

## UE::Geometry::CopyVertexUVsToOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAttributeUtil.h, строка 50 · prototype

```
bool UE::Geometry::CopyVertexUVsToOverlay(const FDynamicMesh3 & Mesh,FDynamicMeshUVOverlay & UVOverlayOut,bool bCompactElements=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433209)

Комментарий исходника

```
Copies vertex UVs to a given overlay (clearing it before use if it has any elements).

@param bCompactElements If true, elements are compacted in the overlay
@return true if successful
```

<a id="sym-1435620"></a>

## UE::Geometry::CopyVertexNormalsToOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshAttributeUtil.h, строка 61 · prototype

```
bool UE::Geometry::CopyVertexNormalsToOverlay(const FDynamicMesh3 & Mesh,FDynamicMeshNormalOverlay & NormalOverlayOut,bool bCompactElements=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433210)

Комментарий исходника

```
Copies vertex normals to a given overlay (clearing it before use if it has any elements).

@param bCompactElements If true, elements are compacted in the overlay
@return true if successful
```

<a id="sym-1435621"></a>

## UE::Geometry::FMeshBones::GetBoneChildren

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshBones.h, строка 34 · prototype

```
bool UE::Geometry::FMeshBones::GetBoneChildren(const FDynamicMesh3 & Mesh,int32 BoneIndex,TArray<int32> & ChildrenIndices,bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433211)

Комментарий исходника

```
Return an array of indices into the bone attribute arrays of all the children of the bone. Optionally, recursively
add all grandchildren via a breadth-first search.

@param BoneIndex the index of the bone whose children we are requesting
@param bRecursive if true, recursively add all grandchildren
```

<a id="sym-1435622"></a>

## UE::Geometry::FMeshBones::GetBonesInIncreasingOrder

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshBones.h, строка 50 · prototype

```
bool UE::Geometry::FMeshBones::GetBonesInIncreasingOrder(const FDynamicMesh3 & Mesh,TArray<FName> & BoneNames,TArray<int32> & BoneParentIdx,TArray<FTransform> & BonePose,bool & bOrderChanged)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433212)

Комментарий исходника

```
Create bone data arrays that can be used to create a FReferenceSkeleton.

@param bOrderChanged true, if the order of the bones in the output data arrays is different than
                     the order in the mesh bone attribute

@return false if the dynamic mesh has no bone attributes

@note the order of the bones in the output arrays might be different than the order of the bones in
the mesh bone attribute. The reference skeleton expects the parent bone to always have a lower index than the
children. This doesn't have to be true for dynamic mesh bone attributes. You can use
TDynamicVertexSkinWeightsAttribute::ReindexBoneIndicesToSkeleton method to reindex the skinning weights if the
order changed (bOutOrderChanged == true).
```

<a id="sym-1435623"></a>

## UE::Geometry::FMeshBones::CombineLodBonesToReferenceSkeleton

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshBones.h, строка 66 · prototype

```
bool UE::Geometry::FMeshBones::CombineLodBonesToReferenceSkeleton(const TArray<FDynamicMesh3> & Meshes,TArray<FName> & BoneNames,TArray<int32> & BoneParentIdx,TArray<FTransform> & BonePose,bool & bOrderChanged)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433213)

Комментарий исходника

```
Create a superset reference skeleton out of all the bones in the mesh Lods. 

@param bOrderChanged true, if all Lods have the same bone attributes and they are ordered correctly such that 
                     the parent bone always has a lower index than the children. Hence the arrays can be directly
                     added to an empty FReferenceSkeleton instance.

@return false if one of the Lods has no bone attributes or Lods have incompatible skeletons
```

<a id="sym-1435624"></a>

## UE::Geometry::FMeshIndexMappings::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 34 · prototype

```
void UE::Geometry::FMeshIndexMappings::Initialize(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433214)

Комментарий исходника

```
Size internal arrays-of-maps to be suitable for this Mesh
```

<a id="sym-1435625"></a>

## UE::Geometry::FMeshIndexMappings::InvalidID

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 37 · function

```
int UE::Geometry::FMeshIndexMappings::InvalidID() const
```

Возвращает результат VertexMap.UnmappedID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает VertexMap.UnmappedID()
```

<a id="sym-1435626"></a>

## UE::Geometry::FMeshIndexMappings::Reset

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 39 · function

```
void UE::Geometry::FMeshIndexMappings::Reset()
```

AST · строки 39–53

```
41 Вызывает VertexMap.Reset()
42 Вызывает TriangleMap.Reset()
43 Вызывает GroupMap.Reset()
44 Вызывает ColorMap.Reset()
45 Перебор — for (FIndexMapi& UVMap : UVMaps)
47   Вызывает UVMap.Reset()
49 Перебор — for (FIndexMapi& NormalMap : NormalMaps)
51   Вызывает NormalMap.Reset()
```

<a id="sym-1435627"></a>

## UE::Geometry::FMeshIndexMappings::ResetTriangleMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 55 · function

```
void UE::Geometry::FMeshIndexMappings::ResetTriangleMap()
```

Передаёт управление TriangleMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает TriangleMap.Reset()
```

<a id="sym-1435628"></a>

## UE::Geometry::FMeshIndexMappings::GetVertexMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 60 · function

```
FIndexMapi & UE::Geometry::FMeshIndexMappings::GetVertexMap()
```

Границы Ctags · строки 60–60

```
60 Возвращает VertexMap
```

<a id="sym-1435629"></a>

## UE::Geometry::FMeshIndexMappings::GetVertexMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 61 · function

```
const FIndexMapi & UE::Geometry::FMeshIndexMappings::GetVertexMap() const
```

Границы Ctags · строки 61–61

```
61 Возвращает VertexMap
```

<a id="sym-1435630"></a>

## UE::Geometry::FMeshIndexMappings::SetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 62 · function

```
void UE::Geometry::FMeshIndexMappings::SetVertex(int FromID,int ToID)
```

Передаёт управление VertexMap.Add с аргументами FromID, ToID. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает VertexMap.Add(FromID, ToID)
```

<a id="sym-1435631"></a>

## UE::Geometry::FMeshIndexMappings::GetNewVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 63 · function

```
int UE::Geometry::FMeshIndexMappings::GetNewVertex(int FromID) const
```

Возвращает результат VertexMap.GetTo с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает VertexMap.GetTo(FromID)
```

<a id="sym-1435632"></a>

## UE::Geometry::FMeshIndexMappings::ContainsVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 64 · function

```
bool UE::Geometry::FMeshIndexMappings::ContainsVertex(int FromID) const
```

Возвращает результат VertexMap.ContainsFrom с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает VertexMap.ContainsFrom(FromID)
```

<a id="sym-1435633"></a>

## UE::Geometry::FMeshIndexMappings::GetTriangleMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 66 · function

```
FIndexMapi & UE::Geometry::FMeshIndexMappings::GetTriangleMap()
```

Границы Ctags · строки 66–66

```
66 Возвращает TriangleMap
```

<a id="sym-1435634"></a>

## UE::Geometry::FMeshIndexMappings::GetTriangleMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 67 · function

```
const FIndexMapi & UE::Geometry::FMeshIndexMappings::GetTriangleMap() const
```

Границы Ctags · строки 67–67

```
67 Возвращает TriangleMap
```

<a id="sym-1435635"></a>

## UE::Geometry::FMeshIndexMappings::SetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 68 · function

```
void UE::Geometry::FMeshIndexMappings::SetTriangle(int FromID,int ToID)
```

Передаёт управление TriangleMap.Add с аргументами FromID, ToID. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает TriangleMap.Add(FromID, ToID)
```

<a id="sym-1435636"></a>

## UE::Geometry::FMeshIndexMappings::GetNewTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 69 · function

```
int UE::Geometry::FMeshIndexMappings::GetNewTriangle(int FromID) const
```

Возвращает результат TriangleMap.GetTo с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает TriangleMap.GetTo(FromID)
```

<a id="sym-1435637"></a>

## UE::Geometry::FMeshIndexMappings::ContainsTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 70 · function

```
bool UE::Geometry::FMeshIndexMappings::ContainsTriangle(int FromID) const
```

Возвращает результат TriangleMap.ContainsFrom с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает TriangleMap.ContainsFrom(FromID)
```

<a id="sym-1435638"></a>

## UE::Geometry::FMeshIndexMappings::GetGroupMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 72 · function

```
FIndexMapi & UE::Geometry::FMeshIndexMappings::GetGroupMap()
```

Границы Ctags · строки 72–72

```
72 Возвращает GroupMap
```

<a id="sym-1435639"></a>

## UE::Geometry::FMeshIndexMappings::GetGroupMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 73 · function

```
const FIndexMapi & UE::Geometry::FMeshIndexMappings::GetGroupMap() const
```

Границы Ctags · строки 73–73

```
73 Возвращает GroupMap
```

<a id="sym-1435640"></a>

## UE::Geometry::FMeshIndexMappings::SetGroup

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 74 · function

```
void UE::Geometry::FMeshIndexMappings::SetGroup(int FromID,int ToID)
```

Передаёт управление GroupMap.Add с аргументами FromID, ToID. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает GroupMap.Add(FromID, ToID)
```

<a id="sym-1435641"></a>

## UE::Geometry::FMeshIndexMappings::GetNewGroup

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 75 · function

```
int UE::Geometry::FMeshIndexMappings::GetNewGroup(int FromID) const
```

Возвращает результат GroupMap.GetTo с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает GroupMap.GetTo(FromID)
```

<a id="sym-1435642"></a>

## UE::Geometry::FMeshIndexMappings::ContainsGroup

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 76 · function

```
bool UE::Geometry::FMeshIndexMappings::ContainsGroup(int FromID) const
```

Возвращает результат GroupMap.ContainsFrom с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает GroupMap.ContainsFrom(FromID)
```

<a id="sym-1435643"></a>

## UE::Geometry::FMeshIndexMappings::GetUVMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 78 · function

```
FIndexMapi & UE::Geometry::FMeshIndexMappings::GetUVMap(int UVLayer)
```

Возвращает результат индексирования UVMaps значением UVLayer. Проверка допустимости индекса внутри оператора [] зависит от типа UVMaps.

Границы Ctags · строки 78–78

```
78 Возвращает UVMaps[UVLayer]
```

<a id="sym-1435644"></a>

## UE::Geometry::FMeshIndexMappings::GetUVMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 79 · function

```
const FIndexMapi & UE::Geometry::FMeshIndexMappings::GetUVMap(int UVLayer) const
```

Возвращает результат индексирования UVMaps значением UVLayer. Проверка допустимости индекса внутри оператора [] зависит от типа UVMaps.

Границы Ctags · строки 79–79

```
79 Возвращает UVMaps[UVLayer]
```

<a id="sym-1435645"></a>

## UE::Geometry::FMeshIndexMappings::SetUV

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 80 · function

```
void UE::Geometry::FMeshIndexMappings::SetUV(int UVLayer,int FromID,int ToID)
```

AST · строки 80–80

```
80 Вызывает UVMaps[UVLayer].Add(FromID, ToID)
```

<a id="sym-1435646"></a>

## UE::Geometry::FMeshIndexMappings::GetNewUV

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 81 · function

```
int UE::Geometry::FMeshIndexMappings::GetNewUV(int UVLayer,int FromID) const
```

AST · строки 81–81

```
81 Возвращает UVMaps[UVLayer].GetTo(FromID)
```

<a id="sym-1435647"></a>

## UE::Geometry::FMeshIndexMappings::ContainsUV

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 82 · function

```
bool UE::Geometry::FMeshIndexMappings::ContainsUV(int UVLayer,int FromID) const
```

AST · строки 82–82

```
82 Возвращает UVMaps[UVLayer].ContainsFrom(FromID)
```

<a id="sym-1435648"></a>

## UE::Geometry::FMeshIndexMappings::GetNormalMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 84 · function

```
FIndexMapi & UE::Geometry::FMeshIndexMappings::GetNormalMap(int NormalLayer)
```

Возвращает результат индексирования NormalMaps значением NormalLayer. Проверка допустимости индекса внутри оператора [] зависит от типа NormalMaps.

Границы Ctags · строки 84–84

```
84 Возвращает NormalMaps[NormalLayer]
```

<a id="sym-1435649"></a>

## UE::Geometry::FMeshIndexMappings::GetNormalMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 85 · function

```
const FIndexMapi & UE::Geometry::FMeshIndexMappings::GetNormalMap(int NormalLayer) const
```

Возвращает результат индексирования NormalMaps значением NormalLayer. Проверка допустимости индекса внутри оператора [] зависит от типа NormalMaps.

Границы Ctags · строки 85–85

```
85 Возвращает NormalMaps[NormalLayer]
```

<a id="sym-1435650"></a>

## UE::Geometry::FMeshIndexMappings::SetNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 86 · function

```
void UE::Geometry::FMeshIndexMappings::SetNormal(int NormalLayer,int FromID,int ToID)
```

AST · строки 86–86

```
86 Вызывает NormalMaps[NormalLayer].Add(FromID, ToID)
```

<a id="sym-1435651"></a>

## UE::Geometry::FMeshIndexMappings::GetNewNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 87 · function

```
int UE::Geometry::FMeshIndexMappings::GetNewNormal(int NormalLayer,int FromID) const
```

AST · строки 87–87

```
87 Возвращает NormalMaps[NormalLayer].GetTo(FromID)
```

<a id="sym-1435652"></a>

## UE::Geometry::FMeshIndexMappings::ContainsNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 88 · function

```
bool UE::Geometry::FMeshIndexMappings::ContainsNormal(int NormalLayer,int FromID) const
```

AST · строки 88–88

```
88 Возвращает NormalMaps[NormalLayer].ContainsFrom(FromID)
```

<a id="sym-1435653"></a>

## UE::Geometry::FMeshIndexMappings::GetColorMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 90 · function

```
FIndexMapi & UE::Geometry::FMeshIndexMappings::GetColorMap()
```

Границы Ctags · строки 90–90

```
90 Возвращает ColorMap
```

<a id="sym-1435654"></a>

## UE::Geometry::FMeshIndexMappings::GetColorMap

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 91 · function

```
const FIndexMapi & UE::Geometry::FMeshIndexMappings::GetColorMap() const
```

Границы Ctags · строки 91–91

```
91 Возвращает ColorMap
```

<a id="sym-1435655"></a>

## UE::Geometry::FMeshIndexMappings::SetColor

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 92 · function

```
void UE::Geometry::FMeshIndexMappings::SetColor(int FromID,int ToID)
```

Передаёт управление ColorMap.Add с аргументами FromID, ToID. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает ColorMap.Add(FromID, ToID)
```

<a id="sym-1435656"></a>

## UE::Geometry::FMeshIndexMappings::GetNewColor

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 93 · function

```
int UE::Geometry::FMeshIndexMappings::GetNewColor(int FromID) const
```

Возвращает результат ColorMap.GetTo с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает ColorMap.GetTo(FromID)
```

<a id="sym-1435657"></a>

## UE::Geometry::FMeshIndexMappings::ContainsColor

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexMappings.h, строка 94 · function

```
bool UE::Geometry::FMeshIndexMappings::ContainsColor(int FromID) const
```

Возвращает результат ColorMap.ContainsFrom с аргументами FromID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает ColorMap.ContainsFrom(FromID)
```

<a id="sym-1435658"></a>

## UE::Geometry::TriangleToVertexIDs

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 23 · prototype

```
void UE::Geometry::TriangleToVertexIDs(const FDynamicMesh3 * Mesh,TConstArrayView<int> TriangleIDs,TArray<int> & VertexIDsOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433215)

Комментарий исходника

```
Find list of unique vertices that are contained in one or more triangles
@param Mesh input mesh
@param TriangleIDs list of triangle IDs of Mesh
@param VertexIDsOut list of vertices contained by triangles
```

<a id="sym-1435659"></a>

## UE::Geometry::VertexToTriangleOneRing

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 32 · prototype

```
void UE::Geometry::VertexToTriangleOneRing(const FDynamicMesh3 * Mesh,TConstArrayView<int> VertexIDs,TSet<int> & TriangleIDsOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433216)

Комментарий исходника

```
Find all the triangles in all the one rings of a set of vertices
@param Mesh input mesh
@param VertexIDs list of Vertex IDs of Mesh
@param TriangleIDsOut list of triangle IDs where any vertex of triangle touches an element of VertexIDs
```

<a id="sym-1435660"></a>

## UE::Geometry::TrianglesToOverlayElements

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 43 · prototype

```
void UE::Geometry::TrianglesToOverlayElements(const OverlayType * Overlay,EnumeratorType TriangleEnumeration,OutputSetType & ElementsOut)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435669)

Комментарий исходника

```
For a given list/enumeration of Triangles, and an Overlay, find all the Elements in all the Triangles.
Note that if ElementsOut is a TArray, it may include an Element multiple times.
@param Overlay source overlay
@param TriangleEnumeration list of triangles
@param ElementsOut list of elements
```

<a id="sym-1435661"></a>

## UE::Geometry::FindVertexEdgesInTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 51 · prototype

```
FIndex2i UE::Geometry::FindVertexEdgesInTriangle(const FDynamicMesh3 & Mesh,int32 TriangleID,int32 VertexID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433218)

Комментарий исходника

```
Find the two edges in a Triangle that are connected to a given Vertex of the triangle
@return edge pair, or (IndexConstants::InvalidID, IndexConstants::InvalidID) on error
```

<a id="sym-1435662"></a>

## UE::Geometry::FindSharedEdgeInTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 57 · prototype

```
int32 UE::Geometry::FindSharedEdgeInTriangles(const FDynamicMesh3 & Mesh,int32 Triangle0,int32 Triangle1)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433219)

Комментарий исходника

```
@return the ID of the shared edge betwen two given triangles, or IndexConstants::InvalidID if not found / invalid input
```

<a id="sym-1435663"></a>

## UE::Geometry::CollectVertexPositions

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 64 · prototype

```
void UE::Geometry::CollectVertexPositions(const FDynamicMesh3 & Mesh,EnumeratorType Enumeration,SetType & Output)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435667)

Комментарий исходника

```
Call SetType.Add(VertexPosition) for all valid vertex indices in for_each(Enumeration)
```

<a id="sym-1435664"></a>

## UE::Geometry::FindNextAdjacentTriangleAroundVtx

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 73 · prototype

```
FIndex3i UE::Geometry::FindNextAdjacentTriangleAroundVtx(const FDynamicMesh3 * Mesh,int32 VertexID,int32 FromTriangleID,int32 PrevTriangleID,TrisConnectedPredicate TrisConnectedTest)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435668)

Комментарий исходника

```
Walk around VertexID from FromTriangleID to next connected triangle if it exists, walking "away" from PrevTriangleID.
@param TrisConnectedFunc returns true if two triangles should be considered connected, to support breaking at seams/etc that are not in base mesh topology
@return triplet of values (FoundTriangleID, SharedEdgeID, IndexOfEdgeInFromTri), or all IndexConstants::InvalidID if not found
```

<a id="sym-1435665"></a>

## UE::Geometry::SplitBoundaryVertexTrianglesIntoSubsets

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 82 · prototype

```
bool UE::Geometry::SplitBoundaryVertexTrianglesIntoSubsets(const FDynamicMesh3 * Mesh,int32 VertexID,int32 SplitEdgeID,TArray<int32> & TriangleSet0,TArray<int32> & TriangleSet1)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433220)

Комментарий исходника

```
Split the triangle one-ring at VertexID into two triangle sets by "cutting" it with edge SplitEdgeID that is connected to VertexID.
VertexID must be a boundary-vertex of the mesh, otherwise one edge is not enough to "split" it. Bowtie vertices are not supported.
@return false if the split failed, ie the inputs are invalid or one of the output sets is empty
```

<a id="sym-1435666"></a>

## UE::Geometry::SplitInteriorVertexTrianglesIntoSubsets

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 93 · prototype

```
bool UE::Geometry::SplitInteriorVertexTrianglesIntoSubsets(const FDynamicMesh3 * Mesh,int32 VertexID,int32 SplitEdgeID0,int32 SplitEdgeID1,TArray<int32> & TriangleSet0,TArray<int32> & TriangleSet1)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433222)

Комментарий исходника

```
Split the triangle one-ring at VertexID into two triangle sets by "cutting" it with two edges SplitEdgeID0 and SplitEdgeID1 that are both connected to VertexID.
VertexID must be an "interior" vertex of the mesh (ie not on boundary). Bowtie vertices are not supported.
@return false if the split failed, ie the inputs are invalid or one of the output sets is empty
```

<a id="sym-1435667"></a>

## UE::Geometry::CollectVertexPositions

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 112 · function

```
void UE::Geometry::CollectVertexPositions(const FDynamicMesh3 & Mesh,EnumeratorType Enumeration,SetType & Output)
```

AST · строки 112–121

```
114 Перебор — for (int32 vid : Enumeration)
116   Если (Mesh.IsVertex(vid))
118     Вызывает Output.Add(Mesh.GetVertex(vid))
```

<a id="sym-1435668"></a>

## UE::Geometry::FindNextAdjacentTriangleAroundVtx

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 125 · function

```
FIndex3i UE::Geometry::FindNextAdjacentTriangleAroundVtx(const FDynamicMesh3 * Mesh,int32 VertexID,int32 FromTriangleID,int32 PrevTriangleID,TrisConnectedPredicate TrisConnectedTest)
```

AST · строки 125–160

```
129 Вызывает check(Mesh)
132 Объявляет — FIndex3i TriEdges = Mesh->GetTriEdges(FromTriangleID);
133 Объявляет — FIndex3i TriNbrTris;
134 Цикл — for (int32 j = 0; j < 3; ++j)
136   Объявляет — FIndex2i EdgeT = Mesh->GetEdgeT(TriEdges[j]);
137   Записывает в TriNbrTris[j] значение (EdgeT.A == FromTriangleID) ? EdgeT.B : EdgeT.A
142 Цикл — for (int32 j = 0; j < 3; ++j)
144   Если (TriNbrTris[j] != PrevTriangleID && Mesh->IsTriangle(TriNbrTris[j]))
146     Объявляет — FIndex3i TriVerts = Mesh->GetTriangle(TriNbrTris[j]);
147     Если (TriVerts.A == VertexID || TriVerts.B == VertexID || TriVerts.C == VertexID)
150       Если (TrisConnectedTest(FromTriangleID, TriNbrTris[j], TriEdges[j]) == false)
152         Выходит из ближайшего цикла или switch — break;
154       Возвращает FIndex3i(TriNbrTris[j], TriEdges[j], j)
159 Возвращает FIndex3i(IndexConstants::InvalidID, IndexConstants::InvalidID, IndexConstants::InvalidID)
```

<a id="sym-1435669"></a>

## UE::Geometry::TrianglesToOverlayElements

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshIndexUtil.h, строка 165 · function

```
void UE::Geometry::TrianglesToOverlayElements(const OverlayType * Overlay,EnumeratorType TriangleEnumeration,OutputSetType & ElementsOut)
```

AST · строки 165–177

```
167 Перебор — for (int32 TriangleID : TriangleEnumeration)
169   Если ( Overlay->IsSetTriangle(TriangleID) )
171     Объявляет — FIndex3i TriElements = Overlay->GetTriangle(TriangleID);
172     Вызывает ElementsOut.Add(TriElements.A)
173     Вызывает ElementsOut.Add(TriElements.B)
174     Вызывает ElementsOut.Add(TriElements.C)
```

<a id="sym-1435670"></a>

## UE::Geometry::FMeshNormals::FMeshNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 34 · function

```
UE::Geometry::FMeshNormals::FMeshNormals()
```

Выполняет присваивание Mesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в Mesh значение nullptr
```

<a id="sym-1435671"></a>

## UE::Geometry::FMeshNormals::FMeshNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 39 · function

```
UE::Geometry::FMeshNormals::FMeshNormals(const FDynamicMesh3 * Mesh)
```

Передаёт управление SetMesh с аргументами Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SetMesh(Mesh)
```

<a id="sym-1435672"></a>

## UE::Geometry::FMeshNormals::SetMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 45 · function

```
void UE::Geometry::FMeshNormals::SetMesh(const FDynamicMesh3 * MeshIn)
```

Выполняет присваивание this->Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в this->Mesh значение MeshIn
```

<a id="sym-1435673"></a>

## UE::Geometry::FMeshNormals::GetNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 50 · function

```
const TArray<FVector3d> & UE::Geometry::FMeshNormals::GetNormals() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Normals
```

<a id="sym-1435674"></a>

## UE::Geometry::FMeshNormals::MoveNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 55 · function

```
TArray<FVector3d> && UE::Geometry::FMeshNormals::MoveNormals()
```

Возвращает результат MoveTemp с аргументами Normals. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–58

```
57 Возвращает MoveTemp(Normals)
```

<a id="sym-1435675"></a>

## UE::Geometry::FMeshNormals::operator []

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 60 · function

```
FVector3d & UE::Geometry::FMeshNormals::operator [](int i)
```

Возвращает результат индексирования Normals значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Normals.

Границы Ctags · строки 60–60

```
60 Возвращает Normals[i]
```

<a id="sym-1435676"></a>

## UE::Geometry::FMeshNormals::operator []

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 61 · function

```
const FVector3d & UE::Geometry::FMeshNormals::operator [](int i) const
```

Возвращает результат индексирования Normals значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Normals.

Границы Ctags · строки 61–61

```
61 Возвращает Normals[i]
```

<a id="sym-1435677"></a>

## UE::Geometry::FMeshNormals::SetCount

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 67 · prototype

```
void UE::Geometry::FMeshNormals::SetCount(int Count,bool bClearToZero)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433224)

Комментарий исходника

```
Set the size of the Normals array to Count, and optionally clear all values to (0,0,0)
```

<a id="sym-1435678"></a>

## UE::Geometry::FMeshNormals::ComputeVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 72 · function

```
void UE::Geometry::FMeshNormals::ComputeVertexNormals(bool bWeightByArea=true,bool bWeightByAngle=true)
```

Передаёт управление Compute_FaceAvg с аргументами bWeightByArea, bWeightByAngle. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Compute_FaceAvg(bWeightByArea, bWeightByAngle)
```

<a id="sym-1435679"></a>

## UE::Geometry::FMeshNormals::GetVertexNormalsFromOverlayNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 90 · prototype

```
void UE::Geometry::FMeshNormals::GetVertexNormalsFromOverlayNormals(ECombineSplitNormalsMethod CombineSplitNormals=ECombineSplitNormalsMethod::Average)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433226)

Комментарий исходника

```
Fill in per-vertex normals in the FMeshNormals::Normals array by copying normals from the overlay
@param CombineSplitNormals Method to use when copying split normals to per-vertex normals.
```

<a id="sym-1435680"></a>

## UE::Geometry::FMeshNormals::ComputeTriangleNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 95 · function

```
void UE::Geometry::FMeshNormals::ComputeTriangleNormals()
```

Передаёт управление Compute_Triangle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Compute_Triangle()
```

<a id="sym-1435681"></a>

## UE::Geometry::FMeshNormals::SetDegenerateTriangleNormalsToNeighborNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 110 · prototype

```
void UE::Geometry::FMeshNormals::SetDegenerateTriangleNormalsToNeighborNormal()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433232)

Комментарий исходника

```
Assumes that ComputeTriangleNormals() has already been run.

Looks through the normals for any that are zero, and tries to set them to the normal of 
some neighboring triangle, preferring the triangle on its longer side if possible. This is 
useful for finding connected components based on normals, as it prevents degenerate triangles
with 0 normals from connecting otherwise disconnected components.
This won't help if a whole mesh componenent is entirely made of such degenerate triangles
(which is usually ok).
```

<a id="sym-1435682"></a>

## UE::Geometry::FMeshNormals::RecomputeOverlayNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 116 · function

```
void UE::Geometry::FMeshNormals::RecomputeOverlayNormals(const FDynamicMeshNormalOverlay * NormalOverlay,bool bWeightByArea=true,bool bWeightByAngle=true)
```

Передаёт управление Compute_Overlay_FaceAvg с аргументами NormalOverlay, bWeightByArea, bWeightByAngle. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Compute_Overlay_FaceAvg(NormalOverlay, bWeightByArea, bWeightByAngle)
```

<a id="sym-1435683"></a>

## UE::Geometry::FMeshNormals::CopyToVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 127 · prototype

```
void UE::Geometry::FMeshNormals::CopyToVertexNormals(FDynamicMesh3 * SetMesh,bool bInvert=false) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433225)

Комментарий исходника

```
Copy the current set of normals to the vertex normals of SetMesh
@warning assumes that the computed normals are vertex normals
@param bInvert if true, normals are flipped
```

<a id="sym-1435684"></a>

## UE::Geometry::FMeshNormals::CopyToOverlay

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 134 · prototype

```
void UE::Geometry::FMeshNormals::CopyToOverlay(FDynamicMeshNormalOverlay * NormalOverlay,bool bInvert=false) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433227)

Комментарий исходника

```
Copy the current set of normals to the NormalOverlay attribute layer
@warning assumes that the computed normals are attribute normals
@param bInvert if true, normals are flipped
```

<a id="sym-1435685"></a>

## UE::Geometry::FMeshNormals::QuickComputeVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 141 · prototype

```
void UE::Geometry::FMeshNormals::QuickComputeVertexNormals(FDynamicMesh3 & Mesh,bool bInvert=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433236)

Комментарий исходника

```
Compute per-vertex normals for the given Mesh
@param bInvert if true, normals are flipped
```

<a id="sym-1435686"></a>

## UE::Geometry::FMeshNormals::SmoothVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 147 · prototype

```
void UE::Geometry::FMeshNormals::SmoothVertexNormals(FDynamicMesh3 & Mesh,int32 SmoothingRounds,double SmoothingAlpha)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433237)

Комментарий исходника

```
Apply rounds of explicit uniform-weighted normal smoothing to the VertexNormals attribute of the given Mesh.
```

<a id="sym-1435687"></a>

## UE::Geometry::FMeshNormals::QuickComputeVertexNormalsForTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 156 · prototype

```
void UE::Geometry::FMeshNormals::QuickComputeVertexNormalsForTriangles(FDynamicMesh3 & Mesh,const TArray<int32> & Triangles,bool bWeightByArea=true,bool bWeightByAngle=true,bool bInvert=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433240)

Комментарий исходника

```
Compute per-vertex normals for the vertices of a set of triangles of a Mesh
@param bWeightByArea weight neighbor triangles by area
@param bWeightByAngle weight neighbor triangles by angle
@param bInvert if true, normals are flipped
```

<a id="sym-1435688"></a>

## UE::Geometry::FMeshNormals::ComputeVertexNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 165 · prototype

```
FVector3d UE::Geometry::FMeshNormals::ComputeVertexNormal(const FDynamicMesh3 & Mesh,int VertIdx,bool bWeightByArea=true,bool bWeightByAngle=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433249)

Комментарий исходника

```
Compute normal at mesh vertex by weighted sum of one-ring triangle normals. Can optionally weight by area, angle, or both (averaged)
@param bWeightByArea weight neighbor triangles by area
@param bWeightByAngle weight neighbor triangles by angle
@return the vertex normal at vertex VertIdx of Mesh.
```

<a id="sym-1435689"></a>

## UE::Geometry::FMeshNormals::ComputeVertexNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 174 · prototype

```
FVector3d UE::Geometry::FMeshNormals::ComputeVertexNormal(const FDynamicMesh3 & Mesh,int32 VertIdx,TFunctionRef<bool (int32)> TriangleFilterFunc,bool bWeightByArea=true,bool bWeightByAngle=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433251)

Комментарий исходника

```
Compute normal at mesh vertex by weighted sum of subset of one-ring triangle normals. Can optionally weight by area, angle, or both (averaged)
@param TriangleFilterFunc Only one-ring triangles for which this function returns true will be included
@param bWeightByArea weight neighbor triangles by area
@param bWeightByAngle weight neighbor triangles by angle
@return the vertex normal at vertex VertIdx of Mesh.
```

<a id="sym-1435690"></a>

## UE::Geometry::FMeshNormals::ComputeOverlayNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 182 · prototype

```
FVector3d UE::Geometry::FMeshNormals::ComputeOverlayNormal(const FDynamicMesh3 & Mesh,const FDynamicMeshNormalOverlay * NormalOverlay,int ElemIdx,bool bWeightByArea=true,bool bWeightByAngle=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433253)

Комментарий исходника

```
@return the computed overlay normal at an element of the overlay (ie based on normals of triangles connected to this element)
@param bWeightByArea weight neighbor triangles by area
@param bWeightByAngle weight neighbor triangles by angle
```

<a id="sym-1435691"></a>

## UE::Geometry::FMeshNormals::InitializeOverlayToPerVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 188 · prototype

```
void UE::Geometry::FMeshNormals::InitializeOverlayToPerVertexNormals(FDynamicMeshNormalOverlay * NormalOverlay,bool bUseMeshVertexNormalsIfAvailable=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433255)

Комментарий исходника

```
Initialize the given NormalOverlay with per-vertex normals, ie single overlay element for each mesh vertex.
@param bUseMeshVertexNormalsIfAvailable if true and the parent mesh has per-vertex normals, use them instead of calculating new ones
```

<a id="sym-1435692"></a>

## UE::Geometry::FMeshNormals::InitializeOverlayToPerTriangleNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 194 · prototype

```
void UE::Geometry::FMeshNormals::InitializeOverlayToPerTriangleNormals(FDynamicMeshNormalOverlay * NormalOverlay)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433256)

Комментарий исходника

```
Initialize the given NormalOverlay with per-face normals, ie separate overlay element for each vertex of each triangle.
```

<a id="sym-1435693"></a>

## UE::Geometry::FMeshNormals::InitializeOverlayTopologyFromOpeningAngle

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 197 · prototype

```
void UE::Geometry::FMeshNormals::InitializeOverlayTopologyFromOpeningAngle(const FDynamicMesh3 * Mesh,FDynamicMeshNormalOverlay * NormalOverlay,double AngleThresholdDeg)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433257)

<a id="sym-1435694"></a>

## UE::Geometry::FMeshNormals::InitializeOverlayTopologyFromFaceGroups

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 200 · prototype

```
void UE::Geometry::FMeshNormals::InitializeOverlayTopologyFromFaceGroups(const FDynamicMesh3 * Mesh,FDynamicMeshNormalOverlay * NormalOverlay)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433259)

<a id="sym-1435695"></a>

## UE::Geometry::FMeshNormals::InitializeMeshToPerTriangleNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 206 · prototype

```
void UE::Geometry::FMeshNormals::InitializeMeshToPerTriangleNormals(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433261)

Комментарий исходника

```
Initialize the given Mesh with per-face normals, ie separate overlay element for each vertex of each triangle.
```

<a id="sym-1435696"></a>

## UE::Geometry::FMeshNormals::InitializeOverlayRegionToPerVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 213 · prototype

```
void UE::Geometry::FMeshNormals::InitializeOverlayRegionToPerVertexNormals(FDynamicMeshNormalOverlay * NormalOverlay,const TArray<int32> & Triangles)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433262)

Комментарий исходника

```
Initialize the given triangles of NormalOverlay with per-vertex normals, ie single overlay element for each mesh vertex.
Only the triangles included in the region are considered when calculating per-vertex normals.
```

<a id="sym-1435697"></a>

## UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 219 · prototype

```
bool UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(FDynamicMesh3 & Mesh,bool bInvert=false,bool bWeightByArea=true,bool bWeightByAngle=true,bool bParallelCompute=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433243)

Комментарий исходника

```
Compute overlay normals for the given mesh
@param bInvert if true, normals are flipped
```

<a id="sym-1435698"></a>

## UE::Geometry::FMeshNormals::RecomputeOverlayTriNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 224 · prototype

```
bool UE::Geometry::FMeshNormals::RecomputeOverlayTriNormals(FDynamicMesh3 & Mesh,const TArray<int32> & Triangles,bool bWeightByArea=true,bool bWeightByAngle=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433246)

Комментарий исходника

```
Compute overlay normals for the given mesh, for the given set of triangles
```

<a id="sym-1435699"></a>

## UE::Geometry::FMeshNormals::RecomputeOverlayElementNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 229 · prototype

```
bool UE::Geometry::FMeshNormals::RecomputeOverlayElementNormals(FDynamicMesh3 & Mesh,const TArray<int32> & ElementIDs,bool bWeightByArea=true,bool bWeightByAngle=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433247)

Комментарий исходника

```
Compute overlay normals for the given mesh, for the given set of element IDs
```

<a id="sym-1435700"></a>

## UE::Geometry::FMeshNormals::GetVertexWeightsOnTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 239 · prototype

```
FVector3d UE::Geometry::FMeshNormals::GetVertexWeightsOnTriangle(const FDynamicMesh3 * Mesh,int TriID,double TriArea,bool bWeightByArea,bool bWeightByAngle)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433264)

Комментарий исходника

```
Retrieve the area and/or angle weights for each vertex of a triangle
@param Mesh the mesh to query
@param TriID the triangle index of the mesh to query
@param TriArea the area of the triangle
@param bWeightByArea if true, include weighting by the area of the triangle
@param bWeightByAngle if true, include weighting by the interior angles of the triangle
```

<a id="sym-1435701"></a>

## UE::Geometry::FMeshNormals::Compute_FaceAvg_AreaWeighted

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 243 · prototype

```
void UE::Geometry::FMeshNormals::Compute_FaceAvg_AreaWeighted()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433228)

Комментарий исходника

```
Compute per-vertex normals using area-weighted averaging of one-ring triangle normals
```

<a id="sym-1435702"></a>

## UE::Geometry::FMeshNormals::Compute_FaceAvg

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 245 · prototype

```
void UE::Geometry::FMeshNormals::Compute_FaceAvg(bool bWeightByArea,bool bWeightByAngle)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433229)

Комментарий исходника

```
Compute per-vertex normals using a custom combination of area-weighted and angle-weighted averaging of one-ring triangle normals
```

<a id="sym-1435703"></a>

## UE::Geometry::FMeshNormals::Compute_Triangle

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 248 · prototype

```
void UE::Geometry::FMeshNormals::Compute_Triangle()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433230)

Комментарий исходника

```
Compute per-triangle normals
```

<a id="sym-1435704"></a>

## UE::Geometry::FMeshNormals::Compute_Overlay_FaceAvg_AreaWeighted

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 251 · prototype

```
void UE::Geometry::FMeshNormals::Compute_Overlay_FaceAvg_AreaWeighted(const FDynamicMeshNormalOverlay * NormalOverlay)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433235)

Комментарий исходника

```
Recompute the element Normals of the given attribute overlay using area-weighted averaging of one-ring triangle normals
```

<a id="sym-1435705"></a>

## UE::Geometry::FMeshNormals::Compute_Overlay_FaceAvg

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshNormals.h, строка 253 · prototype

```
void UE::Geometry::FMeshNormals::Compute_Overlay_FaceAvg(const FDynamicMeshNormalOverlay * NormalOverlay,bool bWeightByArea,bool bWeightByAngle)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433234)

Комментарий исходника

```
Recompute the element Normals of the given attribute overlay using a custom combination of area-weighted and angle-weighted averaging of one-ring triangle normals
```

<a id="sym-1435706"></a>

## UE::Geometry::TConstObjectSharedAccess::TConstObjectSharedAccess

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshSharingUtil.h, строка 53 · function

```
UE::Geometry::TConstObjectSharedAccess::TConstObjectSharedAccess()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1435707"></a>

## UE::Geometry::TConstObjectSharedAccess::TConstObjectSharedAccess

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshSharingUtil.h, строка 60 · function

```
UE::Geometry::TConstObjectSharedAccess::TConstObjectSharedAccess(const ObjectType * Object)
```

Выполняет присваивание ObjectRawPtr из Object. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в ObjectRawPtr значение Object
```

<a id="sym-1435708"></a>

## UE::Geometry::TConstObjectSharedAccess::TConstObjectSharedAccess

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshSharingUtil.h, строка 68 · function

```
UE::Geometry::TConstObjectSharedAccess::TConstObjectSharedAccess(TSharedPtr<ObjectType> Object)
```

Выполняет присваивание ObjectSharedPtr из Object. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в ObjectSharedPtr значение Object
```

<a id="sym-1435709"></a>

## UE::Geometry::TConstObjectSharedAccess::~TConstObjectSharedAccess

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshSharingUtil.h, строка 73 · function

```
UE::Geometry::TConstObjectSharedAccess::~TConstObjectSharedAccess()
```

AST · строки 73–77

```
75 Вызывает ensureMsgf(ObjectRawPtr == nullptr && ObjectSharedPtr.IsValid() == false, TEXT("TConstObjectSharedAccess::~TConstObjectSharedAccess() : Object was not released!"))
```

<a id="sym-1435710"></a>

## UE::Geometry::TConstObjectSharedAccess::ReleaseSharedObject

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshSharingUtil.h, строка 83 · function

```
void UE::Geometry::TConstObjectSharedAccess::ReleaseSharedObject()
```

AST · строки 83–89

```
85 Вызывает ObjectLock.Lock()
86 Записывает в ObjectRawPtr значение nullptr
87 Записывает в ObjectSharedPtr значение TSharedPtr<ObjectType>()
88 Вызывает ObjectLock.Unlock()
```

<a id="sym-1435711"></a>

## UE::Geometry::TConstObjectSharedAccess::AccessSharedObject

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshSharingUtil.h, строка 96 · function

```
bool UE::Geometry::TConstObjectSharedAccess::AccessSharedObject(TFunctionRef<void (const ObjectType &)> ProcessFunc)
```

AST · строки 96–121

```
98 Объявляет — bool bDone = false;
99 Вызывает ObjectLock.Lock()
100 Если (ObjectRawPtr != nullptr)
102   Вызывает ProcessFunc(*ObjectRawPtr)
103   Записывает в bDone значение true
105 Иначе
105   Если (ObjectSharedPtr.IsValid())
107     Вызывает ProcessFunc(*ObjectSharedPtr)
108     Записывает в bDone значение true
110 Вызывает ObjectLock.Unlock()
112 Если (bDone)
114   Возвращает true
116 Иначе
118   Вызывает ProcessFunc(EmptyObject)
119   Возвращает false
```

<a id="sym-1435712"></a>

## UE::Geometry::FDynamicMeshTangents::FDynamicMeshTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 32 · prototype

```
UE::Geometry::FDynamicMeshTangents::FDynamicMeshTangents(const FDynamicMesh3 * MeshIn)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433265)

<a id="sym-1435713"></a>

## UE::Geometry::FDynamicMeshTangents::HasValidTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 41 · prototype

```
bool UE::Geometry::FDynamicMeshTangents::HasValidTangents(bool bCheckValues=false) const
```

Комментарий исходника

```
Checks the mesh for valid tangents. When bCheckValues == true,
inspects the tangents for invalid values (ex. zero, NaN).

@param bCheckValues inspect tangent values for zero/NaN
@return true if the mesh has valid tangents
```

<a id="sym-1435714"></a>

## UE::Geometry::FDynamicMeshTangents::GetTangentFrame

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 46 · prototype

```
void UE::Geometry::FDynamicMeshTangents::GetTangentFrame(int32 TriangleID,int32 TriVertexIndex,FVector3f & NormalOut,FVector3f & TangentOut,FVector3f & BitangentOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433267)

Комментарий исходника

```
If tangents are available in the overlays, returns them. If only Normal is available, computes orthogonal basis. Falls back to unit axes if no overlays are available.
```

<a id="sym-1435715"></a>

## UE::Geometry::FDynamicMeshTangents::GetTangentVectors

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 50 · prototype

```
void UE::Geometry::FDynamicMeshTangents::GetTangentVectors(int32 TriangleID,int32 TriVertexIndex,const FVector3f & Normal,FVector3f & TangentOut,FVector3f & BitangentOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433268)

Комментарий исходника

```
If tangents are available in the overlays, returns them. Otherwise computes orthogonal basis to Normal argument.
```

<a id="sym-1435716"></a>

## UE::Geometry::FDynamicMeshTangents::GetTangentVectors

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 54 · prototype

```
void UE::Geometry::FDynamicMeshTangents::GetTangentVectors(int32 TriangleID,int32 TriVertexIndex,FVector3f & TangentOut,FVector3f & BitangentOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433269)

Комментарий исходника

```
If tangents are available in the overlays, returns them, otherwise falls back to unit X/Y axes.
```

<a id="sym-1435717"></a>

## UE::Geometry::TMeshTangents::TMeshTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 90 · function

```
UE::Geometry::TMeshTangents::TMeshTangents()
```

Выполняет присваивание Mesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в Mesh значение nullptr
```

<a id="sym-1435718"></a>

## UE::Geometry::TMeshTangents::TMeshTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 95 · function

```
UE::Geometry::TMeshTangents::TMeshTangents(const FDynamicMesh3 * Mesh)
```

Передаёт управление SetMesh с аргументами Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает SetMesh(Mesh)
```

<a id="sym-1435719"></a>

## UE::Geometry::TMeshTangents::SetMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 100 · function

```
void UE::Geometry::TMeshTangents::SetMesh(const FDynamicMesh3 * MeshIn)
```

Выполняет присваивание this->Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в this->Mesh значение MeshIn
```

<a id="sym-1435720"></a>

## UE::Geometry::TMeshTangents::GetTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 105 · function

```
const TArray<TVector<RealType>> & UE::Geometry::TMeshTangents::GetTangents() const
```

Границы Ctags · строки 105–105

```
105 Возвращает Tangents
```

<a id="sym-1435721"></a>

## UE::Geometry::TMeshTangents::GetBitangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 107 · function

```
const TArray<TVector<RealType>> & UE::Geometry::TMeshTangents::GetBitangents() const
```

Границы Ctags · строки 107–107

```
107 Возвращает Bitangents
```

<a id="sym-1435722"></a>

## UE::Geometry::TMeshTangents::GetDegenerateTris

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 109 · function

```
const TArray<int32> & UE::Geometry::TMeshTangents::GetDegenerateTris() const
```

Границы Ctags · строки 109–109

```
109 Возвращает AllDegenerateTris
```

<a id="sym-1435723"></a>

## UE::Geometry::TMeshTangents::GetMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 112 · function

```
const FDynamicMesh3 * UE::Geometry::TMeshTangents::GetMesh() const
```

AST · строки 112–115

```
114 Возвращает Mesh
```

<a id="sym-1435724"></a>

## UE::Geometry::TMeshTangents::InitializeTriVertexTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 126 · function

```
void UE::Geometry::TMeshTangents::InitializeTriVertexTangents(bool bClearToZero)
```

AST · строки 126–129

```
128 Вызывает SetTangentCount(Mesh->MaxTriangleID() * 3, bClearToZero)
```

<a id="sym-1435725"></a>

## UE::Geometry::TMeshTangents::CopyTriVertexTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 135 · prototype

```
void UE::Geometry::TMeshTangents::CopyTriVertexTangents(const TMeshTangents<OtherRealType> & OtherTangents)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435740)

Комментарий исходника

```
Initialize Tangents from other Tangents set
```

<a id="sym-1435726"></a>

## UE::Geometry::TMeshTangents::CopyTriVertexTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 141 · prototype

```
bool UE::Geometry::TMeshTangents::CopyTriVertexTangents(const FDynamicMesh3 & SourceMesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433271)

Комментарий исходника

```
Initialize Tangents from the FDynamicMeshAttributeSet of SourceMesh 
@return false if tangent attributes do not exist
```

<a id="sym-1435727"></a>

## UE::Geometry::TMeshTangents::ComputeTriVertexTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 149 · prototype

```
void UE::Geometry::TMeshTangents::ComputeTriVertexTangents(const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshUVOverlay * UVOverlay,const FComputeTangentsOptions & Options)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433272)

Комментарий исходника

```
Calculate per-triangle tangent spaces based on the given per-triangle normal and UV overlays.
In this mode there is no averaging of tangents across triangles. So if we have N triangles
in the mesh, then 3*N tangents are generated. These tangents are optionally computed in parallel.
```

<a id="sym-1435728"></a>

## UE::Geometry::TMeshTangents::GetPerTriangleTangent

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 156 · function

```
void UE::Geometry::TMeshTangents::GetPerTriangleTangent(int32 TriangleID,int32 TriVertIdx,UE::Math::TVector<RealType> & TangentOut,UE::Math::TVector<RealType> & BitangentOut) const
```

AST · строки 156–161

```
158 Объявляет — int32 k = TriangleID * 3 + TriVertIdx;
159 Записывает в TangentOut значение Tangents[k]
160 Записывает в BitangentOut значение Bitangents[k]
```

<a id="sym-1435729"></a>

## UE::Geometry::TMeshTangents::GetPerTriangleTangent

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 170 · function

```
void UE::Geometry::TMeshTangents::GetPerTriangleTangent(int32 TriangleID,int32 TriVertIdx,VectorType & TangentOut,VectorType & BitangentOut) const
```

AST · строки 170–179

```
172 Объявляет — int32 k = TriangleID * 3 + TriVertIdx;
173 Записывает в TangentOut.X значение (OtherRealType)Tangents[k].X
174 Записывает в TangentOut.Y значение (OtherRealType)Tangents[k].Y
175 Записывает в TangentOut.Z значение (OtherRealType)Tangents[k].Z
176 Записывает в BitangentOut.X значение (OtherRealType)Bitangents[k].X
177 Записывает в BitangentOut.Y значение (OtherRealType)Bitangents[k].Y
178 Записывает в BitangentOut.Z значение (OtherRealType)Bitangents[k].Z
```

<a id="sym-1435730"></a>

## UE::Geometry::TMeshTangents::GetInterpolatedTriangleTangent

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 189 · function

```
void UE::Geometry::TMeshTangents::GetInterpolatedTriangleTangent(int32 TriangleID,const UE::Math::TVector<RealType> & BaryCoords,UE::Math::TVector<RealType> & TangentOut,UE::Math::TVector<RealType> & BitangentOut) const
```

AST · строки 189–207

```
194 Объявляет — int32 k = TriangleID * 3;
195 Если (k >= 0 && (k+2) < Tangents.Num())
197   Записывает в TangentOut значение Blend3(Tangents[k], Tangents[k+1], Tangents[k+2], BaryCoords.X, BaryCoords.Y, BaryCoords.Z)
198   Вызывает Normalize(TangentOut)
199   Записывает в BitangentOut значение Blend3(Bitangents[k], Bitangents[k+1], Bitangents[k+2], BaryCoords.X, BaryCoords.Y, BaryCoords.Z)
200   Вызывает Normalize(BitangentOut)
202 Иначе
204   Записывает в TangentOut значение TVector<RealType>::UnitX()
205   Записывает в BitangentOut значение TVector<RealType>::UnitY()
```

<a id="sym-1435731"></a>

## UE::Geometry::TMeshTangents::SetPerTriangleTangent

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 215 · function

```
void UE::Geometry::TMeshTangents::SetPerTriangleTangent(int TriangleID,int TriVertIdx,const TVector<RealType> & Tangent,const TVector<RealType> & Bitangent)
```

AST · строки 215–220

```
217 Объявляет — int k = TriangleID * 3 + TriVertIdx;
218 Записывает в Tangents[k] значение Tangent
219 Записывает в Bitangents[k] значение Bitangent
```

<a id="sym-1435732"></a>

## UE::Geometry::TMeshTangents::GetTriangleVertexTangentVectors

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 228 · function

```
void UE::Geometry::TMeshTangents::GetTriangleVertexTangentVectors(int32 TriangleID,int32 TriVertexIndex,OtherVectorType & TangentOut,OtherVectorType & BitangentOut) const
```

AST · строки 228–233

```
230 Объявляет — int k = TriangleID * 3 + TriVertexIndex;
231 Записывает в TangentOut значение (OtherVectorType)Tangents[k]
232 Записывает в BitangentOut значение (OtherVectorType)Bitangents[k]
```

<a id="sym-1435733"></a>

## UE::Geometry::TMeshTangents::InitializeTriangleTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 242 · function

```
void UE::Geometry::TMeshTangents::InitializeTriangleTangents(bool bClearToZero)
```

AST · строки 242–245

```
244 Вызывает SetTangentCount(Mesh->MaxTriangleID(), bClearToZero)
```

<a id="sym-1435734"></a>

## UE::Geometry::TMeshTangents::ComputeTriangleTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 251 · prototype

```
void UE::Geometry::TMeshTangents::ComputeTriangleTangents(const FDynamicMeshUVOverlay * UVOverlay,bool bOrthogonalize=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433274)

Комментарий исходника

```
Compute per-triangle tangents for the given UV Overlay. Computation is done in parallel.
@param bOrthogonalize if true, we orthogonalize the tangents by computing the Bitangent sign and regenerating it. Otherwise the tangents are left non-orthogonal.
```

<a id="sym-1435735"></a>

## UE::Geometry::TMeshTangents::CopyToOverlays

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 258 · prototype

```
bool UE::Geometry::TMeshTangents::CopyToOverlays(FDynamicMesh3 & MeshToSet) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433276)

Комментарий исходника

```
Set Tangents on mesh overlays
@param MeshToSet Mesh to copy overlays to; does not need to be the same as the Mesh member of this class
```

<a id="sym-1435736"></a>

## UE::Geometry::TMeshTangents::ComputeDefaultOverlayTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 266 · function

```
bool UE::Geometry::TMeshTangents::ComputeDefaultOverlayTangents(FDynamicMesh3 & Mesh)
```

AST · строки 266–284

```
268 Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh.Attributes();
269 Если (!Attributes)
271   Возвращает false
273 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = Attributes->PrimaryUV();
274 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = Attributes->PrimaryNormals();
275 Если (UVOverlay && NormalOverlay)
277   Объявляет — TMeshTangents Tangents;
278   Вызывает Tangents.SetMesh(&Mesh)
279   Вызывает Tangents.ComputeTriVertexTangents(NormalOverlay, UVOverlay, FComputeTangentsOptions())
280   Вызывает Mesh.Attributes()->EnableTangents()
281   Возвращает Tangents.CopyToOverlays(Mesh)
283 Возвращает false
```

<a id="sym-1435737"></a>

## UE::Geometry::TMeshTangents::SetTangentCount

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 290 · prototype

```
void UE::Geometry::TMeshTangents::SetTangentCount(int Count,bool bClearToZero)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433270)

Комментарий исходника

```
Set the size of the Tangents array to Count, and optionally clear all values to (0,0,0)
```

<a id="sym-1435738"></a>

## UE::Geometry::TMeshTangents::ComputeSeparatePerTriangleTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 293 · prototype

```
void UE::Geometry::TMeshTangents::ComputeSeparatePerTriangleTangents(const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshUVOverlay * UVOverlay,const FComputeTangentsOptions & Options)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433279)

Комментарий исходника

```
calculate per-triangle tangents and then projected to overlay normals at each triangle-vertex
```

<a id="sym-1435739"></a>

## UE::Geometry::TMeshTangents::ComputeMikkTStyleTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 296 · prototype

```
void UE::Geometry::TMeshTangents::ComputeMikkTStyleTangents(const FDynamicMeshNormalOverlay * NormalOverlay,const FDynamicMeshUVOverlay * UVOverlay,const FComputeTangentsOptions & Options)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433281)

Комментарий исходника

```
Calculate MikkT-space-style tangents
```

<a id="sym-1435740"></a>

## UE::Geometry::TMeshTangents::CopyTriVertexTangents

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTangents.h, строка 307 · function

```
void UE::Geometry::TMeshTangents::CopyTriVertexTangents(const TMeshTangents<OtherRealType> & OtherMeshTangents)
```

AST · строки 307–321

```
309 Объявляет — const TArray<TVector<OtherRealType>>& OtherTangents = OtherMeshTangents.GetTangents();
310 Объявляет — const TArray<TVector<OtherRealType>>& OtherBitangents = OtherMeshTangents.GetBitangents();
312 Объявляет — int32 Num = OtherTangents.Num();
313 Вызывает check(Mesh->MaxTriangleID() * 3 == Num)
314 Вызывает InitializeTriVertexTangents(false)
315 Цикл — for (int32 k = 0; k < Num; ++k)
317   Записывает в Tangents[k] значение TVector<RealType>(OtherTangents[k])
318   Записывает в Bitangents[k] значение TVector<RealType>(OtherBitangents[k])
320 Записывает в AllDegenerateTris значение OtherMeshTangents.GetDegenerateTris()
```

<a id="sym-1435741"></a>

## MeshTransforms::ENUM_CLASS_FLAGS

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 34 · prototype

```
MeshTransforms::ENUM_CLASS_FLAGS(ETransformAttributes)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1435742"></a>

## MeshTransforms::Translate

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 40 · prototype

```
void MeshTransforms::Translate(FDynamicMesh3 & Mesh,const FVector3d & Translation,ETransformAttributes TransformAttributes=ETransformAttributes::All)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433291)

Комментарий исходника

```
Apply Translation to the Mesh.
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435743"></a>

## MeshTransforms::Scale

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 47 · prototype

```
void MeshTransforms::Scale(FDynamicMesh3 & Mesh,const FVector3d & Scale,const FVector3d & Origin,bool bReverseOrientationIfNeeded=false,bool bOnlyPositions=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433294)

Комментарий исходника

```
Apply Scale to Mesh, relative to given Origin. Correctly updates normals/tangents as needed (unless bOnlyPositions is true).
@param bReverseOrientationIfNeeded		If negative scaling inverts the mesh, also invert the triangle orientations
@param bOnlyPositions						If true, only apply scale positions and do not affect normals/tangents
```

<a id="sym-1435744"></a>

## MeshTransforms::Scale

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 54 · prototype

```
void MeshTransforms::Scale(FDynamicMesh3 & Mesh,const FVector3d & Scale,const FVector3d & Origin,bool bReverseOrientationIfNeeded,ETransformAttributes TransformAttributes)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433295)

Комментарий исходника

```
Apply Scale to Mesh, relative to given Origin. Correctly updates normals/tangents as needed (unless TransformAttributes flags are set not to update them).
@param bReverseOrientationIfNeeded		If negative scaling inverts the mesh, also invert the triangle orientations
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435745"></a>

## MeshTransforms::Rotate

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 60 · prototype

```
void MeshTransforms::Rotate(FDynamicMesh3 & Mesh,const FRotator & Rotation,const FVector3d & RotationOrigin,ETransformAttributes TransformAttributes=ETransformAttributes::All)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433310)

Комментарий исходника

```
Apply Rotation to the Mesh, relative to the given RotationOrigin.
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435746"></a>

## MeshTransforms::WorldToFrameCoords

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 66 · prototype

```
void MeshTransforms::WorldToFrameCoords(FDynamicMesh3 & Mesh,const FFrame3d & Frame,ETransformAttributes TransformAttributes=ETransformAttributes::All)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433300)

Комментарий исходника

```
Transform Mesh into local coordinates of Frame
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435747"></a>

## MeshTransforms::FrameCoordsToWorld

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 72 · prototype

```
void MeshTransforms::FrameCoordsToWorld(FDynamicMesh3 & Mesh,const FFrame3d & Frame,ETransformAttributes TransformAttributes=ETransformAttributes::All)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433305)

Комментарий исходника

```
Transform Mesh out of local coordinates of Frame
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435748"></a>

## MeshTransforms::ApplyTransform

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 80 · prototype

```
void MeshTransforms::ApplyTransform(FDynamicMesh3 & Mesh,const FTransformSRT3d & Transform,bool bReverseOrientationIfNeeded=false,ETransformAttributes TransformAttributes=ETransformAttributes::All)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433315)

Комментарий исходника

```
Apply given Transform to a Mesh.
@param bReverseOrientationIfNeeded		If the Transform inverts the mesh with negative scale, also invert the triangle orientations
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435749"></a>

## MeshTransforms::ApplyTransformInverse

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 89 · prototype

```
void MeshTransforms::ApplyTransformInverse(FDynamicMesh3 & Mesh,const FTransformSRT3d & Transform,bool bReverseOrientationIfNeeded=false,ETransformAttributes TransformAttributes=ETransformAttributes::All)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433320)

Комментарий исходника

```
Apply inverse of given Transform to a Mesh.
Modifies Vertex Positions and Normals, and any Per-Triangle Normal Overlays
@param bReverseOrientationIfNeeded		If the Transform inverts the mesh with negative scale, also invert the triangle orientations
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435750"></a>

## MeshTransforms::ApplyTransform

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 96 · prototype

```
void MeshTransforms::ApplyTransform(FDynamicMesh3 & Mesh,TFunctionRef<FVector3d (const FVector3d &)> PositionTransform,TFunctionRef<FVector3f (const FVector3f &)> NormalTransform)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433326)

Комментарий исходника

```
Apply given Transform to a Mesh.
Modifies Vertex Positions and Normals, and any Per-Triangle Normal Overlays
```

<a id="sym-1435751"></a>

## MeshTransforms::ApplyTransform

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 104 · prototype

```
void MeshTransforms::ApplyTransform(FDynamicMesh3 & Mesh,TFunctionRef<FVector3d (const FVector3d &)> PositionTransform,TFunctionRef<FVector3f (const FVector3f &)> NormalTransform,TFunctionRef<FVector3f (const FVector3f &)> TangentTransform,ETransformAttributes TransformAttributes=ETransformAttributes::All)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433328)

Комментарий исходника

```
Apply given Transform to a Mesh.
@param TransformAttributes				Bitflag enum specifying which attributes to transform
```

<a id="sym-1435752"></a>

## MeshTransforms::ReverseOrientationIfNeeded

Source/Runtime/GeometryCore/Public/DynamicMesh/MeshTransforms.h, строка 115 · prototype

```
void MeshTransforms::ReverseOrientationIfNeeded(FDynamicMesh3 & Mesh,const FTransformSRT3d & Transform)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433325)

Комментарий исходника

```
If applying Transform would invert Mesh w/ a negative scale, then invert Mesh's triangle orientations.
Note: Does not apply the transform.
```

<a id="sym-1435753"></a>

## UE::Geometry::FNonManifoldMappingSupport::FNonManifoldMappingSupport

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 39 · prototype

```
UE::Geometry::FNonManifoldMappingSupport::FNonManifoldMappingSupport(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433369)

<a id="sym-1435754"></a>

## UE::Geometry::FNonManifoldMappingSupport::Reset

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 45 · prototype

```
void UE::Geometry::FNonManifoldMappingSupport::Reset(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433370)

Комментарий исходника

```
Update the support for a new DynamicMesh.
```

<a id="sym-1435755"></a>

## UE::Geometry::FNonManifoldMappingSupport::IsNonManifoldVertexInSource

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 50 · prototype

```
bool UE::Geometry::FNonManifoldMappingSupport::IsNonManifoldVertexInSource() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433371)

Комментарий исходника

```
Return true if attribute data indicates that the source data that was converted to this DynamicMesh contained non-manifold vertices.
```

<a id="sym-1435756"></a>

## UE::Geometry::FNonManifoldMappingSupport::IsNonManifoldVertexID

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 58 · function

```
bool UE::Geometry::FNonManifoldMappingSupport::IsNonManifoldVertexID(const int32 vid) const
```

AST · строки 58–61

```
60 Возвращает !( vid == GetOriginalNonManifoldVertexID(vid) )
```

<a id="sym-1435757"></a>

## UE::Geometry::FNonManifoldMappingSupport::GetOriginalNonManifoldVertexID

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 70 · prototype

```
int32 UE::Geometry::FNonManifoldMappingSupport::GetOriginalNonManifoldVertexID(const int32 vid) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433372)

Комментарий исходника

```
Return the vertex ID in the potentially non-manifold data used to generate this DynamicMesh associated with the provided vertex id.   
In the case that the source data was actually manifold the returned vertex id will be identical to the DynamicMesh vertex id.
@param vid - the id of a vertex in the DynamicMesh. 

Note: the code assumes but does not check that vid is a valid vertex vid.
```

<a id="sym-1435758"></a>

## UE::Geometry::FNonManifoldMappingSupport::AttachNonManifoldVertexMappingData

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 82 · prototype

```
bool UE::Geometry::FNonManifoldMappingSupport::AttachNonManifoldVertexMappingData(const TArray<int32> & VertexToNonManifoldVertexIDMap,FDynamicMesh3 & MeshInOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433373)

Комментарий исходника

```
Attaches or replaces non-manifold vertex mapping data to the provided mesh.  
@param VertexToNonManifoldVertexIDMap - an array that maps each DynamicMesh vertex id to the associated non-manifold vertex id.
@return false on failure (no attribute will be attached to the DynamicMesh in this case) 

Note: Failure occurs if the DynamicMesh does not have attributes enabled or if the provided array is not long enough to provide a mapping value for each DynamicMesh vertex id.
```

<a id="sym-1435759"></a>

## UE::Geometry::FNonManifoldMappingSupport::RemoveNonManifoldVertexMappingData

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 90 · prototype

```
void UE::Geometry::FNonManifoldMappingSupport::RemoveNonManifoldVertexMappingData(FDynamicMesh3 & MeshInOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433375)

Комментарий исходника

```
Removes vertex mapping data related to the non-manifold nature of the source data the produced this DynamicMesh.

 Note: this will invalidate any NonManifoldMappingSupport object associated with this DynamicMesh, 
 and subsequent use of such object will produce unexpected results.
```

<a id="sym-1435760"></a>

## UE::Geometry::FNonManifoldMappingSupport::RemoveAllNonManifoldMappingData

Source/Runtime/GeometryCore/Public/DynamicMesh/NonManifoldMappingSupport.h, строка 100 · function

```
void UE::Geometry::FNonManifoldMappingSupport::RemoveAllNonManifoldMappingData(FDynamicMesh3 & MeshInOut)
```

Передаёт управление RemoveNonManifoldVertexMappingData с аргументами MeshInOut. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает RemoveNonManifoldVertexMappingData(MeshInOut)
```

<a id="sym-1435761"></a>

## UE::Geometry::FMergeCoincidentMeshEdges::FMergeCoincidentMeshEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/MergeCoincidentMeshEdges.h, строка 66 · function

```
UE::Geometry::FMergeCoincidentMeshEdges::FMergeCoincidentMeshEdges(FDynamicMesh3 * mesh)
```

AST · строки 66–68

```
66 Инициализирует — : Mesh(mesh)
67 Пустое тело функции.
```

<a id="sym-1435762"></a>

## UE::Geometry::FMergeCoincidentMeshEdges::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/MergeCoincidentMeshEdges.h, строка 74 · prototype

```
bool UE::Geometry::FMergeCoincidentMeshEdges::Apply()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433376)

Комментарий исходника

```
Run the merge operation and modify .Mesh
@return true if the algorithm succeeds
```

<a id="sym-1435763"></a>

## UE::Geometry::FMergeCoincidentMeshEdges::IsSameEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/MergeCoincidentMeshEdges.h, строка 82 · function

```
bool UE::Geometry::FMergeCoincidentMeshEdges::IsSameEdge(const FVector3d & a,const FVector3d & b,const FVector3d & c,const FVector3d & d) const
```

AST · строки 82–86

```
84 Возвращает (DistanceSquared(a,c) < MergeVtxDistSqr && DistanceSquared(b,d) < MergeVtxDistSqr) || (DistanceSquared(a,d) < MergeVtxDistSqr && DistanceSquared(b,c) < MergeVtxDistSqr)
```

<a id="sym-1435764"></a>

## UE::Geometry::FSplitAttributeWelder::FSplitAttributeWelder

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/SplitAttributeWelder.h, строка 32 · function

```
UE::Geometry::FSplitAttributeWelder::FSplitAttributeWelder()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1435765"></a>

## UE::Geometry::FSplitAttributeWelder::WeldSplitElements

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/SplitAttributeWelder.h, строка 63 · prototype

```
void UE::Geometry::FSplitAttributeWelder::WeldSplitElements(FDynamicMesh3 & ParentMesh,const int32 ParentVID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433379)

Комментарий исходника

```
Weld split-elements at the ParentVID in each overlay that are "close enough" as defined by the appropriate threshold.
```

<a id="sym-1435766"></a>

## UE::Geometry::FSplitAttributeWelder::WeldSplitElements

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/SplitAttributeWelder.h, строка 69 · prototype

```
void UE::Geometry::FSplitAttributeWelder::WeldSplitElements(FDynamicMesh3 & ParentMesh)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433380)

Комментарий исходника

```
Weld split-elements across the entire mesh.
```

<a id="sym-1435767"></a>

## UE::Geometry::FSplitAttributeWelder::WeldSplitUVs

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/SplitAttributeWelder.h, строка 79 · prototype

```
void UE::Geometry::FSplitAttributeWelder::WeldSplitUVs(const int32 ParentVID,FDynamicMeshUVOverlay & UVOverlay,float UVDistSqrdThreshold)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433381)

Комментарий исходника

```
Welds split UVs shared by the ParentVID vertex in the ParentMesh.  

@param ParentVID  defines a vertex in the parent mesh. 
@param UVOverlay contains potentially split UVs associated with the ParentVID. Assumed to be an overlay of the ParentMesh.
@param UVDistSqrdThreshold  provides a threshold in distance squared UV space between split UVs that should be welded.
```

<a id="sym-1435768"></a>

## UE::Geometry::FSplitAttributeWelder::WeldSplitUnitVectors

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/SplitAttributeWelder.h, строка 90 · prototype

```
void UE::Geometry::FSplitAttributeWelder::WeldSplitUnitVectors(const int32 ParentVID,FDynamicMeshNormalOverlay & NormalOverlay,float DotThreshold,bool bMergeZeroVectors=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433383)

Комментарий исходника

```
Welds split Normals / Tangents shared by the ParentVID vertex in the ParentMesh based on the angled between the vectors.

@param ParentVID  defines a vertex in the Parent Mesh 
@param NormalOverlay contains potentially split vectors associated with the ParentVID. Assumed to be an overlay of the ParentMesh.
@param DotThreshold  provides a threshold for the dot product between two vectors that should be welded.
@param bMergeZeroVectors will weld vectors that are too small to normalize.
```

<a id="sym-1435769"></a>

## UE::Geometry::FSplitAttributeWelder::WeldSplitColors

Source/Runtime/GeometryCore/Public/DynamicMesh/Operations/SplitAttributeWelder.h, строка 99 · prototype

```
void UE::Geometry::FSplitAttributeWelder::WeldSplitColors(const int32 ParentVID,FDynamicMeshColorOverlay & ColorOverlay,float ColorDistSqrdThreshold)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433385)

Комментарий исходника

```
Welds split colors shared by the ParentVID vertex in the ParentMesh.  

@param ParentVID  defines a vertex in the Parent Mesh 
@param ColorOverlay contains potentially split colors associated with the ParentVID. Assumed to be an overlay of the ParentMesh.
@param ColorDistSqrdThreshold  provides a threshold applied to the sum of the square differences between to colors.  Used to determine if a weld should be preformed.
```

<a id="sym-1435770"></a>

## UE::Geometry::FDynamicMeshEditResult::Reset

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 47 · function

```
void UE::Geometry::FDynamicMeshEditResult::Reset()
```

AST · строки 47–56

```
49 Вызывает NewVertices.Reset()
50 Вызывает NewTriangles.Reset()
51 Вызывает NewQuads.Reset()
52 Вызывает NewPolygons.Reset()
53 Вызывает NewGroups.Reset()
54 Вызывает NewNormalOverlayElements.Reset()
55 Вызывает NewColorOverlayElements.Reset()
```

<a id="sym-1435771"></a>

## UE::Geometry::FDynamicMeshEditResult::GetAllTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 59 · prototype

```
void UE::Geometry::FDynamicMeshEditResult::GetAllTriangles(TArray<int> & TrianglesOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433393)

Комментарий исходника

```
Flatten the triangle/quad/polygon lists into a single list of all triangles
```

<a id="sym-1435772"></a>

## UE::Geometry::FDynamicMeshEditor::FDynamicMeshEditor

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 76 · function

```
UE::Geometry::FDynamicMeshEditor::FDynamicMeshEditor(FDynamicMesh3 * MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в Mesh значение MeshIn
```

<a id="sym-1435773"></a>

## UE::Geometry::FDynamicMeshEditor::RemoveIsolatedVertices

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 84 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::RemoveIsolatedVertices()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433394)

Комментарий исходника

```
Remove any vertices that are not used by any triangles
```

<a id="sym-1435774"></a>

## UE::Geometry::FDynamicMeshEditor::StitchVertexLoopsMinimal

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 99 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::StitchVertexLoopsMinimal(const TArray<int> & VertexLoop1,const TArray<int> & VertexLoop2,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433396)

Комментарий исходника

```
Stitch together two loops of vertices with a quad-strip of triangles.
Loops must be oriented (ordered) correctly for your use case.
If loop edges are [a,b] and [c,d], then tris added are [b,a,d] and [a,c,d]
@param Loop1 first loop of sequential vertices
@param Loop2 second loop of sequential vertices
@param ResultOut lists of newly created triangles/vertices/etc
@return true if operation succeeded. If a failure occurs, any added triangles are removed via RemoveTriangles
```

<a id="sym-1435775"></a>

## UE::Geometry::FDynamicMeshEditor::StitchVertexLoopToTriVidPairSequence

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 121 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::StitchVertexLoopToTriVidPairSequence(const TArray<TPair<int32,TPair<int8,int8>>> & TriVidPairs1,const TArray<int> & VertexLoop2,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433398)

Комментарий исходника

```
Given a sequence of edges in the form given by ConvertLoopToTriVidPairSequence and a loop of vertices, 
stitch the two together. Edges are identified as (TriangleID, (0-2 subindex of vert1, 0-2 subindex of vert2)), 
and should match the number of vertex ids in the corresponding vertex loop (each i corresponds to the edge 
between vert i and i+1 in the vertex loop).
This works much like StitchVertexLoopsMinimal, but it can be used after one of the loops undergoes
vertex splits (to remove bowties) as long as the "loop" (which may now be broken) can still be
identified by the composing triangles. In particular, this is used in extrude and inset where the
base loop needs to remain as a sequence of Vids (since some of these may be free vertices, unattached
to a triangle) but the offset/inset loop is guaranteed to be attached to triangles yet may have its
Vids change due to bowtie splits.

If an entry of TriVidPairs1 resolves to verts [a,b] and the corresponding pair of verts in VertexLoop2
are [c,d], then tris added are [b,a,d] and [a,c,d].
@param TriVidPairs1 First loop, given as output of ConvertLoopToTriVidPairSequence()
@param VertexLoop2 Second loop, given as vertex IDs
@param ResultOut lists of newly created triangles/vertices/etc
@return true if operation succeeded. If a failure occurs, any added triangles are removed via RemoveTriangles
```

<a id="sym-1435776"></a>

## UE::Geometry::FDynamicMeshEditor::ConvertLoopToTriVidPairSequence

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 137 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::ConvertLoopToTriVidPairSequence(const FDynamicMesh3 & Mesh,const TArray<int32> & VidLoop,const TArray<int32> & EdgeLoop,TArray<TPair<int32,TPair<int8,int8>>> & TriVertPairsOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433400)

Комментарий исходника

```
Converts a loop to a sequence of edge identifiers that are both Vid and Eid independent. The identifiers are
of the form (TriangleID, ([0,2] vert sub index, [0,2] vert sub index)), and they are used in some cases 
(extrude, inset) where we want to perform vertex splits along a region boundary (to remove bowties) but 
need to maintain a record of the original loop path. We don't use (TriangleID, Eid sub index) because that
makes it harder to keep track of individual edge directionality.

@param VidLoop Vertex IDs of loop to convert.
@param EdgeLoop Edge IDs of loop to convert, must match VidLoop.
@param TriVertPairsOut Output
@return false if not successful (usually due to a mismatch between VidLoop and EdgeLoop).
```

<a id="sym-1435777"></a>

## UE::Geometry::FDynamicMeshEditor::StitchSparselyCorrespondedVertexLoops

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 150 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::StitchSparselyCorrespondedVertexLoops(const TArray<int> & VertexIDs1,const TArray<int> & MatchedIndices1,const TArray<int> & VertexIDs2,const TArray<int> & MatchedIndices2,FDynamicMeshEditResult & ResultOut,bool bReverseOrientation=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433402)

Комментарий исходника

```
Stitch together two loops of vertices where vertices are only sparsely corresponded
@param VertexIDs1 first array of sequential vertices
@param MatchedIndices1 indices into the VertexIDs1 array of vertices that have a corresponding match in the VertexIDs2 array; Must be ordered
@param VertexIDs2 second array of sequential vertices
@param MatchedIndices2 indices into the VertexIDs2 array of vertices that have a corresponding match in the VertexIDs1 array; Must be ordered
@param ResultOut lists of newly created triangles/vertices/etc
@return true if operation succeeded.  If a failure occurs, any added triangles are removed via RemoveTriangles
```

<a id="sym-1435778"></a>

## UE::Geometry::FDynamicMeshEditor::WeldVertexLoops

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 159 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::WeldVertexLoops(const TArray<int32> & VertexLoop1,const TArray<int32> & VertexLoop2)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433401)

Комментарий исходника

```
Weld together two loops of vertices. Loops must be oriented (ordered) correctly for your use case.
@param Loop1 first loop of sequential vertices
@param Loop2 second loop of sequential vertices. These vertices and their edges will not exist after the operation.
@return true if operation succeeded, false if any errors ocurred
```

<a id="sym-1435779"></a>

## UE::Geometry::FDynamicMeshEditor::AddTriangleFan_OrderedVertexLoop

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 170 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::AddTriangleFan_OrderedVertexLoop(int CenterVertex,const TArray<int> & VertexLoop,int GroupID,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433404)

Комментарий исходника

```
Fill hole with a triangle fan given an existing (unconnected) center vertex and
an ordered loop of boundary vertices on the hole border.
@param CenterVertex Index of floating vertex in the center of the hole
@param VertexLoop Indices of vertices on the boundary of the hole, in order
@param ResultOut lists of newly created triangles
@return true if operation succeeded.  If a failure occurs, any added triangles are removed via RemoveTriangles.
```

<a id="sym-1435780"></a>

## UE::Geometry::FDynamicMeshEditor::DuplicateTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 179 · prototype

```
void UE::Geometry::FDynamicMeshEditor::DuplicateTriangles(const TArray<int> & Triangles,FMeshIndexMappings & IndexMaps,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433409)

Комментарий исходника

```
Duplicate triangles of a mesh. This duplicates the current groups and also any attributes existing on the triangles.
@param Triangles the triangles to duplicate
@param IndexMaps returned mappings from old to new triangles/vertices/etc (you may initialize to optimize memory usage, etc)
@param ResultOut lists of newly created triangles/vertices/etc
```

<a id="sym-1435781"></a>

## UE::Geometry::FDynamicMeshEditor::DisconnectTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 213 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::DisconnectTriangles(const TArray<int> & Triangles,TArray<FLoopPairSet> & LoopSetOut,bool bHandleBoundaryVertices)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433410)

Комментарий исходника

```
Finds boundary loops of connected components of a set of triangles, and duplicates the vertices
along the boundary, such that the triangles become disconnected.
If the triangle set includes boundary vertices, they cannot be disconnected as they will become unreferenced.
The function returns false if boundary vertices are found, unless bHandleBoundaryVertices = true.
In that case, the boundary vertex is duplicated, and the original vertex is kept with the "Inner" loop.
The new unreferenced vertex is left on the "Outer" loop, and the attached edges do not exist so are set as InvalidID.
The FLoopPairSet.bOuterIncludesIsolatedVertices flag is set to true if boundary vertices are encountered.
Note: This function can create a mesh with bowties if you pass in a subset of triangles that would have bowtie connectivity.
	 (it is impossible to create the paired LoopSetOut with 1:1 vertex pairs without leaving in the bowties?)
@param Triangles set of triangles
@param LoopSetOut set of boundary loops. LoopA is original loop which remains with "outer" triangles, and LoopB is new boundary loop of triangle set
@param bHandleBoundaryVertices if true, boundary vertices are handled as described above, otherwise function aborts and returns false if a boundary vertex is encountered
@return true on success
```

<a id="sym-1435782"></a>

## UE::Geometry::FDynamicMeshEditor::DisconnectTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 224 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::DisconnectTriangles(const TSet<int> & TriangleSet,const TArray<FEdgeLoop> & BoundaryLoops,TArray<FLoopPairSet> & LoopSetOut,bool bAllowBoundaryVertices)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433411)

Комментарий исходника

```
Variant of DisconnectTriangles that takes a precomputed set of BoundaryLoops of the triangles, and a TSet of Triangles.
These are both computed internally by the version that only takes a TArray of Triangles.
@warning If the BoundaryLoops are not correct for the provided TriangleSet, this version will likely crash.
@param Triangles set of triangles
@param BoundaryLoops precomputed set of boundary EdgeLoops of TriangleSet
@param LoopSetOut returned set of boundary loops. LoopA is original loop which remains with "outer" triangles previously connected to TriangleSet, and LoopB is new boundary loop of TriangleSet
@param bAllowBoundaryVertices if true, mesh boundary vertices are duplicated and left on the 'outer' loop, otherwise function aborts and returns false if a boundary vertex is encountered
```

<a id="sym-1435783"></a>

## UE::Geometry::FDynamicMeshEditor::DisconnectTrianglesAlongEdges

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 231 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::DisconnectTrianglesAlongEdges(const TSet<int32> & Edges,TArray<int32> * AddedVertexIDs=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433413)

Комментарий исходника

```
Disconnect triangles along the given Edges, so that all input edges become boundary edges.
@param Edges IDs of edges to disconnect
@param AddedVertexIDs Optional array of vertices added by this operation
```

<a id="sym-1435784"></a>

## UE::Geometry::FDynamicMeshEditor::DisconnectTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 240 · prototype

```
void UE::Geometry::FDynamicMeshEditor::DisconnectTriangles(const TArray<int> & Triangles,bool bPreventBowties=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433412)

Комментарий исходника

```
Disconnects triangles (without constructing boundary loops) such that the input Triangles are not connected to any other triangles in the mesh
@param Triangles set of triangles
@param bPreventBowties do some additional processing and vertex splitting as needed to prevent the creation of any new bowties
```

<a id="sym-1435785"></a>

## UE::Geometry::FDynamicMeshEditor::SplitBowties

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 246 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SplitBowties(FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433417)

Комментарий исходника

```
Splits all bowties across the whole mesh
```

<a id="sym-1435786"></a>

## UE::Geometry::FDynamicMeshEditor::SplitBowties

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 251 · function

```
void UE::Geometry::FDynamicMeshEditor::SplitBowties(int VertexID,TArray<int32> * NewVertices=nullptr)
```

AST · строки 251–256

```
253 Объявляет — TArray<int> Triangles, ContiguousGroupLengths;
254 Объявляет — TArray<bool> GroupIsLoop;
255 Вызывает SplitBowtiesInternal(VertexID, Triangles, ContiguousGroupLengths, GroupIsLoop, NewVertices)
```

<a id="sym-1435787"></a>

## UE::Geometry::FDynamicMeshEditor::SplitBowtiesInternal

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 260 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SplitBowtiesInternal(int VertexID,TArray<int> & Triangles,TArray<int> & ContiguousGroupLengths,TArray<bool> & GroupIsLoop,TArray<int32> * NewVertices=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433418)

Комментарий исходника

```
Internal version of split bowties that takes some arrays for reusable storage
```

<a id="sym-1435788"></a>

## UE::Geometry::FDynamicMeshEditor::SplitBowties

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 266 · function

```
void UE::Geometry::FDynamicMeshEditor::SplitBowties(int VertexID,FDynamicMeshEditResult & ResultOut)
```

Передаёт управление SplitBowties с аргументами VertexID, &ResultOut.NewVertices. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает SplitBowties(VertexID, &ResultOut.NewVertices)
```

<a id="sym-1435789"></a>

## UE::Geometry::FDynamicMeshEditor::SplitBowtiesAtTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 274 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SplitBowtiesAtTriangles(const TArray<int32> & TriangleIDs,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433419)

Комментарий исходника

```
Splits bowties attached to any of the given triangles, and updates (does not reset!) ResultOut with any added vertices
```

<a id="sym-1435790"></a>

## UE::Geometry::FDynamicMeshEditor::ReinsertSubmesh

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 306 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::ReinsertSubmesh(const FDynamicSubmesh3 & Submesh,FOptionallySparseIndexMap & SubToNewV,TArray<int> * NewTris=nullptr,EDuplicateTriBehavior DuplicateBehavior=EDuplicateTriBehavior::EnsureAbort)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433420)

Комментарий исходника

```
Update a Base Mesh from a Submesh; See FMeshRegionOperator::BackPropropagate for a usage example.

Assumes that Submesh has been modified, but boundary loop has been preserved, and that old submesh has already been removed from this mesh.
Just appends new vertices and rewrites triangles.

@param Submesh The mesh to insert back into its BaseMesh.  The original submesh triangles should have already been removed when this function is called
@param SubToNewV Mapping from submesh to vertices in the updated base mesh
@param NewTris If not null, will be filled with IDs of triangles added to the base mesh
@param DuplicateBehavior Choice of what to do if inserting a triangle from the submesh would duplicate a triangle in the base mesh
@return true if submesh successfully inserted, false if any triangles failed (which happens if triangle would result in non-manifold mesh)
```

<a id="sym-1435791"></a>

## UE::Geometry::FDynamicMeshEditor::RemoveTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 315 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::RemoveTriangles(const TArray<int> & Triangles,bool bRemoveIsolatedVerts)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433405)

Комментарий исходника

```
Remove a list of triangles from the mesh, and optionally any vertices that are now orphaned
@param Triangles the triangles to remove
@param bRemoveIsolatedVerts if true, remove vertices that end up with no triangles
@return true if all removes succeeded
```

<a id="sym-1435792"></a>

## UE::Geometry::FDynamicMeshEditor::RemoveSmallComponents

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 324 · prototype

```
int UE::Geometry::FDynamicMeshEditor::RemoveSmallComponents(double MinVolume,double MinArea=0.0,int MinTriangleCount=0)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433408)

Комментарий исходника

```
Remove any connected components with volume or  area below the given thresholds
@param MinVolume Remove components with less volume than this
@param MinArea Remove components with less area than this
@return number of components removed
```

<a id="sym-1435793"></a>

## UE::Geometry::FDynamicMeshEditor::RemoveTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 334 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::RemoveTriangles(const TArray<int> & Triangles,bool bRemoveIsolatedVerts,TFunctionRef<void (int)> OnRemoveTriFunc)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433407)

Комментарий исходника

```
Remove a list of triangles from the mesh, and optionally any vertices that are now orphaned
@param Triangles the triangles to remove
@param bRemoveIsolatedVerts if true, remove vertices that end up with no triangles
@param OnRemoveTriFunc called for each triangle to be removed
@return true if all removes succeeded
```

<a id="sym-1435794"></a>

## UE::Geometry::FDynamicMeshEditor::ReverseTriangleOrientations

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 346 · prototype

```
void UE::Geometry::FDynamicMeshEditor::ReverseTriangleOrientations(const TArray<int> & Triangles,bool bInvertNormals)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433433)

Комментарий исходника

```
Reverse the orientation of the given triangles, and optionally flip relevant normals
@param Triangles the triangles to modify
@param bInvertNormals if ture we call InvertTriangleNormals()
```

<a id="sym-1435795"></a>

## UE::Geometry::FDynamicMeshEditor::InvertTriangleNormals

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 353 · prototype

```
void UE::Geometry::FDynamicMeshEditor::InvertTriangleNormals(const TArray<int> & Triangles)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433434)

Комментарий исходника

```
Flip the normals of the given triangles. This includes their vertex normals, if they
exist, as well as any per-triangle attribute normals. @todo currently creates full-mesh bit arrays, could be more efficient on subsets
@param Triangles the triangles to modify
```

<a id="sym-1435796"></a>

## UE::Geometry::FDynamicMeshEditor::ComputeAndSetQuadNormal

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 363 · prototype

```
FVector3f UE::Geometry::FDynamicMeshEditor::ComputeAndSetQuadNormal(const FIndex2i & QuadTris,bool bIsPlanar=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433421)

Комментарий исходника

```
Calculate and set the per-triangle normals of the two input quads.
Average of the two face normals is used unless the quad is planar
@param QuadTris pair of triangle IDs. If second ID is invalid, it is ignored
@param bIsPlanar if the quad is known to be planar, operation is more efficient
@return the normal vector that was set
```

<a id="sym-1435797"></a>

## UE::Geometry::FDynamicMeshEditor::SetQuadNormals

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 371 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetQuadNormals(const FIndex2i & QuadTris,const FVector3f & Normal)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433422)

Комментарий исходника

```
Create and set new shared per-triangle normals for a pair of triangles that share one edge (ie a quad)
@param QuadTris pair of triangle IDs. If second ID is invalid, it is ignored
@param Normal normal vector to set
```

<a id="sym-1435798"></a>

## UE::Geometry::FDynamicMeshEditor::SetTriangleNormals

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 378 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetTriangleNormals(const TArray<int> & Triangles,const FVector3f & Normal)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433423)

Комментарий исходника

```
Create and set new shared per-triangle normals for a list of triangles
@param Triangles list of triangle IDs
@param Normal normal vector to set
```

<a id="sym-1435799"></a>

## UE::Geometry::FDynamicMeshEditor::SetTriangleNormals

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 385 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetTriangleNormals(const TArray<int> & Triangles)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433424)

Комментарий исходника

```
Create and set new shared per-triangle normals for a list of triangles. 
Normal at each vertex is calculated based only on average of triangles in set
@param Triangles list of triangle IDs
```

<a id="sym-1435800"></a>

## UE::Geometry::FDynamicMeshEditor::SetTubeNormals

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 390 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetTubeNormals(const TArray<int> & Triangles,const TArray<int> & VertexIDs1,const TArray<int> & MatchedIndices1,const TArray<int> & VertexIDs2,const TArray<int> & MatchedIndices2,bool bReverseNormals=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433426)

Комментарий исходника

```
For a 'tube' of triangles connecting loops of corresponded vertices, set smooth normals such that corresponding vertices have corresponding normals
```

<a id="sym-1435801"></a>

## UE::Geometry::FDynamicMeshEditor::SetQuadUVsFromProjection

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 407 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetQuadUVsFromProjection(const FIndex2i & QuadTris,const FFrame3d & ProjectionFrame,float UVScaleFactor=1.0f,const FVector2f & UVTranslation=FVector2f::Zero (),int UVLayerIndex=0)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433431)

Комментарий исходника

```
Project the two triangles of the quad onto a plane defined by the ProjectionFrame and use that to create/set new shared per-triangle UVs.
UVs are translated so that their bbox min-corner is at origin, and scaled by given scale factor
@param QuadTris pair of triangle IDs. If second ID is invalid, it is ignored
@param ProjectFrame vertices are projected into XY axes of this frame
@param UVScaleFactor UVs are scaled by this uniform scale factor
@param UVTranslation UVs are translated after scaling
@param UVLayerIndex which UV layer to operate on (must exist)
```

<a id="sym-1435802"></a>

## UE::Geometry::FDynamicMeshEditor::SetTriangleUVsFromProjection

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 421 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetTriangleUVsFromProjection(const TArray<int32> & Triangles,const FFrame3d & ProjectionFrame,float UVScaleFactor=1.0f,const FVector2f & UVTranslation=FVector2f::Zero (),bool bShiftToOrigin=true,int32 UVLayerIndex=0)
```

Комментарий исходника

```
Project triangles onto a plane defined by the ProjectionFrame and use that to create/set new shared per-triangle UVs.
UVs can be translated so that their bbox min-corner is at origin, and scaled by given scale factor
This is an older function signature that forwards to the more specific one.

@param Triangles TArray of triangle IDs
@param ProjectFrame vertices are projected into XY axes of this frame
@param UVScaleFactor UVs are scaled by this uniform scale factor
@param UVTranslation UVs are translated after scaling
@param bShiftToOrigin Whether to translate the UV coordinates to make their bounding box min corner be (0,0) before applying UVTranslation
@param UVLayerIndex which UV layer to operate on (must exist)
```

<a id="sym-1435803"></a>

## UE::Geometry::FDynamicMeshEditor::SetTriangleUVsFromProjection

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 435 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetTriangleUVsFromProjection(const TArray<int> & Triangles,const FFrame3d & ProjectionFrame,const FVector2f & UVScale=FVector2f::One (),const FVector2f & UVTranslation=FVector2f::Zero (),int UVLayerIndex=0,bool bShiftToOrigin=true,bool bNormalizeBeforeScaling=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433430)

Комментарий исходника

```
Project triangles onto a plane defined by the ProjectionFrame and use that to create/set new shared per-triangle UVs.

@param Triangles TArray of triangle IDs
@param ProjectFrame Vertices are projected into XY axes of this frame
@param UVScaleFactor UVs are scaled by these factors
@param UVTranslation UVs are translated after scaling by these amounts
@param UVLayerIndex Which UV layer to operate on (must exist)
@param bShiftToOrigin Whether to translate the UV coordinates to make their bounding box min corner be (0,0) before applying UVTranslation
@param bNormalizeBeforeScaling Whether to place the UV coordinates into the range [0,1] before applying UVScaleFactor and UVTranslation
```

<a id="sym-1435804"></a>

## UE::Geometry::FDynamicMeshEditor::SetGeneralTubeUVs

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 443 · prototype

```
void UE::Geometry::FDynamicMeshEditor::SetGeneralTubeUVs(const TArray<int> & Triangles,const TArray<int> & VertexIDs1,const TArray<int> & MatchedIndices1,const TArray<int> & VertexIDs2,const TArray<int> & MatchedIndices2,const TArray<float> & UValues,const FVector3f & VDir,float UVScaleFactor=1.0f,const FVector2f & UVTranslation=FVector2f::Zero (),int UVLayerIndex=0)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433427)

Комментарий исходника

```
For triangles connecting loops of corresponded vertices, set UVs in a cylindrical pattern so that the U coordinate starts at 0 for the first corresponded pair of vertices, and cycles around to 1
Assumes Triangles array stores indices of triangles in progressively filling the tube, starting with VertexIDs*[0].  (This is used to set the UVs correctly at the seam joining the start & end of the loop)
```

<a id="sym-1435805"></a>

## UE::Geometry::FDynamicMeshEditor::RescaleAttributeUVs

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 452 · prototype

```
void UE::Geometry::FDynamicMeshEditor::RescaleAttributeUVs(float UVScale=1.0f,bool bWorldSpace=false,int UVLayerIndex=0,TOptional<FTransformSRT3d> ToWorld=TOptional<FTransformSRT3d> ())
```

[Разбор связанной реализации](symbols-1434.md#sym-1433432)

Комментарий исходника

```
Rescale UVs for the whole mesh, for the given UV attribute layer
@param UVScale Scale factor to multiply into UVs.  If in world space, this is in centimeters relative to the average UV scale
@param bWorldSpace If true, UVs are rescaled relative to an absolute world scale.
@param UVLayerIndex which UV layer to operate on (must exist)
@param ToWorld Optionally transform vertices for world space scaling
```

<a id="sym-1435806"></a>

## UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateVertex

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 467 · prototype

```
int UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateVertex(int VertexID,FMeshIndexMappings & IndexMaps,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433439)

Комментарий исходника

```
Find "new" vertex for input vertex under Index mapping, or create new if missing
@param VertexID the source vertex we want a copy of
@param IndexMaps source/destination mapping of already-duplicated vertices
@param ResultOut newly-created vertices are stored here
@return index of duplicate vertex
```

<a id="sym-1435807"></a>

## UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateGroup

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 476 · prototype

```
int UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateGroup(int TriangleID,FMeshIndexMappings & IndexMaps,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433440)

Комментарий исходника

```
Find "new" group for input group under Index mapping, or create new if missing
@param TriangleID the source triangle whose group we want a copy of
@param IndexMaps source/destination mapping of already-duplicated groups
@param ResultOut newly-created groups are stored here
@return index of duplicate group
```

<a id="sym-1435808"></a>

## UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateUV

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 485 · prototype

```
int UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateUV(int ElementID,int UVLayerIndex,FMeshIndexMappings & IndexMaps)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433436)

Комментарий исходника

```
Find "new" UV for input UV element under Index mapping, or create new if missing
@param ElementID the source UV we want a duplicate of
@param UVLayerIndex which UV layer to consider
@param IndexMaps source/destination mapping of already-duplicated UVs
@return index of duplicate UV in given UV layer
```

<a id="sym-1435809"></a>

## UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateNormal

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 496 · prototype

```
int UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateNormal(int ElementID,int NormalLayerIndex,FMeshIndexMappings & IndexMaps,FDynamicMeshEditResult * ResultOut=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433437)

Комментарий исходника

```
Find "new" normal for input normal element under Index mapping, or create new if missing
@param ElementID the source normal we want a duplicate of
@param NormalLayerIndex which normal layer to consider
@param IndexMaps source/destination mapping of already-duplicated normals
@param ResultOut any newly created element indices are stored in NewNormalOverlayElements here. Note that
  NewNormalOverlayElements must have size > NormalLayerIndex.
@return index of duplicate normal in given normal layer
```

<a id="sym-1435810"></a>

## UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateColor

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 505 · prototype

```
int UE::Geometry::FDynamicMeshEditor::FindOrCreateDuplicateColor(int ElementID,FMeshIndexMappings & IndexMaps,FDynamicMeshEditResult * ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433438)

Комментарий исходника

```
Find "new" color for input color element under Index mapping, or create new if missing
@param ElementID the source color we want a duplicate of
@param IndexMaps source/destination mapping of already-duplicated colors
@param ResultOut any newly created element indices are stored in NewColorOverlayElements here. 
@return index of duplicate color in given color layer
```

<a id="sym-1435811"></a>

## UE::Geometry::FDynamicMeshEditor::CopyAttributes

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 514 · prototype

```
void UE::Geometry::FDynamicMeshEditor::CopyAttributes(int FromTriangleID,int ToTriangleID,FMeshIndexMappings & IndexMaps,FDynamicMeshEditResult & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433435)

Комментарий исходника

```
Copy all attribute-layer values from one triangle to another, using the IndexMaps to track and re-use shared attribute values.
@param FromTriangleID source triangle
@param ToTriangleID destination triangle
@param IndexMaps mappings passed to FindOrCreateDuplicateX functions to track already-created attributes
@param ResultOut information about new attributes is stored here (@todo finish populating this, at time of writing only normal overlay elements get tracked)
```

<a id="sym-1435812"></a>

## UE::Geometry::FDynamicMeshEditor::AppendMesh

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 526 · prototype

```
void UE::Geometry::FDynamicMeshEditor::AppendMesh(const FDynamicMesh3 * AppendMesh,FMeshIndexMappings & IndexMapsOut,TFunction<FVector3d (int,const FVector3d &)> PositionTransform=nullptr,TFunction<FVector3d (int,const FVector3d &)> NormalTransform=nullptr,bool bReverseOrientation=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433441)

Комментарий исходника

```
Append input mesh to our internal mesh
@param AppendMesh mesh to append
@param IndexMapsOut mesh element index mappings generated in this append operation
@param PositionTransform optional transformation function applied to mesh vertex positions
@param NormalTransform optional transformation function applied to mesh normals
```

<a id="sym-1435813"></a>

## UE::Geometry::FDynamicMeshEditor::AppendMesh

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 538 · prototype

```
void UE::Geometry::FDynamicMeshEditor::AppendMesh(const TTriangleMeshAdapter<double> * AppendMesh,FMeshIndexMappings & IndexMapsOut,TFunction<FVector3d (int,const FVector3d &)> PositionTransform=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433442)

Комментарий исходника

```
Append input mesh to our internal Mesh. If the internal Mesh has attributes enabled,
per-triangle normals will be computed and set. No other attributes are initialized.
@param AppendMesh mesh to append
@param IndexMapsOut mesh element index mappings generated in this append operation
@param PositionTransform optional transformation function applied to mesh vertex positions
```

<a id="sym-1435814"></a>

## UE::Geometry::FDynamicMeshEditor::AppendNormals

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 554 · prototype

```
void UE::Geometry::FDynamicMeshEditor::AppendNormals(const FDynamicMesh3 * AppendMesh,const FDynamicMeshNormalOverlay * FromNormals,FDynamicMeshNormalOverlay * ToNormals,const FIndexMapi & VertexMap,const FIndexMapi & TriangleMap,TFunction<FVector3d (int,const FVector3d &)> NormalTransform,FIndexMapi & NormalMapOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433443)

Комментарий исходника

```
Append normals from one attribute overlay to another.
Assumes that AppendMesh has already been appended to Mesh.
Note that this function has no dependency on .Mesh, it could be static
@param AppendMesh mesh that owns FromNormals attribute overlay
@param FromNormals Normals overlay we want to append from (owned by AppendMesh)
@param ToNormals Normals overlay we want to append to (owned by Mesh)
@param VertexMap map from AppendMesh vertex IDs to vertex IDs applicable to ToNormals (ie of .Mesh)
@param TriangleMap map from AppendMesh triangle IDs to triangle IDs applicable to ToNormals (ie of .Mesh)
@param NormalTransform optional transformation function applied to mesh normals
@param NormalMapOut Mapping from element IDs of FromNormals to new element IDs in ToNormals
```

<a id="sym-1435815"></a>

## UE::Geometry::FDynamicMeshEditor::AppendUVs

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 572 · prototype

```
void UE::Geometry::FDynamicMeshEditor::AppendUVs(const FDynamicMesh3 * AppendMesh,const FDynamicMeshUVOverlay * FromUVs,FDynamicMeshUVOverlay * ToUVs,const FIndexMapi & VertexMap,const FIndexMapi & TriangleMap,FIndexMapi & UVMapOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433444)

Комментарий исходника

```
Append UVs from one attribute overlay to another.
Assumes that AppendMesh has already been appended to Mesh.
Note that this function has no dependency on .Mesh, it could be static
@param AppendMesh mesh that owns FromUVs attribute overlay
@param FromUVs UV overlay we want to append from (owned by AppendMesh)
@param ToUVs UV overlay we want to append to (owned by Mesh)
@param VertexMap map from AppendMesh vertex IDs to vertex IDs applicable to ToUVs (ie of .Mesh)
@param TriangleMap map from AppendMesh triangle IDs to triangle IDs applicable to ToUVs (ie of .Mesh)
@param UVMapOut Mapping from element IDs of FromUVs to new element IDs in ToUVs
```

<a id="sym-1435816"></a>

## UE::Geometry::FDynamicMeshEditor::AppendColors

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 588 · prototype

```
void UE::Geometry::FDynamicMeshEditor::AppendColors(const FDynamicMesh3 * AppendMesh,const FDynamicMeshColorOverlay * FromOverlay,FDynamicMeshColorOverlay * ToOverlay,const FIndexMapi & VertexMap,const FIndexMapi & TriangleMap,FIndexMapi & ColorMapOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433445)

Комментарий исходника

```
Append Colors from one attribute overlay to another.
Assumes that AppendMesh has already been appended to Mesh.
Note that this function has no dependency on .Mesh, it could be static
@param AppendMesh mesh that owns FromOverlay attribute overlay
@param FromOverlay Color overlay we want to append from (owned by AppendMesh)
@param ToOverlay Color overlay we want to append to (owned by Mesh)
@param VertexMap map from AppendMesh vertex IDs to vertex IDs applicable to ToOverlay (ie of .Mesh)
@param TriangleMap map from AppendMesh triangle IDs to triangle IDs applicable to ToOverlay (ie of .Mesh)
@param ColorMapOut Mapping from element IDs of FromUVs to new element IDs in ToOverlay
```

<a id="sym-1435817"></a>

## UE::Geometry::FDynamicMeshEditor::AppendElementSubset

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 607 · prototype

```
void UE::Geometry::FDynamicMeshEditor::AppendElementSubset(const FDynamicMesh3 * FromMesh,const TSet<int> & TriangleROI,const TSet<int> & VertexROI,const TDynamicMeshOverlay<RealType,ElementSize> * FromOverlay,TDynamicMeshOverlay<RealType,ElementSize> * ToOverlay)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433454)

Комментарий исходника

```
Append overlay elements in both ROIs from one overlay to another

@param FromMesh     Mesh that owns FromOverlay attribute overlay
@param TriangleROI  Triangles containing the copied overlay elements
@param VertexROI    Parent vertices of the copied overlay elements
@param FromOverlay  Overlay we want to append from (owned by FromMesh)
@param ToOverlay    Overlay we want to append into (owned by .Mesh)

@note Required overloads should be declared in the .cpp file
```

<a id="sym-1435818"></a>

## UE::Geometry::FDynamicMeshEditor::AppendTriangles

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 624 · prototype

```
void UE::Geometry::FDynamicMeshEditor::AppendTriangles(const FDynamicMesh3 * SourceMesh,const TArrayView<const int> & SourceTriangles,FMeshIndexMappings & IndexMaps,FDynamicMeshEditResult & ResultOut,bool bComputeTriangleMap=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433451)

Комментарий исходника

```
Append triangles of an existing mesh. This duplicates the current groups and also any attributes existing on the triangles.
@param SourceMesh the mesh to copy from
@param SourceTriangles the triangles to copy
@param IndexMaps returned mappings from old to new triangles/vertices/etc (you may initialize to optimize memory usage, etc)
@param ResultOut lists of newly created triangles/vertices/etc
@param bComputeTriangleMap if true, computes the triangle map section of IndexMaps (which is not needed for the append to work, so is optional)
```

<a id="sym-1435819"></a>

## UE::Geometry::FDynamicMeshEditor::SplitMesh

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 642 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::SplitMesh(const FDynamicMesh3 * SourceMesh,TArray<FDynamicMesh3> & SplitMeshes,TFunctionRef<int (int)> TriIDToMeshID,int DeleteMeshID=-1,TArray<int32> * MeshIDPerSplitMesh=nullptr,bool bSortByMeshID=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433452)

Комментарий исходника

```
NOTE: Please use the TArray<TUniquePtr<FDynamicMesh3>> version of this method, below, instead of this one, because storing FDynamicMesh3 in TArray directly is not safe.
This method will not directly cause memory corruption, but any subsequent manipulation of the array will be unsafe.

Create multiple meshes out of the source mesh by splitting triangles out.
Static because it creates multiple output meshes, so doesn't quite fit in the FDynamicMeshEditor model of operating on a single mesh

@param SourceMesh The mesh to split
@param SplitMeshes An array with one mesh per unique Mesh ID found in SourceMesh (optionally excluding the DeleteMeshID)
@param TriIDToMeshID A function mapping Triangle IDs to Mesh IDs
@param DeleteMeshID If non-negative, triangles with this Mesh ID will be removed rather than being placed in a split mesh
@param MeshIDPerSplitMesh If non-null, will be filled with the Mesh ID for each of the SplitMeshes generated
@param bSortByMeshID If true, SplitMeshes will be sorted in order of increasing Mesh ID
@return true if needed split, false if there were not multiple mesh ids so no split was needed
```

<a id="sym-1435820"></a>

## UE::Geometry::FDynamicMeshEditor::SplitMesh

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 657 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::SplitMesh(const FDynamicMesh3 * SourceMesh,TArray<TUniquePtr<FDynamicMesh3>> & SplitMeshes,bool bSplitIfSingle,TFunctionRef<int (int)> TriIDToMeshID,int DeleteMeshID=-1,TArray<int32> * MeshIDPerSplitMesh=nullptr,bool bSortByMeshID=false)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433453)

Комментарий исходника

```
Create multiple meshes out of the source mesh by splitting triangles out.
Static because it creates multiple output meshes, so doesn't quite fit in the FDynamicMeshEditor model of operating on a single mesh

@param SourceMesh The mesh to split
@param SplitMeshes An array with one mesh per unique Mesh ID found in SourceMesh (optionally excluding the DeleteMeshID)
@param bSplitIfSingle Whether to still split if the split would just create a single mesh with no deletion.
@param TriIDToMeshID A function mapping Triangle IDs to Mesh IDs
@param DeleteMeshID If non-negative, triangles with this Mesh ID will be removed rather than being placed in a split mesh
@param MeshIDPerSplitMesh If non-null, will be filled with the Mesh ID for each of the SplitMeshes generated
@param bSortByMeshID If true, SplitMeshes will be sorted in order of increasing Mesh ID
@return true if needed split, false if there were not multiple mesh ids, and bSplitIfSingle was false. If false, the SplitMeshes array will not be updated.
```

<a id="sym-1435821"></a>

## UE::Geometry::FDynamicMeshEditor::RemoveSeamsAtEdges

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 665 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::RemoveSeamsAtEdges(const TSet<int32> & EidsToRemoveAsSeams,TDynamicMeshOverlay<float,2> * Overlay)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433455)

Комментарий исходника

```
Merge any seams in the given 2D attribute Overlay along the given mesh edge IDs

@param EidsToRemoveAsSeams list of edges to remove seams from
@return true on success
```

<a id="sym-1435822"></a>

## UE::Geometry::FDynamicMeshEditor::RemoveSeamsAtEdges

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 672 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::RemoveSeamsAtEdges(const TSet<int32> & EidsToRemoveAsSeams,TDynamicMeshOverlay<float,3> * Overlay)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433456)

Комментарий исходника

```
Merge any seams in the given (3D attribute) Overlay along the given mesh edge IDs

@param EidsToRemoveAsSeams list of edges to remove seams from
@return true on success
```

<a id="sym-1435823"></a>

## UE::Geometry::FDynamicMeshEditor::CreateSeamsAtEdges

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 685 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::CreateSeamsAtEdges(const TSet<int32> & EidsToMakeIntoSeams,TDynamicMeshOverlay<float,2> * Overlay,TArray<int32> * AddedElementIDs=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433457)

Комментарий исходника

```
Cut existing 2D attribute overlay topology with a set of edges. This allows for creating partial seams/darts, interior cuts, etc.

Avoids creating bowties in the overlay. In cases where an edge is not next to any present or future seams/borders, some
adjacent edge will be picked to be made into a seam as well, since it's impossible to make the original
into a seam otherwise.

@param EidsToMakeIntoSeams list of edges to turn into seams
@param AddedElementIDs if non-null, list of new elements created along the path will be stored here (not ordered)
@return true on success
```

<a id="sym-1435824"></a>

## UE::Geometry::FDynamicMeshEditor::CreateSeamsAtEdges

Source/Runtime/GeometryCore/Public/DynamicMeshEditor.h, строка 697 · prototype

```
bool UE::Geometry::FDynamicMeshEditor::CreateSeamsAtEdges(const TSet<int32> & EidsToMakeIntoSeams,TDynamicMeshOverlay<float,3> * Overlay,TArray<int32> * AddedElementIDs=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433458)

Комментарий исходника

```
Cut existing 3D attribute overlay topology with a set of edges. This allows for creating partial seams/darts, interior cuts, etc.

Avoids creating bowties in the overlay. In cases where an edge is not next to any present or future seams/borders, some
adjacent edge will be picked to be made into a seam as well, since it's impossible to make the original
into a seam otherwise.

@param EidsToMakeIntoSeams list of edges to turn into seams
@param AddedElementIDs if non-null, list of new elements created along the path will be stored here (not ordered)
@return true on success
```

<a id="sym-1435825"></a>

## UE::Geometry::FDynamicSubmesh3::FDynamicSubmesh3

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 38 · function

```
UE::Geometry::FDynamicSubmesh3::FDynamicSubmesh3()
```

AST · строки 38–38

```
38 Инициализирует — : BaseMesh(nullptr)
38 Пустое тело функции.
```

<a id="sym-1435826"></a>

## UE::Geometry::FDynamicSubmesh3::FDynamicSubmesh3

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 41 · function

```
UE::Geometry::FDynamicSubmesh3::FDynamicSubmesh3(const FDynamicMesh3 * BaseMesh)
```

AST · строки 41–43

```
41 Инициализирует — : BaseMesh(BaseMesh)
42 Пустое тело функции.
```

<a id="sym-1435827"></a>

## UE::Geometry::FDynamicSubmesh3::FDynamicSubmesh3

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 46 · function

```
UE::Geometry::FDynamicSubmesh3::FDynamicSubmesh3(const FDynamicMesh3 * BaseMesh,const TArray<int> & Triangles,int WantComponents=(int)EMeshComponents::All,bool bAttributes=true)
```

AST · строки 46–49

```
46 Инициализирует — : BaseMesh(BaseMesh)
48 Вызывает Compute(Triangles, WantComponents, bAttributes)
```

<a id="sym-1435828"></a>

## UE::Geometry::FDynamicSubmesh3::GetBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 52 · function

```
const FDynamicMesh3 * UE::Geometry::FDynamicSubmesh3::GetBaseMesh() const
```

AST · строки 52–55

```
54 Возвращает BaseMesh
```

<a id="sym-1435829"></a>

## UE::Geometry::FDynamicSubmesh3::GetSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 58 · function

```
FDynamicMesh3 & UE::Geometry::FDynamicSubmesh3::GetSubmesh()
```

Границы Ctags · строки 58–61

```
60 Возвращает Submesh
```

<a id="sym-1435830"></a>

## UE::Geometry::FDynamicSubmesh3::GetSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 64 · function

```
const FDynamicMesh3 & UE::Geometry::FDynamicSubmesh3::GetSubmesh() const
```

Границы Ctags · строки 64–67

```
66 Возвращает Submesh
```

<a id="sym-1435831"></a>

## UE::Geometry::FDynamicSubmesh3::GetBaseBorderEdges

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 70 · function

```
const TSet<int> UE::Geometry::FDynamicSubmesh3::GetBaseBorderEdges() const
```

AST · строки 70–73

```
72 Возвращает BaseBorderE
```

<a id="sym-1435832"></a>

## UE::Geometry::FDynamicSubmesh3::GetBaseBoundaryEdges

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 76 · function

```
const TSet<int> UE::Geometry::FDynamicSubmesh3::GetBaseBoundaryEdges() const
```

AST · строки 76–79

```
78 Возвращает BaseBoundaryE
```

<a id="sym-1435833"></a>

## UE::Geometry::FDynamicSubmesh3::GetBaseBorderVertices

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 82 · function

```
const TSet<int> UE::Geometry::FDynamicSubmesh3::GetBaseBorderVertices() const
```

AST · строки 82–85

```
84 Возвращает BaseBorderV
```

<a id="sym-1435834"></a>

## UE::Geometry::FDynamicSubmesh3::InBaseBorderEdges

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 88 · function

```
bool UE::Geometry::FDynamicSubmesh3::InBaseBorderEdges(int BaseEID) const
```

Возвращает результат BaseBorderE.Contains с аргументами BaseEID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает BaseBorderE.Contains(BaseEID)
```

<a id="sym-1435835"></a>

## UE::Geometry::FDynamicSubmesh3::InBaseBoundaryEdges

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 94 · function

```
bool UE::Geometry::FDynamicSubmesh3::InBaseBoundaryEdges(int BaseEID) const
```

Возвращает результат BaseBoundaryE.Contains с аргументами BaseEID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает BaseBoundaryE.Contains(BaseEID)
```

<a id="sym-1435836"></a>

## UE::Geometry::FDynamicSubmesh3::InBaseBorderVertices

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 100 · function

```
bool UE::Geometry::FDynamicSubmesh3::InBaseBorderVertices(int BaseVID) const
```

Возвращает результат BaseBorderV.Contains с аргументами BaseVID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает BaseBorderV.Contains(BaseVID)
```

<a id="sym-1435837"></a>

## UE::Geometry::FDynamicSubmesh3::MapVertexToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 106 · function

```
int UE::Geometry::FDynamicSubmesh3::MapVertexToSubmesh(int BaseVID) const
```

AST · строки 106–109

```
108 Возвращает Mappings.GetVertexMap().GetTo(BaseVID)
```

<a id="sym-1435838"></a>

## UE::Geometry::FDynamicSubmesh3::MapVertexToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 111 · function

```
int UE::Geometry::FDynamicSubmesh3::MapVertexToBaseMesh(int SubVID) const
```

AST · строки 111–114

```
113 Возвращает Mappings.GetVertexMap().GetFrom(SubVID)
```

<a id="sym-1435839"></a>

## UE::Geometry::FDynamicSubmesh3::MapVerticesToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 117 · function

```
FIndex2i UE::Geometry::FDynamicSubmesh3::MapVerticesToSubmesh(FIndex2i VIDs) const
```

AST · строки 117–120

```
119 Возвращает FIndex2i(MapVertexToSubmesh(VIDs.A), MapVertexToSubmesh(VIDs.B))
```

<a id="sym-1435840"></a>

## UE::Geometry::FDynamicSubmesh3::MapVerticesToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 122 · function

```
FIndex2i UE::Geometry::FDynamicSubmesh3::MapVerticesToBaseMesh(FIndex2i VIDs) const
```

AST · строки 122–125

```
124 Возвращает FIndex2i(MapVertexToBaseMesh(VIDs.A), MapVertexToBaseMesh(VIDs.B))
```

<a id="sym-1435841"></a>

## UE::Geometry::FDynamicSubmesh3::MapVerticesToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 127 · function

```
void UE::Geometry::FDynamicSubmesh3::MapVerticesToSubmesh(TArrayView<int> & Vertices) const
```

AST · строки 127–133

```
129 Цикл — for (int i = 0; i < Vertices.Num(); ++i)
131   Записывает в Vertices[i] значение MapVertexToSubmesh(Vertices[i])
```

<a id="sym-1435842"></a>

## UE::Geometry::FDynamicSubmesh3::MapEdgeToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 136 · function

```
int UE::Geometry::FDynamicSubmesh3::MapEdgeToSubmesh(int BaseEID) const
```

AST · строки 136–142

```
138 Вызывает check(BaseMesh)
139 Объявляет — FIndex2i base_ev = BaseMesh->GetEdgeV(BaseEID);
140 Объявляет — FIndex2i sub_ev = MapVerticesToSubmesh(base_ev);
141 Возвращает Submesh.FindEdge(sub_ev.A, sub_ev.B)
```

<a id="sym-1435843"></a>

## UE::Geometry::FDynamicSubmesh3::MapEdgeToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 144 · function

```
int UE::Geometry::FDynamicSubmesh3::MapEdgeToBaseMesh(int SubEID) const
```

AST · строки 144–150

```
146 Вызывает check(BaseMesh)
147 Объявляет — FIndex2i sub_ev = Submesh.GetEdgeV(SubEID);
148 Объявляет — FIndex2i base_ev = MapVerticesToBaseMesh(sub_ev);
149 Возвращает BaseMesh->FindEdge(base_ev.A, base_ev.B)
```

<a id="sym-1435844"></a>

## UE::Geometry::FDynamicSubmesh3::MapEdgesToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 152 · function

```
void UE::Geometry::FDynamicSubmesh3::MapEdgesToSubmesh(TArrayView<int> & Edges) const
```

AST · строки 152–158

```
154 Цикл — for (int i = 0; i < Edges.Num(); ++i)
156   Записывает в Edges[i] значение MapEdgeToSubmesh(Edges[i])
```

<a id="sym-1435845"></a>

## UE::Geometry::FDynamicSubmesh3::MapTriangleToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 162 · function

```
int UE::Geometry::FDynamicSubmesh3::MapTriangleToSubmesh(int BaseTID) const
```

AST · строки 162–166

```
164 Вызывает checkSlow(bComputeTriMaps)
165 Возвращает Mappings.GetTriangleMap().GetTo(BaseTID)
```

<a id="sym-1435846"></a>

## UE::Geometry::FDynamicSubmesh3::MapTriangleToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 168 · function

```
int UE::Geometry::FDynamicSubmesh3::MapTriangleToBaseMesh(int SubTID) const
```

AST · строки 168–172

```
170 Вызывает checkSlow(bComputeTriMaps)
171 Возвращает Mappings.GetTriangleMap().GetFrom(SubTID)
```

<a id="sym-1435847"></a>

## UE::Geometry::FDynamicSubmesh3::MapTrianglesToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 174 · function

```
void UE::Geometry::FDynamicSubmesh3::MapTrianglesToSubmesh(TArrayView<int> & Triangles) const
```

AST · строки 174–181

```
176 Вызывает checkSlow(bComputeTriMaps)
177 Цикл — for (int i = 0; i < Triangles.Num(); ++i)
179   Записывает в Triangles[i] значение MapTriangleToSubmesh(Triangles[i])
```

<a id="sym-1435848"></a>

## UE::Geometry::FDynamicSubmesh3::MapGroupToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 184 · function

```
int UE::Geometry::FDynamicSubmesh3::MapGroupToSubmesh(int BaseGID) const
```

AST · строки 184–188

```
186 Вызывает checkSlow(bComputeTriMaps)
187 Возвращает Mappings.GetGroupMap().GetTo(BaseGID)
```

<a id="sym-1435849"></a>

## UE::Geometry::FDynamicSubmesh3::MapGroupToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 190 · function

```
int UE::Geometry::FDynamicSubmesh3::MapGroupToBaseMesh(int SubGID) const
```

AST · строки 190–194

```
192 Вызывает checkSlow(bComputeTriMaps)
193 Возвращает Mappings.GetGroupMap().GetFrom(SubGID)
```

<a id="sym-1435850"></a>

## UE::Geometry::FDynamicSubmesh3::MapGroupsToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 196 · function

```
void UE::Geometry::FDynamicSubmesh3::MapGroupsToSubmesh(TArrayView<int32> GroupIDs) const
```

AST · строки 196–203

```
198 Вызывает checkSlow(bComputeTriMaps)
199 Цикл — for (int i = 0; i < GroupIDs.Num(); ++i)
201   Записывает в GroupIDs[i] значение MapGroupToSubmesh(GroupIDs[i])
```

<a id="sym-1435851"></a>

## UE::Geometry::FDynamicSubmesh3::MapNormalToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 206 · function

```
int UE::Geometry::FDynamicSubmesh3::MapNormalToSubmesh(int NormalLayer,int BaseNID) const
```

AST · строки 206–209

```
208 Возвращает Mappings.GetNormalMap(NormalLayer).GetTo(BaseNID)
```

<a id="sym-1435852"></a>

## UE::Geometry::FDynamicSubmesh3::MapNormalToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 212 · function

```
int UE::Geometry::FDynamicSubmesh3::MapNormalToBaseMesh(int NormalLayer,int SubNID) const
```

AST · строки 212–215

```
214 Возвращает Mappings.GetNormalMap(NormalLayer).GetFrom(SubNID)
```

<a id="sym-1435853"></a>

## UE::Geometry::FDynamicSubmesh3::MapUVToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 218 · function

```
int UE::Geometry::FDynamicSubmesh3::MapUVToSubmesh(int UVLayer,int BaseUVID) const
```

AST · строки 218–221

```
220 Возвращает Mappings.GetUVMap(UVLayer).GetTo(BaseUVID)
```

<a id="sym-1435854"></a>

## UE::Geometry::FDynamicSubmesh3::MapUVToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 224 · function

```
int UE::Geometry::FDynamicSubmesh3::MapUVToBaseMesh(int UVLayer,int SubUVID) const
```

AST · строки 224–227

```
226 Возвращает Mappings.GetUVMap(UVLayer).GetFrom(SubUVID)
```

<a id="sym-1435855"></a>

## UE::Geometry::FDynamicSubmesh3::MapColorToSubmesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 230 · function

```
int UE::Geometry::FDynamicSubmesh3::MapColorToSubmesh(int BaseCID) const
```

AST · строки 230–233

```
232 Возвращает Mappings.GetColorMap().GetTo(BaseCID)
```

<a id="sym-1435856"></a>

## UE::Geometry::FDynamicSubmesh3::MapColorToBaseMesh

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 236 · function

```
int UE::Geometry::FDynamicSubmesh3::MapColorToBaseMesh(int SubCID) const
```

AST · строки 236–239

```
238 Возвращает Mappings.GetColorMap().GetFrom(SubCID)
```

<a id="sym-1435857"></a>

## UE::Geometry::FDynamicSubmesh3::Compute

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 247 · function

```
void UE::Geometry::FDynamicSubmesh3::Compute(const TArrayView<const int> & SubTriangles,int WantComponents=(int)EMeshComponents::All,bool bAttributes=true)
```

AST · строки 247–264

```
249 Вызывает check(BaseMesh)
252 Записывает в Submesh значение FDynamicMesh3((EMeshComponents)(BaseMesh->GetComponentsFlags() & WantComponents))
253 Если (bAttributes && BaseMesh->HasAttributes())
255   Вызывает Submesh.EnableAttributes()
256   Вызывает Submesh.Attributes()->EnableMatchingAttributes(*BaseMesh->Attributes())
259 Объявляет — FDynamicMeshEditor Editor(&Submesh);
260 Объявляет — FDynamicMeshEditResult ResultOut;
261 Вызывает Editor.AppendTriangles(BaseMesh, SubTriangles, Mappings, ResultOut, bComputeTriMaps)
263 Вызывает ComputeBoundaryInfo(SubTriangles)
```

<a id="sym-1435858"></a>

## UE::Geometry::FDynamicSubmesh3::Compute

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 267 · function

```
void UE::Geometry::FDynamicSubmesh3::Compute(FDynamicMesh3 * Base,const TArrayView<const int> & Triangles,int WantComponents=(int)EMeshComponents::All,bool bAttributes=true)
```

AST · строки 267–271

```
269 Записывает в BaseMesh значение Base
270 Вызывает Compute(Triangles, WantComponents, bAttributes)
```

<a id="sym-1435859"></a>

## UE::Geometry::FDynamicSubmesh3::ComputeBoundaryInfo

Source/Runtime/GeometryCore/Public/DynamicSubmesh3.h, строка 279 · function

```
void UE::Geometry::FDynamicSubmesh3::ComputeBoundaryInfo(const TArrayView<const int> & SubTriangles)
```

AST · строки 279–321

```
281 Вызывает check(BaseMesh)
284 Объявляет — FIndexFlagSet SubTris(BaseMesh->MaxTriangleID(), SubTriangles.Num());
285 Перебор — for (int TID : SubTriangles)
287   Вызывает SubTris.Add(TID)
290 Вызывает BaseBorderV.Reset()
291 Вызывает BaseBorderE.Reset()
292 Вызывает BaseBoundaryE.Reset()
299 Перебор — for (int TID : SubTriangles)
301   Объявляет — FIndex3i tedges = BaseMesh->GetTriEdges(TID);
302   Цикл — for (int j = 0; j < 3; ++j)
304     Объявляет — int eid = tedges[j];
305     Объявляет — FIndex2i tris = BaseMesh->GetEdgeT(eid);
306     Если (tris.B == FDynamicMesh3::InvalidID)
308       Вызывает BaseBoundaryE.Add(eid)
311     Иначе
311       Если (SubTris[tris.A] != SubTris[tris.B])
313         Вызывает BaseBorderE.Add(eid)
314         Объявляет — FIndex2i ve = BaseMesh->GetEdgeV(eid);
315         Вызывает BaseBorderV.Add(ve.A)
316         Вызывает BaseBorderV.Add(ve.B)
```

<a id="sym-1435860"></a>

## UE::Geometry::FEdgeLoop::FEdgeLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 35 · function

```
UE::Geometry::FEdgeLoop::FEdgeLoop()
```

Выполняет присваивание Mesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Mesh значение nullptr
```

<a id="sym-1435861"></a>

## UE::Geometry::FEdgeLoop::FEdgeLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 40 · function

```
UE::Geometry::FEdgeLoop::FEdgeLoop(const FDynamicMesh3 * mesh)
```

Выполняет присваивание Mesh из mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Mesh значение mesh
```

<a id="sym-1435862"></a>

## UE::Geometry::FEdgeLoop::FEdgeLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 48 · function

```
UE::Geometry::FEdgeLoop::FEdgeLoop(const FDynamicMesh3 * mesh,const TArray<int> & vertices,const TArray<int> & edges)
```

AST · строки 48–53

```
50 Записывает в Mesh значение mesh
51 Записывает в Vertices значение vertices
52 Записывает в Edges значение edges
```

<a id="sym-1435863"></a>

## UE::Geometry::FEdgeLoop::Initialize

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 59 · prototype

```
void UE::Geometry::FEdgeLoop::Initialize(const FDynamicMesh3 * mesh,const TArray<int> & vertices,const TArray<int> & edges,const TArray<int> * BowtieVerticesIn=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433459)

Комментарий исходника

```
Initialize the loop data
```

<a id="sym-1435864"></a>

## UE::Geometry::FEdgeLoop::InitializeFromEdges

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 65 · prototype

```
void UE::Geometry::FEdgeLoop::InitializeFromEdges(const TArray<int> & EdgesIn)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433460)

Комментарий исходника

```
Construct an FEdgeLoop from a list of edges of the mesh
@param EdgesIn list of sequential connected edges
```

<a id="sym-1435865"></a>

## UE::Geometry::FEdgeLoop::InitializeFromEdges

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 72 · function

```
void UE::Geometry::FEdgeLoop::InitializeFromEdges(const FDynamicMesh3 * MeshIn,const TArray<int> & EdgesIn)
```

AST · строки 72–76

```
74 Записывает в Mesh значение MeshIn
75 Вызывает InitializeFromEdges(EdgesIn)
```

<a id="sym-1435866"></a>

## UE::Geometry::FEdgeLoop::InitializeFromVertices

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 86 · prototype

```
bool UE::Geometry::FEdgeLoop::InitializeFromVertices(const TArray<int> & VerticesIn,bool bAutoOrient=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433461)

Комментарий исходника

```
Construct EdgeLoop from list of vertices of mesh
@param VerticesIn list of vertices that are sequentially connected by edges
@param bAutoOrient if true, and any of the edges are boundary edges, we will re-orient the loop to be consistent with boundary edges
@return false if we found any parts of vertices that are not connected by an edge
```

<a id="sym-1435867"></a>

## UE::Geometry::FEdgeLoop::InitializeFromVertices

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 95 · function

```
bool UE::Geometry::FEdgeLoop::InitializeFromVertices(const FDynamicMesh3 * MeshIn,const TArray<int> & VerticesIn,bool bAutoOrient=true)
```

AST · строки 95–99

```
97 Записывает в Mesh значение MeshIn
98 Возвращает InitializeFromVertices(VerticesIn, bAutoOrient)
```

<a id="sym-1435868"></a>

## UE::Geometry::FEdgeLoop::SetBowtieVertices

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 105 · function

```
void UE::Geometry::FEdgeLoop::SetBowtieVertices(const TArray<int> & Bowties)
```

AST · строки 105–109

```
107 Записывает в BowtieVertices значение Bowties
108 Записывает в bBowtiesCalculated значение true
```

<a id="sym-1435869"></a>

## UE::Geometry::FEdgeLoop::CalculateBowtieVertices

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 115 · prototype

```
void UE::Geometry::FEdgeLoop::CalculateBowtieVertices()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433462)

Комментарий исходника

```
Populate the BowtieVertices member
```

<a id="sym-1435870"></a>

## UE::Geometry::FEdgeLoop::GetVertexCount

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 120 · function

```
int UE::Geometry::FEdgeLoop::GetVertexCount() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Vertices.Num()
```

<a id="sym-1435871"></a>

## UE::Geometry::FEdgeLoop::GetEdgeCount

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 128 · function

```
int UE::Geometry::FEdgeLoop::GetEdgeCount() const
```

Возвращает результат Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает Edges.Num()
```

<a id="sym-1435872"></a>

## UE::Geometry::FEdgeLoop::GetVertex

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 136 · function

```
FVector3d UE::Geometry::FEdgeLoop::GetVertex(int LoopIndex) const
```

Возвращает результат Mesh->GetVertex с аргументами Vertices[LoopIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает Mesh->GetVertex(Vertices[LoopIndex])
```

<a id="sym-1435873"></a>

## UE::Geometry::FEdgeLoop::GetPrevVertex

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 144 · function

```
FVector3d UE::Geometry::FEdgeLoop::GetPrevVertex(int32 LoopIndex) const
```

AST · строки 144–147

```
146 Возвращает Mesh->GetVertex(Vertices[ (LoopIndex == 0) ? (Vertices.Num()-1) : (LoopIndex-1) ])
```

<a id="sym-1435874"></a>

## UE::Geometry::FEdgeLoop::GetNextVertex

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 152 · function

```
FVector3d UE::Geometry::FEdgeLoop::GetNextVertex(int32 LoopIndex) const
```

AST · строки 152–155

```
154 Возвращает Mesh->GetVertex(Vertices[ (LoopIndex + 1) % Vertices.Num() ])
```

<a id="sym-1435875"></a>

## UE::Geometry::FEdgeLoop::GetBounds

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 162 · prototype

```
FAxisAlignedBox3d UE::Geometry::FEdgeLoop::GetBounds() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433463)

Комментарий исходника

```
@return bounding box of the vertices of the EdgeLoop
```

<a id="sym-1435876"></a>

## UE::Geometry::FEdgeLoop::GetVertices

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 168 · function

```
void UE::Geometry::FEdgeLoop::GetVertices(TArray<VecType> & VerticesOut) const
```

AST · строки 168–176

```
170 Объявляет — int NumV = Vertices.Num();
171 Цикл — for (int i = 0; i < NumV; ++i)
173   Объявляет — VecType Pos = Mesh->GetVertex(Vertices[i]);
174   Вызывает VerticesOut.Add(Pos)
```

<a id="sym-1435877"></a>

## UE::Geometry::FEdgeLoop::SetCorrectOrientation

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 184 · prototype

```
bool UE::Geometry::FEdgeLoop::SetCorrectOrientation()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433464)

Комментарий исходника

```
If any edges if the loop are on a mesh boundary, we can check that the loop is 
oriented such that it corresponds with the boundary edges, and if not, reverse it.
@return true if the loop was reversed
```

<a id="sym-1435878"></a>

## UE::Geometry::FEdgeLoop::Reverse

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 190 · function

```
void UE::Geometry::FEdgeLoop::Reverse()
```

AST · строки 190–194

```
192 Вызывает Algo::Reverse(Vertices)
193 Вызывает Algo::Reverse(Edges)
```

<a id="sym-1435879"></a>

## UE::Geometry::FEdgeLoop::IsInternalLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 200 · prototype

```
bool UE::Geometry::FEdgeLoop::IsInternalLoop() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433465)

Комментарий исходника

```
@return true if all edges of this loop are internal edges, ie not on the mesh boundary
```

<a id="sym-1435880"></a>

## UE::Geometry::FEdgeLoop::IsBoundaryLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 207 · prototype

```
bool UE::Geometry::FEdgeLoop::IsBoundaryLoop(const FDynamicMesh3 * TestMesh=nullptr) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433466)

Комментарий исходника

```
@param TestMesh use this mesh instead of the internal Mesh pointer
@return true if all edges of this loop are boundary edges
```

<a id="sym-1435881"></a>

## UE::Geometry::FEdgeLoop::FindVertexIndex

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 213 · prototype

```
int UE::Geometry::FEdgeLoop::FindVertexIndex(int VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433467)

Комментарий исходника

```
@return index of VertexID in the Vertices list, or -1 if not found
```

<a id="sym-1435882"></a>

## UE::Geometry::FEdgeLoop::FindNearestVertexIndex

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 219 · prototype

```
int UE::Geometry::FEdgeLoop::FindNearestVertexIndex(const FVector3d & QueryPoint) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433468)

Комментарий исходника

```
@return index of vertex in the Vertices list that is closest to QueryPoint
```

<a id="sym-1435883"></a>

## UE::Geometry::FEdgeLoop::CheckValidity

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 227 · prototype

```
bool UE::Geometry::FEdgeLoop::CheckValidity(EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433469)

Комментарий исходника

```
Exhaustively check that verts and edges of this EdgeLoop are consistent. This is quite expensive.
@return true if loop is consistent/valid
```

<a id="sym-1435884"></a>

## UE::Geometry::FEdgeLoop::VertexLoopToEdgeLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 238 · prototype

```
void UE::Geometry::FEdgeLoop::VertexLoopToEdgeLoop(const FDynamicMesh3 * Mesh,const TArray<int> & VertexLoop,TArray<int> & OutEdgeLoop)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433473)

Комментарий исходника

```
Utility function to convert a vertex loop to an edge loop
@param Mesh mesh to operate on
@param VertexLoop ordered list of vertices
@param OutEdgeLoop computed list of sequential connected vertices
```

<a id="sym-1435885"></a>

## UE::Geometry::ConvertLoopToTriOrderedEdgeLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 258 · prototype

```
bool UE::Geometry::ConvertLoopToTriOrderedEdgeLoop(const FDynamicMesh3 & Mesh,const TArray<int32> & VertexLoop,const TArray<int32> & EdgeLoop,TFunctionRef<int (int EdgeID,int TriangleA,int TriangleB)> SelectEdgeTriangleFunc,TArray<FMeshTriOrderedEdgeID> & TriOrderedEdgesLoopOut)
```

Комментарий исходника

```
Convert the input Vertex/Edge loop into an edge loop representation that is
independent of Vertex/Edge IDs. See description of FMeshTriOrderedEdgeID for
more information on how this works. But essentially the resulting TriOrderedEdgesLoopOut
is stable across some topological changes, in particular if the vertices of
the loop change but the triangle topology remains the same (eg if a bowtie vertex
is disconnected, or if the mesh is disconnected along the edge loop), the encoded
loop remains valid, while an explicit vertex or edge loop would not.

@param SelectEdgeTriangleFunc This function is used to select which triangle to use for encoding at each edge
```

<a id="sym-1435886"></a>

## UE::Geometry::ConvertLoopToTriOrderedEdgeLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 266 · prototype

```
bool UE::Geometry::ConvertLoopToTriOrderedEdgeLoop(const FDynamicMesh3 & Mesh,const TArray<int32> & VertexLoop,const TArray<int32> & EdgeLoop,TArray<FMeshTriOrderedEdgeID> & TriOrderedEdgesLoopOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433474)

Комментарий исходника

```
Variant of ConvertLoopToTriOrderedEdgeLoop that always encodes using EdgeTriangles.A, ie suitable for encoding open border loops
```

<a id="sym-1435887"></a>

## UE::Geometry::ConvertTriOrderedEdgeLoopToLoop

Source/Runtime/GeometryCore/Public/EdgeLoop.h, строка 275 · prototype

```
bool UE::Geometry::ConvertTriOrderedEdgeLoopToLoop(const FDynamicMesh3 & Mesh,const TArray<FMeshTriOrderedEdgeID> & TriOrderedEdgesLoopOut,TArray<int32> & VertexLoop,TArray<int32> * EdgeLoop=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433477)

Комментарий исходника

```
Recover the current Vertex and Edge loops given an encoded loop of FMeshTriOrderedEdgeID.
See FMeshTriOrderedEdgeID for details on this encoding, this function basically reverses
ConvertLoopToTriOrderedEdgeLoop() for the current mesh topology
```

<a id="sym-1435888"></a>

## UE::Geometry::FEdgeSpan::FEdgeSpan

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 37 · function

```
UE::Geometry::FEdgeSpan::FEdgeSpan()
```

Выполняет присваивание Mesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в Mesh значение nullptr
```

<a id="sym-1435889"></a>

## UE::Geometry::FEdgeSpan::FEdgeSpan

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 42 · function

```
UE::Geometry::FEdgeSpan::FEdgeSpan(const FDynamicMesh3 * mesh)
```

Выполняет присваивание Mesh из mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в Mesh значение mesh
```

<a id="sym-1435890"></a>

## UE::Geometry::FEdgeSpan::FEdgeSpan

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 50 · function

```
UE::Geometry::FEdgeSpan::FEdgeSpan(const FDynamicMesh3 * mesh,const TArray<int> & vertices,const TArray<int> & edges)
```

AST · строки 50–55

```
52 Записывает в Mesh значение mesh
53 Записывает в Vertices значение vertices
54 Записывает в Edges значение edges
```

<a id="sym-1435891"></a>

## UE::Geometry::FEdgeSpan::Initialize

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 61 · prototype

```
void UE::Geometry::FEdgeSpan::Initialize(const FDynamicMesh3 * mesh,const TArray<int> & vertices,const TArray<int> & edges,const TArray<int> * BowtieVerticesIn=nullptr)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433478)

Комментарий исходника

```
Initialize the loop data
```

<a id="sym-1435892"></a>

## UE::Geometry::FEdgeSpan::InitializeFromEdges

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 68 · prototype

```
void UE::Geometry::FEdgeSpan::InitializeFromEdges(const TArray<int> & EdgesIn)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433479)

Комментарий исходника

```
Construct an FEdgeSpan from a list of edges of the mesh
@param EdgesIn list of sequential connected edges
```

<a id="sym-1435893"></a>

## UE::Geometry::FEdgeSpan::InitializeFromEdges

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 76 · function

```
void UE::Geometry::FEdgeSpan::InitializeFromEdges(const FDynamicMesh3 * MeshIn,const TArray<int> & EdgesIn)
```

AST · строки 76–80

```
78 Записывает в Mesh значение MeshIn
79 Вызывает InitializeFromEdges(EdgesIn)
```

<a id="sym-1435894"></a>

## UE::Geometry::FEdgeSpan::InitializeFromVertices

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 90 · function

```
bool UE::Geometry::FEdgeSpan::InitializeFromVertices(const FDynamicMesh3 * MeshIn,const TArray<int> & VerticesIn,bool bAutoOrient=true)
```

AST · строки 90–94

```
92 Записывает в Mesh значение MeshIn
93 Возвращает InitializeFromVertices(VerticesIn, bAutoOrient)
```

<a id="sym-1435895"></a>

## UE::Geometry::FEdgeSpan::InitializeFromVertices

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 103 · prototype

```
bool UE::Geometry::FEdgeSpan::InitializeFromVertices(const TArray<int> & VerticesIn,bool bAutoOrient=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433480)

Комментарий исходника

```
Construct EdgeSpan from list of vertices of mesh
@param VerticesIn list of vertices that are sequentially connected by edges
@param bAutoOrient if true, and any of the edges are boundary edges, we will re-orient the span to be consistent with boundary edges
@return false if we found any parts of VerticesIn that are not connected by an edge
```

<a id="sym-1435896"></a>

## UE::Geometry::FEdgeSpan::SetBowtieVertices

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 107 · function

```
void UE::Geometry::FEdgeSpan::SetBowtieVertices(const TArray<int> & Bowties)
```

AST · строки 107–111

```
109 Записывает в BowtieVertices значение Bowties
110 Записывает в bBowtiesCalculated значение true
```

<a id="sym-1435897"></a>

## UE::Geometry::FEdgeSpan::CalculateBowtieVertices

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 117 · prototype

```
void UE::Geometry::FEdgeSpan::CalculateBowtieVertices()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433481)

Комментарий исходника

```
Populate the BowtieVertices member
```

<a id="sym-1435898"></a>

## UE::Geometry::FEdgeSpan::GetVertexCount

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 123 · function

```
int UE::Geometry::FEdgeSpan::GetVertexCount() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает Vertices.Num()
```

<a id="sym-1435899"></a>

## UE::Geometry::FEdgeSpan::GetEdgeCount

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 131 · function

```
int UE::Geometry::FEdgeSpan::GetEdgeCount() const
```

Возвращает результат Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Edges.Num()
```

<a id="sym-1435900"></a>

## UE::Geometry::FEdgeSpan::GetVertex

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 139 · function

```
FVector3d UE::Geometry::FEdgeSpan::GetVertex(int SpanIndex) const
```

Возвращает результат Mesh->GetVertex с аргументами Vertices[SpanIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Mesh->GetVertex(Vertices[SpanIndex])
```

<a id="sym-1435901"></a>

## UE::Geometry::FEdgeSpan::GetBounds

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 147 · prototype

```
FAxisAlignedBox3d UE::Geometry::FEdgeSpan::GetBounds() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433482)

Комментарий исходника

```
@return bounding box of the vertices of the EdgeSpan
```

<a id="sym-1435902"></a>

## UE::Geometry::FEdgeSpan::GetPolyline

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 153 · prototype

```
void UE::Geometry::FEdgeSpan::GetPolyline(FPolyline3d & PolylineOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433483)

Комментарий исходника

```
Extract Polyline from Mesh based on vertex list
```

<a id="sym-1435903"></a>

## UE::Geometry::FEdgeSpan::SetCorrectOrientation

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 160 · prototype

```
bool UE::Geometry::FEdgeSpan::SetCorrectOrientation()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433484)

Комментарий исходника

```
If any edges if the span are on a mesh boundary, we can check that the span is
oriented such that it corresponds with the boundary edges, and if not, reverse it.
@return true if the span was reversed
```

<a id="sym-1435904"></a>

## UE::Geometry::FEdgeSpan::Reverse

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 166 · function

```
void UE::Geometry::FEdgeSpan::Reverse()
```

AST · строки 166–170

```
168 Вызывает Algo::Reverse(Vertices)
169 Вызывает Algo::Reverse(Edges)
```

<a id="sym-1435905"></a>

## UE::Geometry::FEdgeSpan::IsInternalspan

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 176 · prototype

```
bool UE::Geometry::FEdgeSpan::IsInternalspan() const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433485)

Комментарий исходника

```
@return true if all edges of this span are internal edges, ie not on the mesh boundary
```

<a id="sym-1435906"></a>

## UE::Geometry::FEdgeSpan::IsBoundaryspan

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 182 · prototype

```
bool UE::Geometry::FEdgeSpan::IsBoundaryspan(const FDynamicMesh3 * TestMesh=nullptr) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433486)

Комментарий исходника

```
@param TestMesh use this mesh instead of the internal Mesh pointer
@return true if all edges of this span are boundary edges
```

<a id="sym-1435907"></a>

## UE::Geometry::FEdgeSpan::FindVertexIndex

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 187 · prototype

```
int UE::Geometry::FEdgeSpan::FindVertexIndex(int VertexID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433487)

Комментарий исходника

```
@return index of VertexID in the Vertices list, or -1 if not found
```

<a id="sym-1435908"></a>

## UE::Geometry::FEdgeSpan::FindNearestVertexIndex

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 192 · prototype

```
int UE::Geometry::FEdgeSpan::FindNearestVertexIndex(const FVector3d & QueryPoint) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433488)

Комментарий исходника

```
@return index of vertex in the Vertices list that is closest to QueryPoint
```

<a id="sym-1435909"></a>

## UE::Geometry::FEdgeSpan::CheckValidity

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 199 · prototype

```
bool UE::Geometry::FEdgeSpan::CheckValidity(EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433489)

Комментарий исходника

```
Exhaustively check that verts and edges of this EdgeSpan are consistent. This is quite expensive.
@return true if span is consistent/valid
```

<a id="sym-1435910"></a>

## UE::Geometry::FEdgeSpan::VertexSpanToEdgeSpan

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 209 · prototype

```
void UE::Geometry::FEdgeSpan::VertexSpanToEdgeSpan(const FDynamicMesh3 * Mesh,const TArray<int> & VertexSpan,TArray<int> & OutEdgeSpan)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433493)

Комментарий исходника

```
Utility function to convert a vertex span to an edge span
@param Mesh mesh to operate on
@param Vertexspan ordered list of vertices
@param OutEdgeSpan computed list of sequential connected vertices
```

<a id="sym-1435911"></a>

## UE::Geometry::FEdgeSpan::GetSubspansByAngle

Source/Runtime/GeometryCore/Public/EdgeSpan.h, строка 218 · prototype

```
void UE::Geometry::FEdgeSpan::GetSubspansByAngle(double AngleThresholdDeg,int32 MinSpanSize,TArray<FEdgeSpan> & OutSpans) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433494)

Комментарий исходника

```
Split a single EdgeSpan into multiple subspans based on an edge angle threshold. Subspans are copied out, the original span is not modified.
@param AngleThresholdDeg max angle between adjacant edges to mark a vertex as a "corner" (in degrees). Angle is measured between edge vectors extending from their
						common vertex, so a value of 180 means all vertices would be labelled as corners.
@param MinSpanSize minimum number of edges necessary for a subspan, regardless of angles between edges. Subspans that would be too small are merged to adjacent subspans.
@param OutSpan output subspans
```

<a id="sym-1435912"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 41 · function

```
UE::Geometry::TFrame3::TFrame3()
```

AST · строки 41–45

```
43 Записывает в Origin значение TVector<RealType>::Zero()
44 Записывает в Rotation значение TQuaternion<RealType>::Identity()
```

<a id="sym-1435913"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 50 · function

```
UE::Geometry::TFrame3::TFrame3(const TVector<RealType> & OriginIn)
```

AST · строки 50–54

```
52 Записывает в Origin значение OriginIn
53 Записывает в Rotation значение TQuaternion<RealType>::Identity()
```

<a id="sym-1435914"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 59 · function

```
UE::Geometry::TFrame3::TFrame3(const TVector<RealType> & OriginIn,const TQuaternion<RealType> RotationIn)
```

AST · строки 59–63

```
61 Записывает в Origin значение OriginIn
62 Записывает в Rotation значение RotationIn
```

<a id="sym-1435915"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 70 · function

```
UE::Geometry::TFrame3::TFrame3(const TVector<RealType> & OriginIn,const TVector<RealType> & SetZ)
```

AST · строки 70–74

```
72 Записывает в Origin значение OriginIn
73 Вызывает Rotation.SetFromTo(TVector<RealType>::UnitZ(), SetZ)
```

<a id="sym-1435916"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 83 · function

```
UE::Geometry::TFrame3::TFrame3(const TVector<RealType> & OriginIn,const TVector<RealType> & X,const TVector<RealType> & Y,const TVector<RealType> & Z)
```

AST · строки 83–87

```
85 Записывает в Origin значение OriginIn
86 Записывает в Rotation значение TQuaternion<RealType>( TMatrix3<RealType>(X, Y, Z, false) )
```

<a id="sym-1435917"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 90 · function

```
UE::Geometry::TFrame3::TFrame3(const FTransform & Transform)
```

AST · строки 90–94

```
92 Записывает в Origin значение TVector<RealType>(Transform.GetTranslation())
93 Записывает в Rotation значение TQuaternion<RealType>(Transform.GetRotation())
```

<a id="sym-1435918"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 97 · function

```
UE::Geometry::TFrame3::TFrame3(const FPlane & Plane)
```

AST · строки 97–102

```
99 Объявляет — FVector Normal(Plane.X, Plane.Y, Plane.Z);
100 Записывает в Origin значение (RealType)Plane.W * TVector<RealType>(Normal)
101 Вызывает Rotation.SetFromTo(TVector<RealType>::UnitZ(), (TVector<RealType>)Normal)
```

<a id="sym-1435919"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 106 · function

```
UE::Geometry::TFrame3::TFrame3(const FVector & OriginIn,const FQuat & RotationIn)
```

AST · строки 106–110

```
108 Записывает в Origin значение TVector<RealType>(OriginIn)
109 Записывает в Rotation значение TQuaternion<RealType>(RotationIn)
```

<a id="sym-1435920"></a>

## UE::Geometry::TFrame3::TFrame3

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 114 · function

```
UE::Geometry::TFrame3::TFrame3(const TFrame3<RealType2> & OtherFrame)
```

AST · строки 114–118

```
116 Записывает в Origin значение static_cast<TVector<RealType>>(OtherFrame.Origin)
117 Записывает в Rotation значение static_cast<TQuaternion<RealType>>(OtherFrame.Rotation)
```

<a id="sym-1435921"></a>

## UE::Geometry::TFrame3::GetAxis

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 125 · function

```
TVector<RealType> UE::Geometry::TFrame3::GetAxis(int AxisIndex) const
```

AST · строки 125–139

```
127 Выбор ветви — switch (AxisIndex)
129   Ветка 0
130     Возвращает Rotation.AxisX()
131   Ветка 1
132     Возвращает Rotation.AxisY()
133   Ветка 2
134     Возвращает Rotation.AxisZ()
135   Ветка default
136     Вызывает checkNoEntry()
137     Возвращает TVector<RealType>::Zero()
```

<a id="sym-1435922"></a>

## UE::Geometry::TFrame3::GetAxes

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 144 · function

```
void UE::Geometry::TFrame3::GetAxes(TVector<RealType> & X,TVector<RealType> & Y,TVector<RealType> & Z) const
```

Передаёт управление Rotation.GetAxes с аргументами X, Y, Z. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Rotation.GetAxes(X, Y, Z)
```

<a id="sym-1435923"></a>

## UE::Geometry::TFrame3::X

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 150 · function

```
TVector<RealType> UE::Geometry::TFrame3::X() const
```

Возвращает результат Rotation.AxisX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Rotation.AxisX()
```

<a id="sym-1435924"></a>

## UE::Geometry::TFrame3::Y

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 156 · function

```
TVector<RealType> UE::Geometry::TFrame3::Y() const
```

Возвращает результат Rotation.AxisY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает Rotation.AxisY()
```

<a id="sym-1435925"></a>

## UE::Geometry::TFrame3::Z

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 162 · function

```
TVector<RealType> UE::Geometry::TFrame3::Z() const
```

Возвращает результат Rotation.AxisZ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Rotation.AxisZ()
```

<a id="sym-1435926"></a>

## UE::Geometry::TFrame3::ToFTransform

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 168 · function

```
FTransform UE::Geometry::TFrame3::ToFTransform() const
```

AST · строки 168–171

```
170 Возвращает FTransform((FQuat)Rotation, (FVector)Origin)
```

<a id="sym-1435927"></a>

## UE::Geometry::TFrame3::ToInverseFTransform

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 174 · function

```
FTransform UE::Geometry::TFrame3::ToInverseFTransform() const
```

AST · строки 174–178

```
176 Объявляет — TQuaternion<RealType> InverseRotation = Rotation.Inverse();
177 Возвращает FTransform((FQuat)InverseRotation, (FVector)(InverseRotation * (-Origin)))
```

<a id="sym-1435928"></a>

## UE::Geometry::TFrame3::ToFPlane

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 181 · function

```
FPlane UE::Geometry::TFrame3::ToFPlane() const
```

AST · строки 181–184

```
183 Возвращает FPlane((FVector)Origin, (FVector)Z())
```

<a id="sym-1435929"></a>

## UE::Geometry::TFrame3::ToTransform

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 187 · function

```
TTransformSRT3<RealType> UE::Geometry::TFrame3::ToTransform() const
```

AST · строки 187–190

```
189 Возвращает TTransformSRT3<RealType>(Rotation, Origin)
```

<a id="sym-1435930"></a>

## UE::Geometry::TFrame3::ToInverseTransform

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 193 · function

```
TTransformSRT3<RealType> UE::Geometry::TFrame3::ToInverseTransform() const
```

AST · строки 193–197

```
195 Объявляет — TQuaternion<RealType> InverseRotation = Rotation.Inverse();
196 Возвращает TTransformSRT3<RealType>(InverseRotation, InverseRotation * (-Origin))
```

<a id="sym-1435931"></a>

## UE::Geometry::TFrame3::PointAt

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 200 · function

```
TVector<RealType> UE::Geometry::TFrame3::PointAt(RealType X,RealType Y,RealType Z) const
```

AST · строки 200–203

```
202 Возвращает Rotation * TVector<RealType>(X,Y,Z) + Origin
```

<a id="sym-1435932"></a>

## UE::Geometry::TFrame3::PointAt

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 206 · function

```
TVector<RealType> UE::Geometry::TFrame3::PointAt(const TVector<RealType> & Point) const
```

AST · строки 206–209

```
208 Возвращает Rotation * TVector<RealType>(Point.X, Point.Y, Point.Z) + Origin
```

<a id="sym-1435933"></a>

## UE::Geometry::TFrame3::ToFramePoint

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 212 · function

```
TVector<RealType> UE::Geometry::TFrame3::ToFramePoint(const TVector<RealType> & Point) const
```

AST · строки 212–215

```
214 Возвращает Rotation.InverseMultiply((Point-Origin))
```

<a id="sym-1435934"></a>

## UE::Geometry::TFrame3::FromFramePoint

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 217 · function

```
TVector<RealType> UE::Geometry::TFrame3::FromFramePoint(const TVector<RealType> & Point) const
```

AST · строки 217–220

```
219 Возвращает Rotation * Point + Origin
```

<a id="sym-1435935"></a>

## UE::Geometry::TFrame3::ToFrameVector

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 224 · function

```
TVector<RealType> UE::Geometry::TFrame3::ToFrameVector(const TVector<RealType> & Vector) const
```

Возвращает результат Rotation.InverseMultiply с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Rotation.InverseMultiply(Vector)
```

<a id="sym-1435936"></a>

## UE::Geometry::TFrame3::FromFrameVector

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 229 · function

```
TVector<RealType> UE::Geometry::TFrame3::FromFrameVector(const TVector<RealType> & Vector) const
```

AST · строки 229–232

```
231 Возвращает Rotation * Vector
```

<a id="sym-1435937"></a>

## UE::Geometry::TFrame3::ToFrame

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 236 · function

```
TQuaternion<RealType> UE::Geometry::TFrame3::ToFrame(const TQuaternion<RealType> & Quat) const
```

AST · строки 236–239

```
238 Возвращает Rotation.Inverse() * Quat
```

<a id="sym-1435938"></a>

## UE::Geometry::TFrame3::FromFrame

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 241 · function

```
TQuaternion<RealType> UE::Geometry::TFrame3::FromFrame(const TQuaternion<RealType> & Quat) const
```

AST · строки 241–244

```
243 Возвращает Rotation * Quat
```

<a id="sym-1435939"></a>

## UE::Geometry::TFrame3::ToFrame

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 248 · function

```
TRay<RealType> UE::Geometry::TFrame3::ToFrame(const TRay<RealType> & Ray) const
```

AST · строки 248–251

```
250 Возвращает TRay<RealType>(ToFramePoint(Ray.Origin), ToFrameVector(Ray.Direction))
```

<a id="sym-1435940"></a>

## UE::Geometry::TFrame3::FromFrame

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 253 · function

```
TRay<RealType> UE::Geometry::TFrame3::FromFrame(const TRay<RealType> & Ray) const
```

AST · строки 253–256

```
255 Возвращает TRay<RealType>(FromFramePoint(Ray.Origin), FromFrameVector(Ray.Direction))
```

<a id="sym-1435941"></a>

## UE::Geometry::TFrame3::ToFrame

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 260 · function

```
TFrame3<RealType> UE::Geometry::TFrame3::ToFrame(const TFrame3<RealType> & Frame) const
```

AST · строки 260–263

```
262 Возвращает TFrame3<RealType>(ToFramePoint(Frame.Origin), ToFrame(Frame.Rotation))
```

<a id="sym-1435942"></a>

## UE::Geometry::TFrame3::FromFrame

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 265 · function

```
TFrame3<RealType> UE::Geometry::TFrame3::FromFrame(const TFrame3<RealType> & Frame) const
```

AST · строки 265–268

```
267 Возвращает TFrame3<RealType>(FromFramePoint(Frame.Origin), FromFrame(Frame.Rotation))
```

<a id="sym-1435943"></a>

## UE::Geometry::TFrame3::ToPlaneUV

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 279 · function

```
TVector2<RealType> UE::Geometry::TFrame3::ToPlaneUV(const TVector<RealType> & Pos,int PlaneNormalAxis=2) const
```

AST · строки 279–294

```
281 Объявляет — int Axis0 = 0, Axis1 = 1;
282 Если (PlaneNormalAxis == 0)
284   Записывает в Axis0 значение 2
286 Иначе
286   Если (PlaneNormalAxis == 1)
288     Записывает в Axis1 значение 2
290 Объявляет — TVector<RealType> LocalPos = Pos - Origin;
291 Объявляет — RealType U = LocalPos.Dot(GetAxis(Axis0));
292 Объявляет — RealType V = LocalPos.Dot(GetAxis(Axis1));
293 Возвращает TVector2<RealType>(U, V)
```

<a id="sym-1435944"></a>

## UE::Geometry::TFrame3::FromPlaneUV

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 304 · function

```
TVector<RealType> UE::Geometry::TFrame3::FromPlaneUV(const TVector2<RealType> & PosUV,int PlaneNormalAxis=2) const
```

AST · строки 304–316

```
306 Объявляет — TVector<RealType> PlanePos(PosUV[0], PosUV[1], 0);
307 Если (PlaneNormalAxis == 0)
309   Записывает в PlanePos[0] значение 0
309   Записывает в PlanePos[2] значение PosUV[0]
311 Иначе
311   Если (PlaneNormalAxis == 1)
313     Записывает в PlanePos[1] значение 0
313     Записывает в PlanePos[2] значение PosUV[1]
315 Возвращает Rotation*PlanePos + Origin
```

<a id="sym-1435945"></a>

## UE::Geometry::TFrame3::ToPlane

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 326 · function

```
TVector<RealType> UE::Geometry::TFrame3::ToPlane(const TVector<RealType> & Pos,int PlaneNormalAxis=2) const
```

AST · строки 326–332

```
328 Объявляет — TVector<RealType> Normal = GetAxis(PlaneNormalAxis);
329 Объявляет — TVector<RealType> LocalVec = Pos - Origin;
330 Объявляет — RealType SignedDist = LocalVec.Dot(Normal);
331 Возвращает Pos - SignedDist * Normal
```

<a id="sym-1435946"></a>

## UE::Geometry::TFrame3::Rotate

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 340 · function

```
void UE::Geometry::TFrame3::Rotate(const TQuaternion<RealType> & Quat)
```

AST · строки 340–351

```
342 Объявляет — TQuaternion<RealType> NewRotation = Quat * Rotation;
343 Если (NewRotation.Normalize() > 0 )
345   Записывает в Rotation значение NewRotation
347 Иначе
349   Вызывает checkSlow(false)
```

<a id="sym-1435947"></a>

## UE::Geometry::TFrame3::Transform

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 357 · function

```
void UE::Geometry::TFrame3::Transform(const FTransform & XForm)
```

AST · строки 357–361

```
359 Записывает в Origin значение TVector<RealType>(XForm.TransformPosition((FVector)Origin))
360 Вызывает Rotate(TQuaternion<RealType>(XForm.GetRotation()))
```

<a id="sym-1435948"></a>

## UE::Geometry::TFrame3::Transform

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 367 · function

```
void UE::Geometry::TFrame3::Transform(const TTransformSRT3<RealType> & XForm)
```

AST · строки 367–371

```
369 Записывает в Origin значение XForm.TransformPosition(Origin)
370 Вызывает Rotate(XForm.GetRotation())
```

<a id="sym-1435949"></a>

## UE::Geometry::TFrame3::AlignAxis

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 379 · function

```
void UE::Geometry::TFrame3::AlignAxis(int AxisIndex,const TVector<RealType> & ToDirection)
```

AST · строки 379–383

```
381 Объявляет — TQuaternion<RealType> RelRotation(GetAxis(AxisIndex), ToDirection);
382 Вызывает Rotate(RelRotation)
```

<a id="sym-1435950"></a>

## UE::Geometry::TFrame3::ConstrainedAlignAxis

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 392 · function

```
void UE::Geometry::TFrame3::ConstrainedAlignAxis(int AxisIndex,const TVector<RealType> & ToDirection,const TVector<RealType> & AroundVector)
```

AST · строки 392–400

```
395 Объявляет — TVector<RealType> AxisVec = GetAxis(AxisIndex);
396 Объявляет — RealType AngleDeg = VectorUtil::PlaneAngleSignedD(AxisVec, ToDirection, AroundVector);
397 Объявляет — TQuaternion<RealType> RelRotation;
398 Вызывает RelRotation.SetAxisAngleD(AroundVector, AngleDeg)
399 Вызывает Rotate(RelRotation)
```

<a id="sym-1435951"></a>

## UE::Geometry::TFrame3::ConstrainedAlignPerpAxes

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 416 · function

```
void UE::Geometry::TFrame3::ConstrainedAlignPerpAxes(int PerpAxis1=0,int PerpAxis2=1,int NormalAxis=2,const TVector<RealType> & UpAxis=TVector<RealType>::UnitZ (),const TVector<RealType> & FallbackAxis=TVector<RealType>::UnitX (),RealType UpDotTolerance=(RealType)0.707)
```

AST · строки 416–434

```
421 Вызывает check(PerpAxis1 != PerpAxis2 && PerpAxis1 != NormalAxis && PerpAxis2 != NormalAxis)
422 Объявляет — const TVector<RealType> NormalVec = GetAxis(NormalAxis);
425 Объявляет — const TVector<RealType>& TargetAxis = (TMathUtil<RealType>::Abs(NormalVec.Dot(UpAxis)) > UpDotTolerance) ? FallbackAxis : UpAxis;
430 Объявляет — TVector2<RealType> Dots(GetAxis(PerpAxis1).Dot(TargetAxis), GetAxis(PerpAxis2).Dot(TargetAxis));
431 Объявляет — int UseAxis = (TMathUtil<RealType>::Abs(Dots.X) > TMathUtil<RealType>::Abs(Dots.Y)) ? 0 : 1;
432 Объявляет — RealType UseSign = Dots[UseAxis] < 0 ? -1 : 1;
433 Вызывает ConstrainedAlignAxis(UseAxis, UseSign*TargetAxis, NormalVec)
```

<a id="sym-1435952"></a>

## UE::Geometry::TFrame3::RayPlaneIntersection

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 445 · function

```
bool UE::Geometry::TFrame3::RayPlaneIntersection(const TVector<RealType> & RayOrigin,const TVector<RealType> & RayDirection,int PlaneNormalAxis,UE::Math::TVector<RealType> & HitPointOut) const
```

AST · строки 445–463

```
447 Объявляет — TVector<RealType> Normal = GetAxis(PlaneNormalAxis);
448 Объявляет — RealType PlaneD = -Origin.Dot(Normal);
449 Объявляет — RealType NormalDot = RayDirection.Dot(Normal);
450 Если (VectorUtil::EpsilonEqual(NormalDot, (RealType)0, TMathUtil<RealType>::ZeroTolerance))
452   Записывает в HitPointOut значение TVector<RealType>(TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max())
453   Возвращает false
455 Объявляет — RealType t = -( RayOrigin.Dot(Normal) + PlaneD) / NormalDot;
456 Если (t < 0)
458   Записывает в HitPointOut значение TVector<RealType>(TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max())
459   Возвращает false
461 Записывает в HitPointOut значение RayOrigin + t * RayDirection
462 Возвращает true
```

<a id="sym-1435953"></a>

## UE::Geometry::Lerp

Source/Runtime/GeometryCore/Public/FrameTypes.h, строка 468 · function

```
TFrame3<T> UE::Geometry::Lerp(const TFrame3<T> & A,const TFrame3<T> & B,T Alpha)
```

AST · строки 468–473

```
470 Возвращает TFrame3<T>( UE::Geometry::Lerp(A.Origin, B.Origin, Alpha), TQuaternion<T>(A.Rotation, B.Rotation, Alpha))
```

<a id="sym-1435954"></a>

## UE::Geometry::FBoxSphereGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/BoxSphereGenerator.h, строка 39 · function

```
FMeshShapeGenerator & UE::Geometry::FBoxSphereGenerator::Generate()
```

Границы Ctags · строки 39–73

```
41 Вызывает FGridBoxMeshGenerator::Generate()
43 Объявляет — FVector3d Center = Box.Center();
44 Объявляет — FVector3d AxX = Box.AxisX(), AxY = Box.AxisY(), AxZ = Box.AxisZ();
45 Цикл — for (int32 VertIdx = 0; VertIdx < Vertices.Num(); VertIdx++)
47   Объявляет — FVector3d V = Vertices[VertIdx] - Center;
48   Если (SphereProjectionMethod == ESphereProjectionMethod::CubeMapping)
49     Объявляет — double x = V.Dot(AxX) / Box.Extents.X;
50     Объявляет — double y = V.Dot(AxY) / Box.Extents.Y;
51     Объявляет — double z = V.Dot(AxZ) / Box.Extents.Z;
52     Объявляет — double x2 = x * x, y2 = y * y, z2 = z * z;
53     Объявляет — double sx = x * FMathd::Sqrt(1.0 - y2*0.5 - z2*0.5 + y2*z2/3.0);
54     Объявляет — double sy = y * FMathd::Sqrt(1.0 - x2*0.5 - z2*0.5 + x2*z2/3.0);
55     Объявляет — double sz = z * FMathd::Sqrt(1.0 - x2*0.5 - y2*0.5 + x2*y2/3.0);
56     Записывает в V значение sx*AxX + sy*AxY + sz*AxZ
58   Вызывает Normalize(V)
59   Записывает в Vertices[VertIdx] значение V
62 Цикл — for (int32 NormalIdx = 0; NormalIdx < Normals.Num(); NormalIdx++)
64   Записывает в Normals[NormalIdx] значение (FVector3f)Vertices[NormalParentVertex[NormalIdx]]
67 Цикл — for (int32 VertIdx = 0; VertIdx < Vertices.Num(); VertIdx++)
69   Записывает в Vertices[VertIdx] значение Center + Radius*Vertices[VertIdx]
72 Возвращает *this
```

<a id="sym-1435955"></a>

## UE::Geometry::FCapsuleGenerator::SphericalToCartesian

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 48 · function

```
FVector3d UE::Geometry::FCapsuleGenerator::SphericalToCartesian(double r,double theta,double phi)
```

AST · строки 48–56

```
50 Объявляет — double Sphi = sin(phi);
51 Объявляет — double Cphi = cos(phi);
52 Объявляет — double Ctheta = cos(theta);
53 Объявляет — double Stheta = sin(theta);
55 Возвращает FVector3d(r * Ctheta * Sphi, r * Stheta * Sphi, r * Cphi)
```

<a id="sym-1435956"></a>

## UE::Geometry::FCapsuleGenerator::GenerateVertices

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 58 · function

```
void UE::Geometry::FCapsuleGenerator::GenerateVertices()
```

AST · строки 58–113

```
60 Объявляет — auto SetVertex = [this](int32 VtxIdx, FVector3d Pos, FVector3f Normal ) { Vertices[VtxIdx] = Pos; Normals[VtxIdx] = Normal; NormalParentVertex[VtxIdx] = VtxIdx; };
68 Объявляет — const double Dphi = FMathd::HalfPi / double(NumHemisphereArcSteps - 1);
69 Объявляет — const double Dtheta = FMathd::TwoPi / double(NumCircleSteps);
71 Объявляет — int32 VtxIdx = 0;
72 Объявляет — double Phi, Theta;
73 Объявляет — int32 p, t;
75 Объявляет — FVector3d Offset(0, 0, SegmentLength);
78 Цикл — for (p = 1, Phi = Dphi; p < NumHemisphereArcSteps; ++p, Phi += Dphi) // NB: this skips the poles.
80   Цикл — for (t = 0, Theta = 0; t < NumCircleSteps; ++t, ++VtxIdx, Theta += Dtheta)
82     Объявляет — FVector3d Normal = SphericalToCartesian(1., Theta, Phi);
83     Вызывает SetVertex(VtxIdx, Normal * Radius + Offset, FVector3f(Normal))
88 Объявляет — double SegStepSize = 1.0 / (double)(NumSegmentSteps + 1.0);
89 Объявляет — double SegAlong = SegStepSize;
90 Цикл — for (int32 SegStep = 0; SegStep < NumSegmentSteps; ++SegStep, SegAlong += SegStepSize)
92   Цикл — for (t = 0, Theta = 0; t < NumCircleSteps; ++t, ++VtxIdx, Theta += Dtheta)
94     Объявляет — FVector3d Normal(FMath::Cos(Theta), FMath::Sin(Theta), 0.0);
95     Вызывает SetVertex(VtxIdx, Normal * Radius + Offset * (1 - SegAlong), FVector3f(Normal))
100 Цикл — for (p = 1, Phi = FMathd::HalfPi; p < NumHemisphereArcSteps; ++p, Phi += Dphi) // NB: this skips the poles.
102   Цикл — for (t = 0, Theta = 0; t < NumCircleSteps; ++t, ++VtxIdx, Theta += Dtheta)
104     Объявляет — FVector3d Normal = SphericalToCartesian(1., Theta, Phi);
105     Вызывает SetVertex(VtxIdx, Normal * Radius, FVector3f(Normal))
109 Вызывает SetVertex(VtxIdx++, FVector3d::UnitZ() * Radius + Offset, FVector3f::UnitZ())
111 Вызывает SetVertex(VtxIdx++, -FVector3d::UnitZ() * Radius, -FVector3f::UnitZ())
```

<a id="sym-1435957"></a>

## UE::Geometry::FCapsuleGenerator::GenerateVertices::__anon925ebb5d0102

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 62 · function

```
UE::Geometry::FCapsuleGenerator::GenerateVertices::__anon925ebb5d0102(int32 VtxIdx, FVector3d Pos, FVector3f Normal )
```

Лямбда AST · строки 62–66

```
60 Захват лямбды — [this]
63 Записывает в Vertices[VtxIdx] значение Pos
64 Записывает в Normals[VtxIdx] значение Normal
65 Записывает в NormalParentVertex[VtxIdx] значение VtxIdx
```

<a id="sym-1435958"></a>

## UE::Geometry::FCapsuleGenerator::GenerateUVVertices

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 115 · function

```
void UE::Geometry::FCapsuleGenerator::GenerateUVVertices()
```

AST · строки 115–168

```
118 Объявляет — int32 NumPhi = (2 * NumHemisphereArcSteps + NumSegmentSteps);
119 Объявляет — const float DUVtheta = -1.0f / float(NumCircleSteps);
120 Объявляет — int32 UVIdx = 0;
123 Объявляет — auto AddUVSpan = [this, &UVIdx, DUVtheta](int32 StepStart, int32 NumSteps, float PhiStart, float PhiStepSize) { float UVPhi = PhiStart; int32 PIdx = StepStart; for (; PIdx < StepStart + NumSteps; ++PIdx, UVPhi += PhiStepSize) { float UVTheta = 1; for (int32 t = 0; t < NumCircleSteps; ++t, ++UVIdx, UVTheta += DUVtheta) { UVs[UVIdx] = FVector2f(UVTheta, UVPhi); UVParentVertex[UVIdx] = PIdx * NumCircleSteps + t; } UVs[UVIdx] = FVector2f(UVTheta, UVPhi); UVParentVertex[UVIdx] = PIdx * NumCircleSteps; // Wrap around ++UVIdx; } return PIdx; };
142 Объявляет — const float PhiSpan = static_cast<float>(2 * Radius + SegmentLength);
143 Объявляет — const float HemisphereStepSize = static_cast<float>(Radius) / (PhiSpan * static_cast<float>(NumHemisphereArcSteps - 1));
145 Объявляет — int32 PIdx = AddUVSpan(1, NumHemisphereArcSteps - 1, HemisphereStepSize, HemisphereStepSize);
148 Объявляет — const float SegmentStepSize = static_cast<float>(SegmentLength) / (PhiSpan * static_cast<float>(NumSegmentSteps + 1));
149 Записывает в PIdx значение AddUVSpan(PIdx, NumSegmentSteps, static_cast<float>(Radius) / PhiSpan + SegmentStepSize, SegmentStepSize)
152 Вызывает AddUVSpan(PIdx, NumHemisphereArcSteps - 1, static_cast<float>(Radius + SegmentLength) / PhiSpan, HemisphereStepSize)
154 Объявляет — int32 NorthPoleVtxIdx = (NumPhi - 2 + NumSegmentSteps) * NumCircleSteps;
155 Объявляет — float UVTheta;
156 Объявляет — int32 t;
157 Цикл — for (t = 0, UVTheta = 1 + DUVtheta; t < NumCircleSteps; ++t, ++UVIdx, UVTheta += DUVtheta)
159   Записывает в UVs[UVIdx] значение FVector2f(UVTheta, 0.0)
160   Записывает в UVParentVertex[UVIdx] значение NorthPoleVtxIdx
162 Объявляет — int32 SouthPoleVtxIdx = NorthPoleVtxIdx + 1;
163 Цикл — for (t = 0, UVTheta = 1 + DUVtheta; t < NumCircleSteps; ++t, ++UVIdx, UVTheta += DUVtheta)
165   Записывает в UVs[UVIdx] значение FVector2f(UVTheta, 1.0)
166   Записывает в UVParentVertex[UVIdx] значение SouthPoleVtxIdx
```

<a id="sym-1435959"></a>

## UE::Geometry::FCapsuleGenerator::GenerateUVVertices::__anon925ebb5d0202

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 124 · function

```
UE::Geometry::FCapsuleGenerator::GenerateUVVertices::__anon925ebb5d0202(int32 StepStart, int32 NumSteps, float PhiStart, float PhiStepSize)
```

Лямбда AST · строки 124–140

```
123 Захват лямбды — [this, &UVIdx, DUVtheta]
125 Объявляет — float UVPhi = PhiStart;
126 Объявляет — int32 PIdx = StepStart;
127 Цикл — for (; PIdx < StepStart + NumSteps; ++PIdx, UVPhi += PhiStepSize)
129   Объявляет — float UVTheta = 1;
130   Цикл — for (int32 t = 0; t < NumCircleSteps; ++t, ++UVIdx, UVTheta += DUVtheta)
132     Записывает в UVs[UVIdx] значение FVector2f(UVTheta, UVPhi)
133     Записывает в UVParentVertex[UVIdx] значение PIdx * NumCircleSteps + t
135   Записывает в UVs[UVIdx] значение FVector2f(UVTheta, UVPhi)
136   Записывает в UVParentVertex[UVIdx] значение PIdx * NumCircleSteps
137   Операция — ++UVIdx
139 Возвращает PIdx
```

<a id="sym-1435960"></a>

## UE::Geometry::FCapsuleGenerator::OutputTriangle

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 171 · function

```
void UE::Geometry::FCapsuleGenerator::OutputTriangle(int TriIdx,int PolyIdx,CornerIndices Corners,CornerIndices UVCorners)
```

AST · строки 171–177

```
173 Вызывает SetTriangle(TriIdx, Corners.X, Corners.Y, Corners.Z)
174 Вызывает SetTrianglePolygon(TriIdx, PolyIdx)
175 Вызывает SetTriangleUVs(TriIdx, UVCorners.X, UVCorners.Y, UVCorners.Z)
176 Вызывает SetTriangleNormals(TriIdx, Corners.X, Corners.Y, Corners.Z)
```

<a id="sym-1435961"></a>

## UE::Geometry::FCapsuleGenerator::OutputEquatorialTriangles

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 179 · function

```
void UE::Geometry::FCapsuleGenerator::OutputEquatorialTriangles()
```

AST · строки 179–218

```
181 Объявляет — int32 NumPhi = (2 * NumHemisphereArcSteps + NumSegmentSteps);
182 Объявляет — int32 TriIdx = 0, PolyIdx = 0;
185 Объявляет — int32 Corners[4] = { 0, 1, NumCircleSteps + 1, NumCircleSteps};
186 Объявляет — int32 UVCorners[4] = { 0, 1, NumCircleSteps + 2, NumCircleSteps + 1};
187 Цикл — for (int32 p = 1; p < NumPhi - 2; ++p)
189   Цикл — for (int32 t = 0; t < NumCircleSteps - 1; ++t)
192     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[0], Corners[1], Corners[2]}, {UVCorners[0], UVCorners[1], UVCorners[2]})
195     Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[2], Corners[3], Corners[0]}, {UVCorners[2], UVCorners[3], UVCorners[0]})
198     Перебор — for (int32& i : Corners)
198       Операция — ++i
199     Перебор — for (int32& i : UVCorners)
199       Операция — ++i
200     Если (bPolygroupPerQuad)
202       Операция — PolyIdx++
205   Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[0], Corners[1] - NumCircleSteps, Corners[2] - NumCircleSteps}, {UVCorners[0] , UVCorners[1], UVCorners[2] })
208   Вызывает OutputTriangle(TriIdx++, PolyIdx, {Corners[2] - NumCircleSteps, Corners[3], Corners[0]}, {UVCorners[2], UVCorners[3], UVCorners[0]})
211   Перебор — for (int32& i : Corners)
211     Операция — ++i
212   Перебор — for (int32& i : UVCorners)
212     Обновляет i операцией += с 2
213   Если (bPolygroupPerQuad)
215     Операция — PolyIdx++
```

<a id="sym-1435962"></a>

## UE::Geometry::FCapsuleGenerator::OutputPolarTriangles

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 220 · function

```
void UE::Geometry::FCapsuleGenerator::OutputPolarTriangles()
```

AST · строки 220–259

```
222 Объявляет — int32 NumPhi = (2 * NumHemisphereArcSteps + NumSegmentSteps);
223 Объявляет — const int32 NumEquatorialVtx = (NumPhi - 2) * NumCircleSteps;
224 Объявляет — const int32 NumEquatorialUVVtx = (NumPhi - 2) * (NumCircleSteps + 1);
225 Объявляет — const int32 NorthPoleVtxIdx = NumEquatorialVtx;
226 Объявляет — const int32 SouthPoleVtxIdx = NumEquatorialVtx + 1;
227 Объявляет — int32 PolyIdx = (NumCircleSteps * (NumPhi - 3));
228 Объявляет — int32 TriIdx = PolyIdx * 2;
229 Если (bPolygroupPerQuad == false)
231   Записывает в PolyIdx значение 0
235 Цикл — for (int32 t = 0; t < NumCircleSteps; ++t)
237   Вызывает OutputTriangle(TriIdx++, PolyIdx, {t, NorthPoleVtxIdx, (t + 1) % NumCircleSteps}, {t, NumEquatorialUVVtx + t, t + 1})
240   Если (bPolygroupPerQuad)
242     Операция — PolyIdx++
247 Объявляет — const int32 Offset = NumEquatorialVtx - NumCircleSteps;
248 Объявляет — const int32 OffsetUV = NumEquatorialUVVtx - (NumCircleSteps + 1);
249 Цикл — for (int32 t = 0; t < NumCircleSteps; ++t)
251   Вызывает OutputTriangle(TriIdx++, PolyIdx, {t + Offset, ((t + 1) % NumCircleSteps) + Offset, SouthPoleVtxIdx}, {t + OffsetUV, t + 1 + OffsetUV , NumEquatorialUVVtx + NumCircleSteps + t})
254   Если (bPolygroupPerQuad)
256     Операция — PolyIdx++
```

<a id="sym-1435963"></a>

## UE::Geometry::FCapsuleGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/CapsuleGenerator.h, строка 262 · function

```
FMeshShapeGenerator & UE::Geometry::FCapsuleGenerator::Generate()
```

Границы Ctags · строки 262–278

```
265 Записывает в NumHemisphereArcSteps значение FMath::Max(NumHemisphereArcSteps, 2)
266 Объявляет — int32 NumPhi = (2 * NumHemisphereArcSteps);
267 Записывает в NumCircleSteps значение FMath::Max(NumCircleSteps, 3)
268 Объявляет — const int32 NumVertices = (NumPhi - 2 + NumSegmentSteps) * NumCircleSteps + 2;
269 Объявляет — const int32 NumUVs = (NumPhi - 2 + NumSegmentSteps) * (NumCircleSteps + 1) + (2 * NumCircleSteps);
270 Объявляет — const int32 NumTris = (NumPhi - 2 + NumSegmentSteps) * NumCircleSteps * 2;
271 Вызывает SetBufferSizes(NumVertices, NumTris, NumUVs, NumVertices)
273 Вызывает GenerateVertices()
274 Вызывает GenerateUVVertices()
275 Вызывает OutputEquatorialTriangles()
276 Вызывает OutputPolarTriangles()
277 Возвращает *this
```

<a id="sym-1435964"></a>

## UE::Geometry::FDiscMeshGenerator::FDiscMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/DiscMeshGenerator.h, строка 46 · prototype

```
UE::Geometry::FDiscMeshGenerator::FDiscMeshGenerator()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433497)

<a id="sym-1435965"></a>

## UE::Geometry::FDiscMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/DiscMeshGenerator.h, строка 49 · prototype

```
FMeshShapeGenerator & UE::Geometry::FDiscMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433499)

Комментарий исходника

```
Generate the disc
```

<a id="sym-1435966"></a>

## UE::Geometry::FDiscMeshGenerator::MakeVertex

Source/Runtime/GeometryCore/Public/Generators/DiscMeshGenerator.h, строка 53 · function

```
FVector3d UE::Geometry::FDiscMeshGenerator::MakeVertex(double x,double y)
```

AST · строки 53–59

```
55 Объявляет — FVector3d v(0, 0, 0);
56 Записывает в v[IndicesMap.A] значение x
57 Записывает в v[IndicesMap.B] значение y
58 Возвращает v
```

<a id="sym-1435967"></a>

## UE::Geometry::FPuncturedDiscMeshGenerator::FPuncturedDiscMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/DiscMeshGenerator.h, строка 72 · prototype

```
UE::Geometry::FPuncturedDiscMeshGenerator::FPuncturedDiscMeshGenerator()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433498)

<a id="sym-1435968"></a>

## UE::Geometry::FPuncturedDiscMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/DiscMeshGenerator.h, строка 75 · prototype

```
FMeshShapeGenerator & UE::Geometry::FPuncturedDiscMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433500)

Комментарий исходника

```
Generate the disc
```

<a id="sym-1435969"></a>

## UE::Geometry::FFlatTriangulationMeshGenerator::FFlatTriangulationMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/FlatTriangulationMeshGenerator.h, строка 39 · prototype

```
UE::Geometry::FFlatTriangulationMeshGenerator::FFlatTriangulationMeshGenerator()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433501)

<a id="sym-1435970"></a>

## UE::Geometry::FFlatTriangulationMeshGenerator::~FFlatTriangulationMeshGenerator

Source/Runtime/GeometryCore/Public/Generators/FlatTriangulationMeshGenerator.h, строка 40 · prototype

```
UE::Geometry::FFlatTriangulationMeshGenerator::~FFlatTriangulationMeshGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1435971"></a>

## UE::Geometry::FFlatTriangulationMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/FlatTriangulationMeshGenerator.h, строка 43 · prototype

```
FMeshShapeGenerator & UE::Geometry::FFlatTriangulationMeshGenerator::Generate()
```

[Разбор связанной реализации](symbols-1434.md#sym-1433503)

Комментарий исходника

```
Generate the triangulation
```

<a id="sym-1435972"></a>

## UE::Geometry::FFlatTriangulationMeshGenerator::MakeVertex

Source/Runtime/GeometryCore/Public/Generators/FlatTriangulationMeshGenerator.h, строка 47 · function

```
FVector3d UE::Geometry::FFlatTriangulationMeshGenerator::MakeVertex(double x,double y)
```

AST · строки 47–53

```
49 Объявляет — FVector3d v(0, 0, 0);
50 Записывает в v[IndicesMap.A] значение x
51 Записывает в v[IndicesMap.B] значение y
52 Возвращает v
```

<a id="sym-1435973"></a>

## UE::Geometry::FGridBoxMeshGenerator::Generate

Source/Runtime/GeometryCore/Public/Generators/GridBoxMeshGenerator.h, строка 35 · function

```
FMeshShapeGenerator & UE::Geometry::FGridBoxMeshGenerator::Generate()
```

Границы Ctags · строки 35–275

```
37 Объявляет — FIndex3i N = EdgeVertices;
38 Записывает в N.A значение FMath::Max(2, N.A)
39 Записывает в N.B значение FMath::Max(2, N.B)
40 Записывает в N.C значение FMath::Max(2, N.C)
42 Объявляет — FVector3d Nscale(1.0 / (N.A-1), 1.0 / (N.B-1), 1.0 / (N.C-1));
44 Объявляет — FIndex3i NInternal = N;
45 Обновляет NInternal.A операцией -= с 2
45 Обновляет NInternal.B операцией -= с 2
45 Обновляет NInternal.C операцией -= с 2
47 Объявляет — FIndex3i NTri = N;
48 Операция — NTri.A--
48 Операция — NTri.B--
48 Операция — NTri.C--
49 Объявляет — int NumUVsAndNormals = 2 * (N.A * N.B + N.B * N.C + N.C * N.A);
50 Объявляет — int NumVertices = 8 + (NInternal.A + NInternal.B + NInternal.C) * 4 + (NInternal.A*NInternal.B + NInternal.B*NInternal.C + NInternal.C*NInternal.A) * 2;
51 Объявляет — int NumTriangles = 4 * (NTri.A * NTri.B + NTri.B * NTri.C + NTri.C * NTri.A);
52 Вызывает SetBufferSizes(NumVertices, NumTriangles, NumUVsAndNormals, NumUVsAndNormals)
54 Объявляет — int FaceDimOrder[3]{ 1, 2, 0 };
55 Объявляет — int D[2][3]{ { 1,2,0 }, { 2,0,1 } };
58 Объявляет — FIndex3i VerticesPerFace(N.B * N.C, N.A * N.C, N.A * N.B);
59 Объявляет — TArray<TArray<int>> FaceVertIndices;
60 Вызывает FaceVertIndices.SetNum(6)
61 Цикл — for (int Dim = 0; Dim < 3; Dim++)
63   Объявляет — int FaceIdxForDim = FaceDimOrder[Dim] * 2;
64   Объявляет — int VertexNum = VerticesPerFace[Dim];
65   Вызывает FaceVertIndices[FaceIdxForDim].SetNum(VertexNum)
66   Вызывает FaceVertIndices[FaceIdxForDim+1].SetNum(VertexNum)
69 Объявляет — auto ToFaceV = [&N, &D](int Dim, int D0, int D1) { return D0 + N[D[0][Dim]] * D1; };
75 Цикл — for (int i = 0; i < 8; ++i)
77   Записывает в Vertices[i] значение Box.GetCorner(i)
78   Объявляет — FIndex3i CornerSides = FOrientedBox3d::GetCornerSide(i);
79   Цикл — for (int Dim = 0; Dim < 3; Dim++)
81     Объявляет — int FaceIdx = FaceDimOrder[Dim]*2 + CornerSides[Dim];
82     Объявляет — int D0Ind = CornerSides[D[0][Dim]] * (N[D[0][Dim]] - 1);
83     Объявляет — int D1Ind = CornerSides[D[1][Dim]] * (N[D[1][Dim]] - 1);
84     Объявляет — int CornerVInd = ToFaceV(Dim, D0Ind, D1Ind);
85     Записывает в FaceVertIndices[FaceIdx][CornerVInd] значение i
90 Объявляет — int CurrentVertIndex = 8;
91 Цикл — for (int Dim = 0; Dim < 3; Dim++)
93   Объявляет — int EdgeLen = N[Dim];
94   Если (EdgeLen <= 2)
96     Переходит к следующей итерации — continue;
98   Объявляет — int MajorFaceInd = FaceDimOrder[Dim] * 2;
99   Объявляет — int FaceInds[2]{ -1,-1 };
100   Объявляет — int DSides[2]{ 0,0 };
101   Цикл — for (DSides[0] = 0; DSides[0] < 2; DSides[0]++)
103     Записывает в FaceInds[0] значение FaceDimOrder[D[0][Dim]] * 2 + DSides[0]
104     Цикл — for (DSides[1] = 0; DSides[1] < 2; DSides[1]++)
106       Записывает в FaceInds[1] значение FaceDimOrder[D[1][Dim]] * 2 + DSides[1]
107       Объявляет — int MajorCornerInd = ToFaceV(Dim, DSides[0] * (N[D[0][Dim]] - 1), DSides[1] * (N[D[1][Dim]] - 1));
108       Объявляет — FVector3d Corners[2] { Vertices[FaceVertIndices[MajorFaceInd ][MajorCornerInd]], Vertices[FaceVertIndices[MajorFaceInd+1][MajorCornerInd]] };
114       Цикл — for (int EdgeVert = 1; EdgeVert + 1 < EdgeLen; EdgeVert++)
116         Записывает в Vertices[CurrentVertIndex] значение Lerp(Corners[0], Corners[1], EdgeVert * Nscale[Dim])
117         Цикл — for (int WhichFace = 0; WhichFace < 2; WhichFace++) // each edge is shared by two faces (w/ major axes of subdim 0 and subdim 1 respectively)
119           Объявляет — int FaceInd = FaceInds[WhichFace];
121           Объявляет — int FaceDim = D[WhichFace][Dim];
122           Объявляет — int SubDims[2];
123           Записывает в SubDims[1 - WhichFace] значение EdgeVert
124           Записывает в SubDims[WhichFace] значение NTri[D[WhichFace][FaceDim]] * DSides[1-WhichFace]
125           Объявляет — int FaceV = ToFaceV(FaceDim, SubDims[0], SubDims[1]);
126           Записывает в FaceVertIndices[FaceInds[WhichFace]][FaceV] значение CurrentVertIndex
128         Операция — CurrentVertIndex++
135 Цикл — for (int Dim = 0; Dim < 3; Dim++)
137   Объявляет — int FaceIdxBase = FaceDimOrder[Dim]*2;
138   Объявляет — int FaceInternalVNum = NInternal[D[0][Dim]] * NInternal[D[1][Dim]];
139   Если (FaceInternalVNum <= 0)
141     Переходит к следующей итерации — continue;
144   Цикл — for (int Side = 0; Side < 2; Side++)
146     Объявляет — int MajorFaceInd = FaceIdxBase + Side;
147     Цикл — for (int D0 = 1; D0 + 1 < N[D[0][Dim]]; D0++)
149       Объявляет — int BotInd = ToFaceV(Dim, D0, 0);
150       Объявляет — int TopInd = ToFaceV(Dim, D0, N[D[1][Dim]] - 1);
152       Объявляет — FVector3d Edges[2] { Vertices[FaceVertIndices[MajorFaceInd][BotInd]], Vertices[FaceVertIndices[MajorFaceInd][TopInd]] };
157       Цикл — for (int D1 = 1; D1 + 1 < N[D[1][Dim]]; D1++)
159         Записывает в Vertices[CurrentVertIndex] значение Lerp(Edges[0], Edges[1], D1 * Nscale[D[1][Dim]])
160         Записывает в FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0, D1)] значение CurrentVertIndex
161         Операция — CurrentVertIndex++
167 Объявляет — double MaxDimension = MaxAbsElement(2.0*Box.Extents);
168 Объявляет — float UVScale = (bScaleUVByAspectRatio) ? (1.0f / (float)MaxDimension) : 1.0f;
171 Объявляет — int CurrentTriIdx = 0;
172 Объявляет — int CurrentUVIdx = 0;
173 Объявляет — int CurrentQuadIdx = 0;
174 Цикл — for (int Dim = 0; Dim < 3; Dim++)
176   Объявляет — int FaceIdxBase = FaceDimOrder[Dim]*2;
179   Объявляет — int Minor1Flip[3] = { -1, 1, 1 };
180   Объявляет — int Minor2Flip[3] = { -1, -1, 1 };
183   Объявляет — double FaceWidth = FMathd::Abs(Box.Extents[D[0][Dim]]) * 2.0;
184   Объявляет — double FaceHeight = FMathd::Abs(Box.Extents[D[1][Dim]]) * 2.0;
185   Объявляет — double WidthUVScale = FaceWidth * UVScale;
186   Объявляет — double HeightUVScale = FaceHeight * UVScale;
189   Цикл — for (int Side = 0; Side < 2; Side++)
191     Объявляет — int SideOpp = 1 - Side;
192     Объявляет — int SideSign = Side * 2 - 1;
194     Объявляет — FVector3f Normal(0, 0, 0);
195     Записывает в Normal[Dim] значение float(2 * Side - 1)
196     Записывает в Normal значение (FVector3f)Box.Frame.FromFrameVector((FVector3d)Normal)
198     Объявляет — int MajorFaceInd = FaceIdxBase + Side;
200     Объявляет — int FaceUVStartInd = CurrentUVIdx;
202     Объявляет — FVector2f UV;
203     Объявляет — int UVXDim = Dim == 1 ? 1 : 0;
204     Объявляет — int UVYDim = 1 - UVXDim;
205     Цикл — for (int D0 = 0; D0 < N[D[0][Dim]]; D0++)
207       Цикл — for (int D1 = 0; D1 < N[D[1][Dim]]; D1++)
210         Записывает в UV[UVXDim] значение float (D0 * Nscale[D[0][Dim]] - .5)
211         Записывает в UV[UVYDim] значение float (D1 * Nscale[D[1][Dim]] - .5)
213         Обновляет UV.X операцией *= с float(SideSign * Minor1Flip[Dim])
214         Обновляет UV.Y операцией *= с float(Minor2Flip[Dim])
216         Записывает в UV[UVXDim] значение float ( (UV[UVXDim] + .5f) * WidthUVScale)
217         Записывает в UV[UVYDim] значение float ( (UV[UVYDim] + .5f) * HeightUVScale)
218         Записывает в UVs[CurrentUVIdx] значение UV
219         Записывает в Normals[CurrentUVIdx] значение Normal
220         Записывает в UVParentVertex[CurrentUVIdx] значение FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0, D1)]
221         Записывает в NormalParentVertex[CurrentUVIdx] значение FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0, D1)]
222         Операция — CurrentUVIdx++
227     Цикл — for (int D0 = 0; D0 + 1 < N[D[0][Dim]]; D0++)
229       Цикл — for (int D1 = 0; D1 + 1 < N[D[1][Dim]]; D1++)
231         Вызывает SetTriangle(CurrentTriIdx, FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0, D1)], FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0+SideOpp, D1+Side)], FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0+1, D1+1)] )
237         Вызывает SetTriangleUVs(CurrentTriIdx, FaceUVStartInd + D1 + (D0) * N[D[1][Dim]], FaceUVStartInd + D1+Side + (D0+SideOpp) * N[D[1][Dim]], FaceUVStartInd + D1+1 + (D0+1) * N[D[1][Dim]] )
242         Вызывает SetTriangleNormals(CurrentTriIdx, FaceUVStartInd + D1 + (D0) * N[D[1][Dim]], FaceUVStartInd + D1+Side + (D0+SideOpp) * N[D[1][Dim]], FaceUVStartInd + D1+1 + (D0+1) * N[D[1][Dim]] )
247         Вызывает SetTrianglePolygon(CurrentTriIdx, (bPolygroupPerQuad) ? CurrentQuadIdx : MajorFaceInd)
248         Операция — CurrentTriIdx++
250         Вызывает SetTriangle(CurrentTriIdx, FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0, D1)], FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0+1, D1+1)], FaceVertIndices[MajorFaceInd][ToFaceV(Dim, D0+Side, D1+SideOpp)] )
255         Вызывает SetTriangleUVs(CurrentTriIdx, FaceUVStartInd + D1 + (D0) * N[D[1][Dim]], FaceUVStartInd + D1+1 + (D0+1) * N[D[1][Dim]], FaceUVStartInd + D1+SideOpp + (D0+Side) * N[D[1][Dim]] )
260         Вызывает SetTriangleNormals(CurrentTriIdx, FaceUVStartInd + D1 + (D0) * N[D[1][Dim]], FaceUVStartInd + D1+1 + (D0+1) * N[D[1][Dim]], FaceUVStartInd + D1+SideOpp + (D0+Side) * N[D[1][Dim]] )
265         Вызывает SetTrianglePolygon(CurrentTriIdx, (bPolygroupPerQuad) ? CurrentQuadIdx : MajorFaceInd)
266         Операция — CurrentTriIdx++
267         Операция — CurrentQuadIdx++
274 Возвращает *this
```

<a id="sym-1435974"></a>

## UE::Geometry::FGridBoxMeshGenerator::Generate::__anon5c29130c0102

Source/Runtime/GeometryCore/Public/Generators/GridBoxMeshGenerator.h, строка 70 · function

```
UE::Geometry::FGridBoxMeshGenerator::Generate::__anon5c29130c0102(int Dim, int D0, int D1)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&N, &D]
71 Возвращает D0 + N[D[0][Dim]] * D1
```

<a id="sym-1435975"></a>

## UE::Geometry::GenerateBoxSegments

Source/Runtime/GeometryCore/Public/Generators/LineSegmentGenerators.h, строка 26 · prototype

```
void UE::Geometry::GenerateBoxSegments(const TVector<RealType> & HalfDimensions,const TVector<RealType> & Center,const TVector<RealType> & AxisX,const TVector<RealType> & AxisY,const TVector<RealType> & AxisZ,const TTransformSRT3<RealType> & Transform,TFunctionRef<void (const TVector<RealType> & A,const TVector<RealType> & B)> EmitLineFunc)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435978)

Комментарий исходника

```
call EmitLineFunc for the 12 line segments defined by the given box parameters
@param HalfDimensions X/Y/Z dimensions of box
@param Center center of box
@param AxisX X axis of box
@param AxisY Y axis of box
@param AxisZ Z axis of box
@param Transform transform applied to points of box
```

<a id="sym-1435976"></a>

## UE::Geometry::GenerateCircleSegments

Source/Runtime/GeometryCore/Public/Generators/LineSegmentGenerators.h, строка 45 · prototype

```
void UE::Geometry::GenerateCircleSegments(int32 NumSteps,RealType Radius,const TVector<RealType> & Center,const TVector<RealType> & AxisX,const TVector<RealType> & AxisY,const TTransformSRT3<RealType> & Transform,TFunctionRef<void (const TVector<RealType> & A,const TVector<RealType> & B)> EmitLineFunc)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435979)

Комментарий исходника

```
call EmitLineFunc for the line segments that make up the Circle defined by the given parameters and sampled with NumSteps vertices
@param NumSteps number of vertices used to approximate circle
@param Radius radius of circle
@param Center center of circle
@param AxisX first axis of circle
@param AxisY second axis of circle
@param Transform transform applied to each point
```

<a id="sym-1435977"></a>

## UE::Geometry::GenerateArcSegments

Source/Runtime/GeometryCore/Public/Generators/LineSegmentGenerators.h, строка 65 · prototype

```
void UE::Geometry::GenerateArcSegments(int32 NumSteps,RealType Radius,RealType StartAngle,RealType EndAngle,const TVector<RealType> & Center,const TVector<RealType> & AxisX,const TVector<RealType> & AxisY,const TTransformSRT3<RealType> & Transform,TFunctionRef<void (const TVector<RealType> & A,const TVector<RealType> & B)> EmitLineFunc)
```

[Разбор связанной реализации](symbols-1436.md#sym-1435980)

Комментарий исходника

```
call EmitLineFunc for the line segments that make up the Circular Arc defined by the given parameters and sampled with NumSteps vertices
@param NumSteps number of vertices used to approximate arc
@param Radius radius of arc
@param StartAngle arc starts at this angle
@param EndAngle arc ends at this angle
@param AxisX first axis of arc
@param AxisY second axis of arc
@param Transform transform applied to each point
```

<a id="sym-1435978"></a>

## UE::Geometry::GenerateBoxSegments

Source/Runtime/GeometryCore/Public/Generators/LineSegmentGenerators.h, строка 83 · function

```
void UE::Geometry::GenerateBoxSegments(const TVector<RealType> & HalfDimensions,const TVector<RealType> & Center,const TVector<RealType> & AxisX,const TVector<RealType> & AxisY,const TVector<RealType> & AxisZ,const TTransformSRT3<RealType> & Transform,TFunctionRef<void (const TVector<RealType> & A,const TVector<RealType> & B)> EmitLineFunc)
```

Границы Ctags · строки 83–118

```
93 Объявляет — TVector<RealType> B[2], P, Q;
94 Записывает в B[0] значение Center + HalfDimensions
95 Записывает в B[1] значение Center - HalfDimensions
98 Цикл — for (int32 i = 0; i < 2; i++)
100   Цикл — for (int32 j = 0; j < 2; j++)
102     Записывает в P.X значение B[i].X
102     Записывает в Q.X значение B[i].X
103     Записывает в P.Y значение B[j].Y
103     Записывает в Q.Y значение B[j].Y
104     Записывает в P.Z значение B[0].Z
104     Записывает в Q.Z значение B[1].Z
105     Вызывает EmitLineFunc(Transform.TransformPosition(P), Transform.TransformPosition(Q))
107     Записывает в P.Y значение B[i].Y
107     Записывает в Q.Y значение B[i].Y
108     Записывает в P.Z значение B[j].Z
108     Записывает в Q.Z значение B[j].Z
109     Записывает в P.X значение B[0].X
109     Записывает в Q.X значение B[1].X
110     Вызывает EmitLineFunc(Transform.TransformPosition(P), Transform.TransformPosition(Q))
112     Записывает в P.Z значение B[i].Z
112     Записывает в Q.Z значение B[i].Z
113     Записывает в P.X значение B[j].X
113     Записывает в Q.X значение B[j].X
114     Записывает в P.Y значение B[0].Y
114     Записывает в Q.Y значение B[1].Y
115     Вызывает EmitLineFunc(Transform.TransformPosition(P), Transform.TransformPosition(Q))
```

<a id="sym-1435979"></a>

## UE::Geometry::GenerateCircleSegments

Source/Runtime/GeometryCore/Public/Generators/LineSegmentGenerators.h, строка 123 · function

```
void UE::Geometry::GenerateCircleSegments(int32 NumSteps,RealType Radius,const TVector<RealType> & Center,const TVector<RealType> & AxisX,const TVector<RealType> & AxisY,const TTransformSRT3<RealType> & Transform,TFunctionRef<void (const TVector<RealType> & A,const TVector<RealType> & B)> EmitLineFunc)
```

Границы Ctags · строки 123–145

```
131 Объявляет — TVector<RealType> PrevPos = TVector<RealType>::Zero();
132 Цикл — for (int32 i = 0; i <= NumSteps; ++i)
134   Объявляет — RealType t = (RealType)i / (RealType)NumSteps;
135   Объявляет — RealType Angle = (RealType)2.0 * TMathUtil<RealType>::Pi * t;
136   Объявляет — RealType PlaneX = Radius * TMathUtil<RealType>::Cos(Angle);
137   Объявляет — RealType PlaneY = Radius * TMathUtil<RealType>::Sin(Angle);
138   Объявляет — TVector<RealType> CurPos = Transform.TransformPosition(Center + PlaneX * AxisX + PlaneY * AxisY);
139   Если (i > 0)
141     Вызывает EmitLineFunc(PrevPos, CurPos)
143   Записывает в PrevPos значение CurPos
```

<a id="sym-1435980"></a>

## UE::Geometry::GenerateArcSegments

Source/Runtime/GeometryCore/Public/Generators/LineSegmentGenerators.h, строка 150 · function

```
void UE::Geometry::GenerateArcSegments(int32 NumSteps,RealType Radius,RealType StartAngle,RealType EndAngle,const TVector<RealType> & Center,const TVector<RealType> & AxisX,const TVector<RealType> & AxisY,const TTransformSRT3<RealType> & Transform,TFunctionRef<void (const TVector<RealType> & A,const TVector<RealType> & B)> EmitLineFunc)
```

Границы Ctags · строки 150–175

```
161 Объявляет — TVector<RealType> PrevPos = TVector<RealType>::Zero();
162 Цикл — for (int32 i = 0; i <= NumSteps; ++i)
164   Объявляет — RealType t = (RealType)i / (RealType)NumSteps;
165   Объявляет — RealType Angle = ((RealType)1 - t) * StartAngle + (t)*EndAngle;
166   Объявляет — RealType PlaneX = Radius * TMathUtil<RealType>::Cos(Angle);
167   Объявляет — RealType PlaneY = Radius * TMathUtil<RealType>::Sin(Angle);
168   Объявляет — TVector<RealType> CurPos = Transform.TransformPosition(Center + PlaneX * AxisX + PlaneY * AxisY);
169   Если (i > 0)
171     Вызывает EmitLineFunc(PrevPos, CurPos)
173   Записывает в PrevPos значение CurPos
```

<a id="sym-1435981"></a>

## UE::Geometry::FMarchingCubes::__anon8a4ad8040102

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 106 · function

```
UE::Geometry::FMarchingCubes::__anon8a4ad8040102()
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Возвращает false
```

<a id="sym-1435982"></a>

## UE::Geometry::FMarchingCubes::FMarchingCubes

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 116 · function

```
UE::Geometry::FMarchingCubes::FMarchingCubes()
```

AST · строки 116–120

```
118 Записывает в Bounds значение TAxisAlignedBox3<double>(TVector<double>::Zero(), 8)
119 Записывает в CubeSize значение 0.25
```

<a id="sym-1435983"></a>

## UE::Geometry::FMarchingCubes::~FMarchingCubes

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 122 · prototype

```
UE::Geometry::FMarchingCubes::~FMarchingCubes()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1435984"></a>

## UE::Geometry::FMarchingCubes::Validate

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 124 · function

```
bool UE::Geometry::FMarchingCubes::Validate()
```

AST · строки 124–127

```
126 Возвращает CubeSize > 0 && FMath::IsFinite(CubeSize) && !Bounds.IsEmpty() && FMath::IsFinite(Bounds.MaxDim())
```

<a id="sym-1435985"></a>

## UE::Geometry::FMarchingCubes::Generate

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 132 · function

```
FMeshShapeGenerator & UE::Geometry::FMarchingCubes::Generate()
```

Границы Ctags · строки 132–164

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_MCMesh_Generate)
136 Если (!ensure(Validate()))
138   Возвращает *this
141 Вызывает SetDimensions()
142 Записывает в GridBounds значение FAxisAlignedBox3i(FVector3i::Zero(), CellDimensions - FVector3i(1,1,1))
144 Если (bEnableValueCaching)
146   Вызывает BlockedCornerValuesGrid.Reset(CellDimensions.X + 1, CellDimensions.Y + 1, CellDimensions.Z + 1, FMathf::MaxReal)
148 Вызывает InitHashTables()
149 Вызывает ResetMesh()
151 Если (bParallelCompute)
153   Вызывает generate_parallel()
155 Иначе
157   Вызывает generate_basic()
161 Вызывает BuildMesh()
163 Возвращает *this
```

<a id="sym-1435986"></a>

## UE::Geometry::FMarchingCubes::GenerateContinuation

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 167 · function

```
FMeshShapeGenerator & UE::Geometry::FMarchingCubes::GenerateContinuation(TArrayView<const FVector3d> Seeds)
```

Границы Ctags · строки 167–220

```
169 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Geometry_MCMesh_GenerateContinuation)
171 Если (!ensure(Validate()))
173   Возвращает *this
176 Вызывает SetDimensions()
177 Записывает в GridBounds значение FAxisAlignedBox3i(FVector3i::Zero(), CellDimensions - FVector3i(1,1,1))
179 Вызывает InitHashTables()
180 Вызывает ResetMesh()
182 Если (LastGridBounds != GridBounds)
184   Если (bEnableValueCaching)
186     Вызывает BlockedCornerValuesGrid.Reset(CellDimensions.X + 1, CellDimensions.Y + 1, CellDimensions.Z + 1, FMathf::MaxReal)
188   Если (bParallelCompute)
190     Вызывает BlockedDoneCells.Reset(CellDimensions.X, CellDimensions.Y, CellDimensions.Z, 0)
193 Иначе
195   Если (bEnableValueCaching)
197     Вызывает BlockedCornerValuesGrid.Resize(CellDimensions.X + 1, CellDimensions.Y + 1, CellDimensions.Z + 1)
199   Если (bParallelCompute)
201     Вызывает BlockedDoneCells.Resize(CellDimensions.X, CellDimensions.Y, CellDimensions.Z)
205 Если (bParallelCompute)
207   Вызывает generate_continuation_parallel(Seeds)
209 Иначе
211   Вызывает generate_continuation(Seeds)
215 Вызывает BuildMesh()
217 Записывает в LastGridBounds значение GridBounds
219 Возвращает *this
```

<a id="sym-1435987"></a>

## UE::Geometry::FMarchingCubes::SetDimensions

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 238 · function

```
void UE::Geometry::FMarchingCubes::SetDimensions()
```

AST · строки 238–252

```
240 Объявляет — int NX = (int)(Bounds.Width() / CubeSize) + 1;
241 Объявляет — int NY = (int)(Bounds.Height() / CubeSize) + 1;
242 Объявляет — int NZ = (int)(Bounds.Depth() / CubeSize) + 1;
243 Объявляет — int MaxDim = FMath::Max3(NX, NY, NZ);
244 Если (!ensure(MaxDim <= SafetyMaxDimension))
246   Записывает в CubeSize значение Bounds.MaxDim() / double(SafetyMaxDimension - 1)
247   Записывает в NX значение (int)(Bounds.Width() / CubeSize) + 1
248   Записывает в NY значение (int)(Bounds.Height() / CubeSize) + 1
249   Записывает в NZ значение (int)(Bounds.Depth() / CubeSize) + 1
251 Записывает в CellDimensions значение FVector3i(NX, NY, NZ)
```

<a id="sym-1435988"></a>

## UE::Geometry::FMarchingCubes::corner_pos

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 254 · function

```
void UE::Geometry::FMarchingCubes::corner_pos(const FVector3i & IJK,TVector<double> & Pos)
```

AST · строки 254–259

```
256 Записывает в Pos.X значение Bounds.Min.X + CubeSize * IJK.X
257 Записывает в Pos.Y значение Bounds.Min.Y + CubeSize * IJK.Y
258 Записывает в Pos.Z значение Bounds.Min.Z + CubeSize * IJK.Z
```

<a id="sym-1435989"></a>

## UE::Geometry::FMarchingCubes::corner_pos

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 260 · function

```
TVector<double> UE::Geometry::FMarchingCubes::corner_pos(const FVector3i & IJK)
```

AST · строки 260–265

```
262 Возвращает TVector<double>(Bounds.Min.X + CubeSize * IJK.X, Bounds.Min.Y + CubeSize * IJK.Y, Bounds.Min.Z + CubeSize * IJK.Z)
```

<a id="sym-1435990"></a>

## UE::Geometry::FMarchingCubes::cell_index

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 266 · function

```
FVector3i UE::Geometry::FMarchingCubes::cell_index(const TVector<double> & Pos)
```

AST · строки 266–272

```
268 Возвращает FVector3i( (int)((Pos.X - Bounds.Min.X) / CubeSize), (int)((Pos.Y - Bounds.Min.Y) / CubeSize), (int)((Pos.Z - Bounds.Min.Z) / CubeSize))
```

<a id="sym-1435991"></a>

## UE::Geometry::FMarchingCubes::corner_hash

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 282 · function

```
int64 UE::Geometry::FMarchingCubes::corner_hash(const FVector3i & Idx)
```

AST · строки 282–285

```
284 Возвращает ((int64)Idx.X&0xFFFF) | (((int64)Idx.Y&0xFFFF) << 16) | (((int64)Idx.Z&0xFFFF) << 32)
```

<a id="sym-1435992"></a>

## UE::Geometry::FMarchingCubes::corner_hash

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 286 · function

```
int64 UE::Geometry::FMarchingCubes::corner_hash(int X,int Y,int Z)
```

AST · строки 286–289

```
288 Возвращает ((int64)X & 0xFFFF) | (((int64)Y & 0xFFFF) << 16) | (((int64)Z & 0xFFFF) << 32)
```

<a id="sym-1435993"></a>

## UE::Geometry::FMarchingCubes::edge_hash

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 295 · function

```
int64 UE::Geometry::FMarchingCubes::edge_hash(const FVector3i & Idx1,const FVector3i & Idx2)
```

AST · строки 295–312

```
297 Если ( Idx1.X != Idx2.X )
299   Объявляет — int xlo = FMath::Min(Idx1.X, Idx2.X);
300   Возвращает corner_hash(xlo, Idx1.Y, Idx1.Z) | EDGE_X
302 Иначе
302   Если ( Idx1.Y != Idx2.Y )
304     Объявляет — int ylo = FMath::Min(Idx1.Y, Idx2.Y);
305     Возвращает corner_hash(Idx1.X, ylo, Idx1.Z) | EDGE_Y
307   Иначе
309     Объявляет — int zlo = FMath::Min(Idx1.Z, Idx2.Z);
310     Возвращает corner_hash(Idx1.X, Idx1.Y, zlo) | EDGE_Z
```

<a id="sym-1435994"></a>

## UE::Geometry::FMarchingCubes::FindVertexID

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 324 · function

```
int UE::Geometry::FMarchingCubes::FindVertexID(int64 hash)
```

AST · строки 324–330

```
326 Объявляет — int32 SectionIndex = (int32)(hash % (NumEdgeVertexSections - 1));
327 Объявляет — FScopeLock Lock(&EdgeVertexSectionLocks[SectionIndex]);
328 Объявляет — int* Found = EdgeVertexSections[SectionIndex].Find(hash);
329 Возвращает (Found != nullptr) ? *Found : IndexConstants::InvalidID
```

<a id="sym-1435995"></a>

## UE::Geometry::FMarchingCubes::AppendOrFindVertexID

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 332 · function

```
int UE::Geometry::FMarchingCubes::AppendOrFindVertexID(int64 hash,TVector<double> Pos)
```

AST · строки 332–344

```
334 Объявляет — int32 SectionIndex = (int32)(hash % (NumEdgeVertexSections - 1));
335 Объявляет — FScopeLock Lock(&EdgeVertexSectionLocks[SectionIndex]);
336 Объявляет — int* FoundVID = EdgeVertexSections[SectionIndex].Find(hash);
337 Если (FoundVID != nullptr)
339   Возвращает *FoundVID
341 Объявляет — int NewVID = append_vertex(Pos, hash);
342 Вызывает EdgeVertexSections[SectionIndex].Add(hash, NewVID)
343 Возвращает NewVID
```

<a id="sym-1435996"></a>

## UE::Geometry::FMarchingCubes::edge_vertex_id

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 347 · function

```
int UE::Geometry::FMarchingCubes::edge_vertex_id(const FVector3i & Idx1,const FVector3i & Idx2,double F1,double F2)
```

AST · строки 347–370

```
349 Объявляет — int64 hash = edge_hash(Idx1, Idx2);
351 Объявляет — int foundvid = FindVertexID(hash);
352 Если (foundvid != IndexConstants::InvalidID)
354   Возвращает foundvid
363 Объявляет — TVector<double> pa = TVector<double>::Zero(), pb = TVector<double>::Zero();
364 Вызывает corner_pos(Idx1, pa)
365 Вызывает corner_pos(Idx2, pb)
366 Объявляет — TVector<double> Pos = TVector<double>::Zero();
367 Вызывает find_iso(pa, pb, F1, F2, Pos)
369 Возвращает AppendOrFindVertexID(hash, Pos)
```

<a id="sym-1435997"></a>

## UE::Geometry::FMarchingCubes::corner_value_grid_parallel

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 387 · function

```
double UE::Geometry::FMarchingCubes::corner_value_grid_parallel(const FVector3i & Idx)
```

AST · строки 387–409

```
397 Объявляет — float CurrentValue = BlockedCornerValuesGrid.GetValueThreadSafe(Idx.X, Idx.Y, Idx.Z);
398 Если (CurrentValue != FMathf::MaxReal)
400   Возвращает (double)CurrentValue
403 Объявляет — TVector<double> V = corner_pos(Idx);
404 Записывает в CurrentValue значение (float)Implicit(V)
406 Вызывает BlockedCornerValuesGrid.SetValueThreadSafe(Idx.X, Idx.Y, Idx.Z, CurrentValue)
408 Возвращает (double)CurrentValue
```

<a id="sym-1435998"></a>

## UE::Geometry::FMarchingCubes::corner_value_grid

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 410 · function

```
double UE::Geometry::FMarchingCubes::corner_value_grid(const FVector3i & Idx)
```

AST · строки 410–429

```
412 Если (bParallelCompute)
414   Возвращает corner_value_grid_parallel(Idx)
417 Объявляет — float CurrentValue = BlockedCornerValuesGrid.GetValue(Idx.X, Idx.Y, Idx.Z);
418 Если (CurrentValue != FMathf::MaxReal)
420   Возвращает (double)CurrentValue
423 Объявляет — TVector<double> V = corner_pos(Idx);
424 Записывает в CurrentValue значение (float)Implicit(V)
426 Вызывает BlockedCornerValuesGrid.SetValue(Idx.X, Idx.Y, Idx.Z, CurrentValue)
428 Возвращает (double)CurrentValue
```

<a id="sym-1435999"></a>

## UE::Geometry::FMarchingCubes::initialize_cell_values_grid

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 431 · function

```
void UE::Geometry::FMarchingCubes::initialize_cell_values_grid(FGridCell & Cell,bool Shift)
```

AST · строки 431–447

```
433 Если (Shift)
435   Записывает в Cell.f[1] значение corner_value_grid(Cell.i[1])
436   Записывает в Cell.f[2] значение corner_value_grid(Cell.i[2])
437   Записывает в Cell.f[5] значение corner_value_grid(Cell.i[5])
438   Записывает в Cell.f[6] значение corner_value_grid(Cell.i[6])
440 Иначе
442   Цикл — for (int i = 0; i < 8; ++i)
444     Записывает в Cell.f[i] значение corner_value_grid(Cell.i[i])
```

<a id="sym-1436000"></a>

## UE::Geometry::FMarchingCubes::corner_value_nohash

Source/Runtime/GeometryCore/Public/Generators/MarchingCubes.h, строка 456 · function

```
double UE::Geometry::FMarchingCubes::corner_value_nohash(const FVector3i & Idx)
```

AST · строки 456–460

```
458 Объявляет — TVector<double> V = corner_pos(Idx);
459 Возвращает Implicit(V)
```

