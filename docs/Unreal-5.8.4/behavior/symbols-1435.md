# Записи 1434001–1435000

[По модулям](README.md) · [Предыдущий том](symbols-1434.md) · [Следующий том](symbols-1436.md)

<a id="sym-1434001"></a>

## FZOrderCurvePoints::Compute

Source/Runtime/GeometryCore/Private/Spatial/ZOrderCurvePoints.cpp, строка 573 · function

```
void FZOrderCurvePoints::Compute(TArrayView<const FVector2f> Points,const FAxisAlignedBox2f & Bounds)
```

AST · строки 573–576

```
575 Вызывает ZOrderCurvePointsLocal::ZOrderCurve2<float>(Order, Points, Bounds, MaxTreeDepth)
```

<a id="sym-1434002"></a>

## FZOrderCurvePoints::Compute

Source/Runtime/GeometryCore/Private/Spatial/ZOrderCurvePoints.cpp, строка 577 · function

```
void FZOrderCurvePoints::Compute(TArrayView<const FVector3d> Points,const FAxisAlignedBox3d & Bounds)
```

AST · строки 577–580

```
579 Вызывает ZOrderCurvePointsLocal::ZOrderCurve3<double>(Order, Points, Bounds, MaxTreeDepth)
```

<a id="sym-1434003"></a>

## FZOrderCurvePoints::Compute

Source/Runtime/GeometryCore/Private/Spatial/ZOrderCurvePoints.cpp, строка 581 · function

```
void FZOrderCurvePoints::Compute(TArrayView<const FVector3f> Points,const FAxisAlignedBox3f & Bounds)
```

AST · строки 581–584

```
583 Вызывает ZOrderCurvePointsLocal::ZOrderCurve3<float>(Order, Points, Bounds, MaxTreeDepth)
```

<a id="sym-1434004"></a>

## FBRIOPoints::Compute

Source/Runtime/GeometryCore/Private/Spatial/ZOrderCurvePoints.cpp, строка 586 · function

```
void FBRIOPoints::Compute(TArrayView<const FVector2d> Points,const FAxisAlignedBox2d & Bounds,const FRandomStream & Random)
```

AST · строки 586–589

```
588 Вызывает ZOrderCurvePointsLocal::ApplyBRIO<double, FVector2d, FAxisAlignedBox2d, ZOrderCurvePointsLocal::FQuadTreeNode>(Order, Points, Bounds, MaxTreeDepth, Random)
```

<a id="sym-1434005"></a>

## FBRIOPoints::Compute

Source/Runtime/GeometryCore/Private/Spatial/ZOrderCurvePoints.cpp, строка 590 · function

```
void FBRIOPoints::Compute(TArrayView<const FVector2f> Points,const FAxisAlignedBox2f & Bounds,const FRandomStream & Random)
```

AST · строки 590–593

```
592 Вызывает ZOrderCurvePointsLocal::ApplyBRIO<float, FVector2f, FAxisAlignedBox2f, ZOrderCurvePointsLocal::FQuadTreeNode>(Order, Points, Bounds, MaxTreeDepth, Random)
```

<a id="sym-1434006"></a>

## FBRIOPoints::Compute

Source/Runtime/GeometryCore/Private/Spatial/ZOrderCurvePoints.cpp, строка 594 · function

```
void FBRIOPoints::Compute(TArrayView<const FVector3d> Points,const FAxisAlignedBox3d & Bounds,const FRandomStream & Random)
```

AST · строки 594–597

```
596 Вызывает ZOrderCurvePointsLocal::ApplyBRIO<double, FVector3d, FAxisAlignedBox3d, ZOrderCurvePointsLocal::FOctreeNode>(Order, Points, Bounds, MaxTreeDepth, Random)
```

<a id="sym-1434007"></a>

## FBRIOPoints::Compute

Source/Runtime/GeometryCore/Private/Spatial/ZOrderCurvePoints.cpp, строка 598 · function

```
void FBRIOPoints::Compute(TArrayView<const FVector3f> Points,const FAxisAlignedBox3f & Bounds,const FRandomStream & Random)
```

AST · строки 598–601

```
600 Вызывает ZOrderCurvePointsLocal::ApplyBRIO<float, FVector3f, FAxisAlignedBox3f, ZOrderCurvePointsLocal::FOctreeNode>(Order, Points, Bounds, MaxTreeDepth, Random)
```

<a id="sym-1434008"></a>

## UE::Geometry::Spline::Private::UseFindNearestUseSplineCulling

Source/Runtime/GeometryCore/Private/Splines/PolyBezierSpline.cpp, строка 17 · function

```
bool UE::Geometry::Spline::Private::UseFindNearestUseSplineCulling()
```

AST · строки 17–20

```
19 Возвращает bFindNearestUseSplineCulling
```

<a id="sym-1434009"></a>

## UE::Geometry::Spline::DEFINE_LOG_CATEGORY

Source/Runtime/GeometryCore/Private/Splines/SplineTypeId.cpp, строка 7 · prototype

```
UE::Geometry::Spline::DEFINE_LOG_CATEGORY(LogSpline)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1434010"></a>

## UE::Geometry::THeapWithTracking::THeapWithTracking

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 36 · function

```
UE::Geometry::THeapWithTracking::THeapWithTracking(SwapPolicyType & InSwapPolicy)
```

AST · строки 36–39

```
37 Инициализирует — : SwapPolicy(InSwapPolicy)
38 Пустое тело функции.
```

<a id="sym-1434011"></a>

## UE::Geometry::THeapWithTracking::Add

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 46 · function

```
void UE::Geometry::THeapWithTracking::Add(const T & Element)
```

AST · строки 46–49

```
48 Вызывает HeapUp(Heap.Add(Element))
```

<a id="sym-1434012"></a>

## UE::Geometry::THeapWithTracking::Pop

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 55 · function

```
T UE::Geometry::THeapWithTracking::Pop()
```

AST · строки 55–70

```
57 Вызывает check(!Heap.IsEmpty())
58 Объявляет — const T Root = Heap[0];
59 Если (Heap.Num() > 1)
61   Вызывает Swap(0, Heap.Num()-1)
62   Вызывает Heap.Pop()
63   Вызывает HeapDown(0)
65 Иначе
67   Вызывает Heap.Pop()
69 Возвращает Root
```

<a id="sym-1434013"></a>

## UE::Geometry::THeapWithTracking::Update

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 78 · function

```
void UE::Geometry::THeapWithTracking::Update(const SizeType Idx,const T & Element)
```

AST · строки 78–83

```
80 Записывает в Heap[Idx] значение Element
81 Вызывает HeapUp(Idx)
82 Вызывает HeapDown(Idx)
```

<a id="sym-1434014"></a>

## UE::Geometry::THeapWithTracking::Remove

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 91 · function

```
void UE::Geometry::THeapWithTracking::Remove(const SizeType Idx)
```

AST · строки 91–104

```
93 Вызывает check(Idx < Heap.Num())
94 Если (Heap.Num() > 1)
96   Вызывает Swap(Idx, Heap.Num()-1)
97   Вызывает Heap.Pop()
98   Вызывает HeapDown(Idx)
100 Иначе
102   Вызывает Heap.Pop()
```

<a id="sym-1434015"></a>

## UE::Geometry::THeapWithTracking::IsEmpty

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 111 · function

```
bool UE::Geometry::THeapWithTracking::IsEmpty() const
```

Возвращает результат Heap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Heap.IsEmpty()
```

<a id="sym-1434016"></a>

## UE::Geometry::THeapWithTracking::Num

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 121 · function

```
SizeType UE::Geometry::THeapWithTracking::Num() const
```

Возвращает результат Heap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Heap.Num()
```

<a id="sym-1434017"></a>

## UE::Geometry::THeapWithTracking::operator []

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 132 · function

```
const T & UE::Geometry::THeapWithTracking::operator [](const SizeType Idx) const
```

Возвращает результат индексирования Heap значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Heap.

Границы Ctags · строки 132–135

```
134 Возвращает Heap[Idx]
```

<a id="sym-1434018"></a>

## UE::Geometry::THeapWithTracking::HeapUp

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 144 · function

```
void UE::Geometry::THeapWithTracking::HeapUp(SizeType Idx)
```

AST · строки 144–157

```
146 Цикл с условием — while (Idx > 0)
148   Объявляет — const SizeType Parent = (Idx - 1) >> 1;
149   Если (!(Heap[Idx] < Heap[Parent]))
151     Выходит из ближайшего цикла или switch — break;
154   Вызывает Swap(Idx, Parent)
155   Записывает в Idx значение Parent
156 Операция — ;
```

<a id="sym-1434019"></a>

## UE::Geometry::THeapWithTracking::HeapDown

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 164 · function

```
void UE::Geometry::THeapWithTracking::HeapDown(SizeType Idx)
```

AST · строки 164–191

```
166 Объявляет — const int32 Num = Heap.Num();
168 Цикл с условием — while (true)
170   Объявляет — const SizeType Child0 = (Idx << 1) + 1;
171   Объявляет — const SizeType Child1 = Child0 + 1;
173   Объявляет — SizeType MinIdx = Idx;
174   Если (Child0 < Num && Heap[Child0] < Heap[MinIdx])
176     Записывает в MinIdx значение Child0
178   Если (Child1 < Num && Heap[Child1] < Heap[MinIdx])
180     Записывает в MinIdx значение Child1
183   Если (MinIdx == Idx)
185     Выходит из ближайшего цикла или switch — break;
188   Вызывает Swap(Idx, MinIdx)
189   Записывает в Idx значение MinIdx
```

<a id="sym-1434020"></a>

## UE::Geometry::THeapWithTracking::Swap

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 199 · function

```
void UE::Geometry::THeapWithTracking::Swap(const SizeType A,const SizeType B)
```

AST · строки 199–203

```
201 Вызывает SwapPolicy.Swap(A, B, Heap[A], Heap[B])
202 Вызывает ::Swap(Heap[A], Heap[B])
```

<a id="sym-1434021"></a>

## UE::Geometry::RegularizeVolumePreserving

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 213 · function

```
void UE::Geometry::RegularizeVolumePreserving(FDynamicMesh3 & Mesh,bool bPreserveVolume,const TOptional<TBitArray<>> & ActiveVertices)
```

AST · строки 213–302

```
215 Объявляет — constexpr double ClampT = 0.5;
216 Объявляет — TArray<FVector3d> Vertices;
218 Вызывает Vertices.SetNum(Mesh.MaxVertexID())
220 Перебор — for (int VID : Mesh.VertexIndicesItr())
222   Записывает в Vertices[VID] значение Mesh.GetVertex(VID)
225 Вызывает ParallelFor(Mesh.MaxVertexID(), [&](int32 VID) { if (!Mesh.IsVertex(VID)) { return; } if (ActiveVertices && !(*ActiveVertices)[VID]) { return; } const FVector3d Z = Vertices[VID]; FVector3d ZHat(0.); int TriCount = 0; FVector3d NormalDirection(0.); for (int TID : Mesh.VtxTrianglesItr(VID)) { const FIndex3i Tri = Mesh.GetTriangle(TID); const FVector3d V[3] = { Vertices[Tri[0]], Vertices[Tri[1]], Vertices[Tri[2]] }; FVector3d Edge1(V[1] - V[0]); FVector3d Edge2(V[2] - V[0]); FVector3d vCross(Edge2.Cross(Edge1)); NormalDirection += vCross; ZHat += (V[0] + V[1] + V[2]) * 1./3.; TriCount++; } if (TriCount == 0) { return; } ZHat /= static_cast<double>(TriCount); const double NormalDirectionLength = NormalDirection.Length(); if (NormalDirectionLength < UE_DOUBLE_SMALL_NUMBER) { return; } // scale the normal direction such that t becomes invariant of mesh scaling (note, this is not unit normal, but proportional to edge length) NormalDirection /= FMath::Sqrt(NormalDirectionLength); double t = 0.; if (bPreserveVolume) { double nom(0.), denom(0.); for (int TID : Mesh.VtxTrianglesItr(VID)) { const FIndex3i Tri = Mesh.GetTriangle(TID); const int CID = IndexUtil::FindTriIndex(VID, Tri); const FVector3d Z2 = Vertices[Tri[(CID+1)%3]]; const FVector3d Z3 = Vertices[Tri[(CID+2)%3]]; nom += ((Z-ZHat) ^ (Z2-ZHat)) | (Z3-ZHat); denom += (NormalDirection ^ (Z2-ZHat)) | (Z3-ZHat); } t = nom / denom; } if (TMathUtil<double>::IsFinite(t)) { Mesh.SetVertex(VID, ZHat + NormalDirection * FMath::Clamp(t, -ClampT, ClampT), false); } else { Mesh.SetVertex(VID, ZHat, false); } })
```

<a id="sym-1434022"></a>

## UE::Geometry::RegularizeVolumePreserving::__anon562f14cd0102

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 226 · function

```
UE::Geometry::RegularizeVolumePreserving::__anon562f14cd0102(int32 VID)
```

Лямбда AST · строки 226–301

```
225 Захват лямбды — [&]
227 Если (!Mesh.IsVertex(VID))
229   Завершает вызов без значения
232 Если (ActiveVertices && !(*ActiveVertices)[VID])
234   Завершает вызов без значения
237 Объявляет — const FVector3d Z = Vertices[VID];
239 Объявляет — FVector3d ZHat(0.);
240 Объявляет — int TriCount = 0;
241 Объявляет — FVector3d NormalDirection(0.);
243 Перебор — for (int TID : Mesh.VtxTrianglesItr(VID))
245   Объявляет — const FIndex3i Tri = Mesh.GetTriangle(TID);
246   Объявляет — const FVector3d V[3] = { Vertices[Tri[0]], Vertices[Tri[1]], Vertices[Tri[2]] };
248   Объявляет — FVector3d Edge1(V[1] - V[0]);
249   Объявляет — FVector3d Edge2(V[2] - V[0]);
251   Объявляет — FVector3d vCross(Edge2.Cross(Edge1));
252   Обновляет NormalDirection операцией += с vCross
254   Обновляет ZHat операцией += с (V[0] + V[1] + V[2]) * 1./3.
255   Операция — TriCount++
258 Если (TriCount == 0)
260   Завершает вызов без значения
263 Обновляет ZHat операцией /= с static_cast<double>(TriCount)
266 Объявляет — const double NormalDirectionLength = NormalDirection.Length();
267 Если (NormalDirectionLength < UE_DOUBLE_SMALL_NUMBER)
269   Завершает вызов без значения
272 Обновляет NormalDirection операцией /= с FMath::Sqrt(NormalDirectionLength)
274 Объявляет — double t = 0.;
276 Если (bPreserveVolume)
278   Объявляет — double nom(0.), denom(0.);
279   Перебор — for (int TID : Mesh.VtxTrianglesItr(VID))
281     Объявляет — const FIndex3i Tri = Mesh.GetTriangle(TID);
282     Объявляет — const int CID = IndexUtil::FindTriIndex(VID, Tri);
284     Объявляет — const FVector3d Z2 = Vertices[Tri[(CID+1)%3]];
285     Объявляет — const FVector3d Z3 = Vertices[Tri[(CID+2)%3]];
287     Обновляет nom операцией += с ((Z-ZHat) ^ (Z2-ZHat)) | (Z3-ZHat)
288     Обновляет denom операцией += с (NormalDirection ^ (Z2-ZHat)) | (Z3-ZHat)
290   Записывает в t значение nom / denom
293 Если (TMathUtil<double>::IsFinite(t))
295   Вызывает Mesh.SetVertex(VID, ZHat + NormalDirection * FMath::Clamp(t, -ClampT, ClampT), false)
297 Иначе
299   Вызывает Mesh.SetVertex(VID, ZHat, false)
```

<a id="sym-1434023"></a>

## UE::Geometry::SplitLongEdges

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 307 · function

```
void UE::Geometry::SplitLongEdges(FDynamicMesh3 & Mesh,TArray<FVector3d> & Displacements,FDisplaceFunc DisplacementFunctor,const double SplitThreshold)
```

AST · строки 307–492

```
309 Вызывает check(Displacements.IsEmpty() || Displacements.Num() == Mesh.MaxVertexID())
311 Объявляет — const bool bHasDisplacements = !Displacements.IsEmpty();
313 Вызывает check(!bHasDisplacements || DisplacementFunctor)
315 Объявляет — const auto ComputeWeight = [&](const int32 EID) -> double { const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID); if (Edge.Tri[1] == IndexConstants::InvalidID) { return 0.; } const FIndex3i Tri0 = Mesh.GetTriangle(Edge.Tri[0]); const FIndex3i Tri1 = Mesh.GetTriangle(Edge.Tri[1]); const int SharedEdge0 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri0); const int SharedEdge1 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri1); const int VID0 = Tri0[SharedEdge0]; const int VID1 = Tri1[SharedEdge1]; check(VID1 == Tri0[(SharedEdge0+1)%3]); check(VID0 == Tri1[(SharedEdge1+1)%3]); const int VIDA = Tri0[(SharedEdge0+2)%3]; const int VIDB = Tri1[(SharedEdge1+2)%3]; // Edge (V0, V1) is the split candidate // // o VA // / \ // / \ // V0 o=====o V1 // \ / // \ / // o VB // FVector3d V0 = Mesh.GetVertex(VID0); FVector3d V1 = Mesh.GetVertex(VID1); FVector3d VA = Mesh.GetVertex(VIDA); FVector3d VB = Mesh.GetVertex(VIDB); if (bHasDisplacements) { V0 += Displacements[VID0]; V1 += Displacements[VID1]; VA += Displacements[VIDA]; VB += Displacements[VIDB]; } double E01 = (V1 - V0).Length(); double E0A = (VA - V0).Length(); double E0B = (VB - V0).Length(); double E1A = (VA - V1).Length(); double E1B = (VB - V1).Length(); return E01 / FMath::Max(E0A + E1A, E0B + E1B); };
373 Операция — struct FEntry { double Weight; int32 EID; bool operator<(const FEntry& Other) const { return Weight < Other.Weight; } }
385 Операция — struct FSwapPolicy { FSwapPolicy(TArray<int32>& InHeapIndices) : HeapIndices(InHeapIndices) { } void Swap(const int32 HeapIdxA, const int32 HeapIdxB, const FEntry& EntryA, const FEntry& EntryB) { check(HeapIndices[EntryA.EID] == HeapIdxA); check(HeapIndices[EntryB.EID] == HeapIdxB); ::Swap(HeapIndices[EntryA.EID], HeapIndices[EntryB.EID]); } TArray<int32>& HeapIndices; }
403 Объявляет — TArray<int32> HeapIndices;
404 Объявляет — FSwapPolicy SwapPolicy(HeapIndices);
405 Объявляет — THeapWithTracking<FEntry, FSwapPolicy> Heap(SwapPolicy);
407 Объявляет — int32 SplitEdgeCount = 0;
408 Перебор — for (int EID : Mesh.EdgeIndicesItr())
410   Объявляет — const double Weight = ComputeWeight(EID);
411   Если (Weight > SplitThreshold)
413     Вызывает HeapIndices.Add(Heap.Num())
414     Вызывает Heap.Add({ -Weight, EID })
416   Иначе
418     Вызывает HeapIndices.Add(IndexConstants::InvalidID)
422 Вызывает check(HeapIndices.Num() == Mesh.MaxEdgeID())
424 Цикл с условием — while(!Heap.IsEmpty())
426   Объявляет — const FEntry Entry = Heap.Pop();
427   Записывает в HeapIndices[Entry.EID] значение IndexConstants::InvalidID
429   Если (Entry.Weight < -SplitThreshold)
431     Объявляет — int EdgesToUpdate[4];
433     Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(Entry.EID);
434     Объявляет — const FIndex3i Tri0 = Mesh.GetTriangle(Edge.Tri[0]);
435     Объявляет — const FIndex3i Tri1 = Mesh.GetTriangle(Edge.Tri[1]);
437     Объявляет — const int SharedEdge0 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri0);
438     Объявляет — const int SharedEdge1 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri1);
440     Записывает в EdgesToUpdate[0] значение Mesh.GetTriEdge(Edge.Tri[0], (SharedEdge0+1)%3)
441     Записывает в EdgesToUpdate[1] значение Mesh.GetTriEdge(Edge.Tri[0], (SharedEdge0+2)%3)
442     Записывает в EdgesToUpdate[2] значение Mesh.GetTriEdge(Edge.Tri[1], (SharedEdge1+1)%3)
443     Записывает в EdgesToUpdate[3] значение Mesh.GetTriEdge(Edge.Tri[1], (SharedEdge1+2)%3)
446     Объявляет — FDynamicMesh3::FEdgeSplitInfo SplitInfo;
447     Объявляет — auto Result = Mesh.SplitEdge(Entry.EID, SplitInfo);
449     Если (Result == EMeshResult::Ok)
451       Если (bHasDisplacements)
453         Объявляет — const FVector3d SplitVertexDisplacement = DisplacementFunctor(SplitInfo.NewVertex);
454         Если (SplitInfo.NewVertex == Displacements.Num())
456           Вызывает Displacements.Add(SplitVertexDisplacement)
458         Иначе
460           Вызывает Displacements.SetNum(FMath::Max(Displacements.Num(), SplitInfo.NewVertex + 1))
461           Записывает в Displacements[SplitInfo.NewVertex] значение SplitVertexDisplacement
465       Записывает в HeapIndices[Entry.EID] значение IndexConstants::InvalidID
467       Цикл — for (int32 I=0; I<3; ++I)
469         Объявляет — const int32 EID = SplitInfo.NewEdges[I];
470         Вызывает HeapIndices.Add(IndexConstants::InvalidID)
473       Перебор — for (const int EID : EdgesToUpdate)
475         Вызывает check(EID < Mesh.MaxEdgeID())
477         Если (EID == IndexConstants::InvalidID || HeapIndices[EID] == IndexConstants::InvalidID)
479           Переходит к следующей итерации — continue;
482         Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID);
484         Если (Edge.Tri[1] != IndexConstants::InvalidID)
486           Вызывает Heap.Update(HeapIndices[EID], { -ComputeWeight(EID), EID })
```

<a id="sym-1434024"></a>

## UE::Geometry::SplitLongEdges::__anon562f14cd0202

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 316 · function

```
double UE::Geometry::SplitLongEdges::__anon562f14cd0202(const int32 EID)
```

Лямбда AST · строки 316–370

```
315 Захват лямбды — [&]
317 Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID);
319 Если (Edge.Tri[1] == IndexConstants::InvalidID)
321   Возвращает 0.
324 Объявляет — const FIndex3i Tri0 = Mesh.GetTriangle(Edge.Tri[0]);
325 Объявляет — const FIndex3i Tri1 = Mesh.GetTriangle(Edge.Tri[1]);
327 Объявляет — const int SharedEdge0 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri0);
328 Объявляет — const int SharedEdge1 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri1);
330 Объявляет — const int VID0 = Tri0[SharedEdge0];
331 Объявляет — const int VID1 = Tri1[SharedEdge1];
333 Вызывает check(VID1 == Tri0[(SharedEdge0+1)%3])
334 Вызывает check(VID0 == Tri1[(SharedEdge1+1)%3])
336 Объявляет — const int VIDA = Tri0[(SharedEdge0+2)%3];
337 Объявляет — const int VIDB = Tri1[(SharedEdge1+2)%3];
350 Объявляет — FVector3d V0 = Mesh.GetVertex(VID0);
351 Объявляет — FVector3d V1 = Mesh.GetVertex(VID1);
352 Объявляет — FVector3d VA = Mesh.GetVertex(VIDA);
353 Объявляет — FVector3d VB = Mesh.GetVertex(VIDB);
355 Если (bHasDisplacements)
357   Обновляет V0 операцией += с Displacements[VID0]
358   Обновляет V1 операцией += с Displacements[VID1]
359   Обновляет VA операцией += с Displacements[VIDA]
360   Обновляет VB операцией += с Displacements[VIDB]
363 Объявляет — double E01 = (V1 - V0).Length();
364 Объявляет — double E0A = (VA - V0).Length();
365 Объявляет — double E0B = (VB - V0).Length();
366 Объявляет — double E1A = (VA - V1).Length();
367 Объявляет — double E1B = (VB - V1).Length();
369 Возвращает E01 / FMath::Max(E0A + E1A, E0B + E1B)
```

<a id="sym-1434025"></a>

## UE::Geometry::SplitLongEdges::FEntry::operator <

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 378 · function

```
bool UE::Geometry::SplitLongEdges::FEntry::operator <(const FEntry & Other) const
```

Результат определяет оператор < для левого операнда Weight и правого операнда Other.Weight.

AST · строки 378–381

```
380 Возвращает Weight < Other.Weight
```

<a id="sym-1434026"></a>

## UE::Geometry::SplitLongEdges::FSwapPolicy::FSwapPolicy

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 387 · function

```
UE::Geometry::SplitLongEdges::FSwapPolicy::FSwapPolicy(TArray<int32> & InHeapIndices)
```

AST · строки 387–390

```
388 Инициализирует — : HeapIndices(InHeapIndices)
389 Пустое тело функции.
```

<a id="sym-1434027"></a>

## UE::Geometry::SplitLongEdges::FSwapPolicy::Swap

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 392 · function

```
void UE::Geometry::SplitLongEdges::FSwapPolicy::Swap(const int32 HeapIdxA,const int32 HeapIdxB,const FEntry & EntryA,const FEntry & EntryB)
```

AST · строки 392–398

```
394 Вызывает check(HeapIndices[EntryA.EID] == HeapIdxA)
395 Вызывает check(HeapIndices[EntryB.EID] == HeapIdxB)
397 Вызывает ::Swap(HeapIndices[EntryA.EID], HeapIndices[EntryB.EID])
```

<a id="sym-1434028"></a>

## UE::Geometry::IntrinsicDelaunayFlipEdge

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 502 · function

```
void UE::Geometry::IntrinsicDelaunayFlipEdge(FDynamicMesh3 & Mesh,TArray<FVector3d> & Displacements,FDisplaceFunc DisplacementFunctor,const double FlipAngleThreshold)
```

AST · строки 502–743

```
504 Вызывает check(Displacements.IsEmpty() || Displacements.Num() == Mesh.MaxVertexID())
506 Объявляет — const bool bHasDisplacements = !Displacements.IsEmpty();
508 Вызывает check(!bHasDisplacements || DisplacementFunctor)
510 Объявляет — const auto ComputeWeight = [&](const int32 EID) -> std::tuple<double, bool> { const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID); const FIndex3i Tri0 = Mesh.GetTriangle(Edge.Tri[0]); const FIndex3i Tri1 = Mesh.GetTriangle(Edge.Tri[1]); const int SharedEdge0 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri0); const int SharedEdge1 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri1); const int VID0 = Tri0[SharedEdge0]; const int VID1 = Tri1[SharedEdge1]; check(VID1 == Tri0[(SharedEdge0+1)%3]); check(VID0 == Tri1[(SharedEdge1+1)%3]); const int VIDA = Tri0[(SharedEdge0+2)%3]; const int VIDB = Tri1[(SharedEdge1+2)%3]; FVector3d V0 = Mesh.GetVertex(VID0); FVector3d V1 = Mesh.GetVertex(VID1); FVector3d VA = Mesh.GetVertex(VIDA); FVector3d VB = Mesh.GetVertex(VIDB); if (bHasDisplacements) { V0 += Displacements[VID0]; V1 += Displacements[VID1]; VA += Displacements[VIDA]; VB += Displacements[VIDB]; } const FVector3d EA0 = V0 - VA; const FVector3d EA1 = V1 - VA; const FVector3d EB0 = V0 - VB; const FVector3d EB1 = V1 - VB; const FVector3d E01 = V1 - V0; const double CotanA = Geometry::VectorUtil::VectorCot(EA0, EA1); const double CotanB = Geometry::VectorUtil::VectorCot(EB0, EB1); const double LaplacianWeight = 0.5 * (CotanA + CotanB); // unflipped FVector3d N0 = Normalized(EA1 ^ EA0); FVector3d N1 = Normalized(EB0 ^ EB1); FVector3d E = Normalized(E01); // flipped FVector3d N0f = Normalized(EA0 ^ EB0); FVector3d N1f = Normalized(EB1 ^ EA1); FVector3d Ef = Normalized(VA - VB); const double OrientedDihedral = Geometry::VectorUtil::OrientedDihedralAngle(N0 , N1 , E ); const double OrientedDihedralf = Geometry::VectorUtil::OrientedDihedralAngle(N0f, N1f, Ef); if (LaplacianWeight > 0.) { return { -LaplacianWeight, false }; } const bool bNeedsSplit = (FMath::Abs(OrientedDihedralf - OrientedDihedral) > FlipAngleThreshold); return { -LaplacianWeight, bNeedsSplit }; };
576 Операция — struct FEntry { double Weight; bool bNeedsSplit { false }; int32 EID; bool operator<(const FEntry& Other) const { return Weight < Other.Weight; } }
588 Операция — struct FSwapPolicy { FSwapPolicy(TArray<int32>& InHeapIndices) : HeapIndices(InHeapIndices) { } void Swap(const int32 HeapIdxA, const int32 HeapIdxB, const FEntry& EntryA, const FEntry& EntryB) { check(HeapIndices[EntryA.EID] == HeapIdxA); check(HeapIndices[EntryB.EID] == HeapIdxB); ::Swap(HeapIndices[EntryA.EID], HeapIndices[EntryB.EID]); } TArray<int32>& HeapIndices; }
606 Объявляет — TArray<int32> HeapIndices;
607 Объявляет — FSwapPolicy SwapPolicy(HeapIndices);
608 Объявляет — THeapWithTracking<FEntry, FSwapPolicy> Heap(SwapPolicy);
610 Перебор — for (int EID : Mesh.EdgeIndicesItr())
612   Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID);
613   Если (Edge.Tri[1] == IndexConstants::InvalidID)
615     Вызывает HeapIndices.Add(IndexConstants::InvalidID)
617   Иначе
619     Объявляет — double Weight;
620     Объявляет — bool bNeedsSplit;
621     Записывает в std::tie(Weight, bNeedsSplit) значение ComputeWeight(EID)
623     Если (Weight > 0)
625       Объявляет — const int32 Idx = Heap.Num();
626       Вызывает HeapIndices.Add(Idx)
627       Вызывает Heap.Add({ -Weight, bNeedsSplit, EID })
629     Иначе
631       Вызывает HeapIndices.Add(IndexConstants::InvalidID)
636 Вызывает check(HeapIndices.Num() == Mesh.MaxEdgeID())
638 Цикл с условием — while(!Heap.IsEmpty())
640   Объявляет — const FEntry Entry = Heap.Pop();
641   Записывает в HeapIndices[Entry.EID] значение IndexConstants::InvalidID
643   Если (Entry.Weight < 0.)
645     Объявляет — int EdgesToUpdate[4];
647     Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(Entry.EID);
648     Объявляет — const FIndex3i Tri0 = Mesh.GetTriangle(Edge.Tri[0]);
649     Объявляет — const FIndex3i Tri1 = Mesh.GetTriangle(Edge.Tri[1]);
651     Объявляет — const int SharedEdge0 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri0);
652     Объявляет — const int SharedEdge1 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri1);
654     Записывает в EdgesToUpdate[0] значение Mesh.GetTriEdge(Edge.Tri[0], (SharedEdge0+1)%3)
655     Записывает в EdgesToUpdate[1] значение Mesh.GetTriEdge(Edge.Tri[0], (SharedEdge0+2)%3)
656     Записывает в EdgesToUpdate[2] значение Mesh.GetTriEdge(Edge.Tri[1], (SharedEdge1+1)%3)
657     Записывает в EdgesToUpdate[3] значение Mesh.GetTriEdge(Edge.Tri[1], (SharedEdge1+2)%3)
660     Если (Entry.bNeedsSplit)
662       Объявляет — FDynamicMesh3::FEdgeSplitInfo SplitInfo;
663       Объявляет — EMeshResult Result = Mesh.SplitEdge(Entry.EID, SplitInfo);
665       Если (Result == EMeshResult::Ok)
667         Если (bHasDisplacements)
669           Объявляет — const FVector3d SplitVertexDisplacement = DisplacementFunctor(SplitInfo.NewVertex);
670           Если (SplitInfo.NewVertex == Displacements.Num())
672             Вызывает Displacements.Add(SplitVertexDisplacement)
674           Иначе
676             Вызывает Displacements.SetNum(FMath::Max(Displacements.Num(), SplitInfo.NewVertex+1))
677             Записывает в Displacements[SplitInfo.NewVertex] значение SplitVertexDisplacement
681         Записывает в HeapIndices[Entry.EID] значение IndexConstants::InvalidID
683         Цикл — for (int32 I = 0; I < 3; ++I)
685           Объявляет — const int32 EID = SplitInfo.NewEdges[I];
686           Вызывает HeapIndices.Add(IndexConstants::InvalidID)
689         Перебор — for (const int EID : EdgesToUpdate)
691           Вызывает check(EID < Mesh.MaxEdgeID())
693           Если (EID == IndexConstants::InvalidID || HeapIndices[EID] == IndexConstants::InvalidID)
695             Переходит к следующей итерации — continue;
698           Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID);
700           Если (Edge.Tri[1] != IndexConstants::InvalidID)
702             Объявляет — double Weight;
703             Объявляет — bool bNeedsSplit;
704             Записывает в std::tie(Weight, bNeedsSplit) значение ComputeWeight(EID)
706             Вызывает Heap.Update(HeapIndices[EID], { Weight, bNeedsSplit, EID })
711     Иначе
714       Объявляет — FDynamicMesh3::FEdgeFlipInfo EdgeFlipInfo;
715       Объявляет — const EMeshResult Result = Mesh.FlipEdge(Entry.EID, EdgeFlipInfo);
717       Если (Result == EMeshResult::Ok)
719         Перебор — for (const int EID : EdgesToUpdate)
721           Вызывает check(EID < Mesh.MaxEdgeID())
723           Если (HeapIndices[EID] == IndexConstants::InvalidID)
725             Переходит к следующей итерации — continue;
728           Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID);
730           Если (Edge.Tri[1] != IndexConstants::InvalidID)
732             Объявляет — double Weight;
733             Объявляет — bool bNeedsSplit;
734             Записывает в std::tie(Weight, bNeedsSplit) значение ComputeWeight(EID)
736             Вызывает Heap.Update(HeapIndices[EID], { Weight, bNeedsSplit, EID })
```

<a id="sym-1434029"></a>

## UE::Geometry::IntrinsicDelaunayFlipEdge::__anon562f14cd0302

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 511 · function

```
std::tuple<double,bool> UE::Geometry::IntrinsicDelaunayFlipEdge::__anon562f14cd0302(const int32 EID)
```

Лямбда AST · строки 511–574

```
510 Захват лямбды — [&]
512 Объявляет — const FDynamicMesh3::FEdge& Edge = Mesh.GetEdgeRef(EID);
514 Объявляет — const FIndex3i Tri0 = Mesh.GetTriangle(Edge.Tri[0]);
515 Объявляет — const FIndex3i Tri1 = Mesh.GetTriangle(Edge.Tri[1]);
517 Объявляет — const int SharedEdge0 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri0);
518 Объявляет — const int SharedEdge1 = IndexUtil::FindEdgeIndexInTri(Edge.Vert[0], Edge.Vert[1], Tri1);
520 Объявляет — const int VID0 = Tri0[SharedEdge0];
521 Объявляет — const int VID1 = Tri1[SharedEdge1];
523 Вызывает check(VID1 == Tri0[(SharedEdge0+1)%3])
524 Вызывает check(VID0 == Tri1[(SharedEdge1+1)%3])
526 Объявляет — const int VIDA = Tri0[(SharedEdge0+2)%3];
527 Объявляет — const int VIDB = Tri1[(SharedEdge1+2)%3];
529 Объявляет — FVector3d V0 = Mesh.GetVertex(VID0);
530 Объявляет — FVector3d V1 = Mesh.GetVertex(VID1);
531 Объявляет — FVector3d VA = Mesh.GetVertex(VIDA);
532 Объявляет — FVector3d VB = Mesh.GetVertex(VIDB);
534 Если (bHasDisplacements)
536   Обновляет V0 операцией += с Displacements[VID0]
537   Обновляет V1 операцией += с Displacements[VID1]
538   Обновляет VA операцией += с Displacements[VIDA]
539   Обновляет VB операцией += с Displacements[VIDB]
542 Объявляет — const FVector3d EA0 = V0 - VA;
543 Объявляет — const FVector3d EA1 = V1 - VA;
544 Объявляет — const FVector3d EB0 = V0 - VB;
545 Объявляет — const FVector3d EB1 = V1 - VB;
546 Объявляет — const FVector3d E01 = V1 - V0;
548 Объявляет — const double CotanA = Geometry::VectorUtil::VectorCot(EA0, EA1);
549 Объявляет — const double CotanB = Geometry::VectorUtil::VectorCot(EB0, EB1);
551 Объявляет — const double LaplacianWeight = 0.5 * (CotanA + CotanB);
554 Объявляет — FVector3d N0 = Normalized(EA1 ^ EA0);
555 Объявляет — FVector3d N1 = Normalized(EB0 ^ EB1);
556 Объявляет — FVector3d E = Normalized(E01);
559 Объявляет — FVector3d N0f = Normalized(EA0 ^ EB0);
560 Объявляет — FVector3d N1f = Normalized(EB1 ^ EA1);
561 Объявляет — FVector3d Ef = Normalized(VA - VB);
563 Объявляет — const double OrientedDihedral = Geometry::VectorUtil::OrientedDihedralAngle(N0 , N1 , E );
564 Объявляет — const double OrientedDihedralf = Geometry::VectorUtil::OrientedDihedralAngle(N0f, N1f, Ef);
566 Если (LaplacianWeight > 0.)
568   Возвращает { -LaplacianWeight, false }
571 Объявляет — const bool bNeedsSplit = (FMath::Abs(OrientedDihedralf - OrientedDihedral) > FlipAngleThreshold);
573 Возвращает { -LaplacianWeight, bNeedsSplit }
```

<a id="sym-1434030"></a>

## UE::Geometry::IntrinsicDelaunayFlipEdge::FEntry::operator <

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 582 · function

```
bool UE::Geometry::IntrinsicDelaunayFlipEdge::FEntry::operator <(const FEntry & Other) const
```

Результат определяет оператор < для левого операнда Weight и правого операнда Other.Weight.

AST · строки 582–585

```
584 Возвращает Weight < Other.Weight
```

<a id="sym-1434031"></a>

## UE::Geometry::IntrinsicDelaunayFlipEdge::FSwapPolicy::FSwapPolicy

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 590 · function

```
UE::Geometry::IntrinsicDelaunayFlipEdge::FSwapPolicy::FSwapPolicy(TArray<int32> & InHeapIndices)
```

AST · строки 590–593

```
591 Инициализирует — : HeapIndices(InHeapIndices)
592 Пустое тело функции.
```

<a id="sym-1434032"></a>

## UE::Geometry::IntrinsicDelaunayFlipEdge::FSwapPolicy::Swap

Source/Runtime/GeometryCore/Private/Tessellation/Regularization.cpp, строка 595 · function

```
void UE::Geometry::IntrinsicDelaunayFlipEdge::FSwapPolicy::Swap(const int32 HeapIdxA,const int32 HeapIdxB,const FEntry & EntryA,const FEntry & EntryB)
```

AST · строки 595–601

```
597 Вызывает check(HeapIndices[EntryA.EID] == HeapIdxA)
598 Вызывает check(HeapIndices[EntryB.EID] == HeapIdxB)
600 Вызывает ::Swap(HeapIndices[EntryA.EID], HeapIndices[EntryB.EID])
```

<a id="sym-1434033"></a>

## FAutoRTFMDynamicMesh3Test::RunTest

Source/Runtime/GeometryCore/Private/Tests/AutoRTFMDynamicMesh3Tests.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoRTFMDynamicMesh3Test,"AutoRTFM + FDynamicMesh3",EAutomationTestFlags::EngineFilter|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::CommandletContext)bool FAutoRTFMDynamicMesh3Test::RunTest(const FString & Parameters)
```

AST · строки 15–113

```
17 Если (!AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
19   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, TEXT("SKIPPED 'FAutoRTFMDynamicMesh3Test' test. AutoRTFM disabled.")))
20   Возвращает true
24 Объявляет — UE::Geometry::FGridBoxMeshGenerator Gen;
25 Записывает в Gen.Box значение UE::Geometry::FOrientedBox3d{ FVector3d{ 0,0,0 }, FVector3d{ 1.0,1.0,1.0 } }
26 Записывает в Gen.EdgeVertices значение UE::Geometry::FIndex3i{ 3, 3, 3 }
27 Объявляет — UE::Geometry::FDynamicMesh3 Mesh(&Gen.Generate());
29 Вызывает Mesh.SetShapeChangeStampEnabled(true)
30 Вызывает Mesh.SetTopologyChangeStampEnabled(true)
32 Объявляет — bool bSuccess = true;
33 Объявляет — uint32 StartingShapeChangeStamp = Mesh.GetShapeChangeStamp();
34 Объявляет — uint32 StartingTopologyChangeStamp = Mesh.GetTopologyChangeStamp();
35 Объявляет — constexpr int VertexID = 10;
38 Вызывает AutoRTFM::Transact([&] { Mesh.UpdateChangeStamps(true, false); check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp); check(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp); AutoRTFM::AbortTransaction(); })
46 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetShapeChangeStamp() == StartingShapeChangeStamp)
47 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp)
50 Вызывает AutoRTFM::Transact([&] { Mesh.UpdateChangeStamps(true, true); check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp); check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp); AutoRTFM::AbortTransaction(); })
58 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetShapeChangeStamp() == StartingShapeChangeStamp)
59 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp)
62 Вызывает AutoRTFM::Transact([&] { check(Mesh.RemoveVertex(VertexID, /*bPreserveManifold=*/ false) == UE::Geometry::EMeshResult::Ok); check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp); check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp); AutoRTFM::AbortTransaction(); })
70 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetShapeChangeStamp() == StartingShapeChangeStamp)
71 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp)
74 Вызывает AutoRTFM::Transact([&] { Mesh.UpdateChangeStamps(true, false); check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp); check(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp); })
81 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
82 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp)
85 Записывает в StartingShapeChangeStamp значение Mesh.GetShapeChangeStamp()
86 Записывает в StartingTopologyChangeStamp значение Mesh.GetTopologyChangeStamp()
88 Вызывает AutoRTFM::Transact([&] { Mesh.UpdateChangeStamps(true, true); check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp); check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp); })
95 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
96 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp)
99 Записывает в StartingShapeChangeStamp значение Mesh.GetShapeChangeStamp()
100 Записывает в StartingTopologyChangeStamp значение Mesh.GetTopologyChangeStamp()
102 Вызывает AutoRTFM::Transact([&] { check(Mesh.RemoveVertex(VertexID, /*bPreserveManifold=*/ false) == UE::Geometry::EMeshResult::Ok); check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp); check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp); })
109 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
110 Обновляет bSuccess операцией &= с TestTrueExpr(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp)
112 Возвращает bSuccess
```

<a id="sym-1434034"></a>

## FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030102

Source/Runtime/GeometryCore/Private/Tests/AutoRTFMDynamicMesh3Tests.cpp, строка 39 · function

```
FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030102
```

Лямбда AST · строки 39–44

```
38 Захват лямбды — [&]
40 Вызывает Mesh.UpdateChangeStamps(true, false)
41 Вызывает check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
42 Вызывает check(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp)
43 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1434035"></a>

## FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030202

Source/Runtime/GeometryCore/Private/Tests/AutoRTFMDynamicMesh3Tests.cpp, строка 51 · function

```
FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030202
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — [&]
52 Вызывает Mesh.UpdateChangeStamps(true, true)
53 Вызывает check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
54 Вызывает check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp)
55 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1434036"></a>

## FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030302

Source/Runtime/GeometryCore/Private/Tests/AutoRTFMDynamicMesh3Tests.cpp, строка 63 · function

```
FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030302
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [&]
64 Вызывает check(Mesh.RemoveVertex(VertexID, /*bPreserveManifold=*/ false) == UE::Geometry::EMeshResult::Ok)
65 Вызывает check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
66 Вызывает check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp)
67 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1434037"></a>

## FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030402

Source/Runtime/GeometryCore/Private/Tests/AutoRTFMDynamicMesh3Tests.cpp, строка 75 · function

```
FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030402
```

Лямбда AST · строки 75–79

```
74 Захват лямбды — [&]
76 Вызывает Mesh.UpdateChangeStamps(true, false)
77 Вызывает check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
78 Вызывает check(Mesh.GetTopologyChangeStamp() == StartingTopologyChangeStamp)
```

<a id="sym-1434038"></a>

## FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030502

Source/Runtime/GeometryCore/Private/Tests/AutoRTFMDynamicMesh3Tests.cpp, строка 89 · function

```
FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030502
```

Лямбда AST · строки 89–93

```
88 Захват лямбды — [&]
90 Вызывает Mesh.UpdateChangeStamps(true, true)
91 Вызывает check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
92 Вызывает check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp)
```

<a id="sym-1434039"></a>

## FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030602

Source/Runtime/GeometryCore/Private/Tests/AutoRTFMDynamicMesh3Tests.cpp, строка 103 · function

```
FAutoRTFMDynamicMesh3Test::RunTest::__anon4b012a030602
```

Лямбда AST · строки 103–107

```
102 Захват лямбды — [&]
104 Вызывает check(Mesh.RemoveVertex(VertexID, /*bPreserveManifold=*/ false) == UE::Geometry::EMeshResult::Ok)
105 Вызывает check(Mesh.GetShapeChangeStamp() > StartingShapeChangeStamp)
106 Вызывает check(Mesh.GetTopologyChangeStamp() > StartingTopologyChangeStamp)
```

<a id="sym-1434040"></a>

## UE::Geometry::LinearColors::SelectFColor

Source/Runtime/GeometryCore/Private/Util/ColorConstants.cpp, строка 5 · function

```
FColor UE::Geometry::LinearColors::SelectFColor(int32 Index)
```

Границы Ctags · строки 5–17

```
7 Объявляет — static const FColor ColorMap[] = { SpringGreen3b(), Plum3b(), Khaki3b(), PaleGreen3b(), LightSteelBlue3b(), Aquamarine3b(), Salmon3b(), Goldenrod3b(), LightSeaGreen3b(), IndianRed3b(), DarkSalmon3b(), Coral3b(), Burlywood3b(), GreenYellow3b(), Lavender3b(), MediumAquamarine3b(), Thistle3b(), Wheat3b(), LightSkyBlue3b(), LightPink3b(), MediumSpringGreen3b() };
16 Возвращает (Index <= 0) ? White3b() : ColorMap[(Index-1) % (7*3)]
```

<a id="sym-1434041"></a>

## FProgressCancel::StartWorkScope

Source/Runtime/GeometryCore/Private/Util/ProgressCancel.cpp, строка 7 · function

```
void FProgressCancel::StartWorkScope(FProgressData & SaveProgressFrameOut,float StepSize,const FText & Message)
```

AST · строки 7–21

```
9 Записывает в SaveProgressFrameOut значение Progress
10 Операция — Progress.ScopeDepth++
11 Объявляет — float SavedMax = Progress.CurrentMax;
12 Объявляет — float SavedRange = Progress.Range();
15 Записывает в Progress.CurrentMin значение FMathf::Min(ProgressFraction, SavedMax)
16 Записывает в Progress.CurrentMax значение FMathf::Min(ProgressFraction + SavedRange * StepSize, SavedMax)
17 Если (!Message.IsEmpty())
19   Вызывает SetProgressMessage(Message)
```

<a id="sym-1434042"></a>

## FProgressCancel::EndWorkScope

Source/Runtime/GeometryCore/Private/Util/ProgressCancel.cpp, строка 23 · function

```
void FProgressCancel::EndWorkScope(const FProgressData & SavedProgressFrame)
```

AST · строки 23–45

```
25 Если (!ensureMsgf(Progress.ScopeDepth == SavedProgressFrame.ScopeDepth + 1, TEXT("ScopeDepth (%d) not 1 less than saved ScopeDepth (%d): Likely incorrect use of FProgressScope"), Progress.ScopeDepth, SavedProgressFrame.ScopeDepth))
29   Если (SavedProgressFrame.ScopeDepth + 1 > Progress.ScopeDepth || Progress.CurrentMax > SavedProgressFrame.CurrentMax)
31     Завершает вызов без значения
35 Записывает в ProgressFraction значение Progress.CurrentMax
37 Объявляет — bool bWasEmpty = Progress.Message.IsEmpty();
38 Записывает в Progress значение SavedProgressFrame
39 Если (!bWasEmpty || !Progress.Message.IsEmpty())
41   Объявляет — FScopeLock MessageLock(&MessageCS);
42   Записывает в ProgressMessage значение Progress.Message
```

<a id="sym-1434043"></a>

## FProgressCancel::FProgressScope::FProgressScope

Source/Runtime/GeometryCore/Private/Util/ProgressCancel.cpp, строка 47 · function

```
FProgressCancel::FProgressScope::FProgressScope(FProgressCancel * ProgressCancel,float ProgressAmount,const FText & Message)
```

Границы Ctags · строки 47–53

```
49 Если (ProgressCancel)
51   Вызывает ProgressCancel->StartWorkScope(SavedProgressData, ProgressAmount, Message)
```

<a id="sym-1434044"></a>

## FProgressCancel::CreateScopeTo

Source/Runtime/GeometryCore/Private/Util/ProgressCancel.cpp, строка 55 · function

```
FProgressCancel::FProgressScope FProgressCancel::CreateScopeTo(FProgressCancel * ProgressCancel,float ProgressTo,const FText & Message)
```

AST · строки 55–69

```
57 Если (ProgressCancel)
59   Объявляет — float Range = ProgressCancel->Progress.Range();
60   Объявляет — float ProgressBy = 0;
61   Если (Range > 0)
63     Объявляет — float TargetProgress = FMathf::Max(ProgressCancel->ProgressFraction, ProgressCancel->Progress.CurrentMin + Range * ProgressTo);
64     Записывает в ProgressBy значение (TargetProgress - ProgressCancel->ProgressFraction) / Range
66   Возвращает FProgressScope(ProgressCancel, ProgressBy, Message)
68 Возвращает FProgressScope()
```

<a id="sym-1434045"></a>

## FProgressCancel::FProgressScope::Done

Source/Runtime/GeometryCore/Private/Util/ProgressCancel.cpp, строка 73 · function

```
void FProgressCancel::FProgressScope::Done()
```

Границы Ctags · строки 73–80

```
75 Если (ensure(!bEnded) && ProgressCancel)
77   Вызывает ProgressCancel->EndWorkScope(SavedProgressData)
79 Записывает в bEnded значение true
```

<a id="sym-1434046"></a>

## RevolveUtil::GenerateSweepCurve

Source/Runtime/GeometryCore/Private/Util/RevolveUtil.cpp, строка 7 · function

```
void RevolveUtil::GenerateSweepCurve(const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,double DegreesOffset,double DegreesPerStep,double DownAxisOffset,int TotalNumFrames,TArray<FFrame3d> & SweepCurveOut)
```

AST · строки 7–22

```
13 Объявляет — FVector3d WorldOriginWrtAxisOrigin = -RevolutionAxisOrigin;
14 Цикл — for (int i = 0; i < TotalNumFrames; ++i)
17   Объявляет — FQuaterniond Rotation(RevolutionAxisDirection, DegreesOffset + DegreesPerStep * i, true);
18   Объявляет — FVector3d NewOrigin = Rotation * (WorldOriginWrtAxisOrigin + i * DownAxisOffset * RevolutionAxisDirection) + RevolutionAxisOrigin;
19   Объявляет — FFrame3d NewFrame(NewOrigin, Rotation);
20   Вызывает SweepCurveOut.Add(NewFrame)
```

<a id="sym-1434047"></a>

## RevolveUtil::WeldPointsOnAxis

Source/Runtime/GeometryCore/Private/Util/RevolveUtil.cpp, строка 24 · function

```
void RevolveUtil::WeldPointsOnAxis(TArray<FVector3d> & ProfileCurve,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,double Tolerance,TSet<int32> & ProfileVerticesToWeldOut)
```

AST · строки 24–41

```
27 Объявляет — double ToleranceSquared = Tolerance * Tolerance;
28 Цикл — for (int32 ProfileIndex = 0; ProfileIndex < ProfileCurve.Num(); ++ProfileIndex)
30   Объявляет — FVector3d VectorToPoint = ProfileCurve[ProfileIndex] - RevolutionAxisOrigin;
31   Объявляет — FVector3d VectorProjectedToAxis = RevolutionAxisDirection.Dot(VectorToPoint) * RevolutionAxisDirection;
33   Объявляет — double dist = DistanceSquared(VectorToPoint, VectorProjectedToAxis);
34   Если (dist < ToleranceSquared)
37     Записывает в ProfileCurve[ProfileIndex] значение VectorProjectedToAxis + RevolutionAxisOrigin
38     Вызывает ProfileVerticesToWeldOut.Add(ProfileIndex)
```

<a id="sym-1434048"></a>

## RevolveUtil::ProfileIsCCWRelativeRevolve

Source/Runtime/GeometryCore/Private/Util/RevolveUtil.cpp, строка 43 · function

```
bool RevolveUtil::ProfileIsCCWRelativeRevolve(TArray<FVector3d> & ProfileCurve,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,bool bProfileCurveIsClosed)
```

AST · строки 43–106

```
46 Если (ProfileCurve.Num() < 2)
48   Возвращает true
61 Объявляет — double MinAlongAxis = (ProfileCurve[0] - RevolutionAxisOrigin).Dot(RevolutionAxisDirection);
62 Объявляет — int32 MinAlongAxisIndex = 0;
63 Цикл — for (int32 ProfileIndex = 1; ProfileIndex < ProfileCurve.Num(); ++ProfileIndex)
65   Объявляет — double AlongAxis = (ProfileCurve[ProfileIndex] - RevolutionAxisOrigin).Dot(RevolutionAxisDirection);
66   Если (AlongAxis < MinAlongAxis)
68     Записывает в MinAlongAxis значение AlongAxis
69     Записывает в MinAlongAxisIndex значение ProfileIndex
75 Если (!bProfileCurveIsClosed)
77   Если (MinAlongAxisIndex == 0)
79     Возвращает false
81   Иначе
81     Если (MinAlongAxisIndex == ProfileCurve.Num() - 1)
83       Возвращает true
90 Объявляет — double PointDistance = Distance( (ProfileCurve[MinAlongAxisIndex] - RevolutionAxisOrigin), (MinAlongAxis * RevolutionAxisDirection) );
91 Объявляет — FVector2d Point(PointDistance, MinAlongAxis);
93 Объявляет — int32 PreviousIndex = (MinAlongAxisIndex + ProfileCurve.Num() - 1) % ProfileCurve.Num();
94 Объявляет — FVector3d PreviousWrtAxis = ProfileCurve[PreviousIndex] - RevolutionAxisOrigin;
95 Объявляет — double PreviousAlongAxis = PreviousWrtAxis.Dot(RevolutionAxisDirection);
96 Объявляет — double PreviousDistance = Distance(PreviousWrtAxis, PreviousAlongAxis * RevolutionAxisDirection);
97 Объявляет — FVector2d Previous(PreviousDistance, PreviousAlongAxis);
99 Объявляет — int32 NextIndex = (MinAlongAxisIndex + 1) % ProfileCurve.Num();
100 Объявляет — FVector3d NextWrtAxis = ProfileCurve[NextIndex] - RevolutionAxisOrigin;
101 Объявляет — double NextAlongAxis = NextWrtAxis.Dot(RevolutionAxisDirection);
102 Объявляет — double NextDistance = Distance(NextWrtAxis, NextAlongAxis * RevolutionAxisDirection);
103 Объявляет — FVector2d Next(NextDistance, NextAlongAxis);
105 Возвращает DotPerp((Previous - Point), (Next - Point)) > 0
```

<a id="sym-1434049"></a>

## RevolveUtil::MakeProfileCurveMidpointOfFirstStep

Source/Runtime/GeometryCore/Private/Util/RevolveUtil.cpp, строка 108 · function

```
void RevolveUtil::MakeProfileCurveMidpointOfFirstStep(TArray<FVector3d> & ProfileCurve,double DegreesPerStep,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection)
```

AST · строки 108–120

```
111 Объявляет — double AdjustmentScale = tan(TMathUtil<double>::DegToRad * DegreesPerStep / 2);
112 Перебор — for (FVector3d& Point : ProfileCurve)
114   Объявляет — FVector3d PointWrtAxisOrigin = Point - RevolutionAxisOrigin;
115   Объявляет — FVector3d AdjustmentDirection = -Normalized(RevolutionAxisDirection.Cross(PointWrtAxisOrigin));
116   Объявляет — double DistToAxis = Distance(PointWrtAxisOrigin, PointWrtAxisOrigin.Dot(RevolutionAxisDirection)*RevolutionAxisDirection);
118   Обновляет Point операцией += с AdjustmentScale * DistToAxis * AdjustmentDirection
```

<a id="sym-1434050"></a>

## FSmallListSet::Resize

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 9 · function

```
void FSmallListSet::Resize(int32 NewSize)
```

AST · строки 9–20

```
11 Объявляет — int32 CurSize = (int32)ListHeads.GetLength();
12 Если (NewSize > CurSize)
14   Вызывает ListHeads.Resize(NewSize)
15   Цикл — for (int32 k = CurSize; k < NewSize; ++k)
17     Записывает в ListHeads[k] значение NullValue
```

<a id="sym-1434051"></a>

## FSmallListSet::ResizeAndAllocateBlocks

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 22 · function

```
void FSmallListSet::ResizeAndAllocateBlocks(int32 NewSize)
```

AST · строки 22–42

```
24 Вызывает Reset()
25 Вызывает Resize(NewSize)
26 Вызывает ListBlocks.Resize(NewSize * (BLOCK_LIST_OFFSET+1))
27 Цикл — for (int32 i(0); i<NewSize; ++i)
29   Объявляет — int32 ListHead = i * (BLOCK_LIST_OFFSET+1);
30   Записывает в ListHeads[i] значение ListHead
31   Записывает в ListBlocks[ListHead] значение 0
32   Записывает в ListBlocks[ListHead + BLOCK_LIST_OFFSET] значение NullValue
35 Цикл — for (int32 i(0); i < NewSize; ++i)
37   Вызывает checkSlow(ListBlocks[ListHeads[i]] == 0)
38   Вызывает checkSlow(ListBlocks[ListHeads[i] + BLOCK_LIST_OFFSET] == NullValue)
41 Записывает в AllocatedCount значение NewSize
```

<a id="sym-1434052"></a>

## FSmallListSet::AllocateAt

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 44 · function

```
void FSmallListSet::AllocateAt(int32 ListIndex)
```

AST · строки 44–62

```
46 Вызывает checkSlow(ListIndex >= 0)
47 Если (ListIndex >= (int)ListHeads.GetLength())
49   Объявляет — int32 j = (int32)ListHeads.GetLength();
50   Вызывает ListHeads.InsertAt(NullValue, ListIndex)
52   Цикл с условием — while (j < ListIndex)
54     Записывает в ListHeads[j] значение NullValue
55     Операция — j++
58 Иначе
60   Вызывает checkf(ListHeads[ListIndex] == NullValue, TEXT("FSmallListSet: list at %d is not empty!"), ListIndex)
```

<a id="sym-1434053"></a>

## FSmallListSet::Compact

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 64 · function

```
void FSmallListSet::Compact(int32 MaxListIndex)
```

AST · строки 64–119

```
66 Вызывает checkSlow(MaxListIndex >= 0)
67 Объявляет — int32 CurSize = (int32)ListHeads.GetLength();
68 Если (MaxListIndex < CurSize)
71   Вызывает ListHeads.Resize(MaxListIndex)
74 Записывает в AllocatedCount значение 0
75 Объявляет — TDynamicVector<int32> NewBlocks{};
76 Объявляет — TDynamicVector<int32> NewLinkedListElements{};
77 Цикл — for (int32 Idx = 0, Num = (int32)ListHeads.GetLength(), CurBlockIdx = 0; Idx < Num; ++Idx, CurBlockIdx += BLOCK_LIST_OFFSET + 1)
79   Объявляет — int32 OrigHead = ListHeads[Idx];
80   Если (OrigHead == NullValue)
82     Переходит к следующей итерации — continue;
84   Операция — AllocatedCount++
85   Записывает в ListHeads[Idx] значение CurBlockIdx
86   Вызывает NewBlocks.InsertAt(NullValue, CurBlockIdx + BLOCK_LIST_OFFSET)
87   Цикл — for (int32 SubIdx = 0; SubIdx < BLOCK_LIST_OFFSET; ++SubIdx)
89     Записывает в NewBlocks[CurBlockIdx + SubIdx] значение ListBlocks[OrigHead + SubIdx]
92   Объявляет — int32 OrigLinkStart = ListBlocks[OrigHead + BLOCK_LIST_OFFSET];
93   Если (OrigLinkStart == NullValue)
95     Записывает в NewBlocks[CurBlockIdx + BLOCK_LIST_OFFSET] значение NullValue
97   Иначе
99     Объявляет — int32 CurPtr = OrigLinkStart;
100     Записывает в NewBlocks[CurBlockIdx + BLOCK_LIST_OFFSET] значение NewLinkedListElements.GetLength()
101     Цикл с условием — while (true)
103       Вызывает NewLinkedListElements.Add(LinkedListElements[CurPtr])
104       Записывает в CurPtr значение LinkedListElements[CurPtr + 1]
105       Если (CurPtr == NullValue)
107         Выходит из ближайшего цикла или switch — break;
109       Вызывает NewLinkedListElements.Add(NewLinkedListElements.GetLength() + 1)
111     Вызывает NewLinkedListElements.Add(NullValue)
115 Записывает в ListBlocks значение MoveTemp(NewBlocks)
116 Записывает в LinkedListElements значение MoveTemp(NewLinkedListElements)
117 Записывает в FreeHeadIndex значение NullValue
118 Вызывает FreeBlocks.Clear()
```

<a id="sym-1434054"></a>

## FSmallListSet::AppendWithElementOffset

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 122 · function

```
void FSmallListSet::AppendWithElementOffset(const FSmallListSet & Other,int32 ElementOffset)
```

AST · строки 122–192

```
124 Объявляет — int32 OrigListBlocksNum = ListBlocks.Num();
125 Объявляет — int32 OrigListHeadsNum = ListHeads.Num();
126 Объявляет — int32 OrigLinkedListElementsNum = LinkedListElements.Num();
127 Объявляет — int32 OrigFreeHeadIndex = FreeHeadIndex;
130 Вызывает ListHeads.Add(Other.ListHeads)
131 Цикл — for (int32 Idx = OrigListHeadsNum, N = ListHeads.Num(); Idx < N; ++Idx)
134   Если (ListHeads[Idx] != NullValue)
136     Обновляет ListHeads[Idx] операцией += с (int32)OrigListBlocksNum
141 Вызывает LinkedListElements.Add(Other.LinkedListElements)
142 Цикл — for (int32 Idx = OrigLinkedListElementsNum, N = LinkedListElements.Num(); Idx < N; Idx += 2)
145   Обновляет LinkedListElements[Idx] операцией += с ElementOffset
147   Объявляет — int32& Link = LinkedListElements[Idx + 1];
148   Если (Link != NullValue)
150     Обновляет Link операцией += с OrigLinkedListElementsNum
155 Вызывает ListBlocks.Add(Other.ListBlocks)
156 Цикл — for (int32 Idx = OrigListBlocksNum, N = ListBlocks.Num(); Idx < N; Idx += BLOCKSIZE + 2)
158   Объявляет — int32 BlockNumEls = ListBlocks[Idx];
159   Цикл — for (int32 SubIdx = 0, SubIdxNum = FMath::Min(BLOCKSIZE, BlockNumEls); SubIdx < SubIdxNum; ++SubIdx)
161     Обновляет ListBlocks[Idx + 1 + SubIdx] операцией += с ElementOffset
163   Если (ListBlocks[Idx + BLOCKSIZE + 1] != NullValue)
165     Обновляет ListBlocks[Idx + BLOCKSIZE + 1] операцией += с OrigLinkedListElementsNum
170 Если (Other.FreeHeadIndex != NullValue)
172   Записывает в FreeHeadIndex значение Other.FreeHeadIndex + OrigLinkedListElementsNum
174   Если (OrigFreeHeadIndex != NullValue)
176     Объявляет — int32 WalkListIndex = FreeHeadIndex;
177     Цикл с условием — while (true)
179       Объявляет — int32 NextIndex = LinkedListElements[WalkListIndex + 1];
180       Если (NextIndex == NullValue)
182         Выходит из ближайшего цикла или switch — break;
184       Записывает в WalkListIndex значение NextIndex
186     Вызывает checkSlow(LinkedListElements[WalkListIndex + 1] == NullValue)
187     Записывает в LinkedListElements[WalkListIndex + 1] значение OrigFreeHeadIndex
191 Обновляет AllocatedCount операцией += с Other.AllocatedCount
```

<a id="sym-1434055"></a>

## FSmallListSet::Insert

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 195 · function

```
void FSmallListSet::Insert(int32 ListIndex,int32 Value)
```

AST · строки 195–237

```
197 Вызывает checkSlow(0 <= ListIndex && ListIndex < ListHeads.Num())
198 Объявляет — int32 block_ptr = ListHeads[ListIndex];
199 Если (block_ptr == NullValue)
201   Записывает в block_ptr значение AllocateBlock()
202   Записывает в ListBlocks[block_ptr] значение 0
203   Записывает в ListHeads[ListIndex] значение block_ptr
206 Объявляет — int32 N = ListBlocks[block_ptr];
207 Если (N < BLOCKSIZE)
209   Записывает в ListBlocks[block_ptr + N + 1] значение Value
211 Иначе
214   Объявляет — int32 cur_head = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
216   Если (FreeHeadIndex == NullValue)
219     Объявляет — int32 new_ptr = (int32)LinkedListElements.GetLength();
220     Вызывает LinkedListElements.Add(Value)
221     Вызывает LinkedListElements.Add(cur_head)
222     Записывает в ListBlocks[block_ptr + BLOCK_LIST_OFFSET] значение new_ptr
224   Иначе
227     Объявляет — int32 free_ptr = FreeHeadIndex;
228     Записывает в FreeHeadIndex значение LinkedListElements[free_ptr + 1]
229     Записывает в LinkedListElements[free_ptr] значение Value
230     Записывает в LinkedListElements[free_ptr + 1] значение cur_head
231     Записывает в ListBlocks[block_ptr + BLOCK_LIST_OFFSET] значение free_ptr
236 Обновляет ListBlocks[block_ptr] операцией += с 1
```

<a id="sym-1434056"></a>

## FSmallListSet::Remove

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 242 · function

```
bool FSmallListSet::Remove(int32 ListIndex,int32 Value)
```

AST · строки 242–288

```
244 Вызывает checkSlow(ListIndex >= 0)
245 Объявляет — int32 block_ptr = ListHeads[ListIndex];
246 Объявляет — int32 N = ListBlocks[block_ptr];
249 Объявляет — int32 iEnd = block_ptr + FMath::Min(N, BLOCKSIZE);
250 Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
253   Если (ListBlocks[i] == Value)
257     Цикл — for (int32 j = i + 1; j <= iEnd; ++j) // shift left
259       Записывает в ListBlocks[j - 1] значение ListBlocks[j]
263     Если (N > BLOCKSIZE)
265       Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
266       Записывает в ListBlocks[block_ptr + BLOCK_LIST_OFFSET] значение LinkedListElements[cur_ptr + 1]
267       Записывает в ListBlocks[iEnd] значение LinkedListElements[cur_ptr]
268       Вызывает AddFreeLink(cur_ptr)
271     Обновляет ListBlocks[block_ptr] операцией -= с 1
272     Возвращает true
278 Если (N > BLOCKSIZE)
280   Если (RemoveFromLinkedList(block_ptr, Value))
282     Обновляет ListBlocks[block_ptr] операцией -= с 1
283     Возвращает true
287 Возвращает false
```

<a id="sym-1434057"></a>

## FSmallListSet::Move

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 293 · function

```
void FSmallListSet::Move(int32 FromIndex,int32 ToIndex)
```

AST · строки 293–300

```
295 Вызывает checkSlow(FromIndex >= 0)
296 Вызывает checkSlow(ToIndex >= 0)
297 Вызывает checkSlow(ListHeads[ToIndex] == NullValue)
298 Записывает в ListHeads[ToIndex] значение ListHeads[FromIndex]
299 Записывает в ListHeads[FromIndex] значение NullValue
```

<a id="sym-1434058"></a>

## FSmallListSet::Clear

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 305 · function

```
void FSmallListSet::Clear(int32 ListIndex)
```

AST · строки 305–331

```
307 Вызывает checkSlow(ListIndex >= 0)
308 Объявляет — int32 block_ptr = ListHeads[ListIndex];
309 Если (block_ptr != NullValue)
311   Объявляет — int32 N = ListBlocks[block_ptr];
314   Если (N > BLOCKSIZE)
316     Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
317     Цикл с условием — while (cur_ptr != NullValue)
319       Объявляет — int32 free_ptr = cur_ptr;
320       Записывает в cur_ptr значение LinkedListElements[cur_ptr + 1]
321       Вызывает AddFreeLink(free_ptr)
323     Записывает в ListBlocks[block_ptr + BLOCK_LIST_OFFSET] значение NullValue
327   Записывает в ListBlocks[block_ptr] значение 0
328   Вызывает FreeBlocks.Add(block_ptr)
329   Записывает в ListHeads[ListIndex] значение NullValue
```

<a id="sym-1434059"></a>

## FSmallListSet::Contains

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 336 · function

```
bool FSmallListSet::Contains(int32 ListIndex,int32 Value) const
```

AST · строки 336–377

```
338 Вызывает checkSlow(ListIndex >= 0)
339 Объявляет — int32 block_ptr = ListHeads[ListIndex];
340 Если (block_ptr != NullValue)
342   Объявляет — int32 N = ListBlocks[block_ptr];
343   Если (N < BLOCKSIZE)
345     Объявляет — int32 iEnd = block_ptr + N;
346     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
348       Если (ListBlocks[i] == Value)
350         Возвращает true
354   Иначе
357     Объявляет — int32 iEnd = block_ptr + BLOCKSIZE;
358     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
360       Если (ListBlocks[i] == Value)
362         Возвращает true
365     Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
366     Цикл с условием — while (cur_ptr != NullValue)
368       Если (LinkedListElements[cur_ptr] == Value)
370         Возвращает true
372       Записывает в cur_ptr значение LinkedListElements[cur_ptr + 1]
376 Возвращает false
```

<a id="sym-1434060"></a>

## FSmallListSet::EnumerateEarlyOut

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 398 · function

```
bool FSmallListSet::EnumerateEarlyOut(int32 ListIndex,TFunctionRef<bool (int32)> ApplyFunc) const
```

AST · строки 398–438

```
400 Объявляет — int32 block_ptr = ListHeads[ListIndex];
401 Если (block_ptr != NullValue)
403   Объявляет — int32 N = ListBlocks[block_ptr];
404   Если (N < BLOCKSIZE)
406     Объявляет — int32 iEnd = block_ptr + N;
407     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
409       Если (!ApplyFunc(ListBlocks[i]))
411         Возвращает false
415   Иначе
418     Объявляет — int32 iEnd = block_ptr + BLOCKSIZE;
419     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
421       Если (!ApplyFunc(ListBlocks[i]))
423         Возвращает false
426     Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
427     Цикл с условием — while (cur_ptr != NullValue)
429       Если (!ApplyFunc(LinkedListElements[cur_ptr]))
431         Возвращает false
433       Записывает в cur_ptr значение LinkedListElements[cur_ptr + 1]
437 Возвращает true
```

<a id="sym-1434061"></a>

## FSmallListSet::AllocateBlock

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 441 · function

```
int32 FSmallListSet::AllocateBlock()
```

AST · строки 441–455

```
443 Объявляет — int32 nfree = (int32)FreeBlocks.GetLength();
444 Если (nfree > 0)
446   Объявляет — int32 ptr = FreeBlocks[nfree - 1];
447   Вызывает FreeBlocks.PopBack()
448   Возвращает ptr
450 Объявляет — int32 nsize = (int32)ListBlocks.GetLength();
451 Вызывает ListBlocks.InsertAt(NullValue, nsize + BLOCK_LIST_OFFSET)
452 Записывает в ListBlocks[nsize] значение 0
453 Операция — AllocatedCount++
454 Возвращает nsize
```

<a id="sym-1434062"></a>

## FSmallListSet::RemoveFromLinkedList

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 459 · function

```
bool FSmallListSet::RemoveFromLinkedList(int32 block_ptr,int32 val)
```

AST · строки 459–483

```
461 Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
462 Объявляет — int32 prev_ptr = NullValue;
463 Цикл с условием — while (cur_ptr != NullValue)
465   Если (LinkedListElements[cur_ptr] == val)
467     Объявляет — int32 next_ptr = LinkedListElements[cur_ptr + 1];
468     Если (prev_ptr == NullValue)
470       Записывает в ListBlocks[block_ptr + BLOCK_LIST_OFFSET] значение next_ptr
472     Иначе
474       Записывает в LinkedListElements[prev_ptr + 1] значение next_ptr
476     Вызывает AddFreeLink(cur_ptr)
477     Возвращает true
479   Записывает в prev_ptr значение cur_ptr
480   Записывает в cur_ptr значение LinkedListElements[cur_ptr + 1]
482 Возвращает false
```

<a id="sym-1434063"></a>

## FSmallListSet::Serialize

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 485 · function

```
void FSmallListSet::Serialize(FArchive & Ar,bool bCompactData,bool bUseCompression)
```

AST · строки 485–619

```
487 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
488 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::DynamicMeshCompactedSerialization)
490   Операция — Ar << ListHeads
491   Операция — Ar << ListBlocks
492   Операция — Ar << FreeBlocks
493   Операция — Ar << AllocatedCount
494   Операция — Ar << LinkedListElements
495   Операция — Ar << FreeHeadIndex
497 Иначе
499   Операция — Ar << bCompactData
500   Операция — Ar << bUseCompression
502   Объявляет — auto SerializeVector = [](FArchive& Ar, auto& Vector, bool bUseCompression) { if (bUseCompression) { Vector.template Serialize<true, true>(Ar); } else { Vector.template Serialize<true, false>(Ar); } };
516   Если (bCompactData || bUseCompression)
525     Объявляет — TDynamicVector<int32> Buffer;
527     Если (Ar.IsLoading())
529       Вызывает Reset()
531       Вызывает SerializeVector(Ar, Buffer, bUseCompression)
534       Объявляет — const size_t BufferNum = Buffer.Num();
535       Объявляет — auto GetBufferValue = [&Buffer, &BufferNum](const size_t Index) -> int32 { return Index < BufferNum ? Buffer[Index] : 0; };
540       Объявляет — size_t BufferIndex = 0;
541       Объявляет — const int32 ListCount = GetBufferValue(BufferIndex++);
542       Вызывает Resize(ListCount)
544       Цикл — for (int32 ListIndex = 0; ListIndex < ListCount; ++ListIndex)
546         Объявляет — const int32 ListValueCount = GetBufferValue(BufferIndex++);
547         Если (ListValueCount > 0)
549           Вызывает AllocateAt(ListIndex)
552           Объявляет — const int32 ListValueCountInBlock = FMath::Min(BLOCKSIZE, ListValueCount);
553           Цикл — for (int32 ListValueIndex = 0; ListValueIndex < ListValueCountInBlock; ++ListValueIndex)
555             Вызывает Insert(ListIndex, GetBufferValue(BufferIndex + ListValueIndex))
560           Цикл — for (int32 ListValueIndex = ListValueCount - 1; ListValueIndex >= BLOCKSIZE; --ListValueIndex)
562             Вызывает Insert(ListIndex, GetBufferValue(BufferIndex + ListValueIndex))
565           Обновляет BufferIndex операцией += с ListValueCount
569       Если (BufferIndex > BufferNum)
571         Вызывает UE_LOGF(LogGeometry, Warning, "Encountered corrupted data when deserializing FSMallListSet; tried to read %llu values from buffer with %llu elements.", BufferIndex - 1, BufferNum)
574         Вызывает Ar.SetError()
577     Иначе
579       Объявляет — const int32 ListCount = ListHeads.Num();
580       Объявляет — size_t BufferSize = 0;
581       Объявляет — size_t BufferIndex = 0;
584       Вызывает Buffer.Resize(++BufferSize)
585       Записывает в Buffer[BufferIndex++] значение ListCount
587       Цикл — for (int32 ListIndex = 0; ListIndex < ListCount; ++ListIndex)
589         Объявляет — const int32 ListValueCount = GetCount(ListIndex);
592         Вызывает Buffer.Resize(BufferSize += 1 + ListValueCount)
593         Записывает в Buffer[BufferIndex++] значение ListValueCount
595         Если (ListValueCount > 0)
598           Перебор — for (const int32 Value : Values(ListIndex))
600             Записывает в Buffer[BufferIndex++] значение Value
605       Вызывает SerializeVector(Ar, Buffer, bUseCompression)
608   Иначе
611     Вызывает SerializeVector(Ar, ListHeads, false)
612     Вызывает SerializeVector(Ar, ListBlocks, false)
613     Вызывает SerializeVector(Ar, FreeBlocks, false)
614     Вызывает SerializeVector(Ar, LinkedListElements, false)
615     Операция — Ar << AllocatedCount
616     Операция — Ar << FreeHeadIndex
```

<a id="sym-1434064"></a>

## FSmallListSet::Serialize::__anonfa776ea50102

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 503 · function

```
FSmallListSet::Serialize::__anonfa776ea50102(FArchive& Ar, auto& Vector, bool bUseCompression)
```

Лямбда AST · строки 503–512

```
502 Захват лямбды — []
504 Если (bUseCompression)
506   Вызывает Vector.template Serialize<true, true>(Ar)
508 Иначе
510   Вызывает Vector.template Serialize<true, false>(Ar)
```

<a id="sym-1434065"></a>

## FSmallListSet::Serialize::__anonfa776ea50202

Source/Runtime/GeometryCore/Private/Util/SmallListSet.cpp, строка 536 · function

```
int32 FSmallListSet::Serialize::__anonfa776ea50202(const size_t Index)
```

Лямбда AST · строки 536–538

```
535 Захват лямбды — [&Buffer, &BufferNum]
537 Возвращает Index < BufferNum ? Buffer[Index] : 0
```

<a id="sym-1434066"></a>

## FUniqueIndexSet::~FUniqueIndexSet

Source/Runtime/GeometryCore/Private/Util/UniqueIndexSet.cpp, строка 7 · function

```
FUniqueIndexSet::~FUniqueIndexSet()
```

AST · строки 7–13

```
9 Если (Bits != nullptr)
11   Операция — delete[] Bits
```

<a id="sym-1434067"></a>

## UE::Geometry::ParallelTransformReduce

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 17 · function

```
T UE::Geometry::ParallelTransformReduce(IntType Num,const T & Init,TransformFuncT Transform,ReduceFuncT Reduce,int64 InNumTasks)
```

AST · строки 17–52

```
23 Вызывает check(InNumTasks > 0)
25 Объявляет — const int32 NumTasks = (int32) FMath::Min(InNumTasks, MAX_int32);
27 Объявляет — const IntType NumPerTask = (IntType)FMathf::Ceil((float)Num / (float)NumTasks);
29 Объявляет — TArray<T> PerTaskResults;
30 Вызывает PerTaskResults.SetNum(NumTasks)
32 Вызывает ParallelFor(NumTasks, [&](int32 TaskIndex) { T LocalResult{ Init }; IntType End = FMath::Min((TaskIndex + 1) * NumPerTask, Num); for (IntType Index = TaskIndex * NumPerTask; Index < End; ++Index) { T Transformed{ Transform(Index) }; LocalResult = Reduce(Transformed, LocalResult); } PerTaskResults[TaskIndex] = LocalResult; })
46 Объявляет — T FinalResult{ Init };
47 Перебор — for (const T& PartialResult : PerTaskResults)
49   Записывает в FinalResult значение Reduce(PartialResult, FinalResult)
51 Возвращает FinalResult
```

<a id="sym-1434068"></a>

## UE::Geometry::ParallelTransformReduce::__anon22c7976e0102

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 33 · function

```
UE::Geometry::ParallelTransformReduce::__anon22c7976e0102(int32 TaskIndex)
```

Лямбда AST · строки 33–44

```
32 Захват лямбды — [&]
34 Объявляет — T LocalResult{ Init };
36 Объявляет — IntType End = FMath::Min((TaskIndex + 1) * NumPerTask, Num);
37 Цикл — for (IntType Index = TaskIndex * NumPerTask; Index < End; ++Index)
39   Объявляет — T Transformed{ Transform(Index) };
40   Записывает в LocalResult значение Reduce(Transformed, LocalResult)
43 Записывает в PerTaskResults[TaskIndex] значение LocalResult
```

<a id="sym-1434069"></a>

## UE::Geometry::ParallelTransformReduce

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 63 · function

```
void UE::Geometry::ParallelTransformReduce(IntType Num,InitFuncT InitFunc,TransformFuncT Transform,ReduceFuncT Reduce,T & Out,int64 InNumTasks)
```

AST · строки 63–98

```
70 Вызывает check(InNumTasks > 0)
73 Объявляет — const int32 NumTasks = (int32)FMath::Min(InNumTasks, MAX_int32);
75 Объявляет — IntType NumPerTask = (IntType)FMathf::Ceil((float)Num / (float)NumTasks);
77 Объявляет — TArray<T> PerTaskResults;
78 Вызывает PerTaskResults.SetNum(NumTasks)
80 Вызывает ParallelFor(NumTasks, [&](int32 TaskIndex) { InitFunc(PerTaskResults[TaskIndex]); IntType End = FMath::Min((TaskIndex + 1) * NumPerTask, Num); for (IntType Index = TaskIndex * NumPerTask; Index < End; ++Index) { T Transformed; Transform(Index, Transformed); Reduce(Transformed, PerTaskResults[TaskIndex]); } })
93 Вызывает InitFunc(Out)
94 Перебор — for (const T& PartialResult : PerTaskResults)
96   Вызывает Reduce(PartialResult, Out)
```

<a id="sym-1434070"></a>

## UE::Geometry::ParallelTransformReduce::__anon22c7976e0202

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 81 · function

```
UE::Geometry::ParallelTransformReduce::__anon22c7976e0202(int32 TaskIndex)
```

Лямбда AST · строки 81–91

```
80 Захват лямбды — [&]
82 Вызывает InitFunc(PerTaskResults[TaskIndex])
84 Объявляет — IntType End = FMath::Min((TaskIndex + 1) * NumPerTask, Num);
85 Цикл — for (IntType Index = TaskIndex * NumPerTask; Index < End; ++Index)
87   Объявляет — T Transformed;
88   Вызывает Transform(Index, Transformed)
89   Вызывает Reduce(Transformed, PerTaskResults[TaskIndex])
```

<a id="sym-1434071"></a>

## UE::Geometry::IteratorDistance

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 107 · function

```
int64 UE::Geometry::IteratorDistance(IterT Begin,IterT End)
```

AST · строки 107–115

```
109 Объявляет — int64 Count = 0;
110 Цикл — for (IterT Iter = Begin; Iter != End; ++Iter)
112   Операция — ++Count
114 Возвращает Count
```

<a id="sym-1434072"></a>

## UE::Geometry::AdvanceIterator

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 120 · function

```
IterT UE::Geometry::AdvanceIterator(IterT Start,int64 N)
```

AST · строки 120–128

```
122 Объявляет — IterT I = Start;
123 Цикл — for (int64 Inc = 0; Inc < N; ++Inc)
125   Операция — ++I
127 Возвращает I
```

<a id="sym-1434073"></a>

## UE::Geometry::IteratorDistance

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 131 · function

```
int64 UE::Geometry::IteratorDistance(TIndexedContainerIterator<ContainerType,ElementType,SizeType> Begin,TIndexedContainerIterator<ContainerType,ElementType,SizeType> End)
```

AST · строки 131–135

```
134 Возвращает End.GetIndex() - Begin.GetIndex()
```

<a id="sym-1434074"></a>

## UE::Geometry::AdvanceIterator

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 139 · function

```
TIndexedContainerIterator<ContainerType,ElementType,SizeType> UE::Geometry::AdvanceIterator(TIndexedContainerIterator<ContainerType,ElementType,SizeType> Begin,SizeType N)
```

AST · строки 139–143

```
142 Возвращает Begin + N
```

<a id="sym-1434075"></a>

## UE::Geometry::ParallelTransformReduce

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 150 · function

```
T UE::Geometry::ParallelTransformReduce(IterT BeginIterator,IterT EndIterator,const T & Init,TransformFuncT Transform,ReduceFuncT Reduce,int64 InNumTasks)
```

AST · строки 150–193

```
157 Объявляет — int64 Num = IteratorDistance(BeginIterator, EndIterator);
159 Вызывает check(InNumTasks > 0)
162 Объявляет — const int32 NumTasks = (int32)FMath::Min(InNumTasks, MAX_int32);
164 Объявляет — int64 NumPerTask = (int64)FMathf::Ceil((float)Num / (float)NumTasks);
166 Объявляет — TArray<T> PerTaskResults;
167 Вызывает PerTaskResults.SetNum(NumTasks)
169 Вызывает ParallelFor(NumTasks, [&](int32 TaskIndex) { T LocalResult{ Init }; IterT LocalIter = AdvanceIterator(BeginIterator, FMath::Min(Num, int64(TaskIndex) * NumPerTask)); IterT LocalEndIter = AdvanceIterator(BeginIterator, FMath::Min(Num, (int64(TaskIndex) + 1) * NumPerTask)); while (LocalIter != LocalEndIter) { T Transformed{ Transform(*LocalIter) }; LocalResult = Reduce(Transformed, LocalResult); ++LocalIter; } PerTaskResults[TaskIndex] = LocalResult; })
187 Объявляет — T FinalResult{ Init };
188 Перебор — for (const T& PartialResult : PerTaskResults)
190   Записывает в FinalResult значение Reduce(PartialResult, FinalResult)
192 Возвращает FinalResult
```

<a id="sym-1434076"></a>

## UE::Geometry::ParallelTransformReduce::__anon22c7976e0302

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 170 · function

```
UE::Geometry::ParallelTransformReduce::__anon22c7976e0302(int32 TaskIndex)
```

Лямбда AST · строки 170–185

```
169 Захват лямбды — [&]
171 Объявляет — T LocalResult{ Init };
173 Объявляет — IterT LocalIter = AdvanceIterator(BeginIterator, FMath::Min(Num, int64(TaskIndex) * NumPerTask));
174 Объявляет — IterT LocalEndIter = AdvanceIterator(BeginIterator, FMath::Min(Num, (int64(TaskIndex) + 1) * NumPerTask));
176 Цикл с условием — while (LocalIter != LocalEndIter)
178   Объявляет — T Transformed{ Transform(*LocalIter) };
179   Записывает в LocalResult значение Reduce(Transformed, LocalResult)
181   Операция — ++LocalIter
184 Записывает в PerTaskResults[TaskIndex] значение LocalResult
```

<a id="sym-1434077"></a>

## UE::Geometry::ParallelTransformReduce

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 202 · function

```
void UE::Geometry::ParallelTransformReduce(IterT BeginIterator,IterT EndIterator,InitFuncT InitFunc,TransformFuncT Transform,ReduceFuncT Reduce,T & Out,int64 InNumTasks)
```

AST · строки 202–242

```
210 Объявляет — int64 Num = IteratorDistance(BeginIterator, EndIterator);
212 Вызывает check(InNumTasks > 0)
214 Объявляет — const int32 NumTasks = (int32)FMath::Min(InNumTasks, MAX_int32);
216 Объявляет — int64 NumPerTask = (int64)FMathf::Ceil((float)Num / (float)NumTasks);
218 Объявляет — TArray<T> PerTaskResults;
219 Вызывает PerTaskResults.SetNum(NumTasks)
221 Вызывает ParallelFor(NumTasks, [&](int32 TaskIndex) { InitFunc(PerTaskResults[TaskIndex]); IterT LocalIter = AdvanceIterator(BeginIterator, FMath::Min(Num, int64(TaskIndex) * NumPerTask)); IterT LocalEndIter = AdvanceIterator(BeginIterator, FMath::Min(Num, (int64(TaskIndex) + 1) * NumPerTask)); while (LocalIter != LocalEndIter) { T Transformed; Transform(*LocalIter, Transformed); Reduce(Transformed, PerTaskResults[TaskIndex]); ++LocalIter; } })
237 Вызывает InitFunc(Out)
238 Перебор — for (const T& PartialResult : PerTaskResults)
240   Вызывает Reduce(PartialResult, Out)
```

<a id="sym-1434078"></a>

## UE::Geometry::ParallelTransformReduce::__anon22c7976e0402

Source/Runtime/GeometryCore/Public/Async/ParallelTransformReduce.h, строка 222 · function

```
UE::Geometry::ParallelTransformReduce::__anon22c7976e0402(int32 TaskIndex)
```

Лямбда AST · строки 222–235

```
221 Захват лямбды — [&]
223 Вызывает InitFunc(PerTaskResults[TaskIndex])
225 Объявляет — IterT LocalIter = AdvanceIterator(BeginIterator, FMath::Min(Num, int64(TaskIndex) * NumPerTask));
226 Объявляет — IterT LocalEndIter = AdvanceIterator(BeginIterator, FMath::Min(Num, (int64(TaskIndex) + 1) * NumPerTask));
228 Цикл с условием — while (LocalIter != LocalEndIter)
230   Объявляет — T Transformed;
231   Вызывает Transform(*LocalIter, Transformed)
232   Вызывает Reduce(Transformed, PerTaskResults[TaskIndex])
233   Операция — ++LocalIter
```

<a id="sym-1434079"></a>

## UE::Geometry::TInterval1::TInterval1

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 23 · function

```
UE::Geometry::TInterval1::TInterval1()
```

AST · строки 23–26

```
23 Инициализирует — : TInterval1(Empty())
25 Пустое тело функции.
```

<a id="sym-1434080"></a>

## UE::Geometry::TInterval1::TInterval1

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 28 · function

```
UE::Geometry::TInterval1::TInterval1(const RealType & Min,const RealType & Max)
```

AST · строки 28–32

```
30 Записывает в this->Min значение Min
31 Записывает в this->Max значение Max
```

<a id="sym-1434081"></a>

## UE::Geometry::TInterval1::Empty

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 34 · function

```
TInterval1<RealType> UE::Geometry::TInterval1::Empty()
```

AST · строки 34–37

```
36 Возвращает TInterval1(TNumericLimits<RealType>::Max(), -TNumericLimits<RealType>::Max())
```

<a id="sym-1434082"></a>

## UE::Geometry::TInterval1::MakeFromUnordered

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 39 · function

```
TInterval1<RealType> UE::Geometry::TInterval1::MakeFromUnordered(const RealType & A,const RealType & B)
```

AST · строки 39–47

```
41 Объявляет — TInterval1<RealType> Result(A, B);
42 Если (A > B)
44   Вызывает Swap(Result.Min, Result.Max)
46 Возвращает Result
```

<a id="sym-1434083"></a>

## UE::Geometry::TInterval1::Center

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 49 · function

```
RealType UE::Geometry::TInterval1::Center() const
```

AST · строки 49–52

```
51 Возвращает (Min + Max) * (RealType)0.5
```

<a id="sym-1434084"></a>

## UE::Geometry::TInterval1::Extent

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 54 · function

```
RealType UE::Geometry::TInterval1::Extent() const
```

AST · строки 54–57

```
56 Возвращает (Max - Min)*(RealType).5
```

<a id="sym-1434085"></a>

## UE::Geometry::TInterval1::Length

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 58 · function

```
RealType UE::Geometry::TInterval1::Length() const
```

AST · строки 58–61

```
60 Возвращает Max - Min
```

<a id="sym-1434086"></a>

## UE::Geometry::TInterval1::MaxAbsExtrema

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 63 · function

```
RealType UE::Geometry::TInterval1::MaxAbsExtrema() const
```

AST · строки 63–66

```
65 Возвращает TMathUtil<RealType>::Max(TMathUtil<RealType>::Abs(Min), TMathUtil<RealType>::Abs(Max))
```

<a id="sym-1434087"></a>

## UE::Geometry::TInterval1::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 68 · function

```
void UE::Geometry::TInterval1::Contain(const RealType & V)
```

AST · строки 68–78

```
70 Если (V < Min)
72   Записывает в Min значение V
74 Если (V > Max)
76   Записывает в Max значение V
```

<a id="sym-1434088"></a>

## UE::Geometry::TInterval1::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 80 · function

```
void UE::Geometry::TInterval1::Contain(const TInterval1<RealType> & O)
```

AST · строки 80–90

```
82 Если (O.Min < Min)
84   Записывает в Min значение O.Min
86 Если (O.Max > Max)
88   Записывает в Max значение O.Max
```

<a id="sym-1434089"></a>

## UE::Geometry::TInterval1::Contains

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 92 · function

```
bool UE::Geometry::TInterval1::Contains(RealType D) const
```

AST · строки 92–95

```
94 Возвращает D >= Min && D <= Max
```

<a id="sym-1434090"></a>

## UE::Geometry::TInterval1::Contains

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 97 · function

```
bool UE::Geometry::TInterval1::Contains(const TInterval1<RealType> & O) const
```

AST · строки 97–100

```
99 Возвращает Contains(O.Min) && Contains(O.Max)
```

<a id="sym-1434091"></a>

## UE::Geometry::TInterval1::Overlaps

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 102 · function

```
bool UE::Geometry::TInterval1::Overlaps(const TInterval1<RealType> & O) const
```

AST · строки 102–105

```
104 Возвращает !(O.Min > Max || O.Max < Min)
```

<a id="sym-1434092"></a>

## UE::Geometry::TInterval1::SquaredDist

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 107 · function

```
RealType UE::Geometry::TInterval1::SquaredDist(const TInterval1<RealType> & O) const
```

AST · строки 107–121

```
109 Если (Max < O.Min)
111   Возвращает (O.Min - Max) * (O.Min - Max)
113 Иначе
113   Если (Min > O.Max)
115     Возвращает (Min - O.Max) * (Min - O.Max)
117   Иначе
119     Возвращает 0
```

<a id="sym-1434093"></a>

## UE::Geometry::TInterval1::Dist

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 122 · function

```
RealType UE::Geometry::TInterval1::Dist(const TInterval1<RealType> & O) const
```

AST · строки 122–136

```
124 Если (Max < O.Min)
126   Возвращает O.Min - Max
128 Иначе
128   Если (Min > O.Max)
130     Возвращает Min - O.Max
132   Иначе
134     Возвращает 0
```

<a id="sym-1434094"></a>

## UE::Geometry::TInterval1::IntersectionWith

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 138 · function

```
TInterval1<RealType> UE::Geometry::TInterval1::IntersectionWith(const TInterval1<RealType> & O) const
```

AST · строки 138–145

```
140 Если (O.Min > Max || O.Max < Min)
142   Возвращает TInterval1<RealType>::Empty()
144 Возвращает TInterval1<RealType>(TMathUtil<RealType>::Max(Min, O.Min), TMathUtil<RealType>::Min(Max, O.Max))
```

<a id="sym-1434095"></a>

## UE::Geometry::TInterval1::Clamp

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 150 · function

```
RealType UE::Geometry::TInterval1::Clamp(RealType f) const
```

AST · строки 150–153

```
152 Возвращает (f < Min) ? Min : (f > Max) ? Max : f
```

<a id="sym-1434096"></a>

## UE::Geometry::TInterval1::Interpolate

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 158 · function

```
RealType UE::Geometry::TInterval1::Interpolate(RealType T) const
```

AST · строки 158–161

```
160 Возвращает (1 - T) * Min + (T)*Max
```

<a id="sym-1434097"></a>

## UE::Geometry::TInterval1::GetT

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 166 · function

```
RealType UE::Geometry::TInterval1::GetT(RealType Value) const
```

AST · строки 166–180

```
168 Если (Value <= Min)
170   Возвращает 0
172 Иначе
172   Если (Value >= Max)
174     Возвращает 1
176   Иначе
178     Возвращает GetUnclampedT(Value)
```

<a id="sym-1434098"></a>

## UE::Geometry::TInterval1::GetUnclampedT

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 185 · function

```
RealType UE::Geometry::TInterval1::GetUnclampedT(RealType Value) const
```

AST · строки 185–195

```
187 Если (Min == Max)
189   Возвращает 0.5
191 Иначе
193   Возвращает (Value - Min) / (Max - Min)
```

<a id="sym-1434099"></a>

## UE::Geometry::TInterval1::Set

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 197 · function

```
void UE::Geometry::TInterval1::Set(TInterval1 O)
```

AST · строки 197–201

```
199 Записывает в Min значение O.Min
200 Записывает в Max значение O.Max
```

<a id="sym-1434100"></a>

## UE::Geometry::TInterval1::Set

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 203 · function

```
void UE::Geometry::TInterval1::Set(RealType A,RealType B)
```

AST · строки 203–207

```
205 Записывает в Min значение A
206 Записывает в Max значение B
```

<a id="sym-1434101"></a>

## UE::Geometry::TInterval1::operator -

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 209 · function

```
TInterval1 UE::Geometry::TInterval1::operator -(TInterval1 V) const
```

Возвращает результат TInterval1 с аргументами -V.Min, -V.Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает TInterval1(-V.Min, -V.Max)
```

<a id="sym-1434102"></a>

## UE::Geometry::TInterval1::operator +

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 214 · function

```
TInterval1 UE::Geometry::TInterval1::operator +(RealType f) const
```

Возвращает результат TInterval1 с аргументами Min + f, Max + f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает TInterval1(Min + f, Max + f)
```

<a id="sym-1434103"></a>

## UE::Geometry::TInterval1::operator -

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 219 · function

```
TInterval1 UE::Geometry::TInterval1::operator -(RealType f) const
```

Возвращает результат TInterval1 с аргументами Min - f, Max - f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает TInterval1(Min - f, Max - f)
```

<a id="sym-1434104"></a>

## UE::Geometry::TInterval1::operator *

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 224 · function

```
TInterval1 UE::Geometry::TInterval1::operator *(RealType f) const
```

Возвращает результат TInterval1 с аргументами Min * f, Max * f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает TInterval1(Min * f, Max * f)
```

<a id="sym-1434105"></a>

## UE::Geometry::TInterval1::IsEmpty

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 229 · function

```
bool UE::Geometry::TInterval1::IsEmpty() const
```

Результат определяет оператор < для левого операнда Max и правого операнда Min.

AST · строки 229–232

```
231 Возвращает Max < Min
```

<a id="sym-1434106"></a>

## UE::Geometry::TInterval1::Expand

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 234 · function

```
void UE::Geometry::TInterval1::Expand(RealType Radius)
```

AST · строки 234–238

```
236 Обновляет Max операцией += с Radius
237 Обновляет Min операцией -= с Radius
```

<a id="sym-1434107"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 251 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3()
```

AST · строки 251–254

```
251 Инициализирует — : TAxisAlignedBox3(TAxisAlignedBox3<RealType>::Empty())
253 Пустое тело функции.
```

<a id="sym-1434108"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 256 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TVector<RealType> & Min,const TVector<RealType> & Max)
```

AST · строки 256–260

```
258 Записывает в this->Min значение Min
259 Записывает в this->Max значение Max
```

<a id="sym-1434109"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 262 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & C)
```

AST · строки 262–274

```
266 Записывает в Min значение TVector<RealType>( TMathUtil<RealType>::Min3(A.X, B.X, C.X), TMathUtil<RealType>::Min3(A.Y, B.Y, C.Y), TMathUtil<RealType>::Min3(A.Z, B.Z, C.Z))
270 Записывает в Max значение TVector<RealType>( TMathUtil<RealType>::Max3(A.X, B.X, C.X), TMathUtil<RealType>::Max3(A.Y, B.Y, C.Y), TMathUtil<RealType>::Max3(A.Z, B.Z, C.Z))
```

<a id="sym-1434110"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 277 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TAxisAlignedBox3<OtherRealType> & OtherBox)
```

AST · строки 277–281

```
279 Записывает в this->Min значение TVector<RealType>(OtherBox.Min)
280 Записывает в this->Max значение TVector<RealType>(OtherBox.Max)
```

<a id="sym-1434111"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 283 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TVector<RealType> & Center,RealType HalfWidth)
```

AST · строки 283–287

```
285 Записывает в this->Min значение TVector<RealType>(Center.X-HalfWidth, Center.Y-HalfWidth, Center.Z-HalfWidth)
286 Записывает в this->Max значение TVector<RealType>(Center.X+HalfWidth, Center.Y+HalfWidth, Center.Z+HalfWidth)
```

<a id="sym-1434112"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 290 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TAxisAlignedBox3 & Box,const TFunction<TVector<RealType> (const TVector<RealType> &)> TransformF)
```

AST · строки 290–306

```
292 Если (TransformF == nullptr)
294   Записывает в Min значение Box.Min
295   Записывает в Max значение Box.Max
296   Завершает вызов без значения
299 Объявляет — TVector<RealType> C0 = TransformF(Box.GetCorner(0));
300 Записывает в Min значение C0
301 Записывает в Max значение C0
302 Цикл — for (int i = 1; i < 8; ++i)
304   Вызывает Contain(TransformF(Box.GetCorner(i)))
```

<a id="sym-1434113"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 308 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TAxisAlignedBox3 & Box,const FTransformSRT3d & Transform)
```

AST · строки 308–324

```
310 Если (Box.IsEmpty())
312   Записывает в Min значение Box.Min
313   Записывает в Max значение Box.Max
314   Завершает вызов без значения
317 Объявляет — TVector<RealType> C0 = Transform.TransformPosition(Box.GetCorner(0));
318 Записывает в Min значение C0
319 Записывает в Max значение C0
320 Цикл — for (int i = 1; i < 8; ++i)
322   Вызывает Contain(Transform.TransformPosition(Box.GetCorner(i)))
```

<a id="sym-1434114"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 326 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(TArrayView<const TVector<RealType>> Pts)
```

AST · строки 326–330

```
326 Инициализирует — : TAxisAlignedBox3(TAxisAlignedBox3<RealType>::Empty())
329 Вызывает Contain(Pts)
```

<a id="sym-1434115"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 332 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TArray<TVector<RealType>> & Pts)
```

AST · строки 332–336

```
332 Инициализирует — : TAxisAlignedBox3(TAxisAlignedBox3<RealType>::Empty())
335 Вызывает Contain(Pts)
```

<a id="sym-1434116"></a>

## UE::Geometry::TAxisAlignedBox3::operator ==

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 338 · function

```
bool UE::Geometry::TAxisAlignedBox3::operator ==(const TAxisAlignedBox3<RealType> & Other) const
```

AST · строки 338–341

```
340 Возвращает Max == Other.Max && Min == Other.Min
```

<a id="sym-1434117"></a>

## UE::Geometry::TAxisAlignedBox3::operator !=

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 342 · function

```
bool UE::Geometry::TAxisAlignedBox3::operator !=(const TAxisAlignedBox3<RealType> & Other) const
```

AST · строки 342–345

```
344 Возвращает Max != Other.Max || Min != Other.Min
```

<a id="sym-1434118"></a>

## UE::Geometry::TAxisAlignedBox3::operator TBox<OutRealType>

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 349 · function

```
UE::Geometry::TAxisAlignedBox3::operator TBox<OutRealType>() const
```

Границы Ctags · строки 349–354

```
351 Объявляет — TBox<OutRealType> ToRet((TVector<OutRealType>)Min, (TVector<OutRealType>)Max);
352 Записывает в ToRet.IsValid значение !IsEmpty()
353 Возвращает ToRet
```

<a id="sym-1434119"></a>

## UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 356 · function

```
UE::Geometry::TAxisAlignedBox3::TAxisAlignedBox3(const TBox<InRealType> & Box)
```

AST · строки 356–367

```
358 Если (Box.IsValid)
360   Записывает в Min значение TVector<RealType>(Box.Min)
361   Записывает в Max значение TVector<RealType>(Box.Max)
363 Иначе
365   Записывает в *this значение Empty()
```

<a id="sym-1434120"></a>

## UE::Geometry::TAxisAlignedBox3::GetCorner

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 373 · function

```
TVector<RealType> UE::Geometry::TAxisAlignedBox3::GetCorner(int Index) const
```

AST · строки 373–380

```
375 Вызывает check(Index >= 0 && Index <= 7)
376 Объявляет — RealType X = (((Index & 1) != 0) ^ ((Index & 2) != 0)) ? (Max.X) : (Min.X);
377 Объявляет — RealType Y = ((Index / 2) % 2 == 0) ? (Min.Y) : (Max.Y);
378 Объявляет — RealType Z = (Index < 4) ? (Min.Z) : (Max.Z);
379 Возвращает TVector<RealType>(X, Y, Z)
```

<a id="sym-1434121"></a>

## UE::Geometry::TAxisAlignedBox3::Empty

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 382 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TAxisAlignedBox3::Empty()
```

AST · строки 382–387

```
384 Возвращает TAxisAlignedBox3( TVector<RealType>(TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max()), TVector<RealType>(-TNumericLimits<RealType>::Max(), -TNumericLimits<RealType>::Max(), -TNumericLimits<RealType>::Max()))
```

<a id="sym-1434122"></a>

## UE::Geometry::TAxisAlignedBox3::Infinite

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 389 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TAxisAlignedBox3::Infinite()
```

AST · строки 389–394

```
391 Возвращает TAxisAlignedBox3( TVector<RealType>(-TNumericLimits<RealType>::Max(), -TNumericLimits<RealType>::Max(), -TNumericLimits<RealType>::Max()), TVector<RealType>(TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max()) )
```

<a id="sym-1434123"></a>

## UE::Geometry::TAxisAlignedBox3::MakeBoundsFromIndices

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 400 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TAxisAlignedBox3::MakeBoundsFromIndices(int32 MaxIndex,PointFunc GetPoint)
```

AST · строки 400–408

```
402 Объявляет — TAxisAlignedBox3<RealType> Result = TAxisAlignedBox3<RealType>::Empty();
403 Цикл — for (int32 Index = 0; Index < MaxIndex; ++Index)
405   Вызывает Result.Contain(GetPoint(Index))
407 Возвращает Result
```

<a id="sym-1434124"></a>

## UE::Geometry::TAxisAlignedBox3::MakeBoundsFromIndices

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 414 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TAxisAlignedBox3::MakeBoundsFromIndices(EnumerableIntType IndexEnumerable,PointFunc GetPoint)
```

AST · строки 414–422

```
416 Объявляет — TAxisAlignedBox3<RealType> Result = TAxisAlignedBox3<RealType>::Empty();
417 Перебор — for (int32 Index : IndexEnumerable)
419   Вызывает Result.Contain(GetPoint(Index))
421 Возвращает Result
```

<a id="sym-1434125"></a>

## UE::Geometry::TAxisAlignedBox3::Center

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 425 · function

```
TVector<RealType> UE::Geometry::TAxisAlignedBox3::Center() const
```

AST · строки 425–431

```
427 Возвращает TVector<RealType>( (Min.X + Max.X) * (RealType)0.5, (Min.Y + Max.Y) * (RealType)0.5, (Min.Z + Max.Z) * (RealType)0.5)
```

<a id="sym-1434126"></a>

## UE::Geometry::TAxisAlignedBox3::Extents

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 433 · function

```
TVector<RealType> UE::Geometry::TAxisAlignedBox3::Extents() const
```

AST · строки 433–436

```
435 Возвращает (Max - Min) * (RealType).5
```

<a id="sym-1434127"></a>

## UE::Geometry::TAxisAlignedBox3::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 438 · function

```
void UE::Geometry::TAxisAlignedBox3::Contain(const TVector<RealType> & V)
```

AST · строки 438–464

```
440 Если (V.X < Min.X)
442   Записывает в Min.X значение V.X
444 Если (V.X > Max.X)
446   Записывает в Max.X значение V.X
448 Если (V.Y < Min.Y)
450   Записывает в Min.Y значение V.Y
452 Если (V.Y > Max.Y)
454   Записывает в Max.Y значение V.Y
456 Если (V.Z < Min.Z)
458   Записывает в Min.Z значение V.Z
460 Если (V.Z > Max.Z)
462   Записывает в Max.Z значение V.Z
```

<a id="sym-1434128"></a>

## UE::Geometry::TAxisAlignedBox3::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 466 · function

```
void UE::Geometry::TAxisAlignedBox3::Contain(const TAxisAlignedBox3<RealType> & Other)
```

AST · строки 466–474

```
468 Записывает в Min.X значение Min.X < Other.Min.X ? Min.X : Other.Min.X
469 Записывает в Min.Y значение Min.Y < Other.Min.Y ? Min.Y : Other.Min.Y
470 Записывает в Min.Z значение Min.Z < Other.Min.Z ? Min.Z : Other.Min.Z
471 Записывает в Max.X значение Max.X > Other.Max.X ? Max.X : Other.Max.X
472 Записывает в Max.Y значение Max.Y > Other.Max.Y ? Max.Y : Other.Max.Y
473 Записывает в Max.Z значение Max.Z > Other.Max.Z ? Max.Z : Other.Max.Z
```

<a id="sym-1434129"></a>

## UE::Geometry::TAxisAlignedBox3::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 476 · function

```
void UE::Geometry::TAxisAlignedBox3::Contain(TArrayView<const TVector<RealType>> Pts)
```

AST · строки 476–482

```
478 Перебор — for (const TVector<RealType>& Pt : Pts)
480   Вызывает Contain(Pt)
```

<a id="sym-1434130"></a>

## UE::Geometry::TAxisAlignedBox3::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 484 · function

```
void UE::Geometry::TAxisAlignedBox3::Contain(const TArray<TVector<RealType>> & Pts)
```

AST · строки 484–490

```
486 Перебор — for (const TVector<RealType>& Pt : Pts)
488   Вызывает Contain(Pt)
```

<a id="sym-1434131"></a>

## UE::Geometry::TAxisAlignedBox3::Contains

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 492 · function

```
bool UE::Geometry::TAxisAlignedBox3::Contains(const TVector<RealType> & V) const
```

AST · строки 492–495

```
494 Возвращает (Min.X <= V.X) && (Min.Y <= V.Y) && (Min.Z <= V.Z) && (Max.X >= V.X) && (Max.Y >= V.Y) && (Max.Z >= V.Z)
```

<a id="sym-1434132"></a>

## UE::Geometry::TAxisAlignedBox3::Contains

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 497 · function

```
bool UE::Geometry::TAxisAlignedBox3::Contains(const TAxisAlignedBox3<RealType> & Box) const
```

AST · строки 497–500

```
499 Возвращает Contains(Box.Min) && Contains(Box.Max)
```

<a id="sym-1434133"></a>

## UE::Geometry::TAxisAlignedBox3::Clamp

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 502 · function

```
TVector<RealType> UE::Geometry::TAxisAlignedBox3::Clamp(const TVector<RealType> & V) const
```

AST · строки 502–509

```
504 Возвращает TVector<RealType>( FMath::Clamp(V.X, Min.X, Max.X), FMath::Clamp(V.Y, Min.Y, Max.Y), FMath::Clamp(V.Z, Min.Z, Max.Z) )
```

<a id="sym-1434134"></a>

## UE::Geometry::TAxisAlignedBox3::Intersect

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 511 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TAxisAlignedBox3::Intersect(const TAxisAlignedBox3<RealType> & Box) const
```

AST · строки 511–524

```
513 Объявляет — TAxisAlignedBox3<RealType> Intersection( TVector<RealType>(TMathUtil<RealType>::Max(Min.X, Box.Min.X), TMathUtil<RealType>::Max(Min.Y, Box.Min.Y), TMathUtil<RealType>::Max(Min.Z, Box.Min.Z)), TVector<RealType>(TMathUtil<RealType>::Min(Max.X, Box.Max.X), TMathUtil<RealType>::Min(Max.Y, Box.Max.Y), TMathUtil<RealType>::Min(Max.Z, Box.Max.Z)));
516 Если (Intersection.Height() <= 0 || Intersection.Width() <= 0 || Intersection.Depth() <= 0)
518   Возвращает TAxisAlignedBox3<RealType>::Empty()
520 Иначе
522   Возвращает Intersection
```

<a id="sym-1434135"></a>

## UE::Geometry::TAxisAlignedBox3::Intersects

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 526 · function

```
bool UE::Geometry::TAxisAlignedBox3::Intersects(TAxisAlignedBox3 Box) const
```

AST · строки 526–529

```
528 Возвращает !((Box.Max.X <= Min.X) || (Box.Min.X >= Max.X) || (Box.Max.Y <= Min.Y) || (Box.Min.Y >= Max.Y) || (Box.Max.Z <= Min.Z) || (Box.Min.Z >= Max.Z))
```

<a id="sym-1434136"></a>

## UE::Geometry::TAxisAlignedBox3::DistanceSquared

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 531 · function

```
RealType UE::Geometry::TAxisAlignedBox3::DistanceSquared(const TVector<RealType> & V) const
```

AST · строки 531–537

```
533 Объявляет — RealType dx = (V.X < Min.X) ? Min.X - V.X : (V.X > Max.X ? V.X - Max.X : 0);
534 Объявляет — RealType dy = (V.Y < Min.Y) ? Min.Y - V.Y : (V.Y > Max.Y ? V.Y - Max.Y : 0);
535 Объявляет — RealType dz = (V.Z < Min.Z) ? Min.Z - V.Z : (V.Z > Max.Z ? V.Z - Max.Z : 0);
536 Возвращает dx * dx + dy * dy + dz * dz
```

<a id="sym-1434137"></a>

## UE::Geometry::TAxisAlignedBox3::DistanceSquared

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 539 · function

```
RealType UE::Geometry::TAxisAlignedBox3::DistanceSquared(const TAxisAlignedBox3<RealType> & Box) const
```

AST · строки 539–561

```
542 Объявляет — RealType delta_x = TMathUtil<RealType>::Abs((Box.Min.X + Box.Max.X) - (Min.X + Max.X)) - ((Max.X - Min.X) + (Box.Max.X - Box.Min.X));
544 Если (delta_x < 0)
546   Записывает в delta_x значение 0
548 Объявляет — RealType delta_y = TMathUtil<RealType>::Abs((Box.Min.Y + Box.Max.Y) - (Min.Y + Max.Y)) - ((Max.Y - Min.Y) + (Box.Max.Y - Box.Min.Y));
550 Если (delta_y < 0)
552   Записывает в delta_y значение 0
554 Объявляет — RealType delta_z = TMathUtil<RealType>::Abs((Box.Min.Z + Box.Max.Z) - (Min.Z + Max.Z)) - ((Max.Z - Min.Z) + (Box.Max.Z - Box.Min.Z));
556 Если (delta_z < 0)
558   Записывает в delta_z значение 0
560 Возвращает (RealType)0.25 * (delta_x * delta_x + delta_y * delta_y + delta_z * delta_z)
```

<a id="sym-1434138"></a>

## UE::Geometry::TAxisAlignedBox3::Dimension

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 563 · function

```
RealType UE::Geometry::TAxisAlignedBox3::Dimension(int32 Index) const
```

AST · строки 563–566

```
565 Возвращает TMathUtil<RealType>::Max(Max[Index] - Min[Index], (RealType)0)
```

<a id="sym-1434139"></a>

## UE::Geometry::TAxisAlignedBox3::Width

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 568 · function

```
RealType UE::Geometry::TAxisAlignedBox3::Width() const
```

AST · строки 568–571

```
570 Возвращает TMathUtil<RealType>::Max(Max.X - Min.X, (RealType)0)
```

<a id="sym-1434140"></a>

## UE::Geometry::TAxisAlignedBox3::Height

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 573 · function

```
RealType UE::Geometry::TAxisAlignedBox3::Height() const
```

AST · строки 573–576

```
575 Возвращает TMathUtil<RealType>::Max(Max.Y - Min.Y, (RealType)0)
```

<a id="sym-1434141"></a>

## UE::Geometry::TAxisAlignedBox3::Depth

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 578 · function

```
RealType UE::Geometry::TAxisAlignedBox3::Depth() const
```

AST · строки 578–581

```
580 Возвращает TMathUtil<RealType>::Max(Max.Z - Min.Z, (RealType)0)
```

<a id="sym-1434142"></a>

## UE::Geometry::TAxisAlignedBox3::Volume

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 583 · function

```
RealType UE::Geometry::TAxisAlignedBox3::Volume() const
```

AST · строки 583–586

```
585 Возвращает Width() * Height() * Depth()
```

<a id="sym-1434143"></a>

## UE::Geometry::TAxisAlignedBox3::SurfaceArea

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 588 · function

```
RealType UE::Geometry::TAxisAlignedBox3::SurfaceArea() const
```

AST · строки 588–591

```
590 Возвращает (RealType)2. * ( Width() * ( Height() + Depth() ) + Height() * Depth() )
```

<a id="sym-1434144"></a>

## UE::Geometry::TAxisAlignedBox3::DiagonalLength

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 593 · function

```
RealType UE::Geometry::TAxisAlignedBox3::DiagonalLength() const
```

AST · строки 593–596

```
595 Возвращает TMathUtil<RealType>::Sqrt((Max.X - Min.X) * (Max.X - Min.X) + (Max.Y - Min.Y) * (Max.Y - Min.Y) + (Max.Z - Min.Z) * (Max.Z - Min.Z))
```

<a id="sym-1434145"></a>

## UE::Geometry::TAxisAlignedBox3::MaxDim

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 598 · function

```
RealType UE::Geometry::TAxisAlignedBox3::MaxDim() const
```

AST · строки 598–601

```
600 Возвращает TMathUtil<RealType>::Max(Width(), TMathUtil<RealType>::Max(Height(), Depth()))
```

<a id="sym-1434146"></a>

## UE::Geometry::TAxisAlignedBox3::MinDim

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 603 · function

```
RealType UE::Geometry::TAxisAlignedBox3::MinDim() const
```

AST · строки 603–606

```
605 Возвращает TMathUtil<RealType>::Min(Width(), TMathUtil<RealType>::Min(Height(), Depth()))
```

<a id="sym-1434147"></a>

## UE::Geometry::TAxisAlignedBox3::Diagonal

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 608 · function

```
TVector<RealType> UE::Geometry::TAxisAlignedBox3::Diagonal() const
```

AST · строки 608–611

```
610 Возвращает TVector<RealType>(Max.X - Min.X, Max.Y - Min.Y, Max.Z - Min.Z)
```

<a id="sym-1434148"></a>

## UE::Geometry::TAxisAlignedBox3::IsEmpty

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 613 · function

```
bool UE::Geometry::TAxisAlignedBox3::IsEmpty() const
```

AST · строки 613–616

```
615 Возвращает Max.X < Min.X || Max.Y < Min.Y || Max.Z < Min.Z
```

<a id="sym-1434149"></a>

## UE::Geometry::TAxisAlignedBox3::Expand

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 618 · function

```
void UE::Geometry::TAxisAlignedBox3::Expand(RealType Radius)
```

AST · строки 618–626

```
620 Обновляет Max.X операцией += с Radius
621 Обновляет Max.Y операцией += с Radius
622 Обновляет Max.Z операцией += с Radius
623 Обновляет Min.X операцией -= с Radius
624 Обновляет Min.Y операцией -= с Radius
625 Обновляет Min.Z операцией -= с Radius
```

<a id="sym-1434150"></a>

## UE::Geometry::TAxisAlignedBox3::Expand

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 628 · function

```
void UE::Geometry::TAxisAlignedBox3::Expand(const TVector<RealType> & ExpandByVec)
```

AST · строки 628–632

```
630 Обновляет Max операцией += с ExpandByVec
631 Обновляет Min операцией -= с ExpandByVec
```

<a id="sym-1434151"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 641 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2()
```

AST · строки 641–644

```
641 Инициализирует — : TAxisAlignedBox2(Empty())
643 Пустое тело функции.
```

<a id="sym-1434152"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 646 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(const TVector2<RealType> & Min,const TVector2<RealType> & Max)
```

AST · строки 646–649

```
647 Инициализирует — : Min(Min), Max(Max)
648 Пустое тело функции.
```

<a id="sym-1434153"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 652 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(const TAxisAlignedBox2<OtherRealType> & OtherBox)
```

AST · строки 652–656

```
654 Записывает в this->Min значение TVector2<RealType>(OtherBox.Min)
655 Записывает в this->Max значение TVector2<RealType>(OtherBox.Max)
```

<a id="sym-1434154"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 658 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(RealType SquareSize)
```

AST · строки 658–661

```
659 Инициализирует — : Min((RealType)0, (RealType)0), Max(SquareSize, SquareSize)
660 Пустое тело функции.
```

<a id="sym-1434155"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 662 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(RealType Width,RealType Height)
```

AST · строки 662–665

```
663 Инициализирует — : Min((RealType)0, (RealType)0), Max(Width, Height)
664 Пустое тело функции.
```

<a id="sym-1434156"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 667 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(const TArray<TVector2<RealType>> & Pts)
```

AST · строки 667–671

```
667 Инициализирует — : TAxisAlignedBox2(Empty())
670 Вызывает Contain(Pts)
```

<a id="sym-1434157"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 673 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(TArrayView<const TVector2<RealType>> Pts)
```

AST · строки 673–677

```
673 Инициализирует — : TAxisAlignedBox2(Empty())
676 Вызывает Contain(Pts)
```

<a id="sym-1434158"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 679 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(const TVector2<RealType> & Center,RealType HalfWidth)
```

AST · строки 679–683

```
681 Записывает в this->Min значение TVector2<RealType>(Center.X - HalfWidth, Center.Y - HalfWidth)
682 Записывает в this->Max значение TVector2<RealType>(Center.X + HalfWidth, Center.Y + HalfWidth)
```

<a id="sym-1434159"></a>

## UE::Geometry::TAxisAlignedBox2::operator TBox2<OutRealType>

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 686 · function

```
UE::Geometry::TAxisAlignedBox2::operator TBox2<OutRealType>() const
```

Границы Ctags · строки 686–691

```
688 Объявляет — TBox2<OutRealType> ToRet((TVector2<OutRealType>)Min, (TVector2<OutRealType>)Max);
689 Записывает в ToRet.bIsValid значение !IsEmpty()
690 Возвращает ToRet
```

<a id="sym-1434160"></a>

## UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 693 · function

```
UE::Geometry::TAxisAlignedBox2::TAxisAlignedBox2(const TBox2<InRealType> & Box)
```

AST · строки 693–704

```
695 Если (Box.bIsValid)
697   Записывает в Min значение TVector2<RealType>(Box.Min)
698   Записывает в Max значение TVector2<RealType>(Box.Max)
700 Иначе
702   Записывает в *this значение Empty()
```

<a id="sym-1434161"></a>

## UE::Geometry::TAxisAlignedBox2::Empty

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 706 · function

```
TAxisAlignedBox2<RealType> UE::Geometry::TAxisAlignedBox2::Empty()
```

AST · строки 706–711

```
708 Возвращает TAxisAlignedBox2( TVector2<RealType>(TNumericLimits<RealType>::Max(), TNumericLimits<RealType>::Max()), TVector2<RealType>(-TNumericLimits<RealType>::Max(), -TNumericLimits<RealType>::Max()))
```

<a id="sym-1434162"></a>

## UE::Geometry::TAxisAlignedBox2::Center

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 713 · function

```
TVector2<RealType> UE::Geometry::TAxisAlignedBox2::Center() const
```

AST · строки 713–718

```
715 Возвращает TVector2<RealType>( (Min.X + Max.X) * (RealType)0.5, (Min.Y + Max.Y) * (RealType)0.5)
```

<a id="sym-1434163"></a>

## UE::Geometry::TAxisAlignedBox2::Extents

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 720 · function

```
TVector2<RealType> UE::Geometry::TAxisAlignedBox2::Extents() const
```

AST · строки 720–723

```
722 Возвращает (Max - Min) * (RealType).5
```

<a id="sym-1434164"></a>

## UE::Geometry::TAxisAlignedBox2::GetCorner

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 730 · function

```
TVector2<RealType> UE::Geometry::TAxisAlignedBox2::GetCorner(int Index) const
```

AST · строки 730–736

```
732 Вызывает check(Index >= 0 && Index <= 3)
733 Объявляет — RealType X = ((Index % 3) == 0) ? (Min.X) : (Max.X);
734 Объявляет — RealType Y = ((Index & 2) == 0) ? (Min.Y) : (Max.Y);
735 Возвращает TVector2<RealType>(X, Y)
```

<a id="sym-1434165"></a>

## UE::Geometry::TAxisAlignedBox2::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 738 · function

```
void UE::Geometry::TAxisAlignedBox2::Contain(const TVector2<RealType> & V)
```

AST · строки 738–756

```
740 Если (V.X < Min.X)
742   Записывает в Min.X значение V.X
744 Если (V.X > Max.X)
746   Записывает в Max.X значение V.X
748 Если (V.Y < Min.Y)
750   Записывает в Min.Y значение V.Y
752 Если (V.Y > Max.Y)
754   Записывает в Max.Y значение V.Y
```

<a id="sym-1434166"></a>

## UE::Geometry::TAxisAlignedBox2::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 758 · function

```
void UE::Geometry::TAxisAlignedBox2::Contain(const TAxisAlignedBox2<RealType> & Other)
```

AST · строки 758–764

```
760 Записывает в Min.X значение Min.X < Other.Min.X ? Min.X : Other.Min.X
761 Записывает в Min.Y значение Min.Y < Other.Min.Y ? Min.Y : Other.Min.Y
762 Записывает в Max.X значение Max.X > Other.Max.X ? Max.X : Other.Max.X
763 Записывает в Max.Y значение Max.Y > Other.Max.Y ? Max.Y : Other.Max.Y
```

<a id="sym-1434167"></a>

## UE::Geometry::TAxisAlignedBox2::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 766 · function

```
void UE::Geometry::TAxisAlignedBox2::Contain(const TArray<TVector2<RealType>> & Pts)
```

AST · строки 766–772

```
768 Перебор — for (const TVector2<RealType>& Pt : Pts)
770   Вызывает Contain(Pt)
```

<a id="sym-1434168"></a>

## UE::Geometry::TAxisAlignedBox2::Contain

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 774 · function

```
void UE::Geometry::TAxisAlignedBox2::Contain(TArrayView<const TVector2<RealType>> Pts)
```

AST · строки 774–780

```
776 Перебор — for (const TVector2<RealType>& Pt : Pts)
778   Вызывает Contain(Pt)
```

<a id="sym-1434169"></a>

## UE::Geometry::TAxisAlignedBox2::Contains

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 782 · function

```
bool UE::Geometry::TAxisAlignedBox2::Contains(const TVector2<RealType> & V) const
```

AST · строки 782–785

```
784 Возвращает (Min.X <= V.X) && (Min.Y <= V.Y) && (Max.X >= V.X) && (Max.Y >= V.Y)
```

<a id="sym-1434170"></a>

## UE::Geometry::TAxisAlignedBox2::Contains

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 787 · function

```
bool UE::Geometry::TAxisAlignedBox2::Contains(const TAxisAlignedBox2<RealType> & Box) const
```

AST · строки 787–790

```
789 Возвращает Contains(Box.Min) && Contains(Box.Max)
```

<a id="sym-1434171"></a>

## UE::Geometry::TAxisAlignedBox2::Clamp

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 792 · function

```
TVector<RealType> UE::Geometry::TAxisAlignedBox2::Clamp(const TVector2<RealType> & V)
```

AST · строки 792–798

```
794 Возвращает TVector2<RealType>( FMath::Clamp(V.X, Min.X, Max.X), FMath::Clamp(V.Y, Min.Y, Max.Y) )
```

<a id="sym-1434172"></a>

## UE::Geometry::TAxisAlignedBox2::Intersects

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 800 · function

```
bool UE::Geometry::TAxisAlignedBox2::Intersects(const TAxisAlignedBox2<RealType> & Box) const
```

AST · строки 800–803

```
802 Возвращает !((Box.Max.X < Min.X) || (Box.Min.X > Max.X) || (Box.Max.Y < Min.Y) || (Box.Min.Y > Max.Y))
```

<a id="sym-1434173"></a>

## UE::Geometry::TAxisAlignedBox2::Intersect

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 805 · function

```
TAxisAlignedBox2<RealType> UE::Geometry::TAxisAlignedBox2::Intersect(const TAxisAlignedBox2<RealType> & Box) const
```

AST · строки 805–818

```
807 Объявляет — TAxisAlignedBox2<RealType> Intersection( TVector2<RealType>(TMathUtil<RealType>::Max(Min.X, Box.Min.X), TMathUtil<RealType>::Max(Min.Y, Box.Min.Y)), TVector2<RealType>(TMathUtil<RealType>::Min(Max.X, Box.Max.X), TMathUtil<RealType>::Min(Max.Y, Box.Max.Y)));
810 Если (Intersection.Height() <= 0 || Intersection.Width() <= 0)
812   Возвращает TAxisAlignedBox2<RealType>::Empty()
814 Иначе
816   Возвращает Intersection
```

<a id="sym-1434174"></a>

## UE::Geometry::TAxisAlignedBox2::DistanceSquared

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 820 · function

```
RealType UE::Geometry::TAxisAlignedBox2::DistanceSquared(const TVector2<RealType> & V) const
```

AST · строки 820–825

```
822 Объявляет — RealType dx = (V.X < Min.X) ? Min.X - V.X : (V.X > Max.X ? V.X - Max.X : 0);
823 Объявляет — RealType dy = (V.Y < Min.Y) ? Min.Y - V.Y : (V.Y > Max.Y ? V.Y - Max.Y : 0);
824 Возвращает dx * dx + dy * dy
```

<a id="sym-1434175"></a>

## UE::Geometry::TAxisAlignedBox2::Width

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 827 · function

```
RealType UE::Geometry::TAxisAlignedBox2::Width() const
```

AST · строки 827–830

```
829 Возвращает TMathUtil<RealType>::Max(Max.X - Min.X, (RealType)0)
```

<a id="sym-1434176"></a>

## UE::Geometry::TAxisAlignedBox2::Height

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 832 · function

```
RealType UE::Geometry::TAxisAlignedBox2::Height() const
```

AST · строки 832–835

```
834 Возвращает TMathUtil<RealType>::Max(Max.Y - Min.Y, (RealType)0)
```

<a id="sym-1434177"></a>

## UE::Geometry::TAxisAlignedBox2::Area

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 837 · function

```
RealType UE::Geometry::TAxisAlignedBox2::Area() const
```

AST · строки 837–840

```
839 Возвращает Width() * Height()
```

<a id="sym-1434178"></a>

## UE::Geometry::TAxisAlignedBox2::Perimeter

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 842 · function

```
RealType UE::Geometry::TAxisAlignedBox2::Perimeter() const
```

AST · строки 842–845

```
844 Возвращает (Width() + Height()) * 2
```

<a id="sym-1434179"></a>

## UE::Geometry::TAxisAlignedBox2::DiagonalLength

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 847 · function

```
RealType UE::Geometry::TAxisAlignedBox2::DiagonalLength() const
```

AST · строки 847–850

```
849 Возвращает (RealType)TMathUtil<RealType>::Sqrt((Max.X - Min.X) * (Max.X - Min.X) + (Max.Y - Min.Y) * (Max.Y - Min.Y))
```

<a id="sym-1434180"></a>

## UE::Geometry::TAxisAlignedBox2::MaxDim

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 852 · function

```
RealType UE::Geometry::TAxisAlignedBox2::MaxDim() const
```

AST · строки 852–855

```
854 Возвращает TMathUtil<RealType>::Max(Width(), Height())
```

<a id="sym-1434181"></a>

## UE::Geometry::TAxisAlignedBox2::MinDim

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 857 · function

```
RealType UE::Geometry::TAxisAlignedBox2::MinDim() const
```

AST · строки 857–860

```
859 Возвращает TMathUtil<RealType>::Min(Width(), Height())
```

<a id="sym-1434182"></a>

## UE::Geometry::TAxisAlignedBox2::IsEmpty

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 862 · function

```
bool UE::Geometry::TAxisAlignedBox2::IsEmpty() const
```

AST · строки 862–865

```
864 Возвращает Max.X < Min.X || Max.Y < Min.Y
```

<a id="sym-1434183"></a>

## UE::Geometry::TAxisAlignedBox2::Expand

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 867 · function

```
void UE::Geometry::TAxisAlignedBox2::Expand(RealType Radius)
```

AST · строки 867–873

```
869 Обновляет Max.X операцией += с Radius
870 Обновляет Max.Y операцией += с Radius
871 Обновляет Min.X операцией -= с Radius
872 Обновляет Min.Y операцией -= с Radius
```

<a id="sym-1434184"></a>

## UE::Geometry::TAxisAlignedBox2::Expand

Source/Runtime/GeometryCore/Public/BoxTypes.h, строка 875 · function

```
void UE::Geometry::TAxisAlignedBox2::Expand(const TVector2<RealType> & ExpandByVec)
```

AST · строки 875–879

```
877 Обновляет Max операцией += с ExpandByVec
878 Обновляет Min операцией -= с ExpandByVec
```

<a id="sym-1434185"></a>

## UE::Geometry::TCapsule3::TCapsule3

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 31 · prototype

```
UE::Geometry::TCapsule3::TCapsule3()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434186"></a>

## UE::Geometry::TCapsule3::TCapsule3

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 33 · function

```
UE::Geometry::TCapsule3::TCapsule3(const TSegment3<T> & SegmentIn,T RadiusIn)
```

AST · строки 33–34

```
34 Инициализирует — : Segment(SegmentIn), Radius(RadiusIn)
34 Пустое тело функции.
```

<a id="sym-1434187"></a>

## UE::Geometry::TCapsule3::TCapsule3

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 36 · function

```
UE::Geometry::TCapsule3::TCapsule3(const TVector<T> & StartPoint,const TVector<T> & EndPoint,T RadiusIn)
```

AST · строки 36–37

```
37 Инициализирует — : Segment(StartPoint, EndPoint), Radius(RadiusIn)
37 Пустое тело функции.
```

<a id="sym-1434188"></a>

## UE::Geometry::TCapsule3::Center

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 41 · function

```
const TVector<T> & UE::Geometry::TCapsule3::Center() const
```

Границы Ctags · строки 41–44

```
43 Возвращает Segment.Center
```

<a id="sym-1434189"></a>

## UE::Geometry::TCapsule3::Direction

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 47 · function

```
const TVector<T> & UE::Geometry::TCapsule3::Direction() const
```

Границы Ctags · строки 47–50

```
49 Возвращает Segment.Direction
```

<a id="sym-1434190"></a>

## UE::Geometry::TCapsule3::Length

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 53 · function

```
T UE::Geometry::TCapsule3::Length() const
```

AST · строки 53–56

```
55 Возвращает (T)2 * Segment.Extent
```

<a id="sym-1434191"></a>

## UE::Geometry::TCapsule3::Extent

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 59 · function

```
T UE::Geometry::TCapsule3::Extent() const
```

AST · строки 59–62

```
61 Возвращает Segment.Extent
```

<a id="sym-1434192"></a>

## UE::Geometry::TCapsule3::Volume

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 65 · function

```
T UE::Geometry::TCapsule3::Volume() const
```

Возвращает результат Volume с аргументами Radius, Segment.Extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Volume(Radius, Segment.Extent)
```

<a id="sym-1434193"></a>

## UE::Geometry::TCapsule3::GetBounds

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 71 · function

```
TAxisAlignedBox3<T> UE::Geometry::TCapsule3::GetBounds() const
```

Возвращает результат Segment.GetBounds с аргументами Radius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Segment.GetBounds(Radius)
```

<a id="sym-1434194"></a>

## UE::Geometry::TCapsule3::GetOrientedBounds

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 77 · function

```
TOrientedBox3<T> UE::Geometry::TCapsule3::GetOrientedBounds() const
```

AST · строки 77–82

```
79 Возвращает TOrientedBox3<T>( TFrame3<T>(Segment.Center, Segment.Direction), TVector<T>(Radius, Radius, Segment.Extent))
```

<a id="sym-1434195"></a>

## UE::Geometry::TCapsule3::Contains

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 85 · function

```
bool UE::Geometry::TCapsule3::Contains(const TVector<T> & Point) const
```

AST · строки 85–89

```
87 Объявляет — T DistSqr = Segment.DistanceSquared(Point);
88 Возвращает DistSqr <= Radius * Radius
```

<a id="sym-1434196"></a>

## UE::Geometry::TCapsule3::DistanceSquared

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 95 · function

```
T UE::Geometry::TCapsule3::DistanceSquared(const TVector<T> & Point) const
```

AST · строки 95–99

```
97 Объявляет — const T PosDistance = TMathUtil<T>::Max(SignedDistance(Point), (T)0);
98 Возвращает PosDistance * PosDistance
```

<a id="sym-1434197"></a>

## UE::Geometry::TCapsule3::SignedDistance

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 104 · function

```
T UE::Geometry::TCapsule3::SignedDistance(const TVector<T> & Point) const
```

AST · строки 104–108

```
106 Объявляет — T SqrDist = Segment.DistanceSquared(Point);
107 Возвращает TMathUtil<T>::Sqrt(SqrDist) - Radius
```

<a id="sym-1434198"></a>

## UE::Geometry::TCapsule3::Volume

Source/Runtime/GeometryCore/Public/CapsuleTypes.h, строка 115 · function

```
T UE::Geometry::TCapsule3::Volume(T Radius,T Extent)
```

AST · строки 115–121

```
117 Объявляет — T PiRadSqr = TMathUtil<T>::Pi * Radius * Radius;
118 Возвращает (PiRadSqr * ((T)2 * Extent)) + // cylinder vol = (pi*r^2)*length ((T)(4.0 / 3.0) * PiRadSqr * Radius)
```

<a id="sym-1434199"></a>

## UE::Geometry::TCircle2::TCircle2

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 25 · function

```
UE::Geometry::TCircle2::TCircle2()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1434200"></a>

## UE::Geometry::TCircle2::TCircle2

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 27 · function

```
UE::Geometry::TCircle2::TCircle2(const RealType & RadiusIn)
```

AST · строки 27–31

```
29 Записывает в Center значение TVector2<RealType>(0, 0)
30 Записывает в Radius значение RadiusIn
```

<a id="sym-1434201"></a>

## UE::Geometry::TCircle2::TCircle2

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 33 · function

```
UE::Geometry::TCircle2::TCircle2(const TVector2<RealType> & CenterIn,const RealType & RadiusIn)
```

AST · строки 33–37

```
35 Записывает в Center значение CenterIn
36 Записывает в Radius значение RadiusIn
```

<a id="sym-1434202"></a>

## UE::Geometry::TCircle2::GetCircumference

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 40 · function

```
RealType UE::Geometry::TCircle2::GetCircumference() const
```

AST · строки 40–43

```
42 Возвращает TMathUtil<RealType>::TwoPi * Radius
```

<a id="sym-1434203"></a>

## UE::Geometry::TCircle2::SetCircumference

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 44 · function

```
void UE::Geometry::TCircle2::SetCircumference(RealType NewCircumference)
```

AST · строки 44–47

```
46 Записывает в Radius значение NewCircumference / TMathUtil<RealType>::TwoPi
```

<a id="sym-1434204"></a>

## UE::Geometry::TCircle2::GetDiameter

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 50 · function

```
RealType UE::Geometry::TCircle2::GetDiameter() const
```

AST · строки 50–53

```
52 Возвращает (RealType)2 * Radius
```

<a id="sym-1434205"></a>

## UE::Geometry::TCircle2::SetDiameter

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 54 · function

```
void UE::Geometry::TCircle2::SetDiameter(RealType NewDiameter)
```

AST · строки 54–57

```
56 Записывает в Radius значение NewDiameter * (RealType)0.5
```

<a id="sym-1434206"></a>

## UE::Geometry::TCircle2::GetArea

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 59 · function

```
RealType UE::Geometry::TCircle2::GetArea() const
```

AST · строки 59–62

```
61 Возвращает TMathUtil<RealType>::Pi * Radius * Radius
```

<a id="sym-1434207"></a>

## UE::Geometry::TCircle2::SetArea

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 63 · function

```
void UE::Geometry::TCircle2::SetArea(RealType NewArea)
```

AST · строки 63–66

```
65 Записывает в Radius значение TMathUtil<RealType>::Sqrt(NewArea / TMathUtil<RealType>::Pi)
```

<a id="sym-1434208"></a>

## UE::Geometry::TCircle2::GetCurvature

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 69 · function

```
RealType UE::Geometry::TCircle2::GetCurvature() const
```

AST · строки 69–72

```
71 Возвращает (RealType)1 / Radius
```

<a id="sym-1434209"></a>

## UE::Geometry::TCircle2::GetSignedCurvature

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 74 · function

```
RealType UE::Geometry::TCircle2::GetSignedCurvature() const
```

AST · строки 74–77

```
76 Возвращает (bIsReversed) ? ((RealType)-1 / Radius) : ((RealType)1 / Radius)
```

<a id="sym-1434210"></a>

## UE::Geometry::TCircle2::GetPointFromAngleD

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 80 · function

```
TVector2<RealType> UE::Geometry::TCircle2::GetPointFromAngleD(RealType AngleDeg) const
```

Возвращает результат GetPointFromAngleR с аргументами AngleDeg * TMathUtil<RealType>::DegToRad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает GetPointFromAngleR(AngleDeg * TMathUtil<RealType>::DegToRad)
```

<a id="sym-1434211"></a>

## UE::Geometry::TCircle2::GetPointFromAngleR

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 85 · function

```
TVector2<RealType> UE::Geometry::TCircle2::GetPointFromAngleR(RealType AngleRad) const
```

AST · строки 85–89

```
87 Объявляет — RealType c = TMathUtil<RealType>::Cos(AngleRad), s = TMathUtil<RealType>::Sin(AngleRad);
88 Возвращает TVector2<RealType>(Center.X + c*Radius, Center.Y + s*Radius)
```

<a id="sym-1434212"></a>

## UE::Geometry::TCircle2::GetPointFromUnitParameter

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 92 · function

```
TVector2<RealType> UE::Geometry::TCircle2::GetPointFromUnitParameter(RealType UnitParam) const
```

AST · строки 92–96

```
94 Объявляет — RealType AngleRad = ((bIsReversed) ? (-UnitParam) : (UnitParam)) * TMathUtil<RealType>::TwoPi;
95 Возвращает GetPointFromAngleR(AngleRad)
```

<a id="sym-1434213"></a>

## UE::Geometry::TCircle2::IsInside

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 99 · function

```
bool UE::Geometry::TCircle2::IsInside(const TVector2<RealType> & Point) const
```

AST · строки 99–102

```
101 Возвращает Center.DistanceSquared(Point) < Radius*Radius
```

<a id="sym-1434214"></a>

## UE::Geometry::TCircle2::IsInsideOrOn

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 104 · function

```
bool UE::Geometry::TCircle2::IsInsideOrOn(const TVector2<RealType> & Point) const
```

AST · строки 104–107

```
106 Возвращает TVector2<RealType>::DistSquared(Center, Point) <= Radius*Radius
```

<a id="sym-1434215"></a>

## UE::Geometry::TCircle2::SignedDistance

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 109 · function

```
RealType UE::Geometry::TCircle2::SignedDistance(const TVector2<RealType> & Point) const
```

AST · строки 109–112

```
111 Возвращает Center.Distance(Point) - Radius
```

<a id="sym-1434216"></a>

## UE::Geometry::TCircle2::Distance

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 114 · function

```
RealType UE::Geometry::TCircle2::Distance(const TVector2<RealType> & Point) const
```

AST · строки 114–117

```
116 Возвращает TMathUtil<RealType>::Abs(Center.Distance(Point) - Radius)
```

<a id="sym-1434217"></a>

## UE::Geometry::TCircle2::GetBoundingBox

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 120 · function

```
TAxisAlignedBox2<RealType> UE::Geometry::TCircle2::GetBoundingBox() const
```

AST · строки 120–125

```
122 Возвращает TAxisAlignedBox2<RealType>( TVector2<RealType>(Center.X - Radius, Center.Y - Radius), TVector2<RealType>(Center.X + Radius, Center.Y + Radius))
```

<a id="sym-1434218"></a>

## UE::Geometry::TCircle2::GetBoundingPolygonRadius

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 128 · function

```
RealType UE::Geometry::TCircle2::GetBoundingPolygonRadius(int NumSides) const
```

AST · строки 128–132

```
130 Объявляет — RealType DeltaAngle = (TMathUtil<RealType>::TwoPi / (RealType)NumSides) / (RealType)2;
131 Возвращает Radius / TMathUtil<RealType>::Cos(DeltaAngle)
```

<a id="sym-1434219"></a>

## UE::Geometry::TCircle3::TCircle3

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 152 · function

```
UE::Geometry::TCircle3::TCircle3()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1434220"></a>

## UE::Geometry::TCircle3::TCircle3

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 154 · function

```
UE::Geometry::TCircle3::TCircle3(const RealType & RadiusIn)
```

Выполняет присваивание Radius из RadiusIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в Radius значение RadiusIn
```

<a id="sym-1434221"></a>

## UE::Geometry::TCircle3::TCircle3

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 159 · function

```
UE::Geometry::TCircle3::TCircle3(const TVector<RealType> & CenterIn,const RealType & RadiusIn)
```

AST · строки 159–163

```
161 Записывает в Frame.Origin значение CenterIn
162 Записывает в Radius значение RadiusIn
```

<a id="sym-1434222"></a>

## UE::Geometry::TCircle3::TCircle3

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 165 · function

```
UE::Geometry::TCircle3::TCircle3(const TFrame3<RealType> & FrameIn,const RealType & RadiusIn)
```

AST · строки 165–169

```
167 Записывает в Frame значение FrameIn
168 Записывает в Radius значение RadiusIn
```

<a id="sym-1434223"></a>

## UE::Geometry::TCircle3::GetCenter

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 172 · function

```
const TVector<RealType> & UE::Geometry::TCircle3::GetCenter() const
```

Границы Ctags · строки 172–175

```
174 Возвращает Frame.Origin
```

<a id="sym-1434224"></a>

## UE::Geometry::TCircle3::GetNormal

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 177 · function

```
TVector<RealType> UE::Geometry::TCircle3::GetNormal() const
```

Возвращает результат Frame.Z без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Frame.Z()
```

<a id="sym-1434225"></a>

## UE::Geometry::TCircle3::GetCircumference

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 183 · function

```
RealType UE::Geometry::TCircle3::GetCircumference() const
```

AST · строки 183–186

```
185 Возвращает TMathUtil<RealType>::TwoPi * Radius
```

<a id="sym-1434226"></a>

## UE::Geometry::TCircle3::SetCircumference

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 187 · function

```
void UE::Geometry::TCircle3::SetCircumference(RealType NewCircumference)
```

AST · строки 187–190

```
189 Записывает в Radius значение NewCircumference / TMathUtil<RealType>::TwoPi
```

<a id="sym-1434227"></a>

## UE::Geometry::TCircle3::GetDiameter

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 193 · function

```
RealType UE::Geometry::TCircle3::GetDiameter() const
```

AST · строки 193–196

```
195 Возвращает (RealType)2 * Radius
```

<a id="sym-1434228"></a>

## UE::Geometry::TCircle3::SetDiameter

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 197 · function

```
void UE::Geometry::TCircle3::SetDiameter(RealType NewDiameter)
```

AST · строки 197–200

```
199 Записывает в Radius значение NewDiameter * (RealType)0.5
```

<a id="sym-1434229"></a>

## UE::Geometry::TCircle3::GetArea

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 202 · function

```
RealType UE::Geometry::TCircle3::GetArea() const
```

AST · строки 202–205

```
204 Возвращает TMathUtil<RealType>::Pi * Radius * Radius
```

<a id="sym-1434230"></a>

## UE::Geometry::TCircle3::SetArea

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 206 · function

```
void UE::Geometry::TCircle3::SetArea(RealType NewArea)
```

AST · строки 206–209

```
208 Записывает в Radius значение TMathUtil<RealType>::Sqrt(NewArea / TMathUtil<RealType>::Pi)
```

<a id="sym-1434231"></a>

## UE::Geometry::TCircle3::GetCurvature

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 212 · function

```
RealType UE::Geometry::TCircle3::GetCurvature() const
```

AST · строки 212–215

```
214 Возвращает (RealType)1 / Radius
```

<a id="sym-1434232"></a>

## UE::Geometry::TCircle3::GetSignedCurvature

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 217 · function

```
RealType UE::Geometry::TCircle3::GetSignedCurvature() const
```

AST · строки 217–220

```
219 Возвращает (bIsReversed) ? ((RealType)-1 / Radius) : ((RealType)1 / Radius)
```

<a id="sym-1434233"></a>

## UE::Geometry::TCircle3::GetPointFromAngleD

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 223 · function

```
TVector<RealType> UE::Geometry::TCircle3::GetPointFromAngleD(RealType AngleDeg) const
```

Возвращает результат GetPointFromAngleR с аргументами AngleDeg * TMathUtil<RealType>::DegToRad. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает GetPointFromAngleR(AngleDeg * TMathUtil<RealType>::DegToRad)
```

<a id="sym-1434234"></a>

## UE::Geometry::TCircle3::GetPointFromAngleR

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 228 · function

```
TVector<RealType> UE::Geometry::TCircle3::GetPointFromAngleR(RealType AngleRad) const
```

AST · строки 228–232

```
230 Объявляет — RealType c = TMathUtil<RealType>::Cos(AngleRad), s = TMathUtil<RealType>::Sin(AngleRad);
231 Возвращает Frame.FromPlaneUV(TVector2<RealType>(Radius*c, Radius*s), 2)
```

<a id="sym-1434235"></a>

## UE::Geometry::TCircle3::GetPointFromUnitParameter

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 234 · function

```
TVector<RealType> UE::Geometry::TCircle3::GetPointFromUnitParameter(RealType UnitParam) const
```

AST · строки 234–238

```
236 Объявляет — RealType AngleRad = ((bIsReversed) ? (-UnitParam) : (UnitParam)) * TMathUtil<RealType>::TwoPi;
237 Возвращает GetPointFromAngleR(AngleRad)
```

<a id="sym-1434236"></a>

## UE::Geometry::TCircle3::ClosestPoint

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 243 · function

```
TVector<RealType> UE::Geometry::TCircle3::ClosestPoint(const TVector<RealType> & QueryPoint) const
```

AST · строки 243–259

```
245 Объявляет — const TVector<RealType>& Center = Frame.Origin;
246 Объявляет — TVector<RealType> Normal = Frame.GetAxis(2);
248 Объявляет — TVector<RealType> PointDelta = QueryPoint - Center;
249 Объявляет — TVector<RealType> DeltaInPlane = PointDelta - Normal.Dot(PointDelta)*Normal;
250 Объявляет — RealType OriginDist = DeltaInPlane.Length();
251 Если (OriginDist > (RealType)0)
253   Возвращает Center + (Radius / OriginDist)*DeltaInPlane
255 Иначе
257   Возвращает Frame.Origin + Radius * Frame.GetAxis(0)
```

<a id="sym-1434237"></a>

## UE::Geometry::TCircle3::DistanceSquared

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 262 · function

```
RealType UE::Geometry::TCircle3::DistanceSquared(const TVector<RealType> & Point) const
```

AST · строки 262–265

```
264 Возвращает Point.DistanceSquared(ClosestPoint(Point))
```

<a id="sym-1434238"></a>

## UE::Geometry::TCircle3::Distance

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 267 · function

```
RealType UE::Geometry::TCircle3::Distance(const TVector<RealType> & Point) const
```

AST · строки 267–270

```
269 Возвращает TMathUtil<RealType>::Sqrt(DistanceSquared(Point))
```

<a id="sym-1434239"></a>

## UE::Geometry::TCircle3::GetBoundingBox

Source/Runtime/GeometryCore/Public/CircleTypes.h, строка 272 · function

```
TOrientedBox3<RealType> UE::Geometry::TCircle3::GetBoundingBox() const
```

AST · строки 272–275

```
274 Возвращает TOrientedBox3<RealType>(Frame, TVector<RealType>(Radius, Radius, 0))
```

<a id="sym-1434240"></a>

## UE::Geometry::FaceNormalClustering::FClusterOptions::SetNormalAngleToleranceInDegrees

Source/Runtime/GeometryCore/Public/Clustering/FaceNormalClustering.h, строка 25 · function

```
void UE::Geometry::FaceNormalClustering::FClusterOptions::SetNormalAngleToleranceInDegrees(double ToleranceInDegrees)
```

AST · строки 25–28

```
27 Записывает в NormalOneMinusCosTolerance значение 1 - FMathd::Cos(FMathd::DegToRad * ToleranceInDegrees)
```

<a id="sym-1434241"></a>

## UE::Geometry::FaceNormalClustering::ComputeMeshPolyGroupsFromClusters

Source/Runtime/GeometryCore/Public/Clustering/FaceNormalClustering.h, строка 39 · prototype

```
void UE::Geometry::FaceNormalClustering::ComputeMeshPolyGroupsFromClusters(FDynamicMesh3 & Mesh,TArray<TArray<int32>> & OutPolyGroups,const FClusterOptions & Options,TSet<int32> * IgnoreEdges=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432325)

Комментарий исходника

```
Find Mesh PolyGroups by clustering neighboring faces (or polygroups) with similar normals.

@param Mesh				The Mesh to operate on
@param OutPolyGroups		An array holding the array-of-triangle-IDs for each found PolyGroup
@param Options			Options controlling the tolerances used for clustering
@param IgnoreEdges		Optional set of edges that clusters should not be merged across
```

<a id="sym-1434242"></a>

## UE::Geometry::FaceNormalClustering::ComputeClusterCornerVertices

Source/Runtime/GeometryCore/Public/Clustering/FaceNormalClustering.h, строка 49 · prototype

```
void UE::Geometry::FaceNormalClustering::ComputeClusterCornerVertices(FDynamicMesh3 & Mesh,TArray<int32> & OutCornerVertices,const FClusterOptions & Options,TSet<int32> * IgnoreEdges=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432326)

Комментарий исходника

```
Find the vertices at the corners of face clusters -- i.e., vertices which touch faces from three or more clusters

@param Mesh				The Mesh to operate on
@param OutCornerVertices	All vertices which touch at least three clusters
@param Options			Options controlling the tolerances used for clustering
@param IgnoreEdges		Optional set of edges that clusters should not be merged across
```

<a id="sym-1434243"></a>

## UE::Geometry::TClusterCenterArray::SetNumZeroed

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 35 · function

```
void UE::Geometry::TClusterCenterArray::SetNumZeroed(uint32 Num)
```

AST с фрагментами · строки 35–50

```
37 Ветка препроцессора — #if PLATFORM_SUPPORT_FLOATING_INTERLOCKED_ADD
38   Если (bUseAtomicType)
40     Цикл — for (uint32 ComponentIndex = 0; ComponentIndex < TVectorType::NumComponents; ++ComponentIndex)
42       Вызывает AtomicValues[ComponentIndex].SetNumZeroed(Num)
45   Фрагмент с неоднозначным синтаксисом — else
48 Вызывает Values.SetNumZeroed(Num)
```

<a id="sym-1434244"></a>

## UE::Geometry::TClusterCenterArray::Assign

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 52 · function

```
void UE::Geometry::TClusterCenterArray::Assign(int32 Index,const TVectorType & In)
```

AST с фрагментами · строки 52–67

```
54 Ветка препроцессора — #if PLATFORM_SUPPORT_FLOATING_INTERLOCKED_ADD
55   Если (bUseAtomicType)
57     Цикл — for (uint32 ComponentIndex = 0; ComponentIndex < TVectorType::NumComponents; ++ComponentIndex)
59       Записывает в AtomicValues[ComponentIndex][Index] значение In[ComponentIndex]
62   Фрагмент с неоднозначным синтаксисом — else
65 Записывает в Values[Index] значение In
```

<a id="sym-1434245"></a>

## UE::Geometry::TClusterCenterArray::DivideBy

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 69 · function

```
TVectorType UE::Geometry::TClusterCenterArray::DivideBy(int32 Index,int32 InDivider)
```

AST с фрагментами · строки 69–88

```
71 Операция — typedef typename TVectorType::FReal NumericType;
73 Ветка препроцессора — #if PLATFORM_SUPPORT_FLOATING_INTERLOCKED_ADD
74   Если (bUseAtomicType)
76     Объявляет — TVectorType Out;
77     Цикл — for (uint32 ComponentIndex = 0; ComponentIndex < TVectorType::NumComponents; ++ComponentIndex)
79       Записывает в Out[ComponentIndex] значение NumericType(AtomicValues[ComponentIndex][Index]) / NumericType(InDivider)
81     Возвращает Out
83   Фрагмент с неоднозначным синтаксисом — else
86 Возвращает Values[Index] / NumericType(InDivider)
```

<a id="sym-1434246"></a>

## UE::Geometry::TClusterCenterArray::Accumulate

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 90 · function

```
void UE::Geometry::TClusterCenterArray::Accumulate(int32 Index,const TVectorType & In)
```

AST с фрагментами · строки 90–105

```
92 Ветка препроцессора — #if PLATFORM_SUPPORT_FLOATING_INTERLOCKED_ADD
93   Если (bUseAtomicType)
95     Цикл — for (uint32 ComponentIndex = 0; ComponentIndex < TVectorType::NumComponents; ++ComponentIndex)
97       Вызывает AtomicValues[ComponentIndex][Index].fetch_add(In[ComponentIndex])
100   Фрагмент с неоднозначным синтаксисом — else
103 Обновляет Values[Index] операцией += с In
```

<a id="sym-1434247"></a>

## UE::Geometry::TClusterCenterArray::RemoveAtSwap

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 107 · function

```
void UE::Geometry::TClusterCenterArray::RemoveAtSwap(size_t Index,EAllowShrinking AllowShrinking)
```

AST с фрагментами · строки 107–122

```
109 Ветка препроцессора — #if PLATFORM_SUPPORT_FLOATING_INTERLOCKED_ADD
110   Если (bUseAtomicType)
112     Цикл — for (uint32 ComponentIndex = 0; ComponentIndex < TVectorType::NumComponents; ++ComponentIndex)
114       Вызывает AtomicValues[ComponentIndex].RemoveAtSwap(Index, AllowShrinking)
117   Фрагмент с неоднозначным синтаксисом — else
120 Вызывает Values.RemoveAtSwap(Index, AllowShrinking)
```

<a id="sym-1434248"></a>

## UE::Geometry::FClusterKMeans::ComputeClusters

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 154 · function

```
int32 UE::Geometry::FClusterKMeans::ComputeClusters(TArrayView<const TVectorType> PointsToCluster,int32 NumClusters,TArrayView<const TVectorType> InitialCenters=TArrayView<const TVectorType> (),TArray<TVectorType> * OutClusterCenters=nullptr)
```

AST · строки 154–346

```
159 Объявляет — constexpr bool bRunParallelIfCompatible = PLATFORM_SUPPORT_FLOATING_INTERLOCKED_ADD && bRunParallel && std::atomic<typename TVectorType::FReal>::is_always_lock_free;
161 Если (PointsToCluster.IsEmpty())
164   Возвращает 0
168 Объявляет — TArray<TVectorType> LocalCenters;
169 Объявляет — TArray<TVectorType>* UseCenters = &LocalCenters;
170 Если (OutClusterCenters)
172   Записывает в UseCenters значение OutClusterCenters
173   Вызывает UseCenters->Reset()
175 Если (InitialCenters.IsEmpty())
177   Объявляет — TArray<int32> Ordering;
178   Объявляет — const int32 OrderingNum = PointsToCluster.Num();
179   Вызывает Ordering.SetNumUninitialized(OrderingNum)
180   Цикл — for (int32 Idx = 0; Idx < OrderingNum; ++Idx)
182     Записывает в Ordering[Idx] значение Idx
185   Записывает в NumClusters значение FMath::Min(PointsToCluster.Num(), NumClusters)
186   Вызывает UseCenters->Reserve(NumClusters)
187   Объявляет — FRandomStream RandomStream(RandomSeed);
188   Цикл — for (int32 Idx = 0; Idx < NumClusters; ++Idx)
190     Вызывает Swap(Ordering[Idx], Ordering[Idx + RandomStream.RandHelper(OrderingNum - Idx)])
191     Вызывает UseCenters->Add(PointsToCluster[Ordering[Idx]])
194 Иначе
198   Вызывает UseCenters->Append(InitialCenters)
201 Записывает в NumClusters значение UseCenters->Num()
202 Вызывает ClusterIDs.Init(-1, PointsToCluster.Num())
203 Вызывает ClusterSizes.SetNumZeroed(NumClusters)
205 Если (NumClusters == 0)
207   Возвращает NumClusters
209 Иначе
209   Если (NumClusters == 1)
211     Цикл — for (int32 PointIdx = 0; PointIdx < PointsToCluster.Num(); ++PointIdx)
213       Записывает в ClusterIDs[PointIdx] значение 0
215     Записывает в ClusterSizes[0] значение PointsToCluster.Num()
216     Возвращает NumClusters
220 Объявляет — TClusterCenterArray<TVectorType, bRunParallelIfCompatible> NextCenters;
221 Вызывает NextCenters.SetNumZeroed(NumClusters)
223 Объявляет — TArray<int32> ClusterIDRemap;
225 Объявляет — int32 UseMaxIterations = FMath::Max(1, MaxIterations);
226 Цикл — for (int32 Iterations = 0; Iterations < UseMaxIterations; ++Iterations)
228   Объявляет — bool bClustersChanged = Iterations == 0;
229   Если (bRunParallelIfCompatible)
231     Вызывает ParallelFor(PointsToCluster.Num(), [ this, Iterations, &PointsToCluster, &NextCenters, &UseCenters, &bClustersChanged ] (uint32 PointIdx) { const TVectorType& Point = PointsToCluster[PointIdx]; double ClosestDistSq = (double)UE::Geometry::DistanceSquared(Point, (*UseCenters)[0]); int32 ClosestCenter = 0; for (int32 CenterIdx = 1; CenterIdx < UseCenters->Num(); ++CenterIdx) { double DistSq = UE::Geometry::DistanceSquared(PointsToCluster[PointIdx], (*UseCenters)[CenterIdx]); if (DistSq < ClosestDistSq) { ClosestDistSq = DistSq; ClosestCenter = CenterIdx; } } ClusterSizes[ClosestCenter]++; if (Iterations > 0) { int32 OldClusterID = ClusterIDs[PointIdx]; ClusterSizes[OldClusterID]--; if (OldClusterID != ClosestCenter) { bClustersChanged = true; } } ClusterIDs[PointIdx] = ClosestCenter; NextCenters.Accumulate(ClosestCenter, Point); })
269   Иначе
271     Цикл — for (int32 PointIdx = 0; PointIdx < PointsToCluster.Num(); ++PointIdx)
273       Объявляет — const TVectorType& Point = PointsToCluster[PointIdx];
274       Объявляет — double ClosestDistSq = (double)DistanceSquared(Point, (*UseCenters)[0]);
275       Объявляет — int32 ClosestCenter = 0;
276       Цикл — for (int32 CenterIdx = 1; CenterIdx < UseCenters->Num(); ++CenterIdx)
278         Объявляет — double DistSq = DistanceSquared(PointsToCluster[PointIdx], (*UseCenters)[CenterIdx]);
279         Если (DistSq < ClosestDistSq)
281           Записывает в ClosestDistSq значение DistSq
282           Записывает в ClosestCenter значение CenterIdx
286       Операция — ClusterSizes[ClosestCenter]++
287       Если (Iterations > 0)
289         Объявляет — int32 OldClusterID = ClusterIDs[PointIdx];
290         Операция — ClusterSizes[OldClusterID]--
291         Если (OldClusterID != ClosestCenter)
293           Записывает в bClustersChanged значение true
297       Записывает в ClusterIDs[PointIdx] значение ClosestCenter
298       Вызывает NextCenters.Accumulate(ClosestCenter, Point)
303   Если (!bClustersChanged)
305     Выходит из ближайшего цикла или switch — break;
309   Объявляет — bool bDeletedClusters = false;
310   Цикл — for (int32 ClusterIdx = 0; ClusterIdx < UseCenters->Num(); ++ClusterIdx)
312     Если (ClusterSizes[ClusterIdx] > 0)
314       Записывает в (*UseCenters)[ClusterIdx] значение NextCenters.DivideBy(ClusterIdx, int32(ClusterSizes[ClusterIdx]))
315       Вызывает NextCenters.Assign(ClusterIdx, TVectorType::ZeroVector)
317     Иначе
319       Если (!bDeletedClusters)
321         Вызывает ClusterIDRemap.SetNumUninitialized(UseCenters->Num(), EAllowShrinking::No)
322         Цикл — for (int32 Idx = 0; Idx < UseCenters->Num(); ++Idx)
324           Записывает в ClusterIDRemap[Idx] значение Idx
327       Записывает в bDeletedClusters значение true
328       Записывает в ClusterIDRemap[ClusterSizes.Num() - 1] значение ClusterIdx
329       Вызывает ClusterSizes.RemoveAtSwap(ClusterIdx, EAllowShrinking::No)
330       Вызывает UseCenters->RemoveAtSwap(ClusterIdx, EAllowShrinking::No)
331       Вызывает NextCenters.RemoveAtSwap(ClusterIdx, EAllowShrinking::No)
334   Если (bDeletedClusters)
336     Вызывает checkSlow(!ClusterSizes.IsEmpty())
337     Вызывает checkSlow(ClusterSizes.Num() == UseCenters->Num())
338     Перебор — for (int32& ClusterID : ClusterIDs)
340       Записывает в ClusterID значение ClusterIDRemap[ClusterID]
345 Возвращает ClusterSizes.Num()
```

<a id="sym-1434249"></a>

## UE::Geometry::FClusterKMeans::ComputeClusters::__anonae53fd2e0102

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 240 · function

```
UE::Geometry::FClusterKMeans::ComputeClusters::__anonae53fd2e0102(uint32 PointIdx)
```

Лямбда AST · строки 240–267

```
232 Захват лямбды — [ this, Iterations, &PointsToCluster, &NextCenters, &UseCenters, &bClustersChanged ]
241 Объявляет — const TVectorType& Point = PointsToCluster[PointIdx];
242 Объявляет — double ClosestDistSq = (double)UE::Geometry::DistanceSquared(Point, (*UseCenters)[0]);
243 Объявляет — int32 ClosestCenter = 0;
244 Цикл — for (int32 CenterIdx = 1; CenterIdx < UseCenters->Num(); ++CenterIdx)
246   Объявляет — double DistSq = UE::Geometry::DistanceSquared(PointsToCluster[PointIdx], (*UseCenters)[CenterIdx]);
247   Если (DistSq < ClosestDistSq)
249     Записывает в ClosestDistSq значение DistSq
250     Записывает в ClosestCenter значение CenterIdx
254 Операция — ClusterSizes[ClosestCenter]++
255 Если (Iterations > 0)
257   Объявляет — int32 OldClusterID = ClusterIDs[PointIdx];
258   Операция — ClusterSizes[OldClusterID]--
259   Если (OldClusterID != ClosestCenter)
261     Записывает в bClustersChanged значение true
265 Записывает в ClusterIDs[PointIdx] значение ClosestCenter
266 Вызывает NextCenters.Accumulate(ClosestCenter, Point)
```

<a id="sym-1434250"></a>

## UE::Geometry::FClusterKMeans::GetUniformSpacedInitialCenters

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 352 · function

```
void UE::Geometry::FClusterKMeans::GetUniformSpacedInitialCenters(TArrayView<const TVectorType> PointsToCluster,int32 NumClusters,TArray<TVectorType> & OutCenters)
```

AST · строки 352–362

```
354 Объявляет — FPriorityOrderPoints OrderPoints;
355 Вызывает OrderPoints.ComputeUniformSpaced(PointsToCluster, TArrayView<const float>(), NumClusters)
356 Объявляет — int32 NumOut = FMath::Min(NumClusters, OrderPoints.Order.Num());
357 Вызывает OutCenters.Reset(NumOut)
358 Цикл — for (int32 OrderIdx = 0; OrderIdx < NumOut; ++OrderIdx)
360   Вызывает OutCenters.Add(PointsToCluster[OrderPoints.Order[OrderIdx]])
```

<a id="sym-1434251"></a>

## UE::Geometry::FClusterKMeans::GetClusters

Source/Runtime/GeometryCore/Public/Clustering/KMeans.h, строка 365 · prototype

```
void UE::Geometry::FClusterKMeans::GetClusters(TArray<TArray<int32>> & OutClusters)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432328)

<a id="sym-1434252"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::FNegativeSpaceSampleSettings

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 39 · prototype

```
UE::Geometry::FNegativeSpaceSampleSettings::FNegativeSpaceSampleSettings()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434253"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::FNegativeSpaceSampleSettings

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 40 · function

```
UE::Geometry::FNegativeSpaceSampleSettings::FNegativeSpaceSampleSettings(int32 TargetNumSamples,double MinSpacing,double ReduceRadiusMargin)
```

AST · строки 40–42

```
41 Инициализирует — : TargetNumSamples(TargetNumSamples), MinSpacing(MinSpacing), ReduceRadiusMargin(ReduceRadiusMargin)
42 Пустое тело функции.
```

<a id="sym-1434254"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::ApplyDefaults

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 62 · function

```
void UE::Geometry::FNegativeSpaceSampleSettings::ApplyDefaults(EConfigDefaults Settings=EConfigDefaults::Latest)
```

AST · строки 62–70

```
64 Записывает в SampleMethod значение ESampleMethod::NavigableVoxelSearch
65 Записывает в MarchingCubesGridScale значение 1.0
66 Записывает в MaxVoxelsPerDim значение 1024
67 Записывает в MinSpacing значение 0.0
68 Записывает в TargetNumSamples значение 0
69 Записывает в VoxelExpandBoundsFactor значение UE_DOUBLE_KINDA_SMALL_NUMBER
```

<a id="sym-1434255"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::GetAppliedScaleFactor

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 124 · function

```
double UE::Geometry::FNegativeSpaceSampleSettings::GetAppliedScaleFactor() const
```

AST · строки 124–127

```
126 Возвращает AppliedScaleFactor
```

<a id="sym-1434256"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::Rescale

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 130 · function

```
void UE::Geometry::FNegativeSpaceSampleSettings::Rescale(double ScaleFactor)
```

Передаёт управление RescaleSettings с аргументами ScaleFactor. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает RescaleSettings(ScaleFactor)
```

<a id="sym-1434257"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::SetResultTransform

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 135 · function

```
void UE::Geometry::FNegativeSpaceSampleSettings::SetResultTransform(FTransform InResultTransform)
```

AST · строки 135–139

```
137 Вызывает RescaleSettings(ResultTransform.GetScale3D().X / InResultTransform.GetScale3D().X)
138 Записывает в ResultTransform значение InResultTransform
```

<a id="sym-1434258"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::GetResultTransform

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 140 · function

```
FTransform UE::Geometry::FNegativeSpaceSampleSettings::GetResultTransform() const
```

AST · строки 140–143

```
142 Возвращает ResultTransform
```

<a id="sym-1434259"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::Sanitize

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 146 · function

```
void UE::Geometry::FNegativeSpaceSampleSettings::Sanitize()
```

AST · строки 146–154

```
148 Записывает в TargetNumSamples значение FMath::Max(1, TargetNumSamples)
149 Записывает в MinSpacing значение FMath::Max(0.0, MinSpacing)
150 Записывает в ReduceRadiusMargin значение FMath::Max(0.0, ReduceRadiusMargin)
151 Записывает в MinRadius значение FMath::Max(0.0, MinRadius)
152 Записывает в MaxVoxelsPerDim значение FMath::Clamp(MaxVoxelsPerDim, 4, 1290)
153 Записывает в MinCustomMarginScale значение FMath::Clamp(MinCustomMarginScale, .1, 1.0)
```

<a id="sym-1434260"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::ObstacleDistance

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 157 · function

```
double UE::Geometry::FNegativeSpaceSampleSettings::ObstacleDistance(const FVector3d & LocalPos) const
```

AST · строки 157–163

```
159 Вызывает checkSlow(OptionalObstacleSDF)
160 Объявляет — FVector3d WorldPos = ResultTransform.TransformPosition(LocalPos);
161 Объявляет — double WorldSD = OptionalObstacleSDF(WorldPos);
162 Возвращает WorldSD * AppliedScaleFactor
```

<a id="sym-1434261"></a>

## UE::Geometry::FNegativeSpaceSampleSettings::RescaleSettings

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 173 · function

```
void UE::Geometry::FNegativeSpaceSampleSettings::RescaleSettings(double ScaleFactor)
```

AST · строки 173–179

```
175 Обновляет MinSpacing операцией *= с ScaleFactor
176 Обновляет ReduceRadiusMargin операцией *= с ScaleFactor
177 Обновляет MinRadius операцией *= с ScaleFactor
178 Обновляет AppliedScaleFactor операцией *= с ScaleFactor
```

<a id="sym-1434262"></a>

## UE::Geometry::FSphereCovering::Num

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 187 · function

```
int32 UE::Geometry::FSphereCovering::Num() const
```

Возвращает результат Position.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Position.Num()
```

<a id="sym-1434263"></a>

## UE::Geometry::FSphereCovering::GetCenter

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 192 · function

```
FVector3d UE::Geometry::FSphereCovering::GetCenter(int32 Idx) const
```

Возвращает результат индексирования Position значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Position.

AST · строки 192–195

```
194 Возвращает Position[Idx]
```

<a id="sym-1434264"></a>

## UE::Geometry::FSphereCovering::GetRadius

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 197 · function

```
double UE::Geometry::FSphereCovering::GetRadius(int32 Idx) const
```

Возвращает результат индексирования Radius значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Radius.

AST · строки 197–200

```
199 Возвращает Radius[Idx]
```

<a id="sym-1434265"></a>

## UE::Geometry::FSphereCovering::SetRadius

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 202 · function

```
void UE::Geometry::FSphereCovering::SetRadius(int32 Idx,double UpdateRadius)
```

AST · строки 202–205

```
204 Записывает в Radius[Idx] значение UpdateRadius
```

<a id="sym-1434266"></a>

## UE::Geometry::FSphereCovering::AddNegativeSpace

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 212 · prototype

```
bool UE::Geometry::FSphereCovering::AddNegativeSpace(const TFastWindingTree<FDynamicMesh3> & Spatial,const FNegativeSpaceSampleSettings & Settings,bool bHasFlippedTriangles)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432335)

Комментарий исходника

```
Add spheres covering the negative space of the given fast winding tree
@param Spatial	Fast winding tree of the reference mesh, used to compute negative space
@param Settings	Settings controlling how negative space is computed
@param bHasFlippedTriangles	Whether the mesh referenced by Spatial has reversed triangle windings
@return true if any spheres were added
```

<a id="sym-1434267"></a>

## UE::Geometry::FSphereCovering::AddNegativeSpace

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 216 · function

```
bool UE::Geometry::FSphereCovering::AddNegativeSpace(const TFastWindingTree<FDynamicMesh3> & Spatial,const FNegativeSpaceSampleSettings & Settings)
```

Возвращает результат AddNegativeSpace с аргументами Spatial, Settings, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает AddNegativeSpace(Spatial, Settings, true)
```

<a id="sym-1434268"></a>

## UE::Geometry::FSphereCovering::Reset

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 221 · function

```
void UE::Geometry::FSphereCovering::Reset()
```

AST · строки 221–225

```
223 Вызывает Position.Reset()
224 Вызывает Radius.Reset()
```

<a id="sym-1434269"></a>

## UE::Geometry::FSphereCovering::Append

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 227 · function

```
void UE::Geometry::FSphereCovering::Append(const FSphereCovering & Other)
```

AST · строки 227–231

```
229 Вызывает Position.Append(Other.Position)
230 Вызывает Radius.Append(Other.Radius)
```

<a id="sym-1434270"></a>

## UE::Geometry::FSphereCovering::RemoveSmaller

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 234 · function

```
void UE::Geometry::FSphereCovering::RemoveSmaller(double MinRadius)
```

AST · строки 234–245

```
236 Цикл — for (int32 Idx = 0; Idx < Radius.Num(); ++Idx)
238   Если (Radius[Idx] < MinRadius)
240     Вызывает Radius.RemoveAtSwap(Idx, EAllowShrinking::No)
241     Вызывает Position.RemoveAtSwap(Idx, EAllowShrinking::No)
242     Операция — --Idx
```

<a id="sym-1434271"></a>

## UE::Geometry::FSphereCovering::AppendSpheres

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 247 · function

```
void UE::Geometry::FSphereCovering::AppendSpheres(TArrayView<const UE::Math::TSphere<double>> Spheres)
```

AST · строки 247–258

```
249 Объявляет — const int32 AddCount = Spheres.Num();
250 Объявляет — const int32 OrigCount = Position.Num();
251 Вызывает Position.SetNum(AddCount + OrigCount)
252 Вызывает Radius.SetNum(AddCount + OrigCount)
253 Цикл — for (int32 Idx = 0; Idx < AddCount; ++Idx)
255   Записывает в Position[Idx + OrigCount] значение Spheres[Idx].Center
256   Записывает в Radius[Idx + OrigCount] значение Spheres[Idx].W
```

<a id="sym-1434272"></a>

## UE::Geometry::FSphereCovering::AddSphere

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 260 · function

```
void UE::Geometry::FSphereCovering::AddSphere(FVector3d InCenter,double InRadius)
```

AST · строки 260–264

```
262 Вызывает Position.Add(InCenter)
263 Вызывает Radius.Add(InRadius)
```

<a id="sym-1434273"></a>

## UE::Geometry::FSphereCovering::ApplyTransform

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 268 · function

```
void UE::Geometry::FSphereCovering::ApplyTransform(const FTransform & Transform)
```

AST · строки 268–271

```
270 Вызывает TransformRange(0, Position.Num(), Transform)
```

<a id="sym-1434274"></a>

## UE::Geometry::FSphereCovering::AppendTransformed

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 275 · function

```
void UE::Geometry::FSphereCovering::AppendTransformed(const FSphereCovering & Other,const FTransform & Transform)
```

AST · строки 275–281

```
277 Объявляет — int32 AppendStart = Position.Num();
278 Вызывает Position.Append(Other.Position)
279 Вызывает Radius.Append(Other.Radius)
280 Вызывает TransformRange(AppendStart, Position.Num(), Transform)
```

<a id="sym-1434275"></a>

## UE::Geometry::FSphereCovering::TransformRange

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 289 · function

```
void UE::Geometry::FSphereCovering::TransformRange(const int32 Start,const int32 Max,const FTransform & Transform)
```

AST · строки 289–300

```
291 Цикл — for (int32 Idx = Start; Idx < Max; ++Idx)
293   Записывает в Position[Idx] значение Transform.TransformPosition(Position[Idx])
295 Объявляет — double RadiusScale = Transform.GetScale3D().GetAbsMin();
296 Цикл — for (int32 Idx = Start; Idx < Max; ++Idx)
298   Обновляет Radius[Idx] операцией *= с RadiusScale
```

<a id="sym-1434276"></a>

## UE::Geometry::FConvexDecomposition3::FConvexDecomposition3

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 310 · function

```
UE::Geometry::FConvexDecomposition3::FConvexDecomposition3()
```

AST · строки 310–312

```
310 Инициализирует — : ResultTransform(FTransformSRT3d::Identity())
311 Пустое тело функции.
```

<a id="sym-1434277"></a>

## UE::Geometry::FConvexDecomposition3::FConvexDecomposition3

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 314 · function

```
UE::Geometry::FConvexDecomposition3::FConvexDecomposition3(const FDynamicMesh3 & SourceMesh,bool bMergeEdges=true)
```

Передаёт управление InitializeFromMesh с аргументами SourceMesh, bMergeEdges. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает InitializeFromMesh(SourceMesh, bMergeEdges)
```

<a id="sym-1434278"></a>

## UE::Geometry::FConvexDecomposition3::FConvexDecomposition3

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 335 · function

```
UE::Geometry::FConvexDecomposition3::FConvexDecomposition3(const FDynamicMesh3 & SourceMesh,const FPreprocessMeshOptions & Options)
```

AST · строки 335–339

```
337 Записывает в ThickenAfterHullFailure значение Options.ThickenInputAfterHullFailure
338 Вызывает InitializeFromMesh(SourceMesh, Options)
```

<a id="sym-1434279"></a>

## UE::Geometry::FConvexDecomposition3::IsInputSolid

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 344 · function

```
bool UE::Geometry::FConvexDecomposition3::IsInputSolid()
```

AST · строки 344–351

```
346 Если (!ensureMsgf(Decomposition.Num() == 1 && !Decomposition[0].IsCompact(), TEXT("This method must be called after initializing with the input mesh, and before the decomposition has been computed.")))
348   Возвращает false
350 Возвращает Decomposition[0].InternalGeo.IsClosed()
```

<a id="sym-1434280"></a>

## UE::Geometry::FConvexDecomposition3::InitializeFromHulls

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 361 · prototype

```
void UE::Geometry::FConvexDecomposition3::InitializeFromHulls(int32 NumHulls,TFunctionRef<double (int32)> HullVolumes,TFunctionRef<int32 (int32)> HullNumVertices,TFunctionRef<FVector3d (int32,int32)> HullVertices,TArrayView<const TPair<int32,int32>> Proximity)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432404)

Комментарий исходника

```
Initialize from convex hulls allows the caller to only use the hull merging phase of the algorithm
@param NumHulls			Number of convex hulls in the initial decomposition
@param HullVolumes		Function from Hull Index -> Hull Volume
@param HullNumVertices	Function from Hull Index -> Hull Vertex Count
@param HullVertices		Function from Hull Index, Vertex Index -> Hull Vertex Position
@param Proximity			All the local proximities for the hulls. Hulls will not be merged unless they are connected by this proximity graph.
```

<a id="sym-1434281"></a>

## UE::Geometry::FConvexDecomposition3::InitializeProximityFromDecompositionBoundingBoxOverlaps

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 369 · prototype

```
void UE::Geometry::FConvexDecomposition3::InitializeProximityFromDecompositionBoundingBoxOverlaps(double BoundsExpandByMinDimFactor,double BoundsExpandByMaxDimFactor,double MinBoundsExpand)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432405)

Комментарий исходника

```
Create the proximity graph from the current decomposition, using bounding box overlaps. To consider non-overlapping proximity, the bounding boxes can be expanded by a factor of their own size or by an absolute amount.
@param BoundsExpandByMinDimFactor		Part bounds will be expanded by at least this factor of their own min dimension, before finding overlaps
@param BoundsExpandByMaxDimFactor		Part bounds will be expanded by at least this factor of their own max dimension, before finding overlaps
@param MinBoundsExpand					Part bounds will be expanded by at least this fixed amount, before finding overlaps
```

<a id="sym-1434282"></a>

## UE::Geometry::FConvexDecomposition3::InitializeFromMesh

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 371 · prototype

```
void UE::Geometry::FConvexDecomposition3::InitializeFromMesh(const FDynamicMesh3 & SourceMesh,bool bMergeEdges)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432379)

<a id="sym-1434283"></a>

## UE::Geometry::FConvexDecomposition3::InitializeFromMesh

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 372 · prototype

```
void UE::Geometry::FConvexDecomposition3::InitializeFromMesh(const FDynamicMesh3 & SourceMesh,const FPreprocessMeshOptions & Options)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432380)

<a id="sym-1434284"></a>

## UE::Geometry::FConvexDecomposition3::InitializeFromIndexMesh

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 381 · prototype

```
void UE::Geometry::FConvexDecomposition3::InitializeFromIndexMesh(TArrayView<const FVector3f> Vertices,TArrayView<const FIntVector> Faces,bool bMergeEdges,int32 FaceVertexOffset=0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432386)

Комментарий исходника

```
Initialize convex decomposition with a triangle index mesh
@param Vertices			Vertex buffer for mesh to decompose
@param Faces				Triangle buffer for mesh to decompose
@param bMergeEdges		Whether to attempt to weld matching edges before computing the convex hull; this can help the convex decomposition find better cutting planes for meshes that have boundaries e.g. due to seams
@param FaceVertexOffset	Indices from the Faces array are optionally offset by this value.  Useful e.g. to take slices of the multi-geometry vertex and face buffers of FGeometryCollection.
```

<a id="sym-1434285"></a>

## UE::Geometry::FConvexDecomposition3::InitializeFromIndexMesh

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 389 · prototype

```
void UE::Geometry::FConvexDecomposition3::InitializeFromIndexMesh(TArrayView<const FVector3f> Vertices,TArrayView<const FIntVector> Faces,const FPreprocessMeshOptions & Options,int32 FaceVertexOffset=0)
```

Комментарий исходника

```
Initialize convex decomposition with a triangle index mesh
@param Vertices			Vertex buffer for mesh to decompose
@param Faces				Triangle buffer for mesh to decompose
@param Options			Options for pre-processing the mesh before decomposition (e.g., to weld matching edges, thicken degenerate inputs, or to run a general pre-process lambda function)
@param FaceVertexOffset	Indices from the Faces array are optionally offset by this value.  Useful e.g. to take slices of the multi-geometry vertex and face buffers of FGeometryCollection.
```

<a id="sym-1434286"></a>

## UE::Geometry::FConvexDecomposition3::InitializeNegativeSpace

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 397 · prototype

```
bool UE::Geometry::FConvexDecomposition3::InitializeNegativeSpace(const FNegativeSpaceSampleSettings & Settings,TArrayView<const FVector3d> RequestedSamples=TArrayView<const FVector3d> ())
```

[Разбор связанной реализации](symbols-1433.md#sym-1432388)

Комментарий исходника

```
Find and set a new negative space that should be protected (clearing any existing). Uses the mesh passed on construction or to InitializeFromMesh or InitializeFromIndexMesh.
@param Settings	Settings to use to find the negative space
@param RequestedSamples Optional points where we should sample the negative space, in addition to spheres automatically added via the Settings. Settings still apply to filter (bAllowSamplesInsideMesh) and to determine sphere radii.
@return			False on failure -- e.g., if there was no mesh available
```

<a id="sym-1434287"></a>

## UE::Geometry::FConvexDecomposition3::AddCoveringToInitialNegativeSpace

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 405 · prototype

```
bool UE::Geometry::FConvexDecomposition3::AddCoveringToInitialNegativeSpace(const FSphereCovering & Covering,FMatrix CoveringToLocalSpace=FMatrix::Identity,double RadiusToLocalScale=1.)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432389)

Комментарий исходника

```
Add a sphere covering to existing negative space. Light-weight compared to InitializeNegativeSpace: Does not filter spheres that overlap or are inside the mesh geometry.
@param Covering The spheres to add.
@param CoveringToLocalSpace Matrix transform from input covering space to the local space of input convex decomposition geometry
@param RadiusToLocalScale Scale to transform sphere radii to the local space of the convex decomposition. Note spheres cannot be non-uniformly scaled in the local space.
```

<a id="sym-1434288"></a>

## UE::Geometry::FConvexDecomposition3::Compute

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 465 · prototype

```
void UE::Geometry::FConvexDecomposition3::Compute(int32 NumOutputHulls,int32 NumAdditionalSplits=10,double ErrorTolerance=0.0,double MinThicknessTolerance=0,int32 MaxOutputHulls=-1,bool bOnlySplitIfNegativeSpaceCovered=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432391)

Комментарий исходника

```
Compute a decomposition with the desired number of hulls
Note: A future version of this function may replace NumOutputHulls with MaxOutputHulls, but this version keeps both parameters for compatibility / consistent behavior.

@param NumOutputHulls		Number of convex hulls to use in the final convex decomposition
@param NumAdditionalSplits	How far to go beyond the target number of hulls when initially the mesh into pieces -- larger values will require more computation but can find better convex decompositions
@param ErrorTolerance		Stop splitting when hulls have error less than this (expressed in cm; will be cubed for volumetric error). Overrides NumOutputHulls if specified
@param MinThicknessTolerance	Optionally specify a minimum thickness (in cm) for convex parts; parts below this thickness will always be merged away. Overrides NumOutputHulls and ErrorTolerance when needed
@param MaxOutputHulls		If > 0, maximum number of convex hulls to generate. Overrides ErrorTolerance and TargetNumParts when needed
@param bOnlySplitIfOverlapNegativeSpace	If true, use NegativeSpace to guide splits, and only split parts that overlap negative space
```

<a id="sym-1434289"></a>

## UE::Geometry::FConvexDecomposition3::SplitWorst

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 472 · prototype

```
int32 UE::Geometry::FConvexDecomposition3::SplitWorst(bool bCanSkipUnreliableGeoVolumes=false,double ErrorTolerance=0.0,bool bOnlySplitIfNegativeSpaceCovered=false,double MinSplitSizeInWorldSpace=-1)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432397)

Комментарий исходника

```
Split the worst convex part, and return the increase in the total number of convex parts after splitting (can be more than 1 if result has multiple separate connected components)
Note: could return 0 if no splits were possible
@param bCanSkipUnreliableGeoVolumes		if true, don't split hulls where we have questionable geometry volume results, unless there is no hull with good geometry volume results
@param bOnlySplitIfNegativeSpaceCovered	if true, don't split hulls unless they overlap with some covered Negative Space (stored in the corresponding member variable)
@param MinSplitSize						if > 0, don't split hulls with max bounds dimension lower than this
```

<a id="sym-1434290"></a>

## UE::Geometry::FConvexDecomposition3::MergeBest

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 518 · prototype

```
int32 UE::Geometry::FConvexDecomposition3::MergeBest(int32 TargetNumParts,double ErrorTolerance=0,double MinThicknessTolerance=0,bool bAllowCompact=true,bool bRequireHullTriangles=false,int32 MaxOutputHulls=-1,const FSphereCovering * OptionalNegativeSpace=nullptr,const FTransform * OptionalTransformIntoNegativeSpace=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432406)

Комментарий исходника

```
Merge the pairs of convex hulls in the decomposition that will least increase the error.  Intermediate results can be used across merges, so it is best to do all merges in one call.
@param TargetNumParts		The target number of parts for the decomposition; will be overriden by non-default ErrorTolerance or MinPartThickness
@param ErrorTolerance		If > 0, continue to merge (if there are possible merges) until the resulting error would be greater than this value. Overrides TargetNumParts as the stopping condition.
Note: ErrorTolerance is expressed in cm, and will be cubed for volumetric error.
@param MinPartThickness		Optionally specify a minimum thickness (in cm) for convex parts; parts below this thickness will always be merged away. Overrides TargetNumParts and ErrorTolerance when needed.
Note: These parts may be further split so they can be merged into multiple hulls
@param bAllowCompact			Allow the algorithm to discard underlying geometry once it will no longer be used, resulting in a smaller representation & faster merges
@param bRequireHullTriangles	Require all hulls to have associated triangles after MergeBest is completed. (If using InitializeFromHulls, will need to triangulate any un-merged hulls.)
@param MaxOutputHulls		If > 0, maximum number of convex hulls to generate. Overrides ErrorTolerance and TargetNumParts when needed
@param OptionalNegativeSpace Optional representation of negative space that should not be covered by merges
@param OptionalNegativeSpaceTransform Optional transform from space of the convex hulls into the space of the sphere covering; if not provided, assume spheres are in the same coordinate space as the hulls
@return						The number of merges performed
```

<a id="sym-1434291"></a>

## UE::Geometry::FConvexDecomposition3::MergeBest

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 523 · prototype

```
int32 UE::Geometry::FConvexDecomposition3::MergeBest(const FMergeSettings & Settings)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432407)

Комментарий исходника

```
Merge the pairs of convex hulls in the decomposition that will least increase the error.  Intermediate results can be used across merges, so it is best to do all merges in one call.
@return The number of merges performed
```

<a id="sym-1434292"></a>

## UE::Geometry::FConvexDecomposition3::ConvertDistanceToleranceToLocalVolumeTolerance

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 526 · function

```
double UE::Geometry::FConvexDecomposition3::ConvertDistanceToleranceToLocalVolumeTolerance(double DistTolerance) const
```

AST · строки 526–531

```
528 Объявляет — double LocalDist = ConvertDistanceToleranceToLocalSpace(DistTolerance);
529 Объявляет — double LocalVolume = LocalDist * LocalDist * LocalDist;
530 Возвращает LocalVolume
```

<a id="sym-1434293"></a>

## UE::Geometry::FConvexDecomposition3::ConvertDistanceToleranceToLocalSpace

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 534 · function

```
double UE::Geometry::FConvexDecomposition3::ConvertDistanceToleranceToLocalSpace(double DistTolerance) const
```

AST · строки 534–543

```
536 Объявляет — double ScaleFactor = ResultTransform.GetScale().GetMax();
537 Если (!ensure(ScaleFactor >= FMathd::Epsilon))
539   Записывает в ScaleFactor значение FMathd::Epsilon
541 Объявляет — double LocalDist = DistTolerance / ScaleFactor;
542 Возвращает LocalDist
```

<a id="sym-1434294"></a>

## UE::Geometry::FConvexDecomposition3::Compact

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 548 · function

```
void UE::Geometry::FConvexDecomposition3::Compact()
```

AST · строки 548–554

```
550 Перебор — for (FConvexPart& Part : Decomposition)
552   Вызывает Part.Compact()
```

<a id="sym-1434295"></a>

## UE::Geometry::FConvexDecomposition3::NumHulls

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 560 · function

```
int32 UE::Geometry::FConvexDecomposition3::NumHulls() const
```

Возвращает результат Decomposition.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает Decomposition.Num()
```

<a id="sym-1434296"></a>

## UE::Geometry::FConvexDecomposition3::GetTriangles

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 566 · function

```
TArray<FIndex3i> const & UE::Geometry::FConvexDecomposition3::GetTriangles(int32 HullIdx) const
```

Границы Ctags · строки 566–569

```
568 Возвращает Decomposition[HullIdx].HullTriangles
```

<a id="sym-1434297"></a>

## UE::Geometry::FConvexDecomposition3::GetVertices

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 572 · function

```
TArray<TVector<RealType>> UE::Geometry::FConvexDecomposition3::GetVertices(int32 HullIdx,bool bTransformedToOutput=true) const
```

AST · строки 572–584

```
574 Объявляет — TArray<TVector<RealType>> Vertices;
575 Вызывает Vertices.SetNum(Decomposition[HullIdx].InternalGeo.MaxVertexID())
576 Цикл — for (int32 VID = 0; VID < Decomposition[HullIdx].InternalGeo.MaxVertexID(); VID++)
578   Если (Decomposition[HullIdx].InternalGeo.IsVertex(VID))
580     Записывает в Vertices[VID] значение (TVector<RealType>) ResultTransform.TransformPosition(Decomposition[HullIdx].InternalGeo.GetVertex(VID))
583 Возвращает Vertices
```

<a id="sym-1434298"></a>

## UE::Geometry::FConvexDecomposition3::GetHullMesh

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 586 · function

```
FDynamicMesh3 UE::Geometry::FConvexDecomposition3::GetHullMesh(int32 HullIdx) const
```

AST · строки 586–605

```
588 Объявляет — FDynamicMesh3 HullMesh;
589 Цикл — for (int32 VID = 0; VID < Decomposition[HullIdx].InternalGeo.MaxVertexID(); VID++)
591   Если (Decomposition[HullIdx].InternalGeo.IsVertex(VID))
593     Вызывает HullMesh.AppendVertex(ResultTransform.TransformPosition(Decomposition[HullIdx].InternalGeo.GetVertex(VID)))
595   Иначе
597     Вызывает HullMesh.AppendVertex(FVector3d::ZeroVector)
600 Перебор — for (const FIndex3i& Tri : Decomposition[HullIdx].HullTriangles)
602   Вызывает HullMesh.AppendTriangle(Tri)
604 Возвращает HullMesh
```

<a id="sym-1434299"></a>

## UE::Geometry::FConvexDecomposition3::GetInternalMesh

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 608 · function

```
const FDynamicMesh3 & UE::Geometry::FConvexDecomposition3::GetInternalMesh(int32 HullIdx) const
```

Границы Ctags · строки 608–611

```
610 Возвращает Decomposition[HullIdx].InternalGeo
```

<a id="sym-1434300"></a>

## UE::Geometry::FConvexDecomposition3::GetHullSourceID

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 613 · function

```
const int32 UE::Geometry::FConvexDecomposition3::GetHullSourceID(int32 HullIdx) const
```

AST · строки 613–616

```
615 Возвращает Decomposition[HullIdx].HullSourceID
```

<a id="sym-1434301"></a>

## UE::Geometry::FConvexDecomposition3::CountMergedParts

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 618 · function

```
const int32 UE::Geometry::FConvexDecomposition3::CountMergedParts() const
```

AST · строки 618–626

```
620 Объявляет — int32 Count = 0;
621 Цикл — for (int32 HullIdx = 0; HullIdx < Decomposition.Num(); ++HullIdx)
623   Обновляет Count операцией += с int32(Decomposition[HullIdx].HullSourceID < 0)
625 Возвращает Count
```

<a id="sym-1434302"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 631 · function

```
UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart()
```

AST · строки 631–631

```
631 Пустое тело функции.
```

<a id="sym-1434303"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 632 · prototype

```
UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart(const FDynamicMesh3 & SourceMesh,bool bMergeEdges,FTransformSRT3d & TransformOut)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432381)

<a id="sym-1434304"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 633 · prototype

```
UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart(const FDynamicMesh3 & SourceMesh,const FConvexDecomposition3::FPreprocessMeshOptions & Options,FTransformSRT3d & TransformOut)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432382)

<a id="sym-1434305"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 634 · prototype

```
UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart(TArrayView<const FVector3f> Vertices,TArrayView<const FIntVector3> Faces,const FConvexDecomposition3::FPreprocessMeshOptions & Options,FTransformSRT3d & TransformOut,int32 FaceVertexOffset=0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432383)

<a id="sym-1434306"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 635 · prototype

```
UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart(TArrayView<const FVector3f> Vertices,TArrayView<const FIntVector3> Faces,bool bMergeEdges,FTransformSRT3d & TransformOut,int32 FaceVertexOffset=0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432384)

<a id="sym-1434307"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 638 · function

```
UE::Geometry::FConvexDecomposition3::FConvexPart::FConvexPart(bool bIsCompact)
```

AST · строки 638–639

```
638 Инициализирует — : bIsCompact(bIsCompact)
639 Пустое тело функции.
```

<a id="sym-1434308"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::Reset

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 641 · function

```
void UE::Geometry::FConvexDecomposition3::FConvexPart::Reset()
```

AST · строки 641–658

```
643 Вызывает InternalGeo.Clear()
644 Вызывает HullTriangles.Reset()
645 Вызывает HullPlanes.Reset()
646 Записывает в HullSourceID значение -1
647 Вызывает OverlapsNegativeSpace.Reset()
648 Записывает в HullVolume значение 0
649 Записывает в GeoVolume значение 0
650 Записывает в SumHullsVolume значение -FMathd::MaxReal
651 Записывает в GeoCenter значение FVector3d::ZeroVector
652 Записывает в Bounds значение FAxisAlignedBox3d::Empty()
653 Записывает в HullError значение FMathd::MaxReal
654 Записывает в bIsCompact значение false
655 Записывает в bFailed значение false
656 Записывает в bGeometryVolumeUnreliable значение false
657 Записывает в bMustMerge значение false
```

<a id="sym-1434309"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::IsCompact

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 664 · function

```
bool UE::Geometry::FConvexDecomposition3::FConvexPart::IsCompact() const
```

AST · строки 664–667

```
666 Возвращает bIsCompact
```

<a id="sym-1434310"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::IsFailed

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 669 · function

```
bool UE::Geometry::FConvexDecomposition3::FConvexPart::IsFailed() const
```

AST · строки 669–672

```
671 Возвращает bFailed
```

<a id="sym-1434311"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::ComputeHullPlanes

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 696 · prototype

```
void UE::Geometry::FConvexDecomposition3::FConvexPart::ComputeHullPlanes()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432395)

<a id="sym-1434312"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::GetHullDepth

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 699 · function

```
double UE::Geometry::FConvexDecomposition3::FConvexPart::GetHullDepth(FVector3d Pt)
```

AST · строки 699–719

```
701 Объявляет — int32 NumPlanes = HullPlanes.Num();
702 Вызывает ensure(HullTriangles.Num() == NumPlanes)
703 Если (NumPlanes == 0)
705   Возвращает 0
707 Объявляет — double MaxDist = -FMathd::MaxReal;
708 Цикл — for (int32 Idx = 0; Idx < NumPlanes; Idx++)
710   Объявляет — const FPlane3d& Plane = HullPlanes[Idx];
711   Если (Plane.Normal == FVector3d::ZeroVector)
713     Переходит к следующей итерации — continue;
715   Объявляет — double Dist = Plane.DistanceTo(Pt);
716   Записывает в MaxDist значение FMath::Max(Dist, MaxDist)
718 Возвращает MaxDist == -FMathd::MaxReal ? 0 : -MaxDist
```

<a id="sym-1434313"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::ComputeHull

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 722 · prototype

```
bool UE::Geometry::FConvexDecomposition3::FConvexPart::ComputeHull(bool bComputePlanes=true,double ThickenAfterHullFailureInLocalSpace=0.0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432392)

Комментарий исходника

```
Helper to create hull after InternalGeo is set
```

<a id="sym-1434314"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::ComputeStats

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 725 · prototype

```
void UE::Geometry::FConvexDecomposition3::FConvexPart::ComputeStats()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432396)

Комментарий исходника

```
Helper to compute volumes, centroid, bounds, etc after the convex part is initialized
```

<a id="sym-1434315"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::Compact

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 727 · prototype

```
void UE::Geometry::FConvexDecomposition3::FConvexPart::Compact()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432378)

<a id="sym-1434316"></a>

## UE::Geometry::FConvexDecomposition3::FConvexPart::InitializeFromInternalGeo

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 735 · prototype

```
void UE::Geometry::FConvexDecomposition3::FConvexPart::InitializeFromInternalGeo(const FConvexDecomposition3::FPreprocessMeshOptions & Preprocess,FTransformSRT3d & TransformOut)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432385)

Комментарий исходника

```
helper to initialize the part from the already-set InternalGeo member; used to support constructors
```

<a id="sym-1434317"></a>

## UE::Geometry::FConvexDecomposition3::FProximity::FProximity

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 749 · prototype

```
UE::Geometry::FConvexDecomposition3::FProximity::FProximity()
```

Явное объявление · строки 749–749

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434318"></a>

## UE::Geometry::FConvexDecomposition3::FProximity::FProximity

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 750 · function

```
UE::Geometry::FConvexDecomposition3::FProximity::FProximity(const FIndex2i & Link,const FPlane3d & Plane,bool bPlaneSeparates)
```

AST · строки 750–751

```
750 Инициализирует — : Link(Link), Plane(Plane), bPlaneSeparates(bPlaneSeparates)
751 Пустое тело функции.
```

<a id="sym-1434319"></a>

## UE::Geometry::FConvexDecomposition3::FProximity::GetMergeCost

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 768 · function

```
double UE::Geometry::FConvexDecomposition3::FProximity::GetMergeCost(const TIndirectArray<FConvexPart> & DecompositionIn) const
```

AST · строки 768–776

```
770 Если (!HasMergedVolume() || !DecompositionIn.IsValidIndex(Link.A) || !DecompositionIn.IsValidIndex(Link.B))
772   Возвращает FMathd::MaxReal
774 Вызывает ensure(DecompositionIn[Link.A].SumHullsVolume != -FMathd::MaxReal && DecompositionIn[Link.B].SumHullsVolume != -FMathd::MaxReal)
775 Возвращает MergedVolume - DecompositionIn[Link.A].SumHullsVolume - DecompositionIn[Link.B].SumHullsVolume
```

<a id="sym-1434320"></a>

## UE::Geometry::FConvexDecomposition3::FProximity::HasMergedVolume

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 778 · function

```
bool UE::Geometry::FConvexDecomposition3::FProximity::HasMergedVolume() const
```

AST · строки 778–781

```
780 Возвращает MergedVolume != VolumeNotComputed()
```

<a id="sym-1434321"></a>

## UE::Geometry::FConvexDecomposition3::FProximity::ClearMergedVolume

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 782 · function

```
void UE::Geometry::FConvexDecomposition3::FProximity::ClearMergedVolume()
```

AST · строки 782–785

```
784 Записывает в MergedVolume значение VolumeNotComputed()
```

<a id="sym-1434322"></a>

## UE::Geometry::FConvexDecomposition3::FProximity::VolumeNotComputed

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 787 · function

```
double UE::Geometry::FConvexDecomposition3::FProximity::VolumeNotComputed() const
```

AST · строки 787–787

```
787 Возвращает FMathd::MaxReal
```

<a id="sym-1434323"></a>

## UE::Geometry::FConvexDecomposition3::DeleteProximity

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 800 · prototype

```
void UE::Geometry::FConvexDecomposition3::DeleteProximity(TArray<int32> && ToRemove,bool bDeleteMapReferences)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432415)

Комментарий исходника

```
Helper function to delete a proximity relationship, and fix index references to account for the new array ordering
@param ToRemove					Indices of proximities that will be removed; note this function is destructive to this array
@param bDeleteMapReferences		If true, also update references in the DecompositionToProximity map
```

<a id="sym-1434324"></a>

## UE::Geometry::FConvexDecomposition3::UpdateProximitiesAfterSplit

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 808 · prototype

```
void UE::Geometry::FConvexDecomposition3::UpdateProximitiesAfterSplit(int32 SplitIdx,int32 NewIdxStart,FPlane3d CutPlane,int32 SecondSideIdxStart,double OrigHullVolume)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432401)

Комментарий исходника

```
Helper function to update all proximity data after splitting an FConvexPart apart
@param SplitIdx				The index of the FConvexPart that has been split into multiple parts.  Now contains the first new part.
@param NewIdxStart			The first index in the Decomposition array of new FConvexParts aside from SplitIdx.  Everything from this to the end of the Decomposition array must be new.
@param CutPlane				The plane used for the split
@param SecondSideIdxStart	The first index in the Decomposition array of new FConvexParts that were on the opposite side of the plane from SplitIdx.  Will be different from NewIdxStart only if the first part was split into multiple components.
@param OrigHullVolume		The volume of the convex hull *before* the split was performed -- used to precompute the merge cost.
```

<a id="sym-1434325"></a>

## UE::Geometry::FConvexDecomposition3::FixHullOverlapsInNegativeSpace

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 813 · prototype

```
void UE::Geometry::FConvexDecomposition3::FixHullOverlapsInNegativeSpace(double NegativeSpaceTolerance=UE_DOUBLE_KINDA_SMALL_NUMBER,double NegativeSpaceMinRadius=UE_DOUBLE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432390)

Комментарий исходника

```
Fix overlaps between current Decomposition and associated NegativeSpace, using the saved associations in the FConvexPart::OverlapsNegativeSpace
Note the tolerance and min radius may not be the same as originally used to generate the negative space; they should just be large enough to
avoid 'locking' the merge step for any hulls that still overlap negative space after splitting
```

<a id="sym-1434326"></a>

## UE::Geometry::FConvexDecomposition3::ConvexPartVsSphereOverlap

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 822 · prototype

```
bool UE::Geometry::FConvexDecomposition3::ConvexPartVsSphereOverlap(const FConvexPart & Part,FVector3d Center,double Radius,const FTransform * TransformIntoSphereSpace=nullptr,double * OutDistanceSq=nullptr)
```

Комментарий исходника

```
Tests if a convex part overlaps a sphere
@param Part				Convex part to test for overlap with sphere
@param Center			Center of sphere
@param Radius			Radius of sphere
@param TransformIntoSphereSpace	If non-null, transform from convex hull to sphere coordinate space. Otherwise, hulls and spheres are assumed to be in the same space.
@param OutDistanceSq		If non-null, and there is an overlap, will be filled with the squared distance from the sphere center to the convex hull (0 if the center is inside the hull). If no overlap is found, value is not meaningful.
@return true if the Part overlaps the sphere, false otherwise
```

<a id="sym-1434327"></a>

## UE::Geometry::FConvexDecomposition3::GetNegativeSpace

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 827 · function

```
const FSphereCovering & UE::Geometry::FConvexDecomposition3::GetNegativeSpace() const
```

Границы Ctags · строки 827–830

```
829 Возвращает NegativeSpace
```

<a id="sym-1434328"></a>

## UE::Geometry::FConvexDecomposition3::InitNegativeSpaceConvexPartMapping

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 835 · prototype

```
void UE::Geometry::FConvexDecomposition3::InitNegativeSpaceConvexPartMapping(int32 StartSphereIndex=0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432416)

Комментарий исходника

```
Initialize mappings from Decomposition parts to NegativeSpace indices (FConvexPart::OverlapsNegativeSpace)
```

<a id="sym-1434329"></a>

## UE::Geometry::FConvexDecomposition3::SplitWorstHelper

Source/Runtime/GeometryCore/Public/CompGeom/ConvexDecomposition3.h, строка 841 · prototype

```
bool UE::Geometry::FConvexDecomposition3::SplitWorstHelper(bool bCanSkipUnreliableGeoVolumes,double ErrorTolerance,bool bOnlySplitIfNegativeSpaceCovered,double MinSplitSizeInWorldSpace)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432398)

Комментарий исходника

```
Helper to implement SplitWorst
```

<a id="sym-1434330"></a>

## UE::Geometry::TConvexHull2::SolveSimplePolygon

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 42 · prototype

```
bool UE::Geometry::TConvexHull2::SolveSimplePolygon(int32 NumPolygonPoints,TFunctionRef<TVector2<RealType> (int32)> GetPointFunc,bool bIsKnownCCW=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432421)

Комментарий исходника

```
Generate convex hull for a simple polygon
If input has fewer than 3 points, will return false
If input is not a simple polygon (e.g. if it has self-intersections), may not find a correct hull

@param NumPolygonPoints	Number of points in the polygon
@param GetPointFunc		Function providing array-style access into the polygon points
@param bIsKnownCCW		If true, will save some processing time by assuming input is wound counter-clockwise
@return true if a hull was generated
```

<a id="sym-1434331"></a>

## UE::Geometry::TConvexHull2::__anon401ee8000102

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 54 · function

```
UE::Geometry::TConvexHull2::__anon401ee8000102(int32 Idx)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает true
```

<a id="sym-1434332"></a>

## UE::Geometry::TConvexHull2::Solve

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 54 · prototype

```
bool UE::Geometry::TConvexHull2::Solve(int32 NumPoints,TFunctionRef<TVector2<RealType> (int32)> GetPointFunc,TFunctionRef<bool (int32)> FilterFunc=[](int32 Idx){})
```

[Разбор связанной реализации](symbols-1433.md#sym-1432423)

Комментарий исходника

```
Generate convex hull as long as input is not degenerate
If input is degenerate, this will return false, and caller can call GetDimension()
to determine whether the points were collinear, or all the same point

@param NumPoints Number of points to consider
@param GetPointFunc Function providing array-style access into points
@param FilterFunc Optional filter to include only a subset of the points in the output hull
@return true if hull was generated, false if points span < 2 dimensions
```

<a id="sym-1434333"></a>

## UE::Geometry::TConvexHull2::Solve

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 65 · function

```
bool UE::Geometry::TConvexHull2::Solve(TArrayView<const TVector2<RealType>> Points,TFunctionRef<bool (int32)> FilterFunc)
```

AST · строки 65–71

```
67 Возвращает Solve(Points.Num(), [&Points](int32 Idx) { return Points[Idx]; }, FilterFunc)
```

<a id="sym-1434334"></a>

## UE::Geometry::TConvexHull2::Solve::__anon401ee8000202

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 68 · function

```
UE::Geometry::TConvexHull2::Solve::__anon401ee8000202(int32 Idx)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [&Points]
69 Возвращает Points[Idx]
```

<a id="sym-1434335"></a>

## UE::Geometry::TConvexHull2::Solve

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 82 · function

```
bool UE::Geometry::TConvexHull2::Solve(TArrayView<const TVector2<RealType>> Points)
```

AST · строки 82–88

```
84 Возвращает Solve(Points.Num(), [&Points](int32 Idx) { return Points[Idx]; }, [](int32 Idx) {return true;})
```

<a id="sym-1434336"></a>

## UE::Geometry::TConvexHull2::Solve::__anon401ee8000302

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 85 · function

```
UE::Geometry::TConvexHull2::Solve::__anon401ee8000302(int32 Idx)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [&Points]
86 Возвращает Points[Idx]
```

<a id="sym-1434337"></a>

## UE::Geometry::TConvexHull2::Solve::__anon401ee8000402

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 87 · function

```
UE::Geometry::TConvexHull2::Solve::__anon401ee8000402(int32 Idx)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает true
```

<a id="sym-1434338"></a>

## UE::Geometry::TConvexHull2::IsSolutionAvailable

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 91 · function

```
bool UE::Geometry::TConvexHull2::IsSolutionAvailable() const
```

Результат определяет оператор == для левого операнда Dimension и правого операнда 2.

AST · строки 91–94

```
93 Возвращает Dimension == 2
```

<a id="sym-1434339"></a>

## UE::Geometry::TConvexHull2::Empty

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 100 · function

```
void UE::Geometry::TConvexHull2::Empty()
```

AST · строки 100–105

```
102 Записывает в Dimension значение 0
103 Записывает в NumUniquePoints значение 0
104 Вызывает Hull.Empty()
```

<a id="sym-1434340"></a>

## UE::Geometry::TConvexHull2::GetDimension

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 108 · function

```
int32 UE::Geometry::TConvexHull2::GetDimension() const
```

AST · строки 108–111

```
110 Возвращает Dimension
```

<a id="sym-1434341"></a>

## UE::Geometry::TConvexHull2::GetNumUniquePoints

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 114 · function

```
int32 UE::Geometry::TConvexHull2::GetNumUniquePoints() const
```

AST · строки 114–117

```
116 Возвращает NumUniquePoints
```

<a id="sym-1434342"></a>

## UE::Geometry::TConvexHull2::GetPolygonIndices

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 120 · function

```
TArray<int32> const & UE::Geometry::TConvexHull2::GetPolygonIndices() const
```

Границы Ctags · строки 120–124

```
122 Вызывает ensure(IsSolutionAvailable())
123 Возвращает Hull
```

<a id="sym-1434343"></a>

## UE::Geometry::TConvexHull2::GetLine

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 127 · function

```
TLine2<RealType> UE::Geometry::TConvexHull2::GetLine(TArrayView<const TVector2<RealType>> Points) const
```

AST · строки 127–135

```
129 Вызывает ensure(Dimension == 1)
130 Если (ensure(Hull.Num() > 1))
132   Возвращает TLine2<RealType>::FromPoints(Points[Hull[0]], Points[Hull[1]])
134 Возвращает TLine2<RealType>()
```

<a id="sym-1434344"></a>

## UE::Geometry::TConvexHull2::GetHull

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 140 · prototype

```
void UE::Geometry::TConvexHull2::GetHull(TFunctionRef<TVector2<RealType> (int32)> GetPointFunc,TArray<int32> & Merged,int32 & IdxFirst,int32 & IdxLast)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432426)

Комментарий исходника

```
divide-and-conquer algorithm
```

<a id="sym-1434345"></a>

## UE::Geometry::TConvexHull2::Merge

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 141 · prototype

```
void UE::Geometry::TConvexHull2::Merge(TFunctionRef<TVector2<RealType> (int32)> GetPointFunc,TArray<int32> & Merged,int32 j0,int32 j1,int32 j2,int32 j3,int32 & i0,int32 & i1)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432427)

<a id="sym-1434346"></a>

## UE::Geometry::TConvexHull2::GetTangent

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull2.h, строка 142 · prototype

```
void UE::Geometry::TConvexHull2::GetTangent(TFunctionRef<TVector2<RealType> (int32)> GetPointFunc,TArray<int32> & Merged,int32 j0,int32 j1,int32 j2,int32 j3,int32 & i0,int32 & i1)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432429)

<a id="sym-1434347"></a>

## UE::Geometry::TExtremePoints3::__anon401eec410102

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 46 · function

```
UE::Geometry::TExtremePoints3::__anon401eec410102(int32 Idx)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает true
```

<a id="sym-1434348"></a>

## UE::Geometry::TExtremePoints3::TExtremePoints3

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 46 · function

```
UE::Geometry::TExtremePoints3::TExtremePoints3(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,TFunctionRef<bool (int32)> FilterFunc=[](int32 Idx){},RealType Epsilon=TMathUtil<RealType>::Epsilon)
```

Передаёт управление Init с аргументами NumPoints, GetPointFunc, FilterFunc, Epsilon. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Init(NumPoints, GetPointFunc, FilterFunc, Epsilon)
```

<a id="sym-1434349"></a>

## UE::Geometry::TExtremePoints3::Init

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 52 · prototype

```
void UE::Geometry::TExtremePoints3::Init(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,TFunctionRef<bool (int32)> FilterFunc,RealType Epsilon=TMathUtil<RealType>::Epsilon)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432430)

<a id="sym-1434350"></a>

## UE::Geometry::TConvexHull3::ComputeVolume

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 88 · prototype

```
double UE::Geometry::TConvexHull3::ComputeVolume(const TArrayView<const TVector<RealType>> Vertices)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432454)

Комментарий исходника

```
Helper to compute the a convex hull and return only its volume. If the hull cannot be constructed, a volume of 0 will be returned.
```

<a id="sym-1434351"></a>

## UE::Geometry::TConvexHull3::Solve

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 100 · prototype

```
bool UE::Geometry::TConvexHull3::Solve(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,TFunctionRef<bool (int32)> FilterFunc)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432456)

Комментарий исходника

```
Generate convex hull as long as input is not degenerate
If input is degenerate, this will return false, and caller can call GetDimension()
to determine whether the points were coplanar, collinear, or all the same point

@param NumPoints Number of points to consider
@param GetPointFunc Function providing array-style access into points
@param FilterFunc Optional filter to include only a subset of the points in the output hull
@return true if hull was generated, false if points span < 2 dimensions
```

<a id="sym-1434352"></a>

## UE::Geometry::TConvexHull3::Solve

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 101 · function

```
bool UE::Geometry::TConvexHull3::Solve(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc)
```

AST · строки 101–104

```
103 Возвращает Solve(NumPoints, GetPointFunc, [](int32 Idx) {return true;})
```

<a id="sym-1434353"></a>

## UE::Geometry::TConvexHull3::Solve::__anon401eec410202

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 103 · function

```
UE::Geometry::TConvexHull3::Solve::__anon401eec410202(int32 Idx)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Возвращает true
```

<a id="sym-1434354"></a>

## UE::Geometry::TConvexHull3::Solve

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 116 · function

```
bool UE::Geometry::TConvexHull3::Solve(TArrayView<const VectorType> Points,TFunctionRef<bool (int32)> FilterFunc)
```

AST · строки 116–122

```
118 Возвращает Solve(Points.Num(), [&Points](int32 Idx) { return Points[Idx]; }, FilterFunc)
```

<a id="sym-1434355"></a>

## UE::Geometry::TConvexHull3::Solve::__anon401eec410302

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 119 · function

```
UE::Geometry::TConvexHull3::Solve::__anon401eec410302(int32 Idx)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&Points]
120 Возвращает Points[Idx]
```

<a id="sym-1434356"></a>

## UE::Geometry::TConvexHull3::Solve

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 134 · function

```
bool UE::Geometry::TConvexHull3::Solve(TArrayView<const VectorType> Points)
```

AST · строки 134–140

```
136 Возвращает Solve(Points.Num(), [&Points](int32 Idx) { return Points[Idx]; }, [](int32 Idx) {return true;})
```

<a id="sym-1434357"></a>

## UE::Geometry::TConvexHull3::Solve::__anon401eec410402

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 137 · function

```
UE::Geometry::TConvexHull3::Solve::__anon401eec410402(int32 Idx)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [&Points]
138 Возвращает Points[Idx]
```

<a id="sym-1434358"></a>

## UE::Geometry::TConvexHull3::Solve::__anon401eec410502

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 139 · function

```
UE::Geometry::TConvexHull3::Solve::__anon401eec410502(int32 Idx)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Возвращает true
```

<a id="sym-1434359"></a>

## UE::Geometry::TConvexHull3::IsSolutionAvailable

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 143 · function

```
bool UE::Geometry::TConvexHull3::IsSolutionAvailable() const
```

Результат определяет оператор == для левого операнда Dimension и правого операнда 3.

AST · строки 143–146

```
145 Возвращает Dimension == 3
```

<a id="sym-1434360"></a>

## UE::Geometry::TConvexHull3::GetTriangles

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 151 · function

```
void UE::Geometry::TConvexHull3::GetTriangles(TFunctionRef<void (FIndex3i)> TriangleFunc)
```

AST · строки 151–157

```
153 Перебор — for (FIndex3i Triangle : Hull)
155   Вызывает TriangleFunc(Triangle)
```

<a id="sym-1434361"></a>

## UE::Geometry::TConvexHull3::GetTriangles

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 160 · function

```
TArray<FIndex3i> const & UE::Geometry::TConvexHull3::GetTriangles() const
```

Границы Ctags · строки 160–163

```
162 Возвращает Hull
```

<a id="sym-1434362"></a>

## UE::Geometry::TConvexHull3::GetFaces

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 170 · prototype

```
void UE::Geometry::TConvexHull3::GetFaces(TFunctionRef<void (TArray<int32> &,TVector<RealType>)> PolygonFunc,TFunctionRef<TVector<RealType> (int32)> GetPointFunc) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432457)

Комментарий исходника

```
Get faces of the convex hull as convex polygons, merging faces that are exactly coplanar
@param PolygonFunc	Callback to be called for each polygon, with the array of vertex indices and the face normal
@param GetPointFunc	Function providing array-style access into points
```

<a id="sym-1434363"></a>

## UE::Geometry::TConvexHull3::GetSimplifiedFaces

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 180 · prototype

```
void UE::Geometry::TConvexHull3::GetSimplifiedFaces(TFunctionRef<void (TArray<int32> &,TVector<RealType>)> PolygonFunc,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,RealType FaceAngleToleranceInDegrees=(RealType)1.0,RealType PlaneDistanceTolerance=(RealType)1.0) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432459)

Комментарий исходника

```
Get faces of the convex hull as convex polygons, simplifying the hull by merging near-coplanar faces and only keeping vertices that are on the corner of at least three merged faces

@param PolygonFunc					Callback to be called for each polygon, with the array of vertex indices and the face normal
@param GetPointFunc					Function providing array-style access into points
@param FaceAngleToleranceInDegrees	The hull will be simplified by merging faces with less than this dihedral angle between them
@param PlaneDistanceTolerance		Faces will not merge unless all points on the face are within this distance of the combined (average) face plane
```

<a id="sym-1434364"></a>

## UE::Geometry::TConvexHull3::GetSimplifiedFaces

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 194 · prototype

```
void UE::Geometry::TConvexHull3::GetSimplifiedFaces(TArray<FPolygonFace> & OutPolygons,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,RealType FaceAngleToleranceInDegrees=(RealType)1.0,RealType PlaneDistanceTolerance=(RealType)1.0,TArray<TVector<RealType>> * OutPolygonNormals=nullptr) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432460)

Комментарий исходника

```
Get faces of the convex hull as convex polygons, simplifying the hull by merging near-coplanar faces and only keeping vertices that are on the corner of at least three merged faces

@param OutPolygons					Polygons of the convex hull faces, as arrays of indices into the original points
@param GetPointFunc					Function providing array-style access into points
@param FaceAngleToleranceInDegrees	The hull will be simplified by merging faces with less than this dihedral angle between them
@param PlaneDistanceTolerance		Faces will not merge unless all points on the face are within this distance of the combined (average) face plane
@param OutPolygonNormals				Optional array of normals for each polygon
```

<a id="sym-1434365"></a>

## UE::Geometry::TConvexHull3::GetTriangleNeighbors

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 201 · function

```
TArray<FIndex3i> const & UE::Geometry::TConvexHull3::GetTriangleNeighbors() const
```

Границы Ctags · строки 201–205

```
203 Вызывает ensure(bSaveTriangleNeighbors && Hull.Num() == HullNeighbors.Num())
204 Возвращает HullNeighbors
```

<a id="sym-1434366"></a>

## UE::Geometry::TConvexHull3::MoveTriangles

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 208 · function

```
TArray<FIndex3i> && UE::Geometry::TConvexHull3::MoveTriangles()
```

Возвращает результат MoveTemp с аргументами Hull. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 208–211

```
210 Возвращает MoveTemp(Hull)
```

<a id="sym-1434367"></a>

## UE::Geometry::TConvexHull3::GetAsHalfspaces

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 222 · function

```
TArray<THalfspace3<RealType>> UE::Geometry::TConvexHull3::GetAsHalfspaces(TArrayView<const VectorType> Points) const
```

AST · строки 222–231

```
224 Объявляет — TArray<THalfspace3<RealType>> Halfspaces;
225 Перебор — for (FIndex3i Tri : Hull)
227   Объявляет — THalfspace3<RealType> TriHalfspace(Points[Tri.A], Points[Tri.B], Points[Tri.C]);
228   Вызывает Halfspaces.Add(TriHalfspace)
230 Возвращает Halfspaces
```

<a id="sym-1434368"></a>

## UE::Geometry::TConvexHull3::GetAsHalfspaces

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 242 · function

```
TArray<THalfspace3<RealType>> UE::Geometry::TConvexHull3::GetAsHalfspaces(TFunctionRef<VectorType (int32)> GetPointFunc) const
```

AST · строки 242–251

```
244 Объявляет — TArray<THalfspace3<RealType>> Halfspaces;
245 Перебор — for (FIndex3i Tri : Hull)
247   Объявляет — THalfspace3<RealType> TriHalfspace(GetPointFunc(Tri.A), GetPointFunc(Tri.B), GetPointFunc(Tri.C));
248   Вызывает Halfspaces.Add(TriHalfspace)
250 Возвращает Halfspaces
```

<a id="sym-1434369"></a>

## UE::Geometry::TConvexHull3::Empty

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 257 · function

```
void UE::Geometry::TConvexHull3::Empty()
```

AST · строки 257–262

```
259 Записывает в Dimension значение 0
260 Записывает в NumHullPoints значение 0
261 Вызывает Hull.Empty()
```

<a id="sym-1434370"></a>

## UE::Geometry::TConvexHull3::GetDimension

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 267 · function

```
int UE::Geometry::TConvexHull3::GetDimension() const
```

AST · строки 267–270

```
269 Возвращает Dimension
```

<a id="sym-1434371"></a>

## UE::Geometry::TConvexHull3::GetLine

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 272 · function

```
TLine3<RealType> const & UE::Geometry::TConvexHull3::GetLine() const
```

Границы Ctags · строки 272–275

```
274 Возвращает Line
```

<a id="sym-1434372"></a>

## UE::Geometry::TConvexHull3::GetPlane

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 277 · function

```
TPlane3<RealType> const & UE::Geometry::TConvexHull3::GetPlane() const
```

Границы Ctags · строки 277–280

```
279 Возвращает Plane
```

<a id="sym-1434373"></a>

## UE::Geometry::TConvexHull3::GetNumHullPoints

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 283 · function

```
int UE::Geometry::TConvexHull3::GetNumHullPoints() const
```

AST · строки 283–286

```
285 Возвращает NumHullPoints
```

<a id="sym-1434374"></a>

## UE::Geometry::TConvexHull3::WalkBorder

Source/Runtime/GeometryCore/Public/CompGeom/ConvexHull3.h, строка 294 · prototype

```
void UE::Geometry::TConvexHull3::WalkBorder(const TArray<FIndex3i> & Triangles,const TArray<FIndex3i> & TriangleNeighbors,TFunctionRef<bool (int32)> InGroupFunc,int32 StartIdx,TArray<int32> & OutBorderVertexIndices)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432472)

Комментарий исходника

```
Useful helper for walking the border of a convex region, or of a QHull horizon. Will also work for extracting a group boundary for any closed triangle mesh.
Note: Assumes TriangleNeighbors are listed such that the first neighbor is the tri across from the (Tri.A, Tri.B) edge
```

<a id="sym-1434375"></a>

## UE::Geometry::FDelaunay2::Triangulate

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 97 · prototype

```
bool UE::Geometry::FDelaunay2::Triangulate(TArrayView<const TVector2<double>> Vertices,TArrayView<const FIndex2i> Edges=TArrayView<const FIndex2i> ())
```

Комментарий исходника

```
Compute an (optionally constrained) Delaunay triangulation.
Note this clears any previously-held triangulation data, and triangulates the passed-in vertices (and optional edges) from scratch

@return false if triangulation failed
```

<a id="sym-1434376"></a>

## UE::Geometry::FDelaunay2::Triangulate

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 98 · prototype

```
bool UE::Geometry::FDelaunay2::Triangulate(TArrayView<const TVector2<float>> Vertices,TArrayView<const FIndex2i> Edges=TArrayView<const FIndex2i> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1434377"></a>

## UE::Geometry::FDelaunay2::Triangulate

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 105 · function

```
bool UE::Geometry::FDelaunay2::Triangulate(const TPolygon2<RealType> & Polygon,TArray<FIndex3i> * TrianglesOut=nullptr)
```

AST · строки 105–120

```
107 Объявляет — int32 NumVertices = Polygon.VertexCount();
108 Объявляет — TArray<FIndex2i> Edges;
109 Вызывает Edges.Reserve(NumVertices - 1)
110 Цикл — for (int32 Last = NumVertices - 1, Idx = 0; Idx < NumVertices; Last = Idx++)
112   Вызывает Edges.Add(FIndex2i(Last, Idx))
114 Объявляет — bool bSuccess = Triangulate(Polygon.GetVertices(), Edges);
115 Если (TrianglesOut)
117   Записывает в *TrianglesOut значение GetFilledTriangles(Edges, EFillMode::Solid)
119 Возвращает bSuccess
```

<a id="sym-1434378"></a>

## UE::Geometry::FDelaunay2::Triangulate

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 128 · function

```
bool UE::Geometry::FDelaunay2::Triangulate(const TGeneralPolygon2<RealType> & GeneralPolygon,TArray<FIndex3i> * TrianglesOut=nullptr,TArray<TVector2<RealType>> * VerticesOut=nullptr,bool bFallbackToGeneralizedWinding=false)
```

AST · строки 128–173

```
130 Объявляет — TArray<TVector2<RealType>> AllVertices;
131 Объявляет — TArray<FIndex2i> AllEdges;
133 Объявляет — auto AppendVertices = [&AllVertices, &AllEdges](const TArray<TVector2<RealType>>& Vertices) { if (Vertices.IsEmpty()) { return; } int32 StartIdx = AllVertices.Num(); AllVertices.Append(Vertices); AllEdges.Reserve(AllEdges.Num() + Vertices.Num() - 1); int32 NumVertices = Vertices.Num(); for (int32 Last = NumVertices - 1, Idx = 0; Idx < NumVertices; Last = Idx++) { AllEdges.Add(FIndex2i(StartIdx + Last, StartIdx + Idx)); } };
149 Вызывает AppendVertices(GeneralPolygon.GetOuter().GetVertices())
150 Цикл — for (int32 HoleIdx = 0; HoleIdx < GeneralPolygon.GetHoles().Num(); HoleIdx++)
152   Вызывает AppendVertices(GeneralPolygon.GetHoles()[HoleIdx].GetVertices())
155 Объявляет — bool bSuccess = Triangulate(AllVertices, AllEdges);
156 Если (TrianglesOut)
158   Объявляет — EFillMode FillMode = GeneralPolygon.OuterIsClockwise() ? EFillMode::NegativeWinding : EFillMode::PositiveWinding;
159   Если (bSuccess || !bFallbackToGeneralizedWinding)
161     Записывает в *TrianglesOut значение GetFilledTriangles(AllEdges, FillMode)
163   Иначе
165     Вызывает GetFilledTrianglesGeneralizedWinding(*TrianglesOut, AllVertices, AllEdges, FillMode)
168 Если (VerticesOut)
170   Записывает в *VerticesOut значение MoveTemp(AllVertices)
172 Возвращает bSuccess
```

<a id="sym-1434379"></a>

## UE::Geometry::FDelaunay2::Triangulate::__anonc16fee0b0102

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 134 · function

```
UE::Geometry::FDelaunay2::Triangulate::__anonc16fee0b0102(const TArray<TVector2<RealType>>& Vertices)
```

Лямбда AST · строки 134–148

```
133 Захват лямбды — [&AllVertices, &AllEdges]
135 Если (Vertices.IsEmpty())
137   Завершает вызов без значения
140 Объявляет — int32 StartIdx = AllVertices.Num();
141 Вызывает AllVertices.Append(Vertices)
142 Вызывает AllEdges.Reserve(AllEdges.Num() + Vertices.Num() - 1)
143 Объявляет — int32 NumVertices = Vertices.Num();
144 Цикл — for (int32 Last = NumVertices - 1, Idx = 0; Idx < NumVertices; Last = Idx++)
146   Вызывает AllEdges.Add(FIndex2i(StartIdx + Last, StartIdx + Idx))
```

<a id="sym-1434380"></a>

## UE::Geometry::FDelaunay2::ConstrainEdges

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 181 · prototype

```
bool UE::Geometry::FDelaunay2::ConstrainEdges(TArrayView<const TVector2<double>> Vertices,TArrayView<const FIndex2i> Edges)
```

Комментарий исходника

```
Update an already-computed triangulation so the given edges are in the triangulation.
Note: Assumes the edges do not intersect other constrained edges OR existing vertices in the triangulation
@return true if edges were successfully inserted.
Note: Will not detect failure due to intersection of constrained edges unless member bValidateEdges == true.
```

<a id="sym-1434381"></a>

## UE::Geometry::FDelaunay2::ConstrainEdges

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 182 · prototype

```
bool UE::Geometry::FDelaunay2::ConstrainEdges(TArrayView<const TVector2<float>> Vertices,TArrayView<const FIndex2i> Edges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1434382"></a>

## UE::Geometry::FDelaunay2::Update

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 186 · prototype

```
bool UE::Geometry::FDelaunay2::Update(TArrayView<const TVector2<double>> Vertices,int32 FirstNewIdx)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432547)

Комментарий исходника

```
Update the triangulation incrementally, assuming Vertices are unchanged before FirstNewIndex, and nothing after FirstNewIndex has been inserted yet
Note that updating with new vertices *after* constraining edges may remove previously-constrained edges, unless we also add a way to tag constrained edges
```

<a id="sym-1434383"></a>

## UE::Geometry::FDelaunay2::GetTriangles

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 190 · prototype

```
TArray<FIndex3i> UE::Geometry::FDelaunay2::GetTriangles() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432549)

Комментарий исходника

```
Get the triangulation as an array of triangles
Note: This creates a new array each call, because the internal data structure does not have a triangle array
```

<a id="sym-1434384"></a>

## UE::Geometry::FDelaunay2::GetTrianglesAndAdjacency

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 193 · prototype

```
void UE::Geometry::FDelaunay2::GetTrianglesAndAdjacency(TArray<FIndex3i> & Triangles,TArray<FIndex3i> & Adjacency) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432550)

Комментарий исходника

```
Get the triangulation as an array with a corresponding adjacency array, indicating the adjacent triangle on each triangle edge (-1 if no adjacent triangle)
```

<a id="sym-1434385"></a>

## UE::Geometry::FDelaunay2::GetFilledTriangles

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 203 · function

```
TArray<FIndex3i> UE::Geometry::FDelaunay2::GetFilledTriangles(TArrayView<const FIndex2i> Edges,EFillMode FillMode=EFillMode::PositiveWinding)
```

AST · строки 203–208

```
205 Объявляет — TArray<FIndex3i> Triangles;
206 Вызывает GetFilledTriangles(Triangles, Edges, FillMode)
207 Возвращает Triangles
```

<a id="sym-1434386"></a>

## UE::Geometry::FDelaunay2::GetFilledTriangles

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 220 · prototype

```
bool UE::Geometry::FDelaunay2::GetFilledTriangles(TArray<FIndex3i> & TrianglesOut,TArrayView<const FIndex2i> Edges,EFillMode FillMode=EFillMode::PositiveWinding) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432551)

Комментарий исходника

```
Get (by reference) the triangles that are inside the given edges, removing the outer boundary triangles
If a Winding-Number-based fill mode is used, assumes edges are oriented and tracks the winding number across edges

@param TrianglesOut				Will be filled with a subset of the triangulation that is 'inside' the given edges, as defined by the FillMode
@param Edges						The array of edges that were already constrained in the triangulation (by a previous call to Triangulate or ConstrainEdges)
@param FillMode					Strategy to use to define which triangles to include in the output
@return							true if the result was well defined and consistent; false otherwise. Solid fill mode always has a well defined result; Winding-number-based fills do not if the edges have open spans.
								Note the triangulation will still be filled by best-effort even if the function returns false.
```

<a id="sym-1434387"></a>

## UE::Geometry::FDelaunay2::GetFilledTrianglesGeneralizedWinding

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 236 · prototype

```
bool UE::Geometry::FDelaunay2::GetFilledTrianglesGeneralizedWinding(TArray<FIndex3i> & TrianglesOut,TArrayView<const TVector2<double>> Vertices,TArrayView<const FIndex2i> Edges,EFillMode FillMode=EFillMode::PositiveWinding) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432553)

Комментарий исходника

```
Get (by reference) the triangles that are inside the given edges, using a generalized winding number method to determine which triangles are inside
Not valid for EFillMode::Solid, will fall back to the above GetFilledTriangles method in that case.

This method is for triangulations where the edges did not define a fully-closed shape, either by construction or due to un-resolved edge intersections in the input.
Note that it is slower than the standard GetFilledTriangles, and is worse for closed polygons where all edges were successfully constrained.

@param TrianglesOut				Will be filled with a subset of the triangulation that is 'inside' the given edges, as defined by the FillMode
@param Vertices					The array of vertices that were used in the triangulation (by the previous call to Triangulate)
@param Edges						The array of edges that were already constrained in the triangulation (by a previous call to Triangulate or ConstrainEdges)
@param FillMode					Strategy to use to define which triangles to include in the output
@return							true if the result was well defined and consistent; false otherwise. Solid fill mode always has a well defined result; Winding-number-based fills do not if the edges have open spans.
								Note the triangulation will still be filled by best-effort even if the function returns false.
```

<a id="sym-1434388"></a>

## UE::Geometry::FDelaunay2::GetFilledTrianglesGeneralizedWinding

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 237 · prototype

```
bool UE::Geometry::FDelaunay2::GetFilledTrianglesGeneralizedWinding(TArray<FIndex3i> & TrianglesOut,TArrayView<const TVector2<float>> Vertices,TArrayView<const FIndex2i> Edges,EFillMode FillMode=EFillMode::PositiveWinding) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432554)

<a id="sym-1434389"></a>

## UE::Geometry::FDelaunay2::GetFilledTriangles

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 248 · prototype

```
bool UE::Geometry::FDelaunay2::GetFilledTriangles(TArray<FIndex3i> & TrianglesOut,TArrayView<const FIndex2i> BoundaryEdges,TArrayView<const FIndex2i> HoleEdges) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432552)

Комментарий исходника

```
Get (by reference) the triangles that are inside the given edges, removing the outside-boundary triangles and the inside-hole triangles

@param TrianglesOut					Will be filled with a subset of the triangulation that is 'inside' the given edges, as defined by the FillMode
@param BoundaryEdges					Constrained edges in the triangulation that define the boundary of the desired shape
@param HoleEdges						Constrained edges in the triangulation that define inner holes of the desired shape
@return								true if any result was successfully computed (including an empty result).
									Currently only returns false if Triangulate() has not been called yet.
```

<a id="sym-1434390"></a>

## UE::Geometry::FDelaunay2::IsConstrained

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 251 · function

```
bool UE::Geometry::FDelaunay2::IsConstrained() const
```

AST · строки 251–254

```
253 Возвращает bIsConstrained
```

<a id="sym-1434391"></a>

## UE::Geometry::FDelaunay2::IsDelaunay

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 257 · prototype

```
bool UE::Geometry::FDelaunay2::IsDelaunay(TArrayView<const FVector2f> Vertices,TArrayView<const FIndex2i> SkipEdges=TArrayView<const FIndex2i> ()) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432555)

Комментарий исходника

```
@return true if triangulation is Delaunay, useful for validating results (note: likely to be false if edges are constrained)
```

<a id="sym-1434392"></a>

## UE::Geometry::FDelaunay2::IsDelaunay

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 258 · prototype

```
bool UE::Geometry::FDelaunay2::IsDelaunay(TArrayView<const FVector2d> Vertices,TArrayView<const FIndex2i> SkipEdges=TArrayView<const FIndex2i> ()) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432556)

<a id="sym-1434393"></a>

## UE::Geometry::FDelaunay2::HasEdges

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 261 · prototype

```
bool UE::Geometry::FDelaunay2::HasEdges(TArrayView<const FIndex2i> Edges) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432559)

Комментарий исходника

```
@return true if triangulation has the given edges, useful for validating results
```

<a id="sym-1434394"></a>

## UE::Geometry::FDelaunay2::FixDuplicatesOnEdge

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 264 · prototype

```
void UE::Geometry::FDelaunay2::FixDuplicatesOnEdge(FIndex2i & Edge)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432560)

Комментарий исходника

```
Remap any references to duplicate vertices to only reference the vertices used in the triangulation
```

<a id="sym-1434395"></a>

## UE::Geometry::FDelaunay2::HasEdge

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 267 · prototype

```
bool UE::Geometry::FDelaunay2::HasEdge(const FIndex2i & Edge,bool bRemapDuplicates)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432561)

Комментарий исходника

```
@return true if the edge is in the triangulation
```

<a id="sym-1434396"></a>

## UE::Geometry::FDelaunay2::HasDuplicates

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 270 · prototype

```
bool UE::Geometry::FDelaunay2::HasDuplicates() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432562)

Комментарий исходника

```
@return true if the input had duplicate vertices, and so not all vertices could be used in the triangulation.
```

<a id="sym-1434397"></a>

## UE::Geometry::FDelaunay2::RemapIfDuplicate

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 273 · prototype

```
int32 UE::Geometry::FDelaunay2::RemapIfDuplicate(int32 Index) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432563)

Комментарий исходника

```
@return if bAutomaticallyFixEdgesToDuplicateVertices was set during triangulation, will return the remapped vertex index for any duplicate vertices, or Index if the vertex was not remapped.
```

<a id="sym-1434398"></a>

## UE::Geometry::FDelaunay2::GetVoronoiCells

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 285 · prototype

```
TArray<TArray<FVector2d>> UE::Geometry::FDelaunay2::GetVoronoiCells(TArrayView<const FVector2d> Vertices,bool bIncludeBoundary=false,FAxisAlignedBox2d ClipBounds=FAxisAlignedBox2d::Empty (),double ExpandBounds=0.0) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432557)

Комментарий исходника

```
Get Voronoi diagram cells as dual of the Delaunay triangulation.  You must call Triangulate() before calling this.
@param Vertices			Vertices of the Delaunay triangulation, to be used as the sites of the Voronoi diagram
@param bIncludeBoundary	If true, include the cells on the boundary of the diagram.  These cells are conceptually infinite, but will be clipped to a bounding box.
@param ClipBounds		If non-empty, all Voronoi diagram cells will be clipped to this rectangle.
@param ExpandBounds		Amount to expand the clipping bounds beyond the Bounds argument (or the bounding box of non-boundary Voronoi cells, if Bounds was empty)
@return					The cells of each Voronoi site, or an empty array if the Triangulation was not yet computed
```

<a id="sym-1434399"></a>

## UE::Geometry::FDelaunay2::GetVoronoiCells

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 286 · prototype

```
TArray<TArray<FVector2f>> UE::Geometry::FDelaunay2::GetVoronoiCells(TArrayView<const FVector2f> Vertices,bool bIncludeBoundary=false,FAxisAlignedBox2f ClipBounds=FAxisAlignedBox2f::Empty (),float ExpandBounds=0.0f) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432558)

<a id="sym-1434400"></a>

## UE::Geometry::FDelaunay2::ComputeVoronoiCells

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 297 · function

```
TArray<TArray<TVector2<RealType>>> UE::Geometry::FDelaunay2::ComputeVoronoiCells(TArrayView<const TVector2<RealType>> Sites,bool bIncludeBoundary=false,TAxisAlignedBox2<RealType> ClipBounds=FAxisAlignedBox2f::Empty (),RealType ExpandBounds=(RealType)0)
```

AST · строки 297–302

```
299 Объявляет — FDelaunay2 Delaunay;
300 Вызывает Delaunay.Triangulate(Sites)
301 Возвращает Delaunay.GetVoronoiCells(Sites, bIncludeBoundary, ClipBounds, ExpandBounds)
```

<a id="sym-1434401"></a>

## UE::Geometry::FDelaunay2::GetResult

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 305 · function

```
EResult UE::Geometry::FDelaunay2::GetResult() const
```

AST · строки 305–308

```
307 Возвращает Result
```

<a id="sym-1434402"></a>

## UE::Geometry::FDelaunay2::CanComputeVoronoiCells

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 311 · function

```
bool UE::Geometry::FDelaunay2::CanComputeVoronoiCells() const
```

AST · строки 311–314

```
313 Возвращает Result == EResult::Collinear || Result == EResult::Success
```

<a id="sym-1434403"></a>

## UE::Geometry::FDelaunay2::ValidateResult

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 323 · function

```
bool UE::Geometry::FDelaunay2::ValidateResult(TArrayView<const FIndex2i> Edges) const
```

AST · строки 323–326

```
325 Возвращает !bValidateEdges || HasEdges(Edges)
```

<a id="sym-1434404"></a>

## UE::Geometry::FDelaunay2::ValidateEdgesResult

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay2.h, строка 331 · function

```
bool UE::Geometry::FDelaunay2::ValidateEdgesResult(TArrayView<const FIndex2i> Edges)
```

AST · строки 331–339

```
333 Если (bValidateEdges && !HasEdges(Edges))
335   Записывает в Result значение EResult::MissingEdges
336   Возвращает false
338 Возвращает true
```

<a id="sym-1434405"></a>

## UE::Geometry::FDelaunay3::Triangulate

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay3.h, строка 39 · prototype

```
bool UE::Geometry::FDelaunay3::Triangulate(TArrayView<const TVector<double>> Vertices)
```

Комментарий исходника

```
Compute a 3D Delaunay triangulation.
Note this clears any previously-held triangulation data, and triangulates the passed-in vertices from scratch

@return false if triangulation failed
```

<a id="sym-1434406"></a>

## UE::Geometry::FDelaunay3::Triangulate

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay3.h, строка 40 · prototype

```
bool UE::Geometry::FDelaunay3::Triangulate(TArrayView<const TVector<float>> Vertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1434407"></a>

## UE::Geometry::FDelaunay3::GetTetrahedraAsFIndex4i

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay3.h, строка 44 · prototype

```
TArray<FIndex4i> UE::Geometry::FDelaunay3::GetTetrahedraAsFIndex4i(bool bReverseOrientation=false) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432602)

Комментарий исходника

```
Get the result as an array of tetrahedra
Note: This creates a new array each call, because the internal data structure does not have a tetrahedra array
```

<a id="sym-1434408"></a>

## UE::Geometry::FDelaunay3::GetTetrahedra

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay3.h, строка 45 · prototype

```
TArray<FIntVector4> UE::Geometry::FDelaunay3::GetTetrahedra(bool bReverseOrientation=false) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432604)

<a id="sym-1434409"></a>

## UE::Geometry::FDelaunay3::IsDelaunay

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay3.h, строка 48 · prototype

```
bool UE::Geometry::FDelaunay3::IsDelaunay(TArrayView<const FVector3f> Vertices) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432606)

Комментарий исходника

```
@return true if triangulation is Delaunay, useful for validating results (note: likely to be false if edges are constrained)
```

<a id="sym-1434410"></a>

## UE::Geometry::FDelaunay3::IsDelaunay

Source/Runtime/GeometryCore/Public/CompGeom/Delaunay3.h, строка 49 · prototype

```
bool UE::Geometry::FDelaunay3::IsDelaunay(TArrayView<const FVector3d> Vertices) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432607)

<a id="sym-1434411"></a>

## UE::Geometry::ComputeOrientedBBox

Source/Runtime/GeometryCore/Public/CompGeom/DiTOrientedBox.h, строка 44 · prototype

```
TOrientedBox3<RealType> UE::Geometry::ComputeOrientedBBox(const EDiTO DiTO_K,const int32 NumPoints,TFunctionRef<UE::Math::TVector<RealType> (int32)> GetPointFunc)
```

Комментарий исходника

```
@return OrientedBox3 that contains the points provided by the given GetPointFunc

Heuristic-based computation of an object oriented bounding box that utilizes 
a small number of extremal vertices and an internal Di-Tetrahedron to generate the box orientation.
Based on "Fast Computation of Tight-Fitting Oriented Bounding Boxes" by Larson and Kallberg ( cf., Game Engine Gems 2)

@param DiTO_K       - selects the number of extremal vertices used by the method.  More extremal vertices may produces a better result, but at a slightly higher cost
@param NumPoints    - number points used in constructing the OrientedBox
@param GetPointFunc - returns a point for every index i = [0, NumPoints)
```

<a id="sym-1434412"></a>

## UE::Geometry::ComputeOrientedBBox

Source/Runtime/GeometryCore/Public/CompGeom/DiTOrientedBox.h, строка 62 · prototype

```
TOrientedBox3<RealType> UE::Geometry::ComputeOrientedBBox(const TArray<TVector<RealType>> & SampleDirections,const int32 NumPoints,TFunctionRef<UE::Math::TVector<RealType> (int32)> GetPointFunc)
```

Комментарий исходника

```
@return OrientedBox3 that contains the points provided by the given GetPointFunc

Heuristic-based computation of an object oriented bounding box that utilizes 
a small number of extremal vertices and an internal Di-Tetrahedron to generate the box orientation.
Based on "Fast Computation of Tight-Fitting Oriented Bounding Boxes" by Larson and Kallberg ( cf., Game Engine Gems 2)

@param SampleDirections       - array of sample directions, ideally the direction vectors should be of the same length but no length checks are done internally. 
@param NumPoints              - number points used in constructing the OrientedBox
@param GetPointFunc           - returns a point for every index i = [0, NumPoints)  

The number of extreme vertices used by the method will be twice the number of sample directions.
```

<a id="sym-1434413"></a>

## UE::Geometry::ExactPredicates::GlobalInit

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 26 · prototype

```
void UE::Geometry::ExactPredicates::GlobalInit()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432624)

Комментарий исходника

```
Must be called once for exact predicates to work.
Will be called by GeometryAlgorithmsModule startup, so you don't need to manually call this.
```

<a id="sym-1434414"></a>

## UE::Geometry::ExactPredicates::Orient2DInexact

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 28 · prototype

```
double UE::Geometry::ExactPredicates::Orient2DInexact(const double * PA,const double * PB,const double * PC)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432625)

<a id="sym-1434415"></a>

## UE::Geometry::ExactPredicates::Orient2D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 29 · prototype

```
double UE::Geometry::ExactPredicates::Orient2D(const double * PA,const double * PB,const double * PC)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432626)

<a id="sym-1434416"></a>

## UE::Geometry::ExactPredicates::Orient2DOrigin

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 32 · prototype

```
double UE::Geometry::ExactPredicates::Orient2DOrigin(double ax,double ay,double bx,double by)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432627)

Комментарий исходника

```
Specialized version of Orient2D for the case when PC is the origin
```

<a id="sym-1434417"></a>

## UE::Geometry::ExactPredicates::Orient3DInexact

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 34 · prototype

```
double UE::Geometry::ExactPredicates::Orient3DInexact(const double * PA,const double * PB,const double * PC,const double * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432628)

<a id="sym-1434418"></a>

## UE::Geometry::ExactPredicates::Orient3D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 35 · prototype

```
double UE::Geometry::ExactPredicates::Orient3D(const double * PA,const double * PB,const double * PC,const double * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432629)

<a id="sym-1434419"></a>

## UE::Geometry::ExactPredicates::Facing3D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 37 · prototype

```
double UE::Geometry::ExactPredicates::Facing3D(const double * PA,const double * PB,const double * PC,const double * Direction)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432630)

<a id="sym-1434420"></a>

## UE::Geometry::ExactPredicates::Facing2D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 38 · prototype

```
double UE::Geometry::ExactPredicates::Facing2D(const double * PA,const double * PB,const double * Direction)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432631)

<a id="sym-1434421"></a>

## UE::Geometry::ExactPredicates::InCircleInexact

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 40 · prototype

```
double UE::Geometry::ExactPredicates::InCircleInexact(const double * PA,const double * PB,const double * PC,const double * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432632)

<a id="sym-1434422"></a>

## UE::Geometry::ExactPredicates::InCircle

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 41 · prototype

```
double UE::Geometry::ExactPredicates::InCircle(const double * PA,const double * PB,const double * PC,const double * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432633)

<a id="sym-1434423"></a>

## UE::Geometry::ExactPredicates::InSphereInexact

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 43 · prototype

```
double UE::Geometry::ExactPredicates::InSphereInexact(const double * PA,const double * PB,const double * PC,const double * PD,const double * PE)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432634)

<a id="sym-1434424"></a>

## UE::Geometry::ExactPredicates::InSphere

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 44 · prototype

```
double UE::Geometry::ExactPredicates::InSphere(const double * PA,const double * PB,const double * PC,const double * PD,const double * PE)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432635)

<a id="sym-1434425"></a>

## UE::Geometry::ExactPredicates::Orient2DInexact

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 49 · prototype

```
float UE::Geometry::ExactPredicates::Orient2DInexact(const float * PA,const float * PB,const float * PC)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432636)

Комментарий исходника

```
Note: The float versions of these functions can be marginally faster in some cases,
but also are often orders of magnitude slower, and are more likely to fail due to underflow or overflow
Consider calling the double versions even for float inputs.
```

<a id="sym-1434426"></a>

## UE::Geometry::ExactPredicates::Orient2D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 50 · prototype

```
float UE::Geometry::ExactPredicates::Orient2D(const float * PA,const float * PB,const float * PC)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432637)

<a id="sym-1434427"></a>

## UE::Geometry::ExactPredicates::Orient2DOrigin

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 53 · prototype

```
float UE::Geometry::ExactPredicates::Orient2DOrigin(float ax,float ay,float bx,float by)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432638)

Комментарий исходника

```
Specialized version of Orient2D for the case when PC is the origin
```

<a id="sym-1434428"></a>

## UE::Geometry::ExactPredicates::Orient3DInexact

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 55 · prototype

```
float UE::Geometry::ExactPredicates::Orient3DInexact(const float * PA,const float * PB,const float * PC,const float * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432639)

<a id="sym-1434429"></a>

## UE::Geometry::ExactPredicates::Orient3D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 56 · prototype

```
float UE::Geometry::ExactPredicates::Orient3D(const float * PA,const float * PB,const float * PC,const float * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432640)

<a id="sym-1434430"></a>

## UE::Geometry::ExactPredicates::Facing3D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 58 · prototype

```
float UE::Geometry::ExactPredicates::Facing3D(const float * PA,const float * PB,const float * PC,const float * Direction)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432641)

<a id="sym-1434431"></a>

## UE::Geometry::ExactPredicates::Facing2D

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 59 · prototype

```
float UE::Geometry::ExactPredicates::Facing2D(const float * PA,const float * PB,const float * PC)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432642)

<a id="sym-1434432"></a>

## UE::Geometry::ExactPredicates::InCircleInexact

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 61 · prototype

```
float UE::Geometry::ExactPredicates::InCircleInexact(const float * PA,const float * PB,const float * PC,const float * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432643)

<a id="sym-1434433"></a>

## UE::Geometry::ExactPredicates::InCircle

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 62 · prototype

```
float UE::Geometry::ExactPredicates::InCircle(const float * PA,const float * PB,const float * PC,const float * PD)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432644)

<a id="sym-1434434"></a>

## UE::Geometry::ExactPredicates::Orient2

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 71 · function

```
RealType UE::Geometry::ExactPredicates::Orient2(const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & C)
```

AST · строки 71–77

```
73 Объявляет — RealType PA[2]{ A.X, A.Y };
74 Объявляет — RealType PB[2]{ B.X, B.Y };
75 Объявляет — RealType PC[2]{ C.X, C.Y };
76 Возвращает Orient2D(PA, PB, PC)
```

<a id="sym-1434435"></a>

## UE::Geometry::ExactPredicates::Orient2Origin

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 80 · function

```
RealType UE::Geometry::ExactPredicates::Orient2Origin(const TVector2<RealType> & A,const TVector2<RealType> & B)
```

Возвращает результат Orient2DOrigin с аргументами A.X, A.Y, B.X, B.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Orient2DOrigin(A.X, A.Y, B.X, B.Y)
```

<a id="sym-1434436"></a>

## UE::Geometry::ExactPredicates::Orient3

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 90 · function

```
RealType UE::Geometry::ExactPredicates::Orient3(const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & C,const TVector<RealType> & D)
```

AST · строки 90–107

```
94 Объявляет — double PA[3]{ (double)A.X, (double)A.Y, (double)A.Z };
95 Объявляет — double PB[3]{ (double)B.X, (double)B.Y, (double)B.Z };
96 Объявляет — double PC[3]{ (double)C.X, (double)C.Y, (double)C.Z };
97 Объявляет — double PD[3]{ (double)D.X, (double)D.Y, (double)D.Z };
98 Если (std::is_same_v<RealType, double>)
100   Возвращает Orient3D(PA, PB, PC, PD)
102 Иначе
105   Возвращает (RealType)FMath::Sign(Orient3D(PA, PB, PC, PD))
```

<a id="sym-1434437"></a>

## UE::Geometry::ExactPredicates::Facing2

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 114 · function

```
RealType UE::Geometry::ExactPredicates::Facing2(const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & Direction)
```

AST · строки 114–120

```
116 Объявляет — RealType PA[2]{ A.X, A.Y };
117 Объявляет — RealType PB[2]{ B.X, B.Y };
118 Объявляет — RealType Dir[2]{ Direction.X, Direction.Y };
119 Возвращает Facing2D(PA, PB, Dir)
```

<a id="sym-1434438"></a>

## UE::Geometry::ExactPredicates::Facing3

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 127 · function

```
RealType UE::Geometry::ExactPredicates::Facing3(const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & C,const TVector<RealType> & Direction)
```

AST · строки 127–144

```
131 Объявляет — double PA[3]{ (double)A.X, (double)A.Y, (double)A.Z };
132 Объявляет — double PB[3]{ (double)B.X, (double)B.Y, (double)B.Z };
133 Объявляет — double PC[3]{ (double)C.X, (double)C.Y, (double)C.Z };
134 Объявляет — double Dir[3]{ (double)Direction.X, (double)Direction.Y, (double)Direction.Z };
135 Если (std::is_same_v<RealType, double>)
137   Возвращает Facing3D(PA, PB, PC, Dir)
139 Иначе
142   Возвращает (RealType)FMath::Sign(Facing3D(PA, PB, PC, Dir))
```

<a id="sym-1434439"></a>

## UE::Geometry::ExactPredicates::InCircle2

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 154 · function

```
RealType UE::Geometry::ExactPredicates::InCircle2(const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & C,const TVector2<RealType> & D)
```

AST · строки 154–171

```
158 Объявляет — double PA[2]{ (double)A.X, (double)A.Y };
159 Объявляет — double PB[2]{ (double)B.X, (double)B.Y };
160 Объявляет — double PC[2]{ (double)C.X, (double)C.Y };
161 Объявляет — double PD[2]{ (double)D.X, (double)D.Y };
162 Если (std::is_same_v<RealType, double>)
164   Возвращает InCircle(PA, PB, PC, PD)
166 Иначе
169   Возвращает (RealType)FMath::Sign(InCircle(PA, PB, PC, PD))
```

<a id="sym-1434440"></a>

## UE::Geometry::ExactPredicates::InSphere3

Source/Runtime/GeometryCore/Public/CompGeom/ExactPredicates.h, строка 179 · function

```
RealType UE::Geometry::ExactPredicates::InSphere3(const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & C,const TVector<RealType> & D,const TVector<RealType> & E)
```

AST · строки 179–197

```
183 Объявляет — double PA[3]{ (double)A.X, (double)A.Y, (double)A.Z };
184 Объявляет — double PB[3]{ (double)B.X, (double)B.Y, (double)B.Z };
185 Объявляет — double PC[3]{ (double)C.X, (double)C.Y, (double)C.Z };
186 Объявляет — double PD[3]{ (double)D.X, (double)D.Y, (double)D.Z };
187 Объявляет — double PE[3]{ (double)E.X, (double)E.Y, (double)E.Z };
188 Если (std::is_same_v<RealType, double>)
190   Возвращает InSphere(PA, PB, PC, PD, PE)
192 Иначе
195   Возвращает (RealType)FMath::Sign(InSphere(PA, PB, PC, PD, PE))
```

<a id="sym-1434441"></a>

## UE::Geometry::FitKDOPVertices3

Source/Runtime/GeometryCore/Public/CompGeom/FitKDOP3.h, строка 26 · prototype

```
bool UE::Geometry::FitKDOPVertices3(TArrayView<const UE::Math::TVector<RealType>> PlaneDirections,const int32 NumPoints,TFunctionRef<UE::Math::TVector<RealType> (int32)> GetPointFunc,TFunctionRef<bool (int32)> FilterFunc,TArray<UE::Math::TVector<RealType>> & OutVertices,TArray<UE::Math::TPlane<RealType>> * OptionalOutPlanes=nullptr,RealType Epsilon=TMathUtil<RealType>::Epsilon,RealType VertexSnapDistance=(RealType)0.1,RealType Inflate=(RealType)0.1)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432648)

Комментарий исходника

```
Compute the vertices (and optionally planes) of a k-DOP bounding convex hull containing the points returned by GetPointFunc where FilterFunc returns true
```

<a id="sym-1434442"></a>

## UE::Geometry::FitKDOPVertices3

Source/Runtime/GeometryCore/Public/CompGeom/FitKDOP3.h, строка 36 · function

```
bool UE::Geometry::FitKDOPVertices3(TArrayView<const UE::Math::TVector<RealType>> PlaneDirections,const int32 NumPoints,TFunctionRef<UE::Math::TVector<RealType> (int32)> GetPointFunc,TArray<UE::Math::TVector<RealType>> & OutVertices,TArray<UE::Math::TPlane<RealType>> * OptionalOutPlanes=nullptr,RealType Epsilon=TMathUtil<RealType>::Epsilon,RealType VertexSnapDistance=(RealType)0.1,RealType Inflate=(RealType)0.1)
```

AST · строки 36–43

```
42 Возвращает FitKDOPVertices3<RealType>(PlaneDirections, NumPoints, GetPointFunc, [](int32)->bool {return true;}, OutVertices, OptionalOutPlanes, Epsilon, VertexSnapDistance, Inflate)
```

<a id="sym-1434443"></a>

## UE::Geometry::FitKDOPVertices3::__anonda935f0a0102

Source/Runtime/GeometryCore/Public/CompGeom/FitKDOP3.h, строка 42 · function

```
bool UE::Geometry::FitKDOPVertices3::__anonda935f0a0102(int32)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает true
```

<a id="sym-1434444"></a>

## UE::Geometry::FitKDOPVertices3

Source/Runtime/GeometryCore/Public/CompGeom/FitKDOP3.h, строка 49 · function

```
bool UE::Geometry::FitKDOPVertices3(TArrayView<const UE::Math::TVector<RealType>> PlaneDirections,const TArray<UE::Math::TVector<RealType>> & Points,TArray<UE::Math::TVector<RealType>> & OutVertices,TArray<UE::Math::TPlane<RealType>> * OptionalOutPlanes=nullptr,RealType Epsilon=TMathUtil<RealType>::Epsilon,RealType VertexSnapDistance=(RealType)0.1,RealType Inflate=(RealType)0.1)
```

AST · строки 49–56

```
55 Возвращает FitKDOPVertices3<RealType>(PlaneDirections, Points.Num(), [&Points](int32 Idx) {return Points[Idx];}, [](int32)->bool {return true;}, OutVertices, OptionalOutPlanes, Epsilon, VertexSnapDistance, Inflate)
```

<a id="sym-1434445"></a>

## UE::Geometry::FitKDOPVertices3::__anonda935f0a0202

Source/Runtime/GeometryCore/Public/CompGeom/FitKDOP3.h, строка 55 · function

```
UE::Geometry::FitKDOPVertices3::__anonda935f0a0202(int32 Idx)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [&Points]
55 Возвращает Points[Idx]
```

<a id="sym-1434446"></a>

## UE::Geometry::FitKDOPVertices3::__anonda935f0a0302

Source/Runtime/GeometryCore/Public/CompGeom/FitKDOP3.h, строка 55 · function

```
bool UE::Geometry::FitKDOPVertices3::__anonda935f0a0302(int32)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает true
```

<a id="sym-1434447"></a>

## UE::Geometry::FitOrientedBox2Points

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 31 · prototype

```
TOrientedBox2<RealType> UE::Geometry::FitOrientedBox2Points(TArrayView<const TVector2<RealType>> Points,TFunctionRef<RealType (RealType,RealType)> FitFn)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432659)

Комментарий исходника

```
Use the rotating calipers algorithm to find a best-fit oriented bounding box of a point set.
Note it internally computes a 2D convex hull of a point set, and is currently O(n log n) in the number of points.

@param Points		The points to fit
@param FitFn			Function from (Width, Height) -> Fit metric; The box with the lowest fit metric will be chosen
@return				A best-fit TOrientedBox2 that contains the points
```

<a id="sym-1434448"></a>

## UE::Geometry::FitOrientedBox2Points

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 42 · function

```
TOrientedBox2<RealType> UE::Geometry::FitOrientedBox2Points(TArrayView<const TVector2<RealType>> Points,EBox2FitCriteria FitMethod=EBox2FitCriteria::Area)
```

AST · строки 42–58

```
44 Если (FitMethod == EBox2FitCriteria::Area)
46   Возвращает FitOrientedBox2Points(Points, (TFunctionRef<RealType(RealType, RealType)>)[](RealType W, RealType H) -> RealType { return W * H; })
51 Иначе
53   Возвращает FitOrientedBox2Points(Points, (TFunctionRef<RealType(RealType, RealType)>)[](RealType W, RealType H) -> RealType { return W + H; // Note: ok to skip constant factor })
```

<a id="sym-1434449"></a>

## UE::Geometry::FitOrientedBox2Points::__anon50ac1d3e0102

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 47 · function

```
RealType UE::Geometry::FitOrientedBox2Points::__anon50ac1d3e0102(RealType W, RealType H)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает W * H
```

<a id="sym-1434450"></a>

## UE::Geometry::FitOrientedBox2Points::__anon50ac1d3e0202

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 54 · function

```
RealType UE::Geometry::FitOrientedBox2Points::__anon50ac1d3e0202(RealType W, RealType H)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Возвращает W + H
```

<a id="sym-1434451"></a>

## UE::Geometry::FitOrientedBox2SimplePolygon

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 70 · prototype

```
TOrientedBox2<RealType> UE::Geometry::FitOrientedBox2SimplePolygon(TArrayView<const TVector2<RealType>> Polygon,TFunctionRef<RealType (RealType,RealType)> FitFn)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432656)

Комментарий исходника

```
Use the rotating calipers algorithm to find a best-fit oriented bounding box of a simple polygon.
Note the polygon should not be self-intersecting.  O(n) in the number of points.

@param Polygon	The vertices of the simple polygon to fit
@param FitFn		Function from (Width, Height) -> Fit metric; The box with the lowest fit metric will be chosen
@return			A best-fit TOrientedBox2 that contains the points
```

<a id="sym-1434452"></a>

## UE::Geometry::FitOrientedBox2SimplePolygon

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 81 · function

```
TOrientedBox2<RealType> UE::Geometry::FitOrientedBox2SimplePolygon(TArrayView<const TVector2<RealType>> Polygon,EBox2FitCriteria FitMethod=EBox2FitCriteria::Area)
```

AST · строки 81–97

```
83 Если (FitMethod == EBox2FitCriteria::Area)
85   Возвращает FitOrientedBox2SimplePolygon(Polygon, (TFunctionRef<RealType(RealType, RealType)>)[](RealType W, RealType H) -> RealType { return W * H; })
90 Иначе
92   Возвращает FitOrientedBox2SimplePolygon(Polygon, (TFunctionRef<RealType(RealType, RealType)>)[](RealType W, RealType H) -> RealType { return W + H; // Note: ok to skip constant factor })
```

<a id="sym-1434453"></a>

## UE::Geometry::FitOrientedBox2SimplePolygon::__anon50ac1d3e0302

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 86 · function

```
RealType UE::Geometry::FitOrientedBox2SimplePolygon::__anon50ac1d3e0302(RealType W, RealType H)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Возвращает W * H
```

<a id="sym-1434454"></a>

## UE::Geometry::FitOrientedBox2SimplePolygon::__anon50ac1d3e0402

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 93 · function

```
RealType UE::Geometry::FitOrientedBox2SimplePolygon::__anon50ac1d3e0402(RealType W, RealType H)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает W + H
```

<a id="sym-1434455"></a>

## UE::Geometry::FitOrientedBox2ConvexHull

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 110 · prototype

```
TOrientedBox2<RealType> UE::Geometry::FitOrientedBox2ConvexHull(int32 NumPts,TFunctionRef<TVector2<RealType> (int32)> GetHullPt,TFunctionRef<RealType (RealType,RealType)> FitFn)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432651)

Комментарий исходника

```
Use the rotating calipers algorithm to find a best-fit oriented bounding box of a convex hull.

@param NumPts		Number of points in the convex hull
@param GetHullPt		Function(hull point index) -> hull point
@param FitFn			Function from (Width, Height) -> Fit metric; The box with the lowest fit metric will be chosen
@return				A best-fit TOrientedBox2 that contains the points
```

<a id="sym-1434456"></a>

## UE::Geometry::FitOrientedBox2ConvexHull

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 121 · function

```
TOrientedBox2<RealType> UE::Geometry::FitOrientedBox2ConvexHull(int32 NumPts,TFunctionRef<TVector2<RealType> (int32)> GetHullPt,EBox2FitCriteria FitMethod=EBox2FitCriteria::Area)
```

AST · строки 121–137

```
123 Если (FitMethod == EBox2FitCriteria::Area)
125   Возвращает FitOrientedBox2ConvexHull(NumPts, GetHullPt, (TFunctionRef<RealType(RealType, RealType)>)[](RealType W, RealType H) -> RealType { return W * H; })
130 Иначе
132   Возвращает FitOrientedBox2ConvexHull(NumPts, GetHullPt, (TFunctionRef<RealType(RealType, RealType)>)[](RealType W, RealType H) -> RealType { return W + H; // Note: ok to skip constant factor })
```

<a id="sym-1434457"></a>

## UE::Geometry::FitOrientedBox2ConvexHull::__anon50ac1d3e0502

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 126 · function

```
RealType UE::Geometry::FitOrientedBox2ConvexHull::__anon50ac1d3e0502(RealType W, RealType H)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — []
127 Возвращает W * H
```

<a id="sym-1434458"></a>

## UE::Geometry::FitOrientedBox2ConvexHull::__anon50ac1d3e0602

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox2.h, строка 133 · function

```
RealType UE::Geometry::FitOrientedBox2ConvexHull::__anon50ac1d3e0602(RealType W, RealType H)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — []
134 Возвращает W + H
```

<a id="sym-1434459"></a>

## UE::Geometry::FitOrientedBox3Points

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox3.h, строка 35 · prototype

```
TOrientedBox3<RealType> UE::Geometry::FitOrientedBox3Points(int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,TFunctionRef<bool (int32)> Filter,EBox3FitCriteria FitMethod=EBox3FitCriteria::Volume,RealType SameNormalTolerance=0,FProgressCancel * ProgressCancel=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432673)

Комментарий исходника

```
Compute a close-fitting oriented bounding box to the given points.
Relatively expensive; for a faster approximation use DiTOrientedBox.h's ComputeOrientedBBox

@param NumPoints				Number of points to consider
@param GetPointFunc			Function providing array-style access into points
@param Filter				Optional filter to include only a subset of the points in the output hull
@param FitMethod				What criteria to optimize
@param SameNormalTolerance	Tolerance for considering normals the same when choosing projection directions.  If > 0, can save some computation if the convex hull is very large.
@return						A best-fit TOrientedBox3 that contains the points
```

<a id="sym-1434460"></a>

## UE::Geometry::FitOrientedBox3Points

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox3.h, строка 48 · function

```
TOrientedBox3<RealType> UE::Geometry::FitOrientedBox3Points(TArrayView<const TVector<RealType>> Points,EBox3FitCriteria FitMethod=EBox3FitCriteria::Volume,RealType SameNormalTolerance=0,FProgressCancel * ProgressCancel=nullptr)
```

AST · строки 48–55

```
50 Объявляет — auto GetPtFn = [&Points](int32 Idx) { return Points[Idx]; };
54 Возвращает FitOrientedBox3Points(Points.Num(), (TFunctionRef<TVector<RealType>(int32)>)GetPtFn, [](int32 Idx) {return true;}, FitMethod, SameNormalTolerance, ProgressCancel)
```

<a id="sym-1434461"></a>

## UE::Geometry::FitOrientedBox3Points::__anon50ac217f0102

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox3.h, строка 51 · function

```
UE::Geometry::FitOrientedBox3Points::__anon50ac217f0102(int32 Idx)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [&Points]
52 Возвращает Points[Idx]
```

<a id="sym-1434462"></a>

## UE::Geometry::FitOrientedBox3Points::__anon50ac217f0202

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox3.h, строка 54 · function

```
UE::Geometry::FitOrientedBox3Points::__anon50ac217f0202(int32 Idx)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает true
```

<a id="sym-1434463"></a>

## UE::Geometry::OptimizeOrientedBox3Points

Source/Runtime/GeometryCore/Public/CompGeom/FitOrientedBox3.h, строка 70 · prototype

```
TOrientedBox3<RealType> UE::Geometry::OptimizeOrientedBox3Points(const TOrientedBox3<RealType> & InitialBox,int32 NumIterations,int32 NumPoints,TFunctionRef<TVector<RealType> (int32)> GetPointFunc,TFunctionRef<bool (int32)> Filter,EBox3FitCriteria FitMethod=EBox3FitCriteria::Volume,FProgressCancel * ProgressCancel=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432670)

Комментарий исходника

```
Improve an oriented bounding box fit iteratively

@param InitialBox		An initial guess at an oriented bounding box fitting the points
@param NumIterations		How many passes to take to improve the bounding 
@param NumPoints			Number of points to consider
@param GetPointFunc		Function providing array-style access into points
@param Filter			Optional filter to include only a subset of the points in the output hull
@param FitMethod			What criteria to optimize
@return					A best-fit TOrientedBox3 that contains the points
```

<a id="sym-1434464"></a>

## PolygonTriangulation::TriangulateSimplePolygon

Source/Runtime/GeometryCore/Public/CompGeom/PolygonTriangulation.h, строка 27 · prototype

```
void PolygonTriangulation::TriangulateSimplePolygon(const TArray<TVector2<RealType>> & VertexPositions,TArray<FIndex3i> & OutTriangles,bool bOrientAsHoleFill=true)
```

Употребления имени в той же области · [строка 42](symbols-1434.md#sym-1433507) · [строка 282](symbols-1434.md#sym-1433528) · [строка 474](symbols-1434.md#sym-1433529) · [строка 664](symbols-1434.md#sym-1433530)

Комментарий исходника

```
Compute triangulation of simple 2D polygon using ear-clipping
@param VertexPositions ordered vertices of 2D polygon
@param OutTriangles computed triangulation. Each triangle is a tuple of indices into VertexPositions.
@param bOrientAsHoleFill if true, output triangles are wound opposite of the input polygon; this is typically desired when the polygon comes from the boundary of a hole
```

<a id="sym-1434465"></a>

## PolygonTriangulation::ComputePolygonPlane

Source/Runtime/GeometryCore/Public/CompGeom/PolygonTriangulation.h, строка 37 · prototype

```
RealType PolygonTriangulation::ComputePolygonPlane(const TArray<TVector<RealType>> & VertexPositions,TVector<RealType> & PlaneNormalOut,TVector<RealType> & PlanePointOut)
```

Употребления имени в той же области · [строка 275](symbols-1433.md#sym-1432696)

Комментарий исходника

```
Computes a plane centroid and plane normal from an input 3D polygon.
@param VertexPositions ordered vertices of 3D polygon.
@param PlaneNormalOut normal of the computed plane. Will be normalized.
@param PlanePointOut centroid of the computed plane.
@return Area of the polygon.
```

<a id="sym-1434466"></a>

## PolygonTriangulation::TriangulateSimplePolygon

Source/Runtime/GeometryCore/Public/CompGeom/PolygonTriangulation.h, строка 47 · prototype

```
void PolygonTriangulation::TriangulateSimplePolygon(const TArray<TVector<RealType>> & VertexPositions,TArray<FIndex3i> & OutTriangles,bool bOrientAsHoleFill=true)
```

Употребления имени в той же области · [строка 42](symbols-1434.md#sym-1433507) · [строка 282](symbols-1434.md#sym-1433528) · [строка 474](symbols-1434.md#sym-1433529) · [строка 664](symbols-1434.md#sym-1433530)

Комментарий исходника

```
Compute triangulation of 3D simple polygon using ear-clipping
@param VertexPositions ordered vertices of 3D polygon
@param OutTriangles computed triangulation. Each triangle is a tuple of indices into VertexPositions.
@param bOrientAsHoleFill if true, output triangles are wound opposite of the input polygon; this is typically desired when the polygon comes from the boundary of a hole
```

<a id="sym-1434467"></a>

## UE::Geometry::CurveUtil::GetPrevNext

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 30 · function

```
void UE::Geometry::CurveUtil::GetPrevNext(const TArrayView<const VectorType> & Vertices,int32 Idx,VectorType & OutPrev,VectorType & OutNext)
```

AST · строки 30–47

```
32 Объявляет — int32 NextIdx = Idx + 1;
33 Объявляет — int32 PrevIdx = Idx - 1;
34 Объявляет — int32 NV = Vertices.Num();
35 Если (bLoop)
37   Записывает в NextIdx значение NextIdx % NV
38   Записывает в PrevIdx значение (PrevIdx + NV) % NV
40 Иначе
42   Записывает в NextIdx значение FMath::Min(NV - 1, NextIdx)
43   Записывает в PrevIdx значение FMath::Max(0, PrevIdx)
45 Записывает в OutNext значение Vertices[NextIdx]
46 Записывает в OutPrev значение Vertices[PrevIdx]
```

<a id="sym-1434468"></a>

## UE::Geometry::CurveUtil::GetVectorsToPrevNext

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 54 · function

```
void UE::Geometry::CurveUtil::GetVectorsToPrevNext(const TArrayView<const VectorType> & Vertices,int32 VertexIndex,VectorType & OutToPrev,VectorType & OutToNext,bool bNormalize)
```

AST · строки 54–64

```
56 Вызывает GetPrevNext<RealType, VectorType, bLoop>(Vertices, VertexIndex, OutToPrev, OutToNext)
57 Обновляет OutToNext операцией -= с Vertices[VertexIndex]
58 Обновляет OutToPrev операцией -= с Vertices[VertexIndex]
59 Если (bNormalize)
61   Вызывает Normalize(OutToNext)
62   Вызывает Normalize(OutToPrev)
```

<a id="sym-1434469"></a>

## UE::Geometry::CurveUtil::GetVectorsToPrevNext

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 71 · function

```
void UE::Geometry::CurveUtil::GetVectorsToPrevNext(const TArrayView<const VectorType> & Vertices,int32 VertexIndex,VectorType & OutToPrev,VectorType & OutToNext,bool bNormalize,bool bLoop)
```

AST · строки 71–81

```
73 Если (bLoop)
75   Вызывает GetVectorsToPrevNext<RealType, VectorType, true>(Vertices, VertexIndex, OutToPrev, OutToNext, bNormalize)
77 Иначе
79   Вызывает GetVectorsToPrevNext<RealType, VectorType, false>(Vertices, VertexIndex, OutToPrev, OutToNext, bNormalize)
```

<a id="sym-1434470"></a>

## UE::Geometry::CurveUtil::Tangent

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 87 · function

```
VectorType UE::Geometry::CurveUtil::Tangent(const TArrayView<const VectorType> & Vertices,int32 Idx)
```

AST · строки 87–92

```
89 Объявляет — VectorType Prev, Next;
90 Вызывает GetPrevNext<RealType, VectorType, bLoop>(Vertices, Idx, Prev, Next)
91 Возвращает Normalized(Next - Prev)
```

<a id="sym-1434471"></a>

## UE::Geometry::CurveUtil::Tangent

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 98 · function

```
VectorType UE::Geometry::CurveUtil::Tangent(const TArrayView<const VectorType> & Vertices,int32 Idx,bool bLoop=false)
```

AST · строки 98–103

```
100 Возвращает bLoop ? Tangent<RealType, VectorType, true>(Vertices, Idx) : Tangent<RealType, VectorType, false>(Vertices, Idx)
```

<a id="sym-1434472"></a>

## UE::Geometry::CurveUtil::GetNormal_FaceAvg2

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 112 · function

```
VectorType UE::Geometry::CurveUtil::GetNormal_FaceAvg2(const TArrayView<const VectorType> & Vertices,int VertexIndex)
```

AST · строки 112–127

```
114 Объявляет — TVector2<RealType> ToPrev, ToNext;
115 Вызывает GetVectorsToPrevNext<RealType, VectorType, bLoop>(Vertices, VertexIndex, ToPrev, ToNext, true)
117 Объявляет — TVector2<RealType> N = (PerpCW(ToNext) - PerpCW(ToPrev));
118 Объявляет — RealType Len = Normalize(N);
119 Если (Len == 0)
121   Возвращает Normalized(ToNext + ToPrev)
123 Иначе
125   Возвращает N
```

<a id="sym-1434473"></a>

## UE::Geometry::CurveUtil::SignedArea2

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 133 · function

```
RealType UE::Geometry::CurveUtil::SignedArea2(const TArrayView<const VectorType> & Vertices)
```

AST · строки 133–148

```
135 Объявляет — RealType Area = 0;
136 Объявляет — int N = Vertices.Num();
137 Если (N == 0)
139   Возвращает 0
141 Цикл — for (int Idx = 0, PrevIdx = N-1; Idx < N; PrevIdx=Idx++)
143   Объявляет — const TVector2<RealType>& V1 = Vertices[PrevIdx];
144   Объявляет — const TVector2<RealType>& V2 = Vertices[Idx];
145   Обновляет Area операцией += с V1.X * V2.Y - V1.Y * V2.X
147 Возвращает static_cast<RealType>(Area * 0.5)
```

<a id="sym-1434474"></a>

## UE::Geometry::CurveUtil::WindingIntegral2

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 154 · function

```
RealType UE::Geometry::CurveUtil::WindingIntegral2(const TArrayView<const VectorType> & Vertices,const VectorType & QueryPoint)
```

AST · строки 154–167

```
156 Объявляет — RealType Sum = 0;
157 Объявляет — int N = Vertices.Num();
158 Объявляет — VectorType A = Vertices[N-1] - QueryPoint, B = VectorType::Zero();
159 Цикл — for (int Idx = 0; Idx < N; ++Idx)
161   Записывает в B значение Vertices[Idx] - QueryPoint
163   Обновляет Sum операцией += с TMathUtil<RealType>::Atan2(A.X * B.Y - A.Y * B.X, A.X * B.X + A.Y * B.Y)
164   Записывает в A значение B
166 Возвращает Sum / FMathd::TwoPi
```

<a id="sym-1434475"></a>

## UE::Geometry::CurveUtil::ProjectToSegment

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 180 · function

```
RealType UE::Geometry::CurveUtil::ProjectToSegment(const VectorType & SegA,const VectorType & SegB,RealType & OutSegLenSq,const VectorType & ToProject,RealType ToleranceSquared=(RealType)1e-16)
```

AST · строки 180–185

```
182 Объявляет — VectorType ABVec = SegB - SegA;
183 Записывает в OutSegLenSq значение ABVec.SquaredLength()
184 Возвращает FMath::Clamp(OutSegLenSq > ToleranceSquared ? ((ToProject - SegA) | ABVec) / OutSegLenSq : .5, (RealType)0., (RealType)1.)
```

<a id="sym-1434476"></a>

## UE::Geometry::CurveUtil::ProjectToCurve

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 201 · function

```
bool UE::Geometry::CurveUtil::ProjectToCurve(const TArrayView<const VectorType> & Vertices,bool bLoop,const VectorType & QueryPoint,RealType & OutDistanceSq,int & OutNearestSegIndex,VectorType & OutNearestPoint,RealType & OutNearestSegmentUnitParam,RealType * OutNearestSegmentParam=nullptr)
```

AST · строки 201–255

```
203 Записывает в OutDistanceSq значение TNumericLimits<RealType>::Max()
204 Записывает в OutNearestSegIndex значение INDEX_NONE
205 Записывает в OutNearestSegmentUnitParam значение TNumericLimits<RealType>::Max()
206 Если (OutNearestSegmentParam)
208   Записывает в *OutNearestSegmentParam значение TNumericLimits<RealType>::Max()
212 Если (Vertices.Num() < 2)
214   Если (Vertices.Num() == 1)
216     Записывает в OutNearestPoint значение Vertices[0]
217     Записывает в OutDistanceSq значение VectorType::DistSquared(OutNearestPoint, QueryPoint)
218     Возвращает true
220   Иначе
222     Возвращает false
226 Объявляет — auto ProjectToSegmentHelper = [&Vertices, &QueryPoint, &OutNearestSegIndex, &OutNearestPoint, &OutNearestSegmentUnitParam, OutNearestSegmentParam, &OutDistanceSq](int32 SegIdx, int32 EndIdx) { VectorType A = Vertices[SegIdx], B = Vertices[EndIdx]; RealType SegLenSq; RealType LerpParam = ProjectToSegment(A, B, SegLenSq, QueryPoint); VectorType ProjectedSegmentPoint = FMath::Lerp(A, B, LerpParam); RealType DSq = VectorType::DistSquared(ProjectedSegmentPoint, QueryPoint); if (DSq < OutDistanceSq) { OutDistanceSq = DSq; OutNearestSegIndex = SegIdx; OutNearestPoint = ProjectedSegmentPoint; OutNearestSegmentUnitParam = LerpParam; if (OutNearestSegmentParam) { // Convert LerpParam (0 to 1 range) to SegParam (+/- Extent aka Half-Length range) *OutNearestSegmentParam = (LerpParam - (RealType).5) * FMath::Sqrt(SegLenSq); } } };
246 Цикл — for (int SegIdx = 0, N = Vertices.Num(); SegIdx + 1 < N; ++SegIdx)
248   Вызывает ProjectToSegmentHelper(SegIdx, SegIdx + 1)
250 Если (bLoop)
252   Вызывает ProjectToSegmentHelper(Vertices.Num() - 1, 0)
254 Возвращает true
```

<a id="sym-1434477"></a>

## UE::Geometry::CurveUtil::ProjectToCurve::__anon0fc116d70102

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 227 · function

```
UE::Geometry::CurveUtil::ProjectToCurve::__anon0fc116d70102(int32 SegIdx, int32 EndIdx)
```

Лямбда AST · строки 227–245

```
226 Захват лямбды — [&Vertices, &QueryPoint, &OutNearestSegIndex, &OutNearestPoint, &OutNearestSegmentUnitParam, OutNearestSegmentParam, &OutDistanceSq]
228 Объявляет — VectorType A = Vertices[SegIdx], B = Vertices[EndIdx];
229 Объявляет — RealType SegLenSq;
230 Объявляет — RealType LerpParam = ProjectToSegment(A, B, SegLenSq, QueryPoint);
231 Объявляет — VectorType ProjectedSegmentPoint = FMath::Lerp(A, B, LerpParam);
232 Объявляет — RealType DSq = VectorType::DistSquared(ProjectedSegmentPoint, QueryPoint);
233 Если (DSq < OutDistanceSq)
235   Записывает в OutDistanceSq значение DSq
236   Записывает в OutNearestSegIndex значение SegIdx
237   Записывает в OutNearestPoint значение ProjectedSegmentPoint
238   Записывает в OutNearestSegmentUnitParam значение LerpParam
239   Если (OutNearestSegmentParam)
242     Записывает в *OutNearestSegmentParam значение (LerpParam - (RealType).5) * FMath::Sqrt(SegLenSq)
```

<a id="sym-1434478"></a>

## UE::Geometry::CurveUtil::Contains2

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 262 · function

```
bool UE::Geometry::CurveUtil::Contains2(const TArrayView<const VectorType> & Vertices,const VectorType & QueryPoint)
```

AST · строки 262–299

```
264 Объявляет — int WindingNumber = 0;
266 Объявляет — int N = Vertices.Num();
267 Если (N == 0)
269   Возвращает false
271 Объявляет — VectorType A = Vertices[N - 1], B = VectorType::Zero();
272 Цикл — for (int Idx = 0; Idx < N; ++Idx)
274   Записывает в B значение Vertices[Idx]
276   Если (A.Y <= QueryPoint.Y)
278     Если (B.Y > QueryPoint.Y)
280       Если (Orient(A, B, QueryPoint) > 0)
282         Операция — ++WindingNumber
286   Иначе
288     Если (B.Y <= QueryPoint.Y)
290       Если (Orient(A, B, QueryPoint) < 0)
292         Операция — --WindingNumber
296   Записывает в A значение B
298 Возвращает WindingNumber != 0
```

<a id="sym-1434479"></a>

## UE::Geometry::CurveUtil::ArcLength

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 302 · function

```
RealType UE::Geometry::CurveUtil::ArcLength(const TArrayView<const VectorType> & Vertices,bool bLoop=false)
```

AST · строки 302–314

```
303 Объявляет — RealType Sum = 0;
304 Объявляет — int32 NV = Vertices.Num();
305 Цикл — for (int i = 1; i < NV; ++i)
307   Обновляет Sum операцией += с Distance(Vertices[i], Vertices[i-1])
309 Если (bLoop && NV > 1)
311   Обновляет Sum операцией += с Distance(Vertices[NV-1], Vertices[0])
313 Возвращает Sum
```

<a id="sym-1434480"></a>

## UE::Geometry::CurveUtil::FindNearestIndex

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 317 · function

```
int UE::Geometry::CurveUtil::FindNearestIndex(const TArrayView<const VectorType> & Vertices,const VectorType & V)
```

AST · строки 317–332

```
319 Объявляет — int iNearest = -1;
320 Объявляет — RealType dNear = TMathUtil<RealType>::MaxReal;
321 Объявляет — int N = Vertices.Num();
322 Цикл — for ( int i = 0; i < N; ++i )
324   Объявляет — RealType dSqr = DistanceSquared(Vertices[i], V);
325   Если (dSqr < dNear)
327     Записывает в dNear значение dSqr
328     Записывает в iNearest значение i
331 Возвращает iNearest
```

<a id="sym-1434481"></a>

## UE::Geometry::CurveUtil::ClipConvexToBounds

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 343 · function

```
void UE::Geometry::CurveUtil::ClipConvexToBounds(TArray<VectorType> & Vertices,VectorType Min,VectorType Max)
```

AST · строки 343–405

```
345 Объявляет — TArray<VectorType> Clipped;
346 Вызывает Clipped.Reserve(Vertices.Num())
347 Объявляет — VectorType SidePt = Min;
348 Цикл — for (int32 SideIdx = 0; SideIdx < 2; ++SideIdx, SidePt = Max)
350   Объявляет — int32 SideSign = -SideIdx * 2 + 1;
351   Цикл — for (int32 ClipDim = 0; ClipDim < ClipDims; ++ClipDim)
353     Объявляет — RealType ClipCoord = SidePt[ClipDim];
354     Объявляет — int32 VertNum = Vertices.Num();
355     Объявляет — int32 StartCur, StartPrev;
356     Если (bLoop)
358       Записывает в StartCur значение 0
359       Записывает в StartPrev значение VertNum - 1
361     Иначе
363       Записывает в StartCur значение 1
364       Записывает в StartPrev значение 0
366     Объявляет — RealType PrevDist = (Vertices[StartPrev][ClipDim] - ClipCoord) * RealType(SideSign);
367     Если (!bLoop)
369       Если (PrevDist >= 0)
371         Вызывает Clipped.Add(Vertices[0])
374     Цикл — for (int32 CurIdx = StartCur, PrevIdx = StartPrev; CurIdx < VertNum; PrevIdx = CurIdx++)
376       Объявляет — RealType CurDist = (Vertices[CurIdx][ClipDim] - ClipCoord) * RealType(SideSign);
377       Если (CurDist >= 0)
379         Если (PrevDist < 0 && CurDist > 0)
381           Объявляет — RealType T = CurDist / (CurDist - PrevDist);
382           Объявляет — VectorType LerpVec = Lerp(Vertices[CurIdx], Vertices[PrevIdx], T);
383           Записывает в LerpVec[ClipDim] значение ClipCoord
384           Вызывает Clipped.Add(LerpVec)
386         Вызывает Clipped.Add(Vertices[CurIdx])
388       Иначе
388         Если (PrevDist > 0)
390           Объявляет — RealType T = CurDist / (CurDist - PrevDist);
391           Объявляет — VectorType LerpVec = Lerp(Vertices[CurIdx], Vertices[PrevIdx], T);
392           Записывает в LerpVec[ClipDim] значение ClipCoord
393           Вызывает Clipped.Add(LerpVec)
395       Записывает в PrevDist значение CurDist
397     Вызывает Swap(Vertices, Clipped)
398     Если (Vertices.IsEmpty())
400       Завершает вызов без значения
402     Вызывает Clipped.Reset()
```

<a id="sym-1434482"></a>

## UE::Geometry::CurveUtil::ClipConvexToPlane

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 418 · function

```
bool UE::Geometry::CurveUtil::ClipConvexToPlane(TArray<VectorType> & Vertices,const TPlane<RealType> & Plane,TArray<VectorType> & OutClipped,bool bKeepPositiveSide=false)
```

AST · строки 418–474

```
420 Вызывает OutClipped.Reset(Vertices.Num())
421 Объявляет — bool bWasClipped = false;
422 Объявляет — int32 VertNum = Vertices.Num();
423 Объявляет — int32 StartCur, StartPrev;
424 Если (bLoop)
426   Записывает в StartCur значение 0
427   Записывает в StartPrev значение VertNum - 1
429 Иначе
431   Записывает в StartCur значение 1
432   Записывает в StartPrev значение 0
434 Объявляет — RealType SideSign = bKeepPositiveSide ? (RealType)1 : (RealType)-1;
435 Объявляет — RealType PrevDist = Plane.PlaneDot(Vertices[StartPrev]) * RealType(SideSign);
436 Если (!bLoop)
438   Если (PrevDist >= 0)
440     Вызывает OutClipped.Add(Vertices[0])
442   Иначе
444     Записывает в bWasClipped значение true
447 Цикл — for (int32 CurIdx = StartCur, PrevIdx = StartPrev; CurIdx < VertNum; PrevIdx = CurIdx++)
449   Объявляет — RealType CurDist = Plane.PlaneDot(Vertices[CurIdx]) * RealType(SideSign);
450   Если (CurDist >= 0)
452     Если (PrevDist < 0 && CurDist > 0)
454       Объявляет — RealType T = CurDist / (CurDist - PrevDist);
455       Объявляет — VectorType LerpVec = Lerp(Vertices[CurIdx], Vertices[PrevIdx], T);
456       Вызывает OutClipped.Add(LerpVec)
457       Записывает в bWasClipped значение true
459     Вызывает OutClipped.Add(Vertices[CurIdx])
461   Иначе
463     Записывает в bWasClipped значение true
464     Если (PrevDist > 0)
466       Объявляет — RealType T = CurDist / (CurDist - PrevDist);
467       Объявляет — VectorType LerpVec = Lerp(Vertices[CurIdx], Vertices[PrevIdx], T);
468       Вызывает OutClipped.Add(LerpVec)
471   Записывает в PrevDist значение CurDist
473 Возвращает bWasClipped
```

<a id="sym-1434483"></a>

## UE::Geometry::CurveUtil::IsConvex2

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 485 · function

```
bool UE::Geometry::CurveUtil::IsConvex2(const TArrayView<const VectorType> Vertices,RealType Tolerance=TMathUtil<RealType>::ZeroTolerance,bool bDegenerateIsConvex=true)
```

AST · строки 485–530

```
488 Объявляет — int32 N = Vertices.Num();
489 Если (N < 3)
492   Возвращает bDegenerateIsConvex
494 Объявляет — VectorType FromPrev = Vertices[N - 1] - Vertices[N - 2];
495 Объявляет — int32 UsedPrevIdx = N - 2;
496 Цикл с условием — while (!FromPrev.Normalize(0))
498   Операция — UsedPrevIdx--
499   Если (UsedPrevIdx < 0)
501     Возвращает bDegenerateIsConvex
503   Записывает в FromPrev значение Vertices[N - 1] - Vertices[UsedPrevIdx]
505 Объявляет — bool bSeenNeg = false, bSeenPos = false;
506 Объявляет — RealType AngleSum = 0;
507 Объявляет — int32 NonZeroEdges = 0;
508 Цикл — for (int32 Cur = N-1, Next = 0; Next < N; Next++)
510   Объявляет — VectorType ToNext = Vertices[Next] - Vertices[Cur];
511   Если (!ToNext.Normalize(0))
513     Переходит к следующей итерации — continue;
515   Объявляет — RealType Angle = SignedAngleR(FromPrev, ToNext);
516   Обновляет bSeenNeg операцией |= с (Angle < -Tolerance)
517   Обновляет bSeenPos операцией |= с (Angle > Tolerance)
518   Обновляет AngleSum операцией += с Angle
519   Записывает в FromPrev значение ToNext
520   Записывает в Cur значение Next
521   Операция — NonZeroEdges++
523 Если (NonZeroEdges < 3)
525   Возвращает bDegenerateIsConvex
527 Возвращает !(bSeenNeg && bSeenPos) // curve should only turn one way, and // curve should loop only once, turning 2*Pi radians in that one direction && int(TMathUtil<RealType>::Round(AngleSum / TMathUtil<RealType>::TwoPi)) == (int)bSeenPos - (int)bSeenNeg
```

<a id="sym-1434484"></a>

## UE::Geometry::CurveUtil::ProjectPointInsideConvexPolygon

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 540 · function

```
bool UE::Geometry::CurveUtil::ProjectPointInsideConvexPolygon(const TArrayView<const TVector2<RealType>> Vertices,TVector2<RealType> & ProjPt,bool bReverseOrientation=false)
```

AST · строки 540–563

```
542 Объявляет — bool bProjected = false;
543 Объявляет — const int32 N = Vertices.Num();
544 Цикл — for (int32 Idx = 0, PrevIdx = N - 1; Idx < N; PrevIdx = Idx++)
546   Объявляет — const TVector2<RealType>& V1 = Vertices[PrevIdx];
547   Объявляет — const TVector2<RealType>& V2 = Vertices[Idx];
548   Объявляет — TVector2<RealType> ToPt = ProjPt - V1;
549   Объявляет — TVector2<RealType> Normal = PerpCW<RealType>(V2 - V1);
550   Объявляет — RealType Orient = ToPt.Dot(Normal);
551   Объявляет — bool bOutside = bReverseOrientation ? Orient < 0 : Orient > 0;
552   Если (bOutside)
554     Объявляет — RealType SqLen = Normal.SquaredLength();
555     Если (SqLen > (RealType)FLT_MIN)
557       Записывает в bProjected значение true
558       Обновляет ProjPt операцией -= с Normal * Orient / SqLen
562 Возвращает bProjected
```

<a id="sym-1434485"></a>

## UE::Geometry::CurveUtil::InPlaceSmooth

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 570 · function

```
void UE::Geometry::CurveUtil::InPlaceSmooth(TArrayView<VectorType> Vertices,int StartIdx,int EndIdx,double Alpha,int NumIterations,bool bClosed)
```

AST · строки 570–604

```
572 Объявляет — int N = Vertices.Num();
573 Если ( bClosed )
575   Цикл — for (int Iter = 0; Iter < NumIterations; ++Iter)
577     Цикл — for (int ii = StartIdx; ii < EndIdx; ++ii)
579       Объявляет — int i = (ii % N);
580       Объявляет — int iPrev = (ii == 0) ? N - 1 : ii - 1;
581       Объявляет — int iNext = (ii + 1) % N;
582       Объявляет — TVector<RealType> prev = Vertices[iPrev], next = Vertices[iNext];
583       Объявляет — TVector<RealType> c = (prev + next) * 0.5f;
584       Записывает в Vertices[i] значение (1 - Alpha) * Vertices[i] + (Alpha) * c
588 Иначе
590   Цикл — for (int Iter = 0; Iter < NumIterations; ++Iter)
592     Цикл — for (int i = StartIdx; i < EndIdx; ++i)
594       Если (i == 0 || i >= N - 1)
596         Переходит к следующей итерации — continue;
598       Объявляет — TVector<RealType> prev = Vertices[i - 1], next = Vertices[i + 1];
599       Объявляет — TVector<RealType> c = (prev + next) * 0.5f;
600       Записывает в Vertices[i] значение (1 - Alpha) * Vertices[i] + (Alpha) * c
```

<a id="sym-1434486"></a>

## UE::Geometry::CurveUtil::IterativeSmooth

Source/Runtime/GeometryCore/Public/Curve/CurveUtil.h, строка 612 · function

```
void UE::Geometry::CurveUtil::IterativeSmooth(TArrayView<VectorType> Vertices,int StartIdx,int EndIdx,double Alpha,int NumIterations,bool bClosed)
```

AST · строки 612–662

```
614 Объявляет — int N = Vertices.Num();
615 Объявляет — TArray<TVector<RealType>> Buffer;
616 Вызывает Buffer.SetNumZeroed(N)
618 Если (bClosed)
620   Цикл — for (int Iter = 0; Iter < NumIterations; ++Iter)
622     Цикл — for (int ii = StartIdx; ii < EndIdx; ++ii)
624       Объявляет — int i = (ii % N);
625       Объявляет — int iPrev = (ii == 0) ? N - 1 : ii - 1;
626       Объявляет — int iNext = (ii + 1) % N;
627       Объявляет — TVector<RealType> prev = Vertices[iPrev], next = Vertices[iNext];
628       Объявляет — TVector<RealType> c = (prev + next) * 0.5f;
629       Записывает в Buffer[i] значение (1 - Alpha) * Vertices[i] + (Alpha) * c
631     Цикл — for (int ii = StartIdx; ii < EndIdx; ++ii)
633       Объявляет — int i = (ii % N);
634       Записывает в Vertices[i] значение Buffer[i]
638 Иначе
640   Цикл — for (int Iter = 0; Iter < NumIterations; ++Iter)
642     Цикл — for (int i = StartIdx; i < EndIdx && i < N; ++i)
644       Если (i == 0 || i == N - 1)
646         Переходит к следующей итерации — continue;
648       Объявляет — TVector<RealType> prev = Vertices[i - 1], next = Vertices[i + 1];
649       Объявляет — TVector<RealType> c = (prev + next) * 0.5f;
650       Записывает в Buffer[i] значение (1 - Alpha) * Vertices[i] + (Alpha) * c
652     Цикл — for (int i = StartIdx; i < EndIdx && i < N; ++i)
654       Если (i == 0 || i == N - 1)
656         Переходит к следующей итерации — continue;
658       Записывает в Vertices[i] значение Buffer[i]
```

<a id="sym-1434487"></a>

## UE::Geometry::FDynamicGraph::InvalidEdgeV

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 35 · function

```
FIndex2i UE::Geometry::FDynamicGraph::InvalidEdgeV()
```

Возвращает результат FIndex2i с аргументами InvalidID, InvalidID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FIndex2i(InvalidID, InvalidID)
```

<a id="sym-1434488"></a>

## UE::Geometry::FDynamicGraph::InvalidEdge3

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 39 · function

```
FEdge UE::Geometry::FDynamicGraph::InvalidEdge3()
```

AST · строки 39–42

```
41 Возвращает FEdge{InvalidID, InvalidID, InvalidID}
```

<a id="sym-1434489"></a>

## UE::Geometry::FDynamicGraph::FDynamicGraph

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 58 · function

```
UE::Geometry::FDynamicGraph::FDynamicGraph()
```

AST · строки 58–61

```
59 Инициализирует — : max_group_id(0)
60 Пустое тело функции.
```

<a id="sym-1434490"></a>

## UE::Geometry::FDynamicGraph::~FDynamicGraph

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 63 · prototype

```
UE::Geometry::FDynamicGraph::~FDynamicGraph()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434491"></a>

## UE::Geometry::FDynamicGraph::updateTimeStamp

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 66 · function

```
void UE::Geometry::FDynamicGraph::updateTimeStamp(bool bShapeChange)
```

AST · строки 66–73

```
68 Операция — timestamp++
69 Если (bShapeChange)
71   Операция — shape_timestamp++
```

<a id="sym-1434492"></a>

## UE::Geometry::FDynamicGraph::Timestamp

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 76 · function

```
int UE::Geometry::FDynamicGraph::Timestamp() const
```

AST · строки 76–79

```
78 Возвращает timestamp
```

<a id="sym-1434493"></a>

## UE::Geometry::FDynamicGraph::ShapeTimestamp

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 80 · function

```
int UE::Geometry::FDynamicGraph::ShapeTimestamp() const
```

AST · строки 80–83

```
82 Возвращает shape_timestamp
```

<a id="sym-1434494"></a>

## UE::Geometry::FDynamicGraph::VertexCount

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 85 · function

```
int UE::Geometry::FDynamicGraph::VertexCount() const
```

Возвращает результат vertices_refcount.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает vertices_refcount.GetCount()
```

<a id="sym-1434495"></a>

## UE::Geometry::FDynamicGraph::EdgeCount

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 89 · function

```
int UE::Geometry::FDynamicGraph::EdgeCount() const
```

Возвращает результат edges_refcount.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает edges_refcount.GetCount()
```

<a id="sym-1434496"></a>

## UE::Geometry::FDynamicGraph::MaxVertexID

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 95 · function

```
int UE::Geometry::FDynamicGraph::MaxVertexID() const
```

Возвращает результат vertices_refcount.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает vertices_refcount.GetMaxIndex()
```

<a id="sym-1434497"></a>

## UE::Geometry::FDynamicGraph::MaxEdgeID

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 99 · function

```
int UE::Geometry::FDynamicGraph::MaxEdgeID() const
```

Возвращает результат edges_refcount.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает edges_refcount.GetMaxIndex()
```

<a id="sym-1434498"></a>

## UE::Geometry::FDynamicGraph::MaxGroupID

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 103 · function

```
int UE::Geometry::FDynamicGraph::MaxGroupID() const
```

AST · строки 103–106

```
105 Возвращает max_group_id
```

<a id="sym-1434499"></a>

## UE::Geometry::FDynamicGraph::IsVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 108 · function

```
bool UE::Geometry::FDynamicGraph::IsVertex(int VID) const
```

Возвращает результат vertices_refcount.IsValid с аргументами VID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает vertices_refcount.IsValid(VID)
```

<a id="sym-1434500"></a>

## UE::Geometry::FDynamicGraph::IsEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 112 · function

```
bool UE::Geometry::FDynamicGraph::IsEdge(int EID) const
```

Возвращает результат edges_refcount.IsValid с аргументами EID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает edges_refcount.IsValid(EID)
```

<a id="sym-1434501"></a>

## UE::Geometry::FDynamicGraph::VtxVerticesItr

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 120 · function

```
FSmallListSet::MappedValueEnumerable UE::Geometry::FDynamicGraph::VtxVerticesItr(int VID) const
```

AST · строки 120–124

```
122 Вызывает check(vertices_refcount.IsValid(VID))
123 Возвращает vertex_edges.MappedValues(VID, [VID, this](int EID) { return edge_other_v(EID, VID); })
```

<a id="sym-1434502"></a>

## UE::Geometry::FDynamicGraph::VtxVerticesItr::__anonb70d690b0102

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 123 · function

```
UE::Geometry::FDynamicGraph::VtxVerticesItr::__anonb70d690b0102(int EID)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [VID, this]
123 Возвращает edge_other_v(EID, VID)
```

<a id="sym-1434503"></a>

## UE::Geometry::FDynamicGraph::VtxEdgesItr

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 129 · function

```
FSmallListSet::ValueEnumerable UE::Geometry::FDynamicGraph::VtxEdgesItr(int VID) const
```

AST · строки 129–133

```
131 Вызывает check(vertices_refcount.IsValid(VID))
132 Возвращает vertex_edges.Values(VID)
```

<a id="sym-1434504"></a>

## UE::Geometry::FDynamicGraph::GetVtxEdgeCount

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 135 · function

```
int UE::Geometry::FDynamicGraph::GetVtxEdgeCount(int VID) const
```

AST · строки 135–138

```
137 Возвращает vertices_refcount.IsValid(VID) ? vertex_edges.GetCount(VID) : -1
```

<a id="sym-1434505"></a>

## UE::Geometry::FDynamicGraph::GetMaxVtxEdgeCount

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 140 · function

```
int UE::Geometry::FDynamicGraph::GetMaxVtxEdgeCount() const
```

AST · строки 140–148

```
142 Объявляет — int max = 0;
143 Перебор — for (int VID : vertices_refcount.Indices())
145   Записывает в max значение FMath::Max(max, vertex_edges.GetCount(VID))
147 Возвращает max
```

<a id="sym-1434506"></a>

## UE::Geometry::FDynamicGraph::GetEdgeV

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 150 · function

```
FIndex2i UE::Geometry::FDynamicGraph::GetEdgeV(int EID) const
```

AST · строки 150–153

```
152 Возвращает edges_refcount.IsValid(EID) ? FIndex2i(edges[EID].A, edges[EID].B) : InvalidEdgeV()
```

<a id="sym-1434507"></a>

## UE::Geometry::FDynamicGraph::GetEdgeGroup

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 155 · function

```
int UE::Geometry::FDynamicGraph::GetEdgeGroup(int EID) const
```

AST · строки 155–158

```
157 Возвращает edges_refcount.IsValid(EID) ? edges[EID].Group : -1
```

<a id="sym-1434508"></a>

## UE::Geometry::FDynamicGraph::SetEdgeGroup

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 160 · function

```
void UE::Geometry::FDynamicGraph::SetEdgeGroup(int EID,int GroupID)
```

AST · строки 160–169

```
162 Вызывает check(edges_refcount.IsValid(EID))
163 Если (edges_refcount.IsValid(EID))
165   Записывает в edges[EID].Group значение GroupID
166   Записывает в max_group_id значение FMath::Max(max_group_id, GroupID + 1)
167   Вызывает updateTimeStamp(false)
```

<a id="sym-1434509"></a>

## UE::Geometry::FDynamicGraph::AllocateEdgeGroup

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 171 · function

```
int UE::Geometry::FDynamicGraph::AllocateEdgeGroup()
```

AST · строки 171–174

```
173 Возвращает max_group_id++
```

<a id="sym-1434510"></a>

## UE::Geometry::FDynamicGraph::GetEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 176 · function

```
FEdge UE::Geometry::FDynamicGraph::GetEdge(int EID) const
```

AST · строки 176–179

```
178 Возвращает edges_refcount.IsValid(EID) ? edges[EID] : InvalidEdge3()
```

<a id="sym-1434511"></a>

## UE::Geometry::FDynamicGraph::append_vertex_internal

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 182 · function

```
int UE::Geometry::FDynamicGraph::append_vertex_internal()
```

AST · строки 182–188

```
184 Объявляет — int VID = vertices_refcount.Allocate();
185 Вызывает allocate_edges_list(VID)
186 Вызывает updateTimeStamp(true)
187 Возвращает VID
```

<a id="sym-1434512"></a>

## UE::Geometry::FDynamicGraph::insert_vertex_internal

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 190 · function

```
bool UE::Geometry::FDynamicGraph::insert_vertex_internal(int32 Vid)
```

AST · строки 190–199

```
192 Если (!vertices_refcount.AllocateAt(Vid))
194   Возвращает false
196 Вызывает allocate_edges_list(Vid)
197 Вызывает updateTimeStamp(true)
198 Возвращает true
```

<a id="sym-1434513"></a>

## UE::Geometry::FDynamicGraph::allocate_edges_list

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 202 · function

```
void UE::Geometry::FDynamicGraph::allocate_edges_list(int VID)
```

AST · строки 202–209

```
204 Если (VID < (int)vertex_edges.Size())
206   Вызывает vertex_edges.Clear(VID)
208 Вызывает vertex_edges.AllocateAt(VID)
```

<a id="sym-1434514"></a>

## UE::Geometry::FDynamicGraph::AppendEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 212 · function

```
int UE::Geometry::FDynamicGraph::AppendEdge(const FEdge & E)
```

Возвращает результат AppendEdge с аргументами E.A, E.B, E.Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает AppendEdge(E.A, E.B, E.Group)
```

<a id="sym-1434515"></a>

## UE::Geometry::FDynamicGraph::AppendEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 216 · function

```
int UE::Geometry::FDynamicGraph::AppendEdge(const FIndex2i & ev,int GID=-1)
```

Возвращает результат AppendEdge с аргументами ev[0], ev[1], GID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает AppendEdge(ev[0], ev[1], GID)
```

<a id="sym-1434516"></a>

## UE::Geometry::FDynamicGraph::AppendEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 220 · function

```
int UE::Geometry::FDynamicGraph::AppendEdge(int v0,int v1,int GID=-1)
```

AST · строки 220–246

```
222 Если (IsVertex(v0) == false || IsVertex(v1) == false)
224   Вызывает check(false)
225   Возвращает InvalidID
227 Если (v0 == v1)
229   Вызывает check(false)
230   Возвращает InvalidID
232 Объявляет — int e0 = FindEdge(v0, v1);
233 Если (e0 != InvalidID)
234   Возвращает DuplicateEdgeID
237 Вызывает vertices_refcount.Increment(v0)
238 Вызывает vertices_refcount.Increment(v1)
239 Записывает в max_group_id значение FMath::Max(max_group_id, GID + 1)
242 Объявляет — int EID = add_edge(v0, v1, GID);
244 Вызывает updateTimeStamp(true)
245 Возвращает EID
```

<a id="sym-1434517"></a>

## UE::Geometry::FDynamicGraph::add_edge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 249 · function

```
int UE::Geometry::FDynamicGraph::add_edge(int A,int B,int GID)
```

AST · строки 249–263

```
251 Если (B < A)
253   Объявляет — int t = B;
254   Записывает в B значение A
255   Записывает в A значение t
257 Объявляет — int EID = edges_refcount.Allocate();
258 Вызывает edges.InsertAt(FEdge{A, B, GID}, EID)
260 Вызывает vertex_edges.Insert(A, EID)
261 Вызывает vertex_edges.Insert(B, EID)
262 Возвращает EID
```

<a id="sym-1434518"></a>

## UE::Geometry::FDynamicGraph::VertexIndices

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 273 · function

```
vertex_iterator UE::Geometry::FDynamicGraph::VertexIndices() const
```

Возвращает результат vertices_refcount.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает vertices_refcount.Indices()
```

<a id="sym-1434519"></a>

## UE::Geometry::FDynamicGraph::EdgeIndices

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 279 · function

```
edge_iterator UE::Geometry::FDynamicGraph::EdgeIndices() const
```

Возвращает результат edges_refcount.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает edges_refcount.Indices()
```

<a id="sym-1434520"></a>

## UE::Geometry::FDynamicGraph::Edges

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 290 · function

```
value_iteration<FEdge> UE::Geometry::FDynamicGraph::Edges() const
```

AST · строки 290–295

```
292 Возвращает edges_refcount.MappedIndices<FEdge>([this](int EID) { return edges[EID]; })
```

<a id="sym-1434521"></a>

## UE::Geometry::FDynamicGraph::Edges::__anonb70d690b0202

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 292 · function

```
UE::Geometry::FDynamicGraph::Edges::__anonb70d690b0202(int EID)
```

Лямбда AST · строки 292–294

```
292 Захват лямбды — [this]
293 Возвращает edges[EID]
```

<a id="sym-1434522"></a>

## UE::Geometry::FDynamicGraph::FindEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 297 · function

```
int UE::Geometry::FDynamicGraph::FindEdge(int VA,int VB) const
```

AST · строки 297–309

```
299 Объявляет — int vMax = FMath::Max(VA, VB);
300 Перебор — for (int EID : vertex_edges.Values(FMath::Min(VA, VB)))
303   Если (edges[EID].B == vMax)
305     Возвращает EID
308 Возвращает InvalidID
```

<a id="sym-1434523"></a>

## UE::Geometry::FDynamicGraph::RemoveEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 311 · function

```
EMeshResult UE::Geometry::FDynamicGraph::RemoveEdge(int EID,bool bRemoveIsolatedVertices)
```

AST · строки 311–341

```
313 Если (!edges_refcount.IsValid(EID))
315   Вызывает check(false)
316   Возвращает EMeshResult::Failed_NotAnEdge
319 Объявляет — FIndex2i ev(edges[EID].A, edges[EID].B);
320 Вызывает vertex_edges.Remove(ev.A, EID)
321 Вызывает vertex_edges.Remove(ev.B, EID)
323 Вызывает edges_refcount.Decrement(EID)
327 Цикл — for (int j = 0; j < 2; ++j)
329   Объявляет — int VID = ev[j];
330   Вызывает vertices_refcount.Decrement(VID)
331   Если (bRemoveIsolatedVertices && vertices_refcount.GetRefCount(VID) == 1)
333     Вызывает vertices_refcount.Decrement(VID)
334     Вызывает check(vertices_refcount.IsValid(VID) == false)
335     Вызывает vertex_edges.Clear(VID)
339 Вызывает updateTimeStamp(true)
340 Возвращает EMeshResult::Ok
```

<a id="sym-1434524"></a>

## UE::Geometry::FDynamicGraph::RemoveVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 343 · function

```
EMeshResult UE::Geometry::FDynamicGraph::RemoveVertex(int VID,bool bRemoveIsolatedVertices)
```

AST · строки 343–352

```
345 Перебор — for (int EID : VtxEdgesItr(VID))
347   Объявляет — EMeshResult result = RemoveEdge(EID, bRemoveIsolatedVertices);
348   Если (result != EMeshResult::Ok)
349     Возвращает result
351 Возвращает EMeshResult::Ok
```

<a id="sym-1434525"></a>

## UE::Geometry::FDynamicGraph::SplitEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 359 · function

```
EMeshResult UE::Geometry::FDynamicGraph::SplitEdge(int VA,int VB,FEdgeSplitInfo & Split)
```

AST · строки 359–367

```
361 Объявляет — int EID = FindEdge(VA, VB);
362 Если (EID == InvalidID)
364   Возвращает EMeshResult::Failed_NotAnEdge
366 Возвращает SplitEdge(EID, Split)
```

<a id="sym-1434526"></a>

## UE::Geometry::FDynamicGraph::SplitEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 368 · function

```
EMeshResult UE::Geometry::FDynamicGraph::SplitEdge(int EAB,FEdgeSplitInfo & Split)
```

AST · строки 368–398

```
370 Если (!IsEdge(EAB))
372   Возвращает EMeshResult::Failed_NotAnEdge
376 Объявляет — int eab_i = 3 * EAB;
377 Объявляет — int A = edges[EAB].A, B = edges[EAB].B;
378 Объявляет — int GID = edges[EAB].Group;
379 Объявляет — int f = append_new_split_vertex(A, B);
382 Объявляет — int eaf = EAB;
383 Вызывает replace_edge_vertex(eaf, B, f)
384 Вызывает vertex_edges.Remove(B, EAB)
385 Вызывает vertex_edges.Insert(f, eaf)
388 Объявляет — int efb = add_edge(f, B, GID);
391 Вызывает vertices_refcount.Increment(f, 2)
393 Записывает в Split.VNew значение f
394 Записывает в Split.ENewBN значение efb
396 Вызывает updateTimeStamp(true)
397 Возвращает EMeshResult::Ok
```

<a id="sym-1434527"></a>

## UE::Geometry::FDynamicGraph::SplitEdgeWithExistingVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 400 · function

```
EMeshResult UE::Geometry::FDynamicGraph::SplitEdgeWithExistingVertex(int EAB,int ExistingMidVert,FEdgeSplitInfo & Split)
```

AST · строки 400–466

```
402 Если (!IsEdge(EAB))
404   Возвращает EMeshResult::Failed_NotAnEdge
407 Объявляет — int f = ExistingMidVert;
408 Если (!IsVertex(f))
410   Возвращает EMeshResult::Failed_NotAVertex
414 Объявляет — int eab_i = 3 * EAB;
415 Объявляет — int A = edges[EAB].A, B = edges[EAB].B;
416 Объявляет — int GID = edges[EAB].Group;
418 Объявляет — int EAf = FindEdge(A, f);
419 Объявляет — int FIncr = 0;
420 Объявляет — int BIncr = 0;
421 Если (EAf != InvalidID)
423   Вызывает RemoveEdge(EAB, false)
424   Записывает в edges[EAf].Group значение GID
426 Иначе
429   Записывает в EAf значение EAB
430   Вызывает replace_edge_vertex(EAf, B, f)
431   Вызывает vertex_edges.Remove(B, EAB)
432   Вызывает vertex_edges.Insert(f, EAf)
433   Операция — FIncr++
434   Операция — BIncr--
437 Объявляет — int EfB = FindEdge(f, B);
438 Если (EfB == InvalidID)
440   Записывает в EfB значение add_edge(f, B, GID)
441   Операция — FIncr++
442   Операция — BIncr++
444 Иначе
446   Записывает в edges[EfB].Group значение GID
450 Вызывает vertices_refcount.Increment(f, (unsigned short) FIncr)
451 Если (BIncr > 0)
453   Вызывает vertices_refcount.Increment(B, (unsigned short) BIncr)
455 Если (BIncr < 0)
457   Объявляет — unsigned short BDecr = (unsigned short) (-BIncr);
458   Вызывает vertices_refcount.Decrement(B, BDecr)
461 Записывает в Split.VNew значение f
462 Записывает в Split.ENewBN значение EfB
464 Вызывает updateTimeStamp(true)
465 Возвращает EMeshResult::Ok
```

<a id="sym-1434528"></a>

## UE::Geometry::FDynamicGraph::append_new_split_vertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 469 · function

```
int UE::Geometry::FDynamicGraph::append_new_split_vertex(int A,int B)
```

AST · строки 469–474

```
472 Вызывает unimplemented()
473 Возвращает InvalidID
```

<a id="sym-1434529"></a>

## UE::Geometry::FDynamicGraph::CollapseEdge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 484 · function

```
EMeshResult UE::Geometry::FDynamicGraph::CollapseEdge(int VKeep,int VRemove,FEdgeCollapseInfo & Collapse)
```

AST · строки 484–550

```
486 Объявляет — bool DiscardIsolatedVertices = true;
488 Если (IsVertex(VKeep) == false || IsVertex(VRemove) == false)
490   Возвращает EMeshResult::Failed_NotAnEdge
493 Объявляет — int B = VKeep;
494 Объявляет — int A = VRemove;
496 Объявляет — int EAB = FindEdge(A, B);
497 Если (EAB == InvalidID)
499   Возвращает EMeshResult::Failed_NotAnEdge
503 Объявляет — bool done = false;
504 Цикл с условием — while (!done)
506   Записывает в done значение true
507   Перебор — for (int eax : vertex_edges.Values(A))
509     Объявляет — int o = edge_other_v(eax, A);
510     Если (o != B && FindEdge(B, o) != InvalidID)
512       Вызывает RemoveEdge(eax, DiscardIsolatedVertices)
513       Записывает в done значение false
514       Выходит из ближайшего цикла или switch — break;
519 Вызывает vertex_edges.Remove(B, EAB)
520 Перебор — for (int eax : vertex_edges.Values(A))
522   Объявляет — int o = edge_other_v(eax, A);
523   Если (o == B)
525     Переходит к следующей итерации — continue;
527   Вызывает replace_edge_vertex(eax, A, B)
528   Вызывает vertices_refcount.Decrement(A)
529   Вызывает vertex_edges.Insert(B, eax)
530   Вызывает vertices_refcount.Increment(B)
533 Вызывает edges_refcount.Decrement(EAB)
534 Вызывает vertices_refcount.Decrement(B)
535 Вызывает vertices_refcount.Decrement(A)
536 Если (DiscardIsolatedVertices)
538   Вызывает vertices_refcount.Decrement(A)
539   Вызывает check(!IsVertex(A))
542 Вызывает vertex_edges.Clear(A)
544 Записывает в Collapse.VKept значение VKeep
545 Записывает в Collapse.VRemoved значение VRemove
546 Записывает в Collapse.ECollapsed значение EAB
548 Вызывает updateTimeStamp(true)
549 Возвращает EMeshResult::Ok
```

<a id="sym-1434530"></a>

## UE::Geometry::FDynamicGraph::edge_has_v

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 553 · function

```
bool UE::Geometry::FDynamicGraph::edge_has_v(int EID,int VID) const
```

AST · строки 553–556

```
555 Возвращает (edges[EID].A == VID) || (edges[EID].B == VID)
```

<a id="sym-1434531"></a>

## UE::Geometry::FDynamicGraph::edge_other_v

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 557 · function

```
int UE::Geometry::FDynamicGraph::edge_other_v(int EID,int VID) const
```

AST · строки 557–561

```
559 Объявляет — int ev0 = edges[EID].A, ev1 = edges[EID].B;
560 Возвращает (ev0 == VID) ? ev1 : ((ev1 == VID) ? ev0 : InvalidID)
```

<a id="sym-1434532"></a>

## UE::Geometry::FDynamicGraph::replace_edge_vertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 562 · function

```
int UE::Geometry::FDynamicGraph::replace_edge_vertex(int EID,int VOld,int VNew)
```

AST · строки 562–579

```
564 Объявляет — int A = edges[EID].A, B = edges[EID].B;
565 Если (A == VOld)
567   Записывает в edges[EID].A значение FMath::Min(B, VNew)
568   Записывает в edges[EID].B значение FMath::Max(B, VNew)
569   Возвращает 0
571 Иначе
571   Если (B == VOld)
573     Записывает в edges[EID].A значение FMath::Min(A, VNew)
574     Записывает в edges[EID].B значение FMath::Max(A, VNew)
575     Возвращает 1
577   Иначе
578     Возвращает -1
```

<a id="sym-1434533"></a>

## UE::Geometry::FDynamicGraph::IsCompact

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 582 · function

```
bool UE::Geometry::FDynamicGraph::IsCompact() const
```

AST · строки 582–585

```
584 Возвращает vertices_refcount.IsDense() && edges_refcount.IsDense()
```

<a id="sym-1434534"></a>

## UE::Geometry::FDynamicGraph::IsCompactV

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 586 · function

```
bool UE::Geometry::FDynamicGraph::IsCompactV() const
```

Возвращает результат vertices_refcount.IsDense без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает vertices_refcount.IsDense()
```

<a id="sym-1434535"></a>

## UE::Geometry::FDynamicGraph::IsBoundaryVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 591 · function

```
bool UE::Geometry::FDynamicGraph::IsBoundaryVertex(int VID) const
```

AST · строки 591–594

```
593 Возвращает vertices_refcount.IsValid(VID) && vertex_edges.GetCount(VID) == 1
```

<a id="sym-1434536"></a>

## UE::Geometry::FDynamicGraph::IsJunctionVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 596 · function

```
bool UE::Geometry::FDynamicGraph::IsJunctionVertex(int VID) const
```

AST · строки 596–599

```
598 Возвращает vertices_refcount.IsValid(VID) && vertex_edges.GetCount(VID) > 2
```

<a id="sym-1434537"></a>

## UE::Geometry::FDynamicGraph::IsRegularVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 601 · function

```
bool UE::Geometry::FDynamicGraph::IsRegularVertex(int VID) const
```

AST · строки 601–604

```
603 Возвращает vertices_refcount.IsValid(VID) && vertex_edges.GetCount(VID) == 2
```

<a id="sym-1434538"></a>

## UE::Geometry::FDynamicGraph::CheckValidity

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 611 · function

```
bool UE::Geometry::FDynamicGraph::CheckValidity(EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check) const
```

AST · строки 611–685

```
613 Объявляет — bool is_ok = true;
614 Объявляет — TFunction<void(bool)> CheckOrFailF = [&](bool b) { is_ok = is_ok && b; };
618 Если (FailMode == EValidityCheckFailMode::Check)
620   Записывает в CheckOrFailF значение [&](bool b) { checkf(b, TEXT("FEdgeLoop::CheckValidity failed!")); is_ok = is_ok && b; }
626 Иначе
626   Если (FailMode == EValidityCheckFailMode::Ensure)
628     Записывает в CheckOrFailF значение [&](bool b) { ensureMsgf(b, TEXT("FEdgeLoop::CheckValidity failed!")); is_ok = is_ok && b; }
636 Перебор — for (int EID : EdgeIndices())
638   Вызывает CheckOrFailF(IsEdge(EID))
639   Вызывает CheckOrFailF(edges_refcount.GetRefCount(EID) == 1)
640   Объявляет — FIndex2i ev = GetEdgeV(EID);
641   Вызывает CheckOrFailF(IsVertex(ev[0]))
642   Вызывает CheckOrFailF(IsVertex(ev[1]))
643   Вызывает CheckOrFailF(ev[0] < ev[1])
647 Объявляет — bool is_compact = vertices_refcount.IsDense();
648 Если (is_compact)
650   Цикл — for (int VID = 0; VID < VertexCount(); ++VID)
652     Вызывает CheckOrFailF(vertices_refcount.IsValid(VID))
657 Перебор — for (int VID : VertexIndices())
659   Вызывает CheckOrFailF(IsVertex(VID))
665   Перебор — for (int edgeid : vertex_edges.Values(VID))
667     Вызывает CheckOrFailF(IsEdge(edgeid))
668     Вызывает CheckOrFailF(edge_has_v(edgeid, VID))
670     Объявляет — int otherV = edge_other_v(edgeid, VID);
671     Объявляет — int e2 = FindEdge(VID, otherV);
672     Вызывает CheckOrFailF(e2 != InvalidID)
673     Вызывает CheckOrFailF(e2 == edgeid)
674     Записывает в e2 значение FindEdge(otherV, VID)
675     Вызывает CheckOrFailF(e2 != InvalidID)
676     Вызывает CheckOrFailF(e2 == edgeid)
679   Вызывает CheckOrFailF(vertices_refcount.GetRefCount(VID) == vertex_edges.GetCount(VID) + 1)
682 Вызывает subclass_validity_checks(CheckOrFailF)
684 Возвращает is_ok
```

<a id="sym-1434539"></a>

## UE::Geometry::FDynamicGraph::CheckValidity::__anonb70d690b0302

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 615 · function

```
UE::Geometry::FDynamicGraph::CheckValidity::__anonb70d690b0302(bool b)
```

Лямбда AST · строки 615–617

```
614 Захват лямбды — [&]
616 Записывает в is_ok значение is_ok && b
```

<a id="sym-1434540"></a>

## UE::Geometry::FDynamicGraph::CheckValidity::__anonb70d690b0402

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 621 · function

```
UE::Geometry::FDynamicGraph::CheckValidity::__anonb70d690b0402(bool b)
```

Лямбда AST · строки 621–624

```
620 Захват лямбды — [&]
622 Вызывает checkf(b, TEXT("FEdgeLoop::CheckValidity failed!"))
623 Записывает в is_ok значение is_ok && b
```

<a id="sym-1434541"></a>

## UE::Geometry::FDynamicGraph::CheckValidity::__anonb70d690b0502

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 629 · function

```
UE::Geometry::FDynamicGraph::CheckValidity::__anonb70d690b0502(bool b)
```

Лямбда AST · строки 629–632

```
628 Захват лямбды — [&]
630 Вызывает ensureMsgf(b, TEXT("FEdgeLoop::CheckValidity failed!"))
631 Записывает в is_ok значение is_ok && b
```

<a id="sym-1434542"></a>

## UE::Geometry::FDynamicGraph::subclass_validity_checks

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 688 · function

```
void UE::Geometry::FDynamicGraph::subclass_validity_checks(TFunction<void (bool)> CheckOrFailF) const
```

AST · строки 688–690

```
689 Пустое тело функции.
```

<a id="sym-1434543"></a>

## UE::Geometry::FDynamicGraph::debug_check_is_vertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 692 · function

```
void UE::Geometry::FDynamicGraph::debug_check_is_vertex(int V) const
```

AST · строки 692–695

```
694 Вызывает check(IsVertex(V))
```

<a id="sym-1434544"></a>

## UE::Geometry::FDynamicGraph::debug_check_is_edge

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 697 · function

```
void UE::Geometry::FDynamicGraph::debug_check_is_edge(int E) const
```

AST · строки 697–700

```
699 Вызывает check(IsEdge(E))
```

<a id="sym-1434545"></a>

## UE::Geometry::FDynamicGraphN::AppendVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 710 · function

```
int UE::Geometry::FDynamicGraphN::AppendVertex()
```

Возвращает результат append_vertex_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает append_vertex_internal()
```

<a id="sym-1434546"></a>

## UE::Geometry::FDynamicGraphN::append_new_split_vertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph.h, строка 717 · function

```
int UE::Geometry::FDynamicGraphN::append_new_split_vertex(int A,int B)
```

Возвращает результат AppendVertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает AppendVertex()
```

<a id="sym-1434547"></a>

## UE::Geometry::FDynamicGraph2::InvalidVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 34 · function

```
TVector2<T> UE::Geometry::FDynamicGraph2::InvalidVertex()
```

AST · строки 34–37

```
36 Возвращает TVector2<T>(TNumericLimits<T>::Max(), 0)
```

<a id="sym-1434548"></a>

## UE::Geometry::FDynamicGraph2::GetVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 39 · function

```
TVector2<T> UE::Geometry::FDynamicGraph2::GetVertex(int VID) const
```

AST · строки 39–42

```
41 Возвращает vertices_refcount.IsValid(VID) ? vertices.AsVector2(VID) : InvalidVertex()
```

<a id="sym-1434549"></a>

## UE::Geometry::FDynamicGraph2::SetVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 44 · function

```
void UE::Geometry::FDynamicGraph2::SetVertex(int VID,TVector2<T> VNewPos)
```

AST · строки 44–52

```
46 Вызывает check(VectorUtil::IsFinite(VNewPos))
47 Если (vertices_refcount.IsValid(VID))
49   Вызывает vertices.SetVector2(VID, VNewPos)
50   Вызывает updateTimeStamp(true)
```

<a id="sym-1434550"></a>

## UE::Geometry::FDynamicGraph2::GetEdgeV

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 55 · function

```
bool UE::Geometry::FDynamicGraph2::GetEdgeV(int EID,UE::Math::TVector2<T> & A,UE::Math::TVector2<T> & B) const
```

AST · строки 55–64

```
57 Если (edges_refcount.IsValid(EID))
59   Записывает в A значение vertices.AsVector2(edges[EID].A)
60   Записывает в B значение vertices.AsVector2(edges[EID].B)
61   Возвращает true
63 Возвращает false
```

<a id="sym-1434551"></a>

## UE::Geometry::FDynamicGraph2::GetEdgeSegment

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 66 · function

```
TSegment2<T> UE::Geometry::FDynamicGraph2::GetEdgeSegment(int EID) const
```

AST · строки 66–73

```
68 Вызывает checkf(edges_refcount.IsValid(EID), TEXT("FDynamicGraph2.GetEdgeSegment: invalid segment with id %d"), EID)
69 Объявляет — const FEdge& e = edges[EID];
70 Возвращает TSegment2<T>( vertices.AsVector2(e.A), vertices.AsVector2(e.B))
```

<a id="sym-1434552"></a>

## UE::Geometry::FDynamicGraph2::GetEdgeCenter

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 75 · function

```
TVector2<T> UE::Geometry::FDynamicGraph2::GetEdgeCenter(int EID) const
```

AST · строки 75–80

```
77 Вызывает checkf(edges_refcount.IsValid(EID), TEXT("FDynamicGraph2.GetEdgeCenter: invalid segment with id %d"), EID)
78 Объявляет — const FEdge& e = edges[EID];
79 Возвращает 0.5 * (vertices.AsVector2(e.A) + vertices.AsVector2(e.B))
```

<a id="sym-1434553"></a>

## UE::Geometry::FDynamicGraph2::AppendVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 82 · function

```
int UE::Geometry::FDynamicGraph2::AppendVertex(TVector2<T> V)
```

AST · строки 82–87

```
84 Объявляет — int vid = append_vertex_internal();
85 Вызывает vertices.InsertAt({{V.X, V.Y}}, vid)
86 Возвращает vid
```

<a id="sym-1434554"></a>

## UE::Geometry::FDynamicGraph2::Vertices

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 139 · function

```
value_iteration<TVector2<T>> UE::Geometry::FDynamicGraph2::Vertices() const
```

AST · строки 139–145

```
141 Возвращает vertices_refcount.MappedIndices<TVector2<T>>( [&, this](int vid) { return vertices.template AsVector2<T>(vid); })
```

<a id="sym-1434555"></a>

## UE::Geometry::FDynamicGraph2::Vertices::__anon98ba945d0102

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 142 · function

```
UE::Geometry::FDynamicGraph2::Vertices::__anon98ba945d0102(int vid)
```

Лямбда AST · строки 142–144

```
142 Захват лямбды — [&, this]
143 Возвращает vertices.template AsVector2<T>(vid)
```

<a id="sym-1434556"></a>

## UE::Geometry::FDynamicGraph2::SortedVtxEdges

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 150 · function

```
bool UE::Geometry::FDynamicGraph2::SortedVtxEdges(int VID,TArray<int> & Sorted) const
```

AST · строки 150–167

```
152 Если (vertices_refcount.IsValid(VID) == false)
153   Возвращает false
154 Вызывает Sorted.Reserve(vertex_edges.GetCount(VID))
155 Перебор — for (int EID : vertex_edges.Values(VID))
157   Вызывает Sorted.Add(EID)
159 Объявляет — TVector2<T> V = vertices.AsVector2(VID);
160 Вызывает Algo::SortBy(Sorted, [&](int EID) { int NbrVID = edge_other_v(EID, VID); TVector2<T> D = vertices.AsVector2(NbrVID) - V; return TMathUtil<T>::Atan2Positive(D.Y, D.X); })
166 Возвращает true
```

<a id="sym-1434557"></a>

## UE::Geometry::FDynamicGraph2::SortedVtxEdges::__anon98ba945d0202

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 160 · function

```
UE::Geometry::FDynamicGraph2::SortedVtxEdges::__anon98ba945d0202(int EID)
```

Лямбда AST · строки 160–164

```
160 Захват лямбды — [&]
161 Объявляет — int NbrVID = edge_other_v(EID, VID);
162 Объявляет — TVector2<T> D = vertices.AsVector2(NbrVID) - V;
163 Возвращает TMathUtil<T>::Atan2Positive(D.Y, D.X)
```

<a id="sym-1434558"></a>

## UE::Geometry::FDynamicGraph2::GetBounds

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 170 · function

```
FAxisAlignedBox2d UE::Geometry::FDynamicGraph2::GetBounds() const
```

AST · строки 170–178

```
172 Объявляет — TAxisAlignedBox2<T> AABB;
173 Перебор — for (const TVector2<T>& V : Vertices())
175   Вызывает AABB.Contain(V)
177 Возвращает AABB
```

<a id="sym-1434559"></a>

## UE::Geometry::FDynamicGraph2::CachedBounds

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 181 · function

```
TAxisAlignedBox2<T> UE::Geometry::FDynamicGraph2::CachedBounds()
```

AST · строки 181–189

```
183 Если (cached_bounds_timestamp != Timestamp())
185   Записывает в cached_bounds значение GetBounds()
186   Записывает в cached_bounds_timestamp значение Timestamp()
188 Возвращает cached_bounds
```

<a id="sym-1434560"></a>

## UE::Geometry::FDynamicGraph2::OpeningAngle

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 196 · function

```
double UE::Geometry::FDynamicGraph2::OpeningAngle(int VID,double InvalidValue=TNumericLimits<T>::Max ()) const
```

AST · строки 196–225

```
198 Если (vertices_refcount.IsValid(VID) == false)
200   Возвращает InvalidValue
202 Если (vertex_edges.GetCount(VID) != 2)
204   Возвращает InvalidValue
206 Объявляет — FSmallListSet::ValueIterator ValueIterate = vertex_edges.Values(VID).begin();
208 Объявляет — int nbra = edge_other_v(*ValueIterate, VID);
209 Объявляет — int nbrb = edge_other_v(*++ValueIterate, VID);
211 Объявляет — TVector2<T> V = vertices.AsVector2(VID);
212 Объявляет — TVector2<T> A = vertices.AsVector2(nbra);
213 Объявляет — TVector2<T> B = vertices.AsVector2(nbrb);
214 Обновляет A операцией -= с V
215 Если (Normalize(A) == 0)
217   Возвращает InvalidValue
219 Обновляет B операцией -= с V
220 Если (Normalize(B) == 0)
222   Возвращает InvalidValue
224 Возвращает AngleD(A, B)
```

<a id="sym-1434561"></a>

## UE::Geometry::FDynamicGraph2::append_new_split_vertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 229 · function

```
int UE::Geometry::FDynamicGraph2::append_new_split_vertex(int A,int B)
```

AST · строки 229–234

```
231 Объявляет — TVector2<T> vNew = 0.5 * (GetVertex(A) + GetVertex(B));
232 Объявляет — int f = AppendVertex(vNew);
233 Возвращает f
```

<a id="sym-1434562"></a>

## UE::Geometry::FDynamicGraph2::subclass_validity_checks

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph2.h, строка 236 · function

```
void UE::Geometry::FDynamicGraph2::subclass_validity_checks(TFunction<void (bool)> CheckOrFailF) const
```

AST · строки 236–243

```
238 Перебор — for (int VID : VertexIndices())
240   Объявляет — TVector2<T> V = GetVertex(VID);
241   Вызывает CheckOrFailF(VectorUtil::IsFinite(V))
```

<a id="sym-1434563"></a>

## UE::Geometry::FDynamicGraph3::InvalidVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 31 · function

```
TVector<T> UE::Geometry::FDynamicGraph3::InvalidVertex()
```

AST · строки 31–34

```
33 Возвращает TVector<T>(TNumericLimits<T>::Max(), 0, 0)
```

<a id="sym-1434564"></a>

## UE::Geometry::FDynamicGraph3::GetVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 36 · function

```
TVector<T> UE::Geometry::FDynamicGraph3::GetVertex(int VID) const
```

AST · строки 36–39

```
38 Возвращает vertices_refcount.IsValid(VID) ? Vertices.AsVector3(VID) : InvalidVertex()
```

<a id="sym-1434565"></a>

## UE::Geometry::FDynamicGraph3::SetVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 41 · function

```
void UE::Geometry::FDynamicGraph3::SetVertex(int VID,TVector<T> VNewPos)
```

AST · строки 41–49

```
43 Вызывает check(VectorUtil::IsFinite(VNewPos))
44 Если (vertices_refcount.IsValid(VID))
46   Вызывает Vertices.SetVector3(VID, VNewPos)
47   Вызывает updateTimeStamp(true)
```

<a id="sym-1434566"></a>

## UE::Geometry::FDynamicGraph3::GetEdgeV

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 52 · function

```
bool UE::Geometry::FDynamicGraph3::GetEdgeV(int EID,TVector<T> & A,TVector<T> & B) const
```

AST · строки 52–61

```
54 Если (edges_refcount.IsValid(EID))
56   Записывает в A значение Vertices.AsVector3(edges[EID].A)
57   Записывает в B значение Vertices.AsVector3(edges[EID].B)
58   Возвращает true
60 Возвращает false
```

<a id="sym-1434567"></a>

## UE::Geometry::FDynamicGraph3::GetEdgeSegment

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 63 · function

```
TSegment3<T> UE::Geometry::FDynamicGraph3::GetEdgeSegment(int EID) const
```

AST · строки 63–70

```
65 Вызывает checkfSlow(edges_refcount.IsValid(EID), TEXT("FDynamicGraph2.GetEdgeSegment: invalid segment with id %d"), EID)
66 Объявляет — const FEdge& e = edges[EID];
67 Возвращает TSegment3<T>( Vertices.AsVector3(e.A), Vertices.AsVector3(e.B))
```

<a id="sym-1434568"></a>

## UE::Geometry::FDynamicGraph3::GetEdgeCenter

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 72 · function

```
TVector<T> UE::Geometry::FDynamicGraph3::GetEdgeCenter(int EID) const
```

AST · строки 72–77

```
74 Вызывает checkfSlow(edges_refcount.IsValid(EID), TEXT("FDynamicGraph3.GetEdgeCenter: invalid segment with id %d"), EID)
75 Объявляет — const FEdge& e = edges[EID];
76 Возвращает 0.5 * (Vertices.AsVector3(e.A) + Vertices.AsVector3(e.B))
```

<a id="sym-1434569"></a>

## UE::Geometry::FDynamicGraph3::AppendVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 79 · function

```
int UE::Geometry::FDynamicGraph3::AppendVertex(TVector<T> V)
```

AST · строки 79–84

```
81 Объявляет — int vid = append_vertex_internal();
82 Вызывает Vertices.InsertAt({{V.X, V.Y, V.Z}}, vid)
83 Возвращает vid
```

<a id="sym-1434570"></a>

## UE::Geometry::FDynamicGraph3::InsertVertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 89 · function

```
bool UE::Geometry::FDynamicGraph3::InsertVertex(int32 Vid,TVector<T> V)
```

AST · строки 89–103

```
96 Если (!insert_vertex_internal(Vid))
98   Возвращает false
100 Вызывает Vertices.InsertAt({ {V.X, V.Y, V.Z} }, Vid)
102 Возвращает true
```

<a id="sym-1434571"></a>

## UE::Geometry::FDynamicGraph3::VertexIndicesItr

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 105 · function

```
FRefCountVector::IndexEnumerable UE::Geometry::FDynamicGraph3::VertexIndicesItr() const
```

Возвращает результат vertices_refcount.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает vertices_refcount.Indices()
```

<a id="sym-1434572"></a>

## UE::Geometry::FDynamicGraph3::VerticesItr

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 111 · function

```
value_iteration<TVector<T>> UE::Geometry::FDynamicGraph3::VerticesItr() const
```

AST · строки 111–117

```
113 Возвращает vertices_refcount.MappedIndices<TVector<T>>( [&, this](int vid) { return Vertices.template AsVector3<T>(vid); })
```

<a id="sym-1434573"></a>

## UE::Geometry::FDynamicGraph3::VerticesItr::__anon98ba989e0102

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 114 · function

```
UE::Geometry::FDynamicGraph3::VerticesItr::__anon98ba989e0102(int vid)
```

Лямбда AST · строки 114–116

```
114 Захват лямбды — [&, this]
115 Возвращает Vertices.template AsVector3<T>(vid)
```

<a id="sym-1434574"></a>

## UE::Geometry::FDynamicGraph3::GetBounds

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 121 · function

```
FAxisAlignedBox2d UE::Geometry::FDynamicGraph3::GetBounds() const
```

AST · строки 121–129

```
123 Объявляет — TAxisAlignedBox2<T> AABB;
124 Перебор — for (const TVector<T>& V : Vertices())
126   Вызывает AABB.Contain(V)
128 Возвращает AABB
```

<a id="sym-1434575"></a>

## UE::Geometry::FDynamicGraph3::append_new_split_vertex

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 134 · function

```
int UE::Geometry::FDynamicGraph3::append_new_split_vertex(int A,int B)
```

AST · строки 134–139

```
136 Объявляет — TVector<T> vNew = 0.5 * (GetVertex(A) + GetVertex(B));
137 Объявляет — int f = AppendVertex(vNew);
138 Возвращает f
```

<a id="sym-1434576"></a>

## UE::Geometry::FDynamicGraph3::subclass_validity_checks

Source/Runtime/GeometryCore/Public/Curve/DynamicGraph3.h, строка 141 · function

```
void UE::Geometry::FDynamicGraph3::subclass_validity_checks(TFunction<void (bool)> CheckOrFailF) const
```

AST · строки 141–148

```
143 Перебор — for (int VID : VertexIndices())
145   Объявляет — TVector<T> V = GetVertex(VID);
146   Вызывает CheckOrFailF(VectorUtil::IsFinite(V))
```

<a id="sym-1434577"></a>

## UE::Geometry::TGeneralPolygon2::TGeneralPolygon2

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 41 · function

```
UE::Geometry::TGeneralPolygon2::TGeneralPolygon2()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1434578"></a>

## UE::Geometry::TGeneralPolygon2::TGeneralPolygon2

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 48 · function

```
UE::Geometry::TGeneralPolygon2::TGeneralPolygon2(const TPolygon2<T> & ToSetOuter)
```

AST · строки 48–51

```
48 Инициализирует — : Outer(ToSetOuter)
50 Записывает в bOuterIsCW значение ToSetOuter.IsClockwise()
```

<a id="sym-1434579"></a>

## UE::Geometry::TGeneralPolygon2::SetOuter

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 53 · function

```
void UE::Geometry::TGeneralPolygon2::SetOuter(const TPolygon2<T> & ToSetOuter)
```

AST · строки 53–57

```
55 Записывает в this->Outer значение ToSetOuter
56 Записывает в bOuterIsCW значение ToSetOuter.IsClockwise()
```

<a id="sym-1434580"></a>

## UE::Geometry::TGeneralPolygon2::SetOuterWithOrientation

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 59 · function

```
void UE::Geometry::TGeneralPolygon2::SetOuterWithOrientation(const TPolygon2<T> & ToSetOuter,bool bToSetOuterIsCW)
```

AST · строки 59–64

```
61 Вызывает checkSlow(ToSetOuter.IsClockwise() == bToSetOuterIsCW)
62 Записывает в this->Outer значение ToSetOuter
63 Записывает в this->bOuterIsCW значение bToSetOuterIsCW
```

<a id="sym-1434581"></a>

## UE::Geometry::TGeneralPolygon2::GetOuter

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 66 · function

```
const TPolygon2<T> & UE::Geometry::TGeneralPolygon2::GetOuter() const
```

Границы Ctags · строки 66–69

```
68 Возвращает this->Outer
```

<a id="sym-1434582"></a>

## UE::Geometry::TGeneralPolygon2::GetHoles

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 71 · function

```
const TArray<TPolygon2<T>> & UE::Geometry::TGeneralPolygon2::GetHoles() const
```

Границы Ctags · строки 71–74

```
73 Возвращает Holes
```

<a id="sym-1434583"></a>

## UE::Geometry::TGeneralPolygon2::UpdateVertexInPlace

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 82 · function

```
void UE::Geometry::TGeneralPolygon2::UpdateVertexInPlace(const TVector2<T> & Vertex,int32 HoleIndex,int32 VertexIndex)
```

AST · строки 82–88

```
84 Вызывает check(HoleIndex == -1 || Holes.IsValidIndex(HoleIndex))
85 Объявляет — TPolygon2<T>& Polygon = HoleIndex == -1 ? Outer : Holes[HoleIndex];
86 Вызывает check(Polygon.GetVertices().IsValidIndex(VertexIndex))
87 Записывает в Polygon[VertexIndex] значение Vertex
```

<a id="sym-1434584"></a>

## UE::Geometry::TGeneralPolygon2::AddHole

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 90 · function

```
bool UE::Geometry::TGeneralPolygon2::AddHole(TPolygon2<T> Hole,bool bCheckContainment=true,bool bCheckOrientation=true)
```

AST · строки 90–120

```
92 Если (bCheckContainment)
94   Если (!Outer.Contains(Hole))
96     Возвращает false
99   Перебор — for (const TPolygon2<T>& ExistingHole : Holes)
101     Если (Hole.Overlaps(ExistingHole))
103       Возвращает false
109 Если (bCheckOrientation)
111   Объявляет — bool bHoleIsClockwise = Hole.IsClockwise();
112   Если (bOuterIsCW == bHoleIsClockwise)
114     Возвращает false
118 Вызывает Holes.Add(Hole)
119 Возвращает true
```

<a id="sym-1434585"></a>

## UE::Geometry::TGeneralPolygon2::ClearHoles

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 122 · function

```
void UE::Geometry::TGeneralPolygon2::ClearHoles()
```

Передаёт управление Holes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Holes.Empty()
```

<a id="sym-1434586"></a>

## UE::Geometry::TGeneralPolygon2::HasHoles

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 128 · function

```
bool UE::Geometry::TGeneralPolygon2::HasHoles() const
```

AST · строки 128–131

```
130 Возвращает Holes.Num() > 0
```

<a id="sym-1434587"></a>

## UE::Geometry::TGeneralPolygon2::FilterHoles

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 137 · function

```
void UE::Geometry::TGeneralPolygon2::FilterHoles(TFunctionRef<bool (const TPolygon2<T> &)> RemoveHolePredicateFunc)
```

AST · строки 137–149

```
139 Объявляет — int32 NumHoles = Holes.Num();
140 Цикл — for (int32 k = 0; k < NumHoles; ++k)
142   Если ( RemoveHolePredicateFunc(Holes[k]) )
144     Вызывает Holes.RemoveAtSwap(k)
145     Операция — k--
146     Операция — NumHoles--
```

<a id="sym-1434588"></a>

## UE::Geometry::TGeneralPolygon2::SignedArea

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 152 · function

```
double UE::Geometry::TGeneralPolygon2::SignedArea() const
```

AST · строки 152–161

```
154 Объявляет — double Sign = (bOuterIsCW) ? -1.0 : 1.0;
155 Объявляет — double AreaSum = Sign * Outer.SignedArea();
156 Перебор — for (const TPolygon2<T>& Hole : Holes)
158   Обновляет AreaSum операцией += с Sign * Hole.SignedArea()
160 Возвращает AreaSum
```

<a id="sym-1434589"></a>

## UE::Geometry::TGeneralPolygon2::HoleUnsignedArea

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 164 · function

```
double UE::Geometry::TGeneralPolygon2::HoleUnsignedArea() const
```

AST · строки 164–172

```
166 Объявляет — double AreaSum = 0;
167 Перебор — for (const TPolygon2<T>& Hole : Holes)
169   Обновляет AreaSum операцией += с FMath::Abs(Hole.SignedArea())
171 Возвращает AreaSum
```

<a id="sym-1434590"></a>

## UE::Geometry::TGeneralPolygon2::Perimeter

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 175 · function

```
double UE::Geometry::TGeneralPolygon2::Perimeter() const
```

AST · строки 175–183

```
177 Объявляет — double PerimSum = Outer.Perimeter();
178 Перебор — for (const TPolygon2<T> &Hole : Holes)
180   Обновляет PerimSum операцией += с Hole.Perimeter()
182 Возвращает PerimSum
```

<a id="sym-1434591"></a>

## UE::Geometry::TGeneralPolygon2::Bounds

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 186 · function

```
TAxisAlignedBox2<T> UE::Geometry::TGeneralPolygon2::Bounds() const
```

AST · строки 186–194

```
188 Объявляет — TAxisAlignedBox2<T> Box = Outer.Bounds();
189 Перебор — for (const TPolygon2<T> Hole : Holes)
191   Вызывает Box.Contain(Hole.Bounds())
193 Возвращает Box
```

<a id="sym-1434592"></a>

## UE::Geometry::TGeneralPolygon2::Translate

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 197 · function

```
void UE::Geometry::TGeneralPolygon2::Translate(TVector2<T> translate)
```

AST · строки 197–204

```
199 Вызывает Outer.Translate(translate)
200 Перебор — for (TPolygon2<T>& Hole : Holes)
202   Вызывает Hole.Translate(translate)
```

<a id="sym-1434593"></a>

## UE::Geometry::TGeneralPolygon2::Scale

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 207 · function

```
void UE::Geometry::TGeneralPolygon2::Scale(TVector2<T> scale,TVector2<T> origin)
```

AST · строки 207–213

```
208 Вызывает Outer.Scale(scale, origin)
209 Перебор — for (TPolygon2<T>& Hole : Holes)
211   Вызывает Hole.Scale(scale, origin)
```

<a id="sym-1434594"></a>

## UE::Geometry::TGeneralPolygon2::Transform

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 215 · function

```
void UE::Geometry::TGeneralPolygon2::Transform(const TFunction<TVector2<T> (const TVector2<T> &)> & TransformFunc)
```

AST · строки 215–222

```
217 Вызывает Outer.Transform(TransformFunc)
218 Перебор — for (TPolygon2<T>& Hole : Holes)
220   Вызывает Hole.Transform(TransformFunc)
```

<a id="sym-1434595"></a>

## UE::Geometry::TGeneralPolygon2::Reverse

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 224 · function

```
void UE::Geometry::TGeneralPolygon2::Reverse()
```

AST · строки 224–232

```
226 Вызывает Outer.Reverse()
227 Записывает в bOuterIsCW значение !bOuterIsCW
228 Перебор — for (TPolygon2<T>& Hole : Holes)
230   Вызывает Hole.Reverse()
```

<a id="sym-1434596"></a>

## UE::Geometry::TGeneralPolygon2::OuterIsClockwise

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 234 · function

```
bool UE::Geometry::TGeneralPolygon2::OuterIsClockwise() const
```

AST · строки 234–237

```
236 Возвращает bOuterIsCW
```

<a id="sym-1434597"></a>

## UE::Geometry::TGeneralPolygon2::Contains

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 239 · function

```
bool UE::Geometry::TGeneralPolygon2::Contains(TVector2<T> vTest) const
```

AST · строки 239–253

```
241 Если (Outer.Contains(vTest) == false)
243   Возвращает false
245 Перебор — for (const TPolygon2<T>& Hole : Holes)
247   Если (Hole.Contains(vTest))
249     Возвращает false
252 Возвращает true
```

<a id="sym-1434598"></a>

## UE::Geometry::TGeneralPolygon2::Contains

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 255 · function

```
bool UE::Geometry::TGeneralPolygon2::Contains(TPolygon2<T> Poly) const
```

AST · строки 255–268

```
256 Если (Outer.Contains(Poly) == false)
258   Возвращает false
260 Перебор — for (const TPolygon2<T>& Hole : Holes)
262   Если (Hole.Overlaps(Poly))
264     Возвращает false
267 Возвращает true
```

<a id="sym-1434599"></a>

## UE::Geometry::TGeneralPolygon2::Intersects

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 271 · function

```
bool UE::Geometry::TGeneralPolygon2::Intersects(TPolygon2<T> Poly) const
```

AST · строки 271–285

```
273 Если (Outer.Intersects(Poly))
275   Возвращает true
277 Перебор — for (const TPolygon2<T>& Hole : Holes)
279   Если (Hole.Intersects(Poly))
281     Возвращает true
284 Возвращает false
```

<a id="sym-1434600"></a>

## UE::Geometry::TGeneralPolygon2::GetSegmentPoint

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 288 · function

```
TVector2<T> UE::Geometry::TGeneralPolygon2::GetSegmentPoint(int iSegment,double fSegT,int iHoleIndex=-1) const
```

AST · строки 288–295

```
290 Если (iHoleIndex == -1)
292   Возвращает Outer.GetSegmentPoint(iSegment, fSegT)
294 Возвращает Holes[iHoleIndex].GetSegmentPoint(iSegment, fSegT)
```

<a id="sym-1434601"></a>

## UE::Geometry::TGeneralPolygon2::Segment

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 297 · function

```
TSegment2<T> UE::Geometry::TGeneralPolygon2::Segment(int iSegment,int iHoleIndex=-1) const
```

AST · строки 297–304

```
299 Если (iHoleIndex == -1)
301   Возвращает Outer.Segment(iSegment)
303 Возвращает Holes[iHoleIndex].Segment(iSegment)
```

<a id="sym-1434602"></a>

## UE::Geometry::TGeneralPolygon2::GetNormal

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 306 · function

```
TVector2<T> UE::Geometry::TGeneralPolygon2::GetNormal(int iSegment,double segT,int iHoleIndex=-1) const
```

AST · строки 306–313

```
308 Если (iHoleIndex == -1)
310   Возвращает Outer.GetNormal(iSegment, segT)
312 Возвращает Holes[iHoleIndex].GetNormal(iSegment, segT)
```

<a id="sym-1434603"></a>

## UE::Geometry::TGeneralPolygon2::DistanceSquared

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 316 · function

```
double UE::Geometry::TGeneralPolygon2::DistanceSquared(TVector2<T> p,int & iHoleIndex,int & iNearSeg,double & fNearSegT) const
```

AST · строки 316–334

```
318 Записывает в iNearSeg значение iHoleIndex = -1
319 Записывает в fNearSegT значение TMathUtil<T>::MaxReal
320 Объявляет — double dist = Outer.DistanceSquared(p, iNearSeg, fNearSegT);
321 Цикл — for (int i = 0; i < Holes.Num(); ++i )
323   Объявляет — int seg;
323   Объявляет — double segt;
324   Объявляет — double holedist = Holes[i].DistanceSquared(p, seg, segt);
325   Если (holedist < dist)
327     Записывает в dist значение holedist
328     Записывает в iHoleIndex значение i
329     Записывает в iNearSeg значение seg
330     Записывает в fNearSegT значение segt
333 Возвращает dist
```

<a id="sym-1434604"></a>

## UE::Geometry::TGeneralPolygon2::Simplify

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 337 · function

```
void UE::Geometry::TGeneralPolygon2::Simplify(double ClusterTol=0.0001,double LineDeviationTol=0.01)
```

AST · строки 337–345

```
340 Вызывает Outer.Simplify(ClusterTol, LineDeviationTol)
341 Перебор — for (TPolygon2<T>& Hole : Holes)
343   Вызывает Hole.Simplify(ClusterTol, LineDeviationTol)
```

<a id="sym-1434605"></a>

## UE::Geometry::TGeneralPolygon2::VtxNormalOffset

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 353 · function

```
void UE::Geometry::TGeneralPolygon2::VtxNormalOffset(T OffsetDistance,bool bUseFaceAvg=false)
```

AST · строки 353–360

```
355 Вызывает Outer.VtxNormalOffset(OffsetDistance, bUseFaceAvg)
356 Перебор — for (TPolygon2<T>& Hole : Holes)
358   Вызывает Hole.VtxNormalOffset(OffsetDistance, bUseFaceAvg)
```

<a id="sym-1434606"></a>

## UE::Geometry::TGeneralPolygon2::GetAllocatedSize

Source/Runtime/GeometryCore/Public/Curve/GeneralPolygon2.h, строка 362 · function

```
SIZE_T UE::Geometry::TGeneralPolygon2::GetAllocatedSize(void) const
```

AST · строки 362–373

```
364 Объявляет — SIZE_T AllocatedSize = Outer.GetVertices().GetAllocatedSize();
366 Обновляет AllocatedSize операцией += с Holes.GetAllocatedSize()
367 Перебор — for (const TPolygon2<T>& Hole : Holes)
369   Обновляет AllocatedSize операцией += с Hole.GetVertices().GetAllocatedSize()
372 Возвращает AllocatedSize
```

<a id="sym-1434607"></a>

## UE::Geometry::TPlanarComplex::FindSolidRegions

Source/Runtime/GeometryCore/Public/Curve/PlanarComplex.h, строка 42 · function

```
void UE::Geometry::TPlanarComplex::FindSolidRegions()
```

AST · строки 42–153

```
44 Вызывает Solids.Empty()
46 Объявляет — int32 N = Polygons.Num();
47 Объявляет — TArray<int> PolygonIndices;
48 Вызывает PolygonIndices.SetNum(N)
49 Цикл — for (int i = 0; i < N; i++)
51   Записывает в PolygonIndices[i] значение i
55 Операция — struct FPolygonInfo { RealType Area; bool Orientation; TAxisAlignedBox2<RealType> Bounds; }
61 Объявляет — TArray<FPolygonInfo> Info;
62 Вызывает Info.SetNum(N)
63 Цикл — for (int i = 0; i < N; i++)
65   Объявляет — RealType SignedArea = Polygons[i].SignedArea();
66   Записывает в Info[i].Orientation значение SignedArea > 0
67   Записывает в Info[i].Area значение Info[i].Orientation ? SignedArea : -SignedArea
68   Записывает в Info[i].Bounds значение Polygons[i].Bounds()
71 Вызывает PolygonIndices.Sort([&Info](int Ind1, int Ind2) { return Info[Ind1].Area > Info[Ind2].Area; } )
77 Объявляет — TArray<int> Parent;
78 Вызывает Parent.SetNumUninitialized(N)
79 Цикл — for (int i = 0; i < N; i++)
81   Записывает в Parent[i] значение -1
86 Цикл — for (int ParentCand = 0; ParentCand+1 < N; ParentCand++)
88   Объявляет — int PIdx = PolygonIndices[ParentCand];
89   Объявляет — const TPolygon2<RealType>& PPoly = Polygons[PIdx];
90   Объявляет — const FPolygonInfo& PInfo = Info[PIdx];
91   Если (bTrustOrientations && !PInfo.Orientation)
94     Переходит к следующей итерации — continue;
96   Цикл — for (int ChildCand = ParentCand + 1; ChildCand < N; ChildCand++)
98     Объявляет — int CIdx = PolygonIndices[ChildCand];
99     Объявляет — const TPolygon2<RealType>& CPoly = Polygons[CIdx];
100     Объявляет — const FPolygonInfo& CInfo = Info[CIdx];
101     Если (bTrustOrientations && CInfo.Orientation)
104       Переходит к следующей итерации — continue;
106     Если (PInfo.Bounds.Contains(CInfo.Bounds) && PPoly.Contains(CPoly))
108       Объявляет — bool bOverlapFound = false;
109       Если (!bAllowOverlappingHoles)
111         Цикл — for (int ParentRecheckIdx = ParentCand + 1; ParentRecheckIdx < ChildCand; ParentRecheckIdx++)
113           Если (Parent[ParentRecheckIdx] == ParentCand)
115             Если (Polygons[PolygonIndices[ParentRecheckIdx]].Overlaps(CPoly))
117               Записывает в bOverlapFound значение true
118               Выходит из ближайшего цикла или switch — break;
123       Если (!bOverlapFound)
125         Записывает в Parent[ChildCand] значение ParentCand
132 Объявляет — TArray<bool> Taken;
133 Вызывает Taken.SetNumZeroed(N)
134 Цикл — for (int NestCand = 0; NestCand < N; NestCand++)
136   Объявляет — int NIdx = PolygonIndices[NestCand];
137   Если (Taken[NestCand] || (bTrustOrientations && !Info[NIdx].Orientation))
139     Переходит к следующей итерации — continue;
141   Объявляет — FPolygonNesting &Nest = Solids.Emplace_GetRef();
142   Записывает в Nest.OuterIndex значение NIdx
143   Цикл — for (int HoleCand = NestCand + 1; HoleCand < N; HoleCand++)
145     Объявляет — int HIdx = PolygonIndices[HoleCand];
146     Если (Parent[HoleCand] == NestCand)
148       Вызывает Nest.HoleIndices.Add(HIdx)
149       Записывает в Taken[HoleCand] значение true
```

<a id="sym-1434608"></a>

## UE::Geometry::TPlanarComplex::FindSolidRegions::__anon92ec210a0102

Source/Runtime/GeometryCore/Public/Curve/PlanarComplex.h, строка 72 · function

```
UE::Geometry::TPlanarComplex::FindSolidRegions::__anon92ec210a0102(int Ind1, int Ind2)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [&Info]
73 Возвращает Info[Ind1].Area > Info[Ind2].Area
```

<a id="sym-1434609"></a>

## UE::Geometry::TPlanarComplex::ConvertNestToGeneralPolygon

Source/Runtime/GeometryCore/Public/Curve/PlanarComplex.h, строка 155 · function

```
TGeneralPolygon2<RealType> UE::Geometry::TPlanarComplex::ConvertNestToGeneralPolygon(const FPolygonNesting & Nest) const
```

AST · строки 155–163

```
157 Объявляет — TGeneralPolygon2<RealType> GPoly(Polygons[Nest.OuterIndex]);
158 Перебор — for (int HoleIdx : Nest.HoleIndices)
160   Вызывает GPoly.AddHole(Polygons[HoleIdx], false, false)
162 Возвращает GPoly
```

<a id="sym-1434610"></a>

## UE::Geometry::TPlanarComplex::ConvertOutputToGeneralPolygons

Source/Runtime/GeometryCore/Public/Curve/PlanarComplex.h, строка 164 · function

```
TArray<TGeneralPolygon2<RealType>> UE::Geometry::TPlanarComplex::ConvertOutputToGeneralPolygons() const
```

AST · строки 164–176

```
166 Объявляет — TArray<TGeneralPolygon2<RealType>> Output;
167 Перебор — for (const FPolygonNesting& Nest : Solids)
169   Объявляет — TGeneralPolygon2<RealType>& GPoly = Output.Emplace_GetRef(TGeneralPolygon2<RealType>(Polygons[Nest.OuterIndex]));
170   Перебор — for (int HoleIdx : Nest.HoleIndices)
172     Вызывает GPoly.AddHole(Polygons[HoleIdx], false, false)
175 Возвращает Output
```

<a id="sym-1434611"></a>

## UE::Geometry::TKelvinletIntegrator::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 20 · prototype

```
FVector3d UE::Geometry::TKelvinletIntegrator::Evaluate(const FVector3d & Pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1434612"></a>

## UE::Geometry::TKelvinletIntegrator::IntegrateRK3

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 23 · function

```
FVector3d UE::Geometry::TKelvinletIntegrator::IntegrateRK3(const FVector3d & Pos,double dt) const
```

AST · строки 23–32

```
26 Объявляет — FVector3d k1 = static_cast<const KelvinletModelType*>(this)->Evaluate(Pos);
27 Объявляет — FVector3d k2 = static_cast<const KelvinletModelType*>(this)->Evaluate(Pos + dt * 0.5 * k1);
28 Объявляет — FVector3d k3 = static_cast<const KelvinletModelType*>(this)->Evaluate(Pos + dt * (2.0 * k2 - k1));
31 Возвращает Pos + dt * ((1.0 / 6.0) * (k1 + k3) + (2.0 / 3.0) * k2)
```

<a id="sym-1434613"></a>

## UE::Geometry::TBaseKelvinlet::TBaseKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 40 · function

```
UE::Geometry::TBaseKelvinlet::TBaseKelvinlet(const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 40–45

```
42 Вызывает SetMaterialParameters(ShearModulus, PoissonRatio)
44 Вызывает UpdateRegularization(Size)
```

<a id="sym-1434614"></a>

## UE::Geometry::TBaseKelvinlet::SetMaterialParameters

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 50 · function

```
void UE::Geometry::TBaseKelvinlet::SetMaterialParameters(const double ShearModulus,const double PoissonRatio)
```

AST · строки 50–55

```
52 Вызывает checkSlow(PoissonRatio <= 0.5)
53 Записывает в a значение 1.0 / (4. * PI * ShearModulus)
54 Записывает в bhat значение 1.0 / (4. * (1.0 - PoissonRatio))
```

<a id="sym-1434615"></a>

## UE::Geometry::TBaseKelvinlet::UpdateRegularization

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 58 · function

```
void UE::Geometry::TBaseKelvinlet::UpdateRegularization(const double R)
```

Выполняет присваивание E из R. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в E значение R
```

<a id="sym-1434616"></a>

## UE::Geometry::FPullKelvinlet::FPullKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 82 · function

```
UE::Geometry::FPullKelvinlet::FPullKelvinlet(const FVector3d & Force,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 82–92

```
82 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(Force)
90 Объявляет — double NormConst = 2. / (3. - 2. * bhat);
91 Записывает в c значение NormConst
```

<a id="sym-1434617"></a>

## UE::Geometry::FPullKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 99 · function

```
FVector3d UE::Geometry::FPullKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 99–114

```
103 Объявляет — const FVector3d NPos = Pos / E;
105 Объявляет — const double D2 = 1. + NPos.SquaredLength();
106 Объявляет — const double D = FMath::Sqrt(D2);
107 Объявляет — const double D3 = D2 * D;
109 Объявляет — const double RadialTerm = (1. - bhat) / D + 0.5 / D3;
110 Объявляет — const double NonIsoTerm = (bhat / D3) * F.Dot(NPos);
113 Возвращает c * (RadialTerm * F + NonIsoTerm * NPos)
```

<a id="sym-1434618"></a>

## UE::Geometry::FPullKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 116 · function

```
double UE::Geometry::FPullKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 116–127

```
119 Объявляет — const FVector3d NPos = Pos / E;
120 Объявляет — const double D2 = 1. + NPos.SquaredLength();
121 Объявляет — const double D5 = D2 * D2 * FMath::Sqrt(D2);
124 Объявляет — double Div = (2. * bhat - 1.) * F.Dot(NPos) * (3. + D2) / (2 * D5);
126 Возвращает c * Div
```

<a id="sym-1434619"></a>

## UE::Geometry::FLaplacianPullKelvinlet::FLaplacianPullKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 143 · function

```
UE::Geometry::FLaplacianPullKelvinlet::FLaplacianPullKelvinlet(const FVector3d & Force,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 143–152

```
143 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(Force)
150 Объявляет — double NormConst = 2. / (3. - 2. * bhat);
151 Записывает в c значение NormConst / 5.
```

<a id="sym-1434620"></a>

## UE::Geometry::FLaplacianPullKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 154 · function

```
FVector3d UE::Geometry::FLaplacianPullKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 154–177

```
158 Объявляет — const FVector3d NPos = Pos / E;
159 Объявляет — const double R2 = NPos.SquaredLength();
160 Объявляет — const double D2 = 1. + R2;
161 Объявляет — const double D = FMath::Sqrt(D2);
162 Объявляет — const double D3 = D2 * D;
163 Объявляет — const double D7 = D * D3 * D3;
168 Объявляет — double RadialTerm = (15. - bhat * D2 * (10. + 4. * R2)) / (2. * D7);
172 Объявляет — double NonIsoTerm = (3. * bhat * (7. + 2. * R2) / D7) * F.Dot(NPos);
176 Возвращает c * (RadialTerm * F + NonIsoTerm * NPos)
```

<a id="sym-1434621"></a>

## UE::Geometry::FLaplacianPullKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 179 · function

```
double UE::Geometry::FLaplacianPullKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 179–190

```
182 Объявляет — const FVector3d NPos = Pos / E;
183 Объявляет — const double D2 = 1. + NPos.SquaredLength();
184 Объявляет — const double D = FMath::Sqrt(D2);
185 Объявляет — const double D9 = D2 * D2 * D2 * D2 * D;
188 Объявляет — double Div = (2. * bhat - 1.) * 105 * F.Dot(NPos) / D9;
189 Возвращает c * Div
```

<a id="sym-1434622"></a>

## UE::Geometry::FBiLaplacianPullKelvinlet::FBiLaplacianPullKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 204 · function

```
UE::Geometry::FBiLaplacianPullKelvinlet::FBiLaplacianPullKelvinlet(const FVector3d & Force,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 204–214

```
204 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(Force)
211 Объявляет — double NormConst = 2. / (3. - 2. * bhat);
212 Записывает в c значение NormConst / 105.
```

<a id="sym-1434623"></a>

## UE::Geometry::FBiLaplacianPullKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 217 · function

```
FVector3d UE::Geometry::FBiLaplacianPullKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 217–239

```
221 Объявляет — const FVector3d NPos = Pos / E;
222 Объявляет — const double R2 = NPos.SquaredLength();
223 Объявляет — const double D2 = 1. + R2;
224 Объявляет — const double D = FMath::Sqrt(D2);
225 Объявляет — const double D3 = D2 * D;
226 Объявляет — const double D11 = D3 * D3 * D3 * D2;
230 Объявляет — const double RadialTerm = 105. * (3. - 6. * R2 - 2. * bhat * D2) / (2. * D11);
234 Объявляет — const double NonIsoTerm = (bhat * 945. / D11) * F.Dot(NPos);
238 Возвращает c * (RadialTerm * F + NonIsoTerm * NPos)
```

<a id="sym-1434624"></a>

## UE::Geometry::FBiLaplacianPullKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 242 · function

```
double UE::Geometry::FBiLaplacianPullKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 242–254

```
245 Объявляет — const FVector3d NPos = Pos / E;
246 Объявляет — const double D2 = 1. + NPos.SquaredLength();
247 Объявляет — const double D = FMath::Sqrt(D2);
248 Объявляет — const double D8 = D2 * D2 * D2 * D2;
249 Объявляет — const double D13 = D8 * D2 * D2 * D;
252 Объявляет — double Div = 945. * (2. * bhat - 1.) * F.Dot(NPos) * (11 - 6. * D2) / (2. * D13);
253 Возвращает c * Div
```

<a id="sym-1434625"></a>

## UE::Geometry::FSharpLaplacianPullKelvinlet::FSharpLaplacianPullKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 272 · function

```
UE::Geometry::FSharpLaplacianPullKelvinlet::FSharpLaplacianPullKelvinlet(const FVector3d & Force,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 272–282

```
272 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(Force)
279 Объявляет — double NormConst = 1. / (10. * (3. - 2. * bhat));
280 Записывает в c значение NormConst
```

<a id="sym-1434626"></a>

## UE::Geometry::FSharpLaplacianPullKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 285 · function

```
FVector3d UE::Geometry::FSharpLaplacianPullKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 285–313

```
289 Объявляет — const FVector3d NPos = Pos / E;
290 Объявляет — const double R2 = NPos.SquaredLength();
291 Объявляет — const double R = FMath::Sqrt(R2);
292 Объявляет — const double R4 = R2 * R2;
293 Объявляет — const double R5 = R4 * R;
294 Объявляет — const double D2 = 1. + R2;
295 Объявляет — const double D = FMath::Sqrt(D2);
296 Объявляет — const double D3 = D2 * D;
297 Объявляет — const double D5 = D3 * D2;
299 Объявляет — const double D11 = D3 * D3 * D3 * D2;
303 Объявляет — const double RadialTerm = 2. * ((15. - 10. * bhat) + (90. - 88. * bhat) * R2 + 120. * (1. - bhat) * R4 + 48. * (1. - bhat) * R * (R5 - D5)) / D5;
308 Объявляет — const double NonIsoTerm = -12. * (bhat / (R * D5)) * (2. * R2 * (4. * D - 5. * R) + 4. * R4 * (D - R) + (4. * D - 7. * R)) * F.Dot(NPos);
312 Возвращает c * (RadialTerm * F + NonIsoTerm * NPos)
```

<a id="sym-1434627"></a>

## UE::Geometry::FSharpLaplacianPullKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 316 · function

```
double UE::Geometry::FSharpLaplacianPullKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 316–319

```
318 Возвращает 1
```

<a id="sym-1434628"></a>

## UE::Geometry::FSharpBiLaplacianPullKelvinlet::FSharpBiLaplacianPullKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 334 · function

```
UE::Geometry::FSharpBiLaplacianPullKelvinlet::FSharpBiLaplacianPullKelvinlet(const FVector3d & Force,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 334–344

```
334 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(Force)
341 Объявляет — double NormConst = 1. / (315. * (3. - 2. * bhat));
342 Записывает в c значение NormConst
```

<a id="sym-1434629"></a>

## UE::Geometry::FSharpBiLaplacianPullKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 347 · function

```
FVector3d UE::Geometry::FSharpBiLaplacianPullKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 347–380

```
351 Объявляет — const FVector3d NPos = Pos / E;
352 Объявляет — const double R2 = NPos.SquaredLength();
353 Объявляет — const double R = FMath::Sqrt(R2);
354 Объявляет — const double R4 = R2 * R2;
355 Объявляет — const double D2 = 1. + R2;
356 Объявляет — const double D = FMath::Sqrt(D2);
357 Объявляет — const double D3 = D2 * D;
358 Объявляет — const double D5 = D3 * D2;
359 Объявляет — const double D9 = D5 * D2 * D2;
360 Объявляет — const double D10 = D5 * D5;
361 Объявляет — const double D11 = D3 * D3 * D3 * D2;
363 Объявляет — FVector3d Result(0., 0., 0.);
365 Если (R < 5)
370   Объявляет — const double RadialTerm = (9. / D10) * (-512. * R * D10 + (((((512. * R2 + 2304.) * R2 + 4032.) * R2 + 3360.) * R2 + 1260.) * R2 + 105.) * D + 2. * bhat * (128 * R * D10 - D3 * (35. + R2 * (280. + R2 * (560. + R2 * (448. + 128 * R2))))));
375   Объявляет — const double NonIsoTerm = 18. * (bhat / (R * D9)) * (128. * D9 - R * (R2 * (R2 * (R2 * (128. * R2 + 576.) + 1008.) + 840.) + 315.)) * F.Dot(NPos);
377   Записывает в Result значение c * (RadialTerm * F + NonIsoTerm * NPos)
379 Возвращает Result
```

<a id="sym-1434630"></a>

## UE::Geometry::FSharpBiLaplacianPullKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 383 · function

```
double UE::Geometry::FSharpBiLaplacianPullKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 383–386

```
385 Возвращает 1
```

<a id="sym-1434631"></a>

## UE::Geometry::FAffineKelvinlet::FAffineKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 404 · function

```
UE::Geometry::FAffineKelvinlet::FAffineKelvinlet(const FMatrix3d & ForceMatrix,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 404–410

```
404 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(ForceMatrix)
408 Записывает в SymF значение F + F.Transpose() + F.Trace() * FMatrix3d::Identity()
409 Записывает в E2 значение E * E
```

<a id="sym-1434632"></a>

## UE::Geometry::FAffineKelvinlet::UpdateForce

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 412 · function

```
void UE::Geometry::FAffineKelvinlet::UpdateForce(const FMatrix3d & NF)
```

AST · строки 412–416

```
414 Записывает в F значение NF
415 Записывает в SymF значение F + F.Transpose() + F.Trace() * FMatrix3d::Identity()
```

<a id="sym-1434633"></a>

## UE::Geometry::FAffineKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 418 · function

```
FVector3d UE::Geometry::FAffineKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 418–439

```
421 Объявляет — const FVector3d NPos = Pos / E;
422 Объявляет — const double R2 = NPos.SquaredLength();
423 Объявляет — const double D2 = 1. + R2;
424 Объявляет — const double D = FMath::Sqrt(D2);
425 Объявляет — const double D3 = D2 * D;
426 Объявляет — const double D5 = D3 * D2;
431 Объявляет — const FVector3d Fr = F * NPos;
432 Объявляет — const double rDotFr = NPos.Dot(Fr);
434 Объявляет — FVector3d Term1 = (bhat * SymF * NPos - Fr) / D3;
435 Объявляет — FVector3d Term2 = -3. * (Fr + 2. * bhat * rDotFr * NPos) / (2. * D5);
437 Возвращает a * (Term1 + Term2) / E2
```

<a id="sym-1434634"></a>

## UE::Geometry::FTwistKelvinlet::FTwistKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 459 · function

```
UE::Geometry::FTwistKelvinlet::FTwistKelvinlet(const FVector3d & Twist,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 459–463

```
459 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(CrossProductMatrix(Twist))
462 Пустое тело функции.
```

<a id="sym-1434635"></a>

## UE::Geometry::FTwistKelvinlet::FTwistKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 465 · function

```
UE::Geometry::FTwistKelvinlet::FTwistKelvinlet(const FTwistKelvinlet & Other)
```

AST · строки 465–469

```
465 Инициализирует — : MyBase(Other)
468 Записывает в F значение Other.F
```

<a id="sym-1434636"></a>

## UE::Geometry::FTwistKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 473 · function

```
FVector3d UE::Geometry::FTwistKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 473–498

```
477 Объявляет — const FVector3d NPos = Pos / E;
478 Объявляет — const double R2 = NPos.SquaredLength();
479 Объявляет — const double D2 = 1. + R2;
480 Объявляет — const double D = FMath::Sqrt(D2);
481 Объявляет — const double D3 = D2 * D;
482 Объявляет — const double D5 = D3 * D2;
487 Объявляет — const FVector3d Fr = F * NPos;
491 Объявляет — FVector3d Term1 = (1. / D3 + 1.5 / D5) * Fr;
496 Возвращает Term1 * (2. / 5.)
```

<a id="sym-1434637"></a>

## UE::Geometry::FTwistKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 500 · function

```
double UE::Geometry::FTwistKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 500–503

```
502 Возвращает 0.
```

<a id="sym-1434638"></a>

## UE::Geometry::FPinchKelvinlet::FPinchKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 517 · function

```
UE::Geometry::FPinchKelvinlet::FPinchKelvinlet(const FMatrix3d & ForceMatrix,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 517–523

```
517 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), F(PinchMatrix(ForceMatrix))
522 Вызывает Normalize()
```

<a id="sym-1434639"></a>

## UE::Geometry::FPinchKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 527 · function

```
FVector3d UE::Geometry::FPinchKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 527–550

```
533 Объявляет — const FVector3d NPos = Pos / E;
534 Объявляет — const double R2 = NPos.SquaredLength();
535 Объявляет — const double D2 = 1. + R2;
536 Объявляет — const double D = FMath::Sqrt(D2);
537 Объявляет — const double D3 = D2 * D;
538 Объявляет — const double D5 = D3 * D2;
540 Объявляет — const FVector3d Fr = F * NPos;
541 Объявляет — const double rtFr = NPos.Dot(Fr);
543 Объявляет — const FVector3d Term1 = ((2. * bhat - 1.) / D3 - (3. / 2.) / D5) * Fr;
544 Объявляет — const FVector3d Term2 = -(3. * bhat * rtFr / D5) * NPos;
549 Возвращает E * c * (Term1 + Term2)
```

<a id="sym-1434640"></a>

## UE::Geometry::FPinchKelvinlet::PinchMatrix

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 556 · function

```
FMatrix3d UE::Geometry::FPinchKelvinlet::PinchMatrix(const FMatrix3d & Mat)
```

AST · строки 556–562

```
558 Объявляет — double Trace = Mat.Trace();
561 Возвращает 0.5 * (Mat + Mat.Transpose()) - (Trace / 3.0) * FMatrix3d::Identity()
```

<a id="sym-1434641"></a>

## UE::Geometry::FPinchKelvinlet::Normalize

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 564 · function

```
void UE::Geometry::FPinchKelvinlet::Normalize()
```

AST · строки 564–571

```
570 Записывает в c значение 1. / (4. * bhat - 5.)
```

<a id="sym-1434642"></a>

## UE::Geometry::FScaleKelvinlet::FScaleKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 584 · function

```
UE::Geometry::FScaleKelvinlet::FScaleKelvinlet(const double Scale,const double Size,const double ShearModulus,const double PoissonRatio)
```

AST · строки 584–588

```
585 Инициализирует — : MyBase(Size, ShearModulus, PoissonRatio), S(Scale)
587 Пустое тело функции.
```

<a id="sym-1434643"></a>

## UE::Geometry::FScaleKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 593 · function

```
FVector3d UE::Geometry::FScaleKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 593–615

```
599 Объявляет — const FVector3d NPos = Pos / E;
600 Объявляет — const double R2 = NPos.SquaredLength();
601 Объявляет — const double D2 = 1. + R2;
602 Объявляет — const double D = FMath::Sqrt(D2);
603 Объявляет — const double D3 = D2 * D;
604 Объявляет — const double D5 = D3 * D2;
613 Возвращает S * E * (2. / 15.) * (1.0 / D3 + 1.5 / D5) * NPos
```

<a id="sym-1434644"></a>

## UE::Geometry::FScaleKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 617 · function

```
double UE::Geometry::FScaleKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 617–625

```
619 Объявляет — const FVector3d NPos = Pos / E;
620 Объявляет — const double D2 = 1. + NPos.SquaredLength();
621 Объявляет — const double D = FMath::Sqrt(D2);
623 Возвращает S * E / (D2 * D2 * D2 * D)
```

<a id="sym-1434645"></a>

## UE::Geometry::TBlendPairedKelvinlet::TBlendPairedKelvinlet

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 637 · function

```
UE::Geometry::TBlendPairedKelvinlet::TBlendPairedKelvinlet(const BrushTypeA & BrushA,const BrushTypeB & BrushB,double StrengthA)
```

AST · строки 637–642

```
637 Инициализирует — : ABrush(BrushA), BBrush(BrushB)
641 Записывает в Alpha значение FMath::Clamp(StrengthA, 0., 1.)
```

<a id="sym-1434646"></a>

## UE::Geometry::TBlendPairedKelvinlet::Evaluate

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 644 · function

```
FVector3d UE::Geometry::TBlendPairedKelvinlet::Evaluate(const FVector3d & Pos) const
```

AST · строки 644–647

```
646 Возвращает Alpha * ABrush.Evaluate(Pos) + (1. - Alpha) * BBrush.Evaluate(Pos)
```

<a id="sym-1434647"></a>

## UE::Geometry::TBlendPairedKelvinlet::Divergence

Source/Runtime/GeometryCore/Public/Deformers/Kelvinlets.h, строка 649 · function

```
double UE::Geometry::TBlendPairedKelvinlet::Divergence(const FVector3d & Pos) const
```

AST · строки 649–652

```
651 Возвращает Alpha * ABrush.Divergence(Pos) + (1. - Alpha) * BBrush.Divergence(Pos)
```

<a id="sym-1434648"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::TDistLine2AxisAlignedBox2

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 35 · function

```
UE::Geometry::TDistLine2AxisAlignedBox2::TDistLine2AxisAlignedBox2(const TLine2<Real> LineIn,const TBox2<Real> & AxisAlignedBoxIn)
```

AST · строки 35–37

```
35 Инициализирует — : Line(LineIn), AxisAlignedBox(AxisAlignedBoxIn)
36 Пустое тело функции.
```

<a id="sym-1434649"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::Get

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 39 · function

```
Real UE::Geometry::TDistLine2AxisAlignedBox2::Get()
```

AST · строки 39–42

```
41 Возвращает (Real)sqrt(ComputeResult())
```

<a id="sym-1434650"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 43 · function

```
Real UE::Geometry::TDistLine2AxisAlignedBox2::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ComputeResult()
```

<a id="sym-1434651"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 48 · function

```
Real UE::Geometry::TDistLine2AxisAlignedBox2::ComputeResult()
```

AST · строки 48–70

```
50 Если (ResultDistanceSquared >= 0)
52   Возвращает ResultDistanceSquared
56 Объявляет — TVector2<Real> boxCenter = AxisAlignedBox.GetCenter();
57 Объявляет — TVector2<Real> boxExtent = AxisAlignedBox.GetExtent();
58 Объявляет — TVector2<Real> origin = Line.Origin - boxCenter;
59 Объявляет — TVector2<Real> direction = Line.Direction;
62 Вызывает DoQuery(origin, direction, boxExtent, BoxClosest, LineClosest, LineParameter)
65 Обновляет BoxClosest операцией += с boxCenter
66 Обновляет LineClosest операцией += с boxCenter
68 Записывает в ResultDistanceSquared значение DistanceSquared(BoxClosest, LineClosest)
69 Возвращает ResultDistanceSquared
```

<a id="sym-1434652"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 76 · function

```
void UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery(TVector2<Real> origin,TVector2<Real> direction,const TVector2<Real> & boxExtent,TVector2<Real> & BoxClosest,TVector2<Real> & LineClosest,Real & LineParameter)
```

AST · строки 76–159

```
80 Объявляет — Real const zero = static_cast<Real>(0);
81 Объявляет — TStaticArray<bool, 2> reflect( InPlace, false );
82 Цикл — for (int32_t i = 0; i < 2; ++i)
84   Если (direction[i] < zero)
86     Записывает в origin[i] значение -origin[i]
87     Записывает в direction[i] значение -direction[i]
88     Записывает в reflect[i] значение true
95 Если (direction[0] > zero)
97   Если (direction[1] > zero)
120     Вызывает DoQuery2D(origin, direction, boxExtent, BoxClosest, LineClosest, LineParameter)
122   Иначе
126     Вызывает DoQuery1D(0, 1, origin, direction, boxExtent, BoxClosest, LineClosest, LineParameter)
129 Иначе
131   Если (direction[1] > zero)
135     Вызывает DoQuery1D(1, 0, origin, direction, boxExtent, BoxClosest, LineClosest, LineParameter)
137   Иначе
142     Вызывает DoQuery0D(origin, boxExtent, BoxClosest, LineClosest, LineParameter)
146 Записывает в LineClosest значение origin + LineParameter * direction
151 Цикл — for (int32_t i = 0; i < 2; ++i)
153   Если (reflect[i])
155     Записывает в BoxClosest[i] значение -BoxClosest[i]
156     Записывает в LineClosest[i] значение -LineClosest[i]
```

<a id="sym-1434653"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery2D

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 161 · function

```
void UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery2D(TVector2<Real> const & origin,TVector2<Real> const & direction,TVector2<Real> const & extent,TVector2<Real> & BoxClosest,TVector2<Real> & LineClosest,Real & LineParameter)
```

AST · строки 161–205

```
163 Объявляет — Real const zero = static_cast<Real>(0);
164 Объявляет — TVector2<Real> K0{ -extent[0], extent[1] };
165 Объявляет — TVector2<Real> delta = K0 - origin;
166 Объявляет — Real K0dotPerpD = DotPerp(delta, direction);
167 Если (K0dotPerpD >= zero)
169   Записывает в LineParameter значение delta.Dot(direction) / direction.Dot(direction)
170   Записывает в LineClosest значение origin + LineParameter * direction
171   Записывает в BoxClosest значение K0
173 Иначе
175   Объявляет — TVector2<Real> K1{ extent[0], -extent[1] };
176   Записывает в delta значение K1 - origin
177   Объявляет — Real K1dotPerpD = DotPerp(delta, direction);
178   Если (K1dotPerpD <= zero)
180     Записывает в LineParameter значение delta.Dot(direction) / direction.Dot(direction)
181     Записывает в LineClosest значение origin + LineParameter * direction
182     Записывает в BoxClosest значение K1
184   Иначе
186     Объявляет — TVector2<Real> K2{ extent[0], extent[1] };
187     Записывает в delta значение K2 - origin
188     Объявляет — Real K2dotPerpD = DotPerp(delta, direction);
189     Если (K2dotPerpD >= zero)
191       Записывает в LineParameter значение (extent[1] - origin[1]) / direction[1]
192       Записывает в LineClosest значение origin + LineParameter * direction
193       Записывает в BoxClosest[0] значение origin[0] + LineParameter * direction[0]
194       Записывает в BoxClosest[1] значение extent[1]
196     Иначе
198       Записывает в LineParameter значение (extent[0] - origin[0]) / direction[0]
199       Записывает в LineClosest значение origin + LineParameter * direction
200       Записывает в BoxClosest[0] значение extent[0]
201       Записывает в BoxClosest[1] значение origin[1] + LineParameter * direction[1]
```

<a id="sym-1434654"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery1D

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 207 · function

```
void UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery1D(int32_t i0,int32_t i1,TVector2<Real> const & origin,TVector2<Real> const & direction,TVector2<Real> const & extent,TVector2<Real> & BoxClosest,TVector2<Real> & LineClosest,Real & LineParameter)
```

AST · строки 207–213

```
209 Записывает в LineParameter значение (extent[i0] - origin[i0]) / direction[i0]
210 Записывает в LineClosest значение origin + LineParameter * direction
211 Записывает в BoxClosest[i0] значение extent[i0]
212 Записывает в BoxClosest[i1] значение FMath::Clamp(origin[i1], -extent[i1], extent[i1])
```

<a id="sym-1434655"></a>

## UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery0D

Source/Runtime/GeometryCore/Public/Distance/DistLine2AxisAlignedBox2.h, строка 215 · function

```
void UE::Geometry::TDistLine2AxisAlignedBox2::DoQuery0D(TVector2<Real> const & origin,TVector2<Real> const & extent,TVector2<Real> & BoxClosest,TVector2<Real> & LineClosest,Real & LineParameter)
```

AST · строки 215–221

```
217 Записывает в LineParameter значение static_cast<Real>(0)
218 Записывает в LineClosest значение origin
219 Записывает в BoxClosest[0] значение FMath::Clamp(origin[0], -extent[0], extent[0])
220 Записывает в BoxClosest[1] значение FMath::Clamp(origin[1], -extent[1], extent[1])
```

<a id="sym-1434656"></a>

## UE::Geometry::TDistLine3Line3::TDistLine3Line3

Source/Runtime/GeometryCore/Public/Distance/DistLine3Line3.h, строка 37 · function

```
UE::Geometry::TDistLine3Line3::TDistLine3Line3(const TLine3<Real> & Line1In,const TLine3<Real> & Line2In)
```

AST · строки 37–41

```
39 Записывает в Line1 значение Line1In
40 Записывает в Line2 значение Line2In
```

<a id="sym-1434657"></a>

## UE::Geometry::TDistLine3Line3::Get

Source/Runtime/GeometryCore/Public/Distance/DistLine3Line3.h, строка 43 · function

```
Real UE::Geometry::TDistLine3Line3::Get()
```

AST · строки 43–46

```
45 Возвращает (Real)sqrt(ComputeResult())
```

<a id="sym-1434658"></a>

## UE::Geometry::TDistLine3Line3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistLine3Line3.h, строка 47 · function

```
Real UE::Geometry::TDistLine3Line3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ComputeResult()
```

<a id="sym-1434659"></a>

## UE::Geometry::TDistLine3Line3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistLine3Line3.h, строка 52 · function

```
Real UE::Geometry::TDistLine3Line3::ComputeResult()
```

AST · строки 52–100

```
54 Если (DistanceSquared >= 0)
56   Возвращает DistanceSquared
59 Объявляет — TVector<Real> kDiff = Line1.Origin - Line2.Origin;
60 Объявляет — Real a01 = -Line1.Direction.Dot(Line2.Direction);
61 Объявляет — Real b0 = kDiff.Dot(Line1.Direction);
62 Объявляет — Real c = kDiff.SquaredLength();
63 Объявляет — Real det = FMath::Abs((Real)1 - a01 * a01);
64 Объявляет — Real b1, s0, s1, sqrDist;
66 Если (det >= TMathUtil<Real>::ZeroTolerance)
68   Записывает в b1 значение -kDiff.Dot(Line2.Direction)
69   Записывает в s1 значение a01 * b0 - b1
72   Объявляет — Real invDet = ((Real)1) / det;
73   Записывает в s0 значение (a01 * b1 - b0) * invDet
74   Обновляет s1 операцией *= с invDet
75   Записывает в sqrDist значение s0 * (s0 + a01 * s1 + ((Real)2) * b0) + s1 * (a01 * s0 + s1 + ((Real)2) * b1) + c
78   Записывает в Line1ClosestPoint значение Line1.Origin + s0 * Line1.Direction
79   Записывает в Line2ClosestPoint значение Line2.Origin + s1 * Line2.Direction
80   Записывает в Line1Parameter значение s0
81   Записывает в Line2Parameter значение s1
83   Записывает в bIsParallel значение false
85 Иначе
88   Записывает в Line1Parameter значение (Real)0
89   Записывает в Line1ClosestPoint значение Line1.Origin
90   Записывает в Line2Parameter значение Line2.Project(Line1.Origin)
91   Записывает в Line2ClosestPoint значение Line2.PointAt(Line2Parameter)
92   Записывает в sqrDist значение Line1.DistanceSquared(Line2ClosestPoint)
94   Записывает в bIsParallel значение true
98 Записывает в DistanceSquared значение (sqrDist < (Real)0) ? (Real)0 : sqrDist
99 Возвращает DistanceSquared
```

<a id="sym-1434660"></a>

## UE::Geometry::TDistLine3Ray3::TDistLine3Ray3

Source/Runtime/GeometryCore/Public/Distance/DistLine3Ray3.h, строка 37 · function

```
UE::Geometry::TDistLine3Ray3::TDistLine3Ray3(const TLine3<Real> & LineIn,const TRay<Real> & RayIn)
```

AST · строки 37–41

```
39 Записывает в Line значение LineIn
40 Записывает в Ray значение RayIn
```

<a id="sym-1434661"></a>

## UE::Geometry::TDistLine3Ray3::Get

Source/Runtime/GeometryCore/Public/Distance/DistLine3Ray3.h, строка 43 · function

```
Real UE::Geometry::TDistLine3Ray3::Get()
```

AST · строки 43–46

```
45 Возвращает (Real)sqrt(ComputeResult())
```

<a id="sym-1434662"></a>

## UE::Geometry::TDistLine3Ray3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistLine3Ray3.h, строка 47 · function

```
Real UE::Geometry::TDistLine3Ray3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ComputeResult()
```

<a id="sym-1434663"></a>

## UE::Geometry::TDistLine3Ray3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistLine3Ray3.h, строка 52 · function

```
Real UE::Geometry::TDistLine3Ray3::ComputeResult()
```

AST · строки 52–109

```
54 Если (DistanceSquared >= 0)
56   Возвращает DistanceSquared
59 Объявляет — TVector<Real> kDiff = Line.Origin - Ray.Origin;
60 Объявляет — Real a01 = -Line.Direction.Dot(Ray.Direction);
61 Объявляет — Real b0 = kDiff.Dot(Line.Direction);
62 Объявляет — Real c = kDiff.SquaredLength();
63 Объявляет — Real det = FMath::Abs((Real)1 - a01 * a01);
64 Объявляет — Real b1, s0, s1, sqrDist;
66 Если (det >= TMathUtil<Real>::ZeroTolerance)
68   Записывает в b1 значение -kDiff.Dot(Ray.Direction)
69   Записывает в s1 значение a01 * b0 - b1
71   Если (s1 >= (Real)0)
74     Объявляет — Real invDet = ((Real)1) / det;
75     Записывает в s0 значение (a01 * b1 - b0) * invDet
76     Обновляет s1 операцией *= с invDet
77     Записывает в sqrDist значение s0 * (s0 + a01 * s1 + ((Real)2) * b0) + s1 * (a01 * s0 + s1 + ((Real)2) * b1) + c
80   Иначе
83     Записывает в s0 значение -b0
84     Записывает в s1 значение (Real)0
85     Записывает в sqrDist значение b0 * s0 + c
88 Иначе
91   Записывает в s0 значение -b0
92   Записывает в s1 значение (Real)0
93   Записывает в sqrDist значение b0 * s0 + c
96 Записывает в LineClosestPoint значение Line.Origin + s0 * Line.Direction
97 Записывает в RayClosestPoint значение Ray.Origin + s1 * Ray.Direction
98 Записывает в LineParameter значение s0
99 Записывает в RayParameter значение s1
102 Если (sqrDist < (Real)0)
104   Записывает в sqrDist значение (Real)0
106 Записывает в DistanceSquared значение sqrDist
108 Возвращает sqrDist
```

<a id="sym-1434664"></a>

## UE::Geometry::TDistLine3Segment3::TDistLine3Segment3

Source/Runtime/GeometryCore/Public/Distance/DistLine3Segment3.h, строка 36 · function

```
UE::Geometry::TDistLine3Segment3::TDistLine3Segment3(const TLine3<Real> & LineIn,const TSegment3<Real> & SegmentIn)
```

AST · строки 36–38

```
36 Инициализирует — : Line(LineIn), Segment(SegmentIn)
37 Пустое тело функции.
```

<a id="sym-1434665"></a>

## UE::Geometry::TDistLine3Segment3::Get

Source/Runtime/GeometryCore/Public/Distance/DistLine3Segment3.h, строка 40 · function

```
Real UE::Geometry::TDistLine3Segment3::Get()
```

AST · строки 40–43

```
42 Возвращает TMathUtil<Real>::Sqrt(ComputeResult())
```

<a id="sym-1434666"></a>

## UE::Geometry::TDistLine3Segment3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistLine3Segment3.h, строка 44 · function

```
Real UE::Geometry::TDistLine3Segment3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает ComputeResult()
```

<a id="sym-1434667"></a>

## UE::Geometry::TDistLine3Segment3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistLine3Segment3.h, строка 49 · function

```
Real UE::Geometry::TDistLine3Segment3::ComputeResult()
```

AST · строки 49–123

```
51 Если (DistanceSquared >= 0)
53   Возвращает DistanceSquared
56 Объявляет — TVector<Real> diff = Line.Origin - Segment.Center;
57 Объявляет — Real a01 = -Line.Direction.Dot(Segment.Direction);
58 Объявляет — Real b0 = diff.Dot(Line.Direction);
59 Объявляет — Real c = diff.SquaredLength();
60 Объявляет — Real det = TMathUtil<Real>::Abs(1 - a01 * a01);
61 Объявляет — Real b1, s0, s1, sqrDist, extDet;
63 Если (det >= TMathUtil<Real>::ZeroTolerance)
66   Записывает в b1 значение -diff.Dot(Segment.Direction)
67   Записывает в s1 значение a01 * b0 - b1
68   Записывает в extDet значение Segment.Extent * det
70   Если (s1 >= -extDet)
72     Если (s1 <= extDet)
76       Объявляет — Real invDet = (1) / det;
77       Записывает в s0 значение (a01 * b1 - b0) * invDet
78       Обновляет s1 операцией *= с invDet
79       Записывает в sqrDist значение s0 * (s0 + a01 * s1 + (2) * b0) + s1 * (a01 * s0 + s1 + (2) * b1) + c
82     Иначе
86       Записывает в s1 значение Segment.Extent
87       Записывает в s0 значение -(a01 * s1 + b0)
88       Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
91   Иначе
95     Записывает в s1 значение -Segment.Extent
96     Записывает в s0 значение -(a01 * s1 + b0)
97     Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
100 Иначе
104   Записывает в s1 значение 0
105   Записывает в s0 значение -b0
106   Записывает в sqrDist значение b0 * s0 + c
109 Записывает в LineClosest значение Line.Origin + s0 * Line.Direction
110 Записывает в SegmentClosest значение Segment.Center + s1 * Segment.Direction
111 Записывает в LineParameter значение s0
112 Записывает в SegmentParameter значение s1
115 Если (sqrDist < 0)
117   Записывает в sqrDist значение 0
120 Записывает в DistanceSquared значение sqrDist
122 Возвращает DistanceSquared
```

<a id="sym-1434668"></a>

## UE::Geometry::SquaredDistanceFromLineIntegratedAlongSegment

Source/Runtime/GeometryCore/Public/Distance/DistLine3Segment3.h, строка 133 · function

```
double UE::Geometry::SquaredDistanceFromLineIntegratedAlongSegment(const TLine3<Real> & Line,const TSegment3<Real> & Segment)
```

AST · строки 133–153

```
135 Объявляет — double SegmentLength = Segment.Length();
137 Объявляет — TVector<Real> SegmentStart = Segment.StartPoint();
140 Объявляет — TVector<Real> ProjectedSegmentStart = Line.Origin + (SegmentStart - Line.Origin).Dot(Line.Direction) * Line.Direction;
141 Объявляет — TVector<Real> ProjectedSegmentDirection = Segment.Direction.Dot(Line.Direction) * Line.Direction;
145 Объявляет — TVector<Real> P_0 = SegmentStart - ProjectedSegmentStart;
146 Объявляет — TVector<Real> P_v = Segment.Direction - ProjectedSegmentDirection;
152 Возвращает ((P_v.Dot(P_v) * SegmentLength / 3.0 + P_0.Dot(P_v)) * SegmentLength + P_0.Dot(P_0)) * SegmentLength
```

<a id="sym-1434669"></a>

## UE::Geometry::TDistLine3Triangle3::TDistLine3Triangle3

Source/Runtime/GeometryCore/Public/Distance/DistLine3Triangle3.h, строка 37 · function

```
UE::Geometry::TDistLine3Triangle3::TDistLine3Triangle3(const TLine3<Real> & LineIn,const TTriangle3<Real> & TriangleIn)
```

AST · строки 37–39

```
37 Инициализирует — : Line(LineIn), Triangle(TriangleIn)
38 Пустое тело функции.
```

<a id="sym-1434670"></a>

## UE::Geometry::TDistLine3Triangle3::Get

Source/Runtime/GeometryCore/Public/Distance/DistLine3Triangle3.h, строка 41 · function

```
Real UE::Geometry::TDistLine3Triangle3::Get()
```

AST · строки 41–44

```
43 Возвращает TMathUtil<Real>::Sqrt(ComputeResult())
```

<a id="sym-1434671"></a>

## UE::Geometry::TDistLine3Triangle3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistLine3Triangle3.h, строка 45 · function

```
Real UE::Geometry::TDistLine3Triangle3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ComputeResult()
```

<a id="sym-1434672"></a>

## UE::Geometry::TDistLine3Triangle3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistLine3Triangle3.h, строка 50 · function

```
Real UE::Geometry::TDistLine3Triangle3::ComputeResult()
```

AST · строки 50–128

```
52 Если (DistanceSquared >= 0)
54   Возвращает DistanceSquared
58 Объявляет — TVector<Real> edge0 = Triangle.V[1] - Triangle.V[0];
59 Объявляет — TVector<Real> edge1 = Triangle.V[2] - Triangle.V[0];
60 Объявляет — TVector<Real> normal = edge0.Cross(edge1);
61 Вызывает Normalize(normal)
62 Объявляет — Real NdD = normal.Dot(Line.Direction);
63 Если (TMathUtil<Real>::Abs(NdD) > TMathUtil<Real>::ZeroTolerance)
67   Объявляет — TVector<Real> diff = Line.Origin - Triangle.V[0];
68   Объявляет — TVector<Real> U, V;
69   Вызывает VectorUtil::MakePerpVectors(Line.Direction, U, V)
70   Объявляет — Real UdE0 = U.Dot(edge0);
71   Объявляет — Real UdE1 = U.Dot(edge1);
72   Объявляет — Real UdDiff = U.Dot(diff);
73   Объявляет — Real VdE0 = V.Dot(edge0);
74   Объявляет — Real VdE1 = V.Dot(edge1);
75   Объявляет — Real VdDiff = V.Dot(diff);
76   Объявляет — Real invDet = (1) / (UdE0 * VdE1 - UdE1 * VdE0);
79   Объявляет — Real b1 = (VdE1 * UdDiff - UdE1 * VdDiff) * invDet;
80   Объявляет — Real b2 = (UdE0 * VdDiff - VdE0 * UdDiff) * invDet;
81   Объявляет — Real b0 = 1 - b1 - b2;
83   Если (b0 >= 0 && b1 >= 0 && b2 >= 0)
86     Объявляет — Real DdE0 = Line.Direction.Dot(edge0);
87     Объявляет — Real DdE1 = Line.Direction.Dot(edge1);
88     Объявляет — Real DdDiff = Line.Direction.Dot(diff);
89     Записывает в LineParam значение b1 * DdE0 + b2 * DdE1 - DdDiff
92     Записывает в TriangleBaryCoords значение TVector<Real>(b0, b1, b2)
95     Записывает в LineClosest значение Line.Origin + LineParam * Line.Direction
96     Записывает в TriangleClosest значение Triangle.V[0] + b1 * edge0 + b2 * edge1
97     Записывает в DistanceSquared значение 0
98     Возвращает 0
107 Объявляет — Real sqrDist = TMathUtil<Real>::MaxReal;
108 Цикл — for (int i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
110   Объявляет — TSegment3<Real> segment(Triangle.V[i0], Triangle.V[i1]);
111   Объявляет — TDistLine3Segment3<Real> queryLS(Line, segment);
112   Объявляет — Real sqrDistTmp = queryLS.GetSquared();
113   Если (sqrDistTmp < sqrDist)
115     Записывает в LineClosest значение queryLS.LineClosest
116     Записывает в TriangleClosest значение queryLS.SegmentClosest
117     Записывает в sqrDist значение sqrDistTmp
118     Записывает в LineParam значение queryLS.LineParameter
119     Объявляет — Real ratio = queryLS.SegmentParameter / segment.Extent;
120     Записывает в TriangleBaryCoords[i0] значение (0.5) * (1 - ratio)
121     Записывает в TriangleBaryCoords[i1] значение 1 - TriangleBaryCoords[i0]
122     Записывает в TriangleBaryCoords[3 - i0 - i1] значение 0
126 Записывает в DistanceSquared значение sqrDist
127 Возвращает DistanceSquared
```

<a id="sym-1434673"></a>

## UE::Geometry::TDistPoint3Triangle3::TDistPoint3Triangle3

Source/Runtime/GeometryCore/Public/Distance/DistPoint3Triangle3.h, строка 34 · function

```
UE::Geometry::TDistPoint3Triangle3::TDistPoint3Triangle3(const TVector<Real> & PointIn,const TTriangle3<Real> & TriangleIn)
```

AST · строки 34–38

```
36 Записывает в Point значение PointIn
37 Записывает в Triangle значение TriangleIn
```

<a id="sym-1434674"></a>

## UE::Geometry::TDistPoint3Triangle3::Get

Source/Runtime/GeometryCore/Public/Distance/DistPoint3Triangle3.h, строка 40 · function

```
Real UE::Geometry::TDistPoint3Triangle3::Get()
```

AST · строки 40–43

```
42 Возвращает (Real)sqrt(ComputeResult())
```

<a id="sym-1434675"></a>

## UE::Geometry::TDistPoint3Triangle3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistPoint3Triangle3.h, строка 44 · function

```
Real UE::Geometry::TDistPoint3Triangle3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает ComputeResult()
```

<a id="sym-1434676"></a>

## UE::Geometry::TDistPoint3Triangle3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistPoint3Triangle3.h, строка 49 · function

```
Real UE::Geometry::TDistPoint3Triangle3::ComputeResult()
```

AST · строки 49–196

```
51 Объявляет — TVector<Real> diff = Point - Triangle.V[0];
52 Объявляет — TVector<Real> edge0 = Triangle.V[1] - Triangle.V[0];
53 Объявляет — TVector<Real> edge1 = Triangle.V[2] - Triangle.V[0];
54 Объявляет — Real a00 = edge0.SquaredLength();
55 Объявляет — Real a01 = edge0.Dot(edge1);
56 Объявляет — Real a11 = edge1.SquaredLength();
57 Объявляет — Real b0 = -diff.Dot(edge0);
58 Объявляет — Real b1 = -diff.Dot(edge1);
60 Объявляет — Real f00 = b0;
61 Объявляет — Real f10 = b0 + a00;
62 Объявляет — Real f01 = b0 + a01;
64 Объявляет — TVector2<Real> p0, p1, p;
65 Объявляет — Real dt1, h0, h1;
74 Если (f00 >= (Real)0)
76   Если (f01 >= (Real)0)
79     Вызывает GetMinEdge02(a11, b1, p)
81   Иначе
84     Записывает в p0[0] значение (Real)0
85     Записывает в p0[1] значение f00 / (f00 - f01)
86     Записывает в p1[0] значение f01 / (f01 - f10)
87     Записывает в p1[1] значение (Real)1 - p1[0]
88     Записывает в dt1 значение p1[1] - p0[1]
89     Записывает в h0 значение dt1 * (a11 * p0[1] + b1)
90     Если (h0 >= (Real)0)
92       Вызывает GetMinEdge02(a11, b1, p)
94     Иначе
96       Записывает в h1 значение dt1 * (a01 * p1[0] + a11 * p1[1] + b1)
97       Если (h1 <= (Real)0)
99         Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
101       Иначе
103         Вызывает GetMinInterior(p0, h0, p1, h1, p)
108 Иначе
108   Если (f01 <= (Real)0)
110     Если (f10 <= (Real)0)
113       Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
115     Иначе
118       Записывает в p0[0] значение f00 / (f00 - f10)
119       Записывает в p0[1] значение (Real)0
120       Записывает в p1[0] значение f01 / (f01 - f10)
121       Записывает в p1[1] значение (Real)1 - p1[0]
122       Записывает в h0 значение p1[1] * (a01 * p0[0] + b1)
123       Если (h0 >= (Real)0)
125         Записывает в p значение p0
127       Иначе
129         Записывает в h1 значение p1[1] * (a01 * p1[0] + a11 * p1[1] + b1)
130         Если (h1 <= (Real)0)
132           Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
134         Иначе
136           Вызывает GetMinInterior(p0, h0, p1, h1, p)
141   Иначе
141     Если (f10 <= (Real)0)
144       Записывает в p0[0] значение (Real)0
145       Записывает в p0[1] значение f00 / (f00 - f01)
146       Записывает в p1[0] значение f01 / (f01 - f10)
147       Записывает в p1[1] значение (Real)1 - p1[0]
148       Записывает в dt1 значение p1[1] - p0[1]
149       Записывает в h0 значение dt1 * (a11 * p0[1] + b1)
150       Если (h0 >= (Real)0)
152         Вызывает GetMinEdge02(a11, b1, p)
154       Иначе
156         Записывает в h1 значение dt1 * (a01 * p1[0] + a11 * p1[1] + b1)
157         Если (h1 <= (Real)0)
159           Вызывает GetMinEdge12(a01, a11, b1, f10, f01, p)
161         Иначе
163           Вызывает GetMinInterior(p0, h0, p1, h1, p)
167     Иначе
170       Записывает в p0[0] значение f00 / (f00 - f10)
171       Записывает в p0[1] значение (Real)0
172       Записывает в p1[0] значение (Real)0
173       Записывает в p1[1] значение f00 / (f00 - f01)
174       Записывает в h0 значение p1[1] * (a01 * p0[0] + b1)
175       Если (h0 >= (Real)0)
177         Записывает в p значение p0
179       Иначе
181         Записывает в h1 значение p1[1] * (a11 * p1[1] + b1)
182         Если (h1 <= (Real)0)
184           Вызывает GetMinEdge02(a11, b1, p)
186         Иначе
188           Вызывает GetMinInterior(p0, h0, p1, h1, p)
193 Записывает в TriangleBaryCoords значение TVector<Real>((Real)1 - p[0] - p[1], p[0], p[1])
194 Записывает в ClosestTrianglePoint значение Triangle.V[0] + p[0] * edge0 + p[1] * edge1
195 Возвращает DistanceSquared(Point, ClosestTrianglePoint)
```

<a id="sym-1434677"></a>

## UE::Geometry::TDistPoint3Triangle3::GetMinEdge02

Source/Runtime/GeometryCore/Public/Distance/DistPoint3Triangle3.h, строка 199 · function

```
void UE::Geometry::TDistPoint3Triangle3::GetMinEdge02(Real const & a11,Real const & b1,TVector2<Real> & p) const
```

AST · строки 199–214

```
201 Записывает в p[0] значение (Real)0
202 Если (b1 >= (Real)0)
204   Записывает в p[1] значение (Real)0
206 Иначе
206   Если (a11 + b1 <= (Real)0)
208     Записывает в p[1] значение (Real)1
210   Иначе
212     Записывает в p[1] значение -b1 / a11
```

<a id="sym-1434678"></a>

## UE::Geometry::TDistPoint3Triangle3::GetMinEdge12

Source/Runtime/GeometryCore/Public/Distance/DistPoint3Triangle3.h, строка 216 · function

```
void UE::Geometry::TDistPoint3Triangle3::GetMinEdge12(Real const & a01,Real const & a11,Real const & b1,Real const & f10,Real const & f01,TVector2<Real> & p) const
```

AST · строки 216–238

```
220 Объявляет — Real h0 = a01 + b1 - f10;
221 Если (h0 >= (Real)0)
223   Записывает в p[1] значение (Real)0
225 Иначе
227   Объявляет — Real h1 = a11 + b1 - f01;
228   Если (h1 <= (Real)0)
230     Записывает в p[1] значение (Real)1
232   Иначе
234     Записывает в p[1] значение h0 / (h0 - h1)
237 Записывает в p[0] значение (Real)1 - p[1]
```

<a id="sym-1434679"></a>

## UE::Geometry::TDistPoint3Triangle3::GetMinInterior

Source/Runtime/GeometryCore/Public/Distance/DistPoint3Triangle3.h, строка 240 · function

```
void UE::Geometry::TDistPoint3Triangle3::GetMinInterior(TVector2<Real> const & p0,Real const & h0,TVector2<Real> const & p1,Real const & h1,TVector2<Real> & p) const
```

AST · строки 240–246

```
244 Объявляет — Real z = h0 / (h0 - h1);
245 Записывает в p значение ((Real)1 - z) * p0 + z * p1
```

<a id="sym-1434680"></a>

## UE::Geometry::TDistRay3Segment3::TDistRay3Segment3

Source/Runtime/GeometryCore/Public/Distance/DistRay3Segment3.h, строка 37 · function

```
UE::Geometry::TDistRay3Segment3::TDistRay3Segment3(const TRay<Real> & RayIn,const TSegment3<Real> & SegmentIn)
```

AST · строки 37–41

```
39 Записывает в Ray значение RayIn
40 Записывает в Segment значение SegmentIn
```

<a id="sym-1434681"></a>

## UE::Geometry::TDistRay3Segment3::Get

Source/Runtime/GeometryCore/Public/Distance/DistRay3Segment3.h, строка 43 · function

```
Real UE::Geometry::TDistRay3Segment3::Get()
```

AST · строки 43–46

```
45 Возвращает (Real)sqrt(ComputeResult())
```

<a id="sym-1434682"></a>

## UE::Geometry::TDistRay3Segment3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistRay3Segment3.h, строка 47 · function

```
Real UE::Geometry::TDistRay3Segment3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ComputeResult()
```

<a id="sym-1434683"></a>

## UE::Geometry::TDistRay3Segment3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistRay3Segment3.h, строка 52 · function

```
Real UE::Geometry::TDistRay3Segment3::ComputeResult()
```

AST · строки 52–219

```
54 Если (DistanceSquared >= 0)
56   Возвращает DistanceSquared
58 Объявляет — FVector3d diff = Ray.Origin - Segment.Center;
59 Объявляет — double a01 = -Ray.Direction.Dot(Segment.Direction);
60 Объявляет — double b0 = diff.Dot(Ray.Direction);
61 Объявляет — double b1 = -diff.Dot(Segment.Direction);
62 Объявляет — double c = diff.SquaredLength();
63 Объявляет — double det = TMathUtil<Real>::Abs(1 - a01 * a01);
64 Объявляет — double s0, s1, sqrDist, extDet;
66 Если (det >= TMathUtil<Real>::ZeroTolerance )
69   Записывает в s0 значение a01 * b1 - b0
70   Записывает в s1 значение a01 * b0 - b1
71   Записывает в extDet значение Segment.Extent * det
73   Если (s0 >= 0)
75     Если (s1 >= -extDet)
77       Если (s1 <= extDet)
80         Объявляет — double invDet = (1) / det;
81         Обновляет s0 операцией *= с invDet
82         Обновляет s1 операцией *= с invDet
83         Записывает в sqrDist значение s0 * (s0 + a01 * s1 + (2) * b0) + s1 * (a01 * s0 + s1 + (2) * b1) + c
86       Иначе
88         Записывает в s1 значение Segment.Extent
89         Записывает в s0 значение -(a01 * s1 + b0)
90         Если (s0 > 0)
92           Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
94         Иначе
96           Записывает в s0 значение 0
97           Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
101     Иначе
103       Записывает в s1 значение -Segment.Extent
104       Записывает в s0 значение -(a01 * s1 + b0)
105       Если (s0 > 0)
107         Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
109       Иначе
111         Записывает в s0 значение 0
112         Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
116   Иначе
118     Если (s1 <= -extDet)
120       Записывает в s0 значение -(-a01 * Segment.Extent + b0)
121       Если (s0 > 0)
123         Записывает в s1 значение -Segment.Extent
124         Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
126       Иначе
128         Записывает в s0 значение 0
129         Записывает в s1 значение -b1
130         Если (s1 < -Segment.Extent)
132           Записывает в s1 значение -Segment.Extent
134         Иначе
134           Если (s1 > Segment.Extent)
136             Записывает в s1 значение Segment.Extent
138         Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
141     Иначе
141       Если (s1 <= extDet)
143         Записывает в s0 значение 0
144         Записывает в s1 значение -b1
145         Если (s1 < -Segment.Extent)
147           Записывает в s1 значение -Segment.Extent
149         Иначе
149           Если (s1 > Segment.Extent)
151             Записывает в s1 значение Segment.Extent
153         Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
155       Иначе
157         Записывает в s0 значение -(a01 * Segment.Extent + b0)
158         Если (s0 > 0)
160           Записывает в s1 значение Segment.Extent
161           Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
163         Иначе
165           Записывает в s0 значение 0
166           Записывает в s1 значение -b1
167           Если (s1 < -Segment.Extent)
169             Записывает в s1 значение -Segment.Extent
171           Иначе
171             Если (s1 > Segment.Extent)
173               Записывает в s1 значение Segment.Extent
175           Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
180 Иначе
183   Если (a01 > 0)
186     Записывает в s1 значение -Segment.Extent
188   Иначе
191     Записывает в s1 значение Segment.Extent
194   Записывает в s0 значение -(a01 * s1 + b0)
195   Если (s0 > 0)
197     Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
199   Иначе
201     Записывает в s0 значение 0
202     Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
206 Записывает в RayClosestPoint значение Ray.Origin + s0 * Ray.Direction
207 Записывает в SegmentClosestPoint значение Segment.Center + s1 * Segment.Direction
208 Записывает в RayParameter значение s0
209 Записывает в SegmentParameter значение s1
212 Если (sqrDist < (Real)0)
214   Записывает в sqrDist значение (Real)0
216 Записывает в DistanceSquared значение sqrDist
218 Возвращает sqrDist
```

<a id="sym-1434684"></a>

## UE::Geometry::TDistRay3Segment3::SquaredDistance

Source/Runtime/GeometryCore/Public/Distance/DistRay3Segment3.h, строка 225 · function

```
double UE::Geometry::TDistRay3Segment3::SquaredDistance(const TRay<Real> & Ray,const TSegment3<Real> & Segment,Real & RayParam,Real & SegParam)
```

AST · строки 225–384

```
228 Объявляет — TVector<Real> diff = Ray.Origin - Segment.Center;
229 Объявляет — double a01 = -Ray.Direction.Dot(Segment.Direction);
230 Объявляет — double b0 = diff.Dot(Ray.Direction);
231 Объявляет — double b1 = -diff.Dot(Segment.Direction);
232 Объявляет — double c = diff.SquaredLength();
233 Объявляет — double det = TMathUtil<Real>::Abs(1 - a01 * a01);
234 Объявляет — double s0, s1, sqrDist, extDet;
236 Если (det >= TMathUtil<Real>::ZeroTolerance)
239   Записывает в s0 значение a01 * b1 - b0
240   Записывает в s1 значение a01 * b0 - b1
241   Записывает в extDet значение Segment.Extent * det
243   Если (s0 >= 0)
245     Если (s1 >= -extDet)
247       Если (s1 <= extDet)
250         Объявляет — double invDet = (1) / det;
251         Обновляет s0 операцией *= с invDet
252         Обновляет s1 операцией *= с invDet
253         Записывает в sqrDist значение s0 * (s0 + a01 * s1 + (2) * b0) + s1 * (a01 * s0 + s1 + (2) * b1) + c
256       Иначе
258         Записывает в s1 значение Segment.Extent
259         Записывает в s0 значение -(a01 * s1 + b0)
260         Если (s0 > 0)
262           Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
264         Иначе
266           Записывает в s0 значение 0
267           Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
271     Иначе
273       Записывает в s1 значение -Segment.Extent
274       Записывает в s0 значение -(a01 * s1 + b0)
275       Если (s0 > 0)
277         Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
279       Иначе
281         Записывает в s0 значение 0
282         Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
286   Иначе
288     Если (s1 <= -extDet)
290       Записывает в s0 значение -(-a01 * Segment.Extent + b0)
291       Если (s0 > 0)
293         Записывает в s1 значение -Segment.Extent
294         Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
296       Иначе
298         Записывает в s0 значение 0
299         Записывает в s1 значение -b1
300         Если (s1 < -Segment.Extent)
302           Записывает в s1 значение -Segment.Extent
304         Иначе
304           Если (s1 > Segment.Extent)
306             Записывает в s1 значение Segment.Extent
308         Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
311     Иначе
311       Если (s1 <= extDet)
313         Записывает в s0 значение 0
314         Записывает в s1 значение -b1
315         Если (s1 < -Segment.Extent)
317           Записывает в s1 значение -Segment.Extent
319         Иначе
319           Если (s1 > Segment.Extent)
321             Записывает в s1 значение Segment.Extent
323         Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
325       Иначе
327         Записывает в s0 значение -(a01 * Segment.Extent + b0)
328         Если (s0 > 0)
330           Записывает в s1 значение Segment.Extent
331           Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
333         Иначе
335           Записывает в s0 значение 0
336           Записывает в s1 значение -b1
337           Если (s1 < -Segment.Extent)
339             Записывает в s1 значение -Segment.Extent
341           Иначе
341             Если (s1 > Segment.Extent)
343               Записывает в s1 значение Segment.Extent
345           Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
350 Иначе
352   Если (a01 > 0)
355     Записывает в s1 значение -Segment.Extent
357   Иначе
360     Записывает в s1 значение Segment.Extent
363   Записывает в s0 значение -(a01 * s1 + b0)
364   Если (s0 > 0)
366     Записывает в sqrDist значение -s0 * s0 + s1 * (s1 + (2) * b1) + c
368   Иначе
370     Записывает в s0 значение 0
371     Записывает в sqrDist значение s1 * (s1 + (2) * b1) + c
375 Записывает в RayParam значение s0
376 Записывает в SegParam значение s1
379 Если (sqrDist < 0)
381   Записывает в sqrDist значение 0
383 Возвращает sqrDist
```

<a id="sym-1434685"></a>

## UE::Geometry::TDistSegment2AxisAlignedBox2::TDistSegment2AxisAlignedBox2

Source/Runtime/GeometryCore/Public/Distance/DistSegment2AxisAlignedBox2.h, строка 35 · function

```
UE::Geometry::TDistSegment2AxisAlignedBox2::TDistSegment2AxisAlignedBox2(const TSegment2<Real> & SegmentIn,const TBox2<Real> & AxisAlignedBoxIn)
```

AST · строки 35–37

```
35 Инициализирует — : Segment(SegmentIn), AxisAlignedBox(AxisAlignedBoxIn)
36 Пустое тело функции.
```

<a id="sym-1434686"></a>

## UE::Geometry::TDistSegment2AxisAlignedBox2::Get

Source/Runtime/GeometryCore/Public/Distance/DistSegment2AxisAlignedBox2.h, строка 39 · function

```
Real UE::Geometry::TDistSegment2AxisAlignedBox2::Get()
```

AST · строки 39–42

```
41 Возвращает TMathUtil<Real>::Sqrt(ComputeResult())
```

<a id="sym-1434687"></a>

## UE::Geometry::TDistSegment2AxisAlignedBox2::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistSegment2AxisAlignedBox2.h, строка 43 · function

```
Real UE::Geometry::TDistSegment2AxisAlignedBox2::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ComputeResult()
```

<a id="sym-1434688"></a>

## UE::Geometry::TDistSegment2AxisAlignedBox2::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistSegment2AxisAlignedBox2.h, строка 48 · function

```
Real UE::Geometry::TDistSegment2AxisAlignedBox2::ComputeResult()
```

AST · строки 48–81

```
50 Если (DistanceSquared >= 0)
52   Возвращает DistanceSquared
55 Объявляет — TLine2<Real> line(Segment.Center, Segment.Direction);
56 Объявляет — TDistLine2AxisAlignedBox2<Real> queryLB(line, AxisAlignedBox);
57 Объявляет — Real sqrDist = queryLB.GetSquared();
58 Записывает в SegmentParameter значение queryLB.LineParameter
60 Если (SegmentParameter >= -Segment.Extent)
61   Если (SegmentParameter <= Segment.Extent)
62     Записывает в SegmentClosest значение queryLB.LineClosest
63     Записывает в BoxClosest значение queryLB.BoxClosest
65   Иначе
66     Записывает в SegmentClosest значение Segment.EndPoint()
67     Записывает в BoxClosest значение AxisAlignedBox.GetClosestPointTo(SegmentClosest)
68     Записывает в sqrDist значение (SegmentClosest - BoxClosest).SquaredLength()
69     Записывает в SegmentParameter значение Segment.Extent
72 Иначе
73   Записывает в SegmentClosest значение Segment.StartPoint()
74   Записывает в BoxClosest значение AxisAlignedBox.GetClosestPointTo(SegmentClosest)
75   Записывает в sqrDist значение (SegmentClosest - BoxClosest).SquaredLength()
76   Записывает в SegmentParameter значение -Segment.Extent
79 Записывает в DistanceSquared значение sqrDist
80 Возвращает DistanceSquared
```

<a id="sym-1434689"></a>

## UE::Geometry::TDistSegment3Triangle3::TDistSegment3Triangle3

Source/Runtime/GeometryCore/Public/Distance/DistSegment3Triangle3.h, строка 37 · function

```
UE::Geometry::TDistSegment3Triangle3::TDistSegment3Triangle3(const TSegment3<Real> & SegmentIn,const TTriangle3<Real> & TriangleIn)
```

AST · строки 37–39

```
37 Инициализирует — : Segment(SegmentIn), Triangle(TriangleIn)
38 Пустое тело функции.
```

<a id="sym-1434690"></a>

## UE::Geometry::TDistSegment3Triangle3::Get

Source/Runtime/GeometryCore/Public/Distance/DistSegment3Triangle3.h, строка 41 · function

```
Real UE::Geometry::TDistSegment3Triangle3::Get()
```

AST · строки 41–44

```
43 Возвращает TMathUtil<Real>::Sqrt(ComputeResult())
```

<a id="sym-1434691"></a>

## UE::Geometry::TDistSegment3Triangle3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistSegment3Triangle3.h, строка 45 · function

```
Real UE::Geometry::TDistSegment3Triangle3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ComputeResult()
```

<a id="sym-1434692"></a>

## UE::Geometry::TDistSegment3Triangle3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistSegment3Triangle3.h, строка 50 · function

```
Real UE::Geometry::TDistSegment3Triangle3::ComputeResult()
```

AST · строки 50–88

```
52 Если (DistanceSquared >= 0)
54   Возвращает DistanceSquared
57 Объявляет — TLine3<Real> line(Segment.Center, Segment.Direction);
58 Объявляет — TDistLine3Triangle3<Real> queryLT(line, Triangle);
59 Объявляет — double sqrDist = queryLT.GetSquared();
60 Записывает в SegmentParameter значение queryLT.LineParam
62 Если (SegmentParameter >= -Segment.Extent)
63   Если (SegmentParameter <= Segment.Extent)
64     Записывает в SegmentClosest значение queryLT.LineClosest
65     Записывает в TriangleClosest значение queryLT.TriangleClosest
66     Записывает в TriangleBaryCoords значение queryLT.TriangleBaryCoords
68   Иначе
69     Записывает в SegmentClosest значение Segment.EndPoint()
70     Объявляет — TDistPoint3Triangle3<Real> queryPT(SegmentClosest, Triangle);
71     Записывает в sqrDist значение queryPT.GetSquared()
72     Записывает в TriangleClosest значение queryPT.ClosestTrianglePoint
73     Записывает в SegmentParameter значение Segment.Extent
74     Записывает в TriangleBaryCoords значение queryPT.TriangleBaryCoords
77 Иначе
78   Записывает в SegmentClosest значение Segment.StartPoint()
79   Объявляет — TDistPoint3Triangle3<Real> queryPT(SegmentClosest, Triangle);
80   Записывает в sqrDist значение queryPT.GetSquared()
81   Записывает в TriangleClosest значение queryPT.ClosestTrianglePoint
82   Записывает в SegmentParameter значение -Segment.Extent
83   Записывает в TriangleBaryCoords значение queryPT.TriangleBaryCoords
86 Записывает в DistanceSquared значение sqrDist
87 Возвращает DistanceSquared
```

<a id="sym-1434693"></a>

## UE::Geometry::TDistTriangle3Triangle3::TDistTriangle3Triangle3

Source/Runtime/GeometryCore/Public/Distance/DistTriangle3Triangle3.h, строка 35 · function

```
UE::Geometry::TDistTriangle3Triangle3::TDistTriangle3Triangle3()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1434694"></a>

## UE::Geometry::TDistTriangle3Triangle3::TDistTriangle3Triangle3

Source/Runtime/GeometryCore/Public/Distance/DistTriangle3Triangle3.h, строка 38 · function

```
UE::Geometry::TDistTriangle3Triangle3::TDistTriangle3Triangle3(const TTriangle3<Real> & TriangleA,const TTriangle3<Real> & TriangleB)
```

AST · строки 38–42

```
40 Записывает в Triangle[0] значение TriangleA
41 Записывает в Triangle[1] значение TriangleB
```

<a id="sym-1434695"></a>

## UE::Geometry::TDistTriangle3Triangle3::SetTriangle

Source/Runtime/GeometryCore/Public/Distance/DistTriangle3Triangle3.h, строка 44 · function

```
void UE::Geometry::TDistTriangle3Triangle3::SetTriangle(int WhichTriangle,const TTriangle3<Real> & TriangleIn)
```

AST · строки 44–49

```
46 Вызывает check(WhichTriangle >= 0 && WhichTriangle < 2)
47 Записывает в Triangle[WhichTriangle] значение TriangleIn
48 Записывает в DistanceSquared значение -1.0
```

<a id="sym-1434696"></a>

## UE::Geometry::TDistTriangle3Triangle3::Get

Source/Runtime/GeometryCore/Public/Distance/DistTriangle3Triangle3.h, строка 51 · function

```
Real UE::Geometry::TDistTriangle3Triangle3::Get()
```

AST · строки 51–54

```
53 Возвращает TMathUtil<Real>::Sqrt(ComputeResult())
```

<a id="sym-1434697"></a>

## UE::Geometry::TDistTriangle3Triangle3::GetSquared

Source/Runtime/GeometryCore/Public/Distance/DistTriangle3Triangle3.h, строка 55 · function

```
Real UE::Geometry::TDistTriangle3Triangle3::GetSquared()
```

Возвращает результат ComputeResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает ComputeResult()
```

<a id="sym-1434698"></a>

## UE::Geometry::TDistTriangle3Triangle3::ComputeResult

Source/Runtime/GeometryCore/Public/Distance/DistTriangle3Triangle3.h, строка 60 · function

```
Real UE::Geometry::TDistTriangle3Triangle3::ComputeResult()
```

AST · строки 60–128

```
62 Если (DistanceSquared >= 0)
64   Возвращает DistanceSquared
69 Объявляет — Real sqrDist = TMathUtil<Real>::MaxReal, sqrDistTmp;
70 Объявляет — Real ratio;
71 Объявляет — int i0, i1;
72 Цикл — for (i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
74   Объявляет — TSegment3<Real> edge(Triangle[0].V[i0], Triangle[0].V[i1]);
76   Объявляет — TDistSegment3Triangle3<Real> queryST(edge, Triangle[1]);
77   Записывает в sqrDistTmp значение queryST.GetSquared()
78   Если (sqrDistTmp < sqrDist)
80     Записывает в TriangleClosest[0] значение queryST.SegmentClosest
81     Записывает в TriangleClosest[1] значение queryST.TriangleClosest
82     Записывает в sqrDist значение sqrDistTmp
84     Записывает в ratio значение queryST.SegmentParameter / edge.Extent
85     Записывает в TriangleBaryCoords[0][i0] значение (0.5) * (1 - ratio)
86     Записывает в TriangleBaryCoords[0][i1] значение 1 - TriangleBaryCoords[0][i0]
87     Записывает в TriangleBaryCoords[0][3 - i0 - i1] значение 0
88     Записывает в TriangleBaryCoords[1] значение queryST.TriangleBaryCoords
90     Если (sqrDist <= TMathUtil<Real>::ZeroTolerance)
92       Записывает в DistanceSquared значение 0
93       Возвращает 0
99 Цикл — for (i0 = 2, i1 = 0; i1 < 3; i0 = i1++)
101   Объявляет — TSegment3<Real> edge(Triangle[1].V[i0], Triangle[1].V[i1]);
103   Объявляет — TDistSegment3Triangle3<Real> queryST(edge, Triangle[0]);
104   Записывает в sqrDistTmp значение queryST.GetSquared()
105   Если (sqrDistTmp < sqrDist)
107     Записывает в TriangleClosest[0] значение queryST.SegmentClosest
108     Записывает в TriangleClosest[1] значение queryST.TriangleClosest
109     Записывает в sqrDist значение sqrDistTmp
111     Записывает в ratio значение queryST.SegmentParameter / edge.Extent
112     Записывает в TriangleBaryCoords[1][i0] значение (0.5) * (1 - ratio)
113     Записывает в TriangleBaryCoords[1][i1] значение 1 - TriangleBaryCoords[1][i0]
114     Записывает в TriangleBaryCoords[1][3 - i0 - i1] значение 0
115     Записывает в TriangleBaryCoords[0] значение queryST.TriangleBaryCoords
117     Если (sqrDist <= TMathUtil<Real>::ZeroTolerance)
119       Записывает в DistanceSquared значение 0
120       Возвращает 0
126 Записывает в DistanceSquared значение sqrDist
127 Возвращает DistanceSquared
```

<a id="sym-1434699"></a>

## UE::Geometry::FColliderMesh::FBuildOptions::FBuildOptions

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 47 · function

```
UE::Geometry::FColliderMesh::FBuildOptions::FBuildOptions()
```

AST · строки 47–52

```
49 Записывает в bBuildAABBTree значение true
50 Записывает в bBuildVertexMap значение false
51 Записывает в bBuildTriangleMap значение false
```

<a id="sym-1434700"></a>

## UE::Geometry::FColliderMesh::FColliderMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 63 · prototype

```
UE::Geometry::FColliderMesh::FColliderMesh()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432768)

<a id="sym-1434701"></a>

## UE::Geometry::FColliderMesh::FColliderMesh

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 64 · prototype

```
UE::Geometry::FColliderMesh::FColliderMesh(const FDynamicMesh3 & SourceMesh,const FBuildOptions & BuildOptions=FBuildOptions ())
```

[Разбор связанной реализации](symbols-1433.md#sym-1432767)

<a id="sym-1434702"></a>

## UE::Geometry::FColliderMesh::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 66 · prototype

```
void UE::Geometry::FColliderMesh::Initialize(const FDynamicMesh3 & SourceMesh,const FBuildOptions & BuildOptions=FBuildOptions ())
```

[Разбор связанной реализации](symbols-1433.md#sym-1432770)

<a id="sym-1434703"></a>

## UE::Geometry::FColliderMesh::Reset

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 68 · prototype

```
void UE::Geometry::FColliderMesh::Reset(EAllowShrinking AllowShrinking)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432769)

<a id="sym-1434704"></a>

## UE::Geometry::FColliderMesh::IsTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 71 · function

```
bool UE::Geometry::FColliderMesh::IsTriangle(int32 TriangleID) const
```

AST · строки 71–71

```
71 Возвращает TriangleID >= 0 && TriangleID < Triangles.Num()
```

<a id="sym-1434705"></a>

## UE::Geometry::FColliderMesh::IsVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 72 · function

```
bool UE::Geometry::FColliderMesh::IsVertex(int32 VertexID) const
```

AST · строки 72–72

```
72 Возвращает VertexID >= 0 && VertexID < Vertices.Num()
```

<a id="sym-1434706"></a>

## UE::Geometry::FColliderMesh::MaxTriangleID

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 73 · function

```
int32 UE::Geometry::FColliderMesh::MaxTriangleID() const
```

Возвращает результат Triangles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает Triangles.Num()
```

<a id="sym-1434707"></a>

## UE::Geometry::FColliderMesh::MaxVertexID

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 74 · function

```
int32 UE::Geometry::FColliderMesh::MaxVertexID() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Vertices.Num()
```

<a id="sym-1434708"></a>

## UE::Geometry::FColliderMesh::TriangleCount

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 75 · function

```
int32 UE::Geometry::FColliderMesh::TriangleCount() const
```

Возвращает результат Triangles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает Triangles.Num()
```

<a id="sym-1434709"></a>

## UE::Geometry::FColliderMesh::VertexCount

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 76 · function

```
int32 UE::Geometry::FColliderMesh::VertexCount() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает Vertices.Num()
```

<a id="sym-1434710"></a>

## UE::Geometry::FColliderMesh::GetChangeStamp

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 77 · function

```
uint64 UE::Geometry::FColliderMesh::GetChangeStamp() const
```

AST · строки 77–77

```
77 Возвращает 0
```

<a id="sym-1434711"></a>

## UE::Geometry::FColliderMesh::GetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 78 · function

```
FIndex3i UE::Geometry::FColliderMesh::GetTriangle(int32 TriangleID) const
```

Возвращает результат индексирования Triangles значением TriangleID. Проверка допустимости индекса внутри оператора [] зависит от типа Triangles.

AST · строки 78–78

```
78 Возвращает Triangles[TriangleID]
```

<a id="sym-1434712"></a>

## UE::Geometry::FColliderMesh::GetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 79 · function

```
FVector3d UE::Geometry::FColliderMesh::GetVertex(int32 VertexID) const
```

Возвращает результат индексирования Vertices значением VertexID. Проверка допустимости индекса внутри оператора [] зависит от типа Vertices.

AST · строки 79–79

```
79 Возвращает Vertices[VertexID]
```

<a id="sym-1434713"></a>

## UE::Geometry::FColliderMesh::GetTriVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 81 · function

```
void UE::Geometry::FColliderMesh::GetTriVertices(int32 TriangleID,FVector3d & V0,FVector3d & V1,FVector3d & V2) const
```

AST · строки 81–87

```
83 Объявляет — FIndex3i Tri = Triangles[TriangleID];
84 Записывает в V0 значение Vertices[Tri.A]
85 Записывает в V1 значение Vertices[Tri.B]
86 Записывает в V2 значение Vertices[Tri.C]
```

<a id="sym-1434714"></a>

## UE::Geometry::FColliderMesh::GetTriNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 89 · function

```
FVector3d UE::Geometry::FColliderMesh::GetTriNormal(int32 TriangleID) const
```

AST · строки 89–93

```
91 Объявляет — FIndex3i Tri = Triangles[TriangleID];
92 Возвращает VectorUtil::Normal(Vertices[Tri.A], Vertices[Tri.B], Vertices[Tri.C])
```

<a id="sym-1434715"></a>

## UE::Geometry::FColliderMesh::SourceWasCompactV

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 95 · function

```
bool UE::Geometry::FColliderMesh::SourceWasCompactV() const
```

AST · строки 95–95

```
95 Возвращает bSourceWasCompactV
```

<a id="sym-1434716"></a>

## UE::Geometry::FColliderMesh::HasVertexIDMap

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 96 · function

```
bool UE::Geometry::FColliderMesh::HasVertexIDMap() const
```

AST · строки 96–96

```
96 Возвращает SourceVertexIDs.Num() > 0 && SourceVertexIDs.Num() == Vertices.Num()
```

<a id="sym-1434717"></a>

## UE::Geometry::FColliderMesh::GetSourceVertexID

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 97 · prototype

```
int32 UE::Geometry::FColliderMesh::GetSourceVertexID(int32 VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432774)

<a id="sym-1434718"></a>

## UE::Geometry::FColliderMesh::SourceWasCompactT

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 98 · function

```
bool UE::Geometry::FColliderMesh::SourceWasCompactT() const
```

AST · строки 98–98

```
98 Возвращает bSourceWasCompactT
```

<a id="sym-1434719"></a>

## UE::Geometry::FColliderMesh::HasTriangleIDMap

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 99 · function

```
bool UE::Geometry::FColliderMesh::HasTriangleIDMap() const
```

AST · строки 99–99

```
99 Возвращает SourceTriangleIDs.Num() > 0 && SourceTriangleIDs.Num() == Triangles.Num()
```

<a id="sym-1434720"></a>

## UE::Geometry::FColliderMesh::GetSourceTriangleID

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 100 · prototype

```
int32 UE::Geometry::FColliderMesh::GetSourceTriangleID(int32 TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432775)

<a id="sym-1434721"></a>

## UE::Geometry::FColliderMesh::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 108 · prototype

```
bool UE::Geometry::FColliderMesh::FindNearestHitTriangle(const FRay3d & Ray,double & RayParameterOut,int & HitTriangleIDOut,FVector3d & BaryCoordsOut,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432772)

Комментарий исходника

```
@param HitTriangleIDOut TriangleID on collider mesh - use GetSourceTriangleID() to map back to source mesh
@return true if a triangle was hit and Out parameters are initialized
```

<a id="sym-1434722"></a>

## UE::Geometry::FColliderMesh::FindNearestTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 116 · prototype

```
int UE::Geometry::FColliderMesh::FindNearestTriangle(const FVector3d & Point,double & NearestDistSqrOut,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432773)

Комментарий исходника

```
Find the TriangleID closest to P on the collider mesh, and distance to it, within distance MaxDist, or return InvalidID.
Use GetSourceTriangleID() to map the TriangleID back to the source mesh.
Use MeshQueries.TriangleDistance() to get more information.
```

<a id="sym-1434723"></a>

## UE::Geometry::FColliderMesh::GetRawAABBTreeUnsafe

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 123 · prototype

```
TMeshAABBTree3<FColliderMesh> * UE::Geometry::FColliderMesh::GetRawAABBTreeUnsafe()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432771)

Комментарий исходника

```
Direct access to the AABBTree pointer inside the ColliderMesh. 
@warning this function should be avoided if possible, and may be removed in the future.
```

<a id="sym-1434724"></a>

## UE::Geometry::FColliderMeshProjectionTarget::FColliderMeshProjectionTarget

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 152 · function

```
UE::Geometry::FColliderMeshProjectionTarget::FColliderMeshProjectionTarget()
```

Выполняет присваивание ColliderMesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в ColliderMesh значение nullptr
```

<a id="sym-1434725"></a>

## UE::Geometry::FColliderMeshProjectionTarget::FColliderMeshProjectionTarget

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 157 · function

```
UE::Geometry::FColliderMeshProjectionTarget::FColliderMeshProjectionTarget(FColliderMesh * ColliderMeshIn)
```

AST · строки 157–161

```
159 Вызывает check(ColliderMeshIn)
160 Записывает в ColliderMesh значение ColliderMeshIn
```

<a id="sym-1434726"></a>

## UE::Geometry::FColliderMeshProjectionTarget::~FColliderMeshProjectionTarget

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 163 · prototype

```
UE::Geometry::FColliderMeshProjectionTarget::~FColliderMeshProjectionTarget()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434727"></a>

## UE::Geometry::FColliderMeshProjectionTarget::Project

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 165 · prototype

```
FVector3d UE::Geometry::FColliderMeshProjectionTarget::Project(const FVector3d & Point,int Identifier=-1)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432776)

<a id="sym-1434728"></a>

## UE::Geometry::FColliderMeshProjectionTarget::Project

Source/Runtime/GeometryCore/Public/DynamicMesh/ColliderMesh.h, строка 166 · prototype

```
FVector3d UE::Geometry::FColliderMeshProjectionTarget::Project(const FVector3d & Point,FVector3d & ProjectNormalOut,int Identifier=-1)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432777)

<a id="sym-1434729"></a>

## UE::Geometry::TDynamicAttributeChangeBase::~TDynamicAttributeChangeBase

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 26 · prototype

```
UE::Geometry::TDynamicAttributeChangeBase::~TDynamicAttributeChangeBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434730"></a>

## UE::Geometry::TDynamicAttributeChangeBase::SaveInitialTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 30 · function

```
void UE::Geometry::TDynamicAttributeChangeBase::SaveInitialTriangle(const TDynamicAttributeBase<ParentType> * Attribute,int TriangleID)
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1434731"></a>

## UE::Geometry::TDynamicAttributeChangeBase::SaveInitialVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 33 · function

```
void UE::Geometry::TDynamicAttributeChangeBase::SaveInitialVertex(const TDynamicAttributeBase<ParentType> * Attribute,int VertexID)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1434732"></a>

## UE::Geometry::TDynamicAttributeChangeBase::StoreAllFinalTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 37 · function

```
void UE::Geometry::TDynamicAttributeChangeBase::StoreAllFinalTriangles(const TDynamicAttributeBase<ParentType> * Attribute,const TArray<int> & TriangleIDs)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1434733"></a>

## UE::Geometry::TDynamicAttributeChangeBase::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 41 · function

```
void UE::Geometry::TDynamicAttributeChangeBase::StoreAllFinalVertices(const TDynamicAttributeBase<ParentType> * Attribute,const TArray<int> & TriangleIDs)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает ensure(false)
```

<a id="sym-1434734"></a>

## UE::Geometry::TDynamicAttributeChangeBase::StoreAllFinalVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 45 · function

```
void UE::Geometry::TDynamicAttributeChangeBase::StoreAllFinalVertices(const TDynamicAttributeBase<ParentType> * Attribute,const TSet<int> & TriangleIDs)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1434735"></a>

## UE::Geometry::TDynamicAttributeChangeBase::Apply

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 49 · function

```
bool UE::Geometry::TDynamicAttributeChangeBase::Apply(TDynamicAttributeBase<ParentType> * Attribute,bool bRevert) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-1434736"></a>

## UE::Geometry::TDynamicAttributeBase::~TDynamicAttributeBase

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 68 · prototype

```
UE::Geometry::TDynamicAttributeBase::~TDynamicAttributeBase()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434737"></a>

## UE::Geometry::TDynamicAttributeBase::GetName

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 73 · function

```
FName UE::Geometry::TDynamicAttributeBase::GetName() const
```

AST · строки 73–73

```
73 Возвращает Name
```

<a id="sym-1434738"></a>

## UE::Geometry::TDynamicAttributeBase::SetName

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 76 · function

```
void UE::Geometry::TDynamicAttributeBase::SetName(FName NameIn)
```

Выполняет присваивание Name из NameIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в Name значение NameIn
```

<a id="sym-1434739"></a>

## UE::Geometry::TDynamicAttributeBase::MakeCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 89 · prototype

```
TDynamicAttributeBase * UE::Geometry::TDynamicAttributeBase::MakeCopy(ParentType * ParentIn) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434740"></a>

## UE::Geometry::TDynamicAttributeBase::MakeNew

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 91 · prototype

```
TDynamicAttributeBase * UE::Geometry::TDynamicAttributeBase::MakeNew(ParentType * ParentIn) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434741"></a>

## UE::Geometry::TDynamicAttributeBase::MakeCompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 96 · function

```
TDynamicAttributeBase * UE::Geometry::TDynamicAttributeBase::MakeCompactCopy(const FCompactMaps & CompactMaps,ParentType * ParentIn) const
```

AST · строки 96–101

```
98 Объявляет — TDynamicAttributeBase* Copy = MakeCopy(ParentIn);
99 Вызывает Copy->CompactInPlace(CompactMaps)
100 Возвращает Copy
```

<a id="sym-1434742"></a>

## UE::Geometry::TDynamicAttributeBase::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 104 · prototype

```
void UE::Geometry::TDynamicAttributeBase::CompactInPlace(const FCompactMaps & CompactMaps)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434743"></a>

## UE::Geometry::TDynamicAttributeBase::Reparent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 107 · prototype

```
void UE::Geometry::TDynamicAttributeBase::Reparent(ParentType * NewParent)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434744"></a>

## UE::Geometry::TDynamicAttributeBase::CopyThroughMapping

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 115 · prototype

```
bool UE::Geometry::TDynamicAttributeBase::CopyThroughMapping(const TDynamicAttributeBase * Source,const FMeshIndexMappings & Mapping)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434745"></a>

## UE::Geometry::TDynamicAttributeBase::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 121 · prototype

```
bool UE::Geometry::TDynamicAttributeBase::Append(const TDynamicAttributeBase & Source,const FDynamicMesh3::FAppendInfo & AppendInfo)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434746"></a>

## UE::Geometry::TDynamicAttributeBase::AppendDefaulted

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 126 · prototype

```
void UE::Geometry::TDynamicAttributeBase::AppendDefaulted(const FDynamicMesh3::FAppendInfo & AppendInfo)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434747"></a>

## UE::Geometry::TDynamicAttributeBase::CopyOut

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 129 · prototype

```
bool UE::Geometry::TDynamicAttributeBase::CopyOut(int RawID,void * Buffer,int BufferSize) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434748"></a>

## UE::Geometry::TDynamicAttributeBase::CopyIn

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 132 · prototype

```
bool UE::Geometry::TDynamicAttributeBase::CopyIn(int RawID,void * Buffer,int BufferSize)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434749"></a>

## UE::Geometry::TDynamicAttributeBase::OnNewVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 134 · function

```
void UE::Geometry::TDynamicAttributeBase::OnNewVertex(int VertexID,bool bInserted)
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-1434750"></a>

## UE::Geometry::TDynamicAttributeBase::OnRemoveVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 138 · function

```
void UE::Geometry::TDynamicAttributeBase::OnRemoveVertex(int VertexID)
```

AST · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-1434751"></a>

## UE::Geometry::TDynamicAttributeBase::OnNewTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 142 · function

```
void UE::Geometry::TDynamicAttributeBase::OnNewTriangle(int TriangleID,bool bInserted)
```

AST · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-1434752"></a>

## UE::Geometry::TDynamicAttributeBase::OnRemoveTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 146 · function

```
void UE::Geometry::TDynamicAttributeBase::OnRemoveTriangle(int TriangleID)
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1434753"></a>

## UE::Geometry::TDynamicAttributeBase::OnReverseTriOrientation

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 150 · function

```
void UE::Geometry::TDynamicAttributeBase::OnReverseTriOrientation(int TriangleID)
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-1434754"></a>

## UE::Geometry::TDynamicAttributeBase::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 160 · function

```
bool UE::Geometry::TDynamicAttributeBase::CheckValidity(bool bAllowNonmanifold,EValidityCheckFailMode FailMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–164

```
163 Возвращает true
```

<a id="sym-1434755"></a>

## UE::Geometry::TDynamicAttributeBase::NewBlankChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 167 · prototype

```
TUniquePtr<TDynamicAttributeChangeBase<ParentType>> UE::Geometry::TDynamicAttributeBase::NewBlankChange() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1434756"></a>

## UE::Geometry::TDynamicAttributeBase::OnSplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 172 · function

```
void UE::Geometry::TDynamicAttributeBase::OnSplitEdge(const DynamicMeshInfo::FEdgeSplitInfo & SplitInfo)
```

AST · строки 172–174

```
173 Пустое тело функции.
```

<a id="sym-1434757"></a>

## UE::Geometry::TDynamicAttributeBase::OnFlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 177 · function

```
void UE::Geometry::TDynamicAttributeBase::OnFlipEdge(const DynamicMeshInfo::FEdgeFlipInfo & FlipInfo)
```

AST · строки 177–179

```
178 Пустое тело функции.
```

<a id="sym-1434758"></a>

## UE::Geometry::TDynamicAttributeBase::OnCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 182 · function

```
void UE::Geometry::TDynamicAttributeBase::OnCollapseEdge(const DynamicMeshInfo::FEdgeCollapseInfo & CollapseInfo)
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-1434759"></a>

## UE::Geometry::TDynamicAttributeBase::OnPokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 187 · function

```
void UE::Geometry::TDynamicAttributeBase::OnPokeTriangle(const DynamicMeshInfo::FPokeTriangleInfo & PokeInfo)
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-1434760"></a>

## UE::Geometry::TDynamicAttributeBase::OnMergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 192 · function

```
void UE::Geometry::TDynamicAttributeBase::OnMergeEdges(const DynamicMeshInfo::FMergeEdgesInfo & MergeInfo)
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-1434761"></a>

## UE::Geometry::TDynamicAttributeBase::OnMergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 200 · function

```
void UE::Geometry::TDynamicAttributeBase::OnMergeVertices(const DynamicMeshInfo::FMergeVerticesInfo & MergeInfo)
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-1434762"></a>

## UE::Geometry::TDynamicAttributeBase::OnSplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 205 · function

```
void UE::Geometry::TDynamicAttributeBase::OnSplitVertex(const DynamicMeshInfo::FVertexSplitInfo & SplitInfo,const TArrayView<const int> & TrianglesToUpdate)
```

AST · строки 205–207

```
206 Пустое тело функции.
```

<a id="sym-1434763"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 216 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,TDynamicAttributeBase<ParentType> & Attr)
```

Границы Ctags · строки 216–220

```
218 Вызывает Attr.Serialize(Ar)
219 Возвращает Ar
```

<a id="sym-1434764"></a>

## UE::Geometry::TDynamicAttributeBase::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 227 · function

```
void UE::Geometry::TDynamicAttributeBase::Serialize(FArchive & Ar)
```

AST · строки 227–235

```
229 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
230 Если (!Ar.IsLoading() || Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::DynamicMeshAttributesWeightMapsAndNames)
232   Объявляет — FNameAsStringProxyArchive ProxyArchive(Ar);
233   Операция — ProxyArchive << Name
```

<a id="sym-1434765"></a>

## UE::Geometry::TDynamicAttributeBase::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 237 · function

```
SIZE_T UE::Geometry::TDynamicAttributeBase::GetByteCount() const
```

AST · строки 237–237

```
237 Возвращает 0
```

<a id="sym-1434766"></a>

## UE::Geometry::TDynamicAttributeBase::CopyParentClassData

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 245 · function

```
void UE::Geometry::TDynamicAttributeBase::CopyParentClassData(const TDynamicAttributeBase<ParentType> & Other)
```

Выполняет присваивание Name из Other.Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в Name значение Other.Name
```

<a id="sym-1434767"></a>

## UE::Geometry::TDynamicAttributeSetBase::RegisterExternalAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 268 · function

```
void UE::Geometry::TDynamicAttributeSetBase::RegisterExternalAttribute(TDynamicAttributeBase<ParentType> * Attribute)
```

Передаёт управление RegisteredAttributes.Add с аргументами Attribute. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает RegisteredAttributes.Add(Attribute)
```

<a id="sym-1434768"></a>

## UE::Geometry::TDynamicAttributeSetBase::UnregisterExternalAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 273 · function

```
void UE::Geometry::TDynamicAttributeSetBase::UnregisterExternalAttribute(TDynamicAttributeBase<ParentType> * Attribute)
```

Передаёт управление RegisteredAttributes.Remove с аргументами Attribute. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает RegisteredAttributes.Remove(Attribute)
```

<a id="sym-1434769"></a>

## UE::Geometry::TDynamicAttributeSetBase::ResetRegisteredAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 278 · function

```
void UE::Geometry::TDynamicAttributeSetBase::ResetRegisteredAttributes()
```

Передаёт управление RegisteredAttributes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает RegisteredAttributes.Reset()
```

<a id="sym-1434770"></a>

## UE::Geometry::TDynamicAttributeSetBase::~TDynamicAttributeSetBase

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 284 · prototype

```
UE::Geometry::TDynamicAttributeSetBase::~TDynamicAttributeSetBase()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434771"></a>

## UE::Geometry::TDynamicAttributeSetBase::NumRegisteredAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 286 · function

```
int UE::Geometry::TDynamicAttributeSetBase::NumRegisteredAttributes() const
```

Возвращает результат RegisteredAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает RegisteredAttributes.Num()
```

<a id="sym-1434772"></a>

## UE::Geometry::TDynamicAttributeSetBase::GetRegisteredAttribute

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 291 · function

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicAttributeSetBase::GetRegisteredAttribute(int Idx) const
```

Возвращает результат индексирования RegisteredAttributes значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа RegisteredAttributes.

AST · строки 291–294

```
293 Возвращает RegisteredAttributes[Idx]
```

<a id="sym-1434773"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnNewTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 298 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnNewTriangle(int TriangleID,bool bInserted)
```

AST · строки 298–304

```
300 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
302   Вызывает A->OnNewTriangle(TriangleID, bInserted)
```

<a id="sym-1434774"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnNewVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 305 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnNewVertex(int VertexID,bool bInserted)
```

AST · строки 305–311

```
307 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
309   Вызывает A->OnNewVertex(VertexID, bInserted)
```

<a id="sym-1434775"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnRemoveTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 312 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnRemoveTriangle(int TriangleID)
```

AST · строки 312–318

```
314 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
316   Вызывает A->OnRemoveTriangle(TriangleID)
```

<a id="sym-1434776"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnRemoveVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 319 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnRemoveVertex(int VertexID)
```

AST · строки 319–325

```
321 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
323   Вызывает A->OnRemoveVertex(VertexID)
```

<a id="sym-1434777"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnReverseTriOrientation

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 326 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnReverseTriOrientation(int TriangleID)
```

AST · строки 326–332

```
328 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
330   Вызывает A->OnReverseTriOrientation(TriangleID)
```

<a id="sym-1434778"></a>

## UE::Geometry::TDynamicAttributeSetBase::CheckValidity

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 340 · function

```
bool UE::Geometry::TDynamicAttributeSetBase::CheckValidity(bool bAllowNonmanifold,EValidityCheckFailMode FailMode) const
```

AST · строки 340–348

```
342 Объявляет — bool bValid = true;
343 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
345   Записывает в bValid значение A->CheckValidity(bAllowNonmanifold, FailMode) && bValid
347 Возвращает bValid
```

<a id="sym-1434779"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnSplitEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 354 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnSplitEdge(const DynamicMeshInfo::FEdgeSplitInfo & SplitInfo)
```

AST · строки 354–360

```
356 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
358   Вызывает A->OnSplitEdge(SplitInfo)
```

<a id="sym-1434780"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnFlipEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 361 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnFlipEdge(const DynamicMeshInfo::FEdgeFlipInfo & FlipInfo)
```

AST · строки 361–367

```
363 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
365   Вызывает A->OnFlipEdge(FlipInfo)
```

<a id="sym-1434781"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnCollapseEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 368 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnCollapseEdge(const DynamicMeshInfo::FEdgeCollapseInfo & CollapseInfo)
```

AST · строки 368–374

```
370 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
372   Вызывает A->OnCollapseEdge(CollapseInfo)
```

<a id="sym-1434782"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnPokeTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 375 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnPokeTriangle(const DynamicMeshInfo::FPokeTriangleInfo & PokeInfo)
```

AST · строки 375–381

```
377 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
379   Вызывает A->OnPokeTriangle(PokeInfo)
```

<a id="sym-1434783"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnMergeEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 382 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnMergeEdges(const DynamicMeshInfo::FMergeEdgesInfo & MergeInfo)
```

AST · строки 382–388

```
384 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
386   Вызывает A->OnMergeEdges(MergeInfo)
```

<a id="sym-1434784"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnMergeVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 389 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnMergeVertices(const DynamicMeshInfo::FMergeVerticesInfo & MergeInfo)
```

AST · строки 389–408

```
391 Если (!ensureMsgf(!MergeInfo.EdgeCollapseInfo.IsSet(), TEXT("Vertex merge that resolves as edge collapse " "is expected to have called OnCollapseEdge, not OnMergeVertices.")))
394   Вызывает OnCollapseEdge(MergeInfo.EdgeCollapseInfo.GetValue())
395   Завершает вызов без значения
397 Если (!ensureMsgf(!MergeInfo.MergeEdgesInfo.IsSet(), TEXT("Vertex merge that resolves as edge merge " "is expected to have called OnMergeEdges, not OnMergeVertices.")))
400   Вызывает OnMergeEdges(MergeInfo.MergeEdgesInfo.GetValue())
401   Завершает вызов без значения
404 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
406   Вызывает A->OnMergeVertices(MergeInfo)
```

<a id="sym-1434785"></a>

## UE::Geometry::TDynamicAttributeSetBase::OnSplitVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicAttribute.h, строка 409 · function

```
void UE::Geometry::TDynamicAttributeSetBase::OnSplitVertex(const DynamicMeshInfo::FVertexSplitInfo & SplitInfo,const TArrayView<const int> & TrianglesToUpdate)
```

AST · строки 409–415

```
411 Перебор — for (TDynamicAttributeBase<ParentType>* A : RegisteredAttributes)
413   Вызывает A->OnSplitVertex(SplitInfo, TrianglesToUpdate)
```

<a id="sym-1434786"></a>

## UE::Geometry::TDynamicBoneAttributeBase::TDynamicBoneAttributeBase

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 37 · prototype

```
UE::Geometry::TDynamicBoneAttributeBase::TDynamicBoneAttributeBase()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434787"></a>

## UE::Geometry::TDynamicBoneAttributeBase::TDynamicBoneAttributeBase

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 40 · prototype

```
UE::Geometry::TDynamicBoneAttributeBase::TDynamicBoneAttributeBase(ParentType * ParentIn,const int InNumBones=0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432779)

Комментарий исходника

```
Create an attribute for the given parent and set the number of unintialized values.
```

<a id="sym-1434788"></a>

## UE::Geometry::TDynamicBoneAttributeBase::TDynamicBoneAttributeBase

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 43 · prototype

```
UE::Geometry::TDynamicBoneAttributeBase::TDynamicBoneAttributeBase(ParentType * ParentIn,const int InNumBones,const AttribValueType & InitialValue)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432780)

Комментарий исходника

```
Create an attribute for the given parent and number of bones and set all values to the InitialValue.
```

<a id="sym-1434789"></a>

## UE::Geometry::TDynamicBoneAttributeBase::~TDynamicBoneAttributeBase

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 45 · prototype

```
UE::Geometry::TDynamicBoneAttributeBase::~TDynamicBoneAttributeBase()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1434790"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Initialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 48 · prototype

```
void UE::Geometry::TDynamicBoneAttributeBase::Initialize(const int32 InNumBones,const AttribValueType & InitialValue)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432781)

Комментарий исходника

```
Resize the array of values to the given max bone number and set all the values to the InitialValue.
```

<a id="sym-1434791"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Resize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 51 · prototype

```
void UE::Geometry::TDynamicBoneAttributeBase::Resize(const int32 InNumBones)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432782)

Комментарий исходника

```
Resize the array of values to the given max bone number.
```

<a id="sym-1434792"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 54 · prototype

```
void UE::Geometry::TDynamicBoneAttributeBase::Copy(const TDynamicBoneAttributeBase<ParentType,AttribValueType> & Copy)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432783)

Комментарий исходника

```
Set this attribute to contain the same arrays as the copy attribute.
```

<a id="sym-1434793"></a>

## UE::Geometry::TDynamicBoneAttributeBase::IsEmpty

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 57 · function

```
bool UE::Geometry::TDynamicBoneAttributeBase::IsEmpty() const
```

Возвращает результат AttribValues.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает AttribValues.IsEmpty()
```

<a id="sym-1434794"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Num

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 63 · function

```
int32 UE::Geometry::TDynamicBoneAttributeBase::Num() const
```

Возвращает результат AttribValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает AttribValues.Num()
```

<a id="sym-1434795"></a>

## UE::Geometry::TDynamicBoneAttributeBase::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 72 · prototype

```
bool UE::Geometry::TDynamicBoneAttributeBase::IsSameAs(const TDynamicBoneAttributeBase<ParentType,AttribValueType> & Other) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432786)

Комментарий исходника

```
@return true, if this attribute is the same as the Other.
@note assumes that the AttribValueType support equality operator. If not, create a template specialization.
```

<a id="sym-1434796"></a>

## UE::Geometry::TDynamicBoneAttributeBase::GetAttribValues

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 74 · function

```
const TArray<AttribValueType> & UE::Geometry::TDynamicBoneAttributeBase::GetAttribValues() const
```

Границы Ctags · строки 74–77

```
76 Возвращает AttribValues
```

<a id="sym-1434797"></a>

## UE::Geometry::TDynamicBoneAttributeBase::SetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 79 · function

```
void UE::Geometry::TDynamicBoneAttributeBase::SetValue(const int32 InBoneID,const AttribValueType & InValue)
```

AST · строки 79–83

```
81 Вызывает checkSlow(InBoneID >= 0 && InBoneID < AttribValues.Num())
82 Записывает в AttribValues[InBoneID] значение InValue
```

<a id="sym-1434798"></a>

## UE::Geometry::TDynamicBoneAttributeBase::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 85 · function

```
const AttribValueType & UE::Geometry::TDynamicBoneAttributeBase::GetValue(const int32 InBoneID) const
```

Границы Ctags с фрагментами · строки 85–89

```
87 Вызывает checkSlow(InBoneID >= 0 && InBoneID < AttribValues.Num())
88 Возвращает AttribValues[InBoneID]
```

<a id="sym-1434799"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 92 · prototype

```
void UE::Geometry::TDynamicBoneAttributeBase::Append(const AttribValueType & InValue)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432787)

Комментарий исходника

```
Add value at the end of the value array.
```

<a id="sym-1434800"></a>

## UE::Geometry::TDynamicBoneAttributeBase::GetByteCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 94 · function

```
SIZE_T UE::Geometry::TDynamicBoneAttributeBase::GetByteCount() const
```

Возвращает результат AttribValues.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает AttribValues.GetAllocatedSize()
```

<a id="sym-1434801"></a>

## UE::Geometry::TDynamicBoneAttributeBase::MakeCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 104 · prototype

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicBoneAttributeBase::MakeCopy(ParentType * ParentIn) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432784)

<a id="sym-1434802"></a>

## UE::Geometry::TDynamicBoneAttributeBase::MakeNew

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 106 · prototype

```
TDynamicAttributeBase<ParentType> * UE::Geometry::TDynamicBoneAttributeBase::MakeNew(ParentType * ParentIn) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432785)

<a id="sym-1434803"></a>

## UE::Geometry::TDynamicBoneAttributeBase::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 108 · function

```
void UE::Geometry::TDynamicBoneAttributeBase::CompactInPlace(const FCompactMaps & CompactMaps)
```

AST · строки 108–111

```
109 Пустое тело функции.
```

<a id="sym-1434804"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Reparent

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 113 · function

```
void UE::Geometry::TDynamicBoneAttributeBase::Reparent(ParentType * NewParent)
```

Выполняет присваивание Parent из NewParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в Parent значение NewParent
```

<a id="sym-1434805"></a>

## UE::Geometry::TDynamicBoneAttributeBase::CopyThroughMapping

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 118 · function

```
bool UE::Geometry::TDynamicBoneAttributeBase::CopyThroughMapping(const TDynamicAttributeBase<ParentType> * Source,const FMeshIndexMappings & Mapping)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–123

```
122 Возвращает true
```

<a id="sym-1434806"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Append

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 125 · function

```
bool UE::Geometry::TDynamicBoneAttributeBase::Append(const TDynamicAttributeBase<ParentType> & Source,const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 125–131

```
129 Вызывает ensureMsgf(false, TEXT("Directly appending bone attributes is not supported"))
130 Возвращает false
```

<a id="sym-1434807"></a>

## UE::Geometry::TDynamicBoneAttributeBase::AppendDefaulted

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 133 · function

```
void UE::Geometry::TDynamicBoneAttributeBase::AppendDefaulted(const UE::Geometry::FDynamicMesh3::FAppendInfo & Info)
```

AST · строки 133–136

```
134 Пустое тело функции.
```

<a id="sym-1434808"></a>

## UE::Geometry::TDynamicBoneAttributeBase::CopyOut

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 138 · function

```
bool UE::Geometry::TDynamicBoneAttributeBase::CopyOut(int RawID,void * Buffer,int BufferSize) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–141

```
140 Возвращает false
```

<a id="sym-1434809"></a>

## UE::Geometry::TDynamicBoneAttributeBase::CopyIn

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 143 · function

```
bool UE::Geometry::TDynamicBoneAttributeBase::CopyIn(int RawID,void * Buffer,int BufferSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–146

```
145 Возвращает false
```

<a id="sym-1434810"></a>

## UE::Geometry::TDynamicBoneAttributeBase::NewBlankChange

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 148 · function

```
TUniquePtr<TDynamicAttributeChangeBase<ParentType>> UE::Geometry::TDynamicBoneAttributeBase::NewBlankChange() const
```

AST · строки 148–151

```
150 Возвращает MakeUnique<TDynamicAttributeChangeBase<ParentType>>()
```

<a id="sym-1434811"></a>

## UE::Geometry::TDynamicBoneAttributeBase::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 159 · prototype

```
void UE::Geometry::TDynamicBoneAttributeBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432788)

<a id="sym-1434812"></a>

## UE::Geometry::TDynamicBoneAttributeBase::IsSameAs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicBoneAttribute.h, строка 164 · prototype

```
bool UE::Geometry::TDynamicBoneAttributeBase::IsSameAs(const TDynamicBoneAttributeBase<FDynamicMesh3,FTransform> & Other) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432778)

Комментарий исходника

```
FTransform doesn't support equality operator.
```

<a id="sym-1434813"></a>

## UE::Geometry::FDynamicMesh3::operator !=

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 132 · function

```
bool UE::Geometry::FDynamicMesh3::operator !=(const FEdge & e0,const FEdge & e1)
```

AST · строки 132–135

```
134 Возвращает (e0.Vert != e1.Vert) || (e0.Tri != e1.Tri)
```

<a id="sym-1434814"></a>

## UE::Geometry::FDynamicMesh3::operator <<

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 144 · function

```
FArchive & UE::Geometry::FDynamicMesh3::operator <<(FArchive & Ar,FEdge & E)
```

Границы Ctags · строки 144–148

```
146 Вызывает E.Serialize(Ar)
147 Возвращает Ar
```

<a id="sym-1434815"></a>

## UE::Geometry::FDynamicMesh3::FEdge::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 151 · function

```
void UE::Geometry::FDynamicMesh3::FEdge::Serialize(FArchive & Ar)
```

AST · строки 151–155

```
153 Операция — Ar << Vert
154 Операция — Ar << Tri
```

<a id="sym-1434816"></a>

## UE::Geometry::FDynamicMesh3::FChangeStamp::FChangeStamp

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 213 · function

```
UE::Geometry::FDynamicMesh3::FChangeStamp::FChangeStamp(bool bInIsEnabled)
```

AST · строки 213–216

```
214 Инициализирует — : bIsEnabled(bInIsEnabled)
215 Пустое тело функции.
```

<a id="sym-1434817"></a>

## UE::Geometry::FDynamicMesh3::FChangeStamp::UE_NONCOPYABLE

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 218 · prototype

```
UE::Geometry::FDynamicMesh3::FChangeStamp::UE_NONCOPYABLE(FChangeStamp)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1434818"></a>

## UE::Geometry::FDynamicMesh3::FChangeStamp::IncrementIfEnabled

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 230 · function

```
void UE::Geometry::FDynamicMesh3::FChangeStamp::IncrementIfEnabled()
```

AST · строки 230–238

```
232 Если (bIsEnabled)
234   Вызывает Mutex.Lock()
235   Операция — ++Value
236   Вызывает Mutex.Unlock()
```

<a id="sym-1434819"></a>

## UE::Geometry::FDynamicMesh3::FChangeStamp::Set

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 241 · function

```
void UE::Geometry::FDynamicMesh3::FChangeStamp::Set(uint32 NewValue)
```

AST · строки 241–249

```
243 Если (bIsEnabled)
245   Вызывает Mutex.Lock()
246   Записывает в Value значение NewValue
247   Вызывает Mutex.Unlock()
```

<a id="sym-1434820"></a>

## UE::Geometry::FDynamicMesh3::FChangeStamp::GetValue

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 252 · function

```
uint32 UE::Geometry::FDynamicMesh3::FChangeStamp::GetValue() const
```

AST · строки 252–264

```
254 Объявляет — uint32 Result = 1;
256 Если (bIsEnabled)
258   Вызывает Mutex.Lock()
259   Записывает в Result значение Value
260   Вызывает Mutex.Unlock()
263 Возвращает Result
```

<a id="sym-1434821"></a>

## UE::Geometry::FDynamicMesh3::FDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 276 · prototype

```
UE::Geometry::FDynamicMesh3::FDynamicMesh3()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432789)

Комментарий исходника

```
Default constructor
```

<a id="sym-1434822"></a>

## UE::Geometry::FDynamicMesh3::FDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 279 · prototype

```
UE::Geometry::FDynamicMesh3::FDynamicMesh3(const FDynamicMesh3 & CopyMesh)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432792)

Комментарий исходника

```
Copy/Move construction
```

<a id="sym-1434823"></a>

## UE::Geometry::FDynamicMesh3::FDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 280 · prototype

```
UE::Geometry::FDynamicMesh3::FDynamicMesh3(FDynamicMesh3 && MoveMesh)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432793)

<a id="sym-1434824"></a>

## UE::Geometry::FDynamicMesh3::operator =

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 283 · prototype

```
const FDynamicMesh3 & UE::Geometry::FDynamicMesh3::operator =(const FDynamicMesh3 & CopyMesh)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432795)

Комментарий исходника

```
Copy and move assignment
```

<a id="sym-1434825"></a>

## UE::Geometry::FDynamicMesh3::operator =

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 284 · prototype

```
const FDynamicMesh3 & UE::Geometry::FDynamicMesh3::operator =(FDynamicMesh3 && MoveMesh)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432796)

<a id="sym-1434826"></a>

## UE::Geometry::FDynamicMesh3::~FDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 287 · prototype

```
UE::Geometry::FDynamicMesh3::~FDynamicMesh3()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1434827"></a>

## UE::Geometry::FDynamicMesh3::FDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 291 · prototype

```
UE::Geometry::FDynamicMesh3::FDynamicMesh3(bool bWantNormals,bool bWantColors,bool bWantUVs,bool bWantTriGroups)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432790)

Комментарий исходника

```
Construct an empty mesh with specified attributes
```

<a id="sym-1434828"></a>

## UE::Geometry::FDynamicMesh3::FDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 292 · prototype

```
UE::Geometry::FDynamicMesh3::FDynamicMesh3(EMeshComponents flags)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432791)

<a id="sym-1434829"></a>

## UE::Geometry::FDynamicMesh3::FDynamicMesh3

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 295 · prototype

```
UE::Geometry::FDynamicMesh3::FDynamicMesh3(const FMeshShapeGenerator * Generator)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432797)

Комментарий исходника

```
Construction from Mesh Generator
```

<a id="sym-1434830"></a>

## UE::Geometry::FDynamicMesh3::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 298 · prototype

```
void UE::Geometry::FDynamicMesh3::Copy(const FDynamicMesh3 & CopyMesh,bool bNormals=true,bool bColors=true,bool bUVs=true,bool bAttributes=true)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432799)

Комментарий исходника

```
Set internal data structures to be a copy of input mesh using the specified attributes
```

<a id="sym-1434831"></a>

## UE::Geometry::FDynamicMesh3::Copy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 305 · prototype

```
bool UE::Geometry::FDynamicMesh3::Copy(const FMeshShapeGenerator * Generator)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432798)

Комментарий исходника

```
Initialize mesh from the output of a MeshShapeGenerator (assumes Generate() was already called) 
@return false if any triangles defined in Generator were skipped due to invalid topology
```

<a id="sym-1434832"></a>

## UE::Geometry::FDynamicMesh3::AppendWithOffsets

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 332 · prototype

```
void UE::Geometry::FDynamicMesh3::AppendWithOffsets(const FDynamicMesh3 & ToAppend,FAppendInfo * OutAppendInfo=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432800)

Комментарий исходника

```
Append the ToAppend mesh geometry to this mesh, preserving element IDs aside from a constant offset.

Attributes from the ToAppend mesh will only be included if they already exist on this mesh. 
If more attributes are needed, consider calling EnableMatchingAttributes.

Note that OutAppendInfo optionally provides some offsets for convenience, but callers may also compute the offset for any element type
by storing the corresponding MaxID before calling AppendWithOffsets.

@param ToAppend Mesh to append
@param OutAppendInfo Optionally stores offsets and number of IDs appended for mesh elements.
```

<a id="sym-1434833"></a>

## UE::Geometry::FDynamicMesh3::CompactCopy

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 346 · prototype

```
void UE::Geometry::FDynamicMesh3::CompactCopy(const FDynamicMesh3 & CopyMesh,bool bNormals=true,bool bColors=true,bool bUVs=true,bool bAttributes=true,FCompactMaps * CompactInfo=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432801)

Комментарий исходника

```
Copy input mesh while compacting, i.e. removing unused vertices/triangles/edges. 
Note that it is currently unsafe to hold on to the attribute set pointer (returned from Attributes())
across the CompactCopy call, as the latter may rebuild an entirely new attribute set.

@param CopyMesh Mesh to copy
@param bNormals if true, will copy normals
@param bColors if true, will copy colors
@param bUVs if true, will copy UVs
@param bAttributes if true, will copy attributes
@param CompactInfo if not nullptr, will be filled with mapping indicating how vertex and triangle IDs were changed during compaction
```

<a id="sym-1434834"></a>

## UE::Geometry::FDynamicMesh3::Clear

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 350 · prototype

```
void UE::Geometry::FDynamicMesh3::Clear()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432802)

Комментарий исходника

```
Discard all data
```

<a id="sym-1434835"></a>

## UE::Geometry::FDynamicMesh3::EnableMatchingAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 358 · prototype

```
void UE::Geometry::FDynamicMesh3::EnableMatchingAttributes(const FDynamicMesh3 & ToMatch,bool bClearExisting=true,bool bDiscardExtraAttributes=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432803)

Комментарий исходника

```
Ensure that all the same extended attributes available in ToMatch are also enabled.
By default, clears existing attributes, so that there will be an exact match
If bClearExisting is passed as false, existing attributes are not removed/cleared.
If bDiscardExtraAttributes=true and bClearExisting=false, extra attributes not in ToMatch are discarded, but existing attributes are not cleared/reset
```

<a id="sym-1434836"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 367 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,FDynamicMesh3 & Mesh)
```

Границы Ctags · строки 367–371

```
369 Вызывает Mesh.Serialize(Ar)
370 Возвращает Ar
```

<a id="sym-1434837"></a>

## UE::Geometry::FDynamicMesh3::Serialize

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 374 · prototype

```
void UE::Geometry::FDynamicMesh3::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432954)

Комментарий исходника

```
Serialize the mesh to an archive.
```

<a id="sym-1434838"></a>

## UE::Geometry::FDynamicMesh3::VertexCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 378 · function

```
int UE::Geometry::FDynamicMesh3::VertexCount() const
```

AST · строки 378–381

```
380 Возвращает (int)VertexRefCounts.GetCount()
```

<a id="sym-1434839"></a>

## UE::Geometry::FDynamicMesh3::TriangleCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 383 · function

```
int UE::Geometry::FDynamicMesh3::TriangleCount() const
```

AST · строки 383–386

```
385 Возвращает (int)TriangleRefCounts.GetCount()
```

<a id="sym-1434840"></a>

## UE::Geometry::FDynamicMesh3::EdgeCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 388 · function

```
int UE::Geometry::FDynamicMesh3::EdgeCount() const
```

AST · строки 388–391

```
390 Возвращает (int)EdgeRefCounts.GetCount()
```

<a id="sym-1434841"></a>

## UE::Geometry::FDynamicMesh3::MaxVertexID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 394 · function

```
int UE::Geometry::FDynamicMesh3::MaxVertexID() const
```

AST · строки 394–397

```
396 Возвращает (int)VertexRefCounts.GetMaxIndex()
```

<a id="sym-1434842"></a>

## UE::Geometry::FDynamicMesh3::MaxTriangleID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 399 · function

```
int UE::Geometry::FDynamicMesh3::MaxTriangleID() const
```

AST · строки 399–402

```
401 Возвращает (int)TriangleRefCounts.GetMaxIndex()
```

<a id="sym-1434843"></a>

## UE::Geometry::FDynamicMesh3::MaxEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 404 · function

```
int UE::Geometry::FDynamicMesh3::MaxEdgeID() const
```

AST · строки 404–407

```
406 Возвращает (int)EdgeRefCounts.GetMaxIndex()
```

<a id="sym-1434844"></a>

## UE::Geometry::FDynamicMesh3::MaxGroupID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 409 · function

```
int UE::Geometry::FDynamicMesh3::MaxGroupID() const
```

AST · строки 409–412

```
411 Возвращает GroupIDCounter
```

<a id="sym-1434845"></a>

## UE::Geometry::FDynamicMesh3::HasVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 416 · function

```
bool UE::Geometry::FDynamicMesh3::HasVertexNormals() const
```

Возвращает результат VertexNormals.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает VertexNormals.IsSet()
```

<a id="sym-1434846"></a>

## UE::Geometry::FDynamicMesh3::HasVertexColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 421 · function

```
bool UE::Geometry::FDynamicMesh3::HasVertexColors() const
```

Возвращает результат VertexColors.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает VertexColors.IsSet()
```

<a id="sym-1434847"></a>

## UE::Geometry::FDynamicMesh3::HasVertexUVs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 426 · function

```
bool UE::Geometry::FDynamicMesh3::HasVertexUVs() const
```

Возвращает результат VertexUVs.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает VertexUVs.IsSet()
```

<a id="sym-1434848"></a>

## UE::Geometry::FDynamicMesh3::HasTriangleGroups

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 431 · function

```
bool UE::Geometry::FDynamicMesh3::HasTriangleGroups() const
```

Возвращает результат TriangleGroups.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает TriangleGroups.IsSet()
```

<a id="sym-1434849"></a>

## UE::Geometry::FDynamicMesh3::HasAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 436 · function

```
bool UE::Geometry::FDynamicMesh3::HasAttributes() const
```

Возвращает результат AttributeSet.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает AttributeSet.IsValid()
```

<a id="sym-1434850"></a>

## UE::Geometry::FDynamicMesh3::GetComponentsFlags

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 442 · prototype

```
int UE::Geometry::FDynamicMesh3::GetComponentsFlags() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432804)

Комментарий исходника

```
@return bitwise-or of EMeshComponents flags specifying which extra data this mesh has
```

<a id="sym-1434851"></a>

## UE::Geometry::FDynamicMesh3::IsVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 446 · function

```
bool UE::Geometry::FDynamicMesh3::IsVertex(int VertexID) const
```

Возвращает результат VertexRefCounts.IsValid с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает VertexRefCounts.IsValid(VertexID)
```

<a id="sym-1434852"></a>

## UE::Geometry::FDynamicMesh3::IsReferencedVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 451 · function

```
bool UE::Geometry::FDynamicMesh3::IsReferencedVertex(int VertexID) const
```

AST · строки 451–455

```
453 Возвращает VertexID >= 0 && VertexID < (int)VertexRefCounts.GetMaxIndex() && VertexRefCounts.GetRefCount(VertexID) > 1
```

<a id="sym-1434853"></a>

## UE::Geometry::FDynamicMesh3::IsTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 457 · function

```
bool UE::Geometry::FDynamicMesh3::IsTriangle(int TriangleID) const
```

Возвращает результат TriangleRefCounts.IsValid с аргументами TriangleID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает TriangleRefCounts.IsValid(TriangleID)
```

<a id="sym-1434854"></a>

## UE::Geometry::FDynamicMesh3::IsEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 462 · function

```
bool UE::Geometry::FDynamicMesh3::IsEdge(int EdgeID) const
```

Возвращает результат EdgeRefCounts.IsValid с аргументами EdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает EdgeRefCounts.IsValid(EdgeID)
```

<a id="sym-1434855"></a>

## UE::Geometry::FDynamicMesh3::SetShapeChangeStampEnabled

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 485 · function

```
void UE::Geometry::FDynamicMesh3::SetShapeChangeStampEnabled(bool bEnabled)
```

Выполняет присваивание ChangeStampShape.bIsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 485–488

```
487 Записывает в ChangeStampShape.bIsEnabled значение bEnabled
```

<a id="sym-1434856"></a>

## UE::Geometry::FDynamicMesh3::SetTopologyChangeStampEnabled

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 491 · function

```
void UE::Geometry::FDynamicMesh3::SetTopologyChangeStampEnabled(bool bEnabled)
```

Выполняет присваивание ChangeStampTopology.bIsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–494

```
493 Записывает в ChangeStampTopology.bIsEnabled значение bEnabled
```

<a id="sym-1434857"></a>

## UE::Geometry::FDynamicMesh3::HasShapeChangeStampEnabled

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 497 · function

```
bool UE::Geometry::FDynamicMesh3::HasShapeChangeStampEnabled() const
```

AST · строки 497–500

```
499 Возвращает ChangeStampShape.bIsEnabled
```

<a id="sym-1434858"></a>

## UE::Geometry::FDynamicMesh3::HasTopologyChangeStampEnabled

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 503 · function

```
bool UE::Geometry::FDynamicMesh3::HasTopologyChangeStampEnabled() const
```

AST · строки 503–506

```
505 Возвращает ChangeStampTopology.bIsEnabled
```

<a id="sym-1434859"></a>

## UE::Geometry::FDynamicMesh3::UpdateChangeStamps

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 509 · function

```
void UE::Geometry::FDynamicMesh3::UpdateChangeStamps(bool bShapeChange,bool bTopologyChange)
```

AST · строки 509–519

```
511 Если (bShapeChange || bTopologyChange)
513   Вызывает ChangeStampShape.IncrementIfEnabled()
515 Если (bTopologyChange)
517   Вызывает ChangeStampTopology.IncrementIfEnabled()
```

<a id="sym-1434860"></a>

## UE::Geometry::FDynamicMesh3::GetShapeChangeStamp

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 525 · function

```
uint32 UE::Geometry::FDynamicMesh3::GetShapeChangeStamp() const
```

AST · строки 525–529

```
527 Вызывает ensureMsgf(ChangeStampShape.bIsEnabled, TEXT("Shape change tracking is not enabled on this mesh. Use SetShapeChangeStampEnabled() to enable."))
528 Возвращает ChangeStampShape.GetValue()
```

<a id="sym-1434861"></a>

## UE::Geometry::FDynamicMesh3::GetTopologyChangeStamp

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 535 · function

```
uint32 UE::Geometry::FDynamicMesh3::GetTopologyChangeStamp() const
```

AST · строки 535–539

```
537 Вызывает ensureMsgf(ChangeStampTopology.bIsEnabled, TEXT("Topology change tracking is not enabled on this mesh. Use SetTopologyChangeStampEnabled() to enable."))
538 Возвращает ChangeStampTopology.GetValue()
```

<a id="sym-1434862"></a>

## UE::Geometry::FDynamicMesh3::GetChangeStamp

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 542 · function

```
uint64 UE::Geometry::FDynamicMesh3::GetChangeStamp() const
```

AST · строки 542–545

```
544 Возвращает ChangeStampShape.GetValue() + ChangeStampTopology.GetValue()
```

<a id="sym-1434863"></a>

## UE::Geometry::FDynamicMesh3::VertexIndicesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 562 · function

```
vertex_iterator UE::Geometry::FDynamicMesh3::VertexIndicesItr() const
```

Возвращает результат VertexRefCounts.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает VertexRefCounts.Indices()
```

<a id="sym-1434864"></a>

## UE::Geometry::FDynamicMesh3::TriangleIndicesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 568 · function

```
triangle_iterator UE::Geometry::FDynamicMesh3::TriangleIndicesItr() const
```

Возвращает результат TriangleRefCounts.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает TriangleRefCounts.Indices()
```

<a id="sym-1434865"></a>

## UE::Geometry::FDynamicMesh3::EdgeIndicesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 574 · function

```
edge_iterator UE::Geometry::FDynamicMesh3::EdgeIndicesItr() const
```

Возвращает результат EdgeRefCounts.Indices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает EdgeRefCounts.Indices()
```

<a id="sym-1434866"></a>

## UE::Geometry::FDynamicMesh3::BoundaryEdgeIndicesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 582 · function

```
FRefCountVector::FilteredEnumerable UE::Geometry::FDynamicMesh3::BoundaryEdgeIndicesItr() const
```

AST · строки 582–585

```
584 Возвращает EdgeRefCounts.FilteredIndices([this](int EdgeID) { return Edges[EdgeID].Tri[1] == InvalidID; })
```

<a id="sym-1434867"></a>

## UE::Geometry::FDynamicMesh3::BoundaryEdgeIndicesItr::__anonec53dce60102

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 584 · function

```
UE::Geometry::FDynamicMesh3::BoundaryEdgeIndicesItr::__anonec53dce60102(int EdgeID)
```

Лямбда AST · строки 584–584

```
584 Захват лямбды — [this]
584 Возвращает Edges[EdgeID].Tri[1] == InvalidID
```

<a id="sym-1434868"></a>

## UE::Geometry::FDynamicMesh3::VerticesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 588 · function

```
value_iteration<FVector3d> UE::Geometry::FDynamicMesh3::VerticesItr() const
```

AST · строки 588–591

```
590 Возвращает VertexRefCounts.MappedIndices<FVector3d>([this](int VertexID) { return Vertices[VertexID]; })
```

<a id="sym-1434869"></a>

## UE::Geometry::FDynamicMesh3::VerticesItr::__anonec53dce60202

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 590 · function

```
UE::Geometry::FDynamicMesh3::VerticesItr::__anonec53dce60202(int VertexID)
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — [this]
590 Возвращает Vertices[VertexID]
```

<a id="sym-1434870"></a>

## UE::Geometry::FDynamicMesh3::TrianglesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 594 · function

```
value_iteration<FIndex3i> UE::Geometry::FDynamicMesh3::TrianglesItr() const
```

AST · строки 594–597

```
596 Возвращает TriangleRefCounts.MappedIndices<FIndex3i>([this](int TriangleID) { return Triangles[TriangleID]; })
```

<a id="sym-1434871"></a>

## UE::Geometry::FDynamicMesh3::TrianglesItr::__anonec53dce60302

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 596 · function

```
UE::Geometry::FDynamicMesh3::TrianglesItr::__anonec53dce60302(int TriangleID)
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — [this]
596 Возвращает Triangles[TriangleID]
```

<a id="sym-1434872"></a>

## UE::Geometry::FDynamicMesh3::EdgesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 600 · function

```
value_iteration<FEdge> UE::Geometry::FDynamicMesh3::EdgesItr() const
```

AST · строки 600–605

```
602 Возвращает EdgeRefCounts.MappedIndices<FEdge>([this](int EdgeID) { return Edges[EdgeID]; })
```

<a id="sym-1434873"></a>

## UE::Geometry::FDynamicMesh3::EdgesItr::__anonec53dce60402

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 602 · function

```
UE::Geometry::FDynamicMesh3::EdgesItr::__anonec53dce60402(int EdgeID)
```

Лямбда AST · строки 602–604

```
602 Захват лямбды — [this]
603 Возвращает Edges[EdgeID]
```

<a id="sym-1434874"></a>

## UE::Geometry::FDynamicMesh3::VtxVerticesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 608 · function

```
FSmallListSet::MappedValueEnumerable UE::Geometry::FDynamicMesh3::VtxVerticesItr(int VertexID) const
```

AST · строки 608–613

```
610 Вызывает checkSlow(VertexRefCounts.IsValid(VertexID))
611 Возвращает VertexEdgeLists.MappedValues(VertexID, [VertexID, this](int eid) { return GetOtherEdgeVertex(eid, VertexID); })
```

<a id="sym-1434875"></a>

## UE::Geometry::FDynamicMesh3::VtxVerticesItr::__anonec53dce60502

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 612 · function

```
UE::Geometry::FDynamicMesh3::VtxVerticesItr::__anonec53dce60502(int eid)
```

Лямбда AST · строки 612–612

```
612 Захват лямбды — [VertexID, this]
612 Возвращает GetOtherEdgeVertex(eid, VertexID)
```

<a id="sym-1434876"></a>

## UE::Geometry::FDynamicMesh3::EnumerateVertexVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 616 · function

```
void UE::Geometry::FDynamicMesh3::EnumerateVertexVertices(int32 VertexID,TFunctionRef<void (int32)> VertexFunc) const
```

AST · строки 616–623

```
618 Вызывает checkSlow(VertexRefCounts.IsValid(VertexID))
619 Вызывает VertexEdgeLists.Enumerate(VertexID, [this, &VertexFunc, VertexID](int32 eid) { VertexFunc(GetOtherEdgeVertex(eid, VertexID)); })
```

<a id="sym-1434877"></a>

## UE::Geometry::FDynamicMesh3::EnumerateVertexVertices::__anonec53dce60602

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 620 · function

```
UE::Geometry::FDynamicMesh3::EnumerateVertexVertices::__anonec53dce60602(int32 eid)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [this, &VertexFunc, VertexID]
621 Вызывает VertexFunc(GetOtherEdgeVertex(eid, VertexID))
```

<a id="sym-1434878"></a>

## UE::Geometry::FDynamicMesh3::VtxEdgesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 627 · function

```
FSmallListSet::ValueEnumerable UE::Geometry::FDynamicMesh3::VtxEdgesItr(int VertexID) const
```

AST · строки 627–631

```
629 Вызывает checkSlow(VertexRefCounts.IsValid(VertexID))
630 Возвращает VertexEdgeLists.Values(VertexID)
```

<a id="sym-1434879"></a>

## UE::Geometry::FDynamicMesh3::EnumerateVertexEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 634 · function

```
void UE::Geometry::FDynamicMesh3::EnumerateVertexEdges(int32 VertexID,TFunctionRef<void (int32)> EdgeFunc) const
```

AST · строки 634–638

```
636 Вызывает checkSlow(VertexRefCounts.IsValid(VertexID))
637 Вызывает VertexEdgeLists.Enumerate(VertexID, EdgeFunc)
```

<a id="sym-1434880"></a>

## UE::Geometry::FDynamicMesh3::VtxTrianglesItr

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 642 · function

```
vtx_triangles_enumerable UE::Geometry::FDynamicMesh3::VtxTrianglesItr(int VertexID) const
```

AST · строки 642–648

```
644 Вызывает checkSlow(VertexRefCounts.IsValid(VertexID))
645 Возвращает vtx_triangles_enumerable(VertexEdgeLists.Values(VertexID), [this, VertexID](int EdgeID) { return GetOrderedOneRingEdgeTris(VertexID, EdgeID); })
```

<a id="sym-1434881"></a>

## UE::Geometry::FDynamicMesh3::VtxTrianglesItr::__anonec53dce60702

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 645 · function

```
UE::Geometry::FDynamicMesh3::VtxTrianglesItr::__anonec53dce60702(int EdgeID)
```

Лямбда AST · строки 645–647

```
645 Захват лямбды — [this, VertexID]
646 Возвращает GetOrderedOneRingEdgeTris(VertexID, EdgeID)
```

<a id="sym-1434882"></a>

## UE::Geometry::FDynamicMesh3::EnumerateVertexTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 651 · prototype

```
void UE::Geometry::FDynamicMesh3::EnumerateVertexTriangles(int32 VertexID,TFunctionRef<void (int32)> ApplyFunc) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432820)

Комментарий исходника

```
Call ApplyFunc for each one-ring triangle of a vertex. Currently this is significantly more efficient than VtxTrianglesItr() in many use cases.
```

<a id="sym-1434883"></a>

## UE::Geometry::FDynamicMesh3::GetSingleVertexTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 654 · prototype

```
int32 UE::Geometry::FDynamicMesh3::GetSingleVertexTriangle(int32 VID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432822)

Комментарий исходника

```
@return a single triangle connected to the given vertex, or INDEX_NONE if the vertex has no triangles
```

<a id="sym-1434884"></a>

## UE::Geometry::FDynamicMesh3::EnumerateEdgeTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 657 · prototype

```
void UE::Geometry::FDynamicMesh3::EnumerateEdgeTriangles(int32 EdgeID,TFunctionRef<void (int32)> ApplyFunc) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432823)

Комментарий исходника

```
Call ApplyFunc for each triangle connected to an Edge (1 or 2 triangles)
```

<a id="sym-1434885"></a>

## UE::Geometry::FDynamicMesh3::AppendVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 665 · prototype

```
int UE::Geometry::FDynamicMesh3::AppendVertex(const FVertexInfo & VertInfo)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432849)

Комментарий исходника

```
Append vertex at position and other fields, returns vid
```

<a id="sym-1434886"></a>

## UE::Geometry::FDynamicMesh3::AppendVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 668 · function

```
int UE::Geometry::FDynamicMesh3::AppendVertex(const FVector3d & Position)
```

AST · строки 668–671

```
670 Возвращает AppendVertex(FVertexInfo(Position))
```

<a id="sym-1434887"></a>

## UE::Geometry::FDynamicMesh3::AppendVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 674 · prototype

```
int UE::Geometry::FDynamicMesh3::AppendVertex(const FDynamicMesh3 & SourceMesh,int SourceVertexID)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432850)

Комментарий исходника

```
Copy vertex SourceVertexID from existing SourceMesh, returns new vertex id
```

<a id="sym-1434888"></a>

## UE::Geometry::FDynamicMesh3::AppendTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 677 · prototype

```
int UE::Geometry::FDynamicMesh3::AppendTriangle(const FIndex3i & TriVertices,int GroupID=0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432852)

Комментарий исходника

```
TriVertices must be distinct and refer to existing, valid vertices
```

<a id="sym-1434889"></a>

## UE::Geometry::FDynamicMesh3::AppendTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 680 · function

```
int UE::Geometry::FDynamicMesh3::AppendTriangle(int Vertex0,int Vertex1,int Vertex2,int GroupID=0)
```

AST · строки 680–683

```
682 Возвращает AppendTriangle(FIndex3i(Vertex0, Vertex1, Vertex2), GroupID)
```

<a id="sym-1434890"></a>

## UE::Geometry::FDynamicMesh3::BeginUnsafeVerticesInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 694 · function

```
void UE::Geometry::FDynamicMesh3::BeginUnsafeVerticesInsert()
```

AST · строки 694–697

```
695 Пустое тело функции.
```

<a id="sym-1434891"></a>

## UE::Geometry::FDynamicMesh3::EndUnsafeVerticesInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 700 · function

```
void UE::Geometry::FDynamicMesh3::EndUnsafeVerticesInsert()
```

Передаёт управление VertexRefCounts.RebuildFreeList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 700–703

```
702 Вызывает VertexRefCounts.RebuildFreeList()
```

<a id="sym-1434892"></a>

## UE::Geometry::FDynamicMesh3::InsertVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 710 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::InsertVertex(int VertexID,const FVertexInfo & VertInfo,bool bUnsafe=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432851)

Комментарий исходника

```
Insert vertex at given index, assuming it is unused.
If bUnsafe, we use fast id allocation that does not update free list.
You should only be using this between BeginUnsafeVerticesInsert() / EndUnsafeVerticesInsert() calls
```

<a id="sym-1434893"></a>

## UE::Geometry::FDynamicMesh3::BeginUnsafeTrianglesInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 713 · function

```
void UE::Geometry::FDynamicMesh3::BeginUnsafeTrianglesInsert()
```

AST · строки 713–716

```
714 Пустое тело функции.
```

<a id="sym-1434894"></a>

## UE::Geometry::FDynamicMesh3::EndUnsafeTrianglesInsert

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 719 · function

```
void UE::Geometry::FDynamicMesh3::EndUnsafeTrianglesInsert()
```

Передаёт управление TriangleRefCounts.RebuildFreeList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает TriangleRefCounts.RebuildFreeList()
```

<a id="sym-1434895"></a>

## UE::Geometry::FDynamicMesh3::InsertTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 729 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::InsertTriangle(int TriangleID,const FIndex3i & TriVertices,int GroupID=0,bool bUnsafe=false)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432853)

Комментарий исходника

```
Insert triangle at given index, assuming it is unused.
If bUnsafe, we use fast id allocation that does not update free list.
You should only be using this between BeginUnsafeTrianglesInsert() / EndUnsafeTrianglesInsert() calls
```

<a id="sym-1434896"></a>

## UE::Geometry::FDynamicMesh3::GetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 736 · function

```
FVector3d UE::Geometry::FDynamicMesh3::GetVertex(int VertexID) const
```

AST · строки 736–740

```
738 Вызывает checkSlow(IsVertex(VertexID))
739 Возвращает Vertices[VertexID]
```

<a id="sym-1434897"></a>

## UE::Geometry::FDynamicMesh3::GetVertexRef

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 743 · function

```
const FVector3d & UE::Geometry::FDynamicMesh3::GetVertexRef(int VertexID) const
```

Границы Ctags · строки 743–747

```
745 Вызывает checkSlow(IsVertex(VertexID))
746 Возвращает Vertices[VertexID]
```

<a id="sym-1434898"></a>

## UE::Geometry::FDynamicMesh3::SetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 753 · function

```
void UE::Geometry::FDynamicMesh3::SetVertex(int VertexID,const FVector3d & vNewPos,bool bTrackChange=true)
```

AST · строки 753–765

```
755 Вызывает checkSlow(VectorUtil::IsFinite(vNewPos))
756 Вызывает checkSlow(IsVertex(VertexID))
757 Если (VectorUtil::IsFinite(vNewPos))
759   Записывает в Vertices[VertexID] значение vNewPos
760   Если (bTrackChange)
762     Вызывает UpdateChangeStamps(true, false)
```

<a id="sym-1434899"></a>

## UE::Geometry::FDynamicMesh3::GetVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 769 · prototype

```
bool UE::Geometry::FDynamicMesh3::GetVertex(int VertexID,FVertexInfo & VertInfo,bool bWantNormals,bool bWantColors,bool bWantUVs) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432816)

Комментарий исходника

```
Get extended vertex information
```

<a id="sym-1434900"></a>

## UE::Geometry::FDynamicMesh3::GetVertexInfo

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 772 · prototype

```
FVertexInfo UE::Geometry::FDynamicMesh3::GetVertexInfo(int VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432818)

Комментарий исходника

```
Get all vertex information available
```

<a id="sym-1434901"></a>

## UE::Geometry::FDynamicMesh3::GetVtxEdgeCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 775 · function

```
int UE::Geometry::FDynamicMesh3::GetVtxEdgeCount(int VertexID) const
```

AST · строки 775–778

```
777 Возвращает VertexRefCounts.IsValid(VertexID) ? VertexEdgeLists.GetCount(VertexID) : -1
```

<a id="sym-1434902"></a>

## UE::Geometry::FDynamicMesh3::GetMaxVtxEdgeCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 781 · prototype

```
int UE::Geometry::FDynamicMesh3::GetMaxVtxEdgeCount() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432817)

Комментарий исходника

```
@return the max valence of all vertices in the mesh
```

<a id="sym-1434903"></a>

## UE::Geometry::FDynamicMesh3::GetTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 784 · function

```
FIndex3i UE::Geometry::FDynamicMesh3::GetTriangle(int TriangleID) const
```

AST · строки 784–788

```
786 Вызывает checkSlow(IsTriangle(TriangleID))
787 Возвращает Triangles[TriangleID]
```

<a id="sym-1434904"></a>

## UE::Geometry::FDynamicMesh3::GetTriangleRef

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 791 · function

```
const FIndex3i & UE::Geometry::FDynamicMesh3::GetTriangleRef(int TriangleID) const
```

Границы Ctags · строки 791–795

```
793 Вызывает checkSlow(IsTriangle(TriangleID))
794 Возвращает Triangles[TriangleID]
```

<a id="sym-1434905"></a>

## UE::Geometry::FDynamicMesh3::GetTriEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 798 · function

```
FIndex3i UE::Geometry::FDynamicMesh3::GetTriEdges(int TriangleID) const
```

AST · строки 798–802

```
800 Вызывает checkSlow(IsTriangle(TriangleID))
801 Возвращает TriangleEdges[TriangleID]
```

<a id="sym-1434906"></a>

## UE::Geometry::FDynamicMesh3::GetTriEdgesRef

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 805 · function

```
const FIndex3i & UE::Geometry::FDynamicMesh3::GetTriEdgesRef(int TriangleID) const
```

Границы Ctags · строки 805–809

```
807 Вызывает checkSlow(IsTriangle(TriangleID))
808 Возвращает TriangleEdges[TriangleID]
```

<a id="sym-1434907"></a>

## UE::Geometry::FDynamicMesh3::GetTriEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 812 · function

```
int UE::Geometry::FDynamicMesh3::GetTriEdge(int TriangleID,int j) const
```

AST · строки 812–816

```
814 Вызывает checkSlow(IsTriangle(TriangleID))
815 Возвращает TriangleEdges[TriangleID][j]
```

<a id="sym-1434908"></a>

## UE::Geometry::FDynamicMesh3::EnumerateTriEdgeIDsFromTriID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 819 · function

```
void UE::Geometry::FDynamicMesh3::EnumerateTriEdgeIDsFromTriID(const int TriID,const TFunctionRef<void (FMeshTriEdgeID TriEdgeID)> & TriEdgeFunc) const
```

AST · строки 819–826

```
821 Объявляет — FIndex3i TriEdges = GetTriEdges(TriID);
822 Цикл — for (int TriEdgesIndex = 0 ; TriEdgesIndex <=2; TriEdgesIndex++)
824   Вызывает EnumerateTriEdgeIDsFromEdgeID(TriEdges[TriEdgesIndex], TriEdgeFunc)
```

<a id="sym-1434909"></a>

## UE::Geometry::FDynamicMesh3::GetTriNeighbourTris

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 829 · prototype

```
FIndex3i UE::Geometry::FDynamicMesh3::GetTriNeighbourTris(int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432819)

Комментарий исходника

```
Find the neighbour triangles of a triangle (any of them might be InvalidID)
```

<a id="sym-1434910"></a>

## UE::Geometry::FDynamicMesh3::GetTriVertices

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 833 · function

```
void UE::Geometry::FDynamicMesh3::GetTriVertices(int TriangleID,VecType & v0,VecType & v1,VecType & v2) const
```

AST · строки 833–839

```
835 Объявляет — const FIndex3i& Triangle = Triangles[TriangleID];
836 Записывает в v0 значение Vertices[Triangle[0]]
837 Записывает в v1 значение Vertices[Triangle[1]]
838 Записывает в v2 значение Vertices[Triangle[2]]
```

<a id="sym-1434911"></a>

## UE::Geometry::FDynamicMesh3::GetTriVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 842 · function

```
FVector3d UE::Geometry::FDynamicMesh3::GetTriVertex(int TriangleID,int j) const
```

AST · строки 842–845

```
844 Возвращает Vertices[Triangles[TriangleID][j]]
```

<a id="sym-1434912"></a>

## UE::Geometry::FDynamicMesh3::GetEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 848 · function

```
FEdge UE::Geometry::FDynamicMesh3::GetEdge(int EdgeID) const
```

AST · строки 848–852

```
850 Вызывает checkSlow(IsEdge(EdgeID))
851 Возвращает Edges[EdgeID]
```

<a id="sym-1434913"></a>

## UE::Geometry::FDynamicMesh3::GetEdgeRef

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 855 · function

```
const FEdge & UE::Geometry::FDynamicMesh3::GetEdgeRef(int EdgeID) const
```

Границы Ctags · строки 855–859

```
857 Вызывает checkSlow(IsEdge(EdgeID))
858 Возвращает Edges[EdgeID]
```

<a id="sym-1434914"></a>

## UE::Geometry::FDynamicMesh3::GetEdgeV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 862 · function

```
FIndex2i UE::Geometry::FDynamicMesh3::GetEdgeV(int EdgeID) const
```

AST · строки 862–866

```
864 Вызывает checkSlow(IsEdge(EdgeID))
865 Возвращает Edges[EdgeID].Vert
```

<a id="sym-1434915"></a>

## UE::Geometry::FDynamicMesh3::GetEdgeV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 869 · function

```
bool UE::Geometry::FDynamicMesh3::GetEdgeV(int EdgeID,FVector3d & a,FVector3d & b) const
```

AST · строки 869–879

```
871 Вызывает checkSlow(IsEdge(EdgeID))
873 Объявляет — const FIndex2i Verts = Edges[EdgeID].Vert;
875 Записывает в a значение Vertices[Verts[0]]
876 Записывает в b значение Vertices[Verts[1]]
878 Возвращает true
```

<a id="sym-1434916"></a>

## UE::Geometry::FDynamicMesh3::GetEdgeT

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 882 · function

```
FIndex2i UE::Geometry::FDynamicMesh3::GetEdgeT(int EdgeID) const
```

AST · строки 882–886

```
884 Вызывает checkSlow(IsEdge(EdgeID))
885 Возвращает Edges[EdgeID].Tri
```

<a id="sym-1434917"></a>

## UE::Geometry::FDynamicMesh3::GetOrientedBoundaryEdgeV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 889 · prototype

```
FIndex2i UE::Geometry::FDynamicMesh3::GetOrientedBoundaryEdgeV(int EdgeID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432899)

Комментарий исходника

```
Return edge vertex indices, but oriented based on attached triangle (rather than min-sorted)
```

<a id="sym-1434918"></a>

## UE::Geometry::FDynamicMesh3::GetTriEdgeIDFromEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 892 · function

```
FMeshTriEdgeID UE::Geometry::FDynamicMesh3::GetTriEdgeIDFromEdgeID(int EdgeID) const
```

AST · строки 892–904

```
894 Вызывает checkSlow(IsEdge(EdgeID))
895 Объявляет — int32 TriIndex = Edges[EdgeID].Tri.A;
896 Объявляет — FIndex3i TriEdges = TriangleEdges[TriIndex];
897 Если (TriEdges.A == EdgeID)
899   Возвращает FMeshTriEdgeID(TriIndex, 0)
902 Возвращает FMeshTriEdgeID(TriIndex, ( TriEdges.B == EdgeID ) ? 1 : 2 )
```

<a id="sym-1434919"></a>

## UE::Geometry::FDynamicMesh3::EnumerateTriEdgeIDsFromEdgeID

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 907 · function

```
void UE::Geometry::FDynamicMesh3::EnumerateTriEdgeIDsFromEdgeID(const int32 EdgeID,const TFunctionRef<void (FMeshTriEdgeID TriEdgeID)> & TriEdgeFunc) const
```

AST · строки 907–928

```
909 Объявляет — const FMeshTriEdgeID FirstTriEdgeID = GetTriEdgeIDFromEdgeID(EdgeID);
910 Вызывает TriEdgeFunc(FirstTriEdgeID)
913 Объявляет — const int OtherTriID = GetEdgeT(EdgeID).B;
914 Если (OtherTriID != IndexConstants::InvalidID)
916   Объявляет — FMeshTriEdgeID SecondTriEdgeID;
917   Объявляет — const FIndex3i SecondTriEdges = GetTriEdges(OtherTriID);
918   Если (SecondTriEdges.A == EdgeID)
920     Записывает в SecondTriEdgeID значение FMeshTriEdgeID(OtherTriID, 0)
922   Иначе
924     Записывает в SecondTriEdgeID значение FMeshTriEdgeID(OtherTriID, ( SecondTriEdges.B == EdgeID ) ? 1 : 2 )
926   Вызывает TriEdgeFunc(SecondTriEdgeID)
```

<a id="sym-1434920"></a>

## UE::Geometry::FDynamicMesh3::EnableMeshComponents

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 939 · prototype

```
void UE::Geometry::FDynamicMesh3::EnableMeshComponents(int MeshComponentsFlags)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432805)

Комментарий исходника

```
Enable requested set of mesh components (triangle groups and vertex normals/colors/UVs)
and discard any that are not requested
@param MeshComponentsFlags A 'bitwise or' of requested EMeshComponents flags
```

<a id="sym-1434921"></a>

## UE::Geometry::FDynamicMesh3::EnableVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 941 · prototype

```
void UE::Geometry::FDynamicMesh3::EnableVertexNormals(const FVector3f & InitialNormal)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432806)

<a id="sym-1434922"></a>

## UE::Geometry::FDynamicMesh3::DiscardVertexNormals

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 942 · prototype

```
void UE::Geometry::FDynamicMesh3::DiscardVertexNormals()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432807)

<a id="sym-1434923"></a>

## UE::Geometry::FDynamicMesh3::GetVertexNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 944 · function

```
FVector3f UE::Geometry::FDynamicMesh3::GetVertexNormal(int vID) const
```

AST · строки 944–953

```
946 Если (HasVertexNormals() == false)
948   Возвращает FVector3f::UnitY()
950 Вызывает checkSlow(IsVertex(vID))
951 Объявляет — const TDynamicVector<FVector3f>& Normals = VertexNormals.GetValue();
952 Возвращает Normals[vID]
```

<a id="sym-1434924"></a>

## UE::Geometry::FDynamicMesh3::SetVertexNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 955 · function

```
void UE::Geometry::FDynamicMesh3::SetVertexNormal(int vID,const FVector3f & vNewNormal)
```

AST · строки 955–963

```
957 Если (HasVertexNormals())
959   Вызывает checkSlow(IsVertex(vID))
960   Объявляет — TDynamicVector<FVector3f>& Normals = VertexNormals.GetValue();
961   Записывает в Normals[vID] значение vNewNormal
```

<a id="sym-1434925"></a>

## UE::Geometry::FDynamicMesh3::EnableVertexColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 965 · prototype

```
void UE::Geometry::FDynamicMesh3::EnableVertexColors(const FVector3f & InitialColor)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432808)

<a id="sym-1434926"></a>

## UE::Geometry::FDynamicMesh3::DiscardVertexColors

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 966 · prototype

```
void UE::Geometry::FDynamicMesh3::DiscardVertexColors()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432809)

<a id="sym-1434927"></a>

## UE::Geometry::FDynamicMesh3::GetVertexColor

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 969 · function

```
FVector3f UE::Geometry::FDynamicMesh3::GetVertexColor(int vID) const
```

AST · строки 969–979

```
971 Если (HasVertexColors() == false)
973   Возвращает FVector3f::One()
975 Вызывает checkSlow(IsVertex(vID))
977 Объявляет — const TDynamicVector<FVector3f>& Colors = VertexColors.GetValue();
978 Возвращает Colors[vID]
```

<a id="sym-1434928"></a>

## UE::Geometry::FDynamicMesh3::SetVertexColor

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 981 · function

```
void UE::Geometry::FDynamicMesh3::SetVertexColor(int vID,const FVector3f & vNewColor)
```

AST · строки 981–989

```
983 Если (HasVertexColors())
985   Вызывает checkSlow(IsVertex(vID))
986   Объявляет — TDynamicVector<FVector3f>& Colors = VertexColors.GetValue();
987   Записывает в Colors[vID] значение vNewColor
```

<a id="sym-1434929"></a>

## UE::Geometry::FDynamicMesh3::EnableVertexUVs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 991 · prototype

```
void UE::Geometry::FDynamicMesh3::EnableVertexUVs(const FVector2f & InitialUV)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432810)

<a id="sym-1434930"></a>

## UE::Geometry::FDynamicMesh3::DiscardVertexUVs

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 992 · prototype

```
void UE::Geometry::FDynamicMesh3::DiscardVertexUVs()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432811)

<a id="sym-1434931"></a>

## UE::Geometry::FDynamicMesh3::GetVertexUV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 994 · function

```
FVector2f UE::Geometry::FDynamicMesh3::GetVertexUV(int vID) const
```

AST · строки 994–1003

```
996 Если (HasVertexUVs() == false)
998   Возвращает FVector2f::Zero()
1000 Вызывает checkSlow(IsVertex(vID))
1001 Объявляет — const TDynamicVector<FVector2f>& UVs = VertexUVs.GetValue();
1002 Возвращает UVs[vID]
```

<a id="sym-1434932"></a>

## UE::Geometry::FDynamicMesh3::SetVertexUV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1005 · function

```
void UE::Geometry::FDynamicMesh3::SetVertexUV(int vID,const FVector2f & vNewUV)
```

AST · строки 1005–1013

```
1007 Если (HasVertexUVs())
1009   Вызывает checkSlow(IsVertex(vID))
1010   Объявляет — TDynamicVector<FVector2f>& UVs = VertexUVs.GetValue();
1011   Записывает в UVs[vID] значение vNewUV
```

<a id="sym-1434933"></a>

## UE::Geometry::FDynamicMesh3::EnableTriangleGroups

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1015 · prototype

```
void UE::Geometry::FDynamicMesh3::EnableTriangleGroups(int InitialGroupID=0)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432812)

<a id="sym-1434934"></a>

## UE::Geometry::FDynamicMesh3::DiscardTriangleGroups

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1016 · prototype

```
void UE::Geometry::FDynamicMesh3::DiscardTriangleGroups()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432813)

<a id="sym-1434935"></a>

## UE::Geometry::FDynamicMesh3::AllocateTriangleGroup

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1018 · function

```
int UE::Geometry::FDynamicMesh3::AllocateTriangleGroup()
```

AST · строки 1018–1021

```
1020 Возвращает GroupIDCounter++
```

<a id="sym-1434936"></a>

## UE::Geometry::FDynamicMesh3::GetTriangleGroup

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1023 · function

```
int UE::Geometry::FDynamicMesh3::GetTriangleGroup(int tID) const
```

AST · строки 1023–1027

```
1025 Возвращает (HasTriangleGroups() == false) ? -1 : (TriangleRefCounts.IsValid(tID) ? TriangleGroups.GetValue()[tID] : 0)
```

<a id="sym-1434937"></a>

## UE::Geometry::FDynamicMesh3::SetTriangleGroup

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1029 · function

```
void UE::Geometry::FDynamicMesh3::SetTriangleGroup(int tid,int group_id)
```

AST · строки 1029–1037

```
1031 Если (HasTriangleGroups())
1033   Вызывает checkSlow(IsTriangle(tid))
1034   Записывает в TriangleGroups.GetValue()[tid] значение group_id
1035   Записывает в GroupIDCounter значение FMath::Max(GroupIDCounter, group_id + 1)
```

<a id="sym-1434938"></a>

## UE::Geometry::FDynamicMesh3::Attributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1039 · function

```
FDynamicMeshAttributeSet * UE::Geometry::FDynamicMesh3::Attributes()
```

AST · строки 1039–1042

```
1041 Возвращает HasAttributes() ? AttributeSet.Get() : nullptr
```

<a id="sym-1434939"></a>

## UE::Geometry::FDynamicMesh3::Attributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1043 · function

```
const FDynamicMeshAttributeSet * UE::Geometry::FDynamicMesh3::Attributes() const
```

AST · строки 1043–1046

```
1045 Возвращает HasAttributes() ? AttributeSet.Get() : nullptr
```

<a id="sym-1434940"></a>

## UE::Geometry::FDynamicMesh3::EnableAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1048 · prototype

```
void UE::Geometry::FDynamicMesh3::EnableAttributes()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432814)

<a id="sym-1434941"></a>

## UE::Geometry::FDynamicMesh3::DiscardAttributes

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1049 · prototype

```
void UE::Geometry::FDynamicMesh3::DiscardAttributes()
```

[Разбор связанной реализации](symbols-1433.md#sym-1432815)

<a id="sym-1434942"></a>

## UE::Geometry::FDynamicMesh3::IsBoundaryEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1057 · function

```
bool UE::Geometry::FDynamicMesh3::IsBoundaryEdge(int EdgeID) const
```

AST · строки 1057–1061

```
1059 Вызывает checkSlow(IsEdge(EdgeID))
1060 Возвращает Edges[EdgeID].Tri[1] == InvalidID
```

<a id="sym-1434943"></a>

## UE::Geometry::FDynamicMesh3::IsBoundaryVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1064 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsBoundaryVertex(int VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432897)

Комментарий исходника

```
Returns true if the vertex is part of any boundary edges
```

<a id="sym-1434944"></a>

## UE::Geometry::FDynamicMesh3::IsBoundaryTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1067 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsBoundaryTriangle(int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432898)

Комментарий исходника

```
Returns true if any edge of triangle is a boundary edge
```

<a id="sym-1434945"></a>

## UE::Geometry::FDynamicMesh3::FindEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1070 · prototype

```
int UE::Geometry::FDynamicMesh3::FindEdge(int VertexA,int VertexB) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432842)

Комментарий исходника

```
Find id of edge connecting A and B
```

<a id="sym-1434946"></a>

## UE::Geometry::FDynamicMesh3::FindEdgeFromTri

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1073 · prototype

```
int UE::Geometry::FDynamicMesh3::FindEdgeFromTri(int VertexA,int VertexB,int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432844)

Комментарий исходника

```
Find edgeid for edge [a,b] from triangle that contains the edge. Faster than FindEdge() because it is constant-time.
```

<a id="sym-1434947"></a>

## UE::Geometry::FDynamicMesh3::FindEdgeFromTriPair

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1076 · prototype

```
int UE::Geometry::FDynamicMesh3::FindEdgeFromTriPair(int TriangleA,int TriangleB) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432845)

Комментарий исходника

```
Find edgeid for edge connecting two triangles
```

<a id="sym-1434948"></a>

## UE::Geometry::FDynamicMesh3::FindTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1079 · prototype

```
int UE::Geometry::FDynamicMesh3::FindTriangle(int A,int B,int C) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432907)

Комментарий исходника

```
Find triangle made up of any permutation of vertices [a,b,c]
```

<a id="sym-1434949"></a>

## UE::Geometry::FDynamicMesh3::GetEdgeOpposingV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1085 · prototype

```
FIndex2i UE::Geometry::FDynamicMesh3::GetEdgeOpposingV(int EdgeID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432883)

Комментарий исходника

```
If edge has vertices [a,b], and is connected two triangles [a,b,c] and [a,b,d],
this returns [c,d], or [c,InvalidID] for a boundary edge
```

<a id="sym-1434950"></a>

## UE::Geometry::FDynamicMesh3::GetVtxNbrhood

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1090 · prototype

```
void UE::Geometry::FDynamicMesh3::GetVtxNbrhood(int EdgeID,int VertexID,int & OtherVertOut,int & OppVert1Out,int & OppVert2Out,int & Tri1Out,int & Tri2Out) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432887)

Комментарий исходника

```
Given an edge and vertex on that edge, returns other vertex of edge, the two opposing verts, and the two connected triangles (OppVert2Out and Tri2Out are be InvalidID for boundary edge)
```

<a id="sym-1434951"></a>

## UE::Geometry::FDynamicMesh3::GetVtxBoundaryEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1097 · prototype

```
int UE::Geometry::FDynamicMesh3::GetVtxBoundaryEdges(int VertexID,int & Edge0Out,int & Edge1Out) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432884)

Комментарий исходника

```
Returns count of boundary edges at vertex, and the first two boundary
edges if found. If return is > 2, call GetAllVtxBoundaryEdges
```

<a id="sym-1434952"></a>

## UE::Geometry::FDynamicMesh3::GetAllVtxBoundaryEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1107 · prototype

```
int UE::Geometry::FDynamicMesh3::GetAllVtxBoundaryEdges(int VertexID,ArrayType & EdgeListOut) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432885)

Комментарий исходника

```
Find edge ids of boundary edges connected to vertex.
@param vID Vertex ID
@param EdgeListOut boundary edge IDs are appended to this list
@return count of number of elements of e that were filled
Note: ArrayType must by TArray<int> or FLocalIntArray
```

<a id="sym-1434953"></a>

## UE::Geometry::FDynamicMesh3::GetVtxTriangleCount

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1112 · prototype

```
int UE::Geometry::FDynamicMesh3::GetVtxTriangleCount(int VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432888)

Комментарий исходника

```
return # of triangles attached to vID, or -1 if invalid vertex
```

<a id="sym-1434954"></a>

## UE::Geometry::FDynamicMesh3::GetVtxTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1119 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::GetVtxTriangles(int VertexID,ArrayType & TrianglesOut) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432891)

Комментарий исходника

```
Get triangle one-ring at vertex.
Note: ArrayType must by TArray<int> or FLocalIntArray
```

<a id="sym-1434955"></a>

## UE::Geometry::FDynamicMesh3::GetVtxSingleTriangle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1125 · prototype

```
int UE::Geometry::FDynamicMesh3::GetVtxSingleTriangle(int VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432890)

Комментарий исходника

```
@return Triangle ID for a single triangle connected to VertexID, or InvalidID if VertexID does not exist or has no attached triangles
```

<a id="sym-1434956"></a>

## UE::Geometry::FDynamicMesh3::GetVtxContiguousTriangles

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1136 · prototype

```
EMeshResult UE::Geometry::FDynamicMesh3::GetVtxContiguousTriangles(int VertexID,IntArrayType & TrianglesOut,IntArrayType & ContiguousGroupLengths,BoolArrayType & GroupIsLoop) const
```

Комментарий исходника

```
Get triangles connected to vertex in contiguous order, with multiple groups if vertex is a bowtie.
@param VertexID Vertex ID to search around
@param TrianglesOut All triangles connected to the vertex, in contiguous order; if there are multiple contiguous groups they are packed one after another
@param ContiguousGroupLengths Lengths of contiguous groups packed into TrianglesOut (if not a bowtie, this will just be a length-one array w/ {TrianglesOut.Num()})
@param GroupIsLoop Indicates whether each contiguous group is a loop (first triangle connected to last) or not
Note: ArrayTypes must by TArray<int>/<bool> or FLocalIntArray/FLocalBoolArry
```

<a id="sym-1434957"></a>

## UE::Geometry::FDynamicMesh3::IsGroupBoundaryEdge

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1140 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsGroupBoundaryEdge(int EdgeID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432900)

Комментарий исходника

```
Returns true if the two triangles connected to edge have different group IDs
```

<a id="sym-1434958"></a>

## UE::Geometry::FDynamicMesh3::IsGroupBoundaryVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1143 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsGroupBoundaryVertex(int VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432901)

Комментарий исходника

```
Returns true if vertex has more than one tri group in its tri nbrhood
```

<a id="sym-1434959"></a>

## UE::Geometry::FDynamicMesh3::IsGroupJunctionVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1146 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsGroupJunctionVertex(int VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432902)

Комментарий исходника

```
Returns true if more than two group boundary edges meet at vertex (ie 3+ groups meet at this vertex)
```

<a id="sym-1434960"></a>

## UE::Geometry::FDynamicMesh3::GetVertexGroups

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1149 · prototype

```
bool UE::Geometry::FDynamicMesh3::GetVertexGroups(int VertexID,FIndex4i & GroupsOut) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432903)

Комментарий исходника

```
Returns up to 4 group IDs at vertex. Returns false if > 4 encountered
```

<a id="sym-1434961"></a>

## UE::Geometry::FDynamicMesh3::GetAllVertexGroups

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1153 · prototype

```
bool UE::Geometry::FDynamicMesh3::GetAllVertexGroups(int VertexID,ArrayType & GroupsOut) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432904)

Комментарий исходника

```
Returns all group IDs at vertex. ArrayType must by TArray<int> or FLocalIntArray
```

<a id="sym-1434962"></a>

## UE::Geometry::FDynamicMesh3::IsBowtieVertex

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1156 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsBowtieVertex(int VertexID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432906)

Комментарий исходника

```
returns true if vID is a "bowtie" vertex, ie multiple disjoint triangle sets in one-ring
```

<a id="sym-1434963"></a>

## UE::Geometry::FDynamicMesh3::IsCompact

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1159 · function

```
bool UE::Geometry::FDynamicMesh3::IsCompact() const
```

AST · строки 1159–1162

```
1161 Возвращает VertexRefCounts.IsDense() && EdgeRefCounts.IsDense() && TriangleRefCounts.IsDense()
```

<a id="sym-1434964"></a>

## UE::Geometry::FDynamicMesh3::IsCompactV

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1165 · function

```
bool UE::Geometry::FDynamicMesh3::IsCompactV() const
```

Возвращает результат VertexRefCounts.IsDense без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1168

```
1167 Возвращает VertexRefCounts.IsDense()
```

<a id="sym-1434965"></a>

## UE::Geometry::FDynamicMesh3::IsCompactT

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1171 · function

```
bool UE::Geometry::FDynamicMesh3::IsCompactT() const
```

Возвращает результат TriangleRefCounts.IsDense без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1171–1174

```
1173 Возвращает TriangleRefCounts.IsDense()
```

<a id="sym-1434966"></a>

## UE::Geometry::FDynamicMesh3::CompactMetric

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1177 · function

```
double UE::Geometry::FDynamicMesh3::CompactMetric() const
```

AST · строки 1177–1180

```
1179 Возвращает ((double)VertexCount() / (double)MaxVertexID() + (double)TriangleCount() / (double)MaxTriangleID()) * 0.5
```

<a id="sym-1434967"></a>

## UE::Geometry::FDynamicMesh3::IsClosed

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1183 · prototype

```
bool UE::Geometry::FDynamicMesh3::IsClosed() const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432915)

Комментарий исходника

```
@return true if mesh has no boundary edges
```

<a id="sym-1434968"></a>

## UE::Geometry::FDynamicMesh3::GetBounds

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1191 · prototype

```
FAxisAlignedBox3d UE::Geometry::FDynamicMesh3::GetBounds(bool bParallel=false) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432908)

Комментарий исходника

```
Returns bounding box of all mesh vertices (including unreferenced vertices)
```

<a id="sym-1434969"></a>

## UE::Geometry::FDynamicMesh3::GetBoundsForVertexSelection

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1194 · prototype

```
FAxisAlignedBox3d UE::Geometry::FDynamicMesh3::GetBoundsForVertexSelection(TConstArrayView<int32> VertexIDs) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432910)

Комментарий исходника

```
Returns bounding box of all selected mesh vertices. Will use a chunked parallel implementation for larger selections.
```

<a id="sym-1434970"></a>

## UE::Geometry::FDynamicMesh3::GetBoundsForTriangleSelection

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1197 · prototype

```
FAxisAlignedBox3d UE::Geometry::FDynamicMesh3::GetBoundsForTriangleSelection(TConstArrayView<int32> TriangleIDs) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432912)

Комментарий исходника

```
Returns bounding box of all selected mesh triangles. Will use a chunked parallel implementation for larger selections.
```

<a id="sym-1434971"></a>

## UE::Geometry::FDynamicMesh3::GetVertexFrame

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1208 · prototype

```
FFrame3d UE::Geometry::FDynamicMesh3::GetVertexFrame(int VertexID,bool bFrameNormalY=false,FVector3d * UseNormal=nullptr) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432919)

Комментарий исходника

```
Compute a normal/tangent frame at vertex that is "stable" as long as
the mesh topology doesn't change, meaning that one axis of the frame
will be computed from projection of outgoing edge. 
By default, frame.Z is normal, and .X points along mesh edge.
Requires that VertexNormals are available, or UseNormal != nullptr, otherwise returns default Frame3d
@param bFrameNormalY if true, then frame.Y is normal (X still points along mesh edge)
@param UseNormal if defined, this normal is used instead of VertexNormals normal
```

<a id="sym-1434972"></a>

## UE::Geometry::FDynamicMesh3::GetTriNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1211 · prototype

```
FVector3d UE::Geometry::FDynamicMesh3::GetTriNormal(int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432920)

Комментарий исходника

```
Calculate face normal of triangle
```

<a id="sym-1434973"></a>

## UE::Geometry::FDynamicMesh3::GetTriArea

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1214 · prototype

```
double UE::Geometry::FDynamicMesh3::GetTriArea(int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432921)

Комментарий исходника

```
Calculate area triangle
```

<a id="sym-1434974"></a>

## UE::Geometry::FDynamicMesh3::GetTriInfo

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1221 · prototype

```
void UE::Geometry::FDynamicMesh3::GetTriInfo(int TriangleID,FVector3d & Normal,double & Area,FVector3d & Centroid) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432922)

Комментарий исходника

```
Compute triangle normal, area, and centroid all at once. Re-uses vertex
lookups and computes normal & area simultaneously. *However* does not produce
the same normal/area as separate calls, because of this.
```

<a id="sym-1434975"></a>

## UE::Geometry::FDynamicMesh3::GetTriCentroid

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1224 · prototype

```
FVector3d UE::Geometry::FDynamicMesh3::GetTriCentroid(int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432925)

Комментарий исходника

```
Compute centroid of triangle
```

<a id="sym-1434976"></a>

## UE::Geometry::FDynamicMesh3::GetTriBaryPoint

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1227 · prototype

```
FVector3d UE::Geometry::FDynamicMesh3::GetTriBaryPoint(int TriangleID,double Bary0,double Bary1,double Bary2) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432923)

Комментарий исходника

```
Interpolate vertex positions of triangle using barycentric coordinates
```

<a id="sym-1434977"></a>

## UE::Geometry::FDynamicMesh3::GetTriBaryNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1230 · prototype

```
FVector3d UE::Geometry::FDynamicMesh3::GetTriBaryNormal(int TriangleID,double Bary0,double Bary1,double Bary2) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432924)

Комментарий исходника

```
Interpolate vertex normals of triangle using barycentric coordinates
```

<a id="sym-1434978"></a>

## UE::Geometry::FDynamicMesh3::GetTriBaryPoint

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1233 · prototype

```
void UE::Geometry::FDynamicMesh3::GetTriBaryPoint(int TriangleID,double Bary0,double Bary1,double Bary2,FVertexInfo & VertInfo) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432926)

Комментарий исходника

```
Compute interpolated vertex attributes at point of triangle
```

<a id="sym-1434979"></a>

## UE::Geometry::FDynamicMesh3::GetTriBounds

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1236 · prototype

```
FAxisAlignedBox3d UE::Geometry::FDynamicMesh3::GetTriBounds(int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432927)

Комментарий исходника

```
Construct bounding box of triangle as efficiently as possible
```

<a id="sym-1434980"></a>

## UE::Geometry::FDynamicMesh3::GetTriFrame

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1239 · prototype

```
FFrame3d UE::Geometry::FDynamicMesh3::GetTriFrame(int TriangleID,int Edge=0) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432928)

Комментарий исходника

```
Construct stable frame at triangle centroid, where frame.Z is face normal, and frame.X is aligned with edge nEdge of triangle.
```

<a id="sym-1434981"></a>

## UE::Geometry::FDynamicMesh3::GetTriSolidAngle

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1242 · prototype

```
double UE::Geometry::FDynamicMesh3::GetTriSolidAngle(int TriangleID,const FVector3d & p) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432929)

Комментарий исходника

```
Compute solid angle of oriented triangle tID relative to point p - see WindingNumber()
```

<a id="sym-1434982"></a>

## UE::Geometry::FDynamicMesh3::GetTriInternalAngleR

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1245 · prototype

```
double UE::Geometry::FDynamicMesh3::GetTriInternalAngleR(int TriangleID,int i) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432930)

Комментарий исходника

```
Compute internal angle at vertex i of triangle (where i is 0,1,2);
```

<a id="sym-1434983"></a>

## UE::Geometry::FDynamicMesh3::GetTriInternalAnglesR

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1248 · prototype

```
FVector3d UE::Geometry::FDynamicMesh3::GetTriInternalAnglesR(int TriangleID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432931)

Комментарий исходника

```
Compute internal angles at all vertices of triangle
```

<a id="sym-1434984"></a>

## UE::Geometry::FDynamicMesh3::GetEdgeNormal

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1251 · prototype

```
FVector3d UE::Geometry::FDynamicMesh3::GetEdgeNormal(int EdgeID) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432916)

Комментарий исходника

```
Returns average normal of connected face normals
```

<a id="sym-1434985"></a>

## UE::Geometry::FDynamicMesh3::GetEdgePoint

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1254 · prototype

```
FVector3d UE::Geometry::FDynamicMesh3::GetEdgePoint(int EdgeID,double ParameterT) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432917)

Комментарий исходника

```
Get point along edge, t clamped to range [0,1]
```

<a id="sym-1434986"></a>

## UE::Geometry::FDynamicMesh3::GetVtxOneRingCentroid

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1260 · prototype

```
void UE::Geometry::FDynamicMesh3::GetVtxOneRingCentroid(int VertexID,FVector3d & CentroidOut) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432918)

Комментарий исходника

```
Fastest possible one-ring centroid. This is used inside many other algorithms
so it helps to have it be maximally efficient
```

<a id="sym-1434987"></a>

## UE::Geometry::FDynamicMesh3::CalculateWindingNumber

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1268 · prototype

```
double UE::Geometry::FDynamicMesh3::CalculateWindingNumber(const FVector3d & QueryPoint) const
```

[Разбор связанной реализации](symbols-1433.md#sym-1432932)

Комментарий исходника

```
Compute mesh winding number, from Jacobson et. al., Robust Inside-Outside Segmentation using Generalized Winding Numbers
http://igl.ethz.ch/projects/winding-number/
returns ~0 for points outside a closed, consistently oriented mesh, and a positive or negative integer
for points inside, with value > 1 depending on how many "times" the point inside the mesh (like in 2D polygon winding)
```

<a id="sym-1434988"></a>

## UE::Geometry::FDynamicMesh3::GetVerticesBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1274 · function

```
const TDynamicVector<FVector3d> & UE::Geometry::FDynamicMesh3::GetVerticesBuffer() const
```

Границы Ctags · строки 1274–1277

```
1276 Возвращает Vertices
```

<a id="sym-1434989"></a>

## UE::Geometry::FDynamicMesh3::GetVerticesRefCounts

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1278 · function

```
const FRefCountVector & UE::Geometry::FDynamicMesh3::GetVerticesRefCounts() const
```

Границы Ctags · строки 1278–1281

```
1280 Возвращает VertexRefCounts
```

<a id="sym-1434990"></a>

## UE::Geometry::FDynamicMesh3::GetNormalsBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1282 · function

```
const TDynamicVector<FVector3f> * UE::Geometry::FDynamicMesh3::GetNormalsBuffer() const
```

AST · строки 1282–1285

```
1284 Возвращает HasVertexNormals() ? &VertexNormals.GetValue() : nullptr
```

<a id="sym-1434991"></a>

## UE::Geometry::FDynamicMesh3::GetColorsBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1286 · function

```
const TDynamicVector<FVector3f> * UE::Geometry::FDynamicMesh3::GetColorsBuffer() const
```

AST · строки 1286–1289

```
1288 Возвращает HasVertexColors() ? &VertexColors.GetValue() : nullptr
```

<a id="sym-1434992"></a>

## UE::Geometry::FDynamicMesh3::GetUVBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1290 · function

```
const TDynamicVector<FVector2f> * UE::Geometry::FDynamicMesh3::GetUVBuffer() const
```

AST · строки 1290–1293

```
1292 Возвращает HasVertexUVs() ? &VertexUVs.GetValue() : nullptr
```

<a id="sym-1434993"></a>

## UE::Geometry::FDynamicMesh3::GetTrianglesBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1294 · function

```
const TDynamicVector<FIndex3i> & UE::Geometry::FDynamicMesh3::GetTrianglesBuffer() const
```

Границы Ctags · строки 1294–1297

```
1296 Возвращает Triangles
```

<a id="sym-1434994"></a>

## UE::Geometry::FDynamicMesh3::GetTrianglesRefCounts

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1298 · function

```
const FRefCountVector & UE::Geometry::FDynamicMesh3::GetTrianglesRefCounts() const
```

Границы Ctags · строки 1298–1301

```
1300 Возвращает TriangleRefCounts
```

<a id="sym-1434995"></a>

## UE::Geometry::FDynamicMesh3::GetTriangleGroupsBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1302 · function

```
const TDynamicVector<int> * UE::Geometry::FDynamicMesh3::GetTriangleGroupsBuffer() const
```

AST · строки 1302–1305

```
1304 Возвращает HasTriangleGroups() ? &TriangleGroups.GetValue() : nullptr
```

<a id="sym-1434996"></a>

## UE::Geometry::FDynamicMesh3::GetEdgesBuffer

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1306 · function

```
const TDynamicVector<FEdge> & UE::Geometry::FDynamicMesh3::GetEdgesBuffer() const
```

Границы Ctags · строки 1306–1309

```
1308 Возвращает Edges
```

<a id="sym-1434997"></a>

## UE::Geometry::FDynamicMesh3::GetEdgesRefCounts

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1310 · function

```
const FRefCountVector & UE::Geometry::FDynamicMesh3::GetEdgesRefCounts() const
```

Границы Ctags · строки 1310–1313

```
1312 Возвращает EdgeRefCounts
```

<a id="sym-1434998"></a>

## UE::Geometry::FDynamicMesh3::GetVertexEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1314 · function

```
const FSmallListSet & UE::Geometry::FDynamicMesh3::GetVertexEdges() const
```

Границы Ctags · строки 1314–1317

```
1316 Возвращает VertexEdgeLists
```

<a id="sym-1434999"></a>

## UE::Geometry::FDynamicMesh3::GetTriangleEdges

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1318 · function

```
const TDynamicVector<FIndex3i> & UE::Geometry::FDynamicMesh3::GetTriangleEdges() const
```

Границы Ctags · строки 1318–1321

```
1320 Возвращает TriangleEdges
```

<a id="sym-1435000"></a>

## UE::Geometry::FDynamicMesh3::CompactInPlace

Source/Runtime/GeometryCore/Public/DynamicMesh/DynamicMesh3.h, строка 1332 · prototype

```
void UE::Geometry::FDynamicMesh3::CompactInPlace(FCompactMaps * CompactInfo=nullptr)
```

[Разбор связанной реализации](symbols-1433.md#sym-1432856)

Комментарий исходника

```
Compact mesh in-place, by moving vertices around and rewriting indices.
Should be faster if the amount of compacting is not too significant, and is useful in some places.

@param CompactInfo if not nullptr, will be filled with mapping indicating how vertex and triangle IDs were changed during compaction
```

