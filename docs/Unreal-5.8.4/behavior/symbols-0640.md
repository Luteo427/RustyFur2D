# Записи 639001–640000

[По модулям](README.md) · [Предыдущий том](symbols-0639.md) · [Следующий том](symbols-0641.md)

<a id="sym-639001"></a>

## UE::Geometry::FSimpleIntrinsicMesh::AddEdgeInternal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 535 · function

```
int32 UE::Geometry::FSimpleIntrinsicMesh::AddEdgeInternal(int32 vA,int32 vB,int32 tA,int32 tB=InvalidID)
```

AST · строки 535–549

```
537 Если (vB < vA)
538   Объявляет — int32 t = vB;
538   Записывает в vB значение vA
538   Записывает в vA значение t
540 Объявляет — int32 eid = EdgeRefCounts.Allocate();
541 Вызывает Edges.InsertAt(FEdge{ {vA, vB},{tA, tB} }, eid)
542 Вызывает VertexEdgeLists.Insert(vA, eid)
543 Если (vA != vB)
545   Вызывает VertexEdgeLists.Insert(vB, eid)
548 Возвращает eid
```

<a id="sym-639002"></a>

## UE::Geometry::FSimpleIntrinsicMesh::AddTriangleInternal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 551 · function

```
int32 UE::Geometry::FSimpleIntrinsicMesh::AddTriangleInternal(int32 a,int32 b,int32 c,int32 e0,int32 e1,int32 e2)
```

AST · строки 551–557

```
553 Объявляет — int32 tid = TriangleRefCounts.Allocate();
554 Вызывает Triangles.InsertAt(FIndex3i(a, b, c), tid)
555 Вызывает TriangleEdges.InsertAt(FIndex3i(e0, e1, e2), tid)
556 Возвращает tid
```

<a id="sym-639003"></a>

## UE::Geometry::TEdgeCorrespondence::TEdgeCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 582 · function

```
UE::Geometry::TEdgeCorrespondence::TEdgeCorrespondence(const IntrinsicMeshType & IntrinsicMesh)
```

Передаёт управление Setup с аргументами IntrinsicMesh. Сам вызов записан как отдельная инструкция.

AST · строки 582–585

```
584 Вызывает Setup(IntrinsicMesh)
```

<a id="sym-639004"></a>

## UE::Geometry::TEdgeCorrespondence::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 587 · prototype

```
void UE::Geometry::TEdgeCorrespondence::Setup(const IntrinsicMeshType & IntrinsicMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636670)

<a id="sym-639005"></a>

## UE::Geometry::TEdgeCorrespondence::TraceEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 597 · prototype

```
TArray<UE::Geometry::IntrinsicCorrespondenceUtils::FSurfacePoint> UE::Geometry::TEdgeCorrespondence::TraceEdge(int32 IntrinsicEID,double CoalesceThreshold=0.,bool bReverse=false) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636671)

Комментарий исходника

```
@return Array of FSurfacePoints relative to the ExtrinsicMesh that represent the specified intrinsic mesh edge.
This is directed relative to traversal of the first adjacent triangle (GetEdgeT().[0]), unless bReverse is true

@param IntrinsicEID      - ID of the intrinsic mesh edge to be traced.
@param CoalesceThreshold - in barycentric units [0,1], edge crossings within this threshold are snapped to the nearest vertex.
                           and any resulting repetitions of vertex surface points are replaced with a single vertex surface point.
@param bReverse          - if true, trace edge direction is reversed
```

<a id="sym-639006"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::FIntrinsicEdgeFlipMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 652 · prototype

```
UE_API UE::Geometry::FIntrinsicEdgeFlipMesh::FIntrinsicEdgeFlipMesh(const FDynamicMesh3 & SurfaceMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636664)

<a id="sym-639007"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::FIntrinsicEdgeFlipMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 654 · prototype

```
UE::Geometry::FIntrinsicEdgeFlipMesh::FIntrinsicEdgeFlipMesh()
```

Явное объявление · строки 654–654

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-639008"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::FIntrinsicEdgeFlipMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 655 · prototype

```
UE::Geometry::FIntrinsicEdgeFlipMesh::FIntrinsicEdgeFlipMesh(const FIntrinsicEdgeFlipMesh &)
```

Явное объявление · строки 655–655

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-639009"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::GetExtrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 658 · function

```
const FDynamicMesh3 * UE::Geometry::FIntrinsicEdgeFlipMesh::GetExtrinsicMesh() const
```

AST · строки 658–661

```
660 Возвращает NormalCoordinates.SurfaceMesh
```

<a id="sym-639010"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::TraceEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 674 · prototype

```
UE_API TArray<FSurfacePoint> UE::Geometry::FIntrinsicEdgeFlipMesh::TraceEdge(int32 IntrinsicEID,double CoalesceThreshold=0.,bool bReverse=false) const
```

Комментарий исходника

```
@return Array of FSurfacePoints relative to the surface mesh that represent the specified intrinsic mesh edge.
This is directed relative to traversal of the first adjacent triangle (GetEdgeT().[0]), unless bReverse is true

@param CoalesceThreshold - in barycentric units [0,1], edge crossings with in this threshold are snapped to the nearest vertex.
                           and any resulting repetitions of vertex surface points are replaced with a single vertex surface point.
@param bReverse          - if true, trace edge direction is reversed

Note: when tracing few edges, this method is preferred to using the FEdgeCorrespondence based tracing (see FEdgeCorrespondence below).  
But when tracing a large percentage of the mesh edges the FEdgeCorrespondence will be faster as it reuses intermediate results.
```

<a id="sym-639011"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::FlipEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 683 · prototype

```
UE_API EMeshResult UE::Geometry::FIntrinsicEdgeFlipMesh::FlipEdge(int32 EID,FEdgeFlipInfo & EdgeFlipInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636665)

Комментарий исходника

```
Flip a single edge in the Intrinsic Mesh.
@param EdgeFlipInfo [out] populated on return.

@return a success or failure info.
```

<a id="sym-639012"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::ComputeEdgeCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 688 · function

```
FEdgeCorrespondence UE::Geometry::FIntrinsicEdgeFlipMesh::ComputeEdgeCorrespondence() const
```

Возвращает результат FEdgeCorrespondence с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает FEdgeCorrespondence(*this)
```

<a id="sym-639013"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::GetNormalCoordinates

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 696 · function

```
const IntrinsicCorrespondenceUtils::FNormalCoordinates & UE::Geometry::FIntrinsicEdgeFlipMesh::GetNormalCoordinates() const
```

Границы Ctags · строки 696–699

```
698 Возвращает NormalCoordinates
```

<a id="sym-639014"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::GetImplicitEdgeCrossings

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 709 · prototype

```
UE_API TArray<FEdgeAndCrossingIdx> UE::Geometry::FIntrinsicEdgeFlipMesh::GetImplicitEdgeCrossings(const int32 SurfaceEID,const bool bReverse=false) const
```

Комментарий исходника

```
Trace the specified surface (extrinsic) mesh edge across the intrinsic mesh.  By default this traces from vertex EdgeV.A to vertex EdgeV.B
where EdgeV = SurfaceMesh.GetEdgeV(SurfaceEID).
@param SurfaceEID   - the surface edge to be traced
@param bReverse     - reverses the direction of the trace giving EdgeV.B -> EdgeV.A

@return array of intrinsic edges crossed between the specified vertices.  This can be used to compute the actual MeshPoints on the surface if desired.
```

<a id="sym-639015"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::TraceSurfaceEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 719 · prototype

```
UE_API TArray<FSurfacePoint> UE::Geometry::FIntrinsicEdgeFlipMesh::TraceSurfaceEdge(int32 SurfaceEID,double CoalesceThreshold,bool bReverse=false) const
```

Комментарий исходника

```
Trace the specified surface (extrinsic) mesh edge across the intrinsic mesh.  By default this traces from vertex EdgeV.A to vertex EdgeV.B
where EdgeV = SurfaceMesh.GetEdgeV(SurfaceEID).
@param SurfaceEID   - the surface edge to be traced
@param bReverse     - reverses the direction of the trace giving EdgeV.B -> EdgeV.A

@return array of surface points defined relative to the intrinsic mesh.  In particular, the array will be a vertex followed by a sequence of (intrinsic) edge crossings.
```

<a id="sym-639016"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::IsSurfaceVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 724 · function

```
bool UE::Geometry::FIntrinsicEdgeFlipMesh::IsSurfaceVertex(int VID) const
```

AST · строки 724–727

```
726 Возвращает (IsVertex(VID)) ? true : false
```

<a id="sym-639017"></a>

## UE::Geometry::FIntrinsicEdgeFlipMesh::GetVertexSurfacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 732 · function

```
FSurfacePoint UE::Geometry::FIntrinsicEdgeFlipMesh::GetVertexSurfacePoint(int32 VID) const
```

Возвращает результат FSurfacePoint с аргументами VID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–736

```
735 Возвращает FSurfacePoint(VID)
```

<a id="sym-639018"></a>

## UE::Geometry::FIntrinsicMesh::FIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 778 · prototype

```
UE::Geometry::FIntrinsicMesh::FIntrinsicMesh()
```

Явное объявление · строки 778–778

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-639019"></a>

## UE::Geometry::FIntrinsicMesh::FIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 779 · prototype

```
UE::Geometry::FIntrinsicMesh::FIntrinsicMesh(const FIntrinsicMesh &)
```

Явное объявление · строки 779–779

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-639020"></a>

## UE::Geometry::FIntrinsicMesh::FIntrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 781 · prototype

```
UE_API UE::Geometry::FIntrinsicMesh::FIntrinsicMesh(const FDynamicMesh3 & SurfaceMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636683)

<a id="sym-639021"></a>

## UE::Geometry::FIntrinsicMesh::GetExtrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 784 · function

```
const FDynamicMesh3 * UE::Geometry::FIntrinsicMesh::GetExtrinsicMesh() const
```

AST · строки 784–787

```
786 Возвращает NormalCoordinates.SurfaceMesh
```

<a id="sym-639022"></a>

## UE::Geometry::FIntrinsicMesh::FlipEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 796 · prototype

```
UE_API EMeshResult UE::Geometry::FIntrinsicMesh::FlipEdge(int32 EID,FEdgeFlipInfo & EdgeFlipInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636689)

Комментарий исходника

```
Flip a single edge in the Intrinsic Mesh.
@param EdgeFlipInfo [out] populated on return.

@return a success or failure info.
```

<a id="sym-639023"></a>

## UE::Geometry::FIntrinsicMesh::PokeTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 806 · prototype

```
UE_API EMeshResult UE::Geometry::FIntrinsicMesh::PokeTriangle(int32 TID,const FVector3d & BaryCoordinates,FPokeTriangleInfo & PokeInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636690)

Комментарий исходника

```
Insert a new vertex inside an intrinsic triangle, ie do a 1 to 3 triangle split
@param TID             - index of triangle to poke
@param BaryCoordinates - barycentric coordinates of poke position
@param PokeInfo        - returned information about new and modified mesh elements

@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-639024"></a>

## UE::Geometry::FIntrinsicMesh::SplitEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 820 · prototype

```
UE_API EMeshResult UE::Geometry::FIntrinsicMesh::SplitEdge(int32 EdgeAB,FEdgeSplitInfo & SplitInfo,double SplitParameterT=0.5)
```

[Разбор связанной реализации](symbols-0637.md#sym-636701)

Комментарий исходника

```
Split an intrinsic edge of the mesh by inserting a vertex. This creates a new triangle on either side of the edge (ie a 2-4 split).
If the original edge had vertices [a,b], with triangles t0=[a,b,c] and t1=[b,a,d],  then the split inserts new vertex f.
After the split t0=[a,f,c] and t1=[f,a,d], and we have t2=[f,b,c] and t3=[f,d,b]  (it's best to draw it out on paper...)
SplitInfo.OriginalTriangles = {t0, t1} and SplitInfo.NewTriangles = {t2, t3}

@param EdgeAB          - index of the edge to be split
@param SplitInfo       - returned information about new and modified mesh elements
@param SplitParameterT - defines the position along the edge that we split at, must be between 0 and 1, and is assumed to be based on the order of vertices in t0

@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-639025"></a>

## UE::Geometry::FIntrinsicMesh::GetNormalCoordinates

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 826 · function

```
const IntrinsicCorrespondenceUtils::FNormalCoordinates & UE::Geometry::FIntrinsicMesh::GetNormalCoordinates() const
```

Границы Ctags · строки 826–829

```
828 Возвращает NormalCoordinates
```

<a id="sym-639026"></a>

## UE::Geometry::FIntrinsicMesh::TraceEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 842 · prototype

```
UE_API TArray<FSurfacePoint> UE::Geometry::FIntrinsicMesh::TraceEdge(int32 IntrinsicEID,double CoalesceThreshold=0.,bool bReverse=false) const
```

Комментарий исходника

```
@return Array of FSurfacePoints relative to the surface mesh that represent the specified intrinsic mesh edge.
This is directed relative to traversal of the first adjacent triangle (GetEdgeT()[0]), unless bReverse is true

@param CoalesceThreshold - in barycentric units [0,1], edge crossings with in this threshold are snapped to the nearest vertex.
                           and any resulting repetitions of vertex surface points are replaced with a single vertex surface point.
@param bReverse          - if true, trace edge direction is reversed

Note: when tracing few edges, this method is preferred to using the FEdgeCorrespondence based tracing (see FEdgeCorrespondence below).  
But when tracing a large percentage of the mesh edges the FEdgeCorrespondence will be faster as it reuses intermediate results.
```

<a id="sym-639027"></a>

## UE::Geometry::FIntrinsicMesh::GetImplicitEdgeCrossings

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 852 · prototype

```
UE_API TArray<FEdgeAndCrossingIdx> UE::Geometry::FIntrinsicMesh::GetImplicitEdgeCrossings(const int32 SurfaceEID,const bool bReverse=false) const
```

Комментарий исходника

```
Trace the specified surface (extrinsic) mesh edge across the intrinsic mesh.  By default this traces from vertex EdgeV.A to vertex EdgeV.B
where EdgeV = SurfaceMesh.GetEdgeV(SurfaceEID).
@param SurfaceEID   - the surface edge to be traced
@param bReverse     - reverses the direction of the trace giving EdgeV.B -> EdgeV.A

@return array of intrinsic edges crossed between the specified vertices.  This can be used to compute the actual MeshPoints on the surface if desired.
```

<a id="sym-639028"></a>

## UE::Geometry::FIntrinsicMesh::TraceSurfaceEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 862 · prototype

```
UE_API TArray<FSurfacePoint> UE::Geometry::FIntrinsicMesh::TraceSurfaceEdge(int32 SurfaceEID,double CoalesceThreshold,bool bReverse=false) const
```

Комментарий исходника

```
Trace the specified surface (extrinsic) mesh edge across the intrinsic mesh.  By default this traces from vertex EdgeV.A to vertex EdgeV.B
where EdgeV = SurfaceMesh.GetEdgeV(SurfaceEID).
@param SurfaceEID   - the surface edge to be traced
@param bReverse     - reverses the direction of the trace giving EdgeV.B -> EdgeV.A

@return array of surface points defined relative to the intrinsic mesh.  In particular, the array will be a vertex followed by a sequence of (intrinsic) edge crossings.
```

<a id="sym-639029"></a>

## UE::Geometry::FIntrinsicMesh::ComputeEdgeCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 867 · function

```
FEdgeCorrespondence UE::Geometry::FIntrinsicMesh::ComputeEdgeCorrespondence() const
```

Возвращает результат FEdgeCorrespondence с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–870

```
869 Возвращает FEdgeCorrespondence(*this)
```

<a id="sym-639030"></a>

## UE::Geometry::FIntrinsicMesh::GetVertexPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 876 · function

```
FVector3d UE::Geometry::FIntrinsicMesh::GetVertexPosition(int32 VID) const
```

Возвращает результат GetVertex с аргументами VID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–879

```
878 Возвращает GetVertex(VID)
```

<a id="sym-639031"></a>

## UE::Geometry::FIntrinsicMesh::GetVertexSurfacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 884 · function

```
FSurfacePoint UE::Geometry::FIntrinsicMesh::GetVertexSurfacePoint(int32 VID) const
```

Возвращает результат индексирования IntrinsicVertexPositions значением VID. Проверка допустимости индекса внутри оператора [] зависит от типа IntrinsicVertexPositions.

AST · строки 884–887

```
886 Возвращает IntrinsicVertexPositions[VID]
```

<a id="sym-639032"></a>

## UE::Geometry::FIntrinsicTriangulation::FIntrinsicTriangulation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 928 · prototype

```
UE_API UE::Geometry::FIntrinsicTriangulation::FIntrinsicTriangulation(const FDynamicMesh3 & SrcMesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636654)

<a id="sym-639033"></a>

## UE::Geometry::FIntrinsicTriangulation::FIntrinsicTriangulation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 930 · prototype

```
UE::Geometry::FIntrinsicTriangulation::FIntrinsicTriangulation()
```

Явное объявление · строки 930–930

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-639034"></a>

## UE::Geometry::FIntrinsicTriangulation::FIntrinsicTriangulation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 931 · prototype

```
UE::Geometry::FIntrinsicTriangulation::FIntrinsicTriangulation(const FIntrinsicTriangulation &)
```

Явное объявление · строки 931–931

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-639035"></a>

## UE::Geometry::FIntrinsicTriangulation::GetExtrinsicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 935 · function

```
const FDynamicMesh3 * UE::Geometry::FIntrinsicTriangulation::GetExtrinsicMesh() const
```

AST · строки 935–938

```
937 Возвращает SignpostData.SurfaceMesh
```

<a id="sym-639036"></a>

## UE::Geometry::FIntrinsicTriangulation::TraceEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 949 · prototype

```
UE_API TArray<FIntrinsicTriangulation::FSurfacePoint> UE::Geometry::FIntrinsicTriangulation::TraceEdge(int32 EID,double CoalesceThreshold=0.,bool bReverse=false) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636655)

Комментарий исходника

```
@return Array of FSurfacePoints relative to the ExtrinsicMesh that represent the specified intrinsic mesh edge.
This is directed from vertex EdgeV.A to vertex EdgeV.B unless bReverse is true

@param CoalesceThreshold - in barycentric units [0,1], edge crossings with in this threshold are snapped to the nearest vertex.
                           and any resulting repetitions of vertex surface points are replaced with a single vertex surface point.
@param bReverse          - if true, trace edge from EdgeV.B to EdgeV.A
```

<a id="sym-639037"></a>

## UE::Geometry::FIntrinsicTriangulation::GetVertexSurfacePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 954 · function

```
const FIntrinsicTriangulation::FSurfacePoint & UE::Geometry::FIntrinsicTriangulation::GetVertexSurfacePoint(int32 VID) const
```

Границы Ctags · строки 954–958

```
956 Вызывает checkSlow(IsVertex(VID))
957 Возвращает SignpostData.IntrinsicVertexPositions[VID]
```

<a id="sym-639038"></a>

## UE::Geometry::FIntrinsicTriangulation::GetVertexPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 963 · function

```
FVector3d UE::Geometry::FIntrinsicTriangulation::GetVertexPosition(int32 VID) const
```

Возвращает результат GetVertex с аргументами VID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–966

```
965 Возвращает GetVertex(VID)
```

<a id="sym-639039"></a>

## UE::Geometry::FIntrinsicTriangulation::FlipEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 974 · prototype

```
UE_API EMeshResult UE::Geometry::FIntrinsicTriangulation::FlipEdge(int32 EID,FEdgeFlipInfo & EdgeFlipInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636659)

Комментарий исходника

```
Flip a single edge in the Intrinsic Mesh.
@param EdgeFlipInfo [out] populated on return.

@return a success or failure info.
```

<a id="sym-639040"></a>

## UE::Geometry::FIntrinsicTriangulation::PokeTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 985 · prototype

```
UE_API EMeshResult UE::Geometry::FIntrinsicTriangulation::PokeTriangle(int32 TID,const FVector3d & BaryCoordinates,FPokeTriangleInfo & PokeInfo)
```

[Разбор связанной реализации](symbols-0637.md#sym-636662)

Комментарий исходника

```
Insert a new vertex inside an intrinsic triangle, ie do a 1 to 3 triangle split
@param TID             - index of triangle to poke
@param BaryCoordinates - barycentric coordinates of poke position
@param PokeInfo        - returned information about new and modified mesh elements

@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-639041"></a>

## UE::Geometry::FIntrinsicTriangulation::SplitEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 1000 · prototype

```
UE_API EMeshResult UE::Geometry::FIntrinsicTriangulation::SplitEdge(int32 EdgeAB,FEdgeSplitInfo & SplitInfo,double SplitParameterT=0.5)
```

[Разбор связанной реализации](symbols-0637.md#sym-636663)

Комментарий исходника

```
Split an intrinsic edge of the mesh by inserting a vertex. This creates a new triangle on either side of the edge (ie a 2-4 split).
If the original edge had vertices [a,b], with triangles t0=[a,b,c] and t1=[b,a,d],  then the split inserts new vertex f.
After the split t0=[a,f,c] and t1=[f,a,d], and we have t2=[f,b,c] and t3=[f,d,b]  (it's best to draw it out on paper...)
SplitInfo.OriginalTriangles = {t0, t1} and SplitInfo.NewTriangles = {t2, t3}

@param EdgeAB          - index of the edge to be split
@param SplitInfo       - returned information about new and modified mesh elements
@param SplitParameterT - defines the position along the edge that we split at, must be between 0 and 1, and is assumed to be based on the order of vertices in t0

@return Ok on success, or enum value indicates why operation cannot be applied. Mesh remains unmodified on error.
```

<a id="sym-639042"></a>

## UE::Geometry::FIntrinsicTriangulation::UpdateVertexByEdgeTrace

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 1019 · prototype

```
UE_API double UE::Geometry::FIntrinsicTriangulation::UpdateVertexByEdgeTrace(const int32 UpdateVID,const int32 StartVID,const double TracePolarDir,const double TraceDistance)
```

[Разбор связанной реализации](symbols-0637.md#sym-636660)

Комментарий исходника

```
Given edge EID connects UpdateVID and StartVID, this update the SurfacePosition of the vertex UpdateVID by tracing the edge EID
a distance TraceDistance from StartVID.

@return               - the polar angle of the tracing edge incident to VID ( relative to the local reference edge. )
@param UpdateVID      - ID of intrinsic vertex who's surface position is updated by this trace
@param StartVID       - ID of intrinsic vertex where the trace starts
@param TracePolarDir  - Local direction of the trace. 
@param TraceDistance  - Distance, measured on the extrinsic mesh surface to trace.
```

<a id="sym-639043"></a>

## UE::Geometry::FlipToDelaunay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 1037 · prototype

```
int32 UE::Geometry::FlipToDelaunay(FSimpleIntrinsicEdgeFlipMesh & IntrinsicMesh,TSet<int> & Uncorrected,const int32 MaxFlipCount=TMathUtilConstants<int>::MaxReal)
```

Комментарий исходника

```
Perform edge flips on intrinsic mesh until either the MaxFlipCount is reached or the mesh is fully Delaunay

@param IntrinsicMesh - The mesh to be operated on.
@param Uncorrected   - contains on return, all the edges that could not be flipped (e.g. edge shared by non-convex pair of triangles)

@return  the number of flips.
```

<a id="sym-639044"></a>

## UE::Geometry::FlipToDelaunay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 1038 · prototype

```
int32 UE::Geometry::FlipToDelaunay(FIntrinsicEdgeFlipMesh & IntrinsicMesh,TSet<int> & Uncorrected,const int32 MaxFlipCount=TMathUtilConstants<int>::MaxReal)
```

Реализация для этой записи пока не установлена.

<a id="sym-639045"></a>

## UE::Geometry::FlipToDelaunay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 1039 · prototype

```
int32 UE::Geometry::FlipToDelaunay(FSimpleIntrinsicMesh & IntrinsicMesh,TSet<int> & Uncorrected,const int32 MaxFlipCount=TMathUtilConstants<int>::MaxReal)
```

Реализация для этой записи пока не установлена.

<a id="sym-639046"></a>

## UE::Geometry::FlipToDelaunay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 1040 · prototype

```
int32 UE::Geometry::FlipToDelaunay(FIntrinsicMesh & IntrinsicMesh,TSet<int> & Uncorrected,const int32 MaxFlipCount=TMathUtilConstants<int>::MaxReal)
```

Реализация для этой записи пока не установлена.

<a id="sym-639047"></a>

## UE::Geometry::FlipToDelaunay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/IntrinsicTriangulationMesh.h, строка 1041 · prototype

```
int32 UE::Geometry::FlipToDelaunay(FIntrinsicTriangulation & IntrinsicMesh,TSet<int> & Uncorrected,const int32 MaxFlipCount=TMathUtilConstants<int>::MaxReal)
```

Реализация для этой записи пока не установлена.

<a id="sym-639048"></a>

## UE::Geometry::FJoinMeshLoops::FJoinMeshLoops

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/JoinMeshLoops.h, строка 67 · prototype

```
UE_API UE::Geometry::FJoinMeshLoops::FJoinMeshLoops(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636708)

<a id="sym-639049"></a>

## UE::Geometry::FJoinMeshLoops::FJoinMeshLoops

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/JoinMeshLoops.h, строка 68 · prototype

```
UE_API UE::Geometry::FJoinMeshLoops::FJoinMeshLoops(FDynamicMesh3 * Mesh,const TArray<int32> & LoopA,const TArray<int32> & LoopB)
```

[Разбор связанной реализации](symbols-0637.md#sym-636709)

<a id="sym-639050"></a>

## UE::Geometry::FJoinMeshLoops::~FJoinMeshLoops

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/JoinMeshLoops.h, строка 70 · prototype

```
UE::Geometry::FJoinMeshLoops::~FJoinMeshLoops()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639051"></a>

## UE::Geometry::FJoinMeshLoops::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/JoinMeshLoops.h, строка 76 · function

```
EOperationValidationResult UE::Geometry::FJoinMeshLoops::Validate()
```

AST · строки 76–83

```
78 Если (LoopA.Num() != LoopB.Num())
80   Возвращает EOperationValidationResult::Failed_InvalidTopology
82 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639052"></a>

## UE::Geometry::FJoinMeshLoops::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/JoinMeshLoops.h, строка 89 · prototype

```
UE_API bool UE::Geometry::FJoinMeshLoops::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636712)

Комментарий исходника

```
Apply the Extrude operation to the input mesh.
@return true if the algorithm succeeds
```

<a id="sym-639053"></a>

## UE::Geometry::SkinBinding::CreateSkinWeightsFromMedialSkeleton

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MedialSkeletonSkinBinding.h, строка 39 · prototype

```
UE_API bool UE::Geometry::SkinBinding::CreateSkinWeightsFromMedialSkeleton(const MedialAxis::FMedialSkeleton & InMedialSkeleton,FDynamicMesh3 & TargetMesh,bool & bOutMeshWasCompatible,FName WeightProfileName,const FBindMedialSkeletonSettings & Settings,int32 RootIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0637.md#sym-636716)

Комментарий исходника

```
Convert a medial skeleton + mesh to a skinned mesh, using the medial skeleton clusters 
to both define the animation skeleton and to help guide the skinning -- binding vertices
to bones within the local graph neighborhood of their corresponding medial skeleton cluster/medial sphere

@param InMedialSkeleton Source medial skeleton
@param TargetMesh Mesh to receive skeleton attributes and skin weights
@param bOutMeshWasCompatible Reports whether the mesh was compatible with the medial skeleton (had a valid vertex->cluster mapping). If not, mesh can still be bound but will not respect some options.
@param WeightProfileName Skin weight profile name to use
@param Settings Options controlling the weight binding and skeleton conversion
@param RootIndex Specify the medial skeleton cluster to prefer as the animation skeleton's root bone. If INDEX_NONE, a default root will be selected automatically.
@return true on success, false if could not be bound (e.g. if medial skeleton was empty)
```

<a id="sym-639054"></a>

## UE::Geometry::FMeshAttributeTransfer::FMeshAttributeTransfer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshAttributeTransfer.h, строка 51 · prototype

```
UE_API UE::Geometry::FMeshAttributeTransfer::FMeshAttributeTransfer(const FDynamicMesh3 * SourceMeshIn,FDynamicMesh3 * TargetMeshIn)
```

[Разбор связанной реализации](symbols-0637.md#sym-636717)

<a id="sym-639055"></a>

## UE::Geometry::FMeshAttributeTransfer::~FMeshAttributeTransfer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshAttributeTransfer.h, строка 53 · prototype

```
UE::Geometry::FMeshAttributeTransfer::~FMeshAttributeTransfer()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639056"></a>

## UE::Geometry::FMeshAttributeTransfer::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshAttributeTransfer.h, строка 59 · prototype

```
UE_API bool UE::Geometry::FMeshAttributeTransfer::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636718)

Комментарий исходника

```
Run the operation and modify .Mesh
@return true if the algorithm succeeds
```

<a id="sym-639057"></a>

## UE::Geometry::FMeshAttributeTransfer::Apply_MaterialID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshAttributeTransfer.h, строка 66 · prototype

```
UE_API bool UE::Geometry::FMeshAttributeTransfer::Apply_MaterialID()
```

[Разбор связанной реализации](symbols-0637.md#sym-636720)

<a id="sym-639058"></a>

## UE::Geometry::FMeshBevel::InitializeFromGroupTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 99 · prototype

```
UE_API void UE::Geometry::FMeshBevel::InitializeFromGroupTopology(const FDynamicMesh3 & Mesh,const FGroupTopology & Topology)
```

[Разбор связанной реализации](symbols-0637.md#sym-636723)

Комментарий исходника

```
Initialize the bevel with all edges of the given GroupTopology
```

<a id="sym-639059"></a>

## UE::Geometry::FMeshBevel::InitializeFromGroupTopologyEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 104 · prototype

```
UE_API void UE::Geometry::FMeshBevel::InitializeFromGroupTopologyEdges(const FDynamicMesh3 & Mesh,const FGroupTopology & Topology,const TArray<int32> & GroupEdges)
```

[Разбор связанной реализации](symbols-0637.md#sym-636724)

Комментарий исходника

```
Initialize the bevel with the specified edges of a GroupTopology
```

<a id="sym-639060"></a>

## UE::Geometry::FMeshBevel::InitializeFromTriangleEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 110 · prototype

```
UE_API void UE::Geometry::FMeshBevel::InitializeFromTriangleEdges(const FDynamicMesh3 & Mesh,TConstArrayView<int32> TriangleEdges,TFunctionRef<bool (int32)> IsCornerVertex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636725)

Комментарий исходника

```
Initialize the bevel with the specified mesh triangle edges
@param IsCornerVertex Function to determine whether a vertex should be treated as a corner when beveling. Only affects vertices with exactly two adjacent TriangleEdges; otherwise corners will be automatically detected.
```

<a id="sym-639061"></a>

## UE::Geometry::FMeshBevel::InitializeFromTriangleEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 115 · function

```
void UE::Geometry::FMeshBevel::InitializeFromTriangleEdges(const FDynamicMesh3 & Mesh,TConstArrayView<int32> TriangleEdges)
```

AST · строки 115–118

```
117 Вызывает InitializeFromTriangleEdges(Mesh, TriangleEdges, [](int32) {return false;})
```

<a id="sym-639062"></a>

## UE::Geometry::FMeshBevel::InitializeFromTriangleEdges::__anone93b83f40102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 117 · function

```
UE::Geometry::FMeshBevel::InitializeFromTriangleEdges::__anone93b83f40102(int32)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает false
```

<a id="sym-639063"></a>

## UE::Geometry::FMeshBevel::InitializeFromGroupTopologyFaces

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 124 · prototype

```
UE_API bool UE::Geometry::FMeshBevel::InitializeFromGroupTopologyFaces(const FDynamicMesh3 & Mesh,const FGroupTopology & Topology,const TArray<int32> & GroupFaces)
```

[Разбор связанной реализации](symbols-0637.md#sym-636727)

Комментарий исходника

```
Initialize the bevel with the specified faces of a GroupTopology
@return false if any selection-bowtie vertices were found, in this case we cannot compute the bevel
```

<a id="sym-639064"></a>

## UE::Geometry::FMeshBevel::InitializeFromTriangleSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 130 · prototype

```
UE_API bool UE::Geometry::FMeshBevel::InitializeFromTriangleSet(const FDynamicMesh3 & Mesh,const TArray<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0637.md#sym-636728)

Комментарий исходника

```
Initialize the bevel with border loops of the selected triangles. 
@return false if any selection-bowtie vertices were found, in this case we cannot compute the bevel
```

<a id="sym-639065"></a>

## UE::Geometry::FMeshBevel::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 135 · prototype

```
UE_API bool UE::Geometry::FMeshBevel::Apply(FDynamicMesh3 & Mesh,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636734)

Комментарий исходника

```
Apply the bevel operation to the mesh, and optionally track changes
```

<a id="sym-639066"></a>

## UE::Geometry::FMeshBevel::FBevelEdge::FBevelEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 186 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FMeshBevel::FBevelEdge::FBevelEdge()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639067"></a>

## UE::Geometry::FMeshBevel::FBevelEdge::FBevelEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 187 · prototype

```
UE::Geometry::FMeshBevel::FBevelEdge::FBevelEdge(const FBevelEdge &)
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639068"></a>

## UE::Geometry::FMeshBevel::FBevelEdge::FBevelEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 188 · prototype

```
UE::Geometry::FMeshBevel::FBevelEdge::FBevelEdge(FBevelEdge &&)
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639069"></a>

## UE::Geometry::FMeshBevel::FBevelVertex::FBevelVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 260 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FMeshBevel::FBevelVertex::FBevelVertex()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639070"></a>

## UE::Geometry::FMeshBevel::FBevelVertex::FBevelVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 261 · prototype

```
UE::Geometry::FMeshBevel::FBevelVertex::FBevelVertex(const FBevelVertex &)
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639071"></a>

## UE::Geometry::FMeshBevel::FBevelVertex::FBevelVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 262 · prototype

```
UE::Geometry::FMeshBevel::FBevelVertex::FBevelVertex(FBevelVertex &&)
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639072"></a>

## UE::Geometry::FMeshBevel::GetBevelVertexFromVertexID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 305 · prototype

```
UE_API FBevelVertex * UE::Geometry::FMeshBevel::GetBevelVertexFromVertexID(int32 VertexID,int32 * IndexOut=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636735)

<a id="sym-639073"></a>

## UE::Geometry::FMeshBevel::AddBevelGroupEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 311 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AddBevelGroupEdge(const FDynamicMesh3 & Mesh,const FGroupTopology & Topology,int32 GroupEdgeID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636736)

<a id="sym-639074"></a>

## UE::Geometry::FMeshBevel::AddBevelEdgeLoop

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 312 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AddBevelEdgeLoop(const FDynamicMesh3 & Mesh,const FEdgeLoop & Loop)
```

[Разбор связанной реализации](symbols-0637.md#sym-636738)

<a id="sym-639075"></a>

## UE::Geometry::FMeshBevel::BuildVertexSets

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 313 · prototype

```
UE_API void UE::Geometry::FMeshBevel::BuildVertexSets(const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636742)

<a id="sym-639076"></a>

## UE::Geometry::FMeshBevel::BuildJunctionVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 314 · prototype

```
UE_API void UE::Geometry::FMeshBevel::BuildJunctionVertex(FBevelVertex & Vertex,const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636743)

<a id="sym-639077"></a>

## UE::Geometry::FMeshBevel::BuildTerminatorVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 315 · prototype

```
UE_API void UE::Geometry::FMeshBevel::BuildTerminatorVertex(FBevelVertex & Vertex,const FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636744)

<a id="sym-639078"></a>

## UE::Geometry::FMeshBevel::UnlinkEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 320 · prototype

```
UE_API void UE::Geometry::FMeshBevel::UnlinkEdges(FDynamicMesh3 & Mesh,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636746)

<a id="sym-639079"></a>

## UE::Geometry::FMeshBevel::UnlinkBevelEdgeInterior

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 321 · prototype

```
UE_API void UE::Geometry::FMeshBevel::UnlinkBevelEdgeInterior(FDynamicMesh3 & Mesh,FBevelEdge & BevelEdge,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636748)

<a id="sym-639080"></a>

## UE::Geometry::FMeshBevel::UnlinkLoops

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 323 · prototype

```
UE_API void UE::Geometry::FMeshBevel::UnlinkLoops(FDynamicMesh3 & Mesh,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636750)

<a id="sym-639081"></a>

## UE::Geometry::FMeshBevel::UnlinkBevelLoop

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 324 · prototype

```
UE_API void UE::Geometry::FMeshBevel::UnlinkBevelLoop(FDynamicMesh3 & Mesh,FBevelLoop & BevelLoop,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636749)

<a id="sym-639082"></a>

## UE::Geometry::FMeshBevel::UnlinkVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 326 · prototype

```
UE_API void UE::Geometry::FMeshBevel::UnlinkVertices(FDynamicMesh3 & Mesh,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636751)

<a id="sym-639083"></a>

## UE::Geometry::FMeshBevel::UnlinkJunctionVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 327 · prototype

```
UE_API void UE::Geometry::FMeshBevel::UnlinkJunctionVertex(FDynamicMesh3 & Mesh,FBevelVertex & BevelVertex,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636752)

<a id="sym-639084"></a>

## UE::Geometry::FMeshBevel::UnlinkTerminatorVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 328 · prototype

```
UE_API void UE::Geometry::FMeshBevel::UnlinkTerminatorVertex(FDynamicMesh3 & Mesh,FBevelVertex & BevelVertex,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636753)

<a id="sym-639085"></a>

## UE::Geometry::FMeshBevel::FixUpUnlinkedBevelEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 330 · prototype

```
UE_API void UE::Geometry::FMeshBevel::FixUpUnlinkedBevelEdges(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636754)

<a id="sym-639086"></a>

## UE::Geometry::FMeshBevel::DisplaceVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 334 · prototype

```
UE_API void UE::Geometry::FMeshBevel::DisplaceVertices(FDynamicMesh3 & Mesh,double Distance)
```

[Разбор связанной реализации](symbols-0637.md#sym-636755)

<a id="sym-639087"></a>

## UE::Geometry::FMeshBevel::CreateBevelMeshing

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 340 · prototype

```
UE_API void UE::Geometry::FMeshBevel::CreateBevelMeshing(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636765)

Комментарий исходника

```
Meshing functions for chamfer bevel, ie no subdivisions
```

<a id="sym-639088"></a>

## UE::Geometry::FMeshBevel::AppendJunctionVertexPolygon

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 341 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendJunctionVertexPolygon(FDynamicMesh3 & Mesh,FBevelVertex & Vertex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636759)

<a id="sym-639089"></a>

## UE::Geometry::FMeshBevel::AppendTerminatorVertexTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 342 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendTerminatorVertexTriangle(FDynamicMesh3 & Mesh,FBevelVertex & Vertex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636760)

<a id="sym-639090"></a>

## UE::Geometry::FMeshBevel::AppendTerminatorVertexPairQuad

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 343 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendTerminatorVertexPairQuad(FDynamicMesh3 & Mesh,FBevelVertex & Vertex0,FBevelVertex & Vertex1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636761)

<a id="sym-639091"></a>

## UE::Geometry::FMeshBevel::AppendEdgeQuads

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 344 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendEdgeQuads(FDynamicMesh3 & Mesh,FBevelEdge & Edge)
```

[Разбор связанной реализации](symbols-0637.md#sym-636762)

<a id="sym-639092"></a>

## UE::Geometry::FMeshBevel::AppendLoopQuads

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 345 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendLoopQuads(FDynamicMesh3 & Mesh,FBevelLoop & Loop)
```

[Разбор связанной реализации](symbols-0637.md#sym-636763)

<a id="sym-639093"></a>

## UE::Geometry::FMeshBevel::CreateBevelMeshing_Multi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 348 · prototype

```
UE_API void UE::Geometry::FMeshBevel::CreateBevelMeshing_Multi(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636778)

Комментарий исходника

```
Meshing functions for multi-segment bevel with optional round profile
```

<a id="sym-639094"></a>

## UE::Geometry::FMeshBevel::AppendEdgeQuads_Multi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 349 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendEdgeQuads_Multi(FDynamicMesh3 & Mesh,FBevelEdge & Edge)
```

[Разбор связанной реализации](symbols-0637.md#sym-636766)

<a id="sym-639095"></a>

## UE::Geometry::FMeshBevel::AppendLoopQuads_Multi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 350 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendLoopQuads_Multi(FDynamicMesh3 & Mesh,FBevelLoop & Loop)
```

[Разбор связанной реализации](symbols-0637.md#sym-636770)

<a id="sym-639096"></a>

## UE::Geometry::FMeshBevel::AppendJunctionVertexPolygon_Multi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 351 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendJunctionVertexPolygon_Multi(FDynamicMesh3 & Mesh,FBevelVertex & Vertex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636773)

<a id="sym-639097"></a>

## UE::Geometry::FMeshBevel::AppendTerminatorVertexTriangles_Multi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 352 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendTerminatorVertexTriangles_Multi(FDynamicMesh3 & Mesh,FBevelVertex & Vertex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636775)

<a id="sym-639098"></a>

## UE::Geometry::FMeshBevel::AppendTerminatorVertexPairQuad_Multi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 353 · prototype

```
UE_API void UE::Geometry::FMeshBevel::AppendTerminatorVertexPairQuad_Multi(FDynamicMesh3 & Mesh,FBevelVertex & Vertex0,FBevelVertex & Vertex1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636776)

<a id="sym-639099"></a>

## UE::Geometry::FMeshBevel::ApplyProfileShape_Round

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 354 · prototype

```
UE_API void UE::Geometry::FMeshBevel::ApplyProfileShape_Round(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636780)

<a id="sym-639100"></a>

## UE::Geometry::FMeshBevel::MakeArcSplineCurve

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 355 · prototype

```
UE_API FInterpCurveVector UE::Geometry::FMeshBevel::MakeArcSplineCurve(const FVector3d & PosA,FVector3d & NormalA,const FVector3d & PosB,FVector3d & NormalB) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636779)

<a id="sym-639101"></a>

## UE::Geometry::FMeshBevel::ComputeNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 360 · prototype

```
UE_API void UE::Geometry::FMeshBevel::ComputeNormals(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636783)

<a id="sym-639102"></a>

## UE::Geometry::FMeshBevel::ComputeUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 361 · prototype

```
UE_API void UE::Geometry::FMeshBevel::ComputeUVs(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636785)

<a id="sym-639103"></a>

## UE::Geometry::FMeshBevel::ComputeMaterialIDs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 362 · prototype

```
UE_API void UE::Geometry::FMeshBevel::ComputeMaterialIDs(FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636787)

<a id="sym-639104"></a>

## UE::Geometry::FMeshBevel::FixBowties

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 367 · prototype

```
UE_API void UE::Geometry::FMeshBevel::FixBowties(FDynamicMesh3 & Mesh,FDynamicMeshChangeTracker * ChangeTracker)
```

[Разбор связанной реализации](symbols-0637.md#sym-636729)

Комментарий исходника

```
Detect and fix any bowtie vertices in the bevel operation set
Called by "Apply" (because the setup methods all operate on a const Mesh) before the actual bevel operation
```

<a id="sym-639105"></a>

## UE::Geometry::FMeshBevel::InitVertexSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 369 · prototype

```
UE_API void UE::Geometry::FMeshBevel::InitVertexSet(const FDynamicMesh3 & Mesh,FBevelVertex & Vertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-639106"></a>

## UE::Geometry::FMeshBevel::FinalizeTerminatorVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshBevel.h, строка 370 · prototype

```
UE_API void UE::Geometry::FMeshBevel::FinalizeTerminatorVertex(const FDynamicMesh3 & Mesh,FBevelVertex & Vertex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636741)

<a id="sym-639107"></a>

## UE::Geometry::MeshClusterSimplify::FSimplifyOptions::FPreserveFeatures::SetSeamConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 70 · function

```
void UE::Geometry::MeshClusterSimplify::FSimplifyOptions::FPreserveFeatures::SetSeamConstraints(EConstraintLevel Level)
```

AST · строки 70–76

```
72 Записывает в UVSeam значение Level
73 Записывает в NormalSeam значение Level
74 Записывает в TangentSeam значение Level
75 Записывает в ColorSeam значение Level
```

<a id="sym-639108"></a>

## UE::Geometry::MeshClusterSimplify::Simplify

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 111 · prototype

```
bool UE::Geometry::MeshClusterSimplify::Simplify(const FDynamicMesh3 & InMesh,FDynamicMesh3 & OutSimplifiedMesh,const FSimplifyOptions & SimplifyOptions)
```

[Разбор связанной реализации](symbols-0637.md#sym-636809)

Комментарий исходника

```
Makes a simplified copy of the input mesh

This cluster simplify method first clusters vertices locally by distance (calculated along mesh edges), and creates new triangles
from the connectivity of the clusters. i.e., it is a triangulation of the dual of the graph voronoi diagram over mesh edges.

To preserve feature edges:
(1) constrained / feature-edge vertices are prioritized as cluster 'seeds,' and 
(2) clusters are grown along feature edges first, then free edges after -- and growth over 'free' edges cannot claim 'constrained' vertices.
This locks in clusters along 'constrained' feature edges.

Note that mesh features can be lost if the clusters are large enough that the graph becomes degenerate
 -- e.g., if a mesh island has so few clusters that the graph connectivity does not contain triangles.


@param InMesh The mesh to simplify
@param OutSimplifiedMesh This mesh will store the simplified result mesh
@param SimplifyOptions Options controlling simplification
@return true on success
```

<a id="sym-639109"></a>

## UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 137 · function

```
void UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init(MeshType * Mesh)
```

AST · строки 137–159

```
139 Записывает в AppendVertex значение [Mesh](FVector3d V) -> int32 { return Mesh->AppendVertex(V); }
143 Записывает в AppendTriangle значение [Mesh](FIndex3i T) -> int32 { return Mesh->AppendTriangle(T); }
147 Записывает в Clear значение [Mesh]() -> void { Mesh->Clear(); }
151 Записывает в GetVertex значение [Mesh](int32 VID) -> FVector3d { return Mesh->GetVertex(VID); }
155 Записывает в GetTriangle значение [Mesh](int32 TID) -> FIndex3i { return Mesh->GetTriangle(TID); }
```

<a id="sym-639110"></a>

## UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 140 · function

```
int32 UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0102(FVector3d V)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [Mesh]
141 Возвращает Mesh->AppendVertex(V)
```

<a id="sym-639111"></a>

## UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 144 · function

```
int32 UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0202(FIndex3i T)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [Mesh]
145 Возвращает Mesh->AppendTriangle(T)
```

<a id="sym-639112"></a>

## UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 148 · function

```
void UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0302()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [Mesh]
149 Вызывает Mesh->Clear()
```

<a id="sym-639113"></a>

## UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0402

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 152 · function

```
FVector3d UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0402(int32 VID)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [Mesh]
153 Возвращает Mesh->GetVertex(VID)
```

<a id="sym-639114"></a>

## UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0502

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 156 · function

```
FIndex3i UE::Geometry::MeshClusterSimplify::FResultMeshAdapter::Init::__anon9149e45c0502(int32 TID)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [Mesh]
157 Возвращает Mesh->GetTriangle(TID)
```

<a id="sym-639115"></a>

## UE::Geometry::MeshClusterSimplify::Simplify

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshClusterSimplifier.h, строка 169 · prototype

```
bool UE::Geometry::MeshClusterSimplify::Simplify(const FTriangleMeshAdapterd & InMesh,FResultMeshAdapter & OutSimplifiedMesh,const FSimplifyOptions & SimplifyOptions)
```

[Разбор связанной реализации](symbols-0637.md#sym-636814)

Комментарий исходника

```
Simplify an input mesh provided by the general triangle mesh adapter, placing the result in an output mesh via a similar adapter interface
Note: The output mesh must not be aliased with input mesh data
```

<a id="sym-639116"></a>

## UE::Geometry::FMeshConvexHull::GridSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 64 · prototype

```
UE_API void UE::Geometry::FMeshConvexHull::GridSample(const FDynamicMesh3 & Mesh,int GridResolutionMaxAxis,TArray<int32> & OutSamples)
```

[Разбор связанной реализации](symbols-0637.md#sym-636830)

Комментарий исходника

```
Choose a more or less evenly-spaced subset of mesh vertices. Conceptually, this function creates a uniform 
 grid with given cell size. (Cell size is given roughly as a percentage of the total mesh bounding box.) Each 
 grid cell can hold up to one vertex. Return the set of representative vertices, maximum one per cell.

 @param Mesh							Surface mesh whose vertices we want to sample
 @param CellSizeAsPercentOfBounds	Grid cell size expressed as a percentage of the mesh bounding box size
 @param OutSamples					Indices of chosen vertices
```

<a id="sym-639117"></a>

## UE::Geometry::FMeshConvexHull::DebugGetCellIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 69 · prototype

```
UE_API FVector3i UE::Geometry::FMeshConvexHull::DebugGetCellIndex(const FDynamicMesh3 & Mesh,int GridResolutionMaxAxis,int VertexIndex)
```

[Разбор связанной реализации](symbols-0637.md#sym-636829)

Комментарий исходника

```
Used for testing/debugging
```

<a id="sym-639118"></a>

## UE::Geometry::FMeshConvexHull::FMeshConvexHull

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 75 · function

```
UE::Geometry::FMeshConvexHull::FMeshConvexHull(const FDynamicMesh3 * MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в Mesh значение MeshIn
```

<a id="sym-639119"></a>

## UE::Geometry::FMeshConvexHull::Compute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 84 · prototype

```
UE_API bool UE::Geometry::FMeshConvexHull::Compute(FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636817)

Комментарий исходника

```
Calculate output ConvexHull mesh for vertices of input Mesh
@return true on success
```

<a id="sym-639120"></a>

## UE::Geometry::FMeshConvexHull::SimplifyHull

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 90 · function

```
bool UE::Geometry::FMeshConvexHull::SimplifyHull(FDynamicMesh3 & HullMesh,int32 MaxTargetFaceCount,FProgressCancel * Progress=nullptr)
```

AST · строки 90–95

```
92 Объявляет — FSimplifyOptions Options;
93 Записывает в Options.MaxTargetFaceCount значение MaxTargetFaceCount
94 Возвращает SimplifyHull(HullMesh, Options, Progress)
```

<a id="sym-639121"></a>

## UE::Geometry::FMeshConvexHull::SimplifyHull

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 101 · prototype

```
UE_API bool UE::Geometry::FMeshConvexHull::SimplifyHull(FDynamicMesh3 & HullMesh,FSimplifyOptions SimplifyOptions,FProgressCancel * Progress=nullptr)
```

Комментарий исходника

```
Simplify the output convex hull. Assumes ConvexHull is already computed.
@return true on success
```

<a id="sym-639122"></a>

## UE::Geometry::FMeshConvexHull::Compute_FullMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 104 · prototype

```
UE_API bool UE::Geometry::FMeshConvexHull::Compute_FullMesh(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0637.md#sym-636819)

<a id="sym-639123"></a>

## UE::Geometry::FMeshConvexHull::Compute_VertexSubset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 105 · prototype

```
UE_API bool UE::Geometry::FMeshConvexHull::Compute_VertexSubset(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0637.md#sym-636822)

<a id="sym-639124"></a>

## UE::Geometry::FMeshConvexHull::Compute_Helper

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshConvexHull.h, строка 107 · prototype

```
UE_API bool UE::Geometry::FMeshConvexHull::Compute_Helper(FProgressCancel * Progress,int32 MaxVertexIndex,TFunctionRef<FVector3d (int32)> GetVertex,TFunctionRef<bool (int32)> IsVertex,bool bTestMinDimension=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636825)

<a id="sym-639125"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::IsTerminated

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 65 · prototype

```
bool UE::Geometry::GeodesicSingleTriangleUtils::IsTerminated(const FTraceResult & Result)
```

[Разбор связанной реализации](symbols-0640.md#sym-639158)

<a id="sym-639126"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceTangentTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 81 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceTangentTriangle(const FTangentTri2 & TangentTri2,const FVector2d & RayOrigin,const FVector2d & RayDir,double MaxDistance)
```

[Разбор связанной реализации](symbols-0637.md#sym-636847)

Комментарий исходника

```
Trace FTangentTri2 using a local coordinate system defined by aligning the first edge of the triangle with the positive x-direction
and the opposing vertex with positive y-coordinate.
@param TangentTri2    - Triangle to trace, expressed in 2d
@param RayOrigin - ray origin
@param Direction - direction of trace, normalized
@param MaxDist   - Max distance the path is allowed to travel for this triangle trace.

@return Trace Result.
```

<a id="sym-639127"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromBaryPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 96 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromBaryPoint(const FDynamicMesh3 & Mesh,const int32 TriID,const FVector3d & BaryPoint,const FMeshSurfaceDirection & Direction,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636848)

Комментарий исходника

```
Trace From an Edge crossing into the triangle TriID
@param TriID     - FDynamicMesh3 TriangleID that indicated that triangle we trace across
@param BaryPoint - Barycentric coordinates of ray origin.
@param Direction - Surface direction of trace
@param MaxDist   - Max distance the path is allowed to travel for this triangle trace.

@return Trace Result.

NB: it is assumed the edge EID is part of the triangle TriID.  ( otherwise the result will be unexpected)
NB: it is assumed the BaryPoint is a valid point in the triangle ( otherwise the results will be unexpected)
```

<a id="sym-639128"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromBaryPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 97 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromBaryPoint(const FDynamicMesh3 & Mesh,const int32 TriID,const FVector3d & BaryPoint,const FMeshSurfaceDirection & Direction,FTangentTri2 & ScratchTangentTri2,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636849)

<a id="sym-639129"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 106 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex(const FDynamicMesh3 & Mesh,const FMeshTangentDirection & Direction,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636854)

Комментарий исходника

```
Trace from  a Vertex Crossing.
@param TangentDirection   - Direction in the local tangent space ( also defines the frame by center VID and zero angle EID)
@param MaxDistance        - Maximal distance this trace can travel.

@return Trace Result.
```

<a id="sym-639130"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 107 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex(const FDynamicMesh3 & Mesh,const FMeshTangentDirection & Direction,FTangentTri2 & ScratchTangentTri2,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636855)

<a id="sym-639131"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 119 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex(const FDynamicMesh3 & Mesh,int32 VID,const FMeshSurfaceDirection & Direction,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636852)

Комментарий исходника

```
Trace from  a Vertex Crossing.
@param VID         - Vertex ID (per the FDynamicMesh3) where the trace starts
@param Direction   - Surface direction of trace.
@param MaxDistance - Maximal distance this trace can travel.

@return Trace Result.

NB: the direction vector is defined on the surface, not the tangent plane.   This means, it must lie in a triangle adjacent to Direction.EdgeID
```

<a id="sym-639132"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 120 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceFromVertex(const FDynamicMesh3 & Mesh,int32 VID,const FMeshSurfaceDirection & Direction,FTangentTri2 & ScratchTangentTri2,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636853)

<a id="sym-639133"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 132 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromEdge(const FDynamicMesh3 & Mesh,const int32 TriID,double EdgeAlpha,const FMeshSurfaceDirection & Direction,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636850)

Комментарий исходника

```
Trace From an Edge crossing into the triangle TriID
@param TriID     - FDynamicMesh3 TriangleID that indicated that triangle we trace across
@param EdgeAlpha - [0,1] parameter that determines the location on the Direction edge where the trace originates (measured from Edge.A to Edge.B as ordered in mesh)
@param Direction - Surface direction of trace

@return Trace Result.

NB: it is assumed that the edge EID is part of the triangle TriID.  (otherwise the result will be unexpected)
```

<a id="sym-639134"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 133 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceTriangleFromEdge(const FDynamicMesh3 & Mesh,const int32 TriID,double EdgeAlpha,const FMeshSurfaceDirection & Direction,FTangentTri2 & ScratchTangentTri2,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636851)

<a id="sym-639135"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceNextTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 143 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceNextTriangle(const FDynamicMesh3 & Mesh,const FTraceResult & LastTrace,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

Комментарий исходника

```
Trace, starting with the result of an earlier trace.
@param LastTrace   - Struct that hold previous trace.  Note StartTrace.TriID will be the triangle last visited. Will trace across the other edge adjacent tri
@param MaxDistance - Maximal distance this trace can travel.

@return Trace Result.
```

<a id="sym-639136"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::TraceNextTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 144 · prototype

```
FTraceResult UE::Geometry::GeodesicSingleTriangleUtils::TraceNextTriangle(const FDynamicMesh3 & Mesh,const FTraceResult & LastTrace,FTangentTri2 & ScratchTangentTri2,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

Реализация для этой записи пока не установлена.

<a id="sym-639137"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::FTangentTri2

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 151 · prototype

```
UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::FTangentTri2()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639138"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::FTangentTri2

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 154 · prototype

```
UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::FTangentTri2(const FDynamicMesh3 & Mesh,int32 TriID,int32 PrimaryEdgeID)
```

[Разбор связанной реализации](symbols-0637.md#sym-636840)

Комментарий исходника

```
The PrimaryEdge will be aligned with the x-axis in 2d ( and must be one of the edges of the triangle indicated by TriID)
```

<a id="sym-639139"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 157 · prototype

```
void UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::Reset()
```

[Разбор связанной реализации](symbols-0637.md#sym-636841)

Комментарий исходника

```
Reset just invalidates Tri3ID
```

<a id="sym-639140"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::DistanceToEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 160 · prototype

```
double UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::DistanceToEdge(int EdgeIndex,const FVector2d & Point) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636842)

Комментарий исходника

```
EdgeIndex = 0, 1, 2
```

<a id="sym-639141"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ProjectOnEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 163 · prototype

```
double UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ProjectOnEdge(int EdgeIndex,const FVector2d & Point) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636843)

Комментарий исходника

```
Closest Point on the edge, given in terms of 0,1 parameter measured along the edge (EdgeIndex = 0, 1, 2)
```

<a id="sym-639142"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ChangeBasis

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 166 · prototype

```
FVector2d UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ChangeBasis(const FVector2d & Vec,int32 EdgeIndex) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636844)

Комментарий исходника

```
Express the vector in terms of a basis that is aligned with the EdgeIndex edge of the triangle
```

<a id="sym-639143"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ReorderVertexDataForSrcTri3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 170 · prototype

```
Vector3Type UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ReorderVertexDataForSrcTri3d(const Vector3Type & DataOrderedForTri2d) const
```

[Разбор связанной реализации](symbols-0640.md#sym-639159)

Комментарий исходника

```
Convert vertex data ordered for this FTangentTri2 into vertex data ordered for the source 3d triangle
```

<a id="sym-639144"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::GetBarycentricCoords

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 173 · prototype

```
FVector3d UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::GetBarycentricCoords(const FVector2d & PoinInTri2) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636845)

Комментарий исходника

```
Barycentric coords for this point in the tri2d
```

<a id="sym-639145"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::GetBarycentricCoordsInSrcTri

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 176 · prototype

```
FVector3d UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::GetBarycentricCoordsInSrcTri(const FVector2d & PoinInTri2) const
```

[Разбор связанной реализации](symbols-0637.md#sym-636846)

Комментарий исходника

```
Convert a point on this tri, to Barycentric coords in the un-rotated source triangle.
```

<a id="sym-639146"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::FMeshGeodesicSurfaceTracer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 213 · prototype

```
UE::Geometry::FMeshGeodesicSurfaceTracer::FMeshGeodesicSurfaceTracer()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639147"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::FMeshGeodesicSurfaceTracer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 215 · function

```
UE::Geometry::FMeshGeodesicSurfaceTracer::FMeshGeodesicSurfaceTracer(const FDynamicMesh3 & MeshIn)
```

AST · строки 215–217

```
216 Инициализирует — : Mesh(&MeshIn)
217 Пустое тело функции.
```

<a id="sym-639148"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 219 · function

```
void UE::Geometry::FMeshGeodesicSurfaceTracer::Reset(const FDynamicMesh3 & MeshIn)
```

AST · строки 219–224

```
221 Вызывает SurfaceTrace.Reset()
222 Вызывает ScratchTri2.Reset()
223 Записывает в Mesh значение &MeshIn
```

<a id="sym-639149"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::TraceMeshFromBaryPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 239 · prototype

```
UE_API double UE::Geometry::FMeshGeodesicSurfaceTracer::TraceMeshFromBaryPoint(const int32 TriID,const FVector3d & BaryPoint,const FVector3d & RayDir3,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636858)

Комментарий исходника

```
Populate internal SurfaceTrace array of FTraceResults while following a "straight" path on the surface of a mesh.
The starting location and direction are given in terms of a local parameterization of the initial triangle.

@param TriID     - FDynamicMesh3 TriangleID that indicated that triangle where the trace originates
@param BaryPoint - Barycentric coordinates of ray origin relative to the specified triangle. See NB below.
@param RayDir3   - Initial Direction given in R3.  This will be projected on the face of the specified Triangle (TriID)
@param MaxDist   - Max distance the path is allowed to travel for this triangle trace.

@return total distance of the trace, this may be less than the MaxDist (e.g. in the event the trace encounters a mesh edge)

NB: the BaryPoint must be a valid point within or on the boundary of the triangle.
```

<a id="sym-639150"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::TraceMeshFromBaryPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 255 · prototype

```
UE_API double UE::Geometry::FMeshGeodesicSurfaceTracer::TraceMeshFromBaryPoint(const int32 TriID,const FVector3d & BaryPoint,const FMeshSurfaceDirection & Direction,double MaxDistance=TMathUtilConstants<double>::MaxReal)
```

[Разбор связанной реализации](symbols-0637.md#sym-636859)

Комментарий исходника

```
Populate internal SurfaceTrace array of FTraceResults while following a "straight" path on the surface of a mesh.
The starting location and direction are given in terms of a local parameterization of the initial triangle.

@param TriID     - FDynamicMesh3 TriangleID that indicated that triangle where the trace originates
@param BaryPoint - Barycentric coordinates of ray origin relative to the specified triangle. See NB below.
@param Direction - Surface direction of trace
@param MaxDist   - Max distance the path is allowed to travel for this triangle trace.

@return total distance of the trace, this may be less than the MaxDist (e.g. in the event the trace encounters a mesh edge)

NB: the BaryPoint must be a valid point within or on the boundary of the triangle.
NB: it is assumed the edge Direction.EdgeID is part of the triangle TriID.  ( otherwise the result will be unexpected)
```

<a id="sym-639151"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::TraceMeshFromVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 268 · prototype

```
UE_API double UE::Geometry::FMeshGeodesicSurfaceTracer::TraceMeshFromVertex(const FMeshTangentDirection & Direction,double MaxDistance)
```

[Разбор связанной реализации](symbols-0637.md#sym-636860)

Комментарий исходника

```
Populate internal SurfaceTrace array of FTraceResults while following a "straight" path on the surface of a mesh.
The starting location and direction are given in terms of a local parameterization of the initial triangle.

@param Direction - Tangent plane direction of trace, defines the origin (VID) and the zero radian direction (EID.A to EID.B) along with a polar angle
@param MaxDist   - Max distance the path is allowed to travel for this triangle trace.

@return total distance of the trace, this may be less than the MaxDist (e.g. in the event the trace encounters a mesh edge)

NB: it is assumed the edge Direction.EdgeID is adjacent to VID.  ( otherwise the result will be unexpected)
```

<a id="sym-639152"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::GetLastTri

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 271 · function

```
const FTangentTri2 & UE::Geometry::FMeshGeodesicSurfaceTracer::GetLastTri()
```

Границы Ctags · строки 271–274

```
273 Возвращает ScratchTri2
```

<a id="sym-639153"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::GetTraceResults

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 277 · function

```
TArray<FTraceResult> & UE::Geometry::FMeshGeodesicSurfaceTracer::GetTraceResults()
```

Границы Ctags · строки 277–280

```
279 Возвращает SurfaceTrace
```

<a id="sym-639154"></a>

## UE::Geometry::FMeshGeodesicSurfaceTracer::GetTraceResults

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 282 · function

```
const TArray<FTraceResult> & UE::Geometry::FMeshGeodesicSurfaceTracer::GetTraceResults() const
```

Границы Ctags · строки 282–285

```
284 Возвращает SurfaceTrace
```

<a id="sym-639155"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FMeshSurfaceDirection::FMeshSurfaceDirection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 300 · function

```
UE::Geometry::GeodesicSingleTriangleUtils::FMeshSurfaceDirection::FMeshSurfaceDirection()
```

AST · строки 300–300

```
300 Инициализирует — :EdgeID(IndexConstants::InvalidID), Dir(0., 0.)
300 Пустое тело функции.
```

<a id="sym-639156"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FMeshSurfaceDirection::FMeshSurfaceDirection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 302 · function

```
UE::Geometry::GeodesicSingleTriangleUtils::FMeshSurfaceDirection::FMeshSurfaceDirection(int EID,const FVector2d & DirIn)
```

AST · строки 302–305

```
303 Инициализирует — : EdgeID(EID) , Dir(DirIn)
305 Пустое тело функции.
```

<a id="sym-639157"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FMeshSurfaceDirection::FMeshSurfaceDirection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 307 · function

```
UE::Geometry::GeodesicSingleTriangleUtils::FMeshSurfaceDirection::FMeshSurfaceDirection(int EID,const double PolarAngle)
```

AST · строки 307–310

```
308 Инициализирует — : EdgeID(EID) , Dir(FVector2d(FMath::Cos(PolarAngle), FMath::Sin(PolarAngle)))
310 Пустое тело функции.
```

<a id="sym-639158"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::IsTerminated

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 339 · function

```
bool UE::Geometry::GeodesicSingleTriangleUtils::IsTerminated(const FTraceResult & Result)
```

AST · строки 339–343

```
341 Возвращает (Result.Classification == ETraceClassification::DistanceTerminated || Result.Classification == ETraceClassification::BoundaryTerminated)
```

<a id="sym-639159"></a>

## UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ReorderVertexDataForSrcTri3d

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 348 · function

```
Vector3Type UE::Geometry::GeodesicSingleTriangleUtils::FTangentTri2::ReorderVertexDataForSrcTri3d(const Vector3Type & DataOrderdForTri2d) const
```

Границы Ctags · строки 348–356

```
350 Объявляет — Vector3Type Result;
351 Записывает в Result[PermutedIndices[0]] значение DataOrderdForTri2d[0]
352 Записывает в Result[PermutedIndices[1]] значение DataOrderdForTri2d[1]
353 Записывает в Result[PermutedIndices[2]] значение DataOrderdForTri2d[2]
355 Возвращает Result
```

<a id="sym-639160"></a>

## UE::Geometry::AsZeroToTwoPi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshGeodesicSurfaceTracer.h, строка 366 · function

```
double UE::Geometry::AsZeroToTwoPi(double AngleR)
```

AST · строки 366–378

```
368 Цикл с условием — while (AngleR < 0.)
370   Обновляет AngleR операцией += с TMathUtilConstants<double>::TwoPi
373 Цикл с условием — while (AngleR > TMathUtilConstants<double>::TwoPi)
375   Обновляет AngleR операцией -= с TMathUtilConstants<double>::TwoPi
377 Возвращает AngleR
```

<a id="sym-639161"></a>

## UE::Geometry::MeshIsoCurve::FMultiLabelIsoCurveAdapter::SetDefaultFindCutFunctions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshIsoCurves.h, строка 53 · prototype

```
UE_API void UE::Geometry::MeshIsoCurve::FMultiLabelIsoCurveAdapter::SetDefaultFindCutFunctions(const TFunction<float (int32 VID,int32 Label)> & InGetVertexLabelWeight)
```

[Разбор связанной реализации](symbols-0637.md#sym-636862)

Комментарий исходника

```
Set default implementations for FindEdgeCutParam and FindTriCutBaryCoords
```

<a id="sym-639162"></a>

## UE::Geometry::MeshIsoCurve::MultiLabelCut

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshIsoCurves.h, строка 80 · prototype

```
UE_API void UE::Geometry::MeshIsoCurve::MultiLabelCut(const FTriangleMeshAdapterd & InMesh,const FMultiLabelIsoCurveAdapter & IsoCurveAdapter,const FMeshUpdateAdapter & UpdateAdapter,const FMultiLabelCutSettings & Settings)
```

[Разбор связанной реализации](symbols-0637.md#sym-636865)

Комментарий исходника

```
Algorithm to cut a mesh's triangles based on per-vertex labels, and transfer those labels to the mesh triangles.

Note this will not introduce new boundaries along the cuts; the resulting mesh will just have new edges along the boundaries.

@param InMesh The mesh to cut. Note only original mesh vertices will be queried via this adapter -- never added vertices and triangles.
@param IsoCurveAdapter An adapter defining how vertices should be labelled, which edges should be cut, and the desired cut positions
@param UpdateAdapter An adapter that update the mesh (or a new target mesh) with newly cut/labelled triangles
@param Settings Additional settings controlling how the cuts are made
```

<a id="sym-639163"></a>

## UE::Geometry::FMeshIsoCurves::Cut

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshIsoCurves.h, строка 119 · prototype

```
UE_API void UE::Geometry::FMeshIsoCurves::Cut(FDynamicMesh3 & Mesh,TFunctionRef<float (int32)> VertexFn,TFunctionRef<float (int32 VertA,int32 VertB,float ValueA,float ValueB)> EdgeCutFn,float IsoValue=0)
```

Комментарий исходника

```
Insert new edges on the given mesh along the curve where a function over the mesh surface crosses a given isovalue

@param Mesh The mesh to cut
@param VertexFn Function from vertex ID to values
@param EdgeCutFn Given the vertices of an edge and their values, return the parameter where the edge should be cut. Only called if IsoValue is crossed between ValueA and ValueB.
@param IsoValue Value at which to insert a new curve on the mesh
```

<a id="sym-639164"></a>

## UE::Geometry::FMeshIsoCurves::Cut

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshIsoCurves.h, строка 128 · function

```
void UE::Geometry::FMeshIsoCurves::Cut(FDynamicMesh3 & Mesh,TFunctionRef<float (int32)> VertexFn,float IsoValue=0)
```

AST · строки 128–136

```
130 Вызывает Cut(Mesh, VertexFn, [IsoValue](int32, int32, float ValueA, float ValueB) { // Note this is only called on crossing edges, where ValueA != ValueB, so there is no divide-by-zero risk here return (ValueA - IsoValue) / (ValueA - ValueB); }, IsoValue )
```

<a id="sym-639165"></a>

## UE::Geometry::FMeshIsoCurves::Cut::__anon051d7c090102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshIsoCurves.h, строка 131 · function

```
UE::Geometry::FMeshIsoCurves::Cut::__anon051d7c090102(int32, int32, float ValueA, float ValueB)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [IsoValue]
133 Возвращает (ValueA - IsoValue) / (ValueA - ValueB)
```

<a id="sym-639166"></a>

## UE::Geometry::FMeshIsoCurves::SplitCrossingEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshIsoCurves.h, строка 139 · prototype

```
UE_API void UE::Geometry::FMeshIsoCurves::SplitCrossingEdges(FDynamicMesh3 & Mesh,const TArray<float> & VertexValues,TSet<int32> & OnCutEdges,TFunctionRef<float (int32 VIDMin,int32 VIDMax,float ValMin,float ValMax)> EdgeCutFn,float IsoValue)
```

[Разбор связанной реализации](symbols-0637.md#sym-636870)

<a id="sym-639167"></a>

## UE::Geometry::FMeshMirror::FMeshMirror

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshMirror.h, строка 26 · function

```
UE::Geometry::FMeshMirror::FMeshMirror(FDynamicMesh3 * Mesh,FVector3d Origin,FVector3d Normal)
```

AST · строки 26–31

```
27 Инициализирует — : Mesh(Mesh) , PlaneOrigin(Origin) , PlaneNormal(Normal)
30 Пустое тело функции.
```

<a id="sym-639168"></a>

## UE::Geometry::FMeshMirror::~FMeshMirror

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshMirror.h, строка 32 · prototype

```
UE::Geometry::FMeshMirror::~FMeshMirror()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639169"></a>

## UE::Geometry::FMeshMirror::Mirror

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshMirror.h, строка 58 · prototype

```
UE_API void UE::Geometry::FMeshMirror::Mirror(FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636876)

Комментарий исходника

```
Alters the existing mesh to be mirrored across the mirror plane.

@param Progress Object used to cancel the operation early. This leaves the mesh in an undefined state.
```

<a id="sym-639170"></a>

## UE::Geometry::FMeshMirror::MirrorAndAppend

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshMirror.h, строка 65 · prototype

```
UE_API void UE::Geometry::FMeshMirror::MirrorAndAppend(FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636877)

Комментарий исходника

```
Appends a mirrored copy of the mesh to the mesh.

@param Progress Object used to cancel the operation early. This leaves the mesh in an undefined state.
```

<a id="sym-639171"></a>

## UE::Geometry::FMeshPlaneCutFixLayout::~FMeshPlaneCutFixLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 30 · prototype

```
UE::Geometry::FMeshPlaneCutFixLayout::~FMeshPlaneCutFixLayout()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639172"></a>

## UE::Geometry::FMeshPlaneCut::FMeshPlaneCut

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 124 · function

```
UE::Geometry::FMeshPlaneCut::FMeshPlaneCut(FDynamicMesh3 * Mesh,FVector3d Origin,FVector3d Normal)
```

AST · строки 124–126

```
124 Инициализирует — : Mesh(Mesh), PlaneOrigin(Origin), PlaneNormal(Normal)
125 Пустое тело функции.
```

<a id="sym-639173"></a>

## UE::Geometry::FMeshPlaneCut::~FMeshPlaneCut

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 130 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FMeshPlaneCut::~FMeshPlaneCut()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639174"></a>

## UE::Geometry::FMeshPlaneCut::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 136 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EOperationValidationResult UE::Geometry::FMeshPlaneCut::Validate()
```

AST · строки 136–140

```
139 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639175"></a>

## UE::Geometry::FMeshPlaneCut::Cut

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 147 · prototype

```
UE_API bool UE::Geometry::FMeshPlaneCut::Cut()
```

[Разбор связанной реализации](symbols-0637.md#sym-636891)

Комментарий исходника

```
Compute the plane cut by splitting mesh edges that cross the cut plane, and then deleting any triangles
on the positive side of the cutting plane.
@return true if operation succeeds
```

<a id="sym-639176"></a>

## UE::Geometry::FMeshPlaneCut::CutWithoutDelete

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 159 · prototype

```
UE_API bool UE::Geometry::FMeshPlaneCut::CutWithoutDelete(bool bSplitVerticesAtPlane,float OffsetSeparatedPortion=0.0f,TDynamicMeshScalarTriangleAttribute<int> * TriLabels=nullptr,int NewLabelStartID=0,bool bAddBoundariesFirstHalf=true,bool bAddBoundariesSecondHalf=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636890)

Комментарий исходника

```
Compute the plane cut by splitting mesh edges that cross the cut plane, but not deleting triangles on positive side.
@param bSplitVerticesAtPlane if true, vertices on cutting plane are split into multiple vertices
@param OffsetSeparatedPortion positive side of cut mesh is offset by this distance along plane normal
@param TriLabels optional per-triangle integer labels
@param NewLabelStartID starting new label value
@param bAddBoundariesFirstHalf add open boundaries on "first" half to OpenBoundaries list (default true)
@param bAddBoundariesSecondHalf add open boundaries on "second" half to OpenBoundaries list (default true)
@return true if operation succeeds
```

<a id="sym-639177"></a>

## UE::Geometry::FMeshPlaneCut::SplitEdgesOnly

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 169 · function

```
bool UE::Geometry::FMeshPlaneCut::SplitEdgesOnly(bool bAssignNewGroups,TSet<int32> * OptionalTriangleSelection)
```

Возвращает результат SplitEdgesOnlyHelper с аргументами bAssignNewGroups, OptionalTriangleSelection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает SplitEdgesOnlyHelper(bAssignNewGroups, OptionalTriangleSelection, false)
```

<a id="sym-639178"></a>

## UE::Geometry::FMeshPlaneCut::SplitEdgesOnly

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 175 · function

```
bool UE::Geometry::FMeshPlaneCut::SplitEdgesOnly(bool bAssignNewGroups)
```

Возвращает результат SplitEdgesOnlyHelper с аргументами bAssignNewGroups, nullptr, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает SplitEdgesOnlyHelper(bAssignNewGroups, nullptr, true)
```

<a id="sym-639179"></a>

## UE::Geometry::FMeshPlaneCut::SimpleHoleFill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 183 · prototype

```
UE_API bool UE::Geometry::FMeshPlaneCut::SimpleHoleFill(int ConstantGroupID=-1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636899)

Комментарий исходника

```
Fill cut loops with FSimpleHoleFiller
```

<a id="sym-639180"></a>

## UE::Geometry::FMeshPlaneCut::MinimalHoleFill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 185 · prototype

```
UE_API bool UE::Geometry::FMeshPlaneCut::MinimalHoleFill(int ConstantGroupID=-1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636900)

<a id="sym-639181"></a>

## UE::Geometry::FMeshPlaneCut::HoleFill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 190 · prototype

```
UE_API bool UE::Geometry::FMeshPlaneCut::HoleFill(TFunction<TArray<FIndex3i> (const FGeneralPolygon2d &)> PlanarTriangulationFunc,bool bFillSpans,int ConstantGroupID=-1,int MaterialID=-1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636901)

Комментарий исходника

```
Fill cut loops with FPlanarHoleFiller, using a caller-provided triangulation function
```

<a id="sym-639182"></a>

## UE::Geometry::FMeshPlaneCut::TransferTriangleLabelsToHoleFillTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 193 · prototype

```
UE_API void UE::Geometry::FMeshPlaneCut::TransferTriangleLabelsToHoleFillTriangles(TDynamicMeshScalarTriangleAttribute<int> * TriLabels)
```

[Разбор связанной реализации](symbols-0637.md#sym-636902)

<a id="sym-639183"></a>

## UE::Geometry::FMeshPlaneCut::CollapseDegenerateEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 198 · prototype

```
UE_API void UE::Geometry::FMeshPlaneCut::CollapseDegenerateEdges(const TSet<int> & OnCutEdges,const TSet<int> & ZeroEdges)
```

Реализация для этой записи пока не установлена.

<a id="sym-639184"></a>

## UE::Geometry::FMeshPlaneCut::CollapseDegenerateEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 205 · prototype

```
UE_API void UE::Geometry::FMeshPlaneCut::CollapseDegenerateEdges(TSet<int> & Edges,bool bRemoveAllDegenerateFromInputSet,TSet<int> * TriangleSelection=nullptr)
```

Комментарий исходника

```
Collapse degenerate edges
@param Edges									Edges to consider for collapse; will updated by removing edges at they are collapsed
@param bRemoveAllDegenerateFromInputSet			Whether we should also check whether the neighbor edges removed by collapse were also in the set
(typically this is not needed, and has additional cost)
@param TriangleSelection						Optional set tracking an active selection. Any triangles removed by collapse will also be removed from the set.
```

<a id="sym-639185"></a>

## UE::Geometry::FMeshPlaneCut::SplitCrossingEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 207 · prototype

```
UE_API void UE::Geometry::FMeshPlaneCut::SplitCrossingEdges(TArray<double> & Signs,TSet<int> & ZeroEdges,TSet<int> & OnCutEdges,bool bDeleteTrisOnPlane=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636889)

<a id="sym-639186"></a>

## UE::Geometry::FMeshPlaneCut::SplitCrossingEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 208 · prototype

```
UE_API void UE::Geometry::FMeshPlaneCut::SplitCrossingEdges(TArray<double> & Signs,TSet<int> & ZeroEdges,TSet<int> & OnCutEdges,TSet<int> & OnSplitEdges,bool bDeleteTrisOnPlane=true)
```

[Разбор связанной реализации](symbols-0637.md#sym-636888)

<a id="sym-639187"></a>

## UE::Geometry::FMeshPlaneCut::SplitCrossingEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 209 · prototype

```
UE_API void UE::Geometry::FMeshPlaneCut::SplitCrossingEdges(bool bDeleteTrisOnPlane,TArray<double> & Signs,TSet<int> & AlreadyOnPlaneEdges,TSet<int32> & CutPlaneEdges,TSet<int> * SplitEdges=nullptr,TSet<int> * OnPlaneVertices=nullptr,TSet<int> * TriangleSelection=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-639188"></a>

## UE::Geometry::FMeshPlaneCut::ExtractBoundaryLoops

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 212 · prototype

```
UE_API bool UE::Geometry::FMeshPlaneCut::ExtractBoundaryLoops(const TSet<int> & OnCutEdges,const TSet<int> & ZeroEdges,FMeshPlaneCut::FOpenBoundary & Boundary)
```

[Разбор связанной реализации](symbols-0637.md#sym-636895)

<a id="sym-639189"></a>

## UE::Geometry::FMeshPlaneCut::ComputeVertexSignedDistances

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 221 · prototype

```
UE_API void UE::Geometry::FMeshPlaneCut::ComputeVertexSignedDistances(TArray<double> & Signs,double InvalidDist)
```

[Разбор связанной реализации](symbols-0637.md#sym-636884)

Комментарий исходника

```
Helper to compute signed distances from the cutting plane for all vertices of the mesh.  Value at Invalid Vertex IDs will be set to InvalidDist.
```

<a id="sym-639190"></a>

## UE::Geometry::FMeshPlaneCut::SplitEdgesOnlyHelper

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshPlaneCut.h, строка 223 · prototype

```
UE_API bool UE::Geometry::FMeshPlaneCut::SplitEdgesOnlyHelper(bool bAssignNewGroups,TSet<int32> * OptionalTriangleSelection,bool bAddDeprecatedResultSeedTriangles)
```

[Разбор связанной реализации](symbols-0637.md#sym-636892)

<a id="sym-639191"></a>

## UE::Geometry::FMeshProjectionHull::FMeshProjectionHull

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshProjectionHull.h, строка 66 · function

```
UE::Geometry::FMeshProjectionHull::FMeshProjectionHull(const FDynamicMesh3 * MeshIn)
```

Выполняет присваивание Mesh из MeshIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в Mesh значение MeshIn
```

<a id="sym-639192"></a>

## UE::Geometry::FMeshProjectionHull::Compute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshProjectionHull.h, строка 75 · prototype

```
UE_API bool UE::Geometry::FMeshProjectionHull::Compute()
```

[Разбор связанной реализации](symbols-0637.md#sym-636903)

Комментарий исходника

```
Calculate output 2D Convex Polygon and Swept-Polygon 3D Mesh for vertices of input Mesh
@return true on success
```

<a id="sym-639193"></a>

## UE::Geometry::FMeshProjectionHull::ComputeWith3DHullSide

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshProjectionHull.h, строка 80 · prototype

```
UE_API bool UE::Geometry::FMeshProjectionHull::ComputeWith3DHullSide(FFrame3d CenterFrame,double ExtrudeLength)
```

[Разбор связанной реализации](symbols-0637.md#sym-636904)

Комментарий исходника

```
Helper to compute the 3D hull when Keep3DHullSide is not None; called by Compute after the 2D projection hull is computed
```

<a id="sym-639194"></a>

## UE::Geometry::FMeshRegionOperator::FMeshRegionOperator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 49 · function

```
UE::Geometry::FMeshRegionOperator::FMeshRegionOperator(FDynamicMesh3 * Base,const TArrayView<const int> & RegionTris,TFunctionRef<void (FDynamicSubmesh3 &)> ConfigSubmeshFunc)
```

AST · строки 49–56

```
49 Инициализирует — : BaseMesh(Base)
51 Вызывает check(Base)
52 Вызывает ConfigSubmeshFunc(Region)
53 Вызывает Region.Compute(Base, RegionTris)
55 Вызывает CurrentBaseTris.Append(RegionTris.GetData(), RegionTris.Num())
```

<a id="sym-639195"></a>

## UE::Geometry::FMeshRegionOperator::FMeshRegionOperator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 58 · function

```
UE::Geometry::FMeshRegionOperator::FMeshRegionOperator(FDynamicMesh3 * Base,const TArrayView<const int> & RegionTris)
```

AST · строки 58–64

```
58 Инициализирует — : BaseMesh(Base)
60 Вызывает check(Base)
61 Вызывает Region.Compute(Base, RegionTris)
63 Вызывает CurrentBaseTris.Append(RegionTris.GetData(), RegionTris.Num())
```

<a id="sym-639196"></a>

## UE::Geometry::FMeshRegionOperator::CurrentBaseTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 69 · function

```
const TArray<int> & UE::Geometry::FMeshRegionOperator::CurrentBaseTriangles() const
```

Границы Ctags · строки 69–72

```
71 Возвращает CurrentBaseTris
```

<a id="sym-639197"></a>

## UE::Geometry::FMeshRegionOperator::CurrentBaseInteriorVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 77 · function

```
TSet<int> UE::Geometry::FMeshRegionOperator::CurrentBaseInteriorVertices() const
```

AST · строки 77–98

```
79 Объявляет — TSet<int> verts;
80 Объявляет — const TSet<int>& borderv = Region.GetBaseBorderVertices();
81 Перебор — for (int tid : CurrentBaseTris)
83   Объявляет — FIndex3i tv = BaseMesh->GetTriangle(tid);
84   Если (borderv.Contains(tv.A) == false)
86     Вызывает verts.Add(tv.A)
88   Если (borderv.Contains(tv.B) == false)
90     Вызывает verts.Add(tv.B)
92   Если (borderv.Contains(tv.C) == false)
94     Вызывает verts.Add(tv.C)
97 Возвращает verts
```

<a id="sym-639198"></a>

## UE::Geometry::FMeshRegionOperator::RepairPossibleNonManifoldEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 114 · function

```
void UE::Geometry::FMeshRegionOperator::RepairPossibleNonManifoldEdges()
```

AST · строки 114–157

```
119 Объявляет — int NE = Region.GetSubmesh().MaxEdgeID();
120 Объявляет — TArray<int> split_edges;
121 Цикл — for (int eid = 0; eid < NE; ++eid)
123   Если (Region.GetSubmesh().IsEdge(eid) == false)
125     Переходит к следующей итерации — continue;
127   Если (Region.GetSubmesh().IsBoundaryEdge(eid))
129     Переходит к следующей итерации — continue;
131   Объявляет — FIndex2i edgev = Region.GetSubmesh().GetEdgeV(eid);
132   Если (Region.GetSubmesh().IsBoundaryVertex(edgev.A) && Region.GetSubmesh().IsBoundaryVertex(edgev.B))
136     Объявляет — int base_a = Region.MapVertexToBaseMesh(edgev.A);
137     Объявляет — int base_b = Region.MapVertexToBaseMesh(edgev.B);
138     Если (base_a != FDynamicMesh3::InvalidID && base_b != FDynamicMesh3::InvalidID)
141       Вызывает ensure(BaseMesh->IsVertex(base_a) && BaseMesh->IsVertex(base_b))
142       Объявляет — int base_eid = Region.GetBaseMesh()->FindEdge(base_a, base_b);
143       Если (base_eid != FDynamicMesh3::InvalidID)
145         Вызывает split_edges.Add(eid)
152 Цикл — for (int i = 0; i < split_edges.Num(); ++i)
154   Объявляет — DynamicMeshInfo::FEdgeSplitInfo split_info;
155   Вызывает Region.GetSubmesh().SplitEdge(split_edges[i], split_info)
```

<a id="sym-639199"></a>

## UE::Geometry::FMeshRegionOperator::SetSubmeshGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 163 · function

```
void UE::Geometry::FMeshRegionOperator::SetSubmeshGroupID(int GID)
```

AST · строки 163–166

```
165 Вызывает FaceGroupUtil::SetGroupID(Region.GetSubmesh(), GID)
```

<a id="sym-639200"></a>

## UE::Geometry::FMeshRegionOperator::BackPropropagate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 178 · function

```
bool UE::Geometry::FMeshRegionOperator::BackPropropagate(bool bAllowSubmeshRepairs=true)
```

AST · строки 178–225

```
180 Если (bAllowSubmeshRepairs)
182   Вызывает RepairPossibleNonManifoldEdges()
186 Объявляет — FDynamicMeshEditor Editor(BaseMesh);
187 Вызывает Editor.RemoveTriangles(CurrentBaseTris, true)
190 Объявляет — TArray<int> new_tris;
191 Вызывает new_tris.Reserve(Region.GetSubmesh().TriangleCount())
192 Объявляет — bool bOK = Editor.ReinsertSubmesh(Region, ReinsertSubToBaseMapV, &new_tris, ReinsertDuplicateTriBehavior);
195 Объявляет — int NT = Region.GetSubmesh().MaxTriangleID();
196 Вызывает ReinsertSubToBaseMapT.Initialize(NT, Region.GetSubmesh().TriangleCount())
197 Объявляет — int nti = 0;
198 Объявляет — bool bHasInvalid = false;
199 Цикл — for (int ti = 0; ti < NT; ++ti)
201   Если (Region.GetSubmesh().IsTriangle(ti) == false)
203     Переходит к следующей итерации — continue;
205   Объявляет — int new_tri = new_tris[nti++];
207   Если (!bAllowSubmeshRepairs && !ensure(new_tri != -2))
209     Записывает в bHasInvalid значение true
210     Переходит к следующей итерации — continue;
212   Вызывает ReinsertSubToBaseMapT.Set(ti, new_tri)
215 Если (bHasInvalid)
217   Вызывает new_tris.SetNum(Algo::RemoveIf(new_tris, [](int id) { return id == -2; }))
221 Вызывает checkSlow(IndexUtil::ArrayCheck(new_tris, [this](int TID) {return BaseMesh->IsTriangle(TID); }))
223 Записывает в CurrentBaseTris значение new_tris
224 Возвращает bOK
```

<a id="sym-639201"></a>

## UE::Geometry::FMeshRegionOperator::BackPropropagate::__anon298b5a360102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 217 · function

```
UE::Geometry::FMeshRegionOperator::BackPropropagate::__anon298b5a360102(int id)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает id == -2
```

<a id="sym-639202"></a>

## UE::Geometry::FMeshRegionOperator::BackPropropagate::__anon298b5a360202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 221 · function

```
UE::Geometry::FMeshRegionOperator::BackPropropagate::__anon298b5a360202(int TID)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this]
221 Возвращает BaseMesh->IsTriangle(TID)
```

<a id="sym-639203"></a>

## UE::Geometry::FMeshRegionOperator::BackPropropagateVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshRegionOperator.h, строка 232 · function

```
bool UE::Geometry::FMeshRegionOperator::BackPropropagateVertices(bool bRecomputeBoundaryNormals=false)
```

AST · строки 232–255

```
234 Объявляет — bool bNormals = (Region.GetSubmesh().HasVertexNormals() && Region.GetBaseMesh()->HasVertexNormals());
235 Перебор — for (int subvid : Region.GetSubmesh().VertexIndicesItr())
236   Объявляет — int basevid = Region.MapVertexToBaseMesh(subvid);
237   Объявляет — FVector3d v = Region.GetSubmesh().GetVertex(subvid);
238   Вызывает BaseMesh->SetVertex(basevid, v)
239   Если (bNormals)
241     Вызывает BaseMesh->SetVertexNormal(basevid, (FVector3f)Region.GetSubmesh().GetVertexNormal(subvid))
245 Если (bRecomputeBoundaryNormals)
247   Перебор — for (int basevid : Region.GetBaseBorderVertices())
249     Объявляет — FVector3d n = FMeshNormals::ComputeVertexNormal(*BaseMesh, basevid);
250     Вызывает BaseMesh->SetVertexNormal(basevid, (FVector3f)n)
254 Возвращает true
```

<a id="sym-639204"></a>

## UE::Geometry::FMeshResolveTJunctions::FMeshResolveTJunctions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshResolveTJunctions.h, строка 64 · function

```
UE::Geometry::FMeshResolveTJunctions::FMeshResolveTJunctions(FDynamicMesh3 * MeshIn)
```

AST · строки 64–66

```
64 Инициализирует — : Mesh(MeshIn)
65 Пустое тело функции.
```

<a id="sym-639205"></a>

## UE::Geometry::FMeshResolveTJunctions::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshResolveTJunctions.h, строка 72 · prototype

```
UE_API bool UE::Geometry::FMeshResolveTJunctions::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636906)

Комментарий исходника

```
Run the resolve operation and modify .Mesh
@return true if the algorithm succeeds
```

<a id="sym-639206"></a>

## UE::Geometry::FMeshSnapOpenBoundaries::FMeshSnapOpenBoundaries

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshResolveTJunctions.h, строка 112 · function

```
UE::Geometry::FMeshSnapOpenBoundaries::FMeshSnapOpenBoundaries(FDynamicMesh3 * MeshIn)
```

AST · строки 112–114

```
112 Инициализирует — : Mesh(MeshIn)
113 Пустое тело функции.
```

<a id="sym-639207"></a>

## UE::Geometry::FMeshSnapOpenBoundaries::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MeshResolveTJunctions.h, строка 120 · prototype

```
bool UE::Geometry::FMeshSnapOpenBoundaries::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636907)

Комментарий исходника

```
Run the resolve operation and modify .Mesh
@return true if the algorithm succeeds
```

<a id="sym-639208"></a>

## UE::Geometry::FMinimalHoleFiller::FMinimalHoleFiller

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 33 · function

```
UE::Geometry::FMinimalHoleFiller::FMinimalHoleFiller(FDynamicMesh3 * InMesh,FEdgeLoop InFillLoop)
```

AST · строки 33–37

```
33 Инициализирует — : Mesh(InMesh), FillLoop(InFillLoop), FillMesh(nullptr)
37 Пустое тело функции.
```

<a id="sym-639209"></a>

## UE::Geometry::FMinimalHoleFiller::Fill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 39 · prototype

```
UE_API bool UE::Geometry::FMinimalHoleFiller::Fill(int32 GroupID=-1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636931)

<a id="sym-639210"></a>

## UE::Geometry::FMinimalHoleFiller::AddAllEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 61 · prototype

```
UE_API void UE::Geometry::FMinimalHoleFiller::AddAllEdges(int EdgeID,TSet<int> & EdgeSet)
```

[Разбор связанной реализации](symbols-0637.md#sym-636927)

<a id="sym-639211"></a>

## UE::Geometry::FMinimalHoleFiller::AspectMetric

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 63 · prototype

```
UE_API double UE::Geometry::FMinimalHoleFiller::AspectMetric(int eid)
```

[Разбор связанной реализации](symbols-0637.md#sym-636917)

<a id="sym-639212"></a>

## UE::Geometry::FMinimalHoleFiller::GetTriAspect

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 64 · prototype

```
UE_API double UE::Geometry::FMinimalHoleFiller::GetTriAspect(const FDynamicMesh3 & mesh,FIndex3i & tri)
```

[Разбор связанной реализации](symbols-0637.md#sym-636923)

<a id="sym-639213"></a>

## UE::Geometry::FMinimalHoleFiller::UpdateCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 66 · prototype

```
UE_API void UE::Geometry::FMinimalHoleFiller::UpdateCurvature(int vid)
```

[Разбор связанной реализации](symbols-0637.md#sym-636919)

<a id="sym-639214"></a>

## UE::Geometry::FMinimalHoleFiller::CurvatureMetricCached

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 67 · prototype

```
UE_API double UE::Geometry::FMinimalHoleFiller::CurvatureMetricCached(int a,int b,int c,int d)
```

[Разбор связанной реализации](symbols-0637.md#sym-636920)

<a id="sym-639215"></a>

## UE::Geometry::FMinimalHoleFiller::CurvatureMetricEval

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 68 · prototype

```
UE_API double UE::Geometry::FMinimalHoleFiller::CurvatureMetricEval(int a,int b,int c,int d)
```

[Разбор связанной реализации](symbols-0637.md#sym-636921)

<a id="sym-639216"></a>

## UE::Geometry::FMinimalHoleFiller::ComputeGaussCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 69 · prototype

```
UE_API double UE::Geometry::FMinimalHoleFiller::ComputeGaussCurvature(int vid)
```

[Разбор связанной реализации](symbols-0637.md#sym-636922)

<a id="sym-639217"></a>

## UE::Geometry::FMinimalHoleFiller::CollapseToMinimal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 72 · prototype

```
UE_API void UE::Geometry::FMinimalHoleFiller::CollapseToMinimal()
```

[Разбор связанной реализации](symbols-0637.md#sym-636926)

Комментарий исходника

```
Steps in Fill:
```

<a id="sym-639218"></a>

## UE::Geometry::FMinimalHoleFiller::RemoveRemainingInteriorVerts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 73 · prototype

```
UE_API void UE::Geometry::FMinimalHoleFiller::RemoveRemainingInteriorVerts()
```

[Разбор связанной реализации](symbols-0637.md#sym-636918)

<a id="sym-639219"></a>

## UE::Geometry::FMinimalHoleFiller::FlipToFlatter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 74 · prototype

```
UE_API void UE::Geometry::FMinimalHoleFiller::FlipToFlatter()
```

[Разбор связанной реализации](symbols-0637.md#sym-636928)

<a id="sym-639220"></a>

## UE::Geometry::FMinimalHoleFiller::FlipToMinimizeCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 75 · prototype

```
UE_API void UE::Geometry::FMinimalHoleFiller::FlipToMinimizeCurvature()
```

[Разбор связанной реализации](symbols-0637.md#sym-636929)

<a id="sym-639221"></a>

## UE::Geometry::FMinimalHoleFiller::FlipToImproveAspectRatios

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/MinimalHoleFiller.h, строка 76 · prototype

```
UE_API void UE::Geometry::FMinimalHoleFiller::FlipToImproveAspectRatios()
```

[Разбор связанной реализации](symbols-0637.md#sym-636930)

<a id="sym-639222"></a>

## UE::Geometry::FOffsetMeshRegionFixLayout::~FOffsetMeshRegionFixLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 27 · prototype

```
UE::Geometry::FOffsetMeshRegionFixLayout::~FOffsetMeshRegionFixLayout()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639223"></a>

## UE::Geometry::FOffsetMeshRegion::__anonfec8d2910102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 75 · function

```
UE::Geometry::FOffsetMeshRegion::__anonfec8d2910102(const FVector3d& Position, const FVector3d& VertexVector, int Vid)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
76 Возвращает Position + this->DefaultOffsetDistance * (FVector3d)VertexVector
```

<a id="sym-639224"></a>

## UE::Geometry::FOffsetMeshRegion::__anonfec8d2910202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 93 · function

```
UE::Geometry::FOffsetMeshRegion::__anonfec8d2910202(int32 Eid1, int32 Eid2)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [this]
93 Возвращает EdgesSeparateSameGroupsAndAreColinearAtBorder(Mesh, Eid1, Eid2, true)
```

<a id="sym-639225"></a>

## UE::Geometry::FOffsetMeshRegion::FOffsetMeshRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 227 · prototype

```
UE_API UE::Geometry::FOffsetMeshRegion::FOffsetMeshRegion(FDynamicMesh3 * mesh)
```

[Разбор связанной реализации](symbols-0637.md#sym-636934)

<a id="sym-639226"></a>

## UE::Geometry::FOffsetMeshRegion::~FOffsetMeshRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 229 · prototype

```
UE::Geometry::FOffsetMeshRegion::~FOffsetMeshRegion()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639227"></a>

## UE::Geometry::FOffsetMeshRegion::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 235 · function

```
EOperationValidationResult UE::Geometry::FOffsetMeshRegion::Validate()
```

AST · строки 235–242

```
241 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639228"></a>

## UE::Geometry::FOffsetMeshRegion::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 249 · prototype

```
UE_API bool UE::Geometry::FOffsetMeshRegion::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636935)

Комментарий исходника

```
Apply the Offset operation to the input mesh.
@return true if the algorithm succeeds
```

<a id="sym-639229"></a>

## UE::Geometry::FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 252 · prototype

```
UE_API bool UE::Geometry::FOffsetMeshRegion::EdgesSeparateSameGroupsAndAreColinearAtBorder(FDynamicMesh3 * Mesh,int32 Eid1,int32 Eid2,bool bCheckColinearityAtBorder)
```

[Разбор связанной реализации](symbols-0637.md#sym-636951)

Комментарий исходника

```
The default function used for LoopEdgesShouldHaveSameGroup.
```

<a id="sym-639230"></a>

## UE::Geometry::FOffsetMeshRegion::ApplyOffset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 256 · prototype

```
UE_API bool UE::Geometry::FOffsetMeshRegion::ApplyOffset(FOffsetInfo & Region)
```

[Разбор связанной реализации](symbols-0637.md#sym-636948)

<a id="sym-639231"></a>

## UE::Geometry::FOffsetMeshRegion::ApplyOffset_Legacy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 258 · prototype

```
UE_API bool UE::Geometry::FOffsetMeshRegion::ApplyOffset_Legacy(FOffsetInfo & Region)
```

[Разбор связанной реализации](symbols-0637.md#sym-636950)

<a id="sym-639232"></a>

## UE::Geometry::FOffsetMeshRegion::ApplyOffset_Version1

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/OffsetMeshRegion.h, строка 259 · prototype

```
UE_API bool UE::Geometry::FOffsetMeshRegion::ApplyOffset_Version1(FOffsetInfo & Region)
```

[Разбор связанной реализации](symbols-0637.md#sym-636949)

<a id="sym-639233"></a>

## UE::Geometry::FPNTriangles::FPNTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PNTriangles.h, строка 54 · function

```
UE::Geometry::FPNTriangles::FPNTriangles(FDynamicMesh3 * Mesh)
```

AST · строки 54–56

```
54 Инициализирует — : Mesh(Mesh)
55 Пустое тело функции.
```

<a id="sym-639234"></a>

## UE::Geometry::FPNTriangles::~FPNTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PNTriangles.h, строка 58 · prototype

```
UE::Geometry::FPNTriangles::~FPNTriangles()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639235"></a>

## UE::Geometry::FPNTriangles::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PNTriangles.h, строка 63 · function

```
EOperationValidationResult UE::Geometry::FPNTriangles::Validate()
```

AST · строки 63–71

```
65 Если (TessellationLevel < 0 || Mesh == nullptr)
67   Возвращает EOperationValidationResult::Failed_UnknownReason
70 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639236"></a>

## UE::Geometry::FPNTriangles::Compute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PNTriangles.h, строка 77 · prototype

```
UE_API bool UE::Geometry::FPNTriangles::Compute()
```

[Разбор связанной реализации](symbols-0637.md#sym-636960)

Комментарий исходника

```
Generate PN Triangles geometry and optionally compute quadratically varying normals.
@return true if the algorithm succeeds, false if it failed or was canceled by the user.
```

<a id="sym-639237"></a>

## UE::Geometry::FPlanarFlipsOptimization::FPlanarFlipsOptimization

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PlanarFlipsOptimization.h, строка 26 · function

```
UE::Geometry::FPlanarFlipsOptimization::FPlanarFlipsOptimization(FDynamicMesh3 * MeshIn,int32 NumPassesIn=1,double PlanarDotThreshIn=0.99)
```

AST · строки 26–31

```
27 Инициализирует — : Mesh(MeshIn) , NumPasses(NumPassesIn) , PlanarDotThresh(PlanarDotThreshIn)
30 Пустое тело функции.
```

<a id="sym-639238"></a>

## UE::Geometry::FPlanarFlipsOptimization::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PlanarFlipsOptimization.h, строка 41 · prototype

```
UE_API void UE::Geometry::FPlanarFlipsOptimization::Apply()
```

[Разбор связанной реализации](symbols-0637.md#sym-636963)

Комментарий исходника

```
Apply the operation to the mesh.
```

<a id="sym-639239"></a>

## UE::Geometry::FPlanarFlipsOptimization::ApplySinglePass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PlanarFlipsOptimization.h, строка 44 · prototype

```
UE_API void UE::Geometry::FPlanarFlipsOptimization::ApplySinglePass()
```

[Разбор связанной реализации](symbols-0637.md#sym-636964)

<a id="sym-639240"></a>

## UE::Geometry::FPlanarHoleFiller::FPlanarHoleFiller

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PlanarHoleFiller.h, строка 50 · function

```
UE::Geometry::FPlanarHoleFiller::FPlanarHoleFiller(FDynamicMesh3 * Mesh,const TArray<TArray<int>> * VertexLoops,TFunction<TArray<FIndex3i> (const FGeneralPolygon2d &)> PlanarTriangulationFunc,FVector3d PlaneOrigin,FVector3d PlaneNormal)
```

AST · строки 50–53

```
51 Инициализирует — : Mesh(Mesh), VertexLoops(VertexLoops), PlanarTriangulationFunc(PlanarTriangulationFunc), PlaneOrigin(PlaneOrigin), PlaneNormal(PlaneNormal)
52 Пустое тело функции.
```

<a id="sym-639241"></a>

## UE::Geometry::FPlanarHoleFiller::~FPlanarHoleFiller

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PlanarHoleFiller.h, строка 54 · prototype

```
UE::Geometry::FPlanarHoleFiller::~FPlanarHoleFiller()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639242"></a>

## UE::Geometry::FPlanarHoleFiller::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PlanarHoleFiller.h, строка 60 · function

```
EOperationValidationResult UE::Geometry::FPlanarHoleFiller::Validate()
```

AST · строки 60–65

```
64 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639243"></a>

## UE::Geometry::FPlanarHoleFiller::Fill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PlanarHoleFiller.h, строка 67 · prototype

```
UE_API bool UE::Geometry::FPlanarHoleFiller::Fill(int GroupID=-1)
```

[Разбор связанной реализации](symbols-0637.md#sym-636966)

<a id="sym-639244"></a>

## UE::Geometry::ComputeInsetLineSegmentsFromEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyEditingEdgeUtil.h, строка 25 · prototype

```
void UE::Geometry::ComputeInsetLineSegmentsFromEdges(const FDynamicMesh3 & Mesh,const TArray<int32> & EdgeList,double InsetDistance,TArray<FLine3d> & InsetLinesOut)
```

[Разбор связанной реализации](symbols-0637.md#sym-636967)

Комментарий исходника

```
For each edge in EdgeList, compute a line segment offset from the original edge by
distance InsetDistance. Assumes that each Edge is a boundary edge and so Triangle0
of that edge defines "inside" direction.
```

<a id="sym-639245"></a>

## UE::Geometry::SolveInsetVertexPositionsFromInsetLines

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyEditingEdgeUtil.h, строка 38 · prototype

```
void UE::Geometry::SolveInsetVertexPositionsFromInsetLines(const FDynamicMesh3 & Mesh,const TArray<FLine3d> & InsetEdgeLines,const TArray<int32> & VertexIDs,TArray<FVector3d> & VertexPositionsOut,bool bIsLoop)
```

[Разбор связанной реализации](symbols-0637.md#sym-636969)

Комментарий исходника

```
For each vertex in VertexIDs, compute inset position based on list of precomputed
inset lines and store in VertexPositionsOut. Assumption is that each vertex position 
was at the intersection point of the pre-inset lines, ie sequential edge-line-pairs
determine each sequential vertex position
@param bIsLoop if true, vertex list is treated as a loop, otherwise as an open span
```

<a id="sym-639246"></a>

## UE::Geometry::SolveInsetVertexPositionFromLinePair

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyEditingEdgeUtil.h, строка 51 · prototype

```
FVector3d UE::Geometry::SolveInsetVertexPositionFromLinePair(const FVector3d & Position,const FLine3d & InsetEdgeLine1,const FLine3d & InsetEdgeLine2)
```

[Разбор связанной реализации](symbols-0637.md#sym-636968)

Комментарий исходника

```
Solve for a new inset position by finding the intersection point
a pair of inset-lines (or handle parallel-lines case). Assumption
is that Position is the location of the initial vertex on the
pre-inset edge-line-pair, ie at their intersection point.
```

<a id="sym-639247"></a>

## UE::Geometry::ComputeNewGroupIDsAlongEdgeLoop

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyEditingEdgeUtil.h, строка 70 · prototype

```
void UE::Geometry::ComputeNewGroupIDsAlongEdgeLoop(FDynamicMesh3 & Mesh,const TArray<int32> & LoopEdgeIDs,TArray<int32> & NewLoopEdgeGroupIDsOut,TArray<int32> & NewGroupIDsOut,TFunctionRef<bool (int32 Eid1,int32 Eid2)> EdgesShouldHaveSameGroupFunc)
```

[Разбор связанной реализации](symbols-0637.md#sym-636970)

Комментарий исходника

```
Compute a new set of GroupIDs along an edge loop under the assumption that 
the edge loop is about to be split and new geometry introduced. The decision
is based on a provided EdgesShouldHaveSameGroupFunc function which is called
with sequential pairs of edges. For example if this function returns true when 
the GroupIDs are the same on both edges, then this function will create a new
GroupID for each sequential span of non-matching GroupIDs (ie often the "expected" behavior).

@param LoopEdgeIDs the EdgeIDs of the loop
@param NewLoopEdgeGroupIDsOut returned with new GroupID for each input EdgeID, same length as LoopEdgeIDs
@param NewGroupIDsOut list of newly-allocated GroupIDs
@param EdgesShouldHaveSameGroupFunc predicate that determines where new GroupIDs will be allocated
```

<a id="sym-639248"></a>

## UE::Geometry::ComputeArbitraryTrianglePatchUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyEditingUVUtil.h, строка 26 · prototype

```
void UE::Geometry::ComputeArbitraryTrianglePatchUVs(FDynamicMesh3 & Mesh,FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & TriangleSet)
```

[Разбор связанной реализации](symbols-0637.md#sym-636971)

Комментарий исходника

```
Create a new single UV island for the provided TriangleSet in the given Mesh/UVOverlay,
by computing an ExpMap parameterization based on an automatically-detected midpoint of the triangle patch.
The UV scale is determined automatically based on the UV/3D area ratio of triangles adjacent
to the TriangleSet (using a ratio of 1 if the triangles have no neighbours).

@param TriangleSet a list of triangles, must be a single connected component
```

<a id="sym-639249"></a>

## UE::Geometry::ComputeAverageUVScaleRatioAlongVertexPath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyEditingUVUtil.h, строка 43 · prototype

```
double UE::Geometry::ComputeAverageUVScaleRatioAlongVertexPath(const FDynamicMesh3 & Mesh,const FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & VertexPath,double * PathLengthOut=nullptr,double * UVPathLengthOut=nullptr)
```

[Разбор связанной реализации](symbols-0637.md#sym-636973)

Комментарий исходника

```
Compute the total UVLength/MeshLength ratio along the given VertexPath.
Other 3D lengths can then be scaled to comparable UV-space lengths by multiplying by this value.
Edges must exist between the vertices along the path, and loops are not considered.
Each UV edge for a 3D edge is considered, ie if a 3D edge corresponds to 2 UV edges, both are counted,
and if the 3D edge has no UV edges, it is skipped.
@param VertexPath list of vertices which are connected by edges
@param PathLengthOut optional output param for sum of 3D edge lengths along path (arc length)
@param UVPathLengthOut optional output param for sum of UV edge lengths along path
@return UVPathLength / PathLength, or 1.0 if no valid UV edges along the path existed
```

<a id="sym-639250"></a>

## UE::Geometry::ComputeFaceSelectionFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyModeling/PolyModelingFaceUtil.h, строка 28 · prototype

```
FFrame3d UE::Geometry::ComputeFaceSelectionFrame(const FDynamicMesh3 & Mesh,const TArray<int32> & Triangles,bool bIsDefinitelySingleComponent=false)
```

[Разбор связанной реализации](symbols-0637.md#sym-636974)

Комментарий исходника

```
Try to compute a good "Frame" for the selected Triangles of the Mesh.
Only the largest triangle-connected-component of Triangles is considered.
The Frame Z is aligned with the area-weighted average normal of the connected triangles.
Initially the Frame is placed at the area-weighted centroid of the connected triangles.
Rays are cast along Z in both directions, if either hits, the Frame is translated to
the nearer hit.

@param bIsDefinitelySingleComponent if this is known, passing as true will speed up the computation
```

<a id="sym-639251"></a>

## UE::Geometry::ComputeMaterialIDRange

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyModeling/PolyModelingMaterialUtil.h, строка 21 · prototype

```
bool UE::Geometry::ComputeMaterialIDRange(const FDynamicMesh3 & Mesh,FInterval1i & MaterialIDRange)
```

[Разбор связанной реализации](symbols-0637.md#sym-636975)

Комментарий исходника

```
Compute inclusive range [0...N] of MaterialID values currently in use on Mesh (ie range always includes 0)
@return true if MaterialIDs attribute exists (if false, Range is returned as [0,0])
```

<a id="sym-639252"></a>

## UE::Geometry::ComputeMaterialIDsForVertexPath

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolyModeling/PolyModelingMaterialUtil.h, строка 35 · prototype

```
bool UE::Geometry::ComputeMaterialIDsForVertexPath(const FDynamicMesh3 & Mesh,const TArray<int32> & VertexPath,bool bIsLoop,TArray<int32> & EdgeMaterialIDsOut,int32 FallbackMaterialID=0)
```

[Разбор связанной реализации](symbols-0637.md#sym-636976)

Комментарий исходника

```
Compute a MaterialID for each edge along the VertexPath based on the MaterialID of adjacent triangles. 
Currently, for each Edge, EdgeTriangle.A is used.
@param VertexPath list of sequential vertices that are connected by mesh edges
@param bIsLoop is the path a loop? 
@param EdgeMaterialIDsOut returned list of per-edge Material ID. Length is VertexPath.Num-1 for open paths and VertexPath.Num for loops
@param FallbackMaterialID default MaterialID to use if no Material attribute exists or no edge is found
@return true if MaterialIDs attribute exists
```

<a id="sym-639253"></a>

## UE::Geometry::FPolygroupRemeshFixLayout::~FPolygroupRemeshFixLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolygroupRemesh.h, строка 32 · prototype

```
UE::Geometry::FPolygroupRemeshFixLayout::~FPolygroupRemeshFixLayout()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639254"></a>

## UE::Geometry::FPolygroupRemesh::FPolygroupRemesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolygroupRemesh.h, строка 65 · function

```
UE::Geometry::FPolygroupRemesh::FPolygroupRemesh(FDynamicMesh3 * Mesh,const FGroupTopology * Topology,TFunction<TArray<FIndex3i> (const FGeneralPolygon2d &)> PlanarTriangulationFunc)
```

AST · строки 65–69

```
66 Инициализирует — : Mesh{ Mesh }, Topology(Topology), PlanarTriangulationFunc(PlanarTriangulationFunc)
68 Вызывает check(Mesh != nullptr && Topology != nullptr)
```

<a id="sym-639255"></a>

## UE::Geometry::FPolygroupRemesh::~FPolygroupRemesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolygroupRemesh.h, строка 71 · prototype

```
UE::Geometry::FPolygroupRemesh::~FPolygroupRemesh()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639256"></a>

## UE::Geometry::FPolygroupRemesh::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolygroupRemesh.h, строка 76 · function

```
EOperationValidationResult UE::Geometry::FPolygroupRemesh::Validate()
```

AST · строки 76–80

```
79 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639257"></a>

## UE::Geometry::FPolygroupRemesh::Compute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolygroupRemesh.h, строка 87 · prototype

```
UE_API bool UE::Geometry::FPolygroupRemesh::Compute()
```

[Разбор связанной реализации](symbols-0637.md#sym-636977)

Комментарий исходника

```
Compute the plane cut by splitting mesh edges that cross the cut plane, and then deleting any triangles
on the positive side of the cutting plane.
@return true if operation succeeds
```

<a id="sym-639258"></a>

## UE::Geometry::FPolygroupRemesh::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/PolygroupRemesh.h, строка 91 · function

```
bool UE::Geometry::FPolygroupRemesh::Cancelled()
```

AST · строки 91–94

```
93 Возвращает (Progress == nullptr) ? false : Progress->Cancelled()
```

<a id="sym-639259"></a>

## UE::Geometry::ComputeNormalsForQuadPatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/QuadGridPatchUtil.h, строка 17 · prototype

```
void UE::Geometry::ComputeNormalsForQuadPatch(FDynamicMesh3 & Mesh,const FQuadGridPatch & QuadPatch)
```

[Разбор связанной реализации](symbols-0637.md#sym-636983)

Комментарий исходника

```
Create a new Normals "island" (ie surrounded by hard edges) for the QuadPatch of the Mesh,
```

<a id="sym-639260"></a>

## UE::Geometry::ComputeUVIslandForQuadPatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/QuadGridPatchUtil.h, строка 25 · prototype

```
bool UE::Geometry::ComputeUVIslandForQuadPatch(FDynamicMesh3 & Mesh,const FQuadGridPatch & QuadPatch,double UVScaleFactor=1.0,int UVOverlayIndex=0)
```

[Разбор связанной реализации](symbols-0637.md#sym-636984)

Комментарий исходника

```
Create a new UV Island for the QuadPatch triangles of the Mesh, 
and then assign UVs based on the grid layout.
```

<a id="sym-639261"></a>

## UE::MeshAutoRepair::RemoveInternalTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 63 · prototype

```
bool UE::MeshAutoRepair::RemoveInternalTriangles(FDynamicMesh3 & Mesh,bool bTestPerComponent=false,EOcclusionTriangleSampling SamplingMethod=EOcclusionTriangleSampling::Centroids,EOcclusionCalculationMode OcclusionMode=EOcclusionCalculationMode::FastWindingNumber,int RandomSamplesPerTri=0,double WindingNumberThreshold=.5,bool bTestOccludedByAny=false)
```

[Разбор связанной реализации](symbols-0638.md#sym-637015)

Комментарий исходника

```
Remove any triangles that are internal to the input mesh
@param Mesh Input mesh to analyze and remove triangles from
@param bTestPerComponent Remove if inside *any* connected component of the input mesh, instead of testing the whole mesh at once.
						Note in FastWindingNumber mode, this can remove internal pockets that otherwise would be missed
@param SamplingMethod Whether to sample centroids, vertices or both
@param RandomSamplesPerTri Number of additional random samples to check before deciding if a triangle is occluded
@param WindingNumberThreshold Threshold to decide whether a triangle is inside or outside (only used if OcclusionMode is WindingNumber)
```

<a id="sym-639262"></a>

## UE::Geometry::TRemoveOccludedTriangles::TRemoveOccludedTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 91 · function

```
UE::Geometry::TRemoveOccludedTriangles::TRemoveOccludedTriangles(FDynamicMesh3 * Mesh)
```

AST · строки 91–93

```
91 Инициализирует — : Mesh(Mesh)
92 Пустое тело функции.
```

<a id="sym-639263"></a>

## UE::Geometry::TRemoveOccludedTriangles::~TRemoveOccludedTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 94 · prototype

```
UE::Geometry::TRemoveOccludedTriangles::~TRemoveOccludedTriangles()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639264"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 109 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select(const TArrayView<const FTransformSRT3d> MeshLocalToOccluderSpaces,const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType> * > Spatials,const TArrayView<TFastWindingTree<OccluderTriangleMeshType> * > FastWindingTrees,const TArrayView<const FTransformSRT3d> SpatialTransforms=TArrayView<const FTransformSRT3d> (),bool bTestOccludedByAny=false)
```

AST · строки 109–430

```
113 Если (Cancelled())
115   Возвращает false
119 Объявляет — TArray<FVector3d> RayDirs;
119 Объявляет — int NR = 0;
121 Объявляет — FRandomStream RaysRandomStream(2123123);
122 Если (InsideMode == EOcclusionCalculationMode::SimpleOcclusionTest)
124   Вызывает RayDirs.Add(FVector3d::UnitX())
124   Вызывает RayDirs.Add(-FVector3d::UnitX())
125   Вызывает RayDirs.Add(FVector3d::UnitY())
125   Вызывает RayDirs.Add(-FVector3d::UnitY())
126   Вызывает RayDirs.Add(FVector3d::UnitZ())
126   Вызывает RayDirs.Add(-FVector3d::UnitZ())
128   Цикл — for (int AddRayIdx = 0; AddRayIdx < AddRandomRays; AddRayIdx++)
130     Вызывает RayDirs.Add(FVector3d(RaysRandomStream.VRand()))
132   Записывает в NR значение RayDirs.Num()
136 Объявляет — FRandomStream TrisRandomStream(124233);
137 Объявляет — TArray<FVector3d> TriangleBaryCoordSamples;
138 Цикл — for (int AddSampleIdx = 0; AddSampleIdx < AddTriangleSamples; AddSampleIdx++)
140   Объявляет — FVector3d BaryCoords(TrisRandomStream.FRand() * .999 + .001, TrisRandomStream.FRand() * .999 + .001, TrisRandomStream.FRand() * .999 + .001);
141   Обновляет BaryCoords операцией /= с (BaryCoords.X + BaryCoords.Y + BaryCoords.Z)
142   Вызывает TriangleBaryCoordSamples.Add(BaryCoords)
144 Если (TriangleSamplingMethod == EOcclusionTriangleSampling::Centroids || TriangleSamplingMethod == EOcclusionTriangleSampling::VerticesAndCentroids)
146   Вызывает TriangleBaryCoordSamples.Add(FVector3d(1 / 3.0, 1 / 3.0, 1 / 3.0))
150 Операция — struct FTransformWithInv { FTransformSRT3d Transform; FQuaterniond InvRot; FVector3d InvScale; FTransformWithInv() : Transform(FTransformSRT3d::Identity()), InvRot(FQuaterniond::Identity()), InvScale(FVector3d::One()) {} FTransformWithInv(const FTransformSRT3d& Transform) : Transform(Transform) { ComputeInv(); } void ComputeInv() { InvRot = Transform.GetRotation().Inverse(); InvScale = Transform.GetScale(); const double ScaleTolerance = FMathd::ZeroTolerance * 100; for (int i = 0; i < 3; i++) { // for near-zero scale, pretend scale was a not-quite-as-small number instead; TODO handle these cases more correctly if (FMath::Abs(InvScale[i]) < ScaleTolerance) { InvScale[i] = FMathd::SignNonZero(InvScale[i]) / ScaleTolerance; } else { InvScale[i] = 1.0 / InvScale[i]; } } } inline FVector3d InverseTransformPosition(const FVector3d& P) const { return InvScale * (InvRot * (P - Transform.GetTranslation())); } inline FVector3d InverseTransformVector(const FVector3d& V) const { return InvScale * (InvRot * V); } // checks if the transform is an exact match inline bool IsSameTransform(const FTransformSRT3d& Other) const { return Other.GetTranslation() == Transform.GetTranslation() && Other.GetScale() == Transform.GetScale() && Other.GetRotation().EpsilonEqual(Transform.GetRotation(), 0); } // apply the inverse transform unless the point was originally transformed by this same transform; then just return the original point // use to avoid floating point error shoving a sample into the surface that it came from inline FVector3d InverseTransformUnlessMatch(const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF) const { if (IsSameTransform(OriginalXF)) { return OriginalPt; } else { return InverseTransformPosition(Pt); } } }
216 Операция — typedef TFunction<bool(const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms)> FIsOccludedFn;
220 Объявляет — FIsOccludedFn IsOccludedFWNTotal = [this](const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms) -> bool { double WindingSum = 0; for (int Idx = 0, NumPts = FastWindingTrees.Num(); Idx < NumPts; ++Idx) { FVector3d XFPt = SpatialTransforms[Idx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF); WindingSum += FastWindingTrees[Idx]->FastWindingNumber(XFPt); } return WindingSum > WindingIsoValue; };
233 Объявляет — FIsOccludedFn IsOccludedFWNAny = [this](const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms) -> bool { for (int Idx = 0, NumPts = FastWindingTrees.Num(); Idx < NumPts; ++Idx) { FVector3d XFPt = SpatialTransforms[Idx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF); if (FastWindingTrees[Idx]->FastWindingNumber(XFPt) > WindingIsoValue) { return true; } } return false; };
248 Объявляет — FIsOccludedFn IsOccludedSimpleTotal = [this, &RayDirs, &NR] (const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms) -> bool { FRay3d Ray; for (int RayIdx = 0; RayIdx < NR; ++RayIdx) { bool bAnyHit = false; for (int SpatialIdx = 0, NumPts = Spatials.Num(); SpatialIdx < NumPts; ++SpatialIdx) { FVector3d XFPt = SpatialTransforms[SpatialIdx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF); Ray.Direction = SpatialTransforms[SpatialIdx].InverseTransformVector(RayDirs[RayIdx]); Ray.Origin = XFPt; bool bFoundHit = Spatials[SpatialIdx]->TestAnyHitTriangle(Ray); if (bFoundHit) { bAnyHit = true; break; } } if (!bAnyHit) // found a ray direction that hits none of the spatials { return false; } } return true; };
277 Объявляет — FIsOccludedFn IsOccludedSimpleAny = [this, &RayDirs, &NR] (const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms) -> bool { FRay3d Ray; for (int SpatialIdx = 0, NumPts = Spatials.Num(); SpatialIdx < NumPts; ++SpatialIdx) { FVector3d XFPt = SpatialTransforms[SpatialIdx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF); Ray.Origin = XFPt; bool bIsOccluded = true; for (int RayIdx = 0; RayIdx < NR; ++RayIdx) { Ray.Direction = SpatialTransforms[SpatialIdx].InverseTransformVector(RayDirs[RayIdx]); bool bFoundHit = Spatials[SpatialIdx]->TestAnyHitTriangle(Ray); if (bFoundHit == false) { bIsOccluded = false; break; } } if (bIsOccluded) // found a spatial that every ray direction hit { return true; } } return false; };
306 Объявляет — FIsOccludedFn IsOccludedF = InsideMode == EOcclusionCalculationMode::FastWindingNumber ? (bTestOccludedByAny ? IsOccludedFWNAny : IsOccludedFWNTotal) : (bTestOccludedByAny ? IsOccludedSimpleAny : IsOccludedSimpleTotal);
311 Объявляет — bool bForceSingleThread = false;
313 Объявляет — bool bHasSpatialTransforms = Spatials.Num() == SpatialTransforms.Num();
315 Объявляет — TArray<FTransformWithInv> SpatialTransformsWithInv;
316 Если (bHasSpatialTransforms)
318   Цикл — for (int32 Idx = 0; Idx < Spatials.Num(); Idx++)
320     Вызывает SpatialTransformsWithInv.Emplace(SpatialTransforms[Idx])
323 Иначе
326   Цикл — for (int32 Idx = 0; Idx < Spatials.Num(); Idx++)
328     Вызывает SpatialTransformsWithInv.Emplace()
332 Объявляет — TArray<bool> VertexOccluded;
333 Если ( TriangleSamplingMethod == EOcclusionTriangleSampling::Vertices || TriangleSamplingMethod == EOcclusionTriangleSampling::VerticesAndCentroids )
335   Вызывает VertexOccluded.Init(false, Mesh->MaxVertexID())
338   Объявляет — FMeshNormals Normals(Mesh);
339   Вызывает Normals.ComputeVertexNormals()
341   Вызывает ParallelFor(Mesh->MaxVertexID(), [this, &Normals, &VertexOccluded, &IsOccludedF, &MeshLocalToOccluderSpaces, &Spatials, &FastWindingTrees, &SpatialTransformsWithInv](int32 VID) { if (!Mesh->IsVertex(VID) || VertexOccluded[VID]) { return; } FVector3d SamplePos = Mesh->GetVertex(VID); FVector3d Normal = Normals[VID]; SamplePos += Normal * NormalOffset; bool bAllOccluded = true; for (int32 TransformIdx = 0, TransformNum = MeshLocalToOccluderSpaces.Num(); TransformIdx < TransformNum; TransformIdx++) { const FTransformSRT3d& OriginalTransform = MeshLocalToOccluderSpaces[TransformIdx]; FVector3d XFPos = OriginalTransform.TransformPosition(SamplePos); bAllOccluded = bAllOccluded && IsOccludedF(Spatials, FastWindingTrees, XFPos, SamplePos, OriginalTransform, SpatialTransformsWithInv); } checkSlow(VertexOccluded[VID] == false); // should have skipped the vertex if we already knew it was occluded (e.g. from another occluder) VertexOccluded[VID] = bAllOccluded; }, bForceSingleThread)
365 Если (Cancelled())
367   Возвращает false
370 Объявляет — TArray<FThreadSafeBool> TriOccluded;
371 Вызывает TriOccluded.Init(false, Mesh->MaxTriangleID())
373 Вызывает ParallelFor(Mesh->MaxTriangleID(), [this, &VertexOccluded, &IsOccludedF, &MeshLocalToOccluderSpaces, &TriangleBaryCoordSamples, &TriOccluded, &Spatials, &FastWindingTrees, &SpatialTransformsWithInv](int32 TID) { if (!Mesh->IsTriangle(TID)) { return; } bool bInside = true; if (TriangleSamplingMethod == EOcclusionTriangleSampling::Vertices || TriangleSamplingMethod == EOcclusionTriangleSampling::VerticesAndCentroids) { FIndex3i Tri = Mesh->GetTriangle(TID); bInside = VertexOccluded[Tri.A] && VertexOccluded[Tri.B] && VertexOccluded[Tri.C]; } if (bInside && TriangleBaryCoordSamples.Num() > 0) { FVector3d Normal = Mesh->GetTriNormal(TID); FVector3d V0, V1, V2; Mesh->GetTriVertices(TID, V0, V1, V2); for (int32 SampleIdx = 0, NumSamples = TriangleBaryCoordSamples.Num(); bInside && SampleIdx < NumSamples; SampleIdx++) { FVector3d BaryCoords = TriangleBaryCoordSamples[SampleIdx]; FVector3d SamplePos = V0 * BaryCoords.X + V1 * BaryCoords.Y + V2 * BaryCoords.Z + Normal * NormalOffset; for (int32 TransformIdx = 0, TransformNum = MeshLocalToOccluderSpaces.Num(); TransformIdx < TransformNum; TransformIdx++) { const FTransformSRT3d& OriginalTransform = MeshLocalToOccluderSpaces[TransformIdx]; FVector3d XFPos = OriginalTransform.TransformPosition(SamplePos); bInside = bInside && IsOccludedF(Spatials, FastWindingTrees, XFPos, SamplePos, OriginalTransform, SpatialTransformsWithInv); } } } if (bInside) { TriOccluded[TID] = true; } }, bForceSingleThread)
415 Если (Cancelled())
417   Возвращает false
420 Вызывает RemovedT.Reset()
421 Цикл — for (int TID = 0; TID < Mesh->MaxTriangleID(); TID++)
423   Если (TriOccluded[TID])
425     Вызывает RemovedT.Add(TID)
429 Возвращает true
```

<a id="sym-639265"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::FTransformWithInv

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 156 · function

```
UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::FTransformWithInv()
```

AST · строки 156–158

```
156 Инициализирует — : Transform(FTransformSRT3d::Identity()), InvRot(FQuaterniond::Identity()), InvScale(FVector3d::One())
158 Пустое тело функции.
```

<a id="sym-639266"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::FTransformWithInv

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 159 · function

```
UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::FTransformWithInv(const FTransformSRT3d & Transform)
```

AST · строки 159–162

```
159 Инициализирует — : Transform(Transform)
161 Вызывает ComputeInv()
```

<a id="sym-639267"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::ComputeInv

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 164 · function

```
void UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::ComputeInv()
```

AST · строки 164–181

```
166 Записывает в InvRot значение Transform.GetRotation().Inverse()
167 Записывает в InvScale значение Transform.GetScale()
168 Объявляет — const double ScaleTolerance = FMathd::ZeroTolerance * 100;
169 Цикл — for (int i = 0; i < 3; i++)
172   Если (FMath::Abs(InvScale[i]) < ScaleTolerance)
174     Записывает в InvScale[i] значение FMathd::SignNonZero(InvScale[i]) / ScaleTolerance
176   Иначе
178     Записывает в InvScale[i] значение 1.0 / InvScale[i]
```

<a id="sym-639268"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::InverseTransformPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 183 · function

```
FVector3d UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::InverseTransformPosition(const FVector3d & P) const
```

AST · строки 183–186

```
185 Возвращает InvScale * (InvRot * (P - Transform.GetTranslation()))
```

<a id="sym-639269"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::InverseTransformVector

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 188 · function

```
FVector3d UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::InverseTransformVector(const FVector3d & V) const
```

AST · строки 188–191

```
190 Возвращает InvScale * (InvRot * V)
```

<a id="sym-639270"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::IsSameTransform

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 194 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::IsSameTransform(const FTransformSRT3d & Other) const
```

AST · строки 194–199

```
196 Возвращает Other.GetTranslation() == Transform.GetTranslation() && Other.GetScale() == Transform.GetScale() && Other.GetRotation().EpsilonEqual(Transform.GetRotation(), 0)
```

<a id="sym-639271"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::InverseTransformUnlessMatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 203 · function

```
FVector3d UE::Geometry::TRemoveOccludedTriangles::Select::FTransformWithInv::InverseTransformUnlessMatch(const FVector3d & Pt,const FVector3d & OriginalPt,const FTransformSRT3d & OriginalXF) const
```

AST · строки 203–213

```
205 Если (IsSameTransform(OriginalXF))
207   Возвращает OriginalPt
209 Иначе
211   Возвращает InverseTransformPosition(Pt)
```

<a id="sym-639272"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 223 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730102(const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms)
```

Лямбда AST · строки 223–231

```
221 Захват лямбды — [this]
224 Объявляет — double WindingSum = 0;
225 Цикл — for (int Idx = 0, NumPts = FastWindingTrees.Num(); Idx < NumPts; ++Idx)
227   Объявляет — FVector3d XFPt = SpatialTransforms[Idx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF);
228   Обновляет WindingSum операцией += с FastWindingTrees[Idx]->FastWindingNumber(XFPt)
230 Возвращает WindingSum > WindingIsoValue
```

<a id="sym-639273"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 236 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730202(const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms)
```

Лямбда AST · строки 236–246

```
234 Захват лямбды — [this]
237 Цикл — for (int Idx = 0, NumPts = FastWindingTrees.Num(); Idx < NumPts; ++Idx)
239   Объявляет — FVector3d XFPt = SpatialTransforms[Idx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF);
240   Если (FastWindingTrees[Idx]->FastWindingNumber(XFPt) > WindingIsoValue)
242     Возвращает true
245 Возвращает false
```

<a id="sym-639274"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 251 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730302(const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms)
```

Лямбда AST · строки 251–275

```
248 Захват лямбды — [this, &RayDirs, &NR]
252 Объявляет — FRay3d Ray;
254 Цикл — for (int RayIdx = 0; RayIdx < NR; ++RayIdx)
256   Объявляет — bool bAnyHit = false;
257   Цикл — for (int SpatialIdx = 0, NumPts = Spatials.Num(); SpatialIdx < NumPts; ++SpatialIdx)
259     Объявляет — FVector3d XFPt = SpatialTransforms[SpatialIdx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF);
260     Записывает в Ray.Direction значение SpatialTransforms[SpatialIdx].InverseTransformVector(RayDirs[RayIdx])
261     Записывает в Ray.Origin значение XFPt
262     Объявляет — bool bFoundHit = Spatials[SpatialIdx]->TestAnyHitTriangle(Ray);
263     Если (bFoundHit)
265       Записывает в bAnyHit значение true
266       Выходит из ближайшего цикла или switch — break;
269   Если (!bAnyHit)
271     Возвращает false
274 Возвращает true
```

<a id="sym-639275"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730402

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 280 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730402(const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials, const TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees, const FVector3d& Pt, const FVector3d& OriginalPt, const FTransformSRT3d& OriginalXF, const TArray<FTransformWithInv>& SpatialTransforms)
```

Лямбда AST · строки 280–304

```
277 Захват лямбды — [this, &RayDirs, &NR]
281 Объявляет — FRay3d Ray;
283 Цикл — for (int SpatialIdx = 0, NumPts = Spatials.Num(); SpatialIdx < NumPts; ++SpatialIdx)
285   Объявляет — FVector3d XFPt = SpatialTransforms[SpatialIdx].InverseTransformUnlessMatch(Pt, OriginalPt, OriginalXF);
286   Записывает в Ray.Origin значение XFPt
287   Объявляет — bool bIsOccluded = true;
288   Цикл — for (int RayIdx = 0; RayIdx < NR; ++RayIdx)
290     Записывает в Ray.Direction значение SpatialTransforms[SpatialIdx].InverseTransformVector(RayDirs[RayIdx])
291     Объявляет — bool bFoundHit = Spatials[SpatialIdx]->TestAnyHitTriangle(Ray);
292     Если (bFoundHit == false)
294       Записывает в bIsOccluded значение false
295       Выходит из ближайшего цикла или switch — break;
298   Если (bIsOccluded)
300     Возвращает true
303 Возвращает false
```

<a id="sym-639276"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730502

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 344 · function

```
UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730502(int32 VID)
```

Лямбда AST · строки 344–363

```
342 Захват лямбды — [this, &Normals, &VertexOccluded, &IsOccludedF, &MeshLocalToOccluderSpaces, &Spatials, &FastWindingTrees, &SpatialTransformsWithInv]
345 Если (!Mesh->IsVertex(VID) || VertexOccluded[VID])
347   Завершает вызов без значения
349 Объявляет — FVector3d SamplePos = Mesh->GetVertex(VID);
350 Объявляет — FVector3d Normal = Normals[VID];
351 Обновляет SamplePos операцией += с Normal * NormalOffset
352 Объявляет — bool bAllOccluded = true;
353 Цикл — for (int32 TransformIdx = 0, TransformNum = MeshLocalToOccluderSpaces.Num(); TransformIdx < TransformNum; TransformIdx++)
355   Объявляет — const FTransformSRT3d& OriginalTransform = MeshLocalToOccluderSpaces[TransformIdx];
356   Объявляет — FVector3d XFPos = OriginalTransform.TransformPosition(SamplePos);
358   Записывает в bAllOccluded значение bAllOccluded && IsOccludedF(Spatials, FastWindingTrees, XFPos, SamplePos, OriginalTransform, SpatialTransformsWithInv)
361 Вызывает checkSlow(VertexOccluded[VID] == false)
362 Записывает в VertexOccluded[VID] значение bAllOccluded
```

<a id="sym-639277"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730602

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 377 · function

```
UE::Geometry::TRemoveOccludedTriangles::Select::__anon2a161c730602(int32 TID)
```

Лямбда AST · строки 377–412

```
374 Захват лямбды — [this, &VertexOccluded, &IsOccludedF, &MeshLocalToOccluderSpaces, &TriangleBaryCoordSamples, &TriOccluded, &Spatials, &FastWindingTrees, &SpatialTransformsWithInv]
378 Если (!Mesh->IsTriangle(TID))
380   Завершает вызов без значения
383 Объявляет — bool bInside = true;
384 Если (TriangleSamplingMethod == EOcclusionTriangleSampling::Vertices || TriangleSamplingMethod == EOcclusionTriangleSampling::VerticesAndCentroids)
386   Объявляет — FIndex3i Tri = Mesh->GetTriangle(TID);
387   Записывает в bInside значение VertexOccluded[Tri.A] && VertexOccluded[Tri.B] && VertexOccluded[Tri.C]
389 Если (bInside && TriangleBaryCoordSamples.Num() > 0)
391   Объявляет — FVector3d Normal = Mesh->GetTriNormal(TID);
392   Объявляет — FVector3d V0, V1, V2;
393   Вызывает Mesh->GetTriVertices(TID, V0, V1, V2)
394   Цикл — for (int32 SampleIdx = 0, NumSamples = TriangleBaryCoordSamples.Num(); bInside && SampleIdx < NumSamples; SampleIdx++)
396     Объявляет — FVector3d BaryCoords = TriangleBaryCoordSamples[SampleIdx];
397     Объявляет — FVector3d SamplePos = V0 * BaryCoords.X + V1 * BaryCoords.Y + V2 * BaryCoords.Z + Normal * NormalOffset;
398     Цикл — for (int32 TransformIdx = 0, TransformNum = MeshLocalToOccluderSpaces.Num(); TransformIdx < TransformNum; TransformIdx++)
400       Объявляет — const FTransformSRT3d& OriginalTransform = MeshLocalToOccluderSpaces[TransformIdx];
401       Объявляет — FVector3d XFPos = OriginalTransform.TransformPosition(SamplePos);
403       Записывает в bInside значение bInside && IsOccludedF(Spatials, FastWindingTrees, XFPos, SamplePos, OriginalTransform, SpatialTransformsWithInv)
408 Если (bInside)
410   Записывает в TriOccluded[TID] значение true
```

<a id="sym-639278"></a>

## UE::Geometry::TRemoveOccludedTriangles::RemoveSelected

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 435 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::RemoveSelected()
```

AST · строки 435–450

```
437 Если (RemovedT.Num() > 0)
439   Объявляет — FDynamicMeshEditor Editor(Mesh);
440   Объявляет — bool bOK = Editor.RemoveTriangles(RemovedT, true);
441   Если (!bOK)
443     Записывает в bRemoveFailed значение true
444     Возвращает false
449 Возвращает true
```

<a id="sym-639279"></a>

## UE::Geometry::TRemoveOccludedTriangles::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 464 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Apply(const TArrayView<const FTransformSRT3d> MeshLocalToOccluderSpaces,const TArrayView<TMeshAABBTree3<OccluderTriangleMeshType> * > Spatials,const TArrayView<TFastWindingTree<OccluderTriangleMeshType> * > FastWindingTrees,const TArrayView<const FTransformSRT3d> SpatialTransforms=TArrayView<const FTransformSRT3d> (),bool bTestOccludedByAny=false)
```

AST · строки 464–474

```
468 Если (!Select(MeshLocalToOccluderSpaces, Spatials, FastWindingTrees, SpatialTransforms, bTestOccludedByAny))
470   Возвращает false
473 Возвращает RemoveSelected()
```

<a id="sym-639280"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 486 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select(const TArrayView<const FTransformSRT3d> MeshLocalToOccluderSpaces,TMeshAABBTree3<OccluderTriangleMeshType> * Spatial,TFastWindingTree<OccluderTriangleMeshType> * FastWindingTree)
```

AST · строки 486–492

```
489 Объявляет — TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials(&Spatial, 1);
490 Объявляет — TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees(&FastWindingTree, 1);
491 Возвращает Select(MeshLocalToOccluderSpaces, Spatials, FastWindingTrees, TArrayView<const FTransformSRT3d>())
```

<a id="sym-639281"></a>

## UE::Geometry::TRemoveOccludedTriangles::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 504 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Apply(const TArrayView<const FTransformSRT3d> MeshLocalToOccluderSpaces,TMeshAABBTree3<OccluderTriangleMeshType> * Spatial,TFastWindingTree<OccluderTriangleMeshType> * FastWindingTree)
```

AST · строки 504–510

```
507 Объявляет — TArrayView<TMeshAABBTree3<OccluderTriangleMeshType>*> Spatials(&Spatial, 1);
508 Объявляет — TArrayView<TFastWindingTree<OccluderTriangleMeshType>*> FastWindingTrees(&FastWindingTree, 1);
509 Возвращает Apply(MeshLocalToOccluderSpaces, Spatials, FastWindingTrees, TArrayView<const FTransformSRT3d>())
```

<a id="sym-639282"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 519 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select(const FTransformSRT3d & MeshLocalToOccluderSpace,TMeshAABBTree3<OccluderTriangleMeshType> * Spatial,TFastWindingTree<OccluderTriangleMeshType> * FastWindingTree)
```

AST · строки 519–523

```
521 Объявляет — TArrayView<const FTransformSRT3d> MeshLocalToOccluderSpaces(&MeshLocalToOccluderSpace, 1);
522 Возвращает Select(MeshLocalToOccluderSpaces, Spatial, FastWindingTree)
```

<a id="sym-639283"></a>

## UE::Geometry::TRemoveOccludedTriangles::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 533 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Apply(const FTransformSRT3d & MeshLocalToOccluderSpace,TMeshAABBTree3<OccluderTriangleMeshType> * Spatial,TFastWindingTree<OccluderTriangleMeshType> * FastWindingTree)
```

AST · строки 533–537

```
535 Объявляет — TArrayView<const FTransformSRT3d> MeshLocalToOccluderSpaces(&MeshLocalToOccluderSpace, 1);
536 Возвращает Apply(MeshLocalToOccluderSpaces, Spatial, FastWindingTree)
```

<a id="sym-639284"></a>

## UE::Geometry::TRemoveOccludedTriangles::Select

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 547 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Select(const FTransformSRT3d & MeshLocalToOccluderSpace,TMeshAABBTree3<OccluderTriangleMeshType> * Occluder)
```

AST · строки 547–551

```
549 Объявляет — TFastWindingTree<OccluderTriangleMeshType> FastWindingTree(Occluder, InsideMode == EOcclusionCalculationMode::FastWindingNumber);
550 Возвращает Select(MeshLocalToOccluderSpace, Occluder, &FastWindingTree)
```

<a id="sym-639285"></a>

## UE::Geometry::TRemoveOccludedTriangles::Apply

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 561 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Apply(const FTransformSRT3d & MeshLocalToOccluderSpace,TMeshAABBTree3<OccluderTriangleMeshType> * Occluder)
```

AST · строки 561–565

```
563 Объявляет — TFastWindingTree<OccluderTriangleMeshType> FastWindingTree(Occluder, InsideMode == EOcclusionCalculationMode::FastWindingNumber);
564 Возвращает Apply(MeshLocalToOccluderSpace, Occluder, &FastWindingTree)
```

<a id="sym-639286"></a>

## UE::Geometry::TRemoveOccludedTriangles::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 570 · function

```
EOperationValidationResult UE::Geometry::TRemoveOccludedTriangles::Validate()
```

AST · строки 570–574

```
573 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639287"></a>

## UE::Geometry::TRemoveOccludedTriangles::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RemoveOccludedTriangles.h, строка 619 · function

```
bool UE::Geometry::TRemoveOccludedTriangles::Cancelled()
```

AST · строки 619–622

```
621 Возвращает (Progress == nullptr) ? false : Progress->Cancelled()
```

<a id="sym-639288"></a>

## UE::Geometry::FMeshRepairOrientation::FMeshRepairOrientation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RepairOrientation.h, строка 30 · function

```
UE::Geometry::FMeshRepairOrientation::FMeshRepairOrientation(FDynamicMesh3 * Mesh)
```

AST · строки 30–32

```
30 Инициализирует — : Mesh(Mesh)
31 Пустое тело функции.
```

<a id="sym-639289"></a>

## UE::Geometry::FMeshRepairOrientation::~FMeshRepairOrientation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RepairOrientation.h, строка 33 · prototype

```
UE::Geometry::FMeshRepairOrientation::~FMeshRepairOrientation()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639290"></a>

## UE::Geometry::FMeshRepairOrientation::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RepairOrientation.h, строка 39 · function

```
EOperationValidationResult UE::Geometry::FMeshRepairOrientation::Validate()
```

AST · строки 39–44

```
43 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639291"></a>

## UE::Geometry::FMeshRepairOrientation::OrientComponents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RepairOrientation.h, строка 47 · prototype

```
UE_API void UE::Geometry::FMeshRepairOrientation::OrientComponents()
```

[Разбор связанной реализации](symbols-0638.md#sym-637016)

Комментарий исходника

```
locally orient connected components
```

<a id="sym-639292"></a>

## UE::Geometry::FMeshRepairOrientation::SolveGlobalOrientation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RepairOrientation.h, строка 50 · prototype

```
UE_API void UE::Geometry::FMeshRepairOrientation::SolveGlobalOrientation(FDynamicMeshAABBTree3 * Tree)
```

[Разбор связанной реализации](symbols-0638.md#sym-637022)

Комментарий исходника

```
globally orient -- to be called after OrientComponents if a more globally consistent result is desired
```

<a id="sym-639293"></a>

## UE::Geometry::FMeshRepairOrientation::ComputeStatistics

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RepairOrientation.h, строка 62 · prototype

```
UE_API void UE::Geometry::FMeshRepairOrientation::ComputeStatistics(FDynamicMeshAABBTree3 * Tree)
```

[Разбор связанной реализации](symbols-0638.md#sym-637018)

<a id="sym-639294"></a>

## UE::Geometry::FMeshRepairOrientation::ComputeComponentStatistics

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/RepairOrientation.h, строка 63 · prototype

```
UE_API void UE::Geometry::FMeshRepairOrientation::ComputeComponentStatistics(FDynamicMeshAABBTree3 * Tree,Component & c)
```

[Разбор связанной реализации](symbols-0638.md#sym-637019)

<a id="sym-639295"></a>

## UE::Geometry::FTessellationPattern::FTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 110 · function

```
UE::Geometry::FTessellationPattern::FTessellationPattern(const FDynamicMesh3 * InMesh)
```

AST · строки 110–114

```
111 Инициализирует — : Mesh(InMesh)
113 Пустое тело функции.
```

<a id="sym-639296"></a>

## UE::Geometry::FTessellationPattern::~FTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 116 · prototype

```
UE::Geometry::FTessellationPattern::~FTessellationPattern()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639297"></a>

## UE::Geometry::FTessellationPattern::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 121 · prototype

```
EOperationValidationResult UE::Geometry::FTessellationPattern::Validate() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639298"></a>

## UE::Geometry::FTessellationPattern::GetNumberOfNewVerticesForEdgePatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 127 · prototype

```
int UE::Geometry::FTessellationPattern::GetNumberOfNewVerticesForEdgePatch(const int InEdgeID) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639299"></a>

## UE::Geometry::FTessellationPattern::GetNumberOfNewVerticesForTrianglePatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 133 · prototype

```
int UE::Geometry::FTessellationPattern::GetNumberOfNewVerticesForTrianglePatch(const int InTriangleID) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639300"></a>

## UE::Geometry::FTessellationPattern::GetNumberOfPatchTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 139 · prototype

```
int UE::Geometry::FTessellationPattern::GetNumberOfPatchTriangles(const int InTriangleID) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639301"></a>

## UE::Geometry::FTessellationPattern::TessellateEdgePatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 148 · prototype

```
void UE::Geometry::FTessellationPattern::TessellateEdgePatch(EdgePatch & EdgePatch) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639302"></a>

## UE::Geometry::FTessellationPattern::TessellateTriPatch

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 160 · prototype

```
void UE::Geometry::FTessellationPattern::TessellateTriPatch(TrianglePatch & TriPatch) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639303"></a>

## UE::Geometry::FTessellationPattern::ComputeInnerConcentricTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 188 · prototype

```
UE_API void UE::Geometry::FTessellationPattern::ComputeInnerConcentricTriangle(const FVector3d & U,const FVector3d & V,const FVector3d & W,const int EdgeTessellationLevel,FVector3d & InnerU,FVector3d & InnerV,FVector3d & InnerW) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637101)

Комментарий исходника

```
Takes a triangle defined by three vertices and a TessellationLevel value. For each corner of the outer triangle, 
an inner triangle corner is produced at the intersection of two lines extended perpendicular to the corner's two 
adjacent edges running through the vertex of the subdivided outer edge nearest to that corner.
                           
             U          
             O             
            / \            O - triangle corner
           /   \           x - closest vertex to the corner inserted along the edge during tessellation
          /     \          + - inner vertex resulting from intersection of two lines extened perpendicular to the edges
         x       x
        /  .   .  \
       /     +     \
      /   innerU    \

@note Vertices should be passed in CW order.
```

<a id="sym-639304"></a>

## UE::Geometry::FSelectiveTessellate::FSelectiveTessellate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 283 · function

```
UE::Geometry::FSelectiveTessellate::FSelectiveTessellate(FDynamicMesh3 * OutMesh)
```

AST · строки 283–287

```
284 Инициализирует — : ResultMesh(OutMesh), bInPlace(true)
286 Пустое тело функции.
```

<a id="sym-639305"></a>

## UE::Geometry::FSelectiveTessellate::FSelectiveTessellate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 292 · function

```
UE::Geometry::FSelectiveTessellate::FSelectiveTessellate(const FDynamicMesh3 * Mesh,FDynamicMesh3 * OutMesh)
```

AST · строки 292–296

```
293 Инициализирует — : ResultMesh(OutMesh), Mesh(Mesh), bInPlace(false)
295 Пустое тело функции.
```

<a id="sym-639306"></a>

## UE::Geometry::FSelectiveTessellate::~FSelectiveTessellate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 298 · prototype

```
UE::Geometry::FSelectiveTessellate::~FSelectiveTessellate()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639307"></a>

## UE::Geometry::FSelectiveTessellate::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 303 · function

```
EOperationValidationResult UE::Geometry::FSelectiveTessellate::Validate()
```

AST · строки 303–321

```
305 Объявляет — const bool bIsInvalid = bInPlace == false && (Mesh == nullptr || ResultMesh == nullptr || Pattern == nullptr);
306 Объявляет — const bool bIsInvalidInPlace = bInPlace == true && (ResultMesh == nullptr || Pattern == nullptr);
308 Если (bIsInvalid || bIsInvalidInPlace)
310   Возвращает EOperationValidationResult::Failed_UnknownReason
313 Если (Pattern)
315   Возвращает Pattern->Validate()
317 Иначе
319   Возвращает EOperationValidationResult::Failed_UnknownReason
```

<a id="sym-639308"></a>

## UE::Geometry::FSelectiveTessellate::SetPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 323 · function

```
void UE::Geometry::FSelectiveTessellate::SetPattern(FTessellationPattern * InPattern)
```

Выполняет присваивание Pattern из InPattern. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 323–326

```
325 Записывает в Pattern значение InPattern
```

<a id="sym-639309"></a>

## UE::Geometry::FSelectiveTessellate::Compute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 332 · prototype

```
UE_API bool UE::Geometry::FSelectiveTessellate::Compute()
```

[Разбор связанной реализации](symbols-0638.md#sym-637104)

Комментарий исходника

```
Generate tessellated geometry.
@return true if the algorithm succeeds, false if it failed or was cancelled by the user.
```

<a id="sym-639310"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 381 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern(const FDynamicMesh3 * InMesh,const TArray<int> & InEdgeTessLevels,const TArray<int> & InInnerTessLevels)
```

[Разбор связанной реализации](symbols-0638.md#sym-637090)

Комментарий исходника

```
Pattern where the inner area is tessellated using the style of the OpenGL tessellation shader. The inner area
of each tessellated triangle consists of multiple "rings". Areas between the rings are tessellated with the new 
triangles.

You can specify per-edge and per-triangle tessellation levels. 
Per-edge tessellation level determines how many new vertices are inserted along the new edge.
Per-triangle tessellation level determines the number of new vertices along each of the edges of the first 
inner ring. Each subsequent ring will have 2 fewer vertices.

Triangles with a zero inner tessellation level but with a non-zero edge tessellation level (common for those triangles 
adjacent to the triangles marked for tessellation) will have a single vertex inserted in the middle and connected 
to all edge vertices (triangle fan).

           
                O
               / \
              O. .O
             /  O  \
            O. / \ .O
           /  O. .O  \
          /  /  O  \  \
         /  /  / \  \  \
        O. /  /   \  \ .O
       /  O. /     \ .O  \
      /  /  O-------O  \  \
     O. /   .       .   \ .O
    /  O----O-------O----O  \
   /   .    .       .    .   \
  O----O----O-------O----O----O
 
@param InMesh Mesh we are tessellating.
@param InEdgeTessLevels Array of InMesh->MaxEdgeID() size, where InEdgeTessLevels[EdgeID] is the number of new 
                        vertices inserted along an EdgeID edge.
@param InInnerTessLevels Array of InMesh->MaxTriangleID() size, where InInnerTessLevels[TriangleID] is the 
                         number of new vertices along each of the edges of the first inner ring.
```

<a id="sym-639311"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 388 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern(const FDynamicMesh3 * InMesh,const int InTessellationLevel)
```

[Разбор связанной реализации](symbols-0638.md#sym-637091)

Комментарий исходника

```
Tessellate the whole mesh such that all the edge and inner tessellation levels are equal to InTessellationLevel.
```

<a id="sym-639312"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 395 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern(const FDynamicMesh3 * InMesh,const int InTessellationLevel,const TArray<int> & InTriangleList)
```

[Разбор связанной реализации](symbols-0638.md#sym-637092)

Комментарий исходника

```
Tessellate only selected triangles such that the edge and inner tessellation levels of those triangles are set to
InTessellationLevel.
```

<a id="sym-639313"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 406 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsTessellationPattern(const TFunctionRef<int (const int EdgeID)> InEdgeFunc,const TFunctionRef<int (const int TriangleID)> InTriFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637093)

Комментарий исходника

```
InEdgeFunc and InTriFunc functions will be evaluated on all edges and triangles respectively to determine their 
desired tessellation levels. This can be helpful when the tessellation levels depend on some condition. For 
example, how close/far the edge/triangle is from some point in space.

@note not yet implemented
```

<a id="sym-639314"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromTriangleGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 414 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromTriangleGroup(const FDynamicMesh3 * InMesh,const int InTessellationLevel,const int InPolygroupID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637094)

Комментарий исходника

```
Tessellate only triangles that belong to a given triangle group id. Triangle groups are defined by the 
FDynamicMesh3::GetTriangleGroup().
```

<a id="sym-639315"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromPolyGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 425 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromPolyGroup(const FDynamicMesh3 * InMesh,const int InTessellationLevel,const FString & InLayerName,const int InPolygroupID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637095)

Комментарий исходника

```
Tessellate only triangles that belong to a given polygroup id within the polygroup layer attribute 
(FDynamicMeshPolygroupAttribute) specified by its name. 

@return nullptr if InMesh has no attributes or if no polygroup layer attribute with the given name or id exists.
```

<a id="sym-639316"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromMaterial

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 436 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromMaterial(const FDynamicMesh3 * InMesh,const int InTessellationLevel,const int MaterialID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637096)

Комментарий исходника

```
Tessellate only triangles that belong to a given material (FDynamicMeshMaterialAttribute). 

@return nullptr if InMesh has no attributes, no material attribute or if no material attribute with the given id exists.
```

<a id="sym-639317"></a>

## UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromSelectionAndMaterial

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 446 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateConcentricRingsPatternFromSelectionAndMaterial(const FDynamicMesh3 * InMesh,const int InTessellationLevel,const int MaterialID,const TArray<int> & SelectedTriangles)
```

[Разбор связанной реализации](symbols-0638.md#sym-637097)

Комментарий исходника

```
Tessellate only triangles that are selected AND which belong to a given material (FDynamicMeshMaterialAttribute).

 @return nullptr if InMesh has no attributes, no material attribute, if no material attribute with the given id exists, or if selection is invalid
```

<a id="sym-639318"></a>

## UE::Geometry::FSelectiveTessellate::CreateInnerUnifromTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 476 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateInnerUnifromTessellationPattern(const FDynamicMesh3 * InMesh,const TArray<int> & InEdgeTessLevels,const TArray<int> & InInnerTessLevels)
```

[Разбор связанной реализации](symbols-0638.md#sym-637098)

<a id="sym-639319"></a>

## UE::Geometry::FSelectiveTessellate::CreateUniformTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 506 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateUniformTessellationPattern(const FDynamicMesh3 * InMesh,const int InTessellationLevel,const TArray<int> & InTriangleList)
```

Реализация для этой записи пока не установлена.

<a id="sym-639320"></a>

## UE::Geometry::FSelectiveTessellate::CreateRedGreenTessellationPattern

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 510 · prototype

```
UE_API TUniquePtr<FTessellationPattern> UE::Geometry::FSelectiveTessellate::CreateRedGreenTessellationPattern(const FDynamicMesh3 * InMesh,const TArray<int> & InTriangleTessLevels)
```

[Разбор связанной реализации](symbols-0638.md#sym-637100)

<a id="sym-639321"></a>

## UE::Geometry::FSelectiveTessellate::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SelectiveTessellate.h, строка 517 · prototype

```
UE_API bool UE::Geometry::FSelectiveTessellate::Cancelled()
```

[Разбор связанной реализации](symbols-0638.md#sym-637103)

Комментарий исходника

```
@return true if we need to abort the computation.
```

<a id="sym-639322"></a>

## UE::Geometry::FSimpleHoleFiller::FSimpleHoleFiller

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 54 · function

```
UE::Geometry::FSimpleHoleFiller::FSimpleHoleFiller(FDynamicMesh3 * Mesh,FEdgeLoop Loop,EFillType InFillType=EFillType::TriangleFan)
```

AST · строки 54–59

```
54 Инициализирует — : Mesh(Mesh), Loop(Loop), FillType(InFillType)
58 Пустое тело функции.
```

<a id="sym-639323"></a>

## UE::Geometry::FSimpleHoleFiller::~FSimpleHoleFiller

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 61 · prototype

```
UE::Geometry::FSimpleHoleFiller::~FSimpleHoleFiller()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639324"></a>

## UE::Geometry::FSimpleHoleFiller::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 67 · function

```
EOperationValidationResult UE::Geometry::FSimpleHoleFiller::Validate()
```

AST · строки 67–81

```
69 Если (!Loop.IsBoundaryLoop(Mesh))
71   Возвращает EOperationValidationResult::Failed_UnknownReason
80 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639325"></a>

## UE::Geometry::FSimpleHoleFiller::Fill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 83 · prototype

```
UE_API bool UE::Geometry::FSimpleHoleFiller::Fill(int32 GroupID=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-639326"></a>

## UE::Geometry::FSimpleHoleFiller::UpdateAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 103 · prototype

```
UE_API bool UE::Geometry::FSimpleHoleFiller::UpdateAttributes(TArray<FMeshRegionBoundaryLoops::VidOverlayMap<FVector2f>> & VidUVMaps)
```

[Разбор связанной реализации](symbols-0638.md#sym-637109)

Комментарий исходника

```
Updates the normals and UV's of NewTriangles. UV's are taken from VidUVMaps,
which is an array of maps (1:1 with UV layers) that map vid's of vertices on the
boundary to their UV elements and values. If an entry for NewVertex is not provided,
it is set to be the average of the boundary UV's. For other UV's, an entry must
exist, though the UV element ID can be InvalidID if an element does not exist for
that UV value. The function will update the element ID in the map to point to the
new element once it inserts it.

Normals are shared among NewTriangles but not with the surrounding portions of the mesh.

@param VidsToUVsMap A map from vertex ID's of the boundary vertices to UV element ID's
 and/or their values. When the element ID is invalid, a new element is generated using
 the value, and the map is updated accordingly.

@returns false if there is an error, usually if VidsToUVsMap did not have an entry
 for a needed vertex ID.
```

<a id="sym-639327"></a>

## UE::Geometry::FSimpleHoleFiller::Fill_Fan

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 107 · prototype

```
UE_API bool UE::Geometry::FSimpleHoleFiller::Fill_Fan(int32 NewGroupID)
```

Реализация для этой записи пока не установлена.

<a id="sym-639328"></a>

## UE::Geometry::FSimpleHoleFiller::Fill_EarClip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 108 · prototype

```
UE_API bool UE::Geometry::FSimpleHoleFiller::Fill_EarClip(int32 NewGroupID)
```

Реализация для этой записи пока не установлена.

<a id="sym-639329"></a>

## UE::Geometry::FSimpleHoleFiller::FillColors

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SimpleHoleFiller.h, строка 112 · prototype

```
UE_API void UE::Geometry::FSimpleHoleFiller::FillColors()
```

[Разбор связанной реализации](symbols-0638.md#sym-637108)

Комментарий исходника

```
Fill colors on triangles added by the fill, by copying boundary colors
```

<a id="sym-639330"></a>

## UE::Geometry::SkinBinding::CreateSkinWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SkinWeightBinding.h, строка 52 · prototype

```
UE_API void UE::Geometry::SkinBinding::CreateSkinWeights(FDynamicMesh3 & InMesh,TConstArrayView<FBonePoseInfo> TransformHierarchy,FName ProfileName,const FBindSettings & Settings)
```

Комментарий исходника

```
Create skin weights from the input bone hierarchy, and set them on the dynamic mesh
```

<a id="sym-639331"></a>

## UE::Geometry::SkinBinding::CreateConstrainedSkinWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SkinWeightBinding.h, строка 56 · prototype

```
UE_API void UE::Geometry::SkinBinding::CreateConstrainedSkinWeights(FDynamicMesh3 & InMesh,TConstArrayView<FBonePoseInfo> TransformHierarchy,FName ProfileName,const FBindSettings & Settings,TConstArrayView<TArray<int32,TInlineAllocator<16>>> BoneGroups,TConstArrayView<int32> VIDtoGroupIndex)
```

[Разбор связанной реализации](symbols-0638.md#sym-637158)

Комментарий исходника

```
Create skin weights from the input bone hierarchy, with vertices constrained to only allow weights on specific subsets of bones.
@param VIDtoGroupIndex Mapping from vertex ID to BoneGroups index, or INDEX_NONE if the vertex has no assigned group (will use unconstrained weights in this case)
```

<a id="sym-639332"></a>

## UE::Geometry::TBoneWeightsDataSource::~TBoneWeightsDataSource

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 45 · prototype

```
UE::Geometry::TBoneWeightsDataSource::~TBoneWeightsDataSource()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639333"></a>

## UE::Geometry::TBoneWeightsDataSource::GetBoneNum

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 48 · prototype

```
int32 UE::Geometry::TBoneWeightsDataSource::GetBoneNum(const int32 InVertexIDs)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639334"></a>

## UE::Geometry::TBoneWeightsDataSource::GetBoneIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 51 · prototype

```
BoneIndexType UE::Geometry::TBoneWeightsDataSource::GetBoneIndex(const int32 InVertexIDs,const int32 Index)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639335"></a>

## UE::Geometry::TBoneWeightsDataSource::GetBoneWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 54 · prototype

```
BoneWeightType UE::Geometry::TBoneWeightsDataSource::GetBoneWeight(const int32 InVertexIDs,const int32 Index)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639336"></a>

## UE::Geometry::TBoneWeightsDataSource::GetWeightOfBoneOnVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 57 · prototype

```
BoneWeightType UE::Geometry::TBoneWeightsDataSource::GetWeightOfBoneOnVertex(const int32 InVertexIDs,const BoneIndexType BoneIndex)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639337"></a>

## UE::Geometry::TSmoothBoneWeights::ComputeEdgeWeightsIfNeeded

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 124 · prototype

```
void UE::Geometry::TSmoothBoneWeights::ComputeEdgeWeightsIfNeeded()
```

[Разбор связанной реализации](symbols-0638.md#sym-637169)

Комментарий исходника

```
Pre-compute edge weights if needed based on EdgeWeightMethod.
```

<a id="sym-639338"></a>

## UE::Geometry::TSmoothBoneWeights::TSmoothBoneWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 132 · prototype

```
UE::Geometry::TSmoothBoneWeights::TSmoothBoneWeights(const FDynamicMesh3 * InSourceMesh,TBoneWeightsDataSource<BoneIndexType,BoneWeightType> * InDataSource=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637166)

Комментарий исходника

```
@param InSourceMesh The mesh whose vertices contain bone weights data.
@param InDataSource The bone weights data.
```

<a id="sym-639339"></a>

## UE::Geometry::TSmoothBoneWeights::~TSmoothBoneWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 134 · prototype

```
UE::Geometry::TSmoothBoneWeights::~TSmoothBoneWeights()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639340"></a>

## UE::Geometry::TSmoothBoneWeights::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 137 · prototype

```
EOperationValidationResult UE::Geometry::TSmoothBoneWeights::Validate()
```

[Разбор связанной реализации](symbols-0638.md#sym-637168)

Комментарий исходника

```
@return EOperationValidationResult::Ok if we can apply operation, or error code if we cannot.
```

<a id="sym-639341"></a>

## UE::Geometry::TSmoothBoneWeights::SmoothWeightsAtVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 148 · prototype

```
bool UE::Geometry::TSmoothBoneWeights::SmoothWeightsAtVertex(const int32 VertexID,const BoneWeightType VertexFalloff,TMap<BoneIndexType,BoneWeightType> & OutFinalWeights)
```

[Разбор связанной реализации](symbols-0638.md#sym-637170)

Комментарий исходника

```
Compute smoothed weights at a vertex and return the result.

@param VertexID		  The vertex whose weights we are smoothing.
@param VertexFalloff   The lerp value between the old and the new weight.
@param OutFinalWeights The smoothed weights.

@return true if the algorithm succeeds, false if it failed or was canceled by the user.
```

<a id="sym-639342"></a>

## UE::Geometry::TSmoothBoneWeights::SmoothWeightsAtVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 162 · prototype

```
bool UE::Geometry::TSmoothBoneWeights::SmoothWeightsAtVertex(const int32 VertexID,const BoneWeightType VertexFalloff,const TSet<BoneIndexType> & LockedBones,TMap<BoneIndexType,BoneWeightType> & OutFinalWeights)
```

[Разбор связанной реализации](symbols-0638.md#sym-637171)

Комментарий исходника

```
Compute smoothed weights at a vertex and return the result.

@param VertexID		  The vertex whose weights we are smoothing.
@param VertexFalloff   The lerp value between the old and the new weight.
@param LockedBones	  The bones to exclude from the smooth op
@param OutFinalWeights The smoothed weights.

@return true if the algorithm succeeds, false if it failed or was canceled by the user.
```

<a id="sym-639343"></a>

## UE::Geometry::TSmoothBoneWeights::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 169 · prototype

```
bool UE::Geometry::TSmoothBoneWeights::Cancelled()
```

[Разбор связанной реализации](symbols-0638.md#sym-637167)

Комментарий исходника

```
@return if true, abort the computation.
```

<a id="sym-639344"></a>

## UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::FSmoothDynamicMeshVertexSkinWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 218 · prototype

```
UE_API UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::FSmoothDynamicMeshVertexSkinWeights(const FDynamicMesh3 * InSourceMesh,const FName InProfile)
```

[Разбор связанной реализации](symbols-0638.md#sym-637172)

Комментарий исходника

```
@param InSourceMesh The mesh whose vertices contain bone weights data.
@param InProfile    The name of the skin weights profile containing the bone weights data.
```

<a id="sym-639345"></a>

## UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::FSmoothDynamicMeshVertexSkinWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 224 · prototype

```
UE_API UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::FSmoothDynamicMeshVertexSkinWeights(const FDynamicMesh3 * InSourceMesh,FDynamicMeshVertexSkinWeightsAttribute * InAttribute)
```

[Разбор связанной реализации](symbols-0638.md#sym-637173)

Комментарий исходника

```
@param InSourceMesh The mesh whose vertices contain bone weights data.
@param InAttribute  The skin weight attribute containing the bone data.
```

<a id="sym-639346"></a>

## UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::~FSmoothDynamicMeshVertexSkinWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 226 · prototype

```
UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::~FSmoothDynamicMeshVertexSkinWeights()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639347"></a>

## UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 229 · prototype

```
UE_API EOperationValidationResult UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::Validate()
```

[Разбор связанной реализации](symbols-0638.md#sym-637174)

Комментарий исходника

```
@return EOperationValidationResult::Ok if we can apply operation, or error code if we cannot.
```

<a id="sym-639348"></a>

## UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::SmoothWeightsAtVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 240 · prototype

```
UE_API bool UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::SmoothWeightsAtVertex(const int32 VertexID,const float VertexFalloff)
```

[Разбор связанной реализации](symbols-0638.md#sym-637175)

Комментарий исходника

```
Compute smoothed weights at a vertex and write the result into FDynamicMeshVertexSkinWeightsAttribute passed 
upon construction.

@param VertexID		  The vertex whose weights we are smoothing.
@param VertexFalloff   The lerp value between the old and the new weight.

@return true if the algorithm succeeds, false if it failed or was canceled by the user.
```

<a id="sym-639349"></a>

## UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::SmoothWeightsAtVerticesWithinDistance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothBoneWeights.h, строка 254 · prototype

```
UE_API bool UE::Geometry::FSmoothDynamicMeshVertexSkinWeights::SmoothWeightsAtVerticesWithinDistance(const TArray<int32> & Vertices,const float Strength,const double FloodFillUpToDistance,const int32 NumIterations)
```

[Разбор связанной реализации](symbols-0638.md#sym-637176)

Комментарий исходника

```
Compute smoothed weights at vertices and neighbors within distance and write the result into 
FDynamicMeshVertexSkinWeightsAttribute passed upon construction.

@param Vertices		  		Array of vertex IDs we are smoothing weights for.
@param Strength 				The lerp value between the old and the new weight.
@param FloodFillUpToDistance	For every vertex in Vertices, find vertices that are within FloodFillUpToDistance 
								geodesic distance away and smooth them as well.
@param NumIterations			Number of times the smoothing will be run

@return true if the algorithm succeeds, false if it failed or was canceled by the user.
```

<a id="sym-639350"></a>

## UE::Geometry::FSmoothDynamicMeshAttributes::FSmoothDynamicMeshAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothDynamicMeshAttributes.h, строка 136 · prototype

```
UE_API UE::Geometry::FSmoothDynamicMeshAttributes::FSmoothDynamicMeshAttributes(const FDynamicMesh3 & InMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637178)

<a id="sym-639351"></a>

## UE::Geometry::FSmoothDynamicMeshAttributes::~FSmoothDynamicMeshAttributes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothDynamicMeshAttributes.h, строка 138 · prototype

```
UE::Geometry::FSmoothDynamicMeshAttributes::~FSmoothDynamicMeshAttributes()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639352"></a>

## UE::Geometry::FSmoothDynamicMeshAttributes::SmoothOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothDynamicMeshAttributes.h, строка 147 · prototype

```
bool UE::Geometry::FSmoothDynamicMeshAttributes::SmoothOverlay(TDynamicMeshOverlay<RealType,ElementSize> * InOverlay,const TArray<bool> & DimensionsToSmooth=TArray<bool> ())
```

[Разбор связанной реализации](symbols-0638.md#sym-637180)

Комментарий исходника

```
@param InOverlay Overlay to smooth
@param DimensionsToSmooth ElementSize array, where DimensionsToSmooth[Idx] is true if we want smooth the 
                          dimension Idx. If empty, we smooth all dimensions.
@return true if the algorithm succeeds, false if it failed or was canceled by the user.
```

<a id="sym-639353"></a>

## UE::Geometry::FSmoothDynamicMeshAttributes::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothDynamicMeshAttributes.h, строка 152 · prototype

```
UE_API bool UE::Geometry::FSmoothDynamicMeshAttributes::Cancelled()
```

[Разбор связанной реализации](symbols-0638.md#sym-637179)

Комментарий исходника

```
@return if true, abort the computation.
```

<a id="sym-639354"></a>

## UE::Geometry::FSmoothDynamicMeshAttributes::MeshVIDToSelectionIdx

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothDynamicMeshAttributes.h, строка 155 · function

```
int32 UE::Geometry::FSmoothDynamicMeshAttributes::MeshVIDToSelectionIdx(int32 VertexID) const
```

AST · строки 155–158

```
157 Возвращает !VIDToExpandedSelectionIdx.IsEmpty() && ensure(VIDToExpandedSelectionIdx.Contains(VertexID)) ? VIDToExpandedSelectionIdx[VertexID] : VertexID
```

<a id="sym-639355"></a>

## UE::Geometry::FSmoothHoleFiller::FSmoothHoleFiller

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothHoleFiller.h, строка 78 · prototype

```
UE_API UE::Geometry::FSmoothHoleFiller::FSmoothHoleFiller(FDynamicMesh3 & Mesh,const FEdgeLoop & FillLoop)
```

[Разбор связанной реализации](symbols-0638.md#sym-637189)

<a id="sym-639356"></a>

## UE::Geometry::FSmoothHoleFiller::Fill

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothHoleFiller.h, строка 82 · prototype

```
UE_API bool UE::Geometry::FSmoothHoleFiller::Fill(int32 GroupID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637192)

<a id="sym-639357"></a>

## UE::Geometry::FSmoothHoleFiller::SmoothAndRemeshPreserveRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothHoleFiller.h, строка 95 · prototype

```
UE_API void UE::Geometry::FSmoothHoleFiller::SmoothAndRemeshPreserveRegion(FMeshFaceSelection & tris,bool bFinal)
```

[Разбор связанной реализации](symbols-0638.md#sym-637193)

<a id="sym-639358"></a>

## UE::Geometry::FSmoothHoleFiller::SmoothAndRemesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothHoleFiller.h, строка 97 · prototype

```
UE_API void UE::Geometry::FSmoothHoleFiller::SmoothAndRemesh(FMeshFaceSelection & tris)
```

[Разбор связанной реализации](symbols-0638.md#sym-637194)

<a id="sym-639359"></a>

## UE::Geometry::FSmoothHoleFiller::ConstrainSubregionSeams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothHoleFiller.h, строка 99 · prototype

```
UE_API void UE::Geometry::FSmoothHoleFiller::ConstrainSubregionSeams(FSubRegionRemesher & Remesher,bool bConstrainROIBoundary)
```

[Разбор связанной реализации](symbols-0638.md#sym-637190)

<a id="sym-639360"></a>

## UE::Geometry::FSmoothHoleFiller::DefaultConfigureRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/SmoothHoleFiller.h, строка 101 · prototype

```
UE_API void UE::Geometry::FSmoothHoleFiller::DefaultConfigureRemesher(FSubRegionRemesher & Remesher,bool bConstrainROIBoundary)
```

[Разбор связанной реализации](symbols-0638.md#sym-637191)

<a id="sym-639361"></a>

## UE::Geometry::FTransferBoneWeights::FTransferBoneWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 221 · prototype

```
UE_API UE::Geometry::FTransferBoneWeights::FTransferBoneWeights(const FDynamicMesh3 * InSourceMesh,const FName & InSourceProfileName,const FDynamicMeshAABBTree3 * SourceBVH=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637198)

Комментарий исходника

```
@param InSourceMesh The mesh we are transferring weights from 
@param InSourceProfileName The profile name of the skin weight attribute we are transferring weights from.
@param SourceBVH Optional source mesh BVH. If not provided, one will be computed internally. 

@note Assumes that the InSourceMesh has bone attributes, use bIgnoreBoneAttributes flag to ignore the bone 
		 attributes and skip re-indexing.
```

<a id="sym-639362"></a>

## UE::Geometry::FTransferBoneWeights::~FTransferBoneWeights

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 225 · prototype

```
UE_API UE::Geometry::FTransferBoneWeights::~FTransferBoneWeights()
```

[Разбор связанной реализации](symbols-0638.md#sym-637199)

<a id="sym-639363"></a>

## UE::Geometry::FTransferBoneWeights::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 230 · prototype

```
UE_API EOperationValidationResult UE::Geometry::FTransferBoneWeights::Validate()
```

[Разбор связанной реализации](symbols-0638.md#sym-637201)

Комментарий исходника

```
@return EOperationValidationResult::Ok if we can apply operation, or error code if we cannot.
```

<a id="sym-639364"></a>

## UE::Geometry::FTransferBoneWeights::TransferWeightsToMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 245 · prototype

```
UE_API bool UE::Geometry::FTransferBoneWeights::TransferWeightsToMesh(FDynamicMesh3 & InOutTargetMesh,const FName & InTargetProfileName)
```

[Разбор связанной реализации](symbols-0638.md#sym-637202)

Комментарий исходника

```
Transfer the bone weights from the source mesh to the given target mesh and store the result in the skin weight  
attribute with the given profile name.

@param InOutTargetMesh	  Target mesh we are transfering weights into
@param InTargetProfileName Skin weight profile name we are writing into. If the profile with that name exists,  
						  then the data will be overwritten, otherwise a new attribute will be created.

@return true if the algorithm succeeds, false if it failed or was canceled by the user.

@note Assumes that the InOutTargetMesh has bone attributes, use bIgnoreBoneAttributes flag to ignore the bone 
		 attributes and skip re-indexing.
```

<a id="sym-639365"></a>

## UE::Geometry::FTransferBoneWeights::TransferWeightsToPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 259 · prototype

```
UE_API bool UE::Geometry::FTransferBoneWeights::TransferWeightsToPoint(UE::AnimationCore::FBoneWeights & OutWeights,const FVector3d & InPoint,const TMap<FName,uint16> * TargetBoneToIndex=nullptr,const FVector3f & InNormal=FVector3f::Zero ())
```

[Разбор связанной реализации](symbols-0638.md#sym-637213)

Комментарий исходника

```
Compute the bone weights for a given point using the ETransferBoneWeightsMethod::ClosestPointOnSurface algorithm.

@param OutWeights 		Bone weight computed for the input transformed point.
@param InPoint			Point for which we are computing the bone weight.
@param TargetBoneToIndex Optional map from the bone names to the bone indices of the target skeleton. 
							If null, the bone indices of the skinning weights will not be re-indexed after the transfer.
@param InNormal			Normal at the input point. Should be set if NormalThreshold >= 0.

@return true if the algorithm succeeds, false if it failed to find the matching point or was canceled by the user.
```

<a id="sym-639366"></a>

## UE::Geometry::FTransferBoneWeights::TransferWeightsToPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 280 · prototype

```
bool UE::Geometry::FTransferBoneWeights::TransferWeightsToPoint(TArray<BoneIndexType> & OutBones,TArray<BoneFloatWeightType> & OutWeights,const UE::Math::TVector<PosVectorType> & InPoint,const TMap<FName,uint16> * TargetBoneToIndex=nullptr,const UE::Math::TVector<NormalVectorType> & InNormal=UE::Math::TVector<NormalVectorType>::Zero ())
```

[Разбор связанной реализации](symbols-0638.md#sym-637214)

Комментарий исходника

```
Compute the bone weights for a given point using the ETransferBoneWeightsMethod::ClosestPointOnSurface algorithm.

@param OutBones			Array of bone indices. Array size is equal to the number of bone influences.
@param OutWeights		Array of bone weights. Array size is equal to the number of bone influences.
@param InPoint			Point for which we are computing the bone weight.
@param TargetBoneToIndex Optional map from the bone names to the bone indices of the target skeleton. 
							If null, the bone indices of the skinning weights will not be re-indexed after the transfer.
@param InNormal			Normal at the input point. Should be set if NormalThreshold >= 0.

@return true if the algorithm succeeds, false if it failed to find the matching point or was canceled by the user.

@note Add specialization in the source file for template types you want to use. 
		 Currently supporting int for BoneIndexType and float for BoneFloatWeightType, PosVectorType, NormalVectorType
```

<a id="sym-639367"></a>

## UE::Geometry::FTransferBoneWeights::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 288 · prototype

```
UE_API bool UE::Geometry::FTransferBoneWeights::Cancelled()
```

[Разбор связанной реализации](symbols-0638.md#sym-637200)

Комментарий исходника

```
@return if true, abort the computation.
```

<a id="sym-639368"></a>

## UE::Geometry::FTransferBoneWeights::FindClosestPointOnSourceSurface

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferBoneWeights.h, строка 296 · prototype

```
UE_API bool UE::Geometry::FTransferBoneWeights::FindClosestPointOnSourceSurface(const FVector3d & InPoint,const FTransformSRT3d & InToWorld,int32 & OutTriID,FVector3d & OutBary)
```

[Разбор связанной реализации](symbols-0638.md#sym-637215)

Комментарий исходника

```
Find the closest point on the surface of the source mesh and return the ID of the triangle containing it and its 
barycentric coordinates.

@return true if point is found, false otherwise
```

<a id="sym-639369"></a>

## UE::Geometry::FTransferVertexColorAttribute::FTransferVertexColorAttribute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 146 · prototype

```
UE_API UE::Geometry::FTransferVertexColorAttribute::FTransferVertexColorAttribute(const FDynamicMesh3 * InSourceMesh,const FDynamicMeshAABBTree3 * SourceBVH=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637223)

Комментарий исходника

```
@param InSourceMesh The mesh we are transferring colors from 
@param SourceBVH Optional source mesh BVH. If not provided, one will be computed internally. 

@note Assumes that the InSourceMesh has a primary colors attribute.
```

<a id="sym-639370"></a>

## UE::Geometry::FTransferVertexColorAttribute::~FTransferVertexColorAttribute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 148 · prototype

```
UE_API UE::Geometry::FTransferVertexColorAttribute::~FTransferVertexColorAttribute()
```

[Разбор связанной реализации](symbols-0638.md#sym-637224)

<a id="sym-639371"></a>

## UE::Geometry::FTransferVertexColorAttribute::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 153 · prototype

```
UE_API EOperationValidationResult UE::Geometry::FTransferVertexColorAttribute::Validate()
```

[Разбор связанной реализации](symbols-0638.md#sym-637226)

Комментарий исходника

```
@return EOperationValidationResult::Ok if we can apply operation, or error code if we cannot.
```

<a id="sym-639372"></a>

## UE::Geometry::FTransferVertexColorAttribute::TransferColorsToMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 162 · prototype

```
UE_API bool UE::Geometry::FTransferVertexColorAttribute::TransferColorsToMesh(FDynamicMesh3 & InOutTargetMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637227)

Комментарий исходника

```
Transfer the colors from the source mesh to the given target mesh and store the result in the primary colors attribute.

@param InOutTargetMesh	  Target mesh we are transferring colors into

@return true if the algorithm succeeds, false if it failed or was canceled by the user.
```

<a id="sym-639373"></a>

## UE::Geometry::FTransferVertexColorAttribute::TransferColorToPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 174 · prototype

```
UE_API bool UE::Geometry::FTransferVertexColorAttribute::TransferColorToPoint(FVector4f & OutColor,const FVector3d & InPoint,const FVector3f & InNormal=FVector3f::Zero ()) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637231)

Комментарий исходника

```
Compute the color for a given point using the ETransferMethod::ClosestPointOnSurface algorithm.

@param OutColor 		Color computed for the input transformed point.
@param InPoint		Point for which we are computing the color.
@param InNormal		Normal at the input point. Should be set if NormalThreshold >= 0.

@return true if the algorithm succeeds, false if it failed to find the matching point or was canceled by the user.
```

<a id="sym-639374"></a>

## UE::Geometry::FTransferVertexColorAttribute::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 179 · prototype

```
UE_API bool UE::Geometry::FTransferVertexColorAttribute::Cancelled()
```

[Разбор связанной реализации](symbols-0638.md#sym-637225)

Комментарий исходника

```
@return if true, abort the computation.
```

<a id="sym-639375"></a>

## UE::Geometry::FTransferVertexColorAttribute::FindClosestPointOnSourceSurface

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 187 · prototype

```
UE_API bool UE::Geometry::FTransferVertexColorAttribute::FindClosestPointOnSourceSurface(const FVector3d & InPoint,const FTransformSRT3d & InToWorld,int32 & OutTriID,FVector3d & OutBary) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637232)

Комментарий исходника

```
Find the closest point on the surface of the source mesh and return the ID of the triangle containing it and its 
barycentric coordinates.

@return true if point is found, false otherwise
```

<a id="sym-639376"></a>

## UE::Geometry::FTransferVertexColorAttribute::TransferUsingClosestPoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/TransferDynamicMeshAttributes.h, строка 193 · prototype

```
UE_API int32 UE::Geometry::FTransferVertexColorAttribute::TransferUsingClosestPoint(FDynamicMesh3 & InOutTargetMesh,const TUniquePtr<FMeshNormals> & InTargetMeshNormals)
```

[Разбор связанной реализации](symbols-0638.md#sym-637233)

Комментарий исходника

```
Transfer the colors from the source mesh to the given target mesh using the closest point algorithm.
@return the number of matching vertices / elements
```

<a id="sym-639377"></a>

## UE::Geometry::FUniformTessellate::FUniformTessellate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 105 · function

```
UE::Geometry::FUniformTessellate::FUniformTessellate(FDynamicMesh3 * OutMesh)
```

AST · строки 105–109

```
106 Инициализирует — : ResultMesh(OutMesh), bInPlace(true)
108 Пустое тело функции.
```

<a id="sym-639378"></a>

## UE::Geometry::FUniformTessellate::FUniformTessellate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 114 · function

```
UE::Geometry::FUniformTessellate::FUniformTessellate(const FDynamicMesh3 * Mesh,FDynamicMesh3 * OutMesh)
```

AST · строки 114–118

```
115 Инициализирует — : ResultMesh(OutMesh), Mesh(Mesh), bInPlace(false)
117 Пустое тело функции.
```

<a id="sym-639379"></a>

## UE::Geometry::FUniformTessellate::~FUniformTessellate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 120 · prototype

```
UE::Geometry::FUniformTessellate::~FUniformTessellate()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639380"></a>

## UE::Geometry::FUniformTessellate::ExpectedNumVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 123 · prototype

```
UE_API int32 UE::Geometry::FUniformTessellate::ExpectedNumVertices(const FDynamicMesh3 & Mesh,const int32 TessellationNum)
```

[Разбор связанной реализации](symbols-0638.md#sym-637344)

Комментарий исходника

```
@return The number of vertices after the tessellation.
```

<a id="sym-639381"></a>

## UE::Geometry::FUniformTessellate::ExpectedNumTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 126 · prototype

```
UE_API int32 UE::Geometry::FUniformTessellate::ExpectedNumTriangles(const FDynamicMesh3 & Mesh,const int32 TessellationNum)
```

[Разбор связанной реализации](symbols-0638.md#sym-637345)

Комментарий исходника

```
@return The number of triangles after the tessellation.
```

<a id="sym-639382"></a>

## UE::Geometry::FUniformTessellate::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 131 · function

```
EOperationValidationResult UE::Geometry::FUniformTessellate::Validate()
```

AST · строки 131–142

```
133 Объявляет — const bool bIsInvalid = bInPlace == false && (Mesh == nullptr || ResultMesh == nullptr);
134 Объявляет — const bool bIsInvalidInPlace = bInPlace && ResultMesh == nullptr;
136 Если (TessellationNum < 0 || bIsInvalid || bIsInvalidInPlace)
138   Возвращает EOperationValidationResult::Failed_UnknownReason
141 Возвращает EOperationValidationResult::Ok
```

<a id="sym-639383"></a>

## UE::Geometry::FUniformTessellate::Compute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 149 · prototype

```
UE_API bool UE::Geometry::FUniformTessellate::Compute()
```

[Разбор связанной реализации](symbols-0638.md#sym-637347)

Комментарий исходника

```
Generate tessellated geometry.

@return true if the algorithm succeeds, false if it failed or was cancelled by the user.
```

<a id="sym-639384"></a>

## UE::Geometry::FUniformTessellate::Cancelled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/UniformTessellate.h, строка 154 · prototype

```
UE_API bool UE::Geometry::FUniformTessellate::Cancelled()
```

[Разбор связанной реализации](symbols-0638.md#sym-637346)

Комментарий исходника

```
If this returns true, abort computation.
```

<a id="sym-639385"></a>

## UE::Geometry::FWeldEdgeSequence::FWeldEdgeSequence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 64 · function

```
UE::Geometry::FWeldEdgeSequence::FWeldEdgeSequence(FDynamicMesh3 * Mesh,FEdgeSpan SpanDiscard,FEdgeSpan SpanKeep)
```

AST · строки 64–69

```
65 Инициализирует — : Mesh(Mesh) , EdgeSpanToDiscard(SpanDiscard) , EdgeSpanToKeep(SpanKeep)
68 Пустое тело функции.
```

<a id="sym-639386"></a>

## UE::Geometry::FWeldEdgeSequence::~FWeldEdgeSequence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 70 · prototype

```
UE::Geometry::FWeldEdgeSequence::~FWeldEdgeSequence()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639387"></a>

## UE::Geometry::FWeldEdgeSequence::Weld

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 79 · prototype

```
UE_API EWeldResult UE::Geometry::FWeldEdgeSequence::Weld()
```

[Разбор связанной реализации](symbols-0638.md#sym-637348)

Комментарий исходника

```
Alters the existing mesh by welding two edge sequences, preserving sequence A.
Conditions the mesh by splitting edges and optionally deleting triangles.

@return EWeldResult::OK on success
```

<a id="sym-639388"></a>

## UE::Geometry::FWeldEdgeSequence::SplitEdgesToEqualizeSpanLengths

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 86 · prototype

```
UE_API EWeldResult UE::Geometry::FWeldEdgeSequence::SplitEdgesToEqualizeSpanLengths(FDynamicMesh3 & Mesh,FEdgeSpan & Span1,FEdgeSpan & Span2)
```

[Разбор связанной реализации](symbols-0638.md#sym-637351)

Комментарий исходника

```
Helper that splits the edges in the shorter span until the spans have the same number
 of edges. Weld() will automatically do this, but this is public in case the user wants
 to equalize spans that get concatenated together before all being welded at once.
```

<a id="sym-639389"></a>

## UE::Geometry::FWeldEdgeSequence::CheckInput

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 94 · prototype

```
UE_API EWeldResult UE::Geometry::FWeldEdgeSequence::CheckInput()
```

[Разбор связанной реализации](symbols-0638.md#sym-637349)

Комментарий исходника

```
Verifies validity of input edges by ensuring they are
correctly-oriented boundary edges

@return EWeldResult::OK on success
```

<a id="sym-639390"></a>

## UE::Geometry::FWeldEdgeSequence::SplitSmallerSpan

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 102 · prototype

```
UE_API EWeldResult UE::Geometry::FWeldEdgeSequence::SplitSmallerSpan()
```

[Разбор связанной реализации](symbols-0638.md#sym-637350)

Комментарий исходника

```
Splits largest edges of the span with fewest vertices so that
both input spans have an equal number of vertices and edges after 

@return EWeldResult::OK on success
```

<a id="sym-639391"></a>

## UE::Geometry::FWeldEdgeSequence::CheckForAndCollapseSideTriangles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 106 · prototype

```
UE_API EWeldResult UE::Geometry::FWeldEdgeSequence::CheckForAndCollapseSideTriangles()
```

[Разбор связанной реализации](symbols-0638.md#sym-637352)

<a id="sym-639392"></a>

## UE::Geometry::FWeldEdgeSequence::WeldEdgeSequence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WeldEdgeSequence.h, строка 113 · prototype

```
UE_API EWeldResult UE::Geometry::FWeldEdgeSequence::WeldEdgeSequence()
```

[Разбор связанной реализации](symbols-0638.md#sym-637354)

Комментарий исходника

```
Welds edge sequence together

@return EWeldResult::OK on success
```

<a id="sym-639393"></a>

## UE::Geometry::FWrapMesh::FWrapMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WrapMesh.h, строка 34 · prototype

```
UE_API UE::Geometry::FWrapMesh::FWrapMesh(const FDynamicMesh3 * InSourceMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637409)

<a id="sym-639394"></a>

## UE::Geometry::FWrapMesh::~FWrapMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WrapMesh.h, строка 36 · prototype

```
UE_API UE::Geometry::FWrapMesh::~FWrapMesh()
```

Реализация для этой записи пока не установлена.

<a id="sym-639395"></a>

## UE::Geometry::FWrapMesh::SetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WrapMesh.h, строка 69 · prototype

```
UE_API void UE::Geometry::FWrapMesh::SetMesh(const FDynamicMesh3 * InSourceMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637411)

<a id="sym-639396"></a>

## UE::Geometry::FWrapMesh::WrapToTargetShape

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WrapMesh.h, строка 71 · prototype

```
UE_API void UE::Geometry::FWrapMesh::WrapToTargetShape(const FDynamicMesh3 & TargetShape,const TArray<FWrapMeshCorrespondence> & SourceTargetVertexCorrespondences,FDynamicMesh3 & WrappedMesh) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637415)

<a id="sym-639397"></a>

## UE::Geometry::FWrapMesh::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Operations/WrapMesh.h, строка 74 · prototype

```
void UE::Geometry::FWrapMesh::Initialize()
```

[Разбор связанной реализации](symbols-0638.md#sym-637412)

<a id="sym-639398"></a>

## UE::Geometry::FDynamicMeshUVEditor::FDynamicMeshUVEditor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 43 · prototype

```
UE_API UE::Geometry::FDynamicMeshUVEditor::FDynamicMeshUVEditor(FDynamicMesh3 * MeshIn,int32 UVLayerIndex,bool bCreateIfMissing)
```

[Разбор связанной реализации](symbols-0638.md#sym-637416)

Комментарий исходника

```
Construct UV Editor for a UV Overlay of the given Mesh.
@param UVLayerIndex index of target UV layer
@param bCreateIfMissing if true, target UV layers up to UVLayerIndex will be created if it is not there. Otherwise UVOverlay will be nullptr and class is incomplete.
```

<a id="sym-639399"></a>

## UE::Geometry::FDynamicMeshUVEditor::FDynamicMeshUVEditor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 48 · prototype

```
UE_API UE::Geometry::FDynamicMeshUVEditor::FDynamicMeshUVEditor(FDynamicMesh3 * MeshIn,FDynamicMeshUVOverlay * UVOverlayIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637417)

Комментарий исходника

```
Construct UV Editor for a UV Overlay of the given Mesh.
```

<a id="sym-639400"></a>

## UE::Geometry::FDynamicMeshUVEditor::GetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 51 · function

```
FDynamicMesh3 * UE::Geometry::FDynamicMeshUVEditor::GetMesh()
```

AST · строки 51–51

```
51 Возвращает Mesh
```

<a id="sym-639401"></a>

## UE::Geometry::FDynamicMeshUVEditor::GetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 52 · function

```
const FDynamicMesh3 * UE::Geometry::FDynamicMeshUVEditor::GetMesh() const
```

AST · строки 52–52

```
52 Возвращает Mesh
```

<a id="sym-639402"></a>

## UE::Geometry::FDynamicMeshUVEditor::GetOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 54 · function

```
FDynamicMeshUVOverlay * UE::Geometry::FDynamicMeshUVEditor::GetOverlay()
```

AST · строки 54–54

```
54 Возвращает UVOverlay
```

<a id="sym-639403"></a>

## UE::Geometry::FDynamicMeshUVEditor::GetOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 55 · function

```
const FDynamicMeshUVOverlay * UE::Geometry::FDynamicMeshUVEditor::GetOverlay() const
```

AST · строки 55–55

```
55 Возвращает UVOverlay
```

<a id="sym-639404"></a>

## UE::Geometry::FDynamicMeshUVEditor::CreateUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 60 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::CreateUVLayer(int32 UVLayerIndex)
```

[Разбор связанной реализации](symbols-0638.md#sym-637418)

Комментарий исходника

```
Create specified UVLayer if it does not exist
```

<a id="sym-639405"></a>

## UE::Geometry::FDynamicMeshUVEditor::AddUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 65 · prototype

```
UE_API int32 UE::Geometry::FDynamicMeshUVEditor::AddUVLayer()
```

[Разбор связанной реализации](symbols-0638.md#sym-637419)

Комментарий исходника

```
Append new UV layer to the end of the array, returning the newly added index, or -1 if at max layers already
```

<a id="sym-639406"></a>

## UE::Geometry::FDynamicMeshUVEditor::SwitchActiveLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 70 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SwitchActiveLayer(int32 UVLayerIndex)
```

[Разбор связанной реализации](symbols-0638.md#sym-637420)

Комментарий исходника

```
Switch to new layer
```

<a id="sym-639407"></a>

## UE::Geometry::FDynamicMeshUVEditor::RemoveUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 75 · prototype

```
UE_API int32 UE::Geometry::FDynamicMeshUVEditor::RemoveUVLayer()
```

[Разбор связанной реализации](symbols-0638.md#sym-637421)

Комментарий исходника

```
Remove active layer, setting active layer to highest, preceeding layer. Will not remove the final layer from the mesh. Returns the resulting active layer index.
```

<a id="sym-639408"></a>

## UE::Geometry::FDynamicMeshUVEditor::ResetUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 80 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::ResetUVs()
```

[Разбор связанной реализации](symbols-0638.md#sym-637422)

Комментарий исходника

```
Clear UVs for all triangles on active layer
```

<a id="sym-639409"></a>

## UE::Geometry::FDynamicMeshUVEditor::ResetUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 85 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::ResetUVs(const TArray<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0638.md#sym-637423)

Комментарий исходника

```
Clear UVs for given triangles on active layer
```

<a id="sym-639410"></a>

## UE::Geometry::FDynamicMeshUVEditor::CopyUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 90 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::CopyUVLayer(FDynamicMeshUVOverlay * FromUVOverlay)
```

[Разбор связанной реализации](symbols-0638.md#sym-637424)

Комментарий исходника

```
Copy UVs from another overlay
```

<a id="sym-639411"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetToPerVertexUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 98 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SetToPerVertexUVs(TArray<int32> & VertexToUVOut,bool & bIsIdentityMapOut,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637426)

Комментарий исходника

```
Initialize UV topology to be one UV per vertex. UVs are initialized to (0,0)
@param VertexToUVOut returned new overlay UV ID for each mesh Vertex ID (array size is mesh MaxVertexID)
@param bIsIdentityMapOut returned as true if UV ID == Vertex ID for every vertex  (even if there are gaps)
```

<a id="sym-639412"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetPerTriangleUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 104 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SetPerTriangleUVs(const TArray<int32> & Triangles,double ScaleFactor=1.0,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637428)

Комментарий исходника

```
Create new UV island for each Triangle, by planar projection onto plane of Triangle. No transforms/etc are applied.
```

<a id="sym-639413"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetPerTriangleUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 109 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SetPerTriangleUVs(double ScaleFactor=1.0,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637429)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs by planar projection to ProjectionFrame. No transforms/etc are applied.
```

<a id="sym-639414"></a>

## UE::Geometry::FDynamicMeshUVEditor::TransformUVElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 114 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::TransformUVElements(const TArray<int32> & ElementIDs,TFunctionRef<FVector2f (const FVector2f &)> TransformFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637425)

Комментарий исходника

```
Apply arbitrary transform to UV elements
```

<a id="sym-639415"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 120 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromProjection(const TArray<int32> & Triangles,const FFrame3d & ProjectionFrame,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637430)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs by planar projection to ProjectionFrame. No transforms/etc are applied.
```

<a id="sym-639416"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromPlanarProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 127 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromPlanarProjection(const TArray<int32> & Triangles,TFunctionRef<FVector3d (const FVector3d &)> PointTransform,const FFrame3d & ProjectionFrame,const FVector2d & Dimensions,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637432)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs by planar projection to ProjectionFrame. 
PointTransform is applied to points before projectiong onto ProjectionFrame X/Y axes
Projected U/V coordinates are divided by Dimensions.X/Y
```

<a id="sym-639417"></a>

## UE::Geometry::FDynamicMeshUVEditor::FExpMapOptions::FExpMapOptions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 140 · function

```
UE::Geometry::FDynamicMeshUVEditor::FExpMapOptions::FExpMapOptions()
```

AST · строки 140–144

```
142 Записывает в NormalSmoothingRounds значение 0
143 Записывает в NormalSmoothingAlpha значение 0.25f
```

<a id="sym-639418"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromExpMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 152 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromExpMap(const TArray<int32> & Triangles,const FExpMapOptions & Options=FExpMapOptions (),FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637436)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs for that island using Discrete Exponential Map.
ExpMap center-point is calculated by finding maximum (Dijkstra-approximated) geodesic distance from border of island.
@warning computes a single ExpMap, so input triangle set must be connected, however this is not verified internally
```

<a id="sym-639419"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromExpMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 160 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromExpMap(const TArray<int32> & Triangles,TFunctionRef<FVector3d (const FVector3d &)> PointTransform,const FFrame3d & ProjectionFrame,const FVector2d & Dimensions,int32 NormalSmoothingRounds=0,double NormalSmoothingAlpha=0.5,double FrameNormalBlendWeight=0,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637437)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs for that island using Discrete Exponential Map.
ExpMap center-point is calculated by finding maximum (Dijkstra-approximated) geodesic distance from border of island.
@warning computes a single ExpMap, so input triangle set must be connected, however this is not verified internally
```

<a id="sym-639420"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundaryConformal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 175 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundaryConformal(const TArray<int32> & Triangles,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637439)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs for that island using Discrete Natural Conformal Map (equivalent to Least-Squares Conformal Map)
@warning computes a single parameterization, so input triangle set must be connected, however this is not verified internally
```

<a id="sym-639421"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundaryConformal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 183 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundaryConformal(const TArray<int32> & Triangles,bool bUseExistingUVTopology,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637440)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs for that island using Discrete Natural Conformal Map (equivalent to Least-Squares Conformal Map)
@param Triangles list of triangles
@param bUseExistingUVTopology if true, re-solve for existing UV set, rather than constructing per-vertex UVs from triangle set. Allows for solving w/ partial seams, interior cuts, etc. 
@warning computes a single parameterization, so input triangle set must be connected, however this is not verified internally
```

<a id="sym-639422"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundaryConformal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 193 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundaryConformal(const TArray<int32> & Triangles,const TSet<int32> & PinnedElementIDs,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637441)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs for that island using Discrete Natural Conformal Map (equivalent to Least-Squares Conformal Map).
Using this overload implies that we're re-solving for existing UV set rather than constructing per-vertex UVs from triangle set,
since pinned elements rely on existing values.
@param Triangles list of triangles
@param PinnedElementIDs Elements for which to use unmodified UV values.
@warning computes a single parameterization, so input triangle set must be connected, however this is not verified internally
```

<a id="sym-639423"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundarySpectralConformal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 202 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromFreeBoundarySpectralConformal(const TArray<int32> & Triangles,bool bUseExistingUVTopology,bool bPreserveIrregularity,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637442)

Комментарий исходника

```
Create new UV island for given Triangles, and set UVs for that island using Spectral Conformal Map.
@param Triangles list of triangles
@param bUseExistingUVTopology if true, re-solve for existing UV set, rather than constructing per-vertex UVs from triangle set. Allows for solving w/ partial seams, interior cuts, etc. 
@param bPreserveIrregularity if true, reduces distortion for meshes with triangles of vastly different sizes.
@warning computes a single parameterization, so input triangle set must be connected, however this is not verified internally
```

<a id="sym-639424"></a>

## UE::Geometry::FDynamicMeshUVEditor::MakeSureUVsAreSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 208 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::MakeSureUVsAreSet(const TSet<int32> & Triangles,FUVEditResult * Result=nullptr,TSet<int32> * ChangedTrianglesOut=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637444)

Комментарий исходника

```
Initializes any uninitialized triangles in the set to per-vertex (0,0) UVs. Doesn't clear or modify any existing 
 UVs, and only operates on the given set.
```

<a id="sym-639425"></a>

## UE::Geometry::FDynamicMeshUVEditor::RemoveSeamsAtEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 216 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::RemoveSeamsAtEdges(const TSet<int32> & EidsToRemoveAsSeams)
```

[Разбор связанной реализации](symbols-0638.md#sym-637445)

Комментарий исходника

```
Merge existing UV topology with a set of edges, removing seams at edges if they exist within the UV topology.

@param EidsToRemoveAsSeams list of edges to remove seams from
@return true on success
```

<a id="sym-639426"></a>

## UE::Geometry::FDynamicMeshUVEditor::CreateSeamsAtEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 229 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::CreateSeamsAtEdges(const TSet<int32> & EidsToMakeIntoSeams,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637446)

Комментарий исходника

```
Cut existing UV topology with a set of edges. This allows for creating partial seams/darts, interior cuts, etc.

Avoids creating bowties. In cases where an edge is not next to any present or future seams/borders, some
adjacent edge will be picked to be made into a seam as well, since it's impossible to make the original
into a seam otherwise.

@param EidsToMakeIntoSeams list of edges to turn into seams
@param Result if non-null, list of new UV elements created along the path will be stored here (not ordered)
@return true on success
```

<a id="sym-639427"></a>

## UE::Geometry::FDynamicMeshUVEditor::MakeIsland

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 244 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::MakeIsland(const TSet<int32> & TidsToMakeIntoIsland,FUVEditResult * Result=nullptr,TSet<int32> * ChangedTrianglesOut=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637447)

Комментарий исходника

```
Takes the currently selected triangles and makes a separate UV island out of them, i.e. any interior seams
 are removed, and seams are added around the boundary of the selection. If the selection is not connected
 in the mesh, islands will be created for each connected component of selected triangles. If some of the 
 selected triangles have unset UVs, they will be initialized to per-vertex zero UVs for the purposes of
 creating an island.

@param TidsToMakeIntoIsland Triangles in the mesh
@param Result if non-null, list of new UV elements created for new seams, or to initialize UVs.
@param ChangedTrianglesOut Optional output of triangles that had their UVs changed. Currently this is a conservative
  superset, so some might not have actually changed. Not cleared before use.
@return true on success
```

<a id="sym-639428"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromBoxProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 252 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromBoxProjection(const TArray<int32> & Triangles,TFunctionRef<FVector3d (const FVector3d &)> PointTransform,const FFrame3d & BoxFrame,const FVector3d & BoxDimensions,int32 MinIslandTriCount=2,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637449)

Комментарий исходника

```
Set UVs by box projection. Triangles will be grouped to "best" box face
PointTransform is applied to points before projectiong onto ProjectionFrame X/Y axes
Projected U/V coordinates are divided by Dimensions.X/Y
@param MinIslandTriCount Any UV island with fewer triangles than this count will be merged into a neighbouring island
```

<a id="sym-639429"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromCylinderProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 260 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromCylinderProjection(const TArray<int32> & Triangles,TFunctionRef<FVector3d (const FVector3d &)> PointTransform,const FFrame3d & CylFrame,const FVector3d & CylDimensions,float CylinderSplitAngle,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637457)

Комментарий исходника

```
Set UVs by cylinder projection. Triangles will be grouped to cylinder endcaps or side based on CylinderSplitAngle.
PointTransform is applied to points before projectiong onto ProjectionFrame X/Y axes
Projected U/V coordinates are divided by Dimensions.X/Y
```

<a id="sym-639430"></a>

## UE::Geometry::FDynamicMeshUVEditor::TransferTriangleUVsFromMeshViaDirectionProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 287 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::TransferTriangleUVsFromMeshViaDirectionProjection(TArrayView<const int32> Triangles,TFunctionRef<FVector3d (const FVector3d &)> TransformTargetToSourceSpacePosition,const FVector3d & ProjectionDirection,double ProjectionOffset,TFunctionRef<FVector3d (const FVector3d &)> TransformProjectionToSourceSpaceVector,const FDynamicMeshAABBTree3 & SourceMeshSpatial,int32 SourceMeshUVChannel,const FTransferFromMeshViaProjectionSettings & Settings,FUVEditResult * Result=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637433)

Комментарий исходника

```
Transfer UVs from a source mesh by projecting along the specified direction
@param Triangles Triangles to update with new UVs
@param TransformTargetToSourceSpacePosition Transform to take target mesh vertices to the space of the source mesh
@param ProjectionDirection Direction to project, in local space of TargetMesh
@param ProjectionOffset Distance to offset from TargetMesh vertices before projecting
@param TransformProjectionToSourceSpaceVector Transform to take the ProjectionDirection to the source mesh space
@param SourceMeshSpatial AABB Tree of source mesh
@param SourceMeshUVChannel UV Channel to read from on source mesh
@param Settings Projection settings
@param Result If non-null, contains new UV elements IDs created on target mesh
```

<a id="sym-639431"></a>

## UE::Geometry::FDynamicMeshUVEditor::ScaleUVAreaTo3DArea

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 299 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::ScaleUVAreaTo3DArea(const TArray<int32> & Triangles,bool bRecenterAtOrigin,float ScaleFactor=1.0f)
```

[Разбор связанной реализации](symbols-0638.md#sym-637461)

Комментарий исходника

```
Compute the UV-space and 3D area of the given Triangles, and then scale the UV area to be equvalent
to the 3D area. Scaling is around the center of the UV bounding box.
@param bRecenterAtOrigin if true, UVs are translated after scaling such that the UV bounding box center is at (0,0)
@param ScaleFactor Additional scale factor to multiply into resulting UVs
```

<a id="sym-639432"></a>

## UE::Geometry::FDynamicMeshUVEditor::ScaleUVAreaToBoundingBox

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 308 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::ScaleUVAreaToBoundingBox(const TArray<int32> & Triangles,const FAxisAlignedBox2f & BoundingBox,bool bPreserveAspectRatio,bool bRecenterAtBoundingBox)
```

[Разбор связанной реализации](symbols-0638.md#sym-637462)

Комментарий исходника

```
Scale UVs of the given triangles to fit within the provided provided bounding box.
@param BoundingBox the 2D bounding box to constraint the requested UVs within.
@param bPreserveAspectRatio if true, when scaling UVs, maintain original aspect ratio instead of fitting to box bounds
@param bRecenterAtBoundingBox if true, UVs are translated such that their centroid is at the bounding box center
```

<a id="sym-639433"></a>

## UE::Geometry::FDynamicMeshUVEditor::AutoOrientUVArea

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 316 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::AutoOrientUVArea(const TArray<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0638.md#sym-637464)

Комментарий исходника

```
Compute an oriented UV-space bounding box for the given Triangles, and then rotate the UVs such that the
box is aligned with the X axis. 
The UV-space box is found by computing the 2D Convex Hull and then finding the hull edge that results in the minimal box.
```

<a id="sym-639434"></a>

## UE::Geometry::FDynamicMeshUVEditor::QuickPack

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 322 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::QuickPack(int32 TargetTextureResolution=512,float GutterSize=1.0f)
```

[Разбор связанной реализации](symbols-0638.md#sym-637465)

Комментарий исходника

```
Pack UVs into unit rectangle
```

<a id="sym-639435"></a>

## UE::Geometry::FDynamicMeshUVEditor::UDIMPack

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 329 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::UDIMPack(int32 TargetTextureResolution=512,float GutterSize=1.0f,const FVector2i & UDIMCoordsIn=FVector2i (0,0),const TArray<int32> * Triangles=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637466)

Комментарий исходника

```
Pack specific UVs triangles into the specific unit rectangle at the specified index
@param UDIMCoordsIn Which unit rectangle tile should the UVs be packed in, indicated by the coordinate of it's lower left hand corner
@param Triangles Which UV triangles to pack, all triangles if nullptr
```

<a id="sym-639436"></a>

## UE::Geometry::FDynamicMeshUVEditor::EstimateGeodesicCenterFrameVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 340 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::EstimateGeodesicCenterFrameVertex(const FDynamicMesh3 & Mesh,FFrame3d & FrameOut,int32 & VertexIDOut,bool bAlignToUnitAxes=true)
```

[Разбор связанной реализации](symbols-0638.md#sym-637434)

Комментарий исходника

```
Compute geodesic center of given Mesh
@return true if a central vertex was found (but if false, will still give a frame for *some* vertex as long as there is at least one vertex in the mesh)
```

<a id="sym-639437"></a>

## UE::Geometry::FDynamicMeshUVEditor::EstimateGeodesicCenterFrameVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 346 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::EstimateGeodesicCenterFrameVertex(const FDynamicMesh3 & Mesh,const TArray<int32> & Triangles,FFrame3d & FrameOut,int32 & VertexIDOut,bool bAlignToUnitAxes=true)
```

[Разбор связанной реализации](symbols-0638.md#sym-637435)

Комментарий исходника

```
Compute geodesic center of given Mesh triangles (assumes they are connected)
@return true if a central vertex was found (but if false, will still give a frame for *some* vertex as long as there is at least one triangle)
```

<a id="sym-639438"></a>

## UE::Geometry::FDynamicMeshUVEditor::DetermineAreaFromUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 352 · prototype

```
UE_API double UE::Geometry::FDynamicMeshUVEditor::DetermineAreaFromUVs(const FDynamicMeshUVOverlay & UVOverlay,const TArray<int32> & Triangles,FAxisAlignedBox2f * BoundingBox=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637467)

Комментарий исходника

```
Compute the occupied 2D area for the UVs for the specified triangles and channel.
@param BoundingBox if not null, return the overall bounding box of the UVs for the specified triangles along with the exact area occupied.
```

<a id="sym-639439"></a>

## UE::Geometry::FDynamicMeshUVEditor::TransformTriangleSelectionUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 357 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::TransformTriangleSelectionUVs(FDynamicMeshUVOverlay & UVOverlay,TConstArrayView<int32> Triangles,TFunctionRef<FVector2f (const FVector2f &)> TransformFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637468)

Комментарий исходника

```
Transform UVs of the specified triangles
```

<a id="sym-639440"></a>

## UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromConformal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 372 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVEditor::SetTriangleUVsFromConformal(const TArray<int32> & Triangles,const FSetUVsFromConformalOptions & Options,FUVEditResult * Result)
```

[Разбор связанной реализации](symbols-0638.md#sym-637443)

Комментарий исходника

```
Helper method to solve either the Least Squares Conformal Map or the Spectral Conformal Map problems.
```

<a id="sym-639441"></a>

## UE::Geometry::FDynamicMeshUVEditor::SplitBowtiesOnUVElements

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/DynamicMeshUVEditor.h, строка 375 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUVEditor::SplitBowtiesOnUVElements(TArray<int32> & UVElementIDs,bool bAddNewElementsToInputArray=true)
```

[Разбор связанной реализации](symbols-0638.md#sym-637456)

Комментарий исходника

```
Helper to split bowties on element IDs
```

<a id="sym-639442"></a>

## UE::Geometry::FMeshPlanarSymmetry::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 39 · prototype

```
UE_API bool UE::Geometry::FMeshPlanarSymmetry::Initialize(FDynamicMesh3 * Mesh,FDynamicMeshAABBTree3 * Spatial,FFrame3d SymmetryFrameIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637491)

Комментарий исходника

```
Given a Mesh, an AABBTree, and a Symmetry Plane/Frame, detect any pairs of vertices with
planar/mirror-symmetry relationships, as well as "on plane" vertices
@return false if any non-on-plane vertex fails to find a match.
```

<a id="sym-639443"></a>

## UE::Geometry::FMeshPlanarSymmetry::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 45 · prototype

```
UE_API bool UE::Geometry::FMeshPlanarSymmetry::Initialize(FDynamicMesh3 * Mesh,const FAxisAlignedBox3d & Bounds,FFrame3d SymmetryFrameIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637492)

Комментарий исходника

```
Given a Mesh and its bounding box, and a Symmetry Plane/Frame, detect any pairs of vertices with
planar/mirror-symmetry relationships, as well as "on plane" vertices
@return false if any non-on-plane vertex fails to find a match.
```

<a id="sym-639444"></a>

## UE::Geometry::FMeshPlanarSymmetry::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 53 · prototype

```
UE_API bool UE::Geometry::FMeshPlanarSymmetry::Initialize(FDynamicMesh3 * Mesh,const FAxisAlignedBox3d & Bounds,FFrame3d SymmetryFrameIn,bool bForceComputeVertexPairs)
```

[Разбор связанной реализации](symbols-0638.md#sym-637493)

Комментарий исходника

```
Given a Mesh and its bounding box, and a Symmetry Plane/Frame, detect any pairs of vertices with
planar/mirror-symmetry relationships, as well as "on plane" vertices
@param bForceComputeVertexPairs Computes vertex pairs even if the mesh doesn't pass quick full symmetry test
@return false if any non-on-plane vertex fails to find a match.
```

<a id="sym-639445"></a>

## UE::Geometry::FMeshPlanarSymmetry::FindPlaneAndInitialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 62 · prototype

```
UE_API bool UE::Geometry::FMeshPlanarSymmetry::FindPlaneAndInitialize(FDynamicMesh3 * Mesh,const FAxisAlignedBox3d & Bounds,FFrame3d & SymmetryFrameOut,TArrayView<const FVector3d> PreferredNormals=TArrayView<const FVector3d> ())
```

[Разбор связанной реализации](symbols-0638.md#sym-637473)

Комментарий исходника

```
Given a Mesh and its bounding box, find a Symmetry Plane/Frame and detect any pairs of vertices with
planar/mirror-symmetry relationships, as well as "on plane" vertices
@param SymmetryFrameOut Returns the discovered symmetry frame by reference, if one was found.
@param PreferredNormals Optionally try to find a symmetry frame aligned to any normals passed in to this array. Tries the normals in order, so the first normal that fits (if any) will be used.
@return false if any non-on-plane vertex fails to find a match.
```

<a id="sym-639446"></a>

## UE::Geometry::FMeshPlanarSymmetry::GetMirroredPosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 67 · prototype

```
UE_API FVector3d UE::Geometry::FMeshPlanarSymmetry::GetMirroredPosition(const FVector3d & Position) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637495)

Комментарий исходника

```
@return the input Point mirrored across the Symmetry plane
```

<a id="sym-639447"></a>

## UE::Geometry::FMeshPlanarSymmetry::GetMirroredAxis

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 72 · prototype

```
UE_API FVector3d UE::Geometry::FMeshPlanarSymmetry::GetMirroredAxis(const FVector3d & Axis) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637496)

Комментарий исходника

```
@return the input Vector/Axis mirrored across the Symmetry plane
```

<a id="sym-639448"></a>

## UE::Geometry::FMeshPlanarSymmetry::GetMirroredOrientation

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 77 · prototype

```
UE_API FQuaterniond UE::Geometry::FMeshPlanarSymmetry::GetMirroredOrientation(const FQuaterniond & Orientation) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637497)

Комментарий исходника

```
@return the input Quaternion mirrored across the Symmetry plane
```

<a id="sym-639449"></a>

## UE::Geometry::FMeshPlanarSymmetry::GetPositiveSideFrame

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 82 · prototype

```
UE_API FFrame3d UE::Geometry::FMeshPlanarSymmetry::GetPositiveSideFrame(FFrame3d FromFrame) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637494)

Комментарий исходника

```
@return the input Frame mirrored to the "positive" side (unchanged if it is already on the positive side)
```

<a id="sym-639450"></a>

## UE::Geometry::FMeshPlanarSymmetry::FullSymmetryUpdate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 89 · prototype

```
UE_API void UE::Geometry::FMeshPlanarSymmetry::FullSymmetryUpdate()
```

[Разбор связанной реализации](symbols-0638.md#sym-637504)

Комментарий исходника

```
Update all the symmetry vertex positions based on their Positive-side pair vertex.
Also snap all on-plane vertices to the symmetry plane
```

<a id="sym-639451"></a>

## UE::Geometry::FMeshPlanarSymmetry::ValidateSymmetry

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 93 · prototype

```
UE_API bool UE::Geometry::FMeshPlanarSymmetry::ValidateSymmetry(const FDynamicMesh3 & TestMesh) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637501)

Комментарий исходника

```
@return true if the TestMesh vertices match the current tracked vertex symmetry correspondence (i.e., the TestMesh vertex IDs match the known correspondence, and have the expected mirror symmetry)
```

<a id="sym-639452"></a>

## UE::Geometry::FMeshPlanarSymmetry::ValidateSymmetry

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 96 · prototype

```
UE_API bool UE::Geometry::FMeshPlanarSymmetry::ValidateSymmetry(const FDynamicMesh3 & TestMesh,TConstArrayView<int32> VertexROI) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637502)

Комментарий исходника

```
@return true if the TestMesh vertices in VertexROI match the current tracked vertex symmetry correspondence (i.e., the vertex IDs match the known correspondence, and have the expected mirror symmetry)
```

<a id="sym-639453"></a>

## UE::Geometry::FMeshPlanarSymmetry::__anon8a698c890102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 113 · function

```
UE::Geometry::FMeshPlanarSymmetry::__anon8a698c890102(int32)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — []
113 Возвращает false
```

<a id="sym-639454"></a>

## UE::Geometry::FMeshPlanarSymmetry::GetMirrorVertexROI

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 113 · prototype

```
UE_API void UE::Geometry::FMeshPlanarSymmetry::GetMirrorVertexROI(const TArray<int> & VertexROI,TArray<int> & MirrorVertexROIOut,bool bForceSameSizeWithGaps,TFunctionRef<bool (int32 VID)> ShouldExcludeVertex=[](int32){}) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637498)

Комментарий исходника

```
Computes list of vertices that are mirror-constrained to vertices in VertexROI.
If bForceSameSizeWithGaps is true, MirrorVertexROIOut will be the same size as VertexROI, and -1 is stored 
for vertices in VertexROI that are source vertices, or on the symmetry plane, or excluded by ShouldExcludeVertex().
Otherwise those vertices are skipped.

@param ShouldExcludeVertex Optional filter to exclude vertices: takes vertex ID, returns true if the vertex should not be added to the ROI, false otherwise
```

<a id="sym-639455"></a>

## UE::Geometry::FMeshPlanarSymmetry::ApplySymmetryPlaneConstraints

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 119 · prototype

```
UE_API void UE::Geometry::FMeshPlanarSymmetry::ApplySymmetryPlaneConstraints(const TArray<int> & VertexIndices,TArray<FVector3d> & VertexPositionsInOut) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637499)

Комментарий исходника

```
For any vertices in VertexIndices that are on-plane, take the position in VertexPositionsInOut, apply the
on-plane constraint, and return the constrained position in VertexPositionsInOut  (ie VertexPositionsInOut is updated to new positions)
```

<a id="sym-639456"></a>

## UE::Geometry::FMeshPlanarSymmetry::ComputeSymmetryConstrainedPositions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 127 · prototype

```
UE_API void UE::Geometry::FMeshPlanarSymmetry::ComputeSymmetryConstrainedPositions(const TArray<int> & SourceVertexROI,const TArray<int> & MirrorVertexROI,const TArray<FVector3d> & SourceVertexPositions,TArray<FVector3d> & MirrorVertexPositionsOut) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637503)

Комментарий исходника

```
Given the pairing (SourceVertexROI, SourceVertexPositions), compute the symmetry-constrained vertex positions for
MirrorVertexROI and store in MirrorVertexPositionsOut. This function assumes that the MirrorVertexROI was computed
by calling GetMirrorVertexROI(SourceVertexROI, MirrorVertexROI, bForceSameSizeWithGaps=true), ie all the arrays
must be the same length
```

<a id="sym-639457"></a>

## UE::Geometry::FMeshPlanarSymmetry::UpdateSourceVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 155 · prototype

```
UE_API void UE::Geometry::FMeshPlanarSymmetry::UpdateSourceVertex(int32 VertexID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637505)

<a id="sym-639458"></a>

## UE::Geometry::FMeshPlanarSymmetry::UpdatePlaneVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 156 · prototype

```
UE_API void UE::Geometry::FMeshPlanarSymmetry::UpdatePlaneVertex(int32 VertexID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637506)

<a id="sym-639459"></a>

## UE::Geometry::FMeshPlanarSymmetry::AssignMatches

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 161 · prototype

```
bool UE::Geometry::FMeshPlanarSymmetry::AssignMatches(const FDynamicMesh3 * Mesh,const TPointHashGrid3d<int32> & VertexHash,const TArray<FVector3d> & InvariantFeatures,FFrame3d SymmetryFrameIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637484)

Комментарий исходника

```
Helper for computing + assigning symmetry matches
```

<a id="sym-639460"></a>

## UE::Geometry::FMeshPlanarSymmetry::ComputeMeshInfo

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 162 · prototype

```
void UE::Geometry::FMeshPlanarSymmetry::ComputeMeshInfo(const FDynamicMesh3 * Mesh,const FAxisAlignedBox3d & Bounds,TArray<FVector3d> & InvariantFeaturesOut,FVector3d & MeshCentroidOut)
```

[Разбор связанной реализации](symbols-0638.md#sym-637469)

<a id="sym-639461"></a>

## UE::Geometry::FMeshPlanarSymmetry::Validate

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 163 · prototype

```
bool UE::Geometry::FMeshPlanarSymmetry::Validate(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637471)

<a id="sym-639462"></a>

## UE::Geometry::FMeshPlanarSymmetry::SetErrorScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshPlanarSymmetry.h, строка 181 · prototype

```
void UE::Geometry::FMeshPlanarSymmetry::SetErrorScale(const FAxisAlignedBox3d & Bounds)
```

[Разбор связанной реализации](symbols-0638.md#sym-637472)

<a id="sym-639463"></a>

## UE::Geometry::FMeshRegionGraph::__anon59d5fcd70102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 39 · function

```
UE::Geometry::FMeshRegionGraph::__anon59d5fcd70102(int, int)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает true
```

<a id="sym-639464"></a>

## UE::Geometry::FMeshRegionGraph::BuildFromComponents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 36 · prototype

```
UE_API void UE::Geometry::FMeshRegionGraph::BuildFromComponents(const FDynamicMesh3 & Mesh,const FMeshConnectedComponents & Components,TFunctionRef<int32 (int32)> ExternalIDFunc,TFunctionRef<bool (int32,int32)> TrisConnectedPredicate=[](int,int){})
```

[Разбор связанной реализации](symbols-0638.md#sym-637507)

Комментарий исходника

```
Build a region graph for a Mesh using the given ConnectedComponents
@param ExternalIDFunc This allows the client to provide an integer ID that will be associated with each Region - called with the region index in Components
```

<a id="sym-639465"></a>

## UE::Geometry::FMeshRegionGraph::__anon59d5fcd70202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 48 · function

```
UE::Geometry::FMeshRegionGraph::__anon59d5fcd70202(int, int)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает true
```

<a id="sym-639466"></a>

## UE::Geometry::FMeshRegionGraph::BuildFromTriangleSets

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 45 · prototype

```
UE_API void UE::Geometry::FMeshRegionGraph::BuildFromTriangleSets(const FDynamicMesh3 & Mesh,const TArray<TArray<int32>> & TriangleSets,TFunctionRef<int32 (int32)> ExternalIDFunc,TFunctionRef<bool (int32,int32)> TrisConnectedPredicate=[](int,int){})
```

[Разбор связанной реализации](symbols-0638.md#sym-637508)

Комментарий исходника

```
Build a region graph for a Mesh using the given triangle sets
@param ExternalIDFunc This allows the client to provide an integer ID that will be associated with each Region - called with the region index in TriangleSets
```

<a id="sym-639467"></a>

## UE::Geometry::FMeshRegionGraph::MaxRegionIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 53 · function

```
int32 UE::Geometry::FMeshRegionGraph::MaxRegionIndex() const
```

Возвращает результат Regions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Regions.Num()
```

<a id="sym-639468"></a>

## UE::Geometry::FMeshRegionGraph::IsRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 58 · function

```
int32 UE::Geometry::FMeshRegionGraph::IsRegion(int32 RegionIdx) const
```

AST · строки 58–58

```
58 Возвращает RegionIdx >= 0 && RegionIdx < Regions.Num() && Regions[RegionIdx].bValid
```

<a id="sym-639469"></a>

## UE::Geometry::FMeshRegionGraph::GetExternalID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 63 · function

```
int32 UE::Geometry::FMeshRegionGraph::GetExternalID(int32 RegionIdx) const
```

AST · строки 63–63

```
63 Возвращает IsRegion(RegionIdx) ? Regions[RegionIdx].ExternalID : -1
```

<a id="sym-639470"></a>

## UE::Geometry::FMeshRegionGraph::GetRegionTriCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 68 · function

```
int32 UE::Geometry::FMeshRegionGraph::GetRegionTriCount(int32 RegionIdx) const
```

AST · строки 68–68

```
68 Возвращает IsRegion(RegionIdx) ? Regions[RegionIdx].Triangles.Num() : 0
```

<a id="sym-639471"></a>

## UE::Geometry::FMeshRegionGraph::GetRegionTris

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 73 · function

```
const TArray<int32> & UE::Geometry::FMeshRegionGraph::GetRegionTris(int32 RegionIdx) const
```

Границы Ctags · строки 73–73

```
73 Возвращает IsRegion(RegionIdx) ? Regions[RegionIdx].Triangles : EmptyTriSet
```

<a id="sym-639472"></a>

## UE::Geometry::FMeshRegionGraph::GetNeighbours

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 78 · prototype

```
UE_API TArray<int32> UE::Geometry::FMeshRegionGraph::GetNeighbours(int32 RegionIdx) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637509)

Комментарий исходника

```
@return list of Neigbour Region Indices for a Region
```

<a id="sym-639473"></a>

## UE::Geometry::FMeshRegionGraph::AreRegionsConnected

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 83 · prototype

```
UE_API bool UE::Geometry::FMeshRegionGraph::AreRegionsConnected(int32 RegionAIndex,int32 RegionBIndex) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637510)

Комментарий исходника

```
@return true if the two regions are adjacent, ie they share an edge on at least one triangle
```

<a id="sym-639474"></a>

## UE::Geometry::FMeshRegionGraph::AreTrianglesConnected

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 86 · function

```
bool UE::Geometry::FMeshRegionGraph::AreTrianglesConnected(int32 TriangleA,int32 TriangleB) const
```

AST · строки 86–89

```
88 Возвращает TriangleToRegionMap[TriangleA] == TriangleToRegionMap[TriangleB]
```

<a id="sym-639475"></a>

## UE::Geometry::FMeshRegionGraph::MergeSmallRegions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 96 · prototype

```
UE_API bool UE::Geometry::FMeshRegionGraph::MergeSmallRegions(int32 SmallThreshold,TFunctionRef<float (int32 SmallRgnIdx,int32 NbrRgnIdx)> RegionSimilarityFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637511)

Комментарий исходника

```
Incrementally merge regions with a triangle count below the given SmallThreshold.
A Small region is merged to it's most-similar neighbour, as defined by RegionSimilarityFunc.
The merge order is sorted by largest Similarity, ie most-similar regions are merged first.
```

<a id="sym-639476"></a>

## UE::Geometry::FMeshRegionGraph::MergeRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 104 · prototype

```
UE_API bool UE::Geometry::FMeshRegionGraph::MergeRegion(int32 RemoveRgnIdx,int32 MergeToRgnIdx)
```

[Разбор связанной реализации](symbols-0638.md#sym-637515)

Комментарий исходника

```
Merge one existing Region into another
@param RemoveRgnIdx this region will be removed
@param MergeToRgnIdx this region will be added to
```

<a id="sym-639477"></a>

## UE::Geometry::FMeshRegionGraph::OptimizeBorders

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 112 · prototype

```
UE_API bool UE::Geometry::FMeshRegionGraph::OptimizeBorders(int32 MaxRounds=25)
```

[Разбор связанной реализации](symbols-0638.md#sym-637518)

Комментарий исходника

```
Optimize region borders by swapping triangles. The swap criteria is, if 2/3 of the
neighbours of a given Triangle in region A are both in region B, swap it to region B.
This swapping process is repeated in rounds, MaxRounds times.
@return true if any swaps were applied
```

<a id="sym-639478"></a>

## UE::Geometry::FMeshRegionGraph::MoveRegionTris

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 119 · function

```
TArray<int32> && UE::Geometry::FMeshRegionGraph::MoveRegionTris(int32 RegionIdx)
```

Возвращает результат MoveTemp с аргументами Regions[RegionIdx].Triangles. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–119

```
119 Возвращает MoveTemp(Regions[RegionIdx].Triangles)
```

<a id="sym-639479"></a>

## UE::Geometry::FMeshRegionGraph::BuildNeigbours

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 151 · prototype

```
UE_API void UE::Geometry::FMeshRegionGraph::BuildNeigbours(int32 RegionIdx)
```

[Разбор связанной реализации](symbols-0638.md#sym-637520)

<a id="sym-639480"></a>

## UE::Geometry::FMeshRegionGraph::MergeSmallRegionsPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 153 · prototype

```
UE_API bool UE::Geometry::FMeshRegionGraph::MergeSmallRegionsPass(int32 SmallThreshold,TFunctionRef<float (int32 SmallRgnIdx,int32 NbrRgnIdx)> RegionSimilarityFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637512)

<a id="sym-639481"></a>

## UE::Geometry::FMeshRegionGraph::MergeRegionUnsafe

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshRegionGraph.h, строка 158 · prototype

```
bool UE::Geometry::FMeshRegionGraph::MergeRegionUnsafe(int32 RemoveRgnIdx,int32 MergeToRgnIdx)
```

[Разбор связанной реализации](symbols-0638.md#sym-637516)

Комментарий исходника

```
MergeRegion without validation, for internal use where we know the inputs are valid neighbors
```

<a id="sym-639482"></a>

## UE::Geometry::FDynamicMeshUDIMClassifier::FDynamicMeshUDIMClassifier

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUDIMClassifier.h, строка 25 · prototype

```
UE_API UE::Geometry::FDynamicMeshUDIMClassifier::FDynamicMeshUDIMClassifier(const FDynamicMeshUVOverlay * UVOverlay,TOptional<TArray<int32>> Selection=TOptional<TArray<int32>> ())
```

[Разбор связанной реализации](symbols-0638.md#sym-637522)

<a id="sym-639483"></a>

## UE::Geometry::FDynamicMeshUDIMClassifier::ActiveTiles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUDIMClassifier.h, строка 27 · prototype

```
UE_API TArray<FVector2i> UE::Geometry::FDynamicMeshUDIMClassifier::ActiveTiles() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637523)

<a id="sym-639484"></a>

## UE::Geometry::FDynamicMeshUDIMClassifier::TidsForTile

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUDIMClassifier.h, строка 28 · prototype

```
UE_API TArray<int32> UE::Geometry::FDynamicMeshUDIMClassifier::TidsForTile(FVector2i TileIndexIn) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637524)

<a id="sym-639485"></a>

## UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyTrianglesToUDIM

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUDIMClassifier.h, строка 30 · prototype

```
UE_API FVector2i UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyTrianglesToUDIM(const FDynamicMeshUVOverlay * UVOverlay,TArray<int32> Tids)
```

[Разбор связанной реализации](symbols-0638.md#sym-637525)

<a id="sym-639486"></a>

## UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyBoundingBoxToUDIM

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUDIMClassifier.h, строка 31 · prototype

```
UE_API FVector2i UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyBoundingBoxToUDIM(const FDynamicMeshUVOverlay * UVOverlay,const FAxisAlignedBox2d & BoundingBox)
```

[Разбор связанной реализации](symbols-0638.md#sym-637527)

<a id="sym-639487"></a>

## UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyPointToUDIM

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUDIMClassifier.h, строка 32 · prototype

```
UE_API FVector2i UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyPointToUDIM(const FVector2f & UVPoint)
```

[Разбор связанной реализации](symbols-0638.md#sym-637528)

<a id="sym-639488"></a>

## UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyUDIMs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUDIMClassifier.h, строка 36 · prototype

```
UE_API void UE::Geometry::FDynamicMeshUDIMClassifier::ClassifyUDIMs()
```

[Разбор связанной реализации](symbols-0638.md#sym-637529)

<a id="sym-639489"></a>

## UE::Geometry::FDynamicMeshUVPacker::FDynamicMeshUVPacker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVPacking.h, строка 51 · prototype

```
UE_API UE::Geometry::FDynamicMeshUVPacker::FDynamicMeshUVPacker(FDynamicMeshUVOverlay * UVOverlay)
```

[Разбор связанной реализации](symbols-0638.md#sym-637537)

<a id="sym-639490"></a>

## UE::Geometry::FDynamicMeshUVPacker::FDynamicMeshUVPacker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVPacking.h, строка 52 · prototype

```
UE_API UE::Geometry::FDynamicMeshUVPacker::FDynamicMeshUVPacker(FDynamicMeshUVOverlay * UVOverlay,TUniquePtr<TArray<int32>> && TidsToRepackIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637538)

<a id="sym-639491"></a>

## UE::Geometry::FDynamicMeshUVPacker::StandardPack

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVPacking.h, строка 60 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVPacker::StandardPack()
```

[Разбор связанной реализации](symbols-0638.md#sym-637539)

Комментарий исходника

```
Standard UnrealEngine UV layout, similar to that used for Lightmap UVs. 
All UV islands are packed into standard positive-unit-square.
Only supports single-pixel border size.
```

<a id="sym-639492"></a>

## UE::Geometry::FDynamicMeshUVPacker::StackPack

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVPacking.h, строка 67 · prototype

```
UE_API bool UE::Geometry::FDynamicMeshUVPacker::StackPack()
```

[Разбор связанной реализации](symbols-0638.md#sym-637541)

Комментарий исходника

```
Uniformly scale all UV islands so that the largest fits in positive-unit-square,
and translate each islands separately so that it's bbox-min is at the origin.
So the islands are "stacked" and all fit in the unit box.
```

<a id="sym-639493"></a>

## UE::Geometry::FDynamicMeshUVPacker::CollectUVIslandsToPack

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVPacking.h, строка 72 · prototype

```
UE_API FMeshConnectedComponents UE::Geometry::FDynamicMeshUVPacker::CollectUVIslandsToPack(const FUVOverlayView & MeshView)
```

[Разбор связанной реализации](symbols-0638.md#sym-637543)

<a id="sym-639494"></a>

## UE::MeshUVTransforms::RecenterScale

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVTransforms.h, строка 30 · prototype

```
void UE::MeshUVTransforms::RecenterScale(FDynamicMeshUVOverlay * UVOverlay,const TArray<int32> & UVElementIDs,EIslandPositionType NewPosition,double UVScale)
```

[Разбор связанной реализации](symbols-0638.md#sym-637545)

Комментарий исходника

```
Recenter given UV element IDs using given IslandPositionType strategy (based on centroid, bounding-box, etc)
and then apply uniform scaling
```

<a id="sym-639495"></a>

## UE::MeshUVTransforms::FitToBox

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVTransforms.h, строка 37 · prototype

```
void UE::MeshUVTransforms::FitToBox(FDynamicMeshUVOverlay * UVOverlay,const TArray<int32> & UVElementIDs,const FAxisAlignedBox2d & Box,bool bUniformScale=true)
```

[Разбор связанной реализации](symbols-0638.md#sym-637547)

Комментарий исходника

```
Fit given UV element IDs inside the specified Box. 
@param bUniformScale if false, UVs will be non-uniformly scaled to maximally fill the box
```

<a id="sym-639496"></a>

## UE::MeshUVTransforms::FitToBox

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVTransforms.h, строка 43 · prototype

```
void UE::MeshUVTransforms::FitToBox(FDynamicMeshUVOverlay * UVOverlay,const FAxisAlignedBox2d & Box,bool bUniformScale=true)
```

[Разбор связанной реализации](symbols-0638.md#sym-637548)

Комментарий исходника

```
Fit all UV element IDs of the UV Overlay inside the specified Box.
@param bUniformScale if false, UVs will be non-uniformly scaled to maximally fill the box
```

<a id="sym-639497"></a>

## UE::MeshUVTransforms::MakeSeamsDisjoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/MeshUVTransforms.h, строка 50 · prototype

```
void UE::MeshUVTransforms::MakeSeamsDisjoint(FDynamicMeshUVOverlay * UVOverlay)
```

[Разбор связанной реализации](symbols-0638.md#sym-637549)

Комментарий исходника

```
For all UV seam elements, apply a small displacement so that they have unique positions. 
This allows unwelding/re-welding the UVs without breaking the seams (which is horrible but necessary in some cases)
```

<a id="sym-639498"></a>

## UE::Geometry::FPatchBasedMeshUVGenerator::AutoComputeUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/PatchBasedMeshUVGenerator.h, строка 73 · prototype

```
FGeometryResult UE::Geometry::FPatchBasedMeshUVGenerator::AutoComputeUVs(FDynamicMesh3 & TargetMesh,FDynamicMeshUVOverlay & TargetUVOverlay,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637551)

Комментарий исходника

```
Top-level driver function, automatically computes UVs on the given TargetMesh and stores in the
given TargetUVOverlay, using the steps below, based on the parameters above
@return result information, which may include warnings/etc
```

<a id="sym-639499"></a>

## UE::Geometry::FPatchBasedMeshUVGenerator::ComputeInitialMeshPatches

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/PatchBasedMeshUVGenerator.h, строка 83 · prototype

```
bool UE::Geometry::FPatchBasedMeshUVGenerator::ComputeInitialMeshPatches(FDynamicMesh3 & TargetMesh,FMeshConnectedComponents & InitialComponentsOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637553)

Комментарий исходника

```
Compute a decomposition of TargetMesh into many small patches (driven by TargetPatchCount).
@param InitialComponentsOut returned decomposition into triangle sets
@return true on success
```

<a id="sym-639500"></a>

## UE::Geometry::FPatchBasedMeshUVGenerator::ComputeIslandsByRegionMerging

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/PatchBasedMeshUVGenerator.h, строка 97 · prototype

```
bool UE::Geometry::FPatchBasedMeshUVGenerator::ComputeIslandsByRegionMerging(FDynamicMesh3 & TargetMesh,FDynamicMeshUVOverlay & TargetUVOverlay,const FMeshConnectedComponents & InitialComponents,TArray<TArray<int32>> & IslandsOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637556)

Комментарий исходника

```
Incrementally combine existing mesh patches into larger patches that meet the various criteria defined
by the parameters above.
Note: This overload always outputs all islands (i.e., equivalent to calling the other overload with bOnlyOutputMergedRegions=false)

@param InitialComponents the initial mesh patches, ie triangle lists
@param IslandsOut the set of output mesh patches / triangle lists
@return false if catastrophic failure ocurred (ie IslandsOut is invalid) or if Progress was cancelled
```

<a id="sym-639501"></a>

## UE::Geometry::FPatchBasedMeshUVGenerator::ComputeIslandsByRegionMerging

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/PatchBasedMeshUVGenerator.h, строка 113 · prototype

```
bool UE::Geometry::FPatchBasedMeshUVGenerator::ComputeIslandsByRegionMerging(FDynamicMesh3 & TargetMesh,FDynamicMeshUVOverlay & TargetUVOverlay,const FMeshConnectedComponents & InitialComponents,bool bOnlyOutputMergedRegions,TArray<TArray<int32>> & IslandsOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637557)

Комментарий исходника

```
Incrementally combine existing mesh patches into larger patches that meet the various criteria defined
by the parameters above

@param InitialComponents the initial mesh patches, ie triangle lists
@param bOnlyOutputMergedRegions whether to restrict IslandsOut to just the regions where components were merged, skipping unchanged islands
@param IslandsOut the set of output mesh patches / triangle lists
@return false if catastrophic failure ocurred (ie IslandsOut is invalid) or if Progress was cancelled
```

<a id="sym-639502"></a>

## UE::Geometry::FPatchBasedMeshUVGenerator::ComputeUVsFromTriangleSets

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/PatchBasedMeshUVGenerator.h, строка 127 · prototype

```
int32 UE::Geometry::FPatchBasedMeshUVGenerator::ComputeUVsFromTriangleSets(FDynamicMesh3 & TargetMesh,FDynamicMeshUVOverlay & TargetUVOverlay,const TArray<TArray<int32>> & TriangleSets,TArray<bool> & bValidUVsComputedOut,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637569)

Комментарий исходника

```
Calculate UVs for the input mesh patches of TargetMesh and store in TargetUVOVerlay
@param TriangleSets the set of desired UV islands, defined as triangle lists
@param bValidUVsComputedOut output list of booleans the same length as TriangleSets, set to false if UV computation failed for that island
@return number of failed UV islands, 0 if all were successful, and -1 if Progress was cancelled
```

<a id="sym-639503"></a>

## UE::Geometry::FDynamicMeshUVTransfer::FDynamicMeshUVTransfer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 25 · function

```
UE::Geometry::FDynamicMeshUVTransfer::FDynamicMeshUVTransfer(const FDynamicMesh3 * SourceMeshIn,FDynamicMesh3 * DestinationMeshIn,int32 UVLayerIndexIn)
```

AST · строки 25–28

```
27 Инициализирует — : FDynamicMeshUVTransfer(SourceMeshIn, DestinationMeshIn, UVLayerIndexIn, UVLayerIndexIn)
28 Пустое тело функции.
```

<a id="sym-639504"></a>

## UE::Geometry::FDynamicMeshUVTransfer::FDynamicMeshUVTransfer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 30 · prototype

```
UE::Geometry::FDynamicMeshUVTransfer::FDynamicMeshUVTransfer(const FDynamicMesh3 * SourceMeshIn,FDynamicMesh3 * DestinationMeshIn,int32 SourceUVLayerIndex,int32 DestUVLayerIndex)
```

[Разбор связанной реализации](symbols-0638.md#sym-637570)

<a id="sym-639505"></a>

## UE::Geometry::FDynamicMeshUVTransfer::TransferSeams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 57 · prototype

```
bool UE::Geometry::FDynamicMeshUVTransfer::TransferSeams(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0638.md#sym-637571)

<a id="sym-639506"></a>

## UE::Geometry::FDynamicMeshUVTransfer::TransferSeamsAndUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 58 · prototype

```
bool UE::Geometry::FDynamicMeshUVTransfer::TransferSeamsAndUVs(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0638.md#sym-637572)

<a id="sym-639507"></a>

## UE::Geometry::FDynamicMeshUVTransfer::InitializeHashGrid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 66 · prototype

```
void UE::Geometry::FDynamicMeshUVTransfer::InitializeHashGrid()
```

[Разбор связанной реализации](symbols-0638.md#sym-637573)

<a id="sym-639508"></a>

## UE::Geometry::FDynamicMeshUVTransfer::GetCorrespondingDestVid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 68 · prototype

```
int32 UE::Geometry::FDynamicMeshUVTransfer::GetCorrespondingDestVid(int32 SourceVid)
```

[Разбор связанной реализации](symbols-0638.md#sym-637574)

Комментарий исходника

```
Should only be called after InitializeHashGrid
```

<a id="sym-639509"></a>

## UE::Geometry::FDynamicMeshUVTransfer::ResetDestinationUVTopology

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 70 · prototype

```
void UE::Geometry::FDynamicMeshUVTransfer::ResetDestinationUVTopology(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0638.md#sym-637576)

<a id="sym-639510"></a>

## UE::Geometry::FDynamicMeshUVTransfer::PerformSeamTransfer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 71 · prototype

```
bool UE::Geometry::FDynamicMeshUVTransfer::PerformSeamTransfer(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0638.md#sym-637578)

<a id="sym-639511"></a>

## UE::Geometry::FDynamicMeshUVTransfer::PerformElementsTransfer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVTransfer.h, строка 74 · prototype

```
bool UE::Geometry::FDynamicMeshUVTransfer::PerformElementsTransfer(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0638.md#sym-637581)

Комментарий исходника

```
Expects PerformSeamTransfer to have been called so that seams are transferred, and
SourceEidToDestinationEndpointEidsVids and SourceBoundaryElements are initialized
```

<a id="sym-639512"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVUnwrapMeshUtil.h, строка 12 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-639513"></a>

## UE::Geometry::UVUnwrapMeshUtil::GenerateUVUnwrapMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVUnwrapMeshUtil.h, строка 24 · prototype

```
void UE::Geometry::UVUnwrapMeshUtil::GenerateUVUnwrapMesh(const FDynamicMeshUVOverlay & UVOverlay,FDynamicMesh3 & UnwrapMeshOut,TFunctionRef<FVector3d (const FVector2f &)> UVToVertPosition)
```

[Разбор связанной реализации](symbols-0638.md#sym-637586)

Комментарий исходника

```
Given a UV overlay, generate a mesh out of the overlay using the given UV to 3d position function.
The resulting mesh's vertex IDs will match the overlay element IDs, and the triangle IDs will match
the overlay triangle IDs. The mesh will have a UV overlay of its own that will match the source overlay
except for the parent verts.
```

<a id="sym-639514"></a>

## UE::Geometry::UVUnwrapMeshUtil::UpdateUVUnwrapMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVUnwrapMeshUtil.h, строка 35 · prototype

```
void UE::Geometry::UVUnwrapMeshUtil::UpdateUVUnwrapMesh(const FDynamicMeshUVOverlay & UVOverlayIn,FDynamicMesh3 & UnwrapMeshOut,TFunctionRef<FVector3d (const FVector2f &)> UVToVertPosition,const TArray<int32> * ChangedElementIDs=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637587)

Комментарий исходника

```
Given a mesh that corresponds to an overlay with an exact mapping of triangle IDs and element IDs to
vertex IDs (i.e. one generated by GenerateUVUnwrapMesh), update the vertex locations and triangle
connectivity of the mesh.

@param ChangedElementIDs If not null, only update vertex locations corresponding to the given elements.
@param ChangedConnectivityTids If not null, only update triangle connectivity corresponding to the given triangle IDs.
```

<a id="sym-639515"></a>

## UE::Geometry::UVUnwrapMeshUtil::UpdateUVUnwrapMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVUnwrapMeshUtil.h, строка 46 · prototype

```
void UE::Geometry::UVUnwrapMeshUtil::UpdateUVUnwrapMesh(const FDynamicMesh3 & SourceUnwrapMesh,FDynamicMesh3 & DestUnwrapMesh,const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637589)

Комментарий исходника

```
Given a copy of a UV Unwrap mesh whose positions and connectivity have been updated, update the
destination unwrap mesh. Note that SourceUnwrapMesh is expected to have its overlay already updated.

@param ChangedVids If not null, only update elements corresponding to the given vertex IDs.
@param ChangedConnectivityTids If not null, only update triangle connectivity corresponding to the given triangle IDs.
```

<a id="sym-639516"></a>

## UE::Geometry::UVUnwrapMeshUtil::UpdateUVOverlayFromUnwrapMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVUnwrapMeshUtil.h, строка 57 · prototype

```
void UE::Geometry::UVUnwrapMeshUtil::UpdateUVOverlayFromUnwrapMesh(const FDynamicMesh3 & UnwrapMeshIn,FDynamicMeshUVOverlay & UVOverlayOut,TFunctionRef<FVector2f (const FVector3d &)> VertPositionToUV,const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637591)

Комментарий исходника

```
Given a mesh that corresponds to an overlay with an exact mapping of triangle IDs and element IDs to
vertex IDs (i.e. one generated by GenerateUVUnwrapMesh), update the element values and connectivity
of the overlay.

@param ChangedVids If not null, only update elements corresponding to the given vertex IDs.
@param ChangedConnectivityTids If not null, only update triangle connectivity corresponding to the given triangle IDs.
```

<a id="sym-639517"></a>

## UE::Geometry::UVUnwrapMeshUtil::UpdateOverlayFromOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVUnwrapMeshUtil.h, строка 72 · prototype

```
void UE::Geometry::UVUnwrapMeshUtil::UpdateOverlayFromOverlay(const FDynamicMeshUVOverlay & OverlayIn,FDynamicMeshUVOverlay & OverlayOut,bool bParentVertsIdentical,const TArray<int32> * ChangedElements=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637594)

Комментарий исходника

```
Given two overlays that have the same triangle IDs, copy all or part of one overlay into another.

@param bSameParentVerts If true, underlying meshes have same connectivity/id's, meaning that overlays
  have same parent verts, and we can use a simple copy when updating everything. Can be set true when 
  copying between a canonical/preview version of the same mesh, but must be false when copying between
  an unwrap mesh and an applied mesh.
@param ChangedVids If not null, only update elements corresponding to the given vertex IDs.
@param ChangedConnectivityTids If not null, only update triangle connectivity corresponding to the given triangle IDs.
```

<a id="sym-639518"></a>

## UE::Geometry::UVUnwrapMeshUtil::DoesUnwrapMatchOverlay

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Parameterization/UVUnwrapMeshUtil.h, строка 86 · prototype

```
bool UE::Geometry::UVUnwrapMeshUtil::DoesUnwrapMatchOverlay(const FDynamicMeshUVOverlay & OverlayIn,const FDynamicMesh3 & UnwrapMeshIn,TFunctionRef<FVector3d (const FVector2f &)> UVToVertPosition,double Tolerance=0)
```

[Разбор связанной реализации](symbols-0638.md#sym-637597)

Комментарий исходника

```
Checks that the vertices in the unwrap correspond to elements in the overlay in both ID and value, and that
set triangles in the overlay correspond to triangles in the unwrap.

The fail mode is a template parameter so that we can do compile time branching. The function will return on
the first mismatch it finds.

@param Tolerance Used in comparing the expected unwrap position to the actual unwrap position for an element/vertex
```

<a id="sym-639519"></a>

## UE::Geometry::ITriangleGroupSetAdapter::~ITriangleGroupSetAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 27 · prototype

```
UE_API UE::Geometry::ITriangleGroupSetAdapter::~ITriangleGroupSetAdapter()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639520"></a>

## UE::Geometry::ITriangleGroupSetAdapter::GetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 29 · prototype

```
const FDynamicMesh3 * UE::Geometry::ITriangleGroupSetAdapter::GetMesh() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637605)

Комментарий исходника

```
@return Mesh this GroupSetAdapter references.
```

<a id="sym-639521"></a>

## UE::Geometry::ITriangleGroupSetAdapter::GetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 31 · prototype

```
int32 UE::Geometry::ITriangleGroupSetAdapter::GetGroup(const int32 TriangleID) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639522"></a>

## UE::Geometry::ITriangleGroupSetAdapter::SetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 33 · prototype

```
void UE::Geometry::ITriangleGroupSetAdapter::SetGroup(const int32 TriangleID,const int32 GroupID,FDynamicMesh3 & WritableMesh)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639523"></a>

## UE::Geometry::ITriangleGroupSetAdapter::GetMaxGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 35 · prototype

```
UE_API int32 UE::Geometry::ITriangleGroupSetAdapter::GetMaxGroupID() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637604)

<a id="sym-639524"></a>

## UE::Geometry::ITriangleGroupSetAdapter::ITriangleGroupSetAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 39 · prototype

```
UE_API UE::Geometry::ITriangleGroupSetAdapter::ITriangleGroupSetAdapter(const FDynamicMesh3 * InMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637602)

Комментарий исходника

```
Initialize a GroupSetAdapter for the given Mesh.
```

<a id="sym-639525"></a>

## UE::Geometry::FPolygroupLayerAdapter::FPolygroupLayerAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 53 · prototype

```
UE_API UE::Geometry::FPolygroupLayerAdapter::FPolygroupLayerAdapter(const FDynamicMesh3 * InMesh,const FDynamicMeshPolygroupAttribute * Attribute)
```

[Разбор связанной реализации](symbols-0638.md#sym-637606)

Комментарий исходника

```
Initialize a FPolygroupLayerAdapter for given Mesh and specific Polygroup attribute layer.
```

<a id="sym-639526"></a>

## UE::Geometry::FPolygroupLayerAdapter::GetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 55 · prototype

```
int32 UE::Geometry::FPolygroupLayerAdapter::GetGroup(const int32 TriangleID) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637607)

Комментарий исходника

```
@return Group ID for a TriangleID.
```

<a id="sym-639527"></a>

## UE::Geometry::FPolygroupLayerAdapter::SetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 57 · prototype

```
void UE::Geometry::FPolygroupLayerAdapter::SetGroup(const int32 TriangleID,const int32 NewGroupID,FDynamicMesh3 & WritableMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637608)

Комментарий исходника

```
Set the Group ID for a TriangleID.
```

<a id="sym-639528"></a>

## UE::Geometry::FPolygroupLayerAdapter::GetLayerIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 63 · prototype

```
int32 UE::Geometry::FPolygroupLayerAdapter::GetLayerIndex() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637609)

Комментарий исходника

```
@return index of current PolygroupAttribute into Mesh AttributeSet, or -1 if this information does not exist.
```

<a id="sym-639529"></a>

## UE::Geometry::FTriangleReadOnlyAttributeAdapter::FTriangleReadOnlyAttributeAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 80 · function

```
UE::Geometry::FTriangleReadOnlyAttributeAdapter::FTriangleReadOnlyAttributeAdapter(const FDynamicMesh3 * InMesh,const TriangleAttributeType * InAttribute)
```

AST · строки 80–101

```
81 Инициализирует — : ITriangleGroupSetAdapter(InMesh) , TriangleAttribute(InAttribute)
84 Вызывает check(CheckValidity())
86 Объявляет — AttribValueType DefaultValue = const_cast<TriangleAttributeType*>(InAttribute)->GetDefaultAttributeValue();
87 Вызывает ValueToID.Emplace(DefaultValue, MaxGroupID)
88 Вызывает IDToValue.Emplace(MaxGroupID, DefaultValue)
89 Операция — MaxGroupID++
91 Перебор — for (int32 TriangleID : Mesh->TriangleIndicesItr())
93   Объявляет — const ValueType Value = TriangleAttribute->GetValue(TriangleID);
94   Если (!ValueToID.Contains(Value))
96     Вызывает ValueToID.Emplace(Value, MaxGroupID)
97     Вызывает IDToValue.Emplace(MaxGroupID, Value)
98     Операция — MaxGroupID++
```

<a id="sym-639530"></a>

## UE::Geometry::FTriangleReadOnlyAttributeAdapter::GetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 104 · function

```
int32 UE::Geometry::FTriangleReadOnlyAttributeAdapter::GetGroup(const int32 TriangleID) const
```

AST · строки 104–109

```
106 Объявляет — const ValueType Value = TriangleAttribute->GetValue(TriangleID);
107 Объявляет — const int32* GroupID = ValueToID.Find(Value);
108 Возвращает GroupID ? *GroupID : INDEX_NONE
```

<a id="sym-639531"></a>

## UE::Geometry::FTriangleReadOnlyAttributeAdapter::SetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 112 · function

```
void UE::Geometry::FTriangleReadOnlyAttributeAdapter::SetGroup(const int32 TriangleID,const int32 GroupID,FDynamicMesh3 & WritableMesh)
```

Границы Ctags · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-639532"></a>

## UE::Geometry::FTriangleReadOnlyAttributeAdapter::CheckValidity

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 117 · function

```
bool UE::Geometry::FTriangleReadOnlyAttributeAdapter::CheckValidity() const
```

AST · строки 117–122

```
119 Возвращает Mesh && TriangleAttribute && TriangleAttribute->GetParentMesh() == Mesh && TriangleAttribute->CheckValidity(true, EValidityCheckFailMode::ReturnOnly)
```

<a id="sym-639533"></a>

## UE::Geometry::FTriangleAttributeAdapter::FTriangleAttributeAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 144 · function

```
UE::Geometry::FTriangleAttributeAdapter::FTriangleAttributeAdapter(const FDynamicMesh3 * InMesh,TriangleAttributeType * InAttribute)
```

AST · строки 144–165

```
145 Инициализирует — : ITriangleGroupSetAdapter(InMesh) , TriangleAttribute(InAttribute)
148 Вызывает check(CheckValidity())
150 Объявляет — AttribValueType DefaultValue = InAttribute->GetDefaultAttributeValue();
151 Вызывает ValueToID.Emplace(DefaultValue, MaxGroupID)
152 Вызывает IDToValue.Emplace(MaxGroupID, DefaultValue)
153 Операция — MaxGroupID++
155 Перебор — for (int32 TriangleID : Mesh->TriangleIndicesItr())
157   Объявляет — const ValueType Value = GetValue(TriangleID);
158   Если (!ValueToID.Contains(Value))
160     Вызывает ValueToID.Emplace(Value, MaxGroupID)
161     Вызывает IDToValue.Emplace(MaxGroupID, Value)
162     Операция — MaxGroupID++
```

<a id="sym-639534"></a>

## UE::Geometry::FTriangleAttributeAdapter::FTriangleAttributeAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 167 · function

```
UE::Geometry::FTriangleAttributeAdapter::FTriangleAttributeAdapter(const FTriangleAttributeAdapter * InCopy)
```

AST · строки 167–174

```
168 Инициализирует — : ITriangleGroupSetAdapter(InCopy->Mesh) , TriangleAttribute(InCopy->TriangleAttribute) , ValueToID(InCopy->ValueToID) , IDToValue(InCopy->IDToValue)
173 Записывает в MaxGroupID значение InCopy->MaxGroupID
```

<a id="sym-639535"></a>

## UE::Geometry::FTriangleAttributeAdapter::SetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 177 · function

```
void UE::Geometry::FTriangleAttributeAdapter::SetGroup(const int32 TriangleID,const int32 GroupID)
```

AST · строки 177–193

```
179 Объявляет — const ValueType* Value = IDToValue.Find(GroupID);
180 Если (Value)
182   Вызывает SetValue(TriangleID, *Value)
184 Иначе
186   Объявляет — ValueType NewValue = GetUniqueValue();
187   Вызывает ensure(!ValueToID.Contains(NewValue))
188   Вызывает ValueToID.Emplace(NewValue, GroupID)
189   Вызывает IDToValue.Emplace(GroupID, NewValue)
190   Вызывает SetValue(TriangleID, NewValue)
191   Записывает в MaxGroupID значение FMath::Max(MaxGroupID+1, GroupID+1)
```

<a id="sym-639536"></a>

## UE::Geometry::FTriangleAttributeAdapter::SetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 196 · function

```
void UE::Geometry::FTriangleAttributeAdapter::SetGroup(const int32 TriangleID,const int32 GroupID,FDynamicMesh3 & InMesh)
```

Передаёт управление SetGroup с аргументами TriangleID, GroupID. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает SetGroup(TriangleID, GroupID)
```

<a id="sym-639537"></a>

## UE::Geometry::FTriangleAttributeAdapter::GetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 202 · function

```
int32 UE::Geometry::FTriangleAttributeAdapter::GetGroup(const int32 TriangleID) const
```

AST · строки 202–210

```
204 Объявляет — const int32* GroupID = ValueToID.Find(GetValue(TriangleID));
205 Если (ensure(GroupID))
207   Возвращает *GroupID
209 Возвращает INDEX_NONE
```

<a id="sym-639538"></a>

## UE::Geometry::FTriangleAttributeAdapter::GetGroupFromValue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 213 · function

```
int32 UE::Geometry::FTriangleAttributeAdapter::GetGroupFromValue(const ValueType Value)
```

AST · строки 213–226

```
215 Если (const int32* GroupID = ValueToID.Find(Value))
217   Возвращает *GroupID
220 Объявляет — const int32 NewGroupID = MaxGroupID;
221 Вызывает ValueToID.Emplace(Value, MaxGroupID)
222 Вызывает IDToValue.Emplace(MaxGroupID, Value)
223 Операция — MaxGroupID++
225 Возвращает NewGroupID
```

<a id="sym-639539"></a>

## UE::Geometry::FTriangleAttributeAdapter::GetValueFromGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 229 · function

```
ValueType UE::Geometry::FTriangleAttributeAdapter::GetValueFromGroup(const int32 GroupID)
```

AST · строки 229–242

```
231 Если (const ValueType* Value = IDToValue.Find(GroupID))
233   Возвращает *Value
236 Объявляет — ValueType NewValue = GetUniqueValue();
237 Вызывает ensure(!ValueToID.Contains(NewValue))
238 Вызывает ValueToID.Emplace(NewValue, GroupID)
239 Вызывает IDToValue.Emplace(GroupID, NewValue)
240 Записывает в MaxGroupID значение FMath::Max(MaxGroupID+1, GroupID+1)
241 Возвращает NewValue
```

<a id="sym-639540"></a>

## UE::Geometry::FTriangleAttributeAdapter::GetValue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 245 · function

```
ValueType UE::Geometry::FTriangleAttributeAdapter::GetValue(const int32 TriangleID) const
```

Возвращает результат TriangleAttribute->GetValue с аргументами TriangleID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает TriangleAttribute->GetValue(TriangleID)
```

<a id="sym-639541"></a>

## UE::Geometry::FTriangleAttributeAdapter::SetValue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 251 · function

```
void UE::Geometry::FTriangleAttributeAdapter::SetValue(const int32 TriangleID,ValueType NewValue)
```

AST · строки 251–261

```
253 Если (!ValueToID.Contains(NewValue))
255   Вызывает ensure(!IDToValue.Contains(MaxGroupID))
256   Вызывает ValueToID.Emplace(NewValue, MaxGroupID)
257   Вызывает IDToValue.Emplace(MaxGroupID, NewValue)
258   Операция — MaxGroupID++
260 Возвращает TriangleAttribute->SetValue(TriangleID, NewValue)
```

<a id="sym-639542"></a>

## UE::Geometry::FTriangleAttributeAdapter::GetUniqueValue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 266 · function

```
ValueType UE::Geometry::FTriangleAttributeAdapter::GetUniqueValue() const
```

AST · строки 266–270

```
268 Вызывает ensure(false)
269 Возвращает TriangleAttribute->GetDefaultAttributeValue()
```

<a id="sym-639543"></a>

## UE::Geometry::FTriangleAttributeAdapter::CheckValidity

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 273 · function

```
bool UE::Geometry::FTriangleAttributeAdapter::CheckValidity() const
```

AST · строки 273–278

```
275 Возвращает Mesh && TriangleAttribute && TriangleAttribute->GetParentMesh() == Mesh && TriangleAttribute->CheckValidity(true, EValidityCheckFailMode::ReturnOnly)
```

<a id="sym-639544"></a>

## UE::Geometry::FTriangleLabelAdapter::FTriangleLabelAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 295 · prototype

```
UE_API UE::Geometry::FTriangleLabelAdapter::FTriangleLabelAdapter(const FDynamicMesh3 * InMesh,TriangleAttributeType * InAttribute,const FName InBaseLabel="label")
```

[Разбор связанной реализации](symbols-0638.md#sym-637610)

<a id="sym-639545"></a>

## UE::Geometry::FTriangleLabelAdapter::FTriangleLabelAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 296 · prototype

```
UE_API UE::Geometry::FTriangleLabelAdapter::FTriangleLabelAdapter(const FTriangleLabelAdapter * InCopy)
```

[Разбор связанной реализации](symbols-0638.md#sym-637611)

<a id="sym-639546"></a>

## UE::Geometry::FTriangleLabelAdapter::GetLayerName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 297 · prototype

```
UE_API FName UE::Geometry::FTriangleLabelAdapter::GetLayerName() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637612)

<a id="sym-639547"></a>

## UE::Geometry::FTriangleLabelAdapter::GetUniqueValue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 302 · prototype

```
UE_API FName UE::Geometry::FTriangleLabelAdapter::GetUniqueValue() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637613)

Комментарий исходника

```
@return New unique FName.
```

<a id="sym-639548"></a>

## UE::Geometry::FTriangleReadOnlyLabelAdapter::FTriangleReadOnlyLabelAdapter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/GroupSetAdapter.h, строка 313 · prototype

```
UE_API UE::Geometry::FTriangleReadOnlyLabelAdapter::FTriangleReadOnlyLabelAdapter(const FDynamicMesh3 * InMesh,const TriangleAttributeType * InAttribute)
```

[Разбор связанной реализации](symbols-0638.md#sym-637614)

<a id="sym-639549"></a>

## UE::Geometry::FPolygroupLayer::Default

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 30 · function

```
FPolygroupLayer UE::Geometry::FPolygroupLayer::Default()
```

AST · строки 30–30

```
30 Возвращает FPolygroupLayer{ true, -1 }
```

<a id="sym-639550"></a>

## UE::Geometry::FPolygroupLayer::Layer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 32 · function

```
FPolygroupLayer UE::Geometry::FPolygroupLayer::Layer(int32 Index)
```

AST · строки 32–32

```
32 Возвращает FPolygroupLayer{ false, Index }
```

<a id="sym-639551"></a>

## UE::Geometry::FPolygroupLayer::operator ==

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 34 · function

```
bool UE::Geometry::FPolygroupLayer::operator ==(const FPolygroupLayer & OtherLayer) const
```

AST · строки 34–44

```
36 Если (bIsDefaultLayer || OtherLayer.bIsDefaultLayer)
38   Возвращает bIsDefaultLayer && OtherLayer.bIsDefaultLayer
40 Иначе
42   Возвращает LayerIndex == OtherLayer.LayerIndex
```

<a id="sym-639552"></a>

## UE::Geometry::FPolygroupLayer::CheckExists

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 47 · prototype

```
UE_API bool UE::Geometry::FPolygroupLayer::CheckExists(const FDynamicMesh3 * Mesh) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637616)

Комментарий исходника

```
@return true if the specified layer (default or extended) exist and is initialized on the given Mesh
```

<a id="sym-639553"></a>

## UE::Geometry::FPolygroupLayer::EnableOnMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 50 · prototype

```
UE_API void UE::Geometry::FPolygroupLayer::EnableOnMesh(FDynamicMesh3 & Mesh) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637617)

Комментарий исходника

```
Enable the specified layer on the given Mesh, if it's not already there
```

<a id="sym-639554"></a>

## UE::Geometry::FPolygroupSet::FPolygroupSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 73 · prototype

```
UE_API UE::Geometry::FPolygroupSet::FPolygroupSet(const FDynamicMesh3 * MeshIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637619)

Комментарий исходника

```
Initialize a PolygroupSet for the given Mesh, and standard triangle group layer
```

<a id="sym-639555"></a>

## UE::Geometry::FPolygroupSet::FPolygroupSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 76 · prototype

```
UE_API UE::Geometry::FPolygroupSet::FPolygroupSet(const FDynamicMesh3 * MeshIn,FPolygroupLayer GroupLayer)
```

[Разбор связанной реализации](symbols-0638.md#sym-637620)

Комментарий исходника

```
Initialize a PolygroupSet for the given Mesh, and standard triangle group layer
```

<a id="sym-639556"></a>

## UE::Geometry::FPolygroupSet::FPolygroupSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 79 · prototype

```
UE_API UE::Geometry::FPolygroupSet::FPolygroupSet(const FDynamicMesh3 * MeshIn,const FDynamicMeshPolygroupAttribute * PolygroupAttribIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637621)

Комментарий исходника

```
Initialize a PolygroupSet for given Mesh and specific Polygroup attribute layer
```

<a id="sym-639557"></a>

## UE::Geometry::FPolygroupSet::FPolygroupSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 82 · prototype

```
UE_API UE::Geometry::FPolygroupSet::FPolygroupSet(const FDynamicMesh3 * MeshIn,int32 PolygroupLayerIndex)
```

[Разбор связанной реализации](symbols-0638.md#sym-637622)

Комментарий исходника

```
Initialize a PolygroupSet for given Mesh and specific Polygroup attribute layer, found by index. If not valid, fall back to standard triangle group layer.
```

<a id="sym-639558"></a>

## UE::Geometry::FPolygroupSet::FPolygroupSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 85 · prototype

```
UE_API UE::Geometry::FPolygroupSet::FPolygroupSet(const FDynamicMesh3 * MeshIn,FName AttribName)
```

[Разбор связанной реализации](symbols-0638.md#sym-637623)

Комментарий исходника

```
Initialize a PolygroupSet for given Mesh and specific Polygroup attribute layer, found by name. If not valid, fall back to standard triangle group layer.
```

<a id="sym-639559"></a>

## UE::Geometry::FPolygroupSet::FPolygroupSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 88 · prototype

```
UE_API UE::Geometry::FPolygroupSet::FPolygroupSet(const FPolygroupSet * CopyIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637618)

Комментарий исходника

```
Initialize a PolygroupSet by copying an existing PolygroupSet
```

<a id="sym-639560"></a>

## UE::Geometry::FPolygroupSet::GetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 92 · function

```
const FDynamicMesh3 * UE::Geometry::FPolygroupSet::GetMesh()
```

AST · строки 92–92

```
92 Возвращает Mesh
```

<a id="sym-639561"></a>

## UE::Geometry::FPolygroupSet::GetPolygroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 95 · function

```
const FDynamicMeshPolygroupAttribute * UE::Geometry::FPolygroupSet::GetPolygroup()
```

AST · строки 95–95

```
95 Возвращает PolygroupAttrib
```

<a id="sym-639562"></a>

## UE::Geometry::FPolygroupSet::GetPolygroupIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 98 · function

```
int32 UE::Geometry::FPolygroupSet::GetPolygroupIndex() const
```

AST · строки 98–98

```
98 Возвращает GroupLayerIndex
```

<a id="sym-639563"></a>

## UE::Geometry::FPolygroupSet::GetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 104 · function

```
int32 UE::Geometry::FPolygroupSet::GetGroup(int32 TriangleID) const
```

AST · строки 104–107

```
106 Возвращает (PolygroupAttrib) ? PolygroupAttrib->GetValue(TriangleID) : Mesh->GetTriangleGroup(TriangleID)
```

<a id="sym-639564"></a>

## UE::Geometry::FPolygroupSet::GetTriangleGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 112 · function

```
int32 UE::Geometry::FPolygroupSet::GetTriangleGroup(int32 TriangleID) const
```

AST · строки 112–115

```
114 Возвращает (PolygroupAttrib) ? PolygroupAttrib->GetValue(TriangleID) : Mesh->GetTriangleGroup(TriangleID)
```

<a id="sym-639565"></a>

## UE::Geometry::FPolygroupSet::SetGroup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 120 · function

```
void UE::Geometry::FPolygroupSet::SetGroup(int32 TriangleID,int32 NewGroupID,FDynamicMesh3 & WritableMesh)
```

AST с фрагментами · строки 120–137

```
122 Вызывает checkSlow(&WritableMesh == this->Mesh)
123 Если (WritableMesh.IsTriangle(TriangleID))
125   Если (PolygroupAttrib)
127     Объявляет — FDynamicMeshPolygroupAttribute* WritableGroupAttrib = WritableMesh.Attributes()->GetPolygroupLayer(GroupLayerIndex);
128     Вызывает checkSlow(WritableGroupAttrib == PolygroupAttrib)
129     Вызывает WritableGroupAttrib->SetValue(TriangleID, NewGroupID)
131   Иначе
133     Вызывает WritableMesh.SetTriangleGroup(TriangleID, NewGroupID)
136 Записывает в MaxGroupID значение FMath::Max(MaxGroupID, NewGroupID + 1)
```

<a id="sym-639566"></a>

## UE::Geometry::FPolygroupSet::RecalculateMaxGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 142 · prototype

```
UE_API void UE::Geometry::FPolygroupSet::RecalculateMaxGroupID()
```

[Разбор связанной реализации](symbols-0638.md#sym-637624)

Комментарий исходника

```
Calculate the current maximum PolygroupID used in the active set and store in MaxGroupID member
```

<a id="sym-639567"></a>

## UE::Geometry::FPolygroupSet::AllocateNewGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupSet.h, строка 147 · function

```
int32 UE::Geometry::FPolygroupSet::AllocateNewGroupID()
```

AST · строки 147–150

```
149 Возвращает MaxGroupID++
```

<a id="sym-639568"></a>

## UE::Geometry::FindPolygroupLayerByName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 18 · prototype

```
FDynamicMeshPolygroupAttribute * UE::Geometry::FindPolygroupLayerByName(FDynamicMesh3 & Mesh,FName Name)
```

[Разбор связанной реализации](symbols-0638.md#sym-637625)

Комментарий исходника

```
Find the first FDynamicMeshPolygroupAttribute with the given FName in the AttributeSet of a Mesh.
@return nullptr if no Polygroup layer is found
```

<a id="sym-639569"></a>

## UE::Geometry::FindPolygroupLayerByName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 24 · prototype

```
const FDynamicMeshPolygroupAttribute * UE::Geometry::FindPolygroupLayerByName(const FDynamicMesh3 & Mesh,FName Name)
```

[Разбор связанной реализации](symbols-0638.md#sym-637626)

Комментарий исходника

```
Find the first FDynamicMeshPolygroupAttribute with the given FName in the AttributeSet of a Mesh.
@return nullptr if no Polygroup layer is found
```

<a id="sym-639570"></a>

## UE::Geometry::FindTriangleLabelLayerByName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 30 · prototype

```
FDynamicMeshTriangleLabelAttribute * UE::Geometry::FindTriangleLabelLayerByName(FDynamicMesh3 & Mesh,const FName Name)
```

[Разбор связанной реализации](symbols-0638.md#sym-637627)

Комментарий исходника

```
Find the FDynamicMeshTriangleLabelAttribute with the given FName in the AttributeSet of a Mesh.
@return nullptr if no triangle label layer is found.
```

<a id="sym-639571"></a>

## UE::Geometry::FindTriangleLabelLayerByName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 36 · prototype

```
const FDynamicMeshTriangleLabelAttribute * UE::Geometry::FindTriangleLabelLayerByName(const FDynamicMesh3 & Mesh,FName Name)
```

[Разбор связанной реализации](symbols-0638.md#sym-637628)

Комментарий исходника

```
Find the FDynamicMeshTriangleLabelAttribute with the given FName in the AttributeSet of a Mesh.
@return nullptr if no triangle label layer is found.
```

<a id="sym-639572"></a>

## UE::Geometry::FindPolygroupLayerIndexByName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 41 · prototype

```
int32 UE::Geometry::FindPolygroupLayerIndexByName(const FDynamicMesh3 & Mesh,FName Name)
```

[Разбор связанной реализации](symbols-0638.md#sym-637629)

Комментарий исходника

```
@return index of the first Layer with the given FName in Mesh AttributeSet, or -1 if not found
```

<a id="sym-639573"></a>

## UE::Geometry::FindPolygroupLayerIndex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 46 · prototype

```
int32 UE::Geometry::FindPolygroupLayerIndex(const FDynamicMesh3 & Mesh,const FDynamicMeshPolygroupAttribute * Layer)
```

[Разбор связанной реализации](symbols-0638.md#sym-637630)

Комментарий исходника

```
@return index of Layer in Mesh AttributeSet, or -1 if not found
```

<a id="sym-639574"></a>

## UE::Geometry::ComputeGroupIDBound

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 51 · prototype

```
int32 UE::Geometry::ComputeGroupIDBound(const FDynamicMesh3 & Mesh,const FDynamicMeshPolygroupAttribute * Layer)
```

[Разбор связанной реализации](symbols-0638.md#sym-637631)

Комментарий исходника

```
@return Compute the upper bound of the group IDs for the given layer (one greater than the highest group ID)
```

<a id="sym-639575"></a>

## UE::Geometry::MakeUniqueGroupLayerName

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupUtil.h, строка 56 · prototype

```
FString UE::Geometry::MakeUniqueGroupLayerName(const FDynamicMesh3 & Mesh,FString BaseName)
```

[Разбор связанной реализации](symbols-0638.md#sym-637632)

Комментарий исходника

```
@return unique group layer name derived from BaseName by appending a numeric suffix in the form _0, _1, etc
```

<a id="sym-639576"></a>

## UE::Geometry::FPolygroupsGenerator::FPolygroupsGenerator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 27 · function

```
UE::Geometry::FPolygroupsGenerator::FPolygroupsGenerator()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-639577"></a>

## UE::Geometry::FPolygroupsGenerator::FPolygroupsGenerator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 28 · prototype

```
UE_API UE::Geometry::FPolygroupsGenerator::FPolygroupsGenerator(FDynamicMesh3 * MeshIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637633)

<a id="sym-639578"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromFaceNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 64 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromFaceNormals(double OneMinusCosAngleTolerance=0.0001,bool bRespectUVSeams=false,bool bRespectNormalSeams=false,bool bUseAveragePolygroupNormals=false)
```

[Разбор связанной реализации](symbols-0638.md#sym-637652)

Комментарий исходника

```
Find Polygroups by randomly picking initial seed triangles and then flood-filling outwards,
stopping when the opening angle at an edge is larger than the angle defined by the OneMinusCosAngleTolerance.
```

<a id="sym-639579"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromUVIslands

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 73 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromUVIslands(int32 UVLayer=0)
```

[Разбор связанной реализации](symbols-0638.md#sym-637634)

Комментарий исходника

```
Find Polygroups based on UV Islands, ie each UV Island becomes a Polygroup
```

<a id="sym-639580"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromMaterialIDs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 78 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromMaterialIDs()
```

[Разбор связанной реализации](symbols-0638.md#sym-637638)

Комментарий исходника

```
Find PolyGroups based on Material IDs -- i.e., connected groups of triangles with the same Material ID become a PolyGroup
```

<a id="sym-639581"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromHardNormalSeams

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 83 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromHardNormalSeams()
```

[Разбор связанной реализации](symbols-0638.md#sym-637636)

Комментарий исходника

```
Find Polygroups based on Seams in UV Overlay
```

<a id="sym-639582"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromConnectedTris

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 90 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromConnectedTris(TFunction<bool (int32 TriA,int32 TriB)> AreTrisConnected=nullptr)
```

Комментарий исходника

```
Find PolyGroups based on mesh connectivity and optionally a custom indicator function
@param AreTrisConnected Optional custom function: Takes neighboring triangle IDs and returns true if they should be in the same PolyGroup
@return true if at least one polygroup was found
```

<a id="sym-639583"></a>

## UE::Geometry::FPolygroupsGenerator::FindSourceMeshPolygonPolygroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 95 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindSourceMeshPolygonPolygroups(bool bRespectUVSeams=true,bool bRespectNormalSeams=false,double QuadAdjacencyWeight=1.0,double QuadMetricClamp=1.0,int MaxSearchRounds=1)
```

[Разбор связанной реализации](symbols-0638.md#sym-637642)

Комментарий исходника

```
Find Polygroups by trying to invert triangluation of a polygon mesh
```

<a id="sym-639584"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromFurthestPointSampling

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 119 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromFurthestPointSampling(int32 NumPoints,EWeightingType WeightingType,FVector3d WeightingCoeffs=FVector3d::One (),FPolygroupSet * StartingGroups=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637657)

Комментарий исходника

```
Incrementally compute approximate-geodesic-based furthest-point sampling of the mesh until NumPoints
samples have been found, then compute local geodesic patches (eg approximate surface voronoi diagaram).
Optionally weight geodesic-distance computation, which will produce different patch shapes.
If StartingGroups are provided, then new groups are constrained to subdivide existing groups, ie
none of the new groups will cross the boundaries of the StartingGroups
```

<a id="sym-639585"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromAreaDensityPointSampling

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 146 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupsFromAreaDensityPointSampling(int32 NumPoints,EWeightingType WeightingType,FVector3d WeightingCoeffs=FVector3d::One (),FPolygroupSet * StartingGroups=nullptr)
```

[Разбор связанной реализации](symbols-0638.md#sym-637661)

Комментарий исходника

```
Similar to the technique used in FindPolygroupsFromFurthestPointSampling, except this algorithm
attempts to select sample points in connected mesh regions based on the rough area of each region,
granting more initial points to larger regions and fewer points to smaller regions, minium of one.
This approach handles cases better when there is a large varience in region sizes and a large number
of small regions compared to large regions. In this case, the alternative routine can over focus on
small regions, granting the larger regions too few points. This leads to a relative over sampling of
small regions and creates large polygroups out of the larger regions instead of more equitably breaking
up larger regions into multiple groups. 

In this algorithm, NumPoints is less a strict target of final patches, but a rough guideline to direct
the area sampler on how much total area each sample should occupy. E.g. a value of 100 would indicate
we ideally want 100 equal sized regions of the mesh. However, since each connected region must have at
least one sample, the final count may not be exactly NumPoints. Instead, each region, and it's area, is
considered independently according to this desired "sample density". A "perfect" mesh (with one connected
region and a high tesselation of equal sized triangles) should generate equal sized patches of NumPoints
in count. A poorer quality mesh will result in a best effort take at this, while ensuring all triangles
are part of a group.
```

<a id="sym-639586"></a>

## UE::Geometry::FPolygroupsGenerator::CopyPolygroupsToMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 156 · prototype

```
UE_API void UE::Geometry::FPolygroupsGenerator::CopyPolygroupsToMesh()
```

[Разбор связанной реализации](symbols-0638.md#sym-637670)

Комментарий исходника

```
Copy the computed Polygroups to the input Mesh. Will be automatically called by the 
FindPolygroupsFromX() functions above if bCopyToMesh=true
```

<a id="sym-639587"></a>

## UE::Geometry::FPolygroupsGenerator::CopyPolygroupsToPolygroupSet

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 161 · prototype

```
UE_API void UE::Geometry::FPolygroupsGenerator::CopyPolygroupsToPolygroupSet(FPolygroupSet & Polygroups,FDynamicMesh3 & TargetMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637671)

Комментарий исходника

```
Copy the computed Polygroups to the given PolygroupSet and Mesh
```

<a id="sym-639588"></a>

## UE::Geometry::FPolygroupsGenerator::FindPolygroupEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 167 · prototype

```
UE_API bool UE::Geometry::FPolygroupsGenerator::FindPolygroupEdges()
```

[Разбор связанной реализации](symbols-0638.md#sym-637672)

Комментарий исходника

```
Initialize the PolygroupEdges output member by finding all the mesh edges that are on polygroup borders.
Requires that polygroups have been computed and copied to the mesh
```

<a id="sym-639589"></a>

## UE::Geometry::FPolygroupsGenerator::__anon13e34f240102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 171 · function

```
UE::Geometry::FPolygroupsGenerator::__anon13e34f240102(int, int)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает true
```

<a id="sym-639590"></a>

## UE::Geometry::FPolygroupsGenerator::PostProcessPolygroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 171 · prototype

```
UE_API void UE::Geometry::FPolygroupsGenerator::PostProcessPolygroups(bool bApplyMerging,TFunctionRef<bool (int32,int32)> TrisConnectedPredicate=[](int,int){})
```

[Разбор связанной реализации](symbols-0638.md#sym-637666)

<a id="sym-639591"></a>

## UE::Geometry::FPolygroupsGenerator::__anon13e34f240202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 172 · function

```
UE::Geometry::FPolygroupsGenerator::__anon13e34f240202(int, int)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Возвращает true
```

<a id="sym-639592"></a>

## UE::Geometry::FPolygroupsGenerator::OptimizePolygroups

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 172 · prototype

```
UE_API void UE::Geometry::FPolygroupsGenerator::OptimizePolygroups(TFunctionRef<bool (int32,int32)> TrisConnectedPredicate=[](int,int){})
```

[Разбор связанной реализации](symbols-0638.md#sym-637667)

<a id="sym-639593"></a>

## UE::Geometry::FPolygroupsGenerator::GetSeamConstraintEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Polygroups/PolygroupsGenerator.h, строка 174 · prototype

```
UE_API void UE::Geometry::FPolygroupsGenerator::GetSeamConstraintEdges(bool bUVSeams,bool bNormalSeams,TSet<int32> & ConstraintEdgesOut) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637641)

<a id="sym-639594"></a>

## UE::Geometry::FMeshProjectionTarget::~FMeshProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 28 · prototype

```
UE::Geometry::FMeshProjectionTarget::~FMeshProjectionTarget()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639595"></a>

## UE::Geometry::FMeshProjectionTarget::FMeshProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 29 · prototype

```
UE::Geometry::FMeshProjectionTarget::FMeshProjectionTarget()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639596"></a>

## UE::Geometry::FMeshProjectionTarget::FMeshProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 31 · function

```
UE::Geometry::FMeshProjectionTarget::FMeshProjectionTarget(const FDynamicMesh3 * MeshIn,FDynamicMeshAABBTree3 * SpatialIn)
```

AST · строки 31–35

```
33 Записывает в Mesh значение MeshIn
34 Записывает в Spatial значение SpatialIn
```

<a id="sym-639597"></a>

## UE::Geometry::FMeshProjectionTarget::Project

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 41 · prototype

```
FVector3d UE::Geometry::FMeshProjectionTarget::Project(const FVector3d & Point,int Identifier=-1)
```

[Разбор связанной реализации](symbols-0638.md#sym-637673)

Комментарий исходника

```
@return Projection of Point onto this target
```

<a id="sym-639598"></a>

## UE::Geometry::FMeshProjectionTarget::Project

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 46 · prototype

```
FVector3d UE::Geometry::FMeshProjectionTarget::Project(const FVector3d & Point,FVector3d & ProjectNormalOut,int Identifier=-1)
```

[Разбор связанной реализации](symbols-0638.md#sym-637674)

Комментарий исходника

```
@return Projection of Point onto this target, and set ProjectNormalOut to the triangle normal at the returned point (*not* interpolated vertex normal)
```

<a id="sym-639599"></a>

## UE::Geometry::FWorldSpaceProjectionTarget::~FWorldSpaceProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 56 · prototype

```
UE::Geometry::FWorldSpaceProjectionTarget::~FWorldSpaceProjectionTarget()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639600"></a>

## UE::Geometry::FWorldSpaceProjectionTarget::FWorldSpaceProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 57 · prototype

```
UE::Geometry::FWorldSpaceProjectionTarget::FWorldSpaceProjectionTarget()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639601"></a>

## UE::Geometry::FWorldSpaceProjectionTarget::FWorldSpaceProjectionTarget

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 59 · function

```
UE::Geometry::FWorldSpaceProjectionTarget::FWorldSpaceProjectionTarget(const FDynamicMesh3 * MeshIn,FDynamicMeshAABBTree3 * SpatialIn,const FTransformSRT3d & TargetMeshLocalToWorldIn,const FTransformSRT3d & ToolMeshLocalToWorldIn)
```

AST · строки 59–66

```
62 Инициализирует — : FMeshProjectionTarget(MeshIn, SpatialIn), TargetMeshLocalToWorld(TargetMeshLocalToWorldIn), ToolMeshLocalToWorld(ToolMeshLocalToWorldIn)
66 Пустое тело функции.
```

<a id="sym-639602"></a>

## UE::Geometry::FWorldSpaceProjectionTarget::Project

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 71 · function

```
FVector3d UE::Geometry::FWorldSpaceProjectionTarget::Project(const FVector3d & Point,int Identifier=-1)
```

AST · строки 71–85

```
74 Объявляет — FVector3d TransformedPoint = Point;
75 Записывает в TransformedPoint значение ToolMeshLocalToWorld.TransformPosition(TransformedPoint)
76 Записывает в TransformedPoint значение TargetMeshLocalToWorld.InverseTransformPosition(TransformedPoint)
78 Объявляет — FVector3d ProjectedPosition = FMeshProjectionTarget::Project(TransformedPoint, Identifier);
81 Записывает в ProjectedPosition значение TargetMeshLocalToWorld.TransformPosition(ProjectedPosition)
82 Записывает в ProjectedPosition значение ToolMeshLocalToWorld.InverseTransformPosition(ProjectedPosition)
84 Возвращает ProjectedPosition
```

<a id="sym-639603"></a>

## UE::Geometry::FWorldSpaceProjectionTarget::Project

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/ProjectionTargets.h, строка 90 · function

```
FVector3d UE::Geometry::FWorldSpaceProjectionTarget::Project(const FVector3d & Point,FVector3d & ProjectNormalOut,int Identifier=-1)
```

AST · строки 90–107

```
93 Объявляет — FVector3d TransformedPoint = Point;
94 Записывает в TransformedPoint значение ToolMeshLocalToWorld.TransformPosition(TransformedPoint)
95 Записывает в TransformedPoint значение TargetMeshLocalToWorld.InverseTransformPosition(TransformedPoint)
97 Объявляет — FVector3d ProjectedPosition = FMeshProjectionTarget::Project(TransformedPoint, ProjectNormalOut, Identifier);
100 Записывает в ProjectedPosition значение TargetMeshLocalToWorld.TransformPosition(ProjectedPosition)
101 Записывает в ProjectedPosition значение ToolMeshLocalToWorld.InverseTransformPosition(ProjectedPosition)
103 Записывает в ProjectNormalOut значение TargetMeshLocalToWorld.TransformNormal(ProjectNormalOut)
104 Записывает в ProjectNormalOut значение ToolMeshLocalToWorld.InverseTransformNormal(ProjectNormalOut)
106 Возвращает ProjectedPosition
```

<a id="sym-639604"></a>

## UE::Geometry::FQueueRemesher::FQueueRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 29 · function

```
UE::Geometry::FQueueRemesher::FQueueRemesher(FDynamicMesh3 * MeshIn)
```

AST · строки 29–29

```
29 Инициализирует — : FRemesher(MeshIn)
29 Пустое тело функции.
```

<a id="sym-639605"></a>

## UE::Geometry::FQueueRemesher::FastestRemesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 41 · prototype

```
void UE::Geometry::FQueueRemesher::FastestRemesh()
```

[Разбор связанной реализации](symbols-0638.md#sym-637675)

Комментарий исходника

```
Converge on remeshed result as quickly as possible
```

<a id="sym-639606"></a>

## UE::Geometry::FQueueRemesher::BasicRemeshPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 44 · function

```
void UE::Geometry::FQueueRemesher::BasicRemeshPass()
```

Передаёт управление FastestRemesh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает FastestRemesh()
```

<a id="sym-639607"></a>

## UE::Geometry::FQueueRemesher::TrackedFullProjectionPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 52 · prototype

```
void UE::Geometry::FQueueRemesher::TrackedFullProjectionPass(bool bParallel)
```

[Разбор связанной реализации](symbols-0638.md#sym-637690)

Комментарий исходника

```
Note: FRemesher has this: virtual void FullProjectionPass();
```

<a id="sym-639608"></a>

## UE::Geometry::FQueueRemesher::OnEdgeSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 66 · function

```
void UE::Geometry::FQueueRemesher::OnEdgeSplit(int EdgeID,int VertexA,int VertexB,const FDynamicMesh3::FEdgeSplitInfo & SplitInfo)
```

AST · строки 66–72

```
68 Если (PostEdgeSplitFunction)
70   Вызывает PostEdgeSplitFunction(EdgeID, VertexA, VertexB, SplitInfo.NewVertex)
```

<a id="sym-639609"></a>

## UE::Geometry::FQueueRemesher::PushState

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 92 · function

```
void UE::Geometry::FQueueRemesher::PushState()
```

AST · строки 92–103

```
94 Записывает в SavedState.bEnableFlips значение bEnableFlips
95 Записывает в SavedState.bEnableCollapses значение bEnableCollapses
96 Записывает в SavedState.bEnableSplits значение bEnableSplits
97 Записывает в SavedState.bEnableSmoothing значение bEnableSmoothing
98 Записывает в SavedState.MinEdgeLength значение MinEdgeLength
99 Записывает в SavedState.MaxEdgeLength значение MaxEdgeLength
100 Записывает в SavedState.SmoothSpeedT значение SmoothSpeedT
101 Записывает в SavedState.SmoothType значение SmoothType
102 Записывает в SavedState.ProjectionMode значение ProjectionMode
```

<a id="sym-639610"></a>

## UE::Geometry::FQueueRemesher::PopState

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 105 · function

```
void UE::Geometry::FQueueRemesher::PopState()
```

AST · строки 105–116

```
107 Записывает в bEnableFlips значение SavedState.bEnableFlips
108 Записывает в bEnableCollapses значение SavedState.bEnableCollapses
109 Записывает в bEnableSplits значение SavedState.bEnableSplits
110 Записывает в bEnableSmoothing значение SavedState.bEnableSmoothing
111 Записывает в MinEdgeLength значение SavedState.MinEdgeLength
112 Записывает в MaxEdgeLength значение SavedState.MaxEdgeLength
113 Записывает в SmoothSpeedT значение SavedState.SmoothSpeedT
114 Записывает в SmoothType значение SavedState.SmoothType
115 Записывает в ProjectionMode значение SavedState.ProjectionMode
```

<a id="sym-639611"></a>

## UE::Geometry::FQueueRemesher::QueueOneRing

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 119 · function

```
void UE::Geometry::FQueueRemesher::QueueOneRing(int vid)
```

AST · строки 119–129

```
121 Вызывает check(ModifiedEdges)
122 Если (Mesh->IsVertex(vid))
124   Перебор — for (int eid : Mesh->VtxEdgesItr(vid))
126     Вызывает ModifiedEdges->Add(eid)
```

<a id="sym-639612"></a>

## UE::Geometry::FQueueRemesher::QueueEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 131 · function

```
void UE::Geometry::FQueueRemesher::QueueEdge(int eid)
```

AST · строки 131–135

```
133 Вызывает check(ModifiedEdges)
134 Вызывает ModifiedEdges->Add(eid)
```

<a id="sym-639613"></a>

## UE::Geometry::FQueueRemesher::ResetQueue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 137 · function

```
void UE::Geometry::FQueueRemesher::ResetQueue()
```

Передаёт управление ModifiedEdges.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает ModifiedEdges.Reset()
```

<a id="sym-639614"></a>

## UE::Geometry::FQueueRemesher::FastSplitIteration

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 142 · prototype

```
int UE::Geometry::FQueueRemesher::FastSplitIteration()
```

[Разбор связанной реализации](symbols-0638.md#sym-637678)

Комментарий исходника

```
This pass only does edge splits and enqueues modified vertex neighborhoods.
@return Number of split edges.
```

<a id="sym-639615"></a>

## UE::Geometry::FQueueRemesher::RemeshIteration

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 146 · prototype

```
void UE::Geometry::FQueueRemesher::RemeshIteration(TFunctionRef<bool (void)> EarlyTerminationCheck)
```

[Разбор связанной реализации](symbols-0638.md#sym-637681)

Комментарий исходника

```
This pass does all edge operations plug smoothing and reprojection.
EarlyTerminationCheck will be called after remesh operations, before smoothing/reprojection. Caller can return true to abort further computation.
```

<a id="sym-639616"></a>

## UE::Geometry::FQueueRemesher::InitializeVertexBufferForPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 153 · prototype

```
void UE::Geometry::FQueueRemesher::InitializeVertexBufferForPass()
```

[Разбор связанной реализации](symbols-0638.md#sym-637683)

<a id="sym-639617"></a>

## UE::Geometry::FQueueRemesher::TrackedMoveVerticesParallel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 158 · prototype

```
void UE::Geometry::FQueueRemesher::TrackedMoveVerticesParallel(TFunction<FVector3d (int,bool &)> NewVertexPosition)
```

[Разбор связанной реализации](symbols-0638.md#sym-637684)

Комментарий исходника

```
Move all vertices in parallel. Update the timestamps. Add edges whose endpoints change to ModifiedEdges.
The NewVertexPosition function accepts a vertex index and returns a new vertex position, as well as setting the
bool out-param to indicate that the vertex has moved.
```

<a id="sym-639618"></a>

## UE::Geometry::FQueueRemesher::TrackedFullSmoothPass_Buffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/QueueRemesher.h, строка 161 · prototype

```
void UE::Geometry::FQueueRemesher::TrackedFullSmoothPass_Buffer(bool bParallel)
```

[Разбор связанной реализации](symbols-0638.md#sym-637687)

Комментарий исходника

```
Note: superclass has this: virtual void FullSmoothPass_Buffer(bool bParallel);
```

<a id="sym-639619"></a>

## UE::Geometry::FRemesher::FRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 132 · function

```
UE::Geometry::FRemesher::FRemesher(FDynamicMesh3 * MeshIn)
```

AST · строки 132–134

```
132 Инициализирует — : FMeshRefinerBase(MeshIn)
133 Пустое тело функции.
```

<a id="sym-639620"></a>

## UE::Geometry::FRemesher::~FRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 136 · prototype

```
UE::Geometry::FRemesher::~FRemesher()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639621"></a>

## UE::Geometry::FRemesher::SetTargetEdgeLength

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 139 · prototype

```
UE_API void UE::Geometry::FRemesher::SetTargetEdgeLength(double fLength)
```

[Разбор связанной реализации](symbols-0638.md#sym-637693)

Комментарий исходника

```
Set min/max edge-lengths to sane values for given target edge length
```

<a id="sym-639622"></a>

## UE::Geometry::FRemesher::Precompute

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 148 · prototype

```
UE_API void UE::Geometry::FRemesher::Precompute()
```

[Разбор связанной реализации](symbols-0638.md#sym-637694)

Комментарий исходника

```
We can speed things up if we precompute some invariants. 
You need to re-run this if you are changing the mesh externally
between remesh passes, otherwise you will get weird results.
But you will probably still come out ahead, computation-time-wise
```

<a id="sym-639623"></a>

## UE::Geometry::FRemesher::BasicRemeshPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 158 · prototype

```
UE_API void UE::Geometry::FRemesher::BasicRemeshPass()
```

[Разбор связанной реализации](symbols-0638.md#sym-637695)

Комментарий исходника

```
Linear edge-refinement pass, followed by smoothing and projection
- Edges are processed in prime-modulo-order to break symmetry
- smoothing is done in parallel if EnableParallelSmooth = true
- Projection pass if ProjectionMode == AfterRefinement
- number of modified edges returned in ModifiedEdgesLastPass
```

<a id="sym-639624"></a>

## UE::Geometry::FRemesher::OnEdgeSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 169 · function

```
void UE::Geometry::FRemesher::OnEdgeSplit(int EdgeID,int VertexA,int VertexB,const FDynamicMesh3::FEdgeSplitInfo & SplitInfo)
```

AST · строки 169–172

```
170 Пустое тело функции.
```

<a id="sym-639625"></a>

## UE::Geometry::FRemesher::OnEdgeCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 175 · function

```
void UE::Geometry::FRemesher::OnEdgeCollapse(int EdgeID,int VertexA,int VertexB,const FDynamicMesh3::FEdgeCollapseInfo & CollapseInfo)
```

AST · строки 175–178

```
176 Пустое тело функции.
```

<a id="sym-639626"></a>

## UE::Geometry::FRemesher::OnEdgeFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 181 · function

```
void UE::Geometry::FRemesher::OnEdgeFlip(int EdgeID,const FDynamicMesh3::FEdgeFlipInfo & FlipInfo)
```

AST · строки 181–184

```
182 Пустое тело функции.
```

<a id="sym-639627"></a>

## UE::Geometry::FRemesher::FRemesher

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 196 · function

```
UE::Geometry::FRemesher::FRemesher()
```

AST · строки 196–198

```
197 Пустое тело функции.
```

<a id="sym-639628"></a>

## UE::Geometry::FRemesher::EnableInlineProjection

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 204 · function

```
bool UE::Geometry::FRemesher::EnableInlineProjection() const
```

Результат определяет оператор == для левого операнда ProjectionMode и правого операнда ETargetProjectionMode::Inline.

AST · строки 204–204

```
204 Возвращает ProjectionMode == ETargetProjectionMode::Inline
```

<a id="sym-639629"></a>

## UE::Geometry::FRemesher::StartEdges

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 218 · function

```
int UE::Geometry::FRemesher::StartEdges()
```

AST · строки 218–222

```
220 Записывает в MaxEdgeID значение static_cast<uint64>(Mesh->MaxEdgeID())
221 Возвращает 0
```

<a id="sym-639630"></a>

## UE::Geometry::FRemesher::GetNextEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 224 · function

```
int UE::Geometry::FRemesher::GetNextEdge(int CurEdgeID,bool & bDone)
```

AST · строки 224–230

```
226 Объявляет — constexpr uint64 ModuloPrime = 4294967311ull;
227 Объявляет — int new_eid = static_cast<int>( (static_cast<uint64>(CurEdgeID) + ModuloPrime) % MaxEdgeID );
228 Записывает в bDone значение (new_eid == 0)
229 Возвращает new_eid
```

<a id="sym-639631"></a>

## UE::Geometry::FRemesher::ProcessEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 247 · prototype

```
UE_API EProcessResult UE::Geometry::FRemesher::ProcessEdge(int edgeID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637696)

<a id="sym-639632"></a>

## UE::Geometry::FRemesher::UpdateAfterSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 255 · prototype

```
UE_API void UE::Geometry::FRemesher::UpdateAfterSplit(int edgeID,int va,int vb,const FDynamicMesh3::FEdgeSplitInfo & splitInfo)
```

[Разбор связанной реализации](symbols-0638.md#sym-637697)

Комментарий исходника

```
After we split an edge, we have created a new edge and a new vertex.
The edge needs to inherit the constraint on the other pre-existing edge that we kept.
In addition, if the edge vertices were both constrained, then we /might/
want to also constrain this new vertex, possibly project to constraint target.
```

<a id="sym-639633"></a>

## UE::Geometry::FRemesher::InitializeVertexBufferForPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 260 · prototype

```
UE_API void UE::Geometry::FRemesher::InitializeVertexBufferForPass()
```

[Разбор связанной реализации](symbols-0638.md#sym-637707)

<a id="sym-639634"></a>

## UE::Geometry::FRemesher::ApplyVertexBuffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 262 · prototype

```
UE_API void UE::Geometry::FRemesher::ApplyVertexBuffer(bool bParallel)
```

[Разбор связанной реализации](symbols-0638.md#sym-637708)

<a id="sym-639635"></a>

## UE::Geometry::FRemesher::FullSmoothPass_Buffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 267 · prototype

```
UE_API void UE::Geometry::FRemesher::FullSmoothPass_Buffer(bool bParallel)
```

[Разбор связанной реализации](symbols-0638.md#sym-637704)

Комментарий исходника

```
applies a smoothing pass to the mesh, storing intermediate positions in a buffer and then writing them at the end (so, no order effect)
```

<a id="sym-639636"></a>

## UE::Geometry::FRemesher::ComputeSmoothedVertexPos

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 270 · prototype

```
UE_API FVector3d UE::Geometry::FRemesher::ComputeSmoothedVertexPos(int VertexID,TFunction<FVector3d (const FDynamicMesh3 &,int,double)> SmoothFunc,bool & bModified)
```

[Разбор связанной реализации](symbols-0638.md#sym-637710)

Комментарий исходника

```
computes smoothed vertex position w/ proper constraints/etc. Does not modify mesh.
```

<a id="sym-639637"></a>

## UE::Geometry::FRemesher::ApplyToSmoothVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 274 · prototype

```
UE_API void UE::Geometry::FRemesher::ApplyToSmoothVertices(const TFunction<void (int)> & VertexSmoothFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637711)

Комментарий исходника

```
FullSmoothPass_Buffer this to calls VertexSmoothFunc for each vertex of the mesh
```

<a id="sym-639638"></a>

## UE::Geometry::FRemesher::GetSmoothFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 277 · prototype

```
UE_API TFunction<FVector3d (const FDynamicMesh3 &,int,double)> UE::Geometry::FRemesher::GetSmoothFunction()
```

[Разбор связанной реализации](symbols-0638.md#sym-637703)

Комментарий исходника

```
returns the function we want to use to compute a smoothed vertex position - will be CustomSmoothF if set, otherwise one of cotan/meanvalue/uniform
```

<a id="sym-639639"></a>

## UE::Geometry::FRemesher::FullProjectionPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 281 · prototype

```
UE_API void UE::Geometry::FRemesher::FullProjectionPass(bool bParallel)
```

[Разбор связанной реализации](symbols-0638.md#sym-637712)

Комментарий исходника

```
Project vertices onto projection target.
```

<a id="sym-639640"></a>

## UE::Geometry::FRemesher::ProjectVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 284 · prototype

```
UE_API void UE::Geometry::FRemesher::ProjectVertex(int VertexID,IProjectionTarget * UseTarget)
```

[Разбор связанной реализации](symbols-0638.md#sym-637698)

Комментарий исходника

```
Project a single vertex using the given target
```

<a id="sym-639641"></a>

## UE::Geometry::FRemesher::GetProjectedCollapsePosition

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 287 · prototype

```
UE_API FVector3d UE::Geometry::FRemesher::GetProjectedCollapsePosition(int VertexID,const FVector3d & vNewPos)
```

[Разбор связанной реализации](symbols-0638.md#sym-637699)

Комментарий исходника

```
used by collapse-edge to get projected position for new vertex
```

<a id="sym-639642"></a>

## UE::Geometry::FRemesher::ApplyToProjectVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 290 · prototype

```
UE_API void UE::Geometry::FRemesher::ApplyToProjectVertices(const TFunction<void (int)> & VertexProjectFunc)
```

[Разбор связанной реализации](symbols-0638.md#sym-637715)

Комментарий исходника

```
Apply the given projection function to all vertices in the mesh
```

<a id="sym-639643"></a>

## UE::Geometry::FRemesher::MoveVerticesParallel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 295 · prototype

```
UE_API void UE::Geometry::FRemesher::MoveVerticesParallel(TFunction<FVector3d (int,bool &)> NewVertexPosition)
```

[Разбор связанной реализации](symbols-0638.md#sym-637716)

Комментарий исходника

```
Move all vertices in parallel. Update the timestamps.
The NewVertexPosition function accepts a vertex index and returns a new vertex position, as well as setting the
bool out-param to indicate that the vertex has moved.
```

<a id="sym-639644"></a>

## UE::Geometry::FRemesher::ProfileBeginPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 309 · function

```
void UE::Geometry::FRemesher::ProfileBeginPass()
```

AST · строки 309–321

```
311 Если (ENABLE_PROFILING)
313   Записывает в COUNT_SPLITS значение COUNT_COLLAPSES = COUNT_FLIPS = 0
```

<a id="sym-639645"></a>

## UE::Geometry::FRemesher::ProfileEndPass

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 323 · function

```
void UE::Geometry::FRemesher::ProfileEndPass()
```

AST · строки 323–336

```
325 Если (ENABLE_PROFILING)
```

<a id="sym-639646"></a>

## UE::Geometry::FRemesher::ProfileBeginOps

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 338 · function

```
void UE::Geometry::FRemesher::ProfileBeginOps()
```

AST · строки 338–341

```
339 Пустое тело функции.
```

<a id="sym-639647"></a>

## UE::Geometry::FRemesher::ProfileEndOps

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 342 · function

```
void UE::Geometry::FRemesher::ProfileEndOps()
```

AST · строки 342–345

```
343 Пустое тело функции.
```

<a id="sym-639648"></a>

## UE::Geometry::FRemesher::ProfileBeginSmooth

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 346 · function

```
void UE::Geometry::FRemesher::ProfileBeginSmooth()
```

AST · строки 346–349

```
347 Пустое тело функции.
```

<a id="sym-639649"></a>

## UE::Geometry::FRemesher::ProfileEndSmooth

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 350 · function

```
void UE::Geometry::FRemesher::ProfileEndSmooth()
```

AST · строки 350–353

```
351 Пустое тело функции.
```

<a id="sym-639650"></a>

## UE::Geometry::FRemesher::ProfileBeginProject

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 354 · function

```
void UE::Geometry::FRemesher::ProfileBeginProject()
```

AST · строки 354–357

```
355 Пустое тело функции.
```

<a id="sym-639651"></a>

## UE::Geometry::FRemesher::ProfileEndProject

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 358 · function

```
void UE::Geometry::FRemesher::ProfileEndProject()
```

AST · строки 358–361

```
359 Пустое тело функции.
```

<a id="sym-639652"></a>

## UE::Geometry::FRemesher::ProfileBeginCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 363 · function

```
void UE::Geometry::FRemesher::ProfileBeginCollapse()
```

AST · строки 363–366

```
364 Пустое тело функции.
```

<a id="sym-639653"></a>

## UE::Geometry::FRemesher::ProfileEndCollapse

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 367 · function

```
void UE::Geometry::FRemesher::ProfileEndCollapse()
```

AST · строки 367–370

```
368 Пустое тело функции.
```

<a id="sym-639654"></a>

## UE::Geometry::FRemesher::ProfileBeginFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 371 · function

```
void UE::Geometry::FRemesher::ProfileBeginFlip()
```

AST · строки 371–374

```
372 Пустое тело функции.
```

<a id="sym-639655"></a>

## UE::Geometry::FRemesher::ProfileEndFlip

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 375 · function

```
void UE::Geometry::FRemesher::ProfileEndFlip()
```

AST · строки 375–378

```
376 Пустое тело функции.
```

<a id="sym-639656"></a>

## UE::Geometry::FRemesher::ProfileBeginSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 379 · function

```
void UE::Geometry::FRemesher::ProfileBeginSplit()
```

AST · строки 379–382

```
380 Пустое тело функции.
```

<a id="sym-639657"></a>

## UE::Geometry::FRemesher::ProfileEndSplit

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Remesher.h, строка 383 · function

```
void UE::Geometry::FRemesher::ProfileEndSplit()
```

AST · строки 383–386

```
384 Пустое тело функции.
```

<a id="sym-639658"></a>

## UE::Geometry::GetDetailMeshTrianglePoint_Raycast

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 26 · prototype

```
const void * UE::Geometry::GetDetailMeshTrianglePoint_Raycast(const IMeshBakerDetailSampler * DetailSpatial,const FVector3d & BasePoint,const FVector3d & BaseNormal,int32 & DetailTriangleOut,FVector3d & DetailTriBaryCoords,double Thickness,bool bFailToNearestPoint)
```

[Разбор связанной реализации](symbols-0638.md#sym-637718)

Комментарий исходника

```
Compute base/detail mesh correspondence by raycast
@return a pointer to the hit mesh, otherwise nullptr.
```

<a id="sym-639659"></a>

## UE::Geometry::GetDetailMeshTrianglePoint_Nearest

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 41 · prototype

```
const void * UE::Geometry::GetDetailMeshTrianglePoint_Nearest(const IMeshBakerDetailSampler * DetailSpatial,const FVector3d & BasePoint,int32 & DetailTriangleOut,FVector3d & DetailTriBaryCoords)
```

[Разбор связанной реализации](symbols-0638.md#sym-637719)

Комментарий исходника

```
Compute base/detail mesh correspondence by nearest distance
@return a pointer to the nearest mesh, otherwise nullptr.
```

<a id="sym-639660"></a>

## UE::Geometry::FMeshMapTileBuffer::FMeshMapTileBuffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 52 · function

```
UE::Geometry::FMeshMapTileBuffer::FMeshMapTileBuffer(const FImageTile & TileIn,const int32 PixelSizeIn)
```

AST · строки 52–57

```
53 Инициализирует — : Tile(TileIn) , PixelSize(PixelSizeIn + 1)
56 Записывает в Buffer значение static_cast<float*>(FMemory::MallocZeroed(sizeof(float) * PixelSize * Tile.Num()))
```

<a id="sym-639661"></a>

## UE::Geometry::FMeshMapTileBuffer::~FMeshMapTileBuffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 59 · function

```
UE::Geometry::FMeshMapTileBuffer::~FMeshMapTileBuffer()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FMemory::Free(Buffer)
```

<a id="sym-639662"></a>

## UE::Geometry::FMeshMapTileBuffer::GetPixelWeight

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 64 · function

```
float & UE::Geometry::FMeshMapTileBuffer::GetPixelWeight(const int64 LinearIdx) const
```

Границы Ctags · строки 64–68

```
66 Вызывает checkSlow(LinearIdx >= 0 && LinearIdx < Tile.Num())
67 Возвращает Buffer[LinearIdx * PixelSize]
```

<a id="sym-639663"></a>

## UE::Geometry::FMeshMapTileBuffer::GetPixel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 70 · function

```
float * UE::Geometry::FMeshMapTileBuffer::GetPixel(const int64 LinearIdx) const
```

AST · строки 70–74

```
72 Вызывает checkSlow(LinearIdx >= 0 && LinearIdx < Tile.Num())
73 Возвращает &Buffer[LinearIdx * PixelSize + 1]
```

<a id="sym-639664"></a>

## UE::Geometry::FMeshMapTileBuffer::GetTile

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 76 · function

```
const FImageTile & UE::Geometry::FMeshMapTileBuffer::GetTile() const
```

Границы Ctags · строки 76–79

```
78 Возвращает Tile
```

<a id="sym-639665"></a>

## UE::Geometry::IMeshBakerDetailSampler::~IMeshBakerDetailSampler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 110 · prototype

```
UE::Geometry::IMeshBakerDetailSampler::~IMeshBakerDetailSampler()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639666"></a>

## UE::Geometry::IMeshBakerDetailSampler::ProcessMeshes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 113 · prototype

```
void UE::Geometry::IMeshBakerDetailSampler::ProcessMeshes(TFunctionRef<void (const void *)> ProcessFn) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639667"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetTriangleCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 116 · prototype

```
int32 UE::Geometry::IMeshBakerDetailSampler::GetTriangleCount(const void * Mesh) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639668"></a>

## UE::Geometry::IMeshBakerDetailSampler::SetTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 119 · function

```
void UE::Geometry::IMeshBakerDetailSampler::SetTangents(const void * Mesh,FMeshTangentsd * Tangents)
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-639669"></a>

## UE::Geometry::IMeshBakerDetailSampler::SetTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 124 · prototype

```
void UE::Geometry::IMeshBakerDetailSampler::SetTextureMap(const void * Mesh,const FBakeDetailTexture & Map)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639670"></a>

## UE::Geometry::IMeshBakerDetailSampler::SetNormalTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 127 · prototype

```
void UE::Geometry::IMeshBakerDetailSampler::SetNormalTextureMap(const void * Mesh,const FBakeDetailNormalTexture & Map)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639671"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 130 · prototype

```
const FBakeDetailTexture * UE::Geometry::IMeshBakerDetailSampler::GetTextureMap(const void * Mesh) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639672"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetNormalTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 132 · prototype

```
const FBakeDetailNormalTexture * UE::Geometry::IMeshBakerDetailSampler::GetNormalTextureMap(const void * Mesh) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639673"></a>

## UE::Geometry::IMeshBakerDetailSampler::SupportsIdentityCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 135 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::SupportsIdentityCorrespondence() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639674"></a>

## UE::Geometry::IMeshBakerDetailSampler::SupportsNearestPointCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 138 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::SupportsNearestPointCorrespondence() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639675"></a>

## UE::Geometry::IMeshBakerDetailSampler::SupportsRaycastCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 141 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::SupportsRaycastCorrespondence() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639676"></a>

## UE::Geometry::IMeshBakerDetailSampler::SupportsCustomCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 144 · function

```
bool UE::Geometry::IMeshBakerDetailSampler::SupportsCustomCorrespondence() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–147

```
146 Возвращает false
```

<a id="sym-639677"></a>

## UE::Geometry::IMeshBakerDetailSampler::ComputeCustomCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 149 · function

```
void * UE::Geometry::IMeshBakerDetailSampler::ComputeCustomCorrespondence(const FMeshUVSampleInfo & SampleInfo,FMeshMapEvaluator::FCorrespondenceSample & ValueOut) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 149–152

```
151 Возвращает nullptr
```

<a id="sym-639678"></a>

## UE::Geometry::IMeshBakerDetailSampler::IsValidCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 154 · function

```
bool UE::Geometry::IMeshBakerDetailSampler::IsValidCorrespondence(const FMeshMapEvaluator::FCorrespondenceSample & Sample) const
```

AST · строки 154–157

```
156 Возвращает Sample.DetailMesh && IsTriangle(Sample.DetailMesh, Sample.DetailTriID)
```

<a id="sym-639679"></a>

## UE::Geometry::IMeshBakerDetailSampler::FindNearestTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 167 · function

```
const void * UE::Geometry::IMeshBakerDetailSampler::FindNearestTriangle(const FVector3d & Point,double & NearestDistSqrOut,int & TriId,FVector3d & TriBaryCoords,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 167–175

```
174 Возвращает nullptr
```

<a id="sym-639680"></a>

## UE::Geometry::IMeshBakerDetailSampler::FindNearestHitTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 186 · function

```
const void * UE::Geometry::IMeshBakerDetailSampler::FindNearestHitTriangle(const FRay3d & Ray,double & NearestT,int & TriId,FVector3d & TriBaryCoords,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 186–194

```
193 Возвращает nullptr
```

<a id="sym-639681"></a>

## UE::Geometry::IMeshBakerDetailSampler::TestAnyHitTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 202 · function

```
bool UE::Geometry::IMeshBakerDetailSampler::TestAnyHitTriangle(const FRay3d & Ray,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–207

```
206 Возвращает false
```

<a id="sym-639682"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetBounds

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 210 · prototype

```
FAxisAlignedBox3d UE::Geometry::IMeshBakerDetailSampler::GetBounds() const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639683"></a>

## UE::Geometry::IMeshBakerDetailSampler::IsTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 217 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::IsTriangle(const void * Mesh,const int TriId) const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639684"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 224 · prototype

```
FIndex3i UE::Geometry::IMeshBakerDetailSampler::GetTriangle(const void * Mesh,const int TriId) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639685"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetTriNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 231 · prototype

```
FVector3d UE::Geometry::IMeshBakerDetailSampler::GetTriNormal(const void * Mesh,const int TriId) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639686"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetTriUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 242 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::GetTriUVs(const void * Mesh,int TriId,int UVLayer,FVector2f & UV0,FVector2f & UV1,FVector2f & UV2) const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639687"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetMaterialID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 249 · prototype

```
int32 UE::Geometry::IMeshBakerDetailSampler::GetMaterialID(const void * Mesh,const int TriId) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639688"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetPolyGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 256 · prototype

```
int32 UE::Geometry::IMeshBakerDetailSampler::GetPolyGroupID(const void * Mesh,const int TriId) const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639689"></a>

## UE::Geometry::IMeshBakerDetailSampler::HasNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 262 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::HasNormals(const void * Mesh) const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639690"></a>

## UE::Geometry::IMeshBakerDetailSampler::HasUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 269 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::HasUVs(const void * Mesh,int UVLayer=0) const
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639691"></a>

## UE::Geometry::IMeshBakerDetailSampler::HasTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 275 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::HasTangents(const void * Mesh) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639692"></a>

## UE::Geometry::IMeshBakerDetailSampler::HasColors

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 281 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::HasColors(const void * Mesh) const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639693"></a>

## UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolatePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 290 · prototype

```
FVector3d UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolatePoint(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords) const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639694"></a>

## UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 303 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateNormal(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,FVector3f & NormalOut) const
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639695"></a>

## UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 318 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateUV(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,const int UVLayer,FVector2f & UVOut) const
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639696"></a>

## UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 333 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateColor(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,FVector4f & ColorOut) const
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639697"></a>

## UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 348 · prototype

```
bool UE::Geometry::IMeshBakerDetailSampler::TriBaryInterpolateTangents(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,FVector3d & TangentX,FVector3d & TangentY) const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639698"></a>

## UE::Geometry::IMeshBakerDetailSampler::GetCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 360 · prototype

```
void UE::Geometry::IMeshBakerDetailSampler::GetCurvature(const void * Mesh,FMeshVertexCurvatureCache & CurvatureCache) const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639699"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::FMeshBakerDynamicMeshSampler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 374 · function

```
FMeshBakerDynamicMeshSampler UE::Geometry::FMeshBakerDynamicMeshSampler::FMeshBakerDynamicMeshSampler(const FDynamicMesh3 * Mesh,const FDynamicMeshAABBTree3 * Spatial,const FMeshTangentsd * Tangents=nullptr)
```

AST · строки 374–377

```
375 Инициализирует — : DetailMesh(Mesh), DetailSpatial(Spatial), DetailTangents(Tangents)
376 Пустое тело функции.
```

<a id="sym-639700"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::ProcessMeshes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 379 · function

```
void UE::Geometry::FMeshBakerDynamicMeshSampler::ProcessMeshes(TFunctionRef<void (const void *)> ProcessFn) const
```

Передаёт управление ProcessFn с аргументами DetailMesh. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает ProcessFn(DetailMesh)
```

<a id="sym-639701"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriangleCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 384 · function

```
int32 UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriangleCount(const void * Mesh) const
```

AST · строки 384–388

```
386 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
387 Возвращает DynamicMesh->TriangleCount()
```

<a id="sym-639702"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::SetTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 390 · function

```
void UE::Geometry::FMeshBakerDynamicMeshSampler::SetTangents(const void * Mesh,FMeshTangentsd * Tangents)
```

Выполняет присваивание DetailTangents из Tangents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 390–393

```
392 Записывает в DetailTangents значение Tangents
```

<a id="sym-639703"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::SetTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 395 · function

```
void UE::Geometry::FMeshBakerDynamicMeshSampler::SetTextureMap(const void * Mesh,const FBakeDetailTexture & Map)
```

Выполняет присваивание DetailTextureMap из Map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–398

```
397 Записывает в DetailTextureMap значение Map
```

<a id="sym-639704"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::SetNormalTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 400 · function

```
void UE::Geometry::FMeshBakerDynamicMeshSampler::SetNormalTextureMap(const void * Mesh,const FBakeDetailNormalTexture & Map)
```

Выполняет присваивание DetailNormalTextureMap из Map. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 400–403

```
402 Записывает в DetailNormalTextureMap значение Map
```

<a id="sym-639705"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 405 · function

```
const FBakeDetailTexture * UE::Geometry::FMeshBakerDynamicMeshSampler::GetTextureMap(const void * Mesh) const
```

Применяет унарный оператор & к DetailTextureMap и возвращает результат.

AST · строки 405–408

```
407 Возвращает &DetailTextureMap
```

<a id="sym-639706"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetNormalTextureMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 410 · function

```
const FBakeDetailNormalTexture * UE::Geometry::FMeshBakerDynamicMeshSampler::GetNormalTextureMap(const void * Mesh) const
```

Применяет унарный оператор & к DetailNormalTextureMap и возвращает результат.

AST · строки 410–413

```
412 Возвращает &DetailNormalTextureMap
```

<a id="sym-639707"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::SupportsIdentityCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 415 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::SupportsIdentityCorrespondence() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 415–418

```
417 Возвращает true
```

<a id="sym-639708"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::SupportsNearestPointCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 420 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::SupportsNearestPointCorrespondence() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 420–423

```
422 Возвращает true
```

<a id="sym-639709"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::SupportsRaycastCorrespondence

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 425 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::SupportsRaycastCorrespondence() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 425–428

```
427 Возвращает true
```

<a id="sym-639710"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::FindNearestTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 430 · function

```
const void * UE::Geometry::FMeshBakerDynamicMeshSampler::FindNearestTriangle(const FVector3d & Point,double & NearestDistSqrOut,int & TriId,FVector3d & TriBaryCoords,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

AST · строки 430–444

```
437 Записывает в TriId значение DetailSpatial->FindNearestTriangle(Point, NearestDistSqrOut, Options)
438 Если (DetailMesh->IsTriangle(TriId))
440   Объявляет — const FDistPoint3Triangle3d DistQuery = TMeshQueries<FDynamicMesh3>::TriangleDistance(*DetailMesh, TriId, Point);
441   Записывает в TriBaryCoords значение DistQuery.TriangleBaryCoords
443 Возвращает DetailMesh
```

<a id="sym-639711"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::FindNearestHitTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 446 · function

```
const void * UE::Geometry::FMeshBakerDynamicMeshSampler::FindNearestHitTriangle(const FRay3d & Ray,double & NearestT,int & TriId,FVector3d & TriBaryCoords,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

AST · строки 446–455

```
453 Объявляет — const bool bHit = DetailSpatial->FindNearestHitTriangle(Ray, NearestT, TriId, TriBaryCoords, Options);
454 Возвращает bHit ? DetailMesh : nullptr
```

<a id="sym-639712"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::TestAnyHitTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 457 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::TestAnyHitTriangle(const FRay3d & Ray,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

Возвращает результат DetailSpatial->TestAnyHitTriangle с аргументами Ray, Options. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–462

```
461 Возвращает DetailSpatial->TestAnyHitTriangle(Ray, Options)
```

<a id="sym-639713"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetBounds

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 464 · function

```
FAxisAlignedBox3d UE::Geometry::FMeshBakerDynamicMeshSampler::GetBounds() const
```

Возвращает результат DetailMesh->GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает DetailMesh->GetBounds()
```

<a id="sym-639714"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::IsTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 469 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::IsTriangle(const void * Mesh,const int TriId) const
```

AST · строки 469–473

```
471 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
472 Возвращает DynamicMesh->IsTriangle(TriId)
```

<a id="sym-639715"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 475 · function

```
FIndex3i UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriangle(const void * Mesh,const int TriId) const
```

AST · строки 475–479

```
477 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
478 Возвращает DynamicMesh->GetTriangle(TriId)
```

<a id="sym-639716"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 481 · function

```
FVector3d UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriNormal(const void * Mesh,const int TriId) const
```

AST · строки 481–485

```
483 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
484 Возвращает DynamicMesh->GetTriNormal(TriId)
```

<a id="sym-639717"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 487 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::GetTriUVs(const void * Mesh,int TriId,int UVLayer,FVector2f & UV0,FVector2f & UV1,FVector2f & UV2) const
```

AST · строки 487–502

```
489 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
490 Если (const FDynamicMeshAttributeSet* Attributes = DynamicMesh->Attributes())
492   Если (const FDynamicMeshUVOverlay* UVOverlay = Attributes->GetUVLayer(UVLayer))
494     Если (UVOverlay->IsSetTriangle(TriId))
496       Вызывает UVOverlay->GetTriElements(TriId, UV0, UV1, UV2)
497       Возвращает true
501 Возвращает false
```

<a id="sym-639718"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetMaterialID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 504 · function

```
int32 UE::Geometry::FMeshBakerDynamicMeshSampler::GetMaterialID(const void * Mesh,const int TriId) const
```

AST · строки 504–509

```
506 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
507 Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDOverlay = DynamicMesh->Attributes()->GetMaterialID();
508 Возвращает MaterialIDOverlay ? MaterialIDOverlay->GetValue(TriId) : IndexConstants::InvalidID
```

<a id="sym-639719"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetPolyGroupID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 511 · function

```
int32 UE::Geometry::FMeshBakerDynamicMeshSampler::GetPolyGroupID(const void * Mesh,const int TriID) const
```

AST · строки 511–515

```
513 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
514 Возвращает DynamicMesh->GetTriangleGroup(TriID)
```

<a id="sym-639720"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::HasNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 517 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::HasNormals(const void * Mesh) const
```

AST · строки 517–521

```
519 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
520 Возвращает DynamicMesh && DynamicMesh->HasAttributes() && DynamicMesh->Attributes()->PrimaryNormals()
```

<a id="sym-639721"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::HasUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 523 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::HasUVs(const void * Mesh,const int UVLayer=0) const
```

AST · строки 523–527

```
525 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
526 Возвращает DynamicMesh && DynamicMesh->HasAttributes() && DynamicMesh->Attributes()->GetUVLayer(UVLayer)
```

<a id="sym-639722"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::HasTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 529 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::HasTangents(const void * Mesh) const
```

Результат определяет оператор != для левого операнда DetailTangents и правого операнда nullptr.

AST · строки 529–532

```
531 Возвращает DetailTangents != nullptr
```

<a id="sym-639723"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::HasColors

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 534 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::HasColors(const void * Mesh) const
```

AST · строки 534–538

```
536 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
537 Возвращает DynamicMesh && DynamicMesh->HasAttributes() && DynamicMesh->Attributes()->PrimaryColors()
```

<a id="sym-639724"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolatePoint

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 540 · function

```
FVector3d UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolatePoint(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords) const
```

AST · строки 540–547

```
545 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
546 Возвращает DynamicMesh->GetTriBaryPoint(TriId, BaryCoords.X, BaryCoords.Y, BaryCoords.Z)
```

<a id="sym-639725"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 549 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateNormal(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,FVector3f & NormalOut) const
```

AST · строки 549–565

```
555 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
556 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = DynamicMesh->Attributes()->PrimaryNormals();
557 Объявляет — const bool bValid = NormalOverlay && NormalOverlay->IsSetTriangle(TriId);
558 Если (bValid)
560   Объявляет — FVector3d Normal;
561   Вызывает NormalOverlay->GetTriBaryInterpolate(TriId, &BaryCoords.X, &Normal.X)
562   Записывает в NormalOut значение FVector3f(Normal)
564 Возвращает bValid
```

<a id="sym-639726"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 567 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateUV(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,const int UVLayer,FVector2f & UVOut) const
```

AST · строки 567–584

```
574 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
575 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = DynamicMesh->Attributes()->GetUVLayer(UVLayer);
576 Объявляет — const bool bValid = UVOverlay && UVOverlay->IsSetTriangle(TriId);
577 Если (bValid)
579   Объявляет — FVector2d UV;
580   Вызывает UVOverlay->GetTriBaryInterpolate(TriId, &BaryCoords.X, &UV.X)
581   Записывает в UVOut значение FVector2f(UV)
583 Возвращает bValid
```

<a id="sym-639727"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 586 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateColor(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,FVector4f & ColorOut) const
```

AST · строки 586–602

```
592 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
593 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = DynamicMesh->Attributes()->PrimaryColors();
594 Объявляет — const bool bValid = ColorOverlay && ColorOverlay->IsSetTriangle(TriId);
595 Если (bValid)
597   Объявляет — FVector4d Color;
598   Вызывает ColorOverlay->GetTriBaryInterpolate(TriId, &BaryCoords.X, &Color.X)
599   Записывает в ColorOut значение FVector4f(Color)
601 Возвращает bValid
```

<a id="sym-639728"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 604 · function

```
bool UE::Geometry::FMeshBakerDynamicMeshSampler::TriBaryInterpolateTangents(const void * Mesh,const int32 TriId,const FVector3d & BaryCoords,FVector3d & TangentX,FVector3d & TangentY) const
```

AST · строки 604–619

```
612 Объявляет — bool bSuccess = false;
613 Если (DetailTangents)
615   Вызывает DetailTangents->GetInterpolatedTriangleTangent(TriId, BaryCoords, TangentX, TangentY)
616   Записывает в bSuccess значение true
618 Возвращает bSuccess
```

<a id="sym-639729"></a>

## UE::Geometry::FMeshBakerDynamicMeshSampler::GetCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBakerCommon.h, строка 621 · function

```
void UE::Geometry::FMeshBakerDynamicMeshSampler::GetCurvature(const void * Mesh,FMeshVertexCurvatureCache & CurvatureCache) const
```

AST · строки 621–628

```
625 Объявляет — const FDynamicMesh3* DynamicMesh = static_cast<const FDynamicMesh3*>(Mesh);
626 Вызывает CurvatureCache.BuildAll(*DynamicMesh)
627 Вызывает ensure(CurvatureCache.Num() == DetailMesh->MaxVertexID())
```

<a id="sym-639730"></a>

## UE::Geometry::FMeshBaseBaker::~FMeshBaseBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 21 · prototype

```
UE::Geometry::FMeshBaseBaker::~FMeshBaseBaker()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639731"></a>

## UE::Geometry::FMeshBaseBaker::SetDetailSampler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 43 · function

```
void UE::Geometry::FMeshBaseBaker::SetDetailSampler(IMeshBakerDetailSampler * Sampler)
```

Выполняет присваивание DetailSampler из Sampler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в DetailSampler значение Sampler
```

<a id="sym-639732"></a>

## UE::Geometry::FMeshBaseBaker::SetTargetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 47 · function

```
void UE::Geometry::FMeshBaseBaker::SetTargetMesh(const FDynamicMesh3 * Mesh)
```

Выполняет присваивание TargetMesh из Mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в TargetMesh значение Mesh
```

<a id="sym-639733"></a>

## UE::Geometry::FMeshBaseBaker::SetTargetMeshTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 51 · function

```
void UE::Geometry::FMeshBaseBaker::SetTargetMeshTangents(const TSharedPtr<FMeshTangentsd,ESPMode::ThreadSafe> & Tangents)
```

Выполняет присваивание TargetMeshTangents из Tangents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в TargetMeshTangents значение Tangents
```

<a id="sym-639734"></a>

## UE::Geometry::FMeshBaseBaker::SetTargetMeshUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 55 · function

```
void UE::Geometry::FMeshBaseBaker::SetTargetMeshUVLayer(const int32 UVLayerIn)
```

Выполняет присваивание TargetMeshUVLayer из UVLayerIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в TargetMeshUVLayer значение UVLayerIn
```

<a id="sym-639735"></a>

## UE::Geometry::FMeshBaseBaker::SetProjectionDistance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 59 · function

```
void UE::Geometry::FMeshBaseBaker::SetProjectionDistance(const double ProjectionDistanceIn)
```

Выполняет присваивание ProjectionDistance из ProjectionDistanceIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в ProjectionDistance значение ProjectionDistanceIn
```

<a id="sym-639736"></a>

## UE::Geometry::FMeshBaseBaker::SetCorrespondenceStrategy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 63 · function

```
void UE::Geometry::FMeshBaseBaker::SetCorrespondenceStrategy(const ECorrespondenceStrategy Strategy)
```

Выполняет присваивание CorrespondenceStrategy из Strategy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в CorrespondenceStrategy значение Strategy
```

<a id="sym-639737"></a>

## UE::Geometry::FMeshBaseBaker::GetTargetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 69 · function

```
const FDynamicMesh3 * UE::Geometry::FMeshBaseBaker::GetTargetMesh() const
```

AST · строки 69–72

```
71 Возвращает TargetMesh
```

<a id="sym-639738"></a>

## UE::Geometry::FMeshBaseBaker::GetTargetMeshUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 73 · function

```
const FDynamicMeshUVOverlay * UE::Geometry::FMeshBaseBaker::GetTargetMeshUVs() const
```

AST · строки 73–77

```
75 Вызывает check(TargetMesh && TargetMesh->HasAttributes() && TargetMeshUVLayer < TargetMesh->Attributes()->NumUVLayers())
76 Возвращает TargetMesh->Attributes()->GetUVLayer(TargetMeshUVLayer)
```

<a id="sym-639739"></a>

## UE::Geometry::FMeshBaseBaker::GetTargetMeshUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 78 · function

```
int32 UE::Geometry::FMeshBaseBaker::GetTargetMeshUVLayer() const
```

AST · строки 78–81

```
80 Возвращает TargetMeshUVLayer
```

<a id="sym-639740"></a>

## UE::Geometry::FMeshBaseBaker::GetTargetMeshNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 82 · function

```
const FDynamicMeshNormalOverlay * UE::Geometry::FMeshBaseBaker::GetTargetMeshNormals() const
```

AST · строки 82–86

```
84 Вызывает check(TargetMesh && TargetMesh->HasAttributes())
85 Возвращает TargetMesh->Attributes()->PrimaryNormals()
```

<a id="sym-639741"></a>

## UE::Geometry::FMeshBaseBaker::GetTargetMeshTangents

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 87 · function

```
const FMeshTangentsd * UE::Geometry::FMeshBaseBaker::GetTargetMeshTangents() const
```

Возвращает результат TargetMeshTangents.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает TargetMeshTangents.Get()
```

<a id="sym-639742"></a>

## UE::Geometry::FMeshBaseBaker::GetDetailSampler

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 93 · function

```
const IMeshBakerDetailSampler * UE::Geometry::FMeshBaseBaker::GetDetailSampler() const
```

AST · строки 93–96

```
95 Возвращает DetailSampler
```

<a id="sym-639743"></a>

## UE::Geometry::FMeshBaseBaker::GetProjectionDistance

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 99 · function

```
double UE::Geometry::FMeshBaseBaker::GetProjectionDistance() const
```

AST · строки 99–102

```
101 Возвращает ProjectionDistance
```

<a id="sym-639744"></a>

## UE::Geometry::FMeshBaseBaker::GetCorrespondenceStrategy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshBaseBaker.h, строка 103 · function

```
ECorrespondenceStrategy UE::Geometry::FMeshBaseBaker::GetCorrespondenceStrategy() const
```

AST · строки 103–106

```
105 Возвращает CorrespondenceStrategy
```

<a id="sym-639745"></a>

## UE::Geometry::FMeshConstantMapEvaluator::FMeshConstantMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 22 · prototype

```
UE::Geometry::FMeshConstantMapEvaluator::FMeshConstantMapEvaluator()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639746"></a>

## UE::Geometry::FMeshConstantMapEvaluator::FMeshConstantMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 23 · prototype

```
UE_API UE::Geometry::FMeshConstantMapEvaluator::FMeshConstantMapEvaluator(float ValueIn)
```

[Разбор связанной реализации](symbols-0638.md#sym-637720)

<a id="sym-639747"></a>

## UE::Geometry::FMeshConstantMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 26 · prototype

```
UE_API void UE::Geometry::FMeshConstantMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0638.md#sym-637721)

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639748"></a>

## UE::Geometry::FMeshConstantMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 28 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshConstantMapEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639749"></a>

## UE::Geometry::FMeshConstantMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 30 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshConstantMapEvaluator::Type() const
```

AST · строки 30–30

```
30 Возвращает EMeshMapEvaluatorType::Constant
```

<a id="sym-639750"></a>

## UE::Geometry::FMeshConstantMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 33 · prototype

```
UE_API void UE::Geometry::FMeshConstantMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637723)

<a id="sym-639751"></a>

## UE::Geometry::FMeshConstantMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 35 · prototype

```
UE_API void UE::Geometry::FMeshConstantMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637724)

<a id="sym-639752"></a>

## UE::Geometry::FMeshConstantMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 37 · prototype

```
UE_API void UE::Geometry::FMeshConstantMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637725)

<a id="sym-639753"></a>

## UE::Geometry::FMeshConstantMapEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshConstantMapEvaluator.h, строка 38 · prototype

```
UE_API void UE::Geometry::FMeshConstantMapEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637726)

<a id="sym-639754"></a>

## UE::Geometry::FMeshCurvatureMapBaker::~FMeshCurvatureMapBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 19 · prototype

```
UE::Geometry::FMeshCurvatureMapBaker::~FMeshCurvatureMapBaker()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639755"></a>

## UE::Geometry::FMeshCurvatureMapBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 72 · prototype

```
void UE::Geometry::FMeshCurvatureMapBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637728)

Комментарий исходника

```
Calculate bake result
```

<a id="sym-639756"></a>

## UE::Geometry::FMeshCurvatureMapBaker::CacheDetailCurvatures

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 75 · prototype

```
void UE::Geometry::FMeshCurvatureMapBaker::CacheDetailCurvatures(const FDynamicMesh3 * DetailMesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637727)

Комментарий исходника

```
populate Curvatures member if valid data has not been provided
```

<a id="sym-639757"></a>

## UE::Geometry::FMeshCurvatureMapBaker::GetResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 81 · function

```
const TUniquePtr<TImageBuilder<FVector3f>> & UE::Geometry::FMeshCurvatureMapBaker::GetResult() const
```

Границы Ctags · строки 81–81

```
81 Возвращает ResultBuilder
```

<a id="sym-639758"></a>

## UE::Geometry::FMeshCurvatureMapBaker::TakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 83 · function

```
TUniquePtr<TImageBuilder<FVector3f>> UE::Geometry::FMeshCurvatureMapBaker::TakeResult()
```

Возвращает результат MoveTemp с аргументами ResultBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает MoveTemp(ResultBuilder)
```

<a id="sym-639759"></a>

## UE::Geometry::FMeshCurvatureMapBaker::Bake_Single

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 89 · prototype

```
void UE::Geometry::FMeshCurvatureMapBaker::Bake_Single()
```

[Разбор связанной реализации](symbols-0638.md#sym-637734)

<a id="sym-639760"></a>

## UE::Geometry::FMeshCurvatureMapBaker::Bake_Multi

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 91 · prototype

```
void UE::Geometry::FMeshCurvatureMapBaker::Bake_Multi()
```

[Разбор связанной реализации](symbols-0638.md#sym-637738)

<a id="sym-639761"></a>

## UE::Geometry::FMeshCurvatureMapBaker::GetColorMapRange

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapBaker.h, строка 94 · prototype

```
void UE::Geometry::FMeshCurvatureMapBaker::GetColorMapRange(FVector3f & NegativeColor,FVector3f & ZeroColor,FVector3f & PositiveColor)
```

[Разбор связанной реализации](symbols-0638.md#sym-637739)

<a id="sym-639762"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 60 · prototype

```
UE_API void UE::Geometry::FMeshCurvatureMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0638.md#sym-637742)

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639763"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 62 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshCurvatureMapEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639764"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 64 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshCurvatureMapEvaluator::Type() const
```

AST · строки 64–64

```
64 Возвращает EMeshMapEvaluatorType::Curvature
```

<a id="sym-639765"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 67 · prototype

```
UE_API void UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637744)

<a id="sym-639766"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 69 · prototype

```
UE_API void UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637745)

<a id="sym-639767"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 71 · prototype

```
UE_API void UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637746)

<a id="sym-639768"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 73 · prototype

```
UE_API void UE::Geometry::FMeshCurvatureMapEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637747)

<a id="sym-639769"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::CacheDetailCurvatures

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 76 · prototype

```
UE_API void UE::Geometry::FMeshCurvatureMapEvaluator::CacheDetailCurvatures()
```

[Разбор связанной реализации](symbols-0638.md#sym-637740)

Комментарий исходника

```
Populate Curvatures member if valid data has not been provided
```

<a id="sym-639770"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::GetCurvature

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 89 · prototype

```
UE_API double UE::Geometry::FMeshCurvatureMapEvaluator::GetCurvature(int32 vid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-639771"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::GetColorMapRange

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 90 · prototype

```
UE_API void UE::Geometry::FMeshCurvatureMapEvaluator::GetColorMapRange(FVector3f & NegativeColorOut,FVector3f & ZeroColorOut,FVector3f & PositiveColorOut) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637750)

<a id="sym-639772"></a>

## UE::Geometry::FMeshCurvatureMapEvaluator::SampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshCurvatureMapEvaluator.h, строка 93 · prototype

```
UE_API double UE::Geometry::FMeshCurvatureMapEvaluator::SampleFunction(const FCorrespondenceSample & SampleData) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637748)

<a id="sym-639773"></a>

## UE::Geometry::FMeshGenericWorldPositionColorBaker::~FMeshGenericWorldPositionColorBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 25 · prototype

```
UE::Geometry::FMeshGenericWorldPositionColorBaker::~FMeshGenericWorldPositionColorBaker()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639774"></a>

## UE::Geometry::FMeshGenericWorldPositionColorBaker::__anoned9dbd7c0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 34 · function

```
UE::Geometry::FMeshGenericWorldPositionColorBaker::__anoned9dbd7c0102(FVector3d Position, FVector3d Normal)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Возвращает DefaultColor
```

<a id="sym-639775"></a>

## UE::Geometry::FMeshGenericWorldPositionColorBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 40 · prototype

```
UE_API void UE::Geometry::FMeshGenericWorldPositionColorBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637751)

<a id="sym-639776"></a>

## UE::Geometry::FMeshGenericWorldPositionColorBaker::GetResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 46 · function

```
const TUniquePtr<TImageBuilder<FVector4f>> & UE::Geometry::FMeshGenericWorldPositionColorBaker::GetResult() const
```

Границы Ctags · строки 46–46

```
46 Возвращает ResultBuilder
```

<a id="sym-639777"></a>

## UE::Geometry::FMeshGenericWorldPositionColorBaker::TakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 48 · function

```
TUniquePtr<TImageBuilder<FVector4f>> UE::Geometry::FMeshGenericWorldPositionColorBaker::TakeResult()
```

Возвращает результат MoveTemp с аргументами ResultBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает MoveTemp(ResultBuilder)
```

<a id="sym-639778"></a>

## UE::Geometry::FMeshGenericWorldPositionNormalBaker::~FMeshGenericWorldPositionNormalBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 64 · prototype

```
UE::Geometry::FMeshGenericWorldPositionNormalBaker::~FMeshGenericWorldPositionNormalBaker()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639779"></a>

## UE::Geometry::FMeshGenericWorldPositionNormalBaker::__anoned9dbd7c0202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 75 · function

```
UE::Geometry::FMeshGenericWorldPositionNormalBaker::__anoned9dbd7c0202(FVector3d Position, FVector3d Normal)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [this]
75 Возвращает DefaultNormal
```

<a id="sym-639780"></a>

## UE::Geometry::FMeshGenericWorldPositionNormalBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 81 · prototype

```
UE_API void UE::Geometry::FMeshGenericWorldPositionNormalBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637753)

<a id="sym-639781"></a>

## UE::Geometry::FMeshGenericWorldPositionNormalBaker::GetResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 87 · function

```
const TUniquePtr<TImageBuilder<FVector3f>> & UE::Geometry::FMeshGenericWorldPositionNormalBaker::GetResult() const
```

Границы Ctags · строки 87–87

```
87 Возвращает NormalsBuilder
```

<a id="sym-639782"></a>

## UE::Geometry::FMeshGenericWorldPositionNormalBaker::TakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshGenericWorldPositionBaker.h, строка 89 · function

```
TUniquePtr<TImageBuilder<FVector3f>> UE::Geometry::FMeshGenericWorldPositionNormalBaker::TakeResult()
```

Возвращает результат MoveTemp с аргументами NormalsBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает MoveTemp(NormalsBuilder)
```

<a id="sym-639783"></a>

## UE::Geometry::FMeshHeightMapEvaluator::FMeshHeightMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 34 · prototype

```
UE::Geometry::FMeshHeightMapEvaluator::FMeshHeightMapEvaluator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639784"></a>

## UE::Geometry::FMeshHeightMapEvaluator::FMeshHeightMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 35 · prototype

```
UE::Geometry::FMeshHeightMapEvaluator::FMeshHeightMapEvaluator(const FMeshHeightMapEvaluator &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639785"></a>

## UE::Geometry::FMeshHeightMapEvaluator::operator =

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 36 · prototype

```
FMeshHeightMapEvaluator & UE::Geometry::FMeshHeightMapEvaluator::operator =(const FMeshHeightMapEvaluator &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-639786"></a>

## UE::Geometry::FMeshHeightMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 39 · prototype

```
UE_API void UE::Geometry::FMeshHeightMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0638.md#sym-637755)

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639787"></a>

## UE::Geometry::FMeshHeightMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 41 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshHeightMapEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639788"></a>

## UE::Geometry::FMeshHeightMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 43 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshHeightMapEvaluator::Type() const
```

AST · строки 43–43

```
43 Возвращает EMeshMapEvaluatorType::Height
```

<a id="sym-639789"></a>

## UE::Geometry::FMeshHeightMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 46 · prototype

```
UE_API void UE::Geometry::FMeshHeightMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637757)

<a id="sym-639790"></a>

## UE::Geometry::FMeshHeightMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 48 · prototype

```
UE_API void UE::Geometry::FMeshHeightMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637758)

<a id="sym-639791"></a>

## UE::Geometry::FMeshHeightMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 50 · prototype

```
UE_API void UE::Geometry::FMeshHeightMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637759)

<a id="sym-639792"></a>

## UE::Geometry::FMeshHeightMapEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 51 · prototype

```
UE_API void UE::Geometry::FMeshHeightMapEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637760)

<a id="sym-639793"></a>

## UE::Geometry::FMeshHeightMapEvaluator::SampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshHeightMapEvaluator.h, строка 59 · prototype

```
UE_API float UE::Geometry::FMeshHeightMapEvaluator::SampleFunction(const FCorrespondenceSample & SampleData) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637761)

<a id="sym-639794"></a>

## UE::Geometry::FMeshImageBaker::~FMeshImageBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBaker.h, строка 15 · prototype

```
UE::Geometry::FMeshImageBaker::~FMeshImageBaker()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639795"></a>

## UE::Geometry::FMeshImageBaker::SetCache

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBaker.h, строка 17 · function

```
void UE::Geometry::FMeshImageBaker::SetCache(const FMeshImageBakingCache * CacheIn)
```

Выполняет присваивание ImageBakeCache из CacheIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в ImageBakeCache значение CacheIn
```

<a id="sym-639796"></a>

## UE::Geometry::FMeshImageBaker::GetCache

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBaker.h, строка 22 · function

```
const FMeshImageBakingCache * UE::Geometry::FMeshImageBaker::GetCache() const
```

AST · строки 22–25

```
24 Возвращает ImageBakeCache
```

<a id="sym-639797"></a>

## UE::Geometry::FMeshImageBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBaker.h, строка 27 · function

```
void UE::Geometry::FMeshImageBaker::Bake()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-639798"></a>

## UE::Geometry::FMeshImageBakingCache::SetDetailMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 41 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::SetDetailMesh(const FDynamicMesh3 * Mesh,const FDynamicMeshAABBTree3 * Spatial)
```

[Разбор связанной реализации](symbols-0638.md#sym-637762)

<a id="sym-639799"></a>

## UE::Geometry::FMeshImageBakingCache::SetBakeTargetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 42 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::SetBakeTargetMesh(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0638.md#sym-637763)

<a id="sym-639800"></a>

## UE::Geometry::FMeshImageBakingCache::SetDimensions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 44 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::SetDimensions(FImageDimensions Dimensions)
```

[Разбор связанной реализации](symbols-0638.md#sym-637764)

<a id="sym-639801"></a>

## UE::Geometry::FMeshImageBakingCache::SetUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 45 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::SetUVLayer(int32 UVLayer)
```

[Разбор связанной реализации](symbols-0638.md#sym-637766)

<a id="sym-639802"></a>

## UE::Geometry::FMeshImageBakingCache::SetThickness

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 46 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::SetThickness(double Thickness)
```

[Разбор связанной реализации](symbols-0638.md#sym-637767)

<a id="sym-639803"></a>

## UE::Geometry::FMeshImageBakingCache::SetCorrespondenceStrategy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 47 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::SetCorrespondenceStrategy(ECorrespondenceStrategy Strategy)
```

[Разбор связанной реализации](symbols-0638.md#sym-637768)

<a id="sym-639804"></a>

## UE::Geometry::FMeshImageBakingCache::SetGutterSize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 48 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::SetGutterSize(int32 GutterSize)
```

[Разбор связанной реализации](symbols-0638.md#sym-637765)

<a id="sym-639805"></a>

## UE::Geometry::FMeshImageBakingCache::GetDimensions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 50 · function

```
FImageDimensions UE::Geometry::FMeshImageBakingCache::GetDimensions() const
```

AST · строки 50–50

```
50 Возвращает Dimensions
```

<a id="sym-639806"></a>

## UE::Geometry::FMeshImageBakingCache::GetUVLayer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 51 · function

```
int32 UE::Geometry::FMeshImageBakingCache::GetUVLayer() const
```

AST · строки 51–51

```
51 Возвращает UVLayer
```

<a id="sym-639807"></a>

## UE::Geometry::FMeshImageBakingCache::GetThickness

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 52 · function

```
double UE::Geometry::FMeshImageBakingCache::GetThickness() const
```

AST · строки 52–52

```
52 Возвращает Thickness
```

<a id="sym-639808"></a>

## UE::Geometry::FMeshImageBakingCache::GetCorrespondenceStrategy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 53 · function

```
ECorrespondenceStrategy UE::Geometry::FMeshImageBakingCache::GetCorrespondenceStrategy() const
```

AST · строки 53–53

```
53 Возвращает CorrespondenceStrategy
```

<a id="sym-639809"></a>

## UE::Geometry::FMeshImageBakingCache::GetBakeTargetMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 55 · function

```
const FDynamicMesh3 * UE::Geometry::FMeshImageBakingCache::GetBakeTargetMesh() const
```

AST · строки 55–55

```
55 Возвращает TargetMesh
```

<a id="sym-639810"></a>

## UE::Geometry::FMeshImageBakingCache::GetBakeTargetUVs

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 56 · prototype

```
UE_API const FDynamicMeshUVOverlay * UE::Geometry::FMeshImageBakingCache::GetBakeTargetUVs() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637770)

<a id="sym-639811"></a>

## UE::Geometry::FMeshImageBakingCache::GetBakeTargetNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 57 · prototype

```
UE_API const FDynamicMeshNormalOverlay * UE::Geometry::FMeshImageBakingCache::GetBakeTargetNormals() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637771)

<a id="sym-639812"></a>

## UE::Geometry::FMeshImageBakingCache::GetDetailMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 59 · function

```
const FDynamicMesh3 * UE::Geometry::FMeshImageBakingCache::GetDetailMesh() const
```

AST · строки 59–59

```
59 Возвращает DetailMesh
```

<a id="sym-639813"></a>

## UE::Geometry::FMeshImageBakingCache::GetDetailSpatial

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 60 · function

```
const FDynamicMeshAABBTree3 * UE::Geometry::FMeshImageBakingCache::GetDetailSpatial() const
```

AST · строки 60–60

```
60 Возвращает DetailSpatial
```

<a id="sym-639814"></a>

## UE::Geometry::FMeshImageBakingCache::GetDetailNormals

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 61 · prototype

```
UE_API const FDynamicMeshNormalOverlay * UE::Geometry::FMeshImageBakingCache::GetDetailNormals() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637769)

<a id="sym-639815"></a>

## UE::Geometry::FMeshImageBakingCache::IsCacheValid

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 64 · function

```
bool UE::Geometry::FMeshImageBakingCache::IsCacheValid() const
```

AST · строки 64–64

```
64 Возвращает bOccupancyValid && bSamplesValid
```

<a id="sym-639816"></a>

## UE::Geometry::FMeshImageBakingCache::ValidateCache

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 66 · prototype

```
UE_API bool UE::Geometry::FMeshImageBakingCache::ValidateCache()
```

[Разбор связанной реализации](symbols-0638.md#sym-637777)

<a id="sym-639817"></a>

## UE::Geometry::FMeshImageBakingCache::EvaluateSamples

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 79 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::EvaluateSamples(TFunctionRef<void (const FVector2i &,const FCorrespondenceSample &)> SampleFunction,bool bParallel=true) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637781)

<a id="sym-639818"></a>

## UE::Geometry::FMeshImageBakingCache::GetOccupancyMap

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 82 · prototype

```
UE_API const FImageOccupancyMap * UE::Geometry::FMeshImageBakingCache::GetOccupancyMap() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637772)

<a id="sym-639819"></a>

## UE::Geometry::FMeshImageBakingCache::FindSamplingHoles

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 93 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::FindSamplingHoles(TFunctionRef<bool (const FVector2i &)> IsValidSampleFunction,TArray<FVector2i> & HolePixelsOut,bool bParallel=true) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637783)

Комментарий исходника

```
Iterate over valid samples in the Occupancy map to find "holes", ie pixels
where no valid sample could be computed according to IsValidSampleFunction. 
This can be used after a bake to find locations where the baked map needs to
be repaired as a post-process (eg using image infilling/etc), which can produce 
better results than (eg) using a "worse" sampling strategy to guarantee some
non-garbage result (eg Nearest-point sampling)
```

<a id="sym-639820"></a>

## UE::Geometry::FMeshImageBakingCache::__anon21e606e00102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 99 · function

```
UE::Geometry::FMeshImageBakingCache::__anon21e606e00102()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — []
99 Возвращает false
```

<a id="sym-639821"></a>

## UE::Geometry::FMeshImageBakingCache::InvalidateSamples

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 114 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::InvalidateSamples()
```

[Разбор связанной реализации](symbols-0638.md#sym-637773)

<a id="sym-639822"></a>

## UE::Geometry::FMeshImageBakingCache::InvalidateOccupancy

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshImageBakingCache.h, строка 119 · prototype

```
UE_API void UE::Geometry::FMeshImageBakingCache::InvalidateOccupancy()
```

[Разбор связанной реализации](symbols-0638.md#sym-637774)

<a id="sym-639823"></a>

## UE::Geometry::FMeshMapBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 35 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637791)

Комментарий исходника

```
Process all bakers to generate image results for each.
```

<a id="sym-639824"></a>

## UE::Geometry::FMeshMapBaker::AddEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 38 · prototype

```
UE_API int32 UE::Geometry::FMeshMapBaker::AddEvaluator(const TSharedPtr<FMeshMapEvaluator,ESPMode::ThreadSafe> & Eval)
```

[Разбор связанной реализации](symbols-0638.md#sym-637807)

Комментарий исходника

```
Add a baker to be processed.
```

<a id="sym-639825"></a>

## UE::Geometry::FMeshMapBaker::GetEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 41 · prototype

```
UE_API FMeshMapEvaluator * UE::Geometry::FMeshMapBaker::GetEvaluator(int32 EvalIdx) const
```

Комментарий исходника

```
@return the evaluator at the given index.
```

<a id="sym-639826"></a>

## UE::Geometry::FMeshMapBaker::NumEvaluators

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 44 · prototype

```
UE_API int32 UE::Geometry::FMeshMapBaker::NumEvaluators() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637810)

Комментарий исходника

```
@return the number of bake evaluators on this baker.
```

<a id="sym-639827"></a>

## UE::Geometry::FMeshMapBaker::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 47 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::Reset()
```

[Разбор связанной реализации](symbols-0638.md#sym-637809)

Комментарий исходника

```
Reset the list of bakers.
```

<a id="sym-639828"></a>

## UE::Geometry::FMeshMapBaker::GetBakeResults

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 50 · prototype

```
UE_API const TArrayView<TUniquePtr<TImageBuilder<FVector4f>>> UE::Geometry::FMeshMapBaker::GetBakeResults(int32 EvalIdx)
```

Комментарий исходника

```
@return the bake result image for a given baker index.
```

<a id="sym-639829"></a>

## UE::Geometry::FMeshMapBaker::__anond0c2fc200102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 53 · function

```
UE::Geometry::FMeshMapBaker::__anond0c2fc200102()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает false
```

<a id="sym-639830"></a>

## UE::Geometry::FMeshMapBaker::__anond0c2fc200202

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 57 · function

```
UE::Geometry::FMeshMapBaker::__anond0c2fc200202(TArray<TUniquePtr<TImageBuilder<FVector4f>>>& PostWriteToImageBakeResults)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Пустое тело функции.
```

<a id="sym-639831"></a>

## UE::Geometry::FMeshMapBaker::__anond0c2fc200302

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 61 · function

```
UE::Geometry::FMeshMapBaker::__anond0c2fc200302(bool bSampleValid, const FMeshMapEvaluator::FCorrespondenceSample& Sample, const FVector2d& UVPosition, const FVector2i& ImageCoords)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Пустое тело функции.
```

<a id="sym-639832"></a>

## UE::Geometry::FMeshMapBaker::SetDimensions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 86 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::SetDimensions(FImageDimensions DimensionsIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-639833"></a>

## UE::Geometry::FMeshMapBaker::SetGutterEnabled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 87 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::SetGutterEnabled(bool bEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-639834"></a>

## UE::Geometry::FMeshMapBaker::SetGutterSize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 88 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::SetGutterSize(int32 GutterSizeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-639835"></a>

## UE::Geometry::FMeshMapBaker::SetSamplesPerPixel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 89 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::SetSamplesPerPixel(int32 SamplesPerPixelIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-639836"></a>

## UE::Geometry::FMeshMapBaker::SetFilter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 90 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::SetFilter(EBakeFilterType FilterTypeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-639837"></a>

## UE::Geometry::FMeshMapBaker::SetTileSize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 91 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::SetTileSize(int TileSizeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-639838"></a>

## UE::Geometry::FMeshMapBaker::GetDimensions

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 93 · function

```
FImageDimensions UE::Geometry::FMeshMapBaker::GetDimensions() const
```

AST · строки 93–93

```
93 Возвращает Dimensions
```

<a id="sym-639839"></a>

## UE::Geometry::FMeshMapBaker::GetGutterEnabled

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 94 · function

```
bool UE::Geometry::FMeshMapBaker::GetGutterEnabled() const
```

AST · строки 94–94

```
94 Возвращает bGutterEnabled
```

<a id="sym-639840"></a>

## UE::Geometry::FMeshMapBaker::GetGutterSize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 95 · function

```
int32 UE::Geometry::FMeshMapBaker::GetGutterSize() const
```

AST · строки 95–95

```
95 Возвращает GutterSize
```

<a id="sym-639841"></a>

## UE::Geometry::FMeshMapBaker::GetSamplesPerPixel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 96 · function

```
int32 UE::Geometry::FMeshMapBaker::GetSamplesPerPixel() const
```

AST · строки 96–96

```
96 Возвращает SamplesPerPixel
```

<a id="sym-639842"></a>

## UE::Geometry::FMeshMapBaker::GetFilter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 97 · function

```
EBakeFilterType UE::Geometry::FMeshMapBaker::GetFilter() const
```

AST · строки 97–97

```
97 Возвращает FilterType
```

<a id="sym-639843"></a>

## UE::Geometry::FMeshMapBaker::GetTileSize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 98 · function

```
int32 UE::Geometry::FMeshMapBaker::GetTileSize() const
```

AST · строки 98–98

```
98 Возвращает TileSize
```

<a id="sym-639844"></a>

## UE::Geometry::FMeshMapBaker::ComputeUVCharts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 108 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::ComputeUVCharts(const FDynamicMesh3 & Mesh,TArray<int32> & MeshUVCharts)
```

[Разбор связанной реализации](symbols-0638.md#sym-637821)

Комментарий исходника

```
Computes the connected UV triangles and returns an array containing
the mapping from triangle ID to unique UV chart ID. If the mesh
has no UVs, the UVCharts will be initialized to 0.

@param Mesh the mesh to compute UV charts.
@param MeshUVCharts the triangle ID to UV Chart ID array.
```

<a id="sym-639845"></a>

## UE::Geometry::FMeshMapBaker::SetTargetMeshUVCharts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 119 · function

```
void UE::Geometry::FMeshMapBaker::SetTargetMeshUVCharts(TArray<int32> * UVChartsIn)
```

Выполняет присваивание TargetMeshUVCharts из UVChartsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в TargetMeshUVCharts значение UVChartsIn
```

<a id="sym-639846"></a>

## UE::Geometry::FMeshMapBaker::GetTargetMeshUVCharts

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 125 · function

```
const TArray<int32> * UE::Geometry::FMeshMapBaker::GetTargetMeshUVCharts() const
```

AST · строки 125–128

```
127 Возвращает TargetMeshUVCharts
```

<a id="sym-639847"></a>

## UE::Geometry::FMeshMapBaker::FBakeAnalytics::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 141 · function

```
void UE::Geometry::FMeshMapBaker::FBakeAnalytics::Reset()
```

AST · строки 141–148

```
143 Записывает в TotalBakeDuration значение 0.0
144 Записывает в WriteToImageDuration значение 0.0
145 Записывает в WriteToGutterDuration значение 0.0
146 Записывает в NumSamplePixels значение 0
147 Записывает в NumGutterPixels значение 0
```

<a id="sym-639848"></a>

## UE::Geometry::FMeshMapBaker::BakeSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 154 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::BakeSample(FMeshMapTileBuffer & TileBuffer,const FMeshMapEvaluator::FCorrespondenceSample & Sample,const FVector2d & QueryUVPosition,const FVector2i & ImageCoords,const FImageOccupancyMap & OccupancyMap)
```

[Разбор связанной реализации](symbols-0638.md#sym-637804)

Комментарий исходника

```
Evaluate this sample.
```

<a id="sym-639849"></a>

## UE::Geometry::FMeshMapBaker::InitBake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 162 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::InitBake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637789)

Комментарий исходника

```
Initialize evaluation contexts and precompute data for bake evaluation.
```

<a id="sym-639850"></a>

## UE::Geometry::FMeshMapBaker::InitBakeDefaults

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 165 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::InitBakeDefaults()
```

[Разбор связанной реализации](symbols-0638.md#sym-637790)

Комментарий исходника

```
Initialize bake sample default floats and colors.
```

<a id="sym-639851"></a>

## UE::Geometry::FMeshMapBaker::InitFilter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 168 · prototype

```
UE_API void UE::Geometry::FMeshMapBaker::InitFilter()
```

[Разбор связанной реализации](symbols-0638.md#sym-637818)

Комментарий исходника

```
Initialize filter
```

<a id="sym-639852"></a>

## UE::Geometry::FMeshMapBaker::EvaluatorIdsForMode

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 179 · function

```
const TArray<int32> & UE::Geometry::FMeshMapBaker::EvaluatorIdsForMode(FMeshMapEvaluator::EAccumulateMode Mode) const
```

Границы Ctags · строки 179–182

```
181 Возвращает BakeAccumulateLists[static_cast<int32>(Mode)]
```

<a id="sym-639853"></a>

## UE::Geometry::FMeshMapBaker::EvaluateFilter

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 220 · prototype

```
float UE::Geometry::FMeshMapBaker::EvaluateFilter(const FVector2d & Dist)
```

[Разбор связанной реализации](symbols-0638.md#sym-637819)

<a id="sym-639854"></a>

## UE::Geometry::FMeshMapBaker::EvaluateIsInFilterRegion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBaker.h, строка 223 · prototype

```
bool UE::Geometry::FMeshMapBaker::EvaluateIsInFilterRegion(const FVector2d & Dist)
```

[Разбор связанной реализации](symbols-0638.md#sym-637820)

<a id="sym-639855"></a>

## UE::Geometry::FMeshMapBakerQueue::FMeshMapBakerQueue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBakerQueue.h, строка 49 · function

```
UE::Geometry::FMeshMapBakerQueue::FMeshMapBakerQueue(SIZE_T Size)
```

AST · строки 49–57

```
50 Инициализирует — : NumSlots(Size)
52 Записывает в Slots значение new FSlotData[NumSlots]
53 Цикл — for (SIZE_T Idx = 0; Idx < NumSlots; ++Idx)
55   Записывает в Slots[Idx].Ptr значение nullptr
```

<a id="sym-639856"></a>

## UE::Geometry::FMeshMapBakerQueue::~FMeshMapBakerQueue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBakerQueue.h, строка 59 · function

```
UE::Geometry::FMeshMapBakerQueue::~FMeshMapBakerQueue()
```

AST · строки 59–67

```
61 Цикл — for (SIZE_T Idx = 0; Idx < NumSlots; ++Idx)
63   Вызывает ensure(Slots[Idx].Ptr.load(std::memory_order_acquire) == nullptr)
65 Операция — delete[] Slots
66 Вызывает ensure(Current == NumSlots)
```

<a id="sym-639857"></a>

## UE::Geometry::FMeshMapBakerQueue::Post

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBakerQueue.h, строка 75 · function

```
void UE::Geometry::FMeshMapBakerQueue::Post(SIZE_T Idx,void * Data)
```

AST · строки 75–78

```
77 Вызывает Slots[Idx].Ptr.store(Data, std::memory_order_release)
```

<a id="sym-639858"></a>

## UE::Geometry::FMeshMapBakerQueue::AcquireProcessLock

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBakerQueue.h, строка 88 · function

```
bool UE::Geometry::FMeshMapBakerQueue::AcquireProcessLock()
```

AST · строки 88–93

```
91 Объявляет — void* Data = Current < NumSlots ? Slots[Current].Ptr.load(std::memory_order_relaxed) : nullptr;
92 Возвращает Data ? !Acquired.test_and_set(std::memory_order_acquire) : false
```

<a id="sym-639859"></a>

## UE::Geometry::FMeshMapBakerQueue::Process

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBakerQueue.h, строка 106 · function

```
void * UE::Geometry::FMeshMapBakerQueue::Process()
```

AST · строки 106–118

```
108 Объявляет — void* Data = Current < NumSlots ? Slots[Current].Ptr.load(std::memory_order_acquire) : nullptr;
109 Если (Data)
111   Вызывает Slots[Current++].Ptr.store(nullptr, std::memory_order_release)
113 Иначе
113   Если (bFlush)
115     Операция — Current++
117 Возвращает Data
```

<a id="sym-639860"></a>

## UE::Geometry::FMeshMapBakerQueue::ReleaseProcessLock

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBakerQueue.h, строка 126 · function

```
void UE::Geometry::FMeshMapBakerQueue::ReleaseProcessLock()
```

Передаёт управление Acquired.clear с аргументами std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Acquired.clear(std::memory_order_release)
```

<a id="sym-639861"></a>

## UE::Geometry::FMeshMapBakerQueue::IsDone

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapBakerQueue.h, строка 132 · function

```
bool UE::Geometry::FMeshMapBakerQueue::IsDone() const
```

Результат определяет оператор >= для левого операнда Current и правого операнда NumSlots.

AST · строки 132–135

```
134 Возвращает Current >= NumSlots
```

<a id="sym-639862"></a>

## UE::Geometry::FMeshMapEvaluator::~FMeshMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 159 · prototype

```
UE::Geometry::FMeshMapEvaluator::~FMeshMapEvaluator()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639863"></a>

## UE::Geometry::FMeshMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 170 · prototype

```
void UE::Geometry::FMeshMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639864"></a>

## UE::Geometry::FMeshMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 173 · prototype

```
const TArray<EComponents> & UE::Geometry::FMeshMapEvaluator::DataLayout() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639865"></a>

## UE::Geometry::FMeshMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 176 · prototype

```
EMeshMapEvaluatorType UE::Geometry::FMeshMapEvaluator::Type() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-639866"></a>

## UE::Geometry::FMeshMapEvaluator::WriteToBuffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 185 · function

```
void UE::Geometry::FMeshMapEvaluator::WriteToBuffer(float * & Out,const float Data)
```

AST · строки 185–188

```
187 Записывает в *Out++ значение Data
```

<a id="sym-639867"></a>

## UE::Geometry::FMeshMapEvaluator::WriteToBuffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 196 · function

```
void UE::Geometry::FMeshMapEvaluator::WriteToBuffer(float * & Out,const FVector2f & Data)
```

AST · строки 196–200

```
198 Записывает в *Out++ значение Data.X
199 Записывает в *Out++ значение Data.Y
```

<a id="sym-639868"></a>

## UE::Geometry::FMeshMapEvaluator::WriteToBuffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 208 · function

```
void UE::Geometry::FMeshMapEvaluator::WriteToBuffer(float * & Out,const FVector3f & Data)
```

AST · строки 208–213

```
210 Записывает в *Out++ значение Data.X
211 Записывает в *Out++ значение Data.Y
212 Записывает в *Out++ значение Data.Z
```

<a id="sym-639869"></a>

## UE::Geometry::FMeshMapEvaluator::WriteToBuffer

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshMapEvaluator.h, строка 221 · function

```
void UE::Geometry::FMeshMapEvaluator::WriteToBuffer(float * & Out,const FVector4f & Data)
```

AST · строки 221–227

```
223 Записывает в *Out++ значение Data.X
224 Записывает в *Out++ значение Data.Y
225 Записывает в *Out++ значение Data.Z
226 Записывает в *Out++ значение Data.W
```

<a id="sym-639870"></a>

## UE::Geometry::FMeshNormalMapBaker::~FMeshNormalMapBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapBaker.h, строка 21 · prototype

```
UE::Geometry::FMeshNormalMapBaker::~FMeshNormalMapBaker()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639871"></a>

## UE::Geometry::FMeshNormalMapBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapBaker.h, строка 35 · prototype

```
UE_API void UE::Geometry::FMeshNormalMapBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637823)

<a id="sym-639872"></a>

## UE::Geometry::FMeshNormalMapBaker::GetResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapBaker.h, строка 41 · function

```
const TUniquePtr<TImageBuilder<FVector3f>> & UE::Geometry::FMeshNormalMapBaker::GetResult() const
```

Границы Ctags · строки 41–41

```
41 Возвращает NormalsBuilder
```

<a id="sym-639873"></a>

## UE::Geometry::FMeshNormalMapBaker::TakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapBaker.h, строка 43 · function

```
TUniquePtr<TImageBuilder<FVector3f>> UE::Geometry::FMeshNormalMapBaker::TakeResult()
```

Возвращает результат MoveTemp с аргументами NormalsBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает MoveTemp(NormalsBuilder)
```

<a id="sym-639874"></a>

## UE::Geometry::FMeshNormalMapEvaluator::FMeshNormalMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 25 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FMeshNormalMapEvaluator::FMeshNormalMapEvaluator()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639875"></a>

## UE::Geometry::FMeshNormalMapEvaluator::FMeshNormalMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 26 · prototype

```
UE::Geometry::FMeshNormalMapEvaluator::FMeshNormalMapEvaluator(const FMeshNormalMapEvaluator &)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639876"></a>

## UE::Geometry::FMeshNormalMapEvaluator::operator =

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 27 · prototype

```
FMeshNormalMapEvaluator & UE::Geometry::FMeshNormalMapEvaluator::operator =(const FMeshNormalMapEvaluator &)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-639877"></a>

## UE::Geometry::FMeshNormalMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 31 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Geometry::FMeshNormalMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639878"></a>

## UE::Geometry::FMeshNormalMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 33 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshNormalMapEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639879"></a>

## UE::Geometry::FMeshNormalMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 35 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshNormalMapEvaluator::Type() const
```

AST · строки 35–35

```
35 Возвращает EMeshMapEvaluatorType::Normal
```

<a id="sym-639880"></a>

## UE::Geometry::FMeshNormalMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 39 · prototype

```
void UE::Geometry::FMeshNormalMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637829)

<a id="sym-639881"></a>

## UE::Geometry::FMeshNormalMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 41 · prototype

```
UE_API void UE::Geometry::FMeshNormalMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637830)

<a id="sym-639882"></a>

## UE::Geometry::FMeshNormalMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 43 · prototype

```
UE_API void UE::Geometry::FMeshNormalMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637831)

<a id="sym-639883"></a>

## UE::Geometry::FMeshNormalMapEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 44 · prototype

```
UE_API void UE::Geometry::FMeshNormalMapEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637832)

<a id="sym-639884"></a>

## UE::Geometry::FMeshNormalMapEvaluator::SampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshNormalMapEvaluator.h, строка 61 · prototype

```
FVector3f UE::Geometry::FMeshNormalMapEvaluator::SampleFunction(const FCorrespondenceSample & SampleData) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637833)

<a id="sym-639885"></a>

## UE::Geometry::ENUM_CLASS_FLAGS

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapBaker.h, строка 23 · prototype

```
UE::Geometry::ENUM_CLASS_FLAGS(EOcclusionMapType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-639886"></a>

## UE::Geometry::FMeshOcclusionMapBaker::~FMeshOcclusionMapBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapBaker.h, строка 28 · prototype

```
UE::Geometry::FMeshOcclusionMapBaker::~FMeshOcclusionMapBaker()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639887"></a>

## UE::Geometry::FMeshOcclusionMapBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapBaker.h, строка 70 · prototype

```
void UE::Geometry::FMeshOcclusionMapBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637834)

<a id="sym-639888"></a>

## UE::Geometry::FMeshOcclusionMapBaker::GetResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapBaker.h, строка 82 · function

```
const TUniquePtr<TImageBuilder<FVector3f>> & UE::Geometry::FMeshOcclusionMapBaker::GetResult(EResult Result) const
```

Границы Ctags · строки 82–94

```
84 Выбор ветви — switch (Result)
86   Ветка EResult::AmbientOcclusion
87     Возвращает OcclusionBuilder
88   Ветка EResult::BentNormal
89     Возвращает NormalBuilder
90   Ветка default
91     Вызывает check(false)
92     Возвращает OcclusionBuilder
```

<a id="sym-639889"></a>

## UE::Geometry::FMeshOcclusionMapBaker::TakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapBaker.h, строка 96 · function

```
TUniquePtr<TImageBuilder<FVector3f>> UE::Geometry::FMeshOcclusionMapBaker::TakeResult(EResult Result)
```

AST · строки 96–108

```
98 Выбор ветви — switch (Result)
100   Ветка EResult::AmbientOcclusion
101     Возвращает MoveTemp(OcclusionBuilder)
102   Ветка EResult::BentNormal
103     Возвращает MoveTemp(NormalBuilder)
104   Ветка default
105     Вызывает check(false)
106     Возвращает MoveTemp(OcclusionBuilder)
```

<a id="sym-639890"></a>

## UE::Geometry::FMeshOcclusionMapBaker::WantAmbientOcclusion

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapBaker.h, строка 114 · function

```
bool UE::Geometry::FMeshOcclusionMapBaker::WantAmbientOcclusion() const
```

AST · строки 114–117

```
116 Возвращает ((OcclusionType & EOcclusionMapType::AmbientOcclusion) == EOcclusionMapType::AmbientOcclusion)
```

<a id="sym-639891"></a>

## UE::Geometry::FMeshOcclusionMapBaker::WantBentNormal

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapBaker.h, строка 119 · function

```
bool UE::Geometry::FMeshOcclusionMapBaker::WantBentNormal() const
```

AST · строки 119–122

```
121 Возвращает ((OcclusionType & EOcclusionMapType::BentNormal) == EOcclusionMapType::BentNormal)
```

<a id="sym-639892"></a>

## UE::Geometry::ENUM_CLASS_FLAGS

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 26 · prototype

```
UE::Geometry::ENUM_CLASS_FLAGS(EMeshOcclusionMapType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-639893"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 62 · prototype

```
UE_API void UE::Geometry::FMeshOcclusionMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0638.md#sym-637843)

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639894"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 64 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshOcclusionMapEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639895"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 66 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshOcclusionMapEvaluator::Type() const
```

AST · строки 66–66

```
66 Возвращает EMeshMapEvaluatorType::Occlusion
```

<a id="sym-639896"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 70 · prototype

```
void UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637845)

<a id="sym-639897"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 73 · prototype

```
void UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637846)

<a id="sym-639898"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 76 · prototype

```
void UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637847)

<a id="sym-639899"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 79 · prototype

```
void UE::Geometry::FMeshOcclusionMapEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637850)

<a id="sym-639900"></a>

## UE::Geometry::FMeshOcclusionMapEvaluator::SampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshOcclusionMapEvaluator.h, строка 93 · prototype

```
FOcclusionTuple UE::Geometry::FMeshOcclusionMapEvaluator::SampleFunction(const FCorrespondenceSample & SampleData,const FVector3d & DefaultNormal)
```

[Разбор связанной реализации](symbols-0638.md#sym-637853)

<a id="sym-639901"></a>

## UE::Geometry::FMeshPropertyMapBaker::~FMeshPropertyMapBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapBaker.h, строка 30 · prototype

```
UE::Geometry::FMeshPropertyMapBaker::~FMeshPropertyMapBaker()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639902"></a>

## UE::Geometry::FMeshPropertyMapBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapBaker.h, строка 42 · prototype

```
UE_API void UE::Geometry::FMeshPropertyMapBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637857)

<a id="sym-639903"></a>

## UE::Geometry::FMeshPropertyMapBaker::GetResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapBaker.h, строка 48 · function

```
const TUniquePtr<TImageBuilder<FVector3f>> & UE::Geometry::FMeshPropertyMapBaker::GetResult() const
```

Границы Ctags · строки 48–48

```
48 Возвращает ResultBuilder
```

<a id="sym-639904"></a>

## UE::Geometry::FMeshPropertyMapBaker::TakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapBaker.h, строка 50 · function

```
TUniquePtr<TImageBuilder<FVector3f>> UE::Geometry::FMeshPropertyMapBaker::TakeResult()
```

Возвращает результат MoveTemp с аргументами ResultBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает MoveTemp(ResultBuilder)
```

<a id="sym-639905"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::FMeshPropertyMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 39 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FMeshPropertyMapEvaluator::FMeshPropertyMapEvaluator()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639906"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::FMeshPropertyMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 40 · prototype

```
UE::Geometry::FMeshPropertyMapEvaluator::FMeshPropertyMapEvaluator(const FMeshPropertyMapEvaluator &)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639907"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::operator =

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 41 · prototype

```
FMeshPropertyMapEvaluator & UE::Geometry::FMeshPropertyMapEvaluator::operator =(const FMeshPropertyMapEvaluator &)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-639908"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 45 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Geometry::FMeshPropertyMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639909"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 47 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshPropertyMapEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639910"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 49 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshPropertyMapEvaluator::Type() const
```

AST · строки 49–49

```
49 Возвращает EMeshMapEvaluatorType::Property
```

<a id="sym-639911"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 53 · prototype

```
void UE::Geometry::FMeshPropertyMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637864)

<a id="sym-639912"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 55 · prototype

```
UE_API void UE::Geometry::FMeshPropertyMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637865)

<a id="sym-639913"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 57 · prototype

```
UE_API void UE::Geometry::FMeshPropertyMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637866)

<a id="sym-639914"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 58 · prototype

```
UE_API void UE::Geometry::FMeshPropertyMapEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637867)

<a id="sym-639915"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::GetDefaultValue

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 61 · prototype

```
UE_API FVector4f UE::Geometry::FMeshPropertyMapEvaluator::GetDefaultValue(EMeshPropertyMapType InProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-639916"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::NormalToColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 77 · function

```
FVector4f UE::Geometry::FMeshPropertyMapEvaluator::NormalToColor(const FVector3f Normal)
```

AST · строки 77–80

```
79 Возвращает FVector4f((Normal + FVector3f::One()) * 0.5f, 1.0f)
```

<a id="sym-639917"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::UVToColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 82 · function

```
FVector4f UE::Geometry::FMeshPropertyMapEvaluator::UVToColor(const FVector2f UV)
```

AST · строки 82–87

```
84 Объявляет — const float X = FMathf::Clamp(UV.X, 0.0, 1.0);
85 Объявляет — const float Y = FMathf::Clamp(UV.Y, 0.0, 1.0);
86 Возвращает FVector4f(X, Y, 0.f, 1.f)
```

<a id="sym-639918"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::PositionToColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 89 · function

```
FVector4f UE::Geometry::FMeshPropertyMapEvaluator::PositionToColor(const FVector3d Position,const FAxisAlignedBox3d SafeBounds)
```

AST · строки 89–95

```
91 Объявляет — const float X = static_cast<float>((Position.X - SafeBounds.Min.X) / SafeBounds.Width());
92 Объявляет — const float Y = static_cast<float>((Position.Y - SafeBounds.Min.Y) / SafeBounds.Height());
93 Объявляет — const float Z = static_cast<float>((Position.Z - SafeBounds.Min.Z) / SafeBounds.Depth());
94 Возвращает FVector4f(X, Y, Z, 1.f)
```

<a id="sym-639919"></a>

## UE::Geometry::FMeshPropertyMapEvaluator::SampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshPropertyMapEvaluator.h, строка 98 · prototype

```
FVector4f UE::Geometry::FMeshPropertyMapEvaluator::SampleFunction(const FCorrespondenceSample & SampleData) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637868)

<a id="sym-639920"></a>

## UE::Geometry::FMeshResampleImageBaker::~FMeshResampleImageBaker

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 20 · prototype

```
UE::Geometry::FMeshResampleImageBaker::~FMeshResampleImageBaker()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639921"></a>

## UE::Geometry::FMeshResampleImageBaker::__anone8ff5c1e0102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 26 · function

```
UE::Geometry::FMeshResampleImageBaker::__anone8ff5c1e0102(FVector2d Position)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает FVector4f::Zero()
```

<a id="sym-639922"></a>

## UE::Geometry::FMeshResampleImageBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 35 · prototype

```
UE_API void UE::Geometry::FMeshResampleImageBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637869)

<a id="sym-639923"></a>

## UE::Geometry::FMeshResampleImageBaker::GetResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 41 · function

```
const TUniquePtr<TImageBuilder<FVector4f>> & UE::Geometry::FMeshResampleImageBaker::GetResult() const
```

Границы Ctags · строки 41–41

```
41 Возвращает ResultBuilder
```

<a id="sym-639924"></a>

## UE::Geometry::FMeshResampleImageBaker::TakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 43 · function

```
TUniquePtr<TImageBuilder<FVector4f>> UE::Geometry::FMeshResampleImageBaker::TakeResult()
```

Возвращает результат MoveTemp с аргументами ResultBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает MoveTemp(ResultBuilder)
```

<a id="sym-639925"></a>

## UE::Geometry::FMeshMultiResampleImageBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 57 · prototype

```
UE_API void UE::Geometry::FMeshMultiResampleImageBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637875)

<a id="sym-639926"></a>

## UE::Geometry::FMeshMultiResampleImageBaker::InitResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 61 · prototype

```
UE_API void UE::Geometry::FMeshMultiResampleImageBaker::InitResult()
```

[Разбор связанной реализации](symbols-0638.md#sym-637872)

<a id="sym-639927"></a>

## UE::Geometry::FMeshMultiResampleImageBaker::BakeMaterial

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageBaker.h, строка 62 · prototype

```
UE_API void UE::Geometry::FMeshMultiResampleImageBaker::BakeMaterial(int32 MaterialID)
```

[Разбор связанной реализации](symbols-0638.md#sym-637873)

<a id="sym-639928"></a>

## UE::Geometry::FMeshResampleImageEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 28 · prototype

```
UE_API void UE::Geometry::FMeshResampleImageEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0638.md#sym-637877)

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639929"></a>

## UE::Geometry::FMeshResampleImageEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 30 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshResampleImageEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639930"></a>

## UE::Geometry::FMeshResampleImageEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 32 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshResampleImageEvaluator::Type() const
```

AST · строки 32–32

```
32 Возвращает EMeshMapEvaluatorType::ResampleImage
```

<a id="sym-639931"></a>

## UE::Geometry::FMeshResampleImageEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 35 · prototype

```
UE_API void UE::Geometry::FMeshResampleImageEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637879)

<a id="sym-639932"></a>

## UE::Geometry::FMeshResampleImageEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 37 · prototype

```
UE_API void UE::Geometry::FMeshResampleImageEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637880)

<a id="sym-639933"></a>

## UE::Geometry::FMeshResampleImageEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 39 · prototype

```
UE_API void UE::Geometry::FMeshResampleImageEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637881)

<a id="sym-639934"></a>

## UE::Geometry::FMeshResampleImageEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 40 · prototype

```
UE_API void UE::Geometry::FMeshResampleImageEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637882)

<a id="sym-639935"></a>

## UE::Geometry::FMeshResampleImageEvaluator::ImageSampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 47 · prototype

```
UE_API FVector4f UE::Geometry::FMeshResampleImageEvaluator::ImageSampleFunction(const FCorrespondenceSample & Sample) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637883)

<a id="sym-639936"></a>

## UE::Geometry::FMeshMultiResampleImageEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 66 · prototype

```
UE_API void UE::Geometry::FMeshMultiResampleImageEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0638.md#sym-637884)

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639937"></a>

## UE::Geometry::FMeshMultiResampleImageEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 68 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshMultiResampleImageEvaluator::Type() const
```

AST · строки 68–68

```
68 Возвращает EMeshMapEvaluatorType::MultiResampleImage
```

<a id="sym-639938"></a>

## UE::Geometry::FMeshMultiResampleImageEvaluator::EvaluateSampleMulti

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 71 · prototype

```
UE_API void UE::Geometry::FMeshMultiResampleImageEvaluator::EvaluateSampleMulti(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637885)

<a id="sym-639939"></a>

## UE::Geometry::FMeshMultiResampleImageEvaluator::ImageSampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshResampleImageEvaluator.h, строка 74 · prototype

```
UE_API FVector4f UE::Geometry::FMeshMultiResampleImageEvaluator::ImageSampleFunction(const FCorrespondenceSample & Sample) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637886)

<a id="sym-639940"></a>

## UE::Geometry::FDynamicMeshUVMesh::IsTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 25 · function

```
bool UE::Geometry::FDynamicMeshUVMesh::IsTriangle(int32 TriangleIndex) const
```

Возвращает результат UV->IsSetTriangle с аргументами TriangleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UV->IsSetTriangle(TriangleIndex)
```

<a id="sym-639941"></a>

## UE::Geometry::FDynamicMeshUVMesh::IsVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 30 · function

```
bool UE::Geometry::FDynamicMeshUVMesh::IsVertex(int32 VertexIndex) const
```

Возвращает результат UV->IsElement с аргументами VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UV->IsElement(VertexIndex)
```

<a id="sym-639942"></a>

## UE::Geometry::FDynamicMeshUVMesh::MaxTriangleID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 35 · function

```
int32 UE::Geometry::FDynamicMeshUVMesh::MaxTriangleID() const
```

Возвращает результат Mesh->MaxTriangleID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Mesh->MaxTriangleID()
```

<a id="sym-639943"></a>

## UE::Geometry::FDynamicMeshUVMesh::TriangleCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 40 · function

```
int32 UE::Geometry::FDynamicMeshUVMesh::TriangleCount() const
```

Возвращает результат Mesh->TriangleCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Mesh->TriangleCount()
```

<a id="sym-639944"></a>

## UE::Geometry::FDynamicMeshUVMesh::MaxVertexID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 45 · function

```
int32 UE::Geometry::FDynamicMeshUVMesh::MaxVertexID() const
```

Возвращает результат UV->MaxElementID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UV->MaxElementID()
```

<a id="sym-639945"></a>

## UE::Geometry::FDynamicMeshUVMesh::VertexCount

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 50 · function

```
int32 UE::Geometry::FDynamicMeshUVMesh::VertexCount() const
```

Возвращает результат UV->ElementCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает UV->ElementCount()
```

<a id="sym-639946"></a>

## UE::Geometry::FDynamicMeshUVMesh::GetChangeStamp

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 55 · function

```
uint64 UE::Geometry::FDynamicMeshUVMesh::GetChangeStamp() const
```

Возвращает результат Mesh->GetChangeStamp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Mesh->GetChangeStamp()
```

<a id="sym-639947"></a>

## UE::Geometry::FDynamicMeshUVMesh::GetTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 60 · function

```
FIndex3i UE::Geometry::FDynamicMeshUVMesh::GetTriangle(int32 TriangleIndex) const
```

Возвращает результат UV->GetTriangle с аргументами TriangleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает UV->GetTriangle(TriangleIndex)
```

<a id="sym-639948"></a>

## UE::Geometry::FDynamicMeshUVMesh::GetVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 65 · function

```
FVector3d UE::Geometry::FDynamicMeshUVMesh::GetVertex(int32 ElementIndex) const
```

AST · строки 65–69

```
67 Объявляет — FVector2f Elem = UV->GetElement(ElementIndex);
68 Возвращает FVector3d(Elem.X, Elem.Y, 0)
```

<a id="sym-639949"></a>

## UE::Geometry::FDynamicMeshUVMesh::GetTriVertices

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 72 · function

```
void UE::Geometry::FDynamicMeshUVMesh::GetTriVertices(int32 TriangleIndex,VecType & V0,VecType & V1,VecType & V2) const
```

AST · строки 72–78

```
74 Объявляет — FIndex3i TriIndices = UV->GetTriangle(TriangleIndex);
75 Записывает в V0 значение GetVertex(TriIndices.A)
76 Записывает в V1 значение GetVertex(TriIndices.B)
77 Записывает в V2 значение GetVertex(TriIndices.C)
```

<a id="sym-639950"></a>

## UE::Geometry::FMeshSurfaceUVSamplerFixLayout::~FMeshSurfaceUVSamplerFixLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 120 · prototype

```
UE::Geometry::FMeshSurfaceUVSamplerFixLayout::~FMeshSurfaceUVSamplerFixLayout()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639951"></a>

## UE::Geometry::FMeshSurfaceUVSampler::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 143 · prototype

```
UE_API void UE::Geometry::FMeshSurfaceUVSampler::Initialize(const FDynamicMesh3 * Mesh,const FDynamicMeshUVOverlay * UVOverlay,EMeshSurfaceSamplerQueryType QueryType)
```

[Разбор связанной реализации](symbols-0638.md#sym-637887)

Комментарий исходника

```
Initialize the sampler.
@param Mesh      Mesh to sample
@param UVOverlay UV overlay of Mesh
@param QueryType Type of query functions we will call. Some queries are simpler and do not require spatial data structures
```

<a id="sym-639952"></a>

## UE::Geometry::FMeshSurfaceUVSampler::QuerySampleInfo

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 150 · prototype

```
UE_API bool UE::Geometry::FMeshSurfaceUVSampler::QuerySampleInfo(const FVector2d & UV,FMeshUVSampleInfo & SampleInfo)
```

[Разбор связанной реализации](symbols-0638.md#sym-637888)

Комментарий исходника

```
Fill in the given SampleInfo for the given UV location.
@pre The Initialize function must have been called with EMeshSurfaceSamplerQueryType::UVOnly
@return If the query location is not on a triangle in the Mesh then return false (SampleInfo will be invalid)
```

<a id="sym-639953"></a>

## UE::Geometry::FMeshSurfaceUVSampler::QuerySampleInfo

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 156 · prototype

```
UE_API bool UE::Geometry::FMeshSurfaceUVSampler::QuerySampleInfo(int32 UVTriangleID,const FVector2d & UV,FMeshUVSampleInfo & SampleInfo)
```

[Разбор связанной реализации](symbols-0638.md#sym-637889)

Комментарий исходника

```
Fill in the given SampleInfo for the given UV location in the given UVTriangleID.
@return If the query location is not on a triangle in the Mesh then return false (SampleInfo will be invalid)
```

<a id="sym-639954"></a>

## UE::Geometry::FMeshSurfaceUVSampler::InitializeUVMeshSpatial

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 169 · prototype

```
void UE::Geometry::FMeshSurfaceUVSampler::InitializeUVMeshSpatial()
```

[Разбор связанной реализации](symbols-0638.md#sym-637890)

<a id="sym-639955"></a>

## UE::Geometry::TMeshSurfaceUVSampler::Initialize

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 201 · function

```
void UE::Geometry::TMeshSurfaceUVSampler::Initialize(const FDynamicMesh3 * MeshIn,const FDynamicMeshUVOverlay * UVOverlayIn,EMeshSurfaceSamplerQueryType QueryTypeIn,SampleType ZeroValueIn,TUniqueFunction<void (const FMeshUVSampleInfo & SampleInfo,SampleType & SampleValueOut)> SampleValueFunctionIn)
```

AST · строки 201–219

```
208 Записывает в this->Mesh значение MeshIn
209 Записывает в this->UVOverlay значение UVOverlayIn
210 Записывает в this->ZeroValue значение ZeroValueIn
211 Записывает в this->ValueFunction значение MoveTemp(SampleValueFunctionIn)
214 Записывает в QueryType значение QueryTypeIn
215 Если (QueryType == EMeshSurfaceSamplerQueryType::UVOnly)
217   Вызывает InitializeBVTree()
```

<a id="sym-639956"></a>

## UE::Geometry::TMeshSurfaceUVSampler::SampleUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 225 · prototype

```
bool UE::Geometry::TMeshSurfaceUVSampler::SampleUV(const FVector2d & UV,SampleType & ResultOut)
```

[Разбор связанной реализации](symbols-0640.md#sym-639961)

Комментарий исходника

```
Compute a sample at the given UV location
@return true if valid sample was computed
```

<a id="sym-639957"></a>

## UE::Geometry::TMeshSurfaceUVSampler::SampleUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 231 · prototype

```
bool UE::Geometry::TMeshSurfaceUVSampler::SampleUV(int32 UVTriangleID,const FVector2d & UV,SampleType & ResultOut)
```

[Разбор связанной реализации](symbols-0640.md#sym-639962)

Комментарий исходника

```
Compute a sample at the given UV location in the given Triangle
@return true if valid sample was computed
```

<a id="sym-639958"></a>

## UE::Geometry::TMeshSurfaceUVSampler::CachedSampleUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 237 · prototype

```
bool UE::Geometry::TMeshSurfaceUVSampler::CachedSampleUV(const FMeshUVSampleInfo & CachedSampleInfo,SampleType & ResultOut)
```

[Разбор связанной реализации](symbols-0640.md#sym-639963)

Комментарий исходника

```
Compute a sample at the given UV/3D location specified by CachedSampleInfo, which presumably was produced by previous calls to SampleUV()
@return true if valid sample was computed
```

<a id="sym-639959"></a>

## UE::Geometry::TMeshSurfaceUVSampler::InitializeBVTree

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 252 · prototype

```
void UE::Geometry::TMeshSurfaceUVSampler::InitializeBVTree()
```

[Разбор связанной реализации](symbols-0640.md#sym-639960)

<a id="sym-639960"></a>

## UE::Geometry::TMeshSurfaceUVSampler::InitializeBVTree

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 258 · function

```
void UE::Geometry::TMeshSurfaceUVSampler::InitializeBVTree()
```

AST · строки 258–272

```
260 Если (bUVSpatialValid)
262   Завершает вызов без значения
265 Вызывает check(UVOverlay)
267 Записывает в UVMeshAdapter.Mesh значение Mesh
268 Записывает в UVMeshAdapter.UV значение UVOverlay
269 Вызывает UVBVTree.SetMesh(&UVMeshAdapter, true)
271 Записывает в bUVSpatialValid значение true
```

<a id="sym-639961"></a>

## UE::Geometry::TMeshSurfaceUVSampler::SampleUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 277 · function

```
bool UE::Geometry::TMeshSurfaceUVSampler::SampleUV(const FVector2d & UV,SampleType & ResultOut)
```

AST · строки 277–286

```
279 Вызывает check(QueryType == EMeshSurfaceSamplerQueryType::UVOnly)
280 Вызывает check(bUVSpatialValid)
282 Объявляет — FRay3d HitRay(FVector3d(UV.X, UV.Y, 100.0), -FVector3d::UnitZ());
283 Объявляет — const int32 UVTriangleID = UVBVTree.FindNearestHitTriangle(HitRay);
285 Возвращает SampleUV(UVTriangleID, UV, ResultOut)
```

<a id="sym-639962"></a>

## UE::Geometry::TMeshSurfaceUVSampler::SampleUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 292 · function

```
bool UE::Geometry::TMeshSurfaceUVSampler::SampleUV(int32 UVTriangleID,const FVector2d & UV,SampleType & ResultOut)
```

AST · строки 292–324

```
294 Вызывает check(QueryType == EMeshSurfaceSamplerQueryType::TriangleAndUV)
296 Объявляет — FMeshUVSampleInfo Sample;
298 Записывает в Sample.TriangleIndex значение UVTriangleID
299 Если (Mesh->IsTriangle(Sample.TriangleIndex) == false)
301   Записывает в ResultOut значение ZeroValue
302   Возвращает false
304 Вызывает check(UVOverlay->IsSetTriangle(Sample.TriangleIndex))
306 Записывает в Sample.MeshVertices значение Mesh->GetTriangle(Sample.TriangleIndex)
307 Записывает в Sample.Triangle3D значение FTriangle3d( Mesh->GetVertex(Sample.MeshVertices.A), Mesh->GetVertex(Sample.MeshVertices.B), Mesh->GetVertex(Sample.MeshVertices.C))
312 Записывает в Sample.UVVertices значение UVOverlay->GetTriangle(Sample.TriangleIndex)
313 Записывает в Sample.TriangleUV значение FTriangle2d( (FVector2d)UVOverlay->GetElement(Sample.UVVertices.A), (FVector2d)UVOverlay->GetElement(Sample.UVVertices.B), (FVector2d)UVOverlay->GetElement(Sample.UVVertices.C))
318 Записывает в Sample.BaryCoords значение Sample.TriangleUV.GetBarycentricCoords(UV)
319 Записывает в Sample.SurfacePoint значение Mesh->GetTriBaryPoint(Sample.TriangleIndex, Sample.BaryCoords.X, Sample.BaryCoords.Y, Sample.BaryCoords.Z)
321 Вызывает ValueFunction(Sample, ResultOut)
323 Возвращает true
```

<a id="sym-639963"></a>

## UE::Geometry::TMeshSurfaceUVSampler::CachedSampleUV

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshSurfaceSampler.h, строка 328 · function

```
bool UE::Geometry::TMeshSurfaceUVSampler::CachedSampleUV(const FMeshUVSampleInfo & CachedSampleInfo,SampleType & ResultOut)
```

AST · строки 328–332

```
330 Вызывает ValueFunction(CachedSampleInfo, ResultOut)
331 Возвращает true
```

<a id="sym-639964"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::FMeshUVShellMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 31 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FMeshUVShellMapEvaluator::FMeshUVShellMapEvaluator()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639965"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::FMeshUVShellMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 32 · prototype

```
UE::Geometry::FMeshUVShellMapEvaluator::FMeshUVShellMapEvaluator(const FMeshUVShellMapEvaluator &)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639966"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::operator =

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 33 · prototype

```
FMeshUVShellMapEvaluator & UE::Geometry::FMeshUVShellMapEvaluator::operator =(const FMeshUVShellMapEvaluator &)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-639967"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 37 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Geometry::FMeshUVShellMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

Комментарий исходника

```
Begin FMeshMapEvaluator interface
```

<a id="sym-639968"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 39 · prototype

```
UE_API const TArray<EComponents> & UE::Geometry::FMeshUVShellMapEvaluator::DataLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-639969"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 41 · function

```
EMeshMapEvaluatorType UE::Geometry::FMeshUVShellMapEvaluator::Type() const
```

AST · строки 41–41

```
41 Возвращает EMeshMapEvaluatorType::UVShell
```

<a id="sym-639970"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 44 · prototype

```
UE_API void UE::Geometry::FMeshUVShellMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637893)

<a id="sym-639971"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 46 · prototype

```
UE_API void UE::Geometry::FMeshUVShellMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637894)

<a id="sym-639972"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 48 · prototype

```
UE_API void UE::Geometry::FMeshUVShellMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637895)

<a id="sym-639973"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::EvaluateChannel

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 49 · prototype

```
UE_API void UE::Geometry::FMeshUVShellMapEvaluator::EvaluateChannel(const int DataIdx,float * & In,float & Out,void * EvalData)
```

[Разбор связанной реализации](symbols-0638.md#sym-637896)

<a id="sym-639974"></a>

## UE::Geometry::FMeshUVShellMapEvaluator::SampleFunction

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshUVShellMapEvaluator.h, строка 56 · prototype

```
UE_API FVector4f UE::Geometry::FMeshUVShellMapEvaluator::SampleFunction(const FCorrespondenceSample & SampleData) const
```

[Разбор связанной реализации](symbols-0638.md#sym-637897)

<a id="sym-639975"></a>

## UE::Geometry::FMeshVertexBaker::Bake

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshVertexBaker.h, строка 46 · prototype

```
UE_API void UE::Geometry::FMeshVertexBaker::Bake()
```

[Разбор связанной реализации](symbols-0638.md#sym-637898)

Комментарий исходника

```
Process all bakers to generate the image result.
```

<a id="sym-639976"></a>

## UE::Geometry::FMeshVertexBaker::GetBakeResult

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshVertexBaker.h, строка 49 · prototype

```
UE_API const TImageBuilder<FVector4f> * UE::Geometry::FMeshVertexBaker::GetBakeResult() const
```

[Разбор связанной реализации](symbols-0638.md#sym-637899)

Комментарий исходника

```
@return the bake result image.
```

<a id="sym-639977"></a>

## UE::Geometry::FMeshVertexBaker::__anon466d45600102

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshVertexBaker.h, строка 52 · function

```
UE::Geometry::FMeshVertexBaker::__anon466d45600102()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает false
```

<a id="sym-639978"></a>

## UE::Geometry::FMeshVertexBaker::BakeImpl

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/MeshVertexBaker.h, строка 61 · prototype

```
void UE::Geometry::FMeshVertexBaker::BakeImpl(void * Data)
```

[Разбор связанной реализации](symbols-0638.md#sym-637900)

Комментарий исходника

```
Template bake implementation.
```

<a id="sym-639979"></a>

## UE::Geometry::FRenderCaptureMapEvaluator::~FRenderCaptureMapEvaluator

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/RenderCaptureMapEvaluator.h, строка 42 · prototype

```
UE::Geometry::FRenderCaptureMapEvaluator::~FRenderCaptureMapEvaluator()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-639980"></a>

## UE::Geometry::FRenderCaptureMapEvaluator::Setup

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/RenderCaptureMapEvaluator.h, строка 45 · function

```
void UE::Geometry::FRenderCaptureMapEvaluator::Setup(const FMeshBaseBaker & Baker,FEvaluationContext & Context)
```

AST · строки 45–53

```
47 Записывает в Context.Evaluate значение &EvaluateSample
48 Записывает в Context.EvaluateDefault значение &EvaluateDefault
49 Записывает в Context.EvaluateColor значение &EvaluateColor
50 Записывает в Context.EvalData значение this
51 Записывает в Context.AccumulateMode значение EAccumulateMode::Add
52 Записывает в Context.DataLayout значение DataLayout()
```

<a id="sym-639981"></a>

## UE::Geometry::FRenderCaptureMapEvaluator::DataLayout

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/RenderCaptureMapEvaluator.h, строка 55 · function

```
const TArray<EComponents> & UE::Geometry::FRenderCaptureMapEvaluator::DataLayout() const
```

Границы Ctags · строки 55–60

```
56 Объявляет — static const TArray<EComponents> Layout{(Channel == ERenderCaptureChannel::WorldNormal ? EComponents::Float3 : EComponents::Float4) };
59 Возвращает Layout
```

<a id="sym-639982"></a>

## UE::Geometry::FRenderCaptureMapEvaluator::Type

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/RenderCaptureMapEvaluator.h, строка 62 · function

```
EMeshMapEvaluatorType UE::Geometry::FRenderCaptureMapEvaluator::Type() const
```

AST · строки 62–62

```
62 Возвращает EMeshMapEvaluatorType::RenderCapture
```

<a id="sym-639983"></a>

## UE::Geometry::FRenderCaptureMapEvaluator::EvaluateSample

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/RenderCaptureMapEvaluator.h, строка 65 · function

```
void UE::Geometry::FRenderCaptureMapEvaluator::EvaluateSample(float * & Out,const FCorrespondenceSample & Sample,void * EvalData)
```

AST · строки 65–70

```
67 Объявляет — const FRenderCaptureMapEvaluator* Eval = static_cast<FRenderCaptureMapEvaluator*>(EvalData);
68 Объявляет — const DataType SampleResult = Eval->EvaluateSampleCallback(Sample);
69 Вызывает WriteToBuffer(Out, SampleResult)
```

<a id="sym-639984"></a>

## UE::Geometry::FRenderCaptureMapEvaluator::EvaluateDefault

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/RenderCaptureMapEvaluator.h, строка 72 · function

```
void UE::Geometry::FRenderCaptureMapEvaluator::EvaluateDefault(float * & Out,void * EvalData)
```

AST · строки 72–76

```
74 Объявляет — const FRenderCaptureMapEvaluator* Eval = static_cast<FRenderCaptureMapEvaluator*>(EvalData);
75 Вызывает WriteToBuffer(Out, Eval->DefaultResult)
```

<a id="sym-639985"></a>

## UE::Geometry::FRenderCaptureMapEvaluator::EvaluateColor

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Sampling/RenderCaptureMapEvaluator.h, строка 78 · function

```
void UE::Geometry::FRenderCaptureMapEvaluator::EvaluateColor(const int DataIdx,float * & In,FVector4f & Out,void * EvalData)
```

AST · строки 78–82

```
80 Объявляет — const FRenderCaptureMapEvaluator* Eval = static_cast<FRenderCaptureMapEvaluator*>(EvalData);
81 Записывает в Out значение Eval->EvaluateColorCallback(DataIdx, In)
```

<a id="sym-639986"></a>

## UE::Geometry::FGeoSelectionID::FGeoSelectionID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 38 · function

```
UE::Geometry::FGeoSelectionID::FGeoSelectionID()
```

AST · строки 38–42

```
40 Записывает в GeometryID значение 0
41 Записывает в TopologyID значение 0
```

<a id="sym-639987"></a>

## UE::Geometry::FGeoSelectionID::FGeoSelectionID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 47 · function

```
UE::Geometry::FGeoSelectionID::FGeoSelectionID(uint32 GeometryIDIn,uint32 TopologyIDIn=0)
```

AST · строки 47–51

```
49 Записывает в GeometryID значение GeometryIDIn
50 Записывает в TopologyID значение TopologyIDIn
```

<a id="sym-639988"></a>

## UE::Geometry::FGeoSelectionID::FGeoSelectionID

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 56 · function

```
UE::Geometry::FGeoSelectionID::FGeoSelectionID(uint64 EncodedID)
```

AST · строки 56–60

```
58 Записывает в GeometryID значение EncodedID & 0x00000000FFFFFFFF
59 Записывает в TopologyID значение (EncodedID & 0xFFFFFFFF00000000) >> 32
```

<a id="sym-639989"></a>

## UE::Geometry::FGeoSelectionID::Encoded

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 65 · function

```
uint64 UE::Geometry::FGeoSelectionID::Encoded() const
```

AST · строки 65–68

```
67 Возвращает ((uint64)TopologyID << 32) | (uint64)GeometryID
```

<a id="sym-639990"></a>

## UE::Geometry::FGeoSelectionID::MeshTriangle

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 73 · function

```
FGeoSelectionID UE::Geometry::FGeoSelectionID::MeshTriangle(int32 TriangleID)
```

AST · строки 73–76

```
75 Возвращает FGeoSelectionID((uint32)TriangleID, 0)
```

<a id="sym-639991"></a>

## UE::Geometry::FGeoSelectionID::MeshVertex

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 81 · function

```
FGeoSelectionID UE::Geometry::FGeoSelectionID::MeshVertex(int32 VertexID)
```

AST · строки 81–84

```
83 Возвращает FGeoSelectionID((uint32)VertexID, 0)
```

<a id="sym-639992"></a>

## UE::Geometry::FGeoSelectionID::MeshEdge

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 89 · function

```
FGeoSelectionID UE::Geometry::FGeoSelectionID::MeshEdge(UE::Geometry::FMeshTriEdgeID EdgeKey)
```

AST · строки 89–92

```
91 Возвращает FGeoSelectionID(EdgeKey.Encoded())
```

<a id="sym-639993"></a>

## UE::Geometry::FGeoSelectionID::GroupFace

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 97 · function

```
FGeoSelectionID UE::Geometry::FGeoSelectionID::GroupFace(int32 TriangleID,int32 GroupID)
```

AST · строки 97–100

```
99 Возвращает FGeoSelectionID((uint32)TriangleID, (uint32)GroupID)
```

<a id="sym-639994"></a>

## UE::Geometry::GetTypeHash

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 102 · function

```
uint32 UE::Geometry::GetTypeHash(const FGeoSelectionID & TopoKey)
```

AST · строки 102–105

```
104 Возвращает ::GetTypeHash(TopoKey.Encoded())
```

<a id="sym-639995"></a>

## UE::Geometry::FGeometrySelection::IsEmpty

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 158 · function

```
bool UE::Geometry::FGeometrySelection::IsEmpty() const
```

AST · строки 158–161

```
160 Возвращает Selection.Num() == 0
```

<a id="sym-639996"></a>

## UE::Geometry::FGeometrySelection::Num

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 166 · function

```
int32 UE::Geometry::FGeometrySelection::Num() const
```

Возвращает результат Selection.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает Selection.Num()
```

<a id="sym-639997"></a>

## UE::Geometry::FGeometrySelection::Reset

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 174 · function

```
void UE::Geometry::FGeometrySelection::Reset()
```

Передаёт управление Selection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Selection.Reset()
```

<a id="sym-639998"></a>

## UE::Geometry::FGeometrySelection::InitializeTypes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 182 · function

```
void UE::Geometry::FGeometrySelection::InitializeTypes(EGeometryElementType ElementTypeIn,EGeometryTopologyType TopologyTypeIn)
```

AST · строки 182–186

```
184 Записывает в ElementType значение ElementTypeIn
185 Записывает в TopologyType значение TopologyTypeIn
```

<a id="sym-639999"></a>

## UE::Geometry::FGeometrySelection::InitializeTypes

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 191 · function

```
void UE::Geometry::FGeometrySelection::InitializeTypes(const FGeometrySelection & FromSelection)
```

AST · строки 191–195

```
193 Записывает в ElementType значение FromSelection.ElementType
194 Записывает в TopologyType значение FromSelection.TopologyType
```

<a id="sym-640000"></a>

## UE::Geometry::FGeometrySelection::IsSameType

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/Public/Selections/GeometrySelection.h, строка 200 · function

```
bool UE::Geometry::FGeometrySelection::IsSameType(const FGeometrySelection & OtherSelection) const
```

AST · строки 200–203

```
202 Возвращает ElementType == OtherSelection.ElementType && TopologyType == OtherSelection.TopologyType
```

