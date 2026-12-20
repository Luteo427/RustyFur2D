# Записи 1275001–1276000

[По модулям](README.md) · [Предыдущий том](symbols-1275.md) · [Следующий том](symbols-1277.md)

<a id="sym-1275001"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 155 · prototype

```
void UE::CADKernel::FGrid::FindPointsCloseToLoop()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274954)

Комментарий исходника

```
Define if an inner node is close to a loop i.e. if the loop cross the cell [[IndexU - 1, IndexU], [IndexV - 1, IndexV]], each corner node of the cell is close to the loop

This algorithm is inspired of Bresenham's line algorithm
The loop is traversed segment by segment
For each segment, according to the slop of the segment, each cell intersecting the segment is selected (FindIntersectionsCaseSlope_) i.e. each corner node of the cell is flagged IsCloseToLoop (SetCellCloseToLoop)
@see SlopeUtils
@see IsNodeCloseToLoop
@see ProcessPointCloud (called in ProcessPointClound)
```

<a id="sym-1275002"></a>

## UE::CADKernel::FGrid::RemovePointsCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 166 · prototype

```
void UE::CADKernel::FGrid::RemovePointsCloseToLoop()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274967)

Комментарий исходника

```
Find all node close to the boundary.
For each node, the 3d distance to the boundary is estimated
If this distance is bigger than the Tolerance, the node is remove
Removing a node can make its neighbor removable,
Each removed node make its direct neighbor removable, the process is recursive as long as it is possible to remove a node

@see ProcessPointClound (called in ProcessPointClound)
```

<a id="sym-1275003"></a>

## UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 172 · prototype

```
void UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops(FCuttingGrid & CuttingFromLoops)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274950)

Комментарий исходника

```
Gets the cutting coordinates of the existing mesh of bordering edges (loop's edges)
@see DefineCuttingParameters (called in DefineCuttingParameters)
```

<a id="sym-1275004"></a>

## UE::CADKernel::FGrid::GetMeshOfLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 177 · prototype

```
bool UE::CADKernel::FGrid::GetMeshOfLoops()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274983)

Комментарий исходника

```
@ return false if the mesh of the loop is degenerated
```

<a id="sym-1275005"></a>

## UE::CADKernel::FGrid::GetMeshOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 178 · prototype

```
void UE::CADKernel::FGrid::GetMeshOfLoop(const FTopologicalLoop & Loop)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274975)

<a id="sym-1275006"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 179 · prototype

```
void UE::CADKernel::FGrid::GetMeshOfThinZone(const FThinZone2D & ThinZone)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274976)

<a id="sym-1275007"></a>

## UE::CADKernel::FGrid::CheckIfExternalLoopIsDegenerate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 187 · prototype

```
bool UE::CADKernel::FGrid::CheckIfExternalLoopIsDegenerate() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274989)

Комментарий исходника

```
@return true if the grid is not consistent to build a mesh as composed of only two border nodes.
```

<a id="sym-1275008"></a>

## UE::CADKernel::FGrid::CheckIf2DGridIsDegenerate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 192 · prototype

```
bool UE::CADKernel::FGrid::CheckIf2DGridIsDegenerate() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274985)

Комментарий исходника

```
@return true if along an Iso, all (U(i+1) - U(i)) < FaceTolerance
```

<a id="sym-1275009"></a>

## UE::CADKernel::FGrid::GetCuttingCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 200 · function

```
const int32 UE::CADKernel::FGrid::GetCuttingCount(EIso Iso) const
```

Возвращает результат индексирования CuttingCount значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа CuttingCount.

AST · строки 200–203

```
202 Возвращает CuttingCount[Iso]
```

<a id="sym-1275010"></a>

## UE::CADKernel::FGrid::GetTotalCuttingCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 208 · function

```
const int32 UE::CADKernel::FGrid::GetTotalCuttingCount() const
```

AST · строки 208–211

```
210 Возвращает CuttingSize
```

<a id="sym-1275011"></a>

## UE::CADKernel::FGrid::GetTolerance

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 213 · function

```
const double UE::CADKernel::FGrid::GetTolerance(EIso Iso) const
```

Возвращает результат индексирования FaceTolerance значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа FaceTolerance.

AST · строки 213–216

```
215 Возвращает FaceTolerance[Iso]
```

<a id="sym-1275012"></a>

## UE::CADKernel::FGrid::IsNodeInsideAndMeshable

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 221 · function

```
const bool UE::CADKernel::FGrid::IsNodeInsideAndMeshable(int32 Index) const
```

AST · строки 221–224

```
223 Возвращает (NodeMarkers[Index] & ENodeMarker::IsInside) == ENodeMarker::IsInside
```

<a id="sym-1275013"></a>

## UE::CADKernel::FGrid::IsNodeInsideButTooCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 226 · function

```
const bool UE::CADKernel::FGrid::IsNodeInsideButTooCloseToLoop(int32 Index) const
```

AST · строки 226–229

```
228 Возвращает (NodeMarkers[Index] & ENodeMarker::IsInsideButTooCloseToLoop) == ENodeMarker::IsInsideButTooCloseToLoop
```

<a id="sym-1275014"></a>

## UE::CADKernel::FGrid::IsNodeFarFromFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 234 · function

```
const bool UE::CADKernel::FGrid::IsNodeFarFromFace(int32 Index) const
```

AST · строки 234–238

```
236 Объявляет — constexpr ENodeMarker IsInsideAndClose = ENodeMarker::IsInside | ENodeMarker::IsInsideButTooCloseToLoop | ENodeMarker::IsCloseToLoop;
237 Возвращает (NodeMarkers[Index] & IsInsideAndClose) == ENodeMarker::None
```

<a id="sym-1275015"></a>

## UE::CADKernel::FGrid::IsNodeOutsideFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 243 · function

```
const bool UE::CADKernel::FGrid::IsNodeOutsideFace(int32 Index) const
```

AST · строки 243–247

```
245 Объявляет — constexpr ENodeMarker IsInsideAndClose = ENodeMarker::IsInside | ENodeMarker::IsInsideButTooCloseToLoop;
246 Возвращает (NodeMarkers[Index] & IsInsideAndClose) == ENodeMarker::None
```

<a id="sym-1275016"></a>

## UE::CADKernel::FGrid::IsNodeInsideAndCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 249 · function

```
const bool UE::CADKernel::FGrid::IsNodeInsideAndCloseToLoop(int32 Index) const
```

AST · строки 249–253

```
251 Объявляет — constexpr ENodeMarker IsInsideAndClose = ENodeMarker::IsInside | ENodeMarker::IsCloseToLoop;
252 Возвращает (NodeMarkers[Index] & IsInsideAndClose) == IsInsideAndClose
```

<a id="sym-1275017"></a>

## UE::CADKernel::FGrid::IsNodeOusideFaceButClose

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 258 · function

```
const bool UE::CADKernel::FGrid::IsNodeOusideFaceButClose(int32 Index) const
```

AST · строки 258–262

```
260 Объявляет — constexpr ENodeMarker IsInsideAndClose = ENodeMarker::IsInside | ENodeMarker::IsInsideButTooCloseToLoop | ENodeMarker::IsCloseToLoop;
261 Возвращает (NodeMarkers[Index] & IsInsideAndClose) == ENodeMarker::IsCloseToLoop
```

<a id="sym-1275018"></a>

## UE::CADKernel::FGrid::SetNodeInside

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 264 · function

```
void UE::CADKernel::FGrid::SetNodeInside(int32 Index)
```

AST · строки 264–267

```
266 Обновляет NodeMarkers[Index] операцией |= с ENodeMarker::IsInside
```

<a id="sym-1275019"></a>

## UE::CADKernel::FGrid::InnerNodesCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 272 · function

```
const int32 UE::CADKernel::FGrid::InnerNodesCount() const
```

AST · строки 272–275

```
274 Возвращает CountOfInnerNodes
```

<a id="sym-1275020"></a>

## UE::CADKernel::FGrid::IsNodeCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 280 · function

```
const bool UE::CADKernel::FGrid::IsNodeCloseToLoop(int32 Index) const
```

AST · строки 280–283

```
282 Возвращает (NodeMarkers[Index] & ENodeMarker::IsCloseToLoop) == ENodeMarker::IsCloseToLoop
```

<a id="sym-1275021"></a>

## UE::CADKernel::FGrid::IsNodeTooCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 285 · function

```
const bool UE::CADKernel::FGrid::IsNodeTooCloseToLoop(int32 Index) const
```

AST · строки 285–288

```
287 Возвращает (NodeMarkers[Index] & ENodeMarker::IsInsideButTooCloseToLoop) == ENodeMarker::IsInsideButTooCloseToLoop
```

<a id="sym-1275022"></a>

## UE::CADKernel::FGrid::SetCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 290 · function

```
void UE::CADKernel::FGrid::SetCloseToLoop(int32 Index)
```

AST · строки 290–293

```
292 Обновляет NodeMarkers[Index] операцией |= с ENodeMarker::IsCloseToLoop
```

<a id="sym-1275023"></a>

## UE::CADKernel::FGrid::SetTooCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 295 · function

```
void UE::CADKernel::FGrid::SetTooCloseToLoop(int32 Index)
```

AST · строки 295–299

```
297 Обновляет NodeMarkers[Index] операцией |= с ENodeMarker::IsInsideButTooCloseToLoop
298 Обновляет NodeMarkers[Index] операцией &= с ~ENodeMarker::IsInside
```

<a id="sym-1275024"></a>

## UE::CADKernel::FGrid::ResetInsideLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 301 · function

```
void UE::CADKernel::FGrid::ResetInsideLoop(int32 Index)
```

AST · строки 301–304

```
303 Обновляет NodeMarkers[Index] операцией &= с ~ENodeMarker::IsInside
```

<a id="sym-1275025"></a>

## UE::CADKernel::FGrid::SetInner2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 306 · function

```
void UE::CADKernel::FGrid::SetInner2DPoint(EGridSpace Space,int32 Index,const FVector2d & NewCoordinate)
```

AST · строки 306–309

```
308 Записывает в Points2D[(int32)Space][Index] значение NewCoordinate
```

<a id="sym-1275026"></a>

## UE::CADKernel::FGrid::GetPointNormal

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 314 · function

```
const FVector3f & UE::CADKernel::FGrid::GetPointNormal(int32 IndexU,int32 IndexV) const
```

Границы Ctags · строки 314–317

```
316 Возвращает Normals[GobalIndex(IndexU, IndexV)]
```

<a id="sym-1275027"></a>

## UE::CADKernel::FGrid::GetPointNormal

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 322 · function

```
const FVector3f & UE::CADKernel::FGrid::GetPointNormal(int32 Index) const
```

Возвращает результат индексирования Normals значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Normals.

Границы Ctags · строки 322–325

```
324 Возвращает Normals[Index]
```

<a id="sym-1275028"></a>

## UE::CADKernel::FGrid::GetCuttingCoordinatesAlongIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 327 · function

```
const TArray<double> & UE::CADKernel::FGrid::GetCuttingCoordinatesAlongIso(EIso Iso) const
```

Возвращает результат индексирования CoordinateGrid значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа CoordinateGrid.

Границы Ctags · строки 327–330

```
329 Возвращает CoordinateGrid[Iso]
```

<a id="sym-1275029"></a>

## UE::CADKernel::FGrid::GetCuttingCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 332 · function

```
const FCoordinateGrid & UE::CADKernel::FGrid::GetCuttingCoordinates() const
```

Границы Ctags · строки 332–335

```
334 Возвращает CoordinateGrid
```

<a id="sym-1275030"></a>

## UE::CADKernel::FGrid::GetNormals

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 340 · function

```
TArray<FVector3f> & UE::CADKernel::FGrid::GetNormals()
```

Границы Ctags · строки 340–343

```
342 Возвращает Normals
```

<a id="sym-1275031"></a>

## UE::CADKernel::FGrid::GetNodeIdsOfFaceLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 345 · function

```
const TArray<TArray<int32>> & UE::CADKernel::FGrid::GetNodeIdsOfFaceLoops() const
```

Границы Ctags · строки 345–348

```
347 Возвращает NodeIdsOfFaceLoops
```

<a id="sym-1275032"></a>

## UE::CADKernel::FGrid::GetLoop2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 350 · function

```
const FVector2d & UE::CADKernel::FGrid::GetLoop2DPoint(EGridSpace Space,int32 LoopIndex,int32 Index) const
```

Границы Ctags · строки 350–353

```
352 Возвращает FaceLoops2D[(int32)Space][LoopIndex][Index]
```

<a id="sym-1275033"></a>

## UE::CADKernel::FGrid::SetLoop2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 355 · function

```
void UE::CADKernel::FGrid::SetLoop2DPoint(EGridSpace Space,int32 LoopIndex,int32 Index,const FVector2d & NewCoordinate)
```

AST · строки 355–358

```
357 Записывает в FaceLoops2D[(int32)Space][LoopIndex][Index] значение NewCoordinate
```

<a id="sym-1275034"></a>

## UE::CADKernel::FGrid::GetLoop3DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 360 · function

```
const FVector & UE::CADKernel::FGrid::GetLoop3DPoint(int32 LoopIndex,int32 Index) const
```

Границы Ctags · строки 360–363

```
362 Возвращает FaceLoops3D[LoopIndex][Index]
```

<a id="sym-1275035"></a>

## UE::CADKernel::FGrid::GetLoopCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 365 · function

```
const int32 UE::CADKernel::FGrid::GetLoopCount() const
```

AST · строки 365–368

```
367 Возвращает FaceLoops2D[0].Num()
```

<a id="sym-1275036"></a>

## UE::CADKernel::FGrid::GetLoops2D

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 373 · function

```
const TArray<TArray<FVector2d>> & UE::CADKernel::FGrid::GetLoops2D(EGridSpace Space) const
```

Границы Ctags · строки 373–376

```
375 Возвращает FaceLoops2D[(int32)Space]
```

<a id="sym-1275037"></a>

## UE::CADKernel::FGrid::GetLoops3D

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 381 · function

```
TArray<TArray<FVector>> & UE::CADKernel::FGrid::GetLoops3D()
```

Границы Ctags · строки 381–384

```
383 Возвращает FaceLoops3D
```

<a id="sym-1275038"></a>

## UE::CADKernel::FGrid::GetLoops3D

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 389 · function

```
const TArray<TArray<FVector>> & UE::CADKernel::FGrid::GetLoops3D() const
```

Границы Ctags · строки 389–392

```
391 Возвращает FaceLoops3D
```

<a id="sym-1275039"></a>

## UE::CADKernel::FGrid::GetLoopNormals

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 397 · function

```
const TArray<TArray<FVector3f>> & UE::CADKernel::FGrid::GetLoopNormals() const
```

Границы Ctags · строки 397–400

```
399 Возвращает NormalsOfFaceLoops
```

<a id="sym-1275040"></a>

## UE::CADKernel::FGrid::UVIndexFromGlobalIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 405 · function

```
void UE::CADKernel::FGrid::UVIndexFromGlobalIndex(int32 GLobalIndex,int32 & OutIndexU,int32 & OutIndexV) const
```

AST · строки 405–409

```
407 Записывает в OutIndexU значение GLobalIndex % CuttingCount[EIso::IsoU]
408 Записывает в OutIndexV значение GLobalIndex / CuttingCount[EIso::IsoU]
```

<a id="sym-1275041"></a>

## UE::CADKernel::FGrid::GetMinElementSize

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 414 · function

```
double UE::CADKernel::FGrid::GetMinElementSize() const
```

AST · строки 414–417

```
416 Возвращает MinimumElementSize
```

<a id="sym-1275042"></a>

## UE::CADKernel::FGridBase::FGridBase

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 15 · function

```
UE::CADKernel::FGridBase::FGridBase(FTopologicalFace & InFace)
```

AST · строки 15–23

```
16 Инициализирует — : Face(InFace) , Tolerance3D(InFace.GetCarrierSurface()->Get3DTolerance())
19 Ветка препроцессора — #ifdef DEBUG_ONLY_SURFACE_TO_DEBUG
20   Записывает в bDisplay значение (InFace.GetId() == FaceToDebug)
21   Вызывает Open3DDebugSession(bDisplay, FString::Printf(TEXT("Grid %d"), InFace.GetId()))
```

<a id="sym-1275043"></a>

## UE::CADKernel::FGridBase::ScaleGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 25 · function

```
bool UE::CADKernel::FGridBase::ScaleGrid()
```

AST · строки 25–214

```
27 Объявляет — const FCoordinateGrid& CoordinateGrid = GetCoordinateGrid();
29 Объявляет — TFunction<double(const TArray<double>&)> GetMean = [](const TArray<double>& Lengths) { double MeanLength = 0; for (double Length : Lengths) { MeanLength += Length; } MeanLength /= Lengths.Num(); return MeanLength; };
40 Объявляет — TFunction<double(const TArray<double>&, const double)> StandardDeviation = [](const TArray<double>& Lengths, const double MeanLength) { double StandardDeviation = 0; for (double Length : Lengths) { StandardDeviation += FMath::Square(Length - MeanLength); } StandardDeviation /= Lengths.Num(); StandardDeviation = sqrt(StandardDeviation); return StandardDeviation; };
52 Объявляет — TFunction<void(const TArray<double>&, const double, TArray<double>&)> ScaleCoordinates = [](const TArray<double>& InCoordinates, const double ScaleFactor, TArray<double>& OutCoordinatesScaled) { OutCoordinatesScaled.Reserve(InCoordinates.Num()); for (double Coordinate : InCoordinates) { OutCoordinatesScaled.Add(Coordinate * ScaleFactor); } };
62 Объявляет — TFunction<int32(const TArray<double>&, const double)> GetMiddleIndex = [](const TArray<double>& Coordinates, double Middle) { int32 StartIndexUp = 1; for (; StartIndexUp < Coordinates.Num(); ++StartIndexUp) { if (Coordinates[StartIndexUp] > Middle) { break; } } return StartIndexUp; };
75 Цикл — for (int32 Index = EGridSpace::Default2D + 1; Index < EGridSpace::EndGridSpace; ++Index)
77   Вызывает Points2D[Index].SetNum(CuttingSize)
80 Объявляет — TArray<double> LengthsV;
81 Вызывает LengthsV.SetNum(CuttingCount[EIso::IsoU])
82 Цикл — for (int32 IndexU = 0; IndexU < CuttingCount[EIso::IsoU]; ++IndexU)
84   Объявляет — int32 Index = IndexU;
85   Объявляет — double Length = 0;
86   Цикл — for (int32 IndexV = 1; IndexV < CuttingCount[EIso::IsoV]; ++IndexV)
88     Обновляет Length операцией += с FVector::Distance(Points3D[Index], Points3D[Index + CuttingCount[EIso::IsoU]])
89     Обновляет Index операцией += с CuttingCount[EIso::IsoU]
91   Записывает в LengthsV[IndexU] значение Length
94 Объявляет — TArray<double> LengthsU;
95 Вызывает LengthsU.SetNum(CuttingCount[EIso::IsoV])
96 Цикл — for (int32 IndexV = 0, Index = 0; IndexV < CuttingCount[EIso::IsoV]; ++IndexV)
98   Объявляет — double Length = 0;
99   Цикл — for (int32 IndexU = 1; IndexU < CuttingCount[EIso::IsoU]; ++IndexU)
101     Обновляет Length операцией += с FVector::Distance(Points3D[Index], Points3D[Index + 1])
102     Операция — Index++
104   Операция — Index++
105   Записывает в LengthsU[IndexV] значение Length
108 Объявляет — double MeanLengthV = GetMean(LengthsV);
109 Объявляет — double MeanLengthU = GetMean(LengthsU);
110 Если (MeanLengthV < Tolerance3D || MeanLengthU < Tolerance3D)
112   Вызывает SetAsDegenerated()
113   Возвращает false
116 Объявляет — double FactorV = MeanLengthV / (CoordinateGrid[EIso::IsoV].Last() - CoordinateGrid[EIso::IsoV][0]);
117 Объявляет — double FactorU = MeanLengthU / (CoordinateGrid[EIso::IsoU].Last() - CoordinateGrid[EIso::IsoU][0]);
119 Вызывает ScaleCoordinates(CoordinateGrid[EIso::IsoU], FactorU, UniformCuttingCoordinates[EIso::IsoU])
120 Вызывает ScaleCoordinates(CoordinateGrid[EIso::IsoV], FactorV, UniformCuttingCoordinates[EIso::IsoV])
123 Объявляет — int32 NumUV = 0;
124 Цикл — for (int32 IPointV = 0; IPointV < CuttingCount[EIso::IsoV]; ++IPointV)
126   Цикл — for (int32 IPointU = 0; IPointU < CuttingCount[EIso::IsoU]; ++IPointU, ++NumUV)
128     Вызывает Points2D[EGridSpace::UniformScaled][NumUV].Set(UniformCuttingCoordinates[EIso::IsoU][IPointU], UniformCuttingCoordinates[EIso::IsoV][IPointV])
133 Объявляет — double StandardDeviationU = StandardDeviation(LengthsU, MeanLengthU);
134 Объявляет — double StandardDeviationV = StandardDeviation(LengthsV, MeanLengthV);
136 Если (StandardDeviationV > StandardDeviationU)
138   Объявляет — double MiddleV = (CoordinateGrid[EIso::IsoV].Last() + CoordinateGrid[EIso::IsoV][0]) * 0.5;
140   Объявляет — FCoordinateGrid Grid;
141   Записывает в Grid[EIso::IsoU] значение CoordinateGrid[EIso::IsoU]
142   Вызывает Grid[EIso::IsoV].Add(MiddleV)
144   Объявляет — FSurfacicSampling MiddlePoints;
145   Вызывает Face.EvaluatePointGrid(Grid, MiddlePoints)
147   Объявляет — int32 StartIndexUp = GetMiddleIndex(CoordinateGrid[EIso::IsoV], MiddleV);
148   Объявляет — int32 StartIndexDown = StartIndexUp - 1;
150   Объявляет — int32 NumUV = 0;
151   Цикл — for (int32 IPointU = 0; IPointU < CuttingCount[EIso::IsoU]; ++IPointU)
153     Объявляет — double Length = 0;
154     Объявляет — FVector LastPoint = MiddlePoints.Points3D[IPointU];
155     Цикл — for (int32 IPointV = StartIndexUp; IPointV < CuttingCount[EIso::IsoV]; ++IPointV)
157       Записывает в NumUV значение IPointV * CuttingCount[EIso::IsoU] + IPointU
158       Обновляет Length операцией += с FVector::Distance(LastPoint, Points3D[NumUV])
159       Вызывает Points2D[EGridSpace::Scaled][NumUV].Set(Points2D[EGridSpace::UniformScaled][NumUV].X, Length)
160       Записывает в LastPoint значение Points3D[NumUV]
163     Записывает в Length значение 0
164     Записывает в LastPoint значение MiddlePoints.Points3D[IPointU]
165     Цикл — for (int32 IPointV = StartIndexDown; IPointV >= 0; --IPointV)
167       Записывает в NumUV значение IPointV * CuttingCount[EIso::IsoU] + IPointU
168       Обновляет Length операцией -= с FVector::Distance(LastPoint, Points3D[NumUV])
169       Вызывает Points2D[EGridSpace::Scaled][NumUV].Set(Points2D[EGridSpace::UniformScaled][NumUV].X, Length)
170       Записывает в LastPoint значение Points3D[NumUV]
174 Иначе
176   Объявляет — double MiddleU = (CoordinateGrid[EIso::IsoU].Last() + CoordinateGrid[EIso::IsoU][0]) * 0.5;
178   Объявляет — FCoordinateGrid Grid;
179   Вызывает Grid[EIso::IsoU].Add(MiddleU)
180   Записывает в Grid[EIso::IsoV] значение CoordinateGrid[EIso::IsoV]
182   Объявляет — FSurfacicSampling MiddlePoints;
183   Вызывает Face.EvaluatePointGrid(Grid, MiddlePoints)
185   Объявляет — int32 StartIndexUp = GetMiddleIndex(CoordinateGrid[EIso::IsoU], MiddleU);
186   Объявляет — int32 StartIndexDown = StartIndexUp - 1;
188   Объявляет — int32 NumUV = 0;
189   Цикл — for (int32 IPointV = 0; IPointV < CuttingCount[EIso::IsoV]; ++IPointV)
191     Объявляет — double Length = 0;
192     Объявляет — FVector LastPoint = MiddlePoints.Points3D[IPointV];
193     Цикл — for (int32 IPointU = StartIndexUp; IPointU < CuttingCount[EIso::IsoU]; ++IPointU)
195       Записывает в NumUV значение IPointV * CuttingCount[EIso::IsoU] + IPointU
196       Обновляет Length операцией += с FVector::Distance(LastPoint, Points3D[NumUV])
197       Вызывает Points2D[EGridSpace::Scaled][NumUV].Set(Length, Points2D[EGridSpace::UniformScaled][NumUV].Y)
198       Записывает в LastPoint значение Points3D[NumUV]
201     Записывает в Length значение 0
202     Записывает в LastPoint значение MiddlePoints.Points3D[IPointV]
203     Цикл — for (int32 IPointU = StartIndexDown; IPointU >= 0; --IPointU)
205       Записывает в NumUV значение IPointV * CuttingCount[EIso::IsoU] + IPointU
206       Обновляет Length операцией -= с FVector::Distance(LastPoint, Points3D[NumUV])
207       Вызывает Points2D[EGridSpace::Scaled][NumUV].Set(Length, Points2D[EGridSpace::UniformScaled][NumUV].Y)
208       Записывает в LastPoint значение Points3D[NumUV]
213 Возвращает true
```

<a id="sym-1275044"></a>

## UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 30 · function

```
UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800102(const TArray<double>& Lengths)
```

Лямбда AST · строки 30–38

```
29 Захват лямбды — []
31 Объявляет — double MeanLength = 0;
32 Перебор — for (double Length : Lengths)
34   Обновляет MeanLength операцией += с Length
36 Обновляет MeanLength операцией /= с Lengths.Num()
37 Возвращает MeanLength
```

<a id="sym-1275045"></a>

## UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 41 · function

```
UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800202(const TArray<double>& Lengths, const double MeanLength)
```

Лямбда AST · строки 41–50

```
40 Захват лямбды — []
42 Объявляет — double StandardDeviation = 0;
43 Перебор — for (double Length : Lengths)
45   Обновляет StandardDeviation операцией += с FMath::Square(Length - MeanLength)
47 Обновляет StandardDeviation операцией /= с Lengths.Num()
48 Записывает в StandardDeviation значение sqrt(StandardDeviation)
49 Возвращает StandardDeviation
```

<a id="sym-1275046"></a>

## UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 53 · function

```
UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800302(const TArray<double>& InCoordinates, const double ScaleFactor, TArray<double>& OutCoordinatesScaled)
```

Лямбда AST · строки 53–60

```
52 Захват лямбды — []
54 Вызывает OutCoordinatesScaled.Reserve(InCoordinates.Num())
56 Перебор — for (double Coordinate : InCoordinates)
58   Вызывает OutCoordinatesScaled.Add(Coordinate * ScaleFactor)
```

<a id="sym-1275047"></a>

## UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 63 · function

```
UE::CADKernel::FGridBase::ScaleGrid::__anon95548b800402(const TArray<double>& Coordinates, double Middle)
```

Лямбда AST · строки 63–73

```
62 Захват лямбды — []
64 Объявляет — int32 StartIndexUp = 1;
65 Цикл — for (; StartIndexUp < Coordinates.Num(); ++StartIndexUp)
67   Если (Coordinates[StartIndexUp] > Middle)
69     Выходит из ближайшего цикла или switch — break;
72 Возвращает StartIndexUp
```

<a id="sym-1275048"></a>

## UE::CADKernel::FGridBase::TransformPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 216 · function

```
void UE::CADKernel::FGridBase::TransformPoints(EGridSpace DestinationSpace,const TArray<FVector2d> & InPointsToScale,TArray<FVector2d> & OutTransformedPoints) const
```

AST · строки 216–233

```
218 Объявляет — const FCoordinateGrid& CoordinateGrid = GetCoordinateGrid();
220 Вызывает OutTransformedPoints.SetNum(InPointsToScale.Num())
222 Объявляет — int32 IndexU = 0;
223 Объявляет — int32 IndexV = 0;
224 Цикл — for (int32 Index = 0; Index < InPointsToScale.Num(); ++Index)
226   Объявляет — const FVector2d& Point = InPointsToScale[Index];
228   Вызывает ArrayUtils::FindCoordinateIndex(CoordinateGrid[EIso::IsoU], Point.X, IndexU)
229   Вызывает ArrayUtils::FindCoordinateIndex(CoordinateGrid[EIso::IsoV], Point.Y, IndexV)
231   Вызывает ComputeNewCoordinate(Points2D[DestinationSpace], IndexU, IndexV, Point, OutTransformedPoints[Index])
```

<a id="sym-1275049"></a>

## UE::CADKernel::FGridBase::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 235 · function

```
void UE::CADKernel::FGridBase::EvaluatePointGrid(const FCoordinateGrid & CoordGrid,bool bWithNormals)
```

AST · строки 235–249

```
237 Записывает в CuttingSize значение CoordGrid.Count()
239 Объявляет — FSurfacicSampling Grid;
240 Вызывает Face.EvaluatePointGrid(CoordGrid, Grid, bWithNormals)
242 Записывает в Points2D[EGridSpace::Default2D] значение MoveTemp(Grid.Points2D)
243 Записывает в Points3D значение MoveTemp(Grid.Points3D)
245 Если (bWithNormals)
247   Записывает в Normals значение MoveTemp(Grid.Normals)
```

<a id="sym-1275050"></a>

## UE::CADKernel::FGrid::PrintTimeElapse

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.cpp, строка 252 · function

```
void UE::CADKernel::FGrid::PrintTimeElapse() const
```

Передаёт управление Chronos.PrintTimeElapse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает Chronos.PrintTimeElapse()
```

<a id="sym-1275051"></a>

## UE::CADKernel::FGridBase::FGridBase

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 57 · prototype

```
UE::CADKernel::FGridBase::FGridBase(FTopologicalFace & InFace)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275042)

<a id="sym-1275052"></a>

## UE::CADKernel::FGridBase::~FGridBase

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 59 · function

```
UE::CADKernel::FGridBase::~FGridBase()
```

AST · строки 59–64

```
61 Ветка препроцессора — #ifdef DEBUG_ONLY_SURFACE_TO_DEBUG
62   Вызывает Close3DDebugSession(bDisplay)
```

<a id="sym-1275053"></a>

## UE::CADKernel::FGridBase::TransformPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 70 · prototype

```
void UE::CADKernel::FGridBase::TransformPoints(EGridSpace DestinationSpace,const TArray<FVector2d> & InPointsToScale,TArray<FVector2d> & OutScaledPoints) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275048)

Комментарий исходника

```
Convert an array of points of "DefaultParametric" space into a scaled parametric space
@see FThinZone2DFinder::BuildBoundarySegments()
```

<a id="sym-1275054"></a>

## UE::CADKernel::FGridBase::ScaleGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 78 · prototype

```
bool UE::CADKernel::FGridBase::ScaleGrid()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275043)

Комментарий исходника

```
Builds the scaled parametric spaces
@see Points2D
@see GeneratePointCloud (ended GeneratePointCloud process)
@return false if the scaled grid is degenerated
```

<a id="sym-1275055"></a>

## UE::CADKernel::FGridBase::GetTolerance

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 80 · function

```
double UE::CADKernel::FGridBase::GetTolerance() const
```

AST · строки 80–83

```
82 Возвращает Tolerance3D
```

<a id="sym-1275056"></a>

## UE::CADKernel::FGridBase::GetCoordinateGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 87 · prototype

```
const FCoordinateGrid & UE::CADKernel::FGridBase::GetCoordinateGrid() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1275057"></a>

## UE::CADKernel::FGridBase::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 89 · prototype

```
void UE::CADKernel::FGridBase::EvaluatePointGrid(const FCoordinateGrid & CoordinateGrid,bool bWithNormals)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275049)

<a id="sym-1275058"></a>

## UE::CADKernel::FGridBase::ComputeNewCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 95 · function

```
void UE::CADKernel::FGridBase::ComputeNewCoordinate(const TArray<FVector2d> & NewGrid,int32 IndexU,int32 IndexV,const FVector2d & InPoint,FVector2d & OutNewScaledPoint) const
```

AST · строки 95–114

```
97 Объявляет — const FCoordinateGrid& CoordinateGrid = GetCoordinateGrid();
99 Объявляет — const FVector2d& PointU0V0 = NewGrid[(IndexV + 0) * CuttingCount[EIso::IsoU] + (IndexU + 0)];
100 Объявляет — const FVector2d& PointU1V0 = NewGrid[(IndexV + 0) * CuttingCount[EIso::IsoU] + (IndexU + 1)];
101 Объявляет — const FVector2d& PointU0V1 = NewGrid[(IndexV + 1) * CuttingCount[EIso::IsoU] + (IndexU + 0)];
102 Объявляет — const FVector2d& PointU1V1 = NewGrid[(IndexV + 1) * CuttingCount[EIso::IsoU] + (IndexU + 1)];
104 Объявляет — const double U1MinusU0 = CoordinateGrid[EIso::IsoU][IndexU + 1] - CoordinateGrid[EIso::IsoU][IndexU];
105 Объявляет — const double U0MinusU = CoordinateGrid[EIso::IsoU][IndexU] - InPoint.X;
106 Объявляет — const double V1MinusV0 = CoordinateGrid[EIso::IsoV][IndexV + 1] - CoordinateGrid[EIso::IsoV][IndexV];
107 Объявляет — const double V0MinusV = CoordinateGrid[EIso::IsoV][IndexV] - InPoint.Y;
109 Записывает в OutNewScaledPoint значение PointU0V0 + (PointU0V0 - PointU1V0) * (U0MinusU / U1MinusU0) + (PointU0V0 - PointU0V1) * (V0MinusV / V1MinusV0) + (PointU0V0 - PointU0V1 + PointU1V1 - PointU1V0) * ((U0MinusU * V0MinusV) / (U1MinusU0 * V1MinusV0))
```

<a id="sym-1275059"></a>

## UE::CADKernel::FGridBase::GetInner2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 123 · function

```
const FVector2d & UE::CADKernel::FGridBase::GetInner2DPoint(EGridSpace Space,int32 Index) const
```

Границы Ctags · строки 123–126

```
125 Возвращает Points2D[(int32)Space][Index]
```

<a id="sym-1275060"></a>

## UE::CADKernel::FGridBase::GetInner2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 131 · function

```
const FVector2d & UE::CADKernel::FGridBase::GetInner2DPoint(EGridSpace Space,int32 IndexU,int32 IndexV) const
```

Границы Ctags · строки 131–134

```
133 Возвращает Points2D[(int32)Space][GobalIndex(IndexU, IndexV)]
```

<a id="sym-1275061"></a>

## UE::CADKernel::FGridBase::GetInner3DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 139 · function

```
const FVector & UE::CADKernel::FGridBase::GetInner3DPoint(int32 Index) const
```

Возвращает результат индексирования Points3D значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Points3D.

Границы Ctags · строки 139–142

```
141 Возвращает Points3D[Index]
```

<a id="sym-1275062"></a>

## UE::CADKernel::FGridBase::GetUniformCuttingCoordinatesAlongIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 144 · function

```
const TArray<double> & UE::CADKernel::FGridBase::GetUniformCuttingCoordinatesAlongIso(EIso Iso) const
```

Возвращает результат индексирования UniformCuttingCoordinates значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа UniformCuttingCoordinates.

Границы Ctags · строки 144–147

```
146 Возвращает UniformCuttingCoordinates[Iso]
```

<a id="sym-1275063"></a>

## UE::CADKernel::FGridBase::GetUniformCuttingCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 149 · function

```
const FCoordinateGrid & UE::CADKernel::FGridBase::GetUniformCuttingCoordinates() const
```

Границы Ctags · строки 149–152

```
151 Возвращает UniformCuttingCoordinates
```

<a id="sym-1275064"></a>

## UE::CADKernel::FGridBase::GetInner3DPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 157 · function

```
TArray<FVector> & UE::CADKernel::FGridBase::GetInner3DPoints()
```

Границы Ctags · строки 157–160

```
159 Возвращает Points3D
```

<a id="sym-1275065"></a>

## UE::CADKernel::FGridBase::GetInner3DPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 165 · function

```
const TArray<FVector> & UE::CADKernel::FGridBase::GetInner3DPoints() const
```

Границы Ctags · строки 165–168

```
167 Возвращает Points3D
```

<a id="sym-1275066"></a>

## UE::CADKernel::FGridBase::GetInner2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 173 · function

```
const TArray<FVector2d> & UE::CADKernel::FGridBase::GetInner2DPoints(EGridSpace Space) const
```

Границы Ctags · строки 173–176

```
175 Возвращает Points2D[(int32)Space]
```

<a id="sym-1275067"></a>

## UE::CADKernel::FGridBase::GetFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 178 · function

```
const FTopologicalFace & UE::CADKernel::FGridBase::GetFace() const
```

Границы Ctags · строки 178–181

```
180 Возвращает Face
```

<a id="sym-1275068"></a>

## UE::CADKernel::FGridBase::GetFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 183 · function

```
FTopologicalFace & UE::CADKernel::FGridBase::GetFace()
```

Границы Ctags · строки 183–186

```
185 Возвращает Face
```

<a id="sym-1275069"></a>

## UE::CADKernel::FGridBase::GobalIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 191 · function

```
int32 UE::CADKernel::FGridBase::GobalIndex(int32 IndexU,int32 IndexV) const
```

AST · строки 191–194

```
193 Возвращает IndexV * CuttingCount[EIso::IsoU] + IndexU
```

<a id="sym-1275070"></a>

## UE::CADKernel::FGridBase::DisplayIsoNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 203 · prototype

```
void UE::CADKernel::FGridBase::DisplayIsoNode(EGridSpace Space,const int32 PointIndex,FIdent Ident=0,EVisuProperty Property=EVisuProperty::BluePoint) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1275071"></a>

## UE::CADKernel::FGridBase::DisplayGridPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 204 · prototype

```
void UE::CADKernel::FGridBase::DisplayGridPoints(EGridSpace DisplaySpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1275072"></a>

## UE::CADKernel::FGridBase::DisplayInnerPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 205 · prototype

```
void UE::CADKernel::FGridBase::DisplayInnerPoints(TCHAR * Message,EGridSpace DisplaySpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1275073"></a>

## UE::CADKernel::FGridBase::PrintTimeElapse

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/GridBase.h, строка 209 · prototype

```
void UE::CADKernel::FGridBase::PrintTimeElapse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1275074"></a>

## UE::CADKernel::FLoopCleaner::FLoopCleaner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 18 · function

```
UE::CADKernel::FLoopCleaner::FLoopCleaner(FIsoTriangulator & Triangulator)
```

AST · строки 18–31

```
19 Инициализирует — : Grid(Triangulator.Grid) , Tolerances(Triangulator.Tolerances) , LoopNodes(Triangulator.LoopNodes) , LoopSegments(Triangulator.LoopSegments) , IsoSegmentFactory(Triangulator.IsoSegmentFactory) , bDisplay(Triangulator.bDisplay) , LoopSegmentsIntersectionTool(Grid, Triangulator.Tolerances.GeometricTolerance) , GetNext(LoopCleanerImpl::GetNextNodeImpl) , GetPrevious(LoopCleanerImpl::GetPreviousNodeImpl) , GetFirst(LoopCleanerImpl::GetFirstNode) , GetSecond(LoopCleanerImpl::GetSecondNode)
30 Пустое тело функции.
```

<a id="sym-1275075"></a>

## UE::CADKernel::FLoopCleaner::Run

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 33 · function

```
bool UE::CADKernel::FLoopCleaner::Run()
```

AST · строки 33–72

```
35 Если (!CleanLoops())
37   Ветка препроцессора — #ifdef CADKERNEL_DEV
38     Вызывает FMesherReport::GetLogs().AddRemoveSelfIntersectionFailure()
40   Возвращает false
45 Если (!UncrossLoops(/*bAddProcessedLoop*/ false))
47   Ветка препроцессора — #ifdef CADKERNEL_DEV
48     Вызывает FMesherReport::GetLogs().AddRemoveCrossingLoopsFailure()
50   Возвращает false
54 Если (!UncrossLoops(/*bAddProcessedLoop*/ true))
56   Ветка препроцессора — #ifdef CADKERNEL_DEV
57     Вызывает FMesherReport::GetLogs().AddRemoveCrossingLoopsFailure()
59   Возвращает false
63 Если (!CleanLoops())
65   Ветка препроцессора — #ifdef CADKERNEL_DEV
66     Вызывает FMesherReport::GetLogs().AddRemoveSelfIntersectionFailure()
68   Возвращает false
71 Возвращает true
```

<a id="sym-1275076"></a>

## UE::CADKernel::FLoopCleaner::CleanLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 74 · function

```
bool UE::CADKernel::FLoopCleaner::CleanLoops()
```

AST · строки 74–206

```
76 Вызывает FindBestLoopExtremity()
78 Ветка препроцессора — #ifdef DEBUG_CLEAN_LOOPS
79   Если (bDisplay)
81     Вызывает Grid.DisplayIsoSegments(TEXT("Loops Orientation"), EGridSpace::UniformScaled, LoopSegments, false, true, false, EVisuProperty::BlueCurve)
82     Вызывает Grid.DisplayIsoSegments(TEXT("Loops Init"), EGridSpace::UniformScaled, LoopSegments, true, false, false, EVisuProperty::BlueCurve)
83     Вызывает Grid.DisplayIsoNodes(TEXT("BestStartNodeOfLoop"), EGridSpace::UniformScaled, (const TArray<const FIsoNode*>) BestStartNodeOfLoops, EVisuProperty::BluePoint)
84     Вызывает Wait(bDisplay)
89 Записывает в LoopIndex значение -1
90 Записывает в NextLoopFirstSegmentIndex значение 0
92 Записывает в GetNext значение LoopCleanerImpl::GetNextNodeImpl
93 Записывает в GetFirst значение LoopCleanerImpl::GetFirstNode
94 Записывает в GetSecond значение LoopCleanerImpl::GetSecondNode
96 Перебор — for (FLoopNode* StartNode : BestStartNodeOfLoops)
98   Если (StartNode->IsDelete())
100     Переходит к следующей итерации — continue;
103   Операция — LoopIndex++
105   Записывает в StartSegmentIndex значение NextLoopFirstSegmentIndex
106   Вызывает UpdateNextLoopFirstSegmentIndex(LoopIndex)
108   Если (!FindAndRemoveCoincidence(StartNode))
110     Если (StartSegmentIndex == 0)
112       Вызывает UE_LOGF(LogCADKernelBase, Warning, "The outer loop of the surface %d is degenerated. The mesh of this surface is canceled.\n", Grid.GetFace().GetId())
113       Возвращает false
115     Переходит к следующей итерации — continue;
118   Вызывает Intersections.Empty(5)
120   Вызывает GetLoopNodeStartingFrom(StartNode, NodesOfLoop)
122   Если (!RemoveLoopPicks())
124     Переходит к следующей итерации — continue;
127   Ветка препроцессора — #ifdef DEBUG_CLEAN_LOOPS
128     Вызывает Grid.DisplayGridPolyline(TEXT("LoopIntersections: remove loop's picks"), EGridSpace::UniformScaled, NodesOfLoop, true, EVisuProperty::YellowCurve)
129     Если (bDisplay)
131       Вызывает Wait(bDisplay)
135   Объявляет — FLoopNode** StartNodePtr = NodesOfLoop.FindByPredicate([](FLoopNode* Node) { return !Node->IsDelete(); });
136   Если (StartNodePtr == nullptr || *StartNodePtr == nullptr || (*StartNodePtr)->IsDelete())
138     Переходит к следующей итерации — continue;
141   Записывает в StartNode значение *StartNodePtr
143   Если (!FindAndRemoveCoincidence(StartNode))
145     Если (StartSegmentIndex == 0)
147       Вызывает UE_LOGF(LogCADKernelBase, Warning, "The outer loop of the surface %d is degenerated. The mesh of this surface is canceled.\n", Grid.GetFace().GetId())
148       Возвращает false
150     Переходит к следующей итерации — continue;
153   Ветка препроцессора — #ifdef DEBUG_CLEAN_LOOPS
154     Вызывает Grid.DisplayGridPolyline(TEXT("Loop: start"), EGridSpace::UniformScaled, NodesOfLoop, true, EVisuProperty::YellowCurve)
158   Вызывает FindLoopIntersections()
160   Если (Intersections.Num())
162     Если (!RemoveSelfIntersectionsOfLoop())
164       Вызывает UE_LOGF(LogCADKernelBase, Warning, "Loop intersections of the surface %d cannot be fixed. The mesh of this surface is canceled.\n", Grid.GetFace().GetId())
165       Возвращает false
168     Вызывает Intersections.SetNum(0)
169     Вызывает FindLoopIntersections()
170     Если (Intersections.Num())
172       Вызывает UE_LOGF(LogCADKernelBase, Warning, "Loop intersections of the surface %d cannot be fixed. The mesh of this surface is canceled.\n", Grid.GetFace().GetId())
173       Возвращает false
175     Ветка препроцессора — #ifdef DEBUG_CLEAN_LOOPS
176       Вызывает Grid.DisplayGridPolyline(TEXT("LoopIntersections: remove loop's self intersections"), EGridSpace::UniformScaled, NodesOfLoop, true, EVisuProperty::YellowCurve)
181   Если (!RemoveLoopPicks())
183     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Loop picks of the surface %d cannot be fixed. The mesh of this surface is canceled.\n", Grid.GetFace().GetId())
184     Возвращает false
187   Если (NodesOfLoopCount == 0)
189     Переходит к следующей итерации — continue;
192   Ветка препроцессора — #ifdef DEBUG_CLEAN_LOOPS
193     Вызывает Grid.DisplayGridPolyline(TEXT("LoopIntersections: remove loop's picks (step2)"), EGridSpace::UniformScaled, NodesOfLoop, true, EVisuProperty::YellowCurve)
197   Вызывает FixLoopOrientation()
200 Если (!CheckMainLoopConsistency())
202   Возвращает false
205 Возвращает true
```

<a id="sym-1275077"></a>

## UE::CADKernel::FLoopCleaner::CleanLoops::__anon5cd092930102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 135 · function

```
UE::CADKernel::FLoopCleaner::CleanLoops::__anon5cd092930102(FLoopNode* Node)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — []
135 Возвращает !Node->IsDelete()
```

<a id="sym-1275078"></a>

## UE::CADKernel::FLoopCleaner::UncrossLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 208 · function

```
bool UE::CADKernel::FLoopCleaner::UncrossLoops(bool bAddProcessedLoop)
```

AST · строки 208–378

```
210 Если (Grid.GetLoopCount() == 1)
212   Возвращает true
215 Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS
216   Объявляет — int32 Iteration = 0;
217   Объявляет — int32 MaxIndex = 10000;
218   Объявляет — F3DDebugSession _(bDisplay, TEXT("FixIntersectionBetweenLoops"));
221 Объявляет — TArray<int32> SegmentAlreadyProcessed;
223 Вызывает LoopSegmentsIntersectionTool.Empty(LoopSegments.Num())
225 Объявляет — TArray<TArray<FIsoSegment*>> SegmentsOfLoops;
227 Объявляет — int32 LoopCount = ((FLoopNode&)LoopSegments.Last()->GetFirstNode()).GetLoopIndex();
228 Вызывает SegmentsOfLoops.Reserve(LoopCount + 1)
232 Объявляет — TArray<FIsoSegment*>* SegmentsOfLoop = &SegmentsOfLoops.Emplace_GetRef();
233 Объявляет — int32 IndexOfLoop = 0;
234 Перебор — for (FIsoSegment* Segment : LoopSegments)
236   Если (IndexOfLoop != ((FLoopNode&)Segment->GetFirstNode()).GetLoopIndex())
238     Записывает в SegmentsOfLoop значение &SegmentsOfLoops.Emplace_GetRef()
239     Записывает в IndexOfLoop значение ((FLoopNode&)Segment->GetFirstNode()).GetLoopIndex()
241   Вызывает SegmentsOfLoop->Add(Segment)
244 Перебор — for (FIsoSegment* Segment : SegmentsOfLoops[0])
246   Вызывает LoopSegmentsIntersectionTool.AddSegment(*Segment)
249 Цикл — for (int32 Index = 1; Index < SegmentsOfLoops.Num(); ++Index)
251   Объявляет — TArray<FIsoSegment*>& SegmentsOfLoop = SegmentsOfLoops[Index];
253   Вызывает SegmentAlreadyProcessed.Init(0, SegmentsOfLoop.Num())
255   Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS
256     Если (bDisplay)
258       Объявляет — F3DDebugSession B(*FString::Printf(TEXT("Before Move Inside")));
259       Вызывает Grid.DisplayIsoSegments(EGridSpace::UniformScaled, SegmentsOfLoop, true, false, false, EVisuProperty::BlueCurve)
260       Вызывает Wait()
264   Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS
265     Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Loop %d"), Index));
267   Объявляет — int32 LoopSize = SegmentsOfLoop.Num();
268   Цикл — for (int32 SegmentIndex = 0; SegmentIndex < LoopSize; ++SegmentIndex)
271     Объявляет — FIsoSegment& Segment = *SegmentsOfLoop[SegmentIndex];
272     Если (Segment.IsDelete())
274       Переходит к следующей итерации — continue;
277     Если (const FIsoSegment* IntersectingSegment = LoopSegmentsIntersectionTool.FindIntersectingSegment(Segment))
279       Операция — SegmentAlreadyProcessed[SegmentIndex]++
280       Если (SegmentAlreadyProcessed[SegmentIndex] > 5)
283         Выходит из ближайшего цикла или switch — break;
286       Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS2
287         Операция — ++Iteration
288         Если (bDisplay && Index > MaxIndex)
290           Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Intersection %d"), Iteration));
291           Вызывает LoopSegmentsIntersectionTool.Display(bDisplay, TEXT("IntersectionTool"), EVisuProperty::BlueCurve)
293           Объявляет — F3DDebugSession B(*FString::Printf(TEXT("Loop")));
294           Вызывает Grid.DisplayIsoSegments(EGridSpace::UniformScaled, SegmentsOfLoop, true, false, false, EVisuProperty::BlueCurve)
297           Объявляет — F3DDebugSession C(*FString::Printf(TEXT("Segment to be processed %d %d"), Index, Iteration));
298           Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::YellowCurve)
301           Объявляет — F3DDebugSession C(TEXT("Intersecting Segments"));
302           Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *IntersectingSegment, 0, EVisuProperty::RedCurve/*, true*/)
307       Если (!TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments(*IntersectingSegment, Segment))
309         Если (!TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments(Segment, const_cast<FIsoSegment&>(*IntersectingSegment)))
311           Вызывает RemoveIntersectionByMovingOutsideSegmentNodeInside(*IntersectingSegment, Segment, /*((FLoopNode&)Segment.GetFirstNode()).GetLoopIndex() && */ false)
315       Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS2
316         Если (bDisplay && Index > MaxIndex)
318           Объявляет — F3DDebugSession B(*FString::Printf(TEXT("After fix")));
319           Вызывает Grid.DisplayIsoSegments(EGridSpace::UniformScaled, SegmentsOfLoop, true, false, false, EVisuProperty::YellowCurve)
324       Если (SegmentIndex > 0)
326         Операция — SegmentIndex--
328       Цикл с условием — while (SegmentIndex > 0 && SegmentsOfLoop[SegmentIndex]->IsDelete())
330         Операция — SegmentIndex--
332       Операция — SegmentIndex--
336   Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS
337     Если (bDisplay)
339       Объявляет — F3DDebugSession B(*FString::Printf(TEXT("Before RemoveLoopPicks")));
340       Вызывает Grid.DisplayIsoSegments(EGridSpace::UniformScaled, SegmentsOfLoop, true, false, false, EVisuProperty::BlueCurve)
341       Вызывает Wait()
345   Вызывает RemoveLoopPicks(SegmentsOfLoop)
347   Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS
348     Если (bDisplay)
350       Объявляет — F3DDebugSession B(*FString::Printf(TEXT("After RemoveLoopPicks")));
351       Вызывает Grid.DisplayIsoSegments(EGridSpace::UniformScaled, SegmentsOfLoop, true, false, false, EVisuProperty::BlueCurve)
352       Вызывает Wait()
356   Если (bAddProcessedLoop)
358     Перебор — for (FIsoSegment* Segment : SegmentsOfLoop)
360       Если (Segment->IsDelete())
362         Переходит к следующей итерации — continue;
364       Вызывает LoopSegmentsIntersectionTool.AddSegment(*Segment)
369 Ветка препроцессора — #ifdef DEBUG_UNCROSS_LOOPS
370   Если (bDisplay && Iteration > MaxIndex)
372     Вызывает Grid.DisplayGridPolyline(TEXT("After UncrossLoops"), EGridSpace::UniformScaled, LoopNodes, true, EVisuProperty::YellowCurve)
373     Вызывает Wait()
377 Возвращает true
```

<a id="sym-1275079"></a>

## UE::CADKernel::FLoopCleaner::TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 380 · function

```
bool UE::CADKernel::FLoopCleaner::TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments(const FIsoSegment & IntersectingSegment,FIsoSegment & Segment)
```

AST · строки 380–519

```
382 Объявляет — FLoopNode* Node = nullptr;
383 Объявляет — FLoopNode* PreviousNode = nullptr;
384 Объявляет — FLoopNode* NextNode = nullptr;
386 Объявляет — FSegment2D IntersectingSegment2D(IntersectingSegment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid), IntersectingSegment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid));
387 Объявляет — FSegment2D Segment2D(Segment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid), Segment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid));
389 Объявляет — double IntersectingSegmentSlope = ComputeOrientedSlope(IntersectingSegment2D.Point0, IntersectingSegment2D.Point1, 0);
390 Объявляет — double SegmentSlope = ComputeUnorientedSlope(Segment2D.Point1, Segment2D.Point0, IntersectingSegmentSlope);
391 Если (SegmentSlope > 2)
393   Записывает в SegmentSlope значение 4 - SegmentSlope
397 Если (SegmentSlope < 0.01)
399   Объявляет — double StartPointSquareDistance = SquareDistanceOfPointToSegment<FVector2d>(Segment2D.Point0, IntersectingSegment2D.Point0, IntersectingSegment2D.Point1);
400   Объявляет — double EndPointSquareDistance = SquareDistanceOfPointToSegment<FVector2d>(Segment2D.Point1, IntersectingSegment2D.Point0, IntersectingSegment2D.Point1);
401   Если (StartPointSquareDistance < Tolerances.SquareGeometricTolerance2 && EndPointSquareDistance < Tolerances.SquareGeometricTolerance2)
403     Вызывает OffsetSegment(Segment, Segment2D, IntersectingSegment2D)
404     Возвращает true
410 Объявляет — double Coordinate = 0;
411 Вызывает FindIntersectionOfSegments2D(Segment2D, IntersectingSegment2D, Coordinate)
412 Если (FMath::IsNearlyZero(Coordinate, DOUBLE_KINDA_SMALL_NUMBER))
415   Вызывает OffsetNode((FLoopNode&)Segment.GetFirstNode(), IntersectingSegment2D)
416   Возвращает true
418 Иначе
418   Если (FMath::IsNearlyEqual(Coordinate, 1, DOUBLE_KINDA_SMALL_NUMBER))
420     Вызывает OffsetNode((FLoopNode&)Segment.GetSecondNode(), IntersectingSegment2D)
421     Возвращает true
425 Объявляет — double OrientedSlope = ComputeOrientedSlope(IntersectingSegment2D.Point0, Segment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid), IntersectingSegmentSlope);
426 Если (OrientedSlope >= 0)
428   Записывает в Node значение (FLoopNode*)&Segment.GetSecondNode()
429   Записывает в PreviousNode значение (FLoopNode*)&Segment.GetFirstNode()
430   Записывает в NextNode значение (FLoopNode*)&Node->GetNextNode()
432 Иначе
434   Записывает в Node значение (FLoopNode*)&Segment.GetFirstNode()
435   Записывает в PreviousNode значение (FLoopNode*)&Segment.GetSecondNode()
436   Записывает в NextNode значение (FLoopNode*)&Node->GetPreviousNode()
439 Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
440   Если (bDisplay)
442     Объявляет — F3DDebugSession _(TEXT("Intersecting Segments"));
443     Вызывает Display(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::BlueCurve)
444     Вызывает Display(EGridSpace::UniformScaled, *Node, *NextNode, 0, EVisuProperty::BlueCurve)
445     Вызывает Display(EGridSpace::UniformScaled, IntersectingSegment, 0, EVisuProperty::RedCurve)
446     Вызывает Display(EGridSpace::UniformScaled, *Node, 0, EVisuProperty::RedPoint)
447     Вызывает Wait(false)
451 Объявляет — FSegment2D NextSegment2D(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid));
452 Если (!DoIntersect(NextSegment2D, IntersectingSegment2D))
454   Возвращает false
457 Объявляет — FSegment2D PreviousSegment2D(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid));
459 Объявляет — FVector2d Intersection1 = FindIntersectionOfSegments2D(PreviousSegment2D, IntersectingSegment2D);
460 Объявляет — FVector2d Intersection2 = FindIntersectionOfSegments2D(NextSegment2D, IntersectingSegment2D);
462 Объявляет — double Coordinate;
463 Объявляет — FVector2d ProjectedPoint = ProjectPointOnSegment<FVector2d>(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), Intersection1, Intersection2, Coordinate);
465 Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
466   Если (bDisplay)
468     Объявляет — F3DDebugSession _(TEXT("ProjectedPoint"));
469     Вызывает DisplayPoint(ProjectedPoint, EVisuProperty::RedPoint)
473 Объявляет — FVector2d SegmentTangent = IntersectingSegment2D.Point1 - IntersectingSegment2D.Point0;
474 Вызывает SegmentTangent.Normalize()
475 Объявляет — FVector2d MoveDirection = FVector2d(-SegmentTangent.Y, SegmentTangent.X);
477 Обновляет MoveDirection операцией *= с Tolerances.GeometricTolerance
479 Объявляет — FVector2d NewCoordinate = ProjectedPoint + MoveDirection;
481 Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
482   Если (bDisplay)
484     Объявляет — F3DDebugSession _(TEXT("NewCoordinate"));
485     Вызывает DisplayPoint(NewCoordinate, EVisuProperty::BluePoint)
489 Если ((FVector2d::DistSquared(PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid), NewCoordinate) < Tolerances.SquareGeometricTolerance2) || (FVector2d::DistSquared(NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid), NewCoordinate) < Tolerances.SquareGeometricTolerance2))
492   Если (RemoveNodeOfLoop(*Node))
494     Возвращает true
497 Иначе
499   Вызывает Node->Set2DPoint(EGridSpace::UniformScaled, Grid, NewCoordinate)
500   Объявляет — FIsoSegment* NextSegment = Node->GetSegmentConnectedTo(NextNode);
501   Вызывает LoopSegmentsIntersectionTool.Update(&Segment)
502   Вызывает LoopSegmentsIntersectionTool.Update(NextSegment)
504   Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
505     Если (bDisplay)
507       Объявляет — F3DDebugSession _(TEXT("New position"));
508       Вызывает DisplayPoint(Intersection1, EVisuProperty::RedPoint)
509       Вызывает DisplayPoint(Intersection2, EVisuProperty::RedPoint)
510       Вызывает Display(EGridSpace::UniformScaled, *Node, EVisuProperty::RedPoint)
511       Вызывает Display(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::GreenCurve/*, true*/)
512       Вызывает Display(EGridSpace::UniformScaled, *Node, *NextNode, 0, EVisuProperty::GreenCurve/*, true*/)
513       Вызывает Wait(false)
518 Возвращает true
```

<a id="sym-1275080"></a>

## UE::CADKernel::FLoopCleaner::OffsetSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 521 · function

```
void UE::CADKernel::FLoopCleaner::OffsetSegment(FIsoSegment & Segment,FSegment2D & Segment2D,FSegment2D & IntersectingSegment2D)
```

AST · строки 521–533

```
523 Объявляет — FVector2d SegmentTangent = IntersectingSegment2D.Point1 - IntersectingSegment2D.Point0;
524 Вызывает SegmentTangent.Normalize()
525 Объявляет — FVector2d MoveDirection = FVector2d(-SegmentTangent.Y, SegmentTangent.X);
526 Обновляет MoveDirection операцией *= с Tolerances.GeometricTolerance
528 Объявляет — FVector2d NewPoint0 = Segment2D.Point0 + MoveDirection;
529 Объявляет — FVector2d NewPoint1 = Segment2D.Point1 + MoveDirection;
531 Вызывает Segment.GetFirstNode().Set2DPoint(EGridSpace::UniformScaled, Grid, NewPoint0)
532 Вызывает Segment.GetSecondNode().Set2DPoint(EGridSpace::UniformScaled, Grid, NewPoint1)
```

<a id="sym-1275081"></a>

## UE::CADKernel::FLoopCleaner::OffsetNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 535 · function

```
void UE::CADKernel::FLoopCleaner::OffsetNode(FLoopNode & Node,FSegment2D & IntersectingSegment2D)
```

AST · строки 535–544

```
537 Объявляет — FVector2d SegmentTangent = IntersectingSegment2D.Point1 - IntersectingSegment2D.Point0;
538 Вызывает SegmentTangent.Normalize()
539 Объявляет — FVector2d MoveDirection = FVector2d(-SegmentTangent.Y, SegmentTangent.X);
540 Обновляет MoveDirection операцией *= с Tolerances.GeometricTolerance
542 Объявляет — FVector2d NewPoint = Node.Get2DPoint(EGridSpace::UniformScaled, Grid) + MoveDirection;
543 Вызывает Node.Set2DPoint(EGridSpace::UniformScaled, Grid, NewPoint)
```

<a id="sym-1275082"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionByMovingOutsideSegmentNodeInside

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 546 · function

```
void UE::CADKernel::FLoopCleaner::RemoveIntersectionByMovingOutsideSegmentNodeInside(const FIsoSegment & IntersectingSegment,const FIsoSegment & Segment,bool bIsSameInnerLoop)
```

AST · строки 546–628

```
548 Объявляет — const FIsoNode* Nodes[2][2] = { {nullptr, nullptr}, {nullptr, nullptr} };
549 Записывает в Nodes[0][0] значение &IntersectingSegment.GetFirstNode()
550 Записывает в Nodes[0][1] значение &IntersectingSegment.GetSecondNode()
551 Записывает в Nodes[1][0] значение &Segment.GetFirstNode()
552 Записывает в Nodes[1][1] значение &Segment.GetSecondNode()
554 Объявляет — FVector2d IntersectingPoints[2];
555 Записывает в IntersectingPoints[0] значение IntersectingSegment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid)
556 Записывает в IntersectingPoints[1] значение IntersectingSegment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid)
558 Объявляет — FVector2d SegmentPoints[2];
559 Записывает в SegmentPoints[0] значение Segment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid)
560 Записывает в SegmentPoints[1] значение Segment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid)
562 Объявляет — double SquareLengthIntersectingSegment = FVector2d::DistSquared(IntersectingPoints[0], IntersectingPoints[1]);
563 Объявляет — double SquareLengthSegment = FVector2d::DistSquared(SegmentPoints[0], SegmentPoints[1]);
565 Если (SquareLengthSegment > 10 * SquareLengthIntersectingSegment)
567   Возвращает RemoveIntersectionByMovingOutsideSegmentNodeInside(Segment, const_cast<FIsoSegment&>(IntersectingSegment), bIsSameInnerLoop)
570 Объявляет — bool bFirstNodeIsOutside = false;
571 Объявляет — FVector2d PointToMove = Segment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid);
575 Объявляет — double OrientedSlope = ComputeOrientedSlope(IntersectingPoints[0], IntersectingPoints[1], PointToMove);
576 Если (bIsSameInnerLoop)
578   Обновляет OrientedSlope операцией *= с -1
581 Если (OrientedSlope > 0)
583   Записывает в PointToMove значение Segment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid)
584   Записывает в bFirstNodeIsOutside значение true
588 Ветка препроцессора — #ifdef DEBUG_CLOSED_OUSIDE_POINT
589   Если (bDisplay)
591     Объявляет — F3DDebugSession _(TEXT("Outside Point"));
592     Вызывает DisplayPoint(PointToMove, bFirstNodeIsOutside ? EVisuProperty::GreenPoint : EVisuProperty::YellowPoint)
596 Объявляет — double Coordinate;
597 Объявляет — FVector2d ProjectedPoint = ProjectPointOnSegment<FVector2d>(PointToMove, IntersectingPoints[0], IntersectingPoints[1], Coordinate);
599 Объявляет — FVector2d MoveDirection = IntersectingPoints[1] - IntersectingPoints[0];
600 Вызывает MoveDirection.Normalize()
601 Записывает в MoveDirection значение FVector2d(-MoveDirection.Y, MoveDirection.X)
602 Обновляет MoveDirection операцией *= с bIsSameInnerLoop ? -Tolerances.GeometricTolerance : Tolerances.GeometricTolerance
604 Объявляет — FVector2d NewCoordinate = ProjectedPoint + MoveDirection;
606 Объявляет — FLoopNode& Node = (FLoopNode&) const_cast<FIsoNode&>(!bFirstNodeIsOutside ? Segment.GetSecondNode() : Segment.GetFirstNode());
607 Объявляет — FLoopNode& PreviousNode = Node.GetPreviousNode();
608 Объявляет — FLoopNode& NextNode = Node.GetNextNode();
610 Если ((FVector2d::DistSquared(PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid), NewCoordinate) < Tolerances.SquareGeometricTolerance2) || (FVector2d::DistSquared(NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid), NewCoordinate) < Tolerances.SquareGeometricTolerance2))
613   Вызывает RemoveNodeOfLoop(Node)
614   Завершает вызов без значения
617 Вызывает Node.Set2DPoint(EGridSpace::UniformScaled, Grid, NewCoordinate)
619 Ветка препроцессора — #ifdef DEBUG_CLOSED_OUSIDE_POINT
620   Если (bDisplay)
622     Объявляет — F3DDebugSession _(TEXT("New Segs"));
623     Вызывает DisplayPoint(NewCoordinate, EVisuProperty::BluePoint)
624     Вызывает Display(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::BlueCurve)
625     Вызывает Display(EGridSpace::UniformScaled, IntersectingSegment, 0, EVisuProperty::RedCurve)
```

<a id="sym-1275083"></a>

## UE::CADKernel::FLoopCleaner::FixLoopOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 630 · function

```
void UE::CADKernel::FLoopCleaner::FixLoopOrientation()
```

AST · строки 630–655

```
632 Объявляет — FLoopNode const* const* StartNode = NodesOfLoop.FindByPredicate([](const FLoopNode* Node) { return !Node->IsDelete(); });
633 Если (StartNode == nullptr)
635   Завершает вызов без значения
638 Объявляет — EOrientation Orientation = GetLoopOrientation(*StartNode);
639 Если (Orientation == EOrientation::Back)
641   Ветка препроцессора — #ifdef DEBUG_LOOP_ORIENTATION
642     Объявляет — F3DDebugSession Q(Grid.bDisplay, TEXT("FixLoopOrientation"));
643     Вызывает Grid.DisplayIsoNodes(TEXT("Nodes of loop Before orientation"), EGridSpace::UniformScaled, (const TArray<const FIsoNode*>&) NodesOfLoop, EVisuProperty::BluePoint)
644     Вызывает Grid.DisplayIsoSegments(TEXT("Before orientation"), EGridSpace::UniformScaled, LoopSegments, true, true)
645     Вызывает Wait(false)
648   Вызывает SwapSubLoopOrientation(StartSegmentIndex, NextLoopFirstSegmentIndex)
650   Ветка препроцессора — #ifdef DEBUG_LOOP_ORIENTATION
651     Вызывает Grid.DisplayIsoSegments(TEXT("After orientation"), EGridSpace::UniformScaled, LoopSegments, true, true)
652     Вызывает Wait(false)
```

<a id="sym-1275084"></a>

## UE::CADKernel::FLoopCleaner::FixLoopOrientation::__anon5cd092930202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 632 · function

```
UE::CADKernel::FLoopCleaner::FixLoopOrientation::__anon5cd092930202(const FLoopNode* Node)
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — []
632 Возвращает !Node->IsDelete()
```

<a id="sym-1275085"></a>

## UE::CADKernel::FLoopCleaner::RemoveSelfIntersectionsOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 657 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveSelfIntersectionsOfLoop()
```

AST · строки 657–781

```
659 Объявляет — using namespace LoopCleanerImpl;
662 Цикл — for (int32 IntersectionIndex = Intersections.Num() - 1; IntersectionIndex >= 0; --IntersectionIndex)
664   Объявляет — const TPair<double, double>& Intersection = Intersections[IntersectionIndex];
666   Объявляет — bool bIntersectionKeyIsExtremity = FMath::IsNearlyEqual(Intersection.Key, (int32)(Intersection.Key + 0.5));
667   Объявляет — bool bIntersectionValueIsExtremity = FMath::IsNearlyEqual(Intersection.Value, (int32)(Intersection.Value + 0.5));
669   Если (bIntersectionKeyIsExtremity && bIntersectionValueIsExtremity)
671     Объявляет — FPinchIntersectionContext Context(Intersection);
672     Если (!Fill(Context))
674       Возвращает false
677     Если (IsAPinch(Context))
679       Вызывает DisconnectCoincidentNodes(Context)
680       Вызывает Intersections.RemoveAt(IntersectionIndex)
685 Вызывает Algo::Sort(Intersections, [&](const TPair<double, double>& Intersection1, const TPair<double, double>& Intersection2) { return (Intersection1.Key < Intersection2.Key); })
690 Ветка препроцессора — #ifdef DEBUG_REMOVE_LOOP_INTERSECTIONS
691   Вызывает Grid.DisplayGridPolyline(TEXT("RemoveSelfIntersectionsOfLoop start"), EGridSpace::UniformScaled, NodesOfLoop, true, EVisuProperty::BlueCurve)
692   Вызывает Wait(bDisplay)
695 Цикл — for (int32 IntersectionIndex = 0; IntersectionIndex < Intersections.Num(); )
697   Объявляет — const TPair<double, double>& Intersection = Intersections[IntersectionIndex];
699   Объявляет — FLoopNode* Segment0End = GetNodeAt(NextIndex((int32)Intersection.Key));
700   Объявляет — FLoopNode* Segment1Start = GetNodeAt((int32)Intersection.Value);
702   Если (Segment0End == nullptr || Segment1Start == nullptr)
704     Операция — ++IntersectionIndex
705     Переходит к следующей итерации — continue;
709   Ветка препроцессора — #ifdef DEBUG_REMOVE_LOOP_INTERSECTIONS
710     Объявляет — F3DDebugSession _(bDisplay, TEXT("Intersected Segments"));
711     Если (bDisplay)
713       Вызывает DisplayIntersection(Intersection)
714       Вызывает Wait()
718   Объявляет — bool bIntersectionForward = true;
720   Объявляет — int32 NextIntersectionIndex = IntersectionIndex + 1;
721   Объявляет — int32 IntersectionCount = 1;
722   Цикл — for (; NextIntersectionIndex < Intersections.Num(); ++NextIntersectionIndex)
724     Если (Intersections[NextIntersectionIndex].Value > Intersection.Value)
726       Выходит из ближайшего цикла или switch — break;
728     Операция — ++IntersectionCount
730     Ветка препроцессора — #ifdef DEBUG_REMOVE_LOOP_INTERSECTIONS
731       Вызывает DisplayIntersection(Intersections[NextIntersectionIndex])
735   Если (IntersectionCount == 1)
737     Записывает в NextIntersectionIndex значение IntersectionIndex + 1
738     Если (Intersections.IsValidIndex(NextIntersectionIndex) && Intersections[NextIntersectionIndex].Key <= Intersection.Value)
740       Записывает в bIntersectionForward значение false
741       Операция — ++IntersectionCount
742       Ветка препроцессора — #ifdef DEBUG_REMOVE_LOOP_INTERSECTIONS
743         Вызывает DisplayIntersection(Intersections[NextIntersectionIndex])
750   Если (IntersectionCount == 1)
752     Если (!RemoveIntersection(Intersections[IntersectionIndex]))
754       Возвращает false
756     Операция — IntersectionIndex++
758   Иначе
758     Если (!bIntersectionForward)
760       Если (!RemoveOutgoingLoop(Intersections[IntersectionIndex], Intersections[IntersectionIndex + 1]))
762         Возвращает false
764       Обновляет IntersectionIndex операцией += с 2
766     Иначе
768       Если (!RemoveIntersectionsOfSubLoop(IntersectionIndex, IntersectionCount))
770         Возвращает false
772       Обновляет IntersectionIndex операцией += с IntersectionCount
775   Ветка препроцессора — #ifdef DEBUG_REMOVE_LOOP_INTERSECTIONS
776     Вызывает Grid.DisplayGridPolyline(TEXT("RemoveSelfIntersectionsOfLoop end"), EGridSpace::UniformScaled, NodesOfLoop, true, EVisuProperty::BlueCurve)
780 Возвращает true
```

<a id="sym-1275086"></a>

## UE::CADKernel::FLoopCleaner::RemoveSelfIntersectionsOfLoop::__anon5cd092930302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 686 · function

```
UE::CADKernel::FLoopCleaner::RemoveSelfIntersectionsOfLoop::__anon5cd092930302(const TPair<double, double>& Intersection1, const TPair<double, double>& Intersection2)
```

Лямбда AST · строки 686–688

```
685 Захват лямбды — [&]
687 Возвращает (Intersection1.Key < Intersection2.Key)
```

<a id="sym-1275087"></a>

## UE::CADKernel::FLoopCleaner::RemoveOutgoingLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 783 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveOutgoingLoop(const TPair<double,double> & Intersection,const TPair<double,double> & NextIntersection)
```

AST · строки 783–859

```
785 Объявляет — const TPair<double, double> OutSideLoop(Intersection.Value, NextIntersection.Value);
791 Объявляет — TFunction<FVector2d(double, FLoopNode*, FLoopNode*)> IntersectingPoint = [&](double Coordinate, FLoopNode* Start, FLoopNode* End) -> FVector2d { const FVector2d& StartPoint = Start->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& EndPoint = End->Get2DPoint(EGridSpace::UniformScaled, Grid); int32 StartIndex = (int32)Coordinate; Coordinate -= StartIndex; FVector2d Intersection = PointOnSegment<FVector2d>(StartPoint, EndPoint, Coordinate); //{ // F3DDebugSession _(TEXT("Intersected Point")); // DisplayPoint(StartPoint, EVisuProperty::RedPoint); // DisplayPoint(EndPoint, EVisuProperty::RedPoint); // DisplayPoint(Intersection, EVisuProperty::BluePoint); //} return Intersection; };
810 Объявляет — FLoopNode* TmpNode = GetNodeAt(NextIndex((int32)Intersection.Value));
811 Объявляет — FLoopNode* EndNode = GetNodeAt((int32)NextIntersection.Value);
812 Если (TmpNode == nullptr || EndNode == nullptr)
814   Возвращает false
817 Объявляет — FLoopNode* StartNode = GetPrevious(TmpNode);
818 Объявляет — FVector2d FirstIntersection = IntersectingPoint(Intersection.Value, StartNode, TmpNode);
820 Записывает в TmpNode значение GetNext(EndNode)
821 Объявляет — FVector2d SecondIntersection = IntersectingPoint(NextIntersection.Value, EndNode, TmpNode);
823 Объявляет — FVector2d MiddlePoint = (FirstIntersection + SecondIntersection) * 0.5;
825 Записывает в TmpNode значение GetNext(StartNode)
826 Цикл с условием — while (TmpNode && (TmpNode != EndNode) && !TmpNode->IsDelete())
828   Если (!RemoveNodeOfLoop(*TmpNode))
830     Возвращает false
832   Записывает в TmpNode значение GetNext(StartNode)
835 Объявляет — FVector2d MoveDirection = SecondIntersection - FirstIntersection;
836 Объявляет — double Length = MoveDirection.Length();
837 Если (FMath::IsNearlyZero(Length))
839   Объявляет — FLoopNode* StartSegment = GetNodeAt((int32)Intersection.Key);
840   Если (StartSegment == nullptr)
842     Возвращает false
844   Записывает в MoveDirection значение GetNext(StartSegment)->Get2DPoint(EGridSpace::UniformScaled, Grid) - StartSegment->Get2DPoint(EGridSpace::UniformScaled, Grid)
845   Записывает в Length значение MoveDirection.Length()
848 Обновляет MoveDirection операцией /= с Length
849 Записывает в MoveDirection значение FVector2d(-MoveDirection.Y, MoveDirection.X)
850 Обновляет MoveDirection операцией *= с Tolerances.GeometricTolerance
851 Обновляет MiddlePoint операцией += с MoveDirection
853 Если (!EndNode->IsDelete())
855   Вызывает EndNode->Set2DPoint(EGridSpace::UniformScaled, Grid, MiddlePoint)
858 Возвращает true
```

<a id="sym-1275088"></a>

## UE::CADKernel::FLoopCleaner::RemoveOutgoingLoop::__anon5cd092930402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 792 · function

```
FVector2d UE::CADKernel::FLoopCleaner::RemoveOutgoingLoop::__anon5cd092930402(double Coordinate, FLoopNode* Start, FLoopNode* End)
```

Лямбда AST · строки 792–808

```
791 Захват лямбды — [&]
793 Объявляет — const FVector2d& StartPoint = Start->Get2DPoint(EGridSpace::UniformScaled, Grid);
794 Объявляет — const FVector2d& EndPoint = End->Get2DPoint(EGridSpace::UniformScaled, Grid);
796 Объявляет — int32 StartIndex = (int32)Coordinate;
797 Обновляет Coordinate операцией -= с StartIndex
798 Объявляет — FVector2d Intersection = PointOnSegment<FVector2d>(StartPoint, EndPoint, Coordinate);
807 Возвращает Intersection
```

<a id="sym-1275089"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 861 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop(int32 IntersectionIndex,int32 IntersectionCount)
```

AST · строки 861–1121

```
863 Объявляет — using namespace LoopCleanerImpl;
865 Объявляет — TFunction<void(FLoopNode*, const FVector2d&, FVector2d&)> MoveNodeToProjection = [&](FLoopNode* NodeToProject, const FVector2d& PointToProject, FVector2d& ProjectedPoint) { FVector2d MoveDirection = ProjectedPoint - PointToProject; MoveDirection.Normalize(); MoveDirection *= Tolerances.GeometricTolerance; ProjectedPoint += MoveDirection; NodeToProject->Set2DPoint(EGridSpace::UniformScaled, Grid, ProjectedPoint); };
874 Объявляет — TFunction<void(FLoopNode*, const FVector2d&, const FVector2d&)> ProjectNodeOnSegment = [&](FLoopNode* NodeToProject, const FVector2d& Point0, const FVector2d& Point1) { const FVector2d& PointToProject = NodeToProject->Get2DPoint(EGridSpace::UniformScaled, Grid); FVector2d ProjectedPoint; double Coordinate; ProjectedPoint = ProjectPointOnSegment<FVector2d>(PointToProject, Point0, Point1, Coordinate); MoveNodeToProjection(NodeToProject, PointToProject, ProjectedPoint); };
885 Объявляет — TFunction<bool(const int32, const int32, const int32)> ProjectNodesOnSegment = [&](const int32 StartIndex, const int32 EndIndex, const int32 SegmnentEndIndex) -> bool { FLoopNode* Node = GetNodeAt(StartIndex); FLoopNode* StopNode = GetNodeAt(EndIndex); FLoopNode* EndSegment = GetNodeAt(SegmnentEndIndex); if (Node == nullptr || StopNode == nullptr || EndSegment == nullptr) { return false; } StopNode = GetNext(StopNode); FLoopNode* StartSegment = GetPrevious(EndSegment); const FVector2d& EndPoint = EndSegment->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& StartPoint = StartSegment->Get2DPoint(EGridSpace::UniformScaled, Grid); for (; Node != StopNode; Node = GetNext(Node)) { ProjectNodeOnSegment(Node, StartPoint, EndPoint); } for (Node = GetNodeAt(StartIndex); Node != StopNode; ) { if (Node == nullptr) { return false; } FLoopNode* NodeToProcess = Node; Node = GetNext(Node); if (Node == nullptr || Node->IsDelete()) { return false; } CheckAndRemovePick(NodeToProcess->GetPreviousNode().Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProcess->Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProcess->GetNextNode().Get2DPoint(EGridSpace::UniformScaled, Grid), *NodeToProcess); } return true; };
924 Объявляет — TFunction<void(FLoopNode*, FLoopNode*)> MoveNodeBehindOther = [&](FLoopNode* NodeToMove, FLoopNode* Node1Side1) { FLoopNode* Node0Side1 = GetPrevious(Node1Side1); const FVector2d& Point0 = Node0Side1->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& Point1 = Node1Side1->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& PointToMove = NodeToMove->Get2DPoint(EGridSpace::UniformScaled, Grid); FVector2d MoveDirection = Point1 - Point0; MoveDirection.Normalize(); MoveDirection = FVector2d(-MoveDirection.Y, MoveDirection.X); MoveDirection *= Tolerances.GeometricTolerance; FVector2d NewCoordinate = Point1 + MoveDirection; NodeToMove->Set2DPoint(EGridSpace::UniformScaled, Grid, NewCoordinate); };
941 Цикл — for (int32 Index = IntersectionCount - 1; Index >= 0; --Index)
943   Объявляет — int32 SecondIntersectionIndex = IntersectionIndex + Index;
945   Ветка препроцессора — #ifdef DEBUG_REMOVE_INTERSECTIONS
946     Вызывает Grid.DisplayGridPolyline(FString::Printf(TEXT("RemoveIntersectionsOfSubLoop Step %d"), Index), EGridSpace::UniformScaled, NodesOfLoop, true)
947     Вызывает Grid.DisplayNodes(TEXT("RemoveIntersectionsOfSubLoop Nodes"), EGridSpace::UniformScaled, (TArray<const FIsoNode*>) NodesOfLoop, EVisuProperty::BluePoint)
951   Если (Index > 0)
953     Ветка препроцессора — #ifdef DEBUG_REMOVE_INTERSECTIONS
954       Вызывает DisplayIntersection(Intersections[SecondIntersectionIndex])
955       Вызывает DisplayIntersection(Intersections[SecondIntersectionIndex - 1])
958     Объявляет — const TPair<double, double>& SecondIntersection = Intersections[SecondIntersectionIndex];
959     Объявляет — const TPair<double, double>& FirstIntersection = Intersections[SecondIntersectionIndex - 1];
961     Объявляет — int32 Side0NodeCount = (int32)SecondIntersection.Key - (int32)FirstIntersection.Key;
962     Объявляет — int32 Side1NodeCount = (int32)FirstIntersection.Value - (int32)SecondIntersection.Value;
964     Объявляет — int32 IndexSide0 = NextIndex((int32)FirstIntersection.Key);
965     Объявляет — int32 IndexSide1 = NextIndex((int32)SecondIntersection.Value);
967     Если (Side0NodeCount == 0)
969       Если (!ProjectNodesOnSegment(IndexSide1, FitNodeIndex((int32)FirstIntersection.Value), IndexSide0))
971         Возвращает false
974     Иначе
974       Если (Side1NodeCount == 0)
976         Если (!ProjectNodesOnSegment(IndexSide0, FitNodeIndex((int32)SecondIntersection.Key), IndexSide1))
978           Возвращает false
981       Иначе
981         Если (Side0NodeCount == 1 && Side1NodeCount == 1)
983           Объявляет — FLoopNode* NodeSide0 = GetNodeAt(IndexSide0);
984           Объявляет — FLoopNode* NodeSide1 = GetNodeAt(IndexSide1);
985           Если (NodeSide0 == nullptr || NodeSide1 == nullptr)
987             Возвращает false
991           Объявляет — double SlopeSide0 = ComputeUnorientedSlope(GetPrevious(NodeSide0)->Get2DPoint(EGridSpace::UniformScaled, Grid), NodeSide0->Get2DPoint(EGridSpace::UniformScaled, Grid), GetNext(NodeSide0)->Get2DPoint(EGridSpace::UniformScaled, Grid));
992           Объявляет — double SlopeSide1 = ComputeUnorientedSlope(GetPrevious(NodeSide1)->Get2DPoint(EGridSpace::UniformScaled, Grid), NodeSide1->Get2DPoint(EGridSpace::UniformScaled, Grid), GetNext(NodeSide1)->Get2DPoint(EGridSpace::UniformScaled, Grid));
994           Если (SlopeSide0 < SlopeSide1)
996             Вызывает MoveNodeBehindOther(NodeSide1, NodeSide0)
998           Иначе
1000             Вызывает MoveNodeBehindOther(NodeSide0, NodeSide1)
1003         Иначе
1005           Объявляет — FLoopSection IntersectingSection;
1006           Записывает в IntersectingSection.Key значение GetNodeAt(IndexSide0)
1007           Записывает в IntersectingSection.Value значение GetNodeAt((int32)SecondIntersection.Key)
1008           Если (IntersectingSection.Key == nullptr || IntersectingSection.Value == nullptr)
1010             Возвращает false
1013           Записывает в IntersectingSection.Key значение GetPrevious(IntersectingSection.Key)
1014           Записывает в IntersectingSection.Value значение GetNext(IntersectingSection.Value)
1015           Если (IntersectingSection.Key == nullptr || IntersectingSection.Key->IsDelete() || IntersectingSection.Value == nullptr || IntersectingSection.Value->IsDelete())
1017             Возвращает false
1020           Объявляет — FLoopSection OppositeSection;
1021           Записывает в OppositeSection.Key значение GetNodeAt(IndexSide1)
1022           Записывает в OppositeSection.Value значение GetNodeAt((int32)FirstIntersection.Value)
1023           Если (OppositeSection.Key == nullptr || OppositeSection.Value == nullptr)
1025             Возвращает false
1028           Записывает в OppositeSection.Key значение GetPrevious(OppositeSection.Key)
1029           Записывает в OppositeSection.Value значение GetNext(OppositeSection.Value)
1031           Если (OppositeSection.Key == nullptr || OppositeSection.Key->IsDelete() || OppositeSection.Value == nullptr || OppositeSection.Value->IsDelete())
1033             Возвращает false
1036           Объявляет — int32 IntersectingSectionCount = (int32)FirstIntersection.Value - IndexSide1;
1037           Объявляет — int32 OppositeSectionCount = (int32)SecondIntersection.Key - IndexSide0;
1038           Если (OppositeSectionCount < IntersectingSectionCount)
1040             Вызывает Swap(IntersectingSection, OppositeSection)
1043           Если (!MoveIntersectingSectionBehindOppositeSection(IntersectingSection, OppositeSection))
1045             Возвращает false
1048           Ветка препроцессора — #ifdef DEBUG_REMOVE_INTERSECTIONS
1049             Вызывает Grid.DisplayGridPolyline(TEXT("RemoveIntersectionsOfSubLoop start"), EGridSpace::UniformScaled, NodesOfLoop, true)
1055           Вызывает LoopSegmentsIntersectionTool.Empty(NodesOfLoopCount)
1056           Цикл — for (FLoopNode* Node = IntersectingSection.Key; Node != IntersectingSection.Value; Node = GetNext(Node))
1058             Если (Node->IsDelete())
1061               Возвращает false
1064             Объявляет — FIsoSegment* Segment = Node->GetSegmentConnectedTo(GetNext(Node));
1065             Если (!Segment)
1068               Возвращает false
1071             Вызывает LoopSegmentsIntersectionTool.AddSegment(*Segment)
1075           Цикл — for (FLoopNode* Node = OppositeSection.Key; Node != OppositeSection.Value; Node = GetNext(Node))
1077             Если (Node->IsDelete() || OppositeSection.Value->IsDelete())
1080               Возвращает false
1083             Если (const FIsoSegment* Intersection = LoopSegmentsIntersectionTool.FindIntersectingSegment(*Node, *GetNext(Node)))
1085               Вызывает MoveNodeBehindSegment(*Intersection, *GetNext(Node))
1089           Ветка препроцессора — #ifdef DEBUG_REMOVE_INTERSECTIONS
1090             Вызывает Grid.DisplayGridPolyline(TEXT("RemoveIntersectionsOfSubLoop second step"), EGridSpace::UniformScaled, NodesOfLoop, true)
1094           Цикл — for (FLoopNode* Node = OppositeSection.Key; Node != OppositeSection.Value;)
1096             Объявляет — FLoopNode* NodeToProceed = Node;
1097             Записывает в Node значение GetNext(Node)
1098             Если (CheckAndRemovePick(NodeToProceed->GetPreviousNode().Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProceed->Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProceed->GetNextNode().Get2DPoint(EGridSpace::UniformScaled, Grid), *NodeToProceed))
1100               Записывает в Node значение GetPrevious(Node)
1104           Ветка препроцессора — #ifdef DEBUG_REMOVE_INTERSECTIONS
1105             Вызывает Grid.DisplayGridPolyline(TEXT("RemoveIntersectionsOfSubLoop after remove pick"), EGridSpace::UniformScaled, NodesOfLoop, true)
1106             Вызывает Wait(bDisplay)
1109     Операция — --Index
1111   Иначе
1113     Если (!RemoveIntersection(Intersections[IntersectionIndex]))
1115       Возвращает false
1120 Возвращает true
```

<a id="sym-1275090"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 866 · function

```
UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930502(FLoopNode* NodeToProject, const FVector2d& PointToProject, FVector2d& ProjectedPoint)
```

Лямбда AST · строки 866–872

```
865 Захват лямбды — [&]
867 Объявляет — FVector2d MoveDirection = ProjectedPoint - PointToProject;
868 Вызывает MoveDirection.Normalize()
869 Обновляет MoveDirection операцией *= с Tolerances.GeometricTolerance
870 Обновляет ProjectedPoint операцией += с MoveDirection
871 Вызывает NodeToProject->Set2DPoint(EGridSpace::UniformScaled, Grid, ProjectedPoint)
```

<a id="sym-1275091"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 875 · function

```
UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930602(FLoopNode* NodeToProject, const FVector2d& Point0, const FVector2d& Point1)
```

Лямбда AST · строки 875–883

```
874 Захват лямбды — [&]
876 Объявляет — const FVector2d& PointToProject = NodeToProject->Get2DPoint(EGridSpace::UniformScaled, Grid);
878 Объявляет — FVector2d ProjectedPoint;
879 Объявляет — double Coordinate;
880 Записывает в ProjectedPoint значение ProjectPointOnSegment<FVector2d>(PointToProject, Point0, Point1, Coordinate)
882 Вызывает MoveNodeToProjection(NodeToProject, PointToProject, ProjectedPoint)
```

<a id="sym-1275092"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 886 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930702(const int32 StartIndex, const int32 EndIndex, const int32 SegmnentEndIndex)
```

Лямбда AST · строки 886–922

```
885 Захват лямбды — [&]
887 Объявляет — FLoopNode* Node = GetNodeAt(StartIndex);
888 Объявляет — FLoopNode* StopNode = GetNodeAt(EndIndex);
889 Объявляет — FLoopNode* EndSegment = GetNodeAt(SegmnentEndIndex);
890 Если (Node == nullptr || StopNode == nullptr || EndSegment == nullptr)
892   Возвращает false
895 Записывает в StopNode значение GetNext(StopNode)
896 Объявляет — FLoopNode* StartSegment = GetPrevious(EndSegment);
898 Объявляет — const FVector2d& EndPoint = EndSegment->Get2DPoint(EGridSpace::UniformScaled, Grid);
899 Объявляет — const FVector2d& StartPoint = StartSegment->Get2DPoint(EGridSpace::UniformScaled, Grid);
901 Цикл — for (; Node != StopNode; Node = GetNext(Node))
903   Вызывает ProjectNodeOnSegment(Node, StartPoint, EndPoint)
906 Цикл — for (Node = GetNodeAt(StartIndex); Node != StopNode; )
908   Если (Node == nullptr)
910     Возвращает false
913   Объявляет — FLoopNode* NodeToProcess = Node;
914   Записывает в Node значение GetNext(Node)
915   Если (Node == nullptr || Node->IsDelete())
917     Возвращает false
919   Вызывает CheckAndRemovePick(NodeToProcess->GetPreviousNode().Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProcess->Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProcess->GetNextNode().Get2DPoint(EGridSpace::UniformScaled, Grid), *NodeToProcess)
921 Возвращает true
```

<a id="sym-1275093"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 925 · function

```
UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop::__anon5cd092930802(FLoopNode* NodeToMove, FLoopNode* Node1Side1)
```

Лямбда AST · строки 925–939

```
924 Захват лямбды — [&]
926 Объявляет — FLoopNode* Node0Side1 = GetPrevious(Node1Side1);
927 Объявляет — const FVector2d& Point0 = Node0Side1->Get2DPoint(EGridSpace::UniformScaled, Grid);
928 Объявляет — const FVector2d& Point1 = Node1Side1->Get2DPoint(EGridSpace::UniformScaled, Grid);
930 Объявляет — const FVector2d& PointToMove = NodeToMove->Get2DPoint(EGridSpace::UniformScaled, Grid);
932 Объявляет — FVector2d MoveDirection = Point1 - Point0;
933 Вызывает MoveDirection.Normalize()
934 Записывает в MoveDirection значение FVector2d(-MoveDirection.Y, MoveDirection.X)
935 Обновляет MoveDirection операцией *= с Tolerances.GeometricTolerance
937 Объявляет — FVector2d NewCoordinate = Point1 + MoveDirection;
938 Вызывает NodeToMove->Set2DPoint(EGridSpace::UniformScaled, Grid, NewCoordinate)
```

<a id="sym-1275094"></a>

## UE::CADKernel::FLoopCleaner::RemovePickOrCoincidenceBetween

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1123 · function

```
bool UE::CADKernel::FLoopCleaner::RemovePickOrCoincidenceBetween(FLoopNode * StartNode,FLoopNode * StopNode)
```

AST · строки 1123–1149

```
1125 Если (StartNode->IsDelete() || StopNode->IsDelete())
1128   Возвращает false
1131 Цикл — for (FLoopNode* Node = StartNode; Node != StopNode; )
1133   Объявляет — FLoopNode* NodeToBeProcessed = Node;
1134   Записывает в Node значение GetNext(Node)
1135   Если (Node == nullptr || Node->IsDelete())
1137     Возвращает false
1140   Объявляет — const FVector2d& PreviousPoint = NodeToBeProcessed->GetPreviousNode().Get2DPoint(EGridSpace::UniformScaled, Grid);
1141   Объявляет — const FVector2d& PointToBeProcessed = NodeToBeProcessed->Get2DPoint(EGridSpace::UniformScaled, Grid);
1142   Если (CheckAndRemovePick(PreviousPoint, NodeToBeProcessed->Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToBeProcessed->GetNextNode().Get2DPoint(EGridSpace::UniformScaled, Grid), *NodeToBeProcessed) || CheckAndRemoveCoincidence(PreviousPoint, PointToBeProcessed, *NodeToBeProcessed))
1145     Записывает в Node значение GetPrevious(Node)
1148 Возвращает true
```

<a id="sym-1275095"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1151 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveIntersection(TPair<double,double> & Intersection)
```

AST · строки 1151–1237

```
1153 Объявляет — int32 SubLoopSegmentCount = (int32)Intersection.Value - (int32)Intersection.Key;
1154 Объявляет — const int32 OtherSubLoopSegmentCount = NodesOfLoopCount - (int32)Intersection.Value + (int32)Intersection.Key;
1156 Объявляет — bool bIntersectionKeyIsExtremity = FMath::IsNearlyEqual(Intersection.Key, (int32)(Intersection.Key + 0.5));
1157 Объявляет — bool bIntersectionValueIsExtremity = FMath::IsNearlyEqual(Intersection.Value, (int32)(Intersection.Value + 0.5));
1159 Если (bIntersectionKeyIsExtremity && bIntersectionValueIsExtremity)
1161   Объявляет — LoopCleanerImpl::FPinchIntersectionContext Context(Intersection);
1162   Если (!Fill(Context))
1164     Возвращает false
1167   Если (IsAPinch(Context))
1169     Возвращает DisconnectCoincidentNodes(Context)
1171   Иначе
1173     Возвращает DisconnectCrossingSegments(Context)
1186 Если (OtherSubLoopSegmentCount < SubLoopSegmentCount)
1188   Вызывает Swap(Intersection.Value, Intersection.Key)
1189   Записывает в SubLoopSegmentCount значение OtherSubLoopSegmentCount
1192 Ветка препроцессора — #ifdef DEBUG_REMOVE_UNIQUE_INTERSECTION
1193   Вызывает Grid.DisplayGridPolyline(TEXT("RemoveIntersection start"), EGridSpace::UniformScaled, NodesOfLoop, true)
1194   Вызывает Wait(bDisplay)
1197 Выбор ветви — switch (SubLoopSegmentCount)
1199   Ветка 0
1200     Вызывает ensureCADKernel(false)
1201     Выходит из ближайшего цикла или switch — break;
1203   Ветка 1
1204   Ветка 2
1206     Если (!RemoveOuterNode(Intersection))
1208       Возвращает false
1210     Выходит из ближайшего цикла или switch — break;
1212   Ветка 3
1218     Если (!SwapNodes(Intersection))
1220       Возвращает false
1222     Выходит из ближайшего цикла или switch — break;
1224   Ветка default
1225     Если (!TryToSwapSegmentsOrRemoveLoop(Intersection))
1227       Возвращает false
1229     Выходит из ближайшего цикла или switch — break;
1232 Ветка препроцессора — #ifdef DEBUG_REMOVE_UNIQUE_INTERSECTION
1233   Вызывает Grid.DisplayGridPolyline(TEXT("RemoveIntersection end"), EGridSpace::UniformScaled, NodesOfLoop, true)
1234   Вызывает Wait(bDisplay)
1236 Возвращает true
```

<a id="sym-1275096"></a>

## UE::CADKernel::FLoopCleaner::MoveIntersectingSectionBehindOppositeSection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1239 · function

```
bool UE::CADKernel::FLoopCleaner::MoveIntersectingSectionBehindOppositeSection(LoopCleanerImpl::FLoopSection IntersectingSection,LoopCleanerImpl::FLoopSection OppositeSection)
```

AST · строки 1239–1312

```
1241 Объявляет — using namespace LoopCleanerImpl;
1243 Объявляет — FLoopNode* FirstNodeIntersectingSection = IntersectingSection.Key;
1244 Объявляет — FLoopNode* LastNodeIntersectingSection = IntersectingSection.Value;
1246 Объявляет — FLoopNode* FirstNodeOppositeSection = OppositeSection.Key;
1247 Объявляет — FLoopNode* LastNodeOppositeSection = OppositeSection.Value;
1249 Объявляет — int32 OppositeSectionCount = 1;
1250 Цикл — for (FLoopNode* SegmentNode = FirstNodeOppositeSection; SegmentNode != LastNodeOppositeSection; SegmentNode = GetNext(SegmentNode), ++OppositeSectionCount)
1250   Операция — ;
1252 Объявляет — TArray<const FVector2d*> OppositeSectionPoint;
1253 Вызывает OppositeSectionPoint.Reserve(OppositeSectionCount)
1255 Цикл — for (FLoopNode* SegmentNode = FirstNodeOppositeSection; SegmentNode != LastNodeOppositeSection; SegmentNode = GetNext(SegmentNode))
1257   Вызывает OppositeSectionPoint.Add(&SegmentNode->Get2DPoint(EGridSpace::UniformScaled, Grid))
1259 Вызывает OppositeSectionPoint.Add(&LastNodeOppositeSection->Get2DPoint(EGridSpace::UniformScaled, Grid))
1261 Ветка препроцессора — #ifdef DEBUG_MOVE_INTERSECTING_SECTION_BEHIND_OPPOSITE_SECTION
1263   Объявляет — F3DDebugSession _(TEXT("IntersectingSection"));
1264   Цикл — for (FLoopNode* Node = FirstNodeIntersectingSection; Node != GetNext(LastNodeIntersectingSection); Node = GetNext(Node))
1266     Вызывает DisplayPoint(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), EVisuProperty::PurplePoint)
1270   Объявляет — F3DDebugSession _(TEXT("OppositeSection"));
1271   Цикл — for (FLoopNode* Node = FirstNodeOppositeSection; Node != GetNext(LastNodeOppositeSection); Node = GetNext(Node))
1273     Вызывает DisplayPoint(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), EVisuProperty::YellowPoint)
1275   Вызывает Wait()
1279 Объявляет — double Coordinate;
1280 Объявляет — FLoopNode* NextNode = nullptr;
1281 Цикл — for (FLoopNode* Node = GetNext(FirstNodeIntersectingSection); Node != LastNodeIntersectingSection;)
1283   Объявляет — FLoopNode* NodeToBeProcessed = Node;
1284   Записывает в Node значение GetNext(Node)
1286   Объявляет — FVector2d CandiatePosition;
1287   Объявляет — double MinSquareDistance = HUGE_VALUE;
1288   Объявляет — FVector2d PointToProject = NodeToBeProcessed->Get2DPoint(EGridSpace::UniformScaled, Grid);
1289   Цикл — for (int32 Index = 1; Index < OppositeSectionCount; ++Index)
1291     Объявляет — FVector2d ProjectedPoint = ProjectPointOnSegment<FVector2d>(PointToProject, *OppositeSectionPoint[Index - 1], *OppositeSectionPoint[Index], Coordinate);
1292     Объявляет — double SquareDistance = FVector2d::DistSquared(PointToProject, ProjectedPoint);
1293     Если (SquareDistance < MinSquareDistance)
1295       Записывает в MinSquareDistance значение SquareDistance
1296       Записывает в CandiatePosition значение ProjectedPoint
1299   Вызывает MoveNode(*NodeToBeProcessed, CandiatePosition)
1302 Цикл — for (FLoopNode* Node = GetNext(FirstNodeIntersectingSection); Node != LastNodeIntersectingSection; )
1304   Объявляет — FLoopNode* NodeToProceed = Node;
1305   Записывает в Node значение GetNext(Node)
1306   Если (CheckAndRemovePick(NodeToProceed->GetPreviousNode().Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProceed->Get2DPoint(EGridSpace::UniformScaled, Grid), NodeToProceed->GetNextNode().Get2DPoint(EGridSpace::UniformScaled, Grid), *NodeToProceed))
1308     Записывает в Node значение GetPrevious(Node)
1311 Возвращает true
```

<a id="sym-1275097"></a>

## UE::CADKernel::FLoopCleaner::MoveNodeBehindSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1314 · function

```
void UE::CADKernel::FLoopCleaner::MoveNodeBehindSegment(const FIsoSegment & IntersectingSegment,FLoopNode & NodeToMove)
```

AST · строки 1314–1338

```
1316 Объявляет — const FIsoNode* Nodes[2] = { nullptr, nullptr };
1317 Записывает в Nodes[0] значение &IntersectingSegment.GetFirstNode()
1318 Записывает в Nodes[1] значение &IntersectingSegment.GetSecondNode()
1320 Объявляет — FVector2d IntersectingPoints[2];
1321 Записывает в IntersectingPoints[0] значение IntersectingSegment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid)
1322 Записывает в IntersectingPoints[1] значение IntersectingSegment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid)
1324 Объявляет — bool bEndNodeIsOutside = true;
1325 Объявляет — FVector2d PointToMove = NodeToMove.Get2DPoint(EGridSpace::UniformScaled, Grid);
1327 Ветка препроцессора — #ifdef DEBUG_CLOSED_OUSIDE_POINT
1328   Если (bDisplay)
1330     Объявляет — F3DDebugSession _(TEXT("Outside Point"));
1331     Вызывает DisplayPoint(PointToMove, bEndNodeIsOutside ? EVisuProperty::GreenPoint : EVisuProperty::YellowPoint)
1335 Объявляет — double Coordinate;
1336 Объявляет — FVector2d ProjectedPoint = ProjectPointOnSegment<FVector2d>(PointToMove, IntersectingPoints[0], IntersectingPoints[1], Coordinate);
1337 Вызывает MoveNode(NodeToMove, ProjectedPoint)
```

<a id="sym-1275098"></a>

## UE::CADKernel::FLoopCleaner::Fill

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1340 · function

```
bool UE::CADKernel::FLoopCleaner::Fill(LoopCleanerImpl::FPinchIntersectionContext & Context)
```

AST · строки 1340–1374

```
1342 Объявляет — TFunction<bool(int32, const int32)> FillData = [&](int32 Index, const int32 Side) -> bool { Context.Points[Side].SetNum(3); Context.Nodes[Side][1] = GetNodeAt(Index); if (Context.Nodes[Side][1] == nullptr) { return false; } Context.Nodes[Side][0] = &Context.Nodes[Side][1]->GetPreviousNode(); Context.Nodes[Side][2] = &Context.Nodes[Side][1]->GetNextNode(); if (Context.Nodes[Side][0] == nullptr || Context.Nodes[Side][0]->IsDelete() || Context.Nodes[Side][2] == nullptr || Context.Nodes[Side][2]->IsDelete()) { return false; } Context.Points[Side][0] = &Context.Nodes[Side][0]->Get2DPoint(EGridSpace::UniformScaled, Grid); Context.Points[Side][1] = &Context.Nodes[Side][1]->Get2DPoint(EGridSpace::UniformScaled, Grid); Context.Points[Side][2] = &Context.Nodes[Side][2]->Get2DPoint(EGridSpace::UniformScaled, Grid); return true; };
1364 Если (!FillData((int32)(Context.Intersection.Key + 0.5), 0))
1366   Возвращает false
1369 Если (!FillData((int32)(Context.Intersection.Value + 0.5), 1))
1371   Возвращает false
1373 Возвращает true
```

<a id="sym-1275099"></a>

## UE::CADKernel::FLoopCleaner::Fill::__anon5cd092930902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1343 · function

```
bool UE::CADKernel::FLoopCleaner::Fill::__anon5cd092930902(int32 Index, const int32 Side)
```

Лямбда AST · строки 1343–1362

```
1342 Захват лямбды — [&]
1344 Вызывает Context.Points[Side].SetNum(3)
1345 Записывает в Context.Nodes[Side][1] значение GetNodeAt(Index)
1346 Если (Context.Nodes[Side][1] == nullptr)
1348   Возвращает false
1351 Записывает в Context.Nodes[Side][0] значение &Context.Nodes[Side][1]->GetPreviousNode()
1352 Записывает в Context.Nodes[Side][2] значение &Context.Nodes[Side][1]->GetNextNode()
1353 Если (Context.Nodes[Side][0] == nullptr || Context.Nodes[Side][0]->IsDelete() || Context.Nodes[Side][2] == nullptr || Context.Nodes[Side][2]->IsDelete())
1355   Возвращает false
1358 Записывает в Context.Points[Side][0] значение &Context.Nodes[Side][0]->Get2DPoint(EGridSpace::UniformScaled, Grid)
1359 Записывает в Context.Points[Side][1] значение &Context.Nodes[Side][1]->Get2DPoint(EGridSpace::UniformScaled, Grid)
1360 Записывает в Context.Points[Side][2] значение &Context.Nodes[Side][2]->Get2DPoint(EGridSpace::UniformScaled, Grid)
1361 Возвращает true
```

<a id="sym-1275100"></a>

## UE::CADKernel::FLoopCleaner::IsAPinch

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1376 · function

```
bool UE::CADKernel::FLoopCleaner::IsAPinch(const LoopCleanerImpl::FPinchIntersectionContext & Context) const
```

Возвращает результат ArePointsInsideSectorABC с аргументами *Context.Points[0][2], *Context.Points[0][1], *Context.Points[0][0], Context.Points[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1376–1379

```
1378 Возвращает ArePointsInsideSectorABC(*Context.Points[0][2], *Context.Points[0][1], *Context.Points[0][0], Context.Points[1])
```

<a id="sym-1275101"></a>

## UE::CADKernel::FLoopCleaner::DisconnectCoincidentNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1381 · function

```
bool UE::CADKernel::FLoopCleaner::DisconnectCoincidentNodes(const LoopCleanerImpl::FPinchIntersectionContext & Context)
```

AST · строки 1381–1413

```
1383 Объявляет — double Slope00 = ComputeSlope(*Context.Points[0][1], *Context.Points[0][0]);
1384 Объявляет — double Slope02 = ComputeSlope(*Context.Points[0][1], *Context.Points[0][2]);
1385 Объявляет — double Slope10 = ComputeSlope(*Context.Points[1][1], *Context.Points[1][0]);
1386 Объявляет — double Slope12 = ComputeSlope(*Context.Points[1][1], *Context.Points[1][2]);
1388 Объявляет — double MediumSlope0 = TransformIntoPositiveSlope((Slope00 + Slope02) * 0.5);
1389 Объявляет — double MediumSlope1 = TransformIntoPositiveSlope((Slope10 + Slope12) * 0.5);
1392 Объявляет — constexpr double ScaleFactor = 30.;
1393 Объявляет — const double Scale = Tolerances.GeometricTolerance * ScaleFactor;
1394 Объявляет — FVector2d P1 = SlopeToVector(MediumSlope1).GetSafeNormal() * Scale;
1395 Объявляет — FVector2d P0 = SlopeToVector(MediumSlope0).GetSafeNormal() * Scale;
1397 Обновляет P0 операцией += с *Context.Points[0][1]
1398 Обновляет P1 операцией += с *Context.Points[1][1]
1400 Вызывает Context.Nodes[0][1]->Set2DPoint(EGridSpace::UniformScaled, Grid, P0)
1401 Вызывает Context.Nodes[1][1]->Set2DPoint(EGridSpace::UniformScaled, Grid, P1)
1403 Ветка препроцессора — #ifdef DEBUG_DISCONNECT_COINCIDENT_NODES
1404   Объявляет — F3DDebugSession _(TEXT("DisconnectCoincidentNodes"));
1405   Вызывает DisplaySegment(*Context.Points[0][1], P0, 0, EVisuProperty::BlueCurve)
1406   Вызывает DisplaySegment(*Context.Points[1][1], P1, 0, EVisuProperty::RedCurve)
1407   Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Context.Nodes[0][1], 0, EVisuProperty::BluePoint)
1408   Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Context.Nodes[1][1], 0, EVisuProperty::RedPoint)
1409   Вызывает Wait()
1412 Возвращает true
```

<a id="sym-1275102"></a>

## UE::CADKernel::FLoopCleaner::DisconnectCrossingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1426 · function

```
bool UE::CADKernel::FLoopCleaner::DisconnectCrossingSegments(LoopCleanerImpl::FPinchIntersectionContext & Context)
```

AST · строки 1426–1494

```
1429 Ветка препроцессора — #ifdef DEBUG_DISCONNECT_CROSSING_SEGMENTS
1431   Объявляет — F3DDebugSession C(bDisplay, TEXT("DisconnectCrossingSegments"));
1432   Если (bDisplay)
1434     Вызывает Grid.DisplayIsoSegments(TEXT("Loops Orientation"), EGridSpace::UniformScaled, LoopSegments, false, true, EVisuProperty::BlueCurve)
1435     Вызывает Wait()
1440 Объявляет — FIsoSegment* Segment01_02 = Context.Nodes[0][1]->GetSegmentConnectedTo(Context.Nodes[0][2]);
1441 Объявляет — FIsoSegment* Segment10_11 = Context.Nodes[1][0]->GetSegmentConnectedTo(Context.Nodes[1][1]);
1443 Вызывает Context.Nodes[0][2]->DisconnectSegment(*Segment01_02)
1444 Вызывает Context.Nodes[1][0]->DisconnectSegment(*Segment10_11)
1446 Вызывает Context.Nodes[0][2]->ConnectSegment(*Segment10_11)
1447 Вызывает Context.Nodes[1][0]->ConnectSegment(*Segment01_02)
1449 Вызывает Segment10_11->ReplaceNode(*Context.Nodes[1][0], *Context.Nodes[0][2])
1450 Вызывает Segment01_02->ReplaceNode(*Context.Nodes[0][2], *Context.Nodes[1][0])
1452 Вызывает Swap(Context.Nodes[0][2], Context.Nodes[1][0])
1453 Вызывает Swap(Context.Points[0][2], Context.Points[1][0])
1455 Вызывает DisconnectCoincidentNodes(Context)
1457 Ветка препроцессора — #ifdef DEBUG_DISCONNECT_CROSSING_SEGMENTS
1458   Объявляет — F3DDebugSession _(bDisplay, TEXT("DisconnectCrossingSegments"));
1459   Если (bDisplay)
1462     Объявляет — F3DDebugSession _(TEXT("New Segment from 00"));
1463     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Context.Nodes[0][0], Context.Nodes[0][0]->GetNextNode(), 0, EVisuProperty::YellowCurve)
1464     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, Context.Nodes[0][0]->GetNextNode(), Context.Nodes[0][0]->GetNextNode().GetNextNode(), 0, EVisuProperty::YellowCurve)
1467     Объявляет — F3DDebugSession _(TEXT("New Segment fron 10"));
1468     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Context.Nodes[1][0], Context.Nodes[1][0]->GetNextNode(), 0, EVisuProperty::YellowCurve)
1469     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, Context.Nodes[1][0]->GetNextNode(), Context.Nodes[1][0]->GetNextNode().GetNextNode(), 0, EVisuProperty::YellowCurve)
1471     Вызывает Grid.DisplayIsoSegments(TEXT("Loops Orientation"), EGridSpace::UniformScaled, LoopSegments, false, true, EVisuProperty::BlueCurve)
1472     Вызывает Wait()
1476 Объявляет — int32 Segment01_02Index = LoopSegments.IndexOfByKey(Segment01_02);
1477 Объявляет — int32 Segment10_11Index = LoopSegments.IndexOfByKey(Segment10_11);
1479 Ветка препроцессора — #ifdef DEBUG_REMOVE_UNIQUE_INTERSECTION
1480   Вызывает Grid.DisplayIsoSegments(TEXT("Loops Orientation"), EGridSpace::UniformScaled, LoopSegments, false, true, false, EVisuProperty::BlueCurve)
1481   Вызывает Grid.DisplayGridPolyline(TEXT("RemoveIntersection end"), EGridSpace::UniformScaled, NodesOfLoop, true)
1482   Вызывает Wait(bDisplay)
1485 Вызывает SwapSubLoopOrientation(Segment01_02Index + 1, Segment10_11Index)
1487 Ветка препроцессора — #ifdef DEBUG_REMOVE_UNIQUE_INTERSECTION
1488   Вызывает Grid.DisplayIsoSegments(TEXT("Loops Orientation"), EGridSpace::UniformScaled, LoopSegments, false, true, false, EVisuProperty::BlueCurve)
1489   Вызывает Grid.DisplayGridPolyline(TEXT("RemoveIntersection end"), EGridSpace::UniformScaled, NodesOfLoop, true)
1490   Вызывает Wait(bDisplay)
1493 Возвращает true
```

<a id="sym-1275103"></a>

## UE::CADKernel::FLoopCleaner::SwapNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1500 · function

```
bool UE::CADKernel::FLoopCleaner::SwapNodes(const TPair<double,double> & Intersection)
```

AST · строки 1500–1517

```
1502 Объявляет — FLoopNode* Node0 = GetNodeAt(NextIndex((int32)Intersection.Key));
1503 Если (Node0 == nullptr)
1505   Возвращает false
1508 Объявляет — FLoopNode* Pick = GetNext(Node0);
1509 Объявляет — FLoopNode* Node1 = GetNext(Pick);
1511 Объявляет — const FVector2d Point0Copy = Node0->Get2DPoint(EGridSpace::UniformScaled, Grid);
1512 Объявляет — const FVector2d& Point1 = Node1->Get2DPoint(EGridSpace::UniformScaled, Grid);
1514 Вызывает Node0->Set2DPoint(EGridSpace::UniformScaled, Grid, Point1)
1515 Вызывает Node1->Set2DPoint(EGridSpace::UniformScaled, Grid, Point0Copy)
1516 Возвращает true
```

<a id="sym-1275104"></a>

## UE::CADKernel::FLoopCleaner::TryToSwapSegmentsOrRemoveLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1519 · function

```
bool UE::CADKernel::FLoopCleaner::TryToSwapSegmentsOrRemoveLoop(const TPair<double,double> & Intersection)
```

AST · строки 1519–1589

```
1523 Объявляет — const int32 Segment0StartIndex = NextIndex((int32)Intersection.Key);
1524 Объявляет — const int32 Segment1EndIndex = (int32)Intersection.Value;
1526 Объявляет — FLoopNode* Segment0_Node1 = GetNodeAt(Segment0StartIndex);
1527 Объявляет — FLoopNode* Segment1_Node0 = GetNodeAt(Segment1EndIndex);
1528 Если (Segment0_Node1 == nullptr || Segment1_Node0 == nullptr)
1530   Возвращает false
1533 Объявляет — FLoopNode* Segment0_Node0 = GetPrevious(Segment0_Node1);
1534 Объявляет — FLoopNode* Segment1_Node1 = GetNext(Segment1_Node0);
1535 Если (Segment0_Node0 == nullptr || Segment0_Node0->IsDelete() || Segment1_Node1 == nullptr || Segment1_Node1->IsDelete())
1537   Возвращает false
1540 Объявляет — const FVector2d& Segment0_Point0 = Segment0_Node0->Get2DPoint(EGridSpace::UniformScaled, Grid);
1541 Объявляет — const FVector2d& Segment0_Point1 = Segment0_Node1->Get2DPoint(EGridSpace::UniformScaled, Grid);
1542 Объявляет — const FVector2d& Segment1_Point0 = Segment1_Node0->Get2DPoint(EGridSpace::UniformScaled, Grid);
1543 Объявляет — const FVector2d& Segment1_Point1 = Segment1_Node1->Get2DPoint(EGridSpace::UniformScaled, Grid);
1545 Ветка препроцессора — #ifdef DEBUG_SWAP_SEGMENTS_OR_REMOVE
1546   Если (bDisplay)
1548     Объявляет — F3DDebugSession _(TEXT("Intersected Segments"));
1549     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Segment0_Node0, *Segment0_Node1, 0, EVisuProperty::RedCurve)
1550     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Segment1_Node0, *Segment1_Node1, 0, EVisuProperty::RedCurve)
1551     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Segment0_Node0, 0, EVisuProperty::RedPoint)
1552     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Segment1_Node0, 0, EVisuProperty::RedPoint)
1553     Вызывает Wait(false)
1557 Объявляет — double Slope = ComputeSlope(Segment0_Point0, Segment0_Point1);
1558 Записывает в Slope значение ComputeUnorientedSlope(Segment1_Point0, Segment1_Point1, Slope)
1560 Если (Slope < 2)
1562   Объявляет — FIsoSegment* Segment0 = Segment0_Node0->GetSegmentConnectedTo(Segment0_Node1);
1563   Объявляет — FIsoSegment* Segment1 = Segment1_Node0->GetSegmentConnectedTo(Segment1_Node1);
1564   Если (Segment0 == nullptr || Segment1 == nullptr)
1566     Возвращает false
1569   Если (!LoopSegmentsIntersectionTool.DoesIntersect(Segment0->GetFirstNode(), Segment1->GetFirstNode()) && !LoopSegmentsIntersectionTool.DoesIntersect(Segment0->GetSecondNode(), Segment1->GetSecondNode()))
1572     Вызывает SwapSegments(*Segment0, *Segment1)
1574     Ветка препроцессора — #ifdef DEBUG_SWAP_SEGMENTS_OR_REMOVE
1575       Если (bDisplay)
1577         Объявляет — F3DDebugSession _(TEXT("New Segments"));
1578         Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Segment0_Node0, Segment0_Node0->GetNextNode(), 0, EVisuProperty::BlueCurve)
1579         Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Segment1_Node1, Segment1_Node1->GetPreviousNode(), 0, EVisuProperty::BlueCurve)
1580         Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Segment0_Node0, 0, EVisuProperty::BluePoint)
1581         Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Segment1_Node0, 0, EVisuProperty::BluePoint)
1584     Возвращает true
1588 Возвращает RemoveSubLoop(Segment0_Node0, Segment1_Node1)
```

<a id="sym-1275105"></a>

## UE::CADKernel::FLoopCleaner::SwapSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1591 · function

```
void UE::CADKernel::FLoopCleaner::SwapSegments(FIsoSegment & IntersectingSegment,FIsoSegment & Segment)
```

AST · строки 1591–1636

```
1593 Объявляет — int32 IntersectingSegmentIndex = LoopSegments.IndexOfByKey(&IntersectingSegment);
1594 Объявляет — int32 SegmentIndex = LoopSegments.IndexOfByKey(&Segment);
1596 Вызывает IntersectingSegment.GetSecondNode().DisconnectSegment(IntersectingSegment)
1597 Вызывает Segment.GetFirstNode().DisconnectSegment(Segment)
1599 Объявляет — FIsoNode& Node = IntersectingSegment.GetSecondNode();
1600 Вызывает IntersectingSegment.SetSecondNode(Segment.GetFirstNode())
1601 Вызывает Segment.SetFirstNode(Node)
1603 Вызывает Segment.GetFirstNode().ConnectSegment(Segment)
1604 Вызывает IntersectingSegment.GetSecondNode().ConnectSegment(IntersectingSegment)
1606 Ветка препроцессора — #ifdef DEBUG_BY_SWAPPING_SEGMENTS
1607   Если (bDisplay)
1609     Объявляет — F3DDebugSession _(TEXT("New Segments"));
1610     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, Segment, SegmentIndex, EVisuProperty::RedCurve/*, true*/)
1611     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, IntersectingSegment, IntersectingSegmentIndex, EVisuProperty::RedCurve/*, true*/)
1612     Вызывает Wait()
1616 Ветка препроцессора — #ifdef DEBUG_BY_SWAPPING_SEGMENTS
1617   Если (bDisplay)
1619     Вызывает Grid.DisplayIsoSegments(TEXT("Before orientation"), EGridSpace::UniformScaled, LoopSegments, false, true)
1620     Вызывает Wait()
1624 Вызывает SwapSubLoopOrientation(IntersectingSegmentIndex + 1, SegmentIndex)
1626 Ветка препроцессора — #ifdef DEBUG_BY_SWAPPING_SEGMENTS
1627   Если (bDisplay)
1629     Вызывает Grid.DisplayIsoSegments(TEXT("After orientation"), EGridSpace::UniformScaled, LoopSegments, false, true)
1630     Вызывает Wait()
1634 Вызывает LoopSegmentsIntersectionTool.Update(&IntersectingSegment)
1635 Вызывает LoopSegmentsIntersectionTool.Update(&Segment)
```

<a id="sym-1275106"></a>

## UE::CADKernel::FLoopCleaner::SwapSubLoopOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1638 · function

```
void UE::CADKernel::FLoopCleaner::SwapSubLoopOrientation(int32 FirstSegmentIndex,int32 LastSegmentIndex)
```

AST · строки 1638–1661

```
1640 Записывает в FirstSegmentIndex значение FitSegmentIndex(FirstSegmentIndex)
1641 Записывает в LastSegmentIndex значение FitSegmentIndex(LastSegmentIndex)
1643 Объявляет — TArray<FIsoSegment*> Segments;
1644 Вызывает Segments.Reserve(SegmentCount)
1646 Объявляет — int32 Index = FirstSegmentIndex;
1647 Тело цикла — do
1649   Вызывает LoopSegments[Index]->SwapOrientation()
1650   Вызывает Segments.Add(LoopSegments[Index])
1651   Записывает в Index значение NextSegmentIndex(Index)
1647 Условие продолжения — (Index != LastSegmentIndex)
1655 Записывает в Index значение FirstSegmentIndex
1656 Цикл — for (int32 ReverseIndex = Segments.Num() - 1; ReverseIndex >= 0; --ReverseIndex)
1658   Записывает в LoopSegments[Index] значение Segments[ReverseIndex]
1659   Записывает в Index значение NextSegmentIndex(Index)
```

<a id="sym-1275107"></a>

## UE::CADKernel::FLoopCleaner::RemoveSubLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1663 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveSubLoop(FLoopNode * StartNode,FLoopNode * EndNode)
```

AST · строки 1663–1677

```
1665 Объявляет — FLoopNode* Node = GetNext(StartNode);
1666 Цикл с условием — while (Node && (Node != EndNode) && !Node->IsDelete())
1668   Если (!RemoveNodeOfLoop(*Node))
1670     Возвращает false
1673   Записывает в Node значение GetNext(StartNode)
1676 Возвращает true
```

<a id="sym-1275108"></a>

## UE::CADKernel::FLoopCleaner::MoveNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1679 · function

```
void UE::CADKernel::FLoopCleaner::MoveNode(FLoopNode & NodeToMove,FVector2d & NewPostion)
```

AST · строки 1679–1720

```
1681 Объявляет — const FVector2d& PointToMove = NodeToMove.Get2DPoint(EGridSpace::UniformScaled, Grid);
1683 Объявляет — FVector2d ProjectedDirection = NewPostion - PointToMove;
1684 Вызывает ProjectedDirection.Normalize()
1685 Обновляет ProjectedDirection операцией *= с Tolerances.GeometricTolerance
1687 Объявляет — FVector2d NewCoordinate = NewPostion + ProjectedDirection;
1689 Объявляет — FLoopNode& PreviousNode = NodeToMove.GetPreviousNode();
1690 Объявляет — FLoopNode& NextNode = NodeToMove.GetNextNode();
1692 Если ((FVector2d::DistSquared(PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid), NewCoordinate) < Tolerances.SquareGeometricTolerance2) || (FVector2d::DistSquared(NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid), NewCoordinate) < Tolerances.SquareGeometricTolerance2))
1695   Вызывает RemoveNodeOfLoop(NodeToMove)
1697 Иначе
1699   Вызывает NodeToMove.Set2DPoint(EGridSpace::UniformScaled, Grid, NewCoordinate)
1702 Ветка препроцессора — #ifdef DEBUG_MOVE_NODE
1703   Если (bDisplay)
1706     Объявляет — F3DDebugSession _(TEXT("Point To Move"));
1707     Вызывает DisplayPoint(PointToMove, EVisuProperty::YellowPoint)
1710     Объявляет — F3DDebugSession _(TEXT("Projected Point"));
1711     Вызывает DisplayPoint(NewPostion, EVisuProperty::GreenPoint)
1714     Объявляет — F3DDebugSession _(TEXT("New Position"));
1715     Вызывает DisplayPoint(NewCoordinate, EVisuProperty::BluePoint)
1716     Вызывает Wait(false)
```

<a id="sym-1275109"></a>

## UE::CADKernel::FLoopCleaner::FindLoopIntersections

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1722 · function

```
void UE::CADKernel::FLoopCleaner::FindLoopIntersections()
```

AST · строки 1722–1891

```
1724 Вызывает LoopSegmentsIntersectionTool.Empty(NodesOfLoopCount)
1726 Объявляет — FLoopNode* const* const StartNodePtr = NodesOfLoop.FindByPredicate([](const FLoopNode* Node) { return !Node->IsDelete(); });
1727 Если (StartNodePtr == nullptr || *StartNodePtr == nullptr || (*StartNodePtr)->IsDelete())
1729   Завершает вызов без значения
1732 Объявляет — FLoopNode* StartNode = *StartNodePtr;
1734 Объявляет — TArray<const FIsoSegment*> IntersectedSegments;
1736 Записывает в SegmentCount значение 1
1737 Объявляет — int32 SegmentIndex = 1;
1738 Объявляет — FLoopNode* Node = nullptr;
1739 Объявляет — FLoopNode* NextNode = nullptr;
1741 Объявляет — TFunction<void()> FindSegmentIntersection = [&]() { FIsoSegment* Segment = Node->GetSegmentConnectedTo(NextNode); if (Segment == nullptr) { return; } if (LoopSegmentsIntersectionTool.FindIntersectingSegments(*Node, *NextNode, IntersectedSegments)) { for (const FIsoSegment* IntersectedSegment : IntersectedSegments) { const FLoopNode* IntersectedSegmentFirstNode = GetFirst(IntersectedSegment); if (IntersectedSegmentFirstNode == nullptr) { continue; } int32 IntersectionIndex = 0; FLoopNode* TmpNode = StartNode; while (TmpNode != IntersectedSegmentFirstNode) { ++IntersectionIndex; TmpNode = GetNext(TmpNode); } FSegment2D SegmentPoints(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid)); FSegment2D IntersectedSegmentPoints(GetFirst(IntersectedSegment)->Get2DPoint(EGridSpace::UniformScaled, Grid), GetSecond(IntersectedSegment)->Get2DPoint(EGridSpace::UniformScaled, Grid)); double SegmentIntersectionCoordinate; FVector2d IntersectionPoint = FindIntersectionOfSegments2D(SegmentPoints, IntersectedSegmentPoints, SegmentIntersectionCoordinate); const double IntersectedSegmentPointsSquareLength = IntersectedSegmentPoints.SquaredLength(); const double SquareDistanceToIntersectionPoint = FVector2d::DistSquared(IntersectedSegmentPoints[0], IntersectionPoint); if (SquareDistanceToIntersectionPoint > IntersectedSegmentPointsSquareLength) { // the IntersectionPoint is not inside IntersectedSegmentPoints continue; } double IntersectedSegmentIntersectionCoordinate = (IntersectedSegmentPointsSquareLength > DOUBLE_KINDA_SMALL_NUMBER_SQUARE) ? FMath::Sqrt(SquareDistanceToIntersectionPoint / IntersectedSegmentPointsSquareLength) : 0.; IntersectedSegmentIntersectionCoordinate += IntersectionIndex; SegmentIntersectionCoordinate += SegmentIndex; if (FMath::IsNearlyEqual(SegmentIntersectionCoordinate, SegmentCount)) { SegmentIntersectionCoordinate = IntersectedSegmentIntersectionCoordinate; IntersectedSegmentIntersectionCoordinate = SegmentCount; } if (IntersectedSegmentIntersectionCoordinate > SegmentIntersectionCoordinate) { SegmentIntersectionCoordinate += NodesOfLoopCount; } if ((SegmentIntersectionCoordinate - IntersectedSegmentIntersectionCoordinate) > NodesOfLoopCount * 0.5) { Swap(SegmentIntersectionCoordinate, IntersectedSegmentIntersectionCoordinate); SegmentIntersectionCoordinate += NodesOfLoopCount; } while (IntersectedSegmentIntersectionCoordinate >= NodesOfLoopCount) { IntersectedSegmentIntersectionCoordinate -= NodesOfLoopCount; SegmentIntersectionCoordinate -= NodesOfLoopCount; } if (Intersections.Num() && FMath::IsNearlyEqual(Intersections.Last().Key, IntersectedSegmentIntersectionCoordinate) && FMath::IsNearlyEqual(Intersections.Last().Value, SegmentIntersectionCoordinate)) { continue; } Intersections.Emplace(IntersectedSegmentIntersectionCoordinate, SegmentIntersectionCoordinate); #ifdef DEBUG_FIND_LOOP_INTERSECTIONS if (bDisplay) { F3DDebugSession _(*FString::Printf(TEXT("Intersection %f %f"), IntersectedSegmentIntersectionCoordinate, SegmentIntersectionCoordinate)); { F3DDebugSession A(TEXT("Seg 1")); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Node, *NextNode, 0, EVisuProperty::BlueCurve); Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Node, 0, EVisuProperty::BluePoint); Grid.DisplayIsoNode(EGridSpace::UniformScaled, *NextNode, 0, EVisuProperty::BluePoint); } { F3DDebugSession A(TEXT("IntersectedSegment")); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *IntersectedSegment, 0, EVisuProperty::RedCurve); Grid.DisplayIsoNode(EGridSpace::UniformScaled, IntersectedSegment->GetFirstNode(), 0, EVisuProperty::RedPoint); Grid.DisplayIsoNode(EGridSpace::UniformScaled, IntersectedSegment->GetSecondNode(), 0, EVisuProperty::RedPoint); } { F3DDebugSession A(TEXT("IntersectionPoint")); DisplayPoint(IntersectionPoint * DisplayScale, EVisuProperty::YellowPoint); } Wait(); } #endif } } if (Segment != nullptr) { LoopSegmentsIntersectionTool.AddSegment(*Segment); } };
1847 Вызывает LoopSegmentsIntersectionTool.Empty(NodesOfLoopCount)
1849 Объявляет — const int32 LimitOfNodesOfLoopCount = NodesOfLoopCount + 5;
1850 Записывает в Node значение GetNext(StartNode)
1851 Цикл — for (; Node != StartNode && SegmentCount < LimitOfNodesOfLoopCount; Node = GetNext(Node), ++SegmentCount)
1851   Операция — ;
1853 Если (SegmentCount == LimitOfNodesOfLoopCount)
1855   Завершает вызов без значения
1858 Записывает в Node значение StartNode
1859 Записывает в NextNode значение GetNext(Node)
1861 Ветка препроцессора — #ifdef DEBUG_FIND_LOOP_INTERSECTIONS
1862   Если (bDisplay)
1864     Объявляет — F3DDebugSession _(TEXT("Start Node"));
1865     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Node, *NextNode, 0, EVisuProperty::BlueCurve)
1866     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Node, 0, EVisuProperty::RedPoint)
1870 Объявляет — FIsoSegment* StartToEndSegment = StartNode->GetSegmentConnectedTo(NextNode);
1871 Если (StartToEndSegment != nullptr)
1873   Вызывает LoopSegmentsIntersectionTool.AddSegment(*StartToEndSegment)
1876 Цикл — for (Node = NextNode; Node != StartNode; Node = NextNode, ++SegmentIndex)
1878   Если (Node == nullptr || Node->IsDelete())
1880     Завершает вызов без значения
1883   Записывает в NextNode значение GetNext(Node)
1884   Если (NextNode == nullptr || NextNode->IsDelete())
1886     Завершает вызов без значения
1888   Вызывает FindSegmentIntersection()
```

<a id="sym-1275110"></a>

## UE::CADKernel::FLoopCleaner::FindLoopIntersections::__anon5cd092930a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1726 · function

```
UE::CADKernel::FLoopCleaner::FindLoopIntersections::__anon5cd092930a02(const FLoopNode* Node)
```

Лямбда AST · строки 1726–1726

```
1726 Захват лямбды — []
1726 Возвращает !Node->IsDelete()
```

<a id="sym-1275111"></a>

## UE::CADKernel::FLoopCleaner::FindLoopIntersections::__anon5cd092930b02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1742 · function

```
UE::CADKernel::FLoopCleaner::FindLoopIntersections::__anon5cd092930b02()
```

Лямбда AST · строки 1742–1845

```
1741 Захват лямбды — [&]
1743 Объявляет — FIsoSegment* Segment = Node->GetSegmentConnectedTo(NextNode);
1744 Если (Segment == nullptr)
1746   Завершает вызов без значения
1749 Если (LoopSegmentsIntersectionTool.FindIntersectingSegments(*Node, *NextNode, IntersectedSegments))
1751   Перебор — for (const FIsoSegment* IntersectedSegment : IntersectedSegments)
1753     Объявляет — const FLoopNode* IntersectedSegmentFirstNode = GetFirst(IntersectedSegment);
1754     Если (IntersectedSegmentFirstNode == nullptr)
1756       Переходит к следующей итерации — continue;
1759     Объявляет — int32 IntersectionIndex = 0;
1760     Объявляет — FLoopNode* TmpNode = StartNode;
1761     Цикл с условием — while (TmpNode != IntersectedSegmentFirstNode)
1763       Операция — ++IntersectionIndex
1764       Записывает в TmpNode значение GetNext(TmpNode)
1767     Объявляет — FSegment2D SegmentPoints(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid));
1768     Объявляет — FSegment2D IntersectedSegmentPoints(GetFirst(IntersectedSegment)->Get2DPoint(EGridSpace::UniformScaled, Grid), GetSecond(IntersectedSegment)->Get2DPoint(EGridSpace::UniformScaled, Grid));
1770     Объявляет — double SegmentIntersectionCoordinate;
1771     Объявляет — FVector2d IntersectionPoint = FindIntersectionOfSegments2D(SegmentPoints, IntersectedSegmentPoints, SegmentIntersectionCoordinate);
1773     Объявляет — const double IntersectedSegmentPointsSquareLength = IntersectedSegmentPoints.SquaredLength();
1774     Объявляет — const double SquareDistanceToIntersectionPoint = FVector2d::DistSquared(IntersectedSegmentPoints[0], IntersectionPoint);
1775     Если (SquareDistanceToIntersectionPoint > IntersectedSegmentPointsSquareLength)
1778       Переходит к следующей итерации — continue;
1781     Объявляет — double IntersectedSegmentIntersectionCoordinate = (IntersectedSegmentPointsSquareLength > DOUBLE_KINDA_SMALL_NUMBER_SQUARE) ? FMath::Sqrt(SquareDistanceToIntersectionPoint / IntersectedSegmentPointsSquareLength) : 0.;
1782     Обновляет IntersectedSegmentIntersectionCoordinate операцией += с IntersectionIndex
1784     Обновляет SegmentIntersectionCoordinate операцией += с SegmentIndex
1785     Если (FMath::IsNearlyEqual(SegmentIntersectionCoordinate, SegmentCount))
1787       Записывает в SegmentIntersectionCoordinate значение IntersectedSegmentIntersectionCoordinate
1788       Записывает в IntersectedSegmentIntersectionCoordinate значение SegmentCount
1791     Если (IntersectedSegmentIntersectionCoordinate > SegmentIntersectionCoordinate)
1793       Обновляет SegmentIntersectionCoordinate операцией += с NodesOfLoopCount
1796     Если ((SegmentIntersectionCoordinate - IntersectedSegmentIntersectionCoordinate) > NodesOfLoopCount * 0.5)
1798       Вызывает Swap(SegmentIntersectionCoordinate, IntersectedSegmentIntersectionCoordinate)
1799       Обновляет SegmentIntersectionCoordinate операцией += с NodesOfLoopCount
1802     Цикл с условием — while (IntersectedSegmentIntersectionCoordinate >= NodesOfLoopCount)
1804       Обновляет IntersectedSegmentIntersectionCoordinate операцией -= с NodesOfLoopCount
1805       Обновляет SegmentIntersectionCoordinate операцией -= с NodesOfLoopCount
1808     Если (Intersections.Num() && FMath::IsNearlyEqual(Intersections.Last().Key, IntersectedSegmentIntersectionCoordinate) && FMath::IsNearlyEqual(Intersections.Last().Value, SegmentIntersectionCoordinate))
1810       Переходит к следующей итерации — continue;
1813     Вызывает Intersections.Emplace(IntersectedSegmentIntersectionCoordinate, SegmentIntersectionCoordinate)
1815     Ветка препроцессора — #ifdef DEBUG_FIND_LOOP_INTERSECTIONS
1816       Если (bDisplay)
1818         Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Intersection %f %f"), IntersectedSegmentIntersectionCoordinate, SegmentIntersectionCoordinate));
1820         Объявляет — F3DDebugSession A(TEXT("Seg 1"));
1821         Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Node, *NextNode, 0, EVisuProperty::BlueCurve)
1822         Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Node, 0, EVisuProperty::BluePoint)
1823         Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *NextNode, 0, EVisuProperty::BluePoint)
1826         Объявляет — F3DDebugSession A(TEXT("IntersectedSegment"));
1827         Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *IntersectedSegment, 0, EVisuProperty::RedCurve)
1828         Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, IntersectedSegment->GetFirstNode(), 0, EVisuProperty::RedPoint)
1829         Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, IntersectedSegment->GetSecondNode(), 0, EVisuProperty::RedPoint)
1832         Объявляет — F3DDebugSession A(TEXT("IntersectionPoint"));
1833         Вызывает DisplayPoint(IntersectionPoint * DisplayScale, EVisuProperty::YellowPoint)
1835         Вызывает Wait()
1841 Если (Segment != nullptr)
1843   Вызывает LoopSegmentsIntersectionTool.AddSegment(*Segment)
```

<a id="sym-1275112"></a>

## UE::CADKernel::FLoopCleaner::RemoveOuterNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1893 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveOuterNode(const TPair<double,double> & Intersection)
```

AST · строки 1893–1921

```
1895 Объявляет — FLoopNode* Node0 = GetNodeAt(NextIndex((int32)Intersection.Key));
1896 Если (Node0 == nullptr)
1898   Возвращает false
1901 Объявляет — FLoopNode* PreviousNode = GetPrevious(Node0);
1902 Объявляет — FLoopNode* Node1 = GetNext(Node0);
1903 Объявляет — FLoopNode* NextNode = GetNext(Node1);
1905 Объявляет — const FVector2d* PreviousPoint = &PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
1906 Объявляет — const FVector2d* Point0 = &Node0->Get2DPoint(EGridSpace::UniformScaled, Grid);
1907 Объявляет — const FVector2d* Point1 = &Node1->Get2DPoint(EGridSpace::UniformScaled, Grid);
1908 Объявляет — const FVector2d* NextPoint = &NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
1910 Объявляет — double Slope0 = ComputeUnorientedSlope(*Point0, *PreviousPoint, *Point1);
1911 Объявляет — double Slope1 = ComputeUnorientedSlope(*Point1, *PreviousPoint, *NextPoint);
1913 Если (Slope0 < Slope1)
1915   Возвращает RemoveNodeOfLoop(*Node0)
1917 Иначе
1919   Возвращает RemoveNodeOfLoop(*Node1)
```

<a id="sym-1275113"></a>

## UE::CADKernel::FLoopCleaner::RemoveLoopPicks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1923 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveLoopPicks()
```

AST · строки 1923–1938

```
1925 Перебор — for (FLoopNode* Node : NodesOfLoop)
1927   Если (Node == nullptr || Node->IsDelete())
1929     Переходит к следующей итерации — continue;
1932   Если (!RemovePickRecursively(Node, &Node->GetNextNode()))
1934     Возвращает false
1937 Возвращает UpdateNodesOfLoop()
```

<a id="sym-1275114"></a>

## UE::CADKernel::FLoopCleaner::RemoveLoopPicks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1940 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveLoopPicks(TArray<FIsoSegment * > & Loop)
```

AST · строки 1940–1955

```
1942 Перебор — for (FIsoSegment* Segment : Loop)
1944   Если (Segment == nullptr || Segment->IsDelete())
1946     Переходит к следующей итерации — continue;
1949   Если (!RemovePickRecursively((FLoopNode*)&Segment->GetFirstNode(), (FLoopNode*)&Segment->GetSecondNode()))
1951     Возвращает false
1954 Возвращает UpdateNodesOfLoop()
```

<a id="sym-1275115"></a>

## UE::CADKernel::FLoopCleaner::FindAndRemoveCoincidence

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 1957 · function

```
bool UE::CADKernel::FLoopCleaner::FindAndRemoveCoincidence(FLoopNode * & StartNode)
```

AST с фрагментами · строки 1957–2012

```
1959 Ветка препроцессора — #ifdef DEBUG_FIND_AND_REMOVE_COINCIDENCE
1960   Объявляет — F3DDebugSession A(bDisplay, ("FindAndRemoveCoincidence"));
1963 Объявляет — FLoopNode* PreviousNode = StartNode;
1964 Объявляет — const FVector2d* PreviousPoint = &StartNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
1965 Цикл — for (FLoopNode* Node = GetNext(StartNode); ; Node = GetNext(Node))
1967   Объявляет — const FVector2d& Point = Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
1969   Если (CheckAndRemoveCoincidence(*PreviousPoint, Point, *PreviousNode))
1971     Если (Node->IsDelete())
1973       Возвращает false
1976     Если (PreviousNode == StartNode)
1978       Записывает в StartNode значение Node
1979       Ветка препроцессора — #ifdef DEBUG_FIND_AND_REMOVE_COINCIDENCE
1980         Если (bDisplay)
1982           Объявляет — F3DDebugSession B(TEXT("RemoveCoincidence"));
1983           Вызывает DisplayPoint2DWithScale(*PreviousPoint, EVisuProperty::RedPoint)
1986       Переходит к следующей итерации — continue;
1988     Ветка препроцессора — #ifdef DEBUG_FIND_AND_REMOVE_COINCIDENCE
1989       Если (bDisplay)
1991         Объявляет — F3DDebugSession B(TEXT("RemoveCoincidence"));
1992         Вызывает DisplayPoint2DWithScale(*PreviousPoint, EVisuProperty::RedPoint)
1995   Иначе
1995     Если (bDisplay)
1997       Объявляет — F3DDebugSession B(TEXT("Seg"));
1998       Вызывает DisplaySegmentWithScale(*PreviousPoint, Point, 1, EVisuProperty::BlueCurve)
1999       Операция — #endif
2002   Если (Node == StartNode)
2004     Выходит из ближайшего цикла или switch — break;
2007   Записывает в PreviousNode значение Node
2008   Записывает в PreviousPoint значение &Point
2011 Возвращает true
```

<a id="sym-1275116"></a>

## UE::CADKernel::FLoopCleaner::RemovePickRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2014 · function

```
bool UE::CADKernel::FLoopCleaner::RemovePickRecursively(FLoopNode * Node0,FLoopNode * Node1)
```

AST · строки 2014–2094

```
2016 Если (Node0->IsDelete() || Node1->IsDelete())
2018   Возвращает false
2021 Объявляет — FLoopNode* PreviousNode = &Node0->GetPreviousNode();
2022 Объявляет — FLoopNode* NextNode = &Node1->GetNextNode();
2024 Если (PreviousNode->IsDelete() || NextNode->IsDelete())
2026   Возвращает false
2029 Объявляет — const FVector2d* PreviousPoint = &PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
2030 Объявляет — const FVector2d* Point0 = &Node0->Get2DPoint(EGridSpace::UniformScaled, Grid);
2031 Объявляет — const FVector2d* Point1 = &Node1->Get2DPoint(EGridSpace::UniformScaled, Grid);
2032 Объявляет — const FVector2d* NextPoint = &NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
2034 Цикл с условием — while (true)
2036   Если (CheckAndRemovePick(*PreviousPoint, *Point0, *Point1, *Node0))
2038     Если (PreviousNode->IsDelete())
2040       Выходит из ближайшего цикла или switch — break;
2043     Если (CheckAndRemoveCoincidence(*PreviousPoint, *Point1, *Node1))
2045       Если (PreviousNode->IsDelete())
2047         Выходит из ближайшего цикла или switch — break;
2050       Записывает в Point1 значение NextPoint
2051       Записывает в Node1 значение NextNode
2052       Записывает в NextNode значение &NextNode->GetNextNode()
2053       Записывает в NextPoint значение &NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid)
2056     Записывает в Point0 значение PreviousPoint
2057     Записывает в Node0 значение PreviousNode
2058     Записывает в PreviousNode значение &PreviousNode->GetPreviousNode()
2059     Записывает в PreviousPoint значение &PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid)
2061     Переходит к следующей итерации — continue;
2064   Если (CheckAndRemovePick(*Point0, *Point1, *NextPoint, *Node1))
2066     Если (NextNode->IsDelete())
2068       Выходит из ближайшего цикла или switch — break;
2071     Если (CheckAndRemoveCoincidence(*Point0, *NextPoint, *Node0))
2073       Если (PreviousNode->IsDelete())
2075         Выходит из ближайшего цикла или switch — break;
2078       Записывает в Point0 значение PreviousPoint
2079       Записывает в Node0 значение PreviousNode
2080       Записывает в PreviousNode значение &PreviousNode->GetPreviousNode()
2081       Записывает в PreviousPoint значение &PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid)
2084     Записывает в Point1 значение NextPoint
2085     Записывает в Node1 значение NextNode
2086     Записывает в NextNode значение &NextNode->GetNextNode()
2087     Записывает в NextPoint значение &NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid)
2088     Переходит к следующей итерации — continue;
2090   Выходит из ближайшего цикла или switch — break;
2093 Возвращает true
```

<a id="sym-1275117"></a>

## UE::CADKernel::FLoopCleaner::RemoveNodeOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2096 · function

```
bool UE::CADKernel::FLoopCleaner::RemoveNodeOfLoop(FLoopNode & NodeToRemove)
```

AST · строки 2096–2159

```
2098 Если (NodeToRemove.GetConnectedSegments().Num() != 2)
2100   Возвращает false
2103 Объявляет — FLoopNode& PreviousNode = NodeToRemove.GetPreviousNode();
2104 Объявляет — FLoopNode& NextNode = NodeToRemove.GetNextNode();
2106 Объявляет — FIsoSegment* Segment = PreviousNode.GetSegmentConnectedTo(&NodeToRemove);
2107 Если (Segment == nullptr)
2109   Возвращает false
2112 Объявляет — FIsoSegment* SegmentToDelete = NextNode.GetSegmentConnectedTo(&NodeToRemove);
2113 Если (SegmentToDelete == nullptr)
2115   Возвращает false
2118 Вызывает NextNode.DisconnectSegment(*SegmentToDelete)
2119 Вызывает NextNode.ConnectSegment(*Segment)
2120 Вызывает Segment->SetSecondNode(NextNode)
2122 Если (&NextNode.GetNextNode() == &NextNode.GetPreviousNode())
2124   Вызывает NextNode.DisconnectSegment(*Segment)
2125   Вызывает PreviousNode.DisconnectSegment(*Segment)
2126   Вызывает RemoveSegmentOfLoops(Segment)
2127   Вызывает IsoSegmentFactory.DeleteEntity(Segment)
2129   Объявляет — FIsoSegment* ThirdSegment = PreviousNode.GetSegmentConnectedTo(&NextNode);
2130   Если (!ThirdSegment)
2132     Возвращает false
2135   Вызывает NextNode.DisconnectSegment(*ThirdSegment)
2136   Вызывает PreviousNode.DisconnectSegment(*ThirdSegment)
2138   Вызывает RemoveSegmentOfLoops(ThirdSegment)
2139   Вызывает IsoSegmentFactory.DeleteEntity(ThirdSegment)
2141   Вызывает NextNode.Delete()
2142   Вызывает PreviousNode.Delete()
2144   Вызывает LoopSegmentsIntersectionTool.Remove(Segment)
2145   Вызывает LoopSegmentsIntersectionTool.Remove(ThirdSegment)
2148 Вызывает RemoveSegmentOfLoops(SegmentToDelete)
2149 Вызывает IsoSegmentFactory.DeleteEntity(SegmentToDelete)
2150 Вызывает NodeToRemove.Delete()
2152 Вызывает LoopSegmentsIntersectionTool.Remove(SegmentToDelete)
2153 Если (!Segment->IsDelete())
2155   Вызывает LoopSegmentsIntersectionTool.Update(Segment)
2158 Возвращает true
```

<a id="sym-1275118"></a>

## UE::CADKernel::FLoopCleaner::FindBestLoopExtremity

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2161 · function

```
void UE::CADKernel::FLoopCleaner::FindBestLoopExtremity()
```

AST · строки 2161–2267

```
2163 Объявляет — double UMin = HUGE_VAL;
2164 Объявляет — double UMax = -HUGE_VAL;
2165 Объявляет — double VMin = HUGE_VAL;
2166 Объявляет — double VMax = -HUGE_VAL;
2168 Объявляет — FLoopNode* ExtremityNodes[4] = { nullptr, nullptr, nullptr, nullptr };
2170 Объявляет — FLoopNode* BestNode = nullptr;
2171 Объявляет — double OptimalSlope = 9.;
2172 Записывает в LoopIndex значение 0
2174 Вызывает BestStartNodeOfLoops.Reset(Grid.GetLoopCount())
2176 Объявляет — TFunction<void(FLoopNode*)> CompareWithSlopeAt = [&](FLoopNode* Node) { FLoopNode& PreviousNode = Node->GetPreviousNode(); FLoopNode& NextNode = Node->GetNextNode(); if (FVector2d::DistSquared(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid)) < DOUBLE_SMALL_NUMBER || FVector2d::DistSquared(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid)) < DOUBLE_SMALL_NUMBER) { return; } double Slope = ComputePositiveSlope(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid)); if ((Slope > OptimalSlope) == (LoopIndex == 0)) { OptimalSlope = Slope; BestNode = Node; } };
2196 Объявляет — TFunction<void()> FindLoopExtremity = [&]() { BestNode = nullptr; OptimalSlope = (LoopIndex == 0) ? -1 : 9.; for (FLoopNode* Node : ExtremityNodes) { if (Node->IsDelete()) { continue; } CompareWithSlopeAt(Node); } if(BestNode) { BestStartNodeOfLoops.Add(BestNode); } // init for next loop UMin = HUGE_VAL; UMax = -HUGE_VAL; VMin = HUGE_VAL; VMax = -HUGE_VAL; for (FLoopNode*& Node : ExtremityNodes) { Node = nullptr; } };
2228 Объявляет — int32 Index = 0;
2229 Перебор — for (FLoopNode& Node : LoopNodes)
2231   Если (Node.IsDelete())
2233     Переходит к следующей итерации — continue;
2236   Если (Node.GetLoopIndex() != LoopIndex)
2238     Вызывает FindLoopExtremity()
2239     Записывает в LoopIndex значение Node.GetLoopIndex()
2241   Операция — Index++
2242   Объявляет — const FVector2d& Point = Node.Get2DPoint(EGridSpace::UniformScaled, Grid);
2244   Если (Point.X > UMax)
2246     Записывает в UMax значение Point.X
2247     Записывает в ExtremityNodes[0] значение &Node
2249   Если (Point.X < UMin)
2251     Записывает в UMin значение Point.X
2252     Записывает в ExtremityNodes[1] значение &Node
2255   Если (Point.Y > VMax)
2257     Записывает в VMax значение Point.Y
2258     Записывает в ExtremityNodes[2] значение &Node
2260   Если (Point.Y < VMin)
2262     Записывает в VMin значение Point.Y
2263     Записывает в ExtremityNodes[3] значение &Node
2266 Вызывает FindLoopExtremity()
```

<a id="sym-1275119"></a>

## UE::CADKernel::FLoopCleaner::FindBestLoopExtremity::__anon5cd092930c02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2177 · function

```
UE::CADKernel::FLoopCleaner::FindBestLoopExtremity::__anon5cd092930c02(FLoopNode* Node)
```

Лямбда AST · строки 2177–2194

```
2176 Захват лямбды — [&]
2178 Объявляет — FLoopNode& PreviousNode = Node->GetPreviousNode();
2179 Объявляет — FLoopNode& NextNode = Node->GetNextNode();
2181 Если (FVector2d::DistSquared(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid)) < DOUBLE_SMALL_NUMBER || FVector2d::DistSquared(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid)) < DOUBLE_SMALL_NUMBER)
2184   Завершает вызов без значения
2187 Объявляет — double Slope = ComputePositiveSlope(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid));
2189 Если ((Slope > OptimalSlope) == (LoopIndex == 0))
2191   Записывает в OptimalSlope значение Slope
2192   Записывает в BestNode значение Node
```

<a id="sym-1275120"></a>

## UE::CADKernel::FLoopCleaner::FindBestLoopExtremity::__anon5cd092930d02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2197 · function

```
UE::CADKernel::FLoopCleaner::FindBestLoopExtremity::__anon5cd092930d02()
```

Лямбда AST · строки 2197–2224

```
2196 Захват лямбды — [&]
2198 Записывает в BestNode значение nullptr
2199 Записывает в OptimalSlope значение (LoopIndex == 0) ? -1 : 9.
2201 Перебор — for (FLoopNode* Node : ExtremityNodes)
2203   Если (Node->IsDelete())
2205     Переходит к следующей итерации — continue;
2207   Вызывает CompareWithSlopeAt(Node)
2209 Если (BestNode)
2211   Вызывает BestStartNodeOfLoops.Add(BestNode)
2215 Записывает в UMin значение HUGE_VAL
2216 Записывает в UMax значение -HUGE_VAL
2217 Записывает в VMin значение HUGE_VAL
2218 Записывает в VMax значение -HUGE_VAL
2220 Перебор — for (FLoopNode*& Node : ExtremityNodes)
2222   Записывает в Node значение nullptr
```

<a id="sym-1275121"></a>

## UE::CADKernel::FLoopCleaner::CheckMainLoopConsistency

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2269 · function

```
bool UE::CADKernel::FLoopCleaner::CheckMainLoopConsistency()
```

AST · строки 2269–2289

```
2271 Объявляет — int32 OuterNodeCount = 0;
2272 Перебор — for (const FLoopNode& Node : LoopNodes)
2274   Если (Node.GetLoopIndex() != 0)
2276     Выходит из ближайшего цикла или switch — break;
2279   Если (!Node.IsDelete())
2281     Операция — ++OuterNodeCount
2282     Если (OuterNodeCount > 2)
2284       Возвращает true
2288 Возвращает false
```

<a id="sym-1275122"></a>

## UE::CADKernel::FLoopCleaner::GetLoopOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2291 · function

```
EOrientation UE::CADKernel::FLoopCleaner::GetLoopOrientation(const FLoopNode * StartNode)
```

AST · строки 2291–2418

```
2293 Объявляет — using namespace IsoTriangulatorImpl;
2294 Объявляет — double UMin = HUGE_VAL;
2295 Объявляет — double UMax = -HUGE_VAL;
2296 Объявляет — double VMin = HUGE_VAL;
2297 Объявляет — double VMax = -HUGE_VAL;
2299 Объявляет — const FLoopNode* ExtremityNodes[4] = { nullptr, nullptr, nullptr, nullptr };
2301 Записывает в LoopIndex значение StartNode->GetLoopIndex()
2302 Объявляет — double OptimalSlope = (LoopIndex == 0) ? -1 : 9.;
2304 Объявляет — double MaxFrontSlope = 4;
2305 Объявляет — double MinBackSlope = 4;
2307 Ветка препроцессора — #ifdef DEBUG_LOOP_ORIENTATION
2308   Объявляет — F3DDebugSession _(Grid.bDisplay, TEXT("GetLoopOrientation"));
2311 Объявляет — TFunction<void(int32)> CompareWithSlopeAt = [&ExtremityNodes, &MaxFrontSlope , &MinBackSlope, &Grid = Grid](int32 Index) { const FLoopNode* Node = ExtremityNodes[Index]; const FLoopNode& PreviousNode = Node->GetPreviousNode(); const FLoopNode& NextNode = Node->GetNextNode(); const FVector2d Point = Node->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d PreviousPoint = PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d NextPoint = NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid); double Slope = ComputePositiveSlope(Point, PreviousPoint, NextPoint); #ifdef DEBUG_LOOP_ORIENTATION F3DDebugSession A(Grid.bDisplay, FString::Printf(TEXT("Slope %f"), Slope)); Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Node); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Node, PreviousNode); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Node, NextNode); #endif if (FMath::IsNearlyEqual(Slope, 4.)) { switch (Index) { case 0: { // UMax Slope += PreviousPoint.Y < NextPoint.Y ? 0.1 : -0.1; break; } case 1: { // UMin Slope += PreviousPoint.Y > NextPoint.Y ? 0.1 : -0.1; break; } case 2: { // VMax Slope += PreviousPoint.X > NextPoint.X ? 0.1 : -0.1; break; } case 3: { // VMin Slope += PreviousPoint.X < NextPoint.X ? 0.1 : -0.1; break; } default: break; } } if (Slope > 4.) { if (MaxFrontSlope < Slope) MaxFrontSlope = Slope; } else { if (MinBackSlope > Slope) MinBackSlope = Slope; } };
2374 Объявляет — const FLoopNode* Node = StartNode;
2375 Тело цикла — do
2377   Объявляет — const FVector2d& Point = Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
2379   Если (Point.X > UMax)
2381     Записывает в UMax значение Point.X
2382     Записывает в ExtremityNodes[0] значение Node
2384   Если (Point.X < UMin)
2386     Записывает в UMin значение Point.X
2387     Записывает в ExtremityNodes[1] значение Node
2390   Если (Point.Y > VMax)
2392     Записывает в VMax значение Point.Y
2393     Записывает в ExtremityNodes[2] значение Node
2395   Если (Point.Y < VMin)
2397     Записывает в VMin значение Point.Y
2398     Записывает в ExtremityNodes[3] значение Node
2400   Записывает в Node значение LoopCleanerImpl::GetNextConstNodeImpl(Node)
2375 Условие продолжения — (Node != StartNode)
2403 Цикл — for (int32 Index = 0; Index<4; ++Index)
2405   Вызывает CompareWithSlopeAt(Index)
2408 Записывает в MaxFrontSlope значение 8. - MaxFrontSlope
2410 Если (LoopIndex == 0)
2412   Возвращает MaxFrontSlope < MinBackSlope ? EOrientation::Front : EOrientation::Back
2414 Иначе
2416   Возвращает MaxFrontSlope > MinBackSlope ? EOrientation::Front : EOrientation::Back
```

<a id="sym-1275123"></a>

## UE::CADKernel::FLoopCleaner::GetLoopOrientation::__anon5cd092930e02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.cpp, строка 2312 · function

```
UE::CADKernel::FLoopCleaner::GetLoopOrientation::__anon5cd092930e02(int32 Index)
```

Лямбда AST · строки 2312–2371

```
2311 Захват лямбды — [&ExtremityNodes, &MaxFrontSlope , &MinBackSlope, &Grid = Grid]
2313 Объявляет — const FLoopNode* Node = ExtremityNodes[Index];
2314 Объявляет — const FLoopNode& PreviousNode = Node->GetPreviousNode();
2315 Объявляет — const FLoopNode& NextNode = Node->GetNextNode();
2317 Объявляет — const FVector2d Point = Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
2318 Объявляет — const FVector2d PreviousPoint = PreviousNode.Get2DPoint(EGridSpace::UniformScaled, Grid);
2319 Объявляет — const FVector2d NextPoint = NextNode.Get2DPoint(EGridSpace::UniformScaled, Grid);
2321 Объявляет — double Slope = ComputePositiveSlope(Point, PreviousPoint, NextPoint);
2323 Ветка препроцессора — #ifdef DEBUG_LOOP_ORIENTATION
2324   Объявляет — F3DDebugSession A(Grid.bDisplay, FString::Printf(TEXT("Slope %f"), Slope));
2325   Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Node)
2326   Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Node, PreviousNode)
2327   Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Node, NextNode)
2330 Если (FMath::IsNearlyEqual(Slope, 4.))
2332   Выбор ветви — switch (Index)
2334     Ветка 0
2337       Обновляет Slope операцией += с PreviousPoint.Y < NextPoint.Y ? 0.1 : -0.1
2338       Выходит из ближайшего цикла или switch — break;
2340     Ветка 1
2343       Обновляет Slope операцией += с PreviousPoint.Y > NextPoint.Y ? 0.1 : -0.1
2344       Выходит из ближайшего цикла или switch — break;
2346     Ветка 2
2349       Обновляет Slope операцией += с PreviousPoint.X > NextPoint.X ? 0.1 : -0.1
2350       Выходит из ближайшего цикла или switch — break;
2352     Ветка 3
2355       Обновляет Slope операцией += с PreviousPoint.X < NextPoint.X ? 0.1 : -0.1
2356       Выходит из ближайшего цикла или switch — break;
2358     Ветка default
2359       Выходит из ближайшего цикла или switch — break;
2363 Если (Slope > 4.)
2365   Если (MaxFrontSlope < Slope)
2365     Записывает в MaxFrontSlope значение Slope
2367 Иначе
2369   Если (MinBackSlope > Slope)
2369     Записывает в MinBackSlope значение Slope
```

<a id="sym-1275124"></a>

## UE::CADKernel::LoopCleanerImpl::FPinchIntersectionContext::FPinchIntersectionContext

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 36 · function

```
UE::CADKernel::LoopCleanerImpl::FPinchIntersectionContext::FPinchIntersectionContext(const TPair<double,double> & InIntersection)
```

AST · строки 36–39

```
37 Инициализирует — : Intersection(InIntersection)
38 Пустое тело функции.
```

<a id="sym-1275125"></a>

## UE::CADKernel::LoopCleanerImpl::GetNextNodeImpl

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 42 · function

```
FLoopNode * UE::CADKernel::LoopCleanerImpl::GetNextNodeImpl(FLoopNode * Node)
```

AST · строки 42–45

```
44 Возвращает &Node->GetNextNode()
```

<a id="sym-1275126"></a>

## UE::CADKernel::LoopCleanerImpl::GetPreviousNodeImpl

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 47 · function

```
FLoopNode * UE::CADKernel::LoopCleanerImpl::GetPreviousNodeImpl(FLoopNode * Node)
```

AST · строки 47–50

```
49 Возвращает &Node->GetPreviousNode()
```

<a id="sym-1275127"></a>

## UE::CADKernel::LoopCleanerImpl::GetNextConstNodeImpl

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 52 · function

```
const FLoopNode * UE::CADKernel::LoopCleanerImpl::GetNextConstNodeImpl(const FLoopNode * Node)
```

AST · строки 52–55

```
54 Возвращает &Node->GetNextNode()
```

<a id="sym-1275128"></a>

## UE::CADKernel::LoopCleanerImpl::GetPreviousConstNodeImpl

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 57 · function

```
const FLoopNode * UE::CADKernel::LoopCleanerImpl::GetPreviousConstNodeImpl(const FLoopNode * Node)
```

AST · строки 57–60

```
59 Возвращает &Node->GetPreviousNode()
```

<a id="sym-1275129"></a>

## UE::CADKernel::LoopCleanerImpl::GetFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 62 · function

```
const FLoopNode * UE::CADKernel::LoopCleanerImpl::GetFirstNode(const FIsoSegment * Segment)
```

AST · строки 62–65

```
64 Возвращает (const FLoopNode*)&Segment->GetFirstNode()
```

<a id="sym-1275130"></a>

## UE::CADKernel::LoopCleanerImpl::GetSecondNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 67 · function

```
const FLoopNode * UE::CADKernel::LoopCleanerImpl::GetSecondNode(const FIsoSegment * Segment)
```

AST · строки 67–70

```
69 Возвращает (const FLoopNode*)&Segment->GetSecondNode()
```

<a id="sym-1275131"></a>

## UE::CADKernel::LoopCleanerImpl::RemoveDeletedNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 72 · function

```
void UE::CADKernel::LoopCleanerImpl::RemoveDeletedNodes(TArray<FLoopNode * > & NodesOfLoop)
```

AST · строки 72–88

```
74 Объявляет — int32 Index = NodesOfLoop.IndexOfByPredicate([](FLoopNode* Node) { return Node->IsDelete(); });
75 Если (Index == INDEX_NONE)
77   Завершает вызов без значения
79 Объявляет — int32 NewIndex = Index;
80 Цикл — for (; Index < NodesOfLoop.Num(); ++Index)
82   Если (!NodesOfLoop[Index]->IsDelete())
84     Записывает в NodesOfLoop[NewIndex++] значение NodesOfLoop[Index]
87 Вызывает NodesOfLoop.SetNum(NewIndex)
```

<a id="sym-1275132"></a>

## UE::CADKernel::LoopCleanerImpl::RemoveDeletedNodes::__anoneb65faf80102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 74 · function

```
UE::CADKernel::LoopCleanerImpl::RemoveDeletedNodes::__anoneb65faf80102(FLoopNode* Node)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Возвращает Node->IsDelete()
```

<a id="sym-1275133"></a>

## UE::CADKernel::FLoopCleaner::FLoopCleaner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 146 · prototype

```
UE::CADKernel::FLoopCleaner::FLoopCleaner(FIsoTriangulator & Triangulator)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275074)

<a id="sym-1275134"></a>

## UE::CADKernel::FLoopCleaner::Run

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 148 · prototype

```
bool UE::CADKernel::FLoopCleaner::Run()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275075)

<a id="sym-1275135"></a>

## UE::CADKernel::FLoopCleaner::CleanLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 152 · prototype

```
bool UE::CADKernel::FLoopCleaner::CleanLoops()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275076)

<a id="sym-1275136"></a>

## UE::CADKernel::FLoopCleaner::UncrossLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 153 · prototype

```
bool UE::CADKernel::FLoopCleaner::UncrossLoops(bool bAddProcessedLoop)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275078)

<a id="sym-1275137"></a>

## UE::CADKernel::FLoopCleaner::FindBestLoopExtremity

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 159 · prototype

```
void UE::CADKernel::FLoopCleaner::FindBestLoopExtremity()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275118)

Комментарий исходника

```
For each loop, find the best starting node i.e. a node well oriented
All extremity nodes have to be identified, then one of the four nodes is chosen
```

<a id="sym-1275138"></a>

## UE::CADKernel::FLoopCleaner::RemoveLoopPicks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 168 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveLoopPicks()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275113)

Комментарий исходника

```
@return false if the process failed => the surface cannot be meshed
```

<a id="sym-1275139"></a>

## UE::CADKernel::FLoopCleaner::RemoveLoopPicks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 169 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveLoopPicks(TArray<FIsoSegment * > & Loop)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275114)

<a id="sym-1275140"></a>

## UE::CADKernel::FLoopCleaner::RemovePickRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 171 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemovePickRecursively(FLoopNode * Node0,FLoopNode * Node1)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275116)

<a id="sym-1275141"></a>

## UE::CADKernel::FLoopCleaner::FindAndRemoveCoincidence

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 172 · prototype

```
bool UE::CADKernel::FLoopCleaner::FindAndRemoveCoincidence(FLoopNode * & StartNode)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275115)

<a id="sym-1275142"></a>

## UE::CADKernel::FLoopCleaner::CheckAndRemovePick

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 177 · function

```
bool UE::CADKernel::FLoopCleaner::CheckAndRemovePick(const FVector2d & PreviousPoint,const FVector2d & NodeToRemovePoint,const FVector2d & NextPoint,FLoopNode & NodeToRemove)
```

AST · строки 177–197

```
179 Объявляет — double Slope = ComputeUnorientedSlope(NodeToRemovePoint, PreviousPoint, NextPoint);
180 Объявляет — bool bRemoveNode = false;
181 Если (Slope < 0.1)
183   Объявляет — double SquareDistance1 = SquareDistanceOfPointToSegment<FVector2d>(PreviousPoint, NodeToRemovePoint, NextPoint);
184   Объявляет — double SquareDistance2 = SquareDistanceOfPointToSegment<FVector2d>(NextPoint, NodeToRemovePoint, PreviousPoint);
185   Объявляет — double MinSquareDistance = FMath::Min(SquareDistance1, SquareDistance2);
186   Если (MinSquareDistance < Tolerances.SquareGeometricTolerance2)
188     Записывает в bRemoveNode значение true
192 Если (bRemoveNode)
194   Возвращает RemoveNodeOfLoop(NodeToRemove)
196 Возвращает false
```

<a id="sym-1275143"></a>

## UE::CADKernel::FLoopCleaner::CheckAndRemoveCoincidence

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 202 · function

```
bool UE::CADKernel::FLoopCleaner::CheckAndRemoveCoincidence(const FVector2d & Point0,const FVector2d & Point1,FLoopNode & NodeToRemove)
```

AST · строки 202–210

```
204 Объявляет — double SquareDistance = FVector2d::DistSquared(Point0, Point1);
205 Если (SquareDistance < Tolerances.SquareGeometricTolerance2)
207   Возвращает RemoveNodeOfLoop(NodeToRemove)
209 Возвращает false
```

<a id="sym-1275144"></a>

## UE::CADKernel::FLoopCleaner::RemoveNodeOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 215 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveNodeOfLoop(FLoopNode & NodeToRemove)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275117)

Комментарий исходника

```
@return true if the node has been deleted
```

<a id="sym-1275145"></a>

## UE::CADKernel::FLoopCleaner::FindLoopIntersections

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 217 · prototype

```
void UE::CADKernel::FLoopCleaner::FindLoopIntersections()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275109)

<a id="sym-1275146"></a>

## UE::CADKernel::FLoopCleaner::RemoveSelfIntersectionsOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 222 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveSelfIntersectionsOfLoop()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275085)

Комментарий исходника

```
@return false if the process failed => the surface cannot be meshed
```

<a id="sym-1275147"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 224 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveIntersection(TPair<double,double> & Intersection)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275095)

<a id="sym-1275148"></a>

## UE::CADKernel::FLoopCleaner::RemoveOutgoingLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 225 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveOutgoingLoop(const TPair<double,double> & Intersection,const TPair<double,double> & NextIntersection)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275087)

<a id="sym-1275149"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 226 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveIntersectionsOfSubLoop(int32 IntersectionIndex,int32 IntersectionCount)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275089)

<a id="sym-1275150"></a>

## UE::CADKernel::FLoopCleaner::RemoveOuterNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 227 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveOuterNode(const TPair<double,double> & Intersection)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275112)

<a id="sym-1275151"></a>

## UE::CADKernel::FLoopCleaner::SwapNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 228 · prototype

```
bool UE::CADKernel::FLoopCleaner::SwapNodes(const TPair<double,double> & Intersection)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275103)

<a id="sym-1275152"></a>

## UE::CADKernel::FLoopCleaner::RemovePickOrCoincidenceBetween

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 233 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemovePickOrCoincidenceBetween(FLoopNode * StartNode,FLoopNode * StopNode)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275094)

Комментарий исходника

```
@return false if the process failed => the surface cannot be meshed
```

<a id="sym-1275153"></a>

## UE::CADKernel::FLoopCleaner::TryToSwapSegmentsOrRemoveLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 246 · prototype

```
bool UE::CADKernel::FLoopCleaner::TryToSwapSegmentsOrRemoveLoop(const TPair<double,double> & Intersection)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275104)

Комментарий исходника

```
Two cases:
   - the segments of the intersection a closed parallel and in same orientation. in this case, the sub-loop is a long pick. The sub-Loop is delete
   - the loop is an inner loop closed to the border:
      _____________                _____________
  |  /             \			  |__/             \
   \/               |     =>                     |
   /\               |		   __               |
  |  \_____________/			  |  \_____________/
```

<a id="sym-1275154"></a>

## UE::CADKernel::FLoopCleaner::SwapSubLoopOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 247 · prototype

```
void UE::CADKernel::FLoopCleaner::SwapSubLoopOrientation(int32 FirstSegmentIndex,int32 LastSegmentIndex)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275106)

<a id="sym-1275155"></a>

## UE::CADKernel::FLoopCleaner::RemoveSubLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 248 · prototype

```
bool UE::CADKernel::FLoopCleaner::RemoveSubLoop(FLoopNode * StartNode,FLoopNode * EndNode)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275107)

<a id="sym-1275156"></a>

## UE::CADKernel::FLoopCleaner::MoveIntersectingSectionBehindOppositeSection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 250 · prototype

```
bool UE::CADKernel::FLoopCleaner::MoveIntersectingSectionBehindOppositeSection(LoopCleanerImpl::FLoopSection IntersectingSection,LoopCleanerImpl::FLoopSection OppositeSection)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275096)

<a id="sym-1275157"></a>

## UE::CADKernel::FLoopCleaner::MoveNodeBehindSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 251 · prototype

```
void UE::CADKernel::FLoopCleaner::MoveNodeBehindSegment(const FIsoSegment & IntersectingSegment,FLoopNode & NodeToMove)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275097)

<a id="sym-1275158"></a>

## UE::CADKernel::FLoopCleaner::MoveNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 252 · prototype

```
void UE::CADKernel::FLoopCleaner::MoveNode(FLoopNode & NodeToMove,FVector2d & NewPosition)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275108)

<a id="sym-1275159"></a>

## UE::CADKernel::FLoopCleaner::FixLoopOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 254 · prototype

```
void UE::CADKernel::FLoopCleaner::FixLoopOrientation()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275083)

<a id="sym-1275160"></a>

## UE::CADKernel::FLoopCleaner::GetLoopOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 255 · prototype

```
EOrientation UE::CADKernel::FLoopCleaner::GetLoopOrientation(const FLoopNode * StartNode)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275122)

<a id="sym-1275161"></a>

## UE::CADKernel::FLoopCleaner::TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 265 · prototype

```
bool UE::CADKernel::FLoopCleaner::TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments(const FIsoSegment & IntersectingSegment,FIsoSegment & Segment)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275079)

Комментарий исходника

```
Segment and the segment next (or before Segment) are intersecting IntersectingSegment
The common node is moved
```

<a id="sym-1275162"></a>

## UE::CADKernel::FLoopCleaner::RemoveIntersectionByMovingOutsideSegmentNodeInside

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 266 · prototype

```
void UE::CADKernel::FLoopCleaner::RemoveIntersectionByMovingOutsideSegmentNodeInside(const FIsoSegment & IntersectingSegment,const FIsoSegment & Segment,bool bIsSameInnerLoop)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275082)

<a id="sym-1275163"></a>

## UE::CADKernel::FLoopCleaner::OffsetSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 271 · prototype

```
void UE::CADKernel::FLoopCleaner::OffsetSegment(FIsoSegment & Segment,FSegment2D & Segment2D,FSegment2D & IntersectingSegment2D)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275080)

<a id="sym-1275164"></a>

## UE::CADKernel::FLoopCleaner::OffsetNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 272 · prototype

```
void UE::CADKernel::FLoopCleaner::OffsetNode(FLoopNode & Node,FSegment2D & IntersectingSegment2D)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275081)

<a id="sym-1275165"></a>

## UE::CADKernel::FLoopCleaner::SwapSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 279 · prototype

```
void UE::CADKernel::FLoopCleaner::SwapSegments(FIsoSegment & Segment0,FIsoSegment & Segment1)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275105)

<a id="sym-1275166"></a>

## UE::CADKernel::FLoopCleaner::IsAPinch

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 281 · prototype

```
bool UE::CADKernel::FLoopCleaner::IsAPinch(const LoopCleanerImpl::FPinchIntersectionContext & Contex) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275100)

<a id="sym-1275167"></a>

## UE::CADKernel::FLoopCleaner::DisconnectCoincidentNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 292 · prototype

```
bool UE::CADKernel::FLoopCleaner::DisconnectCoincidentNodes(const LoopCleanerImpl::FPinchIntersectionContext & Contex)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275101)

Комментарий исходника

```
OppositeCase:
       __________        ___________ 
      |__     ___|      |__      ___|
         \   /             \    /
          o o        =>     o  o
       __/   \___		__/    \___
```

<a id="sym-1275168"></a>

## UE::CADKernel::FLoopCleaner::DisconnectCrossingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 304 · prototype

```
bool UE::CADKernel::FLoopCleaner::DisconnectCrossingSegments(LoopCleanerImpl::FPinchIntersectionContext & Context)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275102)

Комментарий исходника

```
CrossingCase:
          --<-    ->--       --<-    --<-
          |   \  /   |       |   \  /   |
          |    oo    |   =>  |    o     |
          |   /  \   |       |          |
          -->-    -<--       |     o    |
								|   /  \   |
                             -->-    ->--
```

<a id="sym-1275169"></a>

## UE::CADKernel::FLoopCleaner::MovePickBehind

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 312 · prototype

```
bool UE::CADKernel::FLoopCleaner::MovePickBehind(const TPair<double,double> & Intersection,bool bKeyIsExtremity)
```

Комментарий исходника

```
Case:  o_________o          o_________o
            o         =>
         __/ \___		        o
							 __/ \___
```

<a id="sym-1275170"></a>

## UE::CADKernel::FLoopCleaner::CheckMainLoopConsistency

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 319 · prototype

```
bool UE::CADKernel::FLoopCleaner::CheckMainLoopConsistency()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275121)

<a id="sym-1275171"></a>

## UE::CADKernel::FLoopCleaner::GetNodeAt

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 321 · function

```
FLoopNode * UE::CADKernel::FLoopCleaner::GetNodeAt(int32 Index)
```

AST · строки 321–338

```
323 Цикл с условием — while (Index >= NodesOfLoopCount)
325   Обновляет Index операцией -= с NodesOfLoopCount
328 Объявляет — FLoopNode* Node = NodesOfLoop[Index];
329 Если (Node->IsDelete())
331   Ветка препроцессора — #ifdef GET_NODE_AT
332     Вызывает Wait()
334   Возвращает nullptr
337 Возвращает Node
```

<a id="sym-1275172"></a>

## UE::CADKernel::FLoopCleaner::NextSegmentIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 340 · function

```
int32 UE::CADKernel::FLoopCleaner::NextSegmentIndex(int32 StartIndex)
```

AST · строки 340–344

```
342 Операция — ++StartIndex
343 Возвращает FitSegmentIndex(StartIndex)
```

<a id="sym-1275173"></a>

## UE::CADKernel::FLoopCleaner::NextIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 346 · function

```
int32 UE::CADKernel::FLoopCleaner::NextIndex(int32 StartIndex)
```

AST · строки 346–350

```
348 Операция — ++StartIndex
349 Возвращает FitNodeIndex(StartIndex)
```

<a id="sym-1275174"></a>

## UE::CADKernel::FLoopCleaner::FitNodeIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 352 · function

```
int32 UE::CADKernel::FLoopCleaner::FitNodeIndex(int32 Index)
```

AST · строки 352–359

```
354 Цикл с условием — while (Index >= NodesOfLoopCount)
356   Обновляет Index операцией -= с NodesOfLoopCount
358 Возвращает Index
```

<a id="sym-1275175"></a>

## UE::CADKernel::FLoopCleaner::FitSegmentIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 361 · function

```
int32 UE::CADKernel::FLoopCleaner::FitSegmentIndex(int32 Index)
```

AST · строки 361–368

```
363 Цикл с условием — while (Index >= NextLoopFirstSegmentIndex)
365   Обновляет Index операцией -= с SegmentCount
367 Возвращает Index
```

<a id="sym-1275176"></a>

## UE::CADKernel::FLoopCleaner::Fill

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 370 · prototype

```
bool UE::CADKernel::FLoopCleaner::Fill(LoopCleanerImpl::FPinchIntersectionContext & Context)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275098)

<a id="sym-1275177"></a>

## UE::CADKernel::FLoopCleaner::GetLoopNodeStartingFrom

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 372 · function

```
void UE::CADKernel::FLoopCleaner::GetLoopNodeStartingFrom(FLoopNode * StartNode,TArray<FLoopNode * > & Loop)
```

AST · строки 372–381

```
374 Объявляет — FLoopNode* Node = StartNode;
375 Вызывает Loop.Empty(LoopNodes.Num())
376 Вызывает Loop.Add(StartNode)
377 Цикл — for (Node = GetNext(Node); Node != StartNode; Node = GetNext(Node))
379   Вызывает Loop.Add(Node)
```

<a id="sym-1275178"></a>

## UE::CADKernel::FLoopCleaner::UpdateNodesOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 383 · function

```
bool UE::CADKernel::FLoopCleaner::UpdateNodesOfLoop()
```

AST · строки 383–392

```
385 Вызывает LoopCleanerImpl::RemoveDeletedNodes(NodesOfLoop)
386 Записывает в NodesOfLoopCount значение NodesOfLoop.Num()
387 Если (NodesOfLoopCount < 3)
389   Возвращает false
391 Возвращает true
```

<a id="sym-1275179"></a>

## UE::CADKernel::FLoopCleaner::UpdateNextLoopFirstSegmentIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 397 · function

```
void UE::CADKernel::FLoopCleaner::UpdateNextLoopFirstSegmentIndex(int32 NewLoopIndex)
```

AST · строки 397–407

```
399 Записывает в NextLoopFirstSegmentIndex значение LoopSegments.IndexOfByPredicate([&](FIsoSegment* Segment) { return ((FLoopNode&)Segment->GetFirstNode()).GetLoopIndex() > NewLoopIndex; })
402 Если (NextLoopFirstSegmentIndex == INDEX_NONE)
404   Записывает в NextLoopFirstSegmentIndex значение LoopSegments.Num()
406 Записывает в SegmentCount значение NextLoopFirstSegmentIndex - StartSegmentIndex
```

<a id="sym-1275180"></a>

## UE::CADKernel::FLoopCleaner::UpdateNextLoopFirstSegmentIndex::__anoneb65faf80202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 399 · function

```
UE::CADKernel::FLoopCleaner::UpdateNextLoopFirstSegmentIndex::__anoneb65faf80202(FIsoSegment* Segment)
```

Лямбда AST · строки 399–401

```
399 Захват лямбды — [&]
400 Возвращает ((FLoopNode&)Segment->GetFirstNode()).GetLoopIndex() > NewLoopIndex
```

<a id="sym-1275181"></a>

## UE::CADKernel::FLoopCleaner::RemoveSegmentOfLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 409 · function

```
void UE::CADKernel::FLoopCleaner::RemoveSegmentOfLoops(FIsoSegment * Segment)
```

AST · строки 409–414

```
411 Вызывает LoopSegments.RemoveSingle(Segment)
412 Операция — NextLoopFirstSegmentIndex--
413 Операция — SegmentCount--
```

<a id="sym-1275182"></a>

## UE::CADKernel::FLoopCleaner::DisplayIntersection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/LoopCleaner.h, строка 417 · function

```
void UE::CADKernel::FLoopCleaner::DisplayIntersection(const TPair<double,double> & Intersection)
```

AST · строки 417–436

```
419 Если (bDisplay)
421   Объявляет — F3DDebugSession _(FString::Printf(TEXT("Intersection %f %f"), Intersection.Key, Intersection.Value));
423   Объявляет — FLoopNode* Segment0End = GetNodeAt(NextIndex((int32)Intersection.Key));
424   Объявляет — FLoopNode* Segment1Start = GetNodeAt((int32)Intersection.Value);
426   Если (Segment0End == nullptr || Segment1Start == nullptr)
428     Завершает вызов без значения
431   Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Segment0End, *GetPrevious(Segment0End), 0, EVisuProperty::RedCurve)
432   Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Segment1Start, *GetNext(Segment1Start), 0, EVisuProperty::RedCurve)
433   Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *GetPrevious(Segment0End), 0, EVisuProperty::RedPoint)
434   Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Segment1Start, 0, EVisuProperty::RedPoint)
```

<a id="sym-1275183"></a>

## UE::CADKernel::FEdgeMesh::GetElementLengths

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Mesh.cpp, строка 14 · function

```
TArray<double> UE::CADKernel::FEdgeMesh::GetElementLengths() const
```

AST · строки 14–22

```
16 Объявляет — const FTopologicalEdge& Edge = static_cast<const FTopologicalEdge&>(TopologicalEntity);
17 Объявляет — const TArray<FVector>& MeshInnerNodes = GetNodeCoordinates();
19 Объявляет — const FVector& StartNode = Edge.GetStartVertex()->GetCoordinates();
20 Объявляет — const FVector& EndNode = Edge.GetEndVertex()->GetCoordinates();
21 Возвращает PolylineTools::ComputePolylineSegmentLengths(StartNode, MeshInnerNodes, EndNode)
```

<a id="sym-1275184"></a>

## UE::CADKernel::FMesh::RegisterCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Mesh.cpp, строка 24 · function

```
int32 UE::CADKernel::FMesh::RegisterCoordinates()
```

AST · строки 24–29

```
26 Вызывает ModelMesh.RegisterCoordinates(NodeCoordinates, StartNodeId, MeshModelIndex)
27 Записывает в LastNodeIndex значение StartNodeId + (int32)NodeCoordinates.Num()
28 Возвращает StartNodeId
```

<a id="sym-1275185"></a>

## UE::CADKernel::FMesh::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Mesh.cpp, строка 33 · function

```
FInfoEntity & UE::CADKernel::FMesh::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 33–39

```
35 Возвращает FEntityGeom::GetInfo(Info) .Add(TEXT("Geometric Entity"), (FEntity&) GetGeometricEntity()) .Add(TEXT("Mesh model"), (FEntity&) GetMeshModel()) .Add(TEXT("Node Num"), (int32) NodeCoordinates.Num())
```

<a id="sym-1275186"></a>

## UE::CADKernel::FModelMesh::AddCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMesh.cpp, строка 15 · function

```
void UE::CADKernel::FModelMesh::AddCriterion(TSharedPtr<FCriterion> & Criterion)
```

AST · строки 15–36

```
17 Вызывает Criteria.Add(Criterion)
18 Выбор ветви — switch (Criterion->GetCriterionType())
20   Ветка ECriterion::MinSize
21     Записывает в MinSize значение Criterion->Value()
22     Выходит из ближайшего цикла или switch — break;
23   Ветка ECriterion::MaxSize
24     Записывает в MaxSize значение Criterion->Value()
25     Выходит из ближайшего цикла или switch — break;
26   Ветка ECriterion::Angle
27     Записывает в MaxAngle значение Criterion->Value()
28     Выходит из ближайшего цикла или switch — break;
29   Ветка ECriterion::Sag
30     Записывает в Sag значение Criterion->Value()
31     Выходит из ближайшего цикла или switch — break;
32   Ветка ECriterion::CADCurvature
33     Записывает в QuadAnalyse значение true
34     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1275187"></a>

## UE::CADKernel::FModelMesh::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMesh.cpp, строка 39 · function

```
FInfoEntity & UE::CADKernel::FModelMesh::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 39–45

```
41 Возвращает FEntityGeom::GetInfo(Info) .Add(TEXT("Surface Meshes"), FaceMeshes) .Add(TEXT("Edge Meshes"), EdgeMeshes) .Add(TEXT("Vertex Meshes"), VertexMeshes)
```

<a id="sym-1275188"></a>

## UE::CADKernel::FModelMesh::GetMeshOfVertexNodeId

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMesh.cpp, строка 48 · function

```
const FVertexMesh * UE::CADKernel::FModelMesh::GetMeshOfVertexNodeId(const int32 Ident) const
```

AST · строки 48–58

```
50 Перебор — for (const FVertexMesh* VertexMesh : VertexMeshes)
52   Если (Ident == VertexMesh->GetStartVertexId())
54     Возвращает VertexMesh
57 Возвращает nullptr
```

<a id="sym-1275189"></a>

## UE::CADKernel::FModelMesh::GetNodeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMesh.cpp, строка 60 · function

```
void UE::CADKernel::FModelMesh::GetNodeCoordinates(TArray<FVector> & NodeCoordinates) const
```

AST · строки 60–68

```
62 Вызывает NodeCoordinates.Reserve(LastIdUsed + 1)
64 Перебор — for (const TArray<FVector>* PointArray : GlobalPointCloud)
66   Вызывает NodeCoordinates.Insert(*PointArray, NodeCoordinates.Num())
```

<a id="sym-1275190"></a>

## UE::CADKernel::FModelMesh::GetNodeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMesh.cpp, строка 70 · function

```
void UE::CADKernel::FModelMesh::GetNodeCoordinates(TArray<FVector3f> & NodeCoordinates) const
```

AST · строки 70–81

```
72 Вызывает NodeCoordinates.Reserve(LastIdUsed)
74 Перебор — for (const TArray<FVector>* PointArray : GlobalPointCloud)
76   Перебор — for (const FVector& Point : *PointArray)
78     Вызывает NodeCoordinates.Emplace(Point.X, Point.Y, Point.Z)
```

<a id="sym-1275191"></a>

## UE::CADKernel::FModelMesh::GetMeshes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMesh.cpp, строка 83 · function

```
const TArray<FMesh * > & UE::CADKernel::FModelMesh::GetMeshes() const
```

Границы Ctags · строки 83–94

```
85 Если (FaceMeshes.Num())
87   Возвращает (TArray<FMesh*>&) FaceMeshes
89 Если (EdgeMeshes.Num())
91   Возвращает (TArray<FMesh*>&) EdgeMeshes
93 Возвращает (TArray<FMesh*>&) VertexMeshes
```

<a id="sym-1275192"></a>

## UE::CADKernel::FModelMesh::GetTriangleCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMesh.cpp, строка 96 · function

```
int32 UE::CADKernel::FModelMesh::GetTriangleCount() const
```

AST · строки 96–104

```
98 Объявляет — int32 TriangleCount = 0;
99 Перебор — for (const FFaceMesh* FaceMesh : FaceMeshes)
101   Обновляет TriangleCount операцией += с FaceMesh->TrianglesVerticesIndex.Num() / 3
103 Возвращает TriangleCount
```

<a id="sym-1275193"></a>

## UE::CADKernel::FModelMeshAnalyzer::BuildMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.cpp, строка 19 · function

```
void UE::CADKernel::FModelMeshAnalyzer::BuildMesh()
```

AST · строки 19–94

```
21 Вызывает ModelMesh.GetNodeCoordinates(NodeCoordinates)
23 Объявляет — int32 TriangleCount = 0;
24 Перебор — for (const FFaceMesh* FaceMesh : ModelMesh.GetFaceMeshes())
26   Обновляет TriangleCount операцией += с FaceMesh->TrianglesVerticesIndex.Num() / 3
29 Вызывает Triangles.Reserve(TriangleCount)
30 Вызывает Edges.Reserve(TriangleCount*3)
32 Объявляет — TMap<uint32, Analyzer::FEdge*> EdgeMap;
33 Вызывает EdgeMap.Reserve(TriangleCount * 3)
35 Объявляет — TFunction<Analyzer::FEdge*(uint32, uint32)> FindOrBuildEdge = [&](uint32 VertexIndex0, uint32 VertexIndex1) -> Analyzer::FEdge* { uint32 EdgeVertexIndex0; uint32 EdgeVertexIndex1; FMath::GetMinMax(VertexIndex0, VertexIndex1, EdgeVertexIndex0, EdgeVertexIndex1); uint32 EdgeHash = HashCombine(EdgeVertexIndex0, EdgeVertexIndex1); Analyzer::FEdge** EdgePtr = EdgeMap.Find(EdgeHash); if (EdgePtr != nullptr) { return *EdgePtr; } Analyzer::FEdge& Edge = Edges.Emplace_GetRef(EdgeVertexIndex0, EdgeVertexIndex1); EdgeMap.Add(EdgeHash, &Edge); return &Edge; };
52 Перебор — for (const FFaceMesh* FaceMesh : ModelMesh.GetFaceMeshes())
54   Объявляет — const TArray<int32>& TrianglesVerticesIndex = FaceMesh->TrianglesVerticesIndex;
55   Объявляет — const TArray<int32>& VerticesGlobalIndex = FaceMesh->VerticesGlobalIndex;
56   Объявляет — const TArray<FVector3f>& FaceNormals = FaceMesh->Normals;
58   Цикл — for (int32 Index = 0; Index < FaceMesh->TrianglesVerticesIndex.Num(); Index += 3)
60     Объявляет — uint32 Vertices[3];
61     Записывает в Vertices[0] значение VerticesGlobalIndex[TrianglesVerticesIndex[Index + 0]]
62     Записывает в Vertices[1] значение VerticesGlobalIndex[TrianglesVerticesIndex[Index + 1]]
63     Записывает в Vertices[2] значение VerticesGlobalIndex[TrianglesVerticesIndex[Index + 2]]
65     Объявляет — Analyzer::FEdge* TriangleEdges[3];
66     Записывает в TriangleEdges[0] значение FindOrBuildEdge(Vertices[0], Vertices[1])
67     Записывает в TriangleEdges[1] значение FindOrBuildEdge(Vertices[1], Vertices[2])
68     Записывает в TriangleEdges[2] значение FindOrBuildEdge(Vertices[2], Vertices[0])
70     Объявляет — FVector3f Normals[3];
71     Цикл — for (uint32 NormalI = 0; NormalI < 3; ++NormalI)
73       Записывает в Normals[NormalI] значение FaceNormals[TrianglesVerticesIndex[Index + NormalI]]
76     Объявляет — Analyzer::FTriangle& Triangle = Triangles.Emplace_GetRef(Vertices, TriangleEdges, Normals, FaceMesh);
78     Цикл — for (uint32 EdgeI = 0; EdgeI < 3; ++EdgeI)
80       Вызывает TriangleEdges[EdgeI]->AddTriangle(Triangle)
85 Вызывает VertexToEdges.SetNum(NodeCoordinates.Num())
86 Перебор — for (Analyzer::FEdge& Edge : Edges)
88   Если (Edge.TriangleCount != 2)
90     Вызывает VertexToEdges[Edge.VertexIndices[0]].Add(&Edge)
91     Вызывает VertexToEdges[Edge.VertexIndices[1]].Add(&Edge)
```

<a id="sym-1275194"></a>

## UE::CADKernel::FModelMeshAnalyzer::BuildMesh::__anonab4629230102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.cpp, строка 36 · function

```
Analyzer::FEdge * UE::CADKernel::FModelMeshAnalyzer::BuildMesh::__anonab4629230102(uint32 VertexIndex0, uint32 VertexIndex1)
```

Лямбда AST · строки 36–50

```
35 Захват лямбды — [&]
37 Объявляет — uint32 EdgeVertexIndex0;
38 Объявляет — uint32 EdgeVertexIndex1;
39 Вызывает FMath::GetMinMax(VertexIndex0, VertexIndex1, EdgeVertexIndex0, EdgeVertexIndex1)
40 Объявляет — uint32 EdgeHash = HashCombine(EdgeVertexIndex0, EdgeVertexIndex1);
41 Объявляет — Analyzer::FEdge** EdgePtr = EdgeMap.Find(EdgeHash);
42 Если (EdgePtr != nullptr)
44   Возвращает *EdgePtr
46 Объявляет — Analyzer::FEdge& Edge = Edges.Emplace_GetRef(EdgeVertexIndex0, EdgeVertexIndex1);
47 Вызывает EdgeMap.Add(EdgeHash, &Edge)
49 Возвращает &Edge
```

<a id="sym-1275195"></a>

## UE::CADKernel::FModelMeshAnalyzer::ComputeBorderCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.cpp, строка 96 · function

```
void UE::CADKernel::FModelMeshAnalyzer::ComputeBorderCount(int32 & OutBorderCount,int32 & OutNonManifoldCount) const
```

AST · строки 96–116

```
98 Записывает в OutBorderCount значение 0
99 Записывает в OutNonManifoldCount значение 0
100 Перебор — for (const Analyzer::FEdge& Edge : Edges)
102   Выбор ветви — switch (Edge.TriangleCount)
104     Ветка 1
105       Операция — OutBorderCount++
106       Выходит из ближайшего цикла или switch — break;
108     Ветка 2
109       Выходит из ближайшего цикла или switch — break;
111     Ветка default
112       Операция — OutNonManifoldCount++
113       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1275196"></a>

## UE::CADKernel::FModelMeshAnalyzer::ComputeMeshGapCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.cpp, строка 118 · function

```
void UE::CADKernel::FModelMeshAnalyzer::ComputeMeshGapCount(int32 & OutCycleCount,int32 & OutChainCount) const
```

AST · строки 118–178

```
120 Записывает в OutCycleCount значение 0
121 Записывает в OutChainCount значение 0
122 Перебор — for (const Analyzer::FEdge& Edge : Edges)
124   Если (Edge.TriangleCount == 2)
126     Переходит к следующей итерации — continue;
129   Если (Edge.HasMarker1())
131     Переходит к следующей итерации — continue;
133   Вызывает Edge.SetMarker1()
135   Объявляет — uint32 FirstVertex = Edge.VertexIndices[0];
136   Объявляет — uint32 NextVertex = Edge.VertexIndices[1];
138   Объявляет — const Analyzer::FEdge* NextEdge = &Edge;
140   Объявляет — bool bIsCycle = true;
141   Цикл с условием — while (NextVertex != FirstVertex)
143     Если (VertexToEdges[NextVertex].Num() != 2)
145       Если (!bIsCycle)
147         Выходит из ближайшего цикла или switch — break;
149       Иначе
151         Вызывает Swap(NextVertex, FirstVertex)
152         Записывает в bIsCycle значение false
155     Иначе
157       Записывает в NextEdge значение VertexToEdges[NextVertex][0] == NextEdge ? VertexToEdges[NextVertex][1] : VertexToEdges[NextVertex][0]
158       Вызывает NextEdge->SetMarker1()
159       Записывает в NextVertex значение NextEdge->OtherVertexIndex(NextVertex)
163   Если (bIsCycle)
165     Операция — OutCycleCount++
167   Иначе
169     Операция — OutChainCount++
173 Перебор — for (const Analyzer::FEdge& Edge : Edges)
175   Вызывает Edge.ResetMarker1()
```

<a id="sym-1275197"></a>

## UE::CADKernel::FModelMeshAnalyzer::ComputeMaxAngle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.cpp, строка 180 · function

```
double UE::CADKernel::FModelMeshAnalyzer::ComputeMaxAngle() const
```

AST · строки 180–206

```
182 Объявляет — double MaxAngle = 0;
184 Перебор — for (const Analyzer::FEdge& Edge : Edges)
186   Если (Edge.TriangleCount != 2)
188     Переходит к следующей итерации — continue;
191   Если (Edge.Triangles[0]->FaceMesh != Edge.Triangles[1]->FaceMesh)
193     Переходит к следующей итерации — continue;
196   Объявляет — FVector Normal0 = Edge.Triangles[0]->ComputeNormal(NodeCoordinates);
197   Объявляет — FVector Normal1 = Edge.Triangles[1]->ComputeNormal(NodeCoordinates);
199   Объявляет — double Angle = FVectorUtil::ComputeAngle(Normal0, Normal1);
200   Если (Angle > MaxAngle)
202     Записывает в MaxAngle значение Angle
205 Возвращает MaxAngle
```

<a id="sym-1275198"></a>

## UE::CADKernel::FModelMeshAnalyzer::CheckOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.cpp, строка 208 · function

```
bool UE::CADKernel::FModelMeshAnalyzer::CheckOrientation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–211

```
210 Возвращает true
```

<a id="sym-1275199"></a>

## UE::CADKernel::Analyzer::FTriangle::ComputeNormal

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.cpp, строка 213 · function

```
FVector UE::CADKernel::Analyzer::FTriangle::ComputeNormal(const TArray<FVector> & NodeCoordinates) const
```

Границы Ctags · строки 213–216

```
215 Возвращает UE::CADKernel::FTriangle(NodeCoordinates[Vertices[0]], NodeCoordinates[Vertices[1]], NodeCoordinates[Vertices[2]]).ComputeNormal()
```

<a id="sym-1275200"></a>

## UE::CADKernel::Analyzer::FTriangle::FTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 28 · function

```
UE::CADKernel::Analyzer::FTriangle::FTriangle(uint32 * InVertices,FEdge ** InEdges,FVector3f * InNormals,const FFaceMesh * InFaceMesh)
```

AST · строки 28–43

```
29 Инициализирует — : FaceMesh(InFaceMesh)
31 Цикл — for (int32 Index = 0; Index < 3; ++Index)
33   Записывает в Vertices[Index] значение InVertices[Index]
35 Цикл — for (int32 Index = 0; Index < 3; ++Index)
37   Записывает в Edges[Index] значение InEdges[Index]
39 Цикл — for (int32 Index = 0; Index < 3; ++Index)
41   Записывает в Normals[Index] значение InNormals[Index]
```

<a id="sym-1275201"></a>

## UE::CADKernel::Analyzer::FTriangle::ComputeNormal

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 45 · prototype

```
FVector UE::CADKernel::Analyzer::FTriangle::ComputeNormal(const TArray<FVector> & NodeCoordinates) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275199)

<a id="sym-1275202"></a>

## UE::CADKernel::Analyzer::FEdge::FEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 55 · function

```
UE::CADKernel::Analyzer::FEdge::FEdge(uint32 Index0,uint32 Index1)
```

AST · строки 55–59

```
57 Записывает в VertexIndices[0] значение Index0
58 Записывает в VertexIndices[1] значение Index1
```

<a id="sym-1275203"></a>

## UE::CADKernel::Analyzer::FEdge::AddTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 61 · function

```
void UE::CADKernel::Analyzer::FEdge::AddTriangle(FTriangle & Triangle)
```

AST · строки 61–68

```
63 Если (TriangleCount < MaxTraingleStoredCount)
65   Записывает в Triangles[TriangleCount] значение &Triangle
67 Операция — TriangleCount++
```

<a id="sym-1275204"></a>

## UE::CADKernel::Analyzer::FEdge::OtherVertexIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 70 · function

```
uint32 UE::CADKernel::Analyzer::FEdge::OtherVertexIndex(uint32 Index) const
```

AST · строки 70–73

```
72 Возвращает Index == VertexIndices[0] ? VertexIndices[1] : VertexIndices[0]
```

<a id="sym-1275205"></a>

## UE::CADKernel::FModelMeshAnalyzer::FModelMeshAnalyzer

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 88 · function

```
UE::CADKernel::FModelMeshAnalyzer::FModelMeshAnalyzer(const FModelMesh & InModelMesh)
```

AST · строки 88–91

```
89 Инициализирует — : ModelMesh(InModelMesh)
90 Пустое тело функции.
```

<a id="sym-1275206"></a>

## UE::CADKernel::FModelMeshAnalyzer::BuildMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 93 · prototype

```
void UE::CADKernel::FModelMeshAnalyzer::BuildMesh()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275193)

<a id="sym-1275207"></a>

## UE::CADKernel::FModelMeshAnalyzer::ComputeBorderCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 95 · prototype

```
void UE::CADKernel::FModelMeshAnalyzer::ComputeBorderCount(int32 & OutBorderCount,int32 & OutNonManifoldCount) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275195)

<a id="sym-1275208"></a>

## UE::CADKernel::FModelMeshAnalyzer::ComputeMeshGapCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 96 · prototype

```
void UE::CADKernel::FModelMeshAnalyzer::ComputeMeshGapCount(int32 & OutCycleCount,int32 & OutChainCount) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275196)

<a id="sym-1275209"></a>

## UE::CADKernel::FModelMeshAnalyzer::ComputeMaxAngle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 97 · prototype

```
double UE::CADKernel::FModelMeshAnalyzer::ComputeMaxAngle() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275197)

<a id="sym-1275210"></a>

## UE::CADKernel::FModelMeshAnalyzer::CheckOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ModelMeshAnalyzer.h, строка 98 · prototype

```
bool UE::CADKernel::FModelMeshAnalyzer::CheckOrientation() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275198)

<a id="sym-1275211"></a>

## UE::CADKernel::FThinZone2DFinder::FindCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 18 · function

```
void UE::CADKernel::FThinZone2DFinder::FindCloseSegments()
```

AST · строки 18–219

```
20 Объявляет — TFunction<double()> ComputeMaxSegmentLength = [&]()-> double { double MaxLength = 0; for (const FEdgeSegment* Segment : LoopSegments) { double Length = Segment->GetLength(); if (Length > MaxLength) { MaxLength = Length; } } MaxLength *= 1.01; return MaxLength; };
35 Объявляет — const double MaxSegmentLength = ComputeMaxSegmentLength();
36 Объявляет — const double MaxSpace = FMath::Max(MaxSegmentLength, FinderTolerance * 1.01);
37 Объявляет — const double MaxSquareSpace = 4 * FMath::Square(MaxSpace);
38 Объявляет — const double MaxSpacePlusLength = 1.1 * (MaxSpace + MaxSegmentLength);
41 Объявляет — TArray<FEdgeSegment*> SortedThinZoneSegments = LoopSegments;
42 Вызывает Algo::Sort(SortedThinZoneSegments, [](FEdgeSegment* SegmentA, FEdgeSegment* SegmentB) { return (SegmentA->GetAxeMin() < SegmentB->GetAxeMin()); })
47 Ветка препроцессора — #ifdef DEBUG_FIND_CLOSE_SEGMENTS
48   Объявляет — F3DDebugSession _(bDisplay, ("Close Segments"));
49   Объявляет — int32 SegmentID = 102;
50   Объявляет — int32 SegmentIndex = 0;
55 Объявляет — int32 SegmentToBeginIndex = 0;
56 Перебор — for (FEdgeSegment* Segment : SortedThinZoneSegments)
58   Объявляет — FTopologicalLoop* SegmentLoop = nullptr;
59   Если (Segment->IsInner())
61     Записывает в SegmentLoop значение Segment->GetEdge()->GetLoop()
63   Иначе
65     Записывает в SegmentLoop значение nullptr
68   Объявляет — const FVector2d SegmentMiddle = Segment->GetCenter();
70   Объявляет — FVector2d ClosePoint;
71   Объявляет — FEdgeSegment* CloseSegment = nullptr;
98   Объявляет — const double SegmentMinMin = Segment->GetAxeMin() - MaxSpacePlusLength;
99   Объявляет — const double SegmentMiddleMax = FVectorUtil::DiagonalAxisCoordinate(SegmentMiddle) + MaxSpacePlusLength;
100   Объявляет — double MinSquareThickness = HUGE_VALUE;
102   Ветка препроцессора — #ifdef DEBUG_FIND_CLOSE_SEGMENTS_
103     Если (SegmentIndex == SegmentID)
105       Объявляет — F3DDebugSession _(bDisplay, FString::Printf(TEXT("Segment %d"), SegmentIndex));
106       Вызывает ThinZone::DisplayEdgeSegment(Segment, EVisuProperty::RedCurve)
107       Вызывает Wait()
110   Цикл — for (int32 CandidateIndex = SegmentToBeginIndex; CandidateIndex < SortedThinZoneSegments.Num(); ++CandidateIndex)
113     Объявляет — FEdgeSegment* Candidate = SortedThinZoneSegments[CandidateIndex];
114     Если (Candidate == Segment)
116       Переходит к следующей итерации — continue;
120     Если (SegmentLoop == Candidate->GetEdge()->GetLoop())
122       Переходит к следующей итерации — continue;
126     Объявляет — const double CandidateSegmentMin = Candidate->GetAxeMin();
128     Если (CandidateSegmentMin < SegmentMinMin)
130       Записывает в SegmentToBeginIndex значение CandidateIndex
131       Переходит к следующей итерации — continue;
136     Если (CandidateSegmentMin > SegmentMiddleMax)
138       Выходит из ближайшего цикла или switch — break;
141     Объявляет — const FVector2d& FirstPointCandidate = Candidate->GetExtemity(ELimit::Start);
145     Объявляет — const double SquareDistance = FVector2d::DistSquared(SegmentMiddle, FirstPointCandidate);
146     Если (SquareDistance > MaxSquareSpace)
148       Переходит к следующей итерации — continue;
154     Объявляет — const double Slope = Segment->ComputeUnorientedSlopeOf(Candidate);
155     Если (Slope < Slope::ThreeQuaterPiSlope)
157       Переходит к следующей итерации — continue;
161     Объявляет — const FVector2d& SecondPointCandidate = Candidate->GetExtemity(ELimit::End);
162     Объявляет — double Coordinate;
163     Объявляет — const FVector2d Projection = ProjectPointOnSegment<FVector2d>(SegmentMiddle, FirstPointCandidate, SecondPointCandidate, Coordinate, true);
165     Ветка препроцессора — #ifdef DEBUG_FIND_CLOSE_SEGMENTS_
166       Если (SegmentIndex == SegmentID)
168         Объявляет — F3DDebugSession _(bDisplay, FString::Printf(TEXT("Candidate %d %d Dist2"), SegmentIndex, CandidateIndex));
169         Вызывает ThinZone::DisplayEdgeSegmentAndProjection(Segment, Candidate, EVisuProperty::BlueCurve, EVisuProperty::BlueCurve, EVisuProperty::RedCurve)
173     Объявляет — const double SquareDistance = FVector2d::DistSquared(SegmentMiddle, Projection);
174     Если (SquareDistance > SquareFinderTolerance)
176       Переходит к следующей итерации — continue;
179     Если (MinSquareThickness > SquareDistance)
182       Объявляет — const double Slope = Candidate->ComputeOrientedSlopeOf(SegmentMiddle, Projection);
183       Если (Slope < 0)
185         Ветка препроцессора — #ifdef DEBUG_FIND_CLOSE_SEGMENTS_
186           Объявляет — F3DDebugSession _(bDisplay, FString::Printf(TEXT("Candidate %f outer side criteria"), Slope));
187           Вызывает ThinZone::DisplayEdgeSegmentAndProjection(Segment, Candidate, EVisuProperty::RedCurve, EVisuProperty::RedCurve, EVisuProperty::YellowCurve)
189         Переходит к следующей итерации — continue;
192       Записывает в MinSquareThickness значение SquareDistance
193       Записывает в ClosePoint значение Projection
194       Записывает в CloseSegment значение Candidate
198   Если (CloseSegment)
200     Вызывает Segment->SetCloseSegment(CloseSegment, MinSquareThickness)
202     Ветка препроцессора — #ifdef DEBUG_FIND_CLOSE_SEGMENTS
203       Если (bDisplay)
205         Если (SegmentIndex == SegmentID)
207           Вызывает Wait()
210         Объявляет — F3DDebugSession _(bDisplay, FString::Printf(TEXT("Close Segment %d"), SegmentIndex));
211         Вызывает ThinZone::DisplayEdgeSegmentAndProjection(Segment, CloseSegment, EVisuProperty::BlueCurve, EVisuProperty::BlueCurve, EVisuProperty::RedCurve)
215   Ветка препроцессора — #ifdef DEBUG_FIND_CLOSE_SEGMENTS
216     Операция — SegmentIndex++
```

<a id="sym-1275212"></a>

## UE::CADKernel::FThinZone2DFinder::FindCloseSegments::__anone3bf581c0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 21 · function

```
double UE::CADKernel::FThinZone2DFinder::FindCloseSegments::__anone3bf581c0102()
```

Лямбда AST · строки 21–33

```
20 Захват лямбды — [&]
22 Объявляет — double MaxLength = 0;
23 Перебор — for (const FEdgeSegment* Segment : LoopSegments)
25   Объявляет — double Length = Segment->GetLength();
26   Если (Length > MaxLength)
28     Записывает в MaxLength значение Length
31 Обновляет MaxLength операцией *= с 1.01
32 Возвращает MaxLength
```

<a id="sym-1275213"></a>

## UE::CADKernel::FThinZone2DFinder::FindCloseSegments::__anone3bf581c0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 43 · function

```
UE::CADKernel::FThinZone2DFinder::FindCloseSegments::__anone3bf581c0202(FEdgeSegment* SegmentA, FEdgeSegment* SegmentB)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает (SegmentA->GetAxeMin() < SegmentB->GetAxeMin())
```

<a id="sym-1275214"></a>

## UE::CADKernel::FThinZone2DFinder::FindCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 221 · function

```
void UE::CADKernel::FThinZone2DFinder::FindCloseSegments(const TArray<FEdgeSegment * > & Segments,const TArray<const TArray<FEdgeSegment * > * > & OppositeSides)
```

AST · строки 221–295

```
223 Ветка препроцессора — #ifdef DEBUG_FIND_CLOSE_SEGMENTS
224   Объявляет — F3DDebugSession _(TEXT("FindCloseSegments"));
226   Объявляет — F3DDebugSession _(TEXT("OppositeSide"));
227   Перебор — for (const TArray<FEdgeSegment*>* OppositeSidePtr : OppositeSides)
229     Вызывает ThinZone::DisplayThinZoneSide(*OppositeSidePtr, 0, EVisuProperty::YellowCurve)
234 Объявляет — double MinSquareThickness;
235 Объявляет — TFunction<FEdgeSegment* (const FEdgeSegment*, bool)> FindCloseSegment = [&OppositeSides, &MinSquareThickness](const FEdgeSegment* Segment, const bool bForce) { const FVector2d SegmentMiddle = Segment->GetCenter(); FVector2d ClosePoint; FEdgeSegment* CloseSegment = nullptr; MinSquareThickness = HUGE_VALUE; for (const TArray<FEdgeSegment*>* OppositeSidePtr : OppositeSides) { const TArray<FEdgeSegment*>& OppositeSide = *OppositeSidePtr; for (FEdgeSegment* Candidate : OppositeSide) { if (!bForce) { // check the angle between segments. As they are opposite, the Angle as to be close to Pi i.e. Slop ~= 4 double Slope = Segment->ComputeOrientedSlopeOf(Candidate); if (Slope > -Slope::RightSlope && Slope < Slope::RightSlope) { continue; } } const FVector2d& FirstPointCandidate = Candidate->GetExtemity(ELimit::Start); const FVector2d& SecondPointCandidate = Candidate->GetExtemity(ELimit::End); double Coordinate; const FVector2d Projection = ProjectPointOnSegment<FVector2d>(SegmentMiddle, FirstPointCandidate, SecondPointCandidate, Coordinate, true); const double SquareDistance = FVector2d::DistSquared(SegmentMiddle, Projection); if (MinSquareThickness > SquareDistance) { MinSquareThickness = SquareDistance; ClosePoint = Projection; CloseSegment = Candidate; } } } return CloseSegment; };
276 Объявляет — int32 SegmentToBeginIndex = 0;
277 Перебор — for (FEdgeSegment* Segment : Segments)
279   Если (Segment->GetCloseSegment())
281     Переходит к следующей итерации — continue;
284   Объявляет — constexpr bool bForceFind = true;
285   Объявляет — FEdgeSegment* CloseSegment = FindCloseSegment(Segment, !bForceFind);
286   Если (!CloseSegment)
288     Записывает в CloseSegment значение FindCloseSegment(Segment, bForceFind)
290   Если (CloseSegment)
292     Вызывает Segment->SetCloseSegment(CloseSegment, MinSquareThickness)
```

<a id="sym-1275215"></a>

## UE::CADKernel::FThinZone2DFinder::FindCloseSegments::__anone3bf581c0302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 236 · function

```
UE::CADKernel::FThinZone2DFinder::FindCloseSegments::__anone3bf581c0302(const FEdgeSegment* Segment, const bool bForce)
```

Лямбда AST · строки 236–274

```
235 Захват лямбды — [&OppositeSides, &MinSquareThickness]
237 Объявляет — const FVector2d SegmentMiddle = Segment->GetCenter();
239 Объявляет — FVector2d ClosePoint;
240 Объявляет — FEdgeSegment* CloseSegment = nullptr;
242 Записывает в MinSquareThickness значение HUGE_VALUE
243 Перебор — for (const TArray<FEdgeSegment*>* OppositeSidePtr : OppositeSides)
245   Объявляет — const TArray<FEdgeSegment*>& OppositeSide = *OppositeSidePtr;
246   Перебор — for (FEdgeSegment* Candidate : OppositeSide)
248     Если (!bForce)
251       Объявляет — double Slope = Segment->ComputeOrientedSlopeOf(Candidate);
252       Если (Slope > -Slope::RightSlope && Slope < Slope::RightSlope)
254         Переходит к следующей итерации — continue;
258     Объявляет — const FVector2d& FirstPointCandidate = Candidate->GetExtemity(ELimit::Start);
259     Объявляет — const FVector2d& SecondPointCandidate = Candidate->GetExtemity(ELimit::End);
261     Объявляет — double Coordinate;
262     Объявляет — const FVector2d Projection = ProjectPointOnSegment<FVector2d>(SegmentMiddle, FirstPointCandidate, SecondPointCandidate, Coordinate, true);
264     Объявляет — const double SquareDistance = FVector2d::DistSquared(SegmentMiddle, Projection);
265     Если (MinSquareThickness > SquareDistance)
267       Записывает в MinSquareThickness значение SquareDistance
268       Записывает в ClosePoint значение Projection
269       Записывает в CloseSegment значение Candidate
273 Возвращает CloseSegment
```

<a id="sym-1275216"></a>

## UE::CADKernel::FThinZone2DFinder::LinkCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 297 · function

```
void UE::CADKernel::FThinZone2DFinder::LinkCloseSegments()
```

AST · строки 297–388

```
299 Объявляет — TArray<FEdgeSegment*> ThinZoneSegments;
300 Вызывает ThinZoneSegments.Reserve(LoopSegments.Num())
302 Объявляет — FIdent ChainIndex = Ident::Undefined;
303 Объявляет — FTopologicalLoop* Loop = nullptr;
304 Объявляет — bool bThinZone = false;
307 Перебор — for (FEdgeSegment* EdgeSegment : LoopSegments)
309   Если (Loop != EdgeSegment->GetEdge()->GetLoop())
311     Записывает в Loop значение EdgeSegment->GetEdge()->GetLoop()
312     Если (bThinZone)
314       Операция — ChainIndex++
315       Записывает в bThinZone значение false
319   Если (const FEdgeSegment* CloseSegment = EdgeSegment->GetCloseSegment())
326     Если (CloseSegment->GetChainIndex() == ChainIndex)
328       Операция — ChainIndex++
331     Вызывает EdgeSegment->SetChainIndex(ChainIndex)
332     Вызывает ThinZoneSegments.Add(EdgeSegment)
333     Записывает в bThinZone значение true
335   Иначе
335     Если (bThinZone)
337       Операция — ChainIndex++
338       Записывает в bThinZone значение false
342 Ветка препроцессора — #ifdef DEBUG_LINK_CLOSE_SEGMENTS
344   Вызывает DisplaySegmentsOfThinZone()
348 Если (ThinZoneSegments.IsEmpty())
350   Завершает вызов без значения
356 Вызывает ThinZoneSides.SetNum(ChainIndex)
357 Записывает в ChainIndex значение Ident::Undefined
358 Объявляет — int32 SegmentCount = 0;
359 Перебор — for (FEdgeSegment* EdgeSegment : ThinZoneSegments)
361   Если (ChainIndex != EdgeSegment->GetChainIndex())
363     Если (SegmentCount)
365       Объявляет — TArray<FEdgeSegment*>& ThinZoneSide = ThinZoneSides[ChainIndex];
366       Вызывает ThinZoneSide.Reserve(ThinZoneSide.Max() + SegmentCount)
367       Записывает в SegmentCount значение 0
369     Записывает в ChainIndex значение EdgeSegment->GetChainIndex()
371   Операция — SegmentCount++
373 Вызывает ThinZoneSides.Emplace_GetRef().Reserve(SegmentCount)
376 Записывает в ChainIndex значение Ident::Undefined
377 Объявляет — TArray<FEdgeSegment*>* ThinZoneSide = nullptr;
378 Перебор — for (FEdgeSegment* EdgeSegment : ThinZoneSegments)
380   Если (ChainIndex != EdgeSegment->GetChainIndex())
382     Записывает в ChainIndex значение EdgeSegment->GetChainIndex()
383     Записывает в ThinZoneSide значение &ThinZoneSides[ChainIndex]
385   Вызывает ThinZoneSide->Add(EdgeSegment)
```

<a id="sym-1275217"></a>

## UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSidesAreNotDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 390 · function

```
void UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSidesAreNotDegenerated()
```

AST · строки 390–423

```
392 Ветка препроцессора — #ifdef DEBUG_CHECK_THIN_SIDE
393   Объявляет — F3DDebugSession A(bDisplay, TEXT("Check Thin Sides"));
396 Перебор — for (TArray<FEdgeSegment*>& Side : ThinZoneSides)
398   Если (Side.IsEmpty())
400     Переходит к следующей итерации — continue;
403   Если (!CheckIfCloseSideOfThinSideIsNotDegenerated(Side))
405     Ветка препроцессора — #ifdef DEBUG_CHECK_THIN_SIDE
406       Если (bDisplay)
408         Объявляет — F3DDebugSession _(TEXT("Delete Thin Zone"));
409         Вызывает ThinZone::DisplayThinZoneSide(Side, 0, EVisuProperty::RedCurve)
412     Перебор — for (FEdgeSegment* Segment : Side)
414       Вызывает Segment->ResetCloseData()
415       Вызывает Segment->SetChainIndex(Ident::Undefined)
417     Вызывает Side.Empty()
420 Ветка препроцессора — #ifdef DEBUG_CHECK_THIN_SIDE
421   Вызывает Wait(bDisplay)
```

<a id="sym-1275218"></a>

## UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 432 · function

```
bool UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated(TArray<FEdgeSegment * > & Side)
```

AST · строки 432–600

```
434 Ветка препроцессора — #ifdef DEBUG_CHECK_THIN_SIDE_
435   Объявляет — F3DDebugSession _(bDisplay, ("Check Thin Zone"));
438 Объявляет — const FEdgeSegment* CloseSegments[3] = { nullptr, nullptr, nullptr };
439 Объявляет — TFunction<FVector2d(const FVector2d&)> GetOppositeSegment = [&CloseSegments](const FVector2d& Candidate) -> FVector2d { FVector2d OutOppositePoint = FVector2d::ZeroVector; double MinSquareThickness = HUGE_VALUE; for (int32 Index = 0; CloseSegments[Index] != nullptr; ++Index) { const FEdgeSegment* CloseSegment = CloseSegments[Index]; const FVector2d& FirstPointCandidate = CloseSegment->GetExtemity(ELimit::Start); const FVector2d& SecondPointCandidate = CloseSegment->GetExtemity(ELimit::End); double Coordinate; const FVector2d Projection = ProjectPointOnSegment<FVector2d>(Candidate, FirstPointCandidate, SecondPointCandidate, Coordinate, true); const double SquareDistance = FVector2d::DistSquared(Candidate, Projection); if (MinSquareThickness > SquareDistance) { MinSquareThickness = SquareDistance; OutOppositePoint = Projection; } } return OutOppositePoint; };
462 Если (Side.IsEmpty())
465   Возвращает false
469 Перебор — for (const FEdgeSegment* Segment : Side)
471   Если (Segment == nullptr)
473     Переходит к следующей итерации — continue;
476   Объявляет — const FEdgeSegment* CloseSegment = Segment->GetCloseSegment();
477   Если (!CloseSegments[0])
479     Записывает в CloseSegments[0] значение CloseSegment
480     Переходит к следующей итерации — continue;
482   Если (CloseSegments[0] != CloseSegment)
484     Если (!CloseSegments[1])
486       Записывает в CloseSegments[1] значение CloseSegment
488     Иначе
488       Если (CloseSegments[1] != CloseSegment)
490         Записывает в CloseSegments[2] значение CloseSegment
491         Выходит из ближайшего цикла или switch — break;
497 Если (CloseSegments[2] != nullptr)
499   Возвращает true
502 Если (CloseSegments[0] != nullptr && CloseSegments[1] != nullptr)
511   Если (CloseSegments[0]->GetChainIndex() != CloseSegments[1]->GetChainIndex())
513     Возвращает true
522   Если (CloseSegments[0]->GetPrevious() != CloseSegments[1] && CloseSegments[0]->GetNext() != CloseSegments[1])
524     Возвращает true
528 Объявляет — TFunction<double()> ComputeTolerance = [&CloseSegments]() -> double { if (CloseSegments[0] == nullptr) { return 0; } double CloseLength = CloseSegments[0]->GetLength(); const double Ratio = CloseSegments[1] ? 12. : 6.; if (CloseSegments[1]) { CloseLength += CloseSegments[1]->GetLength(); } return FMath::Square(CloseLength / Ratio); };
543 Объявляет — const double ToleranceCloseSquare = ComputeTolerance();
545 Если (Side[0] == nullptr)
547   Возвращает false
550 Объявляет — const FVector2d& StartPoint = Side[0]->GetExtemity(Start);
551 Объявляет — FVector2d FirstOppositePoint = GetOppositeSegment(StartPoint);
553 Ветка препроцессора — #ifdef DEBUG_CHECK_THIN_SIDE_
555   Объявляет — F3DDebugSession _(bDisplay, ("Seg"));
556   Вызывает DisplaySegmentWithScale(StartPoint, FirstOppositePoint, 0, EVisuProperty::BlueCurve)
557   Вызывает DisplayPoint2DWithScale(StartPoint, EVisuProperty::BluePoint)
558   Вызывает DisplayPoint2DWithScale(StartPoint, EVisuProperty::RedPoint)
562 Перебор — for (const FEdgeSegment* Segment : Side)
564   Если (Segment == nullptr)
566     Переходит к следующей итерации — continue;
568   Объявляет — const FVector2d& NextPoint = Segment->GetExtemity(End);
569   Объявляет — FVector2d OppositePoint = GetOppositeSegment(NextPoint);
570   Объявляет — const double SquarewDistance = FVector2d::DistSquared(OppositePoint, FirstOppositePoint);
572   Ветка препроцессора — #ifdef DEBUG_CHECK_THIN_SIDE_
574     Объявляет — F3DDebugSession _(bDisplay, TEXT("Seg"));
575     Вызывает DisplaySegmentWithScale(NextPoint, OppositePoint, 0, EVisuProperty::BlueCurve)
576     Вызывает DisplayPoint2DWithScale(NextPoint, EVisuProperty::BluePoint)
577     Вызывает DisplayPoint2DWithScale(OppositePoint, EVisuProperty::RedPoint)
578     Вызывает Wait()
582   Если (SquarewDistance > ToleranceCloseSquare)
584     Возвращает true
590 Объявляет — const FEdgeSegment* CloseOfCloseSegments[2] = { CloseSegments[0] ? CloseSegments[0]->GetCloseSegment() : nullptr, CloseSegments[1] ? CloseSegments[1]->GetCloseSegment() : nullptr };
591 Перебор — for (const FEdgeSegment* Segment : Side)
593   Если (Segment && (Segment == CloseOfCloseSegments[0] || Segment == CloseOfCloseSegments[1]))
595     Возвращает true
599 Возвращает false
```

<a id="sym-1275219"></a>

## UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated::__anone3bf581c0402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 440 · function

```
FVector2d UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated::__anone3bf581c0402(const FVector2d& Candidate)
```

Лямбда AST · строки 440–460

```
439 Захват лямбды — [&CloseSegments]
441 Объявляет — FVector2d OutOppositePoint = FVector2d::ZeroVector;
442 Объявляет — double MinSquareThickness = HUGE_VALUE;
443 Цикл — for (int32 Index = 0; CloseSegments[Index] != nullptr; ++Index)
445   Объявляет — const FEdgeSegment* CloseSegment = CloseSegments[Index];
446   Объявляет — const FVector2d& FirstPointCandidate = CloseSegment->GetExtemity(ELimit::Start);
447   Объявляет — const FVector2d& SecondPointCandidate = CloseSegment->GetExtemity(ELimit::End);
449   Объявляет — double Coordinate;
450   Объявляет — const FVector2d Projection = ProjectPointOnSegment<FVector2d>(Candidate, FirstPointCandidate, SecondPointCandidate, Coordinate, true);
452   Объявляет — const double SquareDistance = FVector2d::DistSquared(Candidate, Projection);
453   Если (MinSquareThickness > SquareDistance)
455     Записывает в MinSquareThickness значение SquareDistance
456     Записывает в OutOppositePoint значение Projection
459 Возвращает OutOppositePoint
```

<a id="sym-1275220"></a>

## UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated::__anone3bf581c0502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 529 · function

```
double UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated::__anone3bf581c0502()
```

Лямбда AST · строки 529–542

```
528 Захват лямбды — [&CloseSegments]
530 Если (CloseSegments[0] == nullptr)
532   Возвращает 0
534 Объявляет — double CloseLength = CloseSegments[0]->GetLength();
536 Объявляет — const double Ratio = CloseSegments[1] ? 12. : 6.;
537 Если (CloseSegments[1])
539   Обновляет CloseLength операцией += с CloseSegments[1]->GetLength()
541 Возвращает FMath::Square(CloseLength / Ratio)
```

<a id="sym-1275221"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 602 · function

```
void UE::CADKernel::FThinZone2DFinder::ImproveThinSide()
```

AST · строки 602–963

```
604 Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
605   Если (bDisplay)
607     Объявляет — F3DDebugSession _(bDisplay, ("Improve Thin Zone"));
608     Вызывает Wait(false)
612 Объявляет — TFunction<TArray<FEdgeSegment*>(const FEdgeSegment*)> GetComplementary = [this](const FEdgeSegment* EdgeSegment) ->TArray<FEdgeSegment*> { // We allow to extend a thin zone up to 4 times the local thickness if it lets to link another ThinZone constexpr double ComplementaryFactor = 4.; TArray<FEdgeSegment*> ComplementaryEdges; ComplementaryEdges.Reserve(100); double Length = 0; double MaxLength = this->FinderTolerance; for (FEdgeSegment* PreviousSegment = EdgeSegment->GetPrevious();; PreviousSegment = PreviousSegment->GetPrevious()) { if (PreviousSegment->GetCloseSegment()) { break; } Length += PreviousSegment->GetLength(); ComplementaryEdges.Add(PreviousSegment); if (Length > MaxLength) { ComplementaryEdges.Empty(); break; } } Algo::Reverse(ComplementaryEdges); return MoveTemp(ComplementaryEdges); };
643 Объявляет — TFunction<void(TArray<FEdgeSegment*>&, TArray<FEdgeSegment*>&)> MergeChains = [&ThinZoneSides = ThinZoneSides](TArray<FEdgeSegment*>& ThinZoneSide, TArray<FEdgeSegment*>& ComplementaryEdges) { FEdgeSegment* PreviousSegment = ComplementaryEdges[0]->GetPrevious(); const FIdent ChainId = ThinZoneSide[0]->GetChainIndex(); TArray<FEdgeSegment*> NewChain = MoveTemp(ThinZoneSides[PreviousSegment->GetChainIndex()]); NewChain.Reserve(NewChain.Num() + ThinZoneSide.Num() + ComplementaryEdges.Num()); NewChain.Append(ComplementaryEdges); NewChain.Append(ThinZoneSide); ThinZoneSide = MoveTemp(NewChain); for (FEdgeSegment* Segment : ThinZoneSide) { Segment->SetChainIndex(ChainId); } };
660 Объявляет — TFunction<void(TArray<FEdgeSegment*>&)> MergeWithPreviousChain = [&ThinZoneSides = ThinZoneSides](TArray<FEdgeSegment*>& ThinZoneSide) { const FEdgeSegment* PreviousSegment = ThinZoneSide[0]->GetPrevious(); const FIdent ChainId = ThinZoneSide[0]->GetChainIndex(); TArray<FEdgeSegment*> NewChain = MoveTemp(ThinZoneSides[PreviousSegment->GetChainIndex()]); NewChain.Reserve(NewChain.Num() + ThinZoneSide.Num()); NewChain.Append(ThinZoneSide); ThinZoneSide = MoveTemp(NewChain); for (FEdgeSegment* Segment : ThinZoneSide) { Segment->SetChainIndex(ChainId); } };
676 Объявляет — TFunction<void(const FEdgeSegment*, TArray<FEdgeSegment*>&)> SetChainIndex = [](const FEdgeSegment* ThinZoneSegment, TArray<FEdgeSegment*>& Complementary) { const FIdent ChainId = ThinZoneSegment->GetChainIndex(); for (FEdgeSegment* Segment : Complementary) { Segment->SetChainIndex(ChainId); } };
685 Объявляет — TFunction<void(TArray<FEdgeSegment*>&, TArray<FEdgeSegment*>&)> MergeSideWithComplementaryAtStart = [SetChainIndex](TArray<FEdgeSegment*>& ThinZoneSide, TArray<FEdgeSegment*>& Complementary) { SetChainIndex(ThinZoneSide[0], Complementary); Complementary.Reserve(Complementary.Num() + ThinZoneSide.Num()); Complementary.Append(MoveTemp(ThinZoneSide)); ThinZoneSide = MoveTemp(Complementary); };
693 Объявляет — TFunction<void(TArray<FEdgeSegment*>&, TArray<FEdgeSegment*>&)> MergeSideWithComplementaryAtEnd = [SetChainIndex](TArray<FEdgeSegment*>& ThinZoneSide, TArray<FEdgeSegment*>& Complementary) { SetChainIndex(ThinZoneSide[0], Complementary); ThinZoneSide.Reserve(Complementary.Num() + ThinZoneSide.Num()); ThinZoneSide.Append(MoveTemp(Complementary)); };
700 Объявляет — TFunction<void(TArray<FEdgeSegment*>&)> SetMarker1ToComplementarySegments = [&](TArray<FEdgeSegment*>& Complementary) { for (FEdgeSegment* Segment : Complementary) { Segment->SetMarker1(); } };
711 Перебор — for (TArray<FEdgeSegment*>& Side : ThinZoneSides)
713   Если (Side.IsEmpty())
715     Переходит к следующей итерации — continue;
718   Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
719     Объявляет — static int32 IndexSide = 0;
720     Если (bDisplay)
722       Вызывает ThinZone::DisplayThinZoneSide(Side, IndexSide++, EVisuProperty::BlueCurve, false)
723       Вызывает Wait()
727   Объявляет — const FEdgeSegment* Segment0Side = Side[0];
728   Если (Segment0Side->GetPrevious()->GetCloseSegment() != nullptr)
742     Объявляет — FIdent CloseOfPreviousSideIndex = Segment0Side->GetPrevious()->GetCloseSegment()->GetChainIndex();
743     Если (CloseOfPreviousSideIndex != Side[0]->GetChainIndex() && CloseOfPreviousSideIndex == Segment0Side->GetCloseSegment()->GetChainIndex())
745       Вызывает MergeWithPreviousChain(Side)
746       Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
747         Если (bDisplay)
749           Вызывает ThinZone::DisplayThinZoneSide(Side, 10000, EVisuProperty::BlueCurve, false)
750           Вызывает Wait()
753       Переходит к следующей итерации — continue;
755     Переходит к следующей итерации — continue;
758   Объявляет — TArray<FEdgeSegment*> Complementary = GetComplementary(Segment0Side);
759   Если (Complementary.Num())
761     Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
762       Если (bDisplay)
764         Вызывает ThinZone::DisplayThinZoneSide(Complementary, -1, EVisuProperty::RedCurve, false)
765         Вызывает Wait()
780     Объявляет — const FEdgeSegment* PreviousComplementary = Complementary[0]->GetPrevious();
781     Объявляет — const FEdgeSegment* ClosePreviousComplementary = PreviousComplementary->GetCloseSegment();
783     Если (ClosePreviousComplementary->GetChainIndex() == Ident::Undefined)
785       Переходит к следующей итерации — continue;
798     Если (ClosePreviousComplementary->GetChainIndex() == Segment0Side->GetChainIndex())
801       Объявляет — double SlopeAtPreviousComplementary = Complementary[0]->ComputeUnorientedSlopeOf(PreviousComplementary);
802       Если (SlopeAtPreviousComplementary < 1)
804         Объявляет — TArray<FEdgeSegment*>& PreviousSide = ThinZoneSides[PreviousComplementary->GetChainIndex()];
805         Вызывает MergeSideWithComplementaryAtEnd(PreviousSide, Complementary)
806         Вызывает SetMarker1ToComplementarySegments(Complementary)
807         Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
808           Если (bDisplay)
810             Вызывает ThinZone::DisplayThinZoneSide(PreviousSide, 80000, EVisuProperty::BlueCurve, false)
811             Вызывает Wait()
814         Переходит к следующей итерации — continue;
817       Объявляет — const FEdgeSegment* LastComplementary = Complementary.Last();
818       Объявляет — const FEdgeSegment* NextComplementary = LastComplementary->GetNext();
819       Объявляет — double SlopeAtNextComplementary = LastComplementary->ComputeUnorientedSlopeOf(NextComplementary);
820       Если (SlopeAtNextComplementary < 1)
822         Вызывает MergeSideWithComplementaryAtStart(Side, Complementary)
823         Вызывает SetMarker1ToComplementarySegments(Complementary)
825         Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
826           Если (bDisplay)
828             Вызывает ThinZone::DisplayThinZoneSide(Side, 70000, EVisuProperty::BlueCurve, false)
829             Вызывает Wait()
832         Переходит к следующей итерации — continue;
835       Переходит к следующей итерации — continue;
838     Объявляет — FIdent CloseSideIndex = Segment0Side->GetCloseSegment()->GetChainIndex();
839     Если (CloseSideIndex == ClosePreviousComplementary->GetChainIndex())
841       Вызывает MergeChains(Side, Complementary)
842       Вызывает SetMarker1ToComplementarySegments(Complementary)
844       Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
845         Если (bDisplay)
847           Вызывает ThinZone::DisplayThinZoneSide(Side, 20000, EVisuProperty::BlueCurve, false)
848           Вызывает Wait()
852       Переходит к следующей итерации — continue;
864     Объявляет — TArray<FEdgeSegment*> ComplementaryClose = GetComplementary(ClosePreviousComplementary);
865     Если (ComplementaryClose.Num())
867       Объявляет — const FEdgeSegment* PreviousComplementaryClose = ComplementaryClose[0]->GetPrevious();
868       Объявляет — const FEdgeSegment* CloseOfPreviousComplementaryClose = PreviousComplementaryClose->GetCloseSegment();
870       Если (CloseOfPreviousComplementaryClose->GetChainIndex() == Segment0Side->GetChainIndex())
872         Вызывает MergeChains(Side, Complementary)
873         Вызывает SetMarker1ToComplementarySegments(Complementary)
875         Объявляет — TArray<FEdgeSegment*>& SideOfClosePreviousComplementary = ThinZoneSides[ClosePreviousComplementary->GetChainIndex()];
876         Вызывает MergeChains(SideOfClosePreviousComplementary, ComplementaryClose)
877         Вызывает SetMarker1ToComplementarySegments(ComplementaryClose)
879         Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE
880           Если (bDisplay)
883             Вызывает ThinZone::DisplayThinZoneSide(Side, 30000, EVisuProperty::BlueCurve, false)
884             Вызывает Wait()
888         Переходит к следующей итерации — continue;
892   Переходит к следующей итерации — continue;
895 Объявляет — TFunction<const TArray<const TArray<FEdgeSegment*>*>(const TArray<FEdgeSegment*>&)> FindOppositeSides = [&](const TArray<FEdgeSegment*>& Side) -> const TArray<const TArray<FEdgeSegment*>*> { TArray<int32> OppositeSideIndexes; OppositeSideIndexes.Reserve(5); int32 LastIndex = -1; for (const FEdgeSegment* Seg : Side) { const FEdgeSegment* Opposite = Seg->GetCloseSegment(); if (Opposite != nullptr) { const int32 Index = Opposite->GetChainIndex(); if (Index != LastIndex) { OppositeSideIndexes.AddUnique(Index); LastIndex = Index; } } } TArray<const TArray<FEdgeSegment*>*> OppositeSides; OppositeSides.Reserve(OppositeSideIndexes.Num()); for (int32 Index : OppositeSideIndexes) { if (Index < 0) { continue; } OppositeSides.Add(&ThinZoneSides[Index]); } return MoveTemp(OppositeSides); };
928 Ветка препроцессора — #ifdef DEBUG_SEARCH_THIN_ZONES_
929   Если (bDisplay)
931     Вызывает ThinZone::DisplayThinZoneSides2(ThinZoneSides)
932     Вызывает Wait()
938 Перебор — for (TArray<FEdgeSegment*>& Side : ThinZoneSides)
940   Если (!Algo::AllOf(Side, [](const FEdgeSegment* Seg) { return Seg->GetCloseSegment(); }))
942     Объявляет — const TArray<const TArray<FEdgeSegment*>*> OppositeSides = FindOppositeSides(Side);
943     Вызывает FindCloseSegments(Side, OppositeSides)
947 Ветка препроцессора — #ifdef DEBUG_SEARCH_THIN_ZONES_
948   Если (bDisplay)
950     Вызывает ThinZone::DisplayThinZoneSides2(ThinZoneSides)
951     Вызывает Wait()
956 Ветка препроцессора — #ifdef DEBUG_THIN_ZONES_IMPROVE_
957   Если (bDisplay)
959     Вызывает ThinZone::DisplayThinZoneSides(ThinZoneSides)
960     Вызывает Wait(false)
```

<a id="sym-1275222"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 613 · function

```
TArray<FEdgeSegment * > UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0602(const FEdgeSegment* EdgeSegment)
```

Лямбда AST · строки 613–641

```
612 Захват лямбды — [this]
615 Объявляет — constexpr double ComplementaryFactor = 4.;
617 Объявляет — TArray<FEdgeSegment*> ComplementaryEdges;
618 Вызывает ComplementaryEdges.Reserve(100)
620 Объявляет — double Length = 0;
621 Объявляет — double MaxLength = this->FinderTolerance;
623 Цикл — for (FEdgeSegment* PreviousSegment = EdgeSegment->GetPrevious();; PreviousSegment = PreviousSegment->GetPrevious())
625   Если (PreviousSegment->GetCloseSegment())
627     Выходит из ближайшего цикла или switch — break;
629   Обновляет Length операцией += с PreviousSegment->GetLength()
630   Вызывает ComplementaryEdges.Add(PreviousSegment)
632   Если (Length > MaxLength)
634     Вызывает ComplementaryEdges.Empty()
635     Выходит из ближайшего цикла или switch — break;
639 Вызывает Algo::Reverse(ComplementaryEdges)
640 Возвращает MoveTemp(ComplementaryEdges)
```

<a id="sym-1275223"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 644 · function

```
UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0702(TArray<FEdgeSegment*>& ThinZoneSide, TArray<FEdgeSegment*>& ComplementaryEdges)
```

Лямбда AST · строки 644–658

```
643 Захват лямбды — [&ThinZoneSides = ThinZoneSides]
645 Объявляет — FEdgeSegment* PreviousSegment = ComplementaryEdges[0]->GetPrevious();
646 Объявляет — const FIdent ChainId = ThinZoneSide[0]->GetChainIndex();
648 Объявляет — TArray<FEdgeSegment*> NewChain = MoveTemp(ThinZoneSides[PreviousSegment->GetChainIndex()]);
649 Вызывает NewChain.Reserve(NewChain.Num() + ThinZoneSide.Num() + ComplementaryEdges.Num())
650 Вызывает NewChain.Append(ComplementaryEdges)
651 Вызывает NewChain.Append(ThinZoneSide)
652 Записывает в ThinZoneSide значение MoveTemp(NewChain)
654 Перебор — for (FEdgeSegment* Segment : ThinZoneSide)
656   Вызывает Segment->SetChainIndex(ChainId)
```

<a id="sym-1275224"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 661 · function

```
UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0802(TArray<FEdgeSegment*>& ThinZoneSide)
```

Лямбда AST · строки 661–674

```
660 Захват лямбды — [&ThinZoneSides = ThinZoneSides]
662 Объявляет — const FEdgeSegment* PreviousSegment = ThinZoneSide[0]->GetPrevious();
663 Объявляет — const FIdent ChainId = ThinZoneSide[0]->GetChainIndex();
665 Объявляет — TArray<FEdgeSegment*> NewChain = MoveTemp(ThinZoneSides[PreviousSegment->GetChainIndex()]);
666 Вызывает NewChain.Reserve(NewChain.Num() + ThinZoneSide.Num())
667 Вызывает NewChain.Append(ThinZoneSide)
668 Записывает в ThinZoneSide значение MoveTemp(NewChain)
670 Перебор — for (FEdgeSegment* Segment : ThinZoneSide)
672   Вызывает Segment->SetChainIndex(ChainId)
```

<a id="sym-1275225"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 677 · function

```
UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0902(const FEdgeSegment* ThinZoneSegment, TArray<FEdgeSegment*>& Complementary)
```

Лямбда AST · строки 677–683

```
676 Захват лямбды — []
678 Объявляет — const FIdent ChainId = ThinZoneSegment->GetChainIndex();
679 Перебор — for (FEdgeSegment* Segment : Complementary)
681   Вызывает Segment->SetChainIndex(ChainId)
```

<a id="sym-1275226"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 686 · function

```
UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0a02(TArray<FEdgeSegment*>& ThinZoneSide, TArray<FEdgeSegment*>& Complementary)
```

Лямбда AST · строки 686–691

```
685 Захват лямбды — [SetChainIndex]
687 Вызывает SetChainIndex(ThinZoneSide[0], Complementary)
688 Вызывает Complementary.Reserve(Complementary.Num() + ThinZoneSide.Num())
689 Вызывает Complementary.Append(MoveTemp(ThinZoneSide))
690 Записывает в ThinZoneSide значение MoveTemp(Complementary)
```

<a id="sym-1275227"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0b02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 694 · function

```
UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0b02(TArray<FEdgeSegment*>& ThinZoneSide, TArray<FEdgeSegment*>& Complementary)
```

Лямбда AST · строки 694–698

```
693 Захват лямбды — [SetChainIndex]
695 Вызывает SetChainIndex(ThinZoneSide[0], Complementary)
696 Вызывает ThinZoneSide.Reserve(Complementary.Num() + ThinZoneSide.Num())
697 Вызывает ThinZoneSide.Append(MoveTemp(Complementary))
```

<a id="sym-1275228"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0c02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 701 · function

```
UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0c02(TArray<FEdgeSegment*>& Complementary)
```

Лямбда AST · строки 701–706

```
700 Захват лямбды — [&]
702 Перебор — for (FEdgeSegment* Segment : Complementary)
704   Вызывает Segment->SetMarker1()
```

<a id="sym-1275229"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0d02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 896 · function

```
const TArray<const TArray<FEdgeSegment * > * > UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0d02(const TArray<FEdgeSegment*>& Side)
```

Лямбда AST · строки 896–926

```
895 Захват лямбды — [&]
897 Объявляет — TArray<int32> OppositeSideIndexes;
898 Вызывает OppositeSideIndexes.Reserve(5)
899 Объявляет — int32 LastIndex = -1;
900 Перебор — for (const FEdgeSegment* Seg : Side)
902   Объявляет — const FEdgeSegment* Opposite = Seg->GetCloseSegment();
903   Если (Opposite != nullptr)
905     Объявляет — const int32 Index = Opposite->GetChainIndex();
906     Если (Index != LastIndex)
908       Вызывает OppositeSideIndexes.AddUnique(Index)
909       Записывает в LastIndex значение Index
914 Объявляет — TArray<const TArray<FEdgeSegment*>*> OppositeSides;
915 Вызывает OppositeSides.Reserve(OppositeSideIndexes.Num())
916 Перебор — for (int32 Index : OppositeSideIndexes)
918   Если (Index < 0)
920     Переходит к следующей итерации — continue;
922   Вызывает OppositeSides.Add(&ThinZoneSides[Index])
925 Возвращает MoveTemp(OppositeSides)
```

<a id="sym-1275230"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0e02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 940 · function

```
UE::CADKernel::FThinZone2DFinder::ImproveThinSide::__anone3bf581c0e02(const FEdgeSegment* Seg)
```

Лямбда AST · строки 940–940

```
940 Захват лямбды — []
940 Возвращает Seg->GetCloseSegment()
```

<a id="sym-1275231"></a>

## UE::CADKernel::FThinZone2DFinder::SplitThinSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 965 · function

```
void UE::CADKernel::FThinZone2DFinder::SplitThinSide()
```

AST · строки 965–1044

```
967 Объявляет — TArray<TArray<FEdgeSegment*>> NewThinZoneSides;
968 Объявляет — FIdent NewSideIndex = ThinZoneSides.Num();
970 Перебор — for (TArray<FEdgeSegment*>& ThinZoneSide : ThinZoneSides)
972   Если (ThinZoneSide.IsEmpty())
974     Переходит к следующей итерации — continue;
977   Объявляет — FIdent CloseSideIndex = ThinZoneSide[0]->GetCloseSegment()->GetChainIndex();
978   Если (!Algo::AllOf(ThinZoneSide, [&CloseSideIndex](const FEdgeSegment* EdgeSegment) { if (!EdgeSegment->GetCloseSegment()) { return false; } return EdgeSegment->GetCloseSegment()->GetChainIndex() == CloseSideIndex; }))
987     Объявляет — int32 Index = 0;
989     Объявляет — const FEdgeSegment* FirstSegment = ThinZoneSide[0];
990     Объявляет — const FEdgeSegment* LastSegment = ThinZoneSide.Last();
991     Объявляет — const bool bIsCloseZone = (LastSegment->GetNext() == FirstSegment);
993     Цикл — for (; Index < ThinZoneSide.Num(); ++Index)
995       Если (!ThinZoneSide[Index]->GetCloseSegment() || ThinZoneSide[Index]->GetCloseSegment()->GetChainIndex() != CloseSideIndex)
997         Выходит из ближайшего цикла или switch — break;
1001     Объявляет — const int32 LastIndexFirstSide = Index;
1002     Цикл с условием — while (Index < ThinZoneSide.Num())
1004       Если (!ThinZoneSide[Index]->GetCloseSegment())
1006         Переходит к следующей итерации — continue;
1009       Записывает в CloseSideIndex значение ThinZoneSide[Index]->GetCloseSegment()->GetChainIndex()
1010       Объявляет — TArray<FEdgeSegment*>& NewThinZoneSide = NewThinZoneSides.Emplace_GetRef();
1011       Цикл — for (; Index < ThinZoneSide.Num(); ++Index)
1013         Объявляет — FEdgeSegment* Segment = ThinZoneSide[Index];
1014         Если (!Segment->GetCloseSegment() || Segment->GetCloseSegment()->GetChainIndex() != CloseSideIndex)
1016           Выходит из ближайшего цикла или switch — break;
1018         Вызывает NewThinZoneSide.Add(Segment)
1019         Вызывает Segment->SetChainIndex(NewSideIndex)
1021       Операция — ++NewSideIndex
1024     Вызывает ThinZoneSide.SetNum(LastIndexFirstSide)
1025     Если (bIsCloseZone && (FirstSegment->GetCloseSegment()->GetChainIndex() == LastSegment->GetCloseSegment()->GetChainIndex()))
1027       Операция — --NewSideIndex
1028       Объявляет — TArray<FEdgeSegment*>& NewThinZoneSide = NewThinZoneSides.Last();
1029       Перебор — for (FEdgeSegment* Segment : ThinZoneSide)
1031         Вызывает Segment->SetChainIndex(NewSideIndex)
1033       Обновляет NewThinZoneSide операцией += с MoveTemp(ThinZoneSide)
1038 Перебор — for (TArray<FEdgeSegment*>& ThinZoneSide : NewThinZoneSides)
1040   Объявляет — TArray<FEdgeSegment*>& NewThinZoneSide = ThinZoneSides.Emplace_GetRef();
1041   Записывает в NewThinZoneSide значение MoveTemp(ThinZoneSide)
```

<a id="sym-1275232"></a>

## UE::CADKernel::FThinZone2DFinder::SplitThinSide::__anone3bf581c0f02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 979 · function

```
UE::CADKernel::FThinZone2DFinder::SplitThinSide::__anone3bf581c0f02(const FEdgeSegment* EdgeSegment)
```

Лямбда AST · строки 979–985

```
978 Захват лямбды — [&CloseSideIndex]
980 Если (!EdgeSegment->GetCloseSegment())
982   Возвращает false
984 Возвращает EdgeSegment->GetCloseSegment()->GetChainIndex() == CloseSideIndex
```

<a id="sym-1275233"></a>

## UE::CADKernel::ThinZone2DFinderTool::AlignStartEndPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1048 · function

```
void UE::CADKernel::ThinZone2DFinderTool::AlignStartEndPoints(TArray<FEdgeSegment * > & ClosedSide,TArray<FEdgeSegment * > & OpenSide)
```

AST · строки 1048–1064

```
1050 Объявляет — FEdgeSegment* OpenSideFirst = OpenSide[0];
1051 Объявляет — FEdgeSegment* OpenSideLast = OpenSide.Last();
1053 Объявляет — TArray<FEdgeSegment*> NewClosedSide;
1054 Вызывает NewClosedSide.Reserve(ClosedSide.Num())
1056 Объявляет — FEdgeSegment* CloseSideSegment = OpenSideLast->GetCloseSegment();
1057 Объявляет — FEdgeSegment* CloseSideEnd = OpenSideFirst->GetCloseSegment();
1058 Цикл с условием — while (CloseSideSegment != CloseSideEnd)
1060   Вызывает NewClosedSide.Add(CloseSideSegment)
1061   Записывает в CloseSideSegment значение CloseSideSegment->GetNext()
1063 Записывает в ClosedSide значение MoveTemp(NewClosedSide)
```

<a id="sym-1275234"></a>

## UE::CADKernel::FThinZone2DFinder::BuildThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1067 · function

```
void UE::CADKernel::FThinZone2DFinder::BuildThinZone()
```

AST · строки 1067–1117

```
1070 Вызывает ThinZones.Reserve(ThinZoneSides.Num())
1072 Перебор — for (TArray<FEdgeSegment*>& FirstSide : ThinZoneSides)
1074   Если (FirstSide.IsEmpty())
1076     Переходит к следующей итерации — continue;
1079   Объявляет — const FEdgeSegment* FirstSideSegment = FirstSide[0];
1080   Объявляет — const FIdent OppositeChainIndex = FirstSideSegment->GetCloseSegment()->GetChainIndex();
1081   Если (OppositeChainIndex == Ident::Undefined)
1083     Переходит к следующей итерации — continue;
1086   Объявляет — TArray<FEdgeSegment*>& SecondSide = ThinZoneSides[FirstSideSegment->GetCloseSegment()->GetChainIndex()];
1087   Если (SecondSide.IsEmpty())
1089     Переходит к следующей итерации — continue;
1092   Если (SecondSide[0]->GetCloseSegment()->GetChainIndex() != FirstSideSegment->GetChainIndex())
1094     Переходит к следующей итерации — continue;
1097   Объявляет — const bool FirstSideIsClosed = (FirstSide[0]->GetPrevious() == FirstSide.Last());
1098   Объявляет — const bool SecondSideIsClosed = (SecondSide[0]->GetPrevious() == SecondSide.Last());
1100   Если (FirstSideIsClosed ^ SecondSideIsClosed)
1102     Если (!SecondSideIsClosed)
1104       Вызывает ThinZone2DFinderTool::AlignStartEndPoints(FirstSide, SecondSide)
1106     Иначе
1108       Вызывает ThinZone2DFinderTool::AlignStartEndPoints(SecondSide, FirstSide)
1112   Вызывает BuildThinZone(FirstSide, SecondSide)
1114   Вызывает FirstSide.Empty()
1115   Вызывает SecondSide.Empty()
```

<a id="sym-1275235"></a>

## UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1119 · function

```
void UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength(const TArray<FEdgeSegment * > & FirstSide,const TArray<FEdgeSegment * > & SecondSide,double InMaxLength,double * OutLengthBetweenExtremities,TArray<const FTopologicalEdge * > * OutPeakEdges)
```

AST · строки 1119–1153

```
1121 Операция — using FGetNeighborFunc = TFunction<const FEdgeSegment* (const FEdgeSegment*)>;
1122 Операция — using FComputeLengthBetweenExtremitiesFunc = TFunction<double(const FEdgeSegment*, const FEdgeSegment*, FGetNeighborFunc, TArray<const FTopologicalEdge*>&)>;
1124 Объявляет — FComputeLengthBetweenExtremitiesFunc ComputeLengthBetweenExtremities = [&InMaxLength](const FEdgeSegment* Start, const FEdgeSegment* End, FGetNeighborFunc GetNext, TArray<const FTopologicalEdge*>& PeakEdges) -> double { PeakEdges.Reserve(10); double LengthBetweenExtremities = 0; const FEdgeSegment* Segment = GetNext(Start); const FTopologicalEdge* Edge = nullptr; while (Segment != End) { if (Edge != Segment->GetEdge()) { Edge = Segment->GetEdge(); PeakEdges.Add(Edge); } LengthBetweenExtremities += Segment->GetLength(); if (LengthBetweenExtremities > InMaxLength) { LengthBetweenExtremities = HUGE_VALUE; break; } Segment = GetNext(Segment); } return LengthBetweenExtremities; };
1151 Записывает в OutLengthBetweenExtremities[0] значение ComputeLengthBetweenExtremities(FirstSide[0], SecondSide.Last(), [](const FEdgeSegment* Segment) { return Segment->GetPrevious(); }, OutPeakEdges[0])
1152 Записывает в OutLengthBetweenExtremities[1] значение ComputeLengthBetweenExtremities(FirstSide.Last(), SecondSide[0], [](const FEdgeSegment* Segment) { return Segment->GetNext(); }, OutPeakEdges[1])
```

<a id="sym-1275236"></a>

## UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength::__anone3bf581c1002

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1125 · function

```
double UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength::__anone3bf581c1002(const FEdgeSegment* Start, const FEdgeSegment* End, FGetNeighborFunc GetNext, TArray<const FTopologicalEdge*>& PeakEdges)
```

Лямбда AST · строки 1125–1149

```
1124 Захват лямбды — [&InMaxLength]
1126 Вызывает PeakEdges.Reserve(10)
1128 Объявляет — double LengthBetweenExtremities = 0;
1129 Объявляет — const FEdgeSegment* Segment = GetNext(Start);
1130 Объявляет — const FTopologicalEdge* Edge = nullptr;
1132 Цикл с условием — while (Segment != End)
1134   Если (Edge != Segment->GetEdge())
1136     Записывает в Edge значение Segment->GetEdge()
1137     Вызывает PeakEdges.Add(Edge)
1140   Обновляет LengthBetweenExtremities операцией += с Segment->GetLength()
1141   Если (LengthBetweenExtremities > InMaxLength)
1143     Записывает в LengthBetweenExtremities значение HUGE_VALUE
1144     Выходит из ближайшего цикла или switch — break;
1146   Записывает в Segment значение GetNext(Segment)
1148 Возвращает LengthBetweenExtremities
```

<a id="sym-1275237"></a>

## UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength::__anone3bf581c1102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1151 · function

```
UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength::__anone3bf581c1102(const FEdgeSegment* Segment)
```

Лямбда AST · строки 1151–1151

```
1151 Захват лямбды — []
1151 Возвращает Segment->GetPrevious()
```

<a id="sym-1275238"></a>

## UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength::__anone3bf581c1202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1152 · function

```
UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength::__anone3bf581c1202(const FEdgeSegment* Segment)
```

Лямбда AST · строки 1152–1152

```
1152 Захват лямбды — []
1152 Возвращает Segment->GetNext()
```

<a id="sym-1275239"></a>

## UE::CADKernel::FThinZone2DFinder::BuildThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1155 · function

```
void UE::CADKernel::FThinZone2DFinder::BuildThinZone(const TArray<FEdgeSegment * > & FirstSide,const TArray<FEdgeSegment * > & SecondSide)
```

AST · строки 1155–1259

```
1157 Если (FirstSide.IsEmpty() || SecondSide.IsEmpty())
1159   Завершает вызов без значения
1162 Объявляет — TFunction<void(const TArray<FEdgeSegment*>&, double&, double&)> ComputeThicknessAndLength = [](const TArray<FEdgeSegment*>& Side, double& MaxThickness, double& SideLength) { SideLength = 0; double SquareMaxThickness = 0; for (const FEdgeSegment* Segment : Side) { const double SquareThickness = Segment->GetCloseSquareDistance(); const double SegmentLength = Segment->GetLength(); SideLength += SegmentLength; if (SquareMaxThickness < SquareThickness) { SquareMaxThickness = SquareThickness; } } MaxThickness = FMath::Sqrt(SquareMaxThickness); };
1180 Объявляет — EThinZone2DType Zone2DType = EThinZone2DType::BetweenLoops;
1181 Объявляет — TArray<const FTopologicalEdge*> PeakEdges[2];
1183 Если (!FirstSide[0]->IsInner() && !SecondSide[0]->IsInner())
1185   Объявляет — double MaxThicknessSide1 = 0;
1186   Объявляет — double MaxThicknessSide2 = 0;
1187   Объявляет — double Side1Length;
1188   Объявляет — double Side2Length;
1190   Вызывает ComputeThicknessAndLength(FirstSide, MaxThicknessSide1, Side1Length)
1191   Вызывает ComputeThicknessAndLength(SecondSide, MaxThicknessSide2, Side2Length)
1193   Объявляет — const double MaxThickness = FMath::Max(MaxThicknessSide1, MaxThicknessSide2);
1194   Объявляет — const double ThinZoneLength = Side1Length + Side2Length;
1196   Объявляет — double LengthBetweenExtremity[2] = { HUGE_VALUE, HUGE_VALUE };
1197   Вызывает GetThinZoneSideConnectionsLength(FirstSide, SecondSide, 3. * MaxThickness, LengthBetweenExtremity, PeakEdges)
1210   Объявляет — const double MaxLengthBetweendSidesToBeAPeak = MaxThickness * 2.;
1211   Объявляет — const double MinThinZoneLengthToBeGlobal = ExternalLoopLength - 2. * MaxLengthBetweendSidesToBeAPeak;
1213   Если (ThinZoneLength > MinThinZoneLengthToBeGlobal || (LengthBetweenExtremity[0] < MaxLengthBetweendSidesToBeAPeak && LengthBetweenExtremity[1] < MaxLengthBetweendSidesToBeAPeak))
1215     Записывает в Zone2DType значение EThinZone2DType::Global
1217   Иначе
1217     Если (LengthBetweenExtremity[0] < MaxLengthBetweendSidesToBeAPeak)
1219       Если (ThinZoneLength < MaxThickness * 3.)
1222         Завершает вызов без значения
1224       Иначе
1226         Записывает в Zone2DType значение EThinZone2DType::PeakStart
1229     Иначе
1229       Если (LengthBetweenExtremity[1] < MaxLengthBetweendSidesToBeAPeak)
1231         Если (ThinZoneLength < MaxThickness * 3.)
1234           Завершает вызов без значения
1236         Иначе
1238           Записывает в Zone2DType значение EThinZone2DType::PeakEnd
1241       Иначе
1243         Записывает в Zone2DType значение EThinZone2DType::Butterfly
1247 Объявляет — FThinZone2D& Zone = ThinZones.Emplace_GetRef(FirstSide, SecondSide);
1249 Вызывает Zone.SetCategory(Zone2DType)
1250 Если (Zone2DType == EThinZone2DType::PeakStart)
1252   Вызывает Zone.SetPeakEdgesMarker(PeakEdges[0])
1254 Иначе
1254   Если (Zone2DType == EThinZone2DType::PeakEnd)
1256     Вызывает Zone.SetPeakEdgesMarker(PeakEdges[1])
1258 Вызывает Zone.AddToEdge()
```

<a id="sym-1275240"></a>

## UE::CADKernel::FThinZone2DFinder::BuildThinZone::__anone3bf581c1302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1163 · function

```
UE::CADKernel::FThinZone2DFinder::BuildThinZone::__anone3bf581c1302(const TArray<FEdgeSegment*>& Side, double& MaxThickness, double& SideLength)
```

Лямбда AST · строки 1163–1178

```
1162 Захват лямбды — []
1164 Записывает в SideLength значение 0
1165 Объявляет — double SquareMaxThickness = 0;
1167 Перебор — for (const FEdgeSegment* Segment : Side)
1169   Объявляет — const double SquareThickness = Segment->GetCloseSquareDistance();
1170   Объявляет — const double SegmentLength = Segment->GetLength();
1171   Обновляет SideLength операцией += с SegmentLength
1172   Если (SquareMaxThickness < SquareThickness)
1174     Записывает в SquareMaxThickness значение SquareThickness
1177 Записывает в MaxThickness значение FMath::Sqrt(SquareMaxThickness)
```

<a id="sym-1275241"></a>

## UE::CADKernel::FThinZone2DFinder::SearchThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1261 · function

```
bool UE::CADKernel::FThinZone2DFinder::SearchThinZones(double InTolerance)
```

AST · строки 1261–1284

```
1263 Вызывает SetTolerance(InTolerance)
1265 Если (!BuildLoopSegments())
1267   Вызывает Face.SetAsDegenerated()
1268   Возвращает false
1271 Вызывает FindCloseSegments()
1273 Вызывает LinkCloseSegments()
1275 Вызывает CheckIfCloseSideOfThinSidesAreNotDegenerated()
1277 Вызывает ImproveThinSide()
1279 Вызывает SplitThinSide()
1281 Вызывает BuildThinZone()
1283 Возвращает (ThinZones.Num() > 0)
```

<a id="sym-1275242"></a>

## UE::CADKernel::FThinZone2DFinder::BuildLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1286 · function

```
bool UE::CADKernel::FThinZone2DFinder::BuildLoopSegments()
```

AST · строки 1286–1403

```
1288 Объявляет — const double GeometricTolerance = Grid.GetTolerance();
1289 Объявляет — const double WishedSegmentLength = FinderTolerance / 5.;
1290 Объявляет — const TArray<TSharedPtr<FTopologicalLoop>>& Loops = Face.GetLoops();
1293 Объявляет — double Length = 0;
1294 Записывает в ExternalLoopLength значение -1.
1295 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Loops)
1297   Объявляет — const double LoopLength = Loop->Length();
1298   Обновляет Length операцией += с LoopLength
1300   Если (Loop->IsExternal())
1302     Записывает в ExternalLoopLength значение LoopLength
1306 Объявляет — const int32 SegmentNum = (int32)(1.2 * Length / WishedSegmentLength);
1307 Вызывает LoopSegments.Empty(SegmentNum)
1310 Объявляет — const TSharedPtr<FTopologicalLoop> OuterLoop = Loops[0];
1311 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Loops)
1313   Объявляет — const bool bIsInnerLoop = (Loop != OuterLoop);
1314   Объявляет — const TArray<FOrientedEdge>& Edges = Loop->GetEdges();
1316   Объявляет — FEdgeSegment* FirstSegment = nullptr;
1317   Объявляет — FEdgeSegment* PrecedingSegment = nullptr;
1319   Перебор — for (const FOrientedEdge& Edge : Edges)
1321     Объявляет — TArray<double> Coordinates;
1323     Объявляет — const double EdgeLength = Edge.Entity->Length();
1324     Объявляет — const double SegmentLength = FMath::Min(FMath::Max(EdgeLength / 1000., WishedSegmentLength), EdgeLength);
1325     Вызывает Edge.Entity->Sample(SegmentLength, Coordinates)
1327     Объявляет — TArray<FVector2d> ScaledPoints;
1329     Объявляет — TArray<FVector2d> Points;
1330     Вызывает Edge.Entity->Approximate2DPoints(Coordinates, Points)
1331     Вызывает Grid.TransformPoints(EGridSpace::UniformScaled, Points, ScaledPoints)
1336     Объявляет — int32 EndPointIndex = ScaledPoints.Num() - 1;
1337     Цикл с условием — while (EndPointIndex > 0 && FVector2d::Distance(ScaledPoints[EndPointIndex], ScaledPoints[EndPointIndex - 1]) < GeometricTolerance)
1339       Операция — EndPointIndex--
1340       Вызывает ScaledPoints.RemoveAt(EndPointIndex)
1341       Вызывает Coordinates.RemoveAt(EndPointIndex)
1344     Если (ScaledPoints.Num() == 1)
1346       Переходит к следующей итерации — continue;
1352     Цикл — for (int32 PointIndex = 1; PointIndex < ScaledPoints.Num(); PointIndex++)
1354       Цикл с условием — while (PointIndex < ScaledPoints.Num() && FVector2d::Distance(ScaledPoints[PointIndex - 1], ScaledPoints[PointIndex]) < GeometricTolerance)
1356         Вызывает ScaledPoints.RemoveAt(PointIndex)
1357         Вызывает Coordinates.RemoveAt(PointIndex)
1361     Если (ScaledPoints.Num() == 1)
1363       Переходит к следующей итерации — continue;
1367     Объявляет — const int32 LastPointIndex = ScaledPoints.Num() - 1;
1369     Объявляет — const int32 Increment = (Edge.Direction == EOrientation::Front) ? 1 : -1;
1370     Объявляет — int32 ISegment2 = (Edge.Direction == EOrientation::Front) ? 1 : LastPointIndex - 1;
1372     Цикл — for (; ISegment2 >= 0 && ISegment2 <= LastPointIndex; ISegment2 += Increment)
1374       Объявляет — const int32 ISegment1 = ISegment2 - Increment;
1375       Объявляет — FEdgeSegment& CurrentSeg = SegmentFatory.New();
1376       Вызывает CurrentSeg.SetBoundarySegment(bIsInnerLoop, Edge.Entity.Get(), Coordinates[ISegment1], Coordinates[ISegment2], ScaledPoints[ISegment1], ScaledPoints[ISegment2])
1378       Вызывает LoopSegments.Add(&CurrentSeg)
1379       Если (!FirstSegment)
1381         Записывает в FirstSegment значение PrecedingSegment = &CurrentSeg
1383       Иначе
1385         Вызывает PrecedingSegment->SetNext(&CurrentSeg)
1387       Записывает в PrecedingSegment значение &CurrentSeg
1391   Если (PrecedingSegment)
1393     Вызывает PrecedingSegment->SetNext(FirstSegment)
1396   Если (!bIsInnerLoop && LoopSegments.Num() < 2)
1398     Возвращает false
1402 Возвращает true
```

<a id="sym-1275243"></a>

## UE::CADKernel::FThinZoneSide::FThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1405 · function

```
UE::CADKernel::FThinZoneSide::FThinZoneSide(FThinZoneSide * InFrontSide,const TArray<FEdgeSegment * > & InSegments)
```

AST · строки 1405–1417

```
1406 Инициализирует — : FrontSide(*InFrontSide) , SideLength(-1) , MediumThickness(-1) , MaxThickness(-1)
1411 Объявляет — const int32 SegmentCount = InSegments.Num();
1412 Вызывает Segments.Reserve(SegmentCount)
1413 Перебор — for (const FEdgeSegment* Segment : InSegments)
1415   Вызывает Segments.Emplace(*Segment)
```

<a id="sym-1275244"></a>

## UE::CADKernel::FThinZone2D::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1419 · function

```
void UE::CADKernel::FThinZone2D::Finalize()
```

AST · строки 1419–1452

```
1421 Объявляет — TFunction<void(TArray<FEdgeSegment>&, TMap<int32, FEdgeSegment*>&)> BuildMap = [](TArray<FEdgeSegment>& Segments, TMap<int32, FEdgeSegment*>& Map) { for (FEdgeSegment& Segment : Segments) { Map.Emplace(Segment.GetId(), &Segment); } };
1429 Объявляет — TFunction<void(TArray<FEdgeSegment>&, TMap<int32, FEdgeSegment*>&)> UpdateReference = [](TArray<FEdgeSegment>& Segments, TMap<int32, FEdgeSegment*>& Map) { for (FEdgeSegment& Segment : Segments) { Segment.UpdateReferences(Map); } };
1437 Объявляет — TMap<int32, FEdgeSegment*> NewSegmentMap;
1439 Объявляет — TArray<FEdgeSegment>& SideASegments = SideA.GetSegments();
1440 Объявляет — TArray<FEdgeSegment>& SideBSegments = SideB.GetSegments();
1441 Вызывает BuildMap(SideASegments, NewSegmentMap)
1442 Вызывает BuildMap(SideBSegments, NewSegmentMap)
1444 Вызывает UpdateReference(SideASegments, NewSegmentMap)
1445 Вызывает UpdateReference(SideBSegments, NewSegmentMap)
1447 Вызывает SideA.ComputeThicknessAndLength()
1448 Вызывает SideB.ComputeThicknessAndLength()
1450 Записывает в Thickness значение (SideA.GetThickness() + SideB.GetThickness()) * 0.5
1451 Записывает в MaxThickness значение FMath::Max(SideA.GetMaxThickness(), SideB.GetMaxThickness())
```

<a id="sym-1275245"></a>

## UE::CADKernel::FThinZone2D::Finalize::__anone3bf581c1402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1422 · function

```
UE::CADKernel::FThinZone2D::Finalize::__anone3bf581c1402(TArray<FEdgeSegment>& Segments, TMap<int32, FEdgeSegment*>& Map)
```

Лямбда AST · строки 1422–1427

```
1421 Захват лямбды — []
1423 Перебор — for (FEdgeSegment& Segment : Segments)
1425   Вызывает Map.Emplace(Segment.GetId(), &Segment)
```

<a id="sym-1275246"></a>

## UE::CADKernel::FThinZone2D::Finalize::__anone3bf581c1502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1430 · function

```
UE::CADKernel::FThinZone2D::Finalize::__anone3bf581c1502(TArray<FEdgeSegment>& Segments, TMap<int32, FEdgeSegment*>& Map)
```

Лямбда AST · строки 1430–1435

```
1429 Захват лямбды — []
1431 Перебор — for (FEdgeSegment& Segment : Segments)
1433   Вызывает Segment.UpdateReferences(Map)
```

<a id="sym-1275247"></a>

## UE::CADKernel::FThinZoneSide::GetImposedPointCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1454 · function

```
int32 UE::CADKernel::FThinZoneSide::GetImposedPointCount()
```

AST · строки 1454–1491

```
1456 Объявляет — TMap<FTopologicalEdge*, FLinearBoundary> ThinZoneOfEdges;
1458 Объявляет — FLinearBoundary* Boundary = nullptr;
1459 Перебор — for (FEdgeSegment& Segment : Segments)
1461   Объявляет — FTopologicalEdge* Edge = nullptr;
1462   Если (Edge != Segment.GetEdge())
1464     Записывает в Edge значение Segment.GetEdge()
1465     Вызывает ThinZoneOfEdges.Emplace(Edge)
1466     Записывает в Boundary значение ThinZoneOfEdges.Find(Edge)
1467     Вызывает Boundary->Set(Segment.GetCoordinate(Start), Segment.GetCoordinate(End))
1469   Иначе
1469     Если (Boundary)
1471       Вызывает Boundary->ExtendTo(Segment.GetCoordinate(Start), Segment.GetCoordinate(End))
1475 Объявляет — int32 ImposedPointCount = 0;
1476 Перебор — for (TPair<FTopologicalEdge*, FLinearBoundary> ThinZoneOfEdge : ThinZoneOfEdges)
1478   Объявляет — FTopologicalEdge* Edge = ThinZoneOfEdge.Key;
1479   Объявляет — FLinearBoundary& ThinZoneBoundary = ThinZoneOfEdge.Value;
1481   Объявляет — const TArray<FImposedCuttingPoint>& ImposedCuttingPoints = Edge->GetImposedCuttingPoints();
1482   Перебор — for (const FImposedCuttingPoint& CuttingPoint : ImposedCuttingPoints)
1484     Если (ThinZoneBoundary.Contains(CuttingPoint.Coordinate))
1486       Операция — ImposedPointCount++
1490 Возвращает ImposedPointCount
```

<a id="sym-1275248"></a>

## UE::CADKernel::FThinZoneSide::ComputeThicknessAndLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1493 · function

```
void UE::CADKernel::FThinZoneSide::ComputeThicknessAndLength()
```

AST · строки 1493–1514

```
1495 Записывает в SideLength значение 0
1496 Объявляет — double SquareMediumThickness = 0;
1497 Объявляет — double SquareMaxThickness = 0;
1499 Перебор — for (const FEdgeSegment& Segment : Segments)
1501   Объявляет — const double SquareThickness = Segment.GetCloseSquareDistance();
1502   Объявляет — const double SegmentLength = Segment.GetLength();
1503   Обновляет SideLength операцией += с SegmentLength
1504   Обновляет SquareMediumThickness операцией += с SquareThickness * SegmentLength
1505   Если (SquareMaxThickness < SquareThickness)
1507     Записывает в SquareMaxThickness значение SquareThickness
1511 Обновляет SquareMediumThickness операцией /= с SideLength
1512 Записывает в MediumThickness значение FMath::Sqrt(SquareMediumThickness)
1513 Записывает в MaxThickness значение FMath::Sqrt(SquareMaxThickness)
```

<a id="sym-1275249"></a>

## UE::CADKernel::FThinZoneSide::GetEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1516 · function

```
void UE::CADKernel::FThinZoneSide::GetEdges(TArray<FTopologicalEdge * > & OutEdges) const
```

AST · строки 1516–1526

```
1518 Перебор — for (FTopologicalEdge* Edge : Edges)
1520   Если (!Edge->IsProcessed())
1522     Вызывает OutEdges.Add(Edge)
1523     Вызывает Edge->SetProcessedMarker()
```

<a id="sym-1275250"></a>

## UE::CADKernel::FThinZoneSide::AddToEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1528 · function

```
void UE::CADKernel::FThinZoneSide::AddToEdge()
```

AST · строки 1528–1562

```
1530 Объявляет — FTopologicalEdge* Edge = nullptr;
1531 Объявляет — FLinearBoundary SideEdgeCoordinate;
1533 Объявляет — TFunction<void(FTopologicalEdge*, FLinearBoundary&) > SetEdge = [this](FTopologicalEdge* Edge, FLinearBoundary& SideEdgeCoordinate) { Edge->AddThinZone(this, SideEdgeCoordinate); Edge->SetThinZoneMarker(); Edges.AddUnique(Edge); };
1540 Перебор — for (FEdgeSegment& EdgeSegment : GetSegments())
1542   Объявляет — double UMin = EdgeSegment.GetCoordinate(ELimit::Start);
1543   Объявляет — double UMax = EdgeSegment.GetCoordinate(ELimit::End);
1544   Вызывает FMath::GetMinMax(UMin, UMax)
1546   Если (Edge != EdgeSegment.GetEdge())
1548     Если (Edge)
1550       Вызывает SetEdge(Edge, SideEdgeCoordinate)
1553     Записывает в Edge значение EdgeSegment.GetEdge()
1554     Вызывает SideEdgeCoordinate.Set(UMin, UMax)
1556   Иначе
1558     Вызывает SideEdgeCoordinate.ExtendTo(UMin, UMax)
1560 Операция — ;
1561 Вызывает SetEdge(Edge, SideEdgeCoordinate)
```

<a id="sym-1275251"></a>

## UE::CADKernel::FThinZoneSide::AddToEdge::__anone3bf581c1602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1534 · function

```
UE::CADKernel::FThinZoneSide::AddToEdge::__anone3bf581c1602(FTopologicalEdge* Edge, FLinearBoundary& SideEdgeCoordinate)
```

Лямбда AST · строки 1534–1538

```
1533 Захват лямбды — [this]
1535 Вызывает Edge->AddThinZone(this, SideEdgeCoordinate)
1536 Вызывает Edge->SetThinZoneMarker()
1537 Вызывает Edges.AddUnique(Edge)
```

<a id="sym-1275252"></a>

## UE::CADKernel::FThinZoneSide::CheckEdgesZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1564 · function

```
void UE::CADKernel::FThinZoneSide::CheckEdgesZoneSide()
```

AST · строки 1564–1579

```
1566 Вызывает ResetMarker1()
1567 Вызывает ResetMarker2()
1568 Перебор — for (FTopologicalEdge* Edge : Edges)
1570   Если (Edge->HasMarker1())
1572     Вызывает SetMarker1()
1574   Если (Edge->HasMarker2())
1576     Вызывает SetMarker2()
```

<a id="sym-1275253"></a>

## UE::CADKernel::FThinZoneSide::SetEdgesZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1581 · function

```
void UE::CADKernel::FThinZoneSide::SetEdgesZoneSide(ESide Side)
```

AST · строки 1581–1592

```
1583 Вызывает ResetMarkers()
1584 Если (Side == ESide::First)
1586   Вызывает Algo::ForEach(Edges, [](FTopologicalEdge* Edge) { Edge->SetMarker1(); })
1588 Иначе
1590   Вызывает Algo::ForEach(Edges, [](FTopologicalEdge* Edge) { Edge->SetMarker2(); })
```

<a id="sym-1275254"></a>

## UE::CADKernel::FThinZoneSide::SetEdgesZoneSide::__anone3bf581c1702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1586 · function

```
UE::CADKernel::FThinZoneSide::SetEdgesZoneSide::__anone3bf581c1702(FTopologicalEdge* Edge)
```

Лямбда AST · строки 1586–1586

```
1586 Захват лямбды — []
1586 Вызывает Edge->SetMarker1()
```

<a id="sym-1275255"></a>

## UE::CADKernel::FThinZoneSide::SetEdgesZoneSide::__anone3bf581c1802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1590 · function

```
UE::CADKernel::FThinZoneSide::SetEdgesZoneSide::__anone3bf581c1802(FTopologicalEdge* Edge)
```

Лямбда AST · строки 1590–1590

```
1590 Захват лямбды — []
1590 Вызывает Edge->SetMarker2()
```

<a id="sym-1275256"></a>

## UE::CADKernel::FThinZoneSide::CleanMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1594 · function

```
void UE::CADKernel::FThinZoneSide::CleanMesh()
```

AST · строки 1594–1608

```
1596 Объявляет — FTopologicalEdge* Edge = nullptr;
1597 Перебор — for (FEdgeSegment& EdgeSegment : GetSegments())
1599   Если (Edge != EdgeSegment.GetEdge())
1601     Записывает в Edge значение EdgeSegment.GetEdge()
1602     Если (!Edge->IsMeshed())
1604       Вызывает Edge->RemovePreMesh()
```

<a id="sym-1275257"></a>

## UE::CADKernel::FThinZone2D::SetPeakEdgesMarker

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1610 · function

```
void UE::CADKernel::FThinZone2D::SetPeakEdgesMarker(const TArray<const FTopologicalEdge * > & PeakEdges)
```

AST · строки 1610–1616

```
1612 Перебор — for (const FTopologicalEdge* Edge : PeakEdges)
1614   Вызывает Edge->SetThinPeakMarker()
```

<a id="sym-1275258"></a>

## UE::CADKernel::FThinZoneSide::GetMeshingState

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1618 · function

```
EMeshingState UE::CADKernel::FThinZoneSide::GetMeshingState() const
```

AST · строки 1618–1647

```
1620 Объявляет — EMeshingState MeshingState = NotMeshed;
1621 Объявляет — int32 EdgeCount = 0;
1622 Объявляет — int32 MeshedEdgeCount = 0;
1624 Объявляет — const FTopologicalEdge* Edge = nullptr;
1625 Перебор — for (const FEdgeSegment& EdgeSegment : Segments)
1627   Если (Edge != EdgeSegment.GetEdge())
1629     Записывает в Edge значение EdgeSegment.GetEdge()
1630     Операция — ++EdgeCount
1631     Если (Edge->GetLinkActiveEdge()->IsMeshed())
1633       Операция — ++MeshedEdgeCount
1638 Если (MeshedEdgeCount == 0)
1640   Возвращает NotMeshed
1642 Иначе
1642   Если (MeshedEdgeCount != EdgeCount)
1644     Возвращает PartiallyMeshed
1646 Возвращает FullyMeshed
```

<a id="sym-1275259"></a>

## UE::CADKernel::FThinZone2D::AddToEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1649 · function

```
void UE::CADKernel::FThinZone2D::AddToEdge()
```

AST · строки 1649–1653

```
1651 Вызывает SideA.AddToEdge()
1652 Вызывает SideB.AddToEdge()
```

<a id="sym-1275260"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1655 · function

```
void UE::CADKernel::FThinZoneSide::GetExistingMeshNodes(const FTopologicalFace & Face,FModelMesh & MeshModel,FReserveContainerFunc & Reserve,FAddMeshNodeFunc & AddMeshNode,const bool bWithTolerance) const
```

AST · строки 1655–1900

```
1657 Объявляет — bool bEdgeIsForward = true;
1658 Объявляет — bool bEdgeIsClosed = false;
1660 Объявляет — int32 Index = 0;
1661 Объявляет — int32 Increment = 1;
1662 Объявляет — double SegmentUMin = 0.;
1663 Объявляет — double SegmentUMax = 0.;
1664 Объявляет — int32 EdgeMeshNodeCount = 0;
1666 Объявляет — TArray<double> CoordinatesOfMesh;
1667 Объявляет — TArray<int32> NodeIndices;
1668 Объявляет — TArray<FPairOfIndex> OppositeNodeIndices;
1669 Объявляет — TArray<double> EdgeElementLength;
1671 Операция — typedef TFunction<bool(double, double)> FCompareMethode;
1672 Объявляет — TFunction<void(double, FCompareMethode)> FindFirstIndex = [&CoordinatesOfMesh, &Index, &Increment](double ULimit, FCompareMethode Compare) { for (; Index >= 0 && Index < CoordinatesOfMesh.Num(); Index += Increment) { if (Compare(ULimit, CoordinatesOfMesh[Index])) { break; } } };
1683 Объявляет — TFunction<double(const int32)> ComputeTolerance = [&EdgeElementLength, &EdgeMeshNodeCount](const int32 Index) { if (Index == 0) { return EdgeElementLength[0] * ASixth; } else if (Index == EdgeMeshNodeCount - 1) { return EdgeElementLength[EdgeMeshNodeCount - 2] * ASixth; } return FMath::Min(EdgeElementLength[Index - 1], EdgeElementLength[Index]) * AThird; };
1696 Объявляет — TFunction<void(const FEdgeSegment&)> AddEdgeMeshNodeIfInclude = [&](const FEdgeSegment& EdgeSegment) { bool bAlreadyDone = false; for (;; Index += Increment) { if (Index < 0) { if (bAlreadyDone) { break; } bAlreadyDone = true; Index = EdgeMeshNodeCount - 1; } else if (Index == EdgeMeshNodeCount) { if (bAlreadyDone) { break; } bAlreadyDone = true; Index = 0; } const double MeshNodeCoordinate = CoordinatesOfMesh[Index]; if (MeshNodeCoordinate < SegmentUMin || MeshNodeCoordinate > SegmentUMax) { break; } const double MeshingTolerance = bWithTolerance ? ComputeTolerance(Index) : 0; const FVector2d MeshNode2D = EdgeSegment.ComputeEdgePoint(MeshNodeCoordinate); AddMeshNode(NodeIndices[Index], MeshNode2D, MeshingTolerance, EdgeSegment, OppositeNodeIndices[Index]); } };
1734 Объявляет — int32 MeshVertexCount = 0;
1735 Объявляет — const FTopologicalEdge* Edge = nullptr;
1736 Перебор — for (const FEdgeSegment& EdgeSegment : GetSegments())
1738   Если (Edge != EdgeSegment.GetEdge())
1740     Записывает в Edge значение EdgeSegment.GetEdge()
1741     Операция — MeshVertexCount++
1743     Если (Edge->GetLinkActiveEdge()->IsMeshed())
1745       Объявляет — const TArray<FVector>& EdgeMeshNodes = Edge->GetMesh()->GetNodeCoordinates();
1746       Обновляет MeshVertexCount операцией += с EdgeMeshNodes.Num()
1748     Иначе
1748       Если (Edge->IsPreMeshed())
1750         Объявляет — const TArray<FCuttingPoint>& EdgeCuttingPoints = Edge->GetCuttingPoints();
1751         Обновляет MeshVertexCount операцией += с EdgeCuttingPoints.Num()
1755 Операция — MeshVertexCount++
1757 Вызывает Reserve(MeshVertexCount)
1762 Объявляет — FTopologicalEdge* Edge = nullptr;
1763 Объявляет — const FTopologicalEdge* ActiveEdge = nullptr;
1765 Объявляет — EOrientation EdgeOrientation = EOrientation::Front;
1767 Перебор — for (const FEdgeSegment& EdgeSegment : GetSegments())
1769   Записывает в SegmentUMin значение EdgeSegment.GetCoordinate(ELimit::Start)
1770   Записывает в SegmentUMax значение EdgeSegment.GetCoordinate(ELimit::End)
1771   Вызывает FMath::GetMinMax(SegmentUMin, SegmentUMax)
1773   Если (Edge != EdgeSegment.GetEdge())
1775     Записывает в Edge значение EdgeSegment.GetEdge()
1776     Записывает в ActiveEdge значение &Edge->GetLinkActiveEdge().Get()
1777     Записывает в bEdgeIsForward значение EdgeSegment.IsForward()
1778     Записывает в EdgeMeshNodeCount значение 0
1780     Записывает в bEdgeIsClosed значение Edge->IsClosed()
1782     Если (!Edge->IsDegenerated())
1784       Если (ActiveEdge->IsPreMeshed())
1787         Объявляет — FAddCuttingPointFunc AddCuttingPoint = [&Edge](const double Coordinate, const ECoordinateType Type, const FPairOfIndex OppositNodeIndices, const double DeltaU) { Edge->AddTwinsCuttingPoint(Coordinate, DeltaU); };
1792         Объявляет — const bool bOnlyWithOppositeNode = false;
1793         Вызывает Edge->TransferCuttingPointFromMeshedEdge(bOnlyWithOppositeNode, AddCuttingPoint)
1796         Объявляет — const TArray<FCuttingPoint>& CuttingPoints = Edge->GetCuttingPoints();
1797         Записывает в EdgeMeshNodeCount значение CuttingPoints.Num()
1798         Если (EdgeMeshNodeCount >= 2)
1800           Вызывает CoordinatesOfMesh.Empty(EdgeMeshNodeCount)
1801           Вызывает OppositeNodeIndices.Empty(EdgeMeshNodeCount)
1802           Цикл — for (int32 Cndex = 0; Cndex < EdgeMeshNodeCount; ++Cndex)
1804             Объявляет — const FCuttingPoint& CuttingPoint = CuttingPoints[Cndex];
1805             Вызывает CoordinatesOfMesh.Add(CuttingPoint.Coordinate)
1806             Вызывает OppositeNodeIndices.Emplace(CuttingPoint.OppositNodeIndices)
1809           Если (ActiveEdge->IsMeshed())
1811             Вызывает NodeIndices.Empty(EdgeMeshNodeCount)
1812             Объявляет — const FEdgeMesh* EdgeMesh = Edge->GetMesh();
1813             Если (!EdgeMesh)
1815               Переходит к следующей итерации — continue;
1818             Вызывает NodeIndices.Add(Edge->GetStartVertex()->GetMesh()->GetMesh())
1820             Объявляет — const int32 InnerEdgeMeshNodeCount = EdgeMeshNodeCount - 2;
1821             Объявляет — int32 StartMeshVertexId = EdgeMesh->GetStartVertexId();
1822             Если (Edge->IsSameDirection(*ActiveEdge))
1824               Цикл — for (int32 Cndex = 0; Cndex < InnerEdgeMeshNodeCount; ++Cndex)
1826                 Вызывает NodeIndices.Add(StartMeshVertexId++)
1829             Иначе
1831               Обновляет StartMeshVertexId операцией += с InnerEdgeMeshNodeCount
1832               Цикл — for (int32 Cndex = 0; Cndex < InnerEdgeMeshNodeCount; ++Cndex)
1834                 Вызывает NodeIndices.Add(--StartMeshVertexId)
1838             Вызывает NodeIndices.Add(Edge->GetEndVertex()->GetMesh()->GetMesh())
1840           Иначе
1842             Вызывает NodeIndices.Init(-1, EdgeMeshNodeCount)
1843             Записывает в NodeIndices[0] значение Edge->GetStartVertex()->GetMesh()->GetMesh()
1844             Записывает в NodeIndices.Last() значение Edge->GetEndVertex()->GetMesh()->GetMesh()
1848       Иначе
1850         Вызывает CoordinatesOfMesh.Reset(2)
1851         Вызывает NodeIndices.Reset(2)
1852         Вызывает OppositeNodeIndices.Reset(2)
1854         Вызывает CoordinatesOfMesh.Add(Edge->GetBoundary().GetMin())
1855         Вызывает CoordinatesOfMesh.Add(Edge->GetBoundary().GetMax())
1856         Вызывает NodeIndices.Add(Edge->GetStartVertex()->GetMesh()->GetMesh())
1857         Вызывает NodeIndices.Add(Edge->GetEndVertex()->GetMesh()->GetMesh())
1858         Вызывает OppositeNodeIndices.Add(FPairOfIndex::Undefined)
1859         Вызывает OppositeNodeIndices.Add(FPairOfIndex::Undefined)
1860         Записывает в EdgeMeshNodeCount значение 2
1863       Если (bWithTolerance)
1865         Если (ActiveEdge->IsMeshed())
1867           Записывает в EdgeElementLength значение Edge->GetMesh()->GetElementLengths()
1868           Если (EdgeElementLength.Num() + 1 != EdgeMeshNodeCount)
1870             Записывает в EdgeElementLength значение Edge->GetPreElementLengths()
1873         Иначе
1875           Записывает в EdgeElementLength значение Edge->GetPreElementLengths()
1879       Если (bEdgeIsForward)
1881         Записывает в Index значение 0
1882         Записывает в Increment значение 1
1883         Вызывает FindFirstIndex(SegmentUMin, [](double Value1, double Value2) { return (Value1 < Value2); })
1885       Иначе
1887         Записывает в Index значение EdgeMeshNodeCount - 1
1888         Записывает в Increment значение -1
1889         Вызывает FindFirstIndex(SegmentUMax, [](double Value1, double Value2) { return (Value1 > Value2); })
1894   Если (EdgeMeshNodeCount)
1896     Вызывает AddEdgeMeshNodeIfInclude(EdgeSegment)
```

<a id="sym-1275261"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1673 · function

```
UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1902(double ULimit, FCompareMethode Compare)
```

Лямбда AST · строки 1673–1681

```
1672 Захват лямбды — [&CoordinatesOfMesh, &Index, &Increment]
1674 Цикл — for (; Index >= 0 && Index < CoordinatesOfMesh.Num(); Index += Increment)
1676   Если (Compare(ULimit, CoordinatesOfMesh[Index]))
1678     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1275262"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1684 · function

```
UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1a02(const int32 Index)
```

Лямбда AST · строки 1684–1694

```
1683 Захват лямбды — [&EdgeElementLength, &EdgeMeshNodeCount]
1685 Если (Index == 0)
1687   Возвращает EdgeElementLength[0] * ASixth
1689 Иначе
1689   Если (Index == EdgeMeshNodeCount - 1)
1691     Возвращает EdgeElementLength[EdgeMeshNodeCount - 2] * ASixth
1693 Возвращает FMath::Min(EdgeElementLength[Index - 1], EdgeElementLength[Index]) * AThird
```

<a id="sym-1275263"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1b02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1697 · function

```
UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1b02(const FEdgeSegment& EdgeSegment)
```

Лямбда AST · строки 1697–1730

```
1696 Захват лямбды — [&]
1698 Объявляет — bool bAlreadyDone = false;
1699 Цикл — for (;; Index += Increment)
1701   Если (Index < 0)
1703     Если (bAlreadyDone)
1705       Выходит из ближайшего цикла или switch — break;
1707     Записывает в bAlreadyDone значение true
1708     Записывает в Index значение EdgeMeshNodeCount - 1
1710   Иначе
1710     Если (Index == EdgeMeshNodeCount)
1712       Если (bAlreadyDone)
1714         Выходит из ближайшего цикла или switch — break;
1716       Записывает в bAlreadyDone значение true
1717       Записывает в Index значение 0
1720   Объявляет — const double MeshNodeCoordinate = CoordinatesOfMesh[Index];
1721   Если (MeshNodeCoordinate < SegmentUMin || MeshNodeCoordinate > SegmentUMax)
1723     Выходит из ближайшего цикла или switch — break;
1726   Объявляет — const double MeshingTolerance = bWithTolerance ? ComputeTolerance(Index) : 0;
1727   Объявляет — const FVector2d MeshNode2D = EdgeSegment.ComputeEdgePoint(MeshNodeCoordinate);
1728   Вызывает AddMeshNode(NodeIndices[Index], MeshNode2D, MeshingTolerance, EdgeSegment, OppositeNodeIndices[Index])
```

<a id="sym-1275264"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1c02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1788 · function

```
UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1c02(const double Coordinate, const ECoordinateType Type, const FPairOfIndex OppositNodeIndices, const double DeltaU)
```

Лямбда AST · строки 1788–1790

```
1787 Захват лямбды — [&Edge]
1789 Вызывает Edge->AddTwinsCuttingPoint(Coordinate, DeltaU)
```

<a id="sym-1275265"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1d02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1883 · function

```
UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1d02(double Value1, double Value2)
```

Лямбда AST · строки 1883–1883

```
1883 Захват лямбды — []
1883 Возвращает (Value1 < Value2)
```

<a id="sym-1275266"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1e02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.cpp, строка 1889 · function

```
UE::CADKernel::FThinZoneSide::GetExistingMeshNodes::__anone3bf581c1e02(double Value1, double Value2)
```

Лямбда AST · строки 1889–1889

```
1889 Захват лямбды — []
1889 Возвращает (Value1 > Value2)
```

<a id="sym-1275267"></a>

## UE::CADKernel::FThinZone2DFinder::FThinZone2DFinder

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 44 · function

```
UE::CADKernel::FThinZone2DFinder::FThinZone2DFinder(const FGridBase & InGrid,const FTopologicalFace & InFace)
```

AST · строки 44–52

```
45 Инициализирует — : Grid(InGrid) , Face(InFace) , SegmentFatory()
49 Ветка препроцессора — #ifdef DEBUG_CADKERNEL
50   Записывает в bDisplay значение Grid.bDisplay
```

<a id="sym-1275268"></a>

## UE::CADKernel::FThinZone2DFinder::SearchThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 54 · prototype

```
bool UE::CADKernel::FThinZone2DFinder::SearchThinZones(double InFinderTolerance)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275241)

<a id="sym-1275269"></a>

## UE::CADKernel::FThinZone2DFinder::GetThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 56 · function

```
TArray<FThinZone2D> & UE::CADKernel::FThinZone2DFinder::GetThinZones()
```

Границы Ctags · строки 56–59

```
58 Возвращает ThinZones
```

<a id="sym-1275270"></a>

## UE::CADKernel::FThinZone2DFinder::SetTolerance

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 64 · function

```
void UE::CADKernel::FThinZone2DFinder::SetTolerance(double InFinderTolerance)
```

AST · строки 64–68

```
66 Записывает в FinderTolerance значение InFinderTolerance
67 Записывает в SquareFinderTolerance значение FMath::Square(FinderTolerance)
```

<a id="sym-1275271"></a>

## UE::CADKernel::FThinZone2DFinder::BuildLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 73 · prototype

```
bool UE::CADKernel::FThinZone2DFinder::BuildLoopSegments()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275242)

Комментарий исходника

```
@return false if the main loop is empty
```

<a id="sym-1275272"></a>

## UE::CADKernel::FThinZone2DFinder::FindCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 75 · prototype

```
void UE::CADKernel::FThinZone2DFinder::FindCloseSegments()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275211)

<a id="sym-1275273"></a>

## UE::CADKernel::FThinZone2DFinder::FindCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 80 · prototype

```
void UE::CADKernel::FThinZone2DFinder::FindCloseSegments(const TArray<FEdgeSegment * > & Segments,const TArray<const TArray<FEdgeSegment * > * > & OppositeSides)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275214)

Комментарий исходника

```
For Segment with Marker1 in Segments, find in OppositeSides the closest segment in the respect of the criteria
```

<a id="sym-1275274"></a>

## UE::CADKernel::FThinZone2DFinder::LinkCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 86 · prototype

```
void UE::CADKernel::FThinZone2DFinder::LinkCloseSegments()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275216)

Комментарий исходника

```
Fill ThinZoneSides (TArray<TArray<FEdgeSegment*>>)
Each TArray<FEdgeSegment*> is an array of connected segment defining a side of one (or more) thin zone
```

<a id="sym-1275275"></a>

## UE::CADKernel::FThinZone2DFinder::ImproveThinSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 99 · prototype

```
void UE::CADKernel::FThinZone2DFinder::ImproveThinSide()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275221)

Комментарий исходника

```
Two adjacent sides can be separated by a small chain of segments slightly too far to another side be considered as thin side. If this kind of chain is find, the three chains are merged.
E.g. Side(n-1) and Side(n) are close from Side(k)
                          _
                         / \ <-- a small chain of segments slightly too far                          / \
                        /   \												                       /   \
   #-------------------#     #-----------------#              ====>		      #-------------------/     \-----------------#
         Side(n-1)                  Side(n)									                      Side(n)                  
   #-------------------------------------------#								  #-------------------------------------------#
                     Side(k)                                                                       Side(k)
```

<a id="sym-1275276"></a>

## UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 112 · prototype

```
bool UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSideIsNotDegenerated(TArray<FEdgeSegment * > & Side)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275218)

Комментарий исходника

```
Check that the thin side is not opposite to a unique point

    #-----------------------#  a Side


                                     #------------ 
                                    /
          The opposite unique point 
@return false if the opposite is degenerated
```

<a id="sym-1275277"></a>

## UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSidesAreNotDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 113 · prototype

```
void UE::CADKernel::FThinZone2DFinder::CheckIfCloseSideOfThinSidesAreNotDegenerated()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275217)

<a id="sym-1275278"></a>

## UE::CADKernel::FThinZone2DFinder::SplitThinSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 126 · prototype

```
void UE::CADKernel::FThinZone2DFinder::SplitThinSide()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275231)

Комментарий исходника

```
SplitThinSide splits chain in front of many other chain eg.
Side A is close to Side B then Side C
Side A has to be split in two

                     Side A
    #----------------------------------------#

    #-----------------# #--------------------# 
         Side B               Side C
```

<a id="sym-1275279"></a>

## UE::CADKernel::FThinZone2DFinder::BuildThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 128 · prototype

```
void UE::CADKernel::FThinZone2DFinder::BuildThinZone()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275234)

<a id="sym-1275280"></a>

## UE::CADKernel::FThinZone2DFinder::BuildThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 129 · prototype

```
void UE::CADKernel::FThinZone2DFinder::BuildThinZone(const TArray<FEdgeSegment * > & FirstSide,const TArray<FEdgeSegment * > & SecondSide)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275239)

<a id="sym-1275281"></a>

## UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 130 · prototype

```
void UE::CADKernel::FThinZone2DFinder::GetThinZoneSideConnectionsLength(const TArray<FEdgeSegment * > & FirstSide,const TArray<FEdgeSegment * > & SecondSide,double InMaxLength,double * OutLengthBetweenExtremities,TArray<const FTopologicalEdge * > * OutPeakEdges)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275235)

<a id="sym-1275282"></a>

## UE::CADKernel::FThinZone2DFinder::DisplayCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 137 · prototype

```
void UE::CADKernel::FThinZone2DFinder::DisplayCloseSegments()
```

Реализация для этой записи пока не установлена.

<a id="sym-1275283"></a>

## UE::CADKernel::FThinZone2DFinder::DisplayLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 138 · prototype

```
void UE::CADKernel::FThinZone2DFinder::DisplayLoopSegments()
```

Реализация для этой записи пока не установлена.

<a id="sym-1275284"></a>

## UE::CADKernel::FThinZone2DFinder::DisplaySegmentsOfThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 139 · prototype

```
void UE::CADKernel::FThinZone2DFinder::DisplaySegmentsOfThinZone()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 344](symbols-1276.md#sym-1275216)

<a id="sym-1275285"></a>

## UE::CADKernel::ThinZone::DisplayEdgeSegmentAndProjection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 147 · prototype

```
void UE::CADKernel::ThinZone::DisplayEdgeSegmentAndProjection(const FEdgeSegment * Segment,EVisuProperty SegColor,EVisuProperty OppositeColor,EVisuProperty ProjectionColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275286"></a>

## UE::CADKernel::ThinZone::DisplayEdgeSegmentAndProjection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 148 · prototype

```
void UE::CADKernel::ThinZone::DisplayEdgeSegmentAndProjection(const FEdgeSegment * Segment,const FEdgeSegment * Opposite,EVisuProperty SegColor,EVisuProperty OppositeColor,EVisuProperty ProjectionColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275287"></a>

## UE::CADKernel::ThinZone::DisplayEdgeSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 149 · prototype

```
void UE::CADKernel::ThinZone::DisplayEdgeSegment(const FEdgeSegment * EdgeSegment,EVisuProperty Color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275288"></a>

## UE::CADKernel::ThinZone::DisplayEdgeSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 150 · prototype

```
void UE::CADKernel::ThinZone::DisplayEdgeSegment(const FEdgeSegment * EdgeSegment,EVisuProperty Color,int32 Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275289"></a>

## UE::CADKernel::ThinZone::DisplayThinZoneSidesAndCloses

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 151 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZoneSidesAndCloses(const TArray<TArray<FEdgeSegment * >> & ThinZoneSides)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275290"></a>

## UE::CADKernel::ThinZone::DisplayThinZoneSides

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 152 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZoneSides(const TArray<TArray<FEdgeSegment * >> & ThinZoneSides)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275291"></a>

## UE::CADKernel::ThinZone::DisplayThinZoneSides2

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 153 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZoneSides2(const TArray<TArray<FEdgeSegment * >> & ThinZoneSides)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275292"></a>

## UE::CADKernel::ThinZone::DisplayThinZoneSide2

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 154 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZoneSide2(const TArray<FEdgeSegment * > & Side,int32 Index,bool bSplitBySide=false,bool bSplitBySegment=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275293"></a>

## UE::CADKernel::ThinZone::DisplayThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 155 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZoneSide(const TArray<FEdgeSegment * > & Side,int32 Index,EVisuProperty Color,bool bSplitBySegment=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275294"></a>

## UE::CADKernel::ThinZone::DisplayThinZoneSideAndClose

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 156 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZoneSideAndClose(const TArray<FEdgeSegment * > & Side,int32 Index,bool bSplitBySegment=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275295"></a>

## UE::CADKernel::ThinZone::DisplayThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 157 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZoneSide(const FThinZoneSide & Side,int32 Index,EVisuProperty Color,bool bSplitBySegment=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275296"></a>

## UE::CADKernel::ThinZone::DisplayThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/ThinZone2DFinder.h, строка 158 · prototype

```
void UE::CADKernel::ThinZone::DisplayThinZones(const TArray<FThinZone2D> & ThinZones)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275297"></a>

## UE::CADKernel::FBody::AddShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Body.cpp, строка 10 · function

```
void UE::CADKernel::FBody::AddShell(TSharedRef<FShell> Shell)
```

AST · строки 10–14

```
12 Вызывает Shells.Add(Shell)
13 Вызывает Shell->SetHost(this)
```

<a id="sym-1275298"></a>

## UE::CADKernel::FBody::RemoveEmptyShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Body.cpp, строка 16 · function

```
void UE::CADKernel::FBody::RemoveEmptyShell()
```

AST · строки 16–34

```
18 Объявляет — TArray<TSharedPtr<FShell>> NewShells;
19 Вызывает NewShells.Reserve(Shells.Num())
20 Перебор — for (TSharedPtr<FShell> Shell : Shells)
22   Если (!Shell->IsDeleted() && Shell->FaceCount() > 0)
24     Вызывает NewShells.Emplace(Shell)
26   Иначе
28     Вызывает Shell->Delete()
29     Вызывает Shell->ResetHost()
33 Записывает в Shells значение MoveTemp(NewShells)
```

<a id="sym-1275299"></a>

## UE::CADKernel::FBody::Remove

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Body.cpp, строка 36 · function

```
void UE::CADKernel::FBody::Remove(const FTopologicalShapeEntity * ShellToRemove)
```

AST · строки 36–48

```
38 Если (!ShellToRemove)
40   Завершает вызов без значения
43 Объявляет — int32 Index = Shells.IndexOfByPredicate([&](const TSharedPtr<FShell>& Shell) { return (Shell.Get() == ShellToRemove); });
44 Если (Index >= 0)
46   Вызывает Shells.RemoveAt(Index)
```

<a id="sym-1275300"></a>

## UE::CADKernel::FBody::Remove::__anond36929220102

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Body.cpp, строка 43 · function

```
UE::CADKernel::FBody::Remove::__anond36929220102(const TSharedPtr<FShell>& Shell)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [&]
43 Возвращает (Shell.Get() == ShellToRemove)
```

<a id="sym-1275301"></a>

## UE::CADKernel::FFaceAnalyzer::FindClosedSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.cpp, строка 13 · function

```
void UE::CADKernel::FFaceAnalyzer::FindClosedSegments(Topo::FThinFaceContext & Context)
```

AST · строки 13–114

```
15 Ветка препроцессора — #ifdef DEBUG_THIN_FACE
16   Объявляет — F3DDebugSession _(TEXT("Find Closed Segment"));
19 Объявляет — bool bEdgeIsConnectedToAnotherEdgeOfTheFace = false;
20 Объявляет — const FTopologicalEdge* Edge = nullptr;
21 Перебор — for (Topo::FEdgeSegment* Segment : Context.LoopSegments)
23   Если (Segment->GetEdge() != Edge)
25     Записывает в Edge значение Segment->GetEdge()
26     Записывает в bEdgeIsConnectedToAnotherEdgeOfTheFace значение false
27     Перебор — for (FTopologicalEdge* Twin : Edge->GetTwinEntities())
29       Если (Twin == Edge)
31         Переходит к следующей итерации — continue;
33       Если (Twin->GetFace() == &Face)
35         Записывает в bEdgeIsConnectedToAnotherEdgeOfTheFace значение true
36         Выходит из ближайшего цикла или switch — break;
40   Если (bEdgeIsConnectedToAnotherEdgeOfTheFace)
42     Вызывает Segment->SetAsThinZone()
49 Перебор — for (Topo::FEdgeSegment* Segment : Context.LoopSegments)
51   Если (Segment->IsThinZone())
53     Переходит к следующей итерации — continue;
56   Объявляет — const FVector& Point = Segment->GetMiddle();
58   Объявляет — Topo::FEdgeSegment* ClosedSegment = nullptr;
60   Объявляет — double MinSquareDistance = HUGE_VALUE;
62   Перебор — for (Topo::FEdgeSegment* Candidate : Context.LoopSegments)
65     Если (Candidate->IsThinZone())
67       Переходит к следующей итерации — continue;
70     Объявляет — const FVector& CenterPointCandidate = Candidate->GetMiddle();
71     Объявляет — const double SquareDistanceToCenter = FVector::DistSquared(CenterPointCandidate, Point);
74     Если (SquareDistanceToCenter > MinSquareDistance)
76       Переходит к следующей итерации — continue;
79     Объявляет — const FVector& FirstPointCandidate = Candidate->GetExtemity(ELimit::Start);
80     Объявляет — const FVector& SecondPointCandidate = Candidate->GetExtemity(ELimit::End);
82     Объявляет — double Coordinate;
83     Объявляет — FVector Projection = ProjectPointOnSegment<FVector>(Point, FirstPointCandidate, SecondPointCandidate, Coordinate, true);
85     Объявляет — double SquareDistance = FVector::DistSquared(Point, Projection);
86     Если (SquareDistance > MinSquareDistance)
88       Переходит к следующей итерации — continue;
92     Объявляет — double CosAngle = Segment->ComputeCosAngleOf(Candidate);
93     Если (CosAngle > -0.5)
95       Переходит к следующей итерации — continue;
98     Записывает в MinSquareDistance значение SquareDistance
99     Записывает в ClosedSegment значение Candidate
102   Если (ClosedSegment)
104     Вызывает Segment->SetClosedSegment(ClosedSegment, MinSquareDistance)
106     Ветка препроцессора — #ifdef DEBUG_THIN_FACE
108       Вызывает DisplaySegment(Segment->GetExtemity(ELimit::Start), Segment->GetExtemity(ELimit::End), 0, EVisuProperty::BlueCurve)
109       Вызывает DisplaySegment(ClosedSegment->GetExtemity(ELimit::Start), ClosedSegment->GetExtemity(ELimit::End), 0, EVisuProperty::RedCurve)
```

<a id="sym-1275302"></a>

## UE::CADKernel::FFaceAnalyzer::Analyze

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.cpp, строка 117 · function

```
void UE::CADKernel::FFaceAnalyzer::Analyze(Topo::FThinFaceContext & Context)
```

AST · строки 117–197

```
119 Если (Context.LoopSegments.IsEmpty())
121   Завершает вызов без значения
124 Объявляет — const FTopologicalEdge* Edge = Context.LoopSegments[0]->GetEdge();
125 Объявляет — double MaxSquareDistance = 0;
126 Объявляет — double MedSquareDistance = 0;
127 Объявляет — double EdgeLength = 0;
128 Объявляет — bool bIsThinZone = false;
130 Объявляет — TFunction<void()> SetEdgeMaxGap = [&]() { if (EdgeLength * 1.2 > Edge->Length()) { MedSquareDistance /= EdgeLength; } else if(!bIsThinZone) { MedSquareDistance = DOUBLE_BIG_NUMBER; MaxSquareDistance = DOUBLE_BIG_NUMBER; } if (bIsThinZone) { Context.EdgeSquareDistance.Add(0.); Context.EdgeMaxSquareDistance.Add(0.); return; } if (MaxSquareDistance < 2 * SquareTolerance) { Context.EdgeSquareDistance.Add(MedSquareDistance); Context.EdgeMaxSquareDistance.Add(MaxSquareDistance); Context.MaxSquareDistance = FMath::Max(Context.MaxSquareDistance, MaxSquareDistance); Context.ThinSideEdgeLength += Edge->Length(); } else { Context.EdgeSquareDistance.Add(-1.); Context.EdgeMaxSquareDistance.Add(-1.); Context.OppositSideEdgeLength += Edge->Length(); } Context.ExternalLoopLength += Edge->Length(); };
165 Вызывает Context.EdgeSquareDistance.Reserve(Context.Loop.EdgeCount())
166 Вызывает Context.EdgeMaxSquareDistance.Reserve(Context.Loop.EdgeCount())
168 Перебор — for (Topo::FEdgeSegment* Segment : Context.LoopSegments)
170   Если (Segment->GetEdge() != Edge)
172     Вызывает SetEdgeMaxGap()
174     Записывает в Edge значение Segment->GetEdge()
175     Записывает в MaxSquareDistance значение 0.
176     Записывает в MedSquareDistance значение 0.
177     Записывает в EdgeLength значение 0.
178     Записывает в bIsThinZone значение false
181   Если (Segment->IsThinZone())
183     Записывает в bIsThinZone значение true
185   Иначе
185     Если (Segment->GetClosedSquareDistance() > 0)
187       Обновляет MedSquareDistance операцией += с Segment->GetLength() * Segment->GetClosedSquareDistance()
188       Обновляет EdgeLength операцией += с Segment->GetLength()
189       Если (MaxSquareDistance < Segment->GetClosedSquareDistance())
191         Записывает в MaxSquareDistance значение Segment->GetClosedSquareDistance()
196 Вызывает SetEdgeMaxGap()
```

<a id="sym-1275303"></a>

## UE::CADKernel::FFaceAnalyzer::Analyze::__anon03e5ae290102

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.cpp, строка 131 · function

```
UE::CADKernel::FFaceAnalyzer::Analyze::__anon03e5ae290102()
```

Лямбда AST · строки 131–163

```
130 Захват лямбды — [&]
132 Если (EdgeLength * 1.2 > Edge->Length())
134   Обновляет MedSquareDistance операцией /= с EdgeLength
136 Иначе
136   Если (!bIsThinZone)
138     Записывает в MedSquareDistance значение DOUBLE_BIG_NUMBER
139     Записывает в MaxSquareDistance значение DOUBLE_BIG_NUMBER
142 Если (bIsThinZone)
144   Вызывает Context.EdgeSquareDistance.Add(0.)
145   Вызывает Context.EdgeMaxSquareDistance.Add(0.)
146   Завершает вызов без значения
149 Если (MaxSquareDistance < 2 * SquareTolerance)
151   Вызывает Context.EdgeSquareDistance.Add(MedSquareDistance)
152   Вызывает Context.EdgeMaxSquareDistance.Add(MaxSquareDistance)
153   Записывает в Context.MaxSquareDistance значение FMath::Max(Context.MaxSquareDistance, MaxSquareDistance)
154   Обновляет Context.ThinSideEdgeLength операцией += с Edge->Length()
156 Иначе
158   Вызывает Context.EdgeSquareDistance.Add(-1.)
159   Вызывает Context.EdgeMaxSquareDistance.Add(-1.)
160   Обновляет Context.OppositSideEdgeLength операцией += с Edge->Length()
162 Обновляет Context.ExternalLoopLength операцией += с Edge->Length()
```

<a id="sym-1275304"></a>

## UE::CADKernel::FFaceAnalyzer::BuildLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.cpp, строка 200 · function

```
void UE::CADKernel::FFaceAnalyzer::BuildLoopSegments(Topo::FThinFaceContext & Context)
```

AST · строки 200–239

```
202 Объявляет — double Length = 0;
204 Объявляет — const TArray<FOrientedEdge>& Edges = Context.Loop.GetEdges();
206 Вызывает Context.LoopSegments.Empty()
208 Перебор — for (const FOrientedEdge& OrientedEdge : Edges)
210   Объявляет — const FTopologicalEdge* Edge = OrientedEdge.Entity.Get();
211   Если (Edge->IsDeletedOrDegenerated())
213     Переходит к следующей итерации — continue;
216   Объявляет — TArray<double> Coordinates;
217   Объявляет — TArray<FVector> Points;
218   Вызывает Edge->GetCurve()->GetDiscretizationPoints(Edge->GetBoundary(), Coordinates, Points)
220   Если (OrientedEdge.Direction == EOrientation::Back)
222     Вызывает Algo::Reverse(Coordinates)
223     Вызывает Algo::Reverse(Points)
226   Объявляет — int32 PointCount = Points.Num();
228   Вызывает Context.LoopSegments.Reserve(Context.LoopSegments.Num() + PointCount)
230   Цикл — for (int32 ISegment = 0; ISegment < PointCount - 1; ISegment++)
232     Объявляет — const int32 Index1 = ISegment;
233     Объявляет — const int32 Index2 = ISegment + 1;
234     Объявляет — Topo::FEdgeSegment& CurrentSeg = Context.SegmentFatory.New();
235     Вызывает CurrentSeg.SetBoundarySegment(Edge, Coordinates[Index1], Coordinates[Index2], Points[Index1], Points[Index2])
236     Вызывает Context.LoopSegments.Add(&CurrentSeg)
```

<a id="sym-1275305"></a>

## UE::CADKernel::FFaceAnalyzer::IsThinFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.cpp, строка 241 · function

```
bool UE::CADKernel::FFaceAnalyzer::IsThinFace(double & OutGapSize)
```

AST · строки 241–268

```
243 Ветка препроцессора — #ifdef DEBUG_THIN_FACE
244   Объявляет — F3DDebugSession _(TEXT("Thin Surface"));
246 Объявляет — FTopologicalLoop* Loop = Face.GetExternalLoop().Get();
247 Если (!Loop)
249   Возвращает true
252 Объявляет — Topo::FThinFaceContext Context(*Loop);
254 Вызывает BuildLoopSegments(Context)
256 Вызывает FindClosedSegments(Context)
258 Вызывает Analyze(Context)
260 Если (Context.OppositSideEdgeLength < MaxOppositSideLength || (Context.ThinSideEdgeLength > Context.OppositSideEdgeLength && Context.MaxSquareDistance < SquareTolerance ) )
262   Записывает в OutGapSize значение sqrt(Context.MaxSquareDistance)
263   Возвращает true
266 Записывает в OutGapSize значение DOUBLE_BIG_NUMBER
267 Возвращает false
```

<a id="sym-1275306"></a>

## UE::CADKernel::Topo::FEdgeSegment::FEdgeSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 49 · prototype

```
UE::CADKernel::Topo::FEdgeSegment::FEdgeSegment()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275307"></a>

## UE::CADKernel::Topo::FEdgeSegment::~FEdgeSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 51 · prototype

```
UE::CADKernel::Topo::FEdgeSegment::~FEdgeSegment()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275308"></a>

## UE::CADKernel::Topo::FEdgeSegment::SetBoundarySegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 53 · function

```
void UE::CADKernel::Topo::FEdgeSegment::SetBoundarySegment(const FTopologicalEdge * InEdge,double InStartU,double InEndU,const FVector & InStartPoint,const FVector & InEndPoint)
```

AST · строки 53–73

```
55 Записывает в Edge значение InEdge
56 Записывает в Coordinates[ELimit::Start] значение InStartU
57 Записывает в Coordinates[ELimit::End] значение InEndU
58 Записывает в Points[ELimit::Start] значение InStartPoint
59 Записывает в Points[ELimit::End] значение InEndPoint
60 Записывает в Middle значение (Points[ELimit::Start] + Points[ELimit::End]) * 0.5
61 Записывает в Vector значение Points[ELimit::End] - Points[ELimit::Start]
63 Записывает в ClosedSegment значение nullptr
65 Записывает в SquareDistanceToClosedSegment значение -1.
66 Записывает в Length значение FVector::Distance(Points[ELimit::Start], Points[ELimit::End])
68 Записывает в MiddleAxis значение FVectorUtil::DiagonalAxisCoordinate(Middle)
70 Ветка препроцессора — #ifdef CADKERNEL_DEV
71   Записывает в Id значение LastId++
```

<a id="sym-1275309"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetVector

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 75 · function

```
const FVector UE::CADKernel::Topo::FEdgeSegment::GetVector() const
```

AST · строки 75–78

```
77 Возвращает Vector
```

<a id="sym-1275310"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetId

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 81 · function

```
FIdent UE::CADKernel::Topo::FEdgeSegment::GetId() const
```

AST · строки 81–84

```
83 Возвращает Id
```

<a id="sym-1275311"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 87 · function

```
const FTopologicalEdge * UE::CADKernel::Topo::FEdgeSegment::GetEdge() const
```

AST · строки 87–90

```
89 Возвращает Edge
```

<a id="sym-1275312"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 92 · function

```
double UE::CADKernel::Topo::FEdgeSegment::GetLength() const
```

AST · строки 92–95

```
94 Возвращает Length
```

<a id="sym-1275313"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetMiddle

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 97 · function

```
FVector UE::CADKernel::Topo::FEdgeSegment::GetMiddle() const
```

AST · строки 97–100

```
99 Возвращает Middle
```

<a id="sym-1275314"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetExtemity

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 102 · function

```
const FVector & UE::CADKernel::Topo::FEdgeSegment::GetExtemity(const ELimit Limit) const
```

Возвращает результат индексирования Points значением Limit. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 102–105

```
104 Возвращает Points[Limit]
```

<a id="sym-1275315"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 107 · function

```
double UE::CADKernel::Topo::FEdgeSegment::GetCoordinate(const ELimit Limit) const
```

Возвращает результат индексирования Coordinates значением Limit. Проверка допустимости индекса внутри оператора [] зависит от типа Coordinates.

AST · строки 107–110

```
109 Возвращает Coordinates[Limit]
```

<a id="sym-1275316"></a>

## UE::CADKernel::Topo::FEdgeSegment::ComputeCosAngleOf

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 115 · function

```
double UE::CADKernel::Topo::FEdgeSegment::ComputeCosAngleOf(const FEdgeSegment * Segment)
```

AST · строки 115–118

```
117 Возвращает FVectorUtil::ComputeCosinus(GetVector() , Segment->GetVector())
```

<a id="sym-1275317"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetClosedSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 120 · function

```
FEdgeSegment * UE::CADKernel::Topo::FEdgeSegment::GetClosedSegment() const
```

AST · строки 120–123

```
122 Возвращает ClosedSegment
```

<a id="sym-1275318"></a>

## UE::CADKernel::Topo::FEdgeSegment::SetClosedSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 125 · function

```
void UE::CADKernel::Topo::FEdgeSegment::SetClosedSegment(FEdgeSegment * InSegmentA,double InSquareDistance)
```

AST · строки 125–129

```
127 Записывает в ClosedSegment значение InSegmentA
128 Записывает в SquareDistanceToClosedSegment значение InSquareDistance
```

<a id="sym-1275319"></a>

## UE::CADKernel::Topo::FEdgeSegment::GetClosedSquareDistance

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 131 · function

```
double UE::CADKernel::Topo::FEdgeSegment::GetClosedSquareDistance() const
```

AST · строки 131–134

```
133 Возвращает SquareDistanceToClosedSegment
```

<a id="sym-1275320"></a>

## UE::CADKernel::Topo::FEdgeSegment::ProjectPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 136 · function

```
FVector UE::CADKernel::Topo::FEdgeSegment::ProjectPoint(const FVector & PointToProject,double & SegmentU) const
```

AST · строки 136–139

```
138 Возвращает ProjectPointOnSegment<FVector>(PointToProject, Points[ELimit::Start], Points[ELimit::End], SegmentU, true)
```

<a id="sym-1275321"></a>

## UE::CADKernel::Topo::FEdgeSegment::IsThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 141 · function

```
bool UE::CADKernel::Topo::FEdgeSegment::IsThinZone()
```

AST · строки 141–144

```
143 Возвращает bIsThinZone
```

<a id="sym-1275322"></a>

## UE::CADKernel::Topo::FEdgeSegment::SetAsThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 146 · function

```
void UE::CADKernel::Topo::FEdgeSegment::SetAsThinZone()
```

Выполняет присваивание bIsThinZone из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в bIsThinZone значение true
```

<a id="sym-1275323"></a>

## UE::CADKernel::Topo::FThinFaceContext::FThinFaceContext

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 167 · function

```
UE::CADKernel::Topo::FThinFaceContext::FThinFaceContext(const FTopologicalLoop & InLoop)
```

AST · строки 167–170

```
168 Инициализирует — : Loop(InLoop)
169 Пустое тело функции.
```

<a id="sym-1275324"></a>

## UE::CADKernel::FFaceAnalyzer::FFaceAnalyzer

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 187 · function

```
UE::CADKernel::FFaceAnalyzer::FFaceAnalyzer(FTopologicalFace & InFace,double InTol)
```

AST · строки 187–193

```
188 Инициализирует — : Tolerance(InTol) , SquareTolerance(FMath::Square(InTol)) , MaxOppositSideLength(4. * InTol) , Face(InFace)
192 Пустое тело функции.
```

<a id="sym-1275325"></a>

## UE::CADKernel::FFaceAnalyzer::IsThinFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 195 · prototype

```
bool UE::CADKernel::FFaceAnalyzer::IsThinFace(double & OutGapSize)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275305)

<a id="sym-1275326"></a>

## UE::CADKernel::FFaceAnalyzer::BuildLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 199 · prototype

```
void UE::CADKernel::FFaceAnalyzer::BuildLoopSegments(Topo::FThinFaceContext & Context)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275304)

<a id="sym-1275327"></a>

## UE::CADKernel::FFaceAnalyzer::FindClosedSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 200 · prototype

```
void UE::CADKernel::FFaceAnalyzer::FindClosedSegments(Topo::FThinFaceContext & Context)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275301)

<a id="sym-1275328"></a>

## UE::CADKernel::FFaceAnalyzer::Analyze

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 201 · prototype

```
void UE::CADKernel::FFaceAnalyzer::Analyze(Topo::FThinFaceContext & Context)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275302)

<a id="sym-1275329"></a>

## UE::CADKernel::FFaceAnalyzer::DisplayCloseSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 204 · prototype

```
void UE::CADKernel::FFaceAnalyzer::DisplayCloseSegments(Topo::FThinFaceContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275330"></a>

## UE::CADKernel::FFaceAnalyzer::DisplayLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/FaceAnalyzer.h, строка 205 · prototype

```
void UE::CADKernel::FFaceAnalyzer::DisplayLoopSegments(Topo::FThinFaceContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1275331"></a>

## UE::CADKernel::FModel::AddEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 13 · function

```
void UE::CADKernel::FModel::AddEntity(TSharedRef<FTopologicalEntity> Entity)
```

AST · строки 13–23

```
15 Выбор ветви — switch (Entity->GetEntityType())
17   Ветка EEntity::Body
18     Вызывает Add(StaticCastSharedRef<FBody>(Entity))
19     Выходит из ближайшего цикла или switch — break;
20   Ветка default
21     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1275332"></a>

## UE::CADKernel::FModel::Contains

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 25 · function

```
bool UE::CADKernel::FModel::Contains(TSharedPtr<FTopologicalEntity> Entity)
```

AST · строки 25–34

```
27 Выбор ветви — switch(Entity->GetEntityType())
29   Ветка EEntity::Body
30     Возвращает Bodies.Find(StaticCastSharedPtr<FBody>(Entity)) != INDEX_NONE
31   Ветка default
32     Возвращает false
```

<a id="sym-1275333"></a>

## UE::CADKernel::FModel::FaceCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 36 · function

```
int32 UE::CADKernel::FModel::FaceCount() const
```

AST · строки 36–44

```
38 Объявляет — int32 FaceCount = 0;
39 Перебор — for (const TSharedPtr<FBody>& Body : Bodies)
41   Обновляет FaceCount операцией += с Body->FaceCount()
43 Возвращает FaceCount
```

<a id="sym-1275334"></a>

## UE::CADKernel::FModel::RemoveEmptyBodies

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 46 · function

```
void UE::CADKernel::FModel::RemoveEmptyBodies()
```

AST · строки 46–65

```
48 Объявляет — TArray<TSharedPtr<FBody>> NewBodies;
49 Вызывает NewBodies.Reserve(Bodies.Num())
51 Перебор — for (const TSharedPtr<FBody>& Body : Bodies)
53   Если (!Body->IsDeleted() && Body->ShellCount())
55     Вызывает NewBodies.Add(Body)
57   Иначе
59     Вызывает Body->Delete()
60     Вызывает Body->ResetHost()
64 Записывает в Bodies значение MoveTemp(NewBodies)
```

<a id="sym-1275335"></a>

## UE::CADKernel::FModel::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 67 · function

```
void UE::CADKernel::FModel::GetFaces(TArray<FTopologicalFace * > & OutFaces)
```

AST · строки 67–73

```
69 Перебор — for (const TSharedPtr<FBody>& Body : Bodies)
71   Вызывает Body->GetFaces(OutFaces)
```

<a id="sym-1275336"></a>

## UE::CADKernel::FModel::PropagateBodyOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 75 · function

```
void UE::CADKernel::FModel::PropagateBodyOrientation()
```

AST · строки 75–81

```
77 Перебор — for (TSharedPtr<FBody>& Body : Bodies)
79   Вызывает Body->PropagateBodyOrientation()
```

<a id="sym-1275337"></a>

## UE::CADKernel::FModel::CompleteMetaData

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 83 · function

```
void UE::CADKernel::FModel::CompleteMetaData()
```

AST · строки 83–89

```
85 Перебор — for (TSharedPtr<FBody>& Body : Bodies)
87   Вызывает Body->CompleteMetaData()
```

<a id="sym-1275338"></a>

## UE::CADKernel::FBodyShell::FBodyShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 96 · function

```
UE::CADKernel::FBodyShell::FBodyShell(TSharedPtr<FBody> InBody,TSharedPtr<FShell> InShell)
```

AST · строки 96–100

```
97 Инициализирует — : Body(InBody) , Shell(InShell)
99 Пустое тело функции.
```

<a id="sym-1275339"></a>

## UE::CADKernel::FModel::CheckTopology

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 104 · function

```
void UE::CADKernel::FModel::CheckTopology()
```

AST · строки 104–148

```
106 Объявляет — TArray<FBodyShell> IsolatedBodies;
107 Вызывает IsolatedBodies.Reserve(Bodies.Num()*2)
109 Объявляет — int32 ShellCount = 0;
111 Перебор — for (TSharedPtr<FBody> Body : Bodies)
113   Перебор — for (TSharedPtr<FShell> Shell : Body->GetShells())
115     Операция — ShellCount++
116     Объявляет — TArray<FFaceSubset> SubShells;
117     Вызывает Shell->CheckTopology(SubShells)
119     Если (SubShells.Num() == 1 )
121       Если (Shell->FaceCount() < 3 )
123         Вызывает IsolatedBodies.Emplace(Body, Shell)
125       Иначе
127         Если (SubShells[0].BorderEdgeCount > 0 || SubShells[0].NonManifoldEdgeCount > 0)
129           Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Body %d shell %d is opened and has %d faces ", Body->GetId(), Shell->GetId(), Shell->FaceCount())
130           Вызывает UE_LOGF(LogCADKernelBase, Verbose, "and has %d border edges and %d nonManifold edges\n", SubShells[0].BorderEdgeCount, SubShells[0].NonManifoldEdgeCount)
132         Иначе
134           Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Body %d shell %d is closed and has %d faces\n", Body->GetId(), Shell->GetId(), Shell->FaceCount())
138     Иначе
140       Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Body %d shell %d has %d subshells\n", Body->GetId(), Shell->GetId(), SubShells.Num())
141       Перебор — for (const FFaceSubset& Subset : SubShells)
143         Вызывает UE_LOGF(LogCADKernelBase, Verbose, "     - Subshell of %d faces %d border edges and %d nonManifold edges\n", Subset. Faces.Num(), Subset.BorderEdgeCount, Subset.NonManifoldEdgeCount)
```

<a id="sym-1275340"></a>

## UE::CADKernel::FModel::Orient

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Model.cpp, строка 150 · function

```
void UE::CADKernel::FModel::Orient()
```

AST · строки 150–156

```
152 Перебор — for (TSharedPtr<FBody> Body : Bodies)
154   Вызывает Body->Orient()
```

<a id="sym-1275341"></a>

## UE::CADKernel::FShell::FShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 15 · function

```
UE::CADKernel::FShell::FShell(const TArray<TSharedPtr<FTopologicalFace>> & InTopologicalFaces,bool bIsInnerShell)
```

AST · строки 15–33

```
16 Инициализирует — : FTopologicalShapeEntity() , TopologicalFaces()
19 Вызывает TopologicalFaces.Reserve(InTopologicalFaces.Num())
21 Объявляет — TArray<EOrientation> Orientations;
22 Вызывает Orientations.Reserve(InTopologicalFaces.Num())
24 Перебор — for (TSharedPtr<FTopologicalFace> Face : InTopologicalFaces)
26   Вызывает TopologicalFaces.Emplace(Face, EOrientation::Front)
29 Если (bIsInnerShell)
31   Вызывает SetInner()
```

<a id="sym-1275342"></a>

## UE::CADKernel::FShell::FShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 35 · function

```
UE::CADKernel::FShell::FShell(const TArray<TSharedPtr<FTopologicalFace>> & InTopologicalFaces,const TArray<EOrientation> & InOrientations,bool bIsInnerShell)
```

AST · строки 35–50

```
36 Инициализирует — : FTopologicalShapeEntity()
38 Вызывает ensureCADKernel(InTopologicalFaces.Num() == InOrientations.Num())
39 Цикл — for (int32 Index = 0; Index < InTopologicalFaces.Num(); ++Index)
41   Объявляет — TSharedPtr<FTopologicalFace> Face = InTopologicalFaces[Index];
42   Объявляет — EOrientation Orientation = InOrientations[Index];
43   Вызывает TopologicalFaces.Emplace(Face, Orientation)
46 Если (bIsInnerShell)
48   Вызывает SetInner()
```

<a id="sym-1275343"></a>

## UE::CADKernel::FShell::RemoveFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 52 · function

```
void UE::CADKernel::FShell::RemoveFaces()
```

AST · строки 52–59

```
54 Перебор — for (FOrientedFace& Face : TopologicalFaces)
56   Вызывает Face.Entity->ResetHost()
58 Вызывает TopologicalFaces.Empty()
```

<a id="sym-1275344"></a>

## UE::CADKernel::FShell::RemoveDeletedOrDegeneratedFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 61 · function

```
void UE::CADKernel::FShell::RemoveDeletedOrDegeneratedFaces()
```

AST · строки 61–78

```
63 Объявляет — TArray<FOrientedFace> NewTopologicalFaces;
64 Вызывает NewTopologicalFaces.Reserve(TopologicalFaces.Num())
66 Перебор — for (FOrientedFace& Face : TopologicalFaces)
68   Если (!Face.Entity->IsDeletedOrDegenerated())
70     Вызывает NewTopologicalFaces.Emplace(Face)
72   Иначе
74     Вызывает Face.Entity->ResetHost()
77 Записывает в TopologicalFaces значение MoveTemp(NewTopologicalFaces)
```

<a id="sym-1275345"></a>

## UE::CADKernel::FShell::Empty

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 80 · function

```
void UE::CADKernel::FShell::Empty()
```

AST · строки 80–84

```
82 Вызывает RemoveFaces()
83 Вызывает FTopologicalShapeEntity::Empty()
```

<a id="sym-1275346"></a>

## UE::CADKernel::FShell::Add

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 86 · function

```
void UE::CADKernel::FShell::Add(TArray<FTopologicalFace * > & Faces)
```

AST · строки 86–96

```
88 Вызывает TopologicalFaces.Reserve(TopologicalFaces.Num() + Faces.Num())
90 Перебор — for(FTopologicalFace* Face : Faces)
92   Объявляет — TSharedPtr<FTopologicalFace> FacePtr = StaticCastSharedRef<FTopologicalFace>(Face->AsShared());
93   Вызывает TopologicalFaces.Emplace(FacePtr, Face->IsBackOriented() ? EOrientation::Back : EOrientation::Front)
94   Вызывает Face->SetHost(this)
```

<a id="sym-1275347"></a>

## UE::CADKernel::FShell::Add

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 98 · function

```
void UE::CADKernel::FShell::Add(TSharedRef<FTopologicalFace> InTopologicalFace,EOrientation Orientation)
```

AST · строки 98–104

```
100 Объявляет — TSharedPtr<FTopologicalFace> Face = InTopologicalFace;
101 Вызывает TopologicalFaces.Emplace(Face, Orientation)
103 Вызывает Face->SetHost(this)
```

<a id="sym-1275348"></a>

## UE::CADKernel::FShell::Remove

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 106 · function

```
void UE::CADKernel::FShell::Remove(const FTopologicalShapeEntity * FaceToRemove)
```

AST · строки 106–118

```
108 Если (!FaceToRemove)
110   Завершает вызов без значения
113 Объявляет — int32 Index = TopologicalFaces.IndexOfByPredicate([&](const FOrientedFace& Face) { return (Face.Entity.Get() == FaceToRemove); });
114 Если (Index >= 0)
116   Вызывает TopologicalFaces.RemoveAt(Index)
```

<a id="sym-1275349"></a>

## UE::CADKernel::FShell::Remove::__anonb9f0d12c0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 113 · function

```
UE::CADKernel::FShell::Remove::__anonb9f0d12c0102(const FOrientedFace& Face)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [&]
113 Возвращает (Face.Entity.Get() == FaceToRemove)
```

<a id="sym-1275350"></a>

## UE::CADKernel::FShell::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 121 · function

```
FInfoEntity & UE::CADKernel::FShell::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 121–125

```
123 Возвращает FTopologicalShapeEntity::GetInfo(Info) .Add(TEXT("TopologicalFaces"), (TArray<TOrientedEntity<FEntity>>&) TopologicalFaces)
```

<a id="sym-1275351"></a>

## UE::CADKernel::FShell::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 128 · function

```
void UE::CADKernel::FShell::GetFaces(TArray<FTopologicalFace * > & Faces)
```

AST · строки 128–140

```
130 Перебор — for (FOrientedFace& Face : TopologicalFaces)
132   Если (Face.Entity->HasMarker1())
134     Переходит к следующей итерации — continue;
137   Вызывает Faces.Add(Face.Entity.Get())
138   Вызывает Face.Entity->SetMarker1()
```

<a id="sym-1275352"></a>

## UE::CADKernel::FShell::Merge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 142 · function

```
void UE::CADKernel::FShell::Merge(TSharedPtr<FShell> & Shell)
```

AST · строки 142–146

```
144 Вызывает TopologicalFaces.Append(Shell->TopologicalFaces)
145 Вызывает Shell->TopologicalFaces.Empty()
```

<a id="sym-1275353"></a>

## UE::CADKernel::FShell::PropagateBodyOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 149 · function

```
void UE::CADKernel::FShell::PropagateBodyOrientation()
```

AST · строки 149–163

```
151 Объявляет — const bool bIsOuter = IsOuter();
152 Перебор — for (FOrientedFace& Face : TopologicalFaces)
154   Если (bIsOuter != (Face.Direction == EOrientation::Front))
156     Вызывает Face.Entity->SetBackOriented()
158   Иначе
160     Вызывает Face.Entity->ResetBackOriented()
```

<a id="sym-1275354"></a>

## UE::CADKernel::FShell::CompleteMetaData

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 165 · function

```
void UE::CADKernel::FShell::CompleteMetaData()
```

AST · строки 165–172

```
167 Вызывает CompleteMetaDataWithHostMetaData()
168 Перебор — for (FOrientedFace& Face : TopologicalFaces)
170   Вызывает Face.Entity->CompleteMetaData()
```

<a id="sym-1275355"></a>

## UE::CADKernel::FShell::UpdateShellOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 175 · function

```
void UE::CADKernel::FShell::UpdateShellOrientation()
```

AST · строки 175–189

```
177 Объявляет — const bool bIsOuter = IsOuter();
178 Перебор — for (FOrientedFace& Face : TopologicalFaces)
180   Если (bIsOuter == Face.Entity->IsBackOriented())
182     Записывает в Face.Direction значение EOrientation::Back
184   Иначе
186     Записывает в Face.Direction значение EOrientation::Front
```

<a id="sym-1275356"></a>

## UE::CADKernel::FShell::IsOpenShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 191 · function

```
bool UE::CADKernel::FShell::IsOpenShell()
```

AST · строки 191–209

```
193 Перебор — for (const FOrientedFace& OrientedFace : GetFaces())
195   Объявляет — const TSharedPtr<FTopologicalFace>& Face = OrientedFace.Entity;
196   Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face->GetLoops())
198     Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
200       Объявляет — const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity;
201       Если (Edge->GetTwinEntityCount() == 1)
203         Возвращает true
208 Возвращает false
```

<a id="sym-1275357"></a>

## UE::CADKernel::FShell::CheckTopology

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 211 · function

```
void UE::CADKernel::FShell::CheckTopology(TArray<FFaceSubset> & Subshells)
```

AST · строки 211–305

```
215 Объявляет — int32 TopologicalFaceCount = FaceCount();
219 Объявляет — int32 ProcessFaceCount = 0;
221 Объявляет — TArray<FTopologicalFace*> Front;
222 Объявляет — TFunction<void(const FTopologicalFace&, FFaceSubset&)> GetNeighboringFaces = [&](const FTopologicalFace& Face, FFaceSubset& Shell) { for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops()) { for (const FOrientedEdge& OrientedEdge : Loop->GetEdges()) { const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity; if (Edge->HasMarker1()) { continue; } Edge->SetMarker1(); if (Edge->GetTwinEntityCount() == 1) { if (!Edge->IsDegenerated()) { Shell.BorderEdgeCount++; } continue; } if (Edge->GetTwinEntityCount() > 2) { Shell.NonManifoldEdgeCount++; } for (FTopologicalEdge* NextEdge : Edge->GetTwinEntities()) { if (NextEdge->HasMarker1()) { continue; } NextEdge->SetMarker1(); FTopologicalFace* NextFace = NextEdge->GetFace(); if ((NextFace == nullptr) || NextFace->HasMarker1()) { continue; } NextFace->SetMarker1(); Front.Add(NextFace); } } } };
269 Объявляет — TFunction<void(FFaceSubset&)> PropagateFront = [&](FFaceSubset& Shell) { while (Front.Num()) { FTopologicalFace* Face = Front.Pop(); Shell.Faces.Add(Face); GetNeighboringFaces(*Face, Shell); } };
279 Перебор — for (FOrientedFace& OrientedFace : GetFaces())
281   Если (OrientedFace.Entity->HasMarker1())
283     Переходит к следующей итерации — continue;
286   Объявляет — FFaceSubset& Shell = Subshells.Emplace_GetRef();
287   Вызывает Shell.Faces.Reserve(TopologicalFaceCount - ProcessFaceCount)
288   Вызывает Front.Empty(TopologicalFaceCount)
290   Объявляет — FTopologicalFace* Face = OrientedFace.Entity.Get();
292   Вызывает Front.Empty(TopologicalFaceCount)
293   Вызывает Face->SetMarker1()
294   Вызывает Front.Add(Face)
295   Вызывает PropagateFront(Shell)
296   Обновляет ProcessFaceCount операцией += с Shell.Faces.Num()
298   Если (ProcessFaceCount == TopologicalFaceCount)
300     Выходит из ближайшего цикла или switch — break;
304 Вызывает ResetMarkersRecursively()
```

<a id="sym-1275358"></a>

## UE::CADKernel::FShell::CheckTopology::__anonb9f0d12c0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 223 · function

```
UE::CADKernel::FShell::CheckTopology::__anonb9f0d12c0202(const FTopologicalFace& Face, FFaceSubset& Shell)
```

Лямбда AST · строки 223–267

```
222 Захват лямбды — [&]
224 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
226   Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
228     Объявляет — const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity;
229     Если (Edge->HasMarker1())
231       Переходит к следующей итерации — continue;
233     Вызывает Edge->SetMarker1()
235     Если (Edge->GetTwinEntityCount() == 1)
237       Если (!Edge->IsDegenerated())
239         Операция — Shell.BorderEdgeCount++
241       Переходит к следующей итерации — continue;
244     Если (Edge->GetTwinEntityCount() > 2)
246       Операция — Shell.NonManifoldEdgeCount++
249     Перебор — for (FTopologicalEdge* NextEdge : Edge->GetTwinEntities())
251       Если (NextEdge->HasMarker1())
253         Переходит к следующей итерации — continue;
255       Вызывает NextEdge->SetMarker1()
257       Объявляет — FTopologicalFace* NextFace = NextEdge->GetFace();
258       Если ((NextFace == nullptr) || NextFace->HasMarker1())
260         Переходит к следующей итерации — continue;
262       Вызывает NextFace->SetMarker1()
263       Вызывает Front.Add(NextFace)
```

<a id="sym-1275359"></a>

## UE::CADKernel::FShell::CheckTopology::__anonb9f0d12c0302

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 270 · function

```
UE::CADKernel::FShell::CheckTopology::__anonb9f0d12c0302(FFaceSubset& Shell)
```

Лямбда AST · строки 270–277

```
269 Захват лямбды — [&]
271 Цикл с условием — while (Front.Num())
273   Объявляет — FTopologicalFace* Face = Front.Pop();
274   Вызывает Shell.Faces.Add(Face)
275   Вызывает GetNeighboringFaces(*Face, Shell)
```

<a id="sym-1275360"></a>

## UE::CADKernel::FShell::FillTopologyReport

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 308 · function

```
void UE::CADKernel::FShell::FillTopologyReport(FTopologyReport & Report) const
```

AST · строки 308–315

```
310 Вызывает Report.Add(this)
311 Перебор — for (const FOrientedFace& OrientedFace : GetFaces())
313   Вызывает OrientedFace.Entity->FillTopologyReport(Report)
```

<a id="sym-1275361"></a>

## UE::CADKernel::FShell::Orient

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 318 · function

```
int32 UE::CADKernel::FShell::Orient()
```

AST · строки 318–558

```
320 Объявляет — int32 TopologicalFaceCount = GetFaces().Num();
322 Если (TopologicalFaceCount < 2)
324   Возвращает 0
327 Объявляет — TArray<FTopologicalFace*> Subshell;
328 Объявляет — TArray<FTopologicalFace*> Front;
330 Объявляет — int32 ShellSwappedFaceCount = 0;
332 Объявляет — int32 SubshellFaceCount = 0;
333 Объявляет — int32 SubshellSwappedFaceCount = 0;
334 Объявляет — double BorderEdgesLength = 0;
336 Объявляет — TFunction<void(const FTopologicalFace&)> GetAndOrientNeighboringFaces = [&](const FTopologicalFace& Face) { for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops()) { for (const FOrientedEdge& OrientedEdge : Loop->GetEdges()) { const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity; if ((Edge->GetTwinEntityCount() != 2) || Edge->IsDegenerated()) { if (Edge->GetTwinEntityCount() == 1) { BorderEdgesLength += Edge->Length(); } continue; } FTopologicalEdge* NeighboringEdge = Edge->GetTwinEdge(); if (NeighboringEdge == nullptr) { continue; } const FTopologicalLoop* NeighboringLoop = NeighboringEdge->GetLoop(); if (NeighboringLoop == nullptr) { continue; } FTopologicalFace* NeighboringFace = NeighboringLoop->GetFace(); if (NeighboringFace == nullptr) { continue; } if (NeighboringFace->IsNotToOrAlreadyProcess()) { continue; } NeighboringFace->SetProcessedMarker(); Front.Add(NeighboringFace); const FOrientedEdge* OrientedNeighboringEdge = NeighboringLoop->GetOrientedEdge(NeighboringEdge); if (OrientedNeighboringEdge == nullptr) { continue; } const bool EdgesAreWellOriented = (Edge->IsSameDirection(*NeighboringEdge) == (OrientedNeighboringEdge->Direction != OrientedEdge.Direction)); const bool FacesHaveSameOrientation = Face.IsBackOriented() == NeighboringFace->IsBackOriented(); if (EdgesAreWellOriented != FacesHaveSameOrientation) { NeighboringFace->SwapOrientation(); SubshellSwappedFaceCount++; } } } };
397 Объявляет — TFunction<void()> PropagateFront = [&]() { while (Front.Num()) { FTopologicalFace* Face = Front.Pop(); if (Face == nullptr) { continue; } Subshell.Add(Face); SubshellFaceCount++; GetAndOrientNeighboringFaces(*Face); } };
414 Объявляет — TFunction<FBBoxWithNormal(const double)> GetSubshellBoundingBox = [&](const double ApproximationFactor) -> FBBoxWithNormal { #ifdef DEBUG_GET_SHELL_BBOX F3DDebugSession _(TEXT("GetShellBoundingBox")); #endif FBBoxWithNormal BBox; for (FTopologicalFace* Face : Subshell) { Face->UpdateBBox(3, ApproximationFactor, BBox); } #ifdef DEBUG_GET_SHELL_BBOX { F3DDebugSession _(TEXT("BBox Face")); FAABB AABB(BBox.Min, BBox.Max); UE::CADKernel::DisplayAABB(AABB); for (int32 Index = 0; Index < 3; ++Index) { UE::CADKernel::DisplayPoint(BBox.MaxPoints[Index], EVisuProperty::YellowPoint); UE::CADKernel::DisplayPoint(BBox.MinPoints[Index], EVisuProperty::YellowPoint); UE::CADKernel::DisplaySegment(BBox.MaxPoints[Index], BBox.MaxPoints[Index] + BBox.MaxPointNormals[Index], 0, EVisuProperty::YellowCurve); UE::CADKernel::DisplaySegment(BBox.MinPoints[Index], BBox.MinPoints[Index] + BBox.MinPointNormals[Index], 0, EVisuProperty::YellowCurve); } Wait(); } #endif return BBox; };
447 Объявляет — TFunction<void()> SwapSubshellOrientation = [&]() { for (FTopologicalFace* Face : Subshell) { Face->SwapOrientation(); } };
455 Объявляет — TFunction<void()> FixOpenShellOrientation = [&]() { if (SubshellSwappedFaceCount > (SubshellFaceCount / 2)) { UE_LOGF(LogCADKernelBase, Verbose, "the open shell %ls (Id %d) is badly oriented. Its orientation is swapped", GetName(), GetId()); SwapSubshellOrientation(); ShellSwappedFaceCount += (SubshellFaceCount - SubshellSwappedFaceCount); } else { ShellSwappedFaceCount += SubshellSwappedFaceCount; } };
469 Объявляет — TFunction<void()> CheckAndFixSubshellMainOrientation = [&]() { if (Subshell.Num() == 1) { return; } FBBoxWithNormal BBox = GetSubshellBoundingBox(100.); double BBoxLength = BBox.Length(); bool bIsOpenShell = (BBoxLength < BorderEdgesLength); if(bIsOpenShell) { FixOpenShellOrientation(); return; } bool bHasWrongOrientation = false; if (!BBox.CheckOrientation(bHasWrongOrientation)) { FBBoxWithNormal BBox2 = GetSubshellBoundingBox(10.); if (!BBox.CheckOrientation(bHasWrongOrientation)) { FixOpenShellOrientation(); return; } } if (bHasWrongOrientation) { #ifdef CADERNEL_DEV UE_LOGF(LogCADKernelBase, Verbose, "The closed shell %ls (Id %d) is badly oriented. Its orientation is swapped", *GetName(), GetId()); #endif SwapSubshellOrientation(); ShellSwappedFaceCount += (SubshellFaceCount - SubshellSwappedFaceCount); } else { ShellSwappedFaceCount += SubshellSwappedFaceCount; } };
511 Перебор — for (FOrientedFace& Face : GetFaces())
513   Вызывает Face.Entity->ResetMarkers()
514   Если (!Face.Entity->IsDeletedOrDegenerated())
516     Вызывает Face.Entity->SetToProcessMarker()
520 Объявляет — int32 ProcessFaceCount = 0;
521 Перебор — for (FOrientedFace& Face : GetFaces())
523   Если (Face.Entity->IsNotToOrAlreadyProcess())
525     Переходит к следующей итерации — continue;
529   Записывает в SubshellFaceCount значение 0
530   Записывает в SubshellSwappedFaceCount значение 0
531   Записывает в BorderEdgesLength значение 0
532   Вызывает Subshell.Empty(TopologicalFaceCount)
533   Вызывает Front.Empty(TopologicalFaceCount)
535   Вызывает Face.Entity->SetProcessedMarker()
536   Вызывает Front.Add(Face.Entity.Get())
538   Вызывает PropagateFront()
540   Вызывает CheckAndFixSubshellMainOrientation()
542   Обновляет ProcessFaceCount операцией += с Subshell.Num()
544   Если (ProcessFaceCount == TopologicalFaceCount)
546     Выходит из ближайшего цикла или switch — break;
550 Вызывает UpdateShellOrientation()
552 Перебор — for (FOrientedFace& Face : GetFaces())
554   Вызывает Face.Entity->ResetMarkers()
557 Возвращает ShellSwappedFaceCount
```

<a id="sym-1275362"></a>

## UE::CADKernel::FShell::Orient::__anonb9f0d12c0402

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 337 · function

```
UE::CADKernel::FShell::Orient::__anonb9f0d12c0402(const FTopologicalFace& Face)
```

Лямбда AST · строки 337–395

```
336 Захват лямбды — [&]
338 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
340   Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
342     Объявляет — const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity;
344     Если ((Edge->GetTwinEntityCount() != 2) || Edge->IsDegenerated())
346       Если (Edge->GetTwinEntityCount() == 1)
348         Обновляет BorderEdgesLength операцией += с Edge->Length()
350       Переходит к следующей итерации — continue;
353     Объявляет — FTopologicalEdge* NeighboringEdge = Edge->GetTwinEdge();
354     Если (NeighboringEdge == nullptr)
356       Переходит к следующей итерации — continue;
359     Объявляет — const FTopologicalLoop* NeighboringLoop = NeighboringEdge->GetLoop();
360     Если (NeighboringLoop == nullptr)
362       Переходит к следующей итерации — continue;
365     Объявляет — FTopologicalFace* NeighboringFace = NeighboringLoop->GetFace();
366     Если (NeighboringFace == nullptr)
368       Переходит к следующей итерации — continue;
371     Если (NeighboringFace->IsNotToOrAlreadyProcess())
373       Переходит к следующей итерации — continue;
376     Вызывает NeighboringFace->SetProcessedMarker()
377     Вызывает Front.Add(NeighboringFace)
379     Объявляет — const FOrientedEdge* OrientedNeighboringEdge = NeighboringLoop->GetOrientedEdge(NeighboringEdge);
380     Если (OrientedNeighboringEdge == nullptr)
382       Переходит к следующей итерации — continue;
385     Объявляет — const bool EdgesAreWellOriented = (Edge->IsSameDirection(*NeighboringEdge) == (OrientedNeighboringEdge->Direction != OrientedEdge.Direction));
386     Объявляет — const bool FacesHaveSameOrientation = Face.IsBackOriented() == NeighboringFace->IsBackOriented();
388     Если (EdgesAreWellOriented != FacesHaveSameOrientation)
390       Вызывает NeighboringFace->SwapOrientation()
391       Операция — SubshellSwappedFaceCount++
```

<a id="sym-1275363"></a>

## UE::CADKernel::FShell::Orient::__anonb9f0d12c0502

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 398 · function

```
UE::CADKernel::FShell::Orient::__anonb9f0d12c0502()
```

Лямбда AST · строки 398–412

```
397 Захват лямбды — [&]
399 Цикл с условием — while (Front.Num())
401   Объявляет — FTopologicalFace* Face = Front.Pop();
402   Если (Face == nullptr)
404     Переходит к следующей итерации — continue;
407   Вызывает Subshell.Add(Face)
408   Операция — SubshellFaceCount++
410   Вызывает GetAndOrientNeighboringFaces(*Face)
```

<a id="sym-1275364"></a>

## UE::CADKernel::FShell::Orient::__anonb9f0d12c0602

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 415 · function

```
FBBoxWithNormal UE::CADKernel::FShell::Orient::__anonb9f0d12c0602(const double ApproximationFactor)
```

Лямбда AST · строки 415–445

```
414 Захват лямбды — [&]
416 Ветка препроцессора — #ifdef DEBUG_GET_SHELL_BBOX
417   Объявляет — F3DDebugSession _(TEXT("GetShellBoundingBox"));
420 Объявляет — FBBoxWithNormal BBox;
422 Перебор — for (FTopologicalFace* Face : Subshell)
424   Вызывает Face->UpdateBBox(3, ApproximationFactor, BBox)
427 Ветка препроцессора — #ifdef DEBUG_GET_SHELL_BBOX
429   Объявляет — F3DDebugSession _(TEXT("BBox Face"));
431   Объявляет — FAABB AABB(BBox.Min, BBox.Max);
432   Вызывает UE::CADKernel::DisplayAABB(AABB)
434   Цикл — for (int32 Index = 0; Index < 3; ++Index)
436     Вызывает UE::CADKernel::DisplayPoint(BBox.MaxPoints[Index], EVisuProperty::YellowPoint)
437     Вызывает UE::CADKernel::DisplayPoint(BBox.MinPoints[Index], EVisuProperty::YellowPoint)
438     Вызывает UE::CADKernel::DisplaySegment(BBox.MaxPoints[Index], BBox.MaxPoints[Index] + BBox.MaxPointNormals[Index], 0, EVisuProperty::YellowCurve)
439     Вызывает UE::CADKernel::DisplaySegment(BBox.MinPoints[Index], BBox.MinPoints[Index] + BBox.MinPointNormals[Index], 0, EVisuProperty::YellowCurve)
441   Вызывает Wait()
444 Возвращает BBox
```

<a id="sym-1275365"></a>

## UE::CADKernel::FShell::Orient::__anonb9f0d12c0702

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 448 · function

```
UE::CADKernel::FShell::Orient::__anonb9f0d12c0702()
```

Лямбда AST · строки 448–453

```
447 Захват лямбды — [&]
449 Перебор — for (FTopologicalFace* Face : Subshell)
451   Вызывает Face->SwapOrientation()
```

<a id="sym-1275366"></a>

## UE::CADKernel::FShell::Orient::__anonb9f0d12c0802

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 456 · function

```
UE::CADKernel::FShell::Orient::__anonb9f0d12c0802()
```

Лямбда AST · строки 456–467

```
455 Захват лямбды — [&]
457 Если (SubshellSwappedFaceCount > (SubshellFaceCount / 2))
459   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "the open shell %ls (Id %d) is badly oriented. Its orientation is swapped", GetName(), GetId())
460   Вызывает SwapSubshellOrientation()
461   Обновляет ShellSwappedFaceCount операцией += с (SubshellFaceCount - SubshellSwappedFaceCount)
463 Иначе
465   Обновляет ShellSwappedFaceCount операцией += с SubshellSwappedFaceCount
```

<a id="sym-1275367"></a>

## UE::CADKernel::FShell::Orient::__anonb9f0d12c0902

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 470 · function

```
UE::CADKernel::FShell::Orient::__anonb9f0d12c0902()
```

Лямбда AST · строки 470–509

```
469 Захват лямбды — [&]
471 Если (Subshell.Num() == 1)
473   Завершает вызов без значения
476 Объявляет — FBBoxWithNormal BBox = GetSubshellBoundingBox(100.);
477 Объявляет — double BBoxLength = BBox.Length();
479 Объявляет — bool bIsOpenShell = (BBoxLength < BorderEdgesLength);
480 Если (bIsOpenShell)
482   Вызывает FixOpenShellOrientation()
483   Завершает вызов без значения
486 Объявляет — bool bHasWrongOrientation = false;
487 Если (!BBox.CheckOrientation(bHasWrongOrientation))
489   Объявляет — FBBoxWithNormal BBox2 = GetSubshellBoundingBox(10.);
490   Если (!BBox.CheckOrientation(bHasWrongOrientation))
492     Вызывает FixOpenShellOrientation()
493     Завершает вызов без значения
497 Если (bHasWrongOrientation)
499   Ветка препроцессора — #ifdef CADERNEL_DEV
500     Вызывает UE_LOGF(LogCADKernelBase, Verbose, "The closed shell %ls (Id %d) is badly oriented. Its orientation is swapped", *GetName(), GetId())
502   Вызывает SwapSubshellOrientation()
503   Обновляет ShellSwappedFaceCount операцией += с (SubshellFaceCount - SubshellSwappedFaceCount)
505 Иначе
507   Обновляет ShellSwappedFaceCount операцией += с SubshellSwappedFaceCount
```

<a id="sym-1275368"></a>

## UE::CADKernel::ShellTools::UnlinkFromOther

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 563 · function

```
void UE::CADKernel::ShellTools::UnlinkFromOther(TArray<FTopologicalFace * > & Faces,TArray<FTopologicalVertex * > & VerticesToLink)
```

AST · строки 563–635

```
565 Перебор — for (FTopologicalFace* Face : Faces)
567   Вызывает Face->SetToProcessMarker()
570 Вызывает VerticesToLink.Reserve(100)
572 Перебор — for (FTopologicalFace* Face : Faces)
574   Объявляет — TFunction<void(FTopologicalVertex&)> AddTwinVertex = [&Face, &VerticesToLink](FTopologicalVertex& Vertex) { for (FTopologicalVertex* TwinVertex : Vertex.GetTwinEntities()) { if (!TwinVertex->IsProcessed() && TwinVertex->GetFace() == Face) { VerticesToLink.Add(TwinVertex); TwinVertex->SetProcessedMarker(); } } };
586   Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face->GetLoops())
588     Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
590       Объявляет — FTopologicalEdge* Edge = OrientedEdge.Entity.Get();
591       Если (!Edge)
593         Переходит к следующей итерации — continue;
596       Перебор — for (FTopologicalEdge* TwinEdge : Edge->GetTwinEntities())
598         Если (!TwinEdge || TwinEdge == Edge)
600           Переходит к следующей итерации — continue;
603         Объявляет — FTopologicalFace* NeighborFace = TwinEdge->GetFace();
604         Если (!NeighborFace)
606           Переходит к следующей итерации — continue;
609         Если (!NeighborFace->IsToProcess())
611           Объявляет — FTopologicalVertex& StartVertex = Edge->GetStartVertex().Get();
612           Вызывает AddTwinVertex(StartVertex)
614           Объявляет — FTopologicalVertex& EndVertex = Edge->GetEndVertex().Get();
615           Вызывает AddTwinVertex(EndVertex)
617           Вызывает Edge->Unlink()
619           Выходит из ближайшего цикла или switch — break;
626 Перебор — for (FTopologicalFace* Face : Faces)
628   Вызывает Face->ResetToProcessMarker()
631 Перебор — for (FTopologicalVertex* Vertex : VerticesToLink)
633   Вызывает Vertex->ResetProcessedMarker()
```

<a id="sym-1275369"></a>

## UE::CADKernel::ShellTools::UnlinkFromOther::__anonb9f0d12c0a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Shell.cpp, строка 575 · function

```
UE::CADKernel::ShellTools::UnlinkFromOther::__anonb9f0d12c0a02(FTopologicalVertex& Vertex)
```

Лямбда AST · строки 575–584

```
574 Захват лямбды — [&Face, &VerticesToLink]
576 Перебор — for (FTopologicalVertex* TwinVertex : Vertex.GetTwinEntities())
578   Если (!TwinVertex->IsProcessed() && TwinVertex->GetFace() == Face)
580     Вызывает VerticesToLink.Add(TwinVertex)
581     Вызывает TwinVertex->SetProcessedMarker()
```

<a id="sym-1275370"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 24 · function

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2,const FLinearBoundary & InBoundary)
```

AST · строки 24–33

```
25 Инициализирует — : StartVertex(InVertex1) , EndVertex(InVertex2) , Boundary(InBoundary) , Curve(InCurve) , Length3D(-1)
31 Вызывает ensureCADKernel(Boundary.IsValid())
32 Вызывает ensureCADKernel(Boundary.GetMin() < Boundary.GetMax())
```

<a id="sym-1275371"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 35 · function

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2)
```

AST · строки 35–43

```
36 Инициализирует — : StartVertex(InVertex1) , EndVertex(InVertex2) , Curve(InCurve) , Length3D(-1)
41 Записывает в Boundary значение Curve->GetBoundary()
42 Вызывает ensureCADKernel(Boundary.IsValid())
```

<a id="sym-1275372"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 45 · function

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FRestrictionCurve> & InCurve,const FLinearBoundary & InBoundary)
```

AST · строки 45–56

```
46 Инициализирует — : Boundary(InBoundary) , Curve(InCurve) , Length3D(-1)
50 Объявляет — TArray<double> Coordinates = { Boundary.Min, Boundary.Max };
51 Объявляет — TArray<FCurvePoint> Points;
52 Вызывает Curve->EvaluatePoints(Coordinates, Points)
54 Записывает в StartVertex значение FTopologicalVertex::Make(Points[0].Point)
55 Записывает в EndVertex значение FTopologicalVertex::Make(Points[1].Point)
```

<a id="sym-1275373"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 58 · function

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FSurface> & InSurface,const FVector2d & InCoordinateVertex1,const TSharedRef<FTopologicalVertex> & InVertex1,const FVector2d & InCoordinateVertex2,const TSharedRef<FTopologicalVertex> & InVertex2)
```

AST · строки 58–65

```
59 Инициализирует — : StartVertex(InVertex1) , EndVertex(InVertex2) , Length3D(-1)
63 Объявляет — TSharedRef<FSegmentCurve> Curve2D = FEntity::MakeShared<FSegmentCurve>(InCoordinateVertex1, InCoordinateVertex2, 2);
64 Записывает в Curve значение FEntity::MakeShared<FRestrictionCurve>(InSurface, Curve2D)
```

<a id="sym-1275374"></a>

## UE::CADKernel::FTopologicalEdge::LinkVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 67 · function

```
void UE::CADKernel::FTopologicalEdge::LinkVertex()
```

AST · строки 67–76

```
69 Вызывает StartVertex->AddConnectedEdge(*this)
70 Вызывает EndVertex->AddConnectedEdge(*this)
72 Если (IsDegenerated())
74   Вызывает StartVertex->Link(*EndVertex)
```

<a id="sym-1275375"></a>

## UE::CADKernel::FTopologicalEdge::CheckVertices

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 78 · function

```
bool UE::CADKernel::FTopologicalEdge::CheckVertices()
```

AST · строки 78–101

```
80 Объявляет — TArray<double> Coordinates = { Boundary.Min, Boundary.Max };
81 Объявляет — TArray<FVector> Points;
82 Вызывает Curve->Approximate3DPoints(Coordinates, Points)
84 Объявляет — double ToleranceGeo = GetTolerance3D();
85 Объявляет — TFunction<bool(TSharedPtr<FTopologicalVertex>, FVector)> CheckExtremityGap = [&](TSharedPtr<FTopologicalVertex> Vertex, FVector Point) { double GapToVertex = FVector::Distance(Vertex->GetCoordinates(), Point); return (GapToVertex < ToleranceGeo); };
91 Если (!CheckExtremityGap(StartVertex, Points[0]))
93   Если (CheckExtremityGap(StartVertex, Points[1]) && CheckExtremityGap(EndVertex, Points[0]))
95     Вызывает Swap(StartVertex, EndVertex)
96     Возвращает true
98   Возвращает false
100 Возвращает CheckExtremityGap(EndVertex, Points[1])
```

<a id="sym-1275376"></a>

## UE::CADKernel::FTopologicalEdge::CheckVertices::__anonb93972060102

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 86 · function

```
UE::CADKernel::FTopologicalEdge::CheckVertices::__anonb93972060102(TSharedPtr<FTopologicalVertex> Vertex, FVector Point)
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [&]
87 Объявляет — double GapToVertex = FVector::Distance(Vertex->GetCoordinates(), Point);
88 Возвращает (GapToVertex < ToleranceGeo)
```

<a id="sym-1275377"></a>

## UE::CADKernel::FTopologicalEdge::CheckIfDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 103 · function

```
bool UE::CADKernel::FTopologicalEdge::CheckIfDegenerated() const
```

AST · строки 103–118

```
105 Объявляет — bool bDegeneration2D = false;
106 Объявляет — bool bDegeneration3D = false;
108 Вызывает Curve->CheckIfDegenerated(Boundary, bDegeneration2D, bDegeneration3D, Length3D)
110 Записывает в Max2DTolerance значение Length3D * FactorToComputeMaxTol
112 Если (bDegeneration3D)
114   Вызывает SetAsDegenerated()
117 Возвращает bDegeneration2D
```

<a id="sym-1275378"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 120 · function

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2,const FLinearBoundary & InBoundary)
```

AST · строки 120–124

```
122 Объявляет — TSharedRef<FTopologicalEdge> Edge = FEntity::MakeShared<FTopologicalEdge>(InCurve, InVertex1, InVertex2, InBoundary);
123 Возвращает ReturnIfValid(Edge, /*bCheckVertices*/ true)
```

<a id="sym-1275379"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 126 · function

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2)
```

AST · строки 126–130

```
128 Объявляет — TSharedRef<FTopologicalEdge> Edge = FEntity::MakeShared<FTopologicalEdge>(InCurve, InVertex1, InVertex2);
129 Возвращает ReturnIfValid(Edge, /*bCheckVertices*/ true)
```

<a id="sym-1275380"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 132 · function

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve,const FLinearBoundary & InBoundary)
```

AST · строки 132–136

```
134 Объявляет — TSharedRef<FTopologicalEdge> Edge = FEntity::MakeShared<FTopologicalEdge>(InCurve, InBoundary);
135 Возвращает ReturnIfValid(Edge, /*bCheckVertices*/ false)
```

<a id="sym-1275381"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 138 · function

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve)
```

AST · строки 138–141

```
140 Возвращает Make(InCurve, InCurve->GetBoundary())
```

<a id="sym-1275382"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 143 · function

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FSurface> & InSurface,const FVector2d & InCoordinateVertex1,const TSharedRef<FTopologicalVertex> & InVertex1,const FVector2d & InCoordinateVertex2,const TSharedRef<FTopologicalVertex> & InVertex2)
```

AST · строки 143–147

```
145 Объявляет — TSharedRef<FTopologicalEdge> Edge = FEntity::MakeShared<FTopologicalEdge>(InSurface, InCoordinateVertex1, InVertex1, InCoordinateVertex2, InVertex2);
146 Возвращает ReturnIfValid(Edge, /*bCheckVertices*/ false)
```

<a id="sym-1275383"></a>

## UE::CADKernel::FTopologicalEdge::ReturnIfValid

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 150 · function

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::ReturnIfValid(TSharedRef<FTopologicalEdge> & InEdge,bool bCheckVertices)
```

AST · строки 150–167

```
152 Если (InEdge->CheckIfDegenerated())
154   Вызывает InEdge->Delete()
155   Возвращает TSharedPtr<FTopologicalEdge>()
158 Если (bCheckVertices && !InEdge->CheckVertices())
160   Вызывает InEdge->Delete()
161   Возвращает TSharedPtr<FTopologicalEdge>()
164 Вызывает InEdge->Finalize()
165 Вызывает InEdge->LinkVertex()
166 Возвращает InEdge
```

<a id="sym-1275384"></a>

## UE::CADKernel::FTopologicalEdge::HasSameLengthAs

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 169 · function

```
bool UE::CADKernel::FTopologicalEdge::HasSameLengthAs(const FTopologicalEdge & Edge,double EdgeLengthTolerance) const
```

AST · строки 169–195

```
171 Объявляет — double Min;
172 Объявляет — double Max;
173 Если (Length() < Edge.Length())
175   Записывает в Min значение Length()
176   Записывает в Max значение Edge.Length()
178 Иначе
180   Записывает в Min значение Edge.Length()
181   Записывает в Max значение Length()
184 Если (Min / Max > 0.95)
186   Возвращает true
189 Если ((Max - Min) < EdgeLengthTolerance)
191   Возвращает true
194 Возвращает false
```

<a id="sym-1275385"></a>

## UE::CADKernel::FTopologicalEdge::IsTangentAtExtremitiesWith

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 197 · function

```
bool UE::CADKernel::FTopologicalEdge::IsTangentAtExtremitiesWith(const FTopologicalEdge & Edge) const
```

AST · строки 197–245

```
199 Объявляет — TFunction<bool(EOrientation)> IsTangentAtExtremities = [&](EOrientation Orientation) -> bool { FVector EdgeStartTangent; FVector EdgeEndTangent; FVector StartTangent; FVector EndTangent; GetTangentsAtExtremities(StartTangent, EndTangent, Orientation); Edge.GetTangentsAtExtremities(EdgeStartTangent, EdgeEndTangent, EOrientation::Front); double StartAngle = FVectorUtil::ComputeCosinus(EdgeStartTangent, StartTangent); double EndAngle = FVectorUtil::ComputeCosinus(EdgeEndTangent, EndTangent); if (StartAngle >= UE_DOUBLE_HALF_SQRT_3 && EndAngle >= UE_DOUBLE_HALF_SQRT_3) { return true; } else { return false; } };
221 Объявляет — const FTopologicalVertex* ActiveEdgeVertex1 = &*Edge.GetStartVertex()->GetLinkActiveEntity();
222 Объявляет — const FTopologicalVertex* ActiveEdgeVertex2 = &*Edge.GetEndVertex()->GetLinkActiveEntity();
223 Объявляет — const FTopologicalVertex* ActiveVertex1 = &*GetStartVertex()->GetLinkActiveEntity();
224 Объявляет — const FTopologicalVertex* ActiveVertex2 = &*GetEndVertex()->GetLinkActiveEntity();
226 Если ((ActiveVertex1 == ActiveEdgeVertex1) && (ActiveVertex2 == ActiveEdgeVertex2))
228   Если (!IsTangentAtExtremities(EOrientation::Front))
230     Если (ActiveVertex1 != ActiveEdgeVertex2)
232       Возвращает false
236     Возвращает IsTangentAtExtremities(EOrientation::Back)
238   Возвращает true
240 Иначе
240   Если ((ActiveVertex1 == ActiveEdgeVertex2) && (ActiveVertex2 == ActiveEdgeVertex1))
242     Возвращает IsTangentAtExtremities(EOrientation::Back)
244 Возвращает false
```

<a id="sym-1275386"></a>

## UE::CADKernel::FTopologicalEdge::IsTangentAtExtremitiesWith::__anonb93972060202

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 200 · function

```
bool UE::CADKernel::FTopologicalEdge::IsTangentAtExtremitiesWith::__anonb93972060202(EOrientation Orientation)
```

Лямбда AST · строки 200–219

```
199 Захват лямбды — [&]
201 Объявляет — FVector EdgeStartTangent;
202 Объявляет — FVector EdgeEndTangent;
203 Объявляет — FVector StartTangent;
204 Объявляет — FVector EndTangent;
205 Вызывает GetTangentsAtExtremities(StartTangent, EndTangent, Orientation)
206 Вызывает Edge.GetTangentsAtExtremities(EdgeStartTangent, EdgeEndTangent, EOrientation::Front)
208 Объявляет — double StartAngle = FVectorUtil::ComputeCosinus(EdgeStartTangent, StartTangent);
209 Объявляет — double EndAngle = FVectorUtil::ComputeCosinus(EdgeEndTangent, EndTangent);
211 Если (StartAngle >= UE_DOUBLE_HALF_SQRT_3 && EndAngle >= UE_DOUBLE_HALF_SQRT_3)
213   Возвращает true
215 Иначе
217   Возвращает false
```

<a id="sym-1275387"></a>

## UE::CADKernel::FTopologicalEdge::IsLinkableTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 247 · function

```
bool UE::CADKernel::FTopologicalEdge::IsLinkableTo(const FTopologicalEdge & Edge,double EdgeLengthTolerance) const
```

AST · строки 247–261

```
249 Если (IsDeleted() || Edge.IsDeleted() || IsDegenerated() || Edge.IsDegenerated())
252   Возвращает false
255 Если (!HasSameLengthAs(Edge, EdgeLengthTolerance))
257   Возвращает false
260 Возвращает IsTangentAtExtremitiesWith(Edge)
```

<a id="sym-1275388"></a>

## UE::CADKernel::FTopologicalEdge::LinkIfCoincident

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 263 · function

```
void UE::CADKernel::FTopologicalEdge::LinkIfCoincident(FTopologicalEdge & Twin,double EdgeLengthTolerance,double SquareJoiningTolerance)
```

AST · строки 263–344

```
265 Если (IsDeleted() || Twin.IsDeleted())
267   Завершает вызов без значения
271 Если (IsDegenerated() || Twin.IsDegenerated())
273   Если (HasSameLengthAs(Twin, EdgeLengthTolerance))
275     Вызывает SetAsDegenerated()
276     Вызывает Twin.SetAsDegenerated()
278   Завершает вызов без значения
281 Объявляет — const FVector& Edge1Vertex1 = GetStartVertex()->GetBarycenter();
282 Объявляет — const FVector& Edge1Vertex2 = GetEndVertex()->GetBarycenter();
283 Объявляет — const FVector& Edge2Vertex1 = Twin.GetStartVertex()->GetBarycenter();
284 Объявляет — const FVector& Edge2Vertex2 = Twin.GetEndVertex()->GetBarycenter();
287 Объявляет — const double SquareDistanceE1V1_E2V1 = GetStartVertex()->IsLinkedTo(Twin.GetStartVertex()) ? 0. : FVector::DistSquared(Edge1Vertex1, Edge2Vertex1);
288 Объявляет — const double SquareDistanceE1V2_E2V2 = GetEndVertex()->IsLinkedTo(Twin.GetEndVertex()) ? 0. : FVector::DistSquared(Edge1Vertex2, Edge2Vertex2);
290 Объявляет — const double SquareDistanceE1V1_E2V2 = GetStartVertex()->IsLinkedTo(Twin.GetEndVertex()) ? 0. : FVector::DistSquared(Edge1Vertex1, Edge2Vertex2);
291 Объявляет — const double SquareDistanceE1V2_E2V1 = GetEndVertex()->IsLinkedTo(Twin.GetStartVertex()) ? 0. : FVector::DistSquared(Edge1Vertex2, Edge2Vertex1);
293 Объявляет — const double SquareDistanceSameOrientation = SquareDistanceE1V1_E2V1 + SquareDistanceE1V2_E2V2;
294 Объявляет — const double SquareDistanceReverseOrientation = SquareDistanceE1V1_E2V2 + SquareDistanceE1V2_E2V1;
295 Если (SquareDistanceSameOrientation < SquareDistanceReverseOrientation)
297   Если (SquareDistanceE1V1_E2V1 < SquareJoiningTolerance)
299     Вызывает GetStartVertex()->Link(*Twin.GetStartVertex())
301   Иначе
303     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Edge %d and Edge %d are too far (%f) to be connected\n", GetId(), Twin.GetId(), sqrt(SquareDistanceE1V1_E2V1))
304     Завершает вызов без значения
307   Если (SquareDistanceE1V2_E2V2 < SquareJoiningTolerance)
309     Вызывает GetEndVertex()->Link(*Twin.GetEndVertex())
311   Иначе
313     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Edge %d and Edge %d are too far (%f) to be connected\n", GetId(), Twin.GetId(), sqrt(SquareDistanceE1V2_E2V2))
314     Завершает вызов без значения
317 Иначе
319   Если (SquareDistanceE1V1_E2V2 < SquareJoiningTolerance)
321     Вызывает GetStartVertex()->Link(*Twin.GetEndVertex())
323   Иначе
325     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Edge %d and Edge %d are to far (%f) to be connected\n", GetId(), Twin.GetId(), sqrt(SquareDistanceE1V1_E2V2))
326     Завершает вызов без значения
329   Если (SquareDistanceE1V2_E2V1 < SquareJoiningTolerance)
331     Вызывает GetEndVertex()->Link(*Twin.GetStartVertex())
333   Иначе
335     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Edge %d and Edge %d are to far (%f) to be connected\n", GetId(), Twin.GetId(), sqrt(SquareDistanceE1V2_E2V1))
336     Завершает вызов без значения
340 Если (IsLinkableTo(Twin, EdgeLengthTolerance))
342   Вызывает MakeLink(Twin)
```

<a id="sym-1275389"></a>

## UE::CADKernel::FTopologicalEdge::Link

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 346 · function

```
void UE::CADKernel::FTopologicalEdge::Link(FTopologicalEdge & Twin)
```

AST · строки 346–361

```
348 Если (IsDegenerated() || Twin.IsDegenerated())
350   Вызывает SetAsDegenerated()
351   Вызывает Twin.SetAsDegenerated()
352   Завершает вызов без значения
355 Если (IsDeleted() || Twin.IsDeleted())
357   Завершает вызов без значения
360 Вызывает MakeLink(Twin)
```

<a id="sym-1275390"></a>

## UE::CADKernel::FTopologicalEdge::Disjoin

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 363 · function

```
void UE::CADKernel::FTopologicalEdge::Disjoin()
```

AST · строки 363–368

```
365 Вызывает RemoveFromLink()
366 Вызывает GetStartVertex()->RemoveFromLink()
367 Вызывает GetEndVertex()->RemoveFromLink()
```

<a id="sym-1275391"></a>

## UE::CADKernel::FTopologicalEdge::Empty

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 370 · function

```
void UE::CADKernel::FTopologicalEdge::Empty()
```

AST · строки 370–395

```
372 Если (StartVertex.IsValid())
374   Вызывает StartVertex->RemoveConnectedEdge(*this)
375   Вызывает StartVertex->DeleteIfIsolated()
376   Вызывает StartVertex.Reset()
378 Если (EndVertex.IsValid())
380   Вызывает EndVertex->RemoveConnectedEdge(*this)
381   Вызывает EndVertex->DeleteIfIsolated()
382   Вызывает EndVertex.Reset()
385 Если (TopologicalLink.IsValid())
387   Вызывает TopologicalLink->RemoveEntity(*this)
390 Вызывает Curve.Reset()
391 Записывает в Loop значение nullptr
392 Вызывает Mesh.Reset()
394 Вызывает TLinkable<FTopologicalEdge, FEdgeLink>::Empty()
```

<a id="sym-1275392"></a>

## UE::CADKernel::FTopologicalEdge::GetFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 397 · function

```
FTopologicalFace * UE::CADKernel::FTopologicalEdge::GetFace() const
```

AST · строки 397–404

```
399 Если (Loop != nullptr)
401   Возвращает Loop->GetFace()
403 Возвращает nullptr
```

<a id="sym-1275393"></a>

## UE::CADKernel::FTopologicalEdge::ComputeCrossingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 406 · function

```
void UE::CADKernel::FTopologicalEdge::ComputeCrossingPointCoordinates()
```

AST · строки 406–478

```
408 Если (FMath::IsNearlyEqual(Boundary.GetMin(), Boundary.GetMax(), UE_DOUBLE_SMALL_NUMBER))
411   Завершает вызов без значения
414 Объявляет — double Tolerance = GetTolerance3D();
417 Объявляет — FSurfacicPolyline Presampling;
418 Объявляет — FSurfacicCurveSamplerOnParam Sampler(*Curve, Boundary, Tolerance * 10., Tolerance, Presampling);
419 Вызывает Sampler.Sample()
421 Вызывает Presampling.SwapCoordinates(CrossingPointUs)
424 Вызывает ensureCADKernel(FMath::IsNearlyEqual(CrossingPointUs.Last(), Boundary.GetMax(), Curve->GetMinLinearTolerance()))
426 Если (!FMath::IsNearlyEqual(CrossingPointUs.Last(), Boundary.GetMax(), UE_DOUBLE_SMALL_NUMBER))
428   Вызывает CrossingPointUs.Add(Boundary.GetMax())
438 Объявляет — double DeltaUMean = Boundary.Length() / (CrossingPointUs.Num() - 1);
439 Объявляет — double DeltaUMin = DeltaUMean * 0.03;
441 Объявляет — int32 IndexMin = 0;
442 Объявляет — double LocalUMin = DeltaUMin;
443 Цикл — for (int32 Index = 1; Index < CrossingPointUs.Num(); ++Index)
445   Объявляет — double DeltaU = CrossingPointUs[Index] - CrossingPointUs[IndexMin];
446   Если (DeltaU < LocalUMin)
448     Обновляет LocalUMin операцией += с DeltaUMin
449     Переходит к следующей итерации — continue;
451   Если ((Index - IndexMin) > 1)
453     Если (IndexMin > 1)
455       Операция — IndexMin--
458     Объявляет — double NewDelatU = DeltaU / (Index - IndexMin);
459     Цикл — for (int32 Andex = IndexMin + 1; Andex < Index; ++Andex)
461       Записывает в CrossingPointUs[Andex] значение CrossingPointUs[Andex - 1] + NewDelatU
464   Записывает в IndexMin значение Index
465   Записывает в LocalUMin значение DeltaUMin
468 Если (IndexMin != CrossingPointUs.Num() - 1)
470   Операция — IndexMin--
471   Объявляет — double DeltaU = CrossingPointUs[CrossingPointUs.Num() - 1] - CrossingPointUs[IndexMin];
472   Объявляет — double NewDelatU = DeltaU / (CrossingPointUs.Num() - 1 - IndexMin);
473   Цикл — for (int32 Index = IndexMin + 1; Index < CrossingPointUs.Num() - 1; ++Index)
475     Записывает в CrossingPointUs[Index] значение CrossingPointUs[Index - 1] + NewDelatU
```

<a id="sym-1275394"></a>

## UE::CADKernel::FTopologicalEdge::SetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 480 · function

```
void UE::CADKernel::FTopologicalEdge::SetStartVertex(const double NewCoordinate)
```

AST · строки 480–487

```
482 Вызывает ensureCADKernel(Curve->GetUMax() > NewCoordinate)
483 Вызывает Boundary.SetMin(NewCoordinate)
484 Объявляет — FCurvePoint OutPoint;
485 Вызывает Curve->EvaluatePoint(NewCoordinate, OutPoint)
486 Вызывает StartVertex->SetCoordinates(OutPoint.Point)
```

<a id="sym-1275395"></a>

## UE::CADKernel::FTopologicalEdge::SetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 489 · function

```
void UE::CADKernel::FTopologicalEdge::SetEndVertex(const double NewCoordinate)
```

AST · строки 489–496

```
491 Вызывает ensureCADKernel(Curve->GetUMin() < NewCoordinate)
492 Вызывает Boundary.SetMax(NewCoordinate)
493 Объявляет — FCurvePoint OutPoint;
494 Вызывает Curve->EvaluatePoint(NewCoordinate, OutPoint)
495 Вызывает EndVertex->SetCoordinates(OutPoint.Point)
```

<a id="sym-1275396"></a>

## UE::CADKernel::FTopologicalEdge::SetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 498 · function

```
void UE::CADKernel::FTopologicalEdge::SetStartVertex(const double NewCoordinate,const FVector & NewPoint3D)
```

AST · строки 498–503

```
500 Вызывает ensureCADKernel(Curve->GetUMin() < NewCoordinate)
501 Вызывает Boundary.SetMin(NewCoordinate)
502 Вызывает StartVertex->SetCoordinates(NewPoint3D)
```

<a id="sym-1275397"></a>

## UE::CADKernel::FTopologicalEdge::SetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 505 · function

```
void UE::CADKernel::FTopologicalEdge::SetEndVertex(const double NewCoordinate,const FVector & NewPoint3D)
```

AST · строки 505–510

```
507 Вызывает ensureCADKernel(Curve->GetUMax() > NewCoordinate)
508 Вызывает Boundary.SetMax(NewCoordinate)
509 Вызывает EndVertex->SetCoordinates(NewPoint3D)
```

<a id="sym-1275398"></a>

## UE::CADKernel::FTopologicalEdge::ComputeLength

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 512 · function

```
void UE::CADKernel::FTopologicalEdge::ComputeLength()
```

AST · строки 512–516

```
514 Записывает в Length3D значение Curve->ApproximateLength(Boundary)
515 Записывает в Max2DTolerance значение Length3D * FactorToComputeMaxTol
```

<a id="sym-1275399"></a>

## UE::CADKernel::FTopologicalEdge::Length

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 518 · function

```
double UE::CADKernel::FTopologicalEdge::Length() const
```

AST · строки 518–525

```
520 Если (Length3D < 0)
522   Вызывает const_cast<FTopologicalEdge*>(this)->ComputeLength()
524 Возвращает Length3D
```

<a id="sym-1275400"></a>

## UE::CADKernel::FTopologicalEdge::GetTangentsAtExtremities

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 527 · function

```
void UE::CADKernel::FTopologicalEdge::GetTangentsAtExtremities(FVector & StartTangent,FVector & EndTangent,bool bForward) const
```

AST · строки 527–546

```
529 Вызывает ensureCADKernel(Curve->Polyline.Size())
531 Объявляет — FDichotomyFinder Finder(Curve->Polyline.GetCoordinates());
532 Объявляет — int32 StartIndex = Finder.Find(Boundary.Min);
533 Объявляет — int32 EndIndex = Finder.Find(Boundary.Max);
535 Объявляет — const TArray<FVector>& Polyline3D = Curve->Polyline.GetPoints();
536 Если (bForward)
538   Записывает в StartTangent значение Polyline3D[StartIndex + 1] - Polyline3D[StartIndex]
539   Записывает в EndTangent значение Polyline3D[EndIndex] - Polyline3D[EndIndex + 1]
541 Иначе
543   Записывает в EndTangent значение Polyline3D[StartIndex + 1] - Polyline3D[StartIndex]
544   Записывает в StartTangent значение Polyline3D[EndIndex] - Polyline3D[EndIndex + 1]
```

<a id="sym-1275401"></a>

## UE::CADKernel::FTopologicalEdge::Sample

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 549 · function

```
void UE::CADKernel::FTopologicalEdge::Sample(const double DesiredSegmentLength,TArray<double> & OutCoordinates) const
```

Передаёт управление Curve->Sample с аргументами Boundary, DesiredSegmentLength, OutCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает Curve->Sample(Boundary, DesiredSegmentLength, OutCoordinates)
```

<a id="sym-1275402"></a>

## UE::CADKernel::FTopologicalEdge::EvaluateCuttingPointNum

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 554 · function

```
int32 UE::CADKernel::FTopologicalEdge::EvaluateCuttingPointNum()
```

AST · строки 554–563

```
556 Объявляет — double Num = 0;
557 Цикл — for (int32 Index = 0; Index < CrossingPointUs.Num() - 1; Index++)
559   Обновляет Num операцией += с ((CrossingPointUs[Index + 1] - CrossingPointUs[Index]) / CrossingPointDeltaUMaxs[Index])
561 Обновляет Num операцией *= с 1.5
562 Возвращает (int32)Num
```

<a id="sym-1275403"></a>

## UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinateToLocalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 565 · function

```
double UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinateToLocalCoordinate(const FTopologicalEdge & TwinEdge,const double InTwinCoordinate) const
```

AST · строки 565–599

```
567 Если (this == &TwinEdge)
569   Возвращает InTwinCoordinate
572 Если (IsDegenerated() || TwinEdge.IsDegenerated())
575   Объявляет — const bool bSameDirection = IsSameDirection(TwinEdge);
576   Объявляет — const double Start = bSameDirection ? Boundary.GetMin() : Boundary.GetMax();
577   Объявляет — const double End = bSameDirection ? Boundary.GetMax() : Boundary.GetMin();
579   Объявляет — const double Distance = End - Start;
580   Если (FMath::IsNearlyZero(Distance))
582     Возвращает Start
585   Объявляет — const double TwinStart = TwinEdge.GetBoundary().GetMin();
586   Объявляет — const double TwinEnd = TwinEdge.GetBoundary().GetMax();
587   Объявляет — const double TwinDistance = TwinEnd - TwinStart;
588   Если (FMath::IsNearlyZero(TwinDistance))
590     Возвращает Start
593   Возвращает Start + (TwinStart - InTwinCoordinate) * Distance / TwinDistance
596 Объявляет — FVector PointOnEdge = TwinEdge.GetCurve()->Approximate3DPoint(InTwinCoordinate);
597 Объявляет — FVector ProjectedPoint;
598 Возвращает Curve->GetCoordinateOfProjectedPoint(Boundary, PointOnEdge, ProjectedPoint)
```

<a id="sym-1275404"></a>

## UE::CADKernel::FTopologicalEdge::TransformLocalCoordinateToActiveEdgeCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 601 · function

```
double UE::CADKernel::FTopologicalEdge::TransformLocalCoordinateToActiveEdgeCoordinate(const double InLocalCoordinate) const
```

AST · строки 601–610

```
603 Если (IsActiveEntity())
605   Возвращает InLocalCoordinate
608 Объявляет — const FTopologicalEdge& ActiveEdge = *GetLinkActiveEntity();
609 Возвращает ActiveEdge.TransformTwinEdgeCoordinateToLocalCoordinate(*this, InLocalCoordinate)
```

<a id="sym-1275405"></a>

## UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinateToLocalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 612 · function

```
double UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinateToLocalCoordinate(const double InActiveEdgeCoordinate) const
```

AST · строки 612–621

```
614 Если (IsActiveEntity())
616   Возвращает InActiveEdgeCoordinate
619 Объявляет — const FTopologicalEdge& ActiveEdge = *GetLinkActiveEntity();
620 Возвращает TransformTwinEdgeCoordinateToLocalCoordinate(ActiveEdge, InActiveEdgeCoordinate)
```

<a id="sym-1275406"></a>

## UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinatesToLocalCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 623 · function

```
void UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinatesToLocalCoordinates(const FTopologicalEdge & TwinEdge,const TArray<double> & InTwinCoordinates,TArray<double> & OutLocalCoordinates) const
```

AST · строки 623–666

```
625 Если (this == &TwinEdge)
627   Записывает в OutLocalCoordinates значение InTwinCoordinates
628   Завершает вызов без значения
631 Если (IsDegenerated() || TwinEdge.IsDegenerated())
634   Объявляет — const bool bSameDirection = IsSameDirection(TwinEdge);
635   Объявляет — const double Start = bSameDirection ? Boundary.GetMin() : Boundary.GetMax();
636   Объявляет — const double End = bSameDirection ? Boundary.GetMax() : Boundary.GetMin();
638   Объявляет — const double Distance = End - Start;
639   Если (FMath::IsNearlyZero(Distance))
641     Вызывает OutLocalCoordinates.Init(Start, InTwinCoordinates.Num())
642     Завершает вызов без значения
645   Объявляет — const double TwinStart = TwinEdge.GetBoundary().GetMin();
646   Объявляет — const double TwinEnd = TwinEdge.GetBoundary().GetMax();
647   Объявляет — const double TwinDistance = TwinEnd - TwinStart;
648   Если (FMath::IsNearlyZero(TwinDistance))
650     Вызывает OutLocalCoordinates.Init(Start, InTwinCoordinates.Num())
651     Завершает вызов без значения
654   Вызывает OutLocalCoordinates.Empty(InTwinCoordinates.Num())
655   Объявляет — const double Factor = Distance / TwinDistance;
656   Перебор — for (double TwinCoordinate : InTwinCoordinates)
658     Вызывает OutLocalCoordinates.Add(Start + (TwinCoordinate - TwinStart) * Factor)
660   Завершает вызов без значения
663 Объявляет — TArray<FVector> Cutting3DPoints;
664 Вызывает TwinEdge.ApproximatePoints(InTwinCoordinates, Cutting3DPoints)
665 Вызывает ProjectTwinEdgePoints(Cutting3DPoints, IsSameDirection(TwinEdge), OutLocalCoordinates)
```

<a id="sym-1275407"></a>

## UE::CADKernel::FTopologicalEdge::TransformLocalCoordinatesToActiveEdgeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 668 · function

```
void UE::CADKernel::FTopologicalEdge::TransformLocalCoordinatesToActiveEdgeCoordinates(const TArray<double> & InLocalCoordinates,TArray<double> & OutActiveEdgeCoordinates) const
```

AST · строки 668–672

```
670 Объявляет — const FTopologicalEdge& ActiveEdge = *GetLinkActiveEntity();
671 Возвращает ActiveEdge.TransformTwinEdgeCoordinatesToLocalCoordinates(*this, InLocalCoordinates, OutActiveEdgeCoordinates)
```

<a id="sym-1275408"></a>

## UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinatesToLocalCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 674 · function

```
void UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinatesToLocalCoordinates(const TArray<double> & InActiveEdgeCoordinates,TArray<double> & OutLocalCoordinates) const
```

AST · строки 674–678

```
676 Объявляет — const FTopologicalEdge& ActiveEdge = *GetLinkActiveEntity();
677 Возвращает TransformTwinEdgeCoordinatesToLocalCoordinates(ActiveEdge, InActiveEdgeCoordinates, OutLocalCoordinates)
```

<a id="sym-1275409"></a>

## UE::CADKernel::FTopologicalEdge::SortImposedCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 680 · function

```
void UE::CADKernel::FTopologicalEdge::SortImposedCuttingPoints()
```

AST · строки 680–729

```
682 Вызывает Algo::Sort(ImposedCuttingPointUs, [](const FImposedCuttingPoint& C1, const FImposedCuttingPoint& C2) { return C1.Coordinate < C2.Coordinate; })
684 Если (ImposedCuttingPointUs.Num() > 1)
686   Объявляет — int32 LastIndex = -1;
687   Объявляет — int32 NewIndex = 0;
688   Цикл — for (int32 Index = 1; Index < ImposedCuttingPointUs.Num(); ++Index)
690     Если (FMath::IsNearlyEqual(ImposedCuttingPointUs[NewIndex].Coordinate, ImposedCuttingPointUs[Index].Coordinate))
692       Если (LastIndex < 0)
694         Записывает в LastIndex значение NewIndex
696       Если (ImposedCuttingPointUs[NewIndex].OppositNodeIndex == -1)
698         Вызывает Swap(ImposedCuttingPointUs[NewIndex], ImposedCuttingPointUs[Index])
700       Иначе
700         Если (ImposedCuttingPointUs[Index].OppositNodeIndex == -1)
703         Иначе
703           Если (ImposedCuttingPointUs[NewIndex].OppositNodeIndex == ImposedCuttingPointUs[Index].OppositNodeIndex)
705             Записывает в ImposedCuttingPointUs[NewIndex].DeltaU значение FMath::Max(ImposedCuttingPointUs[NewIndex].DeltaU, ImposedCuttingPointUs[Index].DeltaU)
707           Иначе
707             Если ((LastIndex >= 0) && (LastIndex != NewIndex) && (ImposedCuttingPointUs[LastIndex].OppositNodeIndex == ImposedCuttingPointUs[Index].OppositNodeIndex))
709               Записывает в ImposedCuttingPointUs[LastIndex].DeltaU значение FMath::Max(ImposedCuttingPointUs[LastIndex].DeltaU, ImposedCuttingPointUs[Index].DeltaU)
711             Иначе
713               Операция — NewIndex++
716     Иначе
718       Записывает в LastIndex значение -1
719       Операция — NewIndex++
720       Если (NewIndex != Index)
722         Вызывает Swap(ImposedCuttingPointUs[NewIndex], ImposedCuttingPointUs[Index])
726   Операция — NewIndex++
727   Вызывает ImposedCuttingPointUs.SetNum(NewIndex)
```

<a id="sym-1275410"></a>

## UE::CADKernel::FTopologicalEdge::SortImposedCuttingPoints::__anonb93972060302

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 682 · function

```
UE::CADKernel::FTopologicalEdge::SortImposedCuttingPoints::__anonb93972060302(const FImposedCuttingPoint& C1, const FImposedCuttingPoint& C2)
```

Лямбда AST · строки 682–682

```
682 Захват лямбды — []
682 Возвращает C1.Coordinate < C2.Coordinate
```

<a id="sym-1275411"></a>

## UE::CADKernel::FTopologicalEdge::ProjectTwinEdgePointsOn2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 733 · function

```
void UE::CADKernel::FTopologicalEdge::ProjectTwinEdgePointsOn2DCurve(const TSharedRef<FTopologicalEdge> & InTwinEdge,const TArray<double> & InTwinEdgePointCoords,TArray<FVector2d> & OutPoints2D)
```

AST · строки 733–751

```
735 Если (&InTwinEdge.Get() == this)
737   Вызывает Curve->Approximate2DPoints(InTwinEdgePointCoords, OutPoints2D)
739 Иначе
741   Объявляет — TArray<FVector> Points3D;
742   Вызывает InTwinEdge->ApproximatePoints(InTwinEdgePointCoords, Points3D)
744   Объявляет — TArray<double> Coordinates;
746   Объявляет — bool bSameDirection = IsSameDirection(*InTwinEdge);
747   Объявляет — const double ToleranceOfProjection = Length3D * 0.1;
748   Вызывает Curve->ProjectTwinCurvePoints(Boundary, Points3D, bSameDirection, Coordinates, ToleranceOfProjection)
749   Вызывает Curve->Approximate2DPoints(Coordinates, OutPoints2D)
```

<a id="sym-1275412"></a>

## UE::CADKernel::FTopologicalEdge::GenerateMeshElements

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 753 · function

```
void UE::CADKernel::FTopologicalEdge::GenerateMeshElements(FModelMesh & MeshModel)
```

AST · строки 753–782

```
755 Объявляет — FTopologicalEdge& ActiveEdge = *GetLinkActiveEntity();
757 Объявляет — bool bSameDirection = IsSameDirection(ActiveEdge);
759 Объявляет — FEdgeMesh& EdgeMesh = ActiveEdge.GetOrCreateMesh(MeshModel);
761 Объявляет — int32 StartVertexNodeIndex = ActiveEdge.GetStartVertex()->GetOrCreateMesh(MeshModel).GetMesh();
762 Объявляет — int32 EndVertexNodeIndex = ActiveEdge.GetEndVertex()->GetOrCreateMesh(MeshModel).GetMesh();
764 Объявляет — TArray<double> CuttingPointCoordinates = GetCuttingPointCoordinates();
765 Вызывает ensureCADKernel(CuttingPointCoordinates.Num() > 1)
766 Вызывает CuttingPointCoordinates.RemoveAt(0)
767 Вызывает CuttingPointCoordinates.Pop()
769 Объявляет — TArray<FVector>& Coordinates = EdgeMesh.GetNodeCoordinates();
770 Вызывает ApproximatePoints(CuttingPointCoordinates, Coordinates)
772 Если (!bSameDirection)
774   Вызывает Algo::Reverse(Coordinates)
777 Вызывает EdgeMesh.RegisterCoordinates()
778 Вызывает EdgeMesh.Mesh(StartVertexNodeIndex, EndVertexNodeIndex)
779 Вызывает MeshModel.AddMesh(EdgeMesh)
780 Вызывает ActiveEdge.SetMeshedMarker()
781 Вызывает SetMeshedMarker()
```

<a id="sym-1275413"></a>

## UE::CADKernel::FTopologicalEdge::IsSameDirection

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 784 · function

```
bool UE::CADKernel::FTopologicalEdge::IsSameDirection(const FTopologicalEdge & Edge) const
```

AST · строки 784–836

```
786 Если (!TopologicalLink)
788   Возвращает true
791 Если (TopologicalLink != Edge.GetLink())
793   Возвращает true
796 Если (&Edge == this)
798   Возвращает true
801 Объявляет — TSharedPtr<const FVertexLink> Vertex1Edge = GetStartVertex()->GetLink();
802 Объявляет — TSharedPtr<const FVertexLink> Vertex2Edge = GetEndVertex()->GetLink();
804 Если (Vertex1Edge == Vertex2Edge)
806   Если (Edge.IsDegenerated())
808     Возвращает true
811   Объявляет — FVector EdgeStartTangent;
812   Объявляет — FVector EdgeEndTangent;
813   Вызывает Edge.GetTangentsAtExtremities(EdgeStartTangent, EdgeEndTangent, true)
815   Объявляет — FVector StartTangent;
816   Объявляет — FVector EndTangent;
817   Вызывает GetTangentsAtExtremities(StartTangent, EndTangent, true)
819   Объявляет — double StartAngle = FVectorUtil::ComputeCosinus(StartTangent, EdgeStartTangent);
820   Объявляет — double EndAngle = FVectorUtil::ComputeCosinus(EndTangent, EdgeEndTangent);
822   Если (StartAngle >= 0 && EndAngle >= 0)
824     Возвращает true
826   Если (StartAngle <= 0 && EndAngle <= 0)
828     Возвращает false
831   Вызывает Edge.SetAsDegenerated()
832   Возвращает true
835 Возвращает Vertex1Edge == Edge.GetStartVertex()->GetLink()
```

<a id="sym-1275414"></a>

## UE::CADKernel::FTopologicalEdge::GetOrCreateMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 838 · function

```
FEdgeMesh & UE::CADKernel::FTopologicalEdge::GetOrCreateMesh(FModelMesh & ShellMesh)
```

Границы Ctags · строки 838–851

```
840 Если (!IsActiveEntity())
842   Возвращает GetLinkActiveEdge()->GetOrCreateMesh(ShellMesh)
845 Если (!Mesh)
847   Записывает в Mesh значение FEntity::MakeShared<FEdgeMesh>(ShellMesh, *this)
850 Возвращает *Mesh
```

<a id="sym-1275415"></a>

## UE::CADKernel::FTopologicalEdge::RemovePreMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 853 · function

```
void UE::CADKernel::FTopologicalEdge::RemovePreMesh()
```

AST · строки 853–861

```
855 Если (IsMeshed())
857   Завершает вызов без значения
859 Вызывает CuttingPointUs.Empty()
860 Вызывает ResetPreMeshed()
```

<a id="sym-1275416"></a>

## UE::CADKernel::FTopologicalEdge::GetPreMeshedTwin

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 863 · function

```
const FTopologicalEdge * UE::CADKernel::FTopologicalEdge::GetPreMeshedTwin() const
```

AST · строки 863–873

```
865 Перебор — for (const FTopologicalEdge* Edge : GetLink()->GetTwinEntities())
867   Если (!Edge->GetCuttingPoints().IsEmpty())
869     Возвращает Edge
872 Возвращает nullptr
```

<a id="sym-1275417"></a>

## UE::CADKernel::FTopologicalEdge::AddImposedCuttingPointU

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 875 · function

```
void UE::CADKernel::FTopologicalEdge::AddImposedCuttingPointU(const double ImposedCuttingPointU,int32 OppositeNodeIndex,const double DeltaU)
```

AST · строки 875–881

```
877 Если (Boundary.Contains(ImposedCuttingPointU))
879   Вызывает ImposedCuttingPointUs.Emplace(ImposedCuttingPointU, OppositeNodeIndex, DeltaU)
```

<a id="sym-1275418"></a>

## UE::CADKernel::FTopologicalEdge::AddTwinsCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 883 · function

```
void UE::CADKernel::FTopologicalEdge::AddTwinsCuttingPoint(double Coord,double DeltaU)
```

AST · строки 883–895

```
885 Если (FMath::IsNearlyEqual(Coord, Boundary.GetMin(), GetTolerance2DAt(Boundary.GetMin())))
887   Записывает в Coord значение Boundary.GetMin()
889 Иначе
889   Если (FMath::IsNearlyEqual(Coord, Boundary.GetMax(), GetTolerance2DAt(Boundary.GetMax())))
891     Записывает в Coord значение Boundary.GetMax()
894 Вызывает CuttingPointUs.Emplace(Coord, ECoordinateType::ImposedCoordinate, FPairOfIndex::Undefined, DeltaU)
```

<a id="sym-1275419"></a>

## UE::CADKernel::FTopologicalEdge::TransferCuttingPointFromMeshedEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 897 · function

```
void UE::CADKernel::FTopologicalEdge::TransferCuttingPointFromMeshedEdge(bool bOnlyWithOppositeNode,FAddCuttingPointFunc AddCuttingPoint)
```

AST · строки 897–932

```
899 Объявляет — const FTopologicalEdge* PreMeshedTwin = GetPreMeshedTwin();
901 Если ((PreMeshedTwin == nullptr) || (PreMeshedTwin == this))
903   Завершает вызов без значения
906 Объявляет — TArray<double> PreMeshEdgeCuttingPointCoords = PreMeshedTwin->GetCuttingPointCoordinates();
907 Объявляет — TArray<double> CuttingPointCoords;
908 Вызывает TransformTwinEdgeCoordinatesToLocalCoordinates(*PreMeshedTwin, PreMeshEdgeCuttingPointCoords, CuttingPointCoords)
910 Объявляет — const TArray<FCuttingPoint>& PreMeshEdgeCuttingPoints = PreMeshedTwin->GetCuttingPoints();
911 Вызывает CuttingPointUs.Empty(PreMeshEdgeCuttingPoints.Num())
912 Цикл — for (int32 Index = 0; Index < PreMeshEdgeCuttingPoints.Num(); ++Index)
914   Объявляет — const FCuttingPoint& PreMeshEdgeCuttingPoint = PreMeshEdgeCuttingPoints[Index];
916   Если (bOnlyWithOppositeNode && PreMeshEdgeCuttingPoint.OppositNodeIndices[0] < 0)
918     Переходит к следующей итерации — continue;
921   Объявляет — const double PreMeshEdgeCuttingPointCoord = PreMeshEdgeCuttingPoint.Coordinate;
922   Объявляет — const double PreMeshEdgeCuttingPointDeltaU = PreMeshEdgeCuttingPoint.IsoDeltaU;
924   Объявляет — const double CuttingPointCoord = CuttingPointCoords[Index];
925   Объявляет — const double EdgeTol = GetTolerance2DAt(CuttingPointCoord);
926   Объявляет — const double PreMeshEdgeTol = PreMeshedTwin->GetTolerance2DAt(PreMeshEdgeCuttingPointCoord);
928   Объявляет — const double CuttingPointDeltaU = PreMeshEdgeCuttingPointDeltaU * EdgeTol / PreMeshEdgeTol;
930   Вызывает AddCuttingPoint(CuttingPointCoord, PreMeshEdgeCuttingPoint.Type, PreMeshEdgeCuttingPoint.OppositNodeIndices, CuttingPointDeltaU)
```

<a id="sym-1275420"></a>

## UE::CADKernel::FTopologicalEdge::GetCuttingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 934 · function

```
TArray<double> UE::CADKernel::FTopologicalEdge::GetCuttingPointCoordinates() const
```

AST · строки 934–943

```
936 Объявляет — TArray<double> CuttingPointCoordinates;
937 Вызывает CuttingPointCoordinates.Reserve(GetCuttingPoints().Num())
938 Перебор — for (const FCuttingPoint& CuttingPoint : GetCuttingPoints())
940   Вызывает CuttingPointCoordinates.Add(CuttingPoint.Coordinate)
942 Возвращает MoveTemp(CuttingPointCoordinates)
```

<a id="sym-1275421"></a>

## UE::CADKernel::FTopologicalEdge::GetPreElementLengths

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 945 · function

```
TArray<double> UE::CADKernel::FTopologicalEdge::GetPreElementLengths() const
```

AST · строки 945–965

```
947 Объявляет — const TArray<FCuttingPoint>& CuttingPoints = GetCuttingPoints();
948 Объявляет — const int32 CuttingPointCount = CuttingPoints.Num();
950 Объявляет — TArray<FVector> InnerNodes;
951 Если (CuttingPointCount > 2)
953   Объявляет — TArray<double> Coordinates;
954   Вызывает Coordinates.Reserve(CuttingPointCount)
955   Цикл — for (int32 Index = 1; Index < CuttingPointCount - 1; ++Index)
957     Вызывает Coordinates.Add(CuttingPoints[Index].Coordinate)
959   Вызывает ApproximatePoints(Coordinates, InnerNodes)
962 Объявляет — const FVector& StartNode = GetStartVertex()->GetCoordinates();
963 Объявляет — const FVector& EndNode = GetEndVertex()->GetCoordinates();
964 Возвращает PolylineTools::ComputePolylineSegmentLengths(StartNode, InnerNodes, EndNode)
```

<a id="sym-1275422"></a>

## UE::CADKernel::FTopologicalEdge::CreateEdgeByMergingEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 967 · function

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::CreateEdgeByMergingEdges(const double SmallEdgeTolerance,TArray<FOrientedEdge> & Edges,const TSharedRef<FTopologicalVertex> & StartVertex,const TSharedRef<FTopologicalVertex> & EndVertex)
```

AST · строки 967–1201

```
969 Объявляет — TSharedRef<FSurface> CarrierSurface = Edges[0].Entity->GetCurve()->GetCarrierSurface();
972 Объявляет — bool bAreNurbs = true;
973 Объявляет — int32 NurbsMaxDegree = 0;
975 Объявляет — TArray<TSharedPtr<FNURBSCurve>> NurbsCurves;
976 Вызывает NurbsCurves.Reserve(Edges.Num())
978 Объявляет — bool bCanRemove = true;
979 Перебор — for (FOrientedEdge& Edge : Edges)
981   Если (Edge.Entity->GetCurve()->Get2DCurve()->GetCurveType() != ECurve::Nurbs)
983     Возвращает TSharedPtr<FTopologicalEdge>()
986   Объявляет — double EdgeLength = Edge.Entity->Length();
987   Если (bCanRemove && EdgeLength < SmallEdgeTolerance)
989     Вызывает NurbsCurves.Emplace(TSharedPtr<FNURBSCurve>())
990     Записывает в bCanRemove значение false
991     Переходит к следующей итерации — continue;
993   Записывает в bCanRemove значение true
997   Объявляет — TSharedPtr<FNURBSCurve> NURBS = NurbsCurves.Emplace_GetRef(StaticCastSharedRef<FNURBSCurve>(Edge.Entity->GetCurve()->Get2DCurve()));
998   Объявляет — int32 NurbsDegree = NURBS->GetDegree();
999   Если (NurbsDegree > NurbsMaxDegree)
1001     Записывает в NurbsMaxDegree значение NurbsDegree
1005   Объявляет — FLinearBoundary EdgeBoundary = Edge.Entity->GetBoundary();
1006   Объявляет — FLinearBoundary CurveBoundary = NURBS->GetBoundary();
1008   Объявляет — double ParametricTolerance = NURBS->GetBoundary().ComputeMinimalTolerance();
1010   Если (!FMath::IsNearlyEqual(EdgeBoundary.Min, CurveBoundary.Min, ParametricTolerance) || !FMath::IsNearlyEqual(EdgeBoundary.Max, CurveBoundary.Max, ParametricTolerance))
1016     Возвращает TSharedPtr<FTopologicalEdge>()
1020 Объявляет — bool bEdgeNeedToBeExtend = false;
1021 Объявляет — int32 PoleCount = 0;
1022 Объявляет — double LastCoordinate = 0;
1024 Цикл — for (int32 Index = 0; Index < Edges.Num(); Index++)
1026   Объявляет — TSharedPtr<FNURBSCurve>& NURBS = NurbsCurves[Index];
1027   Если (!NURBS.IsValid())
1029     Записывает в bEdgeNeedToBeExtend значение true
1030     Переходит к следующей итерации — continue;
1033   Если (NURBS->GetDegree() < NurbsMaxDegree)
1035     Записывает в NURBS значение BSpline::DuplicateNurbsCurveWithHigherDegree(NurbsMaxDegree, *NURBS)
1036     Если (!NURBS.IsValid())
1039       Возвращает TSharedPtr<FTopologicalEdge>()
1042   Иначе
1044     Записывает в NURBS значение FEntity::MakeShared<FNURBSCurve>(*NURBS)
1047   Если (Edges[Index].Direction == EOrientation::Back)
1049     Вызывает NURBS->Invert()
1052   Вызывает NURBS->SetStartNodalCoordinate(LastCoordinate)
1053   Записывает в LastCoordinate значение NURBS->GetBoundary().GetMax()
1055   Обновляет PoleCount операцией += с NURBS->GetPoleCount()
1058 Если (bEdgeNeedToBeExtend)
1060   Цикл — for (int32 Index = 0; Index < Edges.Num(); Index++)
1062     Если (!NurbsCurves[Index].IsValid())
1064       Объявляет — double PreviousLength = Index > 0 ? Edges[Index - 1].Entity->Length() : 0;
1065       Объявляет — double NextLength = Index < Edges.Num() - 1 ? Edges[Index + 1].Entity->Length() : 0;
1067       Объявляет — double TargetCoordinate = 0;
1068       Объявляет — EOrientation FrontOrientation = PreviousLength > NextLength ? EOrientation::Front : EOrientation::Back;
1069       Записывает в TargetCoordinate значение Edges[Index].Direction == FrontOrientation ? Edges[Index].Entity->GetBoundary().GetMax() : Edges[Index].Entity->GetBoundary().GetMin()
1071       Если (PreviousLength > NextLength)
1073         Записывает в TargetCoordinate значение Edges[Index].Direction == EOrientation::Front ? Edges[Index].Entity->GetBoundary().GetMax() : Edges[Index].Entity->GetBoundary().GetMin()
1075       Иначе
1077         Записывает в TargetCoordinate значение Edges[Index].Direction == EOrientation::Front ? Edges[Index].Entity->GetBoundary().GetMin() : Edges[Index].Entity->GetBoundary().GetMax()
1079       Объявляет — FVector2d Target = Edges[Index].Entity->Approximate2DPoint(TargetCoordinate);
1081       Объявляет — int32 NeigborIndex = PreviousLength > NextLength ? Index - 1 : Index + 1;
1082       Если (NeigborIndex < 0 || NeigborIndex >= NurbsCurves.Num())
1084         Возвращает TSharedPtr<FTopologicalEdge>()
1086       Вызывает NurbsCurves[NeigborIndex]->ExtendTo(FVector(Target, 0.))
1091 Объявляет — TArray<double> NewNodalVector;
1092 Объявляет — TArray<double> NewWeights;
1093 Объявляет — TArray<FVector> NewPoles;
1094 Операция — NurbsMaxDegree++
1095 Вызывает NewNodalVector.Reserve(PoleCount + NurbsMaxDegree)
1096 Вызывает NewPoles.Reserve(PoleCount + NurbsMaxDegree)
1098 Объявляет — bool bIsRational = false;
1099 Перебор — for (const TSharedPtr<FNURBSCurve>& NurbsCurve : NurbsCurves)
1101   Если (!NurbsCurve.IsValid())
1103     Переходит к следующей итерации — continue;
1106   Если (NurbsCurve->IsRational())
1108     Записывает в bIsRational значение true
1109     Выходит из ближайшего цикла или switch — break;
1113 Если (bIsRational)
1115   Вызывает NewWeights.Reserve(PoleCount + NurbsMaxDegree)
1116   Перебор — for (const TSharedPtr<FNURBSCurve>& NurbsCurve : NurbsCurves)
1118     Если (!NurbsCurve.IsValid())
1120       Переходит к следующей итерации — continue;
1123     Если (!NewPoles.IsEmpty())
1125       Вызывает NewPoles.Pop()
1126       Вызывает NewWeights.Pop()
1129     Вызывает NewPoles.Append(NurbsCurve->GetPoles())
1130     Если (NurbsCurve->IsRational())
1132       Вызывает NewWeights.Append(NurbsCurve->GetWeights())
1134     Иначе
1136       Цикл — for (int32 Index = 0; Index < NurbsCurve->GetPoles().Num(); ++Index)
1138         Вызывает NewWeights.Add(1.)
1143 Иначе
1145   Перебор — for (const TSharedPtr<FNURBSCurve>& NurbsCurve : NurbsCurves)
1147     Если (!NurbsCurve.IsValid())
1149       Переходит к следующей итерации — continue;
1152     Если (!NewPoles.IsEmpty())
1154       Вызывает NewPoles.Pop()
1157     Вызывает NewPoles.Append(NurbsCurve->GetPoles())
1161 Перебор — for (const TSharedPtr<FNURBSCurve>& NurbsCurve : NurbsCurves)
1163   Если (!NurbsCurve.IsValid())
1165     Переходит к следующей итерации — continue;
1168   Если (NewNodalVector.IsEmpty())
1170     Вызывает NewNodalVector.Append(NurbsCurve->GetNodalVector())
1172   Иначе
1174     Вызывает NewNodalVector.SetNum(NewNodalVector.Num() - 1)
1175     Вызывает NewNodalVector.Append(NurbsCurve->GetNodalVector().GetData() + NurbsMaxDegree, NurbsCurve->GetNodalVector().Num() - NurbsMaxDegree)
1179 Объявляет — TSharedRef<FNURBSCurve> MergedNURBS = FEntity::MakeShared<FNURBSCurve>(NurbsMaxDegree - 1, NewNodalVector, NewPoles, NewWeights, 2);
1183 Объявляет — TSharedRef<FRestrictionCurve> RestrictionCurve = FEntity::MakeShared<FRestrictionCurve>(CarrierSurface, MergedNURBS);
1185 Объявляет — TSharedPtr<FTopologicalEdge> NewEdge = Make(RestrictionCurve, StartVertex, EndVertex);
1186 Если (!NewEdge.IsValid())
1188   Возвращает TSharedPtr<FTopologicalEdge>()
1191 Объявляет — FTopologicalLoop* Loop = Edges[0].Entity->GetLoop();
1192 Вызывает ensureCADKernel(Loop != nullptr)
1193 Вызывает Loop->ReplaceEdges(Edges, NewEdge)
1195 Перебор — for (const FOrientedEdge& OrientedEdge : Edges)
1197   Вызывает OrientedEdge.Entity->Delete()
1200 Возвращает NewEdge
```

<a id="sym-1275423"></a>

## UE::CADKernel::FTopologicalEdge::ReplaceEdgeVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1203 · function

```
void UE::CADKernel::FTopologicalEdge::ReplaceEdgeVertex(bool bIsStartVertex,TSharedRef<FTopologicalVertex> & NewVertex)
```

AST · строки 1203–1219

```
1205 Вызывает NewVertex->AddConnectedEdge(*this)
1207 Объявляет — TSharedPtr<FTopologicalVertex>& OldVertex = bIsStartVertex ? StartVertex : EndVertex;
1208 Если (OldVertex->GetTwinEntityCount() > 1)
1210   Вызывает OldVertex->Link(*NewVertex)
1213 Вызывает OldVertex->RemoveConnectedEdge(*this)
1216 Вызывает OldVertex->DeleteIfIsolated()
1218 Записывает в OldVertex значение NewVertex
```

<a id="sym-1275424"></a>

## UE::CADKernel::FTopologicalEdge::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1221 · function

```
bool UE::CADKernel::FTopologicalEdge::ExtendTo(bool bIsStartExtremity,const FVector2d & NewExtremityCoordinate,TSharedRef<FTopologicalVertex> & NewVertex)
```

AST · строки 1221–1250

```
1223 Если (bIsStartExtremity ? FMath::IsNearlyEqual(Boundary.Min, Curve->GetBoundary().Min) : FMath::IsNearlyEqual(Boundary.Max, Curve->GetBoundary().Max))
1225   Вызывает Curve->ExtendTo(NewExtremityCoordinate)
1227 Иначе
1229   Объявляет — FVector ProjectedPoint;
1230   Объявляет — double UProjectedPoint = ProjectPoint(NewVertex->GetCoordinates(), ProjectedPoint);
1231   Если (FVector::Distance(ProjectedPoint, NewVertex->GetCoordinates()) > GetTolerance3D())
1233     Возвращает false
1236   Если (bIsStartExtremity)
1238     Записывает в Boundary.Min значение UProjectedPoint
1240   Иначе
1242     Записывает в Boundary.Max значение UProjectedPoint
1246 Вызывает ReplaceEdgeVertex(bIsStartExtremity, NewVertex)
1247 Записывает в Length3D значение -1.
1249 Возвращает true
```

<a id="sym-1275425"></a>

## UE::CADKernel::FTopologicalEdge::ComputeEdge2DProperties

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1252 · function

```
void UE::CADKernel::FTopologicalEdge::ComputeEdge2DProperties(FEdge2DProperties & EdgeCharacteristics)
```

AST · строки 1252–1271

```
1254 Объявляет — const TArray<FVector2d>& Polyline2D = Curve->Polyline.Get2DPoints();
1255 Объявляет — const TArray<FVector>& Polyline3D = Curve->Polyline.GetPoints();
1256 Объявляет — const TArray<double>& Parameters = Curve->Polyline.GetCoordinates();
1258 Объявляет — FDichotomyFinder Finder(Curve->Polyline.GetCoordinates());
1259 Объявляет — int32 StartIndex = Finder.Find(Boundary.Min);
1260 Объявляет — int32 EndIndex = Finder.Find(Boundary.Max);
1262 Цикл — for (int32 Index = StartIndex; Index <= EndIndex; ++Index)
1264   Объявляет — double Slope = ComputeUnorientedSlope(Polyline2D[Index], Polyline2D[Index + 1], 0);
1265   Если (Slope > 2.)
1267     Записывает в Slope значение 4. - Slope
1269   Вызывает EdgeCharacteristics.Add(Slope, FVector::Distance(Polyline3D[Index], Polyline3D[Index + 1]))
```

<a id="sym-1275426"></a>

## UE::CADKernel::FTopologicalEdge::GetTangentAt

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1273 · function

```
FVector UE::CADKernel::FTopologicalEdge::GetTangentAt(const FTopologicalVertex & InVertex)
```

AST · строки 1273–1300

```
1275 Если (&InVertex == StartVertex.Get())
1277   Возвращает Curve->GetTangentAt(Boundary.GetMin())
1279 Иначе
1279   Если (&InVertex == EndVertex.Get())
1281     Объявляет — FVector Tangent = Curve->GetTangentAt(Boundary.GetMax());
1282     Обновляет Tangent операцией *= с -1.
1283     Возвращает Tangent
1285   Иначе
1285     Если (InVertex.GetLink() == StartVertex->GetLink())
1287       Возвращает Curve->GetTangentAt(Boundary.GetMin())
1289     Иначе
1289       Если (InVertex.GetLink() == EndVertex->GetLink())
1291         Объявляет — FVector Tangent = Curve->GetTangentAt(Boundary.GetMax());
1292         Обновляет Tangent операцией *= с -1.
1293         Возвращает Tangent
1295       Иначе
1297         Вызывает ensureCADKernel(false)
1298         Возвращает FVector::ZeroVector
```

<a id="sym-1275427"></a>

## UE::CADKernel::FTopologicalEdge::GetTangent2DAt

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1302 · function

```
FVector2d UE::CADKernel::FTopologicalEdge::GetTangent2DAt(const FTopologicalVertex & InVertex)
```

AST · строки 1302–1329

```
1304 Если (&InVertex == StartVertex.Get())
1306   Возвращает Curve->GetTangent2DAt(Boundary.GetMin())
1308 Иначе
1308   Если (&InVertex == EndVertex.Get())
1310     Объявляет — FVector2d Tangent = Curve->GetTangent2DAt(Boundary.GetMax());
1311     Обновляет Tangent операцией *= с -1.
1312     Возвращает Tangent
1314   Иначе
1314     Если (InVertex.GetLink() == StartVertex->GetLink())
1316       Возвращает Curve->GetTangent2DAt(Boundary.GetMin())
1318     Иначе
1318       Если (InVertex.GetLink() == EndVertex->GetLink())
1320         Объявляет — FVector2d Tangent = Curve->GetTangent2DAt(Boundary.GetMax());
1321         Обновляет Tangent операцией *= с -1.
1322         Возвращает Tangent
1324       Иначе
1326         Вызывает ensureCADKernel(false)
1327         Возвращает FVector2d::ZeroVector
```

<a id="sym-1275428"></a>

## UE::CADKernel::FTopologicalEdge::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1331 · function

```
void UE::CADKernel::FTopologicalEdge::SpawnIdent(FDatabase & Database)
```

AST · строки 1331–1350

```
1333 Если (!FEntity::SetId(Database))
1335   Завершает вызов без значения
1338 Вызывает StartVertex->SpawnIdent(Database)
1339 Вызывает EndVertex->SpawnIdent(Database)
1340 Вызывает Curve->SpawnIdent(Database)
1342 Если (TopologicalLink.IsValid())
1344   Вызывает TopologicalLink->SpawnIdent(Database)
1346 Если (Mesh.IsValid())
1348   Вызывает Mesh->SpawnIdent(Database)
```

<a id="sym-1275429"></a>

## UE::CADKernel::FTopologicalEdge::SplitAt

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1352 · function

```
FTopologicalVertex * UE::CADKernel::FTopologicalEdge::SplitAt(double SplittingCoordinate,const FVector & NewVertexCoordinate,bool bKeepStartVertexConnectivity,TSharedPtr<FTopologicalEdge> & NewEdge)
```

AST · строки 1352–1394

```
1354 Если (GetTwinEntityCount() > 1)
1356   Возвращает nullptr
1359 Объявляет — TSharedRef<FTopologicalVertex> MiddelVertex = FTopologicalVertex::Make(NewVertexCoordinate);
1361 Если (bKeepStartVertexConnectivity)
1363   Объявляет — FLinearBoundary NewEdgeBoundary(SplittingCoordinate, Boundary.Max);
1364   Записывает в NewEdge значение Make(Curve.ToSharedRef(), MiddelVertex, EndVertex.ToSharedRef(), NewEdgeBoundary)
1366 Иначе
1368   Объявляет — FLinearBoundary NewEdgeBoundary(Boundary.Min, SplittingCoordinate);
1369   Записывает в NewEdge значение Make(Curve.ToSharedRef(), StartVertex.ToSharedRef(), MiddelVertex, NewEdgeBoundary)
1371 Если (!NewEdge.IsValid())
1373   Возвращает nullptr
1376 Если (bKeepStartVertexConnectivity)
1378   Вызывает EndVertex->RemoveConnectedEdge(*this)
1379   Записывает в EndVertex значение MiddelVertex
1380   Записывает в Boundary.Max значение SplittingCoordinate
1382 Иначе
1384   Вызывает StartVertex->RemoveConnectedEdge(*this)
1385   Записывает в StartVertex значение MiddelVertex
1386   Записывает в Boundary.Min значение SplittingCoordinate
1388 Вызывает MiddelVertex->AddConnectedEdge(*this)
1390 Вызывает ComputeLength()
1392 Вызывает Loop->SplitEdge(*this, NewEdge, bKeepStartVertexConnectivity)
1393 Возвращает &MiddelVertex.Get()
```

<a id="sym-1275430"></a>

## UE::CADKernel::FTopologicalEdge::IsSharpEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1396 · function

```
bool UE::CADKernel::FTopologicalEdge::IsSharpEdge() const
```

AST · строки 1396–1431

```
1398 Объявляет — double EdgeLength = Length();
1399 Объявляет — double Step = Boundary.Length() / 7;
1400 Объявляет — FSurfacicPolyline Polyline;
1401 Вызывает Polyline.Coordinates.Reserve(5)
1403 Объявляет — double CurrentStep = Step;
1404 Цикл — for (int32 Index = 0; Index < 5; ++Index)
1406   Вызывает Polyline.Coordinates.Add(CurrentStep)
1407   Обновляет CurrentStep операцией += с Step
1410 Записывает в Polyline.bWithNormals значение true
1411 Вызывает Curve->ApproximatePolyline(Polyline)
1413 Объявляет — FTopologicalEdge* TwinEdge = GetFirstTwinEdge();
1414 Объявляет — bool bSameOrientation = IsSameDirection(*TwinEdge);
1415 Объявляет — FSurfacicPolyline TwinPolyline;
1416 Записывает в TwinPolyline.bWithNormals значение true
1417 Вызывает TwinPolyline.Coordinates.Reserve(5)
1418 Вызывает TwinEdge->ProjectTwinEdgePoints(Polyline.Points3D, bSameOrientation, TwinPolyline.Coordinates)
1419 Вызывает TwinEdge->ApproximatePolyline(TwinPolyline)
1421 Объявляет — int32 SharpPointCoount = 0;
1422 Цикл — for (int32 Index = 0; Index < 5; ++Index)
1424   Объявляет — double CosAngle = Polyline.Normals[Index] | TwinPolyline.Normals[Index];
1425   Если (CosAngle < 0.94)
1427     Возвращает true
1430 Возвращает false
```

<a id="sym-1275431"></a>

## UE::CADKernel::FTopologicalEdge::Offset2D

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1433 · function

```
void UE::CADKernel::FTopologicalEdge::Offset2D(const FVector2d & OffsetDirection)
```

Передаёт управление Curve->Offset2D с аргументами OffsetDirection. Сам вызов записан как отдельная инструкция.

AST · строки 1433–1436

```
1435 Вызывает Curve->Offset2D(OffsetDirection)
```

<a id="sym-1275432"></a>

## UE::CADKernel::FTopologicalEdge::IsConnectedTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1438 · function

```
bool UE::CADKernel::FTopologicalEdge::IsConnectedTo(const FTopologicalFace * Face) const
```

AST · строки 1438–1448

```
1440 Перебор — for (FTopologicalEdge* TwinEdge : GetTwinEntities())
1442   Если (TwinEdge->GetFace() == Face)
1444     Возвращает true
1447 Возвращает false
```

<a id="sym-1275433"></a>

## UE::CADKernel::FTopologicalEdge::GetLinkedFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalEdge.cpp, строка 1450 · function

```
TArray<FTopologicalFace * > UE::CADKernel::FTopologicalEdge::GetLinkedFaces() const
```

AST · строки 1450–1462

```
1452 Объявляет — TArray<FTopologicalFace*> NeighborFaces;
1453 Вызывает NeighborFaces.Reserve(GetTwinEntities().Num())
1455 Перебор — for (FTopologicalEdge* TwinEdge : GetTwinEntities())
1457   Объявляет — FTopologicalFace* NeighborFace = TwinEdge->GetFace();
1458   Вызывает NeighborFaces.Add(NeighborFace)
1461 Возвращает MoveTemp(NeighborFaces)
```

<a id="sym-1275434"></a>

## UE::CADKernel::FTopologicalFace::ComputeBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 25 · function

```
void UE::CADKernel::FTopologicalFace::ComputeBoundary() const
```

AST · строки 25–44

```
27 Вызывает Boundary->Init()
28 Объявляет — TArray<TArray<FVector2d>> TmpLoops;
29 Вызывает Get2DLoopSampling(TmpLoops)
31 Перебор — for (const TArray<FVector2d>& Loop : TmpLoops)
33   Перебор — for (const FVector2d& Point : Loop)
35     Вызывает Boundary->ExtendTo(Point)
40 Вызывает CarrierSurface->ExtendBoundaryTo(Boundary)
42 Вызывает Boundary->WidenIfDegenerated()
43 Вызывает Boundary.SetReady()
```

<a id="sym-1275435"></a>

## UE::CADKernel::FTopologicalFace::UpdateBBox

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 50 · function

```
void UE::CADKernel::FTopologicalFace::UpdateBBox(int32 IsoCount,const double ApproximationFactor,FBBoxWithNormal & BBox)
```

AST · строки 50–149

```
52 Объявляет — const double SAG = GetCarrierSurface()->Get3DTolerance() * ApproximationFactor;
54 Объявляет — TArray<TArray<FVector2d>> BoundaryApproximation;
55 Вызывает Get2DLoopSampling(BoundaryApproximation)
57 Объявляет — FPolyline3D Polyline;
58 Объявляет — const FSurface& Surface = GetCarrierSurface().Get();
59 Объявляет — FIsoCurve3DSamplerOnChord Sampler(Surface, SAG, Polyline);
61 Операция — IsoCount++
63 Объявляет — TFunction <void(const EIso)> UpdateBBoxWithIsos = [&](const EIso IsoType) { const FLinearBoundary& Bounds = GetBoundary().Get(IsoType); EIso Other = IsoType == EIso::IsoU ? EIso::IsoV : EIso::IsoU; double Coordinate = Bounds.Min; const double Step = (Bounds.Max - Bounds.Min) / IsoCount; for (int32 iIso = 1; iIso < IsoCount; iIso++) { FPolylineBBox IsoBBox; Coordinate += Step; TArray<double> Intersections; FindLoopIntersectionsWithIso(IsoType, Coordinate, BoundaryApproximation, Intersections); int32 IntersectionCount = Intersections.Num(); if (IntersectionCount < 2) { continue; } FLinearBoundary CurveBounds(Intersections[0], Intersections.Last()); Polyline.Empty(); Sampler.Set(IsoType, Coordinate, CurveBounds); Sampler.Sample(); if (IntersectionCount % 2 != 0) { TArray<FVector> SubPolyline; FLinearBoundary IntersectionBoundary(Intersections[IntersectionCount - 1], CurveBounds.GetMax()); if (Polyline.Size() > 1) { Polyline.UpdateSubPolylineBBox(IntersectionBoundary, IsoBBox); } Intersections.Pop(); IntersectionCount--; } if (IntersectionCount == 0) { continue; } if (IntersectionCount > 1) { for (int32 ISection = 0; ISection < IntersectionCount; ISection += 2) { TArray<FVector> SubPolyline; FLinearBoundary IntersectionBoundary(Intersections[ISection], Intersections[ISection + 1]); Polyline.UpdateSubPolylineBBox(IntersectionBoundary, IsoBBox); } } BBox.Update(IsoBBox, IsoType, Coordinate); } };
126 Вызывает UpdateBBoxWithIsos(EIso::IsoV)
127 Вызывает UpdateBBoxWithIsos(EIso::IsoU)
129 Вызывает BBox.UpdateNormal(*this)
131 Ветка препроцессора — #ifdef DEBUG_GET_BBOX
133   Объявляет — F3DDebugSession _(TEXT("BBox Face"));
135   Объявляет — FAABB AABB(BBox.Min, BBox.Max);
136   Вызывает UE::CADKernel::DisplayAABB(AABB)
138   Цикл — for (int32 Index = 0; Index < 3; ++Index)
140     Вызывает UE::CADKernel::DisplayPoint(BBox.MaxPoints[Index], EVisuProperty::YellowPoint)
141     Вызывает UE::CADKernel::DisplayPoint(BBox.MinPoints[Index], EVisuProperty::YellowPoint)
142     Вызывает UE::CADKernel::DisplaySegment(BBox.MaxPoints[Index], BBox.MaxPoints[Index] + BBox.MaxPointNormals[Index], 0, EVisuProperty::YellowCurve)
143     Вызывает UE::CADKernel::DisplaySegment(BBox.MinPoints[Index], BBox.MinPoints[Index] + BBox.MinPointNormals[Index], 0, EVisuProperty::YellowCurve)
145   Вызывает Wait()
```

<a id="sym-1275436"></a>

## UE::CADKernel::FTopologicalFace::UpdateBBox::__anonb537ee200102

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 64 · function

```
UE::CADKernel::FTopologicalFace::UpdateBBox::__anonb537ee200102(const EIso IsoType)
```

Лямбда AST · строки 64–124

```
63 Захват лямбды — [&]
65 Объявляет — const FLinearBoundary& Bounds = GetBoundary().Get(IsoType);
67 Объявляет — EIso Other = IsoType == EIso::IsoU ? EIso::IsoV : EIso::IsoU;
69 Объявляет — double Coordinate = Bounds.Min;
70 Объявляет — const double Step = (Bounds.Max - Bounds.Min) / IsoCount;
72 Цикл — for (int32 iIso = 1; iIso < IsoCount; iIso++)
74   Объявляет — FPolylineBBox IsoBBox;
76   Обновляет Coordinate операцией += с Step
78   Объявляет — TArray<double> Intersections;
79   Вызывает FindLoopIntersectionsWithIso(IsoType, Coordinate, BoundaryApproximation, Intersections)
80   Объявляет — int32 IntersectionCount = Intersections.Num();
81   Если (IntersectionCount < 2)
83     Переходит к следующей итерации — continue;
86   Объявляет — FLinearBoundary CurveBounds(Intersections[0], Intersections.Last());
88   Вызывает Polyline.Empty()
89   Вызывает Sampler.Set(IsoType, Coordinate, CurveBounds)
90   Вызывает Sampler.Sample()
92   Если (IntersectionCount % 2 != 0)
94     Объявляет — TArray<FVector> SubPolyline;
95     Объявляет — FLinearBoundary IntersectionBoundary(Intersections[IntersectionCount - 1], CurveBounds.GetMax());
97     Если (Polyline.Size() > 1)
99       Вызывает Polyline.UpdateSubPolylineBBox(IntersectionBoundary, IsoBBox)
102     Вызывает Intersections.Pop()
103     Операция — IntersectionCount--
106   Если (IntersectionCount == 0)
108     Переходит к следующей итерации — continue;
111   Если (IntersectionCount > 1)
113     Цикл — for (int32 ISection = 0; ISection < IntersectionCount; ISection += 2)
115       Объявляет — TArray<FVector> SubPolyline;
116       Объявляет — FLinearBoundary IntersectionBoundary(Intersections[ISection], Intersections[ISection + 1]);
118       Вызывает Polyline.UpdateSubPolylineBBox(IntersectionBoundary, IsoBBox)
122   Вызывает BBox.Update(IsoBBox, IsoType, Coordinate)
```

<a id="sym-1275437"></a>

## UE::CADKernel::FTopologicalFace::ApplyNaturalLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 153 · function

```
void UE::CADKernel::FTopologicalFace::ApplyNaturalLoops()
```

AST · строки 153–157

```
155 Объявляет — const FSurfacicBoundary& Boundaries = CarrierSurface->GetBoundary();
156 Вызывает ApplyNaturalLoops(Boundaries)
```

<a id="sym-1275438"></a>

## UE::CADKernel::FTopologicalFace::ApplyNaturalLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 159 · function

```
void UE::CADKernel::FTopologicalFace::ApplyNaturalLoops(const FSurfacicBoundary & Boundaries)
```

AST · строки 159–215

```
161 Вызывает ensureCADKernel(Loops.Num() == 0)
163 Объявляет — TArray<TSharedPtr<FTopologicalEdge>> Edges;
164 Вызывает Edges.Reserve(4)
165 Объявляет — TFunction<void(const FVector&, const FVector&)> BuildEdge = [&](const FVector& StartPoint, const FVector& EndPoint) { double Tolerance3D = CarrierSurface->Get3DTolerance(); TSharedRef<FCurve> Curve2D = FEntity::MakeShared<FSegmentCurve>(StartPoint, EndPoint, 2); TSharedRef<FRestrictionCurve> Curve3D = FEntity::MakeShared<FRestrictionCurve>(CarrierSurface.ToSharedRef(), Curve2D); TSharedPtr<FTopologicalEdge> Edge = FTopologicalEdge::Make(Curve3D); if (!Edge.IsValid()) { return; } Edges.Add(Edge); };
178 Объявляет — FVector StartPoint;
179 Объявляет — FVector EndPoint;
182 Вызывает StartPoint.Set(Boundaries[EIso::IsoU].Min, Boundaries[EIso::IsoV].Min, 0.)
183 Вызывает EndPoint.Set(Boundaries[EIso::IsoU].Max, Boundaries[EIso::IsoV].Min, 0.)
184 Вызывает BuildEdge(StartPoint, EndPoint)
186 Вызывает StartPoint.Set(Boundaries[EIso::IsoU].Max, Boundaries[EIso::IsoV].Min, 0.)
187 Вызывает EndPoint.Set(Boundaries[EIso::IsoU].Max, Boundaries[EIso::IsoV].Max, 0.)
188 Вызывает BuildEdge(StartPoint, EndPoint)
190 Вызывает StartPoint.Set(Boundaries[EIso::IsoU].Max, Boundaries[EIso::IsoV].Max, 0.)
191 Вызывает EndPoint.Set(Boundaries[EIso::IsoU].Min, Boundaries[EIso::IsoV].Max, 0.)
192 Вызывает BuildEdge(StartPoint, EndPoint)
194 Вызывает StartPoint.Set(Boundaries[EIso::IsoU].Min, Boundaries[EIso::IsoV].Max, 0.)
195 Вызывает EndPoint.Set(Boundaries[EIso::IsoU].Min, Boundaries[EIso::IsoV].Min, 0.)
196 Вызывает BuildEdge(StartPoint, EndPoint)
197 Если (Edges.IsEmpty())
199   Завершает вызов без значения
202 Объявляет — TSharedPtr<FTopologicalEdge> PreviousEdge = Edges.Last();
203 Перебор — for (TSharedPtr<FTopologicalEdge>& Edge : Edges)
205   Вызывает PreviousEdge->GetEndVertex()->Link(*Edge->GetStartVertex())
206   Записывает в PreviousEdge значение Edge
209 Объявляет — TArray<EOrientation> Orientations;
210 Вызывает Orientations.Init(EOrientation::Front, Edges.Num())
212 Объявляет — const bool bIsExternalLoop = true;
213 Объявляет — TSharedPtr<FTopologicalLoop> Loop = FTopologicalLoop::Make(Edges, Orientations, bIsExternalLoop, CarrierSurface->Get3DTolerance());
214 Вызывает AddLoop(Loop)
```

<a id="sym-1275439"></a>

## UE::CADKernel::FTopologicalFace::ApplyNaturalLoops::__anonb537ee200202

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 166 · function

```
UE::CADKernel::FTopologicalFace::ApplyNaturalLoops::__anonb537ee200202(const FVector& StartPoint, const FVector& EndPoint)
```

Лямбда AST · строки 166–176

```
165 Захват лямбды — [&]
167 Объявляет — double Tolerance3D = CarrierSurface->Get3DTolerance();
168 Объявляет — TSharedRef<FCurve> Curve2D = FEntity::MakeShared<FSegmentCurve>(StartPoint, EndPoint, 2);
169 Объявляет — TSharedRef<FRestrictionCurve> Curve3D = FEntity::MakeShared<FRestrictionCurve>(CarrierSurface.ToSharedRef(), Curve2D);
170 Объявляет — TSharedPtr<FTopologicalEdge> Edge = FTopologicalEdge::Make(Curve3D);
171 Если (!Edge.IsValid())
173   Завершает вызов без значения
175 Вызывает Edges.Add(Edge)
```

<a id="sym-1275440"></a>

## UE::CADKernel::FTopologicalFace::AddLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 217 · function

```
void UE::CADKernel::FTopologicalFace::AddLoops(const TArray<TSharedPtr<FTopologicalLoop>> & InLoops,int32 & DoubtfulLoopOrientationCount)
```

AST · строки 217–231

```
219 Перебор — for (TSharedPtr<FTopologicalLoop> Loop : InLoops)
221   Если (Loop)
223     Вызывает AddLoop(Loop)
225     Если (!Loop->Orient())
227       Операция — DoubtfulLoopOrientationCount++
```

<a id="sym-1275441"></a>

## UE::CADKernel::FTopologicalFace::RemoveLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 233 · function

```
void UE::CADKernel::FTopologicalFace::RemoveLoop(const TSharedPtr<FTopologicalLoop> & Loop)
```

AST · строки 233–246

```
235 Объявляет — const int32 Index = Loops.Find(Loop);
236 Если (Index != INDEX_NONE)
238   Вызывает Loop->ResetSurface()
239   Вызывает Loops.RemoveAt(Index, EAllowShrinking::No)
242 Если (Loops.Num() == 0)
244   Вызывает Delete()
```

<a id="sym-1275442"></a>

## UE::CADKernel::FTopologicalFace::Disjoin

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 248 · function

```
void UE::CADKernel::FTopologicalFace::Disjoin(TArray<FTopologicalEdge * > * NewBorderEdges)
```

AST · строки 248–272

```
250 Если (NewBorderEdges)
252   Вызывает NewBorderEdges->Reserve(NewBorderEdges->Num() + EdgeCount())
255 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
257   Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
259     Объявляет — FTopologicalEdge* Edge = OrientedEdge.Entity.Get();
260     Объявляет — const TArray<FTopologicalEdge*> Twins = Edge->GetTwinEntities();
261     Перебор — for (FTopologicalEdge* TwinEdge : Twins)
263       Если (NewBorderEdges && TwinEdge != Edge && TwinEdge->GetFace() != this)
265         Вызывает NewBorderEdges->Add(TwinEdge)
268     Вызывает Edge->Disjoin()
269     Вызывает Edge->SetMarker1()
```

<a id="sym-1275443"></a>

## UE::CADKernel::FTopologicalFace::HasSameBoundariesAs

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 274 · function

```
bool UE::CADKernel::FTopologicalFace::HasSameBoundariesAs(const FTopologicalFace * OtherFace) const
```

AST · строки 274–288

```
276 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
278   Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
280     Объявляет — const FTopologicalEdge& Edge = *OrientedEdge.Entity;
281     Если (!Edge.IsDegenerated() && !Edge.IsBorder() && !Edge.IsConnectedTo(OtherFace))
283       Возвращает false
287 Возвращает true
```

<a id="sym-1275444"></a>

## UE::CADKernel::FTopologicalFace::IsADuplicatedFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 290 · function

```
bool UE::CADKernel::FTopologicalFace::IsADuplicatedFace() const
```

AST · строки 290–325

```
292 Если (!GetLoops().Num())
294   Возвращает false
299 Объявляет — TArray<FTopologicalFace*> AdjacentFaces;
300 Объявляет — const TSharedPtr<FTopologicalLoop>& Loop = GetLoops()[0];
301 Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
303   Объявляет — const FTopologicalEdge& Edge = *OrientedEdge.Entity;
304   Если (!Edge.IsDegenerated() && !Edge.IsBorder())
306     Записывает в AdjacentFaces значение Edge.GetLinkedFaces()
307     Выходит из ближайшего цикла или switch — break;
311 Перебор — for (FTopologicalFace* AdjacentFace : AdjacentFaces)
313   Если (AdjacentFace == this)
315     Переходит к следующей итерации — continue;
318   Если (HasSameBoundariesAs(AdjacentFace))
320     Возвращает true
324 Возвращает false
```

<a id="sym-1275445"></a>

## UE::CADKernel::FTopologicalFace::IsANonManifoldFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 328 · function

```
bool UE::CADKernel::FTopologicalFace::IsANonManifoldFace() const
```

AST · строки 328–341

```
330 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
332   Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
334     Если (Edge.Entity->GetTwinEntityCount() > 2)
336       Возвращает true
340 Возвращает false
```

<a id="sym-1275446"></a>

## UE::CADKernel::FTopologicalFace::DeleteNonmanifoldLink

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 343 · function

```
void UE::CADKernel::FTopologicalFace::DeleteNonmanifoldLink()
```

AST · строки 343–355

```
345 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
347   Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
349     Если (Edge.Entity->GetTwinEntityCount() > 2)
351       Вызывает Edge.Entity->UnlinkTwinEntities()
```

<a id="sym-1275447"></a>

## UE::CADKernel::FTopologicalFace::IsABorderFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 357 · function

```
bool UE::CADKernel::FTopologicalFace::IsABorderFace() const
```

AST · строки 357–370

```
359 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
361   Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
363     Если (Edge.Entity->GetTwinEntityCount() == 1)
365       Возвращает true
369 Возвращает false
```

<a id="sym-1275448"></a>

## UE::CADKernel::FTopologicalFace::IsAFullyNonManifoldFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 372 · function

```
bool UE::CADKernel::FTopologicalFace::IsAFullyNonManifoldFace() const
```

AST · строки 372–385

```
374 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
376   Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
378     Если (!Edge.Entity->IsDegenerated() && Edge.Entity->GetTwinEntityCount() < 3)
380       Возвращает false
384 Возвращает true
```

<a id="sym-1275449"></a>

## UE::CADKernel::FTopologicalFace::GetLinkedEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 387 · function

```
const FTopologicalEdge * UE::CADKernel::FTopologicalFace::GetLinkedEdge(const FTopologicalEdge & LinkedEdge) const
```

AST · строки 387–398

```
389 Перебор — for (FTopologicalEdge* TwinEdge : LinkedEdge.GetTwinEntities())
391   Если (&*TwinEdge->GetFace() == this)
393     Возвращает TwinEdge
397 Возвращает nullptr
```

<a id="sym-1275450"></a>

## UE::CADKernel::FTopologicalFace::FillTopologyReport

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 401 · function

```
void UE::CADKernel::FTopologicalFace::FillTopologyReport(FTopologyReport & Report) const
```

AST · строки 401–412

```
403 Вызывает Report.Add(this)
405 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
407   Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
409     Вызывает Report.Add(Edge.Entity.Get())
```

<a id="sym-1275451"></a>

## UE::CADKernel::FTopologicalFace::GetEdgeIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 415 · function

```
void UE::CADKernel::FTopologicalFace::GetEdgeIndex(const FTopologicalEdge & Edge,int32 & OutBoundaryIndex,int32 & OutEdgeIndex) const
```

AST · строки 415–427

```
417 Записывает в OutEdgeIndex значение INDEX_NONE
418 Цикл — for (OutBoundaryIndex = 0; OutBoundaryIndex < Loops.Num(); ++OutBoundaryIndex)
420   Объявляет — TSharedPtr<FTopologicalLoop> Loop = Loops[OutBoundaryIndex];
421   Если ((OutEdgeIndex = Loop->GetEdgeIndex(Edge)) >= 0)
423     Завершает вызов без значения
426 Записывает в OutBoundaryIndex значение INDEX_NONE
```

<a id="sym-1275452"></a>

## UE::CADKernel::FTopologicalFace::Get2DLoopSampling

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 429 · function

```
const void UE::CADKernel::FTopologicalFace::Get2DLoopSampling(TArray<TArray<FVector2d>> & LoopSamplings) const
```

AST · строки 429–438

```
431 Вызывает LoopSamplings.Empty(GetLoops().Num())
433 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
435   Объявляет — TArray<FVector2d>& LoopSampling2D = LoopSamplings.Emplace_GetRef();
436   Вызывает Loop->Get2DSampling(LoopSampling2D)
```

<a id="sym-1275453"></a>

## UE::CADKernel::FTopologicalFace::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 440 · function

```
void UE::CADKernel::FTopologicalFace::SpawnIdent(FDatabase & Database)
```

AST · строки 440–453

```
442 Если (!FEntity::SetId(Database))
444   Завершает вызов без значения
447 Вызывает SpawnIdentOnEntities(Loops, Database)
448 Вызывает CarrierSurface->SpawnIdent(Database)
449 Если (Mesh.IsValid())
451   Вызывает Mesh->SpawnIdent(Database)
```

<a id="sym-1275454"></a>

## UE::CADKernel::FTopologicalFace::GetOrCreateMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 455 · function

```
FFaceMesh & UE::CADKernel::FTopologicalFace::GetOrCreateMesh(FModelMesh & MeshModel)
```

Границы Ctags · строки 455–462

```
457 Если (!Mesh.IsValid())
459   Записывает в Mesh значение FEntity::MakeShared<FFaceMesh>(MeshModel, *this)
461 Возвращает *Mesh
```

<a id="sym-1275455"></a>

## UE::CADKernel::FTopologicalFace::InitDeltaUs

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 466 · function

```
void UE::CADKernel::FTopologicalFace::InitDeltaUs()
```

AST · строки 466–473

```
468 Вызывает CrossingPointDeltaMins[EIso::IsoU].Init(DOUBLE_SMALL_NUMBER, CrossingCoordinates[EIso::IsoU].Num() - 1)
469 Вызывает CrossingPointDeltaMaxs[EIso::IsoU].Init(HUGE_VALUE, CrossingCoordinates[EIso::IsoU].Num() - 1)
471 Вызывает CrossingPointDeltaMins[EIso::IsoV].Init(DOUBLE_SMALL_NUMBER, CrossingCoordinates[EIso::IsoV].Num() - 1)
472 Вызывает CrossingPointDeltaMaxs[EIso::IsoV].Init(HUGE_VALUE, CrossingCoordinates[EIso::IsoV].Num() - 1)
```

<a id="sym-1275456"></a>

## UE::CADKernel::FTopologicalFace::ComputeCriteriaGridSampling

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 475 · function

```
bool UE::CADKernel::FTopologicalFace::ComputeCriteriaGridSampling()
```

AST · строки 475–490

```
477 Объявляет — const FSurfacicBoundary& FaceBoundaries = GetBoundary();
478 Вызывает CarrierSurface->Presample(FaceBoundaries, CrossingCoordinates)
480 Объявляет — constexpr int32 MaxGrid = 1000000;
481 Если (CrossingCoordinates[EIso::IsoU].Num() * CrossingCoordinates[EIso::IsoV].Num() > MaxGrid)
485   Вызывает Remove()
486   Возвращает false
489 Возвращает true
```

<a id="sym-1275457"></a>

## UE::CADKernel::FTopologicalFace::ApplyCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 492 · function

```
void UE::CADKernel::FTopologicalFace::ApplyCriteria(const TArray<TSharedPtr<FCriterion>> & Criteria,const FCriteriaGrid & Grid)
```

AST · строки 492–569

```
494 Объявляет — TArray<double>& DeltaUMaxArray = CrossingPointDeltaMaxs[EIso::IsoU];
495 Объявляет — TArray<double>& DeltaUMinArray = CrossingPointDeltaMins[EIso::IsoU];
496 Объявляет — TArray<double>& DeltaVMaxArray = CrossingPointDeltaMaxs[EIso::IsoV];
497 Объявляет — TArray<double>& DeltaVMinArray = CrossingPointDeltaMins[EIso::IsoV];
498 Объявляет — FSurfaceCurvature& SurfaceCurvature = GetCurvatures();
500 Объявляет — double ElementLengthMin = DOUBLE_BIG_NUMBER;
502 Объявляет — TFunction<void(const double, const double, const double)> ElementLength = [&](const double CoordNextMinusCoord, const double Length, const double DeltaMax) { if (CoordNextMinusCoord < DOUBLE_SMALL_NUMBER) { return; } const double ElemLength = Length * DeltaMax / CoordNextMinusCoord; if (ElementLengthMin > ElemLength) { ElementLengthMin = ElemLength; } };
515 Цикл — for (int32 IndexV = 0; IndexV < CrossingCoordinates[EIso::IsoV].Num() - 1; ++IndexV)
517   Цикл — for (int32 IndexU = 0; IndexU < CrossingCoordinates[EIso::IsoU].Num() - 1; ++IndexU)
519     Объявляет — const FVector& Point_U0_V0 = Grid.GetPoint(IndexU, IndexV);
520     Объявляет — const FVector& Point_U1_V1 = Grid.GetPoint(IndexU + 1, IndexV + 1);
521     Объявляет — const FVector& Point_Um_V0 = Grid.GetIntermediateU(IndexU, IndexV);
522     Объявляет — const FVector& Point_Um_V1 = Grid.GetIntermediateU(IndexU, IndexV + 1);
523     Объявляет — const FVector& Point_U0_Vm = Grid.GetIntermediateV(IndexU, IndexV);
524     Объявляет — const FVector& Point_U1_Vm = Grid.GetIntermediateV(IndexU + 1, IndexV);
525     Объявляет — const FVector& Point_Um_Vm = Grid.GetIntermediateUV(IndexU, IndexV);
528     Объявляет — double LengthU;
529     Объявляет — const double SagU = FCriterion::EvaluateSag(Point_U0_Vm, Point_U1_Vm, Point_Um_Vm, LengthU);
530     Объявляет — double LengthV;
531     Объявляет — const double SagV = FCriterion::EvaluateSag(Point_Um_V0, Point_Um_V1, Point_Um_Vm, LengthV);
532     Объявляет — double LengthUV;
533     Объявляет — const double SagUV = FCriterion::EvaluateSag(Point_U0_V0, Point_U1_V1, Point_Um_Vm, LengthUV);
535     Объявляет — double& DeltaUMin = DeltaUMinArray[IndexU];
536     Объявляет — double& DeltaUMax = DeltaUMaxArray[IndexU];
537     Объявляет — double& DeltaVMin = DeltaVMinArray[IndexV];
538     Объявляет — double& DeltaVMax = DeltaVMaxArray[IndexV];
540     Объявляет — const double UNextMinusU = CrossingCoordinates[EIso::IsoU][IndexU + 1] - CrossingCoordinates[EIso::IsoU][IndexU];
541     Объявляет — const double VNextMinusV = CrossingCoordinates[EIso::IsoV][IndexV + 1] - CrossingCoordinates[EIso::IsoV][IndexV];
543     Перебор — for (const TSharedPtr<FCriterion>& Criterion : Criteria)
545       Вызывает Criterion->UpdateDelta(UNextMinusU, SagU, SagUV, SagV, LengthU, LengthUV, DeltaUMax, DeltaUMin, SurfaceCurvature[EIso::IsoU])
546       Вызывает Criterion->UpdateDelta(VNextMinusV, SagV, SagUV, SagU, LengthV, LengthUV, DeltaVMax, DeltaVMin, SurfaceCurvature[EIso::IsoV])
549     Вызывает ElementLength(UNextMinusU, LengthU, DeltaUMax)
550     Вызывает ElementLength(VNextMinusV, LengthV, DeltaVMax)
555 Объявляет — TFunction<void(TArray<double>&)> SmoothExtremities = [](TArray<double>& DeltaMaxArray) { if (DeltaMaxArray.Num() > 2) { DeltaMaxArray[0] = (DeltaMaxArray[0] + DeltaMaxArray[1] * 2) * AThird; DeltaMaxArray.Last() = (DeltaMaxArray.Last() + DeltaMaxArray[DeltaMaxArray.Num() - 2] * 2) * AThird; } };
564 Вызывает SmoothExtremities(DeltaUMaxArray)
565 Вызывает SmoothExtremities(DeltaVMaxArray)
567 Вызывает SetEstimatedMinimalElementLength(ElementLengthMin)
568 Вызывает SetApplyCriteriaMarker()
```

<a id="sym-1275458"></a>

## UE::CADKernel::FTopologicalFace::ApplyCriteria::__anonb537ee200302

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 503 · function

```
UE::CADKernel::FTopologicalFace::ApplyCriteria::__anonb537ee200302(const double CoordNextMinusCoord, const double Length, const double DeltaMax)
```

Лямбда AST · строки 503–513

```
502 Захват лямбды — [&]
504 Если (CoordNextMinusCoord < DOUBLE_SMALL_NUMBER)
506   Завершает вызов без значения
508 Объявляет — const double ElemLength = Length * DeltaMax / CoordNextMinusCoord;
509 Если (ElementLengthMin > ElemLength)
511   Записывает в ElementLengthMin значение ElemLength
```

<a id="sym-1275459"></a>

## UE::CADKernel::FTopologicalFace::ApplyCriteria::__anonb537ee200402

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 556 · function

```
UE::CADKernel::FTopologicalFace::ApplyCriteria::__anonb537ee200402(TArray<double>& DeltaMaxArray)
```

Лямбда AST · строки 556–562

```
555 Захват лямбды — []
557 Если (DeltaMaxArray.Num() > 2)
559   Записывает в DeltaMaxArray[0] значение (DeltaMaxArray[0] + DeltaMaxArray[1] * 2) * AThird
560   Записывает в DeltaMaxArray.Last() значение (DeltaMaxArray.Last() + DeltaMaxArray[DeltaMaxArray.Num() - 2] * 2) * AThird
```

<a id="sym-1275460"></a>

## UE::CADKernel::FTopologicalFace::GetQuadCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 574 · function

```
double UE::CADKernel::FTopologicalFace::GetQuadCriteria()
```

AST · строки 574–581

```
576 Если (GetQuadType() == EQuadType::Unset)
578   Возвращает 0
580 Возвращает QuadCriteria
```

<a id="sym-1275461"></a>

## UE::CADKernel::FTopologicalFace::ComputeQuadCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 583 · function

```
void UE::CADKernel::FTopologicalFace::ComputeQuadCriteria()
```

AST · строки 583–589

```
585 Если (GetQuadType() != EQuadType::Unset)
587   Записывает в QuadCriteria значение FMath::Max(Curvatures[EIso::IsoU].Max, Curvatures[EIso::IsoU].Max)
```

<a id="sym-1275462"></a>

## UE::CADKernel::FTopologicalFace::ComputeSurfaceSideProperties

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 591 · function

```
void UE::CADKernel::FTopologicalFace::ComputeSurfaceSideProperties()
```

AST · строки 591–624

```
593 Объявляет — TFunction<double(const int32)> GetSideLength = [&](const int32 SideIndex) { TSharedPtr<FTopologicalLoop> Loop = GetLoops()[0]; double Length = 0; int32 NextSideIndex = SideIndex + 1; if (NextSideIndex == GetStartSideIndices().Num()) { NextSideIndex = 0; } int32 EndIndex = GetStartSideIndices()[NextSideIndex]; for (int32 Index = GetStartSideIndices()[SideIndex]; Index != EndIndex;) { Length += Loop->GetEdge(Index)->Length(); if (++Index == Loop->EdgeCount()) { Index = 0; } } return Length; };
615 Вызывает Loops[0]->FindSurfaceCorners(SurfaceCorners, StartSideIndices)
616 Вызывает Loops[0]->ComputeBoundaryProperties(StartSideIndices, SideProperties)
618 Записывает в LoopLength значение 0
619 Цикл — for (int32 Index = 0; Index < SurfaceCorners.Num(); ++Index)
621   Записывает в SideProperties[Index].Length3D значение GetSideLength(Index)
622   Обновляет LoopLength операцией += с SideProperties[Index].Length3D
```

<a id="sym-1275463"></a>

## UE::CADKernel::FTopologicalFace::ComputeSurfaceSideProperties::__anonb537ee200502

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 594 · function

```
UE::CADKernel::FTopologicalFace::ComputeSurfaceSideProperties::__anonb537ee200502(const int32 SideIndex)
```

Лямбда AST · строки 594–613

```
593 Захват лямбды — [&]
595 Объявляет — TSharedPtr<FTopologicalLoop> Loop = GetLoops()[0];
597 Объявляет — double Length = 0;
598 Объявляет — int32 NextSideIndex = SideIndex + 1;
599 Если (NextSideIndex == GetStartSideIndices().Num())
601   Записывает в NextSideIndex значение 0
603 Объявляет — int32 EndIndex = GetStartSideIndices()[NextSideIndex];
604 Цикл — for (int32 Index = GetStartSideIndices()[SideIndex]; Index != EndIndex;)
606   Обновляет Length операцией += с Loop->GetEdge(Index)->Length()
607   Если (++Index == Loop->EdgeCount())
609     Записывает в Index значение 0
612 Возвращает Length
```

<a id="sym-1275464"></a>

## UE::CADKernel::FTopologicalFace::DefineSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 626 · function

```
void UE::CADKernel::FTopologicalFace::DefineSurfaceType()
```

AST · строки 626–742

```
628 Если (!CarrierSurface.IsValid())
630   Завершает вызов без значения
633 Объявляет — const double Tolerance3D = CarrierSurface->Get3DTolerance();
634 Объявляет — const double GeometricTolerance = 20.0 * Tolerance3D;
636 Выбор ветви — switch (SurfaceCorners.Num())
638   Ветка 3
639     Записывает в QuadType значение EQuadType::Triangular
640     Выходит из ближайшего цикла или switch — break;
642   Ветка 4
643     Записывает в QuadType значение EQuadType::Other
644     Цикл — for (int32 Index = 0; Index < 4; ++Index)
647       Если (SideProperties[Index].IsoType == EIso::UndefinedIso)
649         Объявляет — TSharedPtr<FTopologicalEdge> Edge = Loops[0]->GetEdge(StartSideIndices[Index]);
650         Объявляет — int32 NeighborsNum = Edge->GetTwinEntityCount();
652         Если (NeighborsNum != 2)
654           Завершает вызов без значения
658         Объявляет — int32 OppositIndex = (Index + 2) % 4;
659         Записывает в SideProperties[Index].IsoType значение SideProperties[OppositIndex].IsoType
660         Если (SideProperties[Index].IsoType == EIso::UndefinedIso)
662           Объявляет — int32 AdjacentIndex = (Index + 1) % 4;
663           Если (SideProperties[AdjacentIndex].IsoType != EIso::UndefinedIso)
665             Записывает в SideProperties[Index].IsoType значение (SideProperties[AdjacentIndex].IsoType == EIso::IsoU) ? EIso::IsoV : EIso::IsoU
670         Объявляет — FTopologicalFace* Neighbor = nullptr;
672         Перебор — for(FTopologicalEdge* NeighborEdge : Edge->GetTwinEntities() )
674           Если (NeighborEdge == Edge.Get())
676             Переходит к следующей итерации — continue;
678           Записывает в Neighbor значение Edge->GetFace()
683         Если (Neighbor == nullptr || Neighbor->SurfaceCorners.Num() == 0)
685           Завершает вызов без значения
688         Объявляет — FTopologicalEdge* TwinEdge = Edge->GetFirstTwinEdge();
689         Если (!TwinEdge)
691           Завершает вызов без значения
694         Объявляет — int32 SideIndex = Neighbor->GetSideIndex(*TwinEdge);
695         Если (SideIndex < 0)
697           Завершает вызов без значения
700         Объявляет — const FEdge2DProperties& Property = Neighbor->GetSideProperty(SideIndex);
701         Если (Property.IsoType == EIso::UndefinedIso)
703           Завершает вызов без значения
706         Объявляет — double SideLength = SideProperties[Index].Length3D;
707         Объявляет — double OtherSideLength = Property.Length3D;
709         Если (FMath::Abs(SideLength - OtherSideLength) < GeometricTolerance)
711           Объявляет — int32 OppositIndex = (Index + 2) % 4;
712           Если (SideProperties[OppositIndex].IsoType == EIso::UndefinedIso)
714             Если (Index < 2)
716               Если (SideProperties[!Index].IsoType == EIso::IsoU)
718                 Записывает в SideProperties[Index].IsoType значение EIso::IsoV
720               Иначе
722                 Записывает в SideProperties[Index].IsoType значение EIso::IsoU
725             Завершает вызов без значения
727           Записывает в SideProperties[Index].IsoType значение SideProperties[OppositIndex].IsoType
732     Если ((SideProperties[0].IsoType != EIso::UndefinedIso) && (SideProperties[1].IsoType != EIso::UndefinedIso) && (SideProperties[0].IsoType == SideProperties[2].IsoType) && (SideProperties[1].IsoType == SideProperties[3].IsoType))
734       Записывает в QuadType значение EQuadType::Quadrangular
736     Выходит из ближайшего цикла или switch — break;
738   Ветка default
739     Записывает в QuadType значение EQuadType::Other
740     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1275465"></a>

## UE::CADKernel::FTopologicalFace::GetExternalLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 744 · function

```
const TSharedPtr<FTopologicalLoop> UE::CADKernel::FTopologicalFace::GetExternalLoop() const
```

AST · строки 744–754

```
746 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : GetLoops())
748   Если (Loop->IsExternal())
750     Возвращает Loop
753 Возвращает TSharedPtr<FTopologicalLoop>()
```

<a id="sym-1275466"></a>

## UE::CADKernel::FFaceSubset::SetMainShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 756 · function

```
void UE::CADKernel::FFaceSubset::SetMainShell(TMap<FTopologicalShapeEntity *,int32> & ShellToFaceCount)
```

AST · строки 756–779

```
758 Если (ShellToFaceCount.Num() == 0)
760   Завершает вызов без значения
763 Объявляет — int32 MaxFaceCount = 0;
764 Объявляет — FTopologicalShapeEntity* CandidateShell = nullptr;
766 Перебор — for (TPair<FTopologicalShapeEntity*, int32>& Pair : ShellToFaceCount)
768   Если (Pair.Value > MaxFaceCount)
770     Записывает в MaxFaceCount значение Pair.Value
771     Записывает в CandidateShell значение Pair.Key
775 Если ((CandidateShell != nullptr) && ((CandidateShell->FaceCount() / 2 + 1) < MaxFaceCount))
777   Записывает в MainShell значение CandidateShell
```

<a id="sym-1275467"></a>

## UE::CADKernel::FFaceSubset::SetMainBody

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 781 · function

```
void UE::CADKernel::FFaceSubset::SetMainBody(TMap<FTopologicalShapeEntity *,int32> & BodyToFaceCount)
```

AST · строки 781–804

```
783 Если (BodyToFaceCount.Num() == 0)
785   Завершает вызов без значения
788 Объявляет — FTopologicalShapeEntity* CandidateBody = nullptr;
789 Объявляет — int32 MaxFaceCount = 0;
790 Перебор — for (TPair<FTopologicalShapeEntity*, int32>& Pair : BodyToFaceCount)
792   Если (Pair.Value > MaxFaceCount)
794     Записывает в MaxFaceCount значение Pair.Value
795     Записывает в CandidateBody значение Pair.Key
800 Если ((CandidateBody != nullptr) && ((Faces.Num() / 2) <= MaxFaceCount))
802   Записывает в MainBody значение CandidateBody
```

<a id="sym-1275468"></a>

## UE::CADKernel::FFaceSubset::SetMainName

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 806 · function

```
void UE::CADKernel::FFaceSubset::SetMainName(TMap<FString,int32> & NameToFaceCount)
```

AST · строки 806–822

```
808 Если (NameToFaceCount.Num() == 0)
810   Завершает вызов без значения
813 Объявляет — int32 MaxInstance = Faces.Num() / 3;
814 Перебор — for (TPair<FString, int32>& Pair : NameToFaceCount)
816   Если (Pair.Value > MaxInstance)
818     Записывает в MaxInstance значение Pair.Value
819     Записывает в MainName значение Pair.Key
```

<a id="sym-1275469"></a>

## UE::CADKernel::FFaceSubset::SetMainColor

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 824 · function

```
void UE::CADKernel::FFaceSubset::SetMainColor(TMap<uint32,int32> & ColorToFaceCount)
```

AST · строки 824–835

```
826 Объявляет — int32 MaxInstance = 0;
827 Перебор — for (TPair<uint32, int32>& Pair : ColorToFaceCount)
829   Если (Pair.Value > MaxInstance)
831     Записывает в MaxInstance значение Pair.Value
832     Записывает в MainColor значение Pair.Key
```

<a id="sym-1275470"></a>

## UE::CADKernel::FFaceSubset::SetMainMaterial

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFace.cpp, строка 837 · function

```
void UE::CADKernel::FFaceSubset::SetMainMaterial(TMap<uint32,int32> & MaterialToFaceCount)
```

AST · строки 837–848

```
839 Объявляет — int32 MaxInstance = 0;
840 Перебор — for (TPair<uint32, int32>& Pair : MaterialToFaceCount)
842   Если (Pair.Value > MaxInstance)
844     Записывает в MaxInstance значение Pair.Value
845     Записывает в MainColor значение Pair.Key
```

<a id="sym-1275471"></a>

## UE::CADKernel::TopologicalFaceUtilities::IsPlanar

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 17 · function

```
bool UE::CADKernel::TopologicalFaceUtilities::IsPlanar(const UE::CADKernel::FTopologicalFace & Face)
```

AST · строки 17–53

```
19 Объявляет — using namespace UE::CADKernel;
21 Объявляет — bool bIsPlanar = true;
23 Если (SurfaceUtilities::IsPlanar(*Face.GetCarrierSurface()))
25   Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
27     Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
29       Если (CurveUtilities::GetDegree(*Edge.Entity->GetCurve()) == 1)
31         Если (!Edge.Entity->GetTwinEdge())
33           Переходит к следующей итерации — continue;
35         Иначе
35           Если (CurveUtilities::GetDegree(*Edge.Entity->GetTwinEdge()->GetCurve()) == 1)
37             Переходит к следующей итерации — continue;
41       Записывает в bIsPlanar значение false
42       Выходит из ближайшего цикла или switch — break;
45     Если (!bIsPlanar)
47       Возвращает bIsPlanar
52 Возвращает bIsPlanar
```

<a id="sym-1275472"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 55 · function

```
TArray<FVector2d> UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline(const UE::CADKernel::FTopologicalEdge & Edge)
```

AST · строки 55–134

```
57 Объявляет — using namespace UE::CADKernel;
59 Объявляет — const FLinearBoundary& EdgeBounds = Edge.GetBoundary();
60 Объявляет — const TArray<double>& PolyCoords = Edge.GetCurve()->GetPolyline().GetCoordinates();
61 Объявляет — const TArray<FVector2d>& PolyPoints = Edge.GetCurve()->GetPolyline().Get2DPoints();
62 Объявляет — const FLinearBoundary PolyBounds(PolyCoords[0] - UE_DOUBLE_SMALL_NUMBER, PolyCoords.Last() + UE_DOUBLE_SMALL_NUMBER);
64 Вызывает ensureCADKernel(PolyPoints.Num() > 1)
66 Объявляет — TArray<FVector2d> PointsOut;
67 Вызывает PointsOut.Reserve(PolyPoints.Num())
70 Если (FMath::IsNearlyEqual(EdgeBounds.Min, PolyCoords[0]) && FMath::IsNearlyEqual(EdgeBounds.Max, PolyCoords.Last()))
73   Перебор — for (const FVector2d& Point : PolyPoints)
75     Вызывает PointsOut.Emplace(Point.X, Point.Y)
78 Иначе
80   Объявляет — TFunction<void(const double&)> InsertPoint = [&](const double& Value) -> void { if (Value < PolyBounds.Min) { const double Ratio = (Value - PolyCoords[0]) / (PolyCoords[1] - PolyCoords[0]); const FVector2d Point = PolyPoints[0] + (PolyPoints[1] - PolyPoints[0]) * Ratio; PointsOut.Emplace(Point.X, Point.Y); } else if (Value > PolyBounds.Max) { const int32 LastIndex = PolyCoords.Num() - 1; const double Ratio = (Value - PolyCoords[LastIndex]) / (PolyCoords[LastIndex] - PolyCoords[LastIndex - 1]); const FVector2d Point = PolyPoints[LastIndex] + (PolyPoints[LastIndex] - PolyPoints[LastIndex - 1]) * Ratio; PointsOut.Emplace(Point.X, Point.Y); } else { int32 Index = Algo::LowerBound(PolyCoords, Value); if (FMath::IsNearlyEqual(Value, PolyCoords[Index])) { const FVector2d& Point = PolyPoints[Index]; PointsOut.Emplace(Point.X, Point.Y); } else { const double Ratio = (Value - PolyCoords[Index - 1]) / (PolyCoords[Index] - PolyCoords[Index - 1]); const FVector2d Point = PolyPoints[Index - 1] + (PolyPoints[Index] - PolyPoints[Index - 1]) * Ratio; PointsOut.Emplace(Point.X, Point.Y); } } };
117   Вызывает InsertPoint(EdgeBounds.Min)
118   Объявляет — int32 StartIndex = Algo::LowerBound(PolyCoords, EdgeBounds.Min);
119   Если (StartIndex == 0)
121     Операция — StartIndex++
123   Объявляет — const int32 EndIndex = Algo::LowerBound(PolyCoords, EdgeBounds.Max);
124   Вызывает ensureCADKernel(EndIndex < PolyCoords.Num())
125   Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
127     Вызывает PointsOut.Emplace(PolyPoints[Index].X, PolyPoints[Index].Y)
130   Вызывает InsertPoint(EdgeBounds.Max)
133 Возвращает PointsOut
```

<a id="sym-1275473"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline::__anond49cf05c0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 81 · function

```
void UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline::__anond49cf05c0102(const double& Value)
```

Лямбда AST · строки 81–114

```
80 Захват лямбды — [&]
82 Если (Value < PolyBounds.Min)
84   Объявляет — const double Ratio = (Value - PolyCoords[0]) / (PolyCoords[1] - PolyCoords[0]);
85   Объявляет — const FVector2d Point = PolyPoints[0] + (PolyPoints[1] - PolyPoints[0]) * Ratio;
87   Вызывает PointsOut.Emplace(Point.X, Point.Y)
89 Иначе
89   Если (Value > PolyBounds.Max)
91     Объявляет — const int32 LastIndex = PolyCoords.Num() - 1;
92     Объявляет — const double Ratio = (Value - PolyCoords[LastIndex]) / (PolyCoords[LastIndex] - PolyCoords[LastIndex - 1]);
93     Объявляет — const FVector2d Point = PolyPoints[LastIndex] + (PolyPoints[LastIndex] - PolyPoints[LastIndex - 1]) * Ratio;
95     Вызывает PointsOut.Emplace(Point.X, Point.Y)
97   Иначе
99     Объявляет — int32 Index = Algo::LowerBound(PolyCoords, Value);
101     Если (FMath::IsNearlyEqual(Value, PolyCoords[Index]))
103       Объявляет — const FVector2d& Point = PolyPoints[Index];
104       Вызывает PointsOut.Emplace(Point.X, Point.Y)
106     Иначе
108       Объявляет — const double Ratio = (Value - PolyCoords[Index - 1]) / (PolyCoords[Index] - PolyCoords[Index - 1]);
109       Объявляет — const FVector2d Point = PolyPoints[Index - 1] + (PolyPoints[Index] - PolyPoints[Index - 1]) * Ratio;
111       Вызывает PointsOut.Emplace(Point.X, Point.Y)
```

<a id="sym-1275474"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 136 · function

```
TArray<FVector2d> UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline(const UE::CADKernel::FOrientedEdge & Edge)
```

AST · строки 136–161

```
138 Объявляет — TArray<FVector2d> Points = Get2DPolyline(*Edge.Entity);
140 Если (Points.Num() < 2)
142   Вызывает Points.Reset()
143   Возвращает Points
146 Если (Edge.Direction == EOrientation::Back)
148   Если (Points.Num() == 2)
150     Объявляет — FVector2d Reserve = Points[0];
151     Записывает в Points[0] значение Points[1]
152     Записывает в Points[1] значение Reserve
154   Иначе
156     Вызывает Algo::Reverse(Points)
160 Возвращает Points
```

<a id="sym-1275475"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 163 · function

```
TArray<FVector2d> UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline(const UE::CADKernel::FTopologicalLoop & Loop)
```

AST · строки 163–202

```
165 Объявляет — using namespace UE::CADKernel;
167 Объявляет — const FSurfacicTolerance& IsoTolerances = Loop.GetFace()->GetCarrierSurface()->GetIsoTolerances();
168 Объявляет — const FVector2d Tolerance2D { IsoTolerances.X, IsoTolerances.Y };
170 Объявляет — TArray<FVector2d> VertexList;
172 Объявляет — FVector2d Last = FVector2d::ZeroVector;
174 Объявляет — int32 Index = 0;
175 Перебор — for (const FOrientedEdge& Edge : Loop.GetEdges())
178   Объявляет — TArray<FVector2d> Polyline = Get2DPolyline(Edge);
179   Объявляет — TArray<FVector> Polyline3D = Get3DPolyline(Edge);
180   Если (Polyline.Num() > 1)
184     Если (VertexList.Num() > 0)
186       Вызывает ensureCADKernel(Tolerance2D.ComponentwiseAllGreaterOrEqual(Last - Polyline[0]))
188     Записывает в Last значение Polyline.Last()
190     Вызывает VertexList.Append(MoveTemp(Polyline))
191     Вызывает VertexList.SetNum(VertexList.Num() - 1, EAllowShrinking::No)
193   Операция — ++Index
196 Если (ensureCADKernel(VertexList.Num() > 1))
198   Вызывает ensureCADKernel(Tolerance2D.ComponentwiseAllGreaterOrEqual(Last - VertexList[0]))
201 Возвращает VertexList
```

<a id="sym-1275476"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 204 · function

```
TArray<FVector> UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline(const UE::CADKernel::FTopologicalEdge & Edge)
```

AST · строки 204–284

```
206 Объявляет — using namespace UE::CADKernel;
208 Объявляет — const FLinearBoundary& EdgeBounds = Edge.GetBoundary();
209 Объявляет — const TArray<double>& PolyCoords = Edge.GetCurve()->GetPolyline().GetCoordinates();
210 Объявляет — const TArray<FVector>& PolyPoints = Edge.GetCurve()->GetPolyline().GetPoints();
211 Объявляет — const FLinearBoundary PolyBounds(PolyCoords[0] - UE_DOUBLE_SMALL_NUMBER, PolyCoords.Last() + UE_DOUBLE_SMALL_NUMBER);
213 Вызывает ensureCADKernel(PolyPoints.Num() > 1)
215 Объявляет — TArray<FVector> PointsOut;
216 Вызывает PointsOut.Reserve(PolyPoints.Num())
218 Если (FMath::IsNearlyEqual(EdgeBounds.Min, PolyCoords[0]) && FMath::IsNearlyEqual(EdgeBounds.Max, PolyCoords.Last()))
221   Перебор — for (const FVector& Point : PolyPoints)
223     Вызывает PointsOut.Emplace(Point.X, Point.Y, Point.Z)
226 Иначе
228   Объявляет — TFunction<void(const double&)> InsertPoint = [&](const double& Value) -> void { if (Value < PolyBounds.Min) { const double Ratio = (Value - PolyCoords[0]) / (PolyCoords[1] - PolyCoords[0]); const FVector Point = PolyPoints[0] + (PolyPoints[1] - PolyPoints[0]) * Ratio; PointsOut.Emplace(Point.X, Point.Y, Point.Z); } else if (Value > PolyBounds.Max) { const int32 LastIndex = PolyCoords.Num() - 1; const double Ratio = (Value - PolyCoords[LastIndex]) / (PolyCoords[LastIndex] - PolyCoords[LastIndex - 1]); const FVector Point = PolyPoints[LastIndex] + (PolyPoints[LastIndex] - PolyPoints[LastIndex - 1]) * Ratio; PointsOut.Emplace(Point.X, Point.Y, Point.Z); } else { int32 Index = Algo::LowerBound(PolyCoords, Value); if (FMath::IsNearlyEqual(Value, PolyCoords[Index])) { const FVector& Point = PolyPoints[Index]; PointsOut.Emplace(Point.X, Point.Y, Point.Z); } else { const double Ratio = (Value - PolyCoords[Index - 1]) / (PolyCoords[Index] - PolyCoords[Index - 1]); const FVector Point = PolyPoints[Index - 1] + (PolyPoints[Index] - PolyPoints[Index - 1]) * Ratio; PointsOut.Emplace(Point.X, Point.Y, Point.Z); } } };
265   Вызывает InsertPoint(EdgeBounds.Min)
266   Объявляет — int32 StartIndex = Algo::LowerBound(PolyCoords, EdgeBounds.Min);
267   Если (StartIndex == 0)
269     Операция — StartIndex++
271   Объявляет — const int32 EndIndex = Algo::LowerBound(PolyCoords, EdgeBounds.Max);
272   Вызывает ensureCADKernel(EndIndex < PolyCoords.Num())
273   Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
275     Вызывает PointsOut.Emplace(PolyPoints[Index].X, PolyPoints[Index].Y, PolyPoints[Index].Z)
278   Вызывает InsertPoint(EdgeBounds.Max)
281 Вызывает printf(">>> %lf", PolyBounds.Min)
283 Возвращает PointsOut
```

<a id="sym-1275477"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline::__anond49cf05c0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 229 · function

```
void UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline::__anond49cf05c0202(const double& Value)
```

Лямбда AST · строки 229–262

```
228 Захват лямбды — [&]
230 Если (Value < PolyBounds.Min)
232   Объявляет — const double Ratio = (Value - PolyCoords[0]) / (PolyCoords[1] - PolyCoords[0]);
233   Объявляет — const FVector Point = PolyPoints[0] + (PolyPoints[1] - PolyPoints[0]) * Ratio;
235   Вызывает PointsOut.Emplace(Point.X, Point.Y, Point.Z)
237 Иначе
237   Если (Value > PolyBounds.Max)
239     Объявляет — const int32 LastIndex = PolyCoords.Num() - 1;
240     Объявляет — const double Ratio = (Value - PolyCoords[LastIndex]) / (PolyCoords[LastIndex] - PolyCoords[LastIndex - 1]);
241     Объявляет — const FVector Point = PolyPoints[LastIndex] + (PolyPoints[LastIndex] - PolyPoints[LastIndex - 1]) * Ratio;
243     Вызывает PointsOut.Emplace(Point.X, Point.Y, Point.Z)
245   Иначе
247     Объявляет — int32 Index = Algo::LowerBound(PolyCoords, Value);
249     Если (FMath::IsNearlyEqual(Value, PolyCoords[Index]))
251       Объявляет — const FVector& Point = PolyPoints[Index];
252       Вызывает PointsOut.Emplace(Point.X, Point.Y, Point.Z)
254     Иначе
256       Объявляет — const double Ratio = (Value - PolyCoords[Index - 1]) / (PolyCoords[Index] - PolyCoords[Index - 1]);
257       Объявляет — const FVector Point = PolyPoints[Index - 1] + (PolyPoints[Index] - PolyPoints[Index - 1]) * Ratio;
259       Вызывает PointsOut.Emplace(Point.X, Point.Y, Point.Z)
```

<a id="sym-1275478"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 286 · function

```
TArray<FVector> UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline(const UE::CADKernel::FOrientedEdge & Edge)
```

AST · строки 286–311

```
288 Объявляет — TArray<FVector> Points = Get3DPolyline(*Edge.Entity);
290 Если (Points.Num() < 2)
292   Вызывает Points.Reset()
293   Возвращает Points
296 Если (Edge.Direction == EOrientation::Back)
298   Если (Points.Num() == 2)
300     Объявляет — FVector Reserve = Points[0];
301     Записывает в Points[0] значение Points[1]
302     Записывает в Points[1] значение Reserve
304   Иначе
306     Вызывает Algo::Reverse(Points)
310 Возвращает Points
```

<a id="sym-1275479"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalFaceUtilities.cpp, строка 313 · function

```
TArray<FVector> UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline(const UE::CADKernel::FTopologicalLoop & Loop)
```

AST · строки 313–351

```
315 Объявляет — using namespace UE::CADKernel;
317 Объявляет — const double Tolerance3D = Loop.GetFace()->GetCarrierSurface()->Get3DTolerance();
319 Объявляет — TArray<FVector> VertexList;
321 Объявляет — FVector Last = FVector::ZeroVector;
323 Объявляет — int32 Index = 0;
324 Перебор — for (const FOrientedEdge& Edge : Loop.GetEdges())
327   Объявляет — TArray<FVector> Polyline = Get3DPolyline(Edge);
328   Если (Polyline.Num() > 1)
332     Если (VertexList.Num() > 0)
334       Вызывает ensureCADKernel(Last.Equals(Polyline[0], Tolerance3D))
336     Записывает в Last значение Polyline.Last()
339     Вызывает VertexList.Append(MoveTemp(Polyline))
340     Вызывает VertexList.SetNum(VertexList.Num() - 1, EAllowShrinking::No)
342   Операция — ++Index
345 Если (ensureCADKernel(VertexList.Num() > 1))
347   Вызывает ensureCADKernel(Last.Equals(VertexList[0], Tolerance3D))
350 Возвращает VertexList
```

<a id="sym-1275480"></a>

## UE::CADKernel::FTopologicalLoop::Make

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 18 · function

```
TSharedPtr<FTopologicalLoop> UE::CADKernel::FTopologicalLoop::Make(const TArray<TSharedPtr<FTopologicalEdge>> & InEdges,const TArray<EOrientation> & InEdgeDirections,const bool bIsExternalLoop,double GeometricTolerance)
```

AST · строки 18–87

```
20 Объявляет — TSharedRef<FTopologicalLoop> LoopRef = FEntity::MakeShared<FTopologicalLoop>(InEdges, InEdgeDirections, bIsExternalLoop);
21 Объявляет — FTopologicalLoop& Loop = *LoopRef;
23 Объявляет — const FSurface& Surface = *InEdges[0]->GetCurve()->GetCarrierSurface();
24 Объявляет — const bool bIsSphere = Surface.GetSurfaceType() == ESurface::Sphere;
25 Если (bIsSphere && InEdges.Num() == 2)
29   Объявляет — const FTopologicalEdge& Edge0 = *InEdges[0];
30   Объявляет — FTopologicalEdge& Edge1 = *InEdges[1];
32   Объявляет — const FVector2d StartPoint = Edge0.Approximate2DPoint(Edge0.GetBoundary().GetMin());
33   Объявляет — const FVector2d EndPoint = Edge0.Approximate2DPoint(Edge0.GetBoundary().GetMax());
34   Если (FMath::IsNearlyEqual(FMath::Abs(StartPoint.Y), DOUBLE_HALF_PI) && FMath::IsNearlyEqual(FMath::Abs(EndPoint.Y), DOUBLE_HALF_PI))
36     Объявляет — const double TolU = Surface.GetIsoTolerance(EIso::IsoU);
37     Объявляет — const bool Edge0IsIso = Edge0.GetCurve()->IsIso(EIso::IsoU, TolU);
38     Объявляет — const bool Edge1IsIso = Edge1.GetCurve()->IsIso(EIso::IsoU, TolU);
39     Объявляет — const FVector2d Edge1EndPoint = Edge1.Approximate2DPoint(InEdgeDirections[0]== InEdgeDirections[1] ? Edge1.GetBoundary().GetMax() : Edge1.GetBoundary().GetMin());
40     Объявляет — double Distance = FVector2d::DistSquared(Edge1EndPoint, StartPoint);
41     Если (Distance < FMath::Square(TolU))
43       Объявляет — const FVector2d Offset(TWO_PI, 0.);
44       Вызывает Edge1.Offset2D(Offset)
49 Вызывает Loop.EnsureLogicalClosing(GeometricTolerance)
50 Вызывает Loop.RemoveDegeneratedEdges()
52 Если (Loop.GetEdges().IsEmpty())
54   Возвращает TSharedPtr<FTopologicalLoop>()
57 Перебор — for (FOrientedEdge& OrientedEdge : Loop.GetEdges())
59   Вызывает OrientedEdge.Entity->SetLoop(Loop)
62 Объявляет — TArray<FVector2d> LoopSampling;
63 Вызывает Loop.Get2DSampling(LoopSampling)
64 Объявляет — FAABB2D LoopBoundary;
65 Обновляет LoopBoundary операцией += с LoopSampling
66 Вызывает Loop.Boundary.Set(LoopBoundary.GetMin(), LoopBoundary.GetMax())
68 Если (Algo::AllOf(Loop.GetEdges(), [](const FOrientedEdge& Edge) { return Edge.Entity->IsDegenerated(); }))
70   Вызывает Loop.DeleteLoopEdges()
71   Возвращает TSharedPtr<FTopologicalLoop>()
74 Объявляет — double Length = 0;
75 Перебор — for (const FOrientedEdge& Edge : Loop.GetEdges())
77   Обновляет Length операцией += с Edge.Entity->Length()
79 Если (Length < 10 * GeometricTolerance)
82   Вызывает Loop.DeleteLoopEdges()
83   Возвращает TSharedPtr<FTopologicalLoop>()
86 Возвращает LoopRef
```

<a id="sym-1275481"></a>

## UE::CADKernel::FTopologicalLoop::Make::__anon9137330b0602

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 68 · function

```
UE::CADKernel::FTopologicalLoop::Make::__anon9137330b0602(const FOrientedEdge& Edge)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает Edge.Entity->IsDegenerated()
```

<a id="sym-1275482"></a>

## UE::CADKernel::FTopologicalLoop::FTopologicalLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 89 · function

```
UE::CADKernel::FTopologicalLoop::FTopologicalLoop(const TArray<TSharedPtr<FTopologicalEdge>> & InEdges,const TArray<EOrientation> & InEdgeDirections,const bool bIsExternalLoop)
```

AST · строки 89–100

```
90 Инициализирует — : Face(nullptr) , bIsExternal(bIsExternalLoop)
93 Вызывает Edges.Reserve(InEdges.Num())
94 Цикл — for (int32 Index = 0; Index < InEdges.Num(); ++Index)
96   Объявляет — TSharedPtr<FTopologicalEdge> Edge = InEdges[Index];
97   Объявляет — EOrientation Orientation = InEdgeDirections[Index];
98   Вызывает Edges.Emplace(Edge, Orientation)
```

<a id="sym-1275483"></a>

## UE::CADKernel::FTopologicalLoop::DeleteLoopEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 102 · function

```
void UE::CADKernel::FTopologicalLoop::DeleteLoopEdges()
```

AST · строки 102–110

```
104 Перебор — for (FOrientedEdge& Edge : Edges)
106   Вызывает Edge.Entity->Delete()
107   Вызывает Edge.Entity.Reset()
109 Вызывает Edges.Empty()
```

<a id="sym-1275484"></a>

## UE::CADKernel::FTopologicalLoop::RemoveEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 112 · function

```
void UE::CADKernel::FTopologicalLoop::RemoveEdge(TSharedPtr<FTopologicalEdge> & EdgeToRemove)
```

AST · строки 112–124

```
114 Цикл — for (int32 IEdge = 0; IEdge < Edges.Num(); IEdge++)
116   Если (Edges[IEdge].Entity == EdgeToRemove)
118     Вызывает EdgeToRemove->RemoveLoop()
119     Вызывает Edges.RemoveAt(IEdge)
120     Завершает вызов без значения
123 Вызывает ensureCADKernel(false)
```

<a id="sym-1275485"></a>

## UE::CADKernel::FTopologicalLoop::GetDirection

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 126 · function

```
EOrientation UE::CADKernel::FTopologicalLoop::GetDirection(TSharedPtr<FTopologicalEdge> & InEdge,bool bAllowLinkedEdge) const
```

AST · строки 126–145

```
128 Вызывает ensureCADKernel(InEdge.IsValid())
130 Перебор — for (const FOrientedEdge& BoundaryEdge : Edges)
132   Если (BoundaryEdge.Entity == InEdge)
134     Возвращает BoundaryEdge.Direction
136   Иначе
136     Если (bAllowLinkedEdge && BoundaryEdge.Entity->IsLinkedTo(InEdge.ToSharedRef()))
138       Возвращает BoundaryEdge.Direction
142 Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Edge %d is not in boundary %d Edges\n", InEdge->GetId(), GetId())
143 Вызывает ensureCADKernel(false)
144 Возвращает EOrientation::Front
```

<a id="sym-1275486"></a>

## UE::CADKernel::FTopologicalLoop::Get2DSampling

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 148 · function

```
void UE::CADKernel::FTopologicalLoop::Get2DSampling(TArray<FVector2d> & LoopSampling) const
```

AST · строки 148–169

```
150 Если (Edges.IsEmpty())
152   Завершает вызов без значения
155 Объявляет — int32 PointCount = 0;
156 Перебор — for (const FOrientedEdge& Edge : Edges)
158   Обновляет PointCount операцией += с Edge.Entity->GetCurve()->GetPolylineSize()
161 Вызывает LoopSampling.Empty(PointCount)
163 Перебор — for (const FOrientedEdge& Edge : Edges)
165   Вызывает Edge.Entity->GetDiscretization2DPoints(Edge.Direction, LoopSampling)
166   Вызывает LoopSampling.Pop()
168 Вызывает LoopSampling.Emplace(LoopSampling[0])
```

<a id="sym-1275487"></a>

## UE::CADKernel::FTopologicalLoop::Get2DSamplingWithoutDegeneratedEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 171 · function

```
bool UE::CADKernel::FTopologicalLoop::Get2DSamplingWithoutDegeneratedEdges(TArray<FVector2d> & LoopSampling) const
```

AST · строки 171–215

```
173 Если (Edges.IsEmpty())
175   Возвращает false
178 Объявляет — double LoopLength = 0;
179 Объявляет — int32 EdgeCount = 0;
180 Объявляет — int32 PointCount = 0;
181 Перебор — for (const FOrientedEdge& Edge : Edges)
183   Если (Edge.Entity->IsDegenerated())
185     Переходит к следующей итерации — continue;
187   Операция — EdgeCount++
188   Обновляет PointCount операцией += с Edge.Entity->GetCurve()->GetPolylineSize()
189   Обновляет LoopLength операцией += с Edge.Entity->Length()
192 Объявляет — double LoopMeanLength = LoopLength / EdgeCount;
193 Объявляет — double MinEdgeLength = LoopMeanLength * 0.01;
194 Записывает в MinEdgeLength значение FMath::Max(MinEdgeLength, Face->GetCarrierSurface()->Get3DTolerance())
196 Вызывает LoopSampling.Empty(PointCount)
198 Перебор — for (const FOrientedEdge& Edge : Edges)
200   Если (Edge.Entity->Length() < MinEdgeLength)
202     Переходит к следующей итерации — continue;
204   Вызывает Edge.Entity->GetDiscretization2DPoints(Edge.Direction, LoopSampling)
205   Вызывает LoopSampling.Pop()
208 Если (LoopSampling.Num() < 3)
210   Возвращает false
213 Вызывает LoopSampling.Emplace(LoopSampling[0])
214 Возвращает true
```

<a id="sym-1275488"></a>

## UE::CADKernel::FTopologicalLoop::Orient

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 255 · function

```
bool UE::CADKernel::FTopologicalLoop::Orient()
```

AST · строки 255–529

```
257 Объявляет — bool bSucceed = true;
259 Вызывает ensureCADKernel(Edges.Num() > 0)
261 Объявляет — TArray<FVector2d> LoopSampling;
263 Если (!Get2DSamplingWithoutDegeneratedEdges(LoopSampling))
266   Возвращает false
269 Ветка препроцессора — #ifdef DEBUG_ORIENT
270   Объявляет — bool bDisplayDebug = (this->GetFace()->GetId() == 735);
271   Если (bDisplayDebug)
273     Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Loop before orientation")));
274     Вызывает DisplayOrientedPolyline(LoopSampling, EVisuProperty::BlueCurve)
278 Вызывает LoopSampling.Pop()
279 Объявляет — TSet<int32> ExtremityIndex;
280 Вызывает ExtremityIndex.Reserve(8)
282 Объявляет — int32 PointCount = LoopSampling.Num();
284 Объявляет — double UMin = HUGE_VAL;
285 Объявляет — double UMax = -HUGE_VAL;
286 Объявляет — double VMin = HUGE_VAL;
287 Объявляет — double VMax = -HUGE_VAL;
289 Объявляет — TFunction<void(const int32, const int32, const int32)> FindExtremity = [&](const int32 StartIndex, const int32 EndIndex, const int32 Increment) { UMin = HUGE_VAL; UMax = -HUGE_VAL; VMin = HUGE_VAL; VMax = -HUGE_VAL; int32 IndexUMin = 0; int32 IndexUMax = 0; int32 IndexVMin = 0; int32 IndexVMax = 0; for (int32 Index = StartIndex; Index != EndIndex; Index += Increment) { if (LoopSampling[Index].X > UMax) { UMax = LoopSampling[Index].X; IndexUMax = Index; } if (LoopSampling[Index].X < UMin) { UMin = LoopSampling[Index].X; IndexUMin = Index; } if (LoopSampling[Index].Y > VMax) { VMax = LoopSampling[Index].Y; IndexVMax = Index; } if (LoopSampling[Index].Y < VMin) { VMin = LoopSampling[Index].Y; IndexVMin = Index; } } ExtremityIndex.Add(IndexUMax); ExtremityIndex.Add(IndexUMin); ExtremityIndex.Add(IndexVMax); ExtremityIndex.Add(IndexVMin); };
331 Вызывает FindExtremity(0, PointCount, 1)
332 Вызывает FindExtremity(PointCount - 1, -1, -1)
334 Объявляет — int32 WrongOrientationCount = 0;
335 Объявляет — int32 GoodOrientationCount = 0;
336 Объявляет — int32 UndefinedOrientationCount = 0;
337 Объявляет — TFunction<void(const int32)> CompareOrientation = [&](int32 Index) { int32 NextIndex = Index + 1; if (NextIndex == PointCount) { NextIndex = 0; } int32 PreviousIndex = Index == 0 ? PointCount - 1 : Index - 1; // if the slop of the selected segments is not close to the BBox side (closed of 0 or 4), so the angle between the neighboring segments of the local extrema is not closed to 4 and allows to defined the orientation // Pic case: the slop is compute between previous and next segment of the extrema // if the slop is closed to 0 or 8, it could be pick in self intersecting. We try to recompute the slop a the closed point // if the slop is still closed to 0 or 8, the pic is not used double Slope = ComputePositiveSlope(LoopSampling[Index], LoopSampling[NextIndex], LoopSampling[PreviousIndex]); if(Slope > 7.9 || Slope < 0.1) { double SquareLengthBefore = FVector2d::DistSquared(LoopSampling[Index], LoopSampling[PreviousIndex]); double SquareLengthAfter = FVector2d::DistSquared(LoopSampling[Index], LoopSampling[NextIndex]); if(SquareLengthBefore < SquareLengthAfter) { Index = PreviousIndex; PreviousIndex = Index == 0 ? PointCount - 1 : Index - 1; } else { Index = NextIndex; NextIndex = Index + 1; if (NextIndex == PointCount) { NextIndex = 0; } } Slope = ComputePositiveSlope(LoopSampling[Index], LoopSampling[NextIndex], LoopSampling[PreviousIndex]); #ifdef DEBUG_ORIENT if (bDisplayDebug) { F3DDebugSession _(*FString::Printf(TEXT("Fix Pic Node %f"), Slope)); DisplayPoint(LoopSampling[Index], EVisuProperty::BluePoint, Index); DisplaySegment(LoopSampling[PreviousIndex], LoopSampling[Index], EVisuProperty::GreenCurve); DisplaySegment(LoopSampling[NextIndex], LoopSampling[Index], EVisuProperty::GreenCurve); } #endif } if (Slope > 7.9 || Slope < 0.1) { UndefinedOrientationCount++; } else if (Slope > 4.2) { WrongOrientationCount++; } else if (Slope < 3.8) { GoodOrientationCount++; } else { // Extrema case: the slop is compute between the next segment and the nearest BBox side double ReferenceSlope = 0; if (FMath::IsNearlyEqual(LoopSampling[Index].X, UMin)) { ReferenceSlope = 6; } else if (FMath::IsNearlyEqual(LoopSampling[Index].X, UMax)) { ReferenceSlope = 2; } else if (FMath::IsNearlyEqual(LoopSampling[Index].Y, VMin)) { ReferenceSlope = 0; } else if (FMath::IsNearlyEqual(LoopSampling[Index].Y, VMax)) { ReferenceSlope = 4; } Slope = ComputeUnorientedSlope(LoopSampling[Index], LoopSampling[NextIndex], ReferenceSlope); // slop should be closed to [0, 0.2] or [3.8, 4] if (Slope > 3.8) { WrongOrientationCount++; } else if (Slope < 0.2) { GoodOrientationCount++; } else { #ifdef DEBUG_ORIENT if (bDisplayDebug) { F3DDebugSession _(*FString::Printf(TEXT("Pic case"))); { F3DDebugSession _(*FString::Printf(TEXT("Loop"))); DisplayPolyline(LoopSampling, EVisuProperty::BlueCurve); } { F3DDebugSession _(*FString::Printf(TEXT("Next"))); DisplaySegment(LoopSampling[NextIndex], LoopSampling[Index], EVisuProperty::YellowCurve); } { F3DDebugSession _(*FString::Printf(TEXT("Node %f"), Slope)); DisplayPoint(LoopSampling[Index], EVisuProperty::RedPoint, Index); } Wait(); } #endif UndefinedOrientationCount++; } } #ifdef DEBUG_ORIENT if (bDisplayDebug) { F3DDebugSession _(*FString::Printf(TEXT("Pic case"))); { F3DDebugSession _(*FString::Printf(TEXT("Loop"))); DisplayPolyline(LoopSampling, EVisuProperty::BlueCurve); } { F3DDebugSession _(*FString::Printf(TEXT("Next"))); DisplaySegment(LoopSampling[NextIndex], LoopSampling[Index], EVisuProperty::YellowCurve); } { F3DDebugSession _(*FString::Printf(TEXT("Previous"))); DisplaySegment(LoopSampling[PreviousIndex], LoopSampling[Index], EVisuProperty::YellowCurve); } { F3DDebugSession _(*FString::Printf(TEXT("Node %f"), Slope)); DisplayPoint(LoopSampling[Index], EVisuProperty::RedPoint, Index); } Wait(); } #endif };
478 Перебор — for (int32 Index : ExtremityIndex)
480   Вызывает CompareOrientation(Index)
483 Если ((WrongOrientationCount != 0 && GoodOrientationCount != 0) || UndefinedOrientationCount > FMath::Max(WrongOrientationCount, GoodOrientationCount))
485   Ветка препроцессора — #ifdef DEBUG_ORIENT
486     Если (bDisplayDebug)
488       Объявляет — F3DDebugSession GraphicSession(TEXT("Points of evaluation"));
490       Объявляет — F3DDebugSession G(*FString::Printf(TEXT("Loop Discretization %d"), Face->GetId()));
491       Вызывает DisplayPolyline(LoopSampling, EVisuProperty::BlueCurve)
492       Цикл — for (int32 Index = 0; Index < LoopSampling.Num(); ++Index)
494         Вызывает DisplayPoint(LoopSampling[Index], Index)
498       Перебор — for (int32 Index : ExtremityIndex)
500         Объявляет — F3DDebugSession G(*FString::Printf(TEXT("Seg UMin Loop Discretization %d"), Face->GetId()));
501         Вызывает DisplayPoint(LoopSampling[Index], EVisuProperty::RedPoint, Index)
503       Вызывает Wait()
507   Записывает в bSucceed значение false
508   Вызывает UE_LOGF(LogCADKernelBase, Warning, "Loop Orientation of surface %d is doubtful\n", Face->GetId())
511 Если ((WrongOrientationCount > GoodOrientationCount) == bIsExternal)
513   Вызывает SwapOrientation()
516 Ветка препроцессора — #ifdef DEBUG_ORIENT
517   Если (bDisplayDebug)
519     Вызывает LoopSampling.Empty()
520     Если (Get2DSamplingWithoutDegeneratedEdges(LoopSampling))
522       Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Loop oriented")));
523       Вызывает DisplayOrientedPolyline(LoopSampling, EVisuProperty::BlueCurve)
528 Возвращает bSucceed
```

<a id="sym-1275489"></a>

## UE::CADKernel::FTopologicalLoop::Orient::__anon9137330b0702

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 290 · function

```
UE::CADKernel::FTopologicalLoop::Orient::__anon9137330b0702(const int32 StartIndex, const int32 EndIndex, const int32 Increment)
```

Лямбда AST · строки 290–329

```
289 Захват лямбды — [&]
291 Записывает в UMin значение HUGE_VAL
292 Записывает в UMax значение -HUGE_VAL
293 Записывает в VMin значение HUGE_VAL
294 Записывает в VMax значение -HUGE_VAL
296 Объявляет — int32 IndexUMin = 0;
297 Объявляет — int32 IndexUMax = 0;
298 Объявляет — int32 IndexVMin = 0;
299 Объявляет — int32 IndexVMax = 0;
301 Цикл — for (int32 Index = StartIndex; Index != EndIndex; Index += Increment)
303   Если (LoopSampling[Index].X > UMax)
305     Записывает в UMax значение LoopSampling[Index].X
306     Записывает в IndexUMax значение Index
308   Если (LoopSampling[Index].X < UMin)
310     Записывает в UMin значение LoopSampling[Index].X
311     Записывает в IndexUMin значение Index
314   Если (LoopSampling[Index].Y > VMax)
316     Записывает в VMax значение LoopSampling[Index].Y
317     Записывает в IndexVMax значение Index
319   Если (LoopSampling[Index].Y < VMin)
321     Записывает в VMin значение LoopSampling[Index].Y
322     Записывает в IndexVMin значение Index
325 Вызывает ExtremityIndex.Add(IndexUMax)
326 Вызывает ExtremityIndex.Add(IndexUMin)
327 Вызывает ExtremityIndex.Add(IndexVMax)
328 Вызывает ExtremityIndex.Add(IndexVMin)
```

<a id="sym-1275490"></a>

## UE::CADKernel::FTopologicalLoop::Orient::__anon9137330b0802

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 338 · function

```
UE::CADKernel::FTopologicalLoop::Orient::__anon9137330b0802(int32 Index)
```

Лямбда AST · строки 338–476

```
337 Захват лямбды — [&]
339 Объявляет — int32 NextIndex = Index + 1;
340 Если (NextIndex == PointCount)
342   Записывает в NextIndex значение 0
344 Объявляет — int32 PreviousIndex = Index == 0 ? PointCount - 1 : Index - 1;
350 Объявляет — double Slope = ComputePositiveSlope(LoopSampling[Index], LoopSampling[NextIndex], LoopSampling[PreviousIndex]);
352 Если (Slope > 7.9 || Slope < 0.1)
354   Объявляет — double SquareLengthBefore = FVector2d::DistSquared(LoopSampling[Index], LoopSampling[PreviousIndex]);
355   Объявляет — double SquareLengthAfter = FVector2d::DistSquared(LoopSampling[Index], LoopSampling[NextIndex]);
356   Если (SquareLengthBefore < SquareLengthAfter)
358     Записывает в Index значение PreviousIndex
359     Записывает в PreviousIndex значение Index == 0 ? PointCount - 1 : Index - 1
361   Иначе
363     Записывает в Index значение NextIndex
364     Записывает в NextIndex значение Index + 1
365     Если (NextIndex == PointCount)
367       Записывает в NextIndex значение 0
371   Записывает в Slope значение ComputePositiveSlope(LoopSampling[Index], LoopSampling[NextIndex], LoopSampling[PreviousIndex])
373   Ветка препроцессора — #ifdef DEBUG_ORIENT
374     Если (bDisplayDebug)
376       Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Fix Pic Node %f"), Slope));
377       Вызывает DisplayPoint(LoopSampling[Index], EVisuProperty::BluePoint, Index)
378       Вызывает DisplaySegment(LoopSampling[PreviousIndex], LoopSampling[Index], EVisuProperty::GreenCurve)
379       Вызывает DisplaySegment(LoopSampling[NextIndex], LoopSampling[Index], EVisuProperty::GreenCurve)
385 Если (Slope > 7.9 || Slope < 0.1)
387   Операция — UndefinedOrientationCount++
389 Иначе
389   Если (Slope > 4.2)
391     Операция — WrongOrientationCount++
393   Иначе
393     Если (Slope < 3.8)
395       Операция — GoodOrientationCount++
397     Иначе
400       Объявляет — double ReferenceSlope = 0;
401       Если (FMath::IsNearlyEqual(LoopSampling[Index].X, UMin))
403         Записывает в ReferenceSlope значение 6
405       Иначе
405         Если (FMath::IsNearlyEqual(LoopSampling[Index].X, UMax))
407           Записывает в ReferenceSlope значение 2
409         Иначе
409           Если (FMath::IsNearlyEqual(LoopSampling[Index].Y, VMin))
411             Записывает в ReferenceSlope значение 0
413           Иначе
413             Если (FMath::IsNearlyEqual(LoopSampling[Index].Y, VMax))
415               Записывает в ReferenceSlope значение 4
418       Записывает в Slope значение ComputeUnorientedSlope(LoopSampling[Index], LoopSampling[NextIndex], ReferenceSlope)
420       Если (Slope > 3.8)
422         Операция — WrongOrientationCount++
424       Иначе
424         Если (Slope < 0.2)
426           Операция — GoodOrientationCount++
428         Иначе
430           Ветка препроцессора — #ifdef DEBUG_ORIENT
431             Если (bDisplayDebug)
433               Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Pic case")));
435               Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Loop")));
436               Вызывает DisplayPolyline(LoopSampling, EVisuProperty::BlueCurve)
439               Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Next")));
440               Вызывает DisplaySegment(LoopSampling[NextIndex], LoopSampling[Index], EVisuProperty::YellowCurve)
443               Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Node %f"), Slope));
444               Вызывает DisplayPoint(LoopSampling[Index], EVisuProperty::RedPoint, Index)
446               Вызывает Wait()
449           Операция — UndefinedOrientationCount++
453 Ветка препроцессора — #ifdef DEBUG_ORIENT
454   Если (bDisplayDebug)
456     Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Pic case")));
458     Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Loop")));
459     Вызывает DisplayPolyline(LoopSampling, EVisuProperty::BlueCurve)
462     Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Next")));
463     Вызывает DisplaySegment(LoopSampling[NextIndex], LoopSampling[Index], EVisuProperty::YellowCurve)
466     Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Previous")));
467     Вызывает DisplaySegment(LoopSampling[PreviousIndex], LoopSampling[Index], EVisuProperty::YellowCurve)
470     Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Node %f"), Slope));
471     Вызывает DisplayPoint(LoopSampling[Index], EVisuProperty::RedPoint, Index)
473     Вызывает Wait()
```

<a id="sym-1275491"></a>

## UE::CADKernel::FTopologicalLoop::SwapOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 531 · function

```
void UE::CADKernel::FTopologicalLoop::SwapOrientation()
```

AST · строки 531–540

```
533 Объявляет — TArray<FOrientedEdge> TmpEdges;
534 Вызывает TmpEdges.Reserve(Edges.Num())
535 Цикл — for (int32 Index = Edges.Num() - 1; Index >= 0; Index--)
537   Вызывает TmpEdges.Emplace(Edges[Index].Entity, GetReverseOrientation(Edges[Index].Direction))
539 Вызывает Swap(TmpEdges, Edges)
```

<a id="sym-1275492"></a>

## UE::CADKernel::FTopologicalLoop::ReplaceEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 542 · function

```
void UE::CADKernel::FTopologicalLoop::ReplaceEdge(TSharedPtr<FTopologicalEdge> & OldEdge,TSharedPtr<FTopologicalEdge> & NewEdge)
```

AST · строки 542–555

```
544 Цикл — for (int32 IEdge = 0; IEdge < (int32)Edges.Num(); IEdge++)
546   Если (Edges[IEdge].Entity == OldEdge)
548     Записывает в Edges[IEdge].Entity значение NewEdge
549     Вызывает OldEdge->RemoveLoop()
550     Вызывает NewEdge->SetLoop(*this)
551     Завершает вызов без значения
554 Вызывает ensureCADKernel(false)
```

<a id="sym-1275493"></a>

## UE::CADKernel::FTopologicalLoop::SplitEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 557 · function

```
void UE::CADKernel::FTopologicalLoop::SplitEdge(FTopologicalEdge & SplitEdge,TSharedPtr<FTopologicalEdge> NewEdge,bool bSplitEdgeIsFirst)
```

AST · строки 557–575

```
559 Вызывает NewEdge->SetLoop(*this)
561 Цикл — for (int32 IEdge = 0; IEdge < Edges.Num(); IEdge++)
563   Если (Edges[IEdge].Entity.Get() == &SplitEdge)
565     Объявляет — EOrientation OldEdgeDirection = Edges[IEdge].Direction;
566     Если ((OldEdgeDirection == EOrientation::Front) == bSplitEdgeIsFirst)
568       Операция — IEdge++
570     Вызывает Edges.EmplaceAt(IEdge, NewEdge, OldEdgeDirection)
571     Завершает вызов без значения
574 Вызывает ensureCADKernel(false)
```

<a id="sym-1275494"></a>

## UE::CADKernel::FTopologicalLoop::ReplaceEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 577 · function

```
void UE::CADKernel::FTopologicalLoop::ReplaceEdge(TSharedPtr<FTopologicalEdge> & Edge,TArray<TSharedPtr<FTopologicalEdge>> & NewEdges)
```

AST · строки 577–615

```
579 Объявляет — TArray<FOrientedEdge> TmpEdges;
580 Объявляет — int32 NewEdgeNum = Edges.Num() + NewEdges.Num();
581 Вызывает TmpEdges.Reserve(NewEdgeNum)
583 Вызывает Edge->RemoveLoop()
584 Перебор — for (TSharedPtr<FTopologicalEdge>& NewEdge : NewEdges)
586   Вызывает NewEdge->SetLoop(*this)
589 Цикл — for (int32 IEdge = 0; IEdge < Edges.Num(); IEdge++)
591   Если (Edges[IEdge].Entity == Edge)
593     Объявляет — EOrientation OldEdgeDirection = Edges[IEdge].Direction;
594     Если (OldEdgeDirection == EOrientation::Front)
596       Записывает в Edges[IEdge].Entity значение NewEdges[0]
597       Цикл — for (int32 INewEdge = 1; INewEdge < NewEdges.Num(); INewEdge++)
599         Операция — IEdge++
600         Вызывает Edges.EmplaceAt(IEdge, NewEdges[INewEdge], EOrientation::Front)
603     Иначе
605       Записывает в Edges[IEdge].Entity значение NewEdges[0]
606       Цикл — for (int32 INewEdge = 1; INewEdge < NewEdges.Num(); INewEdge++)
608         Вызывает Edges.EmplaceAt(IEdge, NewEdges[INewEdge], EOrientation::Back)
611     Завершает вызов без значения
614 Вызывает ensureCADKernel(false)
```

<a id="sym-1275495"></a>

## UE::CADKernel::FTopologicalLoop::ReplaceEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 617 · function

```
void UE::CADKernel::FTopologicalLoop::ReplaceEdges(TArray<FOrientedEdge> & OldEdges,TSharedPtr<FTopologicalEdge> & NewEdge)
```

AST · строки 617–657

```
619 Перебор — for (FOrientedEdge& Edge : OldEdges)
621   Вызывает Edge.Entity->RemoveLoop()
624 Вызывает NewEdge->SetLoop(*this)
626 Цикл — for (int32 IEdge = 0; IEdge < Edges.Num(); IEdge++)
628   Если (Edges[IEdge] == OldEdges[0])
630     Записывает в Edges[IEdge].Direction значение EOrientation::Front
631     Записывает в Edges[IEdge].Entity значение NewEdge
632     Операция — IEdge++
634     Объявляет — int32 EdgeCount = Edges.Num();
635     Объявляет — int32 EdgeToRemoveCount = OldEdges.Num() - 1;
636     Если (IEdge + EdgeToRemoveCount < EdgeCount)
638       Цикл — for (int32 Index = 0; Index < EdgeToRemoveCount; Index++)
640         Вызывает Edges.RemoveAt(IEdge)
643     Иначе
645       Объявляет — int32 EdgeToRemoveAtEnd = EdgeCount - IEdge;
646       Объявляет — int32 EdgeToRemoveAtStart = EdgeToRemoveCount - EdgeToRemoveAtEnd;
647       Вызывает Edges.SetNum(IEdge)
648       Цикл — for (int32 Index = 0; Index < EdgeToRemoveAtStart; Index++)
650         Вызывает Edges.RemoveAt(0)
653     Завершает вызов без значения
656 Вызывает ensureCADKernel(false)
```

<a id="sym-1275496"></a>

## UE::CADKernel::FTopologicalLoop::FindSurfaceCorners

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 659 · function

```
void UE::CADKernel::FTopologicalLoop::FindSurfaceCorners(TArray<TSharedPtr<FTopologicalVertex>> & OutCorners,TArray<int32> & OutStartSideIndex) const
```

AST · строки 659–663

```
661 Объявляет — TArray<double> BreakValues;
662 Вызывает FindBreaks(OutCorners, OutStartSideIndex, BreakValues)
```

<a id="sym-1275497"></a>

## UE::CADKernel::FTopologicalLoop::ComputeBoundaryProperties

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 665 · function

```
void UE::CADKernel::FTopologicalLoop::ComputeBoundaryProperties(const TArray<int32> & StartSideIndex,TArray<FEdge2DProperties> & OutSideProperties) const
```

AST · строки 665–691

```
667 Если (StartSideIndex.Num() == 0)
669   Завершает вызов без значения
672 Вызывает OutSideProperties.Reserve(StartSideIndex.Num())
674 Объявляет — int32 EdgeIndex = StartSideIndex[0];
675 Цикл — for (int32 SideIndex = 0; SideIndex < StartSideIndex.Num(); ++SideIndex)
677   Объявляет — int32 LastEdgeIndex = SideIndex + 1;
678   Записывает в LastEdgeIndex значение (LastEdgeIndex == StartSideIndex.Num()) ? StartSideIndex[0] : StartSideIndex[LastEdgeIndex]
680   Объявляет — FEdge2DProperties& SideProperty = OutSideProperties.Emplace_GetRef();
681   Тело цикла — do
683     Вызывает Edges[EdgeIndex].Entity->ComputeEdge2DProperties(SideProperty)
684     Если (++EdgeIndex == Edges.Num())
686       Записывает в EdgeIndex значение 0
681   Условие продолжения — (EdgeIndex != LastEdgeIndex)
689   Вызывает SideProperty.Finalize()
```

<a id="sym-1275498"></a>

## UE::CADKernel::FTopologicalLoop::CheckEdgesOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 693 · function

```
void UE::CADKernel::FTopologicalLoop::CheckEdgesOrientation()
```

AST · строки 693–754

```
695 Объявляет — FOrientedEdge PreviousEdge = Edges.Last();
696 Объявляет — FSurfacicCurveExtremities PreviousExtremities;
697 Вызывает PreviousEdge.Entity->GetExtremities(PreviousExtremities)
699 Объявляет — FOrientedEdge OrientedEdge = Edges[0];
700 Объявляет — FSurfacicCurveExtremities EdgeExtremities;
701 Вызывает OrientedEdge.Entity->GetExtremities(EdgeExtremities)
704 Объявляет — TFunction<void()> CheckOrientation = [&]() { int32 PIndex = 0; int32 EIndex = 0; double SmallDistance = FVector2d::Distance(PreviousExtremities[0].Point2D, EdgeExtremities[0].Point2D); double Distance = FVector2d::Distance(PreviousExtremities[0].Point2D, EdgeExtremities[1].Point2D); if (Distance < SmallDistance) { SmallDistance = Distance; EIndex = 1; } Distance = FVector2d::Distance(PreviousExtremities[1].Point2D, EdgeExtremities[0].Point2D); if (Distance < SmallDistance) { SmallDistance = Distance; PIndex = 1; EIndex = 0; } Distance = FVector2d::Distance(PreviousExtremities[1].Point2D, EdgeExtremities[1].Point2D); if (Distance < SmallDistance) { SmallDistance = Distance; PIndex = 1; EIndex = 1; } if ((PIndex == 0 && PreviousEdge.Direction != EOrientation::Back) || (PIndex == 1 && PreviousEdge.Direction != EOrientation::Front) || (EIndex == 0 && OrientedEdge.Direction != EOrientation::Front) || (EIndex == 1 && OrientedEdge.Direction != EOrientation::Back)) { UE_LOGF(LogCADKernelBase, Verbose, "CheckEdgesOrientation failed for loop %d edge %d\n", GetId(), OrientedEdge.Entity->GetId()); } };
739 Вызывает CheckOrientation()
741 Записывает в PreviousEdge значение MoveTemp(OrientedEdge)
742 Вызывает FMemory::Memcpy(&PreviousExtremities, &EdgeExtremities, sizeof(FSurfacicCurveExtremities))
744 Цикл — for (int32 Index = 1; Index < Edges.Num(); ++Index)
746   Записывает в OrientedEdge значение Edges[Index]
747   Вызывает OrientedEdge.Entity->GetExtremities(EdgeExtremities)
749   Вызывает CheckOrientation()
751   Записывает в PreviousEdge значение MoveTemp(OrientedEdge)
752   Вызывает FMemory::Memcpy(&PreviousExtremities, &EdgeExtremities, sizeof(FSurfacicCurveExtremities))
```

<a id="sym-1275499"></a>

## UE::CADKernel::FTopologicalLoop::CheckEdgesOrientation::__anon9137330b0902

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 705 · function

```
UE::CADKernel::FTopologicalLoop::CheckEdgesOrientation::__anon9137330b0902()
```

Лямбда AST · строки 705–737

```
704 Захват лямбды — [&]
706 Объявляет — int32 PIndex = 0;
707 Объявляет — int32 EIndex = 0;
708 Объявляет — double SmallDistance = FVector2d::Distance(PreviousExtremities[0].Point2D, EdgeExtremities[0].Point2D);
709 Объявляет — double Distance = FVector2d::Distance(PreviousExtremities[0].Point2D, EdgeExtremities[1].Point2D);
710 Если (Distance < SmallDistance)
712   Записывает в SmallDistance значение Distance
713   Записывает в EIndex значение 1
715 Записывает в Distance значение FVector2d::Distance(PreviousExtremities[1].Point2D, EdgeExtremities[0].Point2D)
716 Если (Distance < SmallDistance)
718   Записывает в SmallDistance значение Distance
719   Записывает в PIndex значение 1
720   Записывает в EIndex значение 0
722 Записывает в Distance значение FVector2d::Distance(PreviousExtremities[1].Point2D, EdgeExtremities[1].Point2D)
723 Если (Distance < SmallDistance)
725   Записывает в SmallDistance значение Distance
726   Записывает в PIndex значение 1
727   Записывает в EIndex значение 1
730 Если ((PIndex == 0 && PreviousEdge.Direction != EOrientation::Back) || (PIndex == 1 && PreviousEdge.Direction != EOrientation::Front) || (EIndex == 0 && OrientedEdge.Direction != EOrientation::Front) || (EIndex == 1 && OrientedEdge.Direction != EOrientation::Back))
735   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "CheckEdgesOrientation failed for loop %d edge %d\n", GetId(), OrientedEdge.Entity->GetId())
```

<a id="sym-1275500"></a>

## UE::CADKernel::FTopologicalLoop::CheckLoopWithTwoEdgesOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 756 · function

```
void UE::CADKernel::FTopologicalLoop::CheckLoopWithTwoEdgesOrientation()
```

AST · строки 756–796

```
758 Объявляет — FOrientedEdge Edge0 = Edges[0];
759 Объявляет — FSurfacicCurveExtremities Edge0Extremities;
760 Вызывает Edge0.Entity->GetExtremities(Edge0Extremities)
762 Объявляет — FOrientedEdge Edge1 = Edges[1];
763 Объявляет — FSurfacicCurveExtremities Edge1Extremities;
764 Вызывает Edge1.Entity->GetExtremities(Edge1Extremities)
766 Объявляет — int32 IndexEdge0 = 0;
767 Объявляет — int32 IndexEdge1 = 0;
768 Объявляет — double SmallDistance = FVector2d::Distance(Edge0Extremities[0].Point2D, Edge1Extremities[0].Point2D);
769 Объявляет — double Distance = FVector2d::Distance(Edge0Extremities[0].Point2D, Edge1Extremities[1].Point2D);
770 Если (Distance < SmallDistance)
772   Записывает в SmallDistance значение Distance
773   Записывает в IndexEdge1 значение 1
775 Записывает в Distance значение FVector2d::Distance(Edge0Extremities[1].Point2D, Edge1Extremities[0].Point2D)
776 Если (Distance < SmallDistance)
778   Записывает в SmallDistance значение Distance
779   Записывает в IndexEdge0 значение 1
780   Записывает в IndexEdge1 значение 0
782 Записывает в Distance значение FVector2d::Distance(Edge0Extremities[1].Point2D, Edge1Extremities[1].Point2D)
783 Если (Distance < SmallDistance)
785   Записывает в SmallDistance значение Distance
786   Записывает в IndexEdge0 значение 1
787   Записывает в IndexEdge1 значение 1
790 Если ((IndexEdge0 == IndexEdge1 && Edge0.Direction == Edge1.Direction) || (IndexEdge0 != IndexEdge1 && Edge0.Direction != Edge1.Direction))
793   Вызывает UE_LOGF(LogCADKernelBase, Verbose, "CheckEdgesOrientation failed for loop %d between edge %d and edge %d\n", GetId(), Edge0.Entity->GetId(), Edge1.Entity->GetId())
```

<a id="sym-1275501"></a>

## UE::CADKernel::FTopologicalLoop::RemoveDegeneratedEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 799 · function

```
void UE::CADKernel::FTopologicalLoop::RemoveDegeneratedEdges()
```

AST · строки 799–872

```
801 Ветка препроцессора — #ifdef CADKERNEL_DEV
802   Выбор ветви — switch (EdgeCount())
804     Ветка 1
805       Выходит из ближайшего цикла или switch — break;
806     Ветка 2
807       Вызывает CheckLoopWithTwoEdgesOrientation()
808       Выходит из ближайшего цикла или switch — break;
809     Ветка default
810       Вызывает CheckEdgesOrientation()
811       Выходит из ближайшего цикла или switch — break;
815 Объявляет — FOrientedEdge DegeneratedOrientedEdge;
816 Объявляет — FSurfacicCurveExtremities DegeneratedEdgeExtremities;
818 Объявляет — TFunction<bool(bool, const int32)> RemoveDegeneratedEdge = [&](bool bPrevious, const int32 OtherEdgeIndex) { TSharedPtr<FTopologicalEdge>& DegeneratedEdge = DegeneratedOrientedEdge.Entity; FOrientedEdge NearOrientedEdge = Edges[OtherEdgeIndex]; FSurfacicCurveExtremities NearEdgeExtremities; NearOrientedEdge.Entity->GetExtremities(NearEdgeExtremities); TSharedRef<FTopologicalVertex> DegeneratedEdgeVertex = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdge->GetStartVertex() : DegeneratedEdge->GetEndVertex(); TSharedRef<FTopologicalVertex> OtherDegeneratedEdgeVertex = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdge->GetEndVertex() : DegeneratedEdge->GetStartVertex(); FVector2d DegeneratedEdgeTangent = DegeneratedEdge->GetTangent2DAt(*DegeneratedEdgeVertex); TSharedRef<FTopologicalVertex> NearEdgeVertex = (bPrevious == (NearOrientedEdge.Direction == EOrientation::Front)) ? NearOrientedEdge.Entity->GetEndVertex() : NearOrientedEdge.Entity->GetStartVertex(); FVector2d NearEdgeTangent = NearOrientedEdge.Entity->GetTangent2DAt(*NearEdgeVertex); FVector2d& NearEdgeExtremity = (bPrevious == (NearOrientedEdge.Direction == EOrientation::Front)) ? NearEdgeExtremities[1].Point2D : NearEdgeExtremities[0].Point2D; FVector2d& DegeneratedEdgeExtremity = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdgeExtremities[0].Point2D : DegeneratedEdgeExtremities[1].Point2D; FVector2d& OtherDegeneratedEdgeExtremity = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdgeExtremities[1].Point2D : DegeneratedEdgeExtremities[0].Point2D; double Slope = ComputeUnorientedSlope(FVector2d::ZeroVector, DegeneratedEdgeTangent, NearEdgeTangent); constexpr double FlatSlope = 3.9; // ~175 deg. // a degenerated edge has to be really tangent with its neighbor edge to be merge with it // otherwise it could distort the neighbor edge. if (Slope > FlatSlope) { NearOrientedEdge.Entity->ExtendTo((bPrevious == (NearOrientedEdge.Direction != EOrientation::Front)), OtherDegeneratedEdgeExtremity, OtherDegeneratedEdgeVertex); DegeneratedEdge->Delete(); return true; } return false; };
850 Цикл — for (int32 Index = Edges.Num() - 1; Index >= 0; --Index)
852   Записывает в DegeneratedOrientedEdge значение Edges[Index]
853   Если (DegeneratedOrientedEdge.Entity->IsDegenerated())
856     Вызывает DegeneratedOrientedEdge.Entity->GetExtremities(DegeneratedEdgeExtremities)
858     Объявляет — int32 PreviousEdgeIndex = (Index == 0) ? Edges.Num() - 1 : Index - 1;
859     Если (RemoveDegeneratedEdge(true, PreviousEdgeIndex))
861       Вызывает Edges.RemoveAt(Index)
862       Переходит к следующей итерации — continue;
865     Объявляет — int32 NextEdgeIndex = (Index == Edges.Num() - 1) ? 0 : Index + 1;
866     Если (RemoveDegeneratedEdge(false, NextEdgeIndex))
868       Вызывает Edges.RemoveAt(Index)
```

<a id="sym-1275502"></a>

## UE::CADKernel::FTopologicalLoop::RemoveDegeneratedEdges::__anon9137330b0a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 819 · function

```
UE::CADKernel::FTopologicalLoop::RemoveDegeneratedEdges::__anon9137330b0a02(bool bPrevious, const int32 OtherEdgeIndex)
```

Лямбда AST · строки 819–848

```
818 Захват лямбды — [&]
820 Объявляет — TSharedPtr<FTopologicalEdge>& DegeneratedEdge = DegeneratedOrientedEdge.Entity;
822 Объявляет — FOrientedEdge NearOrientedEdge = Edges[OtherEdgeIndex];
823 Объявляет — FSurfacicCurveExtremities NearEdgeExtremities;
824 Вызывает NearOrientedEdge.Entity->GetExtremities(NearEdgeExtremities)
826 Объявляет — TSharedRef<FTopologicalVertex> DegeneratedEdgeVertex = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdge->GetStartVertex() : DegeneratedEdge->GetEndVertex();
827 Объявляет — TSharedRef<FTopologicalVertex> OtherDegeneratedEdgeVertex = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdge->GetEndVertex() : DegeneratedEdge->GetStartVertex();
828 Объявляет — FVector2d DegeneratedEdgeTangent = DegeneratedEdge->GetTangent2DAt(*DegeneratedEdgeVertex);
830 Объявляет — TSharedRef<FTopologicalVertex> NearEdgeVertex = (bPrevious == (NearOrientedEdge.Direction == EOrientation::Front)) ? NearOrientedEdge.Entity->GetEndVertex() : NearOrientedEdge.Entity->GetStartVertex();
831 Объявляет — FVector2d NearEdgeTangent = NearOrientedEdge.Entity->GetTangent2DAt(*NearEdgeVertex);
833 Объявляет — FVector2d& NearEdgeExtremity = (bPrevious == (NearOrientedEdge.Direction == EOrientation::Front)) ? NearEdgeExtremities[1].Point2D : NearEdgeExtremities[0].Point2D;
834 Объявляет — FVector2d& DegeneratedEdgeExtremity = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdgeExtremities[0].Point2D : DegeneratedEdgeExtremities[1].Point2D;
835 Объявляет — FVector2d& OtherDegeneratedEdgeExtremity = (bPrevious == (DegeneratedOrientedEdge.Direction == EOrientation::Front)) ? DegeneratedEdgeExtremities[1].Point2D : DegeneratedEdgeExtremities[0].Point2D;
837 Объявляет — double Slope = ComputeUnorientedSlope(FVector2d::ZeroVector, DegeneratedEdgeTangent, NearEdgeTangent);
838 Объявляет — constexpr double FlatSlope = 3.9;
841 Если (Slope > FlatSlope)
843   Вызывает NearOrientedEdge.Entity->ExtendTo((bPrevious == (NearOrientedEdge.Direction != EOrientation::Front)), OtherDegeneratedEdgeExtremity, OtherDegeneratedEdgeVertex)
844   Вызывает DegeneratedEdge->Delete()
845   Возвращает true
847 Возвращает false
```

<a id="sym-1275503"></a>

## UE::CADKernel::FTopologicalLoop::EnsureLogicalClosing

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 874 · function

```
void UE::CADKernel::FTopologicalLoop::EnsureLogicalClosing(const double Tolerance3D)
```

AST · строки 874–1029

```
876 Объявляет — const double SquareTolerance3D = FMath::Square(Tolerance3D);
878 Объявляет — const TSharedRef<FSurface>& Surface = Edges[0].Entity->GetCurve()->GetCarrierSurface();
880 Объявляет — FOrientedEdge PreviousEdge = Edges.Last();
882 Объявляет — FSurfacicCurveExtremities PreviousExtremities;
883 Вызывает PreviousEdge.Entity->GetExtremities(PreviousExtremities)
884 Объявляет — FSurfacicCurvePointWithTolerance PreviousExtremity;
886 Если (PreviousEdge.Direction == EOrientation::Front)
888   Записывает в PreviousExtremity значение PreviousExtremities[1]
890 Иначе
892   Записывает в PreviousExtremity значение PreviousExtremities[0]
895 Объявляет — const FSurfacicTolerance& Tolerance2D = Surface->GetIsoTolerances();
896 Объявляет — const FSurfacicTolerance LargeGapTolerance2D = Tolerance2D * 3.;
897 Объявляет — const FSurfacicTolerance SmallGapTolerance2D = Tolerance2D * 0.1;
898 Цикл — for (int32 Index = 0; Index < Edges.Num(); ++Index)
900   Объявляет — FOrientedEdge OrientedEdge = Edges[Index];
901   Объявляет — FSurfacicCurvePointWithTolerance EdgeExtremities[2];
902   Вызывает OrientedEdge.Entity->GetExtremities(EdgeExtremities)
904   Объявляет — const int32 ExtremityIndex = OrientedEdge.Direction == EOrientation::Front ? 0 : 1;
905   Объявляет — const double SquareGap3D = FVector::DistSquared(EdgeExtremities[ExtremityIndex].Point, PreviousExtremity.Point);
907   Объявляет — TSharedRef<FTopologicalVertex> PreviousEdgeEndVertex = PreviousEdge.Direction == EOrientation::Front ? PreviousEdge.Entity->GetEndVertex() : PreviousEdge.Entity->GetStartVertex();
908   Объявляет — TSharedRef<FTopologicalVertex> EdgeStartVertex = OrientedEdge.Direction == EOrientation::Front ? OrientedEdge.Entity->GetStartVertex() : OrientedEdge.Entity->GetEndVertex();
910   Объявляет — const FVector2d Gap2D = EdgeExtremities[ExtremityIndex].Point2D - PreviousExtremity.Point2D;
911   Если (SquareGap3D > SquareTolerance3D)
913     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Loop %d Gap 3D : %f\n", Id, sqrt(SquareGap3D))
914     Объявляет — const FVector PreviousTangent = PreviousEdge.Entity->GetTangentAt(*PreviousEdgeEndVertex);
915     Объявляет — const FVector EdgeTangent = OrientedEdge.Entity->GetTangentAt(*EdgeStartVertex);
917     Объявляет — FVector Gap = EdgeExtremities[ExtremityIndex].Point - PreviousExtremity.Point;
919     Объявляет — double CosAngle = FVectorUtil::ComputeCosinus(Gap, EdgeTangent);
920     Объявляет — constexpr double CosTangentLimit = 0.9;
921     Если (CosAngle > CosTangentLimit)
923       Вызывает OrientedEdge.Entity->ExtendTo(OrientedEdge.Direction == EOrientation::Front, PreviousExtremity.Point2D, PreviousEdgeEndVertex)
925     Иначе
927       Записывает в CosAngle значение FVectorUtil::ComputeCosinus(Gap, PreviousTangent)
928       Если (CosAngle < -CosTangentLimit)
930         Вызывает PreviousEdge.Entity->ExtendTo(PreviousEdge.Direction == EOrientation::Back, EdgeExtremities[ExtremityIndex].Point2D, EdgeStartVertex)
932       Иначе
934         Если (PreviousEdgeEndVertex->IsLinkedTo(EdgeStartVertex))
936           Вызывает PreviousEdgeEndVertex->UnlinkTo(*EdgeStartVertex)
939         Объявляет — TSharedPtr<FTopologicalEdge> Edge = FTopologicalEdge::Make(Surface, PreviousExtremity.Point2D, PreviousEdgeEndVertex, EdgeExtremities[ExtremityIndex].Point2D, EdgeStartVertex);
940         Если (Edge.IsValid())
942           Вызывает Edges.EmplaceAt(Index, Edge, EOrientation::Front)
943           Вызывает Edge->SetLoop(*this)
944           Операция — ++Index
946         Записывает в PreviousEdgeEndVertex значение EdgeStartVertex
950   Иначе
950     Если (FMath::Abs(Gap2D.X) > LargeGapTolerance2D.X || FMath::Abs(Gap2D.Y) > LargeGapTolerance2D.Y)
953       Вызывает UE_LOGF(LogCADKernelBase, Verbose, "Loop %d Gap 2D : [%f, %f] vs Tol2D [%f, %f]\n", Id, FMath::Abs(Gap2D.X), FMath::Abs(Gap2D.Y), Tolerance2D.X, Tolerance2D.Y)
956       Объявляет — TSharedPtr<FTopologicalEdge> Edge = FTopologicalEdge::Make(Surface, PreviousExtremity.Point2D, PreviousEdgeEndVertex, EdgeExtremities[ExtremityIndex].Point2D, EdgeStartVertex);
957       Если (Edge.IsValid())
959         Вызывает Edges.EmplaceAt(Index, Edge, EOrientation::Front)
960         Вызывает Edge->SetLoop(*this)
962         Вызывает PreviousEdgeEndVertex->Link(*EdgeStartVertex)
963         Операция — ++Index
966     Иначе
966       Если (FMath::Abs(Gap2D.X) > SmallGapTolerance2D.X || FMath::Abs(Gap2D.Y) > SmallGapTolerance2D.Y)
969         Вызывает UE_LOGF(LogCADKernelBase, Warning, "Loop %d Gap 2D : [%f, %f] vs Tol2D [%f, %f]\n", Id, FMath::Abs(Gap2D.X), FMath::Abs(Gap2D.Y), Tolerance2D.X, Tolerance2D.Y)
971         Объявляет — const FVector2d PreviousTangent = PreviousEdge.Entity->GetTangent2DAt(*PreviousEdgeEndVertex);
972         Объявляет — const FVector2d EdgeTangent = OrientedEdge.Entity->GetTangent2DAt(*EdgeStartVertex);
974         Объявляет — double CosAngle = FVectorUtil::ComputeCosinus(Gap2D, EdgeTangent);
975         Объявляет — constexpr double CosFlatTangent = 0.98;
982         Если (FMath::Abs(CosAngle) > CosFlatTangent)
984           Вызывает OrientedEdge.Entity->ExtendTo(OrientedEdge.Direction == EOrientation::Front, PreviousExtremity.Point2D, PreviousEdgeEndVertex)
986         Иначе
988           Записывает в CosAngle значение FVectorUtil::ComputeCosinus(Gap2D, PreviousTangent)
989           Если (FMath::Abs(CosAngle) > CosFlatTangent)
991             Вызывает PreviousEdge.Entity->ExtendTo(PreviousEdge.Direction == EOrientation::Back, EdgeExtremities[ExtremityIndex].Point2D, EdgeStartVertex)
993           Иначе
996             Вызывает UE_LOGF(LogCADKernelBase, Warning, "Add degenerated edges for small 2d gap\n")
997             Объявляет — TSharedPtr<FTopologicalEdge> Edge = FTopologicalEdge::Make(Surface, PreviousExtremity.Point2D, PreviousEdgeEndVertex, EdgeExtremities[ExtremityIndex].Point2D, EdgeStartVertex);
998             Если (Edge.IsValid())
1000               Вызывает Edges.EmplaceAt(Index, Edge, EOrientation::Front)
1001               Вызывает Edge->SetLoop(*this)
1003               Вызывает PreviousEdgeEndVertex->Link(*EdgeStartVertex)
1004               Операция — ++Index
1006             Иначе
1009               Вызывает PreviousEdgeEndVertex->Link(*EdgeStartVertex)
1014       Иначе
1016         Вызывает PreviousEdgeEndVertex->Link(*EdgeStartVertex)
1019   Если (OrientedEdge.Direction == EOrientation::Front)
1021     Записывает в PreviousExtremity значение EdgeExtremities[1]
1023   Иначе
1025     Записывает в PreviousExtremity значение EdgeExtremities[0]
1027   Записывает в PreviousEdge значение OrientedEdge
```

<a id="sym-1275504"></a>

## UE::CADKernel::FTopologicalLoop::FindBreaks

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalLoop.cpp, строка 1031 · function

```
void UE::CADKernel::FTopologicalLoop::FindBreaks(TArray<TSharedPtr<FTopologicalVertex>> & OutBreaks,TArray<int32> & OutStartSideIndex,TArray<double> & OutBreakValues) const
```

AST файла с фрагментами · строки 1031–1082

```
1033 Объявляет — const double MinCosAngleOfBreak = -0.7;
1034 Если (Edges.Num() == 0)
1036   Завершает вызов без значения
1039 Объявляет — int32 EdgeNum = (int32)Edges.Num();
1040 Вызывает OutBreaks.Empty(EdgeNum)
1041 Вызывает OutBreakValues.Empty(EdgeNum)
1042 Вызывает OutStartSideIndex.Empty(EdgeNum)
1044 Объявляет — FVector StartTangentEdge;
1045 Объявляет — FVector EndTangentPreviousEdge;
1046 Вызывает Edges[EdgeNum - 1].Entity->GetTangentsAtExtremities(StartTangentEdge, EndTangentPreviousEdge, Edges[EdgeNum - 1].Direction == EOrientation::Front)
1047 Объявляет — bool bPreviousIsSurface = (Edges[EdgeNum - 1].Entity->GetTwinEntityCount() > 1);
1049 Цикл — for (int32 Index = 0; Index < EdgeNum; Index++)
1051   Объявляет — FVector EndTangentEdge;
1052   Вызывает Edges[Index].Entity->GetTangentsAtExtremities(StartTangentEdge, EndTangentEdge, Edges[Index].Direction == EOrientation::Front)
1053   Объявляет — bool bIsSurface = (Edges[Index].Entity->GetTwinEntityCount() > 1);
1056   Если (bIsSurface || bPreviousIsSurface)
1058     Объявляет — double CosAngle = FVectorUtil::ComputeCosinus(StartTangentEdge, EndTangentPreviousEdge);
1060     Ветка препроцессора — #ifdef FIND_BREAKS
1062       Объявляет — FVector& Start = BoundaryEdges[Index]->GetStartVertex(BoundaryEdgeDirections[Index])->GetCoordinates();
1063       Вызывает Open3DDebugSession(TEXT("Cos Angle " + Utils::ToString(CosAngle))
1064       Вызывает DisplayPoint(Start, (CosAngle > MinCosAngleOfBreak) ? EVisuProperty::RedPoint : EVisuProperty::BluePoint)
1065       Вызывает DisplaySegment(Start, Start + StartTangentEdge)
1066       Вызывает DisplaySegment(Start, Start + EndTangentPreviousEdge)
1067       Вызывает Close3DDebugSession()
1071     Если (CosAngle > MinCosAngleOfBreak)
1073       Вызывает OutBreaks.Add(Edges[Index].Direction == EOrientation::Front ? Edges[Index].Entity->GetStartVertex() : Edges[Index].Entity->GetEndVertex())
1074       Вызывает OutBreakValues.Add(CosAngle)
1075       Вызывает OutStartSideIndex.Add(Index)
1079   Записывает в EndTangentPreviousEdge значение EndTangentEdge
1080   Записывает в bPreviousIsSurface значение bIsSurface
```

<a id="sym-1275505"></a>

## UE::CADKernel::FTopologicalShapeEntity::CompleteMetaDataWithHostMetaData

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalShapeEntity.cpp, строка 7 · function

```
void UE::CADKernel::FTopologicalShapeEntity::CompleteMetaDataWithHostMetaData()
```

AST · строки 7–13

```
9 Если (HostedBy != nullptr)
11   Вызывает Dictionary.CompleteDictionary(HostedBy->GetMetaDataDictionary())
```

<a id="sym-1275506"></a>

## UE::CADKernel::FTopologicalVertex::AddConnectedEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 12 · function

```
void UE::CADKernel::FTopologicalVertex::AddConnectedEdge(FTopologicalEdge & Edge)
```

Передаёт управление ConnectedEdges.Add с аргументами &Edge. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает ConnectedEdges.Add(&Edge)
```

<a id="sym-1275507"></a>

## UE::CADKernel::FTopologicalVertex::RemoveConnectedEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 17 · function

```
void UE::CADKernel::FTopologicalVertex::RemoveConnectedEdge(FTopologicalEdge & Edge)
```

AST · строки 17–32

```
19 Если (ConnectedEdges.IsEmpty())
21   Завершает вызов без значения
24 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < ConnectedEdges.Num(); EdgeIndex++)
26   Если (ConnectedEdges[EdgeIndex] == &Edge)
28     Вызывает ConnectedEdges.RemoveAt(EdgeIndex)
29     Завершает вызов без значения
```

<a id="sym-1275508"></a>

## UE::CADKernel::FTopologicalVertex::IsBorderVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 34 · function

```
bool UE::CADKernel::FTopologicalVertex::IsBorderVertex() const
```

AST · строки 34–53

```
36 Перебор — for (FTopologicalVertex* Vertex : GetTwinEntities())
38   Если (Vertex != nullptr && !Vertex->IsDeleted())
40     Перебор — for (const FTopologicalEdge* Edge : Vertex->GetDirectConnectedEdges())
42       Если (Edge != nullptr)
44         Если (Edge->GetTwinEntityCount() == 1)
46           Возвращает true
52 Возвращает false
```

<a id="sym-1275509"></a>

## UE::CADKernel::FTopologicalVertex::GetFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 55 · function

```
const FTopologicalFace * UE::CADKernel::FTopologicalVertex::GetFace() const
```

AST · строки 55–62

```
57 Если (ConnectedEdges.IsEmpty())
59   Возвращает nullptr
61 Возвращает ConnectedEdges[0]->GetFace()
```

<a id="sym-1275510"></a>

## UE::CADKernel::FTopologicalVertex::GetConnectedEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 65 · function

```
void UE::CADKernel::FTopologicalVertex::GetConnectedEdges(const FTopologicalVertex & OtherVertex,TArray<FTopologicalEdge * > & OutEdges) const
```

AST · строки 65–86

```
67 Вызывает OutEdges.Reserve(GetTwinEntityCount())
69 Объявляет — TSharedPtr<TTopologicalLink<FTopologicalVertex>> OtherVertexLink = OtherVertex.GetLink();
70 Перебор — for (const FTopologicalVertex* Vertex : GetTwinEntities())
72   Если (Vertex != nullptr)
74     Перебор — for (FTopologicalEdge* Edge : Vertex->GetDirectConnectedEdges())
76       Если (Edge != nullptr)
78         Если (Edge->GetOtherVertex(*Vertex)->GetLink() == OtherVertexLink)
80           Вызывает OutEdges.Add(Edge)
```

<a id="sym-1275511"></a>

## UE::CADKernel::FTopologicalVertex::Link

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 88 · function

```
void UE::CADKernel::FTopologicalVertex::Link(FTopologicalVertex & Twin)
```

AST · строки 88–109

```
91 Если (TopologicalLink.IsValid() && Twin.TopologicalLink.IsValid())
93   Если (TopologicalLink == Twin.TopologicalLink)
95     Завершает вызов без значения
99 Объявляет — FVector Barycenter = GetBarycenter() * (double)GetTwinEntityCount() + Twin.GetBarycenter() * (double)Twin.GetTwinEntityCount();
102 Вызывает MakeLink(Twin)
104 Обновляет Barycenter операцией /= с (double)GetTwinEntityCount()
105 Вызывает GetLink()->SetBarycenter(Barycenter)
108 Вызывает GetLink()->DefineActiveEntity()
```

<a id="sym-1275512"></a>

## UE::CADKernel::FTopologicalVertex::UnlinkTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 111 · function

```
void UE::CADKernel::FTopologicalVertex::UnlinkTo(FTopologicalVertex & OtherVertex)
```

AST · строки 111–136

```
113 Объявляет — TSharedPtr<FVertexLink> OldLink = GetLink();
114 Вызывает ResetTopologicalLink()
115 Вызывает OtherVertex.ResetTopologicalLink()
117 Перебор — for (FTopologicalVertex* Vertex : OldLink->GetTwinEntities())
119   Если (!Vertex || Vertex == this || Vertex == &OtherVertex)
121     Переходит к следующей итерации — continue;
124   Вызывает Vertex->ResetTopologicalLink()
125   Объявляет — double Distance1 = Distance(*Vertex);
126   Объявляет — double Distance2 = OtherVertex.Distance(*Vertex);
127   Если (Distance1 < Distance2)
129     Вызывает Link(*Vertex)
131   Иначе
133     Вызывает OtherVertex.Link(*Vertex)
```

<a id="sym-1275513"></a>

## UE::CADKernel::FVertexLink::ComputeBarycenter

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 138 · function

```
void UE::CADKernel::FVertexLink::ComputeBarycenter()
```

AST · строки 138–146

```
140 Записывает в Barycenter значение FVector::ZeroVector
141 Перебор — for (const FTopologicalVertex* Vertex : TwinEntities)
143   Обновляет Barycenter операцией += с Vertex->Coordinates
145 Обновляет Barycenter операцией /= с TwinEntities.Num()
```

<a id="sym-1275514"></a>

## UE::CADKernel::FVertexLink::DefineActiveEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 148 · function

```
void UE::CADKernel::FVertexLink::DefineActiveEntity()
```

AST · строки 148–174

```
150 Если (TwinEntities.Num() == 0)
152   Записывает в ActiveEntity значение nullptr
153   Завершает вызов без значения
156 Объявляет — double MinDistanceSquare = HUGE_VALUE;
157 Объявляет — FTopologicalVertex* ClosedVertex = TwinEntities.HeapTop();
158 Перебор — for (FTopologicalVertex* Vertex : TwinEntities)
160   Вызывает ensureCADKernel(!Vertex->IsDeleted())
162   Объявляет — double Square = Vertex->SquareDistance(Barycenter);
163   Если (Square < MinDistanceSquare)
165     Записывает в MinDistanceSquare значение Square
166     Записывает в ClosedVertex значение Vertex
167     Если (FMath::IsNearlyZero(Square))
169       Выходит из ближайшего цикла или switch — break;
173 Записывает в ActiveEntity значение ClosedVertex
```

<a id="sym-1275515"></a>

## UE::CADKernel::FTopologicalVertex::GetOrCreateMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 176 · function

```
FVertexMesh & UE::CADKernel::FTopologicalVertex::GetOrCreateMesh(FModelMesh & MeshModel)
```

Границы Ctags · строки 176–193

```
178 Если (!IsActiveEntity())
180   Возвращает GetLinkActiveEntity()->GetOrCreateMesh(MeshModel)
183 Если (!Mesh.IsValid())
185   Записывает в Mesh значение FEntity::MakeShared<FVertexMesh>(MeshModel, *this)
187   Вызывает Mesh->GetNodeCoordinates().Emplace(GetBarycenter())
188   Вызывает Mesh->RegisterCoordinates()
189   Вызывает MeshModel.AddMesh(*Mesh)
190   Вызывает SetMeshedMarker()
192 Возвращает *Mesh
```

<a id="sym-1275516"></a>

## UE::CADKernel::FTopologicalVertex::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/TopologicalVertex.cpp, строка 195 · function

```
void UE::CADKernel::FTopologicalVertex::SpawnIdent(FDatabase & Database)
```

AST · строки 195–211

```
197 Если (!FEntity::SetId(Database))
199   Завершает вызов без значения
202 Если (TopologicalLink.IsValid())
204   Вызывает TopologicalLink->SpawnIdent(Database)
207 Если (Mesh.IsValid())
209   Вызывает Mesh->SpawnIdent(Database)
```

<a id="sym-1275517"></a>

## UE::CADKernel::SewOption::IsForceJoining

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 26 · function

```
bool UE::CADKernel::SewOption::IsForceJoining(ESewOption SewOptions)
```

AST · строки 26–29

```
28 Возвращает (SewOptions & ESewOption::ForceJoining) == ESewOption::ForceJoining
```

<a id="sym-1275518"></a>

## UE::CADKernel::SewOption::IsRemoveThinFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 31 · function

```
bool UE::CADKernel::SewOption::IsRemoveThinFaces(ESewOption SewOptions)
```

AST · строки 31–34

```
33 Возвращает (SewOptions & ESewOption::RemoveThinFaces) == ESewOption::RemoveThinFaces
```

<a id="sym-1275519"></a>

## UE::CADKernel::SewOption::IsRemoveDuplicatedFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 36 · function

```
bool UE::CADKernel::SewOption::IsRemoveDuplicatedFaces(ESewOption SewOptions)
```

AST · строки 36–39

```
38 Возвращает (SewOptions & ESewOption::RemoveDuplicatedFaces) == ESewOption::RemoveDuplicatedFaces
```

<a id="sym-1275520"></a>

## UE::CADKernel::TopomakerTools::MergeCoincidentVertices

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 49 · function

```
void UE::CADKernel::TopomakerTools::MergeCoincidentVertices(TArray<FTopologicalVertex * > & VerticesToMerge,double Tolerance)
```

AST · строки 49–146

```
51 Объявляет — const double SquareTolerance = FMath::Square(Tolerance);
52 Объявляет — const double WeigthTolerance = 3 * Tolerance;
54 Объявляет — int32 VertexNum = (int32)VerticesToMerge.Num();
56 Объявляет — TArray<double> VerticesWeight;
57 Вызывает VerticesWeight.Reserve(VertexNum)
59 Объявляет — TArray<int32> SortedVertexIndices;
60 Вызывает SortedVertexIndices.Reserve(VertexNum)
62 Ветка препроцессора — #ifdef DEBUG_MERGE_COINCIDENT_VERTICES
63   Объявляет — F3DDebugSession _(TEXT("Merge Coincident Vertices"));
64   Перебор — for (const FTopologicalVertex* Vertex : VerticesToMerge)
66     Объявляет — F3DDebugSession A(*FString::Printf(TEXT("Vertex %d"), Vertex->GetId()));
67     Вызывает Display(*Vertex)
71 Перебор — for (FTopologicalVertex* Vertex : VerticesToMerge)
73   Вызывает VerticesWeight.Add(FVectorUtil::DiagonalAxisCoordinate(Vertex->GetCoordinates()))
76 Цикл — for (int32 Index = 0; Index < VerticesToMerge.Num(); ++Index)
78   Вызывает SortedVertexIndices.Add(Index)
80 Вызывает SortedVertexIndices.Sort([&VerticesWeight](const int32& Index1, const int32& Index2) { return VerticesWeight[Index1] < VerticesWeight[Index2]; })
82 Цикл — for (int32 IndexI = 0; IndexI < VertexNum; ++IndexI)
84   Объявляет — FTopologicalVertex* Vertex = VerticesToMerge[SortedVertexIndices[IndexI]];
85   Если (Vertex->HasMarker1())
87     Переходит к следующей итерации — continue;
90   Вызывает ensureCADKernel(Vertex->IsActiveEntity())
92   Вызывает Vertex->SetMarker1()
94   Объявляет — double VertexWeigth = VerticesWeight[SortedVertexIndices[IndexI]];
95   Объявляет — FVector Barycenter = Vertex->GetBarycenter();
97   Цикл — for (int32 IndexJ = IndexI + 1; IndexJ < VertexNum; ++IndexJ)
99     Объявляет — FTopologicalVertex* OtherVertex = VerticesToMerge[SortedVertexIndices[IndexJ]];
100     Если (OtherVertex->HasMarker1())
102       Переходит к следующей итерации — continue;
105     Объявляет — double OtherVertexWeigth = VerticesWeight[SortedVertexIndices[IndexJ]];
106     Если ((OtherVertexWeigth - VertexWeigth) > WeigthTolerance)
108       Выходит из ближайшего цикла или switch — break;
111     Объявляет — double DistanceSqr = OtherVertex->GetLinkActiveEntity()->SquareDistance(Barycenter);
112     Если (DistanceSqr < SquareTolerance)
114       Вызывает OtherVertex->SetMarker1()
115       Вызывает Vertex->Link(*OtherVertex)
116       Записывает в Barycenter значение Vertex->GetBarycenter()
121 Перебор — for (FTopologicalVertex* Vertex : VerticesToMerge)
123   Вызывает Vertex->ResetMarker1()
126 Объявляет — TArray<FTopologicalVertex*> ActiveVertices;
127 Вызывает ActiveVertices.Reserve(VertexNum)
129 Перебор — for (FTopologicalVertex* Vertex : VerticesToMerge)
131   Объявляет — FTopologicalVertex& ActiveVertex = *Vertex->GetLinkActiveEntity();
132   Если (ActiveVertex.HasMarker1())
134     Переходит к следующей итерации — continue;
136   Вызывает ActiveVertex.SetMarker1()
137   Вызывает ActiveVertices.Add(&ActiveVertex)
140 Перебор — for (FTopologicalVertex* Vertex : ActiveVertices)
142   Вызывает Vertex->ResetMarker1()
145 Вызывает Swap(ActiveVertices, VerticesToMerge)
```

<a id="sym-1275521"></a>

## UE::CADKernel::TopomakerTools::MergeCoincidentVertices::__anon3c31bae60102

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 80 · function

```
UE::CADKernel::TopomakerTools::MergeCoincidentVertices::__anon3c31bae60102(const int32& Index1, const int32& Index2)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [&VerticesWeight]
80 Возвращает VerticesWeight[Index1] < VerticesWeight[Index2]
```

<a id="sym-1275522"></a>

## UE::CADKernel::TopomakerTools::SplitAndLink

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 148 · function

```
FTopologicalVertex * UE::CADKernel::TopomakerTools::SplitAndLink(FTopologicalVertex & StartVertex,FTopologicalEdge & EdgeToLink,FTopologicalEdge & EdgeToSplit,double SquareSewTolerance,double SquareMinEdgeLength)
```

AST · строки 148–237

```
150 Объявляет — FTopologicalVertex* VertexToLink = EdgeToLink.GetOtherVertex(StartVertex);
151 Объявляет — FTopologicalVertex* EndVertex = EdgeToSplit.GetOtherVertex(StartVertex);
153 Объявляет — double SquareDistanceToVertexToLink = EndVertex->SquareDistanceBetweenBarycenters(*VertexToLink);
154 Если (SquareDistanceToVertexToLink < SquareMinEdgeLength)
156   Вызывает VertexToLink->Link(*EndVertex)
157   Вызывает EdgeToLink.Link(EdgeToSplit)
158   Возвращает &VertexToLink->GetLinkActiveEntity().Get()
161 Объявляет — double SquareDistanceToStartVertex = StartVertex.SquareDistanceBetweenBarycenters(*VertexToLink);
162 Если (SquareDistanceToStartVertex < SquareMinEdgeLength)
164   Вызывает VertexToLink->Link(StartVertex)
165   Вызывает EdgeToLink.SetAsDegenerated()
166   Возвращает &VertexToLink->GetLinkActiveEntity().Get()
169 Объявляет — FVector ProjectedPoint;
170 Объявляет — double UProjectedPoint = EdgeToSplit.ProjectPoint(VertexToLink->GetBarycenter(), ProjectedPoint);
172 Объявляет — double SquareDistanceToProjectedPoint = FVector::DistSquared(ProjectedPoint, VertexToLink->GetBarycenter());
173 Если (SquareDistanceToProjectedPoint > SquareSewTolerance)
175   Возвращает nullptr
178 Объявляет — double SquareDistanceToOtherPoint = FVector::DistSquared(ProjectedPoint, EndVertex->GetBarycenter());
179 Если (FMath::IsNearlyEqual(UProjectedPoint, EdgeToSplit.GetBoundary().GetMax(), UE_DOUBLE_SMALL_NUMBER) || SquareDistanceToOtherPoint < SquareMinEdgeLength)
182   Вызывает VertexToLink->Link(*EndVertex)
183   Вызывает EdgeToLink.Link(EdgeToSplit)
184   Возвращает &VertexToLink->GetLinkActiveEntity().Get()
187 Записывает в SquareDistanceToProjectedPoint значение FVector::DistSquared(ProjectedPoint, StartVertex.GetBarycenter())
188 Если (FMath::IsNearlyEqual(UProjectedPoint, EdgeToSplit.GetBoundary().GetMin(), UE_DOUBLE_SMALL_NUMBER) || SquareDistanceToProjectedPoint < SquareMinEdgeLength)
190   Вызывает VertexToLink->Link(StartVertex)
191   Вызывает EdgeToLink.SetAsDegenerated()
192   Возвращает &VertexToLink->GetLinkActiveEntity().Get()
195 Объявляет — TArray<FTopologicalVertex*> NewTwinVertices;
196 Если (EdgeToSplit.GetTwinEntityCount() > 1)
198   Объявляет — TArray<FTopologicalEdge*> TwinEdges = EdgeToSplit.GetTwinEntities();
199   Вызывает EdgeToSplit.UnlinkTwinEntities()
200   Перебор — for (FTopologicalEdge* TwinEdge : TwinEdges)
202     Если (TwinEdge != &EdgeToSplit)
204       Объявляет — FTopologicalVertex* NewVertex = SplitAndLink(StartVertex, EdgeToLink, *TwinEdge, SquareSewTolerance, SquareMinEdgeLength);
205       Если (NewVertex)
207         Вызывает NewTwinVertices.Add(NewVertex)
216 Объявляет — bool bKeepStartVertexConnectivity = (StartVertex.GetLink() == EdgeToSplit.GetStartVertex()->GetLink());
218 Объявляет — TSharedPtr<FTopologicalEdge> NewEdge;
219 Объявляет — FTopologicalVertex* NewVertex = EdgeToSplit.SplitAt(UProjectedPoint, ProjectedPoint, bKeepStartVertexConnectivity, NewEdge);
220 Если (!NewVertex)
222   Возвращает nullptr
225 Вызывает VertexToLink->Link(*NewVertex)
226 Вызывает EdgeToLink.Link(EdgeToSplit)
228 Если (NewTwinVertices.Num() > 0)
230   Перебор — for (FTopologicalVertex* Vertex : NewTwinVertices)
232     Вызывает NewVertex->Link(*Vertex)
236 Возвращает NewVertex
```

<a id="sym-1275523"></a>

## UE::CADKernel::TopomakerTools::StitchParallelEdgesFrom

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 239 · function

```
FTopologicalVertex * UE::CADKernel::TopomakerTools::StitchParallelEdgesFrom(FTopologicalVertex * Vertex,double SewTolerance,double MinEdgeLength,bool bProhibitSewingEdgesOfSameFace)
```

AST · строки 239–395

```
241 Объявляет — double SquareTolerance = FMath::Square(SewTolerance);
242 Объявляет — double SquareMinEdgeLength = FMath::Square(MinEdgeLength);
244 Объявляет — TArray<FTopologicalEdge*> ConnectedEdges;
245 Вызывает Vertex->GetConnectedEdges(ConnectedEdges)
246 Объявляет — const int32 ConnectedEdgeCount = ConnectedEdges.Num();
247 Если (ConnectedEdgeCount == 1)
249   Возвращает nullptr
252 Ветка препроцессора — #ifdef DEBUG_STITCH_PARALLEL_EDGES_FROM
254   Объявляет — F3DDebugSession B(*FString::Printf(TEXT("Vertex %d"), Vertex->GetId()));
256   Объявляет — F3DDebugSession A(*FString::Printf(TEXT("Vertex %d"), Vertex->GetId()));
257   Вызывает Display(*Vertex)
259   Перебор — for (const FTopologicalEdge* Edge : ConnectedEdges)
261     Объявляет — F3DDebugSession A(*FString::Printf(TEXT("Edge %d"), Edge->GetId()));
262     Объявляет — int32 TwinCount = Edge->GetTwinEntityCount();
263     Объявляет — EVisuProperty Property = EVisuProperty::RedCurve;
264     Выбор ветви — switch (TwinCount)
266       Ветка 1
267         Записывает в Property значение EVisuProperty::BorderEdge
268         Выходит из ближайшего цикла или switch — break;
269       Ветка 2
270         Записывает в Property значение EVisuProperty::BlueCurve
271         Выходит из ближайшего цикла или switch — break;
272       Ветка default
273         Выходит из ближайшего цикла или switch — break;
275     Вызывает Display(*Edge, Property)
277   Вызывает Wait()
281 Цикл — for (int32 EdgeI = 0; EdgeI < ConnectedEdgeCount - 1; ++EdgeI)
283   Объявляет — FTopologicalEdge* Edge = ConnectedEdges[EdgeI];
284   Вызывает ensureCADKernel(Edge->GetLoop() != nullptr)
286   Если (Edge->IsDegenerated())
288     Переходит к следующей итерации — continue;
291   Если (!Edge->IsActiveEntity())
293     Переходит к следующей итерации — continue;
295   Объявляет — bool bFirstEdgeBorder = Edge->IsBorder();
297   Цикл — for (int32 EdgeJ = EdgeI + 1; EdgeJ < ConnectedEdgeCount; ++EdgeJ)
299     Объявляет — FTopologicalEdge* SecondEdge = ConnectedEdges[EdgeJ];
300     Если (SecondEdge->IsDegenerated())
302       Переходит к следующей итерации — continue;
304     Если (!SecondEdge->IsActiveEntity())
306       Переходит к следующей итерации — continue;
308     Объявляет — bool bSecondEdgeBorder = SecondEdge->IsBorder();
311     Если (!bFirstEdgeBorder && !bSecondEdgeBorder)
313       Переходит к следующей итерации — continue;
316     Если (bProhibitSewingEdgesOfSameFace)
318       Объявляет — bool bVoidSelection = false;
319       Перебор — for (FTopologicalEdge* FirstEdgeTwin : Edge->GetTwinEntities())
321         Объявляет — FTopologicalFace* FirstEdgeFace = FirstEdgeTwin->GetFace();
322         Перебор — for (FTopologicalEdge* SecondEdgeTwin : SecondEdge->GetTwinEntities())
324           Если (FirstEdgeFace == SecondEdgeTwin->GetFace())
326             Записывает в bVoidSelection значение true
327             Выходит из ближайшего цикла или switch — break;
331       Если (bVoidSelection)
333         Переходит к следующей итерации — continue;
337     Объявляет — FVector StartTangentEdge = Edge->GetTangentAt(*Vertex);
338     Объявляет — FVector StartTangentOtherEdge = SecondEdge->GetTangentAt(*Vertex);
340     Объявляет — double CosAngle = FVectorUtil::ComputeCosinus(StartTangentEdge, StartTangentOtherEdge);
341     Если (CosAngle < UE_DOUBLE_HALF_SQRT_3)
343       Переходит к следующей итерации — continue;
346     Ветка препроцессора — #ifdef DEBUG_STITCH_PARALLEL_EDGES_FROM
348       Объявляет — F3DDebugSession B(*FString::Printf(TEXT("StitchParallelEdges")));
350       Объявляет — F3DDebugSession A(*FString::Printf(TEXT("Edge %d"), Edge->GetId()));
351       Вызывает Display(*Edge)
354       Объявляет — F3DDebugSession A(*FString::Printf(TEXT("SecondEdge %d"), SecondEdge->GetId()));
355       Вызывает Display(*SecondEdge, EVisuProperty::RedCurve)
357       Вызывает Wait()
361     Объявляет — FTopologicalVertex& EndVertex = *Edge->GetOtherVertex(*Vertex)->GetLinkActiveEntity();
362     Объявляет — FTopologicalVertex& SecondEdgeEndVertex = *SecondEdge->GetOtherVertex(*Vertex)->GetLinkActiveEntity();
364     Если (&EndVertex == &SecondEdgeEndVertex && Edge->IsLinkableTo(*SecondEdge, MinEdgeLength))
367       Вызывает Edge->Link(*SecondEdge)
369     Иначе
371       Объявляет — double EdgeLength = Edge->Length();
372       Объявляет — double SecondEdgeLength = SecondEdge->Length();
374       Объявляет — FTopologicalVertex* OtherVertex = nullptr;
375       Объявляет — FTopologicalVertex* NewVertex = nullptr;
376       Если (EdgeLength < SecondEdgeLength)
378         Записывает в OtherVertex значение &SecondEdgeEndVertex
379         Записывает в NewVertex значение SplitAndLink(*Vertex, *Edge, *SecondEdge, SquareTolerance, SquareMinEdgeLength)
381       Иначе
383         Записывает в OtherVertex значение &EndVertex
384         Записывает в NewVertex значение SplitAndLink(*Vertex, *SecondEdge, *Edge, SquareTolerance, SquareMinEdgeLength)
387       Если (NewVertex && !Vertex->IsLinkedTo(*NewVertex) && !OtherVertex->IsLinkedTo(*NewVertex))
389         Возвращает NewVertex
394 Возвращает nullptr
```

<a id="sym-1275524"></a>

## UE::CADKernel::TopomakerTools::StitchParallelEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 397 · function

```
void UE::CADKernel::TopomakerTools::StitchParallelEdges(TArray<FTopologicalVertex * > & VerticesToProcess,double SewTolerance,double MinEdgeLength,bool bProhibitSewingEdgesOfSameFace)
```

AST · строки 397–416

```
399 Объявляет — double SquareTolerance = FMath::Square(SewTolerance);
400 Объявляет — double SquareMinEdgeLength = FMath::Square(MinEdgeLength);
402 Цикл — for (int32 VertexI = 0; VertexI < VerticesToProcess.Num(); ++VertexI)
404   Объявляет — FTopologicalVertex* Vertex = VerticesToProcess[VertexI];
406   Если (!Vertex || Vertex->IsDeleted() || !Vertex->IsBorderVertex())
408     Переходит к следующей итерации — continue;
411   Цикл с условием — while (Vertex)
413     Записывает в Vertex значение StitchParallelEdgesFrom(Vertex, SewTolerance, MinEdgeLength, bProhibitSewingEdgesOfSameFace)
```

<a id="sym-1275525"></a>

## UE::CADKernel::TopomakerTools::MergeCoincidentEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 421 · function

```
void UE::CADKernel::TopomakerTools::MergeCoincidentEdges(FTopologicalEdge * Edge,double MinEdgeLength)
```

AST · строки 421–470

```
423 Объявляет — const FTopologicalVertex& StartVertex = *Edge->GetStartVertex()->GetLinkActiveEntity();
424 Объявляет — const FTopologicalVertex& EndVertex = *Edge->GetEndVertex()->GetLinkActiveEntity();
425 Если (&StartVertex == &EndVertex && Edge->Length() < MinEdgeLength)
427   Если (Edge->GetTwinEntityCount() > 1)
429     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Face %d Edge %d was self connected\n", Edge->GetFace()->GetId(), Edge->GetId())
430     Вызывает Edge->GetStartVertex()->UnlinkTo(*Edge->GetEndVertex())
432   Иначе
434     Вызывает Edge->SetAsDegenerated()
435     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Face %d Edge %d is set as degenerated\n", Edge->GetFace()->GetId(), Edge->GetId())
437   Завершает вызов без значения
440 Объявляет — TArray<FTopologicalEdge*> ConnectedEdges;
441 Вызывает StartVertex.GetConnectedEdges(EndVertex, ConnectedEdges)
442 Объявляет — const int32 ConnectedEdgeCount = ConnectedEdges.Num();
443 Если (ConnectedEdgeCount == 1)
445   Завершает вызов без значения
448 Объявляет — const bool bFirstEdgeBorder = Edge->IsBorder();
450 Перебор — for (FTopologicalEdge* SecondEdge : ConnectedEdges)
452   Если (SecondEdge == Edge || !SecondEdge->IsActiveEntity() || SecondEdge->IsDegenerated())
454     Переходит к следующей итерации — continue;
457   Объявляет — const bool bSecondEdgeBorder = Edge->IsBorder();
460   Если (!bFirstEdgeBorder && !bSecondEdgeBorder)
462     Переходит к следующей итерации — continue;
465   Если (Edge->GetFace() != SecondEdge->GetFace() && Edge->IsLinkableTo(*SecondEdge, MinEdgeLength))
467     Вызывает Edge->Link(*SecondEdge)
```

<a id="sym-1275526"></a>

## UE::CADKernel::TopomakerTools::MergeCoincidentEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 472 · function

```
void UE::CADKernel::TopomakerTools::MergeCoincidentEdges(TArray<FTopologicalEdge * > & EdgesToProcess,double MinEdgeLength)
```

AST · строки 472–482

```
474 Перебор — for (FTopologicalEdge* Edge : EdgesToProcess)
476   Если (Edge->IsDegenerated() || !Edge->IsBorder())
478     Переходит к следующей итерации — continue;
480   Вызывает MergeCoincidentEdges(Edge, MinEdgeLength)
```

<a id="sym-1275527"></a>

## UE::CADKernel::TopomakerTools::MergeCoincidentEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 484 · function

```
void UE::CADKernel::TopomakerTools::MergeCoincidentEdges(TArray<FTopologicalVertex * > & VerticesToProcess,double MinEdgeLength)
```

AST · строки 484–518

```
486 Перебор — for (FTopologicalVertex* Vertex : VerticesToProcess)
488   Если (Vertex->IsDeleted() || !Vertex->IsActiveEntity() || Vertex->HasMarker1())
490     Переходит к следующей итерации — continue;
492   Вызывает Vertex->SetMarker1()
494   Объявляет — TArray<FTopologicalEdge*> ConnectedEdges;
495   Вызывает Vertex->GetConnectedEdges(ConnectedEdges)
496   Объявляет — const int32 ConnectedEdgeCount = ConnectedEdges.Num();
497   Если (ConnectedEdgeCount == 1)
499     Переходит к следующей итерации — continue;
502   Цикл — for (int32 EdgeI = 0; EdgeI < ConnectedEdgeCount - 1; ++EdgeI)
504     Объявляет — FTopologicalEdge* Edge = ConnectedEdges[EdgeI];
505     Если (!Edge->IsActiveEntity() || Edge->IsDegenerated())
507       Переходит к следующей итерации — continue;
510     Вызывает MergeCoincidentEdges(Edge, MinEdgeLength)
514 Перебор — for (FTopologicalVertex* Vertex : VerticesToProcess)
516   Вызывает Vertex->ResetMarker1()
```

<a id="sym-1275528"></a>

## UE::CADKernel::TopomakerTools::GetVertices

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 520 · function

```
void UE::CADKernel::TopomakerTools::GetVertices(const TArray<FTopologicalEdge * > & InEdges,TArray<FTopologicalVertex * > & OutVertices)
```

AST · строки 520–558

```
522 Вызывает OutVertices.Reset(InEdges.Num())
524 Перебор — for (const FTopologicalEdge* Edge : InEdges)
526   Если (!Edge || Edge->IsDeleted())
528     Переходит к следующей итерации — continue;
531   Вызывает Edge->GetStartVertex()->GetLinkActiveEntity()->ResetMarker1()
532   Вызывает Edge->GetEndVertex()->GetLinkActiveEntity()->ResetMarker1()
535 Перебор — for (const FTopologicalEdge* Edge : InEdges)
537   Если (!Edge || Edge->IsDeleted())
539     Переходит к следующей итерации — continue;
542   Если (!Edge->GetStartVertex()->GetLinkActiveEntity()->HasMarker1())
544     Вызывает Edge->GetStartVertex()->GetLinkActiveEntity()->SetMarker1()
545     Вызывает OutVertices.Add(&*Edge->GetStartVertex()->GetLinkActiveEntity())
547   Если (!Edge->GetEndVertex()->GetLinkActiveEntity()->HasMarker1())
549     Вызывает Edge->GetEndVertex()->GetLinkActiveEntity()->SetMarker1()
550     Вызывает OutVertices.Add(&*Edge->GetEndVertex()->GetLinkActiveEntity())
554 Перебор — for (FTopologicalVertex* Vertex : OutVertices)
556   Вызывает Vertex->ResetMarker1()
```

<a id="sym-1275529"></a>

## UE::CADKernel::FTopomaker::FTopomaker

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 562 · function

```
UE::CADKernel::FTopomaker::FTopomaker(FSession & InSession,const FTopomakerOptions & InOptions)
```

AST · строки 562–585

```
563 Инициализирует — : Session(InSession)
565 Вызывает SetTolerance(InOptions)
567 Объявляет — int32 ShellCount = 0;
568 Перебор — for (const TSharedPtr<FBody>& Body : Session.GetModel().GetBodies())
570   Обновляет ShellCount операцией += с Body->GetShells().Num()
572 Вызывает Shells.Reserve(ShellCount)
574 Перебор — for (const TSharedPtr<FBody>& Body : Session.GetModel().GetBodies())
576   Вызывает Body->CompleteMetaData()
577   Перебор — for (const TSharedPtr<FShell>& Shell : Body->GetShells())
579     Вызывает Shell->PropagateBodyOrientation()
580     Вызывает Shells.Add(Shell.Get())
584 Вызывает InitFaces()
```

<a id="sym-1275530"></a>

## UE::CADKernel::FTopomaker::FTopomaker

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 587 · function

```
UE::CADKernel::FTopomaker::FTopomaker(FSession & InSession,const TArray<TSharedPtr<FShell>> & InShells,const FTopomakerOptions & InOptions)
```

AST · строки 587–599

```
588 Инициализирует — : Session(InSession)
590 Вызывает SetTolerance(InOptions)
592 Вызывает Shells.Reserve(InShells.Num())
593 Перебор — for (const TSharedPtr<FShell>& Shell : InShells)
595   Вызывает Shell->PropagateBodyOrientation()
596   Вызывает Shells.Add(Shell.Get())
598 Вызывает InitFaces()
```

<a id="sym-1275531"></a>

## UE::CADKernel::FTopomaker::FTopomaker

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 601 · function

```
UE::CADKernel::FTopomaker::FTopomaker(FSession & InSession,const TArray<TSharedPtr<FTopologicalFace>> & InFaces,const FTopomakerOptions & InOptions)
```

AST · строки 601–611

```
602 Инициализирует — : Session(InSession)
604 Вызывает SetTolerance(InOptions)
606 Вызывает Faces.Reserve(InFaces.Num())
607 Перебор — for (const TSharedPtr<FTopologicalFace>& Face : InFaces)
609   Вызывает Faces.Add(Face)
```

<a id="sym-1275532"></a>

## UE::CADKernel::FTopomaker::InitFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 613 · function

```
void UE::CADKernel::FTopomaker::InitFaces()
```

AST · строки 613–634

```
615 Объявляет — int32 FaceCount = 0;
616 Перебор — for (FShell* Shell : Shells)
618   Обновляет FaceCount операцией += с Shell->FaceCount()
620 Вызывает Faces.Reserve(FaceCount)
622 Перебор — for (FShell* Shell : Shells)
624   Перебор — for (const FOrientedFace& Face : Shell->GetFaces())
626     Вызывает Faces.Add(Face.Entity)
630 Перебор — for (const TSharedPtr<FTopologicalFace>& Face : Faces)
632   Вызывает Face->ResetMarkers()
```

<a id="sym-1275533"></a>

## UE::CADKernel::FTopomaker::EmptyShells

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 636 · function

```
void UE::CADKernel::FTopomaker::EmptyShells()
```

AST · строки 636–642

```
638 Перебор — for (FShell* Shell : Shells)
640   Вызывает Shell->RemoveFaces()
```

<a id="sym-1275534"></a>

## UE::CADKernel::FTopomaker::Sew

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 644 · function

```
void UE::CADKernel::FTopomaker::Sew()
```

AST · строки 644–699

```
646 Объявляет — TArray<FTopologicalVertex*> BorderVertices;
647 Вызывает GetBorderVertices(BorderVertices)
648 Вызывает TopomakerTools::MergeCoincidentVertices(BorderVertices, SewTolerance)
650 Вызывает CheckSelfConnectedEdge(EdgeLengthTolerance, BorderVertices)
654 Вызывает TopomakerTools::MergeCoincidentEdges(BorderVertices, EdgeLengthTolerance)
657 Вызывает BorderVertices.Reset()
658 Вызывает GetBorderVertices(BorderVertices)
659 Вызывает TopomakerTools::StitchParallelEdges(BorderVertices, SewTolerance, EdgeLengthTolerance, /*bProhibitSewingEdgesOfSameFace*/ false)
661 Объявляет — const bool bForceJoining = SewOption::IsForceJoining(SewOptions);
662 Если (bForceJoining)
664   Вызывает BorderVertices.Empty(BorderVertices.Num())
665   Вызывает GetBorderVertices(BorderVertices)
666   Вызывает TopomakerTools::MergeCoincidentVertices(BorderVertices, SewToleranceToForceJoin)
668   Вызывает CheckSelfConnectedEdge(EdgeLengthTolerance, BorderVertices)
671   Вызывает BorderVertices.Reset()
672   Вызывает GetBorderVertices(BorderVertices)
673   Вызывает TopomakerTools::MergeCoincidentEdges(BorderVertices, LargeEdgeLengthTolerance)
676   Вызывает BorderVertices.Reset()
677   Вызывает GetBorderVertices(BorderVertices)
678   Вызывает TopomakerTools::StitchParallelEdges(BorderVertices, SewToleranceToForceJoin, LargeEdgeLengthTolerance, /*bProhibitSewingEdgesOfSameFace*/ true)
681 Если (SewOption::IsRemoveDuplicatedFaces(SewOptions))
683   Вызывает RemoveDuplicatedFaces()
686 Если (SewOption::IsRemoveThinFaces(SewOptions))
688   Вызывает RemoveThinFaces()
690   Вызывает BorderVertices.Reset()
691   Вызывает GetBorderVertices(BorderVertices)
693   Вызывает TopomakerTools::MergeCoincidentEdges(BorderVertices, bForceJoining ? LargeEdgeLengthTolerance : EdgeLengthTolerance)
695   Вызывает TopomakerTools::StitchParallelEdges(BorderVertices, bForceJoining ? SewToleranceToForceJoin : SewTolerance, bForceJoining ? LargeEdgeLengthTolerance : EdgeLengthTolerance, /*bProhibitSewingEdgesOfSameFace*/ true)
698 Вызывает ResetMarkersOfFaces()
```

<a id="sym-1275535"></a>

## UE::CADKernel::FTopomaker::GetVertices

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 701 · function

```
void UE::CADKernel::FTopomaker::GetVertices(TArray<FTopologicalVertex * > & Vertices)
```

AST · строки 701–735

```
703 Вызывает Vertices.Empty(10 * Faces.Num())
705 Перебор — for (TSharedPtr<FTopologicalFace> Face : Faces)
707   Если (Face->IsDeletedOrDegenerated())
709     Переходит к следующей итерации — continue;
712   Перебор — for (TSharedPtr<FTopologicalLoop> Loop : Face->GetLoops())
714     Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
716       Объявляет — const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity;
718       Если (!Edge->GetStartVertex()->GetLinkActiveEntity()->HasMarker1())
720         Вызывает Edge->GetStartVertex()->GetLinkActiveEntity()->SetMarker1()
721         Вызывает Vertices.Add(&*Edge->GetStartVertex()->GetLinkActiveEntity())
723       Если (!Edge->GetEndVertex()->GetLinkActiveEntity()->HasMarker1())
725         Вызывает Edge->GetEndVertex()->GetLinkActiveEntity()->SetMarker1()
726         Вызывает Vertices.Add(&*Edge->GetEndVertex()->GetLinkActiveEntity())
731 Перебор — for (FTopologicalVertex* Vertex : Vertices)
733   Вызывает Vertex->ResetMarker1()
```

<a id="sym-1275536"></a>

## UE::CADKernel::FTopomaker::GetBorderVertices

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 737 · function

```
void UE::CADKernel::FTopomaker::GetBorderVertices(TArray<FTopologicalVertex * > & BorderVertices)
```

AST · строки 737–751

```
739 Объявляет — TArray<FTopologicalVertex*> Vertices;
740 Вызывает GetVertices(Vertices)
742 Вызывает BorderVertices.Empty(Vertices.Num())
744 Перебор — for (FTopologicalVertex* Vertex : Vertices)
746   Если (Vertex->IsBorderVertex())
748     Вызывает BorderVertices.Add(Vertex)
```

<a id="sym-1275537"></a>

## UE::CADKernel::FTopomaker::MergeUnconnectedSuccessiveEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 753 · function

```
void UE::CADKernel::FTopomaker::MergeUnconnectedSuccessiveEdges()
```

AST · строки 753–847

```
755 Перебор — for (TSharedPtr<FTopologicalFace> FacePtr : Faces)
757   Если (!FacePtr.IsValid())
759     Переходит к следующей итерации — continue;
762   Объявляет — FTopologicalFace* Face = FacePtr.Get();
764   Объявляет — TArray<TArray<FOrientedEdge>> ArrayOfCandidates;
765   Вызывает ArrayOfCandidates.Reserve(10)
768   Перебор — for (TSharedPtr<FTopologicalLoop> Loop : Face->GetLoops())
770     Объявляет — TArray<FOrientedEdge>& Edges = Loop->GetEdges();
771     Объявляет — int32 EdgeCount = Edges.Num();
775     Объявляет — int32 EndIndex = EdgeCount;
777     Объявляет — TSharedPtr<FTopologicalVertex> EndVertex;
778     Тело цикла — do
780       Операция — EndIndex--
781       Записывает в EndVertex значение Edges[EndIndex].Direction == EOrientation::Front ? Edges[EndIndex].Entity->GetEndVertex() : Edges[EndIndex].Entity->GetStartVertex()
778     Условие продолжения — (EndVertex->ConnectedEdgeCount() == 2 && EndIndex > 0)
784     Операция — EndIndex++
788     Объявляет — TArray<FOrientedEdge>* Candidates = &ArrayOfCandidates.Emplace_GetRef();
789     Вызывает Candidates->Reserve(10)
790     Объявляет — bool bCanStop = false;
791     Цикл — for (int32 Index = EndIndex; bCanStop == (Index != EndIndex); ++Index)
793       Если (Index == EdgeCount)
795         Записывает в Index значение 0
797       Записывает в bCanStop значение true
799       Объявляет — FOrientedEdge& Edge = Edges[Index];
800       Если (Edge.Entity->GetTwinEntityCount() == 1)
802         Объявляет — TSharedPtr<FTopologicalVertex> EndVertex = Edge.Direction == EOrientation::Front ? Edge.Entity->GetEndVertex() : Edge.Entity->GetStartVertex();
804         Объявляет — TArray<FTopologicalEdge*> ConnectedEdges;
805         Вызывает EndVertex->GetConnectedEdges(ConnectedEdges)
807         Объявляет — bool bEdgeIsNotTheLast = false;
808         Если (ConnectedEdges.Num() == 2)
811           Объявляет — FVector StartTangentEdge = ConnectedEdges[0]->GetTangentAt(*EndVertex);
812           Объявляет — FVector StartTangentOtherEdge = ConnectedEdges[1]->GetTangentAt(*EndVertex);
814           Объявляет — double CosAngle = FVectorUtil::ComputeCosinus(StartTangentEdge, StartTangentOtherEdge);
815           Если (CosAngle < -UE_DOUBLE_HALF_SQRT_3)
817             Записывает в bEdgeIsNotTheLast значение true
821         Если (bEdgeIsNotTheLast || Candidates->Num() > 0)
823           Вызывает Candidates->Add(Edges[Index])
826         Если (!bEdgeIsNotTheLast && Candidates->Num() > 0)
828           Записывает в Candidates значение &ArrayOfCandidates.Emplace_GetRef()
829           Вызывает Candidates->Reserve(10)
837   Перебор — for (TArray<FOrientedEdge>& Candidates : ArrayOfCandidates)
839     Если (Candidates.Num())
841       Объявляет — TSharedRef<FTopologicalVertex> StartVertex = Candidates[0].Direction == EOrientation::Front ? Candidates[0].Entity->GetStartVertex() : Candidates[0].Entity->GetEndVertex();
842       Объявляет — TSharedRef<FTopologicalVertex> EndVertex = Candidates.Last().Direction == EOrientation::Front ? Candidates.Last().Entity->GetEndVertex() : Candidates.Last().Entity->GetStartVertex();
843       Вызывает FTopologicalEdge::CreateEdgeByMergingEdges(LargeEdgeLengthTolerance, Candidates, StartVertex, EndVertex)
```

<a id="sym-1275538"></a>

## UE::CADKernel::FTopomaker::RemoveIsolatedEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 849 · function

```
void UE::CADKernel::FTopomaker::RemoveIsolatedEdges()
```

AST · строки 849–870

```
851 Объявляет — TArray<FTopologicalEdge*> IsolatedEdges;
853 Объявляет — TArray<FTopologicalVertex*> Vertices;
854 Вызывает GetVertices(Vertices)
856 Перебор — for (const FTopologicalVertex* Vertex : Vertices)
858   Перебор — for (const FTopologicalVertex* TwinVertex : Vertex->GetTwinEntities())
860     Объявляет — TArray<FTopologicalEdge*> Edges = Vertex->GetDirectConnectedEdges();
861     Перебор — for (FTopologicalEdge* Edge : Edges)
863       Если (Edge->GetLoop() == nullptr)
865         Вызывает IsolatedEdges.Add(Edge)
```

<a id="sym-1275539"></a>

## UE::CADKernel::SplitVertexLinkByShell

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 872 · function

```
void UE::CADKernel::SplitVertexLinkByShell(FTopologicalVertex * InVertex)
```

AST · строки 872–925

```
874 Объявляет — TMap<const FShell*, TArray<FTopologicalVertex*>> ShellToVertices;
876 Объявляет — const TArray<FTopologicalVertex*>& Twins = InVertex->GetTwinEntities();
877 Вызывает ShellToVertices.Reserve(Twins.Num())
879 Перебор — for (FTopologicalVertex* TwinVertex : Twins)
881   Объявляет — const FShell* OtherShell = (const FShell*)TwinVertex->GetDirectConnectedEdges()[0]->GetFace()->GetHost();
882   Объявляет — TArray<FTopologicalVertex*>& Vertices = ShellToVertices.FindOrAdd(OtherShell);
883   Вызывает Vertices.Add(TwinVertex)
886 Ветка препроцессора — #ifdef DEBUG_Split_Vertex_Link_By_Shell
888   Объявляет — F3DDebugSession B(*FString::Printf(TEXT("Shells")));
889   Перебор — for (TPair<const FShell*, TArray<FTopologicalVertex*>>& Pair : ShellToVertices)
891     Объявляет — F3DDebugSession B(*FString::Printf(TEXT("Shell to vertex")));
893     Объявляет — F3DDebugSession B(*FString::Printf(TEXT("Shell")));
894     Вызывает Display(*Pair.Key)
896     Объявляет — TArray<FTopologicalVertex*>& Vertices = Pair.Value;
897     Перебор — for (const FTopologicalVertex* Vertex : Vertices)
900       Объявляет — F3DDebugSession A(*FString::Printf(TEXT("Vertex %d"), Vertex->GetId()));
901       Вызывает Display(*Vertex)
902       Вызывает Display(*Vertex->GetDirectConnectedEdges()[0], EVisuProperty::RedPoint)
903       Вызывает Display(*Vertex->GetFace())
907   Вызывает Wait()
911 Вызывает InVertex->UnlinkTwinEntities()
913 Перебор — for (TPair<const FShell*, TArray<FTopologicalVertex*>>& Pair : ShellToVertices)
915   Объявляет — TArray<FTopologicalVertex*>& Vertices = Pair.Value;
916   Если (Vertices.Num() > 1)
918     Объявляет — FTopologicalVertex* FirstVertex = Vertices[0];
919     Перебор — for (FTopologicalVertex* TwinVertex : Vertices)
921       Вызывает FirstVertex->Link(*TwinVertex)
```

<a id="sym-1275540"></a>

## UE::CADKernel::FTopomaker::UnlinkNonManifoldVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 927 · function

```
void UE::CADKernel::FTopomaker::UnlinkNonManifoldVertex()
```

AST · строки 927–964

```
929 Объявляет — TArray<FTopologicalVertex*> Vertices;
930 Вызывает GetVertices(Vertices)
932 Объявляет — TArray<FTopologicalVertex*> VerticesToSplit;
933 Вызывает VerticesToSplit.Reserve(Vertices.Num())
935 Перебор — for (FTopologicalVertex* Vertex : Vertices)
937   Объявляет — const TArray<FTopologicalVertex*>& Twins = Vertex->GetTwinEntities();
938   Объявляет — const FShell* Shell = (const FShell*) Twins[0]->GetFace()->GetHost();
940   Перебор — for (const FTopologicalVertex* TwinVertex : Twins)
942     Объявляет — const FShell* OtherShell = (const FShell*)TwinVertex->GetDirectConnectedEdges()[0]->GetFace()->GetHost();
943     Если (OtherShell != Shell)
945       Объявляет — TSharedPtr<FTopologicalVertex> ActiveVertex = Vertex->GetLinkActiveEntity();
946       Если (!ActiveVertex->IsProcessed())
948         Вызывает VerticesToSplit.Add(ActiveVertex.Get())
949         Вызывает ActiveVertex->SetProcessedMarker()
955 Перебор — for (const FTopologicalVertex* Vertex : VerticesToSplit)
957   Вызывает Vertex->ResetProcessedMarker()
960 Перебор — for (FTopologicalVertex* Vertex : VerticesToSplit)
962   Вызывает SplitVertexLinkByShell(Vertex)
```

<a id="sym-1275541"></a>

## UE::CADKernel::FindBorderVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 966 · function

```
void UE::CADKernel::FindBorderVertex(const TArray<FTopologicalEdge * > & Edges,TArray<FTopologicalVertex * > & OutBorderVertices)
```

AST · строки 966–993

```
968 Вызывает OutBorderVertices.Reserve(Edges.Num())
970 Объявляет — TFunction<void(FTopologicalVertex&)> AddVertex = [&](FTopologicalVertex& Vertex) { if (!Vertex.GetLinkActiveEntity()->HasMarker1()) { OutBorderVertices.Add(&*Vertex.GetLinkActiveEntity()); Vertex.GetLinkActiveEntity()->SetMarker1(); } };
979 Перебор — for (FTopologicalEdge* Edge : Edges)
981   Если (Edge->IsBorder())
983     Вызывает AddVertex(*Edge->GetStartVertex())
984     Вызывает AddVertex(*Edge->GetEndVertex())
988 Перебор — for (FTopologicalVertex* Vertex : OutBorderVertices)
990   Вызывает Vertex->ResetMarker1()
```

<a id="sym-1275542"></a>

## UE::CADKernel::FindBorderVertex::__anon3c31bae60202

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 971 · function

```
UE::CADKernel::FindBorderVertex::__anon3c31bae60202(FTopologicalVertex& Vertex)
```

Лямбда AST · строки 971–977

```
970 Захват лямбды — [&]
972 Если (!Vertex.GetLinkActiveEntity()->HasMarker1())
974   Вызывает OutBorderVertices.Add(&*Vertex.GetLinkActiveEntity())
975   Вызывает Vertex.GetLinkActiveEntity()->SetMarker1()
```

<a id="sym-1275543"></a>

## UE::CADKernel::FTopomaker::RemoveThinFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 995 · function

```
void UE::CADKernel::FTopomaker::RemoveThinFaces()
```

AST · строки 995–1023

```
997 Объявляет — TArray<FTopologicalEdge*> BorderEdges;
998 Объявляет — TArray<FTopologicalVertex*> BorderVertices;
1001 Перебор — for (TSharedPtr<FTopologicalFace> Face : Faces)
1003   Если (Face->GetLoops().Num() == 0)
1005     Вызывает Face->SetDeletedMarker()
1006     Переходит к следующей итерации — continue;
1009   Объявляет — FFaceAnalyzer Analyer(*Face, ThinFaceWidth);
1010   Объявляет — double GapSize = 0;
1011   Если (Analyer.IsThinFace(GapSize))
1013     Вызывает Face->Remove(&BorderEdges)
1014     Вызывает Face->SetDeletedMarker()
1016     Вызывает TopomakerTools::GetVertices(BorderEdges, BorderVertices)
1017     Вызывает TopomakerTools::MergeCoincidentVertices(BorderVertices, GapSize * 1.2)
1018     Вызывает TopomakerTools::MergeCoincidentEdges(BorderEdges, GapSize * 1.2)
1020     Вызывает BorderEdges.Reset()
```

<a id="sym-1275544"></a>

## UE::CADKernel::FTopomaker::SetSelfConnectedEdgeDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1025 · function

```
void UE::CADKernel::FTopomaker::SetSelfConnectedEdgeDegenerated(TArray<FTopologicalVertex * > & Vertices)
```

AST · строки 1025–1043

```
1027 Перебор — for (const FTopologicalVertex* Vertex : Vertices)
1029   Перебор — for (const FTopologicalVertex* TwinVertex : Vertex->GetTwinEntities())
1031     Перебор — for (FTopologicalEdge* Edge : TwinVertex->GetDirectConnectedEdges())
1033       Если (Edge->GetStartVertex()->IsLinkedTo(Edge->GetEndVertex()))
1035         Если (!Edge->IsDegenerated() && Edge->Length() < 2 * SewTolerance)
1037           Вызывает Edge->SetAsDegenerated()
```

<a id="sym-1275545"></a>

## UE::CADKernel::FTopomaker::CheckSelfConnectedEdge

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1045 · function

```
void UE::CADKernel::FTopomaker::CheckSelfConnectedEdge(double MaxLengthOfDegeneratedEdge,TArray<FTopologicalVertex * > & OutBorderVertices)
```

AST · строки 1045–1082

```
1047 Объявляет — TFunction<void(FTopologicalVertex&)> AddVertexIfBorder = [&](FTopologicalVertex& Vertex) { TSharedRef<FTopologicalVertex> ActiveVertex = Vertex.GetLinkActiveEntity(); if (ActiveVertex->IsBorderVertex()) { OutBorderVertices.Add(&*ActiveVertex); } };
1056 Перебор — for (TSharedPtr<FTopologicalFace> Face : Faces)
1058   Перебор — for (TSharedPtr<FTopologicalLoop> Loop : Face->GetLoops())
1060     Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
1062       Объявляет — TSharedPtr<FTopologicalEdge> Edge = OrientedEdge.Entity;
1063       Если (Edge->GetStartVertex()->IsLinkedTo(Edge->GetEndVertex()))
1065         Если (!Edge->IsDegenerated() && Edge->Length() < MaxLengthOfDegeneratedEdge)
1067           Если (Edge->GetTwinEntityCount() > 1)
1069             Вызывает UE_LOGF(LogCADKernelBase, Warning, "Face %d Edge %d was self connected\n", Face->GetId(), Edge->GetId())
1070             Вызывает Edge->GetStartVertex()->UnlinkTo(*Edge->GetEndVertex())
1072           Иначе
1074             Вызывает Edge->SetAsDegenerated()
1075             Вызывает UE_LOGF(LogCADKernelBase, Warning, "Face %d Edge %d is set as degenerated\n", Face->GetId(), Edge->GetId())
```

<a id="sym-1275546"></a>

## UE::CADKernel::FTopomaker::CheckSelfConnectedEdge::__anon3c31bae60302

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1048 · function

```
UE::CADKernel::FTopomaker::CheckSelfConnectedEdge::__anon3c31bae60302(FTopologicalVertex& Vertex)
```

Лямбда AST · строки 1048–1054

```
1047 Захват лямбды — [&]
1049 Объявляет — TSharedRef<FTopologicalVertex> ActiveVertex = Vertex.GetLinkActiveEntity();
1050 Если (ActiveVertex->IsBorderVertex())
1052   Вызывает OutBorderVertices.Add(&*ActiveVertex)
```

<a id="sym-1275547"></a>

## UE::CADKernel::FTopomaker::SplitIntoConnectedShells

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1084 · function

```
void UE::CADKernel::FTopomaker::SplitIntoConnectedShells()
```

AST · строки 1084–1247

```
1086 Вызывает DeleteNonmanifoldLink()
1090 Объявляет — int32 TopologicalFaceCount = Faces.Num();
1094 Объявляет — TArray<FFaceSubset> SubShells;
1096 Объявляет — int32 ProcessFaceCount = 0;
1098 Объявляет — TArray<FTopologicalFace*> Front;
1099 Объявляет — TFunction<void(const FTopologicalFace&, FFaceSubset&)> GetNeighboringFaces = [&](const FTopologicalFace& Face, FFaceSubset& Shell) { for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops()) { for (const FOrientedEdge& OrientedEdge : Loop->GetEdges()) { const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity; if (Edge->GetTwinEntityCount() == 1) { if (!Edge->IsDegenerated()) { Shell.BorderEdgeCount++; } continue; } if (Edge->GetTwinEntityCount() > 2) { Shell.NonManifoldEdgeCount++; } for (FTopologicalEdge* NextEdge : Edge->GetTwinEntities()) { FTopologicalFace* NextFace = NextEdge->GetFace(); if ((NextFace == nullptr) || NextFace->IsNotToOrAlreadyProcess()) { continue; } NextFace->SetProcessedMarker(); Front.Add(NextFace); } } } };
1135 Объявляет — TFunction<void(FFaceSubset&)> PropagateFront = [&](FFaceSubset& Shell) { while (Front.Num()) { FTopologicalFace* Face = Front.Pop(); if (Face == nullptr) { continue; } Shell.Faces.Add(Face); GetNeighboringFaces(*Face, Shell); } };
1150 Вызывает SetToProcessMarkerOfFaces()
1152 Перебор — for (const TSharedPtr<FTopologicalFace>& Face : Faces)
1154   Если (Face->IsProcessedDeletedOrDegenerated())
1156     Переходит к следующей итерации — continue;
1159   Объявляет — FFaceSubset& Shell = SubShells.Emplace_GetRef();
1160   Вызывает Shell.Faces.Reserve(TopologicalFaceCount - ProcessFaceCount)
1161   Вызывает Front.Empty(TopologicalFaceCount)
1163   Вызывает Face->SetProcessedMarker()
1164   Вызывает Front.Add(Face.Get())
1165   Вызывает PropagateFront(Shell)
1166   Обновляет ProcessFaceCount операцией += с Shell.Faces.Num()
1168   Если (ProcessFaceCount == TopologicalFaceCount)
1170     Выходит из ближайшего цикла или switch — break;
1174 Вызывает ResetMarkersOfFaces()
1177 Перебор — for (FFaceSubset& FaceSubset : SubShells)
1179   Объявляет — TMap<FTopologicalShapeEntity*, int32> BodyToFaceCount;
1180   Объявляет — TMap<FTopologicalShapeEntity*, int32> ShellToFaceCount;
1181   Объявляет — TMap<uint32, int32> ColorToFaceCount;
1182   Объявляет — TMap<FString, int32> NameToFaceCount;
1184   Перебор — for (FTopologicalFace* Face : FaceSubset.Faces)
1186     Объявляет — FTopologicalShapeEntity* Shell = Face->GetHost();
1187     Объявляет — FTopologicalShapeEntity* Body = Shell->GetHost();
1189     Операция — ShellToFaceCount.FindOrAdd(Shell)++
1190     Операция — BodyToFaceCount.FindOrAdd(Body)++
1191     Операция — ColorToFaceCount.FindOrAdd(Face->GetColorId())++
1192     Операция — NameToFaceCount.FindOrAdd(Face->GetName())++
1195   Вызывает FaceSubset.SetMainShell(ShellToFaceCount)
1196   Вызывает FaceSubset.SetMainBody(BodyToFaceCount)
1197   Вызывает FaceSubset.SetMainName(NameToFaceCount)
1198   Вызывает FaceSubset.SetMainColor(ColorToFaceCount)
1201 Вызывает EmptyShells()
1204 Перебор — for (FFaceSubset FaceSubset : SubShells)
1206   Если (FaceSubset.MainShell != nullptr)
1208     Объявляет — FShell* Shell = (FShell*)FaceSubset.MainShell;
1209     Ветка препроцессора — #ifdef CADKERNEL_DEBUG
1210       Вызывает ensure(Shell->GetFaces().Num() == 0)
1212     Вызывает Shell->Add(FaceSubset.Faces)
1214   Иначе
1216     Объявляет — FBody* Body = (FBody*)FaceSubset.MainBody;
1217     Если (Body == nullptr)
1219       Объявляет — TSharedRef<FBody> SharedBody = FEntity::MakeShared<FBody>();
1220       Вызывает Session.GetModel().Add(SharedBody)
1221       Записывает в Body значение &SharedBody.Get()
1223       Вызывает Session.SpawnEntityIdent(*Body)
1224       Вызывает Body->SetName(FaceSubset.MainName)
1225       Вызывает Body->SetColorId(FaceSubset.MainColor)
1226       Вызывает Body->SetHostId(Body->GetId())
1229     Объявляет — TSharedRef<FShell> Shell = FEntity::MakeShared<FShell>();
1231     Вызывает Shells.Add(&*Shell)
1232     Вызывает Body->AddShell(Shell)
1233     Вызывает Session.SpawnEntityIdent(*Shell)
1235     Вызывает Shell->Add(FaceSubset.Faces)
1236     Вызывает Shell->SetName(FaceSubset.MainName)
1237     Вызывает Shell->SetColorId(FaceSubset.MainColor)
1238     Вызывает Shell->SetHostId(Shell->GetId())
1242 Вызывает UnlinkFromOther()
1243 Вызывает UnlinkNonManifoldVertex()
1245 Вызывает RemoveEmptyShells()
1246 Вызывает Session.GetModel().RemoveEmptyBodies()
```

<a id="sym-1275548"></a>

## UE::CADKernel::FTopomaker::SplitIntoConnectedShells::__anon3c31bae60402

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1100 · function

```
UE::CADKernel::FTopomaker::SplitIntoConnectedShells::__anon3c31bae60402(const FTopologicalFace& Face, FFaceSubset& Shell)
```

Лямбда AST · строки 1100–1133

```
1099 Захват лямбды — [&]
1101 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
1103   Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
1105     Объявляет — const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity;
1107     Если (Edge->GetTwinEntityCount() == 1)
1109       Если (!Edge->IsDegenerated())
1111         Операция — Shell.BorderEdgeCount++
1113       Переходит к следующей итерации — continue;
1116     Если (Edge->GetTwinEntityCount() > 2)
1118       Операция — Shell.NonManifoldEdgeCount++
1121     Перебор — for (FTopologicalEdge* NextEdge : Edge->GetTwinEntities())
1123       Объявляет — FTopologicalFace* NextFace = NextEdge->GetFace();
1124       Если ((NextFace == nullptr) || NextFace->IsNotToOrAlreadyProcess())
1126         Переходит к следующей итерации — continue;
1128       Вызывает NextFace->SetProcessedMarker()
1129       Вызывает Front.Add(NextFace)
```

<a id="sym-1275549"></a>

## UE::CADKernel::FTopomaker::SplitIntoConnectedShells::__anon3c31bae60502

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1136 · function

```
UE::CADKernel::FTopomaker::SplitIntoConnectedShells::__anon3c31bae60502(FFaceSubset& Shell)
```

Лямбда AST · строки 1136–1148

```
1135 Захват лямбды — [&]
1137 Цикл с условием — while (Front.Num())
1139   Объявляет — FTopologicalFace* Face = Front.Pop();
1140   Если (Face == nullptr)
1142     Переходит к следующей итерации — continue;
1145   Вызывает Shell.Faces.Add(Face)
1146   Вызывает GetNeighboringFaces(*Face, Shell)
```

<a id="sym-1275550"></a>

## UE::CADKernel::FTopomaker::RemoveEmptyShells

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1249 · function

```
void UE::CADKernel::FTopomaker::RemoveEmptyShells()
```

AST · строки 1249–1290

```
1251 Ветка препроцессора — #ifdef CADKERNEL_DEV
1253   Объявляет — FModel& Model = Session.GetModel();
1254   Перебор — for (const TSharedPtr<FBody>& Body : Model.GetBodies())
1256     Вызывает ensureCADKernel(!Body->HasMarker1())
1261 Объявляет — TArray<FBody*> Bodies;
1262 Вызывает Bodies.Reserve(Shells.Num())
1264 Объявляет — TArray<FShell*> NewShells;
1266 Перебор — for (FShell* Shell : Shells)
1268   Если (Shell->FaceCount() == 0)
1270     Объявляет — FBody* Body = (FBody*)Shell->GetHost();
1271     Если (Body != nullptr && !Body->HasMarker1())
1273       Вызывает Body->SetMarker1()
1274       Вызывает Bodies.Add(Body)
1276     Вызывает Shell->SetDeletedMarker()
1278   Иначе
1280     Вызывает NewShells.Add(Shell)
1283 Вызывает Swap(Shells, NewShells)
1285 Перебор — for (FBody* Body : Bodies)
1287   Вызывает Body->RemoveEmptyShell()
1288   Вызывает Body->ResetMarkers()
```

<a id="sym-1275551"></a>

## UE::CADKernel::FTopomaker::OrientShells

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1292 · function

```
void UE::CADKernel::FTopomaker::OrientShells()
```

AST · строки 1292–1298

```
1294 Перебор — for (FShell* Shell : Shells)
1296   Объявляет — int32 FaceSwapCount = Shell->Orient();
```

<a id="sym-1275552"></a>

## UE::CADKernel::FTopomaker::RemoveDuplicatedFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1300 · function

```
void UE::CADKernel::FTopomaker::RemoveDuplicatedFaces()
```

AST · строки 1300–1359

```
1302 Объявляет — TArray<FTopologicalFace*> NonManifoldFaces;
1303 Вызывает NonManifoldFaces.Reserve(Faces.Num() / 10)
1304 Перебор — for (TSharedPtr<FTopologicalFace>& FacePtr : Faces)
1306   Объявляет — FTopologicalFace& Face = *FacePtr;
1307   Если (Face.IsDeleted())
1309     Переходит к следующей итерации — continue;
1312   Если (Face.IsANonManifoldFace())
1314     Если (Face.IsAFullyNonManifoldFace())
1316       Если (Face.IsADuplicatedFace())
1318         Вызывает Face.Delete()
1321     Иначе
1323       Вызывает NonManifoldFaces.Add(&Face)
1330 Перебор — for (FTopologicalFace* Face : NonManifoldFaces)
1332   Если (Face->IsDeleted() || !Face->IsANonManifoldFace())
1334     Переходит к следующей итерации — continue;
1337   Если (!Face->IsABorderFace())
1339     Если (Face->IsADuplicatedFace())
1341       Вызывает Face->Delete()
1347 Перебор — for (FTopologicalFace* Face : NonManifoldFaces)
1349   Если (Face->IsDeleted() || !Face->IsANonManifoldFace())
1351     Переходит к следующей итерации — continue;
1354   Если (Face->IsADuplicatedFace())
1356     Вызывает Face->Delete()
```

<a id="sym-1275553"></a>

## UE::CADKernel::FTopomaker::SetToProcessMarkerOfFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1361 · function

```
void UE::CADKernel::FTopomaker::SetToProcessMarkerOfFaces()
```

AST · строки 1361–1370

```
1363 Перебор — for (const TSharedPtr<FTopologicalFace>& Face : Faces)
1365   Если (!Face->IsDeletedOrDegenerated())
1367     Вызывает Face->SetToProcessMarker()
```

<a id="sym-1275554"></a>

## UE::CADKernel::FTopomaker::ResetMarkersOfFaces

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1372 · function

```
void UE::CADKernel::FTopomaker::ResetMarkersOfFaces()
```

AST · строки 1372–1378

```
1374 Перебор — for (const TSharedPtr<FTopologicalFace>& Face : Faces)
1376   Вызывает Face->ResetMarkers()
```

<a id="sym-1275555"></a>

## UE::CADKernel::FTopomaker::DeleteNonmanifoldLink

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1380 · function

```
void UE::CADKernel::FTopomaker::DeleteNonmanifoldLink()
```

AST · строки 1380–1386

```
1382 Перебор — for (const TSharedPtr<FTopologicalFace>& Face : Faces)
1384   Вызывает Face->DeleteNonmanifoldLink()
```

<a id="sym-1275556"></a>

## UE::CADKernel::FTopomaker::UnlinkFromOther

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1388 · function

```
void UE::CADKernel::FTopomaker::UnlinkFromOther()
```

AST · строки 1388–1433

```
1390 Объявляет — TFunction<void(TArray<FTopologicalVertex*>&)> MergeCoincidents = [&Tolerance = Tolerance](TArray<FTopologicalVertex*>& Vertices) { TArray<FTopologicalVertex*> ActiveVerticesToLink; ActiveVerticesToLink.Reserve(Vertices.Num()); for (FTopologicalVertex* Vertex : Vertices) { if (!Vertex->IsProcessed()) { ActiveVerticesToLink.Add(&Vertex->GetLinkActiveEntity().Get()); Vertex->SetProcessedMarker(); } } for (FTopologicalVertex* Vertex : Vertices) { Vertex->ResetProcessedMarker(); } TopomakerTools::MergeCoincidentVertices(ActiveVerticesToLink, Tolerance); };
1410 Объявляет — TArray<FTopologicalVertex*> VerticesToLink;
1411 Перебор — for (FShell* Shell : Shells)
1413   Вызывает VerticesToLink.Reset()
1414   Вызывает Shell->UnlinkFromOther(VerticesToLink)
1415   Вызывает MergeCoincidents(VerticesToLink)
1418 Если (Shells.IsEmpty())
1420   Вызывает VerticesToLink.Reset()
1421   Объявляет — TArray<FTopologicalFace*> FacePtrs;
1422   Перебор — for (TSharedPtr<FTopologicalFace> Face : Faces)
1424     Если (!Face->IsDeleted())
1426       Вызывает FacePtrs.Add(Face.Get())
1430   Вызывает ShellTools::UnlinkFromOther(FacePtrs, VerticesToLink)
1431   Вызывает MergeCoincidents(VerticesToLink)
```

<a id="sym-1275557"></a>

## UE::CADKernel::FTopomaker::UnlinkFromOther::__anon3c31bae60602

Source/Runtime/Datasmith/CADKernel/Base/Private/Topo/Topomaker.cpp, строка 1391 · function

```
UE::CADKernel::FTopomaker::UnlinkFromOther::__anon3c31bae60602(TArray<FTopologicalVertex*>& Vertices)
```

Лямбда AST · строки 1391–1408

```
1390 Захват лямбды — [&Tolerance = Tolerance]
1392 Объявляет — TArray<FTopologicalVertex*> ActiveVerticesToLink;
1393 Вызывает ActiveVerticesToLink.Reserve(Vertices.Num())
1394 Перебор — for (FTopologicalVertex* Vertex : Vertices)
1396   Если (!Vertex->IsProcessed())
1398     Вызывает ActiveVerticesToLink.Add(&Vertex->GetLinkActiveEntity().Get())
1399     Вызывает Vertex->SetProcessedMarker()
1402 Перебор — for (FTopologicalVertex* Vertex : Vertices)
1404   Вызывает Vertex->ResetProcessedMarker()
1407 Вызывает TopomakerTools::MergeCoincidentVertices(ActiveVerticesToLink, Tolerance)
```

<a id="sym-1275558"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Datasmith/CADKernel/Base/Private/UI/Message.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogCADKernelBase)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1275559"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Datasmith/CADKernel/Base/Private/UI/Message.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCADKernelBase,Error,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1275560"></a>

## UE::CADKernel::ArrayUtils::InsertInside

Source/Runtime/Datasmith/CADKernel/Base/Private/Utils/ArrayUtils.h, строка 19 · function

```
void UE::CADKernel::ArrayUtils::InsertInside(TArray<double> & InitialArray,const TArray<double> & ValuesToInsert,double Epsilon)
```

AST · строки 19–60

```
21 Вызывает ensureCADKernel(InitialArray.Num() >= 2)
23 Если (ValuesToInsert.Num() == 0)
25   Завершает вызов без значения
28 Вызывает InitialArray.Reserve(InitialArray.Num() + ValuesToInsert.Num())
30 Объявляет — FDichotomyFinder Finder(InitialArray);
32 Объявляет — int32 Index = 0;
33 Перебор — for (double Value : ValuesToInsert)
35   Если (Value < InitialArray[0])
37     Переходит к следующей итерации — continue;
40   Если (Value > InitialArray.Last())
42     Выходит из ближайшего цикла или switch — break;
45   Записывает в Index значение Finder.Find(Value)
47   Если (FMath::IsNearlyEqual(Value, InitialArray[Index], Epsilon))
49     Переходит к следующей итерации — continue;
52   Если (FMath::IsNearlyEqual(Value, InitialArray[Index + 1], Epsilon))
54     Переходит к следующей итерации — continue;
57   Вызывает InitialArray.EmplaceAt(Index + 1, Value)
58   Операция — Finder.StartUpper++
```

<a id="sym-1275561"></a>

## UE::CADKernel::ArrayUtils::Complete

Source/Runtime/Datasmith/CADKernel/Base/Private/Utils/ArrayUtils.h, строка 66 · function

```
void UE::CADKernel::ArrayUtils::Complete(TArray<double> & InitialArray,TArray<double> & ValuesToInsert,double Epsilon)
```

AST · строки 66–128

```
68 Если (ValuesToInsert.Num() == 0)
70   Завершает вызов без значения
73 Если (InitialArray.Num() == 0)
75   Вызывает Swap(InitialArray, ValuesToInsert)
76   Завершает вызов без значения
79 Вызывает InitialArray.Reserve(InitialArray.Num() + ValuesToInsert.Num())
81 Объявляет — FDichotomyFinder Finder(InitialArray);
83 Объявляет — int32 Index = 0;
84 Перебор — for (double Value : ValuesToInsert)
86   Если (Value < InitialArray[0])
88     Если (FMath::IsNearlyEqual(Value, InitialArray[Index], Epsilon))
90       Записывает в InitialArray[Index] значение Value
92     Иначе
94       Вызывает InitialArray.EmplaceAt(Index++, Value)
95       Операция — Finder.StartUpper++
97     Переходит к следующей итерации — continue;
100   Если (Value > InitialArray.Last())
102     Если (FMath::IsNearlyEqual(Value, InitialArray.Last(), Epsilon))
104       Записывает в InitialArray.Last() значение Value
106     Иначе
108       Вызывает InitialArray.Emplace(Value)
108       Операция — ;
110     Переходит к следующей итерации — continue;
113   Записывает в Index значение Finder.Find(Value)
115   Если (FMath::IsNearlyEqual(Value, InitialArray[Index], Epsilon))
117     Переходит к следующей итерации — continue;
120   Если (FMath::IsNearlyEqual(Value, InitialArray[Index + 1], Epsilon))
122     Переходит к следующей итерации — continue;
125   Вызывает InitialArray.EmplaceAt(Index + 1, Value)
126   Операция — Finder.StartUpper++
```

<a id="sym-1275562"></a>

## UE::CADKernel::ArrayUtils::RemoveDuplicates

Source/Runtime/Datasmith/CADKernel/Base/Private/Utils/ArrayUtils.h, строка 130 · function

```
void UE::CADKernel::ArrayUtils::RemoveDuplicates(TArray<double> & ArrayToProcess,double Epsilon)
```

AST · строки 130–152

```
132 Если (ArrayToProcess.Num() < 2)
134   Завершает вызов без значения
137 Цикл — for (int32 Index = ArrayToProcess.Num() - 1; Index > 1; --Index)
139   Если (FMath::IsNearlyEqual(ArrayToProcess[Index], ArrayToProcess[Index - 1], Epsilon))
141     Вызывает ArrayToProcess.RemoveAt(Index - 1)
145 Если (ArrayToProcess.Num() > 1)
147   Если (FMath::IsNearlyEqual(ArrayToProcess[0], ArrayToProcess[1], Epsilon))
149     Вызывает ArrayToProcess.RemoveAt(1)
```

<a id="sym-1275563"></a>

## UE::CADKernel::ArrayUtils::SubArrayWithoutBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Utils/ArrayUtils.h, строка 154 · function

```
void UE::CADKernel::ArrayUtils::SubArrayWithoutBoundary(const TArray<double> & InitialArray,const FLinearBoundary & Boundary,double Tolerance,TArray<double> & OutArray)
```

AST · строки 154–212

```
156 Объявляет — int32 InitialSize = InitialArray.Num();
157 Вызывает OutArray.Empty(InitialSize + 2)
159 Если (InitialSize > 1)
161   Объявляет — FDichotomyFinder Finder(InitialArray);
162   Объявляет — int32 MinIndex = Finder.Find(Boundary.GetMin());
163   Объявляет — int32 MaxIndex = Finder.Find(Boundary.GetMax());
165   Если (InitialArray[MinIndex] > Boundary.GetMax())
167     Завершает вызов без значения
170   Если (InitialArray[MaxIndex] < Boundary.GetMin())
172     Завершает вызов без значения
176   Если (InitialArray[MinIndex] < Boundary.GetMin())
178     Операция — MinIndex++
182   Если (InitialArray[MaxIndex + 1] < Boundary.GetMax())
184     Операция — MaxIndex++
187   Если (Boundary.GetMin() + 5 * Tolerance > InitialArray[MinIndex])
189     Операция — MinIndex++
192   Если (Boundary.GetMax() - 5 * Tolerance < InitialArray[MaxIndex])
194     Операция — MaxIndex--
197   Объявляет — const int32 ElementCount = MaxIndex - MinIndex + 1;
198   Если (ElementCount > 0)
200     Вызывает OutArray.Append(InitialArray.GetData() + MinIndex, ElementCount)
203 Иначе
203   Если (InitialSize == 1)
205     Объявляет — double Value = InitialArray[0];
206     Если ((Boundary.GetMin() + 5 * Tolerance > Value) || (Boundary.GetMax() - 5 * Tolerance < Value))
208       Завершает вызов без значения
210     Вызывает OutArray.Add(Value)
```

<a id="sym-1275564"></a>

## UE::CADKernel::ArrayUtils::FindCoordinateIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Utils/ArrayUtils.h, строка 219 · function

```
void UE::CADKernel::ArrayUtils::FindCoordinateIndex(const TArray<double> & InCoordinates,double Coordinate,int32 & OutIndex)
```

AST · строки 219–241

```
221 Если (OutIndex >= InCoordinates.Num())
223   Записывает в OutIndex значение InCoordinates.Num() - 1
226 Если (OutIndex < 0)
228   Записывает в OutIndex значение 0
231 Цикл с условием — while (OutIndex > 0 && Coordinate < InCoordinates[OutIndex])
233   Операция — OutIndex--
236 Цикл — for (; OutIndex + 2 < InCoordinates.Num() && Coordinate > InCoordinates[OutIndex + 1]; ++OutIndex)
240 Вызывает ensureCADKernel(InCoordinates.IsValidIndex(OutIndex))
```

<a id="sym-1275565"></a>

## UE::CADKernel::Utils::TSharedPtrArrayConversion

Source/Runtime/Datasmith/CADKernel/Base/Private/Utils/Util.h, строка 14 · function

```
void UE::CADKernel::Utils::TSharedPtrArrayConversion(const TArray<TSharedPtr<SRC>> & Source,TArray<TSharedPtr<DST>> & Destination)
```

AST · строки 14–21

```
16 Вызывает Destination.Reserve(Destination.Num() + Source.Num())
17 Перебор — for (const TSharedPtr<SRC>& SourceItem : Source)
19   Вызывает Destination.Add(StaticCastSharedPtr<DST>(SourceItem))
```

<a id="sym-1275566"></a>

## UE::CADKernel::Utils::TSharedPtrArrayConversionChecked

Source/Runtime/Datasmith/CADKernel/Base/Private/Utils/Util.h, строка 24 · function

```
void UE::CADKernel::Utils::TSharedPtrArrayConversionChecked(const TArray<TSharedPtr<SRC>> & Source,TArray<TSharedPtr<DST>> & Destination)
```

AST · строки 24–37

```
26 Вызывает Destination.Reserve(Destination.Num() + Source.Num())
27 Перебор — for (const TSharedPtr<SRC>& SourceItem : Source)
29   Объявляет — TSharedPtr<DST> ConvertedPtr = StaticCastSharedPtr<DST>(SourceItem);
30   Если (!ConvertedPtr.IsValid())
32     Переходит к следующей итерации — continue;
34   Вызывает Destination.Add(ConvertedPtr)
```

<a id="sym-1275567"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Datasmith/CADKernel/Base/Public/CADKernel.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmith,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1275568"></a>

## UE::CADKernel::FEntity::~FEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 64 · prototype

```
UE::CADKernel::FEntity::~FEntity()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273514)

<a id="sym-1275569"></a>

## UE::CADKernel::FEntity::Delete

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 66 · function

```
void UE::CADKernel::FEntity::Delete()
```

AST · строки 66–70

```
68 Вызывает Empty()
69 Вызывает SetDeletedMarker()
```

<a id="sym-1275570"></a>

## UE::CADKernel::FEntity::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 72 · function

```
void UE::CADKernel::FEntity::Empty()
```

AST · строки 72–75

```
73 Пустое тело функции.
```

<a id="sym-1275571"></a>

## UE::CADKernel::FEntity::MakeShared

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 78 · function

```
TSharedRef<OtherEntity> UE::CADKernel::FEntity::MakeShared(InArgTypes &&...Args)
```

AST · строки 78–87

```
80 Объявляет — OtherEntity* Entity = new OtherEntity(Forward<InArgTypes>(Args)...);
81 Объявляет — TSharedRef<OtherEntity> NewShared = MakeShareable<OtherEntity>(Entity);
83 Ветка препроцессора — #ifdef CADKERNEL_DEV
84   Вызывает AddEntityInDatabase(NewShared)
86 Возвращает NewShared
```

<a id="sym-1275572"></a>

## UE::CADKernel::FEntity::MakeShared

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 90 · function

```
TSharedRef<OtherEntity> UE::CADKernel::FEntity::MakeShared(FCADKernelArchive & Archive)
```

AST · строки 90–95

```
92 Объявляет — OtherEntity* Entity = new OtherEntity();
93 Объявляет — TSharedRef<OtherEntity> NewShared = MakeShareable<OtherEntity>(Entity);
94 Возвращает NewShared
```

<a id="sym-1275573"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 104 · prototype

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,TSharedPtr<FEntity> & Entity,bool bSaveSelection=true)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273524)

Комментарий исходника

```
To Serialize a TSharedPtr<FEntity>, the Id of the FEntity is saved in the archive (ArchiveId).
At the deserialization of the archive, a map is build linking ArchiveId to the TSharedPtr of the deserialized entities.
At the deserialization of a TSharedPtr<FEntity>, the ArchiveId of the TSharedPtr<FEntity> is get. The map return the associated TSharedPtr.
If the Entity is not yet deserialized, the TSharedPtr is add to a waiting list to be set as soon as the associated Entity is deserialized
See FDatabase for more details
```

<a id="sym-1275574"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 105 · prototype

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,TWeakPtr<FEntity> & Entity,bool bSaveSelection=true)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273525)

<a id="sym-1275575"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 106 · prototype

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,FEntity ** Entity,bool bSaveSelection=true)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273526)

<a id="sym-1275576"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 109 · function

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,EntityType ** Entity,bool bSaveSelection=true)
```

AST · строки 109–112

```
111 Вызывает SerializeIdent(Ar, (FEntity**)Entity, bSaveSelection)
```

<a id="sym-1275577"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 115 · function

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,TSharedPtr<EntityType> & Entity,bool bSaveSelection=true)
```

AST · строки 115–118

```
117 Вызывает SerializeIdent(Ar, (TSharedPtr<FEntity>&) Entity, bSaveSelection)
```

<a id="sym-1275578"></a>

## UE::CADKernel::FEntity::SerializeIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 121 · function

```
void UE::CADKernel::FEntity::SerializeIdent(FCADKernelArchive & Ar,TWeakPtr<EntityType> & Entity,bool bSaveSelection=true)
```

AST · строки 121–124

```
123 Вызывает SerializeIdent(Ar, (TWeakPtr<FEntity>&) Entity, bSaveSelection)
```

<a id="sym-1275579"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 129 · prototype

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<FEntity * > & Array,bool bSaveSelection=true)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273521)

Комментарий исходника

```
SerializeIdent of each TSharedPtr<FEntity> of the array
```

<a id="sym-1275580"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 130 · prototype

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TWeakPtr<FEntity>> & Array,bool bSaveSelection=true)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273522)

<a id="sym-1275581"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 131 · prototype

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TSharedPtr<FEntity>> & Array,bool bSaveSelection=true)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273523)

<a id="sym-1275582"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 132 · prototype

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TOrientedEntity<FEntity>> & Array)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273520)

<a id="sym-1275583"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 135 · function

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<EntityType * > & Array,bool bSaveSelection=true)
```

AST · строки 135–138

```
137 Вызывает SerializeIdents(Ar, (TArray<FEntity*>&) Array, bSaveSelection)
```

<a id="sym-1275584"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 141 · function

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TWeakPtr<EntityType>> & Array,bool bSaveSelection=true)
```

AST · строки 141–144

```
143 Вызывает SerializeIdents(Ar, (TArray<TWeakPtr<FEntity>>&) Array, bSaveSelection)
```

<a id="sym-1275585"></a>

## UE::CADKernel::FEntity::SerializeIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 147 · function

```
void UE::CADKernel::FEntity::SerializeIdents(FCADKernelArchive & Ar,TArray<TSharedPtr<EntityType>> & Array,bool bSaveSelection=true)
```

AST · строки 147–150

```
149 Вызывает SerializeIdents(Ar, (TArray<TSharedPtr<FEntity>>&) Array, bSaveSelection)
```

<a id="sym-1275586"></a>

## UE::CADKernel::FEntity::SpawnIdentOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 155 · function

```
void UE::CADKernel::FEntity::SpawnIdentOnEntities(TArray<FEntity * > & Array,FDatabase & Database)
```

AST · строки 155–161

```
157 Перебор — for (FEntity* Entity : Array)
159   Вызывает Entity->SpawnIdent(Database)
```

<a id="sym-1275587"></a>

## UE::CADKernel::FEntity::SpawnIdentOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 166 · function

```
void UE::CADKernel::FEntity::SpawnIdentOnEntities(TArray<TSharedPtr<FEntity>> & Array,FDatabase & Database)
```

AST · строки 166–172

```
168 Перебор — for (TSharedPtr<FEntity>& Entity : Array)
170   Вызывает Entity->SpawnIdent(Database)
```

<a id="sym-1275588"></a>

## UE::CADKernel::FEntity::SpawnIdentOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 174 · function

```
void UE::CADKernel::FEntity::SpawnIdentOnEntities(TArray<TOrientedEntity<FEntity>> & Array,FDatabase & Database)
```

AST · строки 174–180

```
176 Перебор — for (TOrientedEntity<FEntity>& Entity : Array)
178   Вызывает Entity.Entity->SpawnIdent(Database)
```

<a id="sym-1275589"></a>

## UE::CADKernel::FEntity::SpawnIdentOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 183 · function

```
void UE::CADKernel::FEntity::SpawnIdentOnEntities(TArray<TSharedPtr<EntityType>> & Array,FDatabase & Database)
```

AST · строки 183–186

```
185 Вызывает SpawnIdentOnEntities((TArray<TSharedPtr<FEntity>>&) Array, Database)
```

<a id="sym-1275590"></a>

## UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 191 · function

```
void UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities(const TArray<FEntity * > & Array)
```

AST · строки 191–197

```
193 Перебор — for (const FEntity* Entity : Array)
195   Вызывает Entity->ResetMarkersRecursively()
```

<a id="sym-1275591"></a>

## UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 199 · function

```
void UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities(const TArray<TWeakPtr<FEntity>> & Array)
```

AST · строки 199–205

```
201 Перебор — for (const TWeakPtr<FEntity>& Entity : Array)
203   Вызывает Entity.Pin()->ResetMarkersRecursively()
```

<a id="sym-1275592"></a>

## UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 207 · function

```
void UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities(const TArray<TSharedPtr<FEntity>> & Array)
```

AST · строки 207–213

```
209 Перебор — for (const TSharedPtr<FEntity>& Entity : Array)
211   Вызывает Entity->ResetMarkersRecursively()
```

<a id="sym-1275593"></a>

## UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 215 · function

```
void UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities(const TArray<TOrientedEntity<FEntity>> & Array)
```

AST · строки 215–221

```
217 Перебор — for (const TOrientedEntity<FEntity>& OrientedEntity : Array)
219   Вызывает OrientedEntity.Entity->ResetMarkersRecursively()
```

<a id="sym-1275594"></a>

## UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 224 · function

```
void UE::CADKernel::FEntity::ResetMarkersRecursivelyOnEntities(const TArray<TSharedPtr<EntityType>> & Array)
```

AST · строки 224–227

```
226 Вызывает ResetMarkersRecursivelyOnEntities((const TArray<TSharedPtr<FEntity>>&) Array)
```

<a id="sym-1275595"></a>

## UE::CADKernel::FEntity::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 241 · function

```
void UE::CADKernel::FEntity::Serialize(FCADKernelArchive & Ar)
```

AST · строки 241–245

```
243 Операция — Ar << Id
244 Вызывает FHaveStates::Serialize(Ar)
```

<a id="sym-1275596"></a>

## UE::CADKernel::FEntity::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 250 · prototype

```
TSharedPtr<FEntity> UE::CADKernel::FEntity::Deserialize(FCADKernelArchive & Ar)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273515)

Комментарий исходника

```
Deserialize the next entity in the archive.
```

<a id="sym-1275597"></a>

## UE::CADKernel::FEntity::GetTypeName

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 252 · prototype

```
const TCHAR * UE::CADKernel::FEntity::GetTypeName(EEntity Type)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273513)

<a id="sym-1275598"></a>

## UE::CADKernel::FEntity::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 254 · prototype

```
EEntity UE::CADKernel::FEntity::GetEntityType() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1275599"></a>

## UE::CADKernel::FEntity::IsTopologicalEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 256 · function

```
bool UE::CADKernel::FEntity::IsTopologicalEntity() const
```

AST · строки 256–259

```
258 Возвращает (GetEntityType() >= EEntity::EdgeLink && GetEntityType() <= EEntity::Model)
```

<a id="sym-1275600"></a>

## UE::CADKernel::FEntity::IsTopologicalShapeEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 261 · function

```
bool UE::CADKernel::FEntity::IsTopologicalShapeEntity() const
```

AST · строки 261–264

```
263 Возвращает (GetEntityType() == EEntity::TopologicalFace) || (GetEntityType() >= EEntity::Shell && GetEntityType() <= EEntity::Model)
```

<a id="sym-1275601"></a>

## UE::CADKernel::FEntity::IsGeometricalEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 266 · function

```
bool UE::CADKernel::FEntity::IsGeometricalEntity()
```

AST · строки 266–269

```
268 Возвращает (GetEntityType() == EEntity::Curve || GetEntityType() == EEntity::Surface)
```

<a id="sym-1275602"></a>

## UE::CADKernel::FEntity::GetTypeName

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 271 · function

```
const TCHAR * UE::CADKernel::FEntity::GetTypeName() const
```

AST · строки 271–274

```
273 Возвращает GetTypeName(GetEntityType())
```

<a id="sym-1275603"></a>

## UE::CADKernel::FEntity::GetId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 276 · function

```
const FIdent & UE::CADKernel::FEntity::GetId() const
```

Границы Ctags · строки 276–279

```
278 Возвращает Id
```

<a id="sym-1275604"></a>

## UE::CADKernel::FEntity::InfoEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 282 · prototype

```
void UE::CADKernel::FEntity::InfoEntity() const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273516)

<a id="sym-1275605"></a>

## UE::CADKernel::FEntity::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 283 · prototype

```
FInfoEntity & UE::CADKernel::FEntity::GetInfo(FInfoEntity & EntityInfo) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273517)

<a id="sym-1275606"></a>

## UE::CADKernel::FEntity::AddEntityInDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 284 · prototype

```
void UE::CADKernel::FEntity::AddEntityInDatabase(TSharedRef<FEntity> Entity)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273519)

<a id="sym-1275607"></a>

## UE::CADKernel::FEntity::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 287 · function

```
void UE::CADKernel::FEntity::SpawnIdent(FDatabase & Database)
```

AST · строки 287–293

```
289 Если (!FEntity::SetId(Database))
291   Завершает вызов без значения
```

<a id="sym-1275608"></a>

## UE::CADKernel::FEntity::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 295 · function

```
void UE::CADKernel::FEntity::ResetMarkersRecursively() const
```

Передаёт управление ResetMarkers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает ResetMarkers()
```

<a id="sym-1275609"></a>

## UE::CADKernel::FEntity::SetId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADEntity.h, строка 302 · prototype

```
bool UE::CADKernel::FEntity::SetId(FDatabase & Database)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273527)

<a id="sym-1275610"></a>

## UE::CADKernel::FCADKernelArchive::FCADKernelArchive

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 27 · function

```
UE::CADKernel::FCADKernelArchive::FCADKernelArchive(FSession & InSession,FArchive & InArchive)
```

AST · строки 27–31

```
28 Инициализирует — : Archive(InArchive) , Session(InSession)
30 Пустое тело функции.
```

<a id="sym-1275611"></a>

## UE::CADKernel::FCADKernelArchive::FCADKernelArchive

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 36 · function

```
UE::CADKernel::FCADKernelArchive::FCADKernelArchive(FSession & InSession,const TArray<uint8> & InRawData)
```

AST · строки 36–41

```
37 Инициализирует — : MemoryArchive(MakeUnique<FMemoryReader>(InRawData, true)) , Archive(*MemoryArchive) , Session(InSession)
40 Пустое тело функции.
```

<a id="sym-1275612"></a>

## UE::CADKernel::FCADKernelArchive::FCADKernelArchive

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 43 · function

```
UE::CADKernel::FCADKernelArchive::FCADKernelArchive(FSession & InSession,TArray<uint8> & InRawData)
```

AST · строки 43–48

```
44 Инициализирует — : MemoryArchive(MakeUnique<FMemoryWriter>(InRawData, true)) , Archive(*MemoryArchive) , Session(InSession)
47 Пустое тело функции.
```

<a id="sym-1275613"></a>

## UE::CADKernel::FCADKernelArchive::FCADKernelArchive

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 50 · function

```
UE::CADKernel::FCADKernelArchive::FCADKernelArchive(FSession & InSession,FArchive * InArchive)
```

AST · строки 50–55

```
51 Инициализирует — : ArchivePtr(MakeShareable<FArchive>(InArchive)) , Archive(*InArchive) , Session(InSession)
54 Пустое тело функции.
```

<a id="sym-1275614"></a>

## UE::CADKernel::FCADKernelArchive::CreateArchiveWriter

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 57 · function

```
TSharedPtr<FCADKernelArchive> UE::CADKernel::FCADKernelArchive::CreateArchiveWriter(FSession & InSession,const TCHAR * FileName)
```

AST · строки 57–65

```
59 Объявляет — FArchive* Ar = IFileManager::Get().CreateFileWriter(FileName);
60 Если (Ar == nullptr)
62   Возвращает TSharedPtr<FCADKernelArchive>()
64 Возвращает MakeShared<FCADKernelArchive>(InSession, Ar)
```

<a id="sym-1275615"></a>

## UE::CADKernel::FCADKernelArchive::CreateArchiveReader

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 67 · function

```
TSharedPtr<FCADKernelArchive> UE::CADKernel::FCADKernelArchive::CreateArchiveReader(FSession & InSession,const TCHAR * FileName)
```

AST · строки 67–75

```
69 Объявляет — FArchive* Ar = IFileManager::Get().CreateFileReader(FileName);
70 Если (!Ar)
72   Возвращает TSharedPtr<FCADKernelArchive>()
74 Возвращает MakeShared<FCADKernelArchive>(InSession, Ar)
```

<a id="sym-1275616"></a>

## UE::CADKernel::FCADKernelArchive::CreateArchiveWriter

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 77 · function

```
TSharedPtr<FCADKernelArchive> UE::CADKernel::FCADKernelArchive::CreateArchiveWriter(FSession & InSession,TArray<uint8> & InRawData)
```

AST · строки 77–85

```
79 Объявляет — FArchive* Ar = new FMemoryWriter(InRawData, true);
80 Если (!Ar)
82   Возвращает TSharedPtr<FCADKernelArchive>()
84 Возвращает MakeShared<FCADKernelArchive>(InSession, Ar)
```

<a id="sym-1275617"></a>

## UE::CADKernel::FCADKernelArchive::CreateArchiveReader

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 87 · function

```
TSharedPtr<FCADKernelArchive> UE::CADKernel::FCADKernelArchive::CreateArchiveReader(FSession & InSession,const TArray<uint8> & InRawData)
```

AST · строки 87–95

```
89 Объявляет — FArchive* Ar = new FMemoryReader(InRawData, true);
90 Если (!Ar)
92   Возвращает TSharedPtr<FCADKernelArchive>()
94 Возвращает MakeShared<FCADKernelArchive>(InSession, Ar)
```

<a id="sym-1275618"></a>

## UE::CADKernel::FCADKernelArchive::operator <<

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 98 · function

```
void UE::CADKernel::FCADKernelArchive::operator <<(EntityType & Entity)
```

AST · строки 98–101

```
100 Операция — Archive << Entity
```

<a id="sym-1275619"></a>

## UE::CADKernel::FCADKernelArchive::IsLoading

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 103 · function

```
bool UE::CADKernel::FCADKernelArchive::IsLoading() const
```

Возвращает результат Archive.IsLoading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает Archive.IsLoading()
```

<a id="sym-1275620"></a>

## UE::CADKernel::FCADKernelArchive::IsSaving

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 108 · function

```
bool UE::CADKernel::FCADKernelArchive::IsSaving() const
```

Возвращает результат Archive.IsSaving без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Archive.IsSaving()
```

<a id="sym-1275621"></a>

## UE::CADKernel::FCADKernelArchive::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 113 · function

```
void UE::CADKernel::FCADKernelArchive::Serialize(void * Value,int64 Length)
```

Передаёт управление Archive.Serialize с аргументами Value, Length. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Archive.Serialize(Value, Length)
```

<a id="sym-1275622"></a>

## UE::CADKernel::FCADKernelArchive::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 119 · function

```
void UE::CADKernel::FCADKernelArchive::Serialize(TArray<EntityType> & EntityArray)
```

AST · строки 119–133

```
121 Если (Archive.IsLoading())
123   Объявляет — int32 ElementCount = 0;
124   Операция — Archive << ElementCount
125   Вызывает EntityArray.SetNum(ElementCount)
127 Иначе
129   Объявляет — int32 ElementCount = EntityArray.Num();
130   Операция — Archive << ElementCount
132 Вызывает Archive.Serialize((void*)EntityArray.GetData(), EntityArray.Num() * sizeof(EntityType))
```

<a id="sym-1275623"></a>

## UE::CADKernel::FCADKernelArchive::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 136 · function

```
void UE::CADKernel::FCADKernelArchive::Serialize(EntityType & EntityArray)
```

AST · строки 136–139

```
138 Вызывает Archive.Serialize((void*)&EntityArray, sizeof(EntityType))
```

<a id="sym-1275624"></a>

## UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 141 · prototype

```
void UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,FEntity ** Entity)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273538)

<a id="sym-1275625"></a>

## UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 142 · prototype

```
void UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,TWeakPtr<FEntity> & Entity)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273539)

<a id="sym-1275626"></a>

## UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 143 · prototype

```
void UE::CADKernel::FCADKernelArchive::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,TSharedPtr<FEntity> & Entity)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273540)

<a id="sym-1275627"></a>

## UE::CADKernel::FCADKernelArchive::AddEntityToSave

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 145 · prototype

```
void UE::CADKernel::FCADKernelArchive::AddEntityToSave(FIdent Id)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273541)

<a id="sym-1275628"></a>

## UE::CADKernel::FCADKernelArchive::AddEntityFromArchive

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 146 · prototype

```
void UE::CADKernel::FCADKernelArchive::AddEntityFromArchive(TSharedPtr<FEntity> & Entity)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273542)

<a id="sym-1275629"></a>

## UE::CADKernel::FCADKernelArchive::AddEntityFromArchive

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 149 · function

```
void UE::CADKernel::FCADKernelArchive::AddEntityFromArchive(TSharedPtr<EntityType> & Entity)
```

AST · строки 149–152

```
151 Вызывает AddEntityFromArchive((TSharedPtr<FEntity>&) Entity)
```

<a id="sym-1275630"></a>

## UE::CADKernel::FCADKernelArchive::TotalSize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 154 · function

```
int64 UE::CADKernel::FCADKernelArchive::TotalSize()
```

Возвращает результат Archive.TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Archive.TotalSize()
```

<a id="sym-1275631"></a>

## UE::CADKernel::FCADKernelArchive::Tell

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 159 · function

```
int64 UE::CADKernel::FCADKernelArchive::Tell()
```

Возвращает результат Archive.Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает Archive.Tell()
```

<a id="sym-1275632"></a>

## UE::CADKernel::FCADKernelArchive::Close

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/CADKernelArchive.h, строка 164 · function

```
void UE::CADKernel::FCADKernelArchive::Close()
```

Передаёт управление Archive.Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Archive.Close()
```

<a id="sym-1275633"></a>

## UE::CADKernel::FDatabase::FDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 80 · prototype

```
UE::CADKernel::FDatabase::FDatabase()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273528)

<a id="sym-1275634"></a>

## UE::CADKernel::FDatabase::GetModel

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 82 · function

```
FModel & UE::CADKernel::FDatabase::GetModel()
```

Границы Ctags · строки 82–82

```
82 Возвращает *GetModelAsShared()
```

<a id="sym-1275635"></a>

## UE::CADKernel::FDatabase::GetModelAsShared

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 83 · prototype

```
TSharedPtr<FModel> UE::CADKernel::FDatabase::GetModelAsShared()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273529)

<a id="sym-1275636"></a>

## UE::CADKernel::FDatabase::RemoveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 88 · prototype

```
void UE::CADKernel::FDatabase::RemoveEntity(FIdent idEntity)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273532)

Комментарий исходника

```
Remove from database
```

<a id="sym-1275637"></a>

## UE::CADKernel::FDatabase::RemoveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 89 · prototype

```
void UE::CADKernel::FDatabase::RemoveEntity(FEntity & Entity)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273531)

<a id="sym-1275638"></a>

## UE::CADKernel::FDatabase::SerializeSelection

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 96 · prototype

```
void UE::CADKernel::FDatabase::SerializeSelection(FCADKernelArchive & Ar,const TArray<FIdent> & SelectionIds)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273543)

Комментарий исходника

```
Recursive serialization of a selection. The selection and all the dependencies are serialized.
All entities that need to be saved (added in EntitiesToBeSerialized set) for the completeness of the archive are added to the queue of entities to Serialized (NotYetSerialized).
```

<a id="sym-1275639"></a>

## UE::CADKernel::FDatabase::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 101 · prototype

```
void UE::CADKernel::FDatabase::Serialize(FCADKernelArchive & Ar)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273544)

Комментарий исходника

```
All entities of the session are saved in the archive
```

<a id="sym-1275640"></a>

## UE::CADKernel::FDatabase::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 103 · prototype

```
void UE::CADKernel::FDatabase::Deserialize(FCADKernelArchive & Ar)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273545)

<a id="sym-1275641"></a>

## UE::CADKernel::FDatabase::CleanArchiveEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 108 · prototype

```
void UE::CADKernel::FDatabase::CleanArchiveEntities()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273546)

Комментарий исходника

```
Method to clean entity descriptions i.e. removing invalid references (like unsaved linked edges of an edge because the neighbor topological face is not saved)
```

<a id="sym-1275642"></a>

## UE::CADKernel::FDatabase::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 113 · prototype

```
void UE::CADKernel::FDatabase::Empty()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273547)

Комментарий исходника

```
Delete all the entities of the session
```

<a id="sym-1275643"></a>

## UE::CADKernel::FDatabase::AddEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 119 · function

```
void UE::CADKernel::FDatabase::AddEntity(TSharedPtr<FEntity> Entity)
```

AST · строки 119–133

```
121 Если (!Entity.IsValid())
123   Завершает вызов без значения
126 Если (Entity->GetId() > 0)
128   Завершает вызов без значения
130 Объявляет — FIdent Id = CreateId();
131 Записывает в DatabaseEntities[Id] значение Entity
132 Записывает в Entity->Id значение Id
```

<a id="sym-1275644"></a>

## UE::CADKernel::FDatabase::AddEntityFromArchive

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 141 · function

```
void UE::CADKernel::FDatabase::AddEntityFromArchive(TSharedPtr<FEntity> Entity)
```

AST · строки 141–190

```
143 Объявляет — FIdent ArchiveId = Entity->GetId();
144 Вызывает ensureCADKernel(ArchiveEntities.Num() > (int32)ArchiveId)
146 Записывает в ArchiveEntities[ArchiveId] значение Entity
151 Объявляет — TArray<TSharedPtr<FEntity>*>& WaitingList = ArchiveIdToWaitingSharedPointers[ArchiveId];
152 Если (WaitingList.Num() > 0)
154   Перебор — for (TSharedPtr<FEntity>* SharedPtr : WaitingList)
156     Записывает в *SharedPtr значение Entity
158   Вызывает WaitingList.Empty()
163 Объявляет — TArray<TWeakPtr<FEntity>*>& WaitingList = ArchiveIdToWaitingWeakPointers[ArchiveId];
164 Если (WaitingList.Num() > 0)
166   Перебор — for (TWeakPtr<FEntity>* WeakPtr : WaitingList)
168     Записывает в *WeakPtr значение Entity
170   Вызывает WaitingList.Empty()
175 Объявляет — TArray<FEntity**>& WaitingList = ArchiveIdToWaitingPointers[ArchiveId];
176 Если (WaitingList.Num() > 0)
178   Перебор — for (FEntity** Ptr : WaitingList)
180     Записывает в *Ptr значение &*Entity
182   Вызывает WaitingList.Empty()
187 Записывает в Entity->Id значение 0
189 Вызывает AddEntity(Entity)
```

<a id="sym-1275645"></a>

## UE::CADKernel::FDatabase::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 196 · function

```
void UE::CADKernel::FDatabase::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,TSharedPtr<FEntity> & Entity)
```

AST · строки 196–213

```
198 Если (ArchiveId == 0)
200   Записывает в Entity значение TSharedPtr<FEntity>()
201   Завершает вызов без значения
204 Объявляет — TSharedPtr<FEntity>& EntityPtr = ArchiveEntities[ArchiveId];
205 Если (EntityPtr.IsValid())
207   Записывает в Entity значение EntityPtr
209 Иначе
211   Вызывает ArchiveIdToWaitingSharedPointers[ArchiveId].Add(&Entity)
```

<a id="sym-1275646"></a>

## UE::CADKernel::FDatabase::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 219 · function

```
void UE::CADKernel::FDatabase::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,TWeakPtr<FEntity> & Entity)
```

AST · строки 219–236

```
221 Если (ArchiveId == 0)
223   Записывает в Entity значение TWeakPtr<FEntity>()
224   Завершает вызов без значения
227 Объявляет — TSharedPtr<FEntity>& EntityPtr = ArchiveEntities[ArchiveId];
228 Если (EntityPtr.IsValid())
230   Записывает в Entity значение EntityPtr
232 Иначе
234   Вызывает ArchiveIdToWaitingWeakPointers[ArchiveId].Add(&Entity)
```

<a id="sym-1275647"></a>

## UE::CADKernel::FDatabase::SetReferencedEntityOrAddToWaitingList

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 242 · function

```
void UE::CADKernel::FDatabase::SetReferencedEntityOrAddToWaitingList(FIdent ArchiveId,FEntity ** Entity)
```

AST · строки 242–259

```
244 Если (ArchiveId == 0)
246   Записывает в *Entity значение nullptr
247   Завершает вызов без значения
250 Объявляет — TSharedPtr<FEntity>& EntityPtr = ArchiveEntities[ArchiveId];
251 Если (EntityPtr.IsValid())
253   Записывает в *Entity значение EntityPtr.Get()
255 Иначе
257   Вызывает ArchiveIdToWaitingPointers[ArchiveId].Add(Entity)
```

<a id="sym-1275648"></a>

## UE::CADKernel::FDatabase::SpawnEntityIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 261 · prototype

```
uint32 UE::CADKernel::FDatabase::SpawnEntityIdents(const TArray<TSharedPtr<FEntity>> & SelectedEntities,bool bForceSpawning=false)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273548)

<a id="sym-1275649"></a>

## UE::CADKernel::FDatabase::SpawnEntityIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 262 · prototype

```
uint32 UE::CADKernel::FDatabase::SpawnEntityIdents(const TArray<FEntity * > & SelectedEntities,bool bForceSpawning=false)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273549)

<a id="sym-1275650"></a>

## UE::CADKernel::FDatabase::SpawnEntityIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 263 · prototype

```
uint32 UE::CADKernel::FDatabase::SpawnEntityIdent(FEntity & SelectedEntity,bool bForceSpawning=false)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273550)

<a id="sym-1275651"></a>

## UE::CADKernel::FDatabase::AddEntityToSave

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 269 · function

```
void UE::CADKernel::FDatabase::AddEntityToSave(FIdent EntityId)
```

AST · строки 269–276

```
271 Если (bIsRecursiveSerialization && !EntitiesToBeSerialized.Find(EntityId))
273   Вызывает EntitiesToBeSerialized.Add(EntityId)
274   Вызывает NotYetSerialized.Enqueue(EntityId)
```

<a id="sym-1275652"></a>

## UE::CADKernel::FDatabase::CreateId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 279 · prototype

```
FIdent UE::CADKernel::FDatabase::CreateId()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273530)

<a id="sym-1275653"></a>

## UE::CADKernel::FDatabase::GetEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 295 · prototype

```
TSharedPtr<FEntity> UE::CADKernel::FDatabase::GetEntity(FIdent id) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273533)

<a id="sym-1275654"></a>

## UE::CADKernel::FDatabase::GetEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 296 · prototype

```
void UE::CADKernel::FDatabase::GetEntities(const TArray<FIdent> & ids,TArray<TSharedPtr<FEntity>> & Entities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273534)

<a id="sym-1275655"></a>

## UE::CADKernel::FDatabase::GetEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 297 · prototype

```
void UE::CADKernel::FDatabase::GetEntities(const TArray<FIdent> & ids,TArray<FEntity * > & Entities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273535)

<a id="sym-1275656"></a>

## UE::CADKernel::FDatabase::GetTopologicalEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 298 · prototype

```
void UE::CADKernel::FDatabase::GetTopologicalEntities(const TArray<FIdent> & ids,TArray<FTopologicalEntity * > & Entities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273536)

<a id="sym-1275657"></a>

## UE::CADKernel::FDatabase::GetTopologicalShapeEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 299 · prototype

```
void UE::CADKernel::FDatabase::GetTopologicalShapeEntities(const TArray<FIdent> & ids,TArray<FTopologicalShapeEntity * > & Entities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273537)

<a id="sym-1275658"></a>

## UE::CADKernel::FDatabase::GetEntitiesOfType

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 301 · prototype

```
void UE::CADKernel::FDatabase::GetEntitiesOfType(EEntity Type,TArray<TSharedPtr<FEntity>> & OutEntities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273557)

<a id="sym-1275659"></a>

## UE::CADKernel::FDatabase::GetEntitiesOfTypes

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 302 · prototype

```
void UE::CADKernel::FDatabase::GetEntitiesOfTypes(const TSet<EEntity> & Types,TArray<TSharedPtr<FEntity>> & OutEntities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273558)

<a id="sym-1275660"></a>

## UE::CADKernel::FDatabase::ExpandSelection

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 304 · prototype

```
void UE::CADKernel::FDatabase::ExpandSelection(TSharedPtr<FEntity> Entities,const TSet<EEntity> & Filter,TSet<TSharedPtr<FEntity>> & OutSelection) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273553)

<a id="sym-1275661"></a>

## UE::CADKernel::FDatabase::ExpandSelection

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 305 · prototype

```
void UE::CADKernel::FDatabase::ExpandSelection(const TArray<TSharedPtr<FEntity>> & Entities,const TSet<EEntity> & Filter,TSet<TSharedPtr<FEntity>> & OutSelection) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273552)

<a id="sym-1275662"></a>

## UE::CADKernel::FDatabase::ExpandSelection

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 306 · prototype

```
void UE::CADKernel::FDatabase::ExpandSelection(const TArray<TSharedPtr<FEntity>> & Entities,const TSet<EEntity> & Filter,TArray<TSharedPtr<FEntity>> & OutSelection) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273551)

<a id="sym-1275663"></a>

## UE::CADKernel::FDatabase::TopologicalEntitiesSelection

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 308 · prototype

```
void UE::CADKernel::FDatabase::TopologicalEntitiesSelection(const TArray<TSharedPtr<FEntity>> & Entities,TArray<TSharedPtr<FTopologicalEntity>> & OutTopoEntities,bool bFindSurfaces,bool bFindEdges,bool bFindVertices) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273554)

<a id="sym-1275664"></a>

## UE::CADKernel::FDatabase::CadEntitiesSelection

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 309 · prototype

```
void UE::CADKernel::FDatabase::CadEntitiesSelection(const TArray<TSharedPtr<FEntity>> & Entities,TArray<TSharedPtr<FEntity>> & OutCadEntities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273555)

<a id="sym-1275665"></a>

## UE::CADKernel::FDatabase::MeshEntitiesSelection

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 310 · prototype

```
void UE::CADKernel::FDatabase::MeshEntitiesSelection(const TArray<TSharedPtr<FEntity>> & Entities,TArray<TSharedPtr<FEntity>> & OutMeshEntities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273556)

<a id="sym-1275666"></a>

## UE::CADKernel::FDatabase::GetFirstEntityOfType

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Database.h, строка 312 · prototype

```
TSharedPtr<FEntity> UE::CADKernel::FDatabase::GetFirstEntityOfType(EEntity Type) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273559)

<a id="sym-1275667"></a>

## UE::CADKernel::FEntityGeom::FEntityGeom

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/EntityGeom.h, строка 23 · prototype

```
UE::CADKernel::FEntityGeom::FEntityGeom()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275668"></a>

## UE::CADKernel::FEntityGeom::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/EntityGeom.h, строка 25 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FEntityGeom::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 25–28

```
27 Возвращает TSharedPtr<FEntityGeom>()
```

<a id="sym-1275669"></a>

## UE::CADKernel::FEntityGeom::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/EntityGeom.h, строка 30 · function

```
void UE::CADKernel::FEntityGeom::Serialize(FCADKernelArchive & Ar)
```

AST · строки 30–34

```
32 Вызывает FEntity::Serialize(Ar)
33 Операция — Ar << CtKioId
```

<a id="sym-1275670"></a>

## UE::CADKernel::FEntityGeom::GetKioId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/EntityGeom.h, строка 36 · function

```
FIdent UE::CADKernel::FEntityGeom::GetKioId() const
```

AST · строки 36–39

```
38 Возвращает CtKioId
```

<a id="sym-1275671"></a>

## UE::CADKernel::FEntityGeom::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/EntityGeom.h, строка 42 · prototype

```
FInfoEntity & UE::CADKernel::FEntityGeom::GetInfo(FInfoEntity & Info) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273518)

<a id="sym-1275672"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 43 · prototype

```
ENUM_CLASS_FLAGS(EHaveStates)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1275673"></a>

## UE::CADKernel::FHaveStates::FHaveStates

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 54 · function

```
UE::CADKernel::FHaveStates::FHaveStates()
```

AST · строки 54–56

```
55 Инициализирует — : States(EHaveStates::None)
56 Пустое тело функции.
```

<a id="sym-1275674"></a>

## UE::CADKernel::FHaveStates::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 58 · function

```
void UE::CADKernel::FHaveStates::Serialize(FCADKernelArchive & Ar)
```

AST · строки 58–61

```
60 Операция — Ar << States
```

<a id="sym-1275675"></a>

## UE::CADKernel::FHaveStates::ResetElementStatus

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 63 · function

```
void UE::CADKernel::FHaveStates::ResetElementStatus()
```

Выполняет присваивание States из EHaveStates::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в States значение EHaveStates::None
```

<a id="sym-1275676"></a>

## UE::CADKernel::FHaveStates::HasMarker1

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 68 · function

```
bool UE::CADKernel::FHaveStates::HasMarker1() const
```

AST · строки 68–71

```
70 Возвращает ((States & EHaveStates::HasMarker1) == EHaveStates::HasMarker1)
```

<a id="sym-1275677"></a>

## UE::CADKernel::FHaveStates::HasMarker2

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 73 · function

```
bool UE::CADKernel::FHaveStates::HasMarker2() const
```

AST · строки 73–76

```
75 Возвращает ((States & EHaveStates::HasMarker2) == EHaveStates::HasMarker2)
```

<a id="sym-1275678"></a>

## UE::CADKernel::FHaveStates::HasMarker1And2

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 83 · function

```
bool UE::CADKernel::FHaveStates::HasMarker1And2() const
```

AST · строки 83–87

```
85 Объявляет — constexpr EHaveStates HasMarker12 = EHaveStates::HasMarker1 | EHaveStates::HasMarker2;
86 Возвращает ((States & HasMarker12) == HasMarker12)
```

<a id="sym-1275679"></a>

## UE::CADKernel::FHaveStates::HasMarker1Or2

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 89 · function

```
bool UE::CADKernel::FHaveStates::HasMarker1Or2() const
```

AST · строки 89–93

```
91 Объявляет — constexpr EHaveStates HasMarker12 = EHaveStates::HasMarker1 | EHaveStates::HasMarker2;
92 Возвращает ((States & HasMarker12) != EHaveStates::None)
```

<a id="sym-1275680"></a>

## UE::CADKernel::FHaveStates::SetMarker1

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 95 · function

```
void UE::CADKernel::FHaveStates::SetMarker1() const
```

AST · строки 95–98

```
97 Обновляет States операцией |= с EHaveStates::HasMarker1
```

<a id="sym-1275681"></a>

## UE::CADKernel::FHaveStates::SetMarker2

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 100 · function

```
void UE::CADKernel::FHaveStates::SetMarker2() const
```

AST · строки 100–103

```
102 Обновляет States операцией |= с EHaveStates::HasMarker2
```

<a id="sym-1275682"></a>

## UE::CADKernel::FHaveStates::ResetMarker1

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 105 · function

```
void UE::CADKernel::FHaveStates::ResetMarker1() const
```

AST · строки 105–108

```
107 Обновляет States операцией &= с ~EHaveStates::HasMarker1
```

<a id="sym-1275683"></a>

## UE::CADKernel::FHaveStates::ResetMarker2

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 110 · function

```
void UE::CADKernel::FHaveStates::ResetMarker2() const
```

AST · строки 110–113

```
112 Обновляет States операцией &= с ~EHaveStates::HasMarker2
```

<a id="sym-1275684"></a>

## UE::CADKernel::FHaveStates::ResetMarkers

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 115 · function

```
void UE::CADKernel::FHaveStates::ResetMarkers() const
```

AST · строки 115–118

```
117 Обновляет States операцией &= с ~EHaveStates::AllMarkers
```

<a id="sym-1275685"></a>

## UE::CADKernel::FHaveStates::IsDeleted

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 120 · function

```
bool UE::CADKernel::FHaveStates::IsDeleted() const
```

AST · строки 120–123

```
122 Возвращает ((States & EHaveStates::IsDeleted) == EHaveStates::IsDeleted)
```

<a id="sym-1275686"></a>

## UE::CADKernel::FHaveStates::SetDeletedMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 125 · function

```
void UE::CADKernel::FHaveStates::SetDeletedMarker() const
```

AST · строки 125–128

```
127 Обновляет States операцией |= с EHaveStates::IsDeleted
```

<a id="sym-1275687"></a>

## UE::CADKernel::FHaveStates::ResetDeleted

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 130 · function

```
void UE::CADKernel::FHaveStates::ResetDeleted() const
```

AST · строки 130–133

```
132 Обновляет States операцией &= с ~EHaveStates::IsDeleted
```

<a id="sym-1275688"></a>

## UE::CADKernel::FHaveStates::IsDeletedOrDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 135 · function

```
bool UE::CADKernel::FHaveStates::IsDeletedOrDegenerated() const
```

AST · строки 135–139

```
137 Объявляет — constexpr EHaveStates DeletedOrDegenerated = EHaveStates::Degenerated | EHaveStates::IsDeleted;
138 Возвращает ((States & DeletedOrDegenerated) != EHaveStates::None)
```

<a id="sym-1275689"></a>

## UE::CADKernel::FHaveStates::IsDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 141 · function

```
bool UE::CADKernel::FHaveStates::IsDegenerated() const
```

AST · строки 141–144

```
143 Возвращает ((States & EHaveStates::Degenerated) == EHaveStates::Degenerated)
```

<a id="sym-1275690"></a>

## UE::CADKernel::FHaveStates::SetAsDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 146 · function

```
void UE::CADKernel::FHaveStates::SetAsDegenerated() const
```

AST · строки 146–149

```
148 Обновляет States операцией |= с EHaveStates::Degenerated
```

<a id="sym-1275691"></a>

## UE::CADKernel::FHaveStates::ResetDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 151 · function

```
void UE::CADKernel::FHaveStates::ResetDegenerated() const
```

AST · строки 151–154

```
153 Обновляет States операцией &= с ~EHaveStates::Degenerated
```

<a id="sym-1275692"></a>

## UE::CADKernel::FHaveStates::SetWaitingMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 156 · function

```
void UE::CADKernel::FHaveStates::SetWaitingMarker() const
```

AST · строки 156–159

```
158 Обновляет States операцией |= с EHaveStates::IsWaiting
```

<a id="sym-1275693"></a>

## UE::CADKernel::FHaveStates::ResetWaitingMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 161 · function

```
void UE::CADKernel::FHaveStates::ResetWaitingMarker() const
```

AST · строки 161–164

```
163 Обновляет States операцией &= с ~EHaveStates::IsWaiting
```

<a id="sym-1275694"></a>

## UE::CADKernel::FHaveStates::IsWaiting

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 166 · function

```
bool UE::CADKernel::FHaveStates::IsWaiting() const
```

AST · строки 166–169

```
168 Возвращает ((States & EHaveStates::IsWaiting) == EHaveStates::IsWaiting)
```

<a id="sym-1275695"></a>

## UE::CADKernel::FHaveStates::SetProcessedMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 171 · function

```
void UE::CADKernel::FHaveStates::SetProcessedMarker() const
```

AST · строки 171–174

```
173 Обновляет States операцией |= с EHaveStates::IsProcessed
```

<a id="sym-1275696"></a>

## UE::CADKernel::FHaveStates::ResetProcessedMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 176 · function

```
void UE::CADKernel::FHaveStates::ResetProcessedMarker() const
```

AST · строки 176–179

```
178 Обновляет States операцией &= с ~EHaveStates::IsProcessed
```

<a id="sym-1275697"></a>

## UE::CADKernel::FHaveStates::IsProcessed

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 181 · function

```
bool UE::CADKernel::FHaveStates::IsProcessed() const
```

AST · строки 181–184

```
183 Возвращает ((States & EHaveStates::IsProcessed) == EHaveStates::IsProcessed)
```

<a id="sym-1275698"></a>

## UE::CADKernel::FHaveStates::IsProcessedDeletedOrDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 186 · function

```
bool UE::CADKernel::FHaveStates::IsProcessedDeletedOrDegenerated() const
```

AST · строки 186–190

```
188 Объявляет — constexpr EHaveStates ProcessedDeletedOrDegenerated = EHaveStates::Degenerated | EHaveStates::IsDeleted | EHaveStates::IsProcessed;
189 Возвращает ((States & ProcessedDeletedOrDegenerated) != EHaveStates::None)
```

<a id="sym-1275699"></a>

## UE::CADKernel::FHaveStates::SetToProcessMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 193 · function

```
void UE::CADKernel::FHaveStates::SetToProcessMarker() const
```

AST · строки 193–196

```
195 Обновляет States операцией |= с EHaveStates::ToProcess
```

<a id="sym-1275700"></a>

## UE::CADKernel::FHaveStates::ResetToProcessMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 198 · function

```
void UE::CADKernel::FHaveStates::ResetToProcessMarker() const
```

AST · строки 198–201

```
200 Обновляет States операцией &= с ~EHaveStates::ToProcess
```

<a id="sym-1275701"></a>

## UE::CADKernel::FHaveStates::IsToProcess

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 203 · function

```
bool UE::CADKernel::FHaveStates::IsToProcess() const
```

AST · строки 203–206

```
205 Возвращает ((States & EHaveStates::ToProcess) == EHaveStates::ToProcess)
```

<a id="sym-1275702"></a>

## UE::CADKernel::FHaveStates::IsNotToProcess

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 208 · function

```
bool UE::CADKernel::FHaveStates::IsNotToProcess() const
```

AST · строки 208–211

```
210 Возвращает ((States & EHaveStates::ToProcess) != EHaveStates::ToProcess)
```

<a id="sym-1275703"></a>

## UE::CADKernel::FHaveStates::IsNotToOrAlreadyProcess

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/HaveStates.h, строка 213 · function

```
bool UE::CADKernel::FHaveStates::IsNotToOrAlreadyProcess() const
```

AST · строки 213–216

```
215 Возвращает IsNotToProcess() || IsProcessed()
```

<a id="sym-1275704"></a>

## UE::CADKernel::FMetadataDictionary::FMetadataDictionary

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 22 · prototype

```
UE::CADKernel::FMetadataDictionary::FMetadataDictionary()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275705"></a>

## UE::CADKernel::FMetadataDictionary::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 24 · function

```
void UE::CADKernel::FMetadataDictionary::Serialize(FCADKernelArchive & Ar)
```

AST · строки 24–32

```
26 Операция — Ar.Archive << Name
27 Операция — Ar.Archive << HostId
28 Операция — Ar.Archive << PatchId
29 Операция — Ar.Archive << ColorId
30 Операция — Ar.Archive << MaterialId
31 Операция — Ar.Archive << LayerId
```

<a id="sym-1275706"></a>

## UE::CADKernel::FMetadataDictionary::CompleteDictionary

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 34 · function

```
void UE::CADKernel::FMetadataDictionary::CompleteDictionary(const FMetadataDictionary & MetaData)
```

AST · строки 34–60

```
36 Если (Name.IsEmpty())
38   Записывает в Name значение MetaData.Name
40 Если (HostId == 0)
42   Записывает в HostId значение MetaData.HostId
44 Если (PatchId == 0)
46   Записывает в PatchId значение MetaData.PatchId
48 Если (ColorId == 0)
50   Записывает в ColorId значение MetaData.ColorId
52 Если (MaterialId == 0)
54   Записывает в MaterialId значение MetaData.MaterialId
56 Если (LayerId == 0)
58   Записывает в LayerId значение MetaData.LayerId
```

<a id="sym-1275707"></a>

## UE::CADKernel::FMetadataDictionary::ExtractMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 62 · function

```
void UE::CADKernel::FMetadataDictionary::ExtractMetaData(TMap<FString,FString> & OutMetaData) const
```

AST · строки 62–88

```
64 Если (!Name.IsEmpty())
66   Вызывает OutMetaData.Add(TEXT("Name"), Name)
68 Если (HostId != 0)
70   Вызывает OutMetaData.Add(TEXT("HostId"), FString::FromInt(HostId))
72 Если (PatchId != 0)
74   Вызывает OutMetaData.Add(TEXT("PatchId"), FString::FromInt(PatchId))
76 Если (ColorId != 0)
78   Вызывает OutMetaData.Add(TEXT("ColorName"), FString::Printf(TEXT("%u"), ColorId))
80 Если (MaterialId != 0)
82   Вызывает OutMetaData.Add(TEXT("MaterialName"), FString::Printf(TEXT("%u"), MaterialId))
84 Если (LayerId != 0)
86   Вызывает OutMetaData.Add(TEXT("LayerId"), FString::FromInt(LayerId))
```

<a id="sym-1275708"></a>

## UE::CADKernel::FMetadataDictionary::SetHostId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 90 · function

```
void UE::CADKernel::FMetadataDictionary::SetHostId(const int32 InHostId)
```

Выполняет присваивание HostId из InHostId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в HostId значение InHostId
```

<a id="sym-1275709"></a>

## UE::CADKernel::FMetadataDictionary::GetHostId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 95 · function

```
const int32 UE::CADKernel::FMetadataDictionary::GetHostId() const
```

AST · строки 95–98

```
97 Возвращает HostId
```

<a id="sym-1275710"></a>

## UE::CADKernel::FMetadataDictionary::SetLayer

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 100 · function

```
void UE::CADKernel::FMetadataDictionary::SetLayer(const int32 InLayerId)
```

Выполняет присваивание LayerId из InLayerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в LayerId значение InLayerId
```

<a id="sym-1275711"></a>

## UE::CADKernel::FMetadataDictionary::GetLayer

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 105 · function

```
int32 UE::CADKernel::FMetadataDictionary::GetLayer() const
```

AST · строки 105–108

```
107 Возвращает LayerId
```

<a id="sym-1275712"></a>

## UE::CADKernel::FMetadataDictionary::SetName

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 110 · function

```
void UE::CADKernel::FMetadataDictionary::SetName(const FString & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в Name значение InName
```

<a id="sym-1275713"></a>

## UE::CADKernel::FMetadataDictionary::HasName

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 115 · function

```
bool UE::CADKernel::FMetadataDictionary::HasName() const
```

AST · строки 115–118

```
117 Возвращает !Name.IsEmpty()
```

<a id="sym-1275714"></a>

## UE::CADKernel::FMetadataDictionary::GetName

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 120 · function

```
const TCHAR * UE::CADKernel::FMetadataDictionary::GetName() const
```

AST · строки 120–123

```
122 Возвращает *Name
```

<a id="sym-1275715"></a>

## UE::CADKernel::FMetadataDictionary::SetColorId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 125 · function

```
void UE::CADKernel::FMetadataDictionary::SetColorId(const uint32 & InColorId)
```

Выполняет присваивание ColorId из InColorId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в ColorId значение InColorId
```

<a id="sym-1275716"></a>

## UE::CADKernel::FMetadataDictionary::GetColorId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 130 · function

```
uint32 UE::CADKernel::FMetadataDictionary::GetColorId() const
```

AST · строки 130–133

```
132 Возвращает ColorId
```

<a id="sym-1275717"></a>

## UE::CADKernel::FMetadataDictionary::SetMaterialId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 135 · function

```
void UE::CADKernel::FMetadataDictionary::SetMaterialId(const uint32 & InMaterialId)
```

Выполняет присваивание MaterialId из InMaterialId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в MaterialId значение InMaterialId
```

<a id="sym-1275718"></a>

## UE::CADKernel::FMetadataDictionary::GetMaterialId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 140 · function

```
uint32 UE::CADKernel::FMetadataDictionary::GetMaterialId() const
```

AST · строки 140–143

```
142 Возвращает MaterialId
```

<a id="sym-1275719"></a>

## UE::CADKernel::FMetadataDictionary::SetPatchId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 145 · function

```
void UE::CADKernel::FMetadataDictionary::SetPatchId(int32 InPatchId)
```

Выполняет присваивание PatchId из InPatchId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–148

```
147 Записывает в PatchId значение InPatchId
```

<a id="sym-1275720"></a>

## UE::CADKernel::FMetadataDictionary::GetPatchId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/MetadataDictionary.h, строка 150 · function

```
int32 UE::CADKernel::FMetadataDictionary::GetPatchId() const
```

AST · строки 150–153

```
152 Возвращает PatchId
```

<a id="sym-1275721"></a>

## UE::CADKernel::TOrientedEntity::TOrientedEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/OrientedEntity.h, строка 16 · function

```
UE::CADKernel::TOrientedEntity::TOrientedEntity(TSharedPtr<KeyType> InEntity,EOrientation InDirection)
```

AST · строки 16–20

```
17 Инициализирует — : Entity(InEntity) , Direction(InDirection)
19 Пустое тело функции.
```

<a id="sym-1275722"></a>

## UE::CADKernel::TOrientedEntity::TOrientedEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/OrientedEntity.h, строка 22 · prototype

```
UE::CADKernel::TOrientedEntity::TOrientedEntity()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275723"></a>

## UE::CADKernel::TOrientedEntity::TOrientedEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/OrientedEntity.h, строка 23 · prototype

```
UE::CADKernel::TOrientedEntity::TOrientedEntity(TOrientedEntity &&)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275724"></a>

## UE::CADKernel::TOrientedEntity::TOrientedEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/OrientedEntity.h, строка 24 · prototype

```
UE::CADKernel::TOrientedEntity::TOrientedEntity(const TOrientedEntity &)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275725"></a>

## UE::CADKernel::TOrientedEntity::operator =

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/OrientedEntity.h, строка 25 · prototype

```
TOrientedEntity & UE::CADKernel::TOrientedEntity::operator =(TOrientedEntity &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1275726"></a>

## UE::CADKernel::TOrientedEntity::operator =

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/OrientedEntity.h, строка 26 · prototype

```
TOrientedEntity & UE::CADKernel::TOrientedEntity::operator =(const TOrientedEntity &)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1275727"></a>

## UE::CADKernel::FSession::FSession

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 34 · function

```
UE::CADKernel::FSession::FSession(double InGeometricTolerance)
```

AST · строки 34–38

```
35 Инициализирует — : GeometricTolerance(InGeometricTolerance)
37 Вызывает IntersectionTool::SetTolerance(InGeometricTolerance)
```

<a id="sym-1275728"></a>

## UE::CADKernel::FSession::GetModel

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 40 · function

```
FModel & UE::CADKernel::FSession::GetModel()
```

Границы Ctags · строки 40–40

```
40 Возвращает *GetModelAsShared()
```

<a id="sym-1275729"></a>

## UE::CADKernel::FSession::GetModelAsShared

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 41 · prototype

```
TSharedPtr<FModel> UE::CADKernel::FSession::GetModelAsShared()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273592)

<a id="sym-1275730"></a>

## UE::CADKernel::FSession::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 43 · function

```
void UE::CADKernel::FSession::Serialize(FCADKernelArchive & Ar)
```

AST · строки 43–47

```
45 Операция — Ar << GeometricTolerance
46 Вызывает IntersectionTool::SetTolerance(GeometricTolerance)
```

<a id="sym-1275731"></a>

## UE::CADKernel::FSession::GetDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 49 · function

```
FDatabase & UE::CADKernel::FSession::GetDatabase()
```

Границы Ctags · строки 49–52

```
51 Возвращает Database
```

<a id="sym-1275732"></a>

## UE::CADKernel::FSession::SetGeometricTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 57 · prototype

```
void UE::CADKernel::FSession::SetGeometricTolerance(double NewTolerance)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273598)

Комментарий исходника

```
Tolerance must not be modified as soon as a geometric entity has been build.
```

<a id="sym-1275733"></a>

## UE::CADKernel::FSession::GetGeometricTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 59 · function

```
double UE::CADKernel::FSession::GetGeometricTolerance() const
```

AST · строки 59–62

```
61 Возвращает GeometricTolerance
```

<a id="sym-1275734"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 69 · prototype

```
bool UE::CADKernel::FSession::SaveDatabase(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273590)

Комментарий исходника

```
Save the database as a FAchive in a file
Mandatory: all entity have to have a defined ID
Use SpawnEntityIdent if needed
```

<a id="sym-1275735"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 76 · prototype

```
void UE::CADKernel::FSession::SaveDatabase(const TCHAR * FileName,const TArray<TSharedPtr<FEntity>> & Entities)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273594)

Комментарий исходника

```
Save a selection and all the dependencies as a FAchive in a file
Mandatory: all entity have to have a defined ID
Use SpawnEntityIdent if needed
```

<a id="sym-1275736"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 83 · prototype

```
void UE::CADKernel::FSession::SaveDatabase(const TCHAR * FileName,const TArray<FEntity * > & Entities)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273593)

Комментарий исходника

```
Save a selection and all the dependencies as a FAchive in a file
Mandatory: all entity have to have a defined ID
Use SpawnEntityIdent if needed
```

<a id="sym-1275737"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 90 · function

```
void UE::CADKernel::FSession::SaveDatabase(const TCHAR * FileName,FEntity & Entity)
```

AST · строки 90–95

```
92 Объявляет — TArray<FEntity*> Entities;
93 Вызывает Entities.Emplace(&Entity)
94 Вызывает SaveDatabase(FileName, Entities)
```

<a id="sym-1275738"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 102 · function

```
void UE::CADKernel::FSession::SaveDatabase(const TCHAR * FileName,const TSharedPtr<FEntity> Entity)
```

AST · строки 102–107

```
104 Объявляет — TArray<TSharedPtr<FEntity>> Entities;
105 Вызывает Entities.Emplace(Entity)
106 Вызывает SaveDatabase(FileName, Entities)
```

<a id="sym-1275739"></a>

## UE::CADKernel::FSession::LoadDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 113 · prototype

```
bool UE::CADKernel::FSession::LoadDatabase(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273595)

Комментарий исходника

```
Load and add a database in the current session database
Entity ID is set for all loaded entities
```

<a id="sym-1275740"></a>

## UE::CADKernel::FSession::SaveDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 115 · prototype

```
bool UE::CADKernel::FSession::SaveDatabase(TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273591)

<a id="sym-1275741"></a>

## UE::CADKernel::FSession::LoadDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 116 · prototype

```
bool UE::CADKernel::FSession::LoadDatabase(const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273596)

<a id="sym-1275742"></a>

## UE::CADKernel::FSession::AddDatabase

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 122 · prototype

```
void UE::CADKernel::FSession::AddDatabase(const TArray<uint8> & InRawData)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273597)

Комментарий исходника

```
Add a database defined by a RawData in the current session database
Entity ID is set for all loaded entities
```

<a id="sym-1275743"></a>

## UE::CADKernel::FSession::Clear

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 124 · function

```
void UE::CADKernel::FSession::Clear()
```

Передаёт управление Database.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Database.Empty()
```

<a id="sym-1275744"></a>

## UE::CADKernel::FSession::SpawnEntityIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 134 · function

```
uint32 UE::CADKernel::FSession::SpawnEntityIdent(FEntity & SelectedEntity,bool bForceSpawning=false)
```

Возвращает результат Database.SpawnEntityIdent с аргументами SelectedEntity, bForceSpawning. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Database.SpawnEntityIdent(SelectedEntity, bForceSpawning)
```

<a id="sym-1275745"></a>

## UE::CADKernel::FSession::SpawnEntityIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 139 · function

```
uint32 UE::CADKernel::FSession::SpawnEntityIdents(const TArray<TSharedPtr<FEntity>> & SelectedEntities,bool bForceSpawning=false)
```

Возвращает результат Database.SpawnEntityIdents с аргументами SelectedEntities, bForceSpawning. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Database.SpawnEntityIdents(SelectedEntities, bForceSpawning)
```

<a id="sym-1275746"></a>

## UE::CADKernel::FSession::SpawnEntityIdents

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 144 · function

```
uint32 UE::CADKernel::FSession::SpawnEntityIdents(const TArray<FEntity * > & SelectedEntities,bool bForceSpawning=false)
```

Возвращает результат Database.SpawnEntityIdents с аргументами SelectedEntities, bForceSpawning. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Database.SpawnEntityIdents(SelectedEntities, bForceSpawning)
```

<a id="sym-1275747"></a>

## UE::CADKernel::FSession::GetLastHostId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 149 · function

```
int32 UE::CADKernel::FSession::GetLastHostId() const
```

AST · строки 149–152

```
151 Возвращает LastHostId
```

<a id="sym-1275748"></a>

## UE::CADKernel::FSession::NewHostId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 154 · function

```
int32 UE::CADKernel::FSession::NewHostId()
```

AST · строки 154–157

```
156 Возвращает ++LastHostId
```

<a id="sym-1275749"></a>

## UE::CADKernel::FSession::SetFirstNewHostId

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Session.h, строка 163 · function

```
void UE::CADKernel::FSession::SetFirstNewHostId(int32 StartHostId)
```

Выполняет присваивание LastHostId из StartHostId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в LastHostId значение StartHostId
```

<a id="sym-1275750"></a>

## UE::CADKernel::FPairOfIndex::FPairOfIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Types.h, строка 37 · function

```
UE::CADKernel::FPairOfIndex::FPairOfIndex(int32 InValue1,int32 InValue2)
```

AST · строки 37–41

```
38 Инициализирует — : Value0(InValue1) , Value1(InValue2)
40 Пустое тело функции.
```

<a id="sym-1275751"></a>

## UE::CADKernel::FPairOfIndex::FPairOfIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Types.h, строка 43 · function

```
UE::CADKernel::FPairOfIndex::FPairOfIndex(int32 InValue1)
```

AST · строки 43–47

```
44 Инициализирует — : Value0(InValue1) , Value1(-1)
46 Пустое тело функции.
```

<a id="sym-1275752"></a>

## UE::CADKernel::FPairOfIndex::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Types.h, строка 49 · function

```
int32 & UE::CADKernel::FPairOfIndex::operator [](const int32 Index)
```

Границы Ctags · строки 49–52

```
51 Возвращает Index == 0 ? Value0 : Value1
```

<a id="sym-1275753"></a>

## UE::CADKernel::FPairOfIndex::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Types.h, строка 54 · function

```
const int32 & UE::CADKernel::FPairOfIndex::operator [](const int32 Index) const
```

Границы Ctags · строки 54–57

```
56 Возвращает Index == 0 ? Value0 : Value1
```

<a id="sym-1275754"></a>

## UE::CADKernel::FPairOfIndex::Add

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Types.h, строка 59 · function

```
void UE::CADKernel::FPairOfIndex::Add(const int32 Value)
```

AST · строки 59–72

```
61 Если (Value >= 0)
63   Если (Value0 < 0)
65     Записывает в Value0 значение Value
67   Иначе
67     Если (Value0 != Value && Value1 < 0)
69       Записывает в Value1 значение Value
```

<a id="sym-1275755"></a>

## UE::CADKernel::FPairOfIndex::Add

Source/Runtime/Datasmith/CADKernel/Base/Public/Core/Types.h, строка 74 · function

```
void UE::CADKernel::FPairOfIndex::Add(const FPairOfIndex Values)
```

AST · строки 74–78

```
76 Вызывает Add(Values.Value0)
77 Вызывает Add(Values.Value1)
```

<a id="sym-1275756"></a>

## UE::CADKernel::FCurve::FCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 31 · function

```
UE::CADKernel::FCurve::FCurve(int8 InDimension=3)
```

AST · строки 31–36

```
32 Инициализирует — : FEntityGeom() , Boundary() , Dimension(InDimension)
35 Пустое тело функции.
```

<a id="sym-1275757"></a>

## UE::CADKernel::FCurve::FCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 38 · function

```
UE::CADKernel::FCurve::FCurve(const FLinearBoundary & InBounds,int8 InDimension=3)
```

AST · строки 38–43

```
39 Инициализирует — : FEntityGeom() , Boundary(InBounds) , Dimension(InDimension)
42 Пустое тело функции.
```

<a id="sym-1275758"></a>

## UE::CADKernel::FCurve::MakeNurbsCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 47 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeNurbsCurve(FNurbsCurveData & InNurbsData)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273678)

<a id="sym-1275759"></a>

## UE::CADKernel::FCurve::MakeBezierCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 48 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeBezierCurve(const TArray<FVector> & InPoles)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273679)

<a id="sym-1275760"></a>

## UE::CADKernel::FCurve::MakeSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 49 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeSplineCurve(const TArray<FVector> & InPoles)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273680)

<a id="sym-1275761"></a>

## UE::CADKernel::FCurve::MakeSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 50 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeSplineCurve(const TArray<FVector> & InPoles,const TArray<FVector> & Tangents)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273681)

<a id="sym-1275762"></a>

## UE::CADKernel::FCurve::MakeSplineCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 51 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeSplineCurve(const TArray<FVector> & InPoles,const TArray<FVector> & ArriveTangents,const TArray<FVector> & LeaveTangents)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273682)

<a id="sym-1275763"></a>

## UE::CADKernel::FCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 60 · function

```
void UE::CADKernel::FCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 60–71

```
63 Если (Ar.IsSaving())
65   Объявляет — ECurve CurveType = GetCurveType();
66   Операция — Ar << CurveType
68 Вызывает FEntityGeom::Serialize(Ar)
69 Операция — Ar << Dimension
70 Операция — Ar << Boundary
```

<a id="sym-1275764"></a>

## UE::CADKernel::FCurve::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 76 · prototype

```
TSharedPtr<FEntity> UE::CADKernel::FCurve::Deserialize(FCADKernelArchive & Archive)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273683)

Комментарий исходника

```
Specific method for curve family to instantiate the correct derived class of FCurve
```

<a id="sym-1275765"></a>

## UE::CADKernel::FCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 79 · prototype

```
FInfoEntity & UE::CADKernel::FCurve::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1275766"></a>

## UE::CADKernel::FCurve::GetDimension

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 82 · function

```
int32 UE::CADKernel::FCurve::GetDimension() const
```

AST · строки 82–85

```
84 Возвращает Dimension
```

<a id="sym-1275767"></a>

## UE::CADKernel::FCurve::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 87 · function

```
EEntity UE::CADKernel::FCurve::GetEntityType() const
```

AST · строки 87–90

```
89 Возвращает EEntity::Curve
```

<a id="sym-1275768"></a>

## UE::CADKernel::FCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 92 · prototype

```
ECurve UE::CADKernel::FCurve::GetCurveType() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1275769"></a>

## UE::CADKernel::FCurve::GetUMin

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 94 · function

```
double UE::CADKernel::FCurve::GetUMin() const
```

AST · строки 94–97

```
96 Возвращает Boundary.Min
```

<a id="sym-1275770"></a>

## UE::CADKernel::FCurve::GetUMax

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 99 · function

```
double UE::CADKernel::FCurve::GetUMax() const
```

AST · строки 99–102

```
101 Возвращает Boundary.Max
```

<a id="sym-1275771"></a>

## UE::CADKernel::FCurve::GetBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 104 · function

```
const FLinearBoundary & UE::CADKernel::FCurve::GetBoundary() const
```

Границы Ctags · строки 104–107

```
106 Возвращает Boundary
```

<a id="sym-1275772"></a>

## UE::CADKernel::FCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 109 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1275773"></a>

## UE::CADKernel::FCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 110 · prototype

```
void UE::CADKernel::FCurve::Offset(const FVector & OffsetDirection)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1275774"></a>

## UE::CADKernel::FCurve::GetLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 112 · prototype

```
double UE::CADKernel::FCurve::GetLength(double Tolerance) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273667)

<a id="sym-1275775"></a>

## UE::CADKernel::FCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 118 · function

```
void UE::CADKernel::FCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает ensureCADKernel(false)
```

<a id="sym-1275776"></a>

## UE::CADKernel::FCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 127 · function

```
FVector UE::CADKernel::FCurve::EvaluatePoint(double Coordinate) const
```

AST · строки 127–132

```
129 Объявляет — FCurvePoint OutPoint;
130 Вызывает EvaluatePoint(Coordinate, OutPoint)
131 Возвращает OutPoint.Point
```

<a id="sym-1275777"></a>

## UE::CADKernel::FCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 138 · function

```
void UE::CADKernel::FCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает ensureCADKernel(false)
```

<a id="sym-1275778"></a>

## UE::CADKernel::FCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 147 · function

```
FVector2d UE::CADKernel::FCurve::Evaluate2DPoint(double Coordinate) const
```

AST · строки 147–152

```
149 Объявляет — FCurvePoint2D OutPoint;
150 Вызывает Evaluate2DPoint(Coordinate, OutPoint)
151 Возвращает OutPoint.Point
```

<a id="sym-1275779"></a>

## UE::CADKernel::FCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 158 · function

```
void UE::CADKernel::FCurve::Evaluate2DPoint(double Coordinate,FVector2d & OutPoint) const
```

AST · строки 158–164

```
160 Вызывает ensureCADKernel(Dimension == 2)
161 Объявляет — FCurvePoint2D CurvePoint;
162 Вызывает Evaluate2DPoint(Coordinate, CurvePoint)
163 Записывает в OutPoint значение CurvePoint.Point
```

<a id="sym-1275780"></a>

## UE::CADKernel::FCurve::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 170 · prototype

```
void UE::CADKernel::FCurve::EvaluatePoints(const TArray<double> & Coordinates,TArray<FCurvePoint> & OutPoints,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273668)

Комментарий исходника

```
Evaluate exact 3D points of the curve at the input Coordinates
The function can only be used with 3D curve (Dimension == 3)
```

<a id="sym-1275781"></a>

## UE::CADKernel::FCurve::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 176 · prototype

```
void UE::CADKernel::FCurve::EvaluatePoints(const TArray<double> & Coordinates,TArray<FVector> & OutPoints) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273669)

Комментарий исходника

```
Evaluate exact 3D points of the curve at the input Coordinates
The function can only be used with 3D curve (Dimension == 3)
```

<a id="sym-1275782"></a>

## UE::CADKernel::FCurve::Evaluate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 182 · prototype

```
void UE::CADKernel::FCurve::Evaluate2DPoints(const TArray<double> & Coordinates,TArray<FVector2d> & OutPoints) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273671)

Комментарий исходника

```
Evaluate exact 2D points of the curve at the input Coordinates
The function can only be used with 2D curve (Dimension == 2)
```

<a id="sym-1275783"></a>

## UE::CADKernel::FCurve::Evaluate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 188 · prototype

```
void UE::CADKernel::FCurve::Evaluate2DPoints(const TArray<double> & Coordinates,TArray<FCurvePoint2D> & OutPoints,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273670)

Комментарий исходника

```
Evaluate exact 2D points of the curve at the input Coordinates
The function can only be used with 2D curve (Dimension == 2)
```

<a id="sym-1275784"></a>

## UE::CADKernel::FCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 190 · function

```
void UE::CADKernel::FCurve::FindNotDerivableCoordinates(int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

Возвращает результат FindNotDerivableCoordinates с аргументами Boundary, DerivativeOrder, OutNotDerivableCoordinates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FindNotDerivableCoordinates(Boundary, DerivativeOrder, OutNotDerivableCoordinates)
```

<a id="sym-1275785"></a>

## UE::CADKernel::FCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 194 · prototype

```
void UE::CADKernel::FCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273672)

<a id="sym-1275786"></a>

## UE::CADKernel::FCurve::Presample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 201 · function

```
void UE::CADKernel::FCurve::Presample(TArray<double> & OutSampling,double Tolerance) const
```

Передаёт управление Presample с аргументами Boundary, Tolerance, OutSampling. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Presample(Boundary, Tolerance, OutSampling)
```

<a id="sym-1275787"></a>

## UE::CADKernel::FCurve::Presample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 206 · prototype

```
void UE::CADKernel::FCurve::Presample(const FLinearBoundary & InBoundary,double Tolerance,TArray<double> & OutSampling) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273677)

<a id="sym-1275788"></a>

## UE::CADKernel::FCurve::MakeBoundedCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 212 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::MakeBoundedCurve(const FLinearBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273674)

Комментарий исходника

```
Make a new curve based on the new bounds.
If the new bound is nearly equal to the initial bound, no curve is made (return TSharedPtr<FCurve>())
```

<a id="sym-1275789"></a>

## UE::CADKernel::FCurve::Rebound

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 217 · prototype

```
TSharedPtr<FCurve> UE::CADKernel::FCurve::Rebound(const FLinearBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273673)

Комментарий исходника

```
Rebound the curve, if not possible make a new curve based on the new bounds.
```

<a id="sym-1275790"></a>

## UE::CADKernel::FCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 222 · function

```
void UE::CADKernel::FCurve::ExtendTo(const FVector & DesiredPosition)
```

AST · строки 222–226

```
224 Вызывает ensureCADKernel(Dimension == 3)
225 Вызывает ensureCADKernel(false)
```

<a id="sym-1275791"></a>

## UE::CADKernel::FCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 231 · function

```
void UE::CADKernel::FCurve::ExtendTo(const FVector2d & DesiredPosition)
```

AST · строки 231–236

```
233 Вызывает ensureCADKernel(Dimension == 2)
234 Объявляет — FVector Point(DesiredPosition, 0.);
235 Вызывает ExtendTo(Point)
```

<a id="sym-1275792"></a>

## UE::CADKernel::FCurve::ComputeLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 240 · prototype

```
double UE::CADKernel::FCurve::ComputeLength(const FLinearBoundary & InBoundary,double Tolerance) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273675)

<a id="sym-1275793"></a>

## UE::CADKernel::FCurve::ComputeLength2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/Curve.h, строка 241 · prototype

```
double UE::CADKernel::FCurve::ComputeLength2D(const FLinearBoundary & InBoundary,double Tolerance) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273676)

<a id="sym-1275794"></a>

## UE::CADKernel::CurveUtilities::GetPoleCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 15 · prototype

```
int32 UE::CADKernel::CurveUtilities::GetPoleCount(const UE::CADKernel::FCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273692)

<a id="sym-1275795"></a>

## UE::CADKernel::CurveUtilities::GetPoleCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 16 · prototype

```
int32 UE::CADKernel::CurveUtilities::GetPoleCount(const UE::CADKernel::FRestrictionCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273693)

<a id="sym-1275796"></a>

## UE::CADKernel::CurveUtilities::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 18 · prototype

```
TArray<FVector> UE::CADKernel::CurveUtilities::GetPoles(const UE::CADKernel::FCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273688)

<a id="sym-1275797"></a>

## UE::CADKernel::CurveUtilities::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 19 · prototype

```
TArray<FVector2d> UE::CADKernel::CurveUtilities::GetPoles(const UE::CADKernel::FRestrictionCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273689)

<a id="sym-1275798"></a>

## UE::CADKernel::CurveUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 20 · prototype

```
TArray<FVector2d> UE::CADKernel::CurveUtilities::Get2DPolyline(const UE::CADKernel::FRestrictionCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273690)

<a id="sym-1275799"></a>

## UE::CADKernel::CurveUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 21 · prototype

```
TArray<FVector> UE::CADKernel::CurveUtilities::Get3DPolyline(const UE::CADKernel::FRestrictionCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273691)

<a id="sym-1275800"></a>

## UE::CADKernel::CurveUtilities::GetDegree

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 23 · prototype

```
int32 UE::CADKernel::CurveUtilities::GetDegree(const UE::CADKernel::FCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273694)

<a id="sym-1275801"></a>

## UE::CADKernel::CurveUtilities::GetDegree

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/CurveUtilities.h, строка 24 · prototype

```
int32 UE::CADKernel::CurveUtilities::GetDegree(const UE::CADKernel::FRestrictionCurve & Curve)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273695)

<a id="sym-1275802"></a>

## UE::CADKernel::FRestrictionCurve::FRestrictionCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 42 · function

```
UE::CADKernel::FRestrictionCurve::FRestrictionCurve(TSharedRef<FSurface> InCarrierSurface,TSharedRef<FCurve> InCurve2D)
```

AST · строки 42–47

```
43 Инициализирует — : FSurfacicCurve(InCurve2D, InCarrierSurface) , Polyline(InCarrierSurface, InCurve2D)
46 Записывает в MinLinearTolerance значение Boundary.ComputeMinimalTolerance()
```

<a id="sym-1275803"></a>

## UE::CADKernel::FRestrictionCurve::FRestrictionCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 49 · prototype

```
UE::CADKernel::FRestrictionCurve::FRestrictionCurve()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275804"></a>

## UE::CADKernel::FRestrictionCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 53 · function

```
void UE::CADKernel::FRestrictionCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 53–61

```
55 Вызывает FSurfacicCurve::Serialize(Ar)
56 Вызывает Polyline.Serialize(Ar)
57 Если (Ar.IsLoading())
59   Записывает в MinLinearTolerance значение Boundary.ComputeMinimalTolerance()
```

<a id="sym-1275805"></a>

## UE::CADKernel::FRestrictionCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 64 · prototype

```
FInfoEntity & UE::CADKernel::FRestrictionCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273801)

<a id="sym-1275806"></a>

## UE::CADKernel::FRestrictionCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 67 · function

```
ECurve UE::CADKernel::FRestrictionCurve::GetCurveType() const
```

AST · строки 67–70

```
69 Возвращает ECurve::Restriction
```

<a id="sym-1275807"></a>

## UE::CADKernel::FRestrictionCurve::GetPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 72 · function

```
const FSurfacicPolyline & UE::CADKernel::FRestrictionCurve::GetPolyline() const
```

Границы Ctags · строки 72–75

```
74 Возвращает Polyline
```

<a id="sym-1275808"></a>

## UE::CADKernel::FRestrictionCurve::Get2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 77 · function

```
const TSharedRef<FCurve> UE::CADKernel::FRestrictionCurve::Get2DCurve() const
```

Возвращает результат Curve2D.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Curve2D.ToSharedRef()
```

<a id="sym-1275809"></a>

## UE::CADKernel::FRestrictionCurve::GetMinLinearTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 82 · function

```
double UE::CADKernel::FRestrictionCurve::GetMinLinearTolerance() const
```

AST · строки 82–85

```
84 Возвращает MinLinearTolerance
```

<a id="sym-1275810"></a>

## UE::CADKernel::FRestrictionCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 87 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FRestrictionCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 87–91

```
89 Вызывает ensureCADKernel(false)
90 Возвращает TSharedPtr<FEntityGeom>()
```

<a id="sym-1275811"></a>

## UE::CADKernel::FRestrictionCurve::Approximate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 97 · function

```
FVector2d UE::CADKernel::FRestrictionCurve::Approximate2DPoint(double InCoordinate) const
```

Возвращает результат Polyline.Approximate2DPoint с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Polyline.Approximate2DPoint(InCoordinate)
```

<a id="sym-1275812"></a>

## UE::CADKernel::FRestrictionCurve::Approximate3DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 106 · function

```
FVector UE::CADKernel::FRestrictionCurve::Approximate3DPoint(double InCoordinate) const
```

Возвращает результат Polyline.Approximate3DPoint с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает Polyline.Approximate3DPoint(InCoordinate)
```

<a id="sym-1275813"></a>

## UE::CADKernel::FRestrictionCurve::GetTangentAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 111 · function

```
FVector UE::CADKernel::FRestrictionCurve::GetTangentAt(double InCoordinate) const
```

Возвращает результат Polyline.GetTangentAt с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Polyline.GetTangentAt(InCoordinate)
```

<a id="sym-1275814"></a>

## UE::CADKernel::FRestrictionCurve::GetTangent2DAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 116 · function

```
FVector2d UE::CADKernel::FRestrictionCurve::GetTangent2DAt(double InCoordinate) const
```

Возвращает результат Polyline.GetTangent2DAt с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Polyline.GetTangent2DAt(InCoordinate)
```

<a id="sym-1275815"></a>

## UE::CADKernel::FRestrictionCurve::Approximate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 125 · function

```
void UE::CADKernel::FRestrictionCurve::Approximate2DPoints(const TArray<double> & InCoordinates,TArray<FVector2d> & OutPoints) const
```

Возвращает результат Polyline.Approximate2DPoints с аргументами InCoordinates, OutPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Polyline.Approximate2DPoints(InCoordinates, OutPoints)
```

<a id="sym-1275816"></a>

## UE::CADKernel::FRestrictionCurve::Approximate3DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 134 · function

```
void UE::CADKernel::FRestrictionCurve::Approximate3DPoints(const TArray<double> & InCoordinates,TArray<FVector> & OutPoints) const
```

Возвращает результат Polyline.Approximate3DPoints с аргументами InCoordinates, OutPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Polyline.Approximate3DPoints(InCoordinates, OutPoints)
```

<a id="sym-1275817"></a>

## UE::CADKernel::FRestrictionCurve::ApproximatePolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 142 · function

```
void UE::CADKernel::FRestrictionCurve::ApproximatePolyline(FSurfacicPolyline & OutPolyline) const
```

Передаёт управление Polyline.ApproximatePolyline с аргументами OutPolyline. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает Polyline.ApproximatePolyline(OutPolyline)
```

<a id="sym-1275818"></a>

## UE::CADKernel::FRestrictionCurve::GetCoordinateOfProjectedPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 148 · function

```
double UE::CADKernel::FRestrictionCurve::GetCoordinateOfProjectedPoint(const FLinearBoundary & InBoundary,const PointType & PointOnEdge,PointType & ProjectedPoint) const
```

Возвращает результат Polyline.GetCoordinateOfProjectedPoint с аргументами InBoundary, PointOnEdge, ProjectedPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Polyline.GetCoordinateOfProjectedPoint(InBoundary, PointOnEdge, ProjectedPoint)
```

<a id="sym-1275819"></a>

## UE::CADKernel::FRestrictionCurve::ProjectPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 154 · function

```
void UE::CADKernel::FRestrictionCurve::ProjectPoints(const FLinearBoundary & InBoundary,const TArray<PointType> & InPointsToProject,TArray<double> & ProjectedPointCoordinates,TArray<PointType> & ProjectedPoints) const
```

Передаёт управление Polyline.ProjectPoints с аргументами InBoundary, InPointsToProject, ProjectedPointCoordinates, ProjectedPoints. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает Polyline.ProjectPoints(InBoundary, InPointsToProject, ProjectedPointCoordinates, ProjectedPoints)
```

<a id="sym-1275820"></a>

## UE::CADKernel::FRestrictionCurve::ProjectTwinCurvePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 163 · function

```
void UE::CADKernel::FRestrictionCurve::ProjectTwinCurvePoints(const FLinearBoundary & InBoundary,const TArray<FVector> & InPointsToProject,bool bSameOrientation,TArray<double> & OutProjectedPointCoords,double ToleranceOfProjection) const
```

Передаёт управление Polyline.ProjectCoincidentalPolyline с аргументами InBoundary, InPointsToProject, bSameOrientation, OutProjectedPointCoords, ToleranceOfProjection. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Polyline.ProjectCoincidentalPolyline(InBoundary, InPointsToProject, bSameOrientation, OutProjectedPointCoords, ToleranceOfProjection)
```

<a id="sym-1275821"></a>

## UE::CADKernel::FRestrictionCurve::ComputeIntersectionsWithIsos

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 168 · function

```
void UE::CADKernel::FRestrictionCurve::ComputeIntersectionsWithIsos(const FLinearBoundary & InBoundary,const TArray<double> & InIsoCoordinates,const EIso InTypeIso,const FSurfacicTolerance & ToleranceIso,TArray<double> & OutIntersection) const
```

Передаёт управление Polyline.ComputeIntersectionsWithIsos с аргументами InBoundary, InIsoCoordinates, InTypeIso, ToleranceIso, OutIntersection. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Polyline.ComputeIntersectionsWithIsos(InBoundary, InIsoCoordinates, InTypeIso, ToleranceIso, OutIntersection)
```

<a id="sym-1275822"></a>

## UE::CADKernel::FRestrictionCurve::CheckIfDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 180 · function

```
void UE::CADKernel::FRestrictionCurve::CheckIfDegenerated(const FLinearBoundary & InBoundary,bool & bDegeneration2D,bool & bDegeneration3D,double & Length3D) const
```

AST · строки 180–192

```
182 Если (Polyline.Coordinates.Num() < 2)
184   Записывает в bDegeneration2D значение true
185   Записывает в bDegeneration3D значение true
186   Записывает в Length3D значение 0.
187   Завершает вызов без значения
189 Объявляет — double Tolerance = GetCarrierSurface()->Get3DTolerance();
190 Объявляет — const FSurfacicTolerance& Tolerances2D = GetCarrierSurface()->GetIsoTolerances();
191 Вызывает Polyline.CheckIfDegenerated(Tolerance, Tolerances2D, InBoundary, bDegeneration2D, bDegeneration3D, Length3D)
```

<a id="sym-1275823"></a>

## UE::CADKernel::FRestrictionCurve::GetExtremities

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 194 · function

```
void UE::CADKernel::FRestrictionCurve::GetExtremities(const FLinearBoundary & InBoundary,FSurfacicCurveExtremities & Extremities) const
```

AST · строки 194–199

```
196 Объявляет — double Tolerance = GetCarrierSurface()->Get3DTolerance();
197 Объявляет — const FSurfacicTolerance& Tolerances2D = GetCarrierSurface()->GetIsoTolerances();
198 Вызывает Polyline.GetExtremities(InBoundary, Tolerance, Tolerances2D, Extremities)
```

<a id="sym-1275824"></a>

## UE::CADKernel::FRestrictionCurve::GetToleranceAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 201 · function

```
double UE::CADKernel::FRestrictionCurve::GetToleranceAt(const double InCoordinate)
```

AST · строки 201–208

```
203 Объявляет — FDichotomyFinder Finder(Polyline.GetCoordinates());
204 Объявляет — const int32 Index = Finder.Find(InCoordinate);
205 Объявляет — const double Tolerance = GetCarrierSurface()->Get3DTolerance();
207 Возвращает Polyline.ComputeLinearToleranceAt(Tolerance, MinLinearTolerance, Index)
```

<a id="sym-1275825"></a>

## UE::CADKernel::FRestrictionCurve::GetExtremityTolerances

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 210 · function

```
FVector2d UE::CADKernel::FRestrictionCurve::GetExtremityTolerances(const FLinearBoundary & InBoundary)
```

AST · строки 210–222

```
212 Объявляет — FDichotomyFinder Finder(Polyline.GetCoordinates());
213 Объявляет — const int32 StartIndex = Finder.Find(InBoundary.Min);
214 Объявляет — const int32 EndIndex = Finder.Find(InBoundary.Max);
216 Объявляет — const double Tolerance = GetCarrierSurface()->Get3DTolerance();
218 Объявляет — FVector2d ExtremityTolerance;
219 Записывает в ExtremityTolerance[0] значение Polyline.ComputeLinearToleranceAt(Tolerance, MinLinearTolerance, StartIndex)
220 Записывает в ExtremityTolerance[1] значение Polyline.ComputeLinearToleranceAt(Tolerance, MinLinearTolerance, EndIndex)
221 Возвращает ExtremityTolerance
```

<a id="sym-1275826"></a>

## UE::CADKernel::FRestrictionCurve::GetPolylineSize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 227 · function

```
int32 UE::CADKernel::FRestrictionCurve::GetPolylineSize()
```

Возвращает результат Polyline.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает Polyline.Size()
```

<a id="sym-1275827"></a>

## UE::CADKernel::FRestrictionCurve::GetDiscretizationPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 236 · function

```
void UE::CADKernel::FRestrictionCurve::GetDiscretizationPoints(const FLinearBoundary & InBoundary,EOrientation Orientation,TArray<PointType> & OutPoints) const
```

Передаёт управление Polyline.GetSubPolyline с аргументами InBoundary, Orientation, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает Polyline.GetSubPolyline(InBoundary, Orientation, OutPoints)
```

<a id="sym-1275828"></a>

## UE::CADKernel::FRestrictionCurve::GetDiscretizationPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 245 · function

```
void UE::CADKernel::FRestrictionCurve::GetDiscretizationPoints(const FLinearBoundary & InBoundary,TArray<double> & OutCoordinates,TArray<PointType> & OutPoints) const
```

Передаёт управление Polyline.GetSubPolyline с аргументами InBoundary, OutCoordinates, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает Polyline.GetSubPolyline(InBoundary, OutCoordinates, OutPoints)
```

<a id="sym-1275829"></a>

## UE::CADKernel::FRestrictionCurve::Sample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 253 · function

```
void UE::CADKernel::FRestrictionCurve::Sample(const FLinearBoundary & InBoundary,const double DesiredSegmentLength,TArray<double> & OutCoordinates) const
```

Передаёт управление Polyline.Sample с аргументами InBoundary, DesiredSegmentLength, OutCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Polyline.Sample(InBoundary, DesiredSegmentLength, OutCoordinates)
```

<a id="sym-1275830"></a>

## UE::CADKernel::FRestrictionCurve::ApproximateLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 258 · function

```
double UE::CADKernel::FRestrictionCurve::ApproximateLength(const FLinearBoundary & InBoundary) const
```

Возвращает результат Polyline.GetLength с аргументами InBoundary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает Polyline.GetLength(InBoundary)
```

<a id="sym-1275831"></a>

## UE::CADKernel::FRestrictionCurve::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 263 · prototype

```
void UE::CADKernel::FRestrictionCurve::ExtendTo(const FVector2d & Point)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273799)

<a id="sym-1275832"></a>

## UE::CADKernel::FRestrictionCurve::IsIso

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 265 · function

```
bool UE::CADKernel::FRestrictionCurve::IsIso(EIso Iso,double ErrorTolerance=DOUBLE_SMALL_NUMBER) const
```

Возвращает результат Polyline.IsIso с аргументами Iso, ErrorTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Polyline.IsIso(Iso, ErrorTolerance)
```

<a id="sym-1275833"></a>

## UE::CADKernel::FRestrictionCurve::Offset2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 270 · prototype

```
void UE::CADKernel::FRestrictionCurve::Offset2D(const FVector2d & OffsetDirection)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273800)

<a id="sym-1275834"></a>

## UE::CADKernel::FRestrictionCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/RestrictionCurve.h, строка 275 · function

```
void UE::CADKernel::FRestrictionCurve::Offset(const FVector & OffsetDirection)
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает ensureCADKernel(false)
```

<a id="sym-1275835"></a>

## UE::CADKernel::FSurfacicCurve::FSurfacicCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 30 · function

```
UE::CADKernel::FSurfacicCurve::FSurfacicCurve(TSharedRef<FCurve> InCurve2D,TSharedRef<FSurface> InSurface)
```

AST · строки 30–36

```
31 Инициализирует — : FCurve(InCurve2D->GetBoundary()) , Curve2D(InCurve2D) , CarrierSurface(InSurface)
35 Вызывает ensureCADKernel(Curve2D.IsValid())
```

<a id="sym-1275836"></a>

## UE::CADKernel::FSurfacicCurve::FSurfacicCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 38 · prototype

```
UE::CADKernel::FSurfacicCurve::FSurfacicCurve()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275837"></a>

## UE::CADKernel::FSurfacicCurve::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 42 · function

```
void UE::CADKernel::FSurfacicCurve::Serialize(FCADKernelArchive & Ar)
```

AST · строки 42–47

```
44 Вызывает FCurve::Serialize(Ar)
45 Вызывает SerializeIdent(Ar, Curve2D)
46 Вызывает SerializeIdent(Ar, CarrierSurface)
```

<a id="sym-1275838"></a>

## UE::CADKernel::FSurfacicCurve::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 49 · function

```
void UE::CADKernel::FSurfacicCurve::SpawnIdent(FDatabase & Database)
```

AST · строки 49–58

```
51 Если (!FEntity::SetId(Database))
53   Завершает вызов без значения
56 Вызывает Curve2D->SpawnIdent(Database)
57 Вызывает CarrierSurface->SpawnIdent(Database)
```

<a id="sym-1275839"></a>

## UE::CADKernel::FSurfacicCurve::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 60 · function

```
void UE::CADKernel::FSurfacicCurve::ResetMarkersRecursively() const
```

AST · строки 60–65

```
62 Вызывает ResetMarkers()
63 Вызывает Curve2D->ResetMarkersRecursively()
64 Вызывает CarrierSurface->ResetMarkersRecursively()
```

<a id="sym-1275840"></a>

## UE::CADKernel::FSurfacicCurve::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 68 · prototype

```
FInfoEntity & UE::CADKernel::FSurfacicCurve::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273861)

<a id="sym-1275841"></a>

## UE::CADKernel::FSurfacicCurve::GetCurveType

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 71 · function

```
ECurve UE::CADKernel::FSurfacicCurve::GetCurveType() const
```

AST · строки 71–74

```
73 Возвращает ECurve::Surfacic
```

<a id="sym-1275842"></a>

## UE::CADKernel::FSurfacicCurve::Get2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 76 · function

```
const TSharedPtr<FCurve> & UE::CADKernel::FSurfacicCurve::Get2DCurve() const
```

Границы Ctags · строки 76–79

```
78 Возвращает Curve2D
```

<a id="sym-1275843"></a>

## UE::CADKernel::FSurfacicCurve::Get2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 81 · function

```
TSharedPtr<FCurve> & UE::CADKernel::FSurfacicCurve::Get2DCurve()
```

Границы Ctags · строки 81–84

```
83 Возвращает Curve2D
```

<a id="sym-1275844"></a>

## UE::CADKernel::FSurfacicCurve::GetCarrierSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 86 · function

```
const TSharedRef<FSurface> UE::CADKernel::FSurfacicCurve::GetCarrierSurface() const
```

Возвращает результат CarrierSurface.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает CarrierSurface.ToSharedRef()
```

<a id="sym-1275845"></a>

## UE::CADKernel::FSurfacicCurve::Set2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 91 · function

```
void UE::CADKernel::FSurfacicCurve::Set2DCurve(TSharedPtr<FCurve> & NewCurve2D)
```

AST · строки 91–95

```
93 Вызывает ensureCADKernel(NewCurve2D.IsValid())
94 Записывает в Curve2D значение NewCurve2D
```

<a id="sym-1275846"></a>

## UE::CADKernel::FSurfacicCurve::GetSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 97 · function

```
const TSharedPtr<FSurface> & UE::CADKernel::FSurfacicCurve::GetSurface() const
```

Границы Ctags · строки 97–100

```
99 Возвращает CarrierSurface
```

<a id="sym-1275847"></a>

## UE::CADKernel::FSurfacicCurve::GetSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 102 · function

```
TSharedPtr<FSurface> & UE::CADKernel::FSurfacicCurve::GetSurface()
```

Границы Ctags · строки 102–105

```
104 Возвращает CarrierSurface
```

<a id="sym-1275848"></a>

## UE::CADKernel::FSurfacicCurve::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 107 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSurfacicCurve::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273860)

<a id="sym-1275849"></a>

## UE::CADKernel::FSurfacicCurve::Offset

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 112 · function

```
void UE::CADKernel::FSurfacicCurve::Offset(const FVector & OffsetDirection)
```

Передаёт управление ensureCADKernel с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает ensureCADKernel(false)
```

<a id="sym-1275850"></a>

## UE::CADKernel::FSurfacicCurve::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 117 · prototype

```
void UE::CADKernel::FSurfacicCurve::EvaluatePoint(double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273856)

<a id="sym-1275851"></a>

## UE::CADKernel::FSurfacicCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 119 · function

```
void UE::CADKernel::FSurfacicCurve::Evaluate2DPoint(double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder=0) const
```

Передаёт управление Curve2D->Evaluate2DPoint с аргументами Coordinate, OutPoint, DerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Curve2D->Evaluate2DPoint(Coordinate, OutPoint, DerivativeOrder)
```

<a id="sym-1275852"></a>

## UE::CADKernel::FSurfacicCurve::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 124 · function

```
void UE::CADKernel::FSurfacicCurve::Evaluate2DPoint(double Coordinate,FVector2d & OutPoint) const
```

Передаёт управление Curve2D->Evaluate2DPoint с аргументами Coordinate, OutPoint. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Curve2D->Evaluate2DPoint(Coordinate, OutPoint)
```

<a id="sym-1275853"></a>

## UE::CADKernel::FSurfacicCurve::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 129 · prototype

```
void UE::CADKernel::FSurfacicCurve::EvaluatePoints(const TArray<double> & Coordinates,TArray<FCurvePoint> & OutPoints,int32 DerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273857)

<a id="sym-1275854"></a>

## UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 131 · prototype

```
void UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolyline(FSurfacicPolyline & OutPolyline) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273859)

<a id="sym-1275855"></a>

## UE::CADKernel::FSurfacicCurve::Evaluate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 133 · function

```
void UE::CADKernel::FSurfacicCurve::Evaluate2DPoints(const TArray<double> & Coordinates,TArray<FVector2d> & OutPoints) const
```

Передаёт управление Curve2D->Evaluate2DPoints с аргументами Coordinates, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Curve2D->Evaluate2DPoints(Coordinates, OutPoints)
```

<a id="sym-1275856"></a>

## UE::CADKernel::FSurfacicCurve::Evaluate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 138 · function

```
void UE::CADKernel::FSurfacicCurve::Evaluate2DPoints(const TArray<double> & Coordinates,TArray<FCurvePoint2D> & OutPoints,int32 DerivativeOrder=0) const
```

Передаёт управление Curve2D->Evaluate2DPoints с аргументами Coordinates, OutPoints, DerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает Curve2D->Evaluate2DPoints(Coordinates, OutPoints, DerivativeOrder)
```

<a id="sym-1275857"></a>

## UE::CADKernel::FSurfacicCurve::FindNotDerivableCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 143 · prototype

```
void UE::CADKernel::FSurfacicCurve::FindNotDerivableCoordinates(const FLinearBoundary & InBoundary,int32 DerivativeOrder,TArray<double> & OutNotDerivableCoordinates) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273862)

<a id="sym-1275858"></a>

## UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolylineWithNormalAndTangent

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Curves/SurfacicCurve.h, строка 145 · prototype

```
void UE::CADKernel::FSurfacicCurve::EvaluateSurfacicPolylineWithNormalAndTangent(FSurfacicPolyline & OutPolyline) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273858)

<a id="sym-1275859"></a>

## UE::CADKernel::Other

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoEnum.h, строка 76 · function

```
EIso UE::CADKernel::Other(const EIso Iso)
```

AST · строки 76–79

```
78 Возвращает Iso == EIso::IsoU ? EIso::IsoV : EIso::IsoU
```

<a id="sym-1275860"></a>

## UE::CADKernel::SameOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoEnum.h, строка 104 · function

```
EOrientation UE::CADKernel::SameOrientation(bool bIsSameOrientation)
```

AST · строки 104–114

```
106 Если (bIsSameOrientation)
108   Возвращает EOrientation::Front
110 Иначе
112   Возвращает EOrientation::Back
```

<a id="sym-1275861"></a>

## UE::CADKernel::GetReverseOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoEnum.h, строка 116 · function

```
EOrientation UE::CADKernel::GetReverseOrientation(EOrientation Orientation)
```

AST · строки 116–126

```
118 Если (Orientation == EOrientation::Front)
120   Возвращает EOrientation::Back
122 Иначе
124   Возвращает EOrientation::Front
```

<a id="sym-1275862"></a>

## UE::CADKernel::SwapOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoEnum.h, строка 128 · function

```
void UE::CADKernel::SwapOrientation(EOrientation & Orientation)
```

AST · строки 128–138

```
130 Если (Orientation == EOrientation::Front)
132   Записывает в Orientation значение EOrientation::Back
134 Иначе
136   Записывает в Orientation значение EOrientation::Front
```

<a id="sym-1275863"></a>

## UE::CADKernel::FCurvePoint::FCurvePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 56 · prototype

```
UE::CADKernel::FCurvePoint::FCurvePoint()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275864"></a>

## UE::CADKernel::FCurvePoint::FCurvePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 58 · function

```
UE::CADKernel::FCurvePoint::FCurvePoint(FVector InPoint)
```

AST · строки 58–63

```
59 Инициализирует — : Point(InPoint)
61 Записывает в Gradient значение FVector::ZeroVector
62 Записывает в Laplacian значение FVector::ZeroVector
```

<a id="sym-1275865"></a>

## UE::CADKernel::FCurvePoint::Init

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 65 · function

```
void UE::CADKernel::FCurvePoint::Init()
```

AST · строки 65–70

```
67 Записывает в Point значение FVector::ZeroVector
68 Записывает в Gradient значение FVector::ZeroVector
69 Записывает в Laplacian значение FVector::ZeroVector
```

<a id="sym-1275866"></a>

## UE::CADKernel::FCurvePoint::Combine

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 76 · function

```
void UE::CADKernel::FCurvePoint::Combine(const FCurvePoint2D & Point2D,const FSurfacicPoint & SurfacicPoint)
```

AST · строки 76–99

```
78 Вызывает ensureCADKernel(Point2D.DerivativeOrder >= 0)
79 Вызывает ensureCADKernel(SurfacicPoint.DerivativeOrder >= 0)
81 Вызывает ensureCADKernel(Point2D.DerivativeOrder <= SurfacicPoint.DerivativeOrder)
83 Записывает в DerivativeOrder значение Point2D.DerivativeOrder
84 Записывает в Point значение SurfacicPoint.Point
86 Если (DerivativeOrder > 0)
88   Записывает в Gradient значение SurfacicPoint.GradientU * Point2D.Gradient.X + SurfacicPoint.GradientV * Point2D.Gradient.Y
91 Если (DerivativeOrder > 1)
93   Записывает в Laplacian значение SurfacicPoint.LaplacianU * FMath::Square(Point2D.Gradient.X) + 2.0 * SurfacicPoint.LaplacianUV * Point2D.Gradient.X * Point2D.Gradient.Y + SurfacicPoint.LaplacianV * FMath::Square(Point2D.Gradient.Y) + SurfacicPoint.GradientU * Point2D.Laplacian.X + SurfacicPoint.GradientV * Point2D.Laplacian.Y
```

<a id="sym-1275867"></a>

## UE::CADKernel::FCoordinateGrid::FCoordinateGrid

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 106 · function

```
UE::CADKernel::FCoordinateGrid::FCoordinateGrid()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-1275868"></a>

## UE::CADKernel::FCoordinateGrid::FCoordinateGrid

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 110 · function

```
UE::CADKernel::FCoordinateGrid::FCoordinateGrid(const TArray<double> & InUCoordinates,const TArray<double> & InVCoordinates)
```

AST · строки 110–114

```
112 Записывает в Coordinates[EIso::IsoU] значение InUCoordinates
113 Записывает в Coordinates[EIso::IsoV] значение InVCoordinates
```

<a id="sym-1275869"></a>

## UE::CADKernel::FCoordinateGrid::Swap

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 116 · function

```
void UE::CADKernel::FCoordinateGrid::Swap(TArray<double> & InUCoordinates,TArray<double> & InVCoordinates)
```

AST · строки 116–120

```
118 Вызывает ::Swap(Coordinates[EIso::IsoU], InUCoordinates)
119 Вызывает ::Swap(Coordinates[EIso::IsoV], InVCoordinates)
```

<a id="sym-1275870"></a>

## UE::CADKernel::FCoordinateGrid::Count

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 122 · function

```
int32 UE::CADKernel::FCoordinateGrid::Count() const
```

AST · строки 122–125

```
124 Возвращает Coordinates[EIso::IsoU].Num() * Coordinates[EIso::IsoV].Num()
```

<a id="sym-1275871"></a>

## UE::CADKernel::FCoordinateGrid::IsoCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 127 · function

```
int32 UE::CADKernel::FCoordinateGrid::IsoCount(EIso Iso) const
```

AST · строки 127–130

```
129 Возвращает Coordinates[Iso].Num()
```

<a id="sym-1275872"></a>

## UE::CADKernel::FCoordinateGrid::SetNum

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 132 · function

```
void UE::CADKernel::FCoordinateGrid::SetNum(int32 UNumber,int32 VNumber)
```

AST · строки 132–136

```
134 Вызывает Coordinates[0].SetNum(UNumber)
135 Вызывает Coordinates[1].SetNum(VNumber)
```

<a id="sym-1275873"></a>

## UE::CADKernel::FCoordinateGrid::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 138 · function

```
void UE::CADKernel::FCoordinateGrid::Empty(int32 UNumber=0,int32 VNumber=0)
```

AST · строки 138–142

```
140 Вызывает Coordinates[0].Empty(UNumber)
141 Вызывает Coordinates[1].Empty(VNumber)
```

<a id="sym-1275874"></a>

## UE::CADKernel::FCoordinateGrid::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 144 · function

```
TArray<double> & UE::CADKernel::FCoordinateGrid::operator [](EIso Iso)
```

Границы Ctags · строки 144–148

```
146 Вызывает ensureCADKernel(Iso == 0 || Iso == 1)
147 Возвращает Coordinates[Iso]
```

<a id="sym-1275875"></a>

## UE::CADKernel::FCoordinateGrid::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/GeoPoint.h, строка 150 · function

```
const TArray<double> & UE::CADKernel::FCoordinateGrid::operator [](EIso Iso) const
```

Границы Ctags · строки 150–154

```
152 Вызывает ensureCADKernel(Iso == 0 || Iso == 1)
153 Возвращает Coordinates[Iso]
```

<a id="sym-1275876"></a>

## UE::CADKernel::TPolyline::TPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 26 · function

```
UE::CADKernel::TPolyline::TPolyline(const TArray<PointType> & InPoints,const TArray<double> & InCoordinates)
```

AST · строки 26–31

```
27 Инициализирует — : Coordinates(InCoordinates) , Points(InPoints) , Approximator(Coordinates, Points)
30 Пустое тело функции.
```

<a id="sym-1275877"></a>

## UE::CADKernel::TPolyline::TPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 33 · function

```
UE::CADKernel::TPolyline::TPolyline(const TArray<PointType> & InPoints)
```

AST · строки 33–37

```
34 Инициализирует — : Points(InPoints) , Approximator(Coordinates, Points)
36 Пустое тело функции.
```

<a id="sym-1275878"></a>

## UE::CADKernel::TPolyline::TPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 39 · function

```
UE::CADKernel::TPolyline::TPolyline()
```

AST · строки 39–42

```
40 Инициализирует — : Approximator(Coordinates, Points)
41 Пустое тело функции.
```

<a id="sym-1275879"></a>

## UE::CADKernel::TPolyline::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 44 · function

```
void UE::CADKernel::TPolyline::Serialize(FCADKernelArchive & Ar)
```

AST · строки 44–48

```
46 Операция — Ar << Points
47 Операция — Ar << Coordinates
```

<a id="sym-1275880"></a>

## UE::CADKernel::TPolyline::ApproximatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 50 · function

```
PointType UE::CADKernel::TPolyline::ApproximatePoint(double InCoordinate) const
```

Возвращает результат Approximator.ApproximatePoint с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Approximator.ApproximatePoint(InCoordinate)
```

<a id="sym-1275881"></a>

## UE::CADKernel::TPolyline::ApproximatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 55 · function

```
void UE::CADKernel::TPolyline::ApproximatePoints(const TArray<double> & InCoordinates,TArray<PointType> & OutPoints) const
```

Передаёт управление Approximator.ApproximatePoints с аргументами InCoordinates, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Approximator.ApproximatePoints(InCoordinates, OutPoints)
```

<a id="sym-1275882"></a>

## UE::CADKernel::TPolyline::GetSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 60 · function

```
void UE::CADKernel::TPolyline::GetSubPolyline(const FLinearBoundary & InBoundary,const EOrientation InOrientation,TArray<PointType> & OutPoints) const
```

Передаёт управление Approximator.GetSubPolyline с аргументами InBoundary, InOrientation, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Approximator.GetSubPolyline(InBoundary, InOrientation, OutPoints)
```

<a id="sym-1275883"></a>

## UE::CADKernel::TPolyline::UpdateSubPolylineBBox

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 68 · function

```
void UE::CADKernel::TPolyline::UpdateSubPolylineBBox(const FLinearBoundary & InBoundary,FPolylineBBox & OutBBox) const
```

Передаёт управление Approximator.UpdateSubPolylineBBox с аргументами InBoundary, OutBBox. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Approximator.UpdateSubPolylineBBox(InBoundary, OutBBox)
```

<a id="sym-1275884"></a>

## UE::CADKernel::TPolyline::Sample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 73 · function

```
void UE::CADKernel::TPolyline::Sample(const FLinearBoundary & Boundary,const double DesiredSegmentLength,TArray<double> & OutCoordinates) const
```

Передаёт управление Approximator.SamplePolyline с аргументами Boundary, DesiredSegmentLength, OutCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Approximator.SamplePolyline(Boundary, DesiredSegmentLength, OutCoordinates)
```

<a id="sym-1275885"></a>

## UE::CADKernel::TPolyline::GetCoordinateOfProjectedPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 78 · function

```
double UE::CADKernel::TPolyline::GetCoordinateOfProjectedPoint(const FLinearBoundary & Boundary,const PointType & PointOnEdge,PointType & ProjectedPoint) const
```

Возвращает результат Approximator.ProjectPointToPolyline с аргументами Boundary, PointOnEdge, ProjectedPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Approximator.ProjectPointToPolyline(Boundary, PointOnEdge, ProjectedPoint)
```

<a id="sym-1275886"></a>

## UE::CADKernel::TPolyline::ProjectPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 83 · function

```
void UE::CADKernel::TPolyline::ProjectPoints(const FLinearBoundary & InBoundary,const TArray<PointType> & InPointsToProject,TArray<double> & ProjectedPointCoordinates,TArray<PointType> & ProjectedPoints) const
```

Передаёт управление Approximator.ProjectPointsToPolyline с аргументами InBoundary, InPointsToProject, ProjectedPointCoordinates, ProjectedPoints. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Approximator.ProjectPointsToPolyline(InBoundary, InPointsToProject, ProjectedPointCoordinates, ProjectedPoints)
```

<a id="sym-1275887"></a>

## UE::CADKernel::TPolyline::GetPointAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 88 · function

```
const PointType & UE::CADKernel::TPolyline::GetPointAt(int32 Index) const
```

Возвращает результат индексирования Points значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 88–91

```
90 Возвращает Points[Index]
```

<a id="sym-1275888"></a>

## UE::CADKernel::TPolyline::GetPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 93 · function

```
const TArray<PointType> & UE::CADKernel::TPolyline::GetPoints() const
```

Границы Ctags · строки 93–96

```
95 Возвращает Points
```

<a id="sym-1275889"></a>

## UE::CADKernel::TPolyline::GetCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 98 · function

```
const TArray<double> & UE::CADKernel::TPolyline::GetCoordinates() const
```

Границы Ctags · строки 98–101

```
100 Возвращает Coordinates
```

<a id="sym-1275890"></a>

## UE::CADKernel::TPolyline::GetCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 103 · function

```
TArray<double> & UE::CADKernel::TPolyline::GetCoordinates()
```

Границы Ctags · строки 103–106

```
105 Возвращает Coordinates
```

<a id="sym-1275891"></a>

## UE::CADKernel::TPolyline::SwapCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 108 · function

```
void UE::CADKernel::TPolyline::SwapCoordinates(TArray<double> & NewCoordinates)
```

AST · строки 108–116

```
110 Вызывает Swap(NewCoordinates, Coordinates)
111 Вызывает Points.Empty(Coordinates.Num())
112 Если (bWithTangent)
114   Вызывает Tangent.Empty(Coordinates.Num())
```

<a id="sym-1275892"></a>

## UE::CADKernel::TPolyline::GetAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 118 · function

```
void UE::CADKernel::TPolyline::GetAt(int32 Index,double & Coordinate,PointType & Point)
```

AST · строки 118–123

```
120 Вызывает ensureCADKernel(Coordinates.IsValidIndex(Index))
121 Записывает в Coordinate значение Coordinates[Index]
122 Записывает в Point значение Points[Index]
```

<a id="sym-1275893"></a>

## UE::CADKernel::TPolyline::Size

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 128 · function

```
int32 UE::CADKernel::TPolyline::Size() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает Points.Num()
```

<a id="sym-1275894"></a>

## UE::CADKernel::TPolyline::Reserve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 138 · function

```
void UE::CADKernel::TPolyline::Reserve(int32 Number)
```

AST · строки 138–142

```
140 Вызывает Points.Reserve(Number)
141 Вызывает Coordinates.Reserve(Number)
```

<a id="sym-1275895"></a>

## UE::CADKernel::TPolyline::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 149 · function

```
void UE::CADKernel::TPolyline::Empty(int32 Slack=0)
```

AST · строки 149–153

```
151 Вызывает Points.Empty(Slack)
152 Вызывает Coordinates.Empty(Slack)
```

<a id="sym-1275896"></a>

## UE::CADKernel::TPolyline::EmplaceAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 155 · function

```
void UE::CADKernel::TPolyline::EmplaceAt(int32 Index,TPolyline<PointType> & Polyline,int32 PointIndex)
```

AST · строки 155–159

```
157 Вызывает Coordinates.EmplaceAt(Index, Polyline.Coordinates[PointIndex])
158 Вызывает Points.EmplaceAt(Index, Polyline.Points[PointIndex])
```

<a id="sym-1275897"></a>

## UE::CADKernel::TPolyline::RemoveComplementaryPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 162 · function

```
void UE::CADKernel::TPolyline::RemoveComplementaryPoints(int32 Offset)
```

AST · строки 162–186

```
164 Объявляет — const int32 Count = Points.Num();
166 Объявляет — TBitArray<> Markers(true, Count);
168 Цикл — for (int32 Index = Count - 1; Index >= 0; Index -= Offset)
170   Записывает в Markers[Index] значение false
173 Объявляет — int32 CurrentIndex = 0;
174 Цикл — for (int32 Index = 0; Index < Count; ++Index)
176   Если (Markers[Index])
178     Записывает в Coordinates[CurrentIndex] значение Coordinates[Index]
179     Записывает в Points[CurrentIndex] значение Points[Index]
180     Операция — ++CurrentIndex
184 Вызывает Coordinates.SetNum(CurrentIndex, EAllowShrinking::No)
185 Вызывает Points.SetNum(CurrentIndex, EAllowShrinking::No)
```

<a id="sym-1275898"></a>

## UE::CADKernel::TPolyline::Pop

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 188 · function

```
void UE::CADKernel::TPolyline::Pop()
```

AST · строки 188–192

```
190 Вызывает Coordinates.Pop(EAllowShrinking::No)
191 Вызывает Points.Pop(EAllowShrinking::No)
```

<a id="sym-1275899"></a>

## UE::CADKernel::TPolyline::GetLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 194 · function

```
double UE::CADKernel::TPolyline::GetLength(const FLinearBoundary & InBoundary) const
```

Возвращает результат Approximator.ComputeLengthOfSubPolyline с аргументами InBoundary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает Approximator.ComputeLengthOfSubPolyline(InBoundary)
```

<a id="sym-1275900"></a>

## UE::CADKernel::FPolyline2D::FindIntersectionsWithIso

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 209 · function

```
void UE::CADKernel::FPolyline2D::FindIntersectionsWithIso(const EIso Iso,double IsoParameter,TArray<double> & OutIntersections)
```

AST · строки 209–239

```
211 Вызывает OutIntersections.Empty(8)
213 Объявляет — int32 UIndex = Iso == EIso::IsoU ? 0 : 1;
214 Объявляет — int32 VIndex = Iso == EIso::IsoU ? 1 : 0;
216 Объявляет — TFunction<void(const int32, const int32, const int32)> ComputeIntersection = [&](const int32 Index1, const int32& Index2, const int32 MinIndex) { if (IsoParameter > Points[Index1][UIndex] && IsoParameter <= Points[Index2][UIndex]) { double Intersection = (IsoParameter - Points[Index1][UIndex]) / (Points[Index2][UIndex] - Points[Index1][UIndex]); OutIntersections.Add(PolylineTools::LinearInterpolation(Coordinates, MinIndex, Intersection)); } };
225 Цикл — for (int32 Index = 1; Index < Points.Num(); ++Index)
227   Если (!FMath::IsNearlyEqual(Points[Index - 1][UIndex], Points[Index][UIndex]))
229     Если (Points[Index - 1][UIndex] < Points[Index][UIndex])
231       Вызывает ComputeIntersection(Index - 1, Index, Index - 1)
233     Иначе
235       Вызывает ComputeIntersection(Index, Index - 1, Index - 1)
```

<a id="sym-1275901"></a>

## UE::CADKernel::FPolyline2D::FindIntersectionsWithIso::__anon2b0353ec0102

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/Polyline.h, строка 217 · function

```
UE::CADKernel::FPolyline2D::FindIntersectionsWithIso::__anon2b0353ec0102(const int32 Index1, const int32& Index2, const int32 MinIndex)
```

Лямбда AST · строки 217–223

```
216 Захват лямбды — [&]
218 Если (IsoParameter > Points[Index1][UIndex] && IsoParameter <= Points[Index2][UIndex])
220   Объявляет — double Intersection = (IsoParameter - Points[Index1][UIndex]) / (Points[Index2][UIndex] - Points[Index1][UIndex]);
221   Вызывает OutIntersections.Add(PolylineTools::LinearInterpolation(Coordinates, MinIndex, Intersection))
```

<a id="sym-1275902"></a>

## UE::CADKernel::FPolylineBBox::FPolylineBBox

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 28 · function

```
UE::CADKernel::FPolylineBBox::FPolylineBBox()
```

AST · строки 28–32

```
29 Инициализирует — : Max(-HUGE_VALUE, -HUGE_VALUE, -HUGE_VALUE) , Min(HUGE_VALUE, HUGE_VALUE, HUGE_VALUE)
31 Пустое тело функции.
```

<a id="sym-1275903"></a>

## UE::CADKernel::FPolylineBBox::Update

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 34 · function

```
void UE::CADKernel::FPolylineBBox::Update(const double Coordinate,const FVector & Point)
```

AST · строки 34–52

```
36 Цикл — for (int32 Index = 0; Index < 3; ++Index)
38   Если (Point[Index] > Max[Index])
40     Записывает в Max[Index] значение Point[Index]
41     Записывает в MaxPoints[Index] значение Point
42     Записывает в CoordinateOfMaxPoint[Index] значение Coordinate
45   Если (Point[Index] < Min[Index])
47     Записывает в Min[Index] значение Point[Index]
48     Записывает в MinPoints[Index] значение Point
49     Записывает в CoordinateOfMinPoint[Index] значение Coordinate
```

<a id="sym-1275904"></a>

## UE::CADKernel::FPolylineBBox::Update

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 54 · function

```
void UE::CADKernel::FPolylineBBox::Update(const double Coordinate,const FVector2d & Point2D)
```

AST · строки 54–57

```
56 Вызывает Update(Coordinate, FVector(Point2D, 0.))
```

<a id="sym-1275905"></a>

## UE::CADKernel::PolylineTools::IsDichotomyToBePreferred

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 63 · function

```
bool UE::CADKernel::PolylineTools::IsDichotomyToBePreferred(int32 InPolylineSize,int32 ResultSize)
```

AST · строки 63–73

```
65 Объявляет — double MeanLinearIteration = InPolylineSize / ResultSize;
66 Объявляет — double MaxDichotomyIteration = FMath::Log2((double)InPolylineSize);
68 Если (MeanLinearIteration > MaxDichotomyIteration)
70   Возвращает true
72 Возвращает false
```

<a id="sym-1275906"></a>

## UE::CADKernel::PolylineTools::LinearInterpolation

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 76 · function

```
PointType UE::CADKernel::PolylineTools::LinearInterpolation(const TArray<PointType> & Array,const int32 Index,const double Coordinate)
```

AST · строки 76–80

```
78 Вызывает ensureCADKernel(Index + 1 < Array.Num())
79 Возвращает PointOnSegment<PointType>(Array[Index], Array[Index + 1], Coordinate)
```

<a id="sym-1275907"></a>

## UE::CADKernel::PolylineTools::SectionCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 82 · function

```
double UE::CADKernel::PolylineTools::SectionCoordinate(const TArray<double> & Array,const int32 Index,const double Coordinate)
```

AST · строки 82–91

```
84 Вызывает ensureCADKernel(Index + 1 < Array.Num())
85 Объявляет — const double DeltaU = Array[Index + 1] - Array[Index];
86 Если (FMath::IsNearlyZero(DeltaU))
88   Возвращает 0
90 Возвращает (Coordinate - Array[Index]) / DeltaU
```

<a id="sym-1275908"></a>

## UE::CADKernel::PolylineTools::ComputeLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 94 · function

```
double UE::CADKernel::PolylineTools::ComputeLength(const TArray<PointType> & Polyline)
```

AST · строки 94–102

```
96 Объявляет — double Length = 0;
97 Цикл — for (int32 Index = 1; Index < Polyline.Num(); ++Index)
99   Обновляет Length операцией += с PointType::Distance(Polyline[Index - 1], Polyline[Index])
101 Возвращает Length
```

<a id="sym-1275909"></a>

## UE::CADKernel::PolylineTools::ComputeSquareToleranceForProjection

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 105 · function

```
double UE::CADKernel::PolylineTools::ComputeSquareToleranceForProjection(const TArray<PointType> & Polyline)
```

AST · строки 105–109

```
107 Объявляет — const double Tolerance = ComputeLength(Polyline) * 0.1;
108 Возвращает Tolerance * Tolerance
```

<a id="sym-1275910"></a>

## UE::CADKernel::PolylineTools::ComputePolylineSegmentLengths

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 112 · function

```
TArray<double> UE::CADKernel::PolylineTools::ComputePolylineSegmentLengths(const PointType & StartPoint,const TArray<PointType> & InnerPolyline,const PointType & EndPoint)
```

AST · строки 112–141

```
114 Объявляет — TArray<double> ElementLength;
115 Объявляет — const int32 InnerPointCount = InnerPolyline.Num();
116 Если (InnerPointCount > 0)
118   Вызывает ElementLength.Reserve(InnerPointCount + 1)
119   Объявляет — const PointType* PrevPoint = &InnerPolyline[0];
121   Вызывает ElementLength.Add(PointType::Distance(*PrevPoint, StartPoint))
124   Цикл — for (int32 Index = 1; Index < InnerPointCount; ++Index)
126     Объявляет — const FVector& CurrentPoint = InnerPolyline[Index];
127     Вызывает ElementLength.Add(PointType::Distance(*PrevPoint, CurrentPoint))
128     Записывает в PrevPoint значение &CurrentPoint
131   Вызывает ElementLength.Add(PointType::Distance(*PrevPoint, EndPoint))
134 Иначе
136   Вызывает ElementLength.Reserve(1)
137   Вызывает ElementLength.Add(PointType::Distance(StartPoint, EndPoint))
140 Возвращает MoveTemp(ElementLength)
```

<a id="sym-1275911"></a>

## UE::CADKernel::PolylineTools::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 147 · function

```
void UE::CADKernel::PolylineTools::ExtendTo(TArray<PointType> & Polyline,const PointType & DesiredEnd)
```

AST · строки 147–176

```
149 Объявляет — double DistanceStart = PointType::DistSquared(Polyline[0], DesiredEnd);
150 Объявляет — double DistanceEnd = PointType::DistSquared(Polyline.Last(), DesiredEnd);
152 Если (DistanceStart < DistanceEnd)
154   Вызывает Algo::Reverse(Polyline)
157 Объявляет — double PolylineLength = ComputeLength(Polyline);
159 Объявляет — PointType Delta = DesiredEnd - Polyline.Last();
160 Обновляет Delta операцией /= с PolylineLength
162 Записывает в PolylineLength значение 0
163 Записывает в PolylineLength значение PointType::Distance(Polyline[1], Polyline[0])
164 Цикл — for (int32 Index = 1; Index < Polyline.Num() - 1; ++Index)
166   Объявляет — double LengthNextSegment = PointType::Distance(Polyline[Index], Polyline[Index + 1]);
167   Обновляет Polyline[Index] операцией += с Delta * PolylineLength
168   Обновляет PolylineLength операцией += с LengthNextSegment
170 Записывает в Polyline.Last() значение DesiredEnd
172 Если (DistanceStart < DistanceEnd)
174   Вызывает Algo::Reverse(Polyline)
```

<a id="sym-1275912"></a>

## UE::CADKernel::PolylineTools::ComputePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 179 · function

```
PointType UE::CADKernel::PolylineTools::ComputePoint(const TArray<double> & PolylineCoordinates,const TArray<PointType> & PolylinePoints,const int32 Index,const double PointCoordinate)
```

AST · строки 179–188

```
181 Объявляет — double Delta = PolylineCoordinates[Index + 1] - PolylineCoordinates[Index];
182 Если (FMath::IsNearlyZero(Delta, (double)DOUBLE_SMALL_NUMBER))
184   Возвращает PolylinePoints[Index]
187 Возвращает PolylinePoints[Index] + (PolylinePoints[Index + 1] - PolylinePoints[Index]) * (PointCoordinate - PolylineCoordinates[Index]) / Delta
```

<a id="sym-1275913"></a>

## UE::CADKernel::TPolylineApproximator::TPolylineApproximator

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 200 · function

```
UE::CADKernel::TPolylineApproximator::TPolylineApproximator(const TArray<double> & InPolylineCoordinates,const TArray<PointType> & InPolylinePoints)
```

AST · строки 200–204

```
201 Инициализирует — : PolylineCoordinates(InPolylineCoordinates) , PolylinePoints(InPolylinePoints)
203 Пустое тело функции.
```

<a id="sym-1275914"></a>

## UE::CADKernel::TPolylineApproximator::ComputeCurvilinearCoordinatesOfPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 208 · function

```
double UE::CADKernel::TPolylineApproximator::ComputeCurvilinearCoordinatesOfPolyline(const FLinearBoundary & InBoundary,TArray<double> & OutCurvilinearCoordinates,int32 BoundaryIndices[2]) const
```

AST · строки 208–254

```
210 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
212 Вызывает OutCurvilinearCoordinates.Reserve(BoundaryIndices[1] - BoundaryIndices[0] + 2)
214 Объявляет — double LastEdgeSegmentLength;
215 Объявляет — double EdgeLength = 0;
216 Объявляет — double LengthOfSegment = 0;
218 Вызывает OutCurvilinearCoordinates.Add(0)
219 Если (BoundaryIndices[1] > BoundaryIndices[0])
221   Объявляет — PointType StartPoint = ComputePoint(BoundaryIndices[0], InBoundary.Min);
222   Объявляет — PointType PointIndice0 = PolylinePoints[BoundaryIndices[0]];
224   Объявляет — PointType EndPoint = ComputePoint(BoundaryIndices[1], InBoundary.Max);
225   Объявляет — PointType NextPointIndice1 = PolylinePoints[BoundaryIndices[1] + 1];
227   Записывает в EdgeLength значение PointType::Distance(StartPoint, PolylinePoints[BoundaryIndices[0] + 1])
228   Объявляет — double LengthOfSegments = PointType::Distance(PointIndice0, PolylinePoints[BoundaryIndices[0] + 1]);
230   Записывает в LastEdgeSegmentLength значение PointType::Distance(EndPoint, PolylinePoints[BoundaryIndices[1]])
231   Объявляет — const double LastSegmentLength = PointType::Distance(NextPointIndice1, PolylinePoints[BoundaryIndices[1]]);
233   Вызывает OutCurvilinearCoordinates.Add(LengthOfSegments)
234   Цикл — for (int32 Index = BoundaryIndices[0] + 1; Index < BoundaryIndices[1]; ++Index)
236     Объявляет — const double SegLength = PointType::Distance(PolylinePoints[Index], PolylinePoints[Index + 1]);
237     Обновляет EdgeLength операцией += с SegLength
238     Обновляет LengthOfSegments операцией += с SegLength
239     Вызывает OutCurvilinearCoordinates.Add(LengthOfSegments)
241   Обновляет EdgeLength операцией += с LastEdgeSegmentLength
242   Обновляет LengthOfSegments операцией += с LastSegmentLength
243   Вызывает OutCurvilinearCoordinates.Add(LengthOfSegments)
245 Иначе
247   Объявляет — PointType StartPoint = ComputePoint(BoundaryIndices[0], InBoundary.Min);
248   Объявляет — PointType EndPoint = ComputePoint(BoundaryIndices[1], InBoundary.Max);
249   Записывает в EdgeLength значение PointType::Distance(StartPoint, EndPoint)
250   Объявляет — const double SegLength = PointType::Distance(PolylinePoints[BoundaryIndices[0]], PolylinePoints[BoundaryIndices[0] + 1]);
251   Вызывает OutCurvilinearCoordinates.Add(SegLength)
253 Возвращает EdgeLength
```

<a id="sym-1275915"></a>

## UE::CADKernel::TPolylineApproximator::ComputePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 256 · function

```
PointType UE::CADKernel::TPolylineApproximator::ComputePoint(const int32 Index,const double PointCoordinate) const
```

AST · строки 256–265

```
258 Объявляет — double Delta = PolylineCoordinates[Index + 1] - PolylineCoordinates[Index];
259 Если (FMath::IsNearlyZero(Delta, (double)DOUBLE_SMALL_NUMBER))
261   Возвращает PolylinePoints[Index]
264 Возвращает PolylinePoints[Index] + (PolylinePoints[Index + 1] - PolylinePoints[Index]) * (PointCoordinate - PolylineCoordinates[Index]) / Delta
```

<a id="sym-1275916"></a>

## UE::CADKernel::TPolylineApproximator::ProjectPointToPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 271 · function

```
double UE::CADKernel::TPolylineApproximator::ProjectPointToPolyline(int32 BoundaryIndices[2],const PointType & InPointToProject,PointType & OutProjectedPoint) const
```

AST · строки 271–304

```
273 Объявляет — double MinDistance = HUGE_VAL;
274 Объявляет — double UForMinDistance = 0;
276 Объявляет — double ParamU = 0.;
277 Объявляет — int32 SegmentIndex = 0;
279 Цикл — for (int32 Index = BoundaryIndices[0]; Index <= BoundaryIndices[1]; ++Index)
281   Объявляет — PointType ProjectPoint = ProjectPointOnSegment<PointType>(InPointToProject, PolylinePoints[Index], PolylinePoints[Index + 1], ParamU, true);
282   Объявляет — double SquareDistance = FMath::Square(ProjectPoint[0] - InPointToProject[0]);
283   Если (SquareDistance > MinDistance)
285     Переходит к следующей итерации — continue;
287   Обновляет SquareDistance операцией += с FMath::Square(ProjectPoint[1] - InPointToProject[1])
288   Если (SquareDistance > MinDistance)
290     Переходит к следующей итерации — continue;
292   Обновляет SquareDistance операцией += с FMath::Square(ProjectPoint[2] - InPointToProject[2])
293   Если (SquareDistance > MinDistance)
295     Переходит к следующей итерации — continue;
297   Записывает в MinDistance значение SquareDistance
298   Записывает в UForMinDistance значение ParamU
299   Записывает в SegmentIndex значение Index
300   Записывает в OutProjectedPoint значение ProjectPoint
303 Возвращает PolylineTools::LinearInterpolation(PolylineCoordinates, SegmentIndex, UForMinDistance)
```

<a id="sym-1275917"></a>

## UE::CADKernel::TPolylineApproximator::GetStartEndIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 308 · function

```
void UE::CADKernel::TPolylineApproximator::GetStartEndIndex(const FLinearBoundary & InBoundary,int32 BoundaryIndices[2]) const
```

AST · строки 308–313

```
310 Объявляет — FDichotomyFinder Finder(PolylineCoordinates);
311 Записывает в BoundaryIndices[0] значение Finder.Find(InBoundary.Min)
312 Записывает в BoundaryIndices[1] значение Finder.Find(InBoundary.Max)
```

<a id="sym-1275918"></a>

## UE::CADKernel::TPolylineApproximator::ApproximatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 319 · function

```
PointType UE::CADKernel::TPolylineApproximator::ApproximatePoint(const double InCoordinate) const
```

AST · строки 319–324

```
321 Объявляет — FDichotomyFinder Finder(PolylineCoordinates);
322 Объявляет — int32 Index = Finder.Find(InCoordinate);
323 Возвращает ComputePoint(Index, InCoordinate)
```

<a id="sym-1275919"></a>

## UE::CADKernel::TPolylineApproximator::ApproximatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 331 · function

```
void UE::CADKernel::TPolylineApproximator::ApproximatePoint(double InCoordinate,CurvePointType & OutPoint,int32 InDerivativeOrder) const
```

AST · строки 331–357

```
333 Объявляет — FDichotomyFinder Finder(PolylineCoordinates);
334 Объявляет — int32 Index = Finder.Find(InCoordinate);
336 Записывает в OutPoint.DerivativeOrder значение InDerivativeOrder
338 Объявляет — double DeltaU = PolylineCoordinates[Index + 1] - PolylineCoordinates[Index];
339 Если (FMath::IsNearlyZero(DeltaU))
341   Записывает в OutPoint.Point значение PolylinePoints[Index]
342   Записывает в OutPoint.Gradient значение PointType::ZeroVector
343   Записывает в OutPoint.Laplacian значение PointType::ZeroVector
344   Завершает вызов без значения
347 Объявляет — double SectionCoordinate = (InCoordinate - PolylineCoordinates[Index]) / DeltaU;
349 Объявляет — PointType Tangent = PolylinePoints[Index + 1] - PolylinePoints[Index];
350 Записывает в OutPoint.Point значение PolylinePoints[Index] + Tangent * SectionCoordinate
352 Если (InDerivativeOrder > 0)
354   Записывает в OutPoint.Gradient значение Tangent
355   Записывает в OutPoint.Laplacian значение PointType::ZeroVector
```

<a id="sym-1275920"></a>

## UE::CADKernel::TPolylineApproximator::ApproximatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 360 · function

```
void UE::CADKernel::TPolylineApproximator::ApproximatePoints(const TArray<double> & InCoordinates,TArray<CurvePointType> & OutPoints,int32 InDerivativeOrder=0) const
```

AST · строки 360–416

```
362 Если (!InCoordinates.Num())
364   Вызывает ensureCADKernel(false)
365   Завершает вызов без значения
368 Объявляет — TFunction<void(FIndexOfCoordinateFinder&)> ComputePoints = [&](FIndexOfCoordinateFinder& Finder) { for (int32 IPoint = 0; IPoint < InCoordinates.Num(); ++IPoint) { int32 Index = Finder.Find(InCoordinates[IPoint]); OutPoints[IPoint].DerivativeOrder = InDerivativeOrder; double DeltaU = PolylineCoordinates[Index + 1] - PolylineCoordinates[Index]; if (FMath::IsNearlyZero(DeltaU)) { OutPoints[IPoint].Point = PolylinePoints[Index]; OutPoints[IPoint].Gradient = PointType::ZeroVector; OutPoints[IPoint].Laplacian = PointType::ZeroVector; continue; } double SectionCoordinate = (InCoordinates[IPoint] - PolylineCoordinates[Index]) / DeltaU; PointType Tangent = PolylinePoints[Index + 1] - PolylinePoints[Index]; OutPoints[IPoint].Point = PolylinePoints[Index] + Tangent * SectionCoordinate; if (InDerivativeOrder > 0) { OutPoints[IPoint].Gradient = Tangent; OutPoints[IPoint].Laplacian = PointType::ZeroVector; } } };
398 Объявляет — FDichotomyFinder DichotomyFinder(PolylineCoordinates);
400 Объявляет — int32 StartIndex = DichotomyFinder.Find(InCoordinates[0]);
401 Объявляет — int32 EndIndex = DichotomyFinder.Find(InCoordinates.Last());
402 Объявляет — bool bUseDichotomy = PolylineTools::IsDichotomyToBePreferred(EndIndex - StartIndex, InCoordinates.Num());
404 Вызывает OutPoints.SetNum(InCoordinates.Num(), EAllowShrinking::No)
405 Если (bUseDichotomy)
407   Записывает в DichotomyFinder.StartLower значение StartIndex
408   Записывает в DichotomyFinder.StartUpper значение EndIndex
409   Вызывает ComputePoints(DichotomyFinder)
411 Иначе
413   Объявляет — FLinearFinder LinearFinder(PolylineCoordinates, StartIndex);
414   Вызывает ComputePoints(LinearFinder)
```

<a id="sym-1275921"></a>

## UE::CADKernel::TPolylineApproximator::ApproximatePoints::__anoncd1f90dd0102

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 369 · function

```
UE::CADKernel::TPolylineApproximator::ApproximatePoints::__anoncd1f90dd0102(FIndexOfCoordinateFinder& Finder)
```

Лямбда AST · строки 369–396

```
368 Захват лямбды — [&]
370 Цикл — for (int32 IPoint = 0; IPoint < InCoordinates.Num(); ++IPoint)
372   Объявляет — int32 Index = Finder.Find(InCoordinates[IPoint]);
374   Записывает в OutPoints[IPoint].DerivativeOrder значение InDerivativeOrder
376   Объявляет — double DeltaU = PolylineCoordinates[Index + 1] - PolylineCoordinates[Index];
377   Если (FMath::IsNearlyZero(DeltaU))
379     Записывает в OutPoints[IPoint].Point значение PolylinePoints[Index]
380     Записывает в OutPoints[IPoint].Gradient значение PointType::ZeroVector
381     Записывает в OutPoints[IPoint].Laplacian значение PointType::ZeroVector
382     Переходит к следующей итерации — continue;
385   Объявляет — double SectionCoordinate = (InCoordinates[IPoint] - PolylineCoordinates[Index]) / DeltaU;
387   Объявляет — PointType Tangent = PolylinePoints[Index + 1] - PolylinePoints[Index];
388   Записывает в OutPoints[IPoint].Point значение PolylinePoints[Index] + Tangent * SectionCoordinate
390   Если (InDerivativeOrder > 0)
392     Записывает в OutPoints[IPoint].Gradient значение Tangent
393     Записывает в OutPoints[IPoint].Laplacian значение PointType::ZeroVector
```

<a id="sym-1275922"></a>

## UE::CADKernel::TPolylineApproximator::ApproximatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 423 · function

```
void UE::CADKernel::TPolylineApproximator::ApproximatePoints(const TArray<double> & InCoordinates,TArray<PointType> & OutPoints) const
```

AST · строки 423–457

```
425 Если (!InCoordinates.Num())
427   Завершает вызов без значения
430 Объявляет — TFunction<void(FIndexOfCoordinateFinder&)> ComputePoints = [&](FIndexOfCoordinateFinder& Finder) { for (double Coordinate : InCoordinates) { int32 Index = Finder.Find(Coordinate); OutPoints.Emplace(ComputePoint(Index, Coordinate)); } };
439 Объявляет — FDichotomyFinder DichotomyFinder(PolylineCoordinates);
441 Объявляет — int32 StartIndex = DichotomyFinder.Find(InCoordinates[0]);
442 Объявляет — int32 EndIndex = DichotomyFinder.Find(InCoordinates.Last());
443 Объявляет — bool bUseDichotomy = PolylineTools::IsDichotomyToBePreferred(EndIndex - StartIndex, InCoordinates.Num());
445 Вызывает OutPoints.Empty(InCoordinates.Num())
446 Если (bUseDichotomy)
448   Записывает в DichotomyFinder.StartLower значение StartIndex
449   Записывает в DichotomyFinder.StartUpper значение EndIndex
450   Вызывает ComputePoints(DichotomyFinder)
452 Иначе
454   Объявляет — FLinearFinder LinearFinder(PolylineCoordinates, StartIndex);
455   Вызывает ComputePoints(LinearFinder)
```

<a id="sym-1275923"></a>

## UE::CADKernel::TPolylineApproximator::ApproximatePoints::__anoncd1f90dd0202

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 431 · function

```
UE::CADKernel::TPolylineApproximator::ApproximatePoints::__anoncd1f90dd0202(FIndexOfCoordinateFinder& Finder)
```

Лямбда AST · строки 431–437

```
430 Захват лямбды — [&]
432 Перебор — for (double Coordinate : InCoordinates)
434   Объявляет — int32 Index = Finder.Find(Coordinate);
435   Вызывает OutPoints.Emplace(ComputePoint(Index, Coordinate))
```

<a id="sym-1275924"></a>

## UE::CADKernel::TPolylineApproximator::SamplePolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 459 · function

```
void UE::CADKernel::TPolylineApproximator::SamplePolyline(const FLinearBoundary & InBoundary,const double DesiredSegmentLength,TArray<double> & OutCoordinates) const
```

AST · строки 459–520

```
461 Объявляет — int32 BoundaryIndices[2];
463 Объявляет — TArray<double> CurvilinearCoordinates;
464 Объявляет — const double CurveLength = ComputeCurvilinearCoordinatesOfPolyline(InBoundary, CurvilinearCoordinates, BoundaryIndices);
466 Объявляет — const PointType StartPoint = ComputePoint(BoundaryIndices[0], InBoundary.Min);
467 Объявляет — double FromStartSegmentLength = PointType::Distance(PolylinePoints[BoundaryIndices[0]], StartPoint);
469 Если (FMath::IsNearlyZero(DesiredSegmentLength, DOUBLE_KINDA_SMALL_NUMBER) || CurveLength < 2. * DesiredSegmentLength)
471   Вызывает OutCoordinates.SetNum(3)
472   Записывает в OutCoordinates[0] значение InBoundary.GetMin()
473   Записывает в OutCoordinates[1] значение InBoundary.GetMiddle()
474   Записывает в OutCoordinates[2] значение InBoundary.GetMax()
475   Завершает вызов без значения
478 Объявляет — int32 SegmentNum = FMath::IsNearlyZero(DesiredSegmentLength) ? 2 : (int32)FMath::Max(CurveLength / DesiredSegmentLength + 0.5, 1.0);
480 Объявляет — const double SectionLength = CurveLength / (double)(SegmentNum);
482 Вызывает OutCoordinates.Empty()
483 Вызывает OutCoordinates.Reserve(SegmentNum + 1)
484 Вызывает OutCoordinates.Add(InBoundary.Min)
486 Объявляет — TFunction<double(const int32, const int32, const double, const double)> ComputeSamplePointCoordinate = [&](const int32 IndexCurvilinear, const int32 IndexCoordinate, const double Length, const double Coordinate) { return Coordinate + (PolylineCoordinates[IndexCoordinate] - Coordinate) * (Length - CurvilinearCoordinates[IndexCurvilinear - 1]) / (CurvilinearCoordinates[IndexCurvilinear] - CurvilinearCoordinates[IndexCurvilinear - 1]); };
491 Объявляет — double CurvilinearLength = 0.;
493 Объявляет — double LastCoordinate = InBoundary.Min;
494 Цикл — for (int32 IndexCurvilinear = 1, IndexCoordinate = BoundaryIndices[0] + 1; IndexCurvilinear < CurvilinearCoordinates.Num(); ++IndexCurvilinear, ++IndexCoordinate)
496   Цикл с условием — while (FromStartSegmentLength + DOUBLE_SMALL_NUMBER < CurvilinearCoordinates[IndexCurvilinear])
498     Объявляет — const double Coordinate = ComputeSamplePointCoordinate(IndexCurvilinear, IndexCoordinate, FromStartSegmentLength, LastCoordinate);
499     Вызывает OutCoordinates.Add(Coordinate)
500     Обновляет CurvilinearLength операцией += с SectionLength
501     Обновляет FromStartSegmentLength операцией += с SectionLength
502     Если (CurvilinearLength > CurveLength || OutCoordinates.Num() == SegmentNum)
504       Цикл с условием — while (OutCoordinates.Last() + SMALL_NUMBER > InBoundary.GetMax())
506         Вызывает OutCoordinates.Pop()
508       Вызывает OutCoordinates.Add(InBoundary.GetMax())
509       Завершает вызов без значения
512   Записывает в LastCoordinate значение PolylineCoordinates[IndexCoordinate]
515 Цикл с условием — while (OutCoordinates.Last() + SMALL_NUMBER > InBoundary.GetMax())
517   Вызывает OutCoordinates.Pop()
519 Вызывает OutCoordinates.Add(InBoundary.GetMax())
```

<a id="sym-1275925"></a>

## UE::CADKernel::TPolylineApproximator::SamplePolyline::__anoncd1f90dd0302

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 487 · function

```
UE::CADKernel::TPolylineApproximator::SamplePolyline::__anoncd1f90dd0302(const int32 IndexCurvilinear, const int32 IndexCoordinate, const double Length, const double Coordinate)
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — [&]
488 Возвращает Coordinate + (PolylineCoordinates[IndexCoordinate] - Coordinate) * (Length - CurvilinearCoordinates[IndexCurvilinear - 1]) / (CurvilinearCoordinates[IndexCurvilinear] - CurvilinearCoordinates[IndexCurvilinear - 1])
```

<a id="sym-1275926"></a>

## UE::CADKernel::TPolylineApproximator::ProjectPointToPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 526 · function

```
double UE::CADKernel::TPolylineApproximator::ProjectPointToPolyline(const FLinearBoundary & InBoundary,const PointType & PointOnEdge,PointType & OutProjectedPoint) const
```

AST · строки 526–546

```
528 Объявляет — int32 BoundaryIndices[2];
529 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
530 Объявляет — double Coordinate = ProjectPointToPolyline(BoundaryIndices, PointOnEdge, OutProjectedPoint);
531 Если (InBoundary.Contains(Coordinate))
533   Возвращает Coordinate
536 Если (Coordinate < InBoundary.GetMin())
538   Записывает в Coordinate значение InBoundary.GetMin()
540 Иначе
540   Если (Coordinate > InBoundary.GetMax())
542     Записывает в Coordinate значение InBoundary.GetMax()
544 Записывает в OutProjectedPoint значение ApproximatePoint(Coordinate)
545 Возвращает Coordinate
```

<a id="sym-1275927"></a>

## UE::CADKernel::TPolylineApproximator::ProjectPointsToPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 552 · function

```
void UE::CADKernel::TPolylineApproximator::ProjectPointsToPolyline(const FLinearBoundary & InBoundary,const TArray<PointType> & InPointsToProject,TArray<double> & OutProjectedPointCoords,TArray<PointType> & OutProjectedPoints) const
```

AST · строки 552–568

```
554 Вызывает OutProjectedPointCoords.Empty(InPointsToProject.Num())
555 Вызывает OutProjectedPoints.Empty(InPointsToProject.Num())
557 Объявляет — int32 BoundaryIndices[2];
558 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
560 Перебор — for (const PointType& Point : InPointsToProject)
562   Объявляет — PointType ProjectedPoint;
563   Объявляет — double Coordinate = ProjectPointToPolyline(BoundaryIndices, Point, ProjectedPoint);
565   Вызывает OutProjectedPointCoords.Emplace(Coordinate)
566   Вызывает OutProjectedPoints.Emplace(ProjectedPoint)
```

<a id="sym-1275928"></a>

## UE::CADKernel::TPolylineApproximator::ProjectCoincidentalPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 575 · function

```
void UE::CADKernel::TPolylineApproximator::ProjectCoincidentalPolyline(const FLinearBoundary & InBoundary,const TArray<PointType> & InPointsToProject,bool bSameOrientation,TArray<double> & OutProjectedPointCoords,const double ToleranceOfProjection) const
```

AST · строки 575–667

```
577 Ветка препроцессора — #ifdef DEBUG_PROJECT_COINCIDENTAL_POLYLINE
578   Объявляет — static int32 Counter = 0;
579   Операция — ++Counter
580   Объявляет — bool bDisplay = true;
581   Если (bDisplay)
583     Объявляет — F3DDebugSession Session(FString::Printf(TEXT("ProjectCoincidentalPolyline %d"), Counter));
585     Объявляет — F3DDebugSession _(TEXT("ProjectCoincidentalPolyline"));
586     Вызывает DisplayPolyline(InPointsToProject, EVisuProperty::BlueCurve)
589     Объявляет — F3DDebugSession _(TEXT("ProjectCoincidentalPolyline"));
590     Вызывает DisplayPolyline(PolylinePoints, EVisuProperty::YellowCurve)
595 Объявляет — const double SquareTol = ToleranceOfProjection > 0 ? FMath::Square(ToleranceOfProjection) : PolylineTools::ComputeSquareToleranceForProjection(PolylinePoints);
597 Объявляет — int32 BoundaryIndices[2];
598 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
600 Объявляет — int32 StartIndex = BoundaryIndices[0];
601 Объявляет — const int32 EndIndex = BoundaryIndices[1] + 1;
603 Объявляет — TFunction<double(const PointType&)> ProjectPointToPolyline = [&](const PointType& InPointToProject) { #ifdef DEBUG_PROJECT_COINCIDENTAL_POLYLINE PointType ClosePoint; #endif double MinDistance = HUGE_VAL; double UForMinDistance = 0; double ParamU = 0.; int32 SegmentIndex = 0; for (int32 Index = StartIndex; Index < EndIndex; ++Index) { PointType ProjectPoint = ProjectPointOnSegment<PointType>(InPointToProject, PolylinePoints[Index], PolylinePoints[Index + 1], ParamU, true); double SquareDistance = FVector::DistSquared(ProjectPoint, InPointToProject); if (SquareDistance > MinDistance + SquareTol) { break; } if (SquareDistance < MinDistance) { MinDistance = SquareDistance; UForMinDistance = ParamU; SegmentIndex = Index; #ifdef DEBUG_PROJECT_COINCIDENTAL_POLYLINE ClosePoint = ProjectPoint; #endif } } #ifdef DEBUG_PROJECT_COINCIDENTAL_POLYLINE if (bDisplay) { F3DDebugSession Session(TEXT("ProjectPoint")); { DisplayPoint(InPointToProject, EVisuProperty::BluePoint); DisplayPoint(ClosePoint, EVisuProperty::RedPoint); //Wait(); } } #endif StartIndex = SegmentIndex; return PolylineTools::LinearInterpolation(PolylineCoordinates, SegmentIndex, UForMinDistance); };
650 Если (bSameOrientation)
652   Вызывает OutProjectedPointCoords.Empty(InPointsToProject.Num())
653   Перебор — for (const PointType& Point : InPointsToProject)
655     Объявляет — double Coordinate = ProjectPointToPolyline(Point);
656     Вызывает OutProjectedPointCoords.Emplace(Coordinate)
659 Иначе
661   Вызывает OutProjectedPointCoords.SetNum(InPointsToProject.Num())
662   Цикл — for (int32 Index = InPointsToProject.Num() - 1, Pndex = 0; Index >= 0; --Index, ++Pndex)
664     Записывает в OutProjectedPointCoords[Pndex] значение ProjectPointToPolyline(InPointsToProject[Index])
```

<a id="sym-1275929"></a>

## UE::CADKernel::TPolylineApproximator::ProjectCoincidentalPolyline::__anoncd1f90dd0402

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 604 · function

```
UE::CADKernel::TPolylineApproximator::ProjectCoincidentalPolyline::__anoncd1f90dd0402(const PointType& InPointToProject)
```

Лямбда AST · строки 604–648

```
603 Захват лямбды — [&]
605 Ветка препроцессора — #ifdef DEBUG_PROJECT_COINCIDENTAL_POLYLINE
606   Объявляет — PointType ClosePoint;
609 Объявляет — double MinDistance = HUGE_VAL;
610 Объявляет — double UForMinDistance = 0;
612 Объявляет — double ParamU = 0.;
613 Объявляет — int32 SegmentIndex = 0;
614 Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
616   Объявляет — PointType ProjectPoint = ProjectPointOnSegment<PointType>(InPointToProject, PolylinePoints[Index], PolylinePoints[Index + 1], ParamU, true);
617   Объявляет — double SquareDistance = FVector::DistSquared(ProjectPoint, InPointToProject);
618   Если (SquareDistance > MinDistance + SquareTol)
620     Выходит из ближайшего цикла или switch — break;
623   Если (SquareDistance < MinDistance)
625     Записывает в MinDistance значение SquareDistance
626     Записывает в UForMinDistance значение ParamU
627     Записывает в SegmentIndex значение Index
628     Ветка препроцессора — #ifdef DEBUG_PROJECT_COINCIDENTAL_POLYLINE
629       Записывает в ClosePoint значение ProjectPoint
634 Ветка препроцессора — #ifdef DEBUG_PROJECT_COINCIDENTAL_POLYLINE
635   Если (bDisplay)
637     Объявляет — F3DDebugSession Session(TEXT("ProjectPoint"));
639     Вызывает DisplayPoint(InPointToProject, EVisuProperty::BluePoint)
640     Вызывает DisplayPoint(ClosePoint, EVisuProperty::RedPoint)
646 Записывает в StartIndex значение SegmentIndex
647 Возвращает PolylineTools::LinearInterpolation(PolylineCoordinates, SegmentIndex, UForMinDistance)
```

<a id="sym-1275930"></a>

## UE::CADKernel::TPolylineApproximator::GetSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 673 · function

```
void UE::CADKernel::TPolylineApproximator::GetSubPolyline(const FLinearBoundary & InBoundary,const EOrientation Orientation,TArray<PointType> & OutPoints) const
```

AST · строки 673–710

```
675 Объявляет — int32 BoundaryIndices[2];
676 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
678 Объявляет — int32 NewSize = OutPoints.Num() + BoundaryIndices[1] - BoundaryIndices[0] + 2;
679 Вызывает OutPoints.Reserve(NewSize)
681 Объявляет — int32 PolylineStartIndex = BoundaryIndices[0];
682 Объявляет — int32 PolylineEndIndex = BoundaryIndices[1];
683 Если (FMath::IsNearlyEqual(PolylineCoordinates[BoundaryIndices[0] + 1], InBoundary.Min, (double)DOUBLE_SMALL_NUMBER))
685   Операция — PolylineStartIndex++
687 Если (FMath::IsNearlyEqual(PolylineCoordinates[BoundaryIndices[1]], InBoundary.Max, (double)DOUBLE_SMALL_NUMBER))
689   Операция — PolylineEndIndex--
692 Если (Orientation)
694   Вызывает OutPoints.Emplace(ComputePoint(BoundaryIndices[0], InBoundary.Min))
695   Если (PolylineEndIndex - PolylineStartIndex > 0)
697     Вызывает OutPoints.Append(PolylinePoints.GetData() + PolylineStartIndex + 1, PolylineEndIndex - PolylineStartIndex)
699   Вызывает OutPoints.Emplace(ComputePoint(BoundaryIndices[1], InBoundary.Max))
701 Иначе
703   Вызывает OutPoints.Emplace(ComputePoint(BoundaryIndices[1], InBoundary.Max))
704   Цикл — for (int32 Index = PolylineEndIndex; Index > PolylineStartIndex; --Index)
706     Вызывает OutPoints.Emplace(PolylinePoints[Index])
708   Вызывает OutPoints.Emplace(ComputePoint(BoundaryIndices[0], InBoundary.Min))
```

<a id="sym-1275931"></a>

## UE::CADKernel::TPolylineApproximator::GetSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 716 · function

```
void UE::CADKernel::TPolylineApproximator::GetSubPolyline(const FLinearBoundary & InBoundary,TArray<double> & OutCoordinates,TArray<PointType> & OutPoints) const
```

AST · строки 716–743

```
718 Объявляет — int32 BoundaryIndices[2];
719 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
721 Объявляет — int32 NewSize = BoundaryIndices[1] - BoundaryIndices[0] + 2;
723 Вызывает OutCoordinates.Empty(NewSize)
724 Вызывает OutPoints.Empty(NewSize)
726 Если (FMath::IsNearlyEqual(PolylineCoordinates[BoundaryIndices[0] + 1], InBoundary.Min, (double)DOUBLE_SMALL_NUMBER))
728   Операция — BoundaryIndices[0]++
731 Если (BoundaryIndices[1]> 0 && FMath::IsNearlyEqual(PolylineCoordinates[BoundaryIndices[1]], InBoundary.Max, (double)DOUBLE_SMALL_NUMBER))
733   Операция — BoundaryIndices[1]--
736 Вызывает OutPoints.Emplace(ComputePoint(BoundaryIndices[0], InBoundary.Min))
737 Вызывает OutPoints.Append(PolylinePoints.GetData() + BoundaryIndices[0] + 1, BoundaryIndices[1] - BoundaryIndices[0])
738 Вызывает OutPoints.Emplace(ComputePoint(BoundaryIndices[1], InBoundary.Max))
740 Вызывает OutCoordinates.Add(InBoundary.Min)
741 Вызывает OutCoordinates.Append(PolylineCoordinates.GetData() + BoundaryIndices[0] + 1, BoundaryIndices[1] - BoundaryIndices[0])
742 Вызывает OutCoordinates.Add(InBoundary.Max)
```

<a id="sym-1275932"></a>

## UE::CADKernel::TPolylineApproximator::UpdateSubPolylineBBox

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 748 · function

```
void UE::CADKernel::TPolylineApproximator::UpdateSubPolylineBBox(const FLinearBoundary & InBoundary,FPolylineBBox & OutBBox) const
```

AST · строки 748–772

```
750 Объявляет — int32 BoundaryIndices[2];
751 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
753 Если (BoundaryIndices[1] - BoundaryIndices[0] > 0)
755   Если (FMath::IsNearlyEqual(PolylineCoordinates[BoundaryIndices[0] + 1], InBoundary.Min, (double)DOUBLE_SMALL_NUMBER))
757     Операция — BoundaryIndices[0]++
760   Если (FMath::IsNearlyEqual(PolylineCoordinates[BoundaryIndices[1]], InBoundary.Max, (double)DOUBLE_SMALL_NUMBER))
762     Операция — BoundaryIndices[1]--
766 Вызывает OutBBox.Update(InBoundary.Min, ComputePoint(BoundaryIndices[0], InBoundary.Min))
767 Вызывает OutBBox.Update(InBoundary.Max, ComputePoint(BoundaryIndices[1], InBoundary.Max))
768 Цикл — for (int32 Index = BoundaryIndices[0] + 1; Index <= BoundaryIndices[1]; ++Index)
770   Вызывает OutBBox.Update(PolylineCoordinates[Index], PolylinePoints[Index])
```

<a id="sym-1275933"></a>

## UE::CADKernel::TPolylineApproximator::ComputeLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 774 · function

```
double UE::CADKernel::TPolylineApproximator::ComputeLength() const
```

Возвращает результат PolylineTools::ComputeLength с аргументами PolylinePoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает PolylineTools::ComputeLength(PolylinePoints)
```

<a id="sym-1275934"></a>

## UE::CADKernel::TPolylineApproximator::ComputeLengthOfSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 779 · function

```
double UE::CADKernel::TPolylineApproximator::ComputeLengthOfSubPolyline(const int BoundaryIndex[2],const FLinearBoundary & InBoundary) const
```

AST · строки 779–804

```
781 Объявляет — double Length = 0;
782 Если (BoundaryIndex[1] > BoundaryIndex[0])
784   Объявляет — PointType StartPoint = ComputePoint(BoundaryIndex[0], InBoundary.Min);
785   Объявляет — PointType EndPoint = ComputePoint(BoundaryIndex[1], InBoundary.Max);
786   Записывает в Length значение PointType::Distance(StartPoint, PolylinePoints[BoundaryIndex[0] + 1])
787   Обновляет Length операцией += с PointType::Distance(EndPoint, PolylinePoints[BoundaryIndex[1]])
789   Если (BoundaryIndex[1] > BoundaryIndex[0] + 1)
791     Цикл — for (int32 Index = BoundaryIndex[0] + 1; Index < BoundaryIndex[1]; ++Index)
793       Обновляет Length операцией += с PointType::Distance(PolylinePoints[Index], PolylinePoints[Index + 1])
797 Иначе
799   Объявляет — PointType StartPoint = ComputePoint(BoundaryIndex[0], InBoundary.Min);
800   Объявляет — PointType EndPoint = ComputePoint(BoundaryIndex[1], InBoundary.Max);
801   Записывает в Length значение PointType::Distance(StartPoint, EndPoint)
803 Возвращает Length
```

<a id="sym-1275935"></a>

## UE::CADKernel::TPolylineApproximator::ComputeLengthOfSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 806 · function

```
double UE::CADKernel::TPolylineApproximator::ComputeLengthOfSubPolyline(const FLinearBoundary & InBoundary) const
```

AST · строки 806–811

```
808 Объявляет — int BoundaryIndices[2];
809 Вызывает GetStartEndIndex(InBoundary, BoundaryIndices)
810 Возвращает ComputeLengthOfSubPolyline(BoundaryIndices, InBoundary)
```

<a id="sym-1275936"></a>

## UE::CADKernel::TPolylineApproximator::ComputeBoundingBox

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/PolylineTools.h, строка 814 · function

```
void UE::CADKernel::TPolylineApproximator::ComputeBoundingBox(const int BoundaryIndex[2],const FLinearBoundary & InBoundary,TAABB<PointType,Dimension> & Aabb)
```

AST · строки 814–829

```
816 Вызывает Aabb.Empty()
817 Если (BoundaryIndex[1] > BoundaryIndex[0])
819   Цикл — for (int32 Index = BoundaryIndex[0] + 1; Index <= BoundaryIndex[1]; ++Index)
821     Обновляет Aabb операцией += с PolylinePoints[Index]
825 Объявляет — PointType StartPoint = ComputePoint(BoundaryIndex[0], InBoundary.Min);
826 Обновляет Aabb операцией += с StartPoint
827 Объявляет — PointType EndPoint = ComputePoint(BoundaryIndex[1], InBoundary.Max);
828 Обновляет Aabb операцией += с EndPoint
```

<a id="sym-1275937"></a>

## UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 44 · prototype

```
UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline(TSharedRef<FSurface> InCarrierSurface,TSharedRef<FCurve> InCurve2D)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273912)

<a id="sym-1275938"></a>

## UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 46 · prototype

```
UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline(TSharedRef<FSurface> InCarrierSurface,TSharedRef<FCurve> InCurve2D,const double Tolerance)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273911)

<a id="sym-1275939"></a>

## UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 48 · prototype

```
UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline(TSharedRef<FSurface> InCarrierSurface,TSharedRef<FCurve> InCurve2D,const double ChordTolerance,const double ParamTolerance,bool bInWithNormals,bool bWithTangent)
```

[Разбор связанной реализации](symbols-1274.md#sym-1273913)

<a id="sym-1275940"></a>

## UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 50 · function

```
UE::CADKernel::FSurfacicPolyline::FSurfacicPolyline(bool bInWithNormals=false,bool bInWithTangent=false)
```

AST · строки 50–54

```
51 Инициализирует — : bWithNormals(bInWithNormals) , bWithTangent(bInWithTangent)
53 Пустое тело функции.
```

<a id="sym-1275941"></a>

## UE::CADKernel::FSurfacicPolyline::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 56 · function

```
void UE::CADKernel::FSurfacicPolyline::Serialize(FCADKernelArchive & Ar)
```

AST · строки 56–65

```
58 Вызывает Ar.Serialize(Points3D)
59 Вызывает Ar.Serialize(Points2D)
60 Вызывает Ar.Serialize(Normals)
61 Вызывает Ar.Serialize(Coordinates)
62 Вызывает Ar.Serialize(BoundingBox)
63 Операция — Ar << bWithNormals
64 Операция — Ar << bWithTangent
```

<a id="sym-1275942"></a>

## UE::CADKernel::FSurfacicPolyline::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 67 · prototype

```
FInfoEntity & UE::CADKernel::FSurfacicPolyline::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1275943"></a>

## UE::CADKernel::FSurfacicPolyline::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 69 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSurfacicPolyline::ApplyMatrix(const FMatrixH &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1275944"></a>

## UE::CADKernel::FSurfacicPolyline::CheckIfDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 71 · prototype

```
void UE::CADKernel::FSurfacicPolyline::CheckIfDegenerated(const double Tolerance3D,const FSurfacicTolerance & Tolerances2D,const FLinearBoundary & Boudary,bool & bDegeneration2D,bool & bDegeneration3D,double & Length3D) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273914)

<a id="sym-1275945"></a>

## UE::CADKernel::FSurfacicPolyline::GetExtremities

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 73 · prototype

```
void UE::CADKernel::FSurfacicPolyline::GetExtremities(const FLinearBoundary & InBoundary,const double Tolerance3D,const FSurfacicTolerance & Tolerances2D,FSurfacicCurveExtremities & Extremities) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273915)

<a id="sym-1275946"></a>

## UE::CADKernel::FSurfacicPolyline::Approximate3DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 75 · function

```
FVector UE::CADKernel::FSurfacicPolyline::Approximate3DPoint(double InCoordinate) const
```

AST · строки 75–79

```
77 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
78 Возвращает Approximator3D.ApproximatePoint(InCoordinate)
```

<a id="sym-1275947"></a>

## UE::CADKernel::FSurfacicPolyline::Approximate3DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 81 · function

```
void UE::CADKernel::FSurfacicPolyline::Approximate3DPoints(const TArray<double> & InCoordinates,TArray<FVector> & OutPoints) const
```

AST · строки 81–85

```
83 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
84 Вызывает Approximator3D.ApproximatePoints(InCoordinates, OutPoints)
```

<a id="sym-1275948"></a>

## UE::CADKernel::FSurfacicPolyline::Approximate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 87 · function

```
FVector2d UE::CADKernel::FSurfacicPolyline::Approximate2DPoint(double InCoordinate) const
```

AST · строки 87–91

```
89 Объявляет — TPolylineApproximator<FVector2d> Approximator(Coordinates, Points2D);
90 Возвращает Approximator.ApproximatePoint(InCoordinate)
```

<a id="sym-1275949"></a>

## UE::CADKernel::FSurfacicPolyline::GetTangentAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 93 · function

```
FVector UE::CADKernel::FSurfacicPolyline::GetTangentAt(double InCoordinate) const
```

AST · строки 93–98

```
95 Объявляет — FDichotomyFinder Finder(Coordinates);
96 Объявляет — int32 Index = Finder.Find(InCoordinate);
97 Возвращает Points3D[Index + 1] - Points3D[Index]
```

<a id="sym-1275950"></a>

## UE::CADKernel::FSurfacicPolyline::GetTangent2DAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 100 · function

```
FVector2d UE::CADKernel::FSurfacicPolyline::GetTangent2DAt(double InCoordinate) const
```

AST · строки 100–105

```
102 Объявляет — FDichotomyFinder Finder(Coordinates);
103 Объявляет — int32 Index = Finder.Find(InCoordinate);
104 Возвращает Points2D[Index + 1] - Points2D[Index]
```

<a id="sym-1275951"></a>

## UE::CADKernel::FSurfacicPolyline::ComputeTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 107 · function

```
FSurfacicTolerance UE::CADKernel::FSurfacicPolyline::ComputeTolerance(const double Tolerance3D,const FSurfacicTolerance & MinToleranceIso,const int32 Index) const
```

AST · строки 107–119

```
109 Объявляет — double Distance3D = FVector::Distance(Points3D[Index], Points3D[Index + 1]);
110 Если (FMath::IsNearlyZero(Distance3D, (double)DOUBLE_SMALL_NUMBER))
112   Возвращает FVectorUtil::FarawayPoint2D
114 Иначе
116   Объявляет — FSurfacicTolerance Tolerance2D = Points2D[Index] - Points2D[Index + 1];
117   Возвращает FVector2D::Max(Tolerance2D.GetAbs() * Tolerance3D / Distance3D, MinToleranceIso)
```

<a id="sym-1275952"></a>

## UE::CADKernel::FSurfacicPolyline::ComputeLinearToleranceAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 121 · function

```
double UE::CADKernel::FSurfacicPolyline::ComputeLinearToleranceAt(const double Tolerance3D,const double MinLinearTolerance,const int32 Index) const
```

AST · строки 121–133

```
123 Объявляет — double Distance3D = FVector::Distance(Points3D[Index], Points3D[Index + 1]);
124 Если (FMath::IsNearlyZero(Distance3D, (double)DOUBLE_SMALL_NUMBER))
126   Возвращает (Coordinates.Last() - Coordinates[0]) / 10.
128 Иначе
130   Объявляет — double LinearDistance = Coordinates[Index + 1] - Coordinates[Index];
131   Возвращает FMath::Max(LinearDistance / Distance3D * Tolerance3D, MinLinearTolerance)
```

<a id="sym-1275953"></a>

## UE::CADKernel::FSurfacicPolyline::Approximate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 135 · function

```
void UE::CADKernel::FSurfacicPolyline::Approximate2DPoints(const TArray<double> & InCoordinates,TArray<FVector2d> & OutPoints) const
```

AST · строки 135–139

```
137 Объявляет — TPolylineApproximator<FVector2d> Approximator(Coordinates, Points2D);
138 Вызывает Approximator.ApproximatePoints(InCoordinates, OutPoints)
```

<a id="sym-1275954"></a>

## UE::CADKernel::FSurfacicPolyline::ApproximatePolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 141 · function

```
void UE::CADKernel::FSurfacicPolyline::ApproximatePolyline(FSurfacicPolyline & OutPolyline) const
```

AST · строки 141–224

```
143 Если (OutPolyline.Coordinates.IsEmpty())
145   Завершает вызов без значения
148 Объявляет — TFunction<void(FIndexOfCoordinateFinder&)> ComputePoints = [&](FIndexOfCoordinateFinder& Finder) { int32 CoordinateCount = OutPolyline.Coordinates.Num(); TArray<int32> SegmentIndexes; SegmentIndexes.Reserve(CoordinateCount); TArray<double> SegmentCoordinates; SegmentCoordinates.Reserve(CoordinateCount); //for (int32 Index = 0; Index < CoordinateCount; ++Index) for (const double Coordinate : OutPolyline.Coordinates) { const int32& Index = SegmentIndexes.Emplace_GetRef(Finder.Find(Coordinate)); SegmentCoordinates.Emplace(PolylineTools::SectionCoordinate(Coordinates, Index, Coordinate)); } OutPolyline.Points2D.Reserve(CoordinateCount); for (int32 Index = 0; Index < CoordinateCount; ++Index) { int32 SegmentIndex = SegmentIndexes[Index]; double SegmentCoordinate = SegmentCoordinates[Index]; OutPolyline.Points2D.Emplace(PolylineTools::LinearInterpolation(Points2D, SegmentIndex, SegmentCoordinate)); } OutPolyline.Points3D.Reserve(CoordinateCount); for (int32 Index = 0; Index < CoordinateCount; ++Index) { int32 SegmentIndex = SegmentIndexes[Index]; double SegmentCoordinate = SegmentCoordinates[Index]; OutPolyline.Points3D.Emplace(PolylineTools::LinearInterpolation(Points3D, SegmentIndex, SegmentCoordinate)); } if (bWithNormals) { for (int32 Index = 0; Index < CoordinateCount; ++Index) { int32 SegmentIndex = SegmentIndexes[Index]; double SegmentCoordinate = SegmentCoordinates[Index]; OutPolyline.Normals.Emplace(PolylineTools::LinearInterpolation(Normals, SegmentIndex, SegmentCoordinate)); } } if (bWithTangent) { for (int32 Index = 0; Index < CoordinateCount; ++Index) { int32 SegmentIndex = SegmentIndexes[Index]; double SegmentCoordinate = SegmentCoordinates[Index]; OutPolyline.Tangents.Emplace(PolylineTools::LinearInterpolation(Tangents, SegmentIndex, SegmentCoordinate)); } } };
203 Объявляет — FDichotomyFinder DichotomyFinder(Coordinates);
204 Объявляет — int32 StartIndex = 0;
205 Объявляет — int32 EndIndex;
207 Объявляет — bool bUseDichotomy = false;
208 Записывает в StartIndex значение DichotomyFinder.Find(OutPolyline.Coordinates[0])
209 Записывает в EndIndex значение DichotomyFinder.Find(OutPolyline.Coordinates.Last())
210 Записывает в bUseDichotomy значение PolylineTools::IsDichotomyToBePreferred(EndIndex - StartIndex, Coordinates.Num())
213 Если (bUseDichotomy)
215   Записывает в DichotomyFinder.StartLower значение StartIndex
216   Записывает в DichotomyFinder.StartUpper значение EndIndex
217   Вызывает ComputePoints(DichotomyFinder)
219 Иначе
221   Объявляет — FLinearFinder LinearFinder(Coordinates, StartIndex);
222   Вызывает ComputePoints(LinearFinder)
```

<a id="sym-1275955"></a>

## UE::CADKernel::FSurfacicPolyline::ApproximatePolyline::__anon02a919fc0102

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 149 · function

```
UE::CADKernel::FSurfacicPolyline::ApproximatePolyline::__anon02a919fc0102(FIndexOfCoordinateFinder& Finder)
```

Лямбда AST · строки 149–201

```
148 Захват лямбды — [&]
150 Объявляет — int32 CoordinateCount = OutPolyline.Coordinates.Num();
152 Объявляет — TArray<int32> SegmentIndexes;
153 Вызывает SegmentIndexes.Reserve(CoordinateCount)
155 Объявляет — TArray<double> SegmentCoordinates;
156 Вызывает SegmentCoordinates.Reserve(CoordinateCount)
160 Перебор — for (const double Coordinate : OutPolyline.Coordinates)
162   Объявляет — const int32& Index = SegmentIndexes.Emplace_GetRef(Finder.Find(Coordinate));
163   Вызывает SegmentCoordinates.Emplace(PolylineTools::SectionCoordinate(Coordinates, Index, Coordinate))
166 Вызывает OutPolyline.Points2D.Reserve(CoordinateCount)
167 Цикл — for (int32 Index = 0; Index < CoordinateCount; ++Index)
169   Объявляет — int32 SegmentIndex = SegmentIndexes[Index];
170   Объявляет — double SegmentCoordinate = SegmentCoordinates[Index];
171   Вызывает OutPolyline.Points2D.Emplace(PolylineTools::LinearInterpolation(Points2D, SegmentIndex, SegmentCoordinate))
174 Вызывает OutPolyline.Points3D.Reserve(CoordinateCount)
175 Цикл — for (int32 Index = 0; Index < CoordinateCount; ++Index)
177   Объявляет — int32 SegmentIndex = SegmentIndexes[Index];
178   Объявляет — double SegmentCoordinate = SegmentCoordinates[Index];
179   Вызывает OutPolyline.Points3D.Emplace(PolylineTools::LinearInterpolation(Points3D, SegmentIndex, SegmentCoordinate))
182 Если (bWithNormals)
184   Цикл — for (int32 Index = 0; Index < CoordinateCount; ++Index)
186     Объявляет — int32 SegmentIndex = SegmentIndexes[Index];
187     Объявляет — double SegmentCoordinate = SegmentCoordinates[Index];
188     Вызывает OutPolyline.Normals.Emplace(PolylineTools::LinearInterpolation(Normals, SegmentIndex, SegmentCoordinate))
192 Если (bWithTangent)
194   Цикл — for (int32 Index = 0; Index < CoordinateCount; ++Index)
196     Объявляет — int32 SegmentIndex = SegmentIndexes[Index];
197     Объявляет — double SegmentCoordinate = SegmentCoordinates[Index];
198     Вызывает OutPolyline.Tangents.Emplace(PolylineTools::LinearInterpolation(Tangents, SegmentIndex, SegmentCoordinate))
```

<a id="sym-1275956"></a>

## UE::CADKernel::FSurfacicPolyline::Sample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 227 · function

```
void UE::CADKernel::FSurfacicPolyline::Sample(const FLinearBoundary & Boundary,const double DesiredSegmentLength,TArray<double> & OutCoordinates) const
```

AST · строки 227–231

```
229 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
230 Вызывает Approximator3D.SamplePolyline(Boundary, DesiredSegmentLength, OutCoordinates)
```

<a id="sym-1275957"></a>

## UE::CADKernel::FSurfacicPolyline::GetCoordinateOfProjectedPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 233 · function

```
double UE::CADKernel::FSurfacicPolyline::GetCoordinateOfProjectedPoint(const FLinearBoundary & Boundary,const FVector & PointOnEdge,FVector & ProjectedPoint) const
```

AST · строки 233–237

```
235 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
236 Возвращает Approximator3D.ProjectPointToPolyline(Boundary, PointOnEdge, ProjectedPoint)
```

<a id="sym-1275958"></a>

## UE::CADKernel::FSurfacicPolyline::GetCoordinateOfProjectedPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 239 · function

```
double UE::CADKernel::FSurfacicPolyline::GetCoordinateOfProjectedPoint(const FLinearBoundary & Boundary,const FVector2d & PointOnEdge,FVector2d & ProjectedPoint) const
```

AST · строки 239–243

```
241 Объявляет — TPolylineApproximator<FVector2d> Approximator2D(Coordinates, Points2D);
242 Возвращает Approximator2D.ProjectPointToPolyline(Boundary, PointOnEdge, ProjectedPoint)
```

<a id="sym-1275959"></a>

## UE::CADKernel::FSurfacicPolyline::ProjectPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 245 · function

```
void UE::CADKernel::FSurfacicPolyline::ProjectPoints(const FLinearBoundary & InBoundary,const TArray<FVector> & InPointsToProject,TArray<double> & ProjectedPointCoordinates,TArray<FVector> & ProjectedPoints) const
```

AST · строки 245–249

```
247 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
248 Вызывает Approximator3D.ProjectPointsToPolyline(InBoundary, InPointsToProject, ProjectedPointCoordinates, ProjectedPoints)
```

<a id="sym-1275960"></a>

## UE::CADKernel::FSurfacicPolyline::ProjectPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 251 · function

```
void UE::CADKernel::FSurfacicPolyline::ProjectPoints(const FLinearBoundary & InBoundary,const TArray<FVector2d> & InPointsToProject,TArray<double> & ProjectedPointCoordinates,TArray<FVector2d> & ProjectedPoints) const
```

AST · строки 251–255

```
253 Объявляет — TPolylineApproximator<FVector2d> Approximator(Coordinates, Points2D);
254 Вызывает Approximator.ProjectPointsToPolyline(InBoundary, InPointsToProject, ProjectedPointCoordinates, ProjectedPoints)
```

<a id="sym-1275961"></a>

## UE::CADKernel::FSurfacicPolyline::ProjectCoincidentalPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 261 · function

```
void UE::CADKernel::FSurfacicPolyline::ProjectCoincidentalPolyline(const FLinearBoundary & InBoundary,const TArray<FVector> & InPointsToProject,bool bSameOrientation,TArray<double> & OutProjectedPointCoordinates,double ToleranceOfProjection) const
```

AST · строки 261–265

```
263 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
264 Вызывает Approximator3D.ProjectCoincidentalPolyline(InBoundary, InPointsToProject, bSameOrientation, OutProjectedPointCoordinates, ToleranceOfProjection)
```

<a id="sym-1275962"></a>

## UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 270 · prototype

```
void UE::CADKernel::FSurfacicPolyline::ComputeIntersectionsWithIsos(const FLinearBoundary & InBoundary,const TArray<double> & InIsoCoordinates,const EIso InTypeIso,const FSurfacicTolerance & ToleranceIso,TArray<double> & OutIntersection) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273916)

Комментарий исходника

```
The main idea of this algorithm is to process starting for the beginning of the curve to the end of the curve.
```

<a id="sym-1275963"></a>

## UE::CADKernel::FSurfacicPolyline::GetCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 272 · function

```
const TArray<double> & UE::CADKernel::FSurfacicPolyline::GetCoordinates() const
```

Границы Ctags · строки 272–275

```
274 Возвращает Coordinates
```

<a id="sym-1275964"></a>

## UE::CADKernel::FSurfacicPolyline::Get2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 277 · function

```
const TArray<FVector2d> & UE::CADKernel::FSurfacicPolyline::Get2DPoints() const
```

Границы Ctags · строки 277–280

```
279 Возвращает Points2D
```

<a id="sym-1275965"></a>

## UE::CADKernel::FSurfacicPolyline::GetPointAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 282 · function

```
const FVector & UE::CADKernel::FSurfacicPolyline::GetPointAt(int32 Index) const
```

Возвращает результат индексирования Points3D значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Points3D.

Границы Ctags · строки 282–285

```
284 Возвращает Points3D[Index]
```

<a id="sym-1275966"></a>

## UE::CADKernel::FSurfacicPolyline::GetPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 287 · function

```
const TArray<FVector> & UE::CADKernel::FSurfacicPolyline::GetPoints() const
```

Границы Ctags · строки 287–290

```
289 Возвращает Points3D
```

<a id="sym-1275967"></a>

## UE::CADKernel::FSurfacicPolyline::GetNormals

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 292 · function

```
const TArray<FVector3f> & UE::CADKernel::FSurfacicPolyline::GetNormals() const
```

Границы Ctags · строки 292–295

```
294 Возвращает Normals
```

<a id="sym-1275968"></a>

## UE::CADKernel::FSurfacicPolyline::GetTangents

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 297 · function

```
const TArray<FVector> & UE::CADKernel::FSurfacicPolyline::GetTangents() const
```

Границы Ctags · строки 297–300

```
299 Возвращает Tangents
```

<a id="sym-1275969"></a>

## UE::CADKernel::FSurfacicPolyline::SwapCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 302 · function

```
void UE::CADKernel::FSurfacicPolyline::SwapCoordinates(TArray<double> & NewCoordinates)
```

AST · строки 302–315

```
304 Вызывает Swap(NewCoordinates, Coordinates)
305 Вызывает Points2D.Empty(Coordinates.Num())
306 Вызывает Points3D.Empty(Coordinates.Num())
307 Если (bWithNormals)
309   Вызывает Normals.Empty(Coordinates.Num())
311 Если (bWithTangent)
313   Вызывает Tangents.Empty(Coordinates.Num())
```

<a id="sym-1275970"></a>

## UE::CADKernel::FSurfacicPolyline::Size

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 320 · function

```
int32 UE::CADKernel::FSurfacicPolyline::Size() const
```

Возвращает результат Points2D.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает Points2D.Num()
```

<a id="sym-1275971"></a>

## UE::CADKernel::FSurfacicPolyline::GetSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 328 · function

```
void UE::CADKernel::FSurfacicPolyline::GetSubPolyline(const FLinearBoundary & InBoundary,const EOrientation InOrientation,TArray<FVector2d> & OutPoints) const
```

AST · строки 328–332

```
330 Объявляет — TPolylineApproximator<FVector2d> Approximator(Coordinates, Points2D);
331 Вызывает Approximator.GetSubPolyline(InBoundary, InOrientation, OutPoints)
```

<a id="sym-1275972"></a>

## UE::CADKernel::FSurfacicPolyline::GetSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 337 · function

```
void UE::CADKernel::FSurfacicPolyline::GetSubPolyline(const FLinearBoundary & InBoundary,TArray<double> & OutCoordinates,TArray<FVector2d> & OutPoints) const
```

AST · строки 337–341

```
339 Объявляет — TPolylineApproximator<FVector2d> Approximator(Coordinates, Points2D);
340 Вызывает Approximator.GetSubPolyline(InBoundary, OutCoordinates, OutPoints)
```

<a id="sym-1275973"></a>

## UE::CADKernel::FSurfacicPolyline::GetSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 346 · function

```
void UE::CADKernel::FSurfacicPolyline::GetSubPolyline(const FLinearBoundary & InBoundary,const EOrientation InOrientation,TArray<FVector> & OutPoints) const
```

AST · строки 346–350

```
348 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
349 Вызывает Approximator3D.GetSubPolyline(InBoundary, InOrientation, OutPoints)
```

<a id="sym-1275974"></a>

## UE::CADKernel::FSurfacicPolyline::GetSubPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 355 · function

```
void UE::CADKernel::FSurfacicPolyline::GetSubPolyline(const FLinearBoundary & InBoundary,TArray<double> & OutCoordinates,TArray<FVector> & OutPoints) const
```

AST · строки 355–359

```
357 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
358 Вызывает Approximator3D.GetSubPolyline(InBoundary, OutCoordinates, OutPoints)
```

<a id="sym-1275975"></a>

## UE::CADKernel::FSurfacicPolyline::Reserve

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 366 · function

```
void UE::CADKernel::FSurfacicPolyline::Reserve(int32 Number)
```

AST · строки 366–375

```
368 Вызывает Points3D.Reserve(Number)
369 Вызывает Points2D.Reserve(Number)
370 Вызывает Coordinates.Reserve(Number)
371 Если (bWithNormals)
373   Вызывает Normals.Reserve(Number)
```

<a id="sym-1275976"></a>

## UE::CADKernel::FSurfacicPolyline::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 382 · function

```
void UE::CADKernel::FSurfacicPolyline::Empty(int32 Slack=0)
```

AST · строки 382–388

```
384 Вызывает Points3D.Empty(Slack)
385 Вызывает Points2D.Empty(Slack)
386 Вызывает Normals.Empty(Slack)
387 Вызывает Coordinates.Empty(Slack)
```

<a id="sym-1275977"></a>

## UE::CADKernel::FSurfacicPolyline::EmplaceAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 390 · function

```
void UE::CADKernel::FSurfacicPolyline::EmplaceAt(int32 Index,FSurfacicPolyline & Polyline,int32 PointIndex)
```

AST · строки 390–404

```
392 Вызывает Coordinates.EmplaceAt(Index, Polyline.Coordinates[PointIndex])
394 Вызывает Points2D.EmplaceAt(Index, Polyline.Points2D[PointIndex])
395 Вызывает Points3D.EmplaceAt(Index, Polyline.Points3D[PointIndex])
396 Если (bWithNormals)
398   Вызывает Normals.EmplaceAt(Index, Polyline.Normals[PointIndex])
400 Если (bWithTangent)
402   Вызывает Tangents.EmplaceAt(Index, Polyline.Tangents[PointIndex])
```

<a id="sym-1275978"></a>

## UE::CADKernel::FSurfacicPolyline::RemoveComplementaryPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 406 · function

```
void UE::CADKernel::FSurfacicPolyline::RemoveComplementaryPoints(int32 Offset)
```

AST · строки 406–448

```
408 Объявляет — const int32 Count = Points2D.Num();
410 Объявляет — TBitArray<> Markers(true, Count);
412 Цикл — for (int32 Index = Count - 1; Index >= 0; Index -= Offset)
414   Записывает в Markers[Index] значение false
417 Объявляет — int32 CurrentIndex = 0;
418 Цикл — for (int32 Index = 0; Index < Count; ++Index)
420   Если (Markers[Index])
422     Записывает в Coordinates[CurrentIndex] значение Coordinates[Index]
423     Записывает в Points2D[CurrentIndex] значение Points2D[Index]
424     Записывает в Points3D[CurrentIndex] значение Points3D[Index]
425     Если (bWithNormals)
427       Записывает в Normals[CurrentIndex] значение Normals[Index]
429     Если (bWithTangent)
431       Записывает в Tangents[CurrentIndex] значение Tangents[Index]
433     Операция — ++CurrentIndex
437 Вызывает Coordinates.SetNum(CurrentIndex, EAllowShrinking::No)
438 Вызывает Points2D.SetNum(CurrentIndex, EAllowShrinking::No)
439 Вызывает Points3D.SetNum(CurrentIndex, EAllowShrinking::No)
440 Если (bWithNormals)
442   Вызывает Normals.SetNum(CurrentIndex, EAllowShrinking::No)
444 Если (bWithTangent)
446   Вызывает Tangents.SetNum(CurrentIndex, EAllowShrinking::No)
```

<a id="sym-1275979"></a>

## UE::CADKernel::FSurfacicPolyline::Pop

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 450 · function

```
void UE::CADKernel::FSurfacicPolyline::Pop()
```

AST · строки 450–463

```
452 Вызывает Coordinates.Pop(EAllowShrinking::No)
453 Вызывает Points2D.Pop(EAllowShrinking::No)
454 Вызывает Points3D.Pop(EAllowShrinking::No)
455 Если (bWithNormals)
457   Вызывает Normals.Pop(EAllowShrinking::No)
459 Если (bWithTangent)
461   Вызывает Tangents.Pop(EAllowShrinking::No)
```

<a id="sym-1275980"></a>

## UE::CADKernel::FSurfacicPolyline::Reverse

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 465 · function

```
void UE::CADKernel::FSurfacicPolyline::Reverse()
```

AST · строки 465–478

```
467 Вызывает Algo::Reverse(Coordinates)
468 Вызывает Algo::Reverse(Points2D)
469 Вызывает Algo::Reverse(Points3D)
470 Если (bWithNormals)
472   Вызывает Algo::Reverse(Normals)
474 Если (bWithTangent)
476   Вызывает Algo::Reverse(Tangents)
```

<a id="sym-1275981"></a>

## UE::CADKernel::FSurfacicPolyline::GetLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 480 · function

```
double UE::CADKernel::FSurfacicPolyline::GetLength(const FLinearBoundary & InBoundary) const
```

AST · строки 480–484

```
482 Объявляет — TPolylineApproximator<FVector> Approximator3D(Coordinates, Points3D);
483 Возвращает Approximator3D.ComputeLengthOfSubPolyline(InBoundary)
```

<a id="sym-1275982"></a>

## UE::CADKernel::FSurfacicPolyline::Get2DLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 486 · function

```
double UE::CADKernel::FSurfacicPolyline::Get2DLength(const FLinearBoundary & InBoundary) const
```

AST · строки 486–490

```
488 Объявляет — TPolylineApproximator<FVector2d> Approximator(Coordinates, Points2D);
489 Возвращает Approximator.ComputeLengthOfSubPolyline(InBoundary)
```

<a id="sym-1275983"></a>

## UE::CADKernel::FSurfacicPolyline::IsIso

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 492 · function

```
bool UE::CADKernel::FSurfacicPolyline::IsIso(EIso Iso,double ErrorTolerance=DOUBLE_SMALL_NUMBER) const
```

AST · строки 492–498

```
494 Объявляет — FVector2d StartPoint = Points2D[0];
495 Возвращает Algo::AllOf(Points2D, [&](const FVector2d& Point) { return FMath::IsNearlyEqual(Point[Iso], StartPoint[Iso], ErrorTolerance); })
```

<a id="sym-1275984"></a>

## UE::CADKernel::FSurfacicPolyline::IsIso::__anon02a919fc0202

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Sampling/SurfacicPolyline.h, строка 495 · function

```
UE::CADKernel::FSurfacicPolyline::IsIso::__anon02a919fc0202(const FVector2d& Point)
```

Лямбда AST · строки 495–497

```
495 Захват лямбды — [&]
496 Возвращает FMath::IsNearlyEqual(Point[Iso], StartPoint[Iso], ErrorTolerance)
```

<a id="sym-1275985"></a>

## UE::CADKernel::FSurface::InitBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 46 · function

```
void UE::CADKernel::FSurface::InitBoundary()
```

Передаёт управление Boundary.Set без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Boundary.Set()
```

<a id="sym-1275986"></a>

## UE::CADKernel::FSurface::FSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 53 · prototype

```
UE::CADKernel::FSurface::FSurface()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1275987"></a>

## UE::CADKernel::FSurface::FSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 55 · function

```
UE::CADKernel::FSurface::FSurface(double InToleranceGeometric)
```

AST · строки 55–60

```
56 Инициализирует — : FEntityGeom() , Tolerance3D(InToleranceGeometric)
58 Пустое тело функции.
```

<a id="sym-1275988"></a>

## UE::CADKernel::FSurface::FSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 62 · function

```
UE::CADKernel::FSurface::FSurface(double InToleranceGeometric,const FSurfacicBoundary & InBoundary)
```

AST · строки 62–68

```
63 Инициализирует — : FEntityGeom() , Boundary(InBoundary) , Tolerance3D(InToleranceGeometric)
67 Вызывает Boundary.IsValid()
```

<a id="sym-1275989"></a>

## UE::CADKernel::FSurface::FSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 70 · function

```
UE::CADKernel::FSurface::FSurface(double InToleranceGeometric,double UMin,double UMax,double VMin,double VMax)
```

AST · строки 70–75

```
71 Инициализирует — : FEntityGeom() , Tolerance3D(InToleranceGeometric)
74 Вызывает Boundary.Set(UMin, UMax, VMin, VMax)
```

<a id="sym-1275990"></a>

## UE::CADKernel::FSurface::ComputeDefaultMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 77 · function

```
void UE::CADKernel::FSurface::ComputeDefaultMinToleranceIso()
```

AST · строки 77–80

```
79 Вызывает MinToleranceIso.Set(Boundary[EIso::IsoU].ComputeMinimalTolerance(), Boundary[EIso::IsoV].ComputeMinimalTolerance())
```

<a id="sym-1275991"></a>

## UE::CADKernel::FSurface::MakeBezierSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 84 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeBezierSurface(const double InToleranceGeometric,int32 InUDegre,int32 InVDegre,const TArray<FVector> & InPoles)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274168)

<a id="sym-1275992"></a>

## UE::CADKernel::FSurface::MakeConeSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 85 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeConeSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InStartRadius,double InConeAngle,const FSurfacicBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274169)

<a id="sym-1275993"></a>

## UE::CADKernel::FSurface::MakeCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 86 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeCylinderSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const double InRadius,const FSurfacicBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274170)

<a id="sym-1275994"></a>

## UE::CADKernel::FSurface::MakeNurbsSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 87 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeNurbsSurface(const double InToleranceGeometric,const FNurbsSurfaceData & NurbsData)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274172)

<a id="sym-1275995"></a>

## UE::CADKernel::FSurface::MakeNurbsSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 88 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeNurbsSurface(const double InToleranceGeometric,const FNurbsSurfaceHomogeneousData & NurbsData)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274171)

<a id="sym-1275996"></a>

## UE::CADKernel::FSurface::MakePlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 89 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakePlaneSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const FSurfacicBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274173)

<a id="sym-1275997"></a>

## UE::CADKernel::FSurface::MakeSphericalSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 90 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeSphericalSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InRadius,const FSurfacicBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274174)

<a id="sym-1275998"></a>

## UE::CADKernel::FSurface::MakeTorusSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 91 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeTorusSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InMajorRadius,double InMinorRadius,const FSurfacicBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274175)

<a id="sym-1275999"></a>

## UE::CADKernel::FSurface::ValidateUVPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 93 · function

```
void UE::CADKernel::FSurface::ValidateUVPoints(TArray<FVector2d> & UVPoints) const
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1276000"></a>

## UE::CADKernel::FSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 95 · function

```
void UE::CADKernel::FSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 95–108

```
98 Если (Ar.IsSaving())
100   Объявляет — ESurface SurfaceType = GetSurfaceType();
101   Операция — Ar << SurfaceType
103 Вызывает FEntityGeom::Serialize(Ar)
105 Операция — Ar << Tolerance3D
106 Операция — Ar << MinToleranceIso
107 Операция — Ar << Boundary
```

