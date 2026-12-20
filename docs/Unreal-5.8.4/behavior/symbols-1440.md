# Записи 1439001–1440000

[По модулям](README.md) · [Предыдущий том](symbols-1439.md) · [Следующий том](symbols-1441.md)

<a id="sym-1439001"></a>

## UE::Geometry::Clamp

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 185 · function

```
TAffine<T,Num> UE::Geometry::Clamp(const TAffine<T,Num> & x,T Min,T Max)
```

AST · строки 185–211

```
188 Объявляет — T xMin = x.GetMin();
189 Объявляет — T xMax = x.GetMax();
190 Объявляет — T FuncMin = FMath::Clamp( xMin, Min, Max );
191 Объявляет — T FuncMax = FMath::Clamp( xMax, Min, Max );
193 Если ( Min <= xMin && xMax <= Max )
194   Возвращает x
195 Если ( xMax <= Min )
196   Возвращает TAffine< T, Num >( Min )
197 Если ( xMin >= Max )
198   Возвращает TAffine< T, Num >( Max )
200 Объявляет — T Alpha = ( FuncMax - FuncMin ) / ( xMax - xMin );
201 Объявляет — T Gamma = T(0.5) * ( T(1.) - Alpha ) * ( FuncMax + FuncMin );
202 Объявляет — T Delta = ( T(1.) - Alpha ) * FuncMax - Gamma;
204 Объявляет — TAffine<T, Num > Result;
205 Записывает в Result.c значение Alpha * x.c + Gamma
206 Записывает в Result.K значение FMath::Abs( Alpha * x.K ) + Delta
207 Цикл — for( uint32 i = 0; i < Num; i++ )
208   Записывает в Result.e[i] значение Alpha * x.e[i]
210 Возвращает Result
```

<a id="sym-1439002"></a>

## UE::Geometry::InvSqrt

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 214 · function

```
TAffine<T,Num> UE::Geometry::InvSqrt(const TAffine<T,Num> & x)
```

AST · строки 214–234

```
217 Объявляет — T xMin = FMath::Max( T(1.e-4), x.GetMin() );
218 Объявляет — T xMax = FMath::Max( T(1.e-4), x.GetMax() );
219 Объявляет — T FuncMin = FMath::InvSqrt( xMin );
220 Объявляет — T FuncMax = FMath::InvSqrt( xMax );
222 Объявляет — T Alpha = -T(0.5) * FuncMax * FuncMax * FuncMax;
223 Объявляет — T Gamma = T(0.5) * ( FuncMin + FuncMax - Alpha * ( xMin + xMax ) );
224 Объявляет — T Delta = FMath::Abs( T(0.5) * ( FuncMin - FuncMax - Alpha * ( xMin - xMax ) ) );
226 Объявляет — TAffine< T, Num > Result;
227 Записывает в Result.c значение Alpha * x.c + Gamma
228 Записывает в Result.K значение FMath::Abs( Alpha * x.K ) + Delta
230 Цикл — for( uint32 i = 0; i < Num; i++ )
231   Записывает в Result.e[i] значение Alpha * x.e[i]
233 Возвращает Result
```

<a id="sym-1439003"></a>

## UE::Geometry::Normalize

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 237 · function

```
TAffine<T,Num> UE::Geometry::Normalize(const TAffine<T,Num> & x)
```

AST · строки 237–241

```
239 Операция — using FReal = typename T::FReal;
240 Возвращает x * InvSqrt( Clamp<FReal, Num>( x.SizeSquared(), FReal(1.e-4), FReal(1.0) ) )
```

<a id="sym-1439004"></a>

## UE::Geometry::TFeatureSensitivityRefinementCheck::TFeatureSensitivityRefinementCheck

Source/Runtime/GeometryCore/Public/Tessellation/FeatureAdaptive.h, строка 21 · function

```
UE::Geometry::TFeatureSensitivityRefinementCheck::TFeatureSensitivityRefinementCheck(const T InFeatureSensitivity,const T InFeatureSize,const Math::TVector<T> & V0,const Math::TVector<T> & V1,const Math::TVector<T> & V2)
```

AST · строки 21–32

```
25 Инициализирует — : Threshold(FMath::Max(T(1.) / (InFeatureSensitivity*T(0.5) + T(0.5)) - T(0.95), T(0.05))) , TriVertices{ V0, V1, V2 } , TriNormal( (V2-V0) ^ (V1-V0) ) , LSqN(TriNormal.SquaredLength()) , IncircleRadius(CalculateInRadius(V0, V1, V2)) , FeatureSize(InFeatureSize)
31 Пустое тело функции.
```

<a id="sym-1439005"></a>

## UE::Geometry::TFeatureSensitivityRefinementCheck::NeedsCheck

Source/Runtime/GeometryCore/Public/Tessellation/FeatureAdaptive.h, строка 34 · function

```
bool UE::Geometry::TFeatureSensitivityRefinementCheck::NeedsCheck() const
```

AST · строки 34–37

```
36 Возвращает (Threshold * FeatureSize < IncircleRadius * UE_PI)
```

<a id="sym-1439006"></a>

## UE::Geometry::TFeatureSensitivityRefinementCheck::CheckCriterion

Source/Runtime/GeometryCore/Public/Tessellation/FeatureAdaptive.h, строка 43 · function

```
bool UE::Geometry::TFeatureSensitivityRefinementCheck::CheckCriterion(const int32 LocalEdge,const UE::Math::TVector<T> & FarVertex) const
```

AST · строки 43–49

```
45 Объявляет — const Math::TVector<T> NT = (TriVertices[(LocalEdge + 1) % 3] - TriVertices[LocalEdge]) ^ (FarVertex - TriVertices[LocalEdge]);
46 Объявляет — const T LSqNT = NT.SquaredLength();
48 Возвращает ((TriNormal | NT) < FMath::Sqrt(LSqN * LSqNT) * FMath::Cos(Threshold * FeatureSize / IncircleRadius))
```

<a id="sym-1439007"></a>

## UE::Geometry::TFeatureSensitivityRefinementCheck::CalculateInRadius

Source/Runtime/GeometryCore/Public/Tessellation/FeatureAdaptive.h, строка 53 · function

```
T UE::Geometry::TFeatureSensitivityRefinementCheck::CalculateInRadius(const UE::Math::TVector<T> & V0,const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 53–59

```
55 Объявляет — const T EdgeLengths_D[] = { (V1 - V0).Size(), (V2 - V1).Size(), (V0 - V2).Size() };
56 Объявляет — const T SemiPerimeter = T(0.5) * (EdgeLengths_D[0] + EdgeLengths_D[1] + EdgeLengths_D[2]);
57 Объявляет — const T TriArea = FMath::Sqrt(FMath::Max(T(0.), SemiPerimeter * (SemiPerimeter - EdgeLengths_D[0]) * (SemiPerimeter - EdgeLengths_D[1]) * (SemiPerimeter - EdgeLengths_D[2])));
58 Возвращает TriArea / SemiPerimeter
```

<a id="sym-1439008"></a>

## UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::Reset

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 28 · function

```
void UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::Reset()
```

AST · строки 28–33

```
30 Записывает в SplitMask значение 0
31 Вызывает GreenAdjMask.store(0)
32 Вызывает bClaimed.clear()
```

<a id="sym-1439009"></a>

## UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::IsSplit1

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 36 · function

```
bool UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::IsSplit1() const
```

AST · строки 36–39

```
38 Возвращает SplitMask == 1 || SplitMask == 2 || SplitMask == 4
```

<a id="sym-1439010"></a>

## UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::IsSplit2

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 42 · function

```
bool UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::IsSplit2() const
```

AST · строки 42–45

```
44 Возвращает SplitMask == 3 || SplitMask == 5 || SplitMask == 6
```

<a id="sym-1439011"></a>

## UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::IsSplit3

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 48 · function

```
bool UE::Geometry::TParallelAdaptiveRefinement::FTriSplitRecord::IsSplit3() const
```

Результат определяет оператор == для левого операнда SplitMask и правого операнда 7.

AST · строки 48–51

```
50 Возвращает SplitMask == 7
```

<a id="sym-1439012"></a>

## UE::Geometry::TParallelAdaptiveRefinement::FEdgeSplitRecord::Reset

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 56 · function

```
void UE::Geometry::TParallelAdaptiveRefinement::FEdgeSplitRecord::Reset()
```

AST · строки 56–66

```
58 Записывает в SplitVertex значение IndexConstants::InvalidID
59 Записывает в HalfEdges[0] значение FIndex2i(IndexConstants::InvalidID, IndexConstants::InvalidID)
60 Записывает в HalfEdges[1] значение FIndex2i(IndexConstants::InvalidID, IndexConstants::InvalidID)
61 Записывает в NewEdge значение IndexConstants::InvalidID
63 Вызывает bTagged.clear()
64 Вызывает EntryCountPreWrite.store(0)
65 Вызывает EntryCountPostWrite.store(0)
```

<a id="sym-1439013"></a>

## UE::Geometry::TParallelAdaptiveRefinement::FConcurrencyState::Resize

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 88 · function

```
void UE::Geometry::TParallelAdaptiveRefinement::FConcurrencyState::Resize(const int32 NumTris,const int32 NumEdges)
```

AST · строки 88–111

```
90 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("TParallelAdaptiveRefinement.FConcurrencyState.Resize")
92 Перебор — for (FTriSplitRecord& Record : TriSplitRecords)
94   Вызывает Record.Reset()
96 Если (NumTris > TriSplitRecords.Num())
98   Вызывает TriSplitRecords.AddDefaulted(NumTris - TriSplitRecords.Num())
100 Вызывает check(TriSplitRecords.Num() == NumTris)
102 Перебор — for (FEdgeSplitRecord &Record : EdgeSplitRecords)
104   Вызывает Record.Reset()
107 Если (NumEdges > EdgeSplitRecords.Num())
109   Вызывает EdgeSplitRecords.AddDefaulted(NumEdges - EdgeSplitRecords.Num())
```

<a id="sym-1439014"></a>

## UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 129 · function

```
UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement(MeshType & InMesh,RefinementPolicyType & InRefinementPolicy,const FOptions & InOptions)
```

AST · строки 129–411

```
133 Инициализирует — : Mesh(InMesh) , RefinementPolicy(InRefinementPolicy) , Options(InOptions)
137 Объявляет — const int ParallelForBatchSize = Options.ParallelForBatchSize;
138 Объявляет — const EParallelForFlags ParallelForFlags = ParallelForBatchSize > 0 ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread;
140 Объявляет — const int32 ReserveTriangles = 2 * Options.ReserveVertices;
141 Объявляет — const int32 ReserveEdges = 3 * Options.ReserveVertices;
143 Объявляет — FConcurrencyState ConcurrencyState;
144 Объявляет — TArray<int32> RefinementCand;
145 Объявляет — TArray<int32> TriSplitQueue;
146 Объявляет — TArray<int32> EdgeSplitRequests;
148 Вызывает RefinementCand.Reserve(ReserveTriangles)
149 Вызывает TriSplitQueue.Reserve(ReserveTriangles)
150 Вызывает EdgeSplitRequests.Reserve(ReserveEdges)
152 Вызывает ConcurrencyState.TriSplitRecords.Reserve(ReserveTriangles)
153 Вызывает ConcurrencyState.EdgeSplitRecords.Reserve(ReserveEdges)
155 Вызывает Mesh.ReserveVertices(Options.ReserveVertices)
156 Вызывает Mesh.ReserveTriangles(ReserveTriangles)
158 Вызывает RefinementCand.Init(0, Mesh.MaxTriID())
159 Цикл — for (int32 TriangleIdx(0); TriangleIdx<Mesh.MaxTriID(); ++TriangleIdx)
161   Записывает в RefinementCand[TriangleIdx] значение TriangleIdx
164 Объявляет — std::atomic<int32> NumRefinementCand(RefinementCand.Num());
166 Цикл — for (int32 Level(0); Level < 32; ++Level)
168   Если (NumRefinementCand.load() == 0)
169     Выходит из ближайшего цикла или switch — break;
173   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("TParallelAdaptiveRefinement.ResizeRequests")
175   Вызывает TriSplitQueue.SetNum(Mesh.MaxTriID())
176   Вызывает EdgeSplitRequests.SetNum(Mesh.EdgeCount())
177   Вызывает ConcurrencyState.Resize(Mesh.MaxTriID(), Mesh.EdgeCount())
180   Вызывает check(ConcurrencyState.TriSplitRecords.Num() == Mesh.MaxTriID())
182   Объявляет — std::atomic<int32> TriSplitQueueSize(0);
183   Объявляет — std::atomic<int32> NumEdgesToSplit(0);
185   Объявляет — auto TagForRefine = [&](const int32 Idx) { const int32 TriIndex = RefinementCand[Idx]; if (!Mesh.IsValidTri(TriIndex)) { return; } if (ShouldRefine(TriIndex, Level)) { if (!ConcurrencyState.TriSplitRecords[TriIndex].bClaimed.test_and_set()) { TriSplitQueue[TriSplitQueueSize.fetch_add(1, std::memory_order_relaxed)] = TriIndex; ConcurrencyState.TriSplitRecords[TriIndex].SplitMask = 7; for (int32 LocalEdgeIdx=0; LocalEdgeIdx<3; ++LocalEdgeIdx) { const int32 EdgeIdx = Mesh.GetEdgeIndex(TriIndex, LocalEdgeIdx); FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIdx]; // check whether this is the first time visiting this edge if (!Edge.bTagged.test_and_set(std::memory_order_relaxed)) { EdgeSplitRequests[ NumEdgesToSplit.fetch_add(1, std::memory_order_relaxed) ] = EdgeIdx; } } } if (Options.bApplyNeighborhoodRefinement) { // for more gradual mesh regularity, tag neighbors for refinement. for (int NbIdx=0; NbIdx<3; ++NbIdx) { const int32 AdjTriIndex = Mesh.GetAdjTriangle(TriIndex, NbIdx); if (AdjTriIndex != IndexConstants::InvalidID && RefinementPolicy.AllowRefine(AdjTriIndex, Level) && !ConcurrencyState.TriSplitRecords[AdjTriIndex].bClaimed.test_and_set()) { check(Mesh.IsValidTri(AdjTriIndex)); TriSplitQueue[TriSplitQueueSize.fetch_add(1, std::memory_order_relaxed)] = AdjTriIndex; ConcurrencyState.TriSplitRecords[AdjTriIndex].SplitMask = 7; for (int32 LocalEdgeIdx=0; LocalEdgeIdx<3; ++LocalEdgeIdx) { const int32 EdgeIdx = Mesh.GetEdgeIndex(AdjTriIndex, LocalEdgeIdx); FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIdx]; // check whether this is the first time visiting this edge if (!Edge.bTagged.test_and_set(std::memory_order_relaxed)) { EdgeSplitRequests[ NumEdgesToSplit.fetch_add(1, std::memory_order_relaxed) ] = EdgeIdx; } } } } } } };
246   Вызывает ParallelForTemplate( TEXT("TParallelAdaptiveRefinement.TagForRefine.PF"), NumRefinementCand.load(), ParallelForBatchSize, TagForRefine, ParallelForFlags )
248   Вызывает NumRefinementCand.store(0)
249   Если (TriSplitQueueSize.load() == 0)
251     Выходит из ближайшего цикла или switch — break;
254   Объявляет — std::atomic<int32> NumNewInteriorEdges(0);
255   Объявляет — std::atomic<int32> NumNewTriangles(0);
258   Вызывает ParallelFor( TEXT("TParallelAdaptiveRefinement.ResolveNeighbors.PF"), Mesh.MaxTriID(), ParallelForBatchSize, [&](const int32 TriIndex) { if (!Mesh.IsValidTri(TriIndex)) { return; } int32 SplitMask = ConcurrencyState.TriSplitRecords[TriIndex].SplitMask; if (SplitMask != 0) { check(SplitMask == 7); } else { for (int LocalEdgeIdx=0; LocalEdgeIdx<3; ++LocalEdgeIdx) { const int32 AdjTriIndex = Mesh.GetAdjTriangle(TriIndex, LocalEdgeIdx); if (AdjTriIndex != IndexConstants::InvalidID && ConcurrencyState.TriSplitRecords[AdjTriIndex].IsSplit3()) { SplitMask |= 1 << LocalEdgeIdx; } } } if (ConcurrencyState.TriSplitRecords[TriIndex].SplitMask == 0 && SplitMask != 0) { // record that this triangle needs to be split as a consequence as well TriSplitQueue[TriSplitQueueSize.fetch_add(1, std::memory_order_relaxed)] = TriIndex; } ConcurrencyState.TriSplitRecords[TriIndex].SplitMask = SplitMask; ConcurrencyState.TriSplitRecords[TriIndex].GreenAdjMask.store(uint16(0)); if (SplitMask == 7) { // full split NumNewInteriorEdges.fetch_add(3, std::memory_order_relaxed); NumNewTriangles.fetch_add(3, std::memory_order_relaxed); } else if (SplitMask == 1 || SplitMask == 2 || SplitMask == 4) { // green refinement NumNewInteriorEdges.fetch_add(1, std::memory_order_relaxed); NumNewTriangles.fetch_add(1, std::memory_order_relaxed); } else if (SplitMask != 0) { NumNewInteriorEdges.fetch_add(2, std::memory_order_relaxed); NumNewTriangles.fetch_add(2, std::memory_order_relaxed); } }, ParallelForFlags )
312   Вызывает ParallelFor( TEXT("TParallelAdaptiveRefinement.IdentifyGreenNeighbors.PF"), TriSplitQueueSize.load(), ParallelForBatchSize, [&](int32 Idx) { const int32 TriIndex = TriSplitQueue[Idx]; check(ConcurrencyState.TriSplitRecords[TriIndex].SplitMask != 0); if (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit1()) { // mark neighbors for (int32 NbIdx=0; NbIdx<3; ++NbIdx) { const TPair<int32,int32> TriEdge = Mesh.GetAdjEdge(TriIndex, NbIdx); if (TriEdge.Get<0>() != IndexConstants::InvalidID && ConcurrencyState.TriSplitRecords[TriEdge.Get<0>()].SplitMask != 0) { ConcurrencyState.TriSplitRecords[TriEdge.Get<0>()].GreenAdjMask.fetch_or(static_cast<uint16>(1u << TriEdge.Get<1>())); } } } }, ParallelForFlags)
332   Объявляет — int32 PrevEdgeCount, PrevVtxCount;
334   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("TParallelAdaptiveRefinement.GrowVerts")
336   Объявляет — const int32 NewVertexCount = NumEdgesToSplit.load();
337   Объявляет — const int32 NewEdgeCount = NewVertexCount + NumNewInteriorEdges.load();
339   Вызывает ConcurrencyState.EdgeCount.store(Mesh.EdgeCount() + NewVertexCount)
341   Записывает в PrevEdgeCount значение Mesh.AddEdges(NewEdgeCount)
342   Записывает в PrevVtxCount значение Mesh.AddVertices(NewVertexCount)
344   Вызывает ConcurrencyState.EdgeSplitRecords.AddDefaulted( NewEdgeCount )
345   Вызывает check(ConcurrencyState.EdgeSplitRecords.Num() == Mesh.EdgeCount())
347   Вызывает RefinementPolicy.AllocateVertices(NewVertexCount)
351   Вызывает ParallelForTemplate(TEXT("TParallelAdaptiveRefinement.MakeEdgeMidpoints.PF"), NumEdgesToSplit.load(), ParallelForBatchSize, [&](const int32 RequestIdx) { const int32 EdgeIndex = EdgeSplitRequests[RequestIdx]; FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIndex]; Edge.NewEdge = PrevEdgeCount + RequestIdx; Edge.SplitVertex = PrevVtxCount + RequestIdx; FIndex2i VertexIndices, Tris; Mesh.GetEdge(EdgeIndex, VertexIndices, Tris); Mesh.InterpolateVertex(0.5f, Edge.SplitVertex, EdgeIndex); RefinementPolicy.VertexAdded(Edge.SplitVertex, Tris); }, ParallelForFlags )
367   Вызывает ConcurrencyState.HalfEdgeCount.store(Mesh.HalfEdgeCount())
369   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("TParallelAdaptiveRefinement.GrowHalfEdges")
371   Вызывает Mesh.AddTriangles(NumNewTriangles.load())
372   Вызывает RefinementCand.AddDefaulted(NumNewTriangles.load())
376   Вызывает ParallelFor( TEXT("TParallelAdaptiveRefinement.RefineTri.PF"), TriSplitQueueSize.load(), ParallelForBatchSize, [&](int32 Idx) { const int32 TriIndex = TriSplitQueue[Idx]; check(ConcurrencyState.TriSplitRecords[TriIndex].SplitMask != 0); if (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit3()) { const int32 FirstNewTri = Split3(TriIndex, ConcurrencyState); // enqueue all 4 children as refinement candidates const int32 QueueIdx = NumRefinementCand.fetch_add(4, std::memory_order_relaxed); RefinementCand[QueueIdx+0] = FirstNewTri+0; RefinementCand[QueueIdx+1] = FirstNewTri+1; RefinementCand[QueueIdx+2] = FirstNewTri+2; RefinementCand[QueueIdx+3] = TriIndex; } else if (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit2()) { Split2(TriIndex, ConcurrencyState); } else if (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit1()) { Split1(TriIndex, ConcurrencyState); } // All triangle split records should be in clean state after this loop ConcurrencyState.TriSplitRecords[TriIndex].Reset(); }, ParallelForFlags )
405   Вызывает check(ConcurrencyState.HalfEdgeCount.load() == Mesh.HalfEdgeCount())
409   Вызывает TriSplitQueueSize.store(0)
```

<a id="sym-1439015"></a>

## UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0102

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 186 · function

```
UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0102(const int32 Idx)
```

Лямбда AST · строки 186–243

```
185 Захват лямбды — [&]
187 Объявляет — const int32 TriIndex = RefinementCand[Idx];
189 Если (!Mesh.IsValidTri(TriIndex))
191   Завершает вызов без значения
194 Если (ShouldRefine(TriIndex, Level))
196   Если (!ConcurrencyState.TriSplitRecords[TriIndex].bClaimed.test_and_set())
198     Записывает в TriSplitQueue[TriSplitQueueSize.fetch_add(1, std::memory_order_relaxed)] значение TriIndex
199     Записывает в ConcurrencyState.TriSplitRecords[TriIndex].SplitMask значение 7
201     Цикл — for (int32 LocalEdgeIdx=0; LocalEdgeIdx<3; ++LocalEdgeIdx)
203       Объявляет — const int32 EdgeIdx = Mesh.GetEdgeIndex(TriIndex, LocalEdgeIdx);
204       Объявляет — FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIdx];
207       Если (!Edge.bTagged.test_and_set(std::memory_order_relaxed))
209         Записывает в EdgeSplitRequests[ NumEdgesToSplit.fetch_add(1, std::memory_order_relaxed) ] значение EdgeIdx
214   Если (Options.bApplyNeighborhoodRefinement)
217     Цикл — for (int NbIdx=0; NbIdx<3; ++NbIdx)
219       Объявляет — const int32 AdjTriIndex = Mesh.GetAdjTriangle(TriIndex, NbIdx);
220       Если (AdjTriIndex != IndexConstants::InvalidID && RefinementPolicy.AllowRefine(AdjTriIndex, Level) && !ConcurrencyState.TriSplitRecords[AdjTriIndex].bClaimed.test_and_set())
223         Вызывает check(Mesh.IsValidTri(AdjTriIndex))
225         Записывает в TriSplitQueue[TriSplitQueueSize.fetch_add(1, std::memory_order_relaxed)] значение AdjTriIndex
226         Записывает в ConcurrencyState.TriSplitRecords[AdjTriIndex].SplitMask значение 7
228         Цикл — for (int32 LocalEdgeIdx=0; LocalEdgeIdx<3; ++LocalEdgeIdx)
230           Объявляет — const int32 EdgeIdx = Mesh.GetEdgeIndex(AdjTriIndex, LocalEdgeIdx);
231           Объявляет — FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIdx];
234           Если (!Edge.bTagged.test_and_set(std::memory_order_relaxed))
236             Записывает в EdgeSplitRequests[ NumEdgesToSplit.fetch_add(1, std::memory_order_relaxed) ] значение EdgeIdx
```

<a id="sym-1439016"></a>

## UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0202

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 259 · function

```
UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0202(const int32 TriIndex)
```

Лямбда AST · строки 259–309

```
258 Захват лямбды — [&]
260 Если (!Mesh.IsValidTri(TriIndex))
262   Завершает вызов без значения
265 Объявляет — int32 SplitMask = ConcurrencyState.TriSplitRecords[TriIndex].SplitMask;
267 Если (SplitMask != 0)
269   Вызывает check(SplitMask == 7)
271 Иначе
273   Цикл — for (int LocalEdgeIdx=0; LocalEdgeIdx<3; ++LocalEdgeIdx)
275     Объявляет — const int32 AdjTriIndex = Mesh.GetAdjTriangle(TriIndex, LocalEdgeIdx);
276     Если (AdjTriIndex != IndexConstants::InvalidID && ConcurrencyState.TriSplitRecords[AdjTriIndex].IsSplit3())
278       Обновляет SplitMask операцией |= с 1 << LocalEdgeIdx
283 Если (ConcurrencyState.TriSplitRecords[TriIndex].SplitMask == 0 && SplitMask != 0)
286   Записывает в TriSplitQueue[TriSplitQueueSize.fetch_add(1, std::memory_order_relaxed)] значение TriIndex
289 Записывает в ConcurrencyState.TriSplitRecords[TriIndex].SplitMask значение SplitMask
290 Вызывает ConcurrencyState.TriSplitRecords[TriIndex].GreenAdjMask.store(uint16(0))
292 Если (SplitMask == 7)
295   Вызывает NumNewInteriorEdges.fetch_add(3, std::memory_order_relaxed)
296   Вызывает NumNewTriangles.fetch_add(3, std::memory_order_relaxed)
298 Иначе
298   Если (SplitMask == 1 || SplitMask == 2 || SplitMask == 4)
301     Вызывает NumNewInteriorEdges.fetch_add(1, std::memory_order_relaxed)
302     Вызывает NumNewTriangles.fetch_add(1, std::memory_order_relaxed)
304   Иначе
304     Если (SplitMask != 0)
306       Вызывает NumNewInteriorEdges.fetch_add(2, std::memory_order_relaxed)
307       Вызывает NumNewTriangles.fetch_add(2, std::memory_order_relaxed)
```

<a id="sym-1439017"></a>

## UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0302

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 313 · function

```
UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0302(int32 Idx)
```

Лямбда AST · строки 313–329

```
312 Захват лямбды — [&]
314 Объявляет — const int32 TriIndex = TriSplitQueue[Idx];
315 Вызывает check(ConcurrencyState.TriSplitRecords[TriIndex].SplitMask != 0)
317 Если (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit1())
320   Цикл — for (int32 NbIdx=0; NbIdx<3; ++NbIdx)
322     Объявляет — const TPair<int32,int32> TriEdge = Mesh.GetAdjEdge(TriIndex, NbIdx);
323     Если (TriEdge.Get<0>() != IndexConstants::InvalidID && ConcurrencyState.TriSplitRecords[TriEdge.Get<0>()].SplitMask != 0)
325       Вызывает ConcurrencyState.TriSplitRecords[TriEdge.Get<0>()].GreenAdjMask.fetch_or(static_cast<uint16>(1u << TriEdge.Get<1>()))
```

<a id="sym-1439018"></a>

## UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0402

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 352 · function

```
UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0402(const int32 RequestIdx)
```

Лямбда AST · строки 352–365

```
351 Захват лямбды — [&]
353 Объявляет — const int32 EdgeIndex = EdgeSplitRequests[RequestIdx];
354 Объявляет — FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIndex];
356 Записывает в Edge.NewEdge значение PrevEdgeCount + RequestIdx
357 Записывает в Edge.SplitVertex значение PrevVtxCount + RequestIdx
359 Объявляет — FIndex2i VertexIndices, Tris;
361 Вызывает Mesh.GetEdge(EdgeIndex, VertexIndices, Tris)
362 Вызывает Mesh.InterpolateVertex(0.5f, Edge.SplitVertex, EdgeIndex)
363 Вызывает RefinementPolicy.VertexAdded(Edge.SplitVertex, Tris)
```

<a id="sym-1439019"></a>

## UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0502

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 377 · function

```
UE::Geometry::TParallelAdaptiveRefinement::TParallelAdaptiveRefinement::__anonffbdc7ae0502(int32 Idx)
```

Лямбда AST · строки 377–403

```
376 Захват лямбды — [&]
378 Объявляет — const int32 TriIndex = TriSplitQueue[Idx];
379 Вызывает check(ConcurrencyState.TriSplitRecords[TriIndex].SplitMask != 0)
381 Если (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit3())
383   Объявляет — const int32 FirstNewTri = Split3(TriIndex, ConcurrencyState);
386   Объявляет — const int32 QueueIdx = NumRefinementCand.fetch_add(4, std::memory_order_relaxed);
387   Записывает в RefinementCand[QueueIdx+0] значение FirstNewTri+0
388   Записывает в RefinementCand[QueueIdx+1] значение FirstNewTri+1
389   Записывает в RefinementCand[QueueIdx+2] значение FirstNewTri+2
390   Записывает в RefinementCand[QueueIdx+3] значение TriIndex
392 Иначе
392   Если (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit2())
394     Вызывает Split2(TriIndex, ConcurrencyState)
396   Иначе
396     Если (ConcurrencyState.TriSplitRecords[TriIndex].IsSplit1())
398       Вызывает Split1(TriIndex, ConcurrencyState)
402 Вызывает ConcurrencyState.TriSplitRecords[TriIndex].Reset()
```

<a id="sym-1439020"></a>

## UE::Geometry::TParallelAdaptiveRefinement::Split1

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 414 · function

```
void UE::Geometry::TParallelAdaptiveRefinement::Split1(int32 TriIndex,FConcurrencyState & ConcurrencyState)
```

AST · строки 414–530

```
416 Объявляет — const int32 SplitMask = ConcurrencyState.TriSplitRecords[TriIndex].SplitMask;
417 Вызывает check(ConcurrencyState.TriSplitRecords[TriIndex].IsSplit1())
420 Объявляет — int32 LocSplitEdge = 0;
421 Если (SplitMask == 2)
421   Записывает в LocSplitEdge значение 1
422 Иначе
422   Если (SplitMask == 4)
422     Записывает в LocSplitEdge значение 2
424 Объявляет — const int32 NextLocEdge = (LocSplitEdge+1)%3;
425 Объявляет — const int32 PrevLocEdge = (LocSplitEdge+2)%3;
427 Объявляет — const int32 EdgeIndices[3] = { Mesh.GetEdgeIndex(TriIndex, 0), Mesh.GetEdgeIndex(TriIndex, 1), Mesh.GetEdgeIndex(TriIndex, 2) };
431 Объявляет — const FIndex3i BaseTri = Mesh.GetTriangle(TriIndex);
433 Объявляет — const int32 SplitEdgeIdx = Mesh.GetEdgeIndex(TriIndex, LocSplitEdge);
434 Объявляет — const int32 SplitVertexIdx = ConcurrencyState.EdgeSplitRecords[SplitEdgeIdx].SplitVertex;
435 Вызывает check(SplitVertexIdx != IndexConstants::InvalidID)
437 Объявляет — const int32 AdjHalfEdges[3] = { Mesh.GetAdjHalfEdge(TriIndex, 0), Mesh.GetAdjHalfEdge(TriIndex, 1), Mesh.GetAdjHalfEdge(TriIndex, 2) };
441 Вызывает check(AdjHalfEdges[LocSplitEdge] != IndexConstants::InvalidID)
444 Объявляет — FIndex3i NewTri = BaseTri;
445 Записывает в NewTri[NextLocEdge] значение SplitVertexIdx
447 Вызывает Mesh.SetTriangle(TriIndex, NewTri, TriIndex)
450 Объявляет — const int32 HalfEdge = ConcurrencyState.HalfEdgeCount.fetch_add(3, std::memory_order_relaxed);
451 Вызывает check(HalfEdge + 2 < Mesh.MaxTriID() * 3)
455 Объявляет — const int32 NewTriIndex = HalfEdge / 3;
456 Вызывает Mesh.SetTriangle(NewTriIndex, FIndex3i(SplitVertexIdx, BaseTri[NextLocEdge], BaseTri[PrevLocEdge]), TriIndex)
459 Объявляет — const int32 NewEdgeIndex = ConcurrencyState.EdgeCount.fetch_add(1, std::memory_order_relaxed);
460 Вызывает check(NewEdgeIndex < Mesh.EdgeCount())
463 Вызывает Mesh.LinkEdge(HalfEdge + 2, TriIndex * 3 + NextLocEdge, NewEdgeIndex, IndexConstants::InvalidID)
465 Операция — struct FLinkTask { int32 HalfEdge; //< halfedge to relink int32 LocalEdge; //< local edge index int32 AdjHalfEdge; //< adjacent half-edge before the update int32 Edge; //< }
473 Объявляет — const FLinkTask LinkTasks[2] = { {TriIndex * 3 + PrevLocEdge, PrevLocEdge, AdjHalfEdges[PrevLocEdge], EdgeIndices[PrevLocEdge] }, {HalfEdge + 1 , NextLocEdge, AdjHalfEdges[NextLocEdge], EdgeIndices[NextLocEdge] } };
478 Перебор — for (const FLinkTask& LinkTask : LinkTasks )
482   Если (LinkTask.AdjHalfEdge == IndexConstants::InvalidID || !(ConcurrencyState.TriSplitRecords[TriIndex].GreenAdjMask.load() & static_cast<uint16>(1 << LinkTask.LocalEdge)))
484     Вызывает Mesh.LinkEdge(LinkTask.HalfEdge, LinkTask.AdjHalfEdge, LinkTask.Edge, LinkTask.Edge)
486   Иначе
488     Объявляет — FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[LinkTask.Edge];
489     Объявляет — const int32 EntryCountPreWrite = Edge.EntryCountPreWrite.fetch_add(1, std::memory_order_relaxed);
490     Вызывает check(EntryCountPreWrite < 2)
492     Записывает в Edge.HalfEdges[EntryCountPreWrite] значение FIndex2i( LinkTask.HalfEdge, IndexConstants::InvalidID )
494     Если (1 == Edge.EntryCountPostWrite.fetch_add(1, std::memory_order_acq_rel))
496       Вызывает check(Edge.HalfEdges[0][1] == IndexConstants::InvalidID)
497       Вызывает check(Edge.HalfEdges[1][1] == IndexConstants::InvalidID)
500       Вызывает Mesh.LinkEdge(Edge.HalfEdges[0][0], Edge.HalfEdges[1][0], LinkTask.Edge, LinkTask.Edge)
506 Объявляет — FIndex2i BoundaryHalfEdges = { 3 * TriIndex + LocSplitEdge, HalfEdge + 0 };
508 Объявляет — const int32 EdgeIdx = EdgeIndices[LocSplitEdge];
509 Объявляет — FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIdx];
511 Объявляет — const int32 EntryCountPreWrite = Edge.EntryCountPreWrite.fetch_add(1, std::memory_order_relaxed);
512 Вызывает check(EntryCountPreWrite < 2)
514 Записывает в Edge.HalfEdges[EntryCountPreWrite] значение BoundaryHalfEdges
518 Если (1 == Edge.EntryCountPostWrite.fetch_add(1, std::memory_order_acq_rel))
520   Вызывает check(Edge.HalfEdges[0][0] != IndexConstants::InvalidID)
521   Вызывает check(Edge.HalfEdges[0][1] != IndexConstants::InvalidID)
522   Вызывает check(Edge.HalfEdges[1][0] != IndexConstants::InvalidID)
523   Вызывает check(Edge.HalfEdges[1][1] != IndexConstants::InvalidID)
526   Вызывает Mesh.LinkEdge(Edge.HalfEdges[0][0], Edge.HalfEdges[1][1], EdgeIdx, EdgeIdx)
527   Вызывает Mesh.LinkEdge(Edge.HalfEdges[0][1], Edge.HalfEdges[1][0], Edge.NewEdge, EdgeIdx)
```

<a id="sym-1439021"></a>

## UE::Geometry::TParallelAdaptiveRefinement::Split2

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 533 · function

```
void UE::Geometry::TParallelAdaptiveRefinement::Split2(int32 TriIndex,FConcurrencyState & ConcurrencyState)
```

AST · строки 533–610

```
535 Объявляет — const FIndex3i BaseTri = Mesh.GetTriangle(TriIndex);
537 Объявляет — const int32 SplitMask = ConcurrencyState.TriSplitRecords[TriIndex].SplitMask;
539 Объявляет — int32 LocPreserveEdge = 0;
540 Если (SplitMask == 3)
541   Записывает в LocPreserveEdge значение 2
542 Иначе
542   Если (SplitMask == 5)
543     Записывает в LocPreserveEdge значение 1
544   Иначе
545     Вызывает check(SplitMask == 6)
546     Записывает в LocPreserveEdge значение 0
550 Объявляет — const int32 EdgeIndices[2] = { Mesh.GetEdgeIndex(TriIndex, (LocPreserveEdge+1)%3), Mesh.GetEdgeIndex(TriIndex, (LocPreserveEdge+2)%3) };
553 Объявляет — const int32 SplitVertexIdx0 = ConcurrencyState.EdgeSplitRecords[EdgeIndices[0]].SplitVertex;
554 Объявляет — const int32 SplitVertexIdx1 = ConcurrencyState.EdgeSplitRecords[EdgeIndices[1]].SplitVertex;
556 Объявляет — const int32 h0 = TriIndex * 3 + (LocPreserveEdge+0);
557 Объявляет — const int32 h1 = TriIndex * 3 + (LocPreserveEdge+1)%3;
558 Объявляет — const int32 h2 = TriIndex * 3 + (LocPreserveEdge+2)%3;
561 Объявляет — FIndex3i NewTri = BaseTri;
562 Записывает в NewTri[(LocPreserveEdge + 2) % 3] значение SplitVertexIdx1
563 Вызывает Mesh.SetTriangle(TriIndex, NewTri, TriIndex)
566 Объявляет — const int32 HalfEdge = ConcurrencyState.HalfEdgeCount.fetch_add(6, std::memory_order_relaxed);
567 Вызывает check(HalfEdge + 5 < Mesh.MaxTriID() * 3)
570 Объявляет — const int32 NewEdgeIndex = ConcurrencyState.EdgeCount.fetch_add(2, std::memory_order_relaxed);
573 Объявляет — const int32 NewTriIndex = HalfEdge / 3;
576 Вызывает Mesh.SetTriangle(NewTriIndex + 0, FIndex3i(BaseTri[(LocPreserveEdge + 2) % 3], SplitVertexIdx1, SplitVertexIdx0), TriIndex)
579 Вызывает Mesh.SetTriangle(NewTriIndex + 1, FIndex3i(SplitVertexIdx0, SplitVertexIdx1, BaseTri[(LocPreserveEdge + 1) % 3]), TriIndex)
582 Вызывает Mesh.LinkEdge(HalfEdge + 1, HalfEdge + 3, NewEdgeIndex , IndexConstants::InvalidID)
583 Вызывает Mesh.LinkEdge(HalfEdge + 4, h1 , NewEdgeIndex+1, IndexConstants::InvalidID)
585 Объявляет — const FIndex2i BoundaryHalfEdges[2] = { { HalfEdge + 5, HalfEdge + 2 }, { HalfEdge + 0, h2 } };
588 Цикл — for (int32 BoundaryIdx=0; BoundaryIdx<2; ++BoundaryIdx)
590   Объявляет — const int32 EdgeIdx = EdgeIndices[BoundaryIdx];
591   Объявляет — FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIdx];
593   Объявляет — const int32 EntryCountPreWrite = Edge.EntryCountPreWrite.fetch_add(1, std::memory_order_relaxed);
594   Записывает в Edge.HalfEdges[EntryCountPreWrite] значение BoundaryHalfEdges[BoundaryIdx]
598   Если (1 == Edge.EntryCountPostWrite.fetch_add(1, std::memory_order_acq_rel))
600     Вызывает check( Edge.HalfEdges[0][0] != IndexConstants::InvalidID )
601     Вызывает check( Edge.HalfEdges[0][1] != IndexConstants::InvalidID )
602     Вызывает check( Edge.HalfEdges[1][0] != IndexConstants::InvalidID )
603     Вызывает check( Edge.HalfEdges[1][1] != IndexConstants::InvalidID )
606     Вызывает Mesh.LinkEdge(Edge.HalfEdges[0][0], Edge.HalfEdges[1][1], EdgeIdx, EdgeIdx)
607     Вызывает Mesh.LinkEdge(Edge.HalfEdges[0][1], Edge.HalfEdges[1][0], Edge.NewEdge, EdgeIdx)
```

<a id="sym-1439022"></a>

## UE::Geometry::TParallelAdaptiveRefinement::Split3

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 614 · function

```
int32 UE::Geometry::TParallelAdaptiveRefinement::Split3(int32 TriIndex,FConcurrencyState & ConcurrencyState)
```

AST · строки 614–691

```
616 Объявляет — const FIndex3i BaseTri = Mesh.GetTriangle(TriIndex);
618 Объявляет — const int32 BaseEdgeIndices[3] = { Mesh.GetEdgeIndex(TriIndex, 0), Mesh.GetEdgeIndex(TriIndex, 1), Mesh.GetEdgeIndex(TriIndex, 2) };
622 Объявляет — const int32 BaseAdj[3] = { Mesh.GetAdjTriangle(TriIndex, 0), Mesh.GetAdjTriangle(TriIndex, 1), Mesh.GetAdjTriangle(TriIndex, 2) };
626 Объявляет — const int32 SplitVertexIdx0 = ConcurrencyState.EdgeSplitRecords[BaseEdgeIndices[0]].SplitVertex;
627 Объявляет — const int32 SplitVertexIdx1 = ConcurrencyState.EdgeSplitRecords[BaseEdgeIndices[1]].SplitVertex;
628 Объявляет — const int32 SplitVertexIdx2 = ConcurrencyState.EdgeSplitRecords[BaseEdgeIndices[2]].SplitVertex;
631 Вызывает Mesh.SetTriangle(TriIndex, FIndex3i(SplitVertexIdx0, SplitVertexIdx1, SplitVertexIdx2), TriIndex)
634 Объявляет — const int32 HalfEdge = ConcurrencyState.HalfEdgeCount.fetch_add(9, std::memory_order_relaxed);
635 Объявляет — const int32 NewTriIndex = HalfEdge / 3;
638 Вызывает Mesh.SetTriangle(NewTriIndex + 0, FIndex3i(BaseTri[0], SplitVertexIdx0, SplitVertexIdx2), TriIndex)
641 Вызывает Mesh.SetTriangle(NewTriIndex + 1, FIndex3i(BaseTri[1], SplitVertexIdx1, SplitVertexIdx0), TriIndex)
644 Вызывает Mesh.SetTriangle(NewTriIndex + 2, FIndex3i(BaseTri[2], SplitVertexIdx2, SplitVertexIdx1), TriIndex)
646 Объявляет — const int32 NewEdgeIndex = ConcurrencyState.EdgeCount.fetch_add(3, std::memory_order_relaxed);
647 Вызывает check(NewEdgeIndex < Mesh.EdgeCount())
650 Вызывает Mesh.LinkEdge( HalfEdge + 1, TriIndex * 3 + 2, NewEdgeIndex + 0, IndexConstants::InvalidID )
651 Вызывает Mesh.LinkEdge( HalfEdge + 4, TriIndex * 3 + 0, NewEdgeIndex + 1, IndexConstants::InvalidID )
652 Вызывает Mesh.LinkEdge( HalfEdge + 7, TriIndex * 3 + 1, NewEdgeIndex + 2, IndexConstants::InvalidID )
655 Объявляет — const FIndex2i BoundaryHalfEdges[3] = { { HalfEdge + 0, HalfEdge + 5 }, { HalfEdge + 3, HalfEdge + 8 }, { HalfEdge + 6, HalfEdge + 2 } };
659 Цикл — for (int32 LocalEdgeIdx=0; LocalEdgeIdx<3; ++LocalEdgeIdx)
661   Объявляет — const int32 EdgeIdx = BaseEdgeIndices[LocalEdgeIdx];
662   Объявляет — FEdgeSplitRecord& Edge = ConcurrencyState.EdgeSplitRecords[EdgeIdx];
664   Если (BaseAdj[LocalEdgeIdx] == IndexConstants::InvalidID)
667     Вызывает Mesh.LinkEdge(BoundaryHalfEdges[LocalEdgeIdx][0], IndexConstants::InvalidID, EdgeIdx, EdgeIdx)
668     Вызывает Mesh.LinkEdge(BoundaryHalfEdges[LocalEdgeIdx][1], IndexConstants::InvalidID, Edge.NewEdge, EdgeIdx)
669     Переходит к следующей итерации — continue;
672   Объявляет — const int32 EntryCountPreWrite = Edge.EntryCountPreWrite.fetch_add(1, std::memory_order_relaxed);
673   Записывает в Edge.HalfEdges[EntryCountPreWrite] значение BoundaryHalfEdges[LocalEdgeIdx]
677   Если (1 == Edge.EntryCountPostWrite.fetch_add(1, std::memory_order_acq_rel))
679     Вызывает check(Edge.HalfEdges[0][0] != IndexConstants::InvalidID)
680     Вызывает check(Edge.HalfEdges[0][1] != IndexConstants::InvalidID)
681     Вызывает check(Edge.HalfEdges[1][0] != IndexConstants::InvalidID)
682     Вызывает check(Edge.HalfEdges[1][1] != IndexConstants::InvalidID)
685     Вызывает Mesh.LinkEdge(Edge.HalfEdges[0][0], Edge.HalfEdges[1][1], EdgeIdx, EdgeIdx)
686     Вызывает Mesh.LinkEdge(Edge.HalfEdges[0][1], Edge.HalfEdges[1][0], Edge.NewEdge, EdgeIdx)
689 Вызывает check(HalfEdge % 3 == 0)
690 Возвращает HalfEdge / 3
```

<a id="sym-1439023"></a>

## UE::Geometry::TParallelAdaptiveRefinement::ShouldRefine

Source/Runtime/GeometryCore/Public/Tessellation/ParallelAdaptiveRefinement.h, строка 693 · function

```
bool UE::Geometry::TParallelAdaptiveRefinement::ShouldRefine(int32 TriIndex,int32 Iter) const
```

AST · строки 693–697

```
695 Объявляет — FVector3f SplitVertexBary;
696 Возвращает RefinementPolicy.ShouldRefine(TriIndex, SplitVertexBary, Iter)
```

<a id="sym-1439024"></a>

## UE::Geometry::RegularizeVolumePreserving

Source/Runtime/GeometryCore/Public/Tessellation/Regularization.h, строка 26 · prototype

```
void UE::Geometry::RegularizeVolumePreserving(FDynamicMesh3 & Mesh,const bool bPreserveVolume,const TOptional<TBitArray<>> & ActiveVertices={})
```

[Разбор связанной реализации](symbols-1435.md#sym-1434021)

<a id="sym-1439025"></a>

## UE::Geometry::IntrinsicDelaunayFlipEdge

Source/Runtime/GeometryCore/Public/Tessellation/Regularization.h, строка 44 · prototype

```
void UE::Geometry::IntrinsicDelaunayFlipEdge(FDynamicMesh3 & Mesh,TArray<FVector3d> & Displacements,FDisplaceFunc DisplacementFunctor,const double FlipAngleThreshold=0.1* UE_PI)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434028)

<a id="sym-1439026"></a>

## UE::Geometry::IntrinsicDelaunayFlipEdge

Source/Runtime/GeometryCore/Public/Tessellation/Regularization.h, строка 46 · function

```
void UE::Geometry::IntrinsicDelaunayFlipEdge(FDynamicMesh3 & Mesh,const double FlipAngleThreshold=0.1* UE_PI)
```

AST · строки 46–50

```
48 Объявляет — TArray<FVector3d> NullDisplacements;
49 Вызывает IntrinsicDelaunayFlipEdge(Mesh, NullDisplacements, FDisplaceFunc(), FlipAngleThreshold)
```

<a id="sym-1439027"></a>

## UE::Geometry::SplitLongEdges

Source/Runtime/GeometryCore/Public/Tessellation/Regularization.h, строка 61 · prototype

```
void UE::Geometry::SplitLongEdges(FDynamicMesh3 & Mesh,TArray<FVector3d> & Displacements,FDisplaceFunc DisplacementFunctor,const double SplitThreshold=0.9)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434023)

<a id="sym-1439028"></a>

## UE::Geometry::SplitLongEdges

Source/Runtime/GeometryCore/Public/Tessellation/Regularization.h, строка 63 · function

```
void UE::Geometry::SplitLongEdges(FDynamicMesh3 & Mesh,const double SplitThreshold=0.9)
```

AST · строки 63–67

```
65 Объявляет — TArray<FVector3d> NullDisplacements;
66 Вызывает SplitLongEdges(Mesh, NullDisplacements, FDisplaceFunc(), SplitThreshold)
```

<a id="sym-1439029"></a>

## UE::Geometry::TetUtil::GetTetFaces

Source/Runtime/GeometryCore/Public/TetUtil.h, строка 13 · function

```
void UE::Geometry::TetUtil::GetTetFaces(const FIndex4i & Tet,FIndex3i OutFaces[4])
```

AST · строки 13–20

```
15 Объявляет — const FIndex3i* FaceOrdering = GetTetFaceOrdering<bReverseOrientation>();
16 Записывает в OutFaces[0] значение FIndex3i(Tet[FaceOrdering[0].A], Tet[FaceOrdering[0].B], Tet[FaceOrdering[0].C])
17 Записывает в OutFaces[1] значение FIndex3i(Tet[FaceOrdering[1].A], Tet[FaceOrdering[1].B], Tet[FaceOrdering[1].C])
18 Записывает в OutFaces[2] значение FIndex3i(Tet[FaceOrdering[2].A], Tet[FaceOrdering[2].B], Tet[FaceOrdering[2].C])
19 Записывает в OutFaces[3] значение FIndex3i(Tet[FaceOrdering[3].A], Tet[FaceOrdering[3].B], Tet[FaceOrdering[3].C])
```

<a id="sym-1439030"></a>

## UE::Geometry::TetUtil::IsInsideExact

Source/Runtime/GeometryCore/Public/TetUtil.h, строка 26 · function

```
int32 UE::Geometry::TetUtil::IsInsideExact(const TTetrahedron3<RealType> & Tet,TVector<RealType> & Pt)
```

AST · строки 26–44

```
28 Объявляет — int32 SeenSide = 0;
29 Цикл — for (int32 TetFace = 0; TetFace < 4; ++TetFace)
31   Объявляет — FIndex3i FaceInds = Tet.GetFaceIndices(TetFace);
32   Объявляет — int32 Side = TMathUtil<RealType>::SignAsInt(ExactPredicates::Orient3<RealType>(Tet.V[FaceInds.A], Tet.V[FaceInds.B], Tet.V[FaceInds.C], Pt));
33   Если (Side != 0)
35     Если (Side * SeenSide < 0)
37       Возвращает 0
39     Записывает в SeenSide значение Side
43 Возвращает SeenSide
```

<a id="sym-1439031"></a>

## UE::Geometry::TTransformSequence3::Append

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 29 · function

```
void UE::Geometry::TTransformSequence3::Append(const TTransformSRT3<RealType> & Transform)
```

Передаёт управление Transforms.Add с аргументами Transform. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Transforms.Add(Transform)
```

<a id="sym-1439032"></a>

## UE::Geometry::TTransformSequence3::Append

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 37 · function

```
void UE::Geometry::TTransformSequence3::Append(const FTransform & Transform)
```

AST · строки 37–40

```
39 Вызывает Transforms.Add( TTransformSRT3<RealType>(Transform) )
```

<a id="sym-1439033"></a>

## UE::Geometry::TTransformSequence3::Append

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 45 · function

```
void UE::Geometry::TTransformSequence3::Append(const TTransformSequence3<RealType> & SequenceToAppend)
```

AST · строки 45–51

```
47 Перебор — for (const TTransformSRT3<RealType>& Transform : SequenceToAppend.Transforms)
49   Вызывает Append(Transform)
```

<a id="sym-1439034"></a>

## UE::Geometry::TTransformSequence3::Num

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 56 · function

```
int32 UE::Geometry::TTransformSequence3::Num() const
```

Возвращает результат Transforms.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает Transforms.Num()
```

<a id="sym-1439035"></a>

## UE::Geometry::TTransformSequence3::GetTransforms

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 61 · function

```
const TArray<TTransformSRT3<RealType>,TInlineAllocator<2>> & UE::Geometry::TTransformSequence3::GetTransforms() const
```

Границы Ctags · строки 61–61

```
61 Возвращает Transforms
```

<a id="sym-1439036"></a>

## UE::Geometry::TTransformSequence3::HasNonUniformScale

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 67 · function

```
bool UE::Geometry::TTransformSequence3::HasNonUniformScale(RealType Tolerance=TMathUtil<RealType>::ZeroTolerance) const
```

AST · строки 67–77

```
69 Перебор — for (const TTransformSRT3<RealType>& Transform : Transforms)
71   Если (Transform.HasNonUniformScale(Tolerance))
73     Возвращает true
76 Возвращает false
```

<a id="sym-1439037"></a>

## UE::Geometry::TTransformSequence3::AppendInverse

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 80 · function

```
void UE::Geometry::TTransformSequence3::AppendInverse(const FTransform & Transform,const RealType Tolerance=TMathUtil<RealType>::ZeroTolerance)
```

AST · строки 80–83

```
82 Вызывает AppendInverse(TTransformSRT3<RealType>(Transform), Tolerance)
```

<a id="sym-1439038"></a>

## UE::Geometry::TTransformSequence3::AppendInverse

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 85 · function

```
void UE::Geometry::TTransformSequence3::AppendInverse(const TTransformSRT3<RealType> & Transform,const RealType Tolerance=TMathUtil<RealType>::ZeroTolerance)
```

AST · строки 85–102

```
87 Если (Transform.CanRepresentInverse(Tolerance))
89   Вызывает Append(Transform.InverseUnsafe(Tolerance))
91 Иначе
93   Объявляет — TTransformSRT3<RealType> InvS = TTransformSRT3<RealType>::Identity();
94   Вызывает InvS.SetScale(TTransformSRT3<RealType>::GetSafeScaleReciprocal(Transform.GetScale3D(), Tolerance))
96   Объявляет — TTransformSRT3<RealType> InvRT = Transform;
97   Вызывает InvRT.SetScale(TVector<RealType>::One())
98   Записывает в InvRT значение InvRT.InverseUnsafe()
99   Вызывает Append(InvRT)
100   Вызывает Append(InvS)
```

<a id="sym-1439039"></a>

## UE::Geometry::TTransformSequence3::AppendInverse

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 104 · function

```
void UE::Geometry::TTransformSequence3::AppendInverse(const TTransformSequence3<RealType> & SequenceToAppend,const RealType Tolerance=TMathUtil<RealType>::ZeroTolerance)
```

AST · строки 104–110

```
106 Цикл — for (int32 Idx = Transforms.Num() - 1; Idx >= 0; --Idx)
108   Вызывает AppendInverse(Transforms[Idx], Tolerance)
```

<a id="sym-1439040"></a>

## UE::Geometry::TTransformSequence3::GetInverse

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 113 · function

```
TTransformSequence3<RealType> UE::Geometry::TTransformSequence3::GetInverse(const RealType Tolerance=TMathUtil<RealType>::ZeroTolerance) const
```

AST · строки 113–121

```
115 Объявляет — TTransformSequence3<RealType> InverseTransformSeq;
116 Цикл — for (int32 Idx = Transforms.Num() - 1; Idx >= 0; --Idx)
118   Вызывает InverseTransformSeq.AppendInverse(Transforms[Idx])
120 Возвращает InverseTransformSeq
```

<a id="sym-1439041"></a>

## UE::Geometry::TTransformSequence3::GetAccumulatedScale

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 126 · function

```
TVector<RealType> UE::Geometry::TTransformSequence3::GetAccumulatedScale() const
```

AST · строки 126–134

```
128 Объявляет — TVector<RealType> FinalScale = TVector<RealType>::One();
129 Перебор — for (const TTransformSRT3<RealType>& Transform : Transforms)
131   Записывает в FinalScale значение FinalScale * Transform.GetScale()
133 Возвращает FinalScale
```

<a id="sym-1439042"></a>

## UE::Geometry::TTransformSequence3::WillInvert

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 139 · function

```
bool UE::Geometry::TTransformSequence3::WillInvert() const
```

AST · строки 139–147

```
141 Объявляет — RealType Det = 1;
142 Перебор — for (const TTransformSRT3<RealType>& Transform : Transforms)
144   Обновляет Det операцией *= с Transform.GetDeterminant()
146 Возвращает Det < 0
```

<a id="sym-1439043"></a>

## UE::Geometry::TTransformSequence3::ClearScales

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 152 · function

```
void UE::Geometry::TTransformSequence3::ClearScales()
```

AST · строки 152–158

```
154 Перебор — for (TTransformSRT3<RealType>& Transform : Transforms)
156   Вызывает Transform.SetScale(TVector<RealType>::One())
```

<a id="sym-1439044"></a>

## UE::Geometry::TTransformSequence3::TransformPosition

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 163 · function

```
TVector<RealType> UE::Geometry::TTransformSequence3::TransformPosition(UE::Math::TVector<RealType> P) const
```

AST · строки 163–170

```
165 Перебор — for (const TTransformSRT3<RealType>& Transform : Transforms)
167   Записывает в P значение Transform.TransformPosition(P)
169 Возвращает P
```

<a id="sym-1439045"></a>

## UE::Geometry::TTransformSequence3::InverseTransformPosition

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 175 · function

```
TVector<RealType> UE::Geometry::TTransformSequence3::InverseTransformPosition(UE::Math::TVector<RealType> P) const
```

AST · строки 175–183

```
177 Объявляет — int32 N = Transforms.Num();
178 Цикл — for (int32 k = N - 1; k >= 0; k--)
180   Записывает в P значение Transforms[k].InverseTransformPosition(P)
182 Возвращает P
```

<a id="sym-1439046"></a>

## UE::Geometry::TTransformSequence3::TransformVector

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 188 · function

```
TVector<RealType> UE::Geometry::TTransformSequence3::TransformVector(UE::Math::TVector<RealType> V) const
```

AST · строки 188–195

```
190 Перебор — for (const TTransformSRT3<RealType>& Transform : Transforms)
192   Записывает в V значение Transform.TransformVector(V)
194 Возвращает V
```

<a id="sym-1439047"></a>

## UE::Geometry::TTransformSequence3::TransformNormal

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 201 · function

```
TVector<RealType> UE::Geometry::TTransformSequence3::TransformNormal(UE::Math::TVector<RealType> Normal) const
```

AST · строки 201–208

```
203 Перебор — for (const TTransformSRT3<RealType>& Transform : Transforms)
205   Записывает в Normal значение Transform.TransformNormal(Normal)
207 Возвращает Normal
```

<a id="sym-1439048"></a>

## UE::Geometry::TTransformSequence3::IsEquivalent

Source/Runtime/GeometryCore/Public/TransformSequence.h, строка 214 · function

```
bool UE::Geometry::TTransformSequence3::IsEquivalent(const TTransformSequence3<RealType> & OtherSeq,TransformsEquivalentFunc TransformsTest) const
```

AST · строки 214–227

```
216 Объявляет — int32 N = Transforms.Num();
217 Если (N == OtherSeq.Transforms.Num())
219   Объявляет — bool bAllTransformsEqual = true;
220   Цикл — for (int32 k = 0; k < N && bAllTransformsEqual; ++k)
222     Записывает в bAllTransformsEqual значение bAllTransformsEqual && TransformsTest(Transforms[k], OtherSeq.Transforms[k])
224   Возвращает bAllTransformsEqual
226 Возвращает false
```

<a id="sym-1439049"></a>

## UE::Geometry::TTransformSRT3::TTransformSRT3

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 38 · function

```
UE::Geometry::TTransformSRT3::TTransformSRT3()
```

AST · строки 38–43

```
40 Записывает в Rotation значение TQuaternion<RealType>::Identity()
41 Записывает в Translation значение TVector<RealType>::Zero()
42 Записывает в Scale3D значение TVector<RealType>::One()
```

<a id="sym-1439050"></a>

## UE::Geometry::TTransformSRT3::TTransformSRT3

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 45 · function

```
UE::Geometry::TTransformSRT3::TTransformSRT3(const TQuaternion<RealType> & RotationIn,const UE::Math::TVector<RealType> & TranslationIn,const UE::Math::TVector<RealType> & ScaleIn)
```

AST · строки 45–50

```
47 Записывает в Rotation значение RotationIn
48 Записывает в Translation значение TranslationIn
49 Записывает в Scale3D значение ScaleIn
```

<a id="sym-1439051"></a>

## UE::Geometry::TTransformSRT3::TTransformSRT3

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 52 · function

```
UE::Geometry::TTransformSRT3::TTransformSRT3(const TQuaternion<RealType> & RotationIn,const UE::Math::TVector<RealType> & TranslationIn)
```

AST · строки 52–57

```
54 Записывает в Rotation значение RotationIn
55 Записывает в Translation значение TranslationIn
56 Записывает в Scale3D значение TVector<RealType>::One()
```

<a id="sym-1439052"></a>

## UE::Geometry::TTransformSRT3::TTransformSRT3

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 59 · function

```
UE::Geometry::TTransformSRT3::TTransformSRT3(const UE::Math::TVector<RealType> & TranslationIn)
```

AST · строки 59–64

```
61 Записывает в Rotation значение TQuaternion<RealType>::Identity()
62 Записывает в Translation значение TranslationIn
63 Записывает в Scale3D значение TVector<RealType>::One()
```

<a id="sym-1439053"></a>

## UE::Geometry::TTransformSRT3::TTransformSRT3

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 66 · function

```
UE::Geometry::TTransformSRT3::TTransformSRT3(const FTransform3f & Transform)
```

AST · строки 66–71

```
68 Записывает в Rotation значение TQuaternion<RealType>(Transform.GetRotation())
69 Записывает в Translation значение TVector<RealType>(Transform.GetTranslation())
70 Записывает в Scale3D значение TVector<RealType>(Transform.GetScale3D())
```

<a id="sym-1439054"></a>

## UE::Geometry::TTransformSRT3::TTransformSRT3

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 73 · function

```
UE::Geometry::TTransformSRT3::TTransformSRT3(const FTransform3d & Transform)
```

AST · строки 73–78

```
75 Записывает в Rotation значение TQuaternion<RealType>(Transform.GetRotation())
76 Записывает в Translation значение TVector<RealType>(Transform.GetTranslation())
77 Записывает в Scale3D значение TVector<RealType>(Transform.GetScale3D())
```

<a id="sym-1439055"></a>

## UE::Geometry::TTransformSRT3::Identity

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 83 · function

```
TTransformSRT3<RealType> UE::Geometry::TTransformSRT3::Identity()
```

AST · строки 83–86

```
85 Возвращает TTransformSRT3<RealType>(TQuaternion<RealType>::Identity(), TVector<RealType>::Zero(), TVector<RealType>::One())
```

<a id="sym-1439056"></a>

## UE::Geometry::TTransformSRT3::operator FTransform3f

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 91 · function

```
UE::Geometry::TTransformSRT3::operator FTransform3f() const
```

Границы Ctags · строки 91–94

```
93 Возвращает FTransform3f((FQuat4f)Rotation, (FVector3f)Translation, (FVector3f)Scale3D)
```

<a id="sym-1439057"></a>

## UE::Geometry::TTransformSRT3::operator FTransform3d

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 99 · function

```
UE::Geometry::TTransformSRT3::operator FTransform3d() const
```

Границы Ctags · строки 99–102

```
101 Возвращает FTransform3d((FQuat4d)Rotation, (FVector3d)Translation, (FVector3d)Scale3D)
```

<a id="sym-1439058"></a>

## UE::Geometry::TTransformSRT3::GetRotation

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 107 · function

```
const TQuaternion<RealType> & UE::Geometry::TTransformSRT3::GetRotation() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Rotation
```

<a id="sym-1439059"></a>

## UE::Geometry::TTransformSRT3::GetRotator

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 115 · function

```
FRotator UE::Geometry::TTransformSRT3::GetRotator() const
```

AST · строки 115–118

```
117 Возвращает (FRotator)Rotation
```

<a id="sym-1439060"></a>

## UE::Geometry::TTransformSRT3::SetRotation

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 123 · function

```
void UE::Geometry::TTransformSRT3::SetRotation(const TQuaternion<RealType> & RotationIn)
```

Выполняет присваивание Rotation из RotationIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в Rotation значение RotationIn
```

<a id="sym-1439061"></a>

## UE::Geometry::TTransformSRT3::GetTranslation

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 131 · function

```
const TVector<RealType> & UE::Geometry::TTransformSRT3::GetTranslation() const
```

Границы Ctags · строки 131–134

```
133 Возвращает Translation
```

<a id="sym-1439062"></a>

## UE::Geometry::TTransformSRT3::SetTranslation

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 139 · function

```
void UE::Geometry::TTransformSRT3::SetTranslation(const UE::Math::TVector<RealType> & TranslationIn)
```

Выполняет присваивание Translation из TranslationIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в Translation значение TranslationIn
```

<a id="sym-1439063"></a>

## UE::Geometry::TTransformSRT3::GetScale

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 147 · function

```
const TVector<RealType> & UE::Geometry::TTransformSRT3::GetScale() const
```

Границы Ctags · строки 147–150

```
149 Возвращает Scale3D
```

<a id="sym-1439064"></a>

## UE::Geometry::TTransformSRT3::GetScale3D

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 155 · function

```
const TVector<RealType> & UE::Geometry::TTransformSRT3::GetScale3D() const
```

Границы Ctags · строки 155–158

```
157 Возвращает Scale3D
```

<a id="sym-1439065"></a>

## UE::Geometry::TTransformSRT3::SetScale

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 163 · function

```
void UE::Geometry::TTransformSRT3::SetScale(const UE::Math::TVector<RealType> & ScaleIn)
```

Выполняет присваивание Scale3D из ScaleIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в Scale3D значение ScaleIn
```

<a id="sym-1439066"></a>

## UE::Geometry::TTransformSRT3::GetDeterminant

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 171 · function

```
RealType UE::Geometry::TTransformSRT3::GetDeterminant() const
```

AST · строки 171–174

```
173 Возвращает Scale3D.X * Scale3D.Y * Scale3D.Z
```

<a id="sym-1439067"></a>

## UE::Geometry::TTransformSRT3::HasNonUniformScale

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 179 · function

```
bool UE::Geometry::TTransformSRT3::HasNonUniformScale(RealType Tolerance=TMathUtil<RealType>::ZeroTolerance) const
```

AST · строки 179–184

```
181 Возвращает (TMathUtil<RealType>::Abs(Scale3D.X - Scale3D.Y) > Tolerance) || (TMathUtil<RealType>::Abs(Scale3D.X - Scale3D.Z) > Tolerance) || (TMathUtil<RealType>::Abs(Scale3D.Y - Scale3D.Z) > Tolerance)
```

<a id="sym-1439068"></a>

## UE::Geometry::TTransformSRT3::InverseUnsafe

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 190 · function

```
TTransformSRT3<RealType> UE::Geometry::TTransformSRT3::InverseUnsafe(RealType Tolerance=TMathUtil<RealType>::ZeroTolerance) const
```

AST · строки 190–196

```
192 Объявляет — TQuaternion<RealType> InvRotation = Rotation.Inverse();
193 Объявляет — TVector<RealType> InvScale3D = GetSafeScaleReciprocal(Scale3D, Tolerance);
194 Объявляет — TVector<RealType> InvTranslation = InvRotation * (InvScale3D * -Translation);
195 Возвращает TTransformSRT3<RealType>(InvRotation, InvTranslation, InvScale3D)
```

<a id="sym-1439069"></a>

## UE::Geometry::TTransformSRT3::CanRepresentInverse

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 199 · function

```
bool UE::Geometry::TTransformSRT3::CanRepresentInverse(RealType Tolerance=TMathUtil<RealType>::ZeroTolerance) const
```

AST · строки 199–203

```
202 Возвращает Scale3D.AllComponentsEqual(Tolerance) || Rotation.IsIdentity(Tolerance)
```

<a id="sym-1439070"></a>

## UE::Geometry::TTransformSRT3::TransformPosition

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 217 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::TransformPosition(const TVector<RealType2> & P) const
```

AST · строки 217–229

```
219 Если (std::is_same_v<RealType, RealType2>)
223   Возвращает Rotation * (Scale3D*P) + Translation
225 Иначе
227   Возвращает TVector<RealType2>(TransformPosition(TVector<RealType>(P)))
```

<a id="sym-1439071"></a>

## UE::Geometry::TTransformSRT3::TransformVector

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 235 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::TransformVector(const UE::Math::TVector<RealType2> & V) const
```

AST · строки 235–245

```
237 Если (std::is_same_v<RealType, RealType2>)
239   Возвращает Rotation * (Scale3D*V)
241 Иначе
243   Возвращает TVector<RealType2>(TransformVector(TVector<RealType>(V)))
```

<a id="sym-1439072"></a>

## UE::Geometry::TTransformSRT3::TransformVectorNoScale

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 251 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::TransformVectorNoScale(const UE::Math::TVector<RealType2> & V) const
```

AST · строки 251–261

```
253 Если (std::is_same_v<RealType, RealType2>)
255   Возвращает Rotation * V
257 Иначе
259   Возвращает TVector<RealType2>(TransformVectorNoScale(TVector<RealType>(V)))
```

<a id="sym-1439073"></a>

## UE::Geometry::TTransformSRT3::TransformNormal

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 269 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::TransformNormal(const UE::Math::TVector<RealType2> & Normal) const
```

AST · строки 269–283

```
271 Если (std::is_same_v<RealType, RealType2>)
274   Объявляет — const TVector<RealType>& S = Scale3D;
275   Объявляет — RealType DetSign = FMathd::SignNonZero(S.X * S.Y * S.Z);
276   Объявляет — TVector<RealType> SafeInvS(S.Y*S.Z*DetSign, S.X*S.Z*DetSign, S.X*S.Y*DetSign);
277   Возвращает TransformVectorNoScale( Normalized(SafeInvS*Normal) )
279 Иначе
281   Возвращает TVector<RealType2>(TransformNormal(TVector<RealType>(Normal)))
```

<a id="sym-1439074"></a>

## UE::Geometry::TTransformSRT3::InverseTransformPosition

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 290 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::InverseTransformPosition(const UE::Math::TVector<RealType2> & P) const
```

AST · строки 290–300

```
292 Если (std::is_same_v<RealType, RealType2>)
294   Возвращает GetSafeScaleReciprocal(Scale3D) * Rotation.InverseMultiply(P - Translation)
296 Иначе
298   Возвращает TVector<RealType2>(InverseTransformPosition(TVector<RealType>(P)))
```

<a id="sym-1439075"></a>

## UE::Geometry::TTransformSRT3::InverseTransformVector

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 306 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::InverseTransformVector(const UE::Math::TVector<RealType2> & V) const
```

AST · строки 306–316

```
308 Если (std::is_same_v<RealType, RealType2>)
310   Возвращает GetSafeScaleReciprocal(Scale3D) * Rotation.InverseMultiply(V)
312 Иначе
314   Возвращает TVector<RealType2>(InverseTransformVector(TVector<RealType>(V)))
```

<a id="sym-1439076"></a>

## UE::Geometry::TTransformSRT3::InverseTransformVectorNoScale

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 323 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::InverseTransformVectorNoScale(const UE::Math::TVector<RealType2> & V) const
```

AST · строки 323–333

```
325 Если (std::is_same_v<RealType, RealType2>)
327   Возвращает Rotation.InverseMultiply(V)
329 Иначе
331   Возвращает TVector<RealType2>(InverseTransformVectorNoScale(TVector<RealType>(V)))
```

<a id="sym-1439077"></a>

## UE::Geometry::TTransformSRT3::InverseTransformNormal

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 341 · function

```
TVector<RealType2> UE::Geometry::TTransformSRT3::InverseTransformNormal(const UE::Math::TVector<RealType2> & Normal) const
```

AST · строки 341–351

```
343 Если (std::is_same_v<RealType, RealType2>)
345   Возвращает Normalized( Scale3D * InverseTransformVectorNoScale(Normal) )
347 Иначе
349   Возвращает TVector<RealType2>(InverseTransformNormal(TVector<RealType>(Normal)))
```

<a id="sym-1439078"></a>

## UE::Geometry::TTransformSRT3::TransformRay

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 354 · function

```
UE::Math::TRay<RealType> UE::Geometry::TTransformSRT3::TransformRay(const UE::Math::TRay<RealType> & Ray) const
```

AST · строки 354–359

```
356 Объявляет — TVector<RealType> Origin = TransformPosition(Ray.Origin);
357 Объявляет — TVector<RealType> Direction = Normalized(TransformVector(Ray.Direction));
358 Возвращает UE::Math::TRay<RealType>(Origin, Direction)
```

<a id="sym-1439079"></a>

## UE::Geometry::TTransformSRT3::InverseTransformRay

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 362 · function

```
UE::Math::TRay<RealType> UE::Geometry::TTransformSRT3::InverseTransformRay(const UE::Math::TRay<RealType> & Ray) const
```

AST · строки 362–367

```
364 Объявляет — TVector<RealType> InvOrigin = InverseTransformPosition(Ray.Origin);
365 Объявляет — TVector<RealType> InvDirection = Normalized(InverseTransformVector(Ray.Direction));
366 Возвращает UE::Math::TRay<RealType>(InvOrigin, InvDirection)
```

<a id="sym-1439080"></a>

## UE::Geometry::TTransformSRT3::ClampMinimumScale

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 373 · function

```
void UE::Geometry::TTransformSRT3::ClampMinimumScale(RealType MinimumScale=TMathUtil<RealType>::ZeroTolerance)
```

AST · строки 373–384

```
375 Цикл — for (int j = 0; j < 3; ++j)
377   Объявляет — RealType Value = Scale3D[j];
378   Если (TMathUtil<RealType>::Abs(Value) < MinimumScale)
380     Записывает в Value значение MinimumScale * TMathUtil<RealType>::SignNonZero(Value)
381     Записывает в Scale3D[j] значение Value
```

<a id="sym-1439081"></a>

## UE::Geometry::TTransformSRT3::GetSafeScaleReciprocal

Source/Runtime/GeometryCore/Public/TransformTypes.h, строка 388 · function

```
TVector<RealType> UE::Geometry::TTransformSRT3::GetSafeScaleReciprocal(const TVector<RealType> & InScale,RealType Tolerance=TMathUtil<RealType>::ZeroTolerance)
```

AST · строки 388–419

```
390 Объявляет — TVector<RealType> SafeReciprocalScale;
391 Если (TMathUtil<RealType>::Abs(InScale.X) <= Tolerance)
393   Записывает в SafeReciprocalScale.X значение (RealType)0
395 Иначе
397   Записывает в SafeReciprocalScale.X значение (RealType)1 / InScale.X
400 Если (TMathUtil<RealType>::Abs(InScale.Y) <= Tolerance)
402   Записывает в SafeReciprocalScale.Y значение (RealType)0
404 Иначе
406   Записывает в SafeReciprocalScale.Y значение (RealType)1 / InScale.Y
409 Если (TMathUtil<RealType>::Abs(InScale.Z) <= Tolerance)
411   Записывает в SafeReciprocalScale.Z значение (RealType)0
413 Иначе
415   Записывает в SafeReciprocalScale.Z значение (RealType)1 / InScale.Z
418 Возвращает SafeReciprocalScale
```

<a id="sym-1439082"></a>

## UE::Geometry::TriangleUtil::EquilateralEdgeLengthForArea

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 27 · function

```
RealType UE::Geometry::TriangleUtil::EquilateralEdgeLengthForArea(RealType TriArea)
```

AST · строки 27–30

```
29 Возвращает TMathUtil<RealType>::Sqrt(((RealType)4 * TriArea) / TMathUtil<RealType>::Sqrt3)
```

<a id="sym-1439083"></a>

## UE::Geometry::TTriangle2::TTriangle2

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 42 · function

```
UE::Geometry::TTriangle2::TTriangle2()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1439084"></a>

## UE::Geometry::TTriangle2::TTriangle2

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 44 · function

```
UE::Geometry::TTriangle2::TTriangle2(const TVector2<RealType> & V0,const TVector2<RealType> & V1,const TVector2<RealType> & V2)
```

AST · строки 44–49

```
46 Записывает в V[0] значение V0
47 Записывает в V[1] значение V1
48 Записывает в V[2] значение V2
```

<a id="sym-1439085"></a>

## UE::Geometry::TTriangle2::TTriangle2

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 51 · function

```
UE::Geometry::TTriangle2::TTriangle2(const TVector2<RealType> VIn[3])
```

AST · строки 51–56

```
53 Записывает в V[0] значение VIn[0]
54 Записывает в V[1] значение VIn[1]
55 Записывает в V[2] значение VIn[2]
```

<a id="sym-1439086"></a>

## UE::Geometry::TTriangle2::BarycentricPoint

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 58 · function

```
TVector2<RealType> UE::Geometry::TTriangle2::BarycentricPoint(RealType Bary0,RealType Bary1,RealType Bary2) const
```

AST · строки 58–61

```
60 Возвращает Bary0 * V[0] + Bary1 * V[1] + Bary2 * V[2]
```

<a id="sym-1439087"></a>

## UE::Geometry::TTriangle2::BarycentricPoint

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 63 · function

```
TVector2<RealType> UE::Geometry::TTriangle2::BarycentricPoint(const TVector<RealType> & BaryCoords) const
```

AST · строки 63–66

```
65 Возвращает BaryCoords[0] * V[0] + BaryCoords[1] * V[1] + BaryCoords[2] * V[2]
```

<a id="sym-1439088"></a>

## UE::Geometry::TTriangle2::GetBarycentricCoords

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 68 · function

```
TVector<RealType> UE::Geometry::TTriangle2::GetBarycentricCoords(const TVector2<RealType> & Point) const
```

Возвращает результат VectorUtil::BarycentricCoords с аргументами Point, V[0], V[1], V[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает VectorUtil::BarycentricCoords(Point, V[0], V[1], V[2])
```

<a id="sym-1439089"></a>

## UE::Geometry::TTriangle2::SignedArea

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 79 · function

```
RealType UE::Geometry::TTriangle2::SignedArea(const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & C)
```

AST · строки 79–82

```
81 Возвращает ((RealType)0.5) * ((A.X*B.Y - A.Y*B.X) + (B.X*C.Y - B.Y*C.X) + (C.X*A.Y - C.Y*A.X))
```

<a id="sym-1439090"></a>

## UE::Geometry::TTriangle2::SignedArea

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 85 · function

```
RealType UE::Geometry::TTriangle2::SignedArea() const
```

Возвращает результат SignedArea с аргументами V[0], V[1], V[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает SignedArea(V[0], V[1], V[2])
```

<a id="sym-1439091"></a>

## UE::Geometry::TTriangle2::Area

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 91 · function

```
RealType UE::Geometry::TTriangle2::Area() const
```

AST · строки 91–94

```
93 Возвращает TMathUtil<RealType>::Abs(SignedArea())
```

<a id="sym-1439092"></a>

## UE::Geometry::TTriangle2::IsInside

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 104 · function

```
bool UE::Geometry::TTriangle2::IsInside(const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & C,const TVector2<RealType> & QueryPoint)
```

AST · строки 104–110

```
106 Объявляет — RealType Sign1 = Orient(A, B, QueryPoint);
107 Объявляет — RealType Sign2 = Orient(B, C, QueryPoint);
108 Объявляет — RealType Sign3 = Orient(C, A, QueryPoint);
109 Возвращает (Sign1*Sign2 > 0) && (Sign2*Sign3 > 0) && (Sign3*Sign1 > 0)
```

<a id="sym-1439093"></a>

## UE::Geometry::TTriangle2::IsInside

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 113 · function

```
bool UE::Geometry::TTriangle2::IsInside(const TVector2<RealType> & QueryPoint) const
```

Возвращает результат IsInside с аргументами V[0], V[1], V[2], QueryPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает IsInside(V[0], V[1], V[2], QueryPoint)
```

<a id="sym-1439094"></a>

## UE::Geometry::TTriangle2::IsInsideOrOn

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 123 · function

```
bool UE::Geometry::TTriangle2::IsInsideOrOn(const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & C,const TVector2<RealType> & QueryPoint,RealType Tolerance=(RealType)0)
```

AST · строки 123–164

```
126 Объявляет — RealType Sign1 = TSegment2<RealType>::GetSide(A, B, QueryPoint, Tolerance);
127 Объявляет — RealType Sign2 = TSegment2<RealType>::GetSide(B, C, QueryPoint, Tolerance);
128 Объявляет — RealType Sign3 = TSegment2<RealType>::GetSide(C, A, QueryPoint, Tolerance);
131 Если (Sign1 * Sign2 < 0 || Sign2 * Sign3 < 0 || Sign3 * Sign1 < 0)
133   Возвращает false
138 Объявляет — int NumZero = static_cast<int>(Sign1 == 0) + static_cast<int>(Sign2 == 0) + static_cast<int>(Sign3 == 0);
139 Выбор ветви — switch (NumZero)
141   Ветка 0
143     Возвращает true
144   Ветка 1
148     Возвращает Sign1 == 0 ? TSegment2<RealType>::IsOnSegment(A, B, QueryPoint, Tolerance) : Sign2 == 0 ? TSegment2<RealType>::IsOnSegment(B, C, QueryPoint, Tolerance) : TSegment2<RealType>::IsOnSegment(C, A, QueryPoint, Tolerance)
151   Ветка 2
153     Возвращает Sign1 != 0 ? TVector2<RealType>::DistSquared(QueryPoint, C) <= Tolerance * Tolerance : Sign2 != 0 ? TVector2<RealType>::DistSquared(QueryPoint, A) <= Tolerance * Tolerance : TVector2<RealType>::DistSquared(QueryPoint, B) <= Tolerance * Tolerance
156   Ветка 3
159     Возвращает TSegment2<RealType>::IsOnSegment(A, B, QueryPoint, Tolerance) || TSegment2<RealType>::IsOnSegment(B, C, QueryPoint, Tolerance)
161   Ветка default
162     Возвращает ensure(false)
```

<a id="sym-1439095"></a>

## UE::Geometry::TTriangle2::IsInsideOrOn

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 170 · function

```
bool UE::Geometry::TTriangle2::IsInsideOrOn(const TVector2<RealType> & QueryPoint,RealType Tolerance=0) const
```

Возвращает результат IsInsideOrOn с аргументами V[0], V[1], V[2], QueryPoint, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает IsInsideOrOn(V[0], V[1], V[2], QueryPoint, Tolerance)
```

<a id="sym-1439096"></a>

## UE::Geometry::TTriangle2::IsInsideOrOn_Oriented

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 181 · function

```
int UE::Geometry::TTriangle2::IsInsideOrOn_Oriented(const TVector2<RealType> & QueryPoint,RealType Tolerance=(RealType)0) const
```

Возвращает результат IsInsideOrOn_Oriented с аргументами V[0], V[1], V[2], QueryPoint, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает IsInsideOrOn_Oriented(V[0], V[1], V[2], QueryPoint, Tolerance)
```

<a id="sym-1439097"></a>

## UE::Geometry::TTriangle2::IsInsideOrOn_Oriented

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 191 · function

```
int UE::Geometry::TTriangle2::IsInsideOrOn_Oriented(const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & C,const TVector2<RealType> & QueryPoint,RealType Tolerance=(RealType)0)
```

AST · строки 191–248

```
194 Вызывает checkSlow(Orient(A, B, C) <= 0)
196 Объявляет — RealType Sign1 = TSegment2<RealType>::GetSide(A, B, QueryPoint, Tolerance);
197 Если (Sign1 > 0)
199   Возвращает 1
202 Объявляет — RealType Sign2 = TSegment2<RealType>::GetSide(B, C, QueryPoint, Tolerance);
203 Если (Sign2 > 0)
205   Возвращает 1
208 Объявляет — RealType Sign3 = TSegment2<RealType>::GetSide(A, C, QueryPoint, Tolerance);
209 Если (Sign3 < 0)
211   Возвращает 1
216 Объявляет — int NumZero = static_cast<int>(Sign1 == 0) + static_cast<int>(Sign2 == 0) + static_cast<int>(Sign3 == 0);
217 Объявляет — bool bIsOnEdge = false;
219 Выбор ветви — switch (NumZero)
221   Ветка 0
223     Возвращает -1
224   Ветка 1
228     Записывает в bIsOnEdge значение Sign1 == 0 ? TSegment2<RealType>::IsOnSegment(A, B, QueryPoint, Tolerance) : Sign2 == 0 ? TSegment2<RealType>::IsOnSegment(B, C, QueryPoint, Tolerance) : TSegment2<RealType>::IsOnSegment(C, A, QueryPoint, Tolerance)
231     Выходит из ближайшего цикла или switch — break;
232   Ветка 2
234     Записывает в bIsOnEdge значение Sign1 != 0 ? TVector2<RealType>::DistSquared(QueryPoint, C) <= Tolerance * Tolerance : Sign2 != 0 ? TVector2<RealType>::DistSquared(QueryPoint, A) <= Tolerance * Tolerance : TVector2<RealType>::DistSquared(QueryPoint, B) <= Tolerance * Tolerance
237     Выходит из ближайшего цикла или switch — break;
238   Ветка 3
241     Записывает в bIsOnEdge значение TSegment2<RealType>::IsOnSegment(A, B, QueryPoint, Tolerance) || TSegment2<RealType>::IsOnSegment(B, C, QueryPoint, Tolerance)
243     Выходит из ближайшего цикла или switch — break;
244   Ветка default
245     Вызывает ensure(false)
247 Возвращает bIsOnEdge ? 0 : 1
```

<a id="sym-1439098"></a>

## UE::Geometry::TTriangle3::TTriangle3

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 266 · function

```
UE::Geometry::TTriangle3::TTriangle3()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1439099"></a>

## UE::Geometry::TTriangle3::TTriangle3

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 268 · function

```
UE::Geometry::TTriangle3::TTriangle3(const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2)
```

AST · строки 268–273

```
270 Записывает в V[0] значение V0
271 Записывает в V[1] значение V1
272 Записывает в V[2] значение V2
```

<a id="sym-1439100"></a>

## UE::Geometry::TTriangle3::TTriangle3

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 275 · function

```
UE::Geometry::TTriangle3::TTriangle3(const TVector<RealType> VIn[3])
```

AST · строки 275–280

```
277 Записывает в V[0] значение VIn[0]
278 Записывает в V[1] значение VIn[1]
279 Записывает в V[2] значение VIn[2]
```

<a id="sym-1439101"></a>

## UE::Geometry::TTriangle3::BarycentricPoint

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 282 · function

```
TVector<RealType> UE::Geometry::TTriangle3::BarycentricPoint(RealType Bary0,RealType Bary1,RealType Bary2) const
```

AST · строки 282–285

```
284 Возвращает Bary0*V[0] + Bary1*V[1] + Bary2*V[2]
```

<a id="sym-1439102"></a>

## UE::Geometry::TTriangle3::BarycentricPoint

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 287 · function

```
TVector<RealType> UE::Geometry::TTriangle3::BarycentricPoint(const TVector<RealType> & BaryCoords) const
```

AST · строки 287–290

```
289 Возвращает BaryCoords[0]*V[0] + BaryCoords[1]*V[1] + BaryCoords[2]*V[2]
```

<a id="sym-1439103"></a>

## UE::Geometry::TTriangle3::GetBarycentricCoords

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 292 · function

```
TVector<RealType> UE::Geometry::TTriangle3::GetBarycentricCoords(const TVector<RealType> & Point) const
```

Возвращает результат VectorUtil::BarycentricCoords с аргументами Point, V[0], V[1], V[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает VectorUtil::BarycentricCoords(Point, V[0], V[1], V[2])
```

<a id="sym-1439104"></a>

## UE::Geometry::TTriangle3::Normal

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 298 · function

```
TVector<RealType> UE::Geometry::TTriangle3::Normal() const
```

Возвращает результат VectorUtil::Normal с аргументами V[0], V[1], V[2]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает VectorUtil::Normal(V[0], V[1], V[2])
```

<a id="sym-1439105"></a>

## UE::Geometry::TTriangle3::Centroid

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 304 · function

```
TVector<RealType> UE::Geometry::TTriangle3::Centroid() const
```

AST · строки 304–312

```
306 Объявляет — constexpr RealType f = 1.0 / 3.0;
307 Возвращает TVector<RealType>( (V[0].X + V[1].X + V[2].X) * f, (V[0].Y + V[1].Y + V[2].Y) * f, (V[0].Z + V[1].Z + V[2].Z) * f )
```

<a id="sym-1439106"></a>

## UE::Geometry::TTriangle3::Expand

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 315 · function

```
void UE::Geometry::TTriangle3::Expand(RealType Delta)
```

AST · строки 315–321

```
317 Объявляет — TVector<RealType> Centroid(Centroid());
318 Обновляет V[0] операцией += с Delta * ((V[0] - Centroid).Normalized())
319 Обновляет V[1] операцией += с Delta * ((V[1] - Centroid).Normalized())
320 Обновляет V[2] операцией += с Delta * ((V[2] - Centroid).Normalized())
```

<a id="sym-1439107"></a>

## UE::Geometry::TetUtil::GetTetFaceOrdering

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 334 · function

```
const FIndex3i * UE::Geometry::TetUtil::GetTetFaceOrdering()
```

AST · строки 334–346

```
336 Объявляет — const static FIndex3i FaceMap[4]{ FIndex3i(0,1,2), FIndex3i(0,3,1), FIndex3i(0,2,3), FIndex3i(1,3,2) };
337 Объявляет — const static FIndex3i FaceMapRev[4]{ FIndex3i(1,0,2), FIndex3i(3,0,1), FIndex3i(2,0,3), FIndex3i(3,1,2) };
338 Если (bReverseOrientation)
340   Возвращает FaceMapRev
342 Иначе
344   Возвращает FaceMap
```

<a id="sym-1439108"></a>

## UE::Geometry::TTetrahedron3::TTetrahedron3

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 354 · function

```
UE::Geometry::TTetrahedron3::TTetrahedron3()
```

AST · строки 354–354

```
354 Пустое тело функции.
```

<a id="sym-1439109"></a>

## UE::Geometry::TTetrahedron3::TTetrahedron3

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 356 · function

```
UE::Geometry::TTetrahedron3::TTetrahedron3(const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2,const TVector<RealType> & V3)
```

AST · строки 356–362

```
358 Записывает в V[0] значение V0
359 Записывает в V[1] значение V1
360 Записывает в V[2] значение V2
361 Записывает в V[3] значение V3
```

<a id="sym-1439110"></a>

## UE::Geometry::TTetrahedron3::TTetrahedron3

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 364 · function

```
UE::Geometry::TTetrahedron3::TTetrahedron3(const TVector<RealType> VIn[4])
```

AST · строки 364–370

```
366 Записывает в V[0] значение VIn[0]
367 Записывает в V[1] значение VIn[1]
368 Записывает в V[2] значение VIn[2]
369 Записывает в V[3] значение VIn[3]
```

<a id="sym-1439111"></a>

## UE::Geometry::TTetrahedron3::BarycentricPoint

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 372 · function

```
TVector<RealType> UE::Geometry::TTetrahedron3::BarycentricPoint(RealType Bary0,RealType Bary1,RealType Bary2,RealType Bary3) const
```

AST · строки 372–375

```
374 Возвращает Bary0 * V[0] + Bary1 * V[1] + Bary2 * V[2] + Bary3 * V[3]
```

<a id="sym-1439112"></a>

## UE::Geometry::TTetrahedron3::BarycentricPoint

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 377 · function

```
TVector<RealType> UE::Geometry::TTetrahedron3::BarycentricPoint(const TVector4<RealType> & BaryCoords) const
```

AST · строки 377–380

```
379 Возвращает BaryCoords[0] * V[0] + BaryCoords[1] * V[1] + BaryCoords[2] * V[2] + BaryCoords[3] * V[3]
```

<a id="sym-1439113"></a>

## UE::Geometry::TTetrahedron3::Bounds

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 382 · function

```
TAxisAlignedBox3<RealType> UE::Geometry::TTetrahedron3::Bounds() const
```

AST · строки 382–390

```
384 Объявляет — FAxisAlignedBox3d RetBounds;
385 Вызывает RetBounds.Contain(V[0])
386 Вызывает RetBounds.Contain(V[1])
387 Вызывает RetBounds.Contain(V[2])
388 Вызывает RetBounds.Contain(V[3])
389 Возвращает RetBounds
```

<a id="sym-1439114"></a>

## UE::Geometry::TTetrahedron3::GetFaceIndices

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 394 · function

```
FIndex3i UE::Geometry::TTetrahedron3::GetFaceIndices(int32 Idx)
```

AST · строки 394–397

```
396 Возвращает TetUtil::GetTetFaceOrdering<bReverseOrientation>()[Idx]
```

<a id="sym-1439115"></a>

## UE::Geometry::TTetrahedron3::GetFace

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 400 · function

```
TTriangle3<RealType> UE::Geometry::TTetrahedron3::GetFace(int32 Idx) const
```

AST · строки 400–404

```
402 Объявляет — FIndex3i Face = GetFaceIndices<bReverseOrientation>(Idx);
403 Возвращает TTriangle3<RealType>(V[Face.A], V[Face.B], V[Face.C])
```

<a id="sym-1439116"></a>

## UE::Geometry::TTetrahedron3::Centroid

Source/Runtime/GeometryCore/Public/TriangleTypes.h, строка 407 · function

```
TVector<RealType> UE::Geometry::TTetrahedron3::Centroid() const
```

AST · строки 407–415

```
409 Объявляет — constexpr RealType f = 1.0 / 4.0;
410 Возвращает TVector<RealType>( (V[0].X + V[1].X + V[2].X + V[3].X) * f, (V[0].Y + V[1].Y + V[2].Y + V[3].Y) * f, (V[0].Z + V[1].Z + V[2].Z + V[3].Z) * f )
```

<a id="sym-1439117"></a>

## BufferUtil::CountValid

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 24 · function

```
int BufferUtil::CountValid(const TArray<T> & Data,const TFunction<bool (T)> & Predicate,int MaxIndex=-1,int StartIndex=0)
```

AST · строки 24–36

```
26 Объявляет — int StopIndex = (MaxIndex == -1) ? Data.Num() : MaxIndex;
27 Объявляет — int NumValid = 0;
28 Цикл — for (int i = StartIndex; i < StopIndex; ++i)
30   Если (Predicate(Data[i]) == true)
32     Операция — NumValid++
35 Возвращает NumValid
```

<a id="sym-1439118"></a>

## BufferUtil::FilterInPlace

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 49 · function

```
int BufferUtil::FilterInPlace(TArray<T> & Data,const TFunction<bool (T)> & Predicate,int MaxIndex=-1,int StartIndex=0)
```

AST · строки 49–61

```
51 Объявляет — int StopIndex = (MaxIndex == -1) ? Data.Num() : MaxIndex;
52 Объявляет — int StoreIndex = StartIndex;
53 Цикл — for (int i = StartIndex; i < StopIndex; ++i)
55   Если (Predicate(Data[i]) == true)
57     Записывает в Data[StoreIndex++] значение Data[i]
60 Возвращает StoreIndex
```

<a id="sym-1439119"></a>

## BufferUtil::AppendElements

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 71 · function

```
void BufferUtil::AppendElements(TArray<T> & AppendTo,EnumerableType Enumerable)
```

AST · строки 71–77

```
73 Перебор — for ( T value : Enumerable )
75   Вызывает AppendTo.Add(value)
```

<a id="sym-1439120"></a>

## BufferUtil::SortByValuesArray

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 84 · function

```
void BufferUtil::SortByValuesArray(TArrayView<SortType> ToSort,TConstArrayView<ValueType> Values,bool bStableSort,bool bAscendingOrder)
```

AST · строки 84–138

```
86 Объявляет — const int32 NumValues = Values.Num();
87 Если (!ensureMsgf(ToSort.Num() == NumValues, TEXT("Values array must have same length as ToSort array, but did not (%d vs %d)"), NumValues, ToSort.Num()))
89   Завершает вызов без значения
93 Объявляет — TArray<int32> Indices;
94 Вызывает Indices.SetNumUninitialized(NumValues)
95 Цикл — for (int32 Idx = 0; Idx < NumValues; ++Idx)
97   Записывает в Indices[Idx] значение Idx
101 Если (!bStableSort)
103   Если (bAscendingOrder)
105     Вызывает Indices.Sort([&Values](int32 A, int32 B) { return Values[A] < Values[B]; })
107   Иначе
109     Вызывает Indices.Sort([&Values](int32 A, int32 B) { return Values[A] > Values[B]; })
112 Иначе
114   Если (bAscendingOrder)
116     Вызывает Indices.StableSort([&Values](int32 A, int32 B) { return Values[A] < Values[B]; })
118   Иначе
120     Вызывает Indices.StableSort([&Values](int32 A, int32 B) { return Values[A] > Values[B]; })
125 Цикл — for (int32 Idx = 0; Idx < NumValues; ++Idx)
127   Объявляет — int32 SwapFromIndex = Indices[Idx];
128   Цикл с условием — while (SwapFromIndex < Idx)
130     Записывает в SwapFromIndex значение Indices[SwapFromIndex]
133   Если (SwapFromIndex != Idx)
135     Вызывает Swap(ToSort[Idx], ToSort[SwapFromIndex])
```

<a id="sym-1439121"></a>

## BufferUtil::SortByValuesArray::__anonbeda32850102

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 105 · function

```
BufferUtil::SortByValuesArray::__anonbeda32850102(int32 A, int32 B)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [&Values]
105 Возвращает Values[A] < Values[B]
```

<a id="sym-1439122"></a>

## BufferUtil::SortByValuesArray::__anonbeda32850202

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 109 · function

```
BufferUtil::SortByValuesArray::__anonbeda32850202(int32 A, int32 B)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [&Values]
109 Возвращает Values[A] > Values[B]
```

<a id="sym-1439123"></a>

## BufferUtil::SortByValuesArray::__anonbeda32850302

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 116 · function

```
BufferUtil::SortByValuesArray::__anonbeda32850302(int32 A, int32 B)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [&Values]
116 Возвращает Values[A] < Values[B]
```

<a id="sym-1439124"></a>

## BufferUtil::SortByValuesArray::__anonbeda32850402

Source/Runtime/GeometryCore/Public/Util/BufferUtil.h, строка 120 · function

```
BufferUtil::SortByValuesArray::__anonbeda32850402(int32 A, int32 B)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [&Values]
120 Возвращает Values[A] > Values[B]
```

<a id="sym-1439125"></a>

## UE::Geometry::LinearColors::SRGBToLinear

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 24 · function

```
void UE::Geometry::LinearColors::SRGBToLinear(VectorType & Color)
```

AST · строки 24–35

```
27 Объявляет — auto SRGBToLinearFloat = [](const float Color) -> float { return (Color <= 0.04045f) ? Color / 12.92f : FMathf::Pow((Color + 0.055f) / 1.055f, 2.4f); };
32 Записывает в Color.X значение SRGBToLinearFloat(Color.X)
33 Записывает в Color.Y значение SRGBToLinearFloat(Color.Y)
34 Записывает в Color.Z значение SRGBToLinearFloat(Color.Z)
```

<a id="sym-1439126"></a>

## UE::Geometry::LinearColors::SRGBToLinear::__anon5cf32b690102

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 28 · function

```
float UE::Geometry::LinearColors::SRGBToLinear::__anon5cf32b690102(const float Color)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
29 Возвращает (Color <= 0.04045f) ? Color / 12.92f : FMathf::Pow((Color + 0.055f) / 1.055f, 2.4f)
```

<a id="sym-1439127"></a>

## UE::Geometry::LinearColors::LinearToSRGB

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 39 · function

```
void UE::Geometry::LinearColors::LinearToSRGB(VectorType & Color)
```

AST · строки 39–50

```
42 Объявляет — auto LinearToSRGBFloat = [](const float Color) -> float { return (Color <= 0.0031308f) ? Color * 12.92f : 1.055f * FMathf::Pow(Color, 1.0f / 2.4f) - 0.055f; };
47 Записывает в Color.X значение LinearToSRGBFloat(Color.X)
48 Записывает в Color.Y значение LinearToSRGBFloat(Color.Y)
49 Записывает в Color.Z значение LinearToSRGBFloat(Color.Z)
```

<a id="sym-1439128"></a>

## UE::Geometry::LinearColors::LinearToSRGB::__anon5cf32b690202

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 43 · function

```
float UE::Geometry::LinearColors::LinearToSRGB::__anon5cf32b690202(const float Color)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает (Color <= 0.0031308f) ? Color * 12.92f : 1.055f * FMathf::Pow(Color, 1.0f / 2.4f) - 0.055f
```

<a id="sym-1439129"></a>

## UE::Geometry::LinearColors::MakeColor3f

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 53 · function

```
VectorType UE::Geometry::LinearColors::MakeColor3f(float R,float G,float B)
```

Возвращает результат VectorType с аргументами R, G, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает VectorType(R, G, B)
```

<a id="sym-1439130"></a>

## UE::Geometry::LinearColors::MakeColor4f

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 59 · function

```
VectorType UE::Geometry::LinearColors::MakeColor4f(float R,float G,float B,float A)
```

Возвращает результат VectorType с аргументами R, G, B, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает VectorType(R, G, B, A)
```

<a id="sym-1439131"></a>

## UE::Geometry::LinearColors::SelectColor

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 241 · function

```
VectorType UE::Geometry::LinearColors::SelectColor(int32 Index)
```

AST · строки 241–253

```
243 Объявляет — static const FLinearColor ColorMap[] = { SpringGreen3f(), Plum3f(), Khaki3f(), PaleGreen3f(), LightSteelBlue3f(), Aquamarine3f(), Salmon3f(), Goldenrod3f(), LightSeaGreen3f(), IndianRed3f(), DarkSalmon3f(), Coral3f(), Burlywood3f(), GreenYellow3f(), Lavender3f(), MediumAquamarine3f(), Thistle3f(), Wheat3f(), LightSkyBlue3f(), LightPink3f(), MediumSpringGreen3f() };
252 Возвращает VectorType( (Index <= 0) ? White3f() : ColorMap[(Index-1) % (7*3)] )
```

<a id="sym-1439132"></a>

## UE::Geometry::LinearColors::SelectFColor

Source/Runtime/GeometryCore/Public/Util/ColorConstants.h, строка 261 · prototype

```
FColor UE::Geometry::LinearColors::SelectFColor(int32 Index)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434040)

Комментарий исходника

```
Select a FColor from a fixed color palette based on given Index
@param Index arbitrary integer
@return Color selected from a fixed set, or White if Index < 0
```

<a id="sym-1439133"></a>

## UE::Geometry::FCompactMaps::SetIdentity

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 33 · function

```
void UE::Geometry::FCompactMaps::SetIdentity(int32 NumVertMappings,int32 NumTriMappings)
```

AST · строки 33–37

```
35 Вызывает SetIdentityVertexMap(NumVertMappings)
36 Вызывает SetIdentityTriangleMap(NumTriMappings)
```

<a id="sym-1439134"></a>

## UE::Geometry::FCompactMaps::SetIdentityVertexMap

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 44 · function

```
void UE::Geometry::FCompactMaps::SetIdentityVertexMap(int32 NumVertMappings)
```

AST · строки 44–51

```
46 Вызывает VertMap.SetNumUninitialized(NumVertMappings)
47 Цикл — for (int32 i = 0; i < NumVertMappings; ++i)
49   Записывает в VertMap[i] значение i
```

<a id="sym-1439135"></a>

## UE::Geometry::FCompactMaps::SetIdentityTriangleMap

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 58 · function

```
void UE::Geometry::FCompactMaps::SetIdentityTriangleMap(int32 NumTriMappings)
```

AST · строки 58–65

```
60 Вызывает TriMap.SetNumUninitialized(NumTriMappings)
61 Цикл — for (int32 i = 0; i < NumTriMappings; ++i)
63   Записывает в TriMap[i] значение i
```

<a id="sym-1439136"></a>

## UE::Geometry::FCompactMaps::Reset

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 73 · function

```
void UE::Geometry::FCompactMaps::Reset(int32 NumVertMappings,int32 NumTriMappings,bool bInitializeWithInvalidID)
```

AST · строки 73–77

```
75 Вызывает ResetVertexMap(NumVertMappings, bInitializeWithInvalidID)
76 Вызывает ResetTriangleMap(NumTriMappings, bInitializeWithInvalidID)
```

<a id="sym-1439137"></a>

## UE::Geometry::FCompactMaps::ResetVertexMap

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 84 · function

```
void UE::Geometry::FCompactMaps::ResetVertexMap(int32 NumVertMappings,bool bInitializeWithInvalidID)
```

AST · строки 84–94

```
86 Вызывает VertMap.SetNumUninitialized(NumVertMappings)
87 Если (bInitializeWithInvalidID)
89   Цикл — for (int32 i = 0; i < NumVertMappings; i++)
91     Записывает в VertMap[i] значение InvalidID
```

<a id="sym-1439138"></a>

## UE::Geometry::FCompactMaps::ResetTriangleMap

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 101 · function

```
void UE::Geometry::FCompactMaps::ResetTriangleMap(int32 NumTriMappings,bool bInitializeWithInvalidID)
```

AST · строки 101–111

```
103 Вызывает TriMap.SetNumUninitialized(NumTriMappings)
104 Если (bInitializeWithInvalidID)
106   Цикл — for (int32 i = 0; i < NumTriMappings; ++i)
108     Записывает в TriMap[i] значение InvalidID
```

<a id="sym-1439139"></a>

## UE::Geometry::FCompactMaps::Reset

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 114 · function

```
void UE::Geometry::FCompactMaps::Reset()
```

AST · строки 114–118

```
116 Вызывает VertMap.Reset()
117 Вызывает TriMap.Reset()
```

<a id="sym-1439140"></a>

## UE::Geometry::FCompactMaps::VertexMapIsSet

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 121 · function

```
bool UE::Geometry::FCompactMaps::VertexMapIsSet() const
```

AST · строки 121–124

```
123 Возвращает !VertMap.IsEmpty()
```

<a id="sym-1439141"></a>

## UE::Geometry::FCompactMaps::TriangleMapIsSet

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 127 · function

```
bool UE::Geometry::FCompactMaps::TriangleMapIsSet() const
```

AST · строки 127–130

```
129 Возвращает !TriMap.IsEmpty()
```

<a id="sym-1439142"></a>

## UE::Geometry::FCompactMaps::NumVertexMappings

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 133 · function

```
int32 UE::Geometry::FCompactMaps::NumVertexMappings() const
```

Возвращает результат VertMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает VertMap.Num()
```

<a id="sym-1439143"></a>

## UE::Geometry::FCompactMaps::NumTriangleMappings

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 139 · function

```
int32 UE::Geometry::FCompactMaps::NumTriangleMappings() const
```

Возвращает результат TriMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает TriMap.Num()
```

<a id="sym-1439144"></a>

## UE::Geometry::FCompactMaps::SetVertexMapping

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 145 · function

```
void UE::Geometry::FCompactMaps::SetVertexMapping(int32 FromID,int32 ToID)
```

AST · строки 145–149

```
147 Вызывает checkSlow(FromID >= ToID)
148 Записывает в VertMap[FromID] значение ToID
```

<a id="sym-1439145"></a>

## UE::Geometry::FCompactMaps::SetTriangleMapping

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 152 · function

```
void UE::Geometry::FCompactMaps::SetTriangleMapping(int32 FromID,int32 ToID)
```

AST · строки 152–156

```
154 Вызывает checkSlow(FromID >= ToID)
155 Записывает в TriMap[FromID] значение ToID
```

<a id="sym-1439146"></a>

## UE::Geometry::FCompactMaps::GetVertexMapping

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 159 · function

```
int32 UE::Geometry::FCompactMaps::GetVertexMapping(int32 FromID) const
```

Возвращает результат индексирования VertMap значением FromID. Проверка допустимости индекса внутри оператора [] зависит от типа VertMap.

AST · строки 159–162

```
161 Возвращает VertMap[FromID]
```

<a id="sym-1439147"></a>

## UE::Geometry::FCompactMaps::GetVertexMapping

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 165 · function

```
FIndex3i UE::Geometry::FCompactMaps::GetVertexMapping(FIndex3i FromIDs) const
```

AST · строки 165–168

```
167 Возвращает {VertMap[FromIDs[0]], VertMap[FromIDs[1]], VertMap[FromIDs[2]]}
```

<a id="sym-1439148"></a>

## UE::Geometry::FCompactMaps::GetTriangleMapping

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 171 · function

```
int32 UE::Geometry::FCompactMaps::GetTriangleMapping(int32 FromID) const
```

Возвращает результат индексирования TriMap значением FromID. Проверка допустимости индекса внутри оператора [] зависит от типа TriMap.

AST · строки 171–174

```
173 Возвращает TriMap[FromID]
```

<a id="sym-1439149"></a>

## UE::Geometry::FCompactMaps::Validate

Source/Runtime/GeometryCore/Public/Util/CompactMaps.h, строка 177 · function

```
bool UE::Geometry::FCompactMaps::Validate() const
```

AST · строки 177–194

```
179 Цикл — for (int32 Idx = 0; Idx < VertMap.Num(); Idx++)
181   Если (VertMap[Idx] > Idx)
183     Возвращает false
186 Цикл — for (int32 Idx = 0; Idx < TriMap.Num(); Idx++)
188   Если (TriMap[Idx] > Idx)
190     Возвращает false
193 Возвращает true
```

<a id="sym-1439150"></a>

## UE::Geometry::TDynamicVector::NumBitsNeeded

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 31 · function

```
uint32 UE::Geometry::TDynamicVector::NumBitsNeeded(const uint32 N)
```

AST · строки 31–33

```
32 Возвращает N <= 1 ? 0 : 1 + NumBitsNeeded((N + 1) / 2)
```

<a id="sym-1439151"></a>

## UE::Geometry::TDynamicVector::GetBlockIndex

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 35 · function

```
uint32 UE::Geometry::TDynamicVector::GetBlockIndex(const uint32 Index)
```

AST · строки 35–39

```
37 Объявляет — constexpr int BlockBitsShift = NumBitsNeeded(BlockSize);
38 Возвращает Index >> BlockBitsShift
```

<a id="sym-1439152"></a>

## UE::Geometry::TDynamicVector::GetIndexInBlock

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 41 · function

```
uint32 UE::Geometry::TDynamicVector::GetIndexInBlock(const uint32 Index)
```

AST · строки 41–45

```
43 Объявляет — constexpr int BlockBitMask = BlockSize - 1;
44 Возвращает Index & BlockBitMask
```

<a id="sym-1439153"></a>

## UE::Geometry::TDynamicVector::TDynamicVector

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 50 · function

```
UE::Geometry::TDynamicVector::TDynamicVector()
```

Передаёт управление AddAllocatedBlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает AddAllocatedBlock()
```

<a id="sym-1439154"></a>

## UE::Geometry::TDynamicVector::TDynamicVector

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 55 · function

```
UE::Geometry::TDynamicVector::TDynamicVector(const TDynamicVector & Copy)
```

AST · строки 55–65

```
56 Инициализирует — : CurBlock(Copy.CurBlock) , CurBlockUsed(Copy.CurBlockUsed)
59 Объявляет — const int32 N = Copy.Blocks.Num();
60 Вызывает Blocks.Reserve(N)
61 Цикл — for (int32 k = 0; k < N; ++k)
63   Вызывает Blocks.Add(new TBlock(*Copy.Blocks[k]))
```

<a id="sym-1439155"></a>

## UE::Geometry::TDynamicVector::TDynamicVector

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 67 · function

```
UE::Geometry::TDynamicVector::TDynamicVector(TDynamicVector && Moved)
```

AST · строки 67–75

```
68 Инициализирует — : CurBlock(Moved.CurBlock) , CurBlockUsed(Moved.CurBlockUsed) , Blocks(MoveTemp(Moved.Blocks))
72 Записывает в Moved.CurBlock значение 0
73 Записывает в Moved.CurBlockUsed значение 0
74 Вызывает Moved.AddAllocatedBlock()
```

<a id="sym-1439156"></a>

## UE::Geometry::TDynamicVector::operator =

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 77 · function

```
TDynamicVector & UE::Geometry::TDynamicVector::operator =(const TDynamicVector & Copy)
```

Границы Ctags · строки 77–91

```
79 Если (this != &Copy)
81   Объявляет — const int32 N = Copy.Blocks.Num();
82   Вызывает Empty(N)
83   Записывает в CurBlock значение Copy.CurBlock
84   Записывает в CurBlockUsed значение Copy.CurBlockUsed
85   Цикл — for (int32 k = 0; k < N; ++k)
87     Вызывает Blocks.Add(new TBlock(*Copy.Blocks[k]))
90 Возвращает *this
```

<a id="sym-1439157"></a>

## UE::Geometry::TDynamicVector::operator =

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 93 · function

```
TDynamicVector & UE::Geometry::TDynamicVector::operator =(TDynamicVector && Moved)
```

Границы Ctags · строки 93–108

```
95 Если (this != &Moved)
97   Вызывает Empty()
99   Записывает в CurBlock значение Moved.CurBlock
100   Записывает в CurBlockUsed значение Moved.CurBlockUsed
101   Записывает в Blocks значение MoveTemp(Moved.Blocks)
103   Записывает в Moved.CurBlock значение 0
104   Записывает в Moved.CurBlockUsed значение 0
105   Вызывает Moved.AddAllocatedBlock()
107 Возвращает *this
```

<a id="sym-1439158"></a>

## UE::Geometry::TDynamicVector::TDynamicVector

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 110 · function

```
UE::Geometry::TDynamicVector::TDynamicVector(const TArray<Type> & Array)
```

AST · строки 110–119

```
112 Объявляет — const uint32 N = static_cast<uint32>(Array.Num());
113 Вызывает SetNum(N)
114 Объявляет — const Type* ArrayPtr = Array.GetData();
115 Цикл — for (uint32 Idx = 0; Idx < N; ++Idx)
117   Записывает в (*this)[Idx] значение ArrayPtr[Idx]
```

<a id="sym-1439159"></a>

## UE::Geometry::TDynamicVector::TDynamicVector

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 121 · function

```
UE::Geometry::TDynamicVector::TDynamicVector(TArrayView<const Type> Array)
```

AST · строки 121–130

```
123 Объявляет — const uint32 N = static_cast<uint32>(Array.Num());
124 Вызывает SetNum(N)
125 Объявляет — const Type* ArrayPtr = Array.GetData();
126 Цикл — for (uint32 Idx = 0; Idx < N; ++Idx)
128   Записывает в (*this)[Idx] значение ArrayPtr[Idx]
```

<a id="sym-1439160"></a>

## UE::Geometry::TDynamicVector::~TDynamicVector

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 132 · function

```
UE::Geometry::TDynamicVector::~TDynamicVector()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает Empty()
```

<a id="sym-1439161"></a>

## UE::Geometry::TDynamicVector::Clear

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 137 · prototype

```
void UE::Geometry::TDynamicVector::Clear()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439237)

<a id="sym-1439162"></a>

## UE::Geometry::TDynamicVector::Fill

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 138 · prototype

```
void UE::Geometry::TDynamicVector::Fill(const Type & Value)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439238)

<a id="sym-1439163"></a>

## UE::Geometry::TDynamicVector::Resize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 139 · prototype

```
void UE::Geometry::TDynamicVector::Resize(unsigned int Count)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439239)

<a id="sym-1439164"></a>

## UE::Geometry::TDynamicVector::Resize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 140 · prototype

```
void UE::Geometry::TDynamicVector::Resize(unsigned int Count,const Type & InitValue)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439240)

<a id="sym-1439165"></a>

## UE::Geometry::TDynamicVector::SetMinimumSize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 142 · prototype

```
bool UE::Geometry::TDynamicVector::SetMinimumSize(unsigned int Count,const Type & InitValue)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439241)

Комментарий исходника

```
Resize if Num() is less than Count; returns true if resize occurred
```

<a id="sym-1439166"></a>

## UE::Geometry::TDynamicVector::SetNum

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 143 · function

```
void UE::Geometry::TDynamicVector::SetNum(unsigned int Count)
```

Передаёт управление Resize с аргументами Count. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает Resize(Count)
```

<a id="sym-1439167"></a>

## UE::Geometry::TDynamicVector::IsEmpty

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 145 · function

```
bool UE::Geometry::TDynamicVector::IsEmpty() const
```

AST · строки 145–145

```
145 Возвращает CurBlock == 0 && CurBlockUsed == 0
```

<a id="sym-1439168"></a>

## UE::Geometry::TDynamicVector::GetLength

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 146 · function

```
size_t UE::Geometry::TDynamicVector::GetLength() const
```

AST · строки 146–146

```
146 Возвращает CurBlock * BlockSize + CurBlockUsed
```

<a id="sym-1439169"></a>

## UE::Geometry::TDynamicVector::Num

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 147 · function

```
size_t UE::Geometry::TDynamicVector::Num() const
```

Возвращает результат GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает GetLength()
```

<a id="sym-1439170"></a>

## UE::Geometry::TDynamicVector::GetBlockSize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 148 · function

```
int32 UE::Geometry::TDynamicVector::GetBlockSize()
```

AST · строки 148–148

```
148 Возвращает BlockSize
```

<a id="sym-1439171"></a>

## UE::Geometry::TDynamicVector::GetByteCount

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 149 · function

```
size_t UE::Geometry::TDynamicVector::GetByteCount() const
```

AST · строки 149–149

```
149 Возвращает Blocks.Num() * BlockSize * sizeof(Type)
```

<a id="sym-1439172"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 151 · prototype

```
void UE::Geometry::TDynamicVector::Add(const Type & Data)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439242)

<a id="sym-1439173"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 152 · prototype

```
void UE::Geometry::TDynamicVector::Add(const TDynamicVector<Type,BlockSizeData> & Data)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439243)

<a id="sym-1439174"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 153 · prototype

```
void UE::Geometry::TDynamicVector::Add(const TArray<Type> & Data)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439244)

<a id="sym-1439175"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 154 · prototype

```
void UE::Geometry::TDynamicVector::Add(TArrayView<const Type> Data)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439245)

<a id="sym-1439176"></a>

## UE::Geometry::TDynamicVector::PopBack

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 155 · prototype

```
void UE::Geometry::TDynamicVector::PopBack()
```

[Разбор связанной реализации](symbols-1440.md#sym-1439246)

<a id="sym-1439177"></a>

## UE::Geometry::TDynamicVector::InsertAt

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 157 · prototype

```
void UE::Geometry::TDynamicVector::InsertAt(const Type & Data,unsigned int Index)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439248)

<a id="sym-1439178"></a>

## UE::Geometry::TDynamicVector::InsertAt

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 158 · prototype

```
void UE::Geometry::TDynamicVector::InsertAt(const Type & Data,unsigned int Index,const Type & InitValue)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439249)

<a id="sym-1439179"></a>

## UE::Geometry::TDynamicVector::ElementAt

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 159 · prototype

```
Type & UE::Geometry::TDynamicVector::ElementAt(unsigned int Index,Type InitialValue=Type{})
```

[Разбор связанной реализации](symbols-1440.md#sym-1439247)

<a id="sym-1439180"></a>

## UE::Geometry::TDynamicVector::Front

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 161 · function

```
const Type & UE::Geometry::TDynamicVector::Front() const
```

Границы Ctags · строки 161–165

```
163 Вызывает checkSlow(CurBlockUsed > 0)
164 Возвращает GetElement(0, 0)
```

<a id="sym-1439181"></a>

## UE::Geometry::TDynamicVector::Back

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 167 · function

```
const Type & UE::Geometry::TDynamicVector::Back() const
```

Границы Ctags · строки 167–171

```
169 Вызывает checkSlow(CurBlockUsed > 0)
170 Возвращает GetElement(CurBlock, CurBlockUsed - 1)
```

<a id="sym-1439182"></a>

## UE::Geometry::TDynamicVector::operator []

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 176 · function

```
FORCENOINLINE const Type & UE::Geometry::TDynamicVector::operator [](uint32 Index) const
```

Границы Ctags · строки 176–180

```
178 Вызывает checkSlow(Index < Num())
179 Возвращает GetElement(GetBlockIndex(Index), GetIndexInBlock(Index))
```

<a id="sym-1439183"></a>

## UE::Geometry::TDynamicVector::operator []

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 185 · function

```
FORCENOINLINE Type & UE::Geometry::TDynamicVector::operator [](uint32 Index)
```

Границы Ctags · строки 185–188

```
187 Возвращает const_cast<Type&>(const_cast<const TDynamicVector&>(*this)[Index])
```

<a id="sym-1439184"></a>

## UE::Geometry::TDynamicVector::Apply

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 192 · prototype

```
void UE::Geometry::TDynamicVector::Apply(const Func & ApplyFunc)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439250)

Комментарий исходника

```
apply ApplyFunc() to each member sequentially
```

<a id="sym-1439185"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 201 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,TDynamicVector & Vec)
```

Границы Ctags · строки 201–205

```
203 Вызывает Vec.Serialize<false, false>(Ar)
204 Возвращает Ar
```

<a id="sym-1439186"></a>

## UE::Geometry::TDynamicVector::Serialize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 214 · prototype

```
void UE::Geometry::TDynamicVector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439251)

Комментарий исходника

```
Serialize vector to and from an archive
@tparam bForceBulkSerialization Forces serialization to consider data to be trivial and serialize it in bulk to potentially achieve better performance.
@tparam bUseCompression Use compression to serialize data; the resulting size will likely be smaller but serialization will take significantly longer.
@param Ar Archive to serialize with
```

<a id="sym-1439187"></a>

## UE::Geometry::TDynamicVector::FIterator::operator *

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 222 · function

```
const Type & UE::Geometry::TDynamicVector::FIterator::operator *() const
```

Границы Ctags · строки 222–225

```
224 Возвращает (*DVector)[Idx]
```

<a id="sym-1439188"></a>

## UE::Geometry::TDynamicVector::FIterator::operator *

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 226 · function

```
Type & UE::Geometry::TDynamicVector::FIterator::operator *()
```

Границы Ctags · строки 226–229

```
228 Возвращает (*DVector)[Idx]
```

<a id="sym-1439189"></a>

## UE::Geometry::TDynamicVector::FIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 230 · function

```
FIterator & UE::Geometry::TDynamicVector::FIterator::operator ++()
```

Границы Ctags · строки 230–234

```
232 Операция — Idx++
233 Возвращает *this
```

<a id="sym-1439190"></a>

## UE::Geometry::TDynamicVector::FIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 235 · function

```
FIterator UE::Geometry::TDynamicVector::FIterator::operator ++(int)
```

AST · строки 235–240

```
237 Объявляет — FIterator Copy(*this);
238 Операция — Idx++
239 Возвращает Copy
```

<a id="sym-1439191"></a>

## UE::Geometry::TDynamicVector::FIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 241 · function

```
bool UE::Geometry::TDynamicVector::FIterator::operator ==(const FIterator & Itr2) const
```

AST · строки 241–244

```
243 Возвращает DVector == Itr2.DVector && Idx == Itr2.Idx
```

<a id="sym-1439192"></a>

## UE::Geometry::TDynamicVector::FIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 245 · function

```
bool UE::Geometry::TDynamicVector::FIterator::operator !=(const FIterator & Itr2) const
```

AST · строки 245–248

```
247 Возвращает DVector != Itr2.DVector || Idx != Itr2.Idx
```

<a id="sym-1439193"></a>

## UE::Geometry::TDynamicVector::FIterator::FIterator

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 252 · function

```
UE::Geometry::TDynamicVector::FIterator::FIterator(TDynamicVector * DVectorIn,unsigned int IdxIn)
```

AST · строки 252–253

```
253 Инициализирует — : DVector(DVectorIn), Idx(IdxIn)
253 Пустое тело функции.
```

<a id="sym-1439194"></a>

## UE::Geometry::TDynamicVector::begin

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 259 · function

```
FIterator UE::Geometry::TDynamicVector::begin()
```

AST · строки 259–262

```
261 Возвращает FIterator{this, 0}
```

<a id="sym-1439195"></a>

## UE::Geometry::TDynamicVector::end

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 264 · function

```
FIterator UE::Geometry::TDynamicVector::end()
```

AST · строки 264–267

```
266 Возвращает FIterator{this, (unsigned int)GetLength()}
```

<a id="sym-1439196"></a>

## UE::Geometry::TDynamicVector::FConstIterator::operator *

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 275 · function

```
const Type & UE::Geometry::TDynamicVector::FConstIterator::operator *() const
```

Границы Ctags · строки 275–278

```
277 Возвращает (*DVector)[Idx]
```

<a id="sym-1439197"></a>

## UE::Geometry::TDynamicVector::FConstIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 279 · function

```
FConstIterator & UE::Geometry::TDynamicVector::FConstIterator::operator ++()
```

Границы Ctags · строки 279–283

```
281 Операция — Idx++
282 Возвращает *this
```

<a id="sym-1439198"></a>

## UE::Geometry::TDynamicVector::FConstIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 284 · function

```
FConstIterator UE::Geometry::TDynamicVector::FConstIterator::operator ++(int)
```

AST · строки 284–289

```
286 Объявляет — FConstIterator Copy(*this);
287 Операция — Idx++
288 Возвращает Copy
```

<a id="sym-1439199"></a>

## UE::Geometry::TDynamicVector::FConstIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 290 · function

```
bool UE::Geometry::TDynamicVector::FConstIterator::operator ==(const FConstIterator & Itr2) const
```

AST · строки 290–293

```
292 Возвращает DVector == Itr2.DVector && Idx == Itr2.Idx
```

<a id="sym-1439200"></a>

## UE::Geometry::TDynamicVector::FConstIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 294 · function

```
bool UE::Geometry::TDynamicVector::FConstIterator::operator !=(const FConstIterator & Itr2) const
```

AST · строки 294–297

```
296 Возвращает DVector != Itr2.DVector || Idx != Itr2.Idx
```

<a id="sym-1439201"></a>

## UE::Geometry::TDynamicVector::FConstIterator::FConstIterator

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 301 · function

```
UE::Geometry::TDynamicVector::FConstIterator::FConstIterator(const TDynamicVector * DVectorIn,unsigned int IdxIn)
```

AST · строки 301–302

```
302 Инициализирует — : DVector(DVectorIn), Idx(IdxIn)
302 Пустое тело функции.
```

<a id="sym-1439202"></a>

## UE::Geometry::TDynamicVector::begin

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 308 · function

```
FConstIterator UE::Geometry::TDynamicVector::begin() const
```

AST · строки 308–311

```
310 Возвращает FConstIterator{this, 0}
```

<a id="sym-1439203"></a>

## UE::Geometry::TDynamicVector::end

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 313 · function

```
FConstIterator UE::Geometry::TDynamicVector::end() const
```

AST · строки 313–316

```
315 Возвращает FConstIterator{this, (unsigned int)GetLength()}
```

<a id="sym-1439204"></a>

## UE::Geometry::TDynamicVector::AddAllocatedBlock

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 329 · function

```
void UE::Geometry::TDynamicVector::AddAllocatedBlock()
```

Передаёт управление Blocks.Add с аргументами new TBlock. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает Blocks.Add(new TBlock)
```

<a id="sym-1439205"></a>

## UE::Geometry::TDynamicVector::Empty

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 334 · function

```
void UE::Geometry::TDynamicVector::Empty(int32 NewReservedBlockCount=0)
```

AST · строки 334–341

```
336 Цикл — for (int32 k = 0, N = Blocks.Num(); k < N; ++k)
338   Операция — delete Blocks[k]
340 Вызывает Blocks.Empty(NewReservedBlockCount)
```

<a id="sym-1439206"></a>

## UE::Geometry::TDynamicVector::GetElement

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 343 · function

```
const Type & UE::Geometry::TDynamicVector::GetElement(int32 BlockIndex,int32 IndexInBlock) const
```

Границы Ctags · строки 343–347

```
345 Вызывает checkSlow(0 <= BlockIndex && BlockIndex < Blocks.Num() && 0 <= IndexInBlock && IndexInBlock < BlockSize)
346 Возвращает Blocks.GetData()[BlockIndex]->Elements[IndexInBlock]
```

<a id="sym-1439207"></a>

## UE::Geometry::TDynamicVector::GetElement

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 349 · function

```
Type & UE::Geometry::TDynamicVector::GetElement(int32 BlockIndex,int32 IndexInBlock)
```

Границы Ctags · строки 349–352

```
351 Возвращает const_cast<Type&>(const_cast<const TDynamicVector&>(*this).GetElement(BlockIndex, IndexInBlock))
```

<a id="sym-1439208"></a>

## UE::Geometry::TDynamicVector::TruncateBlocks

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 354 · function

```
void UE::Geometry::TDynamicVector::TruncateBlocks(int32 NewBlockCount,EAllowShrinking AllowShrinking)
```

AST · строки 354–367

```
356 Если (Blocks.Num() - NewBlockCount <= 0)
358   Завершает вызов без значения
361 Цикл — for (int32 k = NewBlockCount; k < Blocks.Num(); ++k)
363   Операция — delete Blocks[k]
364   Записывает в Blocks[k] значение nullptr
366 Вызывает Blocks.RemoveAt(NewBlockCount, Blocks.Num() - NewBlockCount, AllowShrinking)
```

<a id="sym-1439209"></a>

## UE::Geometry::operator ==

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 370 · function

```
bool UE::Geometry::operator ==(const TDynamicVector & Lhs,const TDynamicVector<Type,BlockSizeRhs> & Rhs)
```

AST · строки 370–406

```
372 Если (Lhs.Num() != Rhs.Num())
374   Возвращает false
377 Если (Lhs.IsEmpty())
379   Возвращает true
382 Если (BlockSize == BlockSizeRhs)
384   Объявляет — const uint32 LhsCurBlock = Lhs.CurBlock;
385   Цикл — for (uint32 BlockIndex = 0; BlockIndex < LhsCurBlock; ++BlockIndex)
387     Если (!CompareItems(&Lhs.Blocks[BlockIndex]->Elements[0], &Rhs.Blocks[BlockIndex]->Elements[0], BlockSize))
389       Возвращает false
392   Возвращает CompareItems(&Lhs.Blocks[LhsCurBlock]->Elements[0], &Rhs.Blocks[LhsCurBlock]->Elements[0], Lhs.CurBlockUsed)
394 Иначе
396   Цикл — for (int32 Index = 0, Num = Lhs.Num(); Index < Num; ++Index)
398     Если (!(Lhs[Index] == Rhs[Index]))
400       Возвращает false
404   Возвращает true
```

<a id="sym-1439210"></a>

## UE::Geometry::operator !=

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 409 · function

```
bool UE::Geometry::operator !=(const TDynamicVector & Lhs,const TDynamicVector<Type,BlockSizeRhs> & Rhs)
```

AST · строки 409–412

```
411 Возвращает !(Lhs == Rhs)
```

<a id="sym-1439211"></a>

## UE::Geometry::TDynamicVector::SetCurBlock

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 414 · function

```
void UE::Geometry::TDynamicVector::SetCurBlock(SIZE_T Count)
```

AST · строки 414–422

```
419 Объявляет — const int32 LastItemIndex = int32(Count - 1);
420 Записывает в CurBlock значение Count != 0 ? GetBlockIndex(LastItemIndex) : 0
421 Записывает в CurBlockUsed значение Count != 0 ? GetIndexInBlock(LastItemIndex) + 1 : 0
```

<a id="sym-1439212"></a>

## UE::Geometry::TDynamicVectorN::TDynamicVectorN

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 429 · prototype

```
UE::Geometry::TDynamicVectorN::TDynamicVectorN()
```

Явное объявление · строки 429–429

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439213"></a>

## UE::Geometry::TDynamicVectorN::TDynamicVectorN

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 430 · prototype

```
UE::Geometry::TDynamicVectorN::TDynamicVectorN(const TDynamicVectorN & Copy)
```

Явное объявление · строки 430–430

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439214"></a>

## UE::Geometry::TDynamicVectorN::TDynamicVectorN

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 431 · prototype

```
UE::Geometry::TDynamicVectorN::TDynamicVectorN(TDynamicVectorN && Moved)
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439215"></a>

## UE::Geometry::TDynamicVectorN::operator =

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 432 · prototype

```
TDynamicVectorN & UE::Geometry::TDynamicVectorN::operator =(const TDynamicVectorN & Copy)
```

Явное объявление · строки 432–432

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1439216"></a>

## UE::Geometry::TDynamicVectorN::operator =

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 433 · prototype

```
TDynamicVectorN & UE::Geometry::TDynamicVectorN::operator =(TDynamicVectorN && Moved)
```

Явное объявление · строки 433–433

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1439217"></a>

## UE::Geometry::TDynamicVectorN::Clear

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 435 · function

```
void UE::Geometry::TDynamicVectorN::Clear()
```

Передаёт управление Data.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает Data.Clear()
```

<a id="sym-1439218"></a>

## UE::Geometry::TDynamicVectorN::Fill

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 439 · function

```
void UE::Geometry::TDynamicVectorN::Fill(const Type & Value)
```

Передаёт управление Data.Fill с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает Data.Fill(Value)
```

<a id="sym-1439219"></a>

## UE::Geometry::TDynamicVectorN::Resize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 443 · function

```
void UE::Geometry::TDynamicVectorN::Resize(unsigned int Count)
```

Передаёт управление Data.Resize с аргументами Count * N. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает Data.Resize(Count * N)
```

<a id="sym-1439220"></a>

## UE::Geometry::TDynamicVectorN::Resize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 447 · function

```
void UE::Geometry::TDynamicVectorN::Resize(unsigned int Count,const Type & InitValue)
```

Передаёт управление Data.Resize с аргументами Count * N, InitValue. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает Data.Resize(Count * N, InitValue)
```

<a id="sym-1439221"></a>

## UE::Geometry::TDynamicVectorN::IsEmpty

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 451 · function

```
bool UE::Geometry::TDynamicVectorN::IsEmpty() const
```

Возвращает результат Data.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает Data.IsEmpty()
```

<a id="sym-1439222"></a>

## UE::Geometry::TDynamicVectorN::GetLength

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 455 · function

```
size_t UE::Geometry::TDynamicVectorN::GetLength() const
```

AST · строки 455–458

```
457 Возвращает Data.GetLength() / N
```

<a id="sym-1439223"></a>

## UE::Geometry::TDynamicVectorN::GetBlockSize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 459 · function

```
int UE::Geometry::TDynamicVectorN::GetBlockSize() const
```

Возвращает результат Data.GetBlockSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает Data.GetBlockSize()
```

<a id="sym-1439224"></a>

## UE::Geometry::TDynamicVectorN::GetByteCount

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 463 · function

```
size_t UE::Geometry::TDynamicVectorN::GetByteCount() const
```

Возвращает результат Data.GetByteCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает Data.GetByteCount()
```

<a id="sym-1439225"></a>

## UE::Geometry::TDynamicVectorN::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 474 · function

```
void UE::Geometry::TDynamicVectorN::Add(const ElementVectorN & AddData)
```

AST · строки 474–481

```
477 Цикл — for (int i = 0; i < N; i++)
479   Вызывает Data.Add(AddData.Data[i])
```

<a id="sym-1439226"></a>

## UE::Geometry::TDynamicVectorN::PopBack

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 483 · function

```
void UE::Geometry::TDynamicVectorN::PopBack()
```

AST · строки 483–489

```
485 Цикл — for (int i = 0; i < N; i++)
487   Вызывает PopBack()
```

<a id="sym-1439227"></a>

## UE::Geometry::TDynamicVectorN::InsertAt

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 491 · function

```
void UE::Geometry::TDynamicVectorN::InsertAt(const ElementVectorN & AddData,unsigned int Index)
```

AST · строки 491–497

```
493 Цикл — for (int i = 1; i <= N; i++)
495   Вызывает Data.InsertAt(AddData.Data[N - i], N * (Index + 1) - i)
```

<a id="sym-1439228"></a>

## UE::Geometry::TDynamicVectorN::operator ()

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 499 · function

```
Type & UE::Geometry::TDynamicVectorN::operator ()(unsigned int TopIndex,unsigned int SubIndex)
```

Границы Ctags · строки 499–502

```
501 Возвращает Data[TopIndex * N + SubIndex]
```

<a id="sym-1439229"></a>

## UE::Geometry::TDynamicVectorN::operator ()

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 503 · function

```
const Type & UE::Geometry::TDynamicVectorN::operator ()(unsigned int TopIndex,unsigned int SubIndex) const
```

Границы Ctags · строки 503–506

```
505 Возвращает Data[TopIndex * N + SubIndex]
```

<a id="sym-1439230"></a>

## UE::Geometry::TDynamicVectorN::SetVector2

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 507 · function

```
void UE::Geometry::TDynamicVectorN::SetVector2(unsigned int TopIndex,const TVector2<Type> & V)
```

AST · строки 507–513

```
509 Вызывает check(N >= 2)
510 Объявляет — unsigned int i = TopIndex * N;
511 Записывает в Data[i] значение V.X
512 Записывает в Data[i + 1] значение V.Y
```

<a id="sym-1439231"></a>

## UE::Geometry::TDynamicVectorN::SetVector3

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 514 · function

```
void UE::Geometry::TDynamicVectorN::SetVector3(unsigned int TopIndex,const TVector<Type> & V)
```

AST · строки 514–521

```
516 Вызывает check(N >= 3)
517 Объявляет — unsigned int i = TopIndex * N;
518 Записывает в Data[i] значение V.X
519 Записывает в Data[i + 1] значение V.Y
520 Записывает в Data[i + 2] значение V.Z
```

<a id="sym-1439232"></a>

## UE::Geometry::TDynamicVectorN::AsVector2

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 522 · function

```
TVector2<Type> UE::Geometry::TDynamicVectorN::AsVector2(unsigned int TopIndex) const
```

AST · строки 522–528

```
524 Вызывает check(N >= 2)
525 Возвращает TVector2<Type>( Data[TopIndex * N + 0], Data[TopIndex * N + 1])
```

<a id="sym-1439233"></a>

## UE::Geometry::TDynamicVectorN::AsVector3

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 529 · function

```
TVector<Type> UE::Geometry::TDynamicVectorN::AsVector3(unsigned int TopIndex) const
```

AST · строки 529–536

```
531 Вызывает check(N >= 3)
532 Возвращает TVector<Type>( Data[TopIndex * N + 0], Data[TopIndex * N + 1], Data[TopIndex * N + 2])
```

<a id="sym-1439234"></a>

## UE::Geometry::TDynamicVectorN::AsIndex2

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 537 · function

```
FIndex2i UE::Geometry::TDynamicVectorN::AsIndex2(unsigned int TopIndex) const
```

AST · строки 537–543

```
539 Вызывает check(N >= 2)
540 Возвращает FIndex2i( (int)Data[TopIndex * N + 0], (int)Data[TopIndex * N + 1])
```

<a id="sym-1439235"></a>

## UE::Geometry::TDynamicVectorN::AsIndex3

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 544 · function

```
FIndex3i UE::Geometry::TDynamicVectorN::AsIndex3(unsigned int TopIndex) const
```

AST · строки 544–551

```
546 Вызывает check(N >= 3)
547 Возвращает FIndex3i( (int)Data[TopIndex * N + 0], (int)Data[TopIndex * N + 1], (int)Data[TopIndex * N + 2])
```

<a id="sym-1439236"></a>

## UE::Geometry::TDynamicVectorN::AsIndex4

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 552 · function

```
FIndex4i UE::Geometry::TDynamicVectorN::AsIndex4(unsigned int TopIndex) const
```

AST · строки 552–560

```
554 Вызывает check(N >= 4)
555 Возвращает FIndex4i( (int)Data[TopIndex * N + 0], (int)Data[TopIndex * N + 1], (int)Data[TopIndex * N + 2], (int)Data[TopIndex * N + 3])
```

<a id="sym-1439237"></a>

## UE::Geometry::TDynamicVector::Clear

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 578 · function

```
void UE::Geometry::TDynamicVector::Clear()
```

AST · строки 578–587

```
580 Вызывает TruncateBlocks(1, EAllowShrinking::No)
581 Записывает в CurBlock значение 0
582 Записывает в CurBlockUsed значение 0
583 Если (Blocks.Num() == 0)
585   Вызывает AddAllocatedBlock()
```

<a id="sym-1439238"></a>

## UE::Geometry::TDynamicVector::Fill

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 590 · function

```
void UE::Geometry::TDynamicVector::Fill(const Type & Value)
```

AST · строки 590–600

```
592 Цикл — for (uint32 BlockIndex = 0, NumBlocks = Blocks.Num(); BlockIndex < NumBlocks; ++BlockIndex)
594   Объявляет — const uint32 NumElementsInBlock = BlockIndex < NumBlocks - 1 ? BlockSize : GetLength() - BlockSize * (NumBlocks - 1);
595   Цикл — for (uint32 IndexInBlock = 0; IndexInBlock < NumElementsInBlock; ++IndexInBlock)
597     Записывает в GetElement(BlockIndex, IndexInBlock) значение Value
```

<a id="sym-1439239"></a>

## UE::Geometry::TDynamicVector::Resize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 603 · function

```
void UE::Geometry::TDynamicVector::Resize(unsigned int Count)
```

AST · строки 603–632

```
605 Если (GetLength() == Count)
607   Завершает вызов без значения
611 Объявляет — const bool bCountIsNotMultipleOfBlockSize = Count % BlockSize != 0;
612 Объявляет — const int32 NumBlocksNeeded = FMath::Max(1, static_cast<int32>(Count) / BlockSize + bCountIsNotMultipleOfBlockSize);
615 Объявляет — int32 NumBlocksCurrent = Blocks.Num();
618 Цикл с условием — while (NumBlocksCurrent < NumBlocksNeeded)
620   Вызывает AddAllocatedBlock()
621   Операция — ++NumBlocksCurrent
625 Если (NumBlocksCurrent > NumBlocksNeeded)
627   Вызывает TruncateBlocks(NumBlocksNeeded, EAllowShrinking::No)
631 Вызывает SetCurBlock(Count)
```

<a id="sym-1439240"></a>

## UE::Geometry::TDynamicVector::Resize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 635 · function

```
void UE::Geometry::TDynamicVector::Resize(unsigned int Count,const Type & InitValue)
```

AST · строки 635–643

```
637 Объявляет — size_t nCurSize = GetLength();
638 Вызывает Resize(Count)
639 Цикл — for (unsigned int Index = (unsigned int)nCurSize; Index < Count; ++Index)
641   Записывает в (*this)[Index] значение InitValue
```

<a id="sym-1439241"></a>

## UE::Geometry::TDynamicVector::SetMinimumSize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 646 · function

```
bool UE::Geometry::TDynamicVector::SetMinimumSize(unsigned int Count,const Type & InitValue)
```

AST · строки 646–659

```
648 Объявляет — size_t nCurSize = GetLength();
649 Если (Count <= nCurSize)
651   Возвращает false
653 Вызывает Resize(Count)
654 Цикл — for (unsigned int Index = (unsigned int)nCurSize; Index < Count; ++Index)
656   Записывает в (*this)[Index] значение InitValue
658 Возвращает true
```

<a id="sym-1439242"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 662 · function

```
void UE::Geometry::TDynamicVector::Add(const Type & Data)
```

AST с фрагментами · строки 662–676

```
664 Вызывает checkSlow(size_t(MAX_uint32) >= GetLength() + 1)
665 Если (CurBlockUsed == BlockSize)
667   Если (CurBlock == Blocks.Num() - 1)
669     Вызывает AddAllocatedBlock()
671   Операция — ++CurBlock
672   Записывает в CurBlockUsed значение 0
674 Записывает в GetElement(CurBlock, CurBlockUsed) значение Data
675 Операция — ++CurBlockUsed
```

<a id="sym-1439243"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 680 · function

```
void UE::Geometry::TDynamicVector::Add(const TDynamicVector<Type,BlockSizeData> & Data)
```

AST · строки 680–690

```
683 Объявляет — const uint32 Offset = Num();
684 Объявляет — const uint32 DataNum = static_cast<uint32>(Data.Num());
685 Вызывает SetNum(Offset + DataNum)
686 Цикл — for (uint32 DataIndex = 0; DataIndex < DataNum; ++DataIndex)
688   Записывает в (*this)[Offset + DataIndex] значение Data[DataIndex]
```

<a id="sym-1439244"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 693 · function

```
void UE::Geometry::TDynamicVector::Add(const TArray<Type> & Data)
```

AST · строки 693–702

```
695 Объявляет — const uint32 Offset = Num();
696 Объявляет — const uint32 DataNum = static_cast<uint32>(Data.Num());
697 Вызывает SetNum(Offset + DataNum)
698 Цикл — for (uint32 DataIndex = 0; DataIndex < DataNum; ++DataIndex)
700   Записывает в (*this)[Offset + DataIndex] значение Data[DataIndex]
```

<a id="sym-1439245"></a>

## UE::Geometry::TDynamicVector::Add

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 705 · function

```
void UE::Geometry::TDynamicVector::Add(TArrayView<const Type> Data)
```

AST · строки 705–714

```
707 Объявляет — const uint32 Offset = Num();
708 Объявляет — const uint32 DataNum = static_cast<uint32>(Data.Num());
709 Вызывает SetNum(Offset + DataNum)
710 Цикл — for (uint32 DataIndex = 0; DataIndex < DataNum; ++DataIndex)
712   Записывает в (*this)[Offset + DataIndex] значение Data[DataIndex]
```

<a id="sym-1439246"></a>

## UE::Geometry::TDynamicVector::PopBack

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 717 · function

```
void UE::Geometry::TDynamicVector::PopBack()
```

AST · строки 717–728

```
719 Если (CurBlockUsed > 0)
721   Операция — CurBlockUsed--
723 Если (CurBlockUsed == 0 && CurBlock > 0)
725   Операция — CurBlock--
726   Записывает в CurBlockUsed значение BlockSize
```

<a id="sym-1439247"></a>

## UE::Geometry::TDynamicVector::ElementAt

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 731 · function

```
Type & UE::Geometry::TDynamicVector::ElementAt(unsigned int Index,Type InitialValue)
```

Границы Ctags · строки 731–744

```
733 Объявляет — size_t s = GetLength();
734 Если (Index == s)
736   Вызывает Add(InitialValue)
738 Иначе
738   Если (Index > s)
740     Вызывает Resize(Index)
741     Вызывает Add(InitialValue)
743 Возвращает (*this)[Index]
```

<a id="sym-1439248"></a>

## UE::Geometry::TDynamicVector::InsertAt

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 747 · function

```
void UE::Geometry::TDynamicVector::InsertAt(const Type & Data,unsigned int Index)
```

AST · строки 747–763

```
749 Объявляет — size_t s = GetLength();
750 Если (Index == s)
752   Вызывает Add(Data)
754 Иначе
754   Если (Index > s)
756     Вызывает Resize(Index)
757     Вызывает Add(Data)
759   Иначе
761     Записывает в (*this)[Index] значение Data
```

<a id="sym-1439249"></a>

## UE::Geometry::TDynamicVector::InsertAt

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 766 · function

```
void UE::Geometry::TDynamicVector::InsertAt(const Type & AddData,unsigned int Index,const Type & InitValue)
```

AST · строки 766–775

```
768 Объявляет — size_t nCurSize = GetLength();
769 Вызывает InsertAt(AddData, Index)
771 Цикл — for (unsigned int i = (unsigned int)nCurSize; i < Index; ++i)
773   Записывает в (*this)[i] значение InitValue
```

<a id="sym-1439250"></a>

## UE::Geometry::TDynamicVector::Apply

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 779 · function

```
void UE::Geometry::TDynamicVector::Apply(const Func & ApplyFunc)
```

AST · строки 779–790

```
781 Цикл — for (int32 BlockIndex = 0; BlockIndex <= CurBlock; ++BlockIndex)
783   Объявляет — TBlock* Block = Blocks[BlockIndex];
784   Объявляет — const int32 NumElements = BlockIndex < CurBlock ? BlockSize : CurBlockUsed;
785   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
787     Вызывает ApplyFunc(Block[ElementIndex])
```

<a id="sym-1439251"></a>

## UE::Geometry::TDynamicVector::Serialize

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 794 · function

```
void UE::Geometry::TDynamicVector::Serialize(FArchive & Ar)
```

AST · строки 794–967

```
796 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
797 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::DynamicMeshCompactedSerialization)
804   Объявляет — constexpr int32 LegacyBlockSize = 512;
806   Объявляет — uint32 LegacyCurBlock = 0;
807   Объявляет — uint32 LegacyCurBlockUsed = 0;
808   Объявляет — int32 BlockNum = 0;
809   Операция — Ar << LegacyCurBlock
810   Операция — Ar << LegacyCurBlockUsed
811   Операция — Ar << BlockNum
816   Объявляет — constexpr bool bIsLWCBulkSerializedDoubleType = std::is_same_v<Type, FVector2d> || std::is_same_v<Type, FVector3d> || std::is_same_v<Type, FVector4d> || std::is_same_v<Type, FQuat4d> || std::is_same_v<Type, FTransform3d>;
822   Объявляет — const bool bUseBulkSerialization = TCanBulkSerialize<Type>::Value && !(bIsLWCBulkSerializedDoubleType && Ar.UEVer() < EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES);
827   Объявляет — const auto SerializeElements = bUseBulkSerialization ? static_cast<void(*)(FArchive&, Type*)>([](FArchive& Archive, Type* BlockElements) { Archive.Serialize(BlockElements, static_cast<int64>(LegacyBlockSize) * sizeof(Type)); }) : static_cast<void(*)(FArchive&, Type*)>([](FArchive& Archive, Type* BlockElements) { for (int32 Index = 0; Index < LegacyBlockSize; ++Index) { Archive << BlockElements[Index]; } });
841   Объявляет — TArray<Type> TempElementBuffer;
842   Вызывает TempElementBuffer.SetNum(BlockNum * LegacyBlockSize)
843   Объявляет — Type* TempElementBufferPtr = TempElementBuffer.GetData();
844   Цикл — for (int32 BlockIndex = 0; BlockIndex < BlockNum; ++BlockIndex)
846     Вызывает SerializeElements(Ar, TempElementBufferPtr)
847     Обновляет TempElementBufferPtr операцией += с LegacyBlockSize
851   Объявляет — const uint32 ElementsNum = LegacyCurBlock * LegacyBlockSize + LegacyCurBlockUsed;
852   Вызывает Empty(ElementsNum / LegacyBlockSize + (ElementsNum % LegacyBlockSize != 0))
853   Записывает в CurBlock значение 0
854   Записывает в CurBlockUsed значение 0
855   Вызывает AddAllocatedBlock()
856   Цикл — for (uint32 ElementIndex = 0; ElementIndex < ElementsNum; ElementIndex++)
858     Вызывает Add(TempElementBuffer[ElementIndex])
861 Иначе
863   Объявляет — uint32 SerializeNum = Num();
864   Объявляет — const SIZE_T CountBytes = sizeof(uint32) + SerializeNum * sizeof(Type);
865   Вызывает Ar.CountBytes(CountBytes, CountBytes)
866   Операция — Ar << SerializeNum
867   Если (SerializeNum == 0 && Ar.IsLoading())
869     Вызывает Clear()
871   Иначе
871     Если (SerializeNum > 0)
873       Вызывает SetCurBlock(SerializeNum)
875       Объявляет — constexpr bool bUseBulkSerialization = bForceBulkSerialization || TCanBulkSerialize<Type>::Value || sizeof(Type) == 1;
876       Операция — static_assert(!bUseCompression || bUseBulkSerialization, "Compression only available when using bulk serialization");
879       Объявляет — bool bUseCompressionForBulkSerialization = bUseBulkSerialization && bUseCompression;
880       Операция — Ar << bUseCompressionForBulkSerialization
883       Объявляет — const bool bNumIsNotMultipleOfBlockSize = SerializeNum % BlockSize != 0;
884       Объявляет — const uint32 NumBlocks = SerializeNum / BlockSize + bNumIsNotMultipleOfBlockSize;
886       Если (bUseCompressionForBulkSerialization)
891         Объявляет — TArray<Type> Buffer;
892         Вызывает Buffer.SetNumUninitialized(SerializeNum)
893         Объявляет — Type* BufferPtr = Buffer.GetData();
894         Объявляет — SIZE_T NumCopyRemaining = SerializeNum;
896         Если (!Ar.IsLoading())
898           Цикл — for (uint32 Index = 0; Index < NumBlocks; ++Index)
900             Объявляет — const SIZE_T NumCopy = FMath::Min<SIZE_T>(NumCopyRemaining, static_cast<SIZE_T>(BlockSize));
901             Вызывает FMemory::Memcpy(BufferPtr, &Blocks[Index]->Elements[0], NumCopy * sizeof(Type))
902             Обновляет BufferPtr операцией += с BlockSize
903             Обновляет NumCopyRemaining операцией -= с BlockSize
907         Вызывает Ar.SerializeCompressedNew(Buffer.GetData(), SerializeNum * sizeof(Type), NAME_Oodle, NAME_Oodle, COMPRESS_NoFlags, false, nullptr)
909         Если (Ar.IsLoading())
911           Вызывает Empty(NumBlocks)
912           Цикл — for (uint32 Index = 0; Index < NumBlocks; ++Index)
914             Объявляет — TBlock *const NewBlock = new TBlock;
915             Объявляет — const SIZE_T NumCopy = FMath::Min<SIZE_T>(NumCopyRemaining, static_cast<SIZE_T>(BlockSize));
916             Вызывает FMemory::Memcpy(&NewBlock->Elements[0], BufferPtr, NumCopy * sizeof(Type))
917             Вызывает Blocks.Add(NewBlock)
918             Обновляет BufferPtr операцией += с BlockSize
919             Обновляет NumCopyRemaining операцией -= с BlockSize
923       Иначе
925         Объявляет — const auto SerializeBlock = [&Ar, bUseBulkSerialization](TBlock* Block, uint32 NumElements) { if (bUseBulkSerialization) { Ar.Serialize(&Block->Elements[0], NumElements * sizeof(Type)); } else { for (uint32 Index = 0; Index < NumElements; ++Index) { Ar << Block->Elements[Index]; } } };
940         Если (Ar.IsLoading())
942           Вызывает Empty(NumBlocks)
943           Цикл — for (uint32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
945             Объявляет — TBlock *const NewBlock = new TBlock;
946             Вызывает SerializeBlock(NewBlock, FMath::Min<uint32>(SerializeNum, BlockSize))
947             Вызывает Blocks.Add(NewBlock)
948             Обновляет SerializeNum операцией -= с BlockSize
951         Иначе
953           Цикл — for (uint32 BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
955             Вызывает SerializeBlock(Blocks[BlockIndex], FMath::Min<uint32>(SerializeNum, BlockSize))
956             Обновляет SerializeNum операцией -= с BlockSize
963 Если (Ar.IsLoading() && Blocks.Num() == 0)
965   Вызывает AddAllocatedBlock()
```

<a id="sym-1439252"></a>

## UE::Geometry::TDynamicVector::Serialize::__anoncfc3fba50102

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 829 · function

```
UE::Geometry::TDynamicVector::Serialize::__anoncfc3fba50102(FArchive& Archive, Type* BlockElements)
```

Лямбда AST · строки 829–831

```
828 Захват лямбды — []
830 Вызывает Archive.Serialize(BlockElements, static_cast<int64>(LegacyBlockSize) * sizeof(Type))
```

<a id="sym-1439253"></a>

## UE::Geometry::TDynamicVector::Serialize::__anoncfc3fba50202

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 833 · function

```
UE::Geometry::TDynamicVector::Serialize::__anoncfc3fba50202(FArchive& Archive, Type* BlockElements)
```

Лямбда AST · строки 833–838

```
832 Захват лямбды — []
834 Цикл — for (int32 Index = 0; Index < LegacyBlockSize; ++Index)
836   Операция — Archive << BlockElements[Index]
```

<a id="sym-1439254"></a>

## UE::Geometry::TDynamicVector::Serialize::__anoncfc3fba50302

Source/Runtime/GeometryCore/Public/Util/DynamicVector.h, строка 926 · function

```
UE::Geometry::TDynamicVector::Serialize::__anoncfc3fba50302(TBlock* Block, uint32 NumElements)
```

Лямбда AST · строки 926–938

```
925 Захват лямбды — [&Ar, bUseBulkSerialization]
927 Если (bUseBulkSerialization)
929   Вызывает Ar.Serialize(&Block->Elements[0], NumElements * sizeof(Type))
931 Иначе
933   Цикл — for (uint32 Index = 0; Index < NumElements; ++Index)
935     Операция — Ar << Block->Elements[Index]
```

<a id="sym-1439255"></a>

## UE::Geometry::FElementLinearization::FElementLinearization

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 24 · prototype

```
UE::Geometry::FElementLinearization::FElementLinearization()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439256"></a>

## UE::Geometry::FElementLinearization::ToId

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 27 · function

```
const TArray<int32> & UE::Geometry::FElementLinearization::ToId() const
```

Границы Ctags · строки 27–27

```
27 Возвращает ToIdMap
```

<a id="sym-1439257"></a>

## UE::Geometry::FElementLinearization::ToIndex

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 30 · function

```
const TArray<int32> & UE::Geometry::FElementLinearization::ToIndex() const
```

Границы Ctags · строки 30–30

```
30 Возвращает ToIndexMap
```

<a id="sym-1439258"></a>

## UE::Geometry::FElementLinearization::NumIds

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 33 · function

```
int32 UE::Geometry::FElementLinearization::NumIds() const
```

Возвращает результат ToIdMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает ToIdMap.Num()
```

<a id="sym-1439259"></a>

## UE::Geometry::FElementLinearization::MaxId

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 36 · function

```
int32 UE::Geometry::FElementLinearization::MaxId() const
```

Возвращает результат ToIndexMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает ToIndexMap.Num()
```

<a id="sym-1439260"></a>

## UE::Geometry::FElementLinearization::NumIndices

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 39 · function

```
int32 UE::Geometry::FElementLinearization::NumIndices() const
```

Возвращает результат ToIdMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ToIdMap.Num()
```

<a id="sym-1439261"></a>

## UE::Geometry::FElementLinearization::IsValidId

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 42 · function

```
bool UE::Geometry::FElementLinearization::IsValidId(int32 Id) const
```

AST · строки 42–45

```
44 Возвращает Id >= 0 && Id < ToIndexMap.Num() && ToIndexMap[Id] >= 0
```

<a id="sym-1439262"></a>

## UE::Geometry::FElementLinearization::IsValidIndex

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 48 · function

```
bool UE::Geometry::FElementLinearization::IsValidIndex(int32 Index) const
```

AST · строки 48–51

```
50 Возвращает Index >= 0 && Index < ToIdMap.Num()
```

<a id="sym-1439263"></a>

## UE::Geometry::FElementLinearization::GetIndex

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 54 · function

```
int32 UE::Geometry::FElementLinearization::GetIndex(int32 Id) const
```

AST · строки 54–58

```
56 Вызывает checkSlow(IsValidId(Id))
57 Возвращает ToIndexMap[Id]
```

<a id="sym-1439264"></a>

## UE::Geometry::FElementLinearization::GetId

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 61 · function

```
int32 UE::Geometry::FElementLinearization::GetId(int32 Index) const
```

AST · строки 61–65

```
63 Вызывает checkSlow(IsValidIndex(Index))
64 Возвращает ToIdMap[Index]
```

<a id="sym-1439265"></a>

## UE::Geometry::FElementLinearization::Empty

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 67 · function

```
void UE::Geometry::FElementLinearization::Empty()
```

AST · строки 67–67

```
67 Вызывает ToIdMap.Empty()
67 Вызывает ToIndexMap.Empty()
```

<a id="sym-1439266"></a>

## UE::Geometry::FElementLinearization::Populate

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 70 · function

```
void UE::Geometry::FElementLinearization::Populate(const int32 MaxId,const int32 Count,IterableType Iterable)
```

AST · строки 70–90

```
72 Вызывает ToIndexMap.SetNumUninitialized(MaxId)
73 Вызывает ToIdMap.SetNumUninitialized(Count)
75 Цикл — for (int32 i = 0; i < MaxId; ++i)
77   Записывает в ToIndexMap[i] значение IndexConstants::InvalidID
82 Объявляет — int32 N = 0;
83 Перебор — for (int32 Id : Iterable)
85   Записывает в ToIdMap[N] значение Id
86   Записывает в ToIndexMap[Id] значение N
87   Операция — N++
```

<a id="sym-1439267"></a>

## UE::Geometry::FElementLinearization::FElementLinearization

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 97 · prototype

```
UE::Geometry::FElementLinearization::FElementLinearization(const FElementLinearization &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1439268"></a>

## UE::Geometry::TVector3Arrays::TVector3Arrays

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 115 · function

```
UE::Geometry::TVector3Arrays::TVector3Arrays(int32 Size)
```

AST · строки 115–120

```
117 Вызывает XVector.SetNum(Size)
118 Вызывает YVector.SetNum(Size)
119 Вызывает ZVector.SetNum(Size)
```

<a id="sym-1439269"></a>

## UE::Geometry::TVector3Arrays::TVector3Arrays

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 122 · function

```
UE::Geometry::TVector3Arrays::TVector3Arrays()
```

AST · строки 122–123

```
123 Пустое тело функции.
```

<a id="sym-1439270"></a>

## UE::Geometry::TVector3Arrays::SetZero

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 125 · function

```
void UE::Geometry::TVector3Arrays::SetZero(int32 NumElements)
```

AST · строки 125–133

```
127 Вызывает XVector.Reset(0)
128 Вызывает XVector.SetNumZeroed(NumElements, EAllowShrinking::No)
129 Вызывает YVector.Reset(0)
130 Вызывает YVector.SetNumZeroed(NumElements, EAllowShrinking::No)
131 Вызывает ZVector.Reset(0)
132 Вызывает ZVector.SetNumZeroed(NumElements, EAllowShrinking::No)
```

<a id="sym-1439271"></a>

## UE::Geometry::TVector3Arrays::bHasSize

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 136 · function

```
bool UE::Geometry::TVector3Arrays::bHasSize(int32 Size) const
```

AST · строки 136–139

```
138 Возвращает (XVector.Num() == Size && YVector.Num() == Size && ZVector.Num() == Size)
```

<a id="sym-1439272"></a>

## UE::Geometry::TVector3Arrays::Num

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 141 · function

```
int32 UE::Geometry::TVector3Arrays::Num() const
```

AST · строки 141–149

```
143 Объявляет — int32 Size = XVector.Num();
144 Если (!bHasSize(Size))
146   Записывает в Size значение -1
148 Возвращает Size
```

<a id="sym-1439273"></a>

## UE::Geometry::TVector3Arrays::X

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 151 · function

```
RealType UE::Geometry::TVector3Arrays::X(int32 i) const
```

Возвращает результат индексирования XVector значением i. Проверка допустимости индекса внутри оператора [] зависит от типа XVector.

AST · строки 151–154

```
153 Возвращает XVector[i]
```

<a id="sym-1439274"></a>

## UE::Geometry::TVector3Arrays::Y

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 156 · function

```
RealType UE::Geometry::TVector3Arrays::Y(int32 i) const
```

Возвращает результат индексирования YVector значением i. Проверка допустимости индекса внутри оператора [] зависит от типа YVector.

AST · строки 156–159

```
158 Возвращает YVector[i]
```

<a id="sym-1439275"></a>

## UE::Geometry::TVector3Arrays::Z

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 161 · function

```
RealType UE::Geometry::TVector3Arrays::Z(int32 i) const
```

Возвращает результат индексирования ZVector значением i. Проверка допустимости индекса внутри оператора [] зависит от типа ZVector.

AST · строки 161–164

```
163 Возвращает ZVector[i]
```

<a id="sym-1439276"></a>

## UE::Geometry::TVector3Arrays::SetX

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 166 · function

```
void UE::Geometry::TVector3Arrays::SetX(int32 i,const RealType & Value)
```

AST · строки 166–169

```
168 Записывает в XVector[i] значение Value
```

<a id="sym-1439277"></a>

## UE::Geometry::TVector3Arrays::SetY

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 171 · function

```
void UE::Geometry::TVector3Arrays::SetY(int32 i,const RealType & Value)
```

AST · строки 171–174

```
173 Записывает в YVector[i] значение Value
```

<a id="sym-1439278"></a>

## UE::Geometry::TVector3Arrays::SetZ

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 176 · function

```
void UE::Geometry::TVector3Arrays::SetZ(int32 i,const RealType & Value)
```

AST · строки 176–179

```
178 Записывает в ZVector[i] значение Value
```

<a id="sym-1439279"></a>

## UE::Geometry::TVector3Arrays::SetXYZ

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 181 · function

```
void UE::Geometry::TVector3Arrays::SetXYZ(int32 i,const TVector<RealType> & Value)
```

AST · строки 181–186

```
183 Записывает в XVector[i] значение Value.X
184 Записывает в YVector[i] значение Value.Y
185 Записывает в ZVector[i] значение Value.Z
```

<a id="sym-1439280"></a>

## UE::Geometry::TVector3Arrays::Get

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 188 · function

```
TVector<RealType> UE::Geometry::TVector3Arrays::Get(int32 i)
```

AST · строки 188–191

```
190 Возвращает TVector<RealType>(XVector[i], YVector[i], ZVector[i])
```

<a id="sym-1439281"></a>

## UE::Geometry::TVector3Arrays::Set

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 193 · function

```
void UE::Geometry::TVector3Arrays::Set(int32 i,const TVector<RealType> & Value)
```

AST · строки 193–198

```
195 Записывает в XVector[i] значение Value.X
196 Записывает в YVector[i] значение Value.Y
197 Записывает в ZVector[i] значение Value.Z
```

<a id="sym-1439282"></a>

## UE::Geometry::TVector2Arrays::TVector2Arrays

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 218 · function

```
UE::Geometry::TVector2Arrays::TVector2Arrays(int32 Size)
```

AST · строки 218–222

```
220 Вызывает XVector.SetNum(Size)
221 Вызывает YVector.SetNum(Size)
```

<a id="sym-1439283"></a>

## UE::Geometry::TVector2Arrays::TVector2Arrays

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 224 · function

```
UE::Geometry::TVector2Arrays::TVector2Arrays()
```

AST · строки 224–225

```
225 Пустое тело функции.
```

<a id="sym-1439284"></a>

## UE::Geometry::TVector2Arrays::SetZero

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 227 · function

```
void UE::Geometry::TVector2Arrays::SetZero(int32 NumElements)
```

AST · строки 227–233

```
229 Вызывает XVector.Reset(0)
230 Вызывает XVector.SetNumZeroed(NumElements, EAllowShrinking::No)
231 Вызывает YVector.Reset(0)
232 Вызывает YVector.SetNumZeroed(NumElements, EAllowShrinking::No)
```

<a id="sym-1439285"></a>

## UE::Geometry::TVector2Arrays::bHasSize

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 236 · function

```
bool UE::Geometry::TVector2Arrays::bHasSize(int32 Size) const
```

AST · строки 236–239

```
238 Возвращает (XVector.Num() == Size && YVector.Num() == Size)
```

<a id="sym-1439286"></a>

## UE::Geometry::TVector2Arrays::Num

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 241 · function

```
int32 UE::Geometry::TVector2Arrays::Num() const
```

AST · строки 241–249

```
243 Объявляет — int32 Size = XVector.Num();
244 Если (!bHasSize(Size))
246   Записывает в Size значение -1
248 Возвращает Size
```

<a id="sym-1439287"></a>

## UE::Geometry::TVector2Arrays::X

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 251 · function

```
RealType UE::Geometry::TVector2Arrays::X(int32 i) const
```

Возвращает результат индексирования XVector значением i. Проверка допустимости индекса внутри оператора [] зависит от типа XVector.

AST · строки 251–254

```
253 Возвращает XVector[i]
```

<a id="sym-1439288"></a>

## UE::Geometry::TVector2Arrays::Y

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 256 · function

```
RealType UE::Geometry::TVector2Arrays::Y(int32 i) const
```

Возвращает результат индексирования YVector значением i. Проверка допустимости индекса внутри оператора [] зависит от типа YVector.

AST · строки 256–259

```
258 Возвращает YVector[i]
```

<a id="sym-1439289"></a>

## UE::Geometry::TVector2Arrays::SetX

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 261 · function

```
void UE::Geometry::TVector2Arrays::SetX(int32 i,const RealType & Value)
```

AST · строки 261–264

```
263 Записывает в XVector[i] значение Value
```

<a id="sym-1439290"></a>

## UE::Geometry::TVector2Arrays::SetY

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 266 · function

```
void UE::Geometry::TVector2Arrays::SetY(int32 i,const RealType & Value)
```

AST · строки 266–269

```
268 Записывает в YVector[i] значение Value
```

<a id="sym-1439291"></a>

## UE::Geometry::TVector2Arrays::SetXY

Source/Runtime/GeometryCore/Public/Util/ElementLinearization.h, строка 271 · function

```
void UE::Geometry::TVector2Arrays::SetXY(int32 i,const UE::Math::TVector2<RealType> & Value)
```

AST · строки 271–275

```
273 Записывает в XVector[i] значение Value.X
274 Записывает в YVector[i] значение Value.Y
```

<a id="sym-1439292"></a>

## UE::Geometry::TScaleGridIndexer2::TScaleGridIndexer2

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 27 · function

```
UE::Geometry::TScaleGridIndexer2::TScaleGridIndexer2()
```

AST · строки 27–30

```
27 Инициализирует — : CellSize((RealType)1)
29 Вызывает ensure(CellSize >= TMathUtil<RealType>::ZeroTolerance)
```

<a id="sym-1439293"></a>

## UE::Geometry::TScaleGridIndexer2::TScaleGridIndexer2

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 32 · function

```
UE::Geometry::TScaleGridIndexer2::TScaleGridIndexer2(RealType CellSize)
```

AST · строки 32–35

```
32 Инициализирует — : CellSize(CellSize)
34 Вызывает ensure(CellSize >= TMathUtil<RealType>::ZeroTolerance)
```

<a id="sym-1439294"></a>

## UE::Geometry::TScaleGridIndexer2::ToGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 38 · function

```
FVector2i UE::Geometry::TScaleGridIndexer2::ToGrid(const TVector2<RealType> & P) const
```

AST · строки 38–43

```
40 Возвращает FVector2i( (int)TMathUtil<RealType>::Floor(P.X / CellSize), (int)TMathUtil<RealType>::Floor(P.Y / CellSize))
```

<a id="sym-1439295"></a>

## UE::Geometry::TScaleGridIndexer2::FromGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 46 · function

```
TVector2<RealType> UE::Geometry::TScaleGridIndexer2::FromGrid(const FVector2i & GridPoint) const
```

AST · строки 46–49

```
48 Возвращает TVector2<RealType>(GridPoint.X*CellSize, GridPoint.Y*CellSize)
```

<a id="sym-1439296"></a>

## UE::Geometry::TShiftGridIndexer2::TShiftGridIndexer2

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 66 · function

```
UE::Geometry::TShiftGridIndexer2::TShiftGridIndexer2(const TVector2<RealType> & origin,RealType cellSize)
```

AST · строки 66–71

```
68 Записывает в Origin значение origin
69 Записывает в CellSize значение cellSize
70 Вызывает ensure(CellSize >= TMathUtil<RealType>::ZeroTolerance)
```

<a id="sym-1439297"></a>

## UE::Geometry::TShiftGridIndexer2::ToGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 74 · function

```
FVector2i UE::Geometry::TShiftGridIndexer2::ToGrid(const TVector2<RealType> & Point) const
```

AST · строки 74–79

```
76 Возвращает FVector2i( (int)TMathUtil<RealType>::Floor((Point.X - Origin.X) / CellSize), (int)TMathUtil<RealType>::Floor((Point.Y - Origin.Y) / CellSize))
```

<a id="sym-1439298"></a>

## UE::Geometry::TShiftGridIndexer2::ToGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 82 · function

```
FIntRect UE::Geometry::TShiftGridIndexer2::ToGrid(const TBox2<RealType> & Box) const
```

AST · строки 82–87

```
84 Объявляет — const FVector2i Min = ToGrid(Box.Min);
85 Объявляет — const FVector2i Max = ToGrid(Box.Max);
86 Возвращает FIntRect(Min.X, Min.Y, Max.X, Max.Y)
```

<a id="sym-1439299"></a>

## UE::Geometry::TShiftGridIndexer2::ToGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 90 · function

```
FIntRect UE::Geometry::TShiftGridIndexer2::ToGrid(const TBox<RealType> & Box) const
```

AST · строки 90–95

```
92 Объявляет — const FVector2i Min = ToGrid(TVector2<RealType>(Box.Min));
93 Объявляет — const FVector2i Max = ToGrid(TVector2<RealType>(Box.Max));
94 Возвращает FIntRect(Min.X, Min.Y, Max.X, Max.Y)
```

<a id="sym-1439300"></a>

## UE::Geometry::TShiftGridIndexer2::ToRealGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 98 · function

```
TVector2<RealType> UE::Geometry::TShiftGridIndexer2::ToRealGrid(const TVector2<RealType> & Point) const
```

AST · строки 98–103

```
100 Возвращает TVector2<RealType>( TMathUtil<RealType>::Floor((Point.X - Origin.X) / CellSize), TMathUtil<RealType>::Floor((Point.Y - Origin.Y) / CellSize))
```

<a id="sym-1439301"></a>

## UE::Geometry::TShiftGridIndexer2::FromGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 106 · function

```
TVector2<RealType> UE::Geometry::TShiftGridIndexer2::FromGrid(const FVector2i & GridPoint) const
```

AST · строки 106–111

```
108 Возвращает TVector2<RealType>( ((RealType)GridPoint.X * CellSize) + Origin.X, ((RealType)GridPoint.Y * CellSize) + Origin.Y)
```

<a id="sym-1439302"></a>

## UE::Geometry::TShiftGridIndexer2::FromGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 114 · function

```
TVector2<RealType> UE::Geometry::TShiftGridIndexer2::FromGrid(const TVector2<RealType> & RealGridPoint) const
```

AST · строки 114–119

```
116 Возвращает TVector2<RealType>( ((RealType)RealGridPoint.X * CellSize) + Origin.X, ((RealType)RealGridPoint.Y * CellSize) + Origin.Y)
```

<a id="sym-1439303"></a>

## UE::Geometry::TShiftGridIndexer2::BoxFromGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 122 · function

```
TBox2<RealType> UE::Geometry::TShiftGridIndexer2::BoxFromGrid(const FVector2i & GridPoint) const
```

AST · строки 122–127

```
124 Объявляет — const TVector2<RealType> Min = FromGrid(GridPoint);
125 Объявляет — const TVector2<RealType> Max = Min + TVector2<RealType>(CellSize);
126 Возвращает TBox2<RealType>(Min, Max)
```

<a id="sym-1439304"></a>

## UE::Geometry::TShiftGridIndexer2::IsInValidRange

Source/Runtime/GeometryCore/Public/Util/GridIndexing2.h, строка 130 · function

```
bool UE::Geometry::TShiftGridIndexer2::IsInValidRange(const TVector2<RealType> & Point) const
```

AST · строки 130–137

```
132 Объявляет — const TVector2<RealType> RealGridPoint = ToRealGrid(Point);
133 Возвращает (RealGridPoint.X >= static_cast<RealType>(std::numeric_limits<int32>::min())) && (RealGridPoint.X <= static_cast<RealType>(std::numeric_limits<int32>::max())) && (RealGridPoint.Y >= static_cast<RealType>(std::numeric_limits<int32>::min())) && (RealGridPoint.Y <= static_cast<RealType>(std::numeric_limits<int32>::max()))
```

<a id="sym-1439305"></a>

## UE::Geometry::TScaleGridIndexer3::TScaleGridIndexer3

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 28 · function

```
UE::Geometry::TScaleGridIndexer3::TScaleGridIndexer3()
```

AST · строки 28–30

```
28 Инициализирует — : CellSize((RealType)1)
29 Пустое тело функции.
```

<a id="sym-1439306"></a>

## UE::Geometry::TScaleGridIndexer3::TScaleGridIndexer3

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 32 · function

```
UE::Geometry::TScaleGridIndexer3::TScaleGridIndexer3(RealType CellSize)
```

AST · строки 32–36

```
32 Инициализирует — : CellSize(CellSize)
35 Вызывает ensure(CellSize >= TMathUtil<RealType>::ZeroTolerance)
```

<a id="sym-1439307"></a>

## UE::Geometry::TScaleGridIndexer3::ToGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 39 · function

```
FVector3i UE::Geometry::TScaleGridIndexer3::ToGrid(const TVector<RealType> & P) const
```

AST · строки 39–45

```
41 Возвращает FVector3i( (int)TMathUtil<RealType>::Floor(P.X / CellSize), (int)TMathUtil<RealType>::Floor(P.Y / CellSize), (int)TMathUtil<RealType>::Floor(P.Z / CellSize))
```

<a id="sym-1439308"></a>

## UE::Geometry::TScaleGridIndexer3::FromGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 48 · function

```
TVector<RealType> UE::Geometry::TScaleGridIndexer3::FromGrid(const FVector3i & GridPoint) const
```

AST · строки 48–51

```
50 Возвращает TVector<RealType>(GridPoint.X*CellSize, GridPoint.Y*CellSize, GridPoint.Z*CellSize)
```

<a id="sym-1439309"></a>

## UE::Geometry::TWrapAroundGridIndexer3::TWrapAroundGridIndexer3

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 70 · function

```
UE::Geometry::TWrapAroundGridIndexer3::TWrapAroundGridIndexer3()
```

AST · строки 70–72

```
70 Инициализирует — : CellSize((RealType)1)
71 Пустое тело функции.
```

<a id="sym-1439310"></a>

## UE::Geometry::TWrapAroundGridIndexer3::TWrapAroundGridIndexer3

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 74 · function

```
UE::Geometry::TWrapAroundGridIndexer3::TWrapAroundGridIndexer3(RealType CellSize)
```

AST · строки 74–78

```
74 Инициализирует — : CellSize(CellSize)
77 Вызывает ensure(CellSize >= TMathUtil<RealType>::ZeroTolerance)
```

<a id="sym-1439311"></a>

## UE::Geometry::TWrapAroundGridIndexer3::ToGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 84 · function

```
FVector3i UE::Geometry::TWrapAroundGridIndexer3::ToGrid(const TVector<RealType> & P) const
```

AST · строки 84–109

```
93 Объявляет — static const double WraparoundDistance = static_cast<double>(TNumericLimits<uint32>::Max()) + 1;
94 Объявляет — auto GetInt = [](RealType Real) -> int32 { double ModResult = FMath::Fmod(static_cast<double>(Real), WraparoundDistance); ModResult = ModResult < 0 ? ModResult + WraparoundDistance : ModResult; uint32 Truncated = static_cast<uint32>(ModResult); // Seems that even with 2's complement being required in C++20, static_cast might theoretically still be // undefined outside representable range (?), hence the reinterpret here return reinterpret_cast<int32&>(Truncated); };
105 Возвращает FVector3i( GetInt(P.X / CellSize), GetInt(P.Y / CellSize), GetInt(P.Z / CellSize))
```

<a id="sym-1439312"></a>

## UE::Geometry::TWrapAroundGridIndexer3::ToGrid::__anon847a50dc0102

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 95 · function

```
int32 UE::Geometry::TWrapAroundGridIndexer3::ToGrid::__anon847a50dc0102(RealType Real)
```

Лямбда AST · строки 95–103

```
94 Захват лямбды — []
96 Объявляет — double ModResult = FMath::Fmod(static_cast<double>(Real), WraparoundDistance);
97 Записывает в ModResult значение ModResult < 0 ? ModResult + WraparoundDistance : ModResult
98 Объявляет — uint32 Truncated = static_cast<uint32>(ModResult);
102 Возвращает reinterpret_cast<int32&>(Truncated)
```

<a id="sym-1439313"></a>

## UE::Geometry::TWrapAroundGridIndexer3::IterateAcrossBounds

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 115 · function

```
void UE::Geometry::TWrapAroundGridIndexer3::IterateAcrossBounds(const TVector<RealType> & RealMin,const TVector<RealType> & RealMax,TFunctionRef<bool (const FVector3i & Index)> ShouldContinue) const
```

AST · строки 115–138

```
118 Объявляет — FVector3i IntMin = ToGrid(RealMin);
119 Объявляет — FVector3i ExclusiveIntMax = ToGrid(RealMax) + FVector3i::One();
123 Цикл — for (uint32 zi = static_cast<uint32>(IntMin.Z); zi != static_cast<uint32>(ExclusiveIntMax.Z); ++zi)
125   Цикл — for (uint32 yi = static_cast<uint32>(IntMin.Y); yi != static_cast<uint32>(ExclusiveIntMax.Y); ++yi)
127     Цикл — for (uint32 xi = static_cast<uint32>(IntMin.X); xi != static_cast<uint32>(ExclusiveIntMax.X); ++xi)
131       Если (!ShouldContinue(FVector3i(reinterpret_cast<int32&>(xi), reinterpret_cast<int32&>(yi), reinterpret_cast<int32&>(zi))))
133         Завершает вызов без значения
```

<a id="sym-1439314"></a>

## UE::Geometry::TShiftGridIndexer3::TShiftGridIndexer3

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 155 · function

```
UE::Geometry::TShiftGridIndexer3::TShiftGridIndexer3()
```

AST · строки 155–158

```
156 Инициализирует — : CellSize((RealType)1), Origin(TVector<RealType>::Zero())
157 Пустое тело функции.
```

<a id="sym-1439315"></a>

## UE::Geometry::TShiftGridIndexer3::TShiftGridIndexer3

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 160 · function

```
UE::Geometry::TShiftGridIndexer3::TShiftGridIndexer3(const TVector<RealType> & origin,RealType cellSize)
```

AST · строки 160–164

```
161 Инициализирует — : CellSize(cellSize), Origin(origin)
163 Вызывает ensure(CellSize >= TMathUtil<RealType>::ZeroTolerance)
```

<a id="sym-1439316"></a>

## UE::Geometry::TShiftGridIndexer3::ToGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 167 · function

```
FVector3i UE::Geometry::TShiftGridIndexer3::ToGrid(const TVector<RealType> & point) const
```

AST · строки 167–173

```
169 Возвращает FVector3i( (int)TMathUtil<RealType>::Floor((point.X - Origin.X) / CellSize), (int)TMathUtil<RealType>::Floor((point.Y - Origin.Y) / CellSize), (int)TMathUtil<RealType>::Floor((point.Z - Origin.Z) / CellSize))
```

<a id="sym-1439317"></a>

## UE::Geometry::TShiftGridIndexer3::FromGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 176 · function

```
TVector<RealType> UE::Geometry::TShiftGridIndexer3::FromGrid(const FVector3i & gridpoint) const
```

AST · строки 176–182

```
178 Возвращает TVector<RealType>( ((RealType)gridpoint.X * CellSize) + Origin.X, ((RealType)gridpoint.Y * CellSize) + Origin.Y, ((RealType)gridpoint.Z * CellSize) + Origin.Z)
```

<a id="sym-1439318"></a>

## UE::Geometry::TShiftGridIndexer3::FromGrid

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 185 · function

```
TVector<RealType> UE::Geometry::TShiftGridIndexer3::FromGrid(const TVector<RealType> & RealGridPoint) const
```

AST · строки 185–191

```
187 Возвращает TVector<RealType>( ((RealType)RealGridPoint.X * CellSize) + Origin.X, ((RealType)RealGridPoint.Y * CellSize) + Origin.Y, ((RealType)RealGridPoint.Z * CellSize) + Origin.Z)
```

<a id="sym-1439319"></a>

## UE::Geometry::TBoundsGridIndexer3::TBoundsGridIndexer3

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 205 · function

```
UE::Geometry::TBoundsGridIndexer3::TBoundsGridIndexer3(const TAxisAlignedBox3<RealType> & Bounds,RealType CellSize)
```

AST · строки 205–208

```
206 Инициализирует — : TShiftGridIndexer3<RealType>(Bounds.Min, CellSize), BoundsMax(Bounds.Max)
208 Пустое тело функции.
```

<a id="sym-1439320"></a>

## UE::Geometry::TBoundsGridIndexer3::GridResolution

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 210 · function

```
FVector3i UE::Geometry::TBoundsGridIndexer3::GridResolution() const
```

AST · строки 210–215

```
212 Объявляет — const RealType InvCellSize = 1.0 / CellSize;
213 Объявляет — const TVector<RealType> Extents = BoundsMax - Origin;
214 Возвращает CeilInt(Extents * InvCellSize)
```

<a id="sym-1439321"></a>

## UE::Geometry::TBoundsGridIndexer3::CeilInt

Source/Runtime/GeometryCore/Public/Util/GridIndexing3.h, строка 217 · function

```
FVector3i UE::Geometry::TBoundsGridIndexer3::CeilInt(const TVector<RealType> & V)
```

AST · строки 217–222

```
219 Возвращает FVector3i{ (int)TMathUtil<RealType>::Ceil(V[0]), (int)TMathUtil<RealType>::Ceil(V[1]), (int)TMathUtil<RealType>::Ceil(V[2]) }
```

<a id="sym-1439322"></a>

## UE::Geometry::FIndexPriorityQueue::FIndexPriorityQueue

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 46 · function

```
UE::Geometry::FIndexPriorityQueue::FIndexPriorityQueue()
```

Передаёт управление Initialize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Initialize(0)
```

<a id="sym-1439323"></a>

## UE::Geometry::FIndexPriorityQueue::FIndexPriorityQueue

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 55 · function

```
UE::Geometry::FIndexPriorityQueue::FIndexPriorityQueue(int maxID)
```

Передаёт управление Initialize с аргументами maxID. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Initialize(maxID)
```

<a id="sym-1439324"></a>

## UE::Geometry::FIndexPriorityQueue::Initialize

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 67 · function

```
void UE::Geometry::FIndexPriorityQueue::Initialize(int MaxNodeID)
```

AST · строки 67–72

```
69 Вызывает nodes.Clear()
70 Вызывает id_to_index.Init(-1, MaxNodeID)
71 Записывает в num_nodes значение 0
```

<a id="sym-1439325"></a>

## UE::Geometry::FIndexPriorityQueue::Clear

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 79 · function

```
void UE::Geometry::FIndexPriorityQueue::Clear(bool bFreeMemory=true)
```

AST · строки 79–85

```
81 Вызывает check(bFreeMemory)
82 Вызывает nodes.Clear()
83 Вызывает id_to_index.Init(-1, id_to_index.Num())
84 Записывает в num_nodes значение 0
```

<a id="sym-1439326"></a>

## UE::Geometry::FIndexPriorityQueue::GetCount

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 88 · function

```
int UE::Geometry::FIndexPriorityQueue::GetCount() const
```

AST · строки 88–91

```
90 Возвращает num_nodes
```

<a id="sym-1439327"></a>

## UE::Geometry::FIndexPriorityQueue::GetFirstNodeID

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 94 · function

```
int UE::Geometry::FIndexPriorityQueue::GetFirstNodeID() const
```

AST · строки 94–97

```
96 Возвращает nodes[1].id
```

<a id="sym-1439328"></a>

## UE::Geometry::FIndexPriorityQueue::GetFirstNodePriority

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 100 · function

```
float UE::Geometry::FIndexPriorityQueue::GetFirstNodePriority() const
```

AST · строки 100–103

```
102 Возвращает nodes[1].priority
```

<a id="sym-1439329"></a>

## UE::Geometry::FIndexPriorityQueue::Contains

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 106 · function

```
bool UE::Geometry::FIndexPriorityQueue::Contains(int NodeID) const
```

AST · строки 106–115

```
108 Если (NodeID > id_to_index.Num() + 1)
109   Возвращает false
111 Объявляет — int NodeIndex = id_to_index[NodeID];
112 Если (NodeIndex <= 0 || NodeIndex > num_nodes)
113   Возвращает false
114 Возвращает nodes[NodeIndex].index > 0
```

<a id="sym-1439330"></a>

## UE::Geometry::FIndexPriorityQueue::Insert

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 121 · function

```
void UE::Geometry::FIndexPriorityQueue::Insert(int NodeID,float priority)
```

AST · строки 121–136

```
123 Если (EnableDebugChecks)
125   Вызывает check(Contains(NodeID) == false)
128 Объявляет — FQueueNode node;
129 Записывает в node.id значение NodeID
130 Записывает в node.priority значение priority
131 Операция — num_nodes++
132 Записывает в node.index значение num_nodes
133 Записывает в id_to_index[NodeID] значение node.index
134 Вызывает nodes.InsertAt(node, num_nodes)
135 Вызывает move_up(nodes[num_nodes].index)
```

<a id="sym-1439331"></a>

## UE::Geometry::FIndexPriorityQueue::Dequeue

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 142 · function

```
int UE::Geometry::FIndexPriorityQueue::Dequeue()
```

AST · строки 142–152

```
144 Если (EnableDebugChecks)
146   Вызывает check(GetCount() > 0)
149 Объявляет — int NodeID = nodes[1].id;
150 Вызывает remove_at_index(1)
151 Возвращает NodeID
```

<a id="sym-1439332"></a>

## UE::Geometry::FIndexPriorityQueue::Remove

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 157 · function

```
void UE::Geometry::FIndexPriorityQueue::Remove(int NodeID)
```

AST · строки 157–166

```
159 Если (EnableDebugChecks)
161   Вызывает check(Contains(NodeID) == true)
164 Объявляет — int NodeIndex = id_to_index[NodeID];
165 Вызывает remove_at_index(NodeIndex)
```

<a id="sym-1439333"></a>

## UE::Geometry::FIndexPriorityQueue::Update

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 172 · function

```
void UE::Geometry::FIndexPriorityQueue::Update(int NodeID,float Priority)
```

AST · строки 172–186

```
174 Если (EnableDebugChecks)
176   Вызывает check(Contains(NodeID) == true)
179 Объявляет — int NodeIndex = id_to_index[NodeID];
181 Объявляет — FQueueNode n = nodes[NodeIndex];
182 Записывает в n.priority значение Priority
183 Записывает в nodes[NodeIndex] значение n
185 Вызывает on_node_updated(NodeIndex)
```

<a id="sym-1439334"></a>

## UE::Geometry::FIndexPriorityQueue::GetPriority

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 193 · function

```
float UE::Geometry::FIndexPriorityQueue::GetPriority(int id)
```

AST · строки 193–202

```
195 Если (EnableDebugChecks)
197   Вызывает check(Contains(id) == true)
200 Объявляет — int iNode = id_to_index[id];
201 Возвращает nodes[iNode].priority
```

<a id="sym-1439335"></a>

## UE::Geometry::FIndexPriorityQueue::remove_at_index

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 211 · function

```
void UE::Geometry::FIndexPriorityQueue::remove_at_index(int NodeIndex)
```

AST · строки 211–242

```
214 Если (NodeIndex == num_nodes)
218   Объявляет — int id = nodes[num_nodes].id;
219   Записывает в id_to_index[id] значение -1
221   Записывает в nodes[num_nodes] значение FQueueNode()
222   Операция — num_nodes--
223   Завершает вызов без значения
230 Вызывает swap_nodes_at_indices(NodeIndex, num_nodes)
233 Объявляет — int id = nodes[num_nodes].id;
234 Записывает в id_to_index[id] значение -1
236 Записывает в nodes[num_nodes] значение FQueueNode()
237 Операция — num_nodes--
241 Вызывает on_node_updated(NodeIndex)
```

<a id="sym-1439336"></a>

## UE::Geometry::FIndexPriorityQueue::swap_nodes_at_indices

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 246 · function

```
void UE::Geometry::FIndexPriorityQueue::swap_nodes_at_indices(int i1,int i2)
```

AST · строки 246–257

```
248 Объявляет — FQueueNode n1 = nodes[i1];
249 Записывает в n1.index значение i2
250 Объявляет — FQueueNode n2 = nodes[i2];
251 Записывает в n2.index значение i1
252 Записывает в nodes[i1] значение n2
253 Записывает в nodes[i2] значение n1
255 Записывает в id_to_index[n2.id] значение i1
256 Записывает в id_to_index[n1.id] значение i2
```

<a id="sym-1439337"></a>

## UE::Geometry::FIndexPriorityQueue::move

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 260 · function

```
void UE::Geometry::FIndexPriorityQueue::move(int iFrom,int iTo)
```

AST · строки 260–266

```
262 Объявляет — FQueueNode n = nodes[iFrom];
263 Записывает в n.index значение iTo
264 Записывает в nodes[iTo] значение n
265 Записывает в id_to_index[n.id] значение iTo
```

<a id="sym-1439338"></a>

## UE::Geometry::FIndexPriorityQueue::set

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 269 · function

```
void UE::Geometry::FIndexPriorityQueue::set(int iTo,FQueueNode & n)
```

AST · строки 269–274

```
271 Записывает в n.index значение iTo
272 Записывает в nodes[iTo] значение n
273 Записывает в id_to_index[n.id] значение iTo
```

<a id="sym-1439339"></a>

## UE::Geometry::FIndexPriorityQueue::move_up

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 278 · function

```
void UE::Geometry::FIndexPriorityQueue::move_up(int iNode)
```

AST · строки 278–302

```
281 Объявляет — int iStart = iNode;
282 Объявляет — FQueueNode iStartNode = nodes[iStart];
285 Объявляет — int iParent = iNode / 2;
286 Цикл с условием — while (iParent >= 1)
288   Если (nodes[iParent].priority < iStartNode.priority)
290     Выходит из ближайшего цикла или switch — break;
292   Вызывает move(iParent, iNode)
293   Записывает в iNode значение iParent
294   Записывает в iParent значение nodes[iNode].index / 2
298 Если (iNode != iStart)
300   Вызывает set(iNode, iStartNode)
```

<a id="sym-1439340"></a>

## UE::Geometry::FIndexPriorityQueue::move_down

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 306 · function

```
void UE::Geometry::FIndexPriorityQueue::move_down(int iNode)
```

AST · строки 306–359

```
309 Объявляет — int iStart = iNode;
310 Объявляет — FQueueNode iStartNode = nodes[iStart];
313 Цикл с условием — while (true)
315   Объявляет — int iMoveTo = iNode;
316   Объявляет — int iLeftChild = 2 * iNode;
319   Если (iLeftChild > num_nodes)
321     Выходит из ближайшего цикла или switch — break;
325   Объявляет — float min_priority = iStartNode.priority;
326   Объявляет — float left_child_priority = nodes[iLeftChild].priority;
327   Если (left_child_priority < min_priority)
329     Записывает в iMoveTo значение iLeftChild
330     Записывает в min_priority значение left_child_priority
332   Объявляет — int iRightChild = iLeftChild + 1;
333   Если (iRightChild <= num_nodes)
335     Если (nodes[iRightChild].priority < min_priority)
337       Записывает в iMoveTo значение iRightChild
343   Если (iMoveTo != iNode)
345     Вызывает move(iMoveTo, iNode)
346     Записывает в iNode значение iMoveTo
348   Иначе
350     Выходит из ближайшего цикла или switch — break;
355 Если (iNode != iStart)
357   Вызывает set(iNode, iStartNode)
```

<a id="sym-1439341"></a>

## UE::Geometry::FIndexPriorityQueue::on_node_updated

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 363 · function

```
void UE::Geometry::FIndexPriorityQueue::on_node_updated(int iNode)
```

AST · строки 363–370

```
365 Объявляет — int iParent = iNode / 2;
366 Если (iParent > 0 && has_higher_priority(iNode, iParent))
367   Вызывает move_up(iNode)
368 Иначе
369   Вызывает move_down(iNode)
```

<a id="sym-1439342"></a>

## UE::Geometry::FIndexPriorityQueue::has_higher_priority

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 374 · function

```
bool UE::Geometry::FIndexPriorityQueue::has_higher_priority(int iHigher,int iLower) const
```

AST · строки 374–377

```
376 Возвращает (nodes[iHigher].priority < nodes[iLower].priority)
```

<a id="sym-1439343"></a>

## UE::Geometry::FIndexPriorityQueue::IsValidQueue

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 386 · function

```
bool UE::Geometry::FIndexPriorityQueue::IsValidQueue() const
```

AST · строки 386–398

```
388 Цикл — for (int i = 1; i < num_nodes; i++)
389   Объявляет — int childLeftIndex = 2 * i;
390   Если (childLeftIndex < num_nodes && has_higher_priority(childLeftIndex, i))
391     Возвращает false
393   Объявляет — int childRightIndex = childLeftIndex + 1;
394   Если (childRightIndex < num_nodes && has_higher_priority(childRightIndex, i))
395     Возвращает false
397 Возвращает true
```

<a id="sym-1439344"></a>

## UE::Geometry::FIndexPriorityQueue::CheckIds

Source/Runtime/GeometryCore/Public/Util/IndexPriorityQueue.h, строка 403 · function

```
bool UE::Geometry::FIndexPriorityQueue::CheckIds()
```

AST · строки 403–431

```
406 Объявляет — bool bValidNodesInSycn = true;
407 Цикл — for (int i = 1; i < num_nodes + 1; ++i)
409   Объявляет — const FQueueNode& n = nodes[i];
410   Объявляет — int id = n.id;
411   Объявляет — int index = n.index;
413   Записывает в bValidNodesInSycn значение bValidNodesInSycn && (index == id_to_index[id])
414   Записывает в bValidNodesInSycn значение bValidNodesInSycn && (index == i)
418 Объявляет — bool bNoOutOfSyncNodes = true;
419 Цикл — for (int id = 0; id < id_to_index.Num(); ++id)
422   Если (Contains(id))
424     Объявляет — int index = id_to_index[id];
425     Объявляет — const FQueueNode& n = nodes[index];
426     Записывает в bNoOutOfSyncNodes значение bNoOutOfSyncNodes && (n.id == id)
430 Возвращает bValidNodesInSycn && bNoOutOfSyncNodes
```

<a id="sym-1439345"></a>

## UE::Geometry::FArrayIndexSetsDecomposition::GetIndexSetIDs

Source/Runtime/GeometryCore/Public/Util/IndexSetDecompositions.h, строка 42 · function

```
const TArray<int32> & UE::Geometry::FArrayIndexSetsDecomposition::GetIndexSetIDs() const
```

Границы Ctags · строки 42–45

```
44 Возвращает AllSetIDs
```

<a id="sym-1439346"></a>

## UE::Geometry::FArrayIndexSetsDecomposition::CreateNewIndexSet

Source/Runtime/GeometryCore/Public/Util/IndexSetDecompositions.h, строка 51 · function

```
int32 UE::Geometry::FArrayIndexSetsDecomposition::CreateNewIndexSet()
```

AST · строки 51–59

```
53 Объявляет — FIndexSet* Set = new FIndexSet();
54 Записывает в Set->Identifier значение IDCounter++
55 Вызывает Sets.Add(Set)
56 Вызывает SetIdentifierMap.Add(Set->Identifier, Set)
57 Вызывает AllSetIDs.Add(Set->Identifier)
58 Возвращает Set->Identifier
```

<a id="sym-1439347"></a>

## UE::Geometry::FArrayIndexSetsDecomposition::GetIndexSetArray

Source/Runtime/GeometryCore/Public/Util/IndexSetDecompositions.h, строка 64 · function

```
TArray<int32> & UE::Geometry::FArrayIndexSetsDecomposition::GetIndexSetArray(int32 SetID)
```

Границы Ctags · строки 64–69

```
66 Объявляет — FIndexSet** Found = SetIdentifierMap.Find(SetID);
67 Вызывает check(Found != nullptr)
68 Возвращает (*Found)->IndexArray
```

<a id="sym-1439348"></a>

## UE::Geometry::FArrayIndexSetsDecomposition::GetIndexSetArray

Source/Runtime/GeometryCore/Public/Util/IndexSetDecompositions.h, строка 74 · function

```
const TArray<int32> & UE::Geometry::FArrayIndexSetsDecomposition::GetIndexSetArray(int32 SetID) const
```

Границы Ctags · строки 74–79

```
76 Объявляет — FIndexSet*const* Found = SetIdentifierMap.Find(SetID);
77 Вызывает check(Found != nullptr)
78 Возвращает (*Found)->IndexArray
```

<a id="sym-1439349"></a>

## IndexUtil::SamePairUnordered

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 26 · function

```
bool IndexUtil::SamePairUnordered(T a0,T a1,T b0,T b1)
```

AST · строки 26–31

```
28 Возвращает (a0 == b0) ? (a1 == b1) : (a0 == b1 && a1 == b0)
```

<a id="sym-1439350"></a>

## IndexUtil::FindSharedEdgeVertex

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 37 · function

```
int IndexUtil::FindSharedEdgeVertex(const FIndex2i & EdgeVerts1,const FIndex2i & EdgeVerts2)
```

AST · строки 37–44

```
39 Если (EdgeVerts1.A == EdgeVerts2.A)
39   Возвращает EdgeVerts1.A
40 Иначе
40   Если (EdgeVerts1.A == EdgeVerts2.B)
40     Возвращает EdgeVerts1.A
41   Иначе
41     Если (EdgeVerts1.B == EdgeVerts2.A)
41       Возвращает EdgeVerts1.B
42     Иначе
42       Если (EdgeVerts1.B == EdgeVerts2.B)
42         Возвращает EdgeVerts1.B
43       Иначе
43         Возвращает IndexConstants::InvalidID
```

<a id="sym-1439351"></a>

## IndexUtil::FindEdgeOtherVertex

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 49 · function

```
int IndexUtil::FindEdgeOtherVertex(const FIndex2i & EdgeVerts,int VertexID)
```

AST · строки 49–54

```
51 Если (EdgeVerts.A == VertexID)
51   Возвращает EdgeVerts.B
52 Иначе
52   Если (EdgeVerts.B == VertexID)
52     Возвращает EdgeVerts.A
53   Иначе
53     Возвращает IndexConstants::InvalidID
```

<a id="sym-1439352"></a>

## IndexUtil::FindTriIndex

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 61 · function

```
int IndexUtil::FindTriIndex(T VertexID,const Vec & TriangleVerts)
```

AST · строки 61–67

```
63 Если (TriangleVerts[0] == VertexID)
63   Возвращает 0
64 Если (TriangleVerts[1] == VertexID)
64   Возвращает 1
65 Если (TriangleVerts[2] == VertexID)
65   Возвращает 2
66 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439353"></a>

## IndexUtil::FindEdgeIndexInTri

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 74 · function

```
int IndexUtil::FindEdgeIndexInTri(T VertexID1,T VertexID2,const Vec & TriangleVerts)
```

AST · строки 74–80

```
76 Если (SamePairUnordered(VertexID1, VertexID2, TriangleVerts[0], TriangleVerts[1]))
76   Возвращает 0
77 Если (SamePairUnordered(VertexID1, VertexID2, TriangleVerts[1], TriangleVerts[2]))
77   Возвращает 1
78 Если (SamePairUnordered(VertexID1, VertexID2, TriangleVerts[2], TriangleVerts[0]))
78   Возвращает 2
79 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439354"></a>

## IndexUtil::FindTriOrderedEdge

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 88 · function

```
int IndexUtil::FindTriOrderedEdge(T VertexID1,T VertexID2,const Vec & TriangleVerts)
```

AST · строки 88–94

```
90 Если (TriangleVerts[0] == VertexID1 && TriangleVerts[1] == VertexID2)
90   Возвращает 0
91 Если (TriangleVerts[1] == VertexID1 && TriangleVerts[2] == VertexID2)
91   Возвращает 1
92 Если (TriangleVerts[2] == VertexID1 && TriangleVerts[0] == VertexID2)
92   Возвращает 2
93 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439355"></a>

## IndexUtil::FindTriOtherVtxUnsafe

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 101 · function

```
int IndexUtil::FindTriOtherVtxUnsafe(T VertexID1,T VertexID2,const Vec & TriangleVerts)
```

AST · строки 101–115

```
103 Если (TriangleVerts[0] == VertexID1)
105   Возвращает (TriangleVerts[1] == VertexID2) ? TriangleVerts[2] : TriangleVerts[1]
107 Иначе
107   Если (TriangleVerts[1] == VertexID1)
109     Возвращает (TriangleVerts[0] == VertexID2) ? TriangleVerts[2] : TriangleVerts[0]
111   Иначе
113     Возвращает (TriangleVerts[0] == VertexID2) ? TriangleVerts[1] : TriangleVerts[0]
```

<a id="sym-1439356"></a>

## IndexUtil::FindTriOtherVtx

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 123 · function

```
int IndexUtil::FindTriOtherVtx(T VertexID1,T VertexID2,const Vec & TriangleVerts)
```

AST · строки 123–133

```
125 Цикл — for (int j = 0; j < 3; ++j)
127   Если (SamePairUnordered(VertexID1, VertexID2, TriangleVerts[j], TriangleVerts[(j + 1) % 3]))
129     Возвращает TriangleVerts[(j + 2) % 3]
132 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439357"></a>

## IndexUtil::FindTriOtherVtx

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 143 · function

```
int IndexUtil::FindTriOtherVtx(int VertexID1,int VertexID2,const TDynamicVector<FIndex3i> & TriIndexArray,int TriangleIndex)
```

AST · строки 143–154

```
145 Объявляет — const FIndex3i& Triangle = TriIndexArray[TriangleIndex];
146 Цикл — for (int j = 0; j < 3; ++j)
148   Если (SamePairUnordered(VertexID1, VertexID2, Triangle[j], Triangle[(j+1)%3]))
150     Возвращает Triangle[((j + 2) % 3)]
153 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439358"></a>

## IndexUtil::FindTriOtherIndex

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 163 · function

```
int IndexUtil::FindTriOtherIndex(T VertexID1,T VertexID2,const Vec & TriangleVerts)
```

AST · строки 163–173

```
165 Цикл — for (int j = 0; j < 3; ++j)
167   Если (SamePairUnordered(VertexID1, VertexID2, TriangleVerts[j], TriangleVerts[(j + 1) % 3]))
169     Возвращает (j + 2) % 3
172 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439359"></a>

## IndexUtil::GetOtherTriIndex

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 179 · function

```
int IndexUtil::GetOtherTriIndex(int i0,int i1)
```

AST · строки 179–184

```
182 Объявляет — static const int values[4] = { 0, 2, 1, 0 };
183 Возвращает values[i0+i1]
```

<a id="sym-1439360"></a>

## IndexUtil::OrientTriEdge

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 193 · function

```
bool IndexUtil::OrientTriEdge(T & Vertex1,T & Vertex2,const Vec & TriangleVerts)
```

AST · строки 193–220

```
195 Если (Vertex1 == TriangleVerts[0])
197   Если (TriangleVerts[2] == Vertex2)
199     Объявляет — T Temp = Vertex1;
199     Записывает в Vertex1 значение Vertex2
199     Записывает в Vertex2 значение Temp
200     Возвращает true
203 Иначе
203   Если (Vertex1 == TriangleVerts[1])
205     Если (TriangleVerts[0] == Vertex2)
207       Объявляет — T Temp = Vertex1;
207       Записывает в Vertex1 значение Vertex2
207       Записывает в Vertex2 значение Temp
208       Возвращает true
211   Иначе
211     Если (Vertex1 == TriangleVerts[2])
213       Если (TriangleVerts[1] == Vertex2)
215         Объявляет — T Temp = Vertex1;
215         Записывает в Vertex1 значение Vertex2
215         Записывает в Vertex2 значение Temp
216         Возвращает true
219 Возвращает false
```

<a id="sym-1439361"></a>

## IndexUtil::OrientTriEdgeAndFindOtherVtx

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 229 · function

```
int IndexUtil::OrientTriEdgeAndFindOtherVtx(T & Vertex1,T & Vertex2,const Vec & TriangleVerts)
```

AST · строки 229–241

```
231 Цикл — for (int j = 0; j < 3; ++j)
233   Если (SamePairUnordered(Vertex1, Vertex2, TriangleVerts[j], TriangleVerts[(j + 1) % 3]))
235     Записывает в Vertex1 значение TriangleVerts[j]
236     Записывает в Vertex2 значение TriangleVerts[(j + 1) % 3]
237     Возвращает TriangleVerts[(j + 2) % 3]
240 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439362"></a>

## IndexUtil::ApplyMap

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 248 · function

```
void IndexUtil::ApplyMap(FIndex3i & Val,Func MapFunc)
```

AST · строки 248–253

```
250 Записывает в Val[0] значение MapFunc[Val[0]]
251 Записывает в Val[1] значение MapFunc[Val[1]]
252 Записывает в Val[2] значение MapFunc[Val[2]]
```

<a id="sym-1439363"></a>

## IndexUtil::ApplyMap

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 259 · function

```
void IndexUtil::ApplyMap(UE::Math::TVector<T> & Val,Func MapFunc)
```

AST · строки 259–264

```
261 Записывает в Val[0] значение MapFunc[Val[0]]
262 Записывает в Val[1] значение MapFunc[Val[1]]
263 Записывает в Val[2] значение MapFunc[Val[2]]
```

<a id="sym-1439364"></a>

## IndexUtil::ApplyMap

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 271 · function

```
FIndex3i IndexUtil::ApplyMap(const FIndex3i & Val,Func MapFunc)
```

Возвращает результат FIndex3i с аргументами MapFunc[Val[0]], MapFunc[Val[1]], MapFunc[Val[2]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает FIndex3i(MapFunc[Val[0]], MapFunc[Val[1]], MapFunc[Val[2]])
```

<a id="sym-1439365"></a>

## IndexUtil::ApplyMap

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 281 · function

```
UE::Math::TVector<T> IndexUtil::ApplyMap(const UE::Math::TVector<T> & Val,Func MapFunc)
```

AST · строки 281–284

```
283 Возвращает UE::Math::TVector<T>(MapFunc[Val[0]], MapFunc[Val[1]], MapFunc[Val[2]])
```

<a id="sym-1439366"></a>

## IndexUtil::ArrayCheck

Source/Runtime/GeometryCore/Public/Util/IndexUtil.h, строка 290 · function

```
bool IndexUtil::ArrayCheck(const TArray<T> & ToCheck,Func CheckFn)
```

AST · строки 290–300

```
292 Перебор — for (const T& Value : ToCheck)
294   Если (!CheckFn(Value))
296     Возвращает false
299 Возвращает true
```

<a id="sym-1439367"></a>

## UE::Geometry::MappedIterator::MappedIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 28 · function

```
UE::Geometry::MappedIterator::MappedIterator()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1439368"></a>

## UE::Geometry::MappedIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 30 · function

```
bool UE::Geometry::MappedIterator::operator ==(const MappedIterator & Other) const
```

Результат определяет оператор == для левого операнда Cur и правого операнда Other.Cur.

AST · строки 30–33

```
32 Возвращает Cur == Other.Cur
```

<a id="sym-1439369"></a>

## UE::Geometry::MappedIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 34 · function

```
bool UE::Geometry::MappedIterator::operator !=(const MappedIterator & Other) const
```

Результат определяет оператор != для левого операнда Cur и правого операнда Other.Cur.

AST · строки 34–37

```
36 Возвращает Cur != Other.Cur
```

<a id="sym-1439370"></a>

## UE::Geometry::MappedIterator::operator *

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 39 · function

```
ToType UE::Geometry::MappedIterator::operator *() const
```

Возвращает результат MapFunction с аргументами *Cur. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MapFunction(*Cur)
```

<a id="sym-1439371"></a>

## UE::Geometry::MappedIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 44 · function

```
const MappedIterator & UE::Geometry::MappedIterator::operator ++()
```

Границы Ctags · строки 44–48

```
46 Операция — Cur++
47 Возвращает *this
```

<a id="sym-1439372"></a>

## UE::Geometry::MappedIterator::MappedIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 50 · function

```
UE::Geometry::MappedIterator::MappedIterator(const IteratorT & CurItr,const MapFunctionT & MapFunctionIn)
```

AST · строки 50–54

```
52 Записывает в Cur значение CurItr
53 Записывает в MapFunction значение MapFunctionIn
```

<a id="sym-1439373"></a>

## UE::Geometry::FilteredIterator::FilteredIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 76 · function

```
UE::Geometry::FilteredIterator::FilteredIterator()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1439374"></a>

## UE::Geometry::FilteredIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 78 · function

```
bool UE::Geometry::FilteredIterator::operator ==(const FilteredIterator & Other) const
```

Результат определяет оператор == для левого операнда Cur и правого операнда Other.Cur.

AST · строки 78–81

```
80 Возвращает Cur == Other.Cur
```

<a id="sym-1439375"></a>

## UE::Geometry::FilteredIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 82 · function

```
bool UE::Geometry::FilteredIterator::operator !=(const FilteredIterator & Other) const
```

Результат определяет оператор != для левого операнда Cur и правого операнда Other.Cur.

AST · строки 82–85

```
84 Возвращает Cur != Other.Cur
```

<a id="sym-1439376"></a>

## UE::Geometry::FilteredIterator::operator *

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 87 · function

```
ValueType UE::Geometry::FilteredIterator::operator *() const
```

AST · строки 87–90

```
89 Возвращает *Cur
```

<a id="sym-1439377"></a>

## UE::Geometry::FilteredIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 92 · function

```
const FilteredIterator & UE::Geometry::FilteredIterator::operator ++()
```

Границы Ctags · строки 92–96

```
94 Вызывает GotoNextElement()
95 Возвращает *this
```

<a id="sym-1439378"></a>

## UE::Geometry::FilteredIterator::GotoNextElement

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 98 · function

```
void UE::Geometry::FilteredIterator::GotoNextElement()
```

AST · строки 98–103

```
100 Тело цикла — do
101   Операция — Cur++
100 Условие продолжения — (Cur != End && FilterFunc(*Cur) == false)
```

<a id="sym-1439379"></a>

## UE::Geometry::FilteredIterator::FilteredIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 105 · function

```
UE::Geometry::FilteredIterator::FilteredIterator(const IteratorT & CurItr,const IteratorT & EndItr,const FilterFunctionT & FilterFuncIn)
```

AST · строки 105–114

```
107 Записывает в Cur значение CurItr
108 Записывает в End значение EndItr
109 Записывает в this->FilterFunc значение FilterFuncIn
110 Если (Cur != End && FilterFunc(*Cur) == false)
112   Вызывает GotoNextElement()
```

<a id="sym-1439380"></a>

## UE::Geometry::ExpandIterator::ExpandIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 156 · function

```
UE::Geometry::ExpandIterator::ExpandIterator()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-1439381"></a>

## UE::Geometry::ExpandIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 158 · function

```
bool UE::Geometry::ExpandIterator::operator ==(const ExpandIterator & Other) const
```

Результат определяет оператор == для левого операнда Cur и правого операнда Other.Cur.

AST · строки 158–161

```
160 Возвращает Cur == Other.Cur
```

<a id="sym-1439382"></a>

## UE::Geometry::ExpandIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 162 · function

```
bool UE::Geometry::ExpandIterator::operator !=(const ExpandIterator & Other) const
```

Результат определяет оператор != для левого операнда Cur и правого операнда Other.Cur.

AST · строки 162–165

```
164 Возвращает Cur != Other.Cur
```

<a id="sym-1439383"></a>

## UE::Geometry::ExpandIterator::operator *

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 167 · function

```
OutputType UE::Geometry::ExpandIterator::operator *() const
```

AST · строки 167–170

```
169 Возвращает CurValue
```

<a id="sym-1439384"></a>

## UE::Geometry::ExpandIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 172 · function

```
const ExpandIterator & UE::Geometry::ExpandIterator::operator ++()
```

Границы Ctags · строки 172–176

```
174 Вызывает goto_next()
175 Возвращает *this
```

<a id="sym-1439385"></a>

## UE::Geometry::ExpandIterator::goto_next

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 178 · function

```
void UE::Geometry::ExpandIterator::goto_next()
```

AST · строки 178–192

```
180 Цикл с условием — while (Cur != End)
182   Записывает в CurValue значение ExpandFunc(*Cur, CurExpandI)
183   Если (CurExpandI == -1)
185     Операция — ++Cur
187   Иначе
189     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1439386"></a>

## UE::Geometry::ExpandIterator::ExpandIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 194 · function

```
UE::Geometry::ExpandIterator::ExpandIterator(const InputIteratorT & CurItr,const InputIteratorT & EndItr,const ExpandFunctionT & ExpandFuncIn)
```

AST · строки 194–201

```
196 Записывает в Cur значение CurItr
197 Записывает в End значение EndItr
198 Записывает в ExpandFunc значение ExpandFuncIn
199 Записывает в CurExpandI значение -1
200 Вызывает goto_next()
```

<a id="sym-1439387"></a>

## UE::Geometry::ExpandEnumerable::ExpandEnumerable

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 226 · function

```
UE::Geometry::ExpandEnumerable::ExpandEnumerable(const InputIteratorT & BeginIn,const InputIteratorT & EndIn,ExpandFunctionT ExpandFuncIn)
```

AST · строки 226–231

```
228 Записывает в this->BeginItr значение BeginIn
229 Записывает в this->EndItr значение EndIn
230 Записывает в this->ExpandFunc значение ExpandFuncIn
```

<a id="sym-1439388"></a>

## UE::Geometry::ExpandEnumerable::ExpandEnumerable

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 234 · function

```
UE::Geometry::ExpandEnumerable::ExpandEnumerable(const IteratorSource & Source,ExpandFunctionT ExpandFuncIn)
```

AST · строки 234–239

```
236 Записывает в this->BeginItr значение Source.begin()
237 Записывает в this->EndItr значение Source.end()
238 Записывает в this->ExpandFunc значение ExpandFuncIn
```

<a id="sym-1439389"></a>

## UE::Geometry::ExpandEnumerable::begin

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 241 · function

```
ExpandIteratorT UE::Geometry::ExpandEnumerable::begin()
```

Возвращает результат ExpandIteratorT с аргументами BeginItr, EndItr, ExpandFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает ExpandIteratorT(BeginItr, EndItr, ExpandFunc)
```

<a id="sym-1439390"></a>

## UE::Geometry::ExpandEnumerable::end

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 246 · function

```
ExpandIteratorT UE::Geometry::ExpandEnumerable::end()
```

Возвращает результат ExpandIteratorT с аргументами EndItr, EndItr, ExpandFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает ExpandIteratorT(EndItr, EndItr, ExpandFunc)
```

<a id="sym-1439391"></a>

## UE::Geometry::TPairExpandIterator::TPairExpandIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 280 · function

```
UE::Geometry::TPairExpandIterator::TPairExpandIterator()
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1439392"></a>

## UE::Geometry::TPairExpandIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 282 · function

```
bool UE::Geometry::TPairExpandIterator::operator ==(const TPairExpandIterator & Other) const
```

Результат определяет оператор == для левого операнда Cur и правого операнда Other.Cur.

AST · строки 282–285

```
284 Возвращает Cur == Other.Cur
```

<a id="sym-1439393"></a>

## UE::Geometry::TPairExpandIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 286 · function

```
bool UE::Geometry::TPairExpandIterator::operator !=(const TPairExpandIterator & Other) const
```

Результат определяет оператор != для левого операнда Cur и правого операнда Other.Cur.

AST · строки 286–289

```
288 Возвращает Cur != Other.Cur
```

<a id="sym-1439394"></a>

## UE::Geometry::TPairExpandIterator::operator *

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 291 · function

```
int UE::Geometry::TPairExpandIterator::operator *() const
```

AST · строки 291–294

```
293 Возвращает CurValue
```

<a id="sym-1439395"></a>

## UE::Geometry::TPairExpandIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 296 · function

```
const TPairExpandIterator & UE::Geometry::TPairExpandIterator::operator ++()
```

Границы Ctags · строки 296–300

```
298 Вызывает goto_next()
299 Возвращает *this
```

<a id="sym-1439396"></a>

## UE::Geometry::TPairExpandIterator::goto_next

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 302 · function

```
void UE::Geometry::TPairExpandIterator::goto_next()
```

AST · строки 302–341

```
304 Цикл с условием — while (Cur != End)
306   Если (CurPairI == 0)
308     Записывает в CurPair значение PairFunc(*Cur)
309     Если (CurPair.A >= 0)
311       Записывает в CurValue значение CurPair.A
312       Записывает в CurPairI значение 1
313       Завершает вызов без значения
315     Иначе
317       Записывает в CurPairI значение 0
318       Операция — ++Cur
321   Иначе
321     Если (CurPairI == 1)
323       Если (CurPair.B >= 0)
325         Записывает в CurValue значение CurPair.B
326         Записывает в CurPairI значение 2
327         Завершает вызов без значения
329       Иначе
331         Записывает в CurPairI значение 0
332         Операция — ++Cur
335     Иначе
337       Записывает в CurPairI значение 0
338       Операция — ++Cur
```

<a id="sym-1439397"></a>

## UE::Geometry::TPairExpandIterator::TPairExpandIterator

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 343 · function

```
UE::Geometry::TPairExpandIterator::TPairExpandIterator(const InputIteratorT & CurItr,const InputIteratorT & EndItr,const PairExpandFunctionT & PairFuncIn)
```

AST · строки 343–350

```
345 Записывает в Cur значение CurItr
346 Записывает в End значение EndItr
347 Записывает в PairFunc значение PairFuncIn
348 Записывает в CurPairI значение 0
349 Вызывает goto_next()
```

<a id="sym-1439398"></a>

## UE::Geometry::TPairExpandEnumerable::TPairExpandEnumerable

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 377 · function

```
UE::Geometry::TPairExpandEnumerable::TPairExpandEnumerable(const InputIteratorT & BeginIn,const InputIteratorT & EndIn,ExpandFunctionT ExpandFuncIn)
```

AST · строки 377–382

```
379 Записывает в this->BeginItr значение BeginIn
380 Записывает в this->EndItr значение EndIn
381 Записывает в this->ExpandFunc значение ExpandFuncIn
```

<a id="sym-1439399"></a>

## UE::Geometry::TPairExpandEnumerable::TPairExpandEnumerable

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 385 · function

```
UE::Geometry::TPairExpandEnumerable::TPairExpandEnumerable(const IteratorSource & Source,ExpandFunctionT ExpandFuncIn)
```

AST · строки 385–390

```
387 Записывает в this->BeginItr значение Source.begin()
388 Записывает в this->EndItr значение Source.end()
389 Записывает в this->ExpandFunc значение ExpandFuncIn
```

<a id="sym-1439400"></a>

## UE::Geometry::TPairExpandEnumerable::begin

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 392 · function

```
ExpandIteratorT UE::Geometry::TPairExpandEnumerable::begin()
```

Возвращает результат ExpandIteratorT с аргументами BeginItr, EndItr, ExpandFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает ExpandIteratorT(BeginItr, EndItr, ExpandFunc)
```

<a id="sym-1439401"></a>

## UE::Geometry::TPairExpandEnumerable::end

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 397 · function

```
ExpandIteratorT UE::Geometry::TPairExpandEnumerable::end()
```

Возвращает результат ExpandIteratorT с аргументами EndItr, EndItr, ExpandFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает ExpandIteratorT(EndItr, EndItr, ExpandFunc)
```

<a id="sym-1439402"></a>

## UE::Geometry::FModuloIteration::FModuloIteration

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 436 · function

```
UE::Geometry::FModuloIteration::FModuloIteration(uint32 MaxIndexIn,uint32 StartIndexIn=0,uint64 ModuloPrimeIn=3208642561)
```

AST · строки 436–445

```
438 Записывает в MaxIndex значение (uint64)FMath::Max((uint32)0, MaxIndexIn)
439 Записывает в StartIndex значение (uint64)FMath::Max((uint32)0, StartIndexIn)
440 Записывает в CurIndex значение StartIndex
441 Записывает в Count значение 0
442 Записывает в ModuloNum значение FMath::Max((uint64)1, MaxIndex)
443 Записывает в ModuloPrime значение ModuloPrimeIn
444 Вызывает check(ModuloPrime > MaxIndex)
```

<a id="sym-1439403"></a>

## UE::Geometry::FModuloIteration::GetNextIndex

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 447 · function

```
bool UE::Geometry::FModuloIteration::GetNextIndex(uint32 & NextIndexOut)
```

AST · строки 447–452

```
449 Записывает в NextIndexOut значение (uint32)CurIndex
450 Записывает в CurIndex значение (CurIndex + ModuloPrime) % ModuloNum
451 Возвращает (Count++ != MaxIndex)
```

<a id="sym-1439404"></a>

## UE::Geometry::FModuloIteration::GetNextIndex

Source/Runtime/GeometryCore/Public/Util/IteratorUtil.h, строка 454 · function

```
bool UE::Geometry::FModuloIteration::GetNextIndex(int32 & NextIndexOut)
```

AST · строки 454–459

```
456 Записывает в NextIndexOut значение (int32)CurIndex
457 Записывает в CurIndex значение (CurIndex + ModuloPrime) % ModuloNum
458 Возвращает (Count++ != MaxIndex)
```

<a id="sym-1439405"></a>

## UE::Geometry::FMeshTriInfoCache::GetTriInfo

Source/Runtime/GeometryCore/Public/Util/MeshCaches.h, строка 24 · function

```
void UE::Geometry::FMeshTriInfoCache::GetTriInfo(int TriangleID,FVector3d & NormalOut,double & AreaOut,FVector3d & CentroidOut) const
```

AST · строки 24–29

```
26 Записывает в NormalOut значение Normals[TriangleID]
27 Записывает в AreaOut значение Areas[TriangleID]
28 Записывает в CentroidOut значение Centroids[TriangleID]
```

<a id="sym-1439406"></a>

## UE::Geometry::FMeshTriInfoCache::BuildTriInfoCache

Source/Runtime/GeometryCore/Public/Util/MeshCaches.h, строка 32 · function

```
FMeshTriInfoCache UE::Geometry::FMeshTriInfoCache::BuildTriInfoCache(const TriangleMeshType & Mesh)
```

AST · строки 32–49

```
34 Объявляет — FMeshTriInfoCache Cache;
35 Объявляет — int NT = Mesh.MaxTriangleID();
36 Вызывает Cache.Centroids.Resize(NT)
37 Вызывает Cache.Normals.Resize(NT)
38 Вызывает Cache.Areas.Resize(NT)
40 Вызывает ParallelFor(NT, [&](int TID) { if (Mesh.IsTriangle(TID)) { TMeshQueries<TriangleMeshType>::GetTriNormalAreaCentroid(Mesh, TID, Cache.Normals[TID], Cache.Areas[TID], Cache.Centroids[TID]); } })
48 Возвращает Cache
```

<a id="sym-1439407"></a>

## UE::Geometry::FMeshTriInfoCache::BuildTriInfoCache::__anon4376d2a10102

Source/Runtime/GeometryCore/Public/Util/MeshCaches.h, строка 41 · function

```
UE::Geometry::FMeshTriInfoCache::BuildTriInfoCache::__anon4376d2a10102(int TID)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [&]
42 Если (Mesh.IsTriangle(TID))
44   Вызывает TMeshQueries<TriangleMeshType>::GetTriNormalAreaCentroid(Mesh, TID, Cache.Normals[TID], Cache.Areas[TID], Cache.Centroids[TID])
```

<a id="sym-1439408"></a>

## UE::Geometry::FGeometryError::FGeometryError

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 40 · function

```
UE::Geometry::FGeometryError::FGeometryError()
```

AST · строки 40–43

```
42 Записывает в Timestamp значение FDateTime::Now()
```

<a id="sym-1439409"></a>

## UE::Geometry::FGeometryError::FGeometryError

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 45 · function

```
UE::Geometry::FGeometryError::FGeometryError(int32 Code,const FText & MessageIn)
```

AST · строки 45–48

```
45 Инициализирует — : ErrorCode(Code), Message(MessageIn)
47 Записывает в Timestamp значение FDateTime::Now()
```

<a id="sym-1439410"></a>

## UE::Geometry::FGeometryWarning::FGeometryWarning

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 64 · function

```
UE::Geometry::FGeometryWarning::FGeometryWarning()
```

AST · строки 64–67

```
66 Записывает в Timestamp значение FDateTime::Now()
```

<a id="sym-1439411"></a>

## UE::Geometry::FGeometryWarning::FGeometryWarning

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 69 · function

```
UE::Geometry::FGeometryWarning::FGeometryWarning(int32 Code,const FText & MessageIn)
```

AST · строки 69–72

```
69 Инициализирует — : WarningCode(Code), Message(MessageIn)
71 Записывает в Timestamp значение FDateTime::Now()
```

<a id="sym-1439412"></a>

## UE::Geometry::FGeometryResult::FGeometryResult

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 105 · function

```
UE::Geometry::FGeometryResult::FGeometryResult()
```

Выполняет присваивание Result из EGeometryResultType::Success. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в Result значение EGeometryResultType::Success
```

<a id="sym-1439413"></a>

## UE::Geometry::FGeometryResult::FGeometryResult

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 110 · function

```
UE::Geometry::FGeometryResult::FGeometryResult(EGeometryResultType ResultType)
```

Выполняет присваивание Result из ResultType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в Result значение ResultType
```

<a id="sym-1439414"></a>

## UE::Geometry::FGeometryResult::UpdateResultType

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 115 · function

```
void UE::Geometry::FGeometryResult::UpdateResultType(EGeometryResultType NewType)
```

Выполняет присваивание Result из NewType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в Result значение NewType
```

<a id="sym-1439415"></a>

## UE::Geometry::FGeometryResult::SetFailed

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 120 · function

```
void UE::Geometry::FGeometryResult::SetFailed()
```

Выполняет присваивание Result из EGeometryResultType::Failure. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в Result значение EGeometryResultType::Failure
```

<a id="sym-1439416"></a>

## UE::Geometry::FGeometryResult::SetCancelled

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 121 · function

```
void UE::Geometry::FGeometryResult::SetCancelled()
```

Выполняет присваивание Result из EGeometryResultType::Cancelled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в Result значение EGeometryResultType::Cancelled
```

<a id="sym-1439417"></a>

## UE::Geometry::FGeometryResult::SetSuccess

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 123 · function

```
void UE::Geometry::FGeometryResult::SetSuccess()
```

Выполняет присваивание Result из EGeometryResultType::Success. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в Result значение EGeometryResultType::Success
```

<a id="sym-1439418"></a>

## UE::Geometry::FGeometryResult::SetSuccess

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 128 · prototype

```
void UE::Geometry::FGeometryResult::SetSuccess(bool bSuccess,FProgressCancel * Progress=nullptr)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439458)

Комментарий исходника

```
Set to Success/Failure based on bSuccess, or Cancelled if the (optional) FProgressCancel indicates that it was Cancelled
```

<a id="sym-1439419"></a>

## UE::Geometry::FGeometryResult::SetFailed

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 133 · prototype

```
void UE::Geometry::FGeometryResult::SetFailed(FText ErrorMessage,int ResultCode=0)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439459)

Комментарий исходника

```
Set state of the Result to Failure, and append a FGeometryError with the given ErrorMessage and ResultCode
```

<a id="sym-1439420"></a>

## UE::Geometry::FGeometryResult::CheckAndSetCancelled

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 139 · prototype

```
bool UE::Geometry::FGeometryResult::CheckAndSetCancelled(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439460)

Комментарий исходника

```
Test if the given Progress has been cancelled, if so, set the Result to Cancelled 
@return true if cancelled, false if not cancelled
```

<a id="sym-1439421"></a>

## UE::Geometry::FGeometryResult::AddError

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 144 · function

```
void UE::Geometry::FGeometryResult::AddError(FGeometryError Error)
```

Передаёт управление Errors.Add с аргументами Error. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Errors.Add(Error)
```

<a id="sym-1439422"></a>

## UE::Geometry::FGeometryResult::AddWarning

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 152 · function

```
void UE::Geometry::FGeometryResult::AddWarning(FGeometryWarning Warning)
```

Передаёт управление Warnings.Add с аргументами Warning. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Warnings.Add(Warning)
```

<a id="sym-1439423"></a>

## UE::Geometry::FGeometryResult::HasFailed

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 160 · function

```
bool UE::Geometry::FGeometryResult::HasFailed() const
```

Результат определяет оператор == для левого операнда Result и правого операнда EGeometryResultType::Failure.

AST · строки 160–160

```
160 Возвращает Result == EGeometryResultType::Failure
```

<a id="sym-1439424"></a>

## UE::Geometry::FGeometryResult::HasResult

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 165 · function

```
bool UE::Geometry::FGeometryResult::HasResult() const
```

AST · строки 165–165

```
165 Возвращает Result == EGeometryResultType::Success || Result == EGeometryResultType::PartialResult
```

<a id="sym-1439425"></a>

## UE::Geometry::FGeometryResult::Failed

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 167 · function

```
FGeometryResult UE::Geometry::FGeometryResult::Failed()
```

Возвращает результат FGeometryResult с аргументами EGeometryResultType::Failure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает FGeometryResult(EGeometryResultType::Failure)
```

<a id="sym-1439426"></a>

## UE::Geometry::FGeometryResult::Cancelled

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 168 · function

```
FGeometryResult UE::Geometry::FGeometryResult::Cancelled()
```

Возвращает результат FGeometryResult с аргументами EGeometryResultType::Cancelled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает FGeometryResult(EGeometryResultType::Cancelled)
```

<a id="sym-1439427"></a>

## FProgressCancel::FProgressData::Range

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 202 · function

```
float FProgressCancel::FProgressData::Range() const
```

AST · строки 202–205

```
204 Возвращает CurrentMax - CurrentMin
```

<a id="sym-1439428"></a>

## FProgressCancel::FProgressData::SafeAdvance

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 208 · function

```
float FProgressCancel::FProgressData::SafeAdvance(float CurrentFraction,float AdvanceAmount) const
```

AST · строки 208–211

```
210 Возвращает FMathf::Min(CurrentMax, CurrentFraction + Range() * AdvanceAmount)
```

<a id="sym-1439429"></a>

## FProgressCancel::StartWorkScope

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 223 · prototype

```
void FProgressCancel::StartWorkScope(FProgressData & SaveProgressFrameOut,float StepSize,const FText & Message)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434041)

<a id="sym-1439430"></a>

## FProgressCancel::EndWorkScope

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 225 · prototype

```
void FProgressCancel::EndWorkScope(const FProgressData & SavedProgressFrame)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434042)

<a id="sym-1439431"></a>

## FProgressCancel::__anon43c68cc80102

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 228 · function

```
FProgressCancel::__anon43c68cc80102()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — []
228 Возвращает false
```

<a id="sym-1439432"></a>

## FProgressCancel::SetMaxMessageDepth

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 230 · function

```
void FProgressCancel::SetMaxMessageDepth(int32 ScopeDepth)
```

Выполняет присваивание MaxMessageDepth из ScopeDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–233

```
232 Записывает в MaxMessageDepth значение ScopeDepth
```

<a id="sym-1439433"></a>

## FProgressCancel::ClearMaxMessageDepth

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 235 · function

```
void FProgressCancel::ClearMaxMessageDepth()
```

Выполняет присваивание MaxMessageDepth из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в MaxMessageDepth значение -1
```

<a id="sym-1439434"></a>

## FProgressCancel::Cancelled

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 243 · function

```
bool FProgressCancel::Cancelled()
```

AST · строки 243–251

```
245 Если (WasCancelled)
247   Возвращает true
249 Записывает в WasCancelled значение CancelF()
250 Возвращает WasCancelled
```

<a id="sym-1439435"></a>

## FProgressCancel::FProgressScope::FProgressScope

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 269 · prototype

```
FProgressCancel::FProgressScope::FProgressScope(FProgressCancel * ProgressCancel,float ProgressAmount,const FText & Message=FText ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434043)

Комментарий исходника

```
@param ProgressCancel		Progress will be tracked on this. If null, the FProgressScope will do nothing.
@param ProgressAmount		Amount to increase progress w/in this scope (as a fraction of the current outer-scope active progress range)
```

<a id="sym-1439436"></a>

## FProgressCancel::FProgressScope::FProgressScope

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 274 · function

```
FProgressCancel::FProgressScope::FProgressScope()
```

AST · строки 274–275

```
274 Инициализирует — : ProgressCancel(nullptr)
275 Пустое тело функции.
```

<a id="sym-1439437"></a>

## FProgressCancel::FProgressScope::FProgressScope

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 277 · prototype

```
FProgressCancel::FProgressScope::FProgressScope(const FProgressScope & Other)
```

Явное объявление · строки 277–277

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1439438"></a>

## FProgressCancel::FProgressScope::operator =

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 278 · prototype

```
FProgressScope & FProgressCancel::FProgressScope::operator =(const FProgressScope & Other)
```

Явное объявление · строки 278–278

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1439439"></a>

## FProgressCancel::FProgressScope::FProgressScope

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 279 · function

```
FProgressCancel::FProgressScope::FProgressScope(FProgressScope && Other)
```

AST · строки 279–283

```
279 Инициализирует — : ProgressCancel(Other.ProgressCancel), SavedProgressData(MoveTemp(Other.SavedProgressData)), bEnded(Other.bEnded)
281 Записывает в Other.ProgressCancel значение nullptr
282 Записывает в Other.bEnded значение true
```

<a id="sym-1439440"></a>

## FProgressCancel::FProgressScope::operator =

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 284 · function

```
FProgressScope & FProgressCancel::FProgressScope::operator =(FProgressScope && Other)
```

Границы Ctags · строки 284–295

```
286 Если (this != &Other)
288   Записывает в ProgressCancel значение Other.ProgressCancel
289   Записывает в SavedProgressData значение MoveTemp(Other.SavedProgressData)
290   Записывает в bEnded значение Other.bEnded
291   Записывает в Other.ProgressCancel значение nullptr
292   Записывает в Other.bEnded значение true
294 Возвращает *this
```

<a id="sym-1439441"></a>

## FProgressCancel::FProgressScope::~FProgressScope

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 297 · function

```
FProgressCancel::FProgressScope::~FProgressScope()
```

AST · строки 297–303

```
299 Если (!bEnded)
301   Вызывает Done()
```

<a id="sym-1439442"></a>

## FProgressCancel::FProgressScope::Done

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 308 · prototype

```
void FProgressCancel::FProgressScope::Done()
```

[Разбор связанной реализации](symbols-1435.md#sym-1434045)

Комментарий исходника

```
Advance to the end of the scope's progress range and close the scope
```

<a id="sym-1439443"></a>

## FProgressCancel::FProgressScope::AdvanceProgressBy

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 313 · function

```
void FProgressCancel::FProgressScope::AdvanceProgressBy(float Amount)
```

AST · строки 313–319

```
315 Если (ProgressCancel)
317   Вызывает ProgressCancel->AdvanceCurrentScopeProgressBy(Amount)
```

<a id="sym-1439444"></a>

## FProgressCancel::FProgressScope::AdvanceProgressToward

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 326 · function

```
void FProgressCancel::FProgressScope::AdvanceProgressToward(float TargetProgressFrac,float FractionToward)
```

AST · строки 326–332

```
328 Если (ProgressCancel)
330   Вызывает ProgressCancel->AdvanceCurrentScopeProgressToward(TargetProgressFrac, FractionToward)
```

<a id="sym-1439445"></a>

## FProgressCancel::FProgressScope::GetDistanceTo

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 337 · function

```
float FProgressCancel::FProgressScope::GetDistanceTo(float TargetProgressFrac)
```

AST · строки 337–345

```
339 Если (ProgressCancel)
341   Возвращает ProgressCancel->GetCurrentScopeDistanceTo(TargetProgressFrac)
344 Возвращает 0
```

<a id="sym-1439446"></a>

## FProgressCancel::FProgressScope::GetProgress

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 350 · function

```
float FProgressCancel::FProgressScope::GetProgress()
```

AST · строки 350–358

```
352 Если (ProgressCancel)
354   Возвращает ProgressCancel->GetCurrentScopeProgress()
357 Возвращает 1
```

<a id="sym-1439447"></a>

## FProgressCancel::FProgressScope::SetProgressTo

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 366 · function

```
void FProgressCancel::FProgressScope::SetProgressTo(float NewProgressFrac)
```

AST · строки 366–372

```
368 Если (ProgressCancel)
370   Вызывает ProgressCancel->SetCurrentScopeProgressTo(NewProgressFrac)
```

<a id="sym-1439448"></a>

## FProgressCancel::CreateScopeTo

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 381 · prototype

```
FProgressScope FProgressCancel::CreateScopeTo(FProgressCancel * ProgressCancel,float ProgressTo,const FText & Message=FText ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434044)

Комментарий исходника

```
@param ProgressCancel		Progress will be tracked on this. If null, the FProgressScope will do nothing.
@param ProgressTo			Target value to increase progress to w/in this scope (as a fraction of the current outer-scope active progress range)
@param Message				Optional message describing the work to be done
@return						A new FProgressScope that covers work from the current progress to the target progress value (relative to the current scope)
```

<a id="sym-1439449"></a>

## FProgressCancel::GetProgress

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 383 · function

```
float FProgressCancel::GetProgress() const
```

Возвращает результат FMathf::Clamp с аргументами ProgressFraction, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает FMathf::Clamp(ProgressFraction, 0, 1)
```

<a id="sym-1439450"></a>

## FProgressCancel::GetProgressMessage

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 388 · function

```
FText FProgressCancel::GetProgressMessage() const
```

AST · строки 388–392

```
390 Объявляет — FScopeLock MessageLock(&MessageCS);
391 Возвращает ProgressMessage
```

<a id="sym-1439451"></a>

## FProgressCancel::SetProgressMessage

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 394 · function

```
void FProgressCancel::SetProgressMessage(const FText & Message)
```

AST · строки 394–402

```
396 Если (MaxMessageDepth == -1 || Progress.ScopeDepth < MaxMessageDepth)
398   Записывает в Progress.Message значение Message
399   Объявляет — FScopeLock MessageLock(&MessageCS);
400   Записывает в ProgressMessage значение Message
```

<a id="sym-1439452"></a>

## FProgressCancel::AdvanceCurrentScopeProgressBy

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 407 · function

```
void FProgressCancel::AdvanceCurrentScopeProgressBy(float Amount)
```

AST · строки 407–410

```
409 Записывает в ProgressFraction значение Progress.SafeAdvance(ProgressFraction, Amount)
```

<a id="sym-1439453"></a>

## FProgressCancel::AdvanceCurrentScopeProgressToward

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 417 · function

```
void FProgressCancel::AdvanceCurrentScopeProgressToward(float TargetProgressFrac,float FractionToward)
```

AST · строки 417–421

```
419 Объявляет — float TargetProgressFraction = FMathf::Max(ProgressFraction, Progress.CurrentMin + Progress.Range() * TargetProgressFrac);
420 Записывает в ProgressFraction значение Progress.SafeAdvance(ProgressFraction, FMathf::Lerp(ProgressFraction, TargetProgressFraction, FractionToward))
```

<a id="sym-1439454"></a>

## FProgressCancel::GetCurrentScopeProgress

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 426 · function

```
float FProgressCancel::GetCurrentScopeProgress()
```

AST · строки 426–430

```
428 Объявляет — float Range = Progress.Range();
429 Возвращает Range > 0 ? (ProgressFraction - Progress.CurrentMin) / Range : 1
```

<a id="sym-1439455"></a>

## FProgressCancel::GetCurrentScopeDistanceTo

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 436 · function

```
float FProgressCancel::GetCurrentScopeDistanceTo(float TargetProgressFrac)
```

AST · строки 436–439

```
438 Возвращает TargetProgressFrac - GetCurrentScopeProgress()
```

<a id="sym-1439456"></a>

## FProgressCancel::SetCurrentScopeProgressTo

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 447 · function

```
void FProgressCancel::SetCurrentScopeProgressTo(float NewProgressFrac)
```

AST · строки 447–450

```
449 Записывает в ProgressFraction значение FMathf::Clamp(Progress.CurrentMin + Progress.Range() * NewProgressFrac, ProgressFraction, Progress.CurrentMax)
```

<a id="sym-1439457"></a>

## FProgressCancel::AddWarning

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 477 · function

```
void FProgressCancel::AddWarning(const FText & MessageText,EMessageLevel MessageLevel)
```

AST · строки 477–480

```
479 Вызывает Warnings.Add(FMessageInfo{ MessageText , MessageLevel, FDateTime::Now() })
```

<a id="sym-1439458"></a>

## UE::Geometry::FGeometryResult::SetSuccess

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 488 · function

```
void UE::Geometry::FGeometryResult::SetSuccess(bool bSuccess,FProgressCancel * Progress)
```

Границы Ctags · строки 488–498

```
490 Если (Progress && Progress->Cancelled())
492   Записывает в Result значение EGeometryResultType::Cancelled
494 Иначе
496   Записывает в Result значение (bSuccess) ? EGeometryResultType::Success : EGeometryResultType::Failure
```

<a id="sym-1439459"></a>

## UE::Geometry::FGeometryResult::SetFailed

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 501 · function

```
void UE::Geometry::FGeometryResult::SetFailed(FText ErrorMessage,int ResultCode)
```

Границы Ctags · строки 501–505

```
503 Записывает в Result значение EGeometryResultType::Failure
504 Вызывает Errors.Add(FGeometryError(ResultCode, ErrorMessage))
```

<a id="sym-1439460"></a>

## UE::Geometry::FGeometryResult::CheckAndSetCancelled

Source/Runtime/GeometryCore/Public/Util/ProgressCancel.h, строка 508 · function

```
bool UE::Geometry::FGeometryResult::CheckAndSetCancelled(FProgressCancel * Progress)
```

Границы Ctags · строки 508–516

```
510 Если (Progress && Progress->Cancelled())
512   Записывает в Result значение EGeometryResultType::Cancelled
513   Возвращает true
515 Возвращает false
```

<a id="sym-1439461"></a>

## UE::Geometry::FRefCountVector::FRefCountVector

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 29 · prototype

```
UE::Geometry::FRefCountVector::FRefCountVector()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439462"></a>

## UE::Geometry::FRefCountVector::FRefCountVector

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 30 · prototype

```
UE::Geometry::FRefCountVector::FRefCountVector(const FRefCountVector &)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439463"></a>

## UE::Geometry::FRefCountVector::FRefCountVector

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 31 · function

```
UE::Geometry::FRefCountVector::FRefCountVector(FRefCountVector && From)
```

AST · строки 31–35

```
31 Инициализирует — : RefCounts(MoveTemp(From.RefCounts)), FreeIndices(MoveTemp(From.FreeIndices)), UsedCount(From.UsedCount)
34 Записывает в From.UsedCount значение 0
```

<a id="sym-1439464"></a>

## UE::Geometry::FRefCountVector::operator =

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 36 · prototype

```
FRefCountVector & UE::Geometry::FRefCountVector::operator =(const FRefCountVector &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1439465"></a>

## UE::Geometry::FRefCountVector::operator =

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 37 · function

```
FRefCountVector & UE::Geometry::FRefCountVector::operator =(FRefCountVector && From)
```

Границы Ctags · строки 37–44

```
39 Записывает в RefCounts значение MoveTemp(From.RefCounts)
40 Записывает в FreeIndices значение MoveTemp(From.FreeIndices)
41 Записывает в UsedCount значение From.UsedCount
42 Записывает в From.UsedCount значение 0
43 Возвращает *this
```

<a id="sym-1439466"></a>

## UE::Geometry::FRefCountVector::IsEmpty

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 46 · function

```
bool UE::Geometry::FRefCountVector::IsEmpty() const
```

Результат определяет оператор == для левого операнда UsedCount и правого операнда 0.

AST · строки 46–49

```
48 Возвращает UsedCount == 0
```

<a id="sym-1439467"></a>

## UE::Geometry::FRefCountVector::GetCount

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 51 · function

```
size_t UE::Geometry::FRefCountVector::GetCount() const
```

AST · строки 51–54

```
53 Возвращает UsedCount
```

<a id="sym-1439468"></a>

## UE::Geometry::FRefCountVector::GetMaxIndex

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 56 · function

```
size_t UE::Geometry::FRefCountVector::GetMaxIndex() const
```

Возвращает результат RefCounts.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает RefCounts.GetLength()
```

<a id="sym-1439469"></a>

## UE::Geometry::FRefCountVector::IsDense

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 61 · function

```
bool UE::Geometry::FRefCountVector::IsDense() const
```

AST · строки 61–64

```
63 Возвращает FreeIndices.GetLength() == 0
```

<a id="sym-1439470"></a>

## UE::Geometry::FRefCountVector::IsValid

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 66 · function

```
bool UE::Geometry::FRefCountVector::IsValid(int Index) const
```

AST · строки 66–69

```
68 Возвращает (Index >= 0 && Index < (int)RefCounts.GetLength() && IsValidUnsafe(Index))
```

<a id="sym-1439471"></a>

## UE::Geometry::FRefCountVector::IsValidUnsafe

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 71 · function

```
bool UE::Geometry::FRefCountVector::IsValidUnsafe(int Index) const
```

AST · строки 71–74

```
73 Возвращает RefCounts[Index] > 0 && RefCounts[Index] < INVALID_REF_COUNT
```

<a id="sym-1439472"></a>

## UE::Geometry::FRefCountVector::GetRefCount

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 76 · function

```
int UE::Geometry::FRefCountVector::GetRefCount(int Index) const
```

AST · строки 76–80

```
78 Объявляет — int n = RefCounts[Index];
79 Возвращает (n == INVALID_REF_COUNT) ? 0 : n
```

<a id="sym-1439473"></a>

## UE::Geometry::FRefCountVector::GetRawRefCount

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 82 · function

```
int UE::Geometry::FRefCountVector::GetRawRefCount(int Index) const
```

Возвращает результат индексирования RefCounts значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RefCounts.

AST · строки 82–85

```
84 Возвращает RefCounts[Index]
```

<a id="sym-1439474"></a>

## UE::Geometry::FRefCountVector::Append

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 89 · function

```
void UE::Geometry::FRefCountVector::Append(const FRefCountVector & Other)
```

AST · строки 89–100

```
91 Объявляет — size_t OrigNum = RefCounts.Num();
92 Объявляет — size_t OrigFree = FreeIndices.Num();
93 Вызывает RefCounts.Add(Other.RefCounts)
94 Вызывает FreeIndices.Add(Other.FreeIndices)
95 Цикл — for (size_t Idx = OrigFree, N = FreeIndices.Num(); Idx < N; ++Idx)
97   Обновляет FreeIndices[Idx] операцией += с OrigNum
99 Обновляет UsedCount операцией += с Other.UsedCount
```

<a id="sym-1439475"></a>

## UE::Geometry::FRefCountVector::Allocate

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 102 · function

```
int UE::Geometry::FRefCountVector::Allocate()
```

AST · строки 102–130

```
104 Операция — UsedCount++
105 Если (FreeIndices.IsEmpty())
108   Вызывает RefCounts.Add(1)
109   Возвращает (int)RefCounts.GetLength() - 1
111 Иначе
113   Объявляет — int iFree = INDEX_NONE;
114   Цикл с условием — while (iFree == INDEX_NONE && FreeIndices.IsEmpty() == false)
116     Записывает в iFree значение FreeIndices.Back()
117     Вызывает FreeIndices.PopBack()
119   Если (iFree != INDEX_NONE)
121     Записывает в RefCounts[iFree] значение 1
122     Возвращает iFree
124   Иначе
126     Вызывает RefCounts.Add(1)
127     Возвращает (int)RefCounts.GetLength() - 1
```

<a id="sym-1439476"></a>

## UE::Geometry::FRefCountVector::Increment

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 132 · function

```
int UE::Geometry::FRefCountVector::Increment(int Index,unsigned short IncrementCount=1)
```

AST · строки 132–137

```
134 Вызывает checkSlow(RefCounts[Index] != INVALID_REF_COUNT)
135 Обновляет RefCounts[Index] операцией += с IncrementCount
136 Возвращает RefCounts[Index]
```

<a id="sym-1439477"></a>

## UE::Geometry::FRefCountVector::Decrement

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 139 · function

```
void UE::Geometry::FRefCountVector::Decrement(int Index,unsigned short DecrementCount=1)
```

AST · строки 139–149

```
141 Вызывает checkSlow(RefCounts[Index] != INVALID_REF_COUNT && RefCounts[Index] >= DecrementCount)
142 Обновляет RefCounts[Index] операцией -= с DecrementCount
143 Если (RefCounts[Index] == 0)
145   Вызывает FreeIndices.Add(Index)
146   Записывает в RefCounts[Index] значение INVALID_REF_COUNT
147   Операция — UsedCount--
```

<a id="sym-1439478"></a>

## UE::Geometry::FRefCountVector::AllocateAt

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 158 · function

```
bool UE::Geometry::FRefCountVector::AllocateAt(int Index)
```

AST · строки 158–194

```
160 Если (Index >= (int)RefCounts.GetLength())
162   Объявляет — int j = (int)RefCounts.GetLength();
163   Цикл с условием — while (j < Index)
165     Объявляет — unsigned short InvalidCount = INVALID_REF_COUNT;
166     Вызывает RefCounts.Add(InvalidCount)
167     Вызывает FreeIndices.Add(j)
168     Операция — ++j
170   Вызывает RefCounts.Add(1)
171   Операция — UsedCount++
172   Возвращает true
174 Иначе
176   Если (IsValidUnsafe(Index))
178     Возвращает false
180   Объявляет — int N = (int)FreeIndices.GetLength();
181   Цикл — for (int i = 0; i < N; ++i)
183     Если (FreeIndices[i] == Index)
185       Записывает в FreeIndices[i] значение FreeIndices.Back()
186       Вызывает FreeIndices.PopBack()
187       Записывает в RefCounts[Index] значение 1
188       Операция — UsedCount++
189       Возвращает true
192   Возвращает false
```

<a id="sym-1439479"></a>

## UE::Geometry::FRefCountVector::AllocateAtUnsafe

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 200 · function

```
bool UE::Geometry::FRefCountVector::AllocateAtUnsafe(int Index)
```

AST · строки 200–226

```
202 Если (Index >= (int)RefCounts.GetLength())
204   Объявляет — int j = (int)RefCounts.GetLength();
205   Цикл с условием — while (j < Index)
207     Объявляет — unsigned short InvalidCount = INVALID_REF_COUNT;
208     Вызывает RefCounts.Add(InvalidCount)
209     Операция — ++j
211   Вызывает RefCounts.Add(1)
212   Операция — UsedCount++
213   Возвращает true
216 Иначе
218   Если (IsValidUnsafe(Index))
220     Возвращает false
222   Записывает в RefCounts[Index] значение 1
223   Операция — UsedCount++
224   Возвращает true
```

<a id="sym-1439480"></a>

## UE::Geometry::FRefCountVector::GetRawRefCounts

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 228 · function

```
const TDynamicVector<unsigned short> & UE::Geometry::FRefCountVector::GetRawRefCounts() const
```

Границы Ctags · строки 228–231

```
230 Возвращает RefCounts
```

<a id="sym-1439481"></a>

## UE::Geometry::FRefCountVector::GetRawRefCountsUnsafe

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 236 · function

```
TDynamicVector<unsigned short> & UE::Geometry::FRefCountVector::GetRawRefCountsUnsafe()
```

Границы Ctags · строки 236–239

```
238 Возвращает RefCounts
```

<a id="sym-1439482"></a>

## UE::Geometry::FRefCountVector::SetRefCountUnsafe

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 244 · function

```
void UE::Geometry::FRefCountVector::SetRefCountUnsafe(int Index,unsigned short ToCount)
```

AST · строки 244–247

```
246 Записывает в RefCounts[Index] значение ToCount
```

<a id="sym-1439483"></a>

## UE::Geometry::FRefCountVector::Rebuild

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 266 · function

```
void UE::Geometry::FRefCountVector::Rebuild(unsigned int Num,IterateFunc && Iterate,AllocateRefCountFunc && AllocateRefCount,IncrementRefCountFunc && IncrementRefCount)
```

AST · строки 266–304

```
269 Вызывает RefCounts.Resize(Num)
270 Вызывает RefCounts.Fill(INVALID_REF_COUNT)
271 Записывает в UsedCount значение 0
274 Объявляет — const auto UpdateRefCount = [this, &AllocateRefCount, &IncrementRefCount](int32 Index) { unsigned short& RefCount = RefCounts[Index]; if (RefCount == INVALID_REF_COUNT) { // Increase used counter and call external function to initialize value. ++UsedCount; Forward<AllocateRefCountFunc>(AllocateRefCount)(RefCount); } else { // Call external function to initialize value. Forward<IncrementRefCountFunc>(IncrementRefCount)(RefCount); } };
291 Вызывает Forward<IterateFunc>(Iterate)(UpdateRefCount)
294 Объявляет — const unsigned int FreeIndicesNum = Num - UsedCount;
295 Вызывает FreeIndices.SetNum(FreeIndicesNum)
296 Объявляет — unsigned int FreeIndicesIndex = 0;
297 Цикл — for (unsigned int Index = 0; (Index < Num) & (FreeIndicesIndex < FreeIndicesNum); ++Index)
299   Если (RefCounts[Index] == INVALID_REF_COUNT)
301     Записывает в FreeIndices[FreeIndicesIndex++] значение Index
```

<a id="sym-1439484"></a>

## UE::Geometry::FRefCountVector::Rebuild::__anon9a85f6e60102

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 275 · function

```
UE::Geometry::FRefCountVector::Rebuild::__anon9a85f6e60102(int32 Index)
```

Лямбда AST · строки 275–288

```
274 Захват лямбды — [this, &AllocateRefCount, &IncrementRefCount]
276 Объявляет — unsigned short& RefCount = RefCounts[Index];
277 Если (RefCount == INVALID_REF_COUNT)
280   Операция — ++UsedCount
281   Вызывает Forward<AllocateRefCountFunc>(AllocateRefCount)(RefCount)
283 Иначе
286   Вызывает Forward<IncrementRefCountFunc>(IncrementRefCount)(RefCount)
```

<a id="sym-1439485"></a>

## UE::Geometry::FRefCountVector::RebuildFreeList

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 306 · function

```
void UE::Geometry::FRefCountVector::RebuildFreeList()
```

AST · строки 306–323

```
308 Вызывает FreeIndices.Clear()
309 Записывает в UsedCount значение 0
311 Объявляет — int N = (int)RefCounts.GetLength();
312 Цикл — for (int i = 0; i < N; ++i)
314   Если (IsValidUnsafe(i))
316     Операция — UsedCount++
318   Иначе
320     Вызывает FreeIndices.Add(i)
```

<a id="sym-1439486"></a>

## UE::Geometry::FRefCountVector::Trim

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 325 · function

```
void UE::Geometry::FRefCountVector::Trim(int maxIndex)
```

AST · строки 325–330

```
327 Вызывает FreeIndices.Clear()
328 Вызывает RefCounts.Resize(maxIndex)
329 Записывает в UsedCount значение maxIndex
```

<a id="sym-1439487"></a>

## UE::Geometry::FRefCountVector::Clear

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 332 · function

```
void UE::Geometry::FRefCountVector::Clear()
```

AST · строки 332–337

```
334 Вызывает FreeIndices.Clear()
335 Вызывает RefCounts.Clear()
336 Записывает в UsedCount значение 0
```

<a id="sym-1439488"></a>

## UE::Geometry::FRefCountVector::InitDense

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 340 · function

```
void UE::Geometry::FRefCountVector::InitDense(int Size,uint16 RefCountValue=1)
```

AST · строки 340–346

```
342 Вызывает FreeIndices.Clear()
343 Вызывает RefCounts.Clear()
344 Вызывает RefCounts.Resize(Size, RefCountValue)
345 Записывает в UsedCount значение Size
```

<a id="sym-1439489"></a>

## UE::Geometry::FRefCountVector::BaseIterator::BaseIterator

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 357 · function

```
UE::Geometry::FRefCountVector::BaseIterator::BaseIterator()
```

AST · строки 357–362

```
359 Записывает в Vector значение nullptr
360 Записывает в Index значение 0
361 Записывает в LastIndex значение 0
```

<a id="sym-1439490"></a>

## UE::Geometry::FRefCountVector::BaseIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 364 · function

```
bool UE::Geometry::FRefCountVector::BaseIterator::operator ==(const BaseIterator & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 364–367

```
366 Возвращает Index == Other.Index
```

<a id="sym-1439491"></a>

## UE::Geometry::FRefCountVector::BaseIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 368 · function

```
bool UE::Geometry::FRefCountVector::BaseIterator::operator !=(const BaseIterator & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 368–371

```
370 Возвращает Index != Other.Index
```

<a id="sym-1439492"></a>

## UE::Geometry::FRefCountVector::BaseIterator::goto_next

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 374 · function

```
void UE::Geometry::FRefCountVector::BaseIterator::goto_next()
```

AST · строки 374–381

```
376 Операция — Index++
377 Цикл с условием — while (Index < LastIndex && Vector->IsValidUnsafe(Index) == false)
379   Операция — Index++
```

<a id="sym-1439493"></a>

## UE::Geometry::FRefCountVector::BaseIterator::BaseIterator

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 383 · function

```
UE::Geometry::FRefCountVector::BaseIterator::BaseIterator(const FRefCountVector * VectorIn,int IndexIn,int LastIn)
```

AST · строки 383–392

```
385 Записывает в Vector значение VectorIn
386 Записывает в Index значение IndexIn
387 Записывает в LastIndex значение LastIn
388 Если (Index != LastIndex && Vector->IsValidUnsafe(Index) == false)
390   Вызывает goto_next()
```

<a id="sym-1439494"></a>

## UE::Geometry::FRefCountVector::IndexIterator::IndexIterator

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 405 · function

```
UE::Geometry::FRefCountVector::IndexIterator::IndexIterator()
```

AST · строки 405–405

```
405 Инициализирует — : BaseIterator()
405 Пустое тело функции.
```

<a id="sym-1439495"></a>

## UE::Geometry::FRefCountVector::IndexIterator::operator *

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 407 · function

```
int UE::Geometry::FRefCountVector::IndexIterator::operator *() const
```

AST · строки 407–410

```
409 Возвращает this->Index
```

<a id="sym-1439496"></a>

## UE::Geometry::FRefCountVector::IndexIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 412 · function

```
IndexIterator & UE::Geometry::FRefCountVector::IndexIterator::operator ++()
```

Границы Ctags · строки 412–416

```
414 Вызывает this->goto_next()
415 Возвращает *this
```

<a id="sym-1439497"></a>

## UE::Geometry::FRefCountVector::IndexIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 417 · function

```
IndexIterator UE::Geometry::FRefCountVector::IndexIterator::operator ++(int)
```

AST · строки 417–422

```
419 Объявляет — IndexIterator copy(*this);
420 Вызывает this->goto_next()
421 Возвращает copy
```

<a id="sym-1439498"></a>

## UE::Geometry::FRefCountVector::IndexIterator::IndexIterator

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 425 · function

```
UE::Geometry::FRefCountVector::IndexIterator::IndexIterator(const FRefCountVector * VectorIn,int Index,int Last)
```

AST · строки 425–426

```
425 Инициализирует — : BaseIterator(VectorIn, Index, Last)
426 Пустое тело функции.
```

<a id="sym-1439499"></a>

## UE::Geometry::FRefCountVector::BeginIndices

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 430 · function

```
IndexIterator UE::Geometry::FRefCountVector::BeginIndices() const
```

AST · строки 430–433

```
432 Возвращает IndexIterator(this, (int)0, (int)RefCounts.GetLength())
```

<a id="sym-1439500"></a>

## UE::Geometry::FRefCountVector::EndIndices

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 435 · function

```
IndexIterator UE::Geometry::FRefCountVector::EndIndices() const
```

AST · строки 435–438

```
437 Возвращает IndexIterator(this, (int)RefCounts.GetLength(), (int)RefCounts.GetLength())
```

<a id="sym-1439501"></a>

## UE::Geometry::FRefCountVector::IndexEnumerable::IndexEnumerable

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 448 · function

```
UE::Geometry::FRefCountVector::IndexEnumerable::IndexEnumerable()
```

Выполняет присваивание Vector из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–448

```
448 Записывает в Vector значение nullptr
```

<a id="sym-1439502"></a>

## UE::Geometry::FRefCountVector::IndexEnumerable::IndexEnumerable

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 449 · function

```
UE::Geometry::FRefCountVector::IndexEnumerable::IndexEnumerable(const FRefCountVector * VectorIn)
```

Выполняет присваивание Vector из VectorIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–449

```
449 Записывает в Vector значение VectorIn
```

<a id="sym-1439503"></a>

## UE::Geometry::FRefCountVector::IndexEnumerable::begin

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 450 · function

```
FRefCountVector::IndexIterator UE::Geometry::FRefCountVector::IndexEnumerable::begin() const
```

Возвращает результат Vector->BeginIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает Vector->BeginIndices()
```

<a id="sym-1439504"></a>

## UE::Geometry::FRefCountVector::IndexEnumerable::end

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 451 · function

```
FRefCountVector::IndexIterator UE::Geometry::FRefCountVector::IndexEnumerable::end() const
```

Возвращает результат Vector->EndIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает Vector->EndIndices()
```

<a id="sym-1439505"></a>

## UE::Geometry::FRefCountVector::Indices

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 458 · function

```
IndexEnumerable UE::Geometry::FRefCountVector::Indices() const
```

Возвращает результат IndexEnumerable с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает IndexEnumerable(this)
```

<a id="sym-1439506"></a>

## UE::Geometry::FRefCountVector::MappedEnumerable::MappedEnumerable

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 474 · function

```
UE::Geometry::FRefCountVector::MappedEnumerable::MappedEnumerable(const IndexEnumerable & enumerable,TFunction<ToType (int)> MapFunc)
```

AST · строки 474–478

```
476 Записывает в this->enumerable значение enumerable
477 Записывает в this->MapFunc значение MapFunc
```

<a id="sym-1439507"></a>

## UE::Geometry::FRefCountVector::MappedEnumerable::begin

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 480 · function

```
MappedIterator<int,ToType,IndexIterator> UE::Geometry::FRefCountVector::MappedEnumerable::begin()
```

AST · строки 480–483

```
482 Возвращает MappedIterator<int, ToType, IndexIterator>(enumerable.begin(), MapFunc)
```

<a id="sym-1439508"></a>

## UE::Geometry::FRefCountVector::MappedEnumerable::end

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 485 · function

```
MappedIterator<int,ToType,IndexIterator> UE::Geometry::FRefCountVector::MappedEnumerable::end()
```

AST · строки 485–488

```
487 Возвращает MappedIterator<int, ToType, IndexIterator>(enumerable.end(), MapFunc)
```

<a id="sym-1439509"></a>

## UE::Geometry::FRefCountVector::MappedIndices

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 497 · function

```
MappedEnumerable<ToType> UE::Geometry::FRefCountVector::MappedIndices(TFunction<ToType (int)> MapFunc) const
```

AST · строки 497–500

```
499 Возвращает MappedEnumerable<ToType>(Indices(), MapFunc)
```

<a id="sym-1439510"></a>

## UE::Geometry::FRefCountVector::FilteredEnumerable::FilteredEnumerable

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 510 · function

```
UE::Geometry::FRefCountVector::FilteredEnumerable::FilteredEnumerable(const IndexEnumerable & enumerable,TFunction<bool (int)> FilterFuncIn)
```

AST · строки 510–514

```
512 Записывает в this->enumerable значение enumerable
513 Записывает в this->FilterFunc значение FilterFuncIn
```

<a id="sym-1439511"></a>

## UE::Geometry::FRefCountVector::FilteredEnumerable::begin

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 516 · function

```
FilteredIterator<int,IndexIterator> UE::Geometry::FRefCountVector::FilteredEnumerable::begin()
```

AST · строки 516–519

```
518 Возвращает FilteredIterator<int, IndexIterator>(enumerable.begin(), enumerable.end(), FilterFunc)
```

<a id="sym-1439512"></a>

## UE::Geometry::FRefCountVector::FilteredEnumerable::end

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 521 · function

```
FilteredIterator<int,IndexIterator> UE::Geometry::FRefCountVector::FilteredEnumerable::end()
```

AST · строки 521–524

```
523 Возвращает FilteredIterator<int, IndexIterator>(enumerable.end(), enumerable.end(), FilterFunc)
```

<a id="sym-1439513"></a>

## UE::Geometry::FRefCountVector::FilteredIndices

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 527 · function

```
FilteredEnumerable UE::Geometry::FRefCountVector::FilteredIndices(TFunction<bool (int)> FilterFunc) const
```

AST · строки 527–530

```
529 Возвращает FilteredEnumerable(Indices(), FilterFunc)
```

<a id="sym-1439514"></a>

## UE::Geometry::FRefCountVector::UsageStats

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 532 · function

```
FString UE::Geometry::FRefCountVector::UsageStats() const
```

AST · строки 532–536

```
534 Возвращает FString::Printf(TEXT("RefCountSize %zu  FreeSize %zu  FreeMem %zukb"), RefCounts.GetLength(), FreeIndices.GetLength(), (FreeIndices.GetByteCount() / 1024))
```

<a id="sym-1439515"></a>

## UE::Geometry::FRefCountVector::GetByteCount

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 538 · function

```
SIZE_T UE::Geometry::FRefCountVector::GetByteCount() const
```

AST · строки 538–541

```
540 Возвращает RefCounts.GetByteCount() + FreeIndices.GetByteCount()
```

<a id="sym-1439516"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 550 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,FRefCountVector & Vec)
```

Границы Ctags · строки 550–554

```
552 Вызывает Vec.Serialize(Ar, false, false)
553 Возвращает Ar
```

<a id="sym-1439517"></a>

## UE::Geometry::FRefCountVector::Serialize

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 562 · function

```
void UE::Geometry::FRefCountVector::Serialize(FArchive & Ar,bool bCompactData,bool bUseCompression)
```

AST · строки 562–628

```
564 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
565 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::DynamicMeshCompactedSerialization)
567   Операция — Ar << RefCounts
568   Операция — Ar << FreeIndices
569   Операция — Ar << UsedCount
571 Иначе
574   Операция — Ar << bCompactData
575   Операция — Ar << bUseCompression
579   Операция — Ar << UsedCount
582   Если (bUseCompression)
584     Вызывает RefCounts.Serialize<true, true>(Ar)
586   Иначе
588     Вызывает RefCounts.Serialize<true, false>(Ar)
591   Если (UsedCount == RefCounts.Num())
595     Если (Ar.IsLoading() && !FreeIndices.IsEmpty())
597       Вызывает FreeIndices.Clear()
600   Иначе
604     Если (bCompactData || bUseCompression)
606       Если (Ar.IsLoading())
609         Объявляет — const size_t NumFree = RefCounts.Num() - UsedCount;
610         Вызывает FreeIndices.Resize(NumFree)
611         Объявляет — size_t Index = 0;
612         Цикл — for (size_t i = 0, Num = RefCounts.Num(); (i < Num) & (Index < NumFree); ++i)
614           Если (RefCounts[i] == INVALID_REF_COUNT)
616             Записывает в FreeIndices[Index++] значение i
619         Вызывает ensure(Index == NumFree)
622     Иначе
624       Вызывает FreeIndices.Serialize<true, false>(Ar)
```

<a id="sym-1439518"></a>

## UE::Geometry::operator ==

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 630 · function

```
bool UE::Geometry::operator ==(const FRefCountVector & Lhs,const FRefCountVector & Rhs)
```

AST · строки 630–652

```
632 Если (Lhs.GetCount() != Rhs.GetCount())
634   Возвращает false
637 Объявляет — const size_t Num = FMath::Max(Lhs.GetMaxIndex(), Rhs.GetMaxIndex());
638 Цикл — for (size_t Idx = 0; Idx < Num; ++Idx)
640   Объявляет — const bool LhsIsValid = Lhs.IsValid(Idx);
641   Если (LhsIsValid != Rhs.IsValid(Idx))
643     Возвращает false
645   Если (LhsIsValid && Lhs.GetRefCount(Idx) != Rhs.GetRefCount(Idx))
647     Возвращает false
651 Возвращает true
```

<a id="sym-1439519"></a>

## UE::Geometry::operator !=

Source/Runtime/GeometryCore/Public/Util/RefCountVector.h, строка 654 · function

```
bool UE::Geometry::operator !=(const FRefCountVector & Lhs,const FRefCountVector & Rhs)
```

AST · строки 654–657

```
656 Возвращает !(Lhs == Rhs)
```

<a id="sym-1439520"></a>

## RevolveUtil::GenerateSweepCurve

Source/Runtime/GeometryCore/Public/Util/RevolveUtil.h, строка 30 · prototype

```
void RevolveUtil::GenerateSweepCurve(const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,double DegreesOffset,double DegreesPerStep,double DownAxisOffset,int TotalNumFrames,TArray<FFrame3d> & SweepCurveOut)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434046)

<a id="sym-1439521"></a>

## RevolveUtil::WeldPointsOnAxis

Source/Runtime/GeometryCore/Public/Util/RevolveUtil.h, строка 41 · prototype

```
void RevolveUtil::WeldPointsOnAxis(TArray<FVector3d> & ProfileCurve,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,double Tolerance,TSet<int32> & ProfileVerticesToWeldOut)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434047)

<a id="sym-1439522"></a>

## RevolveUtil::ProfileIsCCWRelativeRevolve

Source/Runtime/GeometryCore/Public/Util/RevolveUtil.h, строка 56 · prototype

```
bool RevolveUtil::ProfileIsCCWRelativeRevolve(TArray<FVector3d> & ProfileCurve,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection,bool bProfileCurveIsClosed)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434048)

<a id="sym-1439523"></a>

## RevolveUtil::MakeProfileCurveMidpointOfFirstStep

Source/Runtime/GeometryCore/Public/Util/RevolveUtil.h, строка 64 · prototype

```
void RevolveUtil::MakeProfileCurveMidpointOfFirstStep(TArray<FVector3d> & ProfileCurve,double DegreesPerStep,const FVector3d & RevolutionAxisOrigin,const FVector3d & RevolutionAxisDirection)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434049)

<a id="sym-1439524"></a>

## UE::Geometry::FSizedDisjointSet::FSizedDisjointSet

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 15 · prototype

```
UE::Geometry::FSizedDisjointSet::FSizedDisjointSet()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439525"></a>

## UE::Geometry::FSizedDisjointSet::FSizedDisjointSet

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 16 · function

```
UE::Geometry::FSizedDisjointSet::FSizedDisjointSet(int32 NumIDs)
```

Передаёт управление Init с аргументами NumIDs. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Init(NumIDs)
```

<a id="sym-1439526"></a>

## UE::Geometry::FSizedDisjointSet::Init

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 21 · function

```
void UE::Geometry::FSizedDisjointSet::Init(int32 NumIDs)
```

AST · строки 21–30

```
23 Вызывает Parents.SetNumUninitialized(NumIDs)
24 Вызывает Sizes.SetNumUninitialized(NumIDs)
25 Цикл — for (int32 Idx = 0; Idx < NumIDs; Idx++)
27   Записывает в Parents[Idx] значение Idx
28   Записывает в Sizes[Idx] значение 1
```

<a id="sym-1439527"></a>

## UE::Geometry::FSizedDisjointSet::Init

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 34 · function

```
void UE::Geometry::FSizedDisjointSet::Init(int32 NumIDs,IsElementFunction IsElement)
```

AST · строки 34–51

```
36 Вызывает Parents.SetNumUninitialized(NumIDs)
37 Вызывает Sizes.SetNumUninitialized(NumIDs)
38 Цикл — for (int32 Idx = 0; Idx < NumIDs; Idx++)
40   Если (IsElement(Idx))
42     Записывает в Parents[Idx] значение Idx
43     Записывает в Sizes[Idx] значение 1
45   Иначе
47     Записывает в Parents[Idx] значение -1
48     Записывает в Sizes[Idx] значение 0
```

<a id="sym-1439528"></a>

## UE::Geometry::FSizedDisjointSet::Union

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 54 · function

```
int32 UE::Geometry::FSizedDisjointSet::Union(int32 A,int32 B)
```

AST · строки 54–69

```
56 Объявляет — int32 ParentA = Find(A);
57 Объявляет — int32 ParentB = Find(B);
58 Если (ParentA == ParentB)
60   Возвращает ParentB
62 Если (Sizes[ParentA] > Sizes[ParentB])
64   Вызывает Swap(ParentA, ParentB)
66 Записывает в Parents[ParentA] значение ParentB
67 Обновляет Sizes[ParentB] операцией += с Sizes[ParentA]
68 Возвращает ParentB
```

<a id="sym-1439529"></a>

## UE::Geometry::FSizedDisjointSet::Find

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 74 · function

```
int32 UE::Geometry::FSizedDisjointSet::Find(int32 Idx)
```

AST · строки 74–85

```
76 Объявляет — int32 Parent = Idx;
78 Цикл с условием — while (Parents[Parent] != Parent)
80   Записывает в Parents[Parent] значение Parents[Parents[Parent]]
81   Записывает в Parent значение Parents[Parent]
84 Возвращает Parent
```

<a id="sym-1439530"></a>

## UE::Geometry::FSizedDisjointSet::FindWithoutCollapse

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 90 · function

```
int32 UE::Geometry::FSizedDisjointSet::FindWithoutCollapse(int32 Idx) const
```

AST · строки 90–100

```
92 Объявляет — int32 Parent = Idx;
94 Цикл с условием — while (Parents[Parent] != Parent)
96   Записывает в Parent значение Parents[Parent]
99 Возвращает Parent
```

<a id="sym-1439531"></a>

## UE::Geometry::FSizedDisjointSet::GetSize

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 102 · function

```
int32 UE::Geometry::FSizedDisjointSet::GetSize(int32 Idx) const
```

AST · строки 102–106

```
104 Объявляет — int32 Parent = FindWithoutCollapse(Idx);
105 Возвращает Sizes[Parent]
```

<a id="sym-1439532"></a>

## UE::Geometry::FSizedDisjointSet::CompactedGroupIndexToGroupID

Source/Runtime/GeometryCore/Public/Util/SizedDisjointSet.h, строка 116 · function

```
int32 UE::Geometry::FSizedDisjointSet::CompactedGroupIndexToGroupID(TArray<int32> * CompactIdxToGroupID,TArray<int32> * GroupIDToCompactIdx,int32 MinGroupSize=1) const
```

AST · строки 116–160

```
118 Записывает в MinGroupSize значение FMath::Max(1, MinGroupSize)
120 Объявляет — int32 NumIDs = Sizes.Num();
121 Если (CompactIdxToGroupID)
123   Вызывает CompactIdxToGroupID->Reset()
125 Если (GroupIDToCompactIdx)
127   Вызывает GroupIDToCompactIdx->Init(-1, NumIDs)
129 Объявляет — int32 NumGroups = 0;
130 Цикл — for (int32 ID = 0; ID < NumIDs; ++ID)
132   Если (Parents[ID] == INDEX_NONE)
134     Переходит к следующей итерации — continue;
137   Объявляет — int32 Parent = FindWithoutCollapse(ID);
138   Если (Parent != ID)
140     Переходит к следующей итерации — continue;
143   Если (Sizes[Parent] < MinGroupSize)
145     Переходит к следующей итерации — continue;
149   Если (CompactIdxToGroupID)
151     Вызывает CompactIdxToGroupID->Add(Parent)
153   Если (GroupIDToCompactIdx)
155     Записывает в (*GroupIDToCompactIdx)[ID] значение NumGroups
157   Операция — NumGroups++
159 Возвращает NumGroups
```

<a id="sym-1439533"></a>

## UE::Geometry::FSmallListSet::Size

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 75 · function

```
size_t UE::Geometry::FSmallListSet::Size() const
```

Возвращает результат ListHeads.GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ListHeads.GetLength()
```

<a id="sym-1439534"></a>

## UE::Geometry::FSmallListSet::Resize

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 83 · prototype

```
void UE::Geometry::FSmallListSet::Resize(int32 NewSize)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434050)

Комментарий исходника

```
set new number of lists
```

<a id="sym-1439535"></a>

## UE::Geometry::FSmallListSet::ResizeAndAllocateBlocks

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 89 · prototype

```
void UE::Geometry::FSmallListSet::ResizeAndAllocateBlocks(int32 NewSize)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434051)

Комментарий исходника

```
resize to a new number of lists and pre-allocate an initial empty block for each list.
```

<a id="sym-1439536"></a>

## UE::Geometry::FSmallListSet::Reset

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 94 · function

```
void UE::Geometry::FSmallListSet::Reset()
```

AST · строки 94–102

```
96 Вызывает ListHeads.Clear()
97 Вызывает ListBlocks.Clear()
98 Вызывает FreeBlocks.Clear()
99 Записывает в AllocatedCount значение 0
100 Вызывает LinkedListElements.Clear()
101 Записывает в FreeHeadIndex значение NullValue
```

<a id="sym-1439537"></a>

## UE::Geometry::FSmallListSet::Compact

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 107 · prototype

```
void UE::Geometry::FSmallListSet::Compact(int32 MaxListIndex)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434053)

Комментарий исходника

```
Clearing any lists at or after MaxListIndex and compact the ListBlocks and LinkedListElements so there are no free blocks or free linked list elements
```

<a id="sym-1439538"></a>

## UE::Geometry::FSmallListSet::IsAllocated

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 113 · function

```
bool UE::Geometry::FSmallListSet::IsAllocated(int32 ListIndex) const
```

AST · строки 113–116

```
115 Возвращает (ListIndex >= 0 && ListIndex < (int32)ListHeads.GetLength() && ListHeads[ListIndex] != NullValue)
```

<a id="sym-1439539"></a>

## UE::Geometry::FSmallListSet::AllocateAt

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 121 · prototype

```
void UE::Geometry::FSmallListSet::AllocateAt(int32 ListIndex)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434052)

Комментарий исходника

```
Create a list at the given ListIndex
```

<a id="sym-1439540"></a>

## UE::Geometry::FSmallListSet::Insert

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 127 · prototype

```
void UE::Geometry::FSmallListSet::Insert(int32 ListIndex,int32 Value)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434055)

Комментарий исходника

```
Insert Value into list at ListIndex
```

<a id="sym-1439541"></a>

## UE::Geometry::FSmallListSet::Remove

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 135 · prototype

```
bool UE::Geometry::FSmallListSet::Remove(int32 ListIndex,int32 Value)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434056)

Комментарий исходника

```
remove Value from the list at ListIndex
@return false if Value was not in this list
```

<a id="sym-1439542"></a>

## UE::Geometry::FSmallListSet::Move

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 142 · prototype

```
void UE::Geometry::FSmallListSet::Move(int32 FromIndex,int32 ToIndex)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434057)

Комментарий исходника

```
Move list at FromIndex to ToIndex
```

<a id="sym-1439543"></a>

## UE::Geometry::FSmallListSet::Clear

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 149 · prototype

```
void UE::Geometry::FSmallListSet::Clear(int32 ListIndex)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434058)

Комментарий исходника

```
Remove all elements from the list at ListIndex
```

<a id="sym-1439544"></a>

## UE::Geometry::FSmallListSet::GetCount

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 155 · function

```
int32 UE::Geometry::FSmallListSet::GetCount(int32 ListIndex) const
```

AST · строки 155–160

```
157 Вызывает checkSlow(ListIndex >= 0)
158 Объявляет — int32 block_ptr = ListHeads[ListIndex];
159 Возвращает (block_ptr == NullValue) ? 0 : ListBlocks[block_ptr]
```

<a id="sym-1439545"></a>

## UE::Geometry::FSmallListSet::First

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 167 · function

```
int32 UE::Geometry::FSmallListSet::First(int32 ListIndex) const
```

AST · строки 167–172

```
169 Вызывает checkSlow(ListIndex >= 0)
170 Объявляет — int32 block_ptr = ListHeads[ListIndex];
171 Возвращает ListBlocks[block_ptr + 1]
```

<a id="sym-1439546"></a>

## UE::Geometry::FSmallListSet::Contains

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 179 · prototype

```
bool UE::Geometry::FSmallListSet::Contains(int32 ListIndex,int32 Value) const
```

[Разбор связанной реализации](symbols-1435.md#sym-1434059)

Комментарий исходника

```
Search for the given Value in list at ListIndex
@return true if found
```

<a id="sym-1439547"></a>

## UE::Geometry::FSmallListSet::Find

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 187 · function

```
int32 UE::Geometry::FSmallListSet::Find(int32 ListIndex,const IntToBoolFunc & PredicateFunc,int32 InvalidValue=-1) const
```

AST · строки 187–230

```
189 Объявляет — int32 block_ptr = ListHeads[ListIndex];
190 Если (block_ptr != NullValue)
192   Объявляет — int32 N = ListBlocks[block_ptr];
193   Если (N < BLOCKSIZE)
195     Объявляет — int32 iEnd = block_ptr + N;
196     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
198       Объявляет — int32 Value = ListBlocks[i];
199       Если (PredicateFunc(Value))
201         Возвращает Value
205   Иначе
208     Объявляет — int32 iEnd = block_ptr + BLOCKSIZE;
209     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
211       Объявляет — int32 Value = ListBlocks[i];
212       Если (PredicateFunc(Value))
214         Возвращает Value
217     Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
218     Цикл с условием — while (cur_ptr != NullValue)
220       Объявляет — int32 Value = LinkedListElements[cur_ptr];
221       Если (PredicateFunc(Value))
223         Возвращает Value
225       Записывает в cur_ptr значение LinkedListElements[cur_ptr + 1]
229 Возвращает InvalidValue
```

<a id="sym-1439548"></a>

## UE::Geometry::FSmallListSet::Replace

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 239 · function

```
bool UE::Geometry::FSmallListSet::Replace(int32 ListIndex,const IntToBoolFunc & PredicateFunc,int32 NewValue)
```

AST · строки 239–285

```
241 Объявляет — int32 block_ptr = ListHeads[ListIndex];
242 Если (block_ptr != NullValue)
244   Объявляет — int32 N = ListBlocks[block_ptr];
245   Если (N < BLOCKSIZE)
247     Объявляет — int32 iEnd = block_ptr + N;
248     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
250       Объявляет — int32 Value = ListBlocks[i];
251       Если (PredicateFunc(Value))
253         Записывает в ListBlocks[i] значение NewValue
254         Возвращает true
258   Иначе
261     Объявляет — int32 iEnd = block_ptr + BLOCKSIZE;
262     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
264       Объявляет — int32 Value = ListBlocks[i];
265       Если (PredicateFunc(Value))
267         Записывает в ListBlocks[i] значение NewValue
268         Возвращает true
271     Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
272     Цикл с условием — while (cur_ptr != NullValue)
274       Объявляет — int32 Value = LinkedListElements[cur_ptr];
275       Если (PredicateFunc(Value))
277         Записывает в LinkedListElements[cur_ptr] значение NewValue
278         Возвращает true
280       Записывает в cur_ptr значение LinkedListElements[cur_ptr + 1]
284 Возвращает false
```

<a id="sym-1439549"></a>

## UE::Geometry::FSmallListSet::Enumerate

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 293 · function

```
void UE::Geometry::FSmallListSet::Enumerate(int32 ListIndex,const IntToVoidFunc & ApplyFunc) const
```

AST · строки 293–323

```
295 Объявляет — int32 block_ptr = ListHeads[ListIndex];
296 Если (block_ptr != NullValue)
298   Объявляет — int32 N = ListBlocks[block_ptr];
299   Если (N < BLOCKSIZE)
301     Объявляет — int32 iEnd = block_ptr + N;
302     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
304       Вызывает ApplyFunc(ListBlocks[i])
307   Иначе
310     Объявляет — int32 iEnd = block_ptr + BLOCKSIZE;
311     Цикл — for (int32 i = block_ptr + 1; i <= iEnd; ++i)
313       Вызывает ApplyFunc(ListBlocks[i])
315     Объявляет — int32 cur_ptr = ListBlocks[block_ptr + BLOCK_LIST_OFFSET];
316     Цикл с условием — while (cur_ptr != NullValue)
318       Вызывает ApplyFunc(LinkedListElements[cur_ptr])
319       Записывает в cur_ptr значение LinkedListElements[cur_ptr + 1]
```

<a id="sym-1439550"></a>

## UE::Geometry::FSmallListSet::AppendWithElementOffset

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 331 · prototype

```
void UE::Geometry::FSmallListSet::AppendWithElementOffset(const FSmallListSet & Other,int32 ElementOffset)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434054)

Комментарий исходника

```
Append all elements from another small list set, with ElementOffset added to all such appended elements
Note: Also directly appends free blocks / free lists; does no compacting
@param Other the list to append
@param ElementOffset amount to shift all appended elements
```

<a id="sym-1439551"></a>

## UE::Geometry::FSmallListSet::EnumerateEarlyOut

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 337 · prototype

```
bool UE::Geometry::FSmallListSet::EnumerateEarlyOut(int32 ListIndex,TFunctionRef<bool (int32)> ApplyFunc) const
```

[Разбор связанной реализации](symbols-1435.md#sym-1434060)

Комментарий исходника

```
Call ApplyFunc on each element of the list at ListIndex, until ApplyFunc returns false
@return true if all elements were processed and ApplyFunc never returned false
```

<a id="sym-1439552"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 346 · function

```
FArchive & UE::Geometry::operator <<(FArchive & Ar,FSmallListSet & Set)
```

Границы Ctags · строки 346–350

```
348 Вызывает Set.Serialize(Ar, false, false)
349 Возвращает Ar
```

<a id="sym-1439553"></a>

## UE::Geometry::FSmallListSet::Serialize

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 358 · prototype

```
void UE::Geometry::FSmallListSet::Serialize(FArchive & Ar,bool bCompactData,bool bUseCompression)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434063)

Комментарий исходника

```
Serialize FSmallListSet to an archive.
@param Ar Archive to serialize with
@param bCompactData Only serialize unique data and/or recompute redundant data when loading.
@param bUseCompression Use compression to serialize data; the resulting size will likely be smaller but serialization will take significantly longer.
```

<a id="sym-1439554"></a>

## UE::Geometry::operator ==

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 360 · function

```
bool UE::Geometry::operator ==(const FSmallListSet & Lhs,const FSmallListSet & Rhs)
```

AST · строки 360–394

```
362 Если (Lhs.Size() != Rhs.Size())
364   Возвращает false
367 Цикл — for (int32 ListIndex = 0, ListNum = Lhs.Size(); ListIndex < ListNum; ++ListIndex)
369   Если (Lhs.GetCount(ListIndex) != Rhs.GetCount(ListIndex))
371     Возвращает false
374   Объявляет — ValueIterator ItLhs = Lhs.BeginValues(ListIndex);
375   Объявляет — ValueIterator ItRhs = Rhs.BeginValues(ListIndex);
376   Объявляет — const ValueIterator ItLhsEnd = Lhs.EndValues(ListIndex);
377   Объявляет — const ValueIterator ItRhsEnd = Rhs.EndValues(ListIndex);
378   Цикл с условием — while (ItLhs != ItLhsEnd && ItRhs != ItRhsEnd)
380     Если (*ItLhs != *ItRhs)
382       Возвращает false
384     Операция — ++ItLhs
385     Операция — ++ItRhs
387   Если (ItLhs != ItLhsEnd || ItRhs != ItRhsEnd)
389     Возвращает false
393 Возвращает true
```

<a id="sym-1439555"></a>

## UE::Geometry::operator !=

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 396 · function

```
bool UE::Geometry::operator !=(const FSmallListSet & Lhs,const FSmallListSet & Rhs)
```

AST · строки 396–399

```
398 Возвращает !(Lhs == Rhs)
```

<a id="sym-1439556"></a>

## UE::Geometry::FSmallListSet::BaseValueIterator::BaseValueIterator

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 415 · function

```
UE::Geometry::FSmallListSet::BaseValueIterator::BaseValueIterator()
```

AST · строки 415–419

```
417 Записывает в ListSet значение nullptr
418 Записывает в ListIndex значение 0
```

<a id="sym-1439557"></a>

## UE::Geometry::FSmallListSet::BaseValueIterator::operator ==

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 421 · function

```
bool UE::Geometry::FSmallListSet::BaseValueIterator::operator ==(const BaseValueIterator & Other) const
```

AST · строки 421–424

```
423 Возвращает ListSet == Other.ListSet && ListIndex == Other.ListIndex
```

<a id="sym-1439558"></a>

## UE::Geometry::FSmallListSet::BaseValueIterator::operator !=

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 425 · function

```
bool UE::Geometry::FSmallListSet::BaseValueIterator::operator !=(const BaseValueIterator & Other) const
```

AST · строки 425–428

```
427 Возвращает ListSet != Other.ListSet || ListIndex != Other.ListIndex || iCur != Other.iCur || cur_ptr != Other.cur_ptr
```

<a id="sym-1439559"></a>

## UE::Geometry::FSmallListSet::BaseValueIterator::GotoNext

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 431 · function

```
void UE::Geometry::FSmallListSet::BaseValueIterator::GotoNext()
```

AST · строки 431–439

```
433 Если (N == 0)
435   Вызывает SetToEnd()
436   Завершает вызов без значения
438 Вызывает GotoNextOverflow()
```

<a id="sym-1439560"></a>

## UE::Geometry::FSmallListSet::BaseValueIterator::GotoNextOverflow

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 441 · function

```
void UE::Geometry::FSmallListSet::BaseValueIterator::GotoNextOverflow()
```

AST · строки 441–457

```
443 Если (iCur <= iEnd)
445   Записывает в cur_value значение ListSet->ListBlocks[iCur]
446   Операция — iCur++
448 Иначе
448   Если (cur_ptr != NullValue)
450     Записывает в cur_value значение ListSet->LinkedListElements[cur_ptr]
451     Записывает в cur_ptr значение ListSet->LinkedListElements[cur_ptr + 1]
453   Иначе
455     Вызывает SetToEnd()
```

<a id="sym-1439561"></a>

## UE::Geometry::FSmallListSet::BaseValueIterator::BaseValueIterator

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 459 · function

```
UE::Geometry::FSmallListSet::BaseValueIterator::BaseValueIterator(const FSmallListSet * ListSetIn,int32 ListIndex,bool is_end)
```

AST · строки 459–486

```
464 Записывает в this->ListSet значение ListSetIn
465 Записывает в this->ListIndex значение ListIndex
466 Если (is_end)
468   Вызывает SetToEnd()
470 Иначе
472   Записывает в block_ptr значение ListSet->ListHeads[ListIndex]
473   Если (block_ptr != ListSet->NullValue)
475     Записывает в N значение ListSet->ListBlocks[block_ptr]
476     Записывает в iEnd значение (N < BLOCKSIZE) ? (block_ptr + N) : (block_ptr + BLOCKSIZE)
477     Записывает в iCur значение block_ptr + 1
478     Записывает в cur_ptr значение (N < BLOCKSIZE) ? NullValue : ListSet->ListBlocks[block_ptr + BLOCK_LIST_OFFSET]
479     Вызывает GotoNext()
481   Иначе
483     Вызывает SetToEnd()
```

<a id="sym-1439562"></a>

## UE::Geometry::FSmallListSet::BaseValueIterator::SetToEnd

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 488 · function

```
void UE::Geometry::FSmallListSet::BaseValueIterator::SetToEnd()
```

AST · строки 488–494

```
490 Записывает в block_ptr значение ListSet->NullValue
491 Записывает в N значение 0
492 Записывает в iCur значение -1
493 Записывает в cur_ptr значение -1
```

<a id="sym-1439563"></a>

## UE::Geometry::FSmallListSet::ValueIterator::ValueIterator

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 514 · function

```
UE::Geometry::FSmallListSet::ValueIterator::ValueIterator()
```

AST · строки 514–514

```
514 Инициализирует — : BaseValueIterator()
514 Пустое тело функции.
```

<a id="sym-1439564"></a>

## UE::Geometry::FSmallListSet::ValueIterator::operator *

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 516 · function

```
int32 UE::Geometry::FSmallListSet::ValueIterator::operator *() const
```

AST · строки 516–519

```
518 Возвращает cur_value
```

<a id="sym-1439565"></a>

## UE::Geometry::FSmallListSet::ValueIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 521 · function

```
const ValueIterator & UE::Geometry::FSmallListSet::ValueIterator::operator ++()
```

Границы Ctags · строки 521–525

```
523 Вызывает this->GotoNext()
524 Возвращает *this
```

<a id="sym-1439566"></a>

## UE::Geometry::FSmallListSet::ValueIterator::ValueIterator

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 528 · function

```
UE::Geometry::FSmallListSet::ValueIterator::ValueIterator(const FSmallListSet * ListSetIn,int32 ListIndex,bool is_end)
```

AST · строки 528–529

```
529 Инициализирует — : BaseValueIterator(ListSetIn, ListIndex, is_end)
529 Пустое тело функции.
```

<a id="sym-1439567"></a>

## UE::Geometry::FSmallListSet::BeginValues

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 537 · function

```
ValueIterator UE::Geometry::FSmallListSet::BeginValues(int32 ListIndex) const
```

Возвращает результат ValueIterator с аргументами this, ListIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает ValueIterator(this, ListIndex, false)
```

<a id="sym-1439568"></a>

## UE::Geometry::FSmallListSet::EndValues

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 545 · function

```
ValueIterator UE::Geometry::FSmallListSet::EndValues(int32 ListIndex) const
```

Возвращает результат ValueIterator с аргументами this, ListIndex, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает ValueIterator(this, ListIndex, true)
```

<a id="sym-1439569"></a>

## UE::Geometry::FSmallListSet::ValueEnumerable::ValueEnumerable

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 558 · function

```
UE::Geometry::FSmallListSet::ValueEnumerable::ValueEnumerable()
```

AST · строки 558–558

```
558 Пустое тело функции.
```

<a id="sym-1439570"></a>

## UE::Geometry::FSmallListSet::ValueEnumerable::ValueEnumerable

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 559 · function

```
UE::Geometry::FSmallListSet::ValueEnumerable::ValueEnumerable(const FSmallListSet * ListSetIn,int32 ListIndex)
```

AST · строки 559–563

```
561 Записывает в this->ListSet значение ListSetIn
562 Записывает в this->ListIndex значение ListIndex
```

<a id="sym-1439571"></a>

## UE::Geometry::FSmallListSet::ValueEnumerable::begin

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 564 · function

```
FSmallListSet::ValueIterator UE::Geometry::FSmallListSet::ValueEnumerable::begin() const
```

Возвращает результат ListSet->BeginValues с аргументами ListIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–564

```
564 Возвращает ListSet->BeginValues(ListIndex)
```

<a id="sym-1439572"></a>

## UE::Geometry::FSmallListSet::ValueEnumerable::end

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 565 · function

```
FSmallListSet::ValueIterator UE::Geometry::FSmallListSet::ValueEnumerable::end() const
```

Возвращает результат ListSet->EndValues с аргументами ListIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–565

```
565 Возвращает ListSet->EndValues(ListIndex)
```

<a id="sym-1439573"></a>

## UE::Geometry::FSmallListSet::Values

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 571 · function

```
ValueEnumerable UE::Geometry::FSmallListSet::Values(int32 ListIndex) const
```

Возвращает результат ValueEnumerable с аргументами this, ListIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает ValueEnumerable(this, ListIndex)
```

<a id="sym-1439574"></a>

## UE::Geometry::FSmallListSet::MappedValueIterator::MappedValueIterator

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 594 · function

```
UE::Geometry::FSmallListSet::MappedValueIterator::MappedValueIterator()
```

AST · строки 594–597

```
594 Инициализирует — : BaseValueIterator()
596 Записывает в MapFunc значение [](int32 value) { return value; }
```

<a id="sym-1439575"></a>

## UE::Geometry::FSmallListSet::MappedValueIterator::MappedValueIterator::__anon8fe62f2e0102

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 596 · function

```
UE::Geometry::FSmallListSet::MappedValueIterator::MappedValueIterator::__anon8fe62f2e0102(int32 value)
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — []
596 Возвращает value
```

<a id="sym-1439576"></a>

## UE::Geometry::FSmallListSet::MappedValueIterator::operator *

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 599 · function

```
int32 UE::Geometry::FSmallListSet::MappedValueIterator::operator *() const
```

Возвращает результат MapFunc с аргументами cur_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает MapFunc(cur_value)
```

<a id="sym-1439577"></a>

## UE::Geometry::FSmallListSet::MappedValueIterator::operator ++

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 604 · function

```
const MappedValueIterator & UE::Geometry::FSmallListSet::MappedValueIterator::operator ++()
```

Границы Ctags · строки 604–608

```
606 Вызывает this->GotoNext()
607 Возвращает *this
```

<a id="sym-1439578"></a>

## UE::Geometry::FSmallListSet::MappedValueIterator::MappedValueIterator

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 611 · function

```
UE::Geometry::FSmallListSet::MappedValueIterator::MappedValueIterator(const FSmallListSet * ListSetIn,int32 ListIndex,bool is_end,TFunction<int32 (int32)> MapFuncIn)
```

AST · строки 611–615

```
612 Инициализирует — : BaseValueIterator(ListSetIn, ListIndex, is_end)
614 Записывает в MapFunc значение MapFuncIn
```

<a id="sym-1439579"></a>

## UE::Geometry::FSmallListSet::BeginMappedValues

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 624 · function

```
MappedValueIterator UE::Geometry::FSmallListSet::BeginMappedValues(int32 ListIndex,const TFunction<int32 (int32)> & MapFunc) const
```

Возвращает результат MappedValueIterator с аргументами this, ListIndex, false, MapFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает MappedValueIterator(this, ListIndex, false, MapFunc)
```

<a id="sym-1439580"></a>

## UE::Geometry::FSmallListSet::EndMappedValues

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 632 · function

```
MappedValueIterator UE::Geometry::FSmallListSet::EndMappedValues(int32 ListIndex,const TFunction<int32 (int32)> & MapFunc) const
```

Возвращает результат MappedValueIterator с аргументами this, ListIndex, true, MapFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает MappedValueIterator(this, ListIndex, true, MapFunc)
```

<a id="sym-1439581"></a>

## UE::Geometry::FSmallListSet::MappedValueEnumerable::MappedValueEnumerable

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 646 · function

```
UE::Geometry::FSmallListSet::MappedValueEnumerable::MappedValueEnumerable()
```

AST · строки 646–646

```
646 Пустое тело функции.
```

<a id="sym-1439582"></a>

## UE::Geometry::FSmallListSet::MappedValueEnumerable::MappedValueEnumerable

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 647 · function

```
UE::Geometry::FSmallListSet::MappedValueEnumerable::MappedValueEnumerable(const FSmallListSet * ListSetIn,int32 ListIndex,TFunction<int32 (int32)> MapFunc)
```

AST · строки 647–652

```
649 Записывает в this->ListSet значение ListSetIn
650 Записывает в this->ListIndex значение ListIndex
651 Записывает в this->MapFunc значение MoveTemp(MapFunc)
```

<a id="sym-1439583"></a>

## UE::Geometry::FSmallListSet::MappedValueEnumerable::begin

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 653 · function

```
FSmallListSet::MappedValueIterator UE::Geometry::FSmallListSet::MappedValueEnumerable::begin() const
```

Возвращает результат ListSet->BeginMappedValues с аргументами ListIndex, MapFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает ListSet->BeginMappedValues(ListIndex, MapFunc)
```

<a id="sym-1439584"></a>

## UE::Geometry::FSmallListSet::MappedValueEnumerable::end

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 654 · function

```
FSmallListSet::MappedValueIterator UE::Geometry::FSmallListSet::MappedValueEnumerable::end() const
```

Возвращает результат ListSet->EndMappedValues с аргументами ListIndex, MapFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–654

```
654 Возвращает ListSet->EndMappedValues(ListIndex, MapFunc)
```

<a id="sym-1439585"></a>

## UE::Geometry::FSmallListSet::MappedValues

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 660 · function

```
MappedValueEnumerable UE::Geometry::FSmallListSet::MappedValues(int32 ListIndex,TFunction<int32 (int32)> MapFunc) const
```

Возвращает результат MappedValueEnumerable с аргументами this, ListIndex, MapFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–663

```
662 Возвращает MappedValueEnumerable(this, ListIndex, MapFunc)
```

<a id="sym-1439586"></a>

## UE::Geometry::FSmallListSet::AllocateBlock

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 675 · prototype

```
int32 UE::Geometry::FSmallListSet::AllocateBlock()
```

[Разбор связанной реализации](symbols-1435.md#sym-1434061)

Комментарий исходника

```
grab a block from the free list, or allocate a new one
```

<a id="sym-1439587"></a>

## UE::Geometry::FSmallListSet::AddFreeLink

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 678 · function

```
void UE::Geometry::FSmallListSet::AddFreeLink(int32 ptr)
```

AST · строки 678–682

```
680 Записывает в LinkedListElements[ptr + 1] значение FreeHeadIndex
681 Записывает в FreeHeadIndex значение ptr
```

<a id="sym-1439588"></a>

## UE::Geometry::FSmallListSet::RemoveFromLinkedList

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 686 · prototype

```
bool UE::Geometry::FSmallListSet::RemoveFromLinkedList(int32 block_ptr,int32 val)
```

[Разбор связанной реализации](symbols-1435.md#sym-1434062)

Комментарий исходника

```
remove val from the linked-list attached to block_ptr
```

<a id="sym-1439589"></a>

## UE::Geometry::FSmallListSet::MemoryUsage

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 690 · function

```
FString UE::Geometry::FSmallListSet::MemoryUsage() const
```

AST · строки 690–695

```
692 Возвращает FString::Printf(TEXT("ListSize %zu  Blocks Count %d  Free %zu  Mem %zukb   Linked Mem %zukb"), ListHeads.GetLength(), AllocatedCount, (FreeBlocks.GetLength() * sizeof(int32) / 1024), ListBlocks.GetLength(), (LinkedListElements.GetLength() * sizeof(int32) / 1024))
```

<a id="sym-1439590"></a>

## UE::Geometry::FSmallListSet::GetByteCount

Source/Runtime/GeometryCore/Public/Util/SmallListSet.h, строка 697 · function

```
SIZE_T UE::Geometry::FSmallListSet::GetByteCount() const
```

AST · строки 697–700

```
699 Возвращает ListHeads.GetByteCount() + FreeBlocks.GetByteCount() + ListBlocks.GetByteCount() + LinkedListElements.GetByteCount()
```

<a id="sym-1439591"></a>

## UE::Geometry::FIndexFlagSet::FIndexFlagSet

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 28 · function

```
UE::Geometry::FIndexFlagSet::FIndexFlagSet(bool bSetSparse=true,int MaxIndex=-1)
```

Передаёт управление InitManual с аргументами bSetSparse, MaxIndex. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает InitManual(bSetSparse, MaxIndex)
```

<a id="sym-1439592"></a>

## UE::Geometry::FIndexFlagSet::FIndexFlagSet

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 33 · function

```
UE::Geometry::FIndexFlagSet::FIndexFlagSet(int MaxIndex,int SubsetCountEst)
```

Передаёт управление InitAuto с аргументами MaxIndex, SubsetCountEst. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает InitAuto(MaxIndex, SubsetCountEst)
```

<a id="sym-1439593"></a>

## UE::Geometry::FIndexFlagSet::InitAuto

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 41 · function

```
void UE::Geometry::FIndexFlagSet::InitAuto(int MaxIndex,int SubsetCountEst)
```

AST · строки 41–47

```
43 Объявляет — bool bSmall = MaxIndex < 32000;
44 Объявляет — constexpr float PercentThresh = 0.05f;
46 Вызывает InitManual(!bSmall && ((float)SubsetCountEst / (float)MaxIndex < PercentThresh), MaxIndex)
```

<a id="sym-1439594"></a>

## UE::Geometry::FIndexFlagSet::InitManual

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 54 · function

```
void UE::Geometry::FIndexFlagSet::InitManual(bool bSetSparse,int MaxIndex=-1)
```

AST · строки 54–67

```
56 Если (bSetSparse)
58   Записывает в Sparse значение TSet<int>()
60 Иначе
62   Записывает в Dense значение TArray<bool>()
63   Вызывает check(MaxIndex >= 0)
64   Вызывает Dense->SetNumZeroed(FMath::Max(0, MaxIndex))
66 Записывает в DenseCount значение 0
```

<a id="sym-1439595"></a>

## UE::Geometry::FIndexFlagSet::Contains

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 73 · function

```
bool UE::Geometry::FIndexFlagSet::Contains(int Index) const
```

AST · строки 73–84

```
75 Если (Dense.IsSet())
77   Возвращает Dense.GetValue()[Index]
79 Иначе
81   Вызывает check(Sparse.IsSet())
82   Возвращает Sparse->Contains(Index)
```

<a id="sym-1439596"></a>

## UE::Geometry::FIndexFlagSet::Add

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 89 · function

```
void UE::Geometry::FIndexFlagSet::Add(int Index)
```

AST · строки 89–105

```
91 Если (Dense.IsSet())
93   Объявляет — bool &Value = Dense.GetValue()[Index];
94   Если (!Value)
96     Записывает в Value значение true
97     Операция — DenseCount++
100 Иначе
102   Вызывает check(Sparse.IsSet())
103   Вызывает Sparse->Add(Index)
```

<a id="sym-1439597"></a>

## UE::Geometry::FIndexFlagSet::Remove

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 110 · function

```
void UE::Geometry::FIndexFlagSet::Remove(int Index)
```

AST · строки 110–126

```
112 Если (Dense.IsSet())
114   Объявляет — bool &Value = Dense.GetValue()[Index];
115   Если (Value)
117     Записывает в Value значение false
118     Операция — DenseCount--
121 Иначе
123   Вызывает check(Sparse.IsSet())
124   Вызывает Sparse->Remove(Index)
```

<a id="sym-1439598"></a>

## UE::Geometry::FIndexFlagSet::Count

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 131 · function

```
int UE::Geometry::FIndexFlagSet::Count() const
```

AST · строки 131–141

```
133 Если (Dense.IsSet())
135   Возвращает DenseCount
137 Иначе
139   Возвращает Sparse->Num()
```

<a id="sym-1439599"></a>

## UE::Geometry::FIndexFlagSet::operator []

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 146 · function

```
const bool UE::Geometry::FIndexFlagSet::operator [](unsigned int Index) const
```

Возвращает результат Contains с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Contains(Index)
```

<a id="sym-1439600"></a>

## UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 183 · function

```
UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap()
```

AST · строки 183–184

```
184 Пустое тело функции.
```

<a id="sym-1439601"></a>

## UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 187 · function

```
UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap(EMapType MapType,int MaxIndex=-1)
```

AST · строки 187–195

```
187 Инициализирует — : MaxIndex(MaxIndex), MapType(MapType)
189 Если (MapType == EMapType::Dense)
191   Вызывает check(MaxIndex > -1)
192   Вызывает Dense.SetNum(MaxIndex)
193   Вызывает InitDefaults()
```

<a id="sym-1439602"></a>

## UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 198 · function

```
UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap(TArray<int> Dense,int MaxIndex=-1)
```

AST · строки 198–200

```
198 Инициализирует — : Dense(Dense), MaxIndex(MaxIndex), MapType(EMapType::Dense)
199 Пустое тело функции.
```

<a id="sym-1439603"></a>

## UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 203 · function

```
UE::Geometry::FOptionallySparseIndexMap::FOptionallySparseIndexMap(int MaxIndex,int SubsetCountEst)
```

Передаёт управление Initialize с аргументами MaxIndex, SubsetCountEst. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Initialize(MaxIndex, SubsetCountEst)
```

<a id="sym-1439604"></a>

## UE::Geometry::FOptionallySparseIndexMap::Initialize

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 211 · function

```
void UE::Geometry::FOptionallySparseIndexMap::Initialize(int MaxIndexIn,int SubsetCountEst)
```

AST · строки 211–233

```
213 Вызывает Dense.Reset()
214 Вызывает Sparse.Reset()
215 Записывает в MaxIndex значение MaxIndexIn
218 Объявляет — bool bSmall = MaxIndex < 32000;
219 Объявляет — float fPercent = (float)SubsetCountEst / (float)MaxIndex;
220 Объявляет — float fPercentThresh = 0.1f;
222 Если (bSmall || fPercent > fPercentThresh)
224   Вызывает Dense.SetNum(MaxIndex)
225   Записывает в MapType значение EMapType::Dense
227 Иначе
229   Записывает в MapType значение EMapType::Sparse
232 Вызывает InitDefaults()
```

<a id="sym-1439605"></a>

## UE::Geometry::FOptionallySparseIndexMap::IdentityMap

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 238 · function

```
FOptionallySparseIndexMap UE::Geometry::FOptionallySparseIndexMap::IdentityMap(int MaxIndex=-1)
```

AST · строки 238–244

```
240 Объявляет — FOptionallySparseIndexMap ToRet(EMapType::ScaleAndOffset, MaxIndex);
241 Записывает в ToRet.DefaultScale значение 1
242 Записывает в ToRet.DefaultOffset значение 0
243 Возвращает ToRet
```

<a id="sym-1439606"></a>

## UE::Geometry::FOptionallySparseIndexMap::ConstantMap

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 249 · function

```
FOptionallySparseIndexMap UE::Geometry::FOptionallySparseIndexMap::ConstantMap(int ConstantValue,int MaxIndex=-1)
```

AST · строки 249–255

```
251 Объявляет — FOptionallySparseIndexMap ToRet(EMapType::ScaleAndOffset, MaxIndex);
252 Записывает в ToRet.DefaultScale значение 0
253 Записывает в ToRet.DefaultOffset значение ConstantValue
254 Возвращает ToRet
```

<a id="sym-1439607"></a>

## UE::Geometry::FOptionallySparseIndexMap::SparseIdentityMap

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 260 · function

```
FOptionallySparseIndexMap UE::Geometry::FOptionallySparseIndexMap::SparseIdentityMap(int MaxIndex=-1)
```

AST · строки 260–266

```
262 Объявляет — FOptionallySparseIndexMap ToRet(EMapType::Sparse, MaxIndex);
263 Записывает в ToRet.DefaultScale значение 1
264 Записывает в ToRet.DefaultOffset значение 0
265 Возвращает ToRet
```

<a id="sym-1439608"></a>

## UE::Geometry::FOptionallySparseIndexMap::InitDefaults

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 270 · function

```
void UE::Geometry::FOptionallySparseIndexMap::InitDefaults()
```

AST · строки 270–279

```
272 Если (MapType == EMapType::Dense)
274   Цикл — for (int i = 0; i < Dense.Num(); ++i)
276     Записывает в Dense[i] значение i*DefaultScale + DefaultOffset
```

<a id="sym-1439609"></a>

## UE::Geometry::FOptionallySparseIndexMap::BadIndex

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 282 · function

```
bool UE::Geometry::FOptionallySparseIndexMap::BadIndex(int Index) const
```

AST · строки 282–285

```
284 Возвращает (Index < 0) || (MaxIndex >= 0 && Index >= MaxIndex)
```

<a id="sym-1439610"></a>

## UE::Geometry::FOptionallySparseIndexMap::Contains

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 293 · function

```
bool UE::Geometry::FOptionallySparseIndexMap::Contains(int Index)
```

AST · строки 293–310

```
295 Если (BadIndex(Index))
297   Возвращает false
299 Выбор ветви — switch (MapType)
301   Ветка EMapType::Dense
302     Возвращает Dense[Index] >= 0
303   Ветка EMapType::Sparse
304     Возвращает Sparse.Contains(Index) || (Index * DefaultScale + DefaultOffset >= 0)
305   Ветка EMapType::ScaleAndOffset
306     Возвращает Index * DefaultScale + DefaultOffset >= 0
308 Вызывает check(false)
309 Возвращает false
```

<a id="sym-1439611"></a>

## UE::Geometry::FOptionallySparseIndexMap::operator []

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 315 · function

```
const int UE::Geometry::FOptionallySparseIndexMap::operator [](int Index) const
```

AST · строки 315–335

```
317 Если (BadIndex(Index))
319   Возвращает IndexConstants::InvalidID
321 Выбор ветви — switch (MapType)
323   Ветка EMapType::Dense
324     Возвращает Dense[Index]
325   Ветка EMapType::Sparse
327     Объявляет — const int *Value = Sparse.Find(Index);
328     Возвращает Value ? (*Value) : (Index * DefaultScale + DefaultOffset)
330   Ветка EMapType::ScaleAndOffset
331     Возвращает Index * DefaultScale + DefaultOffset
333 Вызывает check(false)
334 Возвращает IndexConstants::InvalidID
```

<a id="sym-1439612"></a>

## UE::Geometry::FOptionallySparseIndexMap::Unset

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 340 · function

```
void UE::Geometry::FOptionallySparseIndexMap::Unset(int Index)
```

AST · строки 340–351

```
342 Вызывает check(!BadIndex(Index))
343 Если (MapType == EMapType::Dense)
345   Записывает в Dense[Index] значение Index*DefaultScale + DefaultOffset
347 Иначе
349   Вызывает Sparse.Remove(Index)
```

<a id="sym-1439613"></a>

## UE::Geometry::FOptionallySparseIndexMap::Set

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 354 · function

```
void UE::Geometry::FOptionallySparseIndexMap::Set(int Index,int Value)
```

AST · строки 354–366

```
356 Вызывает check(!BadIndex(Index))
357 Вызывает check(MapType != EMapType::ScaleAndOffset)
358 Если (MapType == EMapType::Dense)
360   Записывает в Dense[Index] значение Value
362 Иначе
364   Записывает в Sparse.FindOrAdd(Index) значение Value
```

<a id="sym-1439614"></a>

## UE::Geometry::FOptionallySparseIndexMap::SetInvalid

Source/Runtime/GeometryCore/Public/Util/SparseIndexCollectionTypes.h, строка 369 · function

```
void UE::Geometry::FOptionallySparseIndexMap::SetInvalid(int Index)
```

Передаёт управление Set с аргументами Index, IndexConstants::InvalidID. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает Set(Index, IndexConstants::InvalidID)
```

<a id="sym-1439615"></a>

## UE::Geometry::TSparseListSet::TSparseListSet

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 42 · function

```
UE::Geometry::TSparseListSet::TSparseListSet()
```

AST · строки 42–46

```
44 Вызывает ChunkList.Add(MakeUnique<FChunk>())
45 Вызывает ChunkList[0]->Initialize(BlocksPerChunk * BlockSize)
```

<a id="sym-1439616"></a>

## UE::Geometry::TSparseListSet::TSparseListSet

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 52 · function

```
UE::Geometry::TSparseListSet::TSparseListSet(int BlockSizeIn,int BlocksPerChunkIn)
```

AST · строки 52–58

```
54 Записывает в BlockSize значение FMath::Clamp(BlockSizeIn, 4, 65536)
55 Записывает в BlocksPerChunk значение FMath::Clamp(BlocksPerChunkIn, 4, 65536)
56 Вызывает ChunkList.Add(MakeUnique<FChunk>())
57 Вызывает ChunkList[0]->Initialize(BlocksPerChunk * BlockSize)
```

<a id="sym-1439617"></a>

## UE::Geometry::TSparseListSet::IsAllocated

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 64 · function

```
bool UE::Geometry::TSparseListSet::IsAllocated(int32 ListIndex) const
```

AST · строки 64–67

```
66 Возвращает (ListIndex >= 0 && ListIndex < (int32)Lists.Num() && Lists[ListIndex].CurBlock != nullptr )
```

<a id="sym-1439618"></a>

## UE::Geometry::TSparseListSet::AllocateAt

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 79 · function

```
FListHandle UE::Geometry::TSparseListSet::AllocateAt(int32 ListIndex)
```

AST · строки 79–87

```
81 Объявляет — FList NewList;
82 Вызывает NewList.Blocks.Add( AllocateNewBlockMemory() )
83 Записывает в NewList.CurBlock значение NewList.Blocks[0]
84 Записывает в NewList.CurIndex значение 0
85 Вызывает Lists.InsertAt(NewList, ListIndex)
86 Возвращает FListHandle{(void*)&Lists[ListIndex]}
```

<a id="sym-1439619"></a>

## UE::Geometry::TSparseListSet::Insert

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 92 · function

```
void UE::Geometry::TSparseListSet::Insert(int32 ListIndex,ElementType Value)
```

AST · строки 92–96

```
94 Вызывает checkSlow(IsAllocated(ListIndex))
95 Вызывает Insert_Internal(Lists[ListIndex], Value)
```

<a id="sym-1439620"></a>

## UE::Geometry::TSparseListSet::Insert

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 101 · function

```
void UE::Geometry::TSparseListSet::Insert(FListHandle ListHandle,ElementType Value)
```

AST · строки 101–105

```
103 Объявляет — FList& List = *(FList*)ListHandle.ListRef;
104 Вызывает Insert_Internal(List, Value)
```

<a id="sym-1439621"></a>

## UE::Geometry::TSparseListSet::SetValues

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 111 · function

```
void UE::Geometry::TSparseListSet::SetValues(int32 ListIndex,const TArray<ElementType> & Values)
```

AST · строки 111–115

```
113 Вызывает checkSlow(IsAllocated(ListIndex))
114 Вызывает SetValues_Internal(Lists[ListIndex], Values)
```

<a id="sym-1439622"></a>

## UE::Geometry::TSparseListSet::SetValues

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 121 · function

```
void UE::Geometry::TSparseListSet::SetValues(FListHandle ListHandle,const TArray<ElementType> & Values)
```

AST · строки 121–125

```
123 Объявляет — FList& List = *(FList*)ListHandle.ListRef;
124 Вызывает SetValues_Internal(List, Values)
```

<a id="sym-1439623"></a>

## UE::Geometry::TSparseListSet::Remove

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 132 · prototype

```
bool UE::Geometry::TSparseListSet::Remove(int32 ListIndex,ElementType Value)
```

[Разбор связанной реализации](symbols-1440.md#sym-1439636)

Комментарий исходника

```
remove first occurrence of Value from the list at ListIndex
@return false if Value was not in this list
```

<a id="sym-1439624"></a>

## UE::Geometry::TSparseListSet::Clear

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 138 · function

```
void UE::Geometry::TSparseListSet::Clear(int32 ListIndex)
```

AST · строки 138–143

```
140 Вызывает checkSlow(IsAllocated(ListIndex))
141 Объявляет — FList& List = Lists[ListIndex];
142 Вызывает Clear_Internal(List)
```

<a id="sym-1439625"></a>

## UE::Geometry::TSparseListSet::GetCount

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 149 · function

```
int32 UE::Geometry::TSparseListSet::GetCount(int32 ListIndex) const
```

AST · строки 149–154

```
151 Вызывает checkSlow(IsAllocated(ListIndex))
152 Объявляет — const FList& List = Lists[ListIndex];
153 Возвращает FMath::Max(0, List.Blocks.Num()-1)*BlockSize + List.CurIndex
```

<a id="sym-1439626"></a>

## UE::Geometry::TSparseListSet::Contains

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 161 · prototype

```
bool UE::Geometry::TSparseListSet::Contains(int32 ListIndex,ElementType Value) const
```

[Разбор связанной реализации](symbols-1440.md#sym-1439637)

Комментарий исходника

```
Search for the given Value in list at ListIndex
@return true if found
```

<a id="sym-1439627"></a>

## UE::Geometry::TSparseListSet::Enumerate

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 168 · function

```
void UE::Geometry::TSparseListSet::Enumerate(int32 ListIndex,FuncType Func) const
```

AST · строки 168–185

```
170 Вызывает checkSlow(IsAllocated(ListIndex))
171 Объявляет — const FList& List = Lists[ListIndex];
172 Если ( List.CurBlock != nullptr )
174   Объявляет — int32 N = List.Blocks.Num();
175   Цикл — for (int32 BlockIndex = 0; BlockIndex < N; ++BlockIndex)
177     Объявляет — const ElementType* Elements = List.Blocks[BlockIndex];
178     Объявляет — const ElementType* EndElement = (BlockIndex == N-1) ? (Elements + List.CurIndex) : (Elements + BlockSize);
179     Цикл с условием — while (Elements != EndElement)
181       Вызывает Func(*Elements++)
```

<a id="sym-1439628"></a>

## UE::Geometry::TSparseListSet::EnumerateEarlyOut

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 192 · function

```
bool UE::Geometry::TSparseListSet::EnumerateEarlyOut(int32 ListIndex,FuncType ApplyFunc) const
```

AST · строки 192–213

```
194 Вызывает checkSlow(IsAllocated(ListIndex))
195 Объявляет — const FList& List = Lists[ListIndex];
196 Если (List.CurBlock != nullptr)
198   Объявляет — int32 N = List.Blocks.Num();
199   Цикл — for (int32 BlockIndex = 0; BlockIndex < N; ++BlockIndex)
201     Объявляет — const ElementType* Elements = List.Blocks[BlockIndex];
202     Объявляет — const ElementType* EndElement = (BlockIndex == N - 1) ? (Elements + List.CurIndex) : (Elements + BlockSize);
203     Цикл с условием — while (Elements != EndElement)
205       Если (!ApplyFunc(*Elements++))
207         Возвращает false
212 Возвращает true
```

<a id="sym-1439629"></a>

## UE::Geometry::TSparseListSet::FChunk::Initialize

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 228 · function

```
void UE::Geometry::TSparseListSet::FChunk::Initialize(int Size)
```

Передаёт управление ElementBuffer.SetNumUninitialized с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает ElementBuffer.SetNumUninitialized(Size)
```

<a id="sym-1439630"></a>

## UE::Geometry::TSparseListSet::FChunk::GetBlockBufferPtr

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 229 · function

```
ElementType * UE::Geometry::TSparseListSet::FChunk::GetBlockBufferPtr(int32 Offset)
```

AST · строки 229–229

```
229 Возвращает &ElementBuffer[Offset]
```

<a id="sym-1439631"></a>

## UE::Geometry::TSparseListSet::Insert_Internal

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 247 · function

```
void UE::Geometry::TSparseListSet::Insert_Internal(FList & List,ElementType Value)
```

AST · строки 247–256

```
249 Если (List.CurIndex == BlockSize)
251   Вызывает List.Blocks.Add( AllocateNewBlockMemory() )
252   Записывает в List.CurBlock значение List.Blocks.Last()
253   Записывает в List.CurIndex значение 0
255 Записывает в List.CurBlock[List.CurIndex++] значение Value
```

<a id="sym-1439632"></a>

## UE::Geometry::TSparseListSet::SetValues_Internal

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 258 · function

```
void UE::Geometry::TSparseListSet::SetValues_Internal(FList & List,const TArray<ElementType> & Values)
```

AST · строки 258–276

```
260 Объявляет — int32 N = Values.Num();
261 Если (List.CurIndex != 0)
263   Вызывает Clear_Internal(List)
265 Цикл — for (int32 k = 0; k < N; ++k)
268   Если (List.CurIndex == BlockSize)
270     Вызывает List.Blocks.Add( AllocateNewBlockMemory() )
271     Записывает в List.CurBlock значение List.Blocks.Last()
272     Записывает в List.CurIndex значение 0
274   Записывает в List.CurBlock[List.CurIndex++] значение Values[k]
```

<a id="sym-1439633"></a>

## UE::Geometry::TSparseListSet::Clear_Internal

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 279 · function

```
void UE::Geometry::TSparseListSet::Clear_Internal(FList & List)
```

AST · строки 279–288

```
281 Цикл — for ( int32 k = 1; k < List.Blocks.Num(); ++k)
283   Вызывает FreeBlockMemory(List.Blocks[k])
285 Вызывает List.Blocks.SetNum(1)
286 Записывает в List.CurBlock значение List.Blocks[0]
287 Записывает в List.CurIndex значение 0
```

<a id="sym-1439634"></a>

## UE::Geometry::TSparseListSet::AllocateNewBlockMemory

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 291 · function

```
ElementType * UE::Geometry::TSparseListSet::AllocateNewBlockMemory()
```

AST · строки 291–312

```
293 Объявляет — FScopeLock Lock(&AllocationLock);
295 Если (FreeList.Num() > 0)
297   Возвращает FreeList.Pop()
300 Объявляет — FChunk* LastChunk = ChunkList.Last().Get();
301 Если (LastChunk->BlocksAllocated == BlocksPerChunk)
303   Вызывает ChunkList.Add(MakeUnique<FChunk>())
304   Записывает в LastChunk значение ChunkList.Last().Get()
305   Вызывает LastChunk->Initialize( BlocksPerChunk * BlockSize )
308 Объявляет — ElementType* BlockBuffer = LastChunk->GetBlockBufferPtr(LastChunk->BlocksAllocated * BlockSize);
309 Операция — LastChunk->BlocksAllocated++
311 Возвращает BlockBuffer
```

<a id="sym-1439635"></a>

## UE::Geometry::TSparseListSet::FreeBlockMemory

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 314 · function

```
void UE::Geometry::TSparseListSet::FreeBlockMemory(ElementType * Block)
```

AST · строки 314–318

```
316 Объявляет — FScopeLock Lock(&AllocationLock);
317 Вызывает FreeList.Add(Block)
```

<a id="sym-1439636"></a>

## UE::Geometry::TSparseListSet::Remove

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 325 · function

```
bool UE::Geometry::TSparseListSet::Remove(int32 ListIndex,ElementType Value)
```

AST · строки 325–381

```
327 Вызывает checkSlow(IsAllocated(ListIndex))
328 Объявляет — FList& List = Lists[ListIndex];
329 Если ( List.CurBlock != nullptr )
331   Объявляет — int32 N = List.Blocks.Num();
332   Цикл — for (int32 BlockIndex = 0; BlockIndex < N; ++BlockIndex)
334     Объявляет — ElementType* Elements = List.Blocks[BlockIndex];
335     Объявляет — int Stop = (BlockIndex == N-1) ? List.CurIndex : BlockSize;
336     Цикл — for (int32 k = 0; k < Stop; ++k)
338       Если (Elements[k] == Value)
340         Объявляет — bool bIsLastBlock = (Elements == List.CurBlock);
341         Если (bIsLastBlock)
343           Если (k == List.CurIndex-1)
346             Операция — List.CurIndex--
348           Иначе
351             Вызывает Swap(Elements[k], Elements[List.CurIndex-1])
352             Операция — List.CurIndex--
355         Иначе
357           Если (List.CurIndex == 0)
359             Вызывает check(false)
361           Вызывает Swap(Elements[k], List.CurBlock[List.CurIndex-1])
362           Операция — List.CurIndex--
366         Если (List.CurIndex == 0 && List.Blocks.Num() > 1)
368           Вызывает FreeBlockMemory(List.CurBlock)
369           Вызывает List.Blocks.Pop()
370           Записывает в List.CurBlock значение List.Blocks.Last()
371           Записывает в List.CurIndex значение BlockSize
374         Возвращает true
380 Возвращает false
```

<a id="sym-1439637"></a>

## UE::Geometry::TSparseListSet::Contains

Source/Runtime/GeometryCore/Public/Util/SparseListSet.h, строка 386 · function

```
bool UE::Geometry::TSparseListSet::Contains(int32 ListIndex,ElementType Value) const
```

AST · строки 386–404

```
388 Вызывает checkSlow(IsAllocated(ListIndex))
389 Объявляет — const FList& List = Lists[ListIndex];
390 Объявляет — int32 N = List.Blocks.Num();
391 Цикл — for (int32 BlockIndex = 0; BlockIndex < N; ++BlockIndex)
393   Объявляет — const ElementType* Elements = List.Blocks[BlockIndex];
394   Объявляет — const ElementType* EndElement = (BlockIndex == N-1) ? (Elements + List.CurIndex) : (Elements + BlockSize);
395   Цикл с условием — while (Elements != EndElement)
397     Если ((*Elements++) == Value)
399       Возвращает true
403 Возвращает false
```

<a id="sym-1439638"></a>

## UE::Geometry::FUniqueIndexSet::~FUniqueIndexSet

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 40 · prototype

```
UE::Geometry::FUniqueIndexSet::~FUniqueIndexSet()
```

[Разбор связанной реализации](symbols-1435.md#sym-1434066)

<a id="sym-1439639"></a>

## UE::Geometry::FUniqueIndexSet::Initialize

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 46 · function

```
void UE::Geometry::FUniqueIndexSet::Initialize(int32 MaxIndexIn,int32 MaxValuesHint=0)
```

AST · строки 46–62

```
48 Записывает в this->MaxIndex значение MaxIndexIn
49 Объявляет — int32 NeedWords = (MaxIndex / 64) + 1;
50 Если (NumWords < NeedWords)
52   Если (Bits != nullptr)
54     Операция — delete[] Bits
56   Записывает в NumWords значение NeedWords
57   Записывает в Bits значение new int64[NumWords]
59 Вызывает FMemory::Memset(&Bits[0], (uint8)0, NeedWords * 8)
60 Вызывает Values.Reset()
61 Вызывает Values.Reserve(MaxValuesHint)
```

<a id="sym-1439640"></a>

## UE::Geometry::FUniqueIndexSet::Num

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 65 · function

```
const int32 UE::Geometry::FUniqueIndexSet::Num() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Values.Num()
```

<a id="sym-1439641"></a>

## UE::Geometry::FUniqueIndexSet::Indices

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 68 · function

```
const TArray<int32> & UE::Geometry::FUniqueIndexSet::Indices() const
```

Границы Ctags · строки 68–68

```
68 Возвращает Values
```

<a id="sym-1439642"></a>

## UE::Geometry::FUniqueIndexSet::Add

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 73 · function

```
bool UE::Geometry::FUniqueIndexSet::Add(int32 Index)
```

AST · строки 73–85

```
75 Объявляет — int64& Word = Bits[(int64)(Index / 64)];
76 Объявляет — int64 Offset = (int64)(Index % 64);
77 Объявляет — int64 Mask = (int64)1 << Offset;
78 Если ( (Word & Mask) == 0 )
80   Обновляет Word операцией |= с Mask
81   Вызывает Values.Add(Index)
82   Возвращает true
84 Возвращает false
```

<a id="sym-1439643"></a>

## UE::Geometry::FUniqueIndexSet::Contains

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 90 · function

```
bool UE::Geometry::FUniqueIndexSet::Contains(int32 Index) const
```

AST · строки 90–96

```
92 Объявляет — const int64& Word = Bits[(int64)(Index / 64)];
93 Объявляет — int64 Offset = (int64)(Index % 64);
94 Объявляет — int64 Mask = (int64)1 << Offset;
95 Возвращает (Word & Mask) != 0
```

<a id="sym-1439644"></a>

## UE::Geometry::FUniqueIndexSet::Collect

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 102 · function

```
void UE::Geometry::FUniqueIndexSet::Collect(ArrayType & Storage) const
```

AST · строки 102–109

```
104 Вызывает Storage.Reserve(Values.Num())
105 Перебор — for (int32 Value : Values)
107   Вызывает Storage.Add(Value)
```

<a id="sym-1439645"></a>

## UE::Geometry::FUniqueIndexSet::TakeValues

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 114 · function

```
TArray<int32> && UE::Geometry::FUniqueIndexSet::TakeValues()
```

Возвращает результат MoveTemp с аргументами Values. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–117

```
116 Возвращает MoveTemp(Values)
```

<a id="sym-1439646"></a>

## UE::Geometry::FUniqueIndexSet::SwapValuesWith

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 122 · function

```
void UE::Geometry::FUniqueIndexSet::SwapValuesWith(TArray<int32> & OtherArray)
```

AST · строки 122–127

```
124 Объявляет — TArray<int32> Tmp = MoveTemp(Values);
125 Записывает в Values значение MoveTemp(OtherArray)
126 Записывает в OtherArray значение MoveTemp(Tmp)
```

<a id="sym-1439647"></a>

## UE::Geometry::FUniqueIndexSet::begin

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 132 · function

```
TArray<int32>::RangedForConstIteratorType UE::Geometry::FUniqueIndexSet::begin() const
```

Возвращает результат Values.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает Values.begin()
```

<a id="sym-1439648"></a>

## UE::Geometry::FUniqueIndexSet::end

Source/Runtime/GeometryCore/Public/Util/UniqueIndexSet.h, строка 133 · function

```
TArray<int32>::RangedForConstIteratorType UE::Geometry::FUniqueIndexSet::end() const
```

Возвращает результат Values.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает Values.end()
```

<a id="sym-1439649"></a>

## UE::Geometry::DotPerp

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 19 · function

```
T UE::Geometry::DotPerp(const UE::Math::TVector2<T> & V1,const UE::Math::TVector2<T> & V2)
```

AST · строки 19–22

```
21 Возвращает V1.X * V2.Y - V1.Y * V2.X
```

<a id="sym-1439650"></a>

## UE::Geometry::PerpCW

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 26 · function

```
UE::Math::TVector2<T> UE::Geometry::PerpCW(const UE::Math::TVector2<T> & V)
```

AST · строки 26–29

```
28 Возвращает UE::Math::TVector2<T>(V.Y, -V.X)
```

<a id="sym-1439651"></a>

## UE::Geometry::Orient

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 33 · function

```
T UE::Geometry::Orient(const UE::Math::TVector2<T> & A,const UE::Math::TVector2<T> & B,const UE::Math::TVector2<T> & C)
```

AST · строки 33–36

```
35 Возвращает DotPerp((B - A), (C - A))
```

<a id="sym-1439652"></a>

## UE::Geometry::IsNormalized

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 40 · function

```
bool UE::Geometry::IsNormalized(const UE::Math::TVector2<T> & Vector,const T Tolerance=TMathUtil<T>::ZeroTolerance)
```

AST · строки 40–43

```
42 Возвращает TMathUtil<T>::Abs((Vector.X*Vector.X + Vector.Y*Vector.Y) - 1) < Tolerance
```

<a id="sym-1439653"></a>

## UE::Geometry::Normalize

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 46 · function

```
T UE::Geometry::Normalize(UE::Math::TVector2<T> & Vector,const T Epsilon=0)
```

AST · строки 46–58

```
48 Объявляет — T length = Vector.Length();
49 Если (length > Epsilon)
51   Объявляет — T invLength = ((T)1) / length;
52   Обновляет Vector.X операцией *= с invLength
53   Обновляет Vector.Y операцией *= с invLength
54   Возвращает length
56 Записывает в Vector.X значение Vector.Y = (T)0
57 Возвращает (T)0
```

<a id="sym-1439654"></a>

## UE::Geometry::Normalized

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 61 · function

```
UE::Math::TVector2<T> UE::Geometry::Normalized(const UE::Math::TVector2<T> & Vector,const T Epsilon=0)
```

AST · строки 61–70

```
63 Объявляет — T length = Vector.Length();
64 Если (length > Epsilon)
66   Объявляет — T invLength = ((T)1) / length;
67   Возвращает UE::Math::TVector2<T>(Vector.X*invLength, Vector.Y*invLength)
69 Возвращает UE::Math::TVector2<T>((T)0, (T)0)
```

<a id="sym-1439655"></a>

## UE::Geometry::Distance

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 74 · function

```
T UE::Geometry::Distance(const UE::Math::TVector2<T> & V1,const UE::Math::TVector2<T> & V2)
```

AST · строки 74–79

```
76 Объявляет — T dx = V2.X - V1.X;
77 Объявляет — T dy = V2.Y - V1.Y;
78 Возвращает TMathUtil<T>::Sqrt(dx * dx + dy * dy)
```

<a id="sym-1439656"></a>

## UE::Geometry::DistanceSquared

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 82 · function

```
T UE::Geometry::DistanceSquared(const UE::Math::TVector2<T> & V1,const UE::Math::TVector2<T> & V2)
```

AST · строки 82–87

```
84 Объявляет — T dx = V2.X - V1.X;
85 Объявляет — T dy = V2.Y - V1.Y;
86 Возвращает dx * dx + dy * dy
```

<a id="sym-1439657"></a>

## UE::Geometry::AngleD

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 92 · function

```
T UE::Geometry::AngleD(const UE::Math::TVector2<T> & V1,const UE::Math::TVector2<T> & V2)
```

AST · строки 92–97

```
94 Объявляет — T DotVal = V1.Dot(V2);
95 Объявляет — T ClampedDot = (DotVal < (T)-1) ? (T)-1 : ((DotVal > (T)1) ? (T)1 : DotVal);
96 Возвращает TMathUtil<T>::ACos(ClampedDot) * TMathUtil<T>::RadToDeg
```

<a id="sym-1439658"></a>

## UE::Geometry::AngleR

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 101 · function

```
T UE::Geometry::AngleR(const UE::Math::TVector2<T> & V1,const UE::Math::TVector2<T> & V2)
```

AST · строки 101–106

```
103 Объявляет — T DotVal = V1.Dot(V2);
104 Объявляет — T ClampedDot = (DotVal < (T)-1) ? (T)-1 : ((DotVal > (T)1) ? (T)1 : DotVal);
105 Возвращает TMathUtil<T>::ACos(ClampedDot)
```

<a id="sym-1439659"></a>

## UE::Geometry::SignedAngleR

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 110 · function

```
T UE::Geometry::SignedAngleR(const UE::Math::TVector2<T> & V1,const UE::Math::TVector2<T> & V2)
```

AST · строки 110–124

```
112 Объявляет — T DotVal = V1.Dot(V2);
113 Объявляет — T ClampedDot = (DotVal < (T)-1) ? (T)-1 : ((DotVal > (T)1) ? (T)1 : DotVal);
114 Объявляет — T Direction = DotPerp(V1, V2);
115 Если (Direction * Direction < TMathUtil<T>::ZeroTolerance)
117   Возвращает (DotVal < 0) ? TMathUtil<T>::Pi : (T)0
119 Иначе
121   Объявляет — T Sign = Direction < 0 ? (T)-1 : (T)1;
122   Возвращает Sign * TMathUtil<T>::ACos(ClampedDot)
```

<a id="sym-1439660"></a>

## UE::Geometry::Lerp

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 127 · function

```
UE::Math::TVector2<T> UE::Geometry::Lerp(const UE::Math::TVector2<T> & A,const UE::Math::TVector2<T> & B,T Alpha)
```

AST · строки 127–132

```
129 Объявляет — T OneMinusAlpha = (T)1 - Alpha;
130 Возвращает UE::Math::TVector2<T>(OneMinusAlpha * A.X + Alpha * B.X, OneMinusAlpha * A.Y + Alpha * B.Y)
```

<a id="sym-1439661"></a>

## UE::Geometry::MakeUnitVector3

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 139 · function

```
UE::Math::TVector<T> UE::Geometry::MakeUnitVector3(int32 Axis)
```

AST · строки 139–144

```
141 Объявляет — UE::Math::TVector<T> UnitVec((T)0, (T)0, (T)0);
142 Записывает в UnitVec[FMath::Clamp(Axis, 0, 2)] значение (T)1
143 Возвращает UnitVec
```

<a id="sym-1439662"></a>

## UE::Geometry::Length

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 148 · function

```
T UE::Geometry::Length(const UE::Math::TVector<T> & V)
```

AST · строки 148–151

```
150 Возвращает TMathUtil<T>::Sqrt(V.X*V.X + V.Y*V.Y + V.Z*V.Z)
```

<a id="sym-1439663"></a>

## UE::Geometry::SquaredLength

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 154 · function

```
T UE::Geometry::SquaredLength(const UE::Math::TVector<T> & V)
```

AST · строки 154–157

```
156 Возвращает V.X*V.X + V.Y*V.Y + V.Z*V.Z
```

<a id="sym-1439664"></a>

## UE::Geometry::IsNormalized

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 161 · function

```
bool UE::Geometry::IsNormalized(const UE::Math::TVector<T> & Vector,const T Tolerance=TMathUtil<T>::ZeroTolerance)
```

AST · строки 161–164

```
163 Возвращает TMathUtil<T>::Abs((Vector.X*Vector.X + Vector.Y*Vector.Y + Vector.Z*Vector.Z) - 1) < Tolerance
```

<a id="sym-1439665"></a>

## UE::Geometry::Normalize

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 168 · function

```
T UE::Geometry::Normalize(UE::Math::TVector<T> & Vector,const T Epsilon=0)
```

AST · строки 168–181

```
170 Объявляет — T length = Vector.Length();
171 Если (length > Epsilon)
173   Объявляет — T invLength = ((T)1) / length;
174   Обновляет Vector.X операцией *= с invLength
175   Обновляет Vector.Y операцией *= с invLength
176   Обновляет Vector.Z операцией *= с invLength
177   Возвращает length
179 Записывает в Vector.X значение Vector.Y = Vector.Z = (T)0
180 Возвращает (T)0
```

<a id="sym-1439666"></a>

## UE::Geometry::Normalized

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 184 · function

```
UE::Math::TVector<T> UE::Geometry::Normalized(const UE::Math::TVector<T> & Vector,const T Epsilon=0)
```

AST · строки 184–193

```
186 Объявляет — T length = Vector.Length();
187 Если (length > Epsilon)
189   Объявляет — T invLength = ((T)1) / length;
190   Возвращает UE::Math::TVector<T>(Vector.X*invLength, Vector.Y*invLength, Vector.Z*invLength)
192 Возвращает UE::Math::TVector<T>((T)0, (T)0, (T)0)
```

<a id="sym-1439667"></a>

## UE::Geometry::Distance

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 196 · function

```
T UE::Geometry::Distance(const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 196–202

```
198 Объявляет — T dx = V2.X - V1.X;
199 Объявляет — T dy = V2.Y - V1.Y;
200 Объявляет — T dz = V2.Z - V1.Z;
201 Возвращает TMathUtil<T>::Sqrt(dx * dx + dy * dy + dz * dz)
```

<a id="sym-1439668"></a>

## UE::Geometry::DistanceSquared

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 205 · function

```
T UE::Geometry::DistanceSquared(const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 205–211

```
207 Объявляет — T dx = V2.X - V1.X;
208 Объявляет — T dy = V2.Y - V1.Y;
209 Объявляет — T dz = V2.Z - V1.Z;
210 Возвращает dx * dx + dy * dy + dz * dz
```

<a id="sym-1439669"></a>

## UE::Geometry::Dot

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 216 · function

```
T UE::Geometry::Dot(const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 216–219

```
218 Возвращает V1.X * V2.X + V1.Y * V2.Y + V1.Z * V2.Z
```

<a id="sym-1439670"></a>

## UE::Geometry::Cross

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 222 · function

```
UE::Math::TVector<T> UE::Geometry::Cross(const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 222–228

```
224 Возвращает UE::Math::TVector<T>( V1.Y * V2.Z - V1.Z * V2.Y, V1.Z * V2.X - V1.X * V2.Z, V1.X * V2.Y - V1.Y * V2.X)
```

<a id="sym-1439671"></a>

## UE::Geometry::UnitCross

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 231 · function

```
UE::Math::TVector<T> UE::Geometry::UnitCross(const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 231–235

```
233 Объявляет — UE::Math::TVector<T> N = V1.Cross(V2);
234 Возвращает Normalized(N)
```

<a id="sym-1439672"></a>

## UE::Geometry::AngleD

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 242 · function

```
T UE::Geometry::AngleD(const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 242–247

```
244 Объявляет — T DotVal = V1.Dot(V2);
245 Объявляет — T ClampedDot = (DotVal < (T)-1) ? (T)-1 : ((DotVal > (T)1) ? (T)1 : DotVal);
246 Возвращает TMathUtil<T>::ACos(ClampedDot) * TMathUtil<T>::RadToDeg
```

<a id="sym-1439673"></a>

## UE::Geometry::AngleR

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 254 · function

```
T UE::Geometry::AngleR(const UE::Math::TVector<T> & V1,const UE::Math::TVector<T> & V2)
```

AST · строки 254–259

```
256 Объявляет — T DotVal = V1.Dot(V2);
257 Объявляет — T ClampedDot = (DotVal < (T)-1) ? (T)-1 : ((DotVal > (T)1) ? (T)1 : DotVal);
258 Возвращает TMathUtil<T>::ACos(ClampedDot)
```

<a id="sym-1439674"></a>

## UE::Geometry::GetXY

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 262 · function

```
UE::Math::TVector2<T> UE::Geometry::GetXY(const UE::Math::TVector<T> & V)
```

AST · строки 262–265

```
264 Возвращает UE::Math::TVector2<T>(V.X, V.Y)
```

<a id="sym-1439675"></a>

## UE::Geometry::GetXZ

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 268 · function

```
UE::Math::TVector2<T> UE::Geometry::GetXZ(const UE::Math::TVector<T> & V)
```

AST · строки 268–271

```
270 Возвращает UE::Math::TVector2<T>(V.X, V.Z)
```

<a id="sym-1439676"></a>

## UE::Geometry::GetYZ

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 274 · function

```
UE::Math::TVector2<T> UE::Geometry::GetYZ(const UE::Math::TVector<T> & V)
```

AST · строки 274–277

```
276 Возвращает UE::Math::TVector2<T>(V.Y, V.Z)
```

<a id="sym-1439677"></a>

## UE::Geometry::Min

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 281 · function

```
UE::Math::TVector<T> UE::Geometry::Min(const UE::Math::TVector<T> & V0,const UE::Math::TVector<T> & V1)
```

AST · строки 281–286

```
283 Возвращает UE::Math::TVector<T>(TMathUtil<T>::Min(V0.X, V1.X), TMathUtil<T>::Min(V0.Y, V1.Y), TMathUtil<T>::Min(V0.Z, V1.Z))
```

<a id="sym-1439678"></a>

## UE::Geometry::Max

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 289 · function

```
UE::Math::TVector<T> UE::Geometry::Max(const UE::Math::TVector<T> & V0,const UE::Math::TVector<T> & V1)
```

AST · строки 289–294

```
291 Возвращает UE::Math::TVector<T>(TMathUtil<T>::Max(V0.X, V1.X), TMathUtil<T>::Max(V0.Y, V1.Y), TMathUtil<T>::Max(V0.Z, V1.Z))
```

<a id="sym-1439679"></a>

## UE::Geometry::MaxElement

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 298 · function

```
T UE::Geometry::MaxElement(const UE::Math::TVector<T> & Vector)
```

AST · строки 298–301

```
300 Возвращает TMathUtil<T>::Max3(Vector.X, Vector.Y, Vector.Z)
```

<a id="sym-1439680"></a>

## UE::Geometry::MaxElementIndex

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 305 · function

```
int32 UE::Geometry::MaxElementIndex(const UE::Math::TVector<T> & Vector)
```

AST · строки 305–308

```
307 Возвращает TMathUtil<T>::Max3Index(Vector.X, Vector.Y, Vector.Z)
```

<a id="sym-1439681"></a>

## UE::Geometry::MinElement

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 311 · function

```
T UE::Geometry::MinElement(const UE::Math::TVector<T> & Vector)
```

AST · строки 311–314

```
313 Возвращает TMathUtil<T>::Min3(Vector.X, Vector.Y, Vector.Z)
```

<a id="sym-1439682"></a>

## UE::Geometry::MinElementIndex

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 318 · function

```
int32 UE::Geometry::MinElementIndex(const UE::Math::TVector<T> & Vector)
```

AST · строки 318–321

```
320 Возвращает TMathUtil<T>::Min3Index(Vector.X, Vector.Y, Vector.Z)
```

<a id="sym-1439683"></a>

## UE::Geometry::MaxAbsElement

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 324 · function

```
T UE::Geometry::MaxAbsElement(const UE::Math::TVector<T> & Vector)
```

AST · строки 324–327

```
326 Возвращает TMathUtil<T>::Max3(TMathUtil<T>::Abs(Vector.X), TMathUtil<T>::Abs(Vector.Y), TMathUtil<T>::Abs(Vector.Z))
```

<a id="sym-1439684"></a>

## UE::Geometry::MaxAbsElementIndex

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 331 · function

```
int32 UE::Geometry::MaxAbsElementIndex(const UE::Math::TVector<T> & Vector)
```

AST · строки 331–334

```
333 Возвращает TMathUtil<T>::Max3Index(TMathUtil<T>::Abs(Vector.X), TMathUtil<T>::Abs(Vector.Y), TMathUtil<T>::Abs(Vector.Z))
```

<a id="sym-1439685"></a>

## UE::Geometry::MinAbsElement

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 337 · function

```
T UE::Geometry::MinAbsElement(const UE::Math::TVector<T> & Vector)
```

AST · строки 337–340

```
339 Возвращает TMathUtil<T>::Min3(TMathUtil<T>::Abs(Vector.X), TMathUtil<T>::Abs(Vector.Y), TMathUtil<T>::Abs(Vector.Z))
```

<a id="sym-1439686"></a>

## UE::Geometry::MinAbsElementIndex

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 344 · function

```
int32 UE::Geometry::MinAbsElementIndex(const UE::Math::TVector<T> & Vector)
```

AST · строки 344–347

```
346 Возвращает TMathUtil<T>::Min3Index(TMathUtil<T>::Abs(Vector.X), TMathUtil<T>::Abs(Vector.Y), TMathUtil<T>::Abs(Vector.Z))
```

<a id="sym-1439687"></a>

## UE::Geometry::ToLinearColor

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 350 · function

```
FLinearColor UE::Geometry::ToLinearColor(const UE::Math::TVector<T> & Vector)
```

AST · строки 350–353

```
352 Возвращает FLinearColor((float)Vector.X, (float)Vector.Y, (float)Vector.Z)
```

<a id="sym-1439688"></a>

## UE::Geometry::Lerp

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 356 · function

```
UE::Math::TVector<T> UE::Geometry::Lerp(const UE::Math::TVector<T> & A,const UE::Math::TVector<T> & B,T Alpha)
```

AST · строки 356–362

```
358 Объявляет — T OneMinusAlpha = (T)1 - Alpha;
359 Возвращает UE::Math::TVector<T>(OneMinusAlpha * A.X + Alpha * B.X, OneMinusAlpha * A.Y + Alpha * B.Y, OneMinusAlpha * A.Z + Alpha * B.Z)
```

<a id="sym-1439689"></a>

## UE::Geometry::Blend3

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 365 · function

```
UE::Math::TVector<T> UE::Geometry::Blend3(const UE::Math::TVector<T> & A,const UE::Math::TVector<T> & B,const UE::Math::TVector<T> & C,const T & WeightA,const T & WeightB,const T & WeightC)
```

AST · строки 365–371

```
367 Возвращает UE::Math::TVector<T>( WeightA * A.X + WeightB * B.X + WeightC * C.X, WeightA * A.Y + WeightB * B.Y + WeightC * C.Y, WeightA * A.Z + WeightB * B.Z + WeightC * C.Z)
```

<a id="sym-1439690"></a>

## UE::Geometry::operator <<

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 375 · function

```
std::ostream & UE::Geometry::operator <<(std::ostream & os,const UE::Math::TVector<RealType> & Vec)
```

Границы Ctags · строки 375–379

```
377 Операция — os << Vec.X << " " << Vec.Y << " " << Vec.Z
378 Возвращает os
```

<a id="sym-1439691"></a>

## UE::Geometry::ToLinearColor

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 386 · function

```
FLinearColor UE::Geometry::ToLinearColor(const UE::Math::TVector4<T> & V)
```

AST · строки 386–389

```
388 Возвращает FLinearColor((float)V.X, (float)V.Y, (float)V.Z, (float)V.W)
```

<a id="sym-1439692"></a>

## UE::Geometry::ToVector4

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 392 · function

```
UE::Math::TVector4<T> UE::Geometry::ToVector4(const FLinearColor & Color)
```

AST · строки 392–395

```
394 Возвращает UE::Math::TVector4<T>( (T)Color.R, (T)Color.G, (T)Color.B, (T)Color.A )
```

<a id="sym-1439693"></a>

## UE::Geometry::ToFColor

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 398 · function

```
FColor UE::Geometry::ToFColor(const UE::Math::TVector4<T> & Vector)
```

AST · строки 398–405

```
400 Возвращает FColor( FMathf::Clamp((int)((float)Vector.X * 255.0f), 0, 255), FMathf::Clamp((int)((float)Vector.Y * 255.0f), 0, 255), FMathf::Clamp((int)((float)Vector.Z * 255.0f), 0, 255), FMathf::Clamp((int)((float)Vector.W * 255.0f), 0, 255))
```

<a id="sym-1439694"></a>

## UE::Geometry::Lerp

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 409 · function

```
UE::Math::TVector4<T> UE::Geometry::Lerp(const UE::Math::TVector4<T> & A,const UE::Math::TVector4<T> & B,T Alpha)
```

AST · строки 409–417

```
411 Объявляет — T OneMinusAlpha = (T)1 - Alpha;
412 Возвращает UE::Math::TVector4<T>( OneMinusAlpha * A.X + Alpha * B.X, OneMinusAlpha * A.Y + Alpha * B.Y, OneMinusAlpha * A.Z + Alpha * B.Z, OneMinusAlpha * A.W + Alpha * B.W)
```

<a id="sym-1439695"></a>

## UE::Math::operator <<

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 425 · function

```
std::ostream & UE::Math::operator <<(std::ostream & os,const TVector2<RealType> & Vec)
```

Границы Ctags · строки 425–429

```
427 Операция — os << Vec.X << " " << Vec.Y
428 Возвращает os
```

<a id="sym-1439696"></a>

## UE::Math::operator <<

Source/Runtime/GeometryCore/Public/VectorTypes.h, строка 432 · function

```
std::ostream & UE::Math::operator <<(std::ostream & os,const TVector4<RealType> & Vec)
```

Границы Ctags · строки 432–436

```
434 Операция — os << Vec.X << " " << Vec.Y << " " << Vec.Z << " " << Vec.W
435 Возвращает os
```

<a id="sym-1439697"></a>

## UE::Geometry::VectorUtil::IsFinite

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 42 · function

```
bool UE::Geometry::VectorUtil::IsFinite(const TVector2<RealType> & V)
```

AST · строки 42–45

```
44 Возвращает TMathUtil<RealType>::IsFinite(V.X) && TMathUtil<RealType>::IsFinite(V.Y)
```

<a id="sym-1439698"></a>

## UE::Geometry::VectorUtil::IsFinite

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 51 · function

```
bool UE::Geometry::VectorUtil::IsFinite(const TVector<RealType> & V)
```

AST · строки 51–54

```
53 Возвращает TMathUtil<RealType>::IsFinite(V.X) && TMathUtil<RealType>::IsFinite(V.Y) && TMathUtil<RealType>::IsFinite(V.Z)
```

<a id="sym-1439699"></a>

## UE::Geometry::VectorUtil::IsFinite

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 61 · function

```
bool UE::Geometry::VectorUtil::IsFinite(const TVector4<RealType> & V)
```

AST · строки 61–65

```
63 Возвращает TMathUtil<RealType>::IsFinite(V.X) && TMathUtil<RealType>::IsFinite(V.Y) && TMathUtil<RealType>::IsFinite(V.Z) && TMathUtil<RealType>::IsFinite(V.W)
```

<a id="sym-1439700"></a>

## UE::Geometry::VectorUtil::Clamp

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 71 · function

```
RealType UE::Geometry::VectorUtil::Clamp(RealType Value,RealType MinValue,RealType MaxValue)
```

AST · строки 71–74

```
73 Возвращает (Value < MinValue) ? MinValue : ((Value > MaxValue) ? MaxValue : Value)
```

<a id="sym-1439701"></a>

## UE::Geometry::VectorUtil::Normal

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 80 · function

```
TVector<RealType> UE::Geometry::VectorUtil::Normal(const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2)
```

AST · строки 80–87

```
82 Объявляет — TVector<RealType> edge1(V1 - V0);
83 Объявляет — TVector<RealType> edge2(V2 - V0);
85 Объявляет — TVector<RealType> vCross(edge2.Cross(edge1));
86 Возвращает Normalized(vCross)
```

<a id="sym-1439702"></a>

## UE::Geometry::VectorUtil::NormalDirection

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 93 · function

```
TVector<RealType> UE::Geometry::VectorUtil::NormalDirection(const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2)
```

AST · строки 93–97

```
96 Возвращает (V2 - V0).Cross(V1 - V0)
```

<a id="sym-1439703"></a>

## UE::Geometry::VectorUtil::Area

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 103 · function

```
RealType UE::Geometry::VectorUtil::Area(const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2)
```

AST · строки 103–109

```
105 Объявляет — TVector<RealType> Edge1(V1 - V0);
106 Объявляет — TVector<RealType> Edge2(V2 - V0);
107 Объявляет — TVector<RealType> Cross = Edge2.Cross(Edge1);
108 Возвращает (RealType)0.5 * Cross.Length()
```

<a id="sym-1439704"></a>

## UE::Geometry::VectorUtil::Area

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 115 · function

```
RealType UE::Geometry::VectorUtil::Area(const TVector2<RealType> & V0,const TVector2<RealType> & V1,const TVector2<RealType> & V2)
```

AST · строки 115–121

```
117 Объявляет — TVector2<RealType> Edge1(V1 - V0);
118 Объявляет — TVector2<RealType> Edge2(V2 - V0);
119 Объявляет — RealType CrossZ = DotPerp(Edge1, Edge2);
120 Возвращает (RealType)0.5 * TMathUtil<RealType>::Abs(CrossZ)
```

<a id="sym-1439705"></a>

## UE::Geometry::VectorUtil::SignedArea

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 127 · function

```
RealType UE::Geometry::VectorUtil::SignedArea(const TVector2<RealType> & V0,const TVector2<RealType> & V1,const TVector2<RealType> & V2)
```

AST · строки 127–130

```
129 Возвращает ((RealType)0.5) * ((V0.X * V1.Y - V0.Y * V1.X) + (V1.X * V2.Y - V1.Y * V2.X) + (V2.X * V0.Y - V2.Y * V0.X))
```

<a id="sym-1439706"></a>

## UE::Geometry::VectorUtil::IsObtuse

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 136 · function

```
bool UE::Geometry::VectorUtil::IsObtuse(const TVector<RealType> & V1,const TVector<RealType> & V2,const TVector<RealType> & V3)
```

AST · строки 136–142

```
138 Объявляет — RealType a2 = DistanceSquared(V1, V2);
139 Объявляет — RealType b2 = DistanceSquared(V1, V3);
140 Объявляет — RealType c2 = DistanceSquared(V2, V3);
141 Возвращает (a2 + b2 < c2) || (b2 + c2 < a2) || (c2 + a2 < b2)
```

<a id="sym-1439707"></a>

## UE::Geometry::VectorUtil::NormalArea

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 149 · function

```
TVector<RealType> UE::Geometry::VectorUtil::NormalArea(const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2,RealType & AreaOut)
```

AST · строки 149–157

```
151 Объявляет — TVector<RealType> edge1(V1 - V0);
152 Объявляет — TVector<RealType> edge2(V2 - V0);
154 Объявляет — FVector3d vCross = edge2.Cross(edge1);
155 Записывает в AreaOut значение RealType(0.5) * Normalize(vCross)
156 Возвращает vCross
```

<a id="sym-1439708"></a>

## UE::Geometry::VectorUtil::EpsilonEqual

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 161 · function

```
bool UE::Geometry::VectorUtil::EpsilonEqual(RealType A,RealType B,RealType Epsilon)
```

AST · строки 161–164

```
163 Возвращает TMathUtil<RealType>::Abs(A - B) <= Epsilon
```

<a id="sym-1439709"></a>

## UE::Geometry::VectorUtil::EpsilonEqual

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 168 · function

```
bool UE::Geometry::VectorUtil::EpsilonEqual(const TVector2<RealType> & V0,const TVector2<RealType> & V1,RealType Epsilon)
```

AST · строки 168–171

```
170 Возвращает EpsilonEqual(V0.X, V1.X, Epsilon) && EpsilonEqual(V0.Y, V1.Y, Epsilon)
```

<a id="sym-1439710"></a>

## UE::Geometry::VectorUtil::EpsilonEqual

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 175 · function

```
bool UE::Geometry::VectorUtil::EpsilonEqual(const TVector<RealType> & V0,const TVector<RealType> & V1,RealType Epsilon)
```

AST · строки 175–178

```
177 Возвращает EpsilonEqual(V0.X, V1.X, Epsilon) && EpsilonEqual(V0.Y, V1.Y, Epsilon) && EpsilonEqual(V0.Z, V1.Z, Epsilon)
```

<a id="sym-1439711"></a>

## UE::Geometry::VectorUtil::EpsilonEqual

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 182 · function

```
bool UE::Geometry::VectorUtil::EpsilonEqual(const TVector4<RealType> & V0,const TVector4<RealType> & V1,RealType Epsilon)
```

AST · строки 182–185

```
184 Возвращает EpsilonEqual(V0.X, V1.X, Epsilon) && EpsilonEqual(V0.Y, V1.Y, Epsilon) && EpsilonEqual(V0.Z, V1.Z, Epsilon) && EpsilonEqual(V0.W, V1.W, Epsilon)
```

<a id="sym-1439712"></a>

## UE::Geometry::VectorUtil::Min3Index

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 190 · function

```
int UE::Geometry::VectorUtil::Min3Index(const ValueVecType & Vector3)
```

AST · строки 190–200

```
192 Если (Vector3[0] <= Vector3[1])
194   Возвращает Vector3[0] <= Vector3[2] ? 0 : 2
196 Иначе
198   Возвращает (Vector3[1] <= Vector3[2]) ? 1 : 2
```

<a id="sym-1439713"></a>

## UE::Geometry::VectorUtil::Max3Index

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 204 · function

```
int UE::Geometry::VectorUtil::Max3Index(const ValueVecType & Vector3)
```

AST · строки 204–214

```
206 Если (Vector3[0] >= Vector3[1])
208   Возвращает Vector3[0] >= Vector3[2] ? 0 : 2
210 Иначе
212   Возвращает (Vector3[1] >= Vector3[2]) ? 1 : 2
```

<a id="sym-1439714"></a>

## UE::Geometry::VectorUtil::MakePerpVectors

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 221 · function

```
void UE::Geometry::VectorUtil::MakePerpVectors(const TVector<RealType> & Normal,TVector<RealType> & OutPerp1,TVector<RealType> & OutPerp2)
```

AST · строки 221–246

```
224 Если (Normal.Z < (RealType)0)
226   Объявляет — RealType A = (RealType)1 / ((RealType)1 - Normal.Z);
227   Объявляет — RealType B = Normal.X * Normal.Y * A;
228   Записывает в OutPerp1.X значение (RealType)1 - Normal.X * Normal.X * A
229   Записывает в OutPerp1.Y значение -B
230   Записывает в OutPerp1.Z значение Normal.X
231   Записывает в OutPerp2.X значение B
232   Записывает в OutPerp2.Y значение Normal.Y * Normal.Y * A - (RealType)1
233   Записывает в OutPerp2.Z значение -Normal.Y
235 Иначе
237   Объявляет — RealType A = (RealType)1 / ((RealType)1 + Normal.Z);
238   Объявляет — RealType B = -Normal.X * Normal.Y * A;
239   Записывает в OutPerp1.X значение (RealType)1 - Normal.X * Normal.X * A
240   Записывает в OutPerp1.Y значение B
241   Записывает в OutPerp1.Z значение -Normal.X
242   Записывает в OutPerp2.X значение B
243   Записывает в OutPerp2.Y значение (RealType)1 - Normal.Y * Normal.Y * A
244   Записывает в OutPerp2.Z значение -Normal.Y
```

<a id="sym-1439715"></a>

## UE::Geometry::VectorUtil::MakePerpVector

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 252 · function

```
TVector<RealType> UE::Geometry::VectorUtil::MakePerpVector(const TVector<RealType> & Normal)
```

AST · строки 252–273

```
255 Объявляет — TVector<RealType> OutPerp1;
256 Если (Normal.Z < (RealType)0)
258   Объявляет — RealType A = (RealType)1 / ((RealType)1 - Normal.Z);
259   Объявляет — RealType B = Normal.X * Normal.Y * A;
260   Записывает в OutPerp1.X значение (RealType)1 - Normal.X * Normal.X * A
261   Записывает в OutPerp1.Y значение -B
262   Записывает в OutPerp1.Z значение Normal.X
264 Иначе
266   Объявляет — RealType A = (RealType)1 / ((RealType)1 + Normal.Z);
267   Объявляет — RealType B = -Normal.X * Normal.Y * A;
268   Записывает в OutPerp1.X значение (RealType)1 - Normal.X * Normal.X * A
269   Записывает в OutPerp1.Y значение B
270   Записывает в OutPerp1.Z значение -Normal.X
272 Возвращает OutPerp1
```

<a id="sym-1439716"></a>

## UE::Geometry::VectorUtil::MakePerpVector

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 279 · function

```
void UE::Geometry::VectorUtil::MakePerpVector(const TVector<RealType> & Normal,TVector<RealType> & OutPerp1)
```

AST · строки 279–282

```
281 Записывает в OutPerp1 значение MakePerpVector(Normal)
```

<a id="sym-1439717"></a>

## UE::Geometry::VectorUtil::PlaneAngleSignedD

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 290 · function

```
RealType UE::Geometry::VectorUtil::PlaneAngleSignedD(const TVector<RealType> & VFrom,const TVector<RealType> & VTo,const TVector<RealType> & PlaneN)
```

AST · строки 290–303

```
292 Объявляет — TVector<RealType> vFrom = VFrom - VFrom.Dot(PlaneN) * PlaneN;
293 Объявляет — TVector<RealType> vTo = VTo - VTo.Dot(PlaneN) * PlaneN;
294 Вызывает Normalize(vFrom)
295 Вызывает Normalize(vTo)
296 Объявляет — TVector<RealType> C = vFrom.Cross(vTo);
297 Если (C.SquaredLength() < TMathUtil<RealType>::ZeroTolerance)
299   Возвращает vFrom.Dot(vTo) < 0 ? (RealType)180 : (RealType)0
301 Объявляет — RealType fSign = C.Dot(PlaneN) < 0 ? (RealType)-1 : (RealType)1;
302 Возвращает (RealType)(fSign * AngleD(vFrom, vTo))
```

<a id="sym-1439718"></a>

## UE::Geometry::VectorUtil::PlaneAngleSignedR

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 310 · function

```
RealType UE::Geometry::VectorUtil::PlaneAngleSignedR(const TVector<RealType> & VFrom,const TVector<RealType> & VTo,const TVector<RealType> & PlaneN)
```

AST · строки 310–323

```
312 Объявляет — TVector<RealType> vFrom = VFrom - VFrom.Dot(PlaneN) * PlaneN;
313 Объявляет — TVector<RealType> vTo = VTo - VTo.Dot(PlaneN) * PlaneN;
314 Вызывает Normalize(vFrom)
315 Вызывает Normalize(vTo)
316 Объявляет — TVector<RealType> C = vFrom.Cross(vTo);
317 Если (C.SquaredLength() < TMathUtil<RealType>::ZeroTolerance)
319   Возвращает vFrom.Dot(vTo) < 0 ? TMathUtil<RealType>::Pi : (RealType)0
321 Объявляет — RealType fSign = C.Dot(PlaneN) < 0 ? (RealType)-1 : (RealType)1;
322 Возвращает (RealType)(fSign * AngleR(vFrom, vTo))
```

<a id="sym-1439719"></a>

## UE::Geometry::VectorUtil::VectorTanHalfAngle

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 330 · function

```
RealType UE::Geometry::VectorUtil::VectorTanHalfAngle(const TVector<RealType> & A,const TVector<RealType> & B)
```

AST · строки 330–336

```
332 Объявляет — RealType cosAngle = A.Dot(B);
333 Объявляет — RealType sqr = ((RealType)1 - cosAngle) / ((RealType)1 + cosAngle);
334 Записывает в sqr значение Clamp(sqr, (RealType)0, TMathUtil<RealType>::MaxReal)
335 Возвращает TMathUtil<RealType>::Sqrt(sqr)
```

<a id="sym-1439720"></a>

## UE::Geometry::VectorUtil::VectorTanHalfAngle

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 343 · function

```
RealType UE::Geometry::VectorUtil::VectorTanHalfAngle(const TVector2<RealType> & A,const TVector2<RealType> & B)
```

AST · строки 343–349

```
345 Объявляет — RealType cosAngle = A.Dot(B);
346 Объявляет — RealType sqr = ((RealType)1 - cosAngle) / ((RealType)1 + cosAngle);
347 Записывает в sqr значение Clamp(sqr, (RealType)0, TMathUtil<RealType>::MaxReal)
348 Возвращает TMathUtil<RealType>::Sqrt(sqr)
```

<a id="sym-1439721"></a>

## UE::Geometry::VectorUtil::VectorCot

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 357 · function

```
RealType UE::Geometry::VectorUtil::VectorCot(const TVector<RealType> & V1,const TVector<RealType> & V2)
```

AST · строки 357–372

```
360 Объявляет — RealType fDot = V1.Dot(V2);
361 Объявляет — RealType lensqr1 = V1.SquaredLength();
362 Объявляет — RealType lensqr2 = V2.SquaredLength();
363 Объявляет — RealType d = Clamp(lensqr1 * lensqr2 - fDot * fDot, (RealType)0.0, TMathUtil<RealType>::MaxReal);
364 Если (d < TMathUtil<RealType>::ZeroTolerance)
366   Возвращает (RealType)0
368 Иначе
370   Возвращает fDot / TMathUtil<RealType>::Sqrt(d)
```

<a id="sym-1439722"></a>

## UE::Geometry::VectorUtil::BarycentricCoords

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 381 · function

```
TVector<RealType> UE::Geometry::VectorUtil::BarycentricCoords(const TVector<RealType> & Point,const TVector<RealType> & V0,const TVector<RealType> & V1,const TVector<RealType> & V2)
```

AST · строки 381–397

```
383 Объявляет — TVector<RealType> kV02 = V0 - V2;
384 Объявляет — TVector<RealType> kV12 = V1 - V2;
385 Объявляет — TVector<RealType> kPV2 = Point - V2;
386 Объявляет — RealType fM00 = kV02.Dot(kV02);
387 Объявляет — RealType fM01 = kV02.Dot(kV12);
388 Объявляет — RealType fM11 = kV12.Dot(kV12);
389 Объявляет — RealType fR0 = kV02.Dot(kPV2);
390 Объявляет — RealType fR1 = kV12.Dot(kPV2);
391 Объявляет — RealType fDet = fM00 * fM11 - fM01 * fM01;
392 Объявляет — RealType fInvDet = 1.0 / fDet;
393 Объявляет — RealType fBary1 = (fM11 * fR0 - fM01 * fR1) * fInvDet;
394 Объявляет — RealType fBary2 = (fM00 * fR1 - fM01 * fR0) * fInvDet;
395 Объявляет — RealType fBary3 = 1.0 - fBary1 - fBary2;
396 Возвращает TVector<RealType>(fBary1, fBary2, fBary3)
```

<a id="sym-1439723"></a>

## UE::Geometry::VectorUtil::BarycentricCoords

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 406 · function

```
TVector<RealType> UE::Geometry::VectorUtil::BarycentricCoords(const TVector2<RealType> & Point,const TVector2<RealType> & V0,const TVector2<RealType> & V1,const TVector2<RealType> & V2)
```

AST · строки 406–422

```
408 Объявляет — TVector2<RealType> kV02 = V0 - V2;
409 Объявляет — TVector2<RealType> kV12 = V1 - V2;
410 Объявляет — TVector2<RealType> kPV2 = Point - V2;
411 Объявляет — RealType fM00 = kV02.Dot(kV02);
412 Объявляет — RealType fM01 = kV02.Dot(kV12);
413 Объявляет — RealType fM11 = kV12.Dot(kV12);
414 Объявляет — RealType fR0 = kV02.Dot(kPV2);
415 Объявляет — RealType fR1 = kV12.Dot(kPV2);
416 Объявляет — RealType fDet = fM00 * fM11 - fM01 * fM01;
417 Объявляет — RealType fInvDet = (RealType)1.0 / fDet;
418 Объявляет — RealType fBary1 = (fM11 * fR0 - fM01 * fR1) * fInvDet;
419 Объявляет — RealType fBary2 = (fM00 * fR1 - fM01 * fR0) * fInvDet;
420 Объявляет — RealType fBary3 = (RealType)1.0 - fBary1 - fBary2;
421 Возвращает TVector<RealType>(fBary1, fBary2, fBary3)
```

<a id="sym-1439724"></a>

## UE::Geometry::VectorUtil::UniformSampleTriangleBarycentricCoords

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 431 · function

```
TVector<RealType> UE::Geometry::VectorUtil::UniformSampleTriangleBarycentricCoords(RealType R1,RealType R2)
```

AST · строки 431–436

```
433 Вызывает checkSlow(R1 >= 0)
434 Объявляет — RealType SqrtR1 = FMath::Sqrt(R1);
435 Возвращает TVector<RealType>(1 - SqrtR1, SqrtR1 * (1 - R2), SqrtR1 * R2)
```

<a id="sym-1439725"></a>

## UE::Geometry::VectorUtil::UniformSampleTrianglePoint

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 445 · function

```
TVector<RealType> UE::Geometry::VectorUtil::UniformSampleTrianglePoint(RealType R1,RealType R2,const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & C)
```

AST · строки 445–454

```
448 Если (R1 + R2 > (RealType)1)
450   Записывает в R1 значение (RealType)1 - R1
451   Записывает в R2 значение (RealType)1 - R2
453 Возвращает A + R1 * (B - A) + R2 * (C - A)
```

<a id="sym-1439726"></a>

## UE::Geometry::VectorUtil::UniformSampleTrianglePoint

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 463 · function

```
TVector2<RealType> UE::Geometry::VectorUtil::UniformSampleTrianglePoint(RealType R1,RealType R2,const TVector2<RealType> & A,const TVector2<RealType> & B,const TVector2<RealType> & C)
```

AST · строки 463–472

```
466 Если (R1 + R2 > (RealType)1)
468   Записывает в R1 значение (RealType)1 - R1
469   Записывает в R2 значение (RealType)1 - R2
471 Возвращает A + R1 * (B - A) + R2 * (C - A)
```

<a id="sym-1439727"></a>

## UE::Geometry::VectorUtil::TriSolidAngle

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 478 · function

```
RealType UE::Geometry::VectorUtil::TriSolidAngle(TVector<RealType> A,TVector<RealType> B,TVector<RealType> C,const TVector<RealType> & P)
```

AST · строки 478–489

```
481 Обновляет A операцией -= с P
482 Обновляет B операцией -= с P
483 Обновляет C операцией -= с P
484 Объявляет — RealType la = A.Length(), lb = B.Length(), lc = C.Length();
485 Объявляет — RealType top = (la * lb * lc) + A.Dot(B) * lc + B.Dot(C) * la + C.Dot(A) * lb;
486 Объявляет — RealType bottom = A.X * (B.Y * C.Z - C.Y * B.Z) - A.Y * (B.X * C.Z - C.X * B.Z) + A.Z * (B.X * C.Y - C.X * B.Y);
488 Возвращает RealType(-2.0) * atan2(bottom, top)
```

<a id="sym-1439728"></a>

## UE::Geometry::VectorUtil::TriGradient

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 498 · function

```
TVector<RealType> UE::Geometry::VectorUtil::TriGradient(TVector<RealType> Vi,TVector<RealType> Vj,TVector<RealType> Vk,RealType fi,RealType fj,RealType fk)
```

AST · строки 498–516

```
501 Объявляет — TVector<RealType> Centroid = (Vi + Vj + Vk) / (RealType)3;
502 Обновляет Vi операцией -= с Centroid
502 Обновляет Vj операцией -= с Centroid
502 Обновляет Vk операцией -= с Centroid
504 Объявляет — TVector<RealType> Normal = VectorUtil::Normal<RealType>(Vi, Vj, Vk);
505 Объявляет — TVector<RealType> Perp0, Perp1;
506 Вызывает VectorUtil::MakePerpVectors<RealType>(Normal, Perp0, Perp1)
508 Объявляет — TVector2<RealType> vi(Vi.Dot(Perp0), Vi.Dot(Perp1));
509 Объявляет — TVector2<RealType> vj(Vj.Dot(Perp0), Vj.Dot(Perp1));
510 Объявляет — TVector2<RealType> vk(Vk.Dot(Perp0), Vk.Dot(Perp1));
512 Объявляет — TVector2<RealType> GradX = (fj-fi)*PerpCW(vi-vk) + (fk-fi)*PerpCW(vj-vi);
514 Объявляет — RealType AreaScale = (RealType)1 / ((RealType)2 * VectorUtil::Area<RealType>(Vi, Vj, Vk));
515 Возвращает AreaScale * (GradX.X * Perp0 + GradX.Y * Perp1)
```

<a id="sym-1439729"></a>

## UE::Geometry::VectorUtil::OpeningAngleD

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 524 · function

```
RealType UE::Geometry::VectorUtil::OpeningAngleD(const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & P)
```

AST · строки 524–527

```
526 Возвращает AngleD(Normalized(A - P), Normalized(B - P))
```

<a id="sym-1439730"></a>

## UE::Geometry::VectorUtil::OpeningAngleR

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 533 · function

```
RealType UE::Geometry::VectorUtil::OpeningAngleR(const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & P)
```

AST · строки 533–536

```
535 Возвращает AngleR(Normalized(A - P), Normalized(B - P))
```

<a id="sym-1439731"></a>

## UE::Geometry::VectorUtil::TriangleInternalAngles

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 542 · function

```
TVector<RealType> UE::Geometry::VectorUtil::TriangleInternalAngles(const TVector<RealType> A,const TVector<RealType> B,const TVector<RealType> & C)
```

AST · строки 542–552

```
544 Объявляет — const TVector<RealType> ABhat = Normalized(B - A);
545 Объявляет — const TVector<RealType> BChat = Normalized(C - B);
546 Объявляет — const TVector<RealType> AChat = Normalized(C - A);
547 Возвращает FVector3d( AngleR(ABhat, AChat), AngleR(-ABhat, BChat), AngleR(AChat, BChat) )
```

<a id="sym-1439732"></a>

## UE::Geometry::VectorUtil::OrientedDihedralAngle

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 561 · function

```
RealType UE::Geometry::VectorUtil::OrientedDihedralAngle(const TVector<RealType> & Normal0,const TVector<RealType> & Normal1,const TVector<RealType> & Edge)
```

AST · строки 561–564

```
563 Возвращает FMath::Atan2( Edge | (Normal0 ^ Normal1), Normal0 | Normal1 )
```

<a id="sym-1439733"></a>

## UE::Geometry::VectorUtil::Circumcenter

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 570 · function

```
TVector2<RealType> UE::Geometry::VectorUtil::Circumcenter(TVector2<RealType> A,TVector2<RealType> B,const TVector2<RealType> & C,RealType Epsilon=TMathUtilConstants<RealType>::Epsilon)
```

AST · строки 570–590

```
573 Объявляет — TVector2<RealType> AB = B - A;
574 Объявляет — TVector2<RealType> AC = C - A;
576 Объявляет — RealType Denom = 2 * DotPerp(AB,AC);
577 Если (FMath::Abs(Denom) <= Epsilon)
581   Возвращает A + (AB + AC) * RealType(1.0/3.0)
583 Объявляет — RealType ABLenSq = AB.SquaredLength();
584 Объявляет — RealType ACLenSq = AC.SquaredLength();
585 Объявляет — TVector2<RealType> Center( A.X + (AC.Y * ABLenSq - AB.Y * ACLenSq) / Denom, A.Y + (AB.X * ACLenSq - AC.X * ABLenSq) / Denom );
589 Возвращает Center
```

<a id="sym-1439734"></a>

## UE::Geometry::VectorUtil::TriangleRegularity

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 597 · function

```
RealType UE::Geometry::VectorUtil::TriangleRegularity(const TVector<RealType> & A,const TVector<RealType> & B,const TVector<RealType> & C)
```

AST · строки 597–609

```
599 Объявляет — const RealType EAB = (A - B).Length();
600 Объявляет — const RealType EBC = (B - C).Length();
601 Объявляет — const RealType ECA = (C - A).Length();
603 Объявляет — const RealType SP = RealType(0.5) * (EAB + EBC + ECA);
604 Объявляет — const RealType Area = FMath::Sqrt(FMath::Max(RealType(0.), SP * (SP - EAB) * (SP - EBC) * (SP - ECA)));
605 Объявляет — const RealType IncircleRadius = Area / SP;
606 Объявляет — const RealType CircumcircleRadius = EAB * EBC * ECA / (RealType(4.) * Area);
608 Возвращает IncircleRadius / CircumcircleRadius
```

<a id="sym-1439735"></a>

## UE::Geometry::VectorUtil::BitangentSign

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 615 · function

```
RealType UE::Geometry::VectorUtil::BitangentSign(const TVector<RealType> & NormalIn,const TVector<RealType> & TangentIn,const TVector<RealType> & BitangentIn)
```

AST · строки 615–623

```
618 Объявляет — RealType Cross00 = BitangentIn.Y*NormalIn.Z - BitangentIn.Z*NormalIn.Y;
619 Объявляет — RealType Cross10 = BitangentIn.Z*NormalIn.X - BitangentIn.X*NormalIn.Z;
620 Объявляет — RealType Cross20 = BitangentIn.X*NormalIn.Y - BitangentIn.Y*NormalIn.X;
621 Объявляет — RealType Determinant = TangentIn.X*Cross00 + TangentIn.Y*Cross10 + TangentIn.Z*Cross20;
622 Возвращает (Determinant < 0) ? (RealType)-1 : (RealType)1
```

<a id="sym-1439736"></a>

## UE::Geometry::VectorUtil::Bitangent

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 629 · function

```
TVector<RealType> UE::Geometry::VectorUtil::Bitangent(const TVector<RealType> & NormalIn,const TVector<RealType> & TangentIn,RealType BitangentSign)
```

AST · строки 629–635

```
631 Возвращает BitangentSign * TVector<RealType>( NormalIn.Y*TangentIn.Z - NormalIn.Z*TangentIn.Y, NormalIn.Z*TangentIn.X - NormalIn.X*TangentIn.Z, NormalIn.X*TangentIn.Y - NormalIn.Y*TangentIn.X)
```

<a id="sym-1439737"></a>

## UE::Geometry::VectorUtil::TangentFromBitangent

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 641 · function

```
TVector<RealType> UE::Geometry::VectorUtil::TangentFromBitangent(const TVector<RealType> & NormalIn,const TVector<RealType> & BitangentIn)
```

Возвращает результат BitangentIn.Cross с аргументами NormalIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает BitangentIn.Cross(NormalIn)
```

<a id="sym-1439738"></a>

## UE::Geometry::VectorUtil::BitangentFromTangent

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 650 · function

```
TVector<RealType> UE::Geometry::VectorUtil::BitangentFromTangent(const TVector<RealType> & NormalIn,const TVector<RealType> & TangentIn)
```

Возвращает результат NormalIn.Cross с аргументами TangentIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает NormalIn.Cross(TangentIn)
```

<a id="sym-1439739"></a>

## UE::Geometry::VectorUtil::AspectRatio

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 656 · function

```
double UE::Geometry::VectorUtil::AspectRatio(const FVector3d & v1,const FVector3d & v2,const FVector3d & v3)
```

AST · строки 656–661

```
658 Объявляет — double a = Distance(v1, v2), b = Distance(v2, v3), c = Distance(v3, v1);
659 Объявляет — double s = (a + b + c) / 2.0;
660 Возвращает (a * b * c) / (8.0 * (s - a) * (s - b) * (s - c))
```

<a id="sym-1439740"></a>

## UE::Geometry::VectorUtil::TransformNormal

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 665 · function

```
TVector<RealType> UE::Geometry::VectorUtil::TransformNormal(const TTransform<RealType> & Transform,const TVector<RealType> & Normal)
```

AST · строки 665–671

```
667 Объявляет — const TVector<RealType>& S = Transform.GetScale3D();
668 Объявляет — RealType DetSign = FMathd::SignNonZero(S.X * S.Y * S.Z);
669 Объявляет — TVector<RealType> SafeInvS(S.Y * S.Z * DetSign, S.X * S.Z * DetSign, S.X * S.Y * DetSign);
670 Возвращает Transform.TransformVectorNoScale(Normalized(SafeInvS * Normal))
```

<a id="sym-1439741"></a>

## UE::Geometry::VectorUtil::InverseTransformNormal

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 675 · function

```
TVector<RealType> UE::Geometry::VectorUtil::InverseTransformNormal(const TTransform<RealType> & Transform,const TVector<RealType> & Normal)
```

AST · строки 675–678

```
677 Возвращает Normalized(Transform.GetScale3D() * Transform.InverseTransformVectorNoScale(Normal))
```

<a id="sym-1439742"></a>

## UE::Geometry::SnapToIncrement

Source/Runtime/GeometryCore/Public/VectorUtil.h, строка 689 · function

```
RealType UE::Geometry::SnapToIncrement(RealType Value,RealType Increment,RealType Offset=0)
```

AST · строки 689–705

```
691 Если (!FMath::IsFinite(Value))
693   Возвращает (RealType)0
695 Обновляет Value операцией -= с Offset
696 Объявляет — RealType ValueSign = FMath::Sign(Value);
697 Записывает в Value значение FMath::Abs(Value)
698 Объявляет — int64 IntegerIncrement = (int64)(Value / Increment);
699 Объявляет — RealType Remainder = (RealType)fmod(Value, Increment);
700 Если (Remainder > Increment / 2.0)
702   Операция — ++IntegerIncrement
704 Возвращает ValueSign * (RealType)IntegerIncrement * Increment + Offset
```

<a id="sym-1439743"></a>

## UE::Geometry::FVertexConnectedComponents::FVertexConnectedComponents

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 26 · function

```
UE::Geometry::FVertexConnectedComponents::FVertexConnectedComponents()
```

Передаёт управление Init с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Init(0)
```

<a id="sym-1439744"></a>

## UE::Geometry::FVertexConnectedComponents::FVertexConnectedComponents

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 31 · function

```
UE::Geometry::FVertexConnectedComponents::FVertexConnectedComponents(int32 MaxVertexID)
```

Передаёт управление Init с аргументами MaxVertexID. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Init(MaxVertexID)
```

<a id="sym-1439745"></a>

## UE::Geometry::FVertexConnectedComponents::Init

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 36 · function

```
void UE::Geometry::FVertexConnectedComponents::Init(int32 MaxVertexID)
```

Передаёт управление DisjointSet.Init с аргументами MaxVertexID. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает DisjointSet.Init(MaxVertexID)
```

<a id="sym-1439746"></a>

## UE::Geometry::FVertexConnectedComponents::Init

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 42 · function

```
void UE::Geometry::FVertexConnectedComponents::Init(const TriangleMeshType & Mesh)
```

AST · строки 42–45

```
44 Вызывает DisjointSet.Init(Mesh.MaxVertexID(), [&Mesh](int32 VID) -> bool { return Mesh.IsVertex(VID); })
```

<a id="sym-1439747"></a>

## UE::Geometry::FVertexConnectedComponents::Init::__anon189d2d170102

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 44 · function

```
bool UE::Geometry::FVertexConnectedComponents::Init::__anon189d2d170102(int32 VID)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [&Mesh]
44 Возвращает Mesh.IsVertex(VID)
```

<a id="sym-1439748"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectTriangles

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 48 · function

```
void UE::Geometry::FVertexConnectedComponents::ConnectTriangles(const TriangleMeshType & Mesh)
```

AST · строки 48–59

```
50 Цикл — for (int32 TID = 0; TID < Mesh.MaxTriangleID(); TID++)
52   Если (Mesh.IsTriangle(TID))
54     Объявляет — FIndex3i Triangle = Mesh.GetTriangle(TID);
55     Вызывает DisjointSet.Union(Triangle[0], Triangle[1])
56     Вызывает DisjointSet.Union(Triangle[1], Triangle[2])
```

<a id="sym-1439749"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectTriangles

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 62 · function

```
void UE::Geometry::FVertexConnectedComponents::ConnectTriangles(TArrayView<const TriangleType> Triangles)
```

AST · строки 62–69

```
64 Перебор — for (const TriangleType& Triangle : Triangles)
66   Вызывает DisjointSet.Union(Triangle[0], Triangle[1])
67   Вызывает DisjointSet.Union(Triangle[1], Triangle[2])
```

<a id="sym-1439750"></a>

## UE::Geometry::FVertexConnectedComponents::__anon189d2d170202

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 81 · function

```
UE::Geometry::FVertexConnectedComponents::__anon189d2d170202(int32)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Возвращает true
```

<a id="sym-1439751"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectVerticesToNearestDifferentComponent

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 81 · function

```
void UE::Geometry::FVertexConnectedComponents::ConnectVerticesToNearestDifferentComponent(const TMeshAABBTree3<TriangleMeshType> & MeshSpatial,double DistanceThreshold,TFunctionRef<bool (int32)> VertexIDFilter=[](int32){},int32 KeepSizeThreshold=0)
```

AST · строки 81–118

```
83 Объявляет — const TriangleMeshType* Mesh = MeshSpatial.GetMesh();
85 Цикл — for (int32 VID = 0; VID < Mesh->MaxVertexID(); VID++)
87   Если (!Mesh->IsVertex(VID) || !VertexIDFilter(VID))
89     Переходит к следующей итерации — continue;
91   Объявляет — int32 SetID = DisjointSet.Find(VID);
92   Если (KeepSizeThreshold > 0 && DisjointSet.Sizes[SetID] < KeepSizeThreshold)
94     Переходит к следующей итерации — continue;
97   Объявляет — FVector3d Pt = Mesh->GetVertex(VID);
98   Объявляет — double NearestDistSqr;
99   Объявляет — IMeshSpatial::FQueryOptions Options;
100   Записывает в Options.MaxDistance значение DistanceThreshold
101   Записывает в Options.TriangleFilterF значение [this, Mesh, SetID](int32 TriID) -> bool { FIndex3i Triangle = Mesh->GetTriangle(TriID); // Accept only triangles where at least one vertex is in a different component return DisjointSet.Find(Triangle[0]) != SetID || DisjointSet.Find(Triangle[1]) != SetID || DisjointSet.Find(Triangle[2]) != SetID; }
109   Объявляет — int32 NearestTriID = MeshSpatial.FindNearestTriangle(Pt, NearestDistSqr, Options);
110   Если (NearestTriID >= 0)
112     Объявляет — FIndex3i Triangle = Mesh->GetTriangle(NearestTriID);
113     Вызывает DisjointSet.Union(VID, Triangle[0])
114     Вызывает DisjointSet.Union(VID, Triangle[1])
115     Вызывает DisjointSet.Union(VID, Triangle[2])
```

<a id="sym-1439752"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectVerticesToNearestDifferentComponent::__anon189d2d170302

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 102 · function

```
bool UE::Geometry::FVertexConnectedComponents::ConnectVerticesToNearestDifferentComponent::__anon189d2d170302(int32 TriID)
```

Лямбда AST · строки 102–108

```
101 Захват лямбды — [this, Mesh, SetID]
103 Объявляет — FIndex3i Triangle = Mesh->GetTriangle(TriID);
105 Возвращает DisjointSet.Find(Triangle[0]) != SetID || DisjointSet.Find(Triangle[1]) != SetID || DisjointSet.Find(Triangle[2]) != SetID
```

<a id="sym-1439753"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectCloseFilteredVertices

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 127 · function

```
void UE::Geometry::FVertexConnectedComponents::ConnectCloseFilteredVertices(const TriangleMeshType & Mesh,double CloseVertexThreshold,TFunctionRef<bool (int32)> VertexIDFilter,int32 KeepSizeThreshold=0)
```

AST · строки 127–154

```
129 Объявляет — TPointHashGrid3d<int32> VertexHash(CloseVertexThreshold * 3, -1);
130 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); VID++)
132   Если (!Mesh.IsVertex(VID) || !VertexIDFilter(VID))
134     Переходит к следующей итерации — continue;
136   Объявляет — int32 SetID = DisjointSet.Find(VID);
137   Если (KeepSizeThreshold > 0 && DisjointSet.Sizes[SetID] < KeepSizeThreshold)
139     Переходит к следующей итерации — continue;
142   Объявляет — int32 MaxSetSize = Mesh.VertexCount();
143   Объявляет — FVector3d Pt = Mesh.GetVertex(VID);
144   Вызывает VertexHash.EnumeratePointsInBall(Pt, CloseVertexThreshold, [&Mesh, Pt](int32 OtherVID) { return DistanceSquared(Pt, Mesh.GetVertex(OtherVID)); }, [this, SetID, MaxSetSize](const int32& NbrVID, double DistSq) { int32 UnionSetID = DisjointSet.Union(SetID, NbrVID); return DisjointSet.Sizes[UnionSetID] < MaxSetSize; // stop iterating if all vertices are in the same component })
152   Вызывает VertexHash.InsertPointUnsafe(VID, Pt)
```

<a id="sym-1439754"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectCloseFilteredVertices::__anon189d2d170402

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 145 · function

```
UE::Geometry::FVertexConnectedComponents::ConnectCloseFilteredVertices::__anon189d2d170402(int32 OtherVID)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [&Mesh, Pt]
146 Возвращает DistanceSquared(Pt, Mesh.GetVertex(OtherVID))
```

<a id="sym-1439755"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectCloseFilteredVertices::__anon189d2d170502

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 148 · function

```
UE::Geometry::FVertexConnectedComponents::ConnectCloseFilteredVertices::__anon189d2d170502(const int32& NbrVID, double DistSq)
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [this, SetID, MaxSetSize]
149 Объявляет — int32 UnionSetID = DisjointSet.Union(SetID, NbrVID);
150 Возвращает DisjointSet.Sizes[UnionSetID] < MaxSetSize
```

<a id="sym-1439756"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectCloseVertices

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 162 · function

```
void UE::Geometry::FVertexConnectedComponents::ConnectCloseVertices(const TriangleMeshType & Mesh,double CloseVertexThreshold,int32 KeepSizeThreshold=0)
```

AST · строки 162–165

```
164 Вызывает ConnectCloseFilteredVertices(Mesh, CloseVertexThreshold, [&Mesh](int32 VID)->bool {return true;}, KeepSizeThreshold)
```

<a id="sym-1439757"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectCloseVertices::__anon189d2d170602

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 164 · function

```
bool UE::Geometry::FVertexConnectedComponents::ConnectCloseVertices::__anon189d2d170602(int32 VID)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&Mesh]
164 Возвращает true
```

<a id="sym-1439758"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectOverlappingComponents

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 170 · function

```
void UE::Geometry::FVertexConnectedComponents::ConnectOverlappingComponents(const TriangleMeshType & Mesh,int32 KeepSizeThreshold=0)
```

AST · строки 170–203

```
172 Объявляет — TMap<int32, FAxisAlignedBox3d> SetIDToBounds;
173 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); VID++)
175   Если (!Mesh.IsVertex(VID))
177     Переходит к следующей итерации — continue;
179   Объявляет — int32 SetID = DisjointSet.Find(VID);
180   Если (KeepSizeThreshold > 0 && DisjointSet.Sizes[SetID] < KeepSizeThreshold)
182     Переходит к следующей итерации — continue;
184   Объявляет — FVector3d Pt = Mesh.GetVertex(VID);
185   Объявляет — FAxisAlignedBox3d& Bounds = SetIDToBounds.FindOrAdd(SetID, FAxisAlignedBox3d::Empty());
186   Вызывает Bounds.Contain(Pt)
189 Цикл — for (auto It = SetIDToBounds.CreateConstIterator(); It; ++It)
191   Объявляет — auto NextIt = It;
193   Операция — ++NextIt
194   Цикл — for (; NextIt; ++NextIt)
197     Если (It.Value().Intersects(NextIt.Value()))
199       Вызывает DisjointSet.Union(It.Key(), NextIt.Key())
```

<a id="sym-1439759"></a>

## UE::Geometry::FVertexConnectedComponents::HasMultipleComponents

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 206 · function

```
bool UE::Geometry::FVertexConnectedComponents::HasMultipleComponents(const TriangleMeshType & Mesh,int32 KeepSizeThreshold=0)
```

AST · строки 206–230

```
208 Объявляет — int32 FoundComponent = -1;
209 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); VID++)
211   Если (!Mesh.IsVertex(VID))
213     Переходит к следующей итерации — continue;
215   Объявляет — int32 SetID = DisjointSet.Find(VID);
216   Если (KeepSizeThreshold > 0 && DisjointSet.Sizes[SetID] < KeepSizeThreshold)
218     Переходит к следующей итерации — continue;
220   Если (FoundComponent == -1)
222     Записывает в FoundComponent значение SetID
224   Иначе
224     Если (FoundComponent != SetID)
226       Возвращает true
229 Возвращает false
```

<a id="sym-1439760"></a>

## UE::Geometry::FVertexConnectedComponents::HasMultipleComponents

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 232 · function

```
bool UE::Geometry::FVertexConnectedComponents::HasMultipleComponents(int32 MaxVID,int32 KeepSizeThreshold=0)
```

AST · строки 232–252

```
234 Объявляет — int32 FoundComponent = -1;
235 Цикл — for (int32 VID = 0; VID < MaxVID; VID++)
237   Объявляет — int32 SetID = DisjointSet.Find(VID);
238   Если (KeepSizeThreshold > 0 && DisjointSet.Sizes[SetID] < KeepSizeThreshold)
240     Переходит к следующей итерации — continue;
242   Если (FoundComponent == -1)
244     Записывает в FoundComponent значение SetID
246   Иначе
246     Если (FoundComponent != SetID)
248       Возвращает true
251 Возвращает false
```

<a id="sym-1439761"></a>

## UE::Geometry::FVertexConnectedComponents::MakeComponentMap

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 256 · function

```
TMap<int32,int32> UE::Geometry::FVertexConnectedComponents::MakeComponentMap(const TriangleMeshType & Mesh,int32 KeepSizeThreshold=0)
```

AST · строки 256–277

```
258 Объявляет — TMap<int32, int32> ComponentMap;
259 Объявляет — int32 CurrentIdx = 0;
260 Цикл — for (int32 VID = 0; VID < Mesh.MaxVertexID(); VID++)
262   Если (!Mesh.IsVertex(VID))
264     Переходит к следующей итерации — continue;
266   Объявляет — int32 SetID = DisjointSet.Find(VID);
267   Если (KeepSizeThreshold > 0 && DisjointSet.Sizes[SetID] < KeepSizeThreshold)
269     Переходит к следующей итерации — continue;
271   Если (!ComponentMap.Contains(SetID))
273     Вызывает ComponentMap.Add(SetID, CurrentIdx++)
276 Возвращает ComponentMap
```

<a id="sym-1439762"></a>

## UE::Geometry::FVertexConnectedComponents::MakeComponentMap

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 279 · function

```
TMap<int32,int32> UE::Geometry::FVertexConnectedComponents::MakeComponentMap(int32 MaxVID,int32 KeepSizeThreshold=0)
```

AST · строки 279–296

```
281 Объявляет — TMap<int32, int32> ComponentMap;
282 Объявляет — int32 CurrentIdx = 0;
283 Цикл — for (int32 VID = 0; VID < MaxVID; VID++)
285   Объявляет — int32 SetID = DisjointSet.Find(VID);
286   Если (KeepSizeThreshold > 0 && DisjointSet.Sizes[SetID] < KeepSizeThreshold)
288     Переходит к следующей итерации — continue;
290   Если (!ComponentMap.Contains(SetID))
292     Вызывает ComponentMap.Add(SetID, CurrentIdx++)
295 Возвращает ComponentMap
```

<a id="sym-1439763"></a>

## UE::Geometry::FVertexConnectedComponents::MakeContiguousComponentsArray

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 299 · function

```
TArray<int32> UE::Geometry::FVertexConnectedComponents::MakeContiguousComponentsArray(int32 MaxVID)
```

AST · строки 299–329

```
301 Объявляет — TMap<int32, int32> ComponentLoc;
302 Объявляет — TArray<int32> Contiguous;
303 Вызывает Contiguous.SetNum(MaxVID)
304 Объявляет — int32 LastSingleEntryIdx = MaxVID;
305 Объявляет — int32 FirstUnusedIdx = 0;
306 Цикл — for (int32 VID = 0; VID < MaxVID; VID++)
308   Объявляет — int32 SetID = DisjointSet.Find(VID);
309   Объявляет — int32 SetSize = DisjointSet.Sizes[SetID];
310   Если (SetSize == 1)
312     Операция — LastSingleEntryIdx--
313     Записывает в Contiguous[LastSingleEntryIdx] значение VID
314     Переходит к следующей итерации — continue;
316   Объявляет — int32* Loc = ComponentLoc.Find(SetID);
317   Если (Loc)
319     Записывает в Contiguous[(*Loc)++] значение VID
321   Иначе
323     Записывает в Contiguous[FirstUnusedIdx] значение VID
324     Вызывает ComponentLoc.Add(SetID, FirstUnusedIdx + 1)
325     Обновляет FirstUnusedIdx операцией += с SetSize
328 Возвращает Contiguous
```

<a id="sym-1439764"></a>

## UE::Geometry::FVertexConnectedComponents::EnumerateContiguousComponentsFromArray

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 335 · function

```
bool UE::Geometry::FVertexConnectedComponents::EnumerateContiguousComponentsFromArray(const TArray<int32> & ContiguousComponentsArray,TFunctionRef<bool (int32,TArrayView<const int32>)> ProcessComponentFn)
```

AST · строки 335–354

```
337 Цикл — for (int32 ContigStart = 0, NextStart = -1; ContigStart < ContiguousComponentsArray.Num(); ContigStart = NextStart)
339   Объявляет — int32 ComponentID = GetComponent(ContiguousComponentsArray[ContigStart]);
340   Объявляет — int32 ComponentSize = GetComponentSize(ComponentID);
341   Записывает в NextStart значение ContigStart + ComponentSize
342   Если (!ensure(NextStart <= ContiguousComponentsArray.Num()))
344     Возвращает false
346   Объявляет — TArrayView<const int32> ComponentView(ContiguousComponentsArray.GetData() + ContigStart, ComponentSize);
347   Объявляет — bool bContinue = ProcessComponentFn(ComponentID, ComponentView);
348   Если (!bContinue)
350     Возвращает false
353 Возвращает true
```

<a id="sym-1439765"></a>

## UE::Geometry::FVertexConnectedComponents::GetComponent

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 357 · function

```
int32 UE::Geometry::FVertexConnectedComponents::GetComponent(int32 VertexID)
```

Возвращает результат DisjointSet.Find с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает DisjointSet.Find(VertexID)
```

<a id="sym-1439766"></a>

## UE::Geometry::FVertexConnectedComponents::GetComponentThreadsafe

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 364 · function

```
int32 UE::Geometry::FVertexConnectedComponents::GetComponentThreadsafe(int32 VertexID) const
```

Возвращает результат DisjointSet.FindWithoutCollapse с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает DisjointSet.FindWithoutCollapse(VertexID)
```

<a id="sym-1439767"></a>

## UE::Geometry::FVertexConnectedComponents::GetComponentSize

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 369 · function

```
int32 UE::Geometry::FVertexConnectedComponents::GetComponentSize(int32 VertexID) const
```

Возвращает результат DisjointSet.GetSize с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает DisjointSet.GetSize(VertexID)
```

<a id="sym-1439768"></a>

## UE::Geometry::FVertexConnectedComponents::GetComponent

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 376 · function

```
int32 UE::Geometry::FVertexConnectedComponents::GetComponent(const TriangleType & Triangle)
```

Возвращает результат GetComponent с аргументами Triangle[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает GetComponent(Triangle[0])
```

<a id="sym-1439769"></a>

## UE::Geometry::FVertexConnectedComponents::ConnectVertices

Source/Runtime/GeometryCore/Public/VertexConnectedComponents.h, строка 381 · function

```
void UE::Geometry::FVertexConnectedComponents::ConnectVertices(int32 VertexID0,int32 VertexID1)
```

Передаёт управление DisjointSet.Union с аргументами VertexID0, VertexID1. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает DisjointSet.Union(VertexID0, VertexID1)
```

<a id="sym-1439770"></a>

## UE::Geometry::TIndexedWeightMap::Num

Source/Runtime/GeometryCore/Public/WeightMapTypes.h, строка 26 · function

```
int32 UE::Geometry::TIndexedWeightMap::Num() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Values.Num()
```

<a id="sym-1439771"></a>

## UE::Geometry::TIndexedWeightMap::SetNum

Source/Runtime/GeometryCore/Public/WeightMapTypes.h, строка 28 · function

```
void UE::Geometry::TIndexedWeightMap::SetNum(int32 NewNum)
```

Передаёт управление Values.SetNum с аргументами NewNum. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Values.SetNum(NewNum)
```

<a id="sym-1439772"></a>

## UE::Geometry::TIndexedWeightMap::GetValueUnsafe

Source/Runtime/GeometryCore/Public/WeightMapTypes.h, строка 33 · function

```
RealType UE::Geometry::TIndexedWeightMap::GetValueUnsafe(int32 Index) const
```

Возвращает результат индексирования Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 33–36

```
35 Возвращает Values[Index]
```

<a id="sym-1439773"></a>

## UE::Geometry::TIndexedWeightMap::GetValue

Source/Runtime/GeometryCore/Public/WeightMapTypes.h, строка 38 · function

```
RealType UE::Geometry::TIndexedWeightMap::GetValue(int32 Index) const
```

AST · строки 38–41

```
40 Возвращает (Index >= 0 && Index < Values.Num()) ? Values[Index] : DefaultValue
```

<a id="sym-1439774"></a>

## UE::Geometry::TIndexedWeightMap::GetInterpValueUnsafe

Source/Runtime/GeometryCore/Public/WeightMapTypes.h, строка 43 · function

```
RealType UE::Geometry::TIndexedWeightMap::GetInterpValueUnsafe(const FIndex3i & Indices,const FVector3d & BaryCoords) const
```

AST · строки 43–48

```
45 Возвращает (RealType)((double)Values[Indices.A] * BaryCoords.X + (double)Values[Indices.B] * BaryCoords.Y + (double)Values[Indices.C] * BaryCoords.Z)
```

<a id="sym-1439775"></a>

## UE::Geometry::TIndexedWeightMap::GetInterpValue

Source/Runtime/GeometryCore/Public/WeightMapTypes.h, строка 50 · function

```
RealType UE::Geometry::TIndexedWeightMap::GetInterpValue(const FIndex3i & Indices,const FVector3d & BaryCoords) const
```

AST · строки 50–57

```
52 Объявляет — RealType A = GetValue(Indices.A);
53 Объявляет — RealType B = GetValue(Indices.B);
54 Объявляет — RealType C = GetValue(Indices.C);
56 Возвращает (RealType)((double)A*BaryCoords.X + (double)B*BaryCoords.Y + (double)C*BaryCoords.Z)
```

<a id="sym-1439776"></a>

## UE::Geometry::TIndexedWeightMap::InvertWeightMap

Source/Runtime/GeometryCore/Public/WeightMapTypes.h, строка 59 · function

```
void UE::Geometry::TIndexedWeightMap::InvertWeightMap(TInterval1<RealType> Range=TInterval1<RealType> ((RealType)0,(RealType)1.0))
```

AST · строки 59–66

```
61 Объявляет — int32 Num = Values.Num();
62 Цикл — for (int32 k = 0; k < Num; ++k)
64   Записывает в Values[k] значение Range.Clamp((Range.Max - (Values[k] - Range.Min)))
```

<a id="sym-1439777"></a>

## FMeshChange::FMeshChange

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 10 · prototype

```
FMeshChange::FMeshChange()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439778"></a>

## FMeshChange::FMeshChange

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 12 · function

```
FMeshChange::FMeshChange(TUniquePtr<FDynamicMeshChange> DynamicMeshChangeIn)
```

AST · строки 12–15

```
14 Записывает в DynamicMeshChange значение MoveTemp(DynamicMeshChangeIn)
```

<a id="sym-1439779"></a>

## FMeshChange::~FMeshChange

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 17 · prototype

```
FMeshChange::~FMeshChange()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1439780"></a>

## FMeshChange::Apply

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 19 · function

```
void FMeshChange::Apply(UObject * Object)
```

AST · строки 19–28

```
21 Объявляет — IMeshCommandChangeTarget* ChangeTarget = CastChecked<IMeshCommandChangeTarget>(Object);
22 Вызывает ChangeTarget->ApplyChange(this, false)
24 Если (OnChangeAppliedFunc)
26   Вызывает OnChangeAppliedFunc(this, Object, true)
```

<a id="sym-1439781"></a>

## FMeshChange::Revert

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 30 · function

```
void FMeshChange::Revert(UObject * Object)
```

AST · строки 30–39

```
32 Объявляет — IMeshCommandChangeTarget* ChangeTarget = CastChecked<IMeshCommandChangeTarget>(Object);
33 Вызывает ChangeTarget->ApplyChange(this, true)
35 Если (OnChangeAppliedFunc)
37   Вызывает OnChangeAppliedFunc(this, Object, false)
```

<a id="sym-1439782"></a>

## FMeshChange::ProcessChangeVertices

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 41 · function

```
void FMeshChange::ProcessChangeVertices(const FDynamicMesh3 * ChangedMesh,TFunctionRef<void (TConstArrayView<int32>)> ProcessFn,bool bRevert) const
```

AST · строки 41–49

```
43 Объявляет — TArray<int32> VerticesOut;
44 Если (ensure(DynamicMeshChange))
46   Вызывает DynamicMeshChange->GetAffectedVertices(VerticesOut, bRevert)
48 Вызывает ProcessFn(VerticesOut)
```

<a id="sym-1439783"></a>

## FMeshChange::ToString

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 51 · function

```
FString FMeshChange::ToString() const
```

Возвращает результат FString с аргументами "Mesh Change". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FString("Mesh Change")
```

<a id="sym-1439784"></a>

## FMeshChange::ApplyChangeToMesh

Source/Runtime/GeometryFramework/Private/Changes/MeshChange.cpp, строка 57 · function

```
void FMeshChange::ApplyChangeToMesh(FDynamicMesh3 * Mesh,bool bRevert) const
```

Передаёт управление DynamicMeshChange->Apply с аргументами Mesh, bRevert. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает DynamicMeshChange->Apply(Mesh, bRevert)
```

<a id="sym-1439785"></a>

## FMeshReplacementChange::FMeshReplacementChange

Source/Runtime/GeometryFramework/Private/Changes/MeshReplacementChange.cpp, строка 10 · function

```
FMeshReplacementChange::FMeshReplacementChange()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1439786"></a>

## FMeshReplacementChange::FMeshReplacementChange

Source/Runtime/GeometryFramework/Private/Changes/MeshReplacementChange.cpp, строка 14 · function

```
FMeshReplacementChange::FMeshReplacementChange(TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> BeforeIn,TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> AfterIn)
```

AST · строки 14–18

```
16 Записывает в Before значение BeforeIn
17 Записывает в After значение AfterIn
```

<a id="sym-1439787"></a>

## FMeshReplacementChange::Apply

Source/Runtime/GeometryFramework/Private/Changes/MeshReplacementChange.cpp, строка 20 · function

```
void FMeshReplacementChange::Apply(UObject * Object)
```

AST · строки 20–29

```
22 Объявляет — IMeshReplacementCommandChangeTarget* ChangeTarget = CastChecked<IMeshReplacementCommandChangeTarget>(Object);
23 Вызывает ChangeTarget->ApplyChange(this, false)
25 Если (OnChangeAppliedFunc)
27   Вызывает OnChangeAppliedFunc(this, Object, true)
```

<a id="sym-1439788"></a>

## FMeshReplacementChange::Revert

Source/Runtime/GeometryFramework/Private/Changes/MeshReplacementChange.cpp, строка 31 · function

```
void FMeshReplacementChange::Revert(UObject * Object)
```

AST · строки 31–40

```
33 Объявляет — IMeshReplacementCommandChangeTarget* ChangeTarget = CastChecked<IMeshReplacementCommandChangeTarget>(Object);
34 Вызывает ChangeTarget->ApplyChange(this, true)
36 Если (OnChangeAppliedFunc)
38   Вызывает OnChangeAppliedFunc(this, Object, false)
```

<a id="sym-1439789"></a>

## FMeshReplacementChange::ProcessChangeVertices

Source/Runtime/GeometryFramework/Private/Changes/MeshReplacementChange.cpp, строка 42 · function

```
void FMeshReplacementChange::ProcessChangeVertices(const FDynamicMesh3 * ChangedMesh,TFunctionRef<void (TConstArrayView<int32>)> ProcessFn,bool bRevert) const
```

AST · строки 42–52

```
44 Вызывает check(ChangedMesh)
45 Объявляет — TArray<int32> Vertices;
46 Вызывает Vertices.Reserve(ChangedMesh->VertexCount())
47 Перебор — for (int32 VID : ChangedMesh->VertexIndicesItr())
49   Вызывает Vertices.Add(VID)
51 Вызывает ProcessFn(Vertices)
```

<a id="sym-1439790"></a>

## FMeshReplacementChange::ToString

Source/Runtime/GeometryFramework/Private/Changes/MeshReplacementChange.cpp, строка 54 · function

```
FString FMeshReplacementChange::ToString() const
```

Возвращает результат FString с аргументами "Mesh Change". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FString("Mesh Change")
```

<a id="sym-1439791"></a>

## FMeshVertexChange::Apply

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 12 · function

```
void FMeshVertexChange::Apply(UObject * Object)
```

AST · строки 12–16

```
14 Объявляет — IMeshVertexCommandChangeTarget* ChangeTarget = CastChecked<IMeshVertexCommandChangeTarget>(Object);
15 Вызывает ChangeTarget->ApplyChange(this, false)
```

<a id="sym-1439792"></a>

## FMeshVertexChange::Revert

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 18 · function

```
void FMeshVertexChange::Revert(UObject * Object)
```

AST · строки 18–22

```
20 Объявляет — IMeshVertexCommandChangeTarget* ChangeTarget = CastChecked<IMeshVertexCommandChangeTarget>(Object);
21 Вызывает ChangeTarget->ApplyChange(this, true)
```

<a id="sym-1439793"></a>

## FMeshVertexChange::ProcessChangeVertices

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 24 · function

```
void FMeshVertexChange::ProcessChangeVertices(const FDynamicMesh3 * ChangedMesh,TFunctionRef<void (TConstArrayView<int32>)> ProcessFn,bool bRevert) const
```

Передаёт управление ProcessFn с аргументами Vertices. Сам вызов записан как отдельная инструкция.

AST · строки 24–28

```
27 Вызывает ProcessFn(Vertices)
```

<a id="sym-1439794"></a>

## FMeshVertexChange::ToString

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 30 · function

```
FString FMeshVertexChange::ToString() const
```

Возвращает результат FString с аргументами "Mesh Vertex Change". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FString("Mesh Vertex Change")
```

<a id="sym-1439795"></a>

## FMeshVertexChangeBuilder::FMeshVertexChangeBuilder

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 36 · function

```
FMeshVertexChangeBuilder::FMeshVertexChangeBuilder()
```

AST · строки 36–39

```
38 Записывает в Change значение MakeUnique<FMeshVertexChange>()
```

<a id="sym-1439796"></a>

## FMeshVertexChangeBuilder::FMeshVertexChangeBuilder

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 42 · function

```
FMeshVertexChangeBuilder::FMeshVertexChangeBuilder(EMeshVertexChangeComponents Components)
```

AST · строки 42–57

```
44 Записывает в Change значение MakeUnique<FMeshVertexChange>()
46 Записывает в bSavePositions значение ((Components & EMeshVertexChangeComponents::VertexPositions) != EMeshVertexChangeComponents::None)
47 Записывает в Change->bHaveVertexPositions значение bSavePositions
49 Записывает в bSaveColors значение ((Components & EMeshVertexChangeComponents::VertexColors) != EMeshVertexChangeComponents::None)
50 Записывает в Change->bHaveVertexColors значение bSaveColors
52 Записывает в bSaveOverlayNormals значение ((Components & EMeshVertexChangeComponents::OverlayNormals) != EMeshVertexChangeComponents::None)
53 Записывает в Change->bHaveOverlayNormals значение bSaveOverlayNormals
55 Записывает в bSaveOverlayUVs значение ((Components & EMeshVertexChangeComponents::OverylayUVs) != EMeshVertexChangeComponents::None)
56 Записывает в Change->bHaveOverlayUVs значение bSaveOverlayUVs
```

<a id="sym-1439797"></a>

## FMeshVertexChangeBuilder::UpdateVertex

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 59 · function

```
void FMeshVertexChangeBuilder::UpdateVertex(int VertexID,const FVector3d & OldPosition,const FVector3d & NewPosition)
```

AST · строки 59–74

```
61 Объявляет — const int* FoundIndex = SavedVertices.Find(VertexID);
62 Если (FoundIndex == nullptr)
64   Объявляет — int NewIndex = Change->Vertices.Num();
65   Вызывает SavedVertices.Add(VertexID, NewIndex)
66   Вызывает Change->Vertices.Add(VertexID)
67   Вызывает Change->OldPositions.Add(OldPosition)
68   Вызывает Change->NewPositions.Add(NewPosition)
70 Иначе
72   Записывает в Change->NewPositions[*FoundIndex] значение NewPosition
```

<a id="sym-1439798"></a>

## FMeshVertexChangeBuilder::UpdateVertexColor

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 77 · function

```
void FMeshVertexChangeBuilder::UpdateVertexColor(int32 VertexID,const FVector3f & OldColor,const FVector3f & NewColor)
```

AST · строки 77–92

```
79 Объявляет — const int* FoundIndex = SavedVertices.Find(VertexID);
80 Если (FoundIndex == nullptr)
82   Объявляет — int NewIndex = Change->Vertices.Num();
83   Вызывает SavedVertices.Add(VertexID, NewIndex)
84   Вызывает Change->Vertices.Add(VertexID)
85   Вызывает Change->OldColors.Add(OldColor)
86   Вызывает Change->NewColors.Add(NewColor)
88 Иначе
90   Записывает в Change->NewColors[*FoundIndex] значение NewColor
```

<a id="sym-1439799"></a>

## FMeshVertexChangeBuilder::UpdateVertexFinal

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 95 · function

```
void FMeshVertexChangeBuilder::UpdateVertexFinal(int VertexID,const FVector3d & NewPosition)
```

AST · строки 95–104

```
97 Вызывает check(SavedVertices.Contains(VertexID))
99 Объявляет — const int* Index = SavedVertices.Find(VertexID);
100 Если ( Index != nullptr )
102   Записывает в Change->NewPositions[*Index] значение NewPosition
```

<a id="sym-1439800"></a>

## FMeshVertexChangeBuilder::SaveVertexInitial

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 110 · function

```
void FMeshVertexChangeBuilder::SaveVertexInitial(const FDynamicMesh3 * Mesh,int32 VertexID)
```

AST · строки 110–147

```
112 Объявляет — const int32* FoundIndex = SavedVertices.Find(VertexID);
113 Если (FoundIndex == nullptr)
115   Объявляет — int32 Index = Change->Vertices.Num();
116   Вызывает SavedVertices.Add(VertexID, Index)
117   Вызывает Change->Vertices.Add(VertexID)
118   Если (bSavePositions)
120     Объявляет — FVector3d Pos = Mesh->GetVertex(VertexID);
121     Вызывает Change->OldPositions.Add(Pos)
122     Вызывает Change->NewPositions.Add(Pos)
124   Если (bSaveColors)
126     Объявляет — FVector3f Color = Mesh->GetVertexColor(VertexID);
127     Вызывает Change->OldColors.Add(Color)
128     Вызывает Change->NewColors.Add(Color)
130   Если (OnNewVertexSaved)
132     Вызывает OnNewVertexSaved(VertexID, Index)
135 Иначе
137   Объявляет — int32 Index = *FoundIndex;
138   Если (bSavePositions)
140     Записывает в Change->NewPositions[Index] значение Mesh->GetVertex(VertexID)
142   Если (bSaveColors)
144     Записывает в Change->NewColors[Index] значение Mesh->GetVertexColor(VertexID)
```

<a id="sym-1439801"></a>

## FMeshVertexChangeBuilder::SaveVertexFinal

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 150 · function

```
void FMeshVertexChangeBuilder::SaveVertexFinal(const FDynamicMesh3 * Mesh,int32 VertexID)
```

AST · строки 150–165

```
152 Объявляет — const int32* FoundIndex = SavedVertices.Find(VertexID);
153 Если (FoundIndex != nullptr)
155   Объявляет — int32 Index = *FoundIndex;
156   Если (bSavePositions)
158     Записывает в Change->NewPositions[Index] значение Mesh->GetVertex(VertexID)
160   Если (bSaveColors)
162     Записывает в Change->NewColors[Index] значение Mesh->GetVertexColor(VertexID)
```

<a id="sym-1439802"></a>

## FMeshVertexChangeBuilder::UpdateOverlayNormal

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 178 · function

```
void FMeshVertexChangeBuilder::UpdateOverlayNormal(int ElementID,const FVector3f & OldNormal,const FVector3f & NewNormal)
```

AST · строки 178–193

```
180 Объявляет — const int* FoundIndex = SavedNormalElements.Find(ElementID);
181 Если (FoundIndex == nullptr)
183   Объявляет — int NewIndex = Change->Normals.Num();
184   Вызывает SavedNormalElements.Add(ElementID, NewIndex)
185   Вызывает Change->Normals.Add(ElementID)
186   Вызывает Change->OldNormals.Add(OldNormal)
187   Вызывает Change->NewNormals.Add(NewNormal)
189 Иначе
191   Записывает в Change->NewNormals[*FoundIndex] значение NewNormal
```

<a id="sym-1439803"></a>

## FMeshVertexChangeBuilder::UpdateOverlayNormalFinal

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 195 · function

```
void FMeshVertexChangeBuilder::UpdateOverlayNormalFinal(int ElementID,const FVector3f & NewNormal)
```

AST · строки 195–203

```
197 Вызывает check(SavedNormalElements.Contains(ElementID))
198 Объявляет — const int* Index = SavedNormalElements.Find(ElementID);
199 Если (Index != nullptr)
201   Записывает в Change->NewNormals[*Index] значение NewNormal
```

<a id="sym-1439804"></a>

## FMeshVertexChangeBuilder::SaveOverlayNormals

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 207 · function

```
void FMeshVertexChangeBuilder::SaveOverlayNormals(const FDynamicMesh3 * Mesh,const TArray<int> & ElementIDs,bool bInitial)
```

AST · строки 207–232

```
209 Если (Mesh->HasAttributes() == false || Mesh->Attributes()->PrimaryNormals() == nullptr)
211   Завершает вызов без значения
213 Объявляет — const FDynamicMeshNormalOverlay* Overlay = Mesh->Attributes()->PrimaryNormals();
215 Объявляет — int Num = ElementIDs.Num();
216 Если (bInitial)
218   Цикл — for (int k = 0; k < Num; ++k)
220     Объявляет — FVector3f Normal = Overlay->GetElement(ElementIDs[k]);
221     Вызывает UpdateOverlayNormal(ElementIDs[k], Normal, Normal)
224 Иначе
226   Цикл — for (int k = 0; k < Num; ++k)
228     Объявляет — FVector3f Normal = Overlay->GetElement(ElementIDs[k]);
229     Вызывает UpdateOverlayNormalFinal(ElementIDs[k], Normal)
```

<a id="sym-1439805"></a>

## FMeshVertexChangeBuilder::SaveOverlayNormals

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 235 · function

```
void FMeshVertexChangeBuilder::SaveOverlayNormals(const FDynamicMesh3 * Mesh,const TSet<int> & ElementIDs,bool bInitial)
```

AST · строки 235–259

```
237 Если (Mesh->HasAttributes() == false || Mesh->Attributes()->PrimaryNormals() == nullptr)
239   Завершает вызов без значения
241 Объявляет — const FDynamicMeshNormalOverlay* Overlay = Mesh->Attributes()->PrimaryNormals();
243 Если (bInitial)
245   Перебор — for (int ElementID : ElementIDs)
247     Объявляет — FVector3f Normal = Overlay->GetElement(ElementID);
248     Вызывает UpdateOverlayNormal(ElementID, Normal, Normal)
251 Иначе
253   Перебор — for (int ElementID : ElementIDs)
255     Объявляет — FVector3f Normal = Overlay->GetElement(ElementID);
256     Вызывает UpdateOverlayNormalFinal(ElementID, Normal)
```

<a id="sym-1439806"></a>

## FMeshVertexChangeBuilder::UpdateOverlayUV

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 261 · function

```
void FMeshVertexChangeBuilder::UpdateOverlayUV(int ElementID,const FVector2f & OldUV,const FVector2f & NewUV)
```

AST · строки 261–276

```
263 Объявляет — const int* FoundIndex = SavedUVElements.Find(ElementID);
264 Если (FoundIndex == nullptr)
266   Объявляет — int NewIndex = Change->UVs.Num();
267   Вызывает SavedUVElements.Add(ElementID, NewIndex)
268   Вызывает Change->UVs.Add(ElementID)
269   Вызывает Change->OldUVs.Add(OldUV)
270   Вызывает Change->NewUVs.Add(NewUV)
272 Иначе
274   Записывает в Change->NewUVs[*FoundIndex] значение NewUV
```

<a id="sym-1439807"></a>

## FMeshVertexChangeBuilder::UpdateOverlayUVFinal

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 278 · function

```
void FMeshVertexChangeBuilder::UpdateOverlayUVFinal(int ElementID,const FVector2f & NewUV)
```

AST · строки 278–286

```
280 Вызывает check(SavedUVElements.Contains(ElementID))
281 Объявляет — const int* Index = SavedUVElements.Find(ElementID);
282 Если (Index != nullptr)
284   Записывает в Change->NewUVs[*Index] значение NewUV
```

<a id="sym-1439808"></a>

## FMeshVertexChangeBuilder::SaveOverlayUVs

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 288 · function

```
void FMeshVertexChangeBuilder::SaveOverlayUVs(const FDynamicMesh3 * Mesh,const TArray<int> & ElementIDs,bool bInitial)
```

AST · строки 288–313

```
290 Если (Mesh->HasAttributes() == false || Mesh->Attributes()->PrimaryUV() == nullptr)
292   Завершает вызов без значения
294 Объявляет — const FDynamicMeshUVOverlay* Overlay = Mesh->Attributes()->PrimaryUV();
296 Объявляет — int Num = ElementIDs.Num();
297 Если (bInitial)
299   Цикл — for (int k = 0; k < Num; ++k)
301     Объявляет — FVector2f UV = Overlay->GetElement(ElementIDs[k]);
302     Вызывает UpdateOverlayUV(ElementIDs[k], UV, UV)
305 Иначе
307   Цикл — for (int k = 0; k < Num; ++k)
309     Объявляет — FVector2f UV = Overlay->GetElement(ElementIDs[k]);
310     Вызывает UpdateOverlayUVFinal(ElementIDs[k], UV)
```

<a id="sym-1439809"></a>

## FMeshVertexChangeBuilder::SaveOverlayUVs

Source/Runtime/GeometryFramework/Private/Changes/MeshVertexChange.cpp, строка 315 · function

```
void FMeshVertexChangeBuilder::SaveOverlayUVs(const FDynamicMesh3 * Mesh,const TSet<int> & ElementIDs,bool bInitial)
```

AST · строки 315–339

```
317 Если (Mesh->HasAttributes() == false || Mesh->Attributes()->PrimaryUV() == nullptr)
319   Завершает вызов без значения
321 Объявляет — const FDynamicMeshUVOverlay* Overlay = Mesh->Attributes()->PrimaryUV();
323 Если (bInitial)
325   Перебор — for (int ElementID : ElementIDs)
327     Объявляет — FVector2f UV = Overlay->GetElement(ElementID);
328     Вызывает UpdateOverlayUV(ElementID, UV, UV)
331 Иначе
333   Перебор — for (int ElementID : ElementIDs)
335     Объявляет — FVector2f UV = Overlay->GetElement(ElementID);
336     Вызывает UpdateOverlayUVFinal(ElementID, UV)
```

<a id="sym-1439810"></a>

## UBaseDynamicMeshComponent::UBaseDynamicMeshComponent

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 12 · function

```
UBaseDynamicMeshComponent::UBaseDynamicMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1439811"></a>

## UBaseDynamicMeshComponent::PostEditChangeProperty

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 20 · function

```
void UBaseDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–34

```
22 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
24 Объявляет — const FName PropName = PropertyChangedEvent.GetPropertyName();
25 Если ( (PropName == GET_MEMBER_NAME_CHECKED(UBaseDynamicMeshComponent, bEnableRaytracing)) || (PropName == GET_MEMBER_NAME_CHECKED(UBaseDynamicMeshComponent, DrawPath)) )
28   Вызывает OnRenderingStateChanged(true)
30 Иначе
30   Если ( (PropName == GET_MEMBER_NAME_CHECKED(UBaseDynamicMeshComponent, bEnableViewModeOverrides)) )
32     Вызывает OnRenderingStateChanged(false)
```

<a id="sym-1439812"></a>

## UBaseDynamicMeshComponent::SetShadowsEnabled

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 38 · function

```
void UBaseDynamicMeshComponent::SetShadowsEnabled(bool bEnabled)
```

AST · строки 38–43

```
40 Вызывает FlushRenderingCommands()
41 Вызывает SetCastShadow(bEnabled)
42 Вызывает OnRenderingStateChanged(true)
```

<a id="sym-1439813"></a>

## UBaseDynamicMeshComponent::SetViewModeOverridesEnabled

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 46 · function

```
void UBaseDynamicMeshComponent::SetViewModeOverridesEnabled(bool bEnabled)
```

AST · строки 46–53

```
48 Если (bEnableViewModeOverrides != bEnabled)
50   Записывает в bEnableViewModeOverrides значение bEnabled
51   Вызывает OnRenderingStateChanged(false)
```

<a id="sym-1439814"></a>

## UBaseDynamicMeshComponent::SetOverrideRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 56 · function

```
void UBaseDynamicMeshComponent::SetOverrideRenderMaterial(UMaterialInterface * Material)
```

AST · строки 56–63

```
58 Если (OverrideRenderMaterial != Material)
60   Записывает в OverrideRenderMaterial значение Material
61   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439815"></a>

## UBaseDynamicMeshComponent::ClearOverrideRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 65 · function

```
void UBaseDynamicMeshComponent::ClearOverrideRenderMaterial()
```

AST · строки 65–72

```
67 Если (OverrideRenderMaterial != nullptr)
69   Записывает в OverrideRenderMaterial значение nullptr
70   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439816"></a>

## UBaseDynamicMeshComponent::SetSecondaryRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 78 · function

```
void UBaseDynamicMeshComponent::SetSecondaryRenderMaterial(UMaterialInterface * Material)
```

AST · строки 78–85

```
80 Если (SecondaryRenderMaterial != Material)
82   Записывает в SecondaryRenderMaterial значение Material
83   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439817"></a>

## UBaseDynamicMeshComponent::ClearSecondaryRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 87 · function

```
void UBaseDynamicMeshComponent::ClearSecondaryRenderMaterial()
```

AST · строки 87–94

```
89 Если (SecondaryRenderMaterial != nullptr)
91   Записывает в SecondaryRenderMaterial значение nullptr
92   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439818"></a>

## UBaseDynamicMeshComponent::SetOverrideWireframeRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 96 · function

```
void UBaseDynamicMeshComponent::SetOverrideWireframeRenderMaterial(UMaterialInterface * Material)
```

AST · строки 96–103

```
98 Если (WireframeMaterialOverride != Material)
100   Записывает в WireframeMaterialOverride значение Material
101   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439819"></a>

## UBaseDynamicMeshComponent::ClearOverrideWireframeRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 105 · function

```
void UBaseDynamicMeshComponent::ClearOverrideWireframeRenderMaterial()
```

AST · строки 105–112

```
107 Если (WireframeMaterialOverride != nullptr)
109   Записывает в WireframeMaterialOverride значение nullptr
110   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439820"></a>

## UBaseDynamicMeshComponent::SetOverrideSecondaryWireframeRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 114 · function

```
void UBaseDynamicMeshComponent::SetOverrideSecondaryWireframeRenderMaterial(UMaterialInterface * Material)
```

AST · строки 114–121

```
116 Если (SecondaryWireframeMaterialOverride != Material)
118   Записывает в SecondaryWireframeMaterialOverride значение Material
119   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439821"></a>

## UBaseDynamicMeshComponent::ClearOverrideSecondaryWireframeRenderMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 123 · function

```
void UBaseDynamicMeshComponent::ClearOverrideSecondaryWireframeRenderMaterial()
```

AST · строки 123–130

```
125 Если (SecondaryWireframeMaterialOverride != nullptr)
127   Записывает в SecondaryWireframeMaterialOverride значение nullptr
128   Вызывает NotifyMaterialSetUpdated()
```

<a id="sym-1439822"></a>

## UBaseDynamicMeshComponent::SetSecondaryBuffersVisibility

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 132 · function

```
void UBaseDynamicMeshComponent::SetSecondaryBuffersVisibility(bool bSecondaryVisibility)
```

Выполняет присваивание bDrawSecondaryBuffers из bSecondaryVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в bDrawSecondaryBuffers значение bSecondaryVisibility
```

<a id="sym-1439823"></a>

## UBaseDynamicMeshComponent::GetSecondaryBuffersVisibility

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 137 · function

```
bool UBaseDynamicMeshComponent::GetSecondaryBuffersVisibility() const
```

AST · строки 137–140

```
139 Возвращает bDrawSecondaryBuffers
```

<a id="sym-1439824"></a>

## UBaseDynamicMeshComponent::SetEnableRaytracing

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 143 · function

```
void UBaseDynamicMeshComponent::SetEnableRaytracing(bool bSetEnabled)
```

AST · строки 143–150

```
145 Если (bEnableRaytracing != bSetEnabled)
147   Записывает в bEnableRaytracing значение bSetEnabled
148   Вызывает OnRenderingStateChanged(true)
```

<a id="sym-1439825"></a>

## UBaseDynamicMeshComponent::GetEnableRaytracing

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 152 · function

```
bool UBaseDynamicMeshComponent::GetEnableRaytracing() const
```

AST · строки 152–155

```
154 Возвращает bEnableRaytracing
```

<a id="sym-1439826"></a>

## UBaseDynamicMeshComponent::SetMeshDrawPath

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 160 · function

```
void UBaseDynamicMeshComponent::SetMeshDrawPath(EDynamicMeshDrawPath NewDrawPath)
```

AST · строки 160–167

```
162 Если (DrawPath != NewDrawPath)
164   Записывает в DrawPath значение NewDrawPath
165   Вызывает OnRenderingStateChanged(true)
```

<a id="sym-1439827"></a>

## UBaseDynamicMeshComponent::GetMeshDrawPath

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 169 · function

```
EDynamicMeshDrawPath UBaseDynamicMeshComponent::GetMeshDrawPath() const
```

AST · строки 169–172

```
171 Возвращает DrawPath
```

<a id="sym-1439828"></a>

## UBaseDynamicMeshComponent::SetColorOverrideMode

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 175 · function

```
void UBaseDynamicMeshComponent::SetColorOverrideMode(EDynamicMeshComponentColorOverrideMode NewMode)
```

AST · строки 175–182

```
177 Если (ColorMode != NewMode)
179   Записывает в ColorMode значение NewMode
180   Вызывает OnRenderingStateChanged(false)
```

<a id="sym-1439829"></a>

## UBaseDynamicMeshComponent::SetConstantOverrideColor

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 185 · function

```
void UBaseDynamicMeshComponent::SetConstantOverrideColor(FColor NewColor)
```

AST · строки 185–192

```
187 Если (ConstantColor != NewColor)
189   Записывает в ConstantColor значение NewColor
190   Вызывает OnRenderingStateChanged(false)
```

<a id="sym-1439830"></a>

## UBaseDynamicMeshComponent::SetVertexColorSpaceTransformMode

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 195 · function

```
void UBaseDynamicMeshComponent::SetVertexColorSpaceTransformMode(EDynamicMeshVertexColorTransformMode NewMode)
```

AST · строки 195–202

```
197 Если (ColorSpaceMode != NewMode)
199   Записывает в ColorSpaceMode значение NewMode
200   Вызывает OnRenderingStateChanged(false)
```

<a id="sym-1439831"></a>

## UBaseDynamicMeshComponent::SetTwoSided

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 204 · function

```
void UBaseDynamicMeshComponent::SetTwoSided(bool bEnable)
```

AST · строки 204–211

```
206 Если (bTwoSided != bEnable)
208   Записывает в bTwoSided значение bEnable
209   Вызывает OnRenderingStateChanged(false)
```

<a id="sym-1439832"></a>

## UBaseDynamicMeshComponent::SetEnableFlatShading

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 213 · function

```
void UBaseDynamicMeshComponent::SetEnableFlatShading(bool bEnable)
```

AST · строки 213–220

```
215 Если (bEnableFlatShading != bEnable)
217   Записывает в bEnableFlatShading значение bEnable
218   Вызывает OnRenderingStateChanged(false)
```

<a id="sym-1439833"></a>

## UBaseDynamicMeshComponent::OnRenderingStateChanged

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 223 · function

```
void UBaseDynamicMeshComponent::OnRenderingStateChanged(bool bForceImmedateRebuild)
```

AST · строки 223–243

```
225 Если (bForceImmedateRebuild)
227   Если (GetSceneProxy())
230     Вызывает FlushRenderingCommands()
234   Если (IsRegistered())
236     Вызывает ReregisterComponent()
239 Иначе
241   Вызывает MarkRenderStateDirty()
```

<a id="sym-1439834"></a>

## UBaseDynamicMeshComponent::GetNumMaterials

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 246 · function

```
int32 UBaseDynamicMeshComponent::GetNumMaterials() const
```

Возвращает результат BaseMaterials.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает BaseMaterials.Num()
```

<a id="sym-1439835"></a>

## UBaseDynamicMeshComponent::GetMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 251 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 251–254

```
253 Возвращает (ElementIndex >= 0 && ElementIndex < BaseMaterials.Num()) ? BaseMaterials[ElementIndex] : nullptr
```

<a id="sym-1439836"></a>

## UBaseDynamicMeshComponent::GetMaterialRelevance

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 257 · function

```
FMaterialRelevance UBaseDynamicMeshComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 257–260

```
259 Возвращает GetMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1439837"></a>

## UBaseDynamicMeshComponent::GetMaterialRelevance

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 262 · function

```
FMaterialRelevance UBaseDynamicMeshComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

AST · строки 262–274

```
264 Объявляет — FMaterialRelevance Result = UMeshComponent::GetMaterialRelevance(InShaderPlatform);
265 Если (OverrideRenderMaterial)
267   Обновляет Result операцией |= с OverrideRenderMaterial->GetRelevance_Concurrent(InShaderPlatform)
269 Если (SecondaryRenderMaterial)
271   Обновляет Result операцией |= с SecondaryRenderMaterial->GetRelevance_Concurrent(InShaderPlatform)
273 Возвращает Result
```

<a id="sym-1439838"></a>

## UE::Private::DynamicMeshMaterialSlotNameHelper::GetMaterialSlotName

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 279 · function

```
FName UE::Private::DynamicMeshMaterialSlotNameHelper::GetMaterialSlotName(const UMaterialInterface * Mat,int32 MaterialIndex)
```

AST · строки 279–282

```
281 Возвращает FName(FString::Printf(TEXT("%s_%d"), *((Mat) ? Mat->GetName() : TEXT("Material")), MaterialIndex))
```

<a id="sym-1439839"></a>

## UBaseDynamicMeshComponent::GetMaterialSlotNames

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 284 · function

```
TArray<FName> UBaseDynamicMeshComponent::GetMaterialSlotNames() const
```

AST · строки 284–295

```
286 Объявляет — using namespace UE::Private::DynamicMeshMaterialSlotNameHelper;
287 Объявляет — TArray<FName> ToRet;
288 Объявляет — const int32 NumMaterials = GetNumMaterials();
289 Вызывает ToRet.Reserve(NumMaterials)
290 Цикл — for (int32 Idx = 0; Idx < NumMaterials; ++Idx)
292   Вызывает ToRet.Add(GetMaterialSlotName(GetMaterial(Idx), Idx))
294 Возвращает ToRet
```

<a id="sym-1439840"></a>

## UBaseDynamicMeshComponent::IsMaterialSlotNameValid

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 297 · function

```
bool UBaseDynamicMeshComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

AST · строки 297–309

```
299 Объявляет — using namespace UE::Private::DynamicMeshMaterialSlotNameHelper;
300 Объявляет — const int32 NumMaterials = GetNumMaterials();
301 Цикл — for (int32 Idx = 0; Idx < NumMaterials; ++Idx)
303   Если (MaterialSlotName == GetMaterialSlotName(GetMaterial(Idx), Idx))
305     Возвращает true
308 Возвращает false
```

<a id="sym-1439841"></a>

## UBaseDynamicMeshComponent::GetMaterialByName

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 311 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetMaterialByName(FName MaterialSlotName) const
```

AST · строки 311–323

```
313 Объявляет — using namespace UE::Private::DynamicMeshMaterialSlotNameHelper;
314 Объявляет — const int32 NumMaterials = GetNumMaterials();
315 Цикл — for (int32 Idx = 0; Idx < BaseMaterials.Num(); ++Idx)
317   Если (MaterialSlotName == GetMaterialSlotName(GetMaterial(Idx), Idx))
319     Возвращает GetMaterial(Idx)
322 Возвращает nullptr
```

<a id="sym-1439842"></a>

## UBaseDynamicMeshComponent::SetMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 325 · function

```
void UBaseDynamicMeshComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

AST · строки 325–346

```
327 Вызывает check(ElementIndex >= 0)
328 Если (ElementIndex >= BaseMaterials.Num())
330   Вызывает BaseMaterials.SetNum(ElementIndex + 1, EAllowShrinking::No)
332 Записывает в BaseMaterials[ElementIndex] значение Material
338 Вызывает MarkRenderStateDirty()
341 Объявляет — FBodyInstance* BodyInst = GetBodyInstance();
342 Если (BodyInst && BodyInst->IsValidBodyInstance())
344   Вызывает BodyInst->UpdatePhysicalMaterials()
```

<a id="sym-1439843"></a>

## UBaseDynamicMeshComponent::SetNumMaterials

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 349 · function

```
void UBaseDynamicMeshComponent::SetNumMaterials(int32 NumMaterials)
```

AST · строки 349–364

```
351 Если (BaseMaterials.Num() > NumMaterials)
354   Вызывает BaseMaterials.SetNum(NumMaterials)
356 Иначе
358   Цикл с условием — while (NumMaterials < BaseMaterials.Num())
360     Вызывает SetMaterial(NumMaterials, nullptr)
361     Операция — NumMaterials++
```

<a id="sym-1439844"></a>

## UBaseDynamicMeshComponent::GetUsedMaterials

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 366 · function

```
void UBaseDynamicMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 366–381

```
368 Вызывает UMeshComponent::GetUsedMaterials(OutMaterials, bGetDebugMaterials)
369 Если (OverrideRenderMaterial != nullptr)
371   Вызывает OutMaterials.Add(OverrideRenderMaterial)
373 Если (SecondaryRenderMaterial != nullptr)
375   Вызывает OutMaterials.Add(SecondaryRenderMaterial)
377 Если (ColorMode != EDynamicMeshComponentColorOverrideMode::None && UBaseDynamicMeshComponent::DefaultVertexColorMaterial != nullptr)
379   Вызывает OutMaterials.Add(UBaseDynamicMeshComponent::DefaultVertexColorMaterial)
```

<a id="sym-1439845"></a>

## UBaseDynamicMeshComponent::InitializeDefaultMaterials

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 387 · function

```
void UBaseDynamicMeshComponent::InitializeDefaultMaterials()
```

AST · строки 387–397

```
389 Если (GEngine->WireframeMaterial != nullptr)
391   Записывает в DefaultWireframeMaterial значение GEngine->WireframeMaterial
393 Если (GEngine->VertexColorViewModeMaterial_ColorOnly != nullptr)
395   Записывает в DefaultVertexColorMaterial значение GEngine->VertexColorViewModeMaterial_ColorOnly
```

<a id="sym-1439846"></a>

## UBaseDynamicMeshComponent::GetDefaultWireframeMaterial_RenderThread

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 399 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetDefaultWireframeMaterial_RenderThread()
```

AST · строки 399–402

```
401 Возвращает DefaultWireframeMaterial
```

<a id="sym-1439847"></a>

## UBaseDynamicMeshComponent::SetDefaultWireframeMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 404 · function

```
void UBaseDynamicMeshComponent::SetDefaultWireframeMaterial(UMaterialInterface * Material)
```

AST · строки 404–411

```
406 Вызывает ENQUEUE_RENDER_COMMAND(BaseDynamicMeshComponent_SetWireframeMaterial)( [Material](FRHICommandListImmediate& RHICmdList) { UBaseDynamicMeshComponent::DefaultWireframeMaterial = Material; })
```

<a id="sym-1439848"></a>

## UBaseDynamicMeshComponent::SetDefaultWireframeMaterial::__anon7ae7abd10102

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 408 · function

```
UBaseDynamicMeshComponent::SetDefaultWireframeMaterial::__anon7ae7abd10102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [Material]
409 Записывает в UBaseDynamicMeshComponent::DefaultWireframeMaterial значение Material
```

<a id="sym-1439849"></a>

## UBaseDynamicMeshComponent::GetDefaultVertexColorMaterial_RenderThread

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 413 · function

```
UMaterialInterface * UBaseDynamicMeshComponent::GetDefaultVertexColorMaterial_RenderThread()
```

AST · строки 413–416

```
415 Возвращает DefaultVertexColorMaterial
```

<a id="sym-1439850"></a>

## UBaseDynamicMeshComponent::SetDefaultVertexColorMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 418 · function

```
void UBaseDynamicMeshComponent::SetDefaultVertexColorMaterial(UMaterialInterface * Material)
```

AST · строки 418–425

```
420 Вызывает ENQUEUE_RENDER_COMMAND(BaseDynamicMeshComponent_SetVertexColorMaterial)( [Material](FRHICommandListImmediate& RHICmdList) { UBaseDynamicMeshComponent::DefaultVertexColorMaterial = Material; })
```

<a id="sym-1439851"></a>

## UBaseDynamicMeshComponent::SetDefaultVertexColorMaterial::__anon7ae7abd10202

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshComponent.cpp, строка 422 · function

```
UBaseDynamicMeshComponent::SetDefaultVertexColorMaterial::__anon7ae7abd10202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — [Material]
423 Записывает в UBaseDynamicMeshComponent::DefaultVertexColorMaterial значение Material
```

<a id="sym-1439852"></a>

## UE::DynamicMesh::AllowLumenCardGeneration

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 36 · function

```
bool UE::DynamicMesh::AllowLumenCardGeneration()
```

AST · строки 36–39

```
38 Возвращает CVarDynamicMeshComponent_AllowMeshCardGeneration.GetValueOnAnyThread() && FDataDrivenShaderPlatformInfo::GetSupportsLumenGI(GetFeatureLevelShaderPlatform(GMaxRHIFeatureLevel))
```

<a id="sym-1439853"></a>

## FBaseDynamicMeshSceneProxy::FBaseDynamicMeshSceneProxy

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 42 · function

```
FBaseDynamicMeshSceneProxy::FBaseDynamicMeshSceneProxy(UBaseDynamicMeshComponent * Component)
```

AST · строки 42–74

```
43 Инициализирует — : FPrimitiveSceneProxy(Component), ParentBaseComponent(Component), bTwoSided(Component->GetTwoSided()), bEnableRaytracing(Component->GetEnableRaytracing()), bEnableViewModeOverrides(Component->GetViewModeOverridesEnabled()), bPreferStaticDrawPath(Component->GetMeshDrawPath() == EDynamicMeshDrawPath::StaticDraw)
50 Записывает в MeshRenderBufferSetConverter.ColorSpaceTransformMode значение Component->GetVertexColorSpaceTransformMode()
52 Если (Component->GetColorOverrideMode() == EDynamicMeshComponentColorOverrideMode::Constant)
54   Записывает в MeshRenderBufferSetConverter.ConstantVertexColor значение Component->GetConstantOverrideColor()
55   Записывает в MeshRenderBufferSetConverter.bIgnoreVertexColors значение true
58 Записывает в MeshRenderBufferSetConverter.bUsePerTriangleNormals значение Component->GetFlatShadingEnabled()
60 Вызывает SetCollisionData()
62 Объявляет — FMaterialRelevance MaterialRelevance = Component->GetMaterialRelevance(GetScene().GetShaderPlatform());
63 Записывает в bOpaqueOrMasked значение MaterialRelevance.bOpaque
66 Объявляет — bool bWillHaveDistanceField = false;
67 Записывает в bSupportsDistanceFieldRepresentation значение bWillHaveDistanceField
68 Записывает в bAffectDistanceFieldLighting значение bWillHaveDistanceField
70 Вызывает UpdateVisibleInLumenScene()
73 Записывает в bSupportsRuntimeVirtualTexture значение true
```

<a id="sym-1439854"></a>

## FBaseDynamicMeshSceneProxy::~FBaseDynamicMeshSceneProxy

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 78 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FBaseDynamicMeshSceneProxy::~FBaseDynamicMeshSceneProxy()
```

AST · строки 78–85

```
81 Перебор — for (FMeshRenderBufferSet* BufferSet : AllocatedBufferSets)
83   Вызывает FMeshRenderBufferSet::DestroyRenderBufferSet(BufferSet)
```

<a id="sym-1439855"></a>

## FBaseDynamicMeshSceneProxy::AllocateNewRenderBufferSet

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 88 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FMeshRenderBufferSet * FBaseDynamicMeshSceneProxy::AllocateNewRenderBufferSet()
```

AST · строки 88–101

```
91 Объявляет — FMeshRenderBufferSet* RenderBufferSet = new FMeshRenderBufferSet(GetScene().GetFeatureLevel());
93 Записывает в RenderBufferSet->Material значение UMaterial::GetDefaultMaterial(MD_Surface)
94 Записывает в RenderBufferSet->bEnableRaytracing значение this->bEnableRaytracing && this->IsVisibleInRayTracing()
96 Вызывает AllocatedSetsLock.Lock()
97 Вызывает AllocatedBufferSets.Add(RenderBufferSet)
98 Вызывает AllocatedSetsLock.Unlock()
100 Возвращает RenderBufferSet
```

<a id="sym-1439856"></a>

## FBaseDynamicMeshSceneProxy::ReleaseRenderBufferSet

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 103 · function

```
void FBaseDynamicMeshSceneProxy::ReleaseRenderBufferSet(FMeshRenderBufferSet * BufferSet)
```

AST · строки 103–113

```
105 Объявляет — FScopeLock Lock(&AllocatedSetsLock);
106 Если (ensure(AllocatedBufferSets.Contains(BufferSet)))
108   Вызывает AllocatedBufferSets.Remove(BufferSet)
109   Вызывает Lock.Unlock()
111   Вызывает FMeshRenderBufferSet::DestroyRenderBufferSet(BufferSet)
```

<a id="sym-1439857"></a>

## FBaseDynamicMeshSceneProxy::GetNumMaterials

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 115 · function

```
int32 FBaseDynamicMeshSceneProxy::GetNumMaterials() const
```

Возвращает результат ParentBaseComponent->GetNumMaterials без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает ParentBaseComponent->GetNumMaterials()
```

<a id="sym-1439858"></a>

## FBaseDynamicMeshSceneProxy::GetMaterial

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 120 · function

```
UMaterialInterface * FBaseDynamicMeshSceneProxy::GetMaterial(int32 k) const
```

AST · строки 120–124

```
122 Объявляет — UMaterialInterface* Material = ParentBaseComponent->GetMaterial(k);
123 Возвращает (Material != nullptr) ? Material : UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-1439859"></a>

## FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 126 · function

```
void FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials()
```

AST · строки 126–146

```
128 Ветка препроцессора — #if WITH_EDITOR
129   Объявляет — TArray<UMaterialInterface*> Materials;
130   Вызывает ParentBaseComponent->GetUsedMaterials(Materials, true)
136   Объявляет — const uint8 bRestoreVerifyUsedMaterials = bVerifyUsedMaterials;
137   Записывает в bVerifyUsedMaterials значение false
139   Вызывает ENQUEUE_RENDER_COMMAND(FMeshRenderBufferSetDestroy)( [this, Materials, bRestoreVerifyUsedMaterials](FRHICommandListImmediate& RHICmdList) { this->SetUsedMaterialForVerification(Materials); this->bVerifyUsedMaterials = bRestoreVerifyUsedMaterials; })
```

<a id="sym-1439860"></a>

## FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials::__anonccefa48e0102

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 141 · function

```
FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials::__anonccefa48e0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [this, Materials, bRestoreVerifyUsedMaterials]
142 Вызывает this->SetUsedMaterialForVerification(Materials)
143 Записывает в this->bVerifyUsedMaterials значение bRestoreVerifyUsedMaterials
```

<a id="sym-1439861"></a>

## FBaseDynamicMeshSceneProxy::GetEngineVertexColorMaterialProxy

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 148 · function

```
FMaterialRenderProxy * FBaseDynamicMeshSceneProxy::GetEngineVertexColorMaterialProxy(FMeshElementCollector & Collector,const FEngineShowFlags & EngineShowFlags,bool bProxyIsSelected,bool bIsHovered)
```

AST · строки 148–163

```
150 Объявляет — FMaterialRenderProxy* ForceOverrideMaterialProxy = nullptr;
151 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
152   Если (bProxyIsSelected && EngineShowFlags.VertexColors && AllowDebugViewmodes())
155     Если (FMaterialRenderProxy* VertexColorVisualizationMaterialInstance = MeshPaintVisualize::GetMaterialRenderProxy(bProxyIsSelected, bIsHovered))
157       Вызывает Collector.RegisterOneFrameMaterialProxy(VertexColorVisualizationMaterialInstance)
158       Записывает в ForceOverrideMaterialProxy значение VertexColorVisualizationMaterialInstance
162 Возвращает ForceOverrideMaterialProxy
```

<a id="sym-1439862"></a>

## FBaseDynamicMeshSceneProxy::IsCollisionView

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 165 · function

```
bool FBaseDynamicMeshSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

AST · строки 165–189

```
167 Записывает в bDrawSimpleCollision значение bDrawComplexCollision = false
169 Объявляет — bool bDrawCollisionView = (EngineShowFlags.CollisionVisibility || EngineShowFlags.CollisionPawn);
171 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
173   Объявляет — FScopeLock Lock(&CachedCollisionLock);
174   Если (bHasCollisionData && bDrawCollisionView && IsCollisionEnabled())
177     Объявляет — bool bHasResponse = EngineShowFlags.CollisionPawn && CollisionResponse.GetResponse(ECC_Pawn) != ECR_Ignore;
178     Обновляет bHasResponse операцией |= с EngineShowFlags.CollisionVisibility && CollisionResponse.GetResponse(ECC_Visibility) != ECR_Ignore
180     Если (bHasResponse)
183       Записывает в bDrawComplexCollision значение (EngineShowFlags.CollisionVisibility && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseSimpleAsComplex) || (EngineShowFlags.CollisionPawn && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple)
184       Записывает в bDrawSimpleCollision значение (EngineShowFlags.CollisionPawn && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple) || (EngineShowFlags.CollisionVisibility && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseSimpleAsComplex)
188 Возвращает bDrawCollisionView
```

<a id="sym-1439863"></a>

## FBaseDynamicMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 191 · function

```
void FBaseDynamicMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 191–347

```
193 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BaseDynamicMeshSceneProxy_GetDynamicMeshElements)
195 Объявляет — const FEngineShowFlags& EngineShowFlags = ViewFamily.EngineShowFlags;
196 Объявляет — bool bIsWireframeViewMode = (AllowDebugViewmodes() && EngineShowFlags.Wireframe);
197 Объявляет — bool bWantWireframeOnShaded = ParentBaseComponent->GetEnableWireframeRenderPass();
198 Объявляет — bool bWireframe = bIsWireframeViewMode || bWantWireframeOnShaded;
199 Объявляет — const bool bProxyIsSelected = IsSelected();
202 Объявляет — TArray<FMeshRenderBufferSet*> Buffers;
203 Вызывает GetActiveRenderBufferSets(Buffers)
205 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
206   Объявляет — bool bDrawSimpleCollision = false, bDrawComplexCollision = false;
207   Объявляет — const bool bDrawCollisionView = IsCollisionView(EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
210   Если (bDrawCollisionView)
212     Вызывает GetCollisionDynamicMeshElements(Buffers, EngineShowFlags, bDrawCollisionView, bDrawSimpleCollision, bDrawComplexCollision, bProxyIsSelected, Views, VisibilityMap, Collector)
213     Завершает вызов без значения
218 Объявляет — FMaterialRenderProxy* WireframeMaterialProxy = nullptr;
219 Если (bWireframe)
221   Если (ParentBaseComponent->HasOverrideWireframeRenderMaterial())
223     Записывает в WireframeMaterialProxy значение ParentBaseComponent->GetOverrideWireframeRenderMaterial()->GetRenderProxy()
225   Иначе
227     Объявляет — UMaterialInterface* WireframeMaterial = UBaseDynamicMeshComponent::GetDefaultWireframeMaterial_RenderThread();
228     Если (WireframeMaterial != nullptr)
230       Объявляет — FLinearColor UseWireframeColor = (bProxyIsSelected && (bWantWireframeOnShaded == false || bIsWireframeViewMode)) ? GEngine->GetSelectedMaterialColor() : ParentBaseComponent->WireframeColor;
232       Объявляет — FColoredMaterialRenderProxy* WireframeMaterialInstance = new FColoredMaterialRenderProxy( WireframeMaterial->GetRenderProxy(), UseWireframeColor);
234       Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
235       Записывает в WireframeMaterialProxy значение WireframeMaterialInstance
237     Иначе
239       Записывает в bWireframe значение false
244 Объявляет — FMaterialRenderProxy* ForceOverrideMaterialProxy = GetEngineVertexColorMaterialProxy(Collector, EngineShowFlags, bProxyIsSelected, IsHovered());
246 Если (!ForceOverrideMaterialProxy)
248   Объявляет — const bool bVertexColor = ParentBaseComponent->ColorMode == EDynamicMeshComponentColorOverrideMode::VertexColors || ParentBaseComponent->ColorMode == EDynamicMeshComponentColorOverrideMode::Polygroups || ParentBaseComponent->ColorMode == EDynamicMeshComponentColorOverrideMode::Constant;
251   Если (bVertexColor)
253     Записывает в ForceOverrideMaterialProxy значение UBaseDynamicMeshComponent::GetDefaultVertexColorMaterial_RenderThread()->GetRenderProxy()
257 Объявляет — ESceneDepthPriorityGroup DepthPriority = SDPG_World;
260 Объявляет — FMaterialRenderProxy* SecondaryMaterialProxy = ForceOverrideMaterialProxy;
261 Если (ParentBaseComponent->HasSecondaryRenderMaterial() && ForceOverrideMaterialProxy == nullptr)
263   Записывает в SecondaryMaterialProxy значение ParentBaseComponent->GetSecondaryRenderMaterial()->GetRenderProxy()
265 Объявляет — bool bDrawSecondaryBuffers = ParentBaseComponent->GetSecondaryBuffersVisibility();
267 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
269   Если (VisibilityMap & (1 << ViewIndex))
271     Объявляет — const FSceneView* View = Views[ViewIndex];
274     Перебор — for (FMeshRenderBufferSet* BufferSet : Buffers)
276       Объявляет — FMaterialRenderProxy* MaterialProxy = ForceOverrideMaterialProxy;
277       Если (!MaterialProxy)
279         Объявляет — UMaterialInterface* UseMaterial = BufferSet->Material;
280         Если (ParentBaseComponent->HasOverrideRenderMaterial(0))
282           Записывает в UseMaterial значение ParentBaseComponent->GetOverrideRenderMaterial(0)
284         Записывает в MaterialProxy значение UseMaterial->GetRenderProxy()
287       Если (BufferSet->TriangleCount == 0)
289         Переходит к следующей итерации — continue;
293       Объявляет — FScopeLock BuffersLock(&BufferSet->BuffersLock);
296       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
297       Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
298       Вызывает BuildUniformShaderParameters(Builder)
299       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
303       Объявляет — bool bDrawSolidWithWireframe = ( bWantWireframeOnShaded && (bIsWireframeViewMode == false || bEnableViewModeOverrides == false) );
305       Если (BufferSet->IndexBuffer.Indices.Num() > 0)
307         Если (bWireframe)
309           Если (bDrawSolidWithWireframe)
311             Вызывает DrawBatch(Collector, *BufferSet, BufferSet->IndexBuffer, MaterialProxy, /*bWireframe*/false, DepthPriority, ViewIndex, DynamicPrimitiveUniformBuffer)
313           Вызывает DrawBatch(Collector, *BufferSet, BufferSet->IndexBuffer, WireframeMaterialProxy, /*bWireframe*/true, DepthPriority, ViewIndex, DynamicPrimitiveUniformBuffer)
315         Иначе
317           Вызывает DrawBatch(Collector, *BufferSet, BufferSet->IndexBuffer, MaterialProxy, /*bWireframe*/false, DepthPriority, ViewIndex, DynamicPrimitiveUniformBuffer)
322       Объявляет — FMaterialRenderProxy* UseSecondaryMaterialProxy = (SecondaryMaterialProxy != nullptr) ? SecondaryMaterialProxy : MaterialProxy;
323       Если (bDrawSecondaryBuffers && BufferSet->SecondaryIndexBuffer.Indices.Num() > 0 && UseSecondaryMaterialProxy != nullptr)
325         Если (bWireframe)
327           Если (bDrawSolidWithWireframe)
329             Вызывает DrawBatch(Collector, *BufferSet, BufferSet->SecondaryIndexBuffer, UseSecondaryMaterialProxy, /*bWireframe*/false, DepthPriority, ViewIndex, DynamicPrimitiveUniformBuffer)
331           Объявляет — FMaterialRenderProxy* UseSecondaryMaterialProxyWireFrame = ParentBaseComponent->HasOverrideSecondaryWireframeRenderMaterial() ? ParentBaseComponent->GetOverrideSecondaryWireframeRenderMaterial()->GetRenderProxy() : UseSecondaryMaterialProxy;
333           Вызывает DrawBatch(Collector, *BufferSet, BufferSet->SecondaryIndexBuffer, UseSecondaryMaterialProxyWireFrame, /*bWireframe*/true, DepthPriority, ViewIndex, DynamicPrimitiveUniformBuffer)
335         Иначе
337           Вызывает DrawBatch(Collector, *BufferSet, BufferSet->SecondaryIndexBuffer, UseSecondaryMaterialProxy, /*bWireframe*/false, DepthPriority, ViewIndex, DynamicPrimitiveUniformBuffer)
344 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
345   Вызывает GetCollisionDynamicMeshElements(Buffers, EngineShowFlags, bDrawCollisionView, bDrawSimpleCollision, bDrawComplexCollision, bProxyIsSelected, Views, VisibilityMap, Collector)
```

<a id="sym-1439864"></a>

## FBaseDynamicMeshSceneProxy::GetCollisionDynamicMeshElements

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 349 · function

```
void FBaseDynamicMeshSceneProxy::GetCollisionDynamicMeshElements(TArray<FMeshRenderBufferSet * > & Buffers,const FEngineShowFlags & EngineShowFlags,bool bDrawCollisionView,bool bDrawSimpleCollision,bool bDrawComplexCollision,bool bProxyIsSelected,const TArray<const FSceneView * > & Views,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 349–464

```
353 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
354   Объявляет — FScopeLock Lock(&CachedCollisionLock);
356   Если (!bHasCollisionData)
358     Завершает вызов без значения
362   Объявляет — FColor SimpleCollisionColor = FColor(157, 149, 223, 255);
363   Объявляет — FColor ComplexCollisionColor = FColor(0, 255, 255, 255);
365   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
367     Если (VisibilityMap & (1 << ViewIndex))
369       Объявляет — const FSceneView* View = Views[ViewIndex];
371       Если (AllowDebugViewmodes())
374         Объявляет — bool bDrawComplexWireframeCollision = (EngineShowFlags.Collision && IsCollisionEnabled() && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple);
377         Если (bHasComplexMeshData && (bDrawComplexWireframeCollision || (bDrawCollisionView && bDrawComplexCollision)))
379           Объявляет — bool bDrawWireframe = !bDrawCollisionView;
381           Объявляет — UMaterial* MaterialToUse = UMaterial::GetDefaultMaterial(MD_Surface);
382           Объявляет — FLinearColor DrawCollisionColor = GetWireframeColor();
384           Если (bDrawCollisionView)
386             Записывает в MaterialToUse значение GEngine->ShadedLevelColorationUnlitMaterial
389           Иначе
391             Записывает в MaterialToUse значение GEngine->WireframeMaterial
392             Записывает в DrawCollisionColor значение (CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple) ? SimpleCollisionColor : ComplexCollisionColor
395           Объявляет — FColoredMaterialRenderProxy* CollisionMaterialInstance = new FColoredMaterialRenderProxy(MaterialToUse->GetRenderProxy(), DrawCollisionColor);
396           Вызывает Collector.RegisterOneFrameMaterialProxy(CollisionMaterialInstance)
399           Перебор — for (FMeshRenderBufferSet* BufferSet : Buffers)
402             Если (BufferSet->TriangleCount == 0)
404               Переходит к следующей итерации — continue;
408             Объявляет — FScopeLock BuffersLock(&BufferSet->BuffersLock);
411             Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
412             Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
413             Вызывает BuildUniformShaderParameters(Builder)
414             Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
416             Если (BufferSet->IndexBuffer.Indices.Num() > 0)
418               Вызывает DrawBatch(Collector, *BufferSet, BufferSet->IndexBuffer, CollisionMaterialInstance, bDrawWireframe, SDPG_World, ViewIndex, DynamicPrimitiveUniformBuffer)
425       Объявляет — const bool bDrawSimpleWireframeCollision = (EngineShowFlags.Collision && IsCollisionEnabled() && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple);
427       Если ((bDrawSimpleCollision || bDrawSimpleWireframeCollision))
429         Если (ParentBaseComponent->GetBodySetup())
432           Если (FMath::Abs(GetLocalToWorld().Determinant()) > UE_SMALL_NUMBER)
434             Объявляет — const bool bDrawSolid = !bDrawSimpleWireframeCollision;
436             Если (AllowDebugViewmodes() && bDrawSolid)
439               Объявляет — FColoredMaterialRenderProxy* SolidMaterialInstance = new FColoredMaterialRenderProxy( GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy(), GetWireframeColor() );
444               Вызывает Collector.RegisterOneFrameMaterialProxy(SolidMaterialInstance)
446               Объявляет — FTransform GeomTransform(GetLocalToWorld());
447               Вызывает CachedAggGeom.GetAggGeom(GeomTransform, GetWireframeColor().ToFColor(true), SolidMaterialInstance, false, true, AlwaysHasVelocity(), ViewIndex, Collector)
450             Иначе
452               Объявляет — FTransform GeomTransform(GetLocalToWorld());
453               Вызывает CachedAggGeom.GetAggGeom(GeomTransform, GetSelectionColor(SimpleCollisionColor, bProxyIsSelected, IsHovered()).ToFColor(true), NULL, bOwnerIsNull, false, AlwaysHasVelocity(), ViewIndex, Collector)
```

<a id="sym-1439865"></a>

## FBaseDynamicMeshSceneProxy::DrawBatch

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 466 · function

```
void FBaseDynamicMeshSceneProxy::DrawBatch(FMeshElementCollector & Collector,const FMeshRenderBufferSet & RenderBuffers,const FDynamicMeshIndexBuffer32 & IndexBuffer,FMaterialRenderProxy * UseMaterial,bool bWireframe,ESceneDepthPriorityGroup DepthPriority,int ViewIndex,FDynamicPrimitiveUniformBuffer & DynamicPrimitiveUniformBuffer) const
```

AST · строки 466–503

```
468 Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
469 Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
470 Записывает в BatchElement.IndexBuffer значение &IndexBuffer
471 Записывает в Mesh.bWireframe значение bWireframe
472 Записывает в Mesh.bDisableBackfaceCulling значение bTwoSided
473 Записывает в Mesh.VertexFactory значение &RenderBuffers.VertexFactory
474 Записывает в Mesh.MaterialRenderProxy значение UseMaterial
476 Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
478 Записывает в BatchElement.FirstIndex значение 0
479 Записывает в BatchElement.NumPrimitives значение IndexBuffer.Indices.Num() / 3
480 Записывает в BatchElement.MinVertexIndex значение 0
481 Записывает в BatchElement.MaxVertexIndex значение RenderBuffers.PositionVertexBuffer.GetNumVertices() - 1
482 Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
483 Записывает в Mesh.Type значение PT_TriangleList
484 Записывает в Mesh.DepthPriorityGroup значение DepthPriority
486 Записывает в Mesh.bCanApplyViewModeOverrides значение (bWireframe) ? false : this->bEnableViewModeOverrides
488 Перебор — for (ERuntimeVirtualTextureMaterialType MaterialType : RuntimeVirtualTextureMaterialTypes)
490   Объявляет — FMeshBatch& VirtualMesh = Collector.AllocateMesh();
491   Записывает в VirtualMesh значение Mesh
492   Записывает в VirtualMesh.CastShadow значение 0
493   Записывает в VirtualMesh.bUseAsOccluder значение 0
494   Записывает в VirtualMesh.bUseForDepthPass значение 0
495   Записывает в VirtualMesh.bUseForMaterial значение 0
496   Записывает в VirtualMesh.bDitheredLODTransition значение 0
497   Записывает в VirtualMesh.bRenderToVirtualTexture значение 1
498   Записывает в VirtualMesh.RuntimeVirtualTextureMaterialType значение (uint32)MaterialType
499   Вызывает Collector.AddMesh(ViewIndex, VirtualMesh)
502 Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-1439866"></a>

## FBaseDynamicMeshSceneProxy::CreateHitProxies

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 506 · function

```
HHitProxy * FBaseDynamicMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 506–509

```
508 Возвращает FBaseDynamicMeshSceneProxy::CreateHitProxies(Component->GetPrimitiveComponentInterface(), OutHitProxies)
```

<a id="sym-1439867"></a>

## FBaseDynamicMeshSceneProxy::CreateHitProxies

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 511 · function

```
HHitProxy * FBaseDynamicMeshSceneProxy::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 511–526

```
517 Объявляет — HHitProxy* HitProxy = ComponentInterface->CreateMeshHitProxy(0, 0);
518 Если (HitProxy)
520   Вызывает OutHitProxies.Add(HitProxy)
521   Возвращает HitProxy
525 Возвращает FPrimitiveSceneProxy::CreateHitProxies(ComponentInterface, OutHitProxies)
```

<a id="sym-1439868"></a>

## FBaseDynamicMeshSceneProxy::AllowStaticDrawPath

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 529 · function

```
bool FBaseDynamicMeshSceneProxy::AllowStaticDrawPath(const FSceneView * View) const
```

AST · строки 529–554

```
531 Объявляет — bool bAllowDebugViews = AllowDebugViewmodes();
532 Если (!bAllowDebugViews)
534   Возвращает true
536 Объявляет — const FEngineShowFlags& EngineShowFlags = View->Family->EngineShowFlags;
537 Объявляет — bool bWantWireframeOnShaded = ParentBaseComponent->GetEnableWireframeRenderPass();
538 Объявляет — bool bWireframe = EngineShowFlags.Wireframe || bWantWireframeOnShaded;
539 Если (bWireframe)
541   Возвращает false
543 Объявляет — bool bDrawSimpleCollision = false, bDrawComplexCollision = false;
544 Объявляет — bool bDrawCollisionView = IsCollisionView(EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
545 Объявляет — bool bDrawCollisionFlags = EngineShowFlags.Collision && IsCollisionEnabled();
546 Объявляет — bool bDrawCollision = bDrawCollisionFlags || bDrawSimpleCollision || bDrawCollisionView;
547 Если (bDrawCollision)
549   Возвращает false
551 Объявляет — bool bIsSelected = IsSelected();
552 Объявляет — bool bColorOverrides = (bIsSelected && EngineShowFlags.VertexColors) || (ParentBaseComponent->ColorMode != EDynamicMeshComponentColorOverrideMode::None);
553 Возвращает !bColorOverrides
```

<a id="sym-1439869"></a>

## FBaseDynamicMeshSceneProxy::DrawStaticElements

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 557 · function

```
void FBaseDynamicMeshSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 557–648

```
559 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BaseDynamicMeshSceneProxy_DrawStaticElements)
561 Если (!bPreferStaticDrawPath)
563   Завершает вызов без значения
566 Объявляет — UMaterialInterface* UseSecondaryMaterial = nullptr;
567 Если (ParentBaseComponent->HasSecondaryRenderMaterial())
569   Записывает в UseSecondaryMaterial значение ParentBaseComponent->GetSecondaryRenderMaterial()
571 Объявляет — bool bDrawSecondaryBuffers = ParentBaseComponent->GetSecondaryBuffersVisibility();
573 Объявляет — ESceneDepthPriorityGroup DepthPriority = SDPG_World;
575 Объявляет — const int32 NumRuntimeVirtualTextureTypes = RuntimeVirtualTextureMaterialTypes.Num();
577 Объявляет — TArray<FMeshRenderBufferSet*> Buffers;
578 Вызывает GetActiveRenderBufferSets(Buffers)
579 Вызывает PDI->ReserveMemoryForMeshes(Buffers.Num() * (1 + NumRuntimeVirtualTextureTypes))
582 Объявляет — int32 SectionIndexCounter = 0;
583 Перебор — for (FMeshRenderBufferSet* BufferSet : Buffers)
585   Если (BufferSet->TriangleCount == 0)
587     Переходит к следующей итерации — continue;
590   Объявляет — UMaterialInterface* UseMaterial = BufferSet->Material;
591   Если (ParentBaseComponent->HasOverrideRenderMaterial(0))
593     Записывает в UseMaterial значение ParentBaseComponent->GetOverrideRenderMaterial(0)
595   Объявляет — FMaterialRenderProxy* MaterialProxy = UseMaterial->GetRenderProxy();
598   Объявляет — FScopeLock BuffersLock(&BufferSet->BuffersLock);
600   Объявляет — FMeshBatch MeshBatch;
602   Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
603   Записывает в BatchElement.IndexBuffer значение &BufferSet->IndexBuffer
604   Записывает в MeshBatch.VertexFactory значение &BufferSet->VertexFactory
605   Записывает в MeshBatch.MaterialRenderProxy значение MaterialProxy
607   Записывает в BatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
608   Записывает в BatchElement.NumPrimitives значение BufferSet->IndexBuffer.Indices.Num() / 3
609   Записывает в BatchElement.FirstIndex значение 0
610   Записывает в BatchElement.MinVertexIndex значение 0
611   Записывает в BatchElement.MaxVertexIndex значение BufferSet->PositionVertexBuffer.GetNumVertices() - 1
612   Записывает в MeshBatch.ReverseCulling значение IsLocalToWorldDeterminantNegative()
613   Записывает в MeshBatch.Type значение PT_TriangleList
614   Записывает в MeshBatch.DepthPriorityGroup значение DepthPriority
615   Записывает в MeshBatch.bCanApplyViewModeOverrides значение this->bEnableViewModeOverrides
616   Записывает в MeshBatch.LODIndex значение 0
617   Записывает в MeshBatch.SegmentIndex значение SectionIndexCounter
618   Записывает в MeshBatch.MeshIdInPrimitive значение SectionIndexCounter
619   Операция — SectionIndexCounter++
621   Записывает в MeshBatch.LCI значение nullptr
622   Записывает в MeshBatch.CastShadow значение true
623   Записывает в MeshBatch.bUseForMaterial значение true
624   Записывает в MeshBatch.bDitheredLODTransition значение false
625   Записывает в MeshBatch.bUseForDepthPass значение true
626   Записывает в MeshBatch.bUseAsOccluder значение ShouldUseAsOccluder()
628   Если (NumRuntimeVirtualTextureTypes > 0)
630     Объявляет — FMeshBatch VirtualMeshBatch(MeshBatch);
631     Записывает в VirtualMeshBatch.CastShadow значение 0
632     Записывает в VirtualMeshBatch.bUseAsOccluder значение 0
633     Записывает в VirtualMeshBatch.bUseForDepthPass значение 0
634     Записывает в VirtualMeshBatch.bUseForMaterial значение 0
635     Записывает в VirtualMeshBatch.bDitheredLODTransition значение 0
636     Записывает в VirtualMeshBatch.bRenderToVirtualTexture значение 1
638     Перебор — for (ERuntimeVirtualTextureMaterialType MaterialType : RuntimeVirtualTextureMaterialTypes)
640       Записывает в VirtualMeshBatch.RuntimeVirtualTextureMaterialType значение (uint32)MaterialType
641       Вызывает PDI->DrawMesh(VirtualMeshBatch, FLT_MAX)
645   Вызывает PDI->DrawMesh(MeshBatch, FLT_MAX)
```

<a id="sym-1439870"></a>

## FBaseDynamicMeshSceneProxy::SetCollisionData

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 651 · function

```
void FBaseDynamicMeshSceneProxy::SetCollisionData()
```

AST · строки 651–674

```
653 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
654   Объявляет — FScopeLock Lock(&CachedCollisionLock);
655   Записывает в bHasCollisionData значение true
656   Записывает в bOwnerIsNull значение ParentBaseComponent->GetOwner() == nullptr
657   Записывает в bHasComplexMeshData значение false
658   Если (UBodySetup* BodySetup = ParentBaseComponent->GetBodySetup())
660     Записывает в CollisionTraceFlag значение BodySetup->GetCollisionTraceFlag()
661     Записывает в CachedAggGeom значение BodySetup->AggGeom
663     Если (IInterface_CollisionDataProvider* CDP = Cast<IInterface_CollisionDataProvider>(ParentBaseComponent))
665       Записывает в bHasComplexMeshData значение CDP->ContainsPhysicsTriMeshData(BodySetup->bMeshCollideAll)
668   Иначе
670     Записывает в CachedAggGeom значение FKAggregateGeom()
672   Записывает в CollisionResponse значение ParentBaseComponent->GetCollisionResponseToChannels()
```

<a id="sym-1439871"></a>

## FBaseDynamicMeshSceneProxy::IsRayTracingRelevant

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 678 · function

```
bool FBaseDynamicMeshSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 678–681

```
680 Возвращает true
```

<a id="sym-1439872"></a>

## FBaseDynamicMeshSceneProxy::HasRayTracingRepresentation

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 683 · function

```
bool FBaseDynamicMeshSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 683–686

```
685 Возвращает true
```

<a id="sym-1439873"></a>

## FBaseDynamicMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 689 · function

```
void FBaseDynamicMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 689–766

```
691 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BaseDynamicMeshSceneProxy_GetDynamicRayTracingInstances)
693 Объявляет — ESceneDepthPriorityGroup DepthPriority = SDPG_World;
695 Объявляет — TArray<FMeshRenderBufferSet*> Buffers;
696 Вызывает GetActiveRenderBufferSets(Buffers)
699 Объявляет — UMaterialInterface* ForceOverrideMaterial = nullptr;
700 Объявляет — const bool bVertexColor = ParentBaseComponent->ColorMode == EDynamicMeshComponentColorOverrideMode::VertexColors || ParentBaseComponent->ColorMode == EDynamicMeshComponentColorOverrideMode::Polygroups || ParentBaseComponent->ColorMode == EDynamicMeshComponentColorOverrideMode::Constant;
703 Если (bVertexColor)
705   Записывает в ForceOverrideMaterial значение UBaseDynamicMeshComponent::GetDefaultVertexColorMaterial_RenderThread()
708 Объявляет — UMaterialInterface* UseSecondaryMaterial = ForceOverrideMaterial;
709 Если (ParentBaseComponent->HasSecondaryRenderMaterial() && ForceOverrideMaterial == nullptr)
711   Записывает в UseSecondaryMaterial значение ParentBaseComponent->GetSecondaryRenderMaterial()
713 Объявляет — bool bDrawSecondaryBuffers = ParentBaseComponent->GetSecondaryBuffersVisibility();
716 Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
717 Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
718 Вызывает BuildUniformShaderParameters(Builder)
719 Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
722 Перебор — for (FMeshRenderBufferSet* BufferSet : Buffers)
724   Объявляет — UMaterialInterface* UseMaterial = BufferSet->Material;
725   Если (ParentBaseComponent->HasOverrideRenderMaterial(0))
727     Записывает в UseMaterial значение ParentBaseComponent->GetOverrideRenderMaterial(0)
729   Если (ForceOverrideMaterial)
731     Записывает в UseMaterial значение ForceOverrideMaterial
733   Объявляет — FMaterialRenderProxy* MaterialProxy = UseMaterial->GetRenderProxy();
735   Если (BufferSet->TriangleCount == 0)
737     Переходит к следующей итерации — continue;
739   Если (BufferSet->bIsRayTracingDataValid == false)
741     Переходит к следующей итерации — continue;
745   Объявляет — FScopeLock BuffersLock(&BufferSet->BuffersLock);
748   Если (BufferSet->IndexBuffer.Indices.Num() > 0 && BufferSet->PrimaryRayTracingGeometry.IsValid())
751     Вызывает ensure(BufferSet->PrimaryRayTracingGeometry.GetInitializer().IndexBuffer.IsValid())
752     Вызывает DrawRayTracingBatch(Collector, *BufferSet, BufferSet->IndexBuffer, BufferSet->PrimaryRayTracingGeometry, MaterialProxy, DepthPriority, DynamicPrimitiveUniformBuffer)
756   Объявляет — FMaterialRenderProxy* UseSecondaryMaterialProxy = (UseSecondaryMaterial != nullptr) ? UseSecondaryMaterial->GetRenderProxy() : MaterialProxy;
757   Если (bDrawSecondaryBuffers && BufferSet->SecondaryIndexBuffer.Indices.Num() > 0 && UseSecondaryMaterialProxy != nullptr && BufferSet->SecondaryRayTracingGeometry.IsValid())
762     Вызывает ensure(BufferSet->SecondaryRayTracingGeometry.GetInitializer().IndexBuffer.IsValid())
763     Вызывает DrawRayTracingBatch(Collector, *BufferSet, BufferSet->SecondaryIndexBuffer, BufferSet->SecondaryRayTracingGeometry, UseSecondaryMaterialProxy, DepthPriority, DynamicPrimitiveUniformBuffer)
```

<a id="sym-1439874"></a>

## FBaseDynamicMeshSceneProxy::DrawRayTracingBatch

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 768 · function

```
void FBaseDynamicMeshSceneProxy::DrawRayTracingBatch(FRayTracingInstanceCollector & Collector,const FMeshRenderBufferSet & RenderBuffers,const FDynamicMeshIndexBuffer32 & IndexBuffer,FRayTracingGeometry & RayTracingGeometry,FMaterialRenderProxy * UseMaterialProxy,ESceneDepthPriorityGroup DepthPriority,FDynamicPrimitiveUniformBuffer & DynamicPrimitiveUniformBuffer) const
```

AST · строки 768–816

```
770 Вызывает ensure(RayTracingGeometry.GetInitializer().IndexBuffer.IsValid())
772 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
773 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
777 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
778 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
780 Объявляет — const FSceneView* FirstActiveView = Views[FirstActiveViewIndex];
782 Объявляет — FRayTracingInstance RayTracingInstance;
783 Записывает в RayTracingInstance.Geometry значение &RayTracingGeometry
784 Вызывает RayTracingInstance.InstanceTransforms.Add(GetLocalToWorld())
786 Объявляет — uint32 SectionIdx = 0;
787 Объявляет — FMeshBatch MeshBatch;
789 Записывает в MeshBatch.VertexFactory значение &RenderBuffers.VertexFactory
790 Записывает в MeshBatch.SegmentIndex значение 0
791 Записывает в MeshBatch.MaterialRenderProxy значение UseMaterialProxy
792 Записывает в MeshBatch.Type значение PT_TriangleList
793 Записывает в MeshBatch.DepthPriorityGroup значение DepthPriority
794 Записывает в MeshBatch.bCanApplyViewModeOverrides значение this->bEnableViewModeOverrides
795 Записывает в MeshBatch.CastRayTracedShadow значение IsShadowCast(FirstActiveView)
797 Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
798 Записывает в BatchElement.IndexBuffer значение &IndexBuffer
799 Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
800 Записывает в BatchElement.FirstIndex значение 0
801 Записывает в BatchElement.NumPrimitives значение IndexBuffer.Indices.Num() / 3
802 Записывает в BatchElement.MinVertexIndex значение 0
803 Записывает в BatchElement.MaxVertexIndex значение RenderBuffers.PositionVertexBuffer.GetNumVertices() - 1
805 Вызывает RayTracingInstance.Materials.Add(MeshBatch)
807 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
809   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
811     Переходит к следующей итерации — continue;
814   Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-1439875"></a>

## FBaseDynamicMeshSceneProxy::GetMeshCardRepresentation

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 825 · function

```
const FCardRepresentationData * FBaseDynamicMeshSceneProxy::GetMeshCardRepresentation() const
```

Возвращает результат MeshCards.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает MeshCards.Get()
```

<a id="sym-1439876"></a>

## FBaseDynamicMeshSceneProxy::UpdateLumenCardsFromBounds

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 831 · function

```
void FBaseDynamicMeshSceneProxy::UpdateLumenCardsFromBounds()
```

AST · строки 831–854

```
833 Если (!bVisibleInLumenScene || !UE::DynamicMesh::AllowLumenCardGeneration())
835   Вызывает MeshCards.Reset()
836   Завершает вызов без значения
839 Объявляет — FBox Box = ParentBaseComponent->GetLocalBounds().GetBox();
841 Если (MeshCards.IsValid() == false)
843   Записывает в MeshCards значение MakePimpl<FCardRepresentationData>()
846 Записывает в *MeshCards значение FCardRepresentationData()
847 Объявляет — FMeshCardsBuildData& CardData = MeshCards->MeshCardsBuildData;
849 Записывает в CardData.Bounds значение Box
851 Записывает в CardData.bMostlyTwoSided значение true
853 Вызывает MeshCardRepresentation::SetCardsFromBounds(CardData)
```

<a id="sym-1439877"></a>

## FBaseDynamicMeshSceneProxy::ComputeDistanceFieldForMesh

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 858 · function

```
TUniquePtr<FDistanceFieldVolumeData> FBaseDynamicMeshSceneProxy::ComputeDistanceFieldForMesh(const FDynamicMesh3 & Mesh,FProgressCancel & Progress,float DistanceFieldResolutionScale,bool bGenerateAsIfTwoSided)
```

AST · строки 858–865

```
864 Возвращает TUniquePtr<FDistanceFieldVolumeData>()
```

<a id="sym-1439878"></a>

## FBaseDynamicMeshSceneProxy::SetNewDistanceField

Source/Runtime/GeometryFramework/Private/Components/BaseDynamicMeshSceneProxy.cpp, строка 867 · function

```
void FBaseDynamicMeshSceneProxy::SetNewDistanceField(TSharedPtr<FDistanceFieldVolumeData> NewDistanceField,bool bInInitialize)
```

AST · строки 867–870

```
869 Вызывает ensureMsgf(false, TEXT("Distance fields not supported"))
```

<a id="sym-1439879"></a>

## UELocal::ConvertChangeFlagsToUpdateFlags

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 61 · function

```
EMeshRenderAttributeFlags UELocal::ConvertChangeFlagsToUpdateFlags(EDynamicMeshAttributeChangeFlags ChangeFlags)
```

AST · строки 61–81

```
63 Объявляет — EMeshRenderAttributeFlags UpdateFlags = EMeshRenderAttributeFlags::None;
64 Если ((ChangeFlags & EDynamicMeshAttributeChangeFlags::VertexPositions) != EDynamicMeshAttributeChangeFlags::Unknown)
66   Обновляет UpdateFlags операцией |= с EMeshRenderAttributeFlags::Positions
68 Если ((ChangeFlags & EDynamicMeshAttributeChangeFlags::NormalsTangents) != EDynamicMeshAttributeChangeFlags::Unknown)
70   Обновляет UpdateFlags операцией |= с EMeshRenderAttributeFlags::VertexNormals
72 Если ((ChangeFlags & EDynamicMeshAttributeChangeFlags::VertexColors) != EDynamicMeshAttributeChangeFlags::Unknown)
74   Обновляет UpdateFlags операцией |= с EMeshRenderAttributeFlags::VertexColors
76 Если ((ChangeFlags & EDynamicMeshAttributeChangeFlags::UVs) != EDynamicMeshAttributeChangeFlags::Unknown)
78   Обновляет UpdateFlags операцией |= с EMeshRenderAttributeFlags::VertexUVs
80 Возвращает UpdateFlags
```

<a id="sym-1439880"></a>

## UDynamicMeshComponent::UDynamicMeshComponent

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 87 · function

```
UDynamicMeshComponent::UDynamicMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 87–100

```
88 Инициализирует — : Super(ObjectInitializer)
90 Записывает в PrimaryComponentTick.bCanEverTick значение false
92 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
94 Записывает в MeshObject значение CreateDefaultSubobject<UDynamicMesh>(TEXT("DynamicMesh"))
97 Записывает в MeshObjectChangedHandle значение MeshObject->OnMeshChanged().AddUObject(this, &UDynamicMeshComponent::OnMeshObjectChanged)
99 Вызывает ResetProxy()
```

<a id="sym-1439881"></a>

## UDynamicMeshComponent::Serialize

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 102 · function

```
void UDynamicMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 102–106

```
104 Вызывает Super::Serialize(Ar)
105 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
```

<a id="sym-1439882"></a>

## UDynamicMeshComponent::PostLoad

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 108 · function

```
void UDynamicMeshComponent::PostLoad()
```

AST · строки 108–143

```
110 Вызывает Super::PostLoad()
112 Объявляет — const int32 UE5ReleaseStreamObjectVersion = GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID);
113 Если (UE5ReleaseStreamObjectVersion < FUE5ReleaseStreamObjectVersion::DynamicMeshComponentsDefaultUseExternalTangents)
116   Если (TangentsType == EDynamicMeshComponentTangentsMode::Default)
118     Записывает в TangentsType значение EDynamicMeshComponentTangentsMode::NoTangents
125 Если (ensure(MeshObject != nullptr) == false)
127   Записывает в MeshObject значение NewObject<UDynamicMesh>(this, TEXT("DynamicMesh"))
130 Записывает в MeshObjectChangedHandle значение MeshObject->OnMeshChanged().AddUObject(this, &UDynamicMeshComponent::OnMeshObjectChanged)
132 Вызывает ResetProxy()
136 Если (MeshBodySetup && IsTemplate())
138   Вызывает MeshBodySetup->SetFlags(RF_Public | RF_ArchetypeObject)
142 Вызывает GetBodySetup()
```

<a id="sym-1439883"></a>

## UDynamicMeshComponent::PostEditImport

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 145 · function

```
void UDynamicMeshComponent::PostEditImport()
```

AST · строки 145–155

```
147 Вызывает Super::PostEditImport()
150 Если (ensure(MeshObject != nullptr) == false)
152   Записывает в MeshObject значение NewObject<UDynamicMesh>(this, TEXT("DynamicMesh"))
153   Записывает в MeshObjectChangedHandle значение MeshObject->OnMeshChanged().AddUObject(this, &UDynamicMeshComponent::OnMeshObjectChanged)
```

<a id="sym-1439884"></a>

## UDynamicMeshComponent::PostEditChangeProperty

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 158 · function

```
void UDynamicMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 158–180

```
160 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
162 Объявляет — const FName PropName = PropertyChangedEvent.GetPropertyName();
163 Если (PropName == GET_MEMBER_NAME_CHECKED(UDynamicMeshComponent, TangentsType))
165   Вызывает InvalidateAutoCalculatedTangents()
167 Иначе
167   Если ( (PropName == GET_MEMBER_NAME_CHECKED(UDynamicMeshComponent, bEnableComplexCollision)) || (PropName == GET_MEMBER_NAME_CHECKED(UDynamicMeshComponent, CollisionType)) || (PropName == GET_MEMBER_NAME_CHECKED(UDynamicMeshComponent, bDeferCollisionUpdates)) )
171     Если (bDeferCollisionUpdates)
173       Вызывает InvalidatePhysicsData()
175     Иначе
177       Вызывает RebuildPhysicsData()
```

<a id="sym-1439885"></a>

## UDynamicMeshComponent::SetMesh

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 184 · function

```
void UDynamicMeshComponent::SetMesh(UE::Geometry::FDynamicMesh3 && MoveMesh)
```

AST · строки 184–190

```
186 Если (ensure(MeshObject) && ensureMsgf(IsEditable(), TEXT("Attempted to modify the internal mesh of a UDynamicMeshComponent that is not editable")))
188   Вызывает MeshObject->SetMesh(MoveTemp(MoveMesh))
```

<a id="sym-1439886"></a>

## UDynamicMeshComponent::ProcessMesh

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 193 · function

```
void UDynamicMeshComponent::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

AST · строки 193–200

```
196 Если (MeshObject)
198   Вызывает MeshObject->ProcessMesh(ProcessFunc)
```

<a id="sym-1439887"></a>

## UDynamicMeshComponent::EditMesh

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 203 · function

```
void UDynamicMeshComponent::EditMesh(TFunctionRef<void (UE::Geometry::FDynamicMesh3 &)> EditFunc,EDynamicMeshComponentRenderUpdateMode UpdateMode,EDynamicMeshChangeType ChangeType,EDynamicMeshAttributeChangeFlags ChangeFlags)
```

AST · строки 203–216

```
208 Если (MeshObject && ensureMsgf(IsEditable(), TEXT("Attempted to modify the internal mesh of a UDynamicMeshComponent that is not editable")))
210   Вызывает MeshObject->EditMesh(EditFunc, ChangeType, ChangeFlags)
211   Если (UpdateMode != EDynamicMeshComponentRenderUpdateMode::NoUpdate)
213     Вызывает NotifyMeshUpdated()
```

<a id="sym-1439888"></a>

## UDynamicMeshComponent::SetRenderMeshPostProcessor

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 219 · function

```
void UDynamicMeshComponent::SetRenderMeshPostProcessor(TUniquePtr<IRenderMeshPostProcessor> Processor)
```

AST · строки 219–239

```
221 Если (!ensure(MeshObject))
223   Завершает вызов без значения
226 Записывает в RenderMeshPostProcessor значение MoveTemp(Processor)
227 Если (RenderMeshPostProcessor)
229   Если (!RenderMesh)
231     Записывает в RenderMesh значение MakeUnique<FDynamicMesh3>(*GetMesh())
234 Иначе
237   Записывает в RenderMesh значение nullptr
```

<a id="sym-1439889"></a>

## UDynamicMeshComponent::GetRenderMesh

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 241 · function

```
FDynamicMesh3 * UDynamicMeshComponent::GetRenderMesh()
```

AST · строки 241–251

```
243 Если (RenderMeshPostProcessor && RenderMesh)
245   Возвращает RenderMesh.Get()
247 Иначе
249   Возвращает GetMesh()
```

<a id="sym-1439890"></a>

## UDynamicMeshComponent::GetRenderMesh

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 253 · function

```
const FDynamicMesh3 * UDynamicMeshComponent::GetRenderMesh() const
```

AST · строки 253–263

```
255 Если (RenderMeshPostProcessor && RenderMesh)
257   Возвращает RenderMesh.Get()
259 Иначе
261   Возвращает GetMesh()
```

<a id="sym-1439891"></a>

## UDynamicMeshComponent::ApplyTransform

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 268 · function

```
void UDynamicMeshComponent::ApplyTransform(const FTransform3d & Transform,bool bInvert)
```

AST · строки 268–284

```
270 Если (ensure(MeshObject) && ensureMsgf(IsEditable(), TEXT("Attempted to modify the internal mesh of a UDynamicMeshComponent that is not editable")))
272   Вызывает MeshObject->EditMesh([&](FDynamicMesh3& EditMesh) { if (bInvert) { MeshTransforms::ApplyTransformInverse(EditMesh, Transform, true); } else { MeshTransforms::ApplyTransform(EditMesh, Transform, true); } }, EDynamicMeshChangeType::DeformationEdit, EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents, /*bDeferChangeEvents*/ false)
```

<a id="sym-1439892"></a>

## UDynamicMeshComponent::ApplyTransform::__anon8a8e6df60202

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 273 · function

```
UDynamicMeshComponent::ApplyTransform::__anon8a8e6df60202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 273–282

```
272 Захват лямбды — [&]
274 Если (bInvert)
276   Вызывает MeshTransforms::ApplyTransformInverse(EditMesh, Transform, true)
278 Иначе
280   Вызывает MeshTransforms::ApplyTransform(EditMesh, Transform, true)
```

<a id="sym-1439893"></a>

## UDynamicMeshComponent::ValidateMaterialSlots

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 288 · function

```
bool UDynamicMeshComponent::ValidateMaterialSlots(bool bCreateIfMissing,bool bDeleteExtraSlots)
```

AST · строки 288–321

```
290 Объявляет — int32 MaxMeshMaterialID = 0;
291 Вызывает ProcessMesh([&](const FDynamicMesh3& EditMesh) { if (EditMesh.HasAttributes() && EditMesh.Attributes()->HasMaterialID() && EditMesh.Attributes()->GetMaterialID() != nullptr) { const FDynamicMeshMaterialAttribute* MaterialIDs = EditMesh.Attributes()->GetMaterialID(); for (int TriangleID : EditMesh.TriangleIndicesItr()) { MaxMeshMaterialID = FMath::Max(MaxMeshMaterialID, MaterialIDs->GetValue(TriangleID)); } } })
302 Объявляет — int32 NumRequiredMaterials = MaxMeshMaterialID + 1;
304 Объявляет — int32 NumMaterials = GetNumMaterials();
305 Если ( bCreateIfMissing && NumMaterials < NumRequiredMaterials )
307   Цикл — for (int32 k = NumMaterials; k < NumRequiredMaterials; ++k)
309     Вызывает SetMaterial(k, nullptr)
312 Записывает в NumMaterials значение GetNumMaterials()
314 Если (bDeleteExtraSlots && NumMaterials > NumRequiredMaterials)
316   Вызывает SetNumMaterials(NumRequiredMaterials)
318 Записывает в NumMaterials значение GetNumMaterials()
320 Возвращает (NumMaterials == NumRequiredMaterials)
```

<a id="sym-1439894"></a>

## UDynamicMeshComponent::ValidateMaterialSlots::__anon8a8e6df60302

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 292 · function

```
UDynamicMeshComponent::ValidateMaterialSlots::__anon8a8e6df60302(const FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 292–301

```
291 Захват лямбды — [&]
293 Если (EditMesh.HasAttributes() && EditMesh.Attributes()->HasMaterialID() && EditMesh.Attributes()->GetMaterialID() != nullptr)
295   Объявляет — const FDynamicMeshMaterialAttribute* MaterialIDs = EditMesh.Attributes()->GetMaterialID();
296   Перебор — for (int TriangleID : EditMesh.TriangleIndicesItr())
298     Записывает в MaxMeshMaterialID значение FMath::Max(MaxMeshMaterialID, MaterialIDs->GetValue(TriangleID))
```

<a id="sym-1439895"></a>

## UDynamicMeshComponent::ConfigureMaterialSet

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 324 · function

```
void UDynamicMeshComponent::ConfigureMaterialSet(const TArray<UMaterialInterface * > & NewMaterialSet,bool bDeleteExtraSlots)
```

AST · строки 324–334

```
326 Цикл — for (int k = 0; k < NewMaterialSet.Num(); ++k)
328   Вызывает SetMaterial(k, NewMaterialSet[k])
330 Если (bDeleteExtraSlots)
332   Вызывает SetNumMaterials(NewMaterialSet.Num())
```

<a id="sym-1439896"></a>

## UDynamicMeshComponent::SetTangentsType

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 337 · function

```
void UDynamicMeshComponent::SetTangentsType(EDynamicMeshComponentTangentsMode NewTangentsType)
```

AST · строки 337–344

```
339 Если (NewTangentsType != TangentsType)
341   Записывает в TangentsType значение NewTangentsType
342   Вызывает InvalidateAutoCalculatedTangents()
```

<a id="sym-1439897"></a>

## UDynamicMeshComponent::InvalidateAutoCalculatedTangents

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 346 · function

```
void UDynamicMeshComponent::InvalidateAutoCalculatedTangents()
```

Выполняет присваивание bAutoCalculatedTangentsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в bAutoCalculatedTangentsValid значение false
```

<a id="sym-1439898"></a>

## UDynamicMeshComponent::GetAutoCalculatedTangents

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 351 · function

```
const UE::Geometry::FMeshTangentsf * UDynamicMeshComponent::GetAutoCalculatedTangents()
```

AST · строки 351–359

```
353 Если (ensure(MeshObject) && GetTangentsType() == EDynamicMeshComponentTangentsMode::AutoCalculated && GetDynamicMesh()->GetMeshRef().HasAttributes())
355   Вызывает UpdateAutoCalculatedTangents()
356   Возвращает (bAutoCalculatedTangentsValid) ? &AutoCalculatedTangents : nullptr
358 Возвращает nullptr
```

<a id="sym-1439899"></a>

## UDynamicMeshComponent::UpdateAutoCalculatedTangents

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 361 · function

```
void UDynamicMeshComponent::UpdateAutoCalculatedTangents()
```

AST · строки 361–381

```
363 Если (GetTangentsType() == EDynamicMeshComponentTangentsMode::AutoCalculated && bAutoCalculatedTangentsValid == false)
365   Вызывает GetDynamicMesh()->ProcessMesh([&](const FDynamicMesh3& Mesh) { if (Mesh.HasAttributes()) { const FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->PrimaryUV(); const FDynamicMeshNormalOverlay* NormalOverlay = Mesh.Attributes()->PrimaryNormals(); if (UVOverlay && NormalOverlay) { AutoCalculatedTangents.SetMesh(&Mesh); AutoCalculatedTangents.ComputeTriVertexTangents(NormalOverlay, UVOverlay, FComputeTangentsOptions()); AutoCalculatedTangents.SetMesh(nullptr); bAutoCalculatedTangentsValid = true; } } })
```

<a id="sym-1439900"></a>

## UDynamicMeshComponent::UpdateAutoCalculatedTangents::__anon8a8e6df60402

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 366 · function

```
UDynamicMeshComponent::UpdateAutoCalculatedTangents::__anon8a8e6df60402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 366–379

```
365 Захват лямбды — [&]
367 Если (Mesh.HasAttributes())
369   Объявляет — const FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->PrimaryUV();
370   Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = Mesh.Attributes()->PrimaryNormals();
371   Если (UVOverlay && NormalOverlay)
373     Вызывает AutoCalculatedTangents.SetMesh(&Mesh)
374     Вызывает AutoCalculatedTangents.ComputeTriVertexTangents(NormalOverlay, UVOverlay, FComputeTangentsOptions())
375     Вызывает AutoCalculatedTangents.SetMesh(nullptr)
376     Записывает в bAutoCalculatedTangentsValid значение true
```

<a id="sym-1439901"></a>

## UDynamicMeshComponent::UpdateLocalBounds

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 386 · function

```
void UDynamicMeshComponent::UpdateLocalBounds()
```

AST · строки 386–396

```
388 Записывает в LocalBounds значение MeshObject ? GetMesh()->GetBounds(true) : FAxisAlignedBox3d::Empty()
389 Если (LocalBounds.MaxDim() <= 0)
394   Записывает в LocalBounds значение FAxisAlignedBox3d(FVector3d::Zero(), (double)(KINDA_SMALL_NUMBER + SMALL_NUMBER) )
```

<a id="sym-1439902"></a>

## UDynamicMeshComponent::GetCurrentSceneProxy

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 398 · function

```
FDynamicMeshSceneProxy * UDynamicMeshComponent::GetCurrentSceneProxy()
```

AST · строки 398–405

```
400 Если (bProxyValid)
402   Возвращает (FDynamicMeshSceneProxy*)SceneProxy
404 Возвращает nullptr
```

<a id="sym-1439903"></a>

## UDynamicMeshComponent::ResetProxy

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 408 · function

```
void UDynamicMeshComponent::ResetProxy()
```

AST · строки 408–421

```
410 Записывает в bProxyValid значение false
411 Вызывает InvalidateAutoCalculatedTangents()
414 Вызывает MarkRenderStateDirty()
415 Вызывает UpdateLocalBounds()
416 Вызывает UpdateBounds()
420 Вызывает GetDynamicMesh()->PostRealtimeUpdate()
```

<a id="sym-1439904"></a>

## UDynamicMeshComponent::NotifyMeshUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 423 · function

```
void UDynamicMeshComponent::NotifyMeshUpdated()
```

AST · строки 423–431

```
425 Если (MeshObject && RenderMeshPostProcessor)
427   Вызывает RenderMeshPostProcessor->ProcessMesh(*GetMesh(), *RenderMesh)
430 Вызывает ResetProxy()
```

<a id="sym-1439905"></a>

## UDynamicMeshComponent::NotifyMeshModified

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 433 · function

```
void UDynamicMeshComponent::NotifyMeshModified()
```

Передаёт управление NotifyMeshUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает NotifyMeshUpdated()
```

<a id="sym-1439906"></a>

## UDynamicMeshComponent::FastNotifyColorsUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 439 · function

```
void UDynamicMeshComponent::FastNotifyColorsUpdated()
```

AST · строки 439–486

```
441 Если (!ensure(MeshObject))
443   Завершает вызов без значения
447 Если (ensure(!RenderMeshPostProcessor) == false)
449   Вызывает RenderMeshPostProcessor->ProcessMesh(*GetMesh(), *RenderMesh)
450   Вызывает ResetProxy()
451   Завершает вызов без значения
454 Объявляет — FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy();
455 Если (Proxy && AllowFastUpdate())
457   Если (HasTriangleColorFunction() && Proxy->MeshRenderBufferSetConverter.bUsePerTriangleColor == false )
459     Записывает в Proxy->MeshRenderBufferSetConverter.bUsePerTriangleColor значение true
460     Записывает в Proxy->MeshRenderBufferSetConverter.PerTriangleColorFunc значение [this](const FDynamicMesh3* MeshIn, int TriangleID) { return GetTriangleColor(MeshIn, TriangleID); }
462   Иначе
462     Если ( !HasTriangleColorFunction() && Proxy->MeshRenderBufferSetConverter.bUsePerTriangleColor == true)
464       Записывает в Proxy->MeshRenderBufferSetConverter.bUsePerTriangleColor значение false
465       Записывает в Proxy->MeshRenderBufferSetConverter.PerTriangleColorFunc значение nullptr
468   Если (HasVertexColorRemappingFunction() && Proxy->MeshRenderBufferSetConverter.bApplyVertexColorRemapping == false)
470     Записывает в Proxy->MeshRenderBufferSetConverter.bApplyVertexColorRemapping значение true
471     Записывает в Proxy->MeshRenderBufferSetConverter.VertexColorRemappingFunc значение [this](FVector4f& Color) { RemapVertexColor(Color); }
473   Иначе
473     Если (!HasVertexColorRemappingFunction() && Proxy->MeshRenderBufferSetConverter.bApplyVertexColorRemapping == true)
475       Записывает в Proxy->MeshRenderBufferSetConverter.bApplyVertexColorRemapping значение false
476       Записывает в Proxy->MeshRenderBufferSetConverter.VertexColorRemappingFunc значение nullptr
479   Вызывает Proxy->FastUpdateVertices(false, false, true, false)
482 Иначе
484   Вызывает ResetProxy()
```

<a id="sym-1439907"></a>

## UDynamicMeshComponent::FastNotifyColorsUpdated::__anon8a8e6df60502

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 460 · function

```
UDynamicMeshComponent::FastNotifyColorsUpdated::__anon8a8e6df60502(const FDynamicMesh3* MeshIn, int TriangleID)
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — [this]
460 Возвращает GetTriangleColor(MeshIn, TriangleID)
```

<a id="sym-1439908"></a>

## UDynamicMeshComponent::FastNotifyColorsUpdated::__anon8a8e6df60602

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 471 · function

```
UDynamicMeshComponent::FastNotifyColorsUpdated::__anon8a8e6df60602(FVector4f& Color)
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — [this]
471 Вызывает RemapVertexColor(Color)
```

<a id="sym-1439909"></a>

## UDynamicMeshComponent::FastNotifyPositionsUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 490 · function

```
void UDynamicMeshComponent::FastNotifyPositionsUpdated(bool bNormals,bool bColors,bool bUVs)
```

AST · строки 490–529

```
492 Если (!ensure(MeshObject))
494   Завершает вызов без значения
498 Если (ensure(!RenderMeshPostProcessor) == false)
500   Вызывает RenderMeshPostProcessor->ProcessMesh(*GetMesh(), *RenderMesh)
501   Вызывает ResetProxy()
502   Завершает вызов без значения
505 Объявляет — FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy();
506 Если (Proxy && AllowFastUpdate())
509   Объявляет — TFuture<void> UpdateBoundsCalc;
510   Записывает в UpdateBoundsCalc значение Async(DynamicMeshComponentAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastPositionsUpdate_AsyncBoundsUpdate); UpdateLocalBounds(); })
516   Вызывает GetCurrentSceneProxy()->FastUpdateVertices(true, bNormals, bColors, bUVs)
519   Вызывает MarkRenderTransformDirty()
520   Вызывает UpdateBoundsCalc.Wait()
521   Вызывает UpdateBounds()
523   Вызывает GetDynamicMesh()->PostRealtimeUpdate()
525 Иначе
527   Вызывает ResetProxy()
```

<a id="sym-1439910"></a>

## UDynamicMeshComponent::FastNotifyPositionsUpdated::__anon8a8e6df60702

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 511 · function

```
UDynamicMeshComponent::FastNotifyPositionsUpdated::__anon8a8e6df60702()
```

Лямбда AST · строки 511–514

```
510 Захват лямбды — [this]
512 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastPositionsUpdate_AsyncBoundsUpdate)
513 Вызывает UpdateLocalBounds()
```

<a id="sym-1439911"></a>

## UDynamicMeshComponent::FastNotifyVertexAttributesUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 532 · function

```
void UDynamicMeshComponent::FastNotifyVertexAttributesUpdated(bool bNormals,bool bColors,bool bUVs)
```

AST · строки 532–560

```
534 Если (!ensure(MeshObject))
536   Завершает вызов без значения
540 Если (ensure(!RenderMeshPostProcessor) == false)
542   Вызывает RenderMeshPostProcessor->ProcessMesh(*GetMesh(), *RenderMesh)
543   Вызывает ResetProxy()
544   Завершает вызов без значения
547 Объявляет — FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy();
548 Если (Proxy && ensure(bNormals || bColors || bUVs) && AllowFastUpdate())
550   Вызывает GetCurrentSceneProxy()->FastUpdateVertices(false, bNormals, bColors, bUVs)
554   Вызывает GetDynamicMesh()->PostRealtimeUpdate()
556 Иначе
558   Вызывает ResetProxy()
```

<a id="sym-1439912"></a>

## UDynamicMeshComponent::FastNotifyVertexAttributesUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 563 · function

```
void UDynamicMeshComponent::FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags UpdatedAttributes)
```

AST · строки 563–612

```
565 Если (!ensure(MeshObject))
567   Завершает вызов без значения
571 Если (ensure(!RenderMeshPostProcessor) == false)
573   Вызывает RenderMeshPostProcessor->ProcessMesh(*GetMesh(), *RenderMesh)
574   Вызывает ResetProxy()
575   Завершает вызов без значения
578 Объявляет — FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy();
579 Если (Proxy && ensure(UpdatedAttributes != EMeshRenderAttributeFlags::None) && AllowFastUpdate())
581   Объявляет — bool bPositions = (UpdatedAttributes & EMeshRenderAttributeFlags::Positions) != EMeshRenderAttributeFlags::None;
584   Объявляет — TFuture<void> UpdateBoundsCalc;
585   Если (bPositions)
587     Записывает в UpdateBoundsCalc значение Async(DynamicMeshComponentAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexAttribUpdate_AsyncBoundsUpdate); UpdateLocalBounds(); })
594   Вызывает GetCurrentSceneProxy()->FastUpdateVertices(bPositions, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexNormals) != EMeshRenderAttributeFlags::None, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexColors) != EMeshRenderAttributeFlags::None, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexUVs) != EMeshRenderAttributeFlags::None)
599   Если (bPositions)
601     Вызывает MarkRenderTransformDirty()
602     Вызывает UpdateBoundsCalc.Wait()
603     Вызывает UpdateBounds()
606   Вызывает GetDynamicMesh()->PostRealtimeUpdate()
608 Иначе
610   Вызывает ResetProxy()
```

<a id="sym-1439913"></a>

## UDynamicMeshComponent::FastNotifyVertexAttributesUpdated::__anon8a8e6df60802

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 588 · function

```
UDynamicMeshComponent::FastNotifyVertexAttributesUpdated::__anon8a8e6df60802()
```

Лямбда AST · строки 588–591

```
587 Захват лямбды — [this]
589 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexAttribUpdate_AsyncBoundsUpdate)
590 Вызывает UpdateLocalBounds()
```

<a id="sym-1439914"></a>

## UDynamicMeshComponent::FastNotifyUVsUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 614 · function

```
void UDynamicMeshComponent::FastNotifyUVsUpdated()
```

Передаёт управление FastNotifyVertexAttributesUpdated с аргументами EMeshRenderAttributeFlags::VertexUVs. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexUVs)
```

<a id="sym-1439915"></a>

## UDynamicMeshComponent::NotifyMeshVertexAttributesModified

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 620 · function

```
void UDynamicMeshComponent::NotifyMeshVertexAttributesModified(bool bPositions,bool bNormals,bool bUVs,bool bColors)
```

AST · строки 620–645

```
622 Объявляет — EMeshRenderAttributeFlags Flags = EMeshRenderAttributeFlags::None;
623 Если (bPositions)
625   Обновляет Flags операцией |= с EMeshRenderAttributeFlags::Positions
627 Если (bNormals)
629   Обновляет Flags операцией |= с EMeshRenderAttributeFlags::VertexNormals
631 Если (bUVs)
633   Обновляет Flags операцией |= с EMeshRenderAttributeFlags::VertexUVs
635 Если (bColors)
637   Обновляет Flags операцией |= с EMeshRenderAttributeFlags::VertexColors
640 Если (Flags == EMeshRenderAttributeFlags::None)
642   Завершает вызов без значения
644 Вызывает FastNotifyVertexAttributesUpdated(Flags)
```

<a id="sym-1439916"></a>

## UDynamicMeshComponent::FastNotifySecondaryTrianglesChanged

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 649 · function

```
void UDynamicMeshComponent::FastNotifySecondaryTrianglesChanged()
```

AST · строки 649–674

```
651 Если (!ensure(MeshObject))
653   Завершает вызов без значения
657 Если (ensure(!RenderMeshPostProcessor) == false)
659   Вызывает RenderMeshPostProcessor->ProcessMesh(*GetMesh(), *RenderMesh)
660   Вызывает ResetProxy()
661   Завершает вызов без значения
664 Объявляет — FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy();
665 Если (Proxy && AllowFastUpdate())
667   Вызывает GetCurrentSceneProxy()->FastUpdateAllIndexBuffers()
668   Вызывает GetDynamicMesh()->PostRealtimeUpdate()
670 Иначе
672   Вызывает ResetProxy()
```

<a id="sym-1439917"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 677 · function

```
void UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated(const TArray<int32> & Triangles,EMeshRenderAttributeFlags UpdatedAttributes)
```

AST · строки 677–691

```
679 Вызывает FastNotifyDecompositionSetsUpdated([this, &Triangles]() -> TArray<int32> { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastTriangleVertexUpdate_FindSets); // compute list of sets to update TArray<int32> UpdatedSets; for (int32 tid : Triangles) { int32 SetID = Decomposition->GetGroupForTriangle(tid); UpdatedSets.AddUnique(SetID); } return UpdatedSets; }, UpdatedAttributes)
```

<a id="sym-1439918"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated::__anon8a8e6df60902

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 680 · function

```
TArray<int32> UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated::__anon8a8e6df60902()
```

Лямбда AST · строки 680–690

```
679 Захват лямбды — [this, &Triangles]
681 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastTriangleVertexUpdate_FindSets)
683 Объявляет — TArray<int32> UpdatedSets;
684 Перебор — for (int32 tid : Triangles)
686   Объявляет — int32 SetID = Decomposition->GetGroupForTriangle(tid);
687   Вызывает UpdatedSets.AddUnique(SetID)
689 Возвращает UpdatedSets
```

<a id="sym-1439919"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 694 · function

```
void UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated(const TSet<int32> & Triangles,EMeshRenderAttributeFlags UpdatedAttributes)
```

AST · строки 694–708

```
696 Вызывает FastNotifyDecompositionSetsUpdated([this, &Triangles]() -> TArray<int32> { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastTriangleVertexUpdate_FindSets); // compute list of sets to update TArray<int32> UpdatedSets; for (int32 tid : Triangles) { int32 SetID = Decomposition->GetGroupForTriangle(tid); UpdatedSets.AddUnique(SetID); } return UpdatedSets; }, UpdatedAttributes)
```

<a id="sym-1439920"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated::__anon8a8e6df60a02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 697 · function

```
TArray<int32> UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated::__anon8a8e6df60a02()
```

Лямбда AST · строки 697–707

```
696 Захват лямбды — [this, &Triangles]
698 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastTriangleVertexUpdate_FindSets)
700 Объявляет — TArray<int32> UpdatedSets;
701 Перебор — for (int32 tid : Triangles)
703   Объявляет — int32 SetID = Decomposition->GetGroupForTriangle(tid);
704   Вызывает UpdatedSets.AddUnique(SetID)
706 Возвращает UpdatedSets
```

<a id="sym-1439921"></a>

## UDynamicMeshComponent::FastNotifyVerticesUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 710 · function

```
void UDynamicMeshComponent::FastNotifyVerticesUpdated(const TArray<int32> & Vertices,EMeshRenderAttributeFlags UpdatedAttributes)
```

AST · строки 710–744

```
712 Вызывает FastNotifyDecompositionSetsUpdated([this, &Vertices]() -> TArray<int32> { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdate_FindSets); // compute list of sets to update TArray<int32> UpdatedBuffers; int32 NumBuffers = Decomposition->Num(); TArray<std::atomic<bool>> BufferFlags; BufferFlags.SetNum(NumBuffers); for (int32 k = 0; k < NumBuffers; ++k) { BufferFlags[k] = false; } const FDynamicMesh3* Mesh = GetMesh(); check(Mesh); ParallelFor(Vertices.Num(), [&](int32 k) { int32 VID = Vertices[k]; Mesh->EnumerateVertexTriangles(VID, [this, &BufferFlags](int32 TID) { int32 SetID = Decomposition->GetGroupForTriangle(TID); BufferFlags[SetID].store(true, std::memory_order_relaxed); }); }); for (int32 k = 0; k < NumBuffers; ++k) { if (BufferFlags[k]) { UpdatedBuffers.Add(k); } } return UpdatedBuffers; }, UpdatedAttributes)
```

<a id="sym-1439922"></a>

## UDynamicMeshComponent::FastNotifyVerticesUpdated::__anon8a8e6df60b02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 713 · function

```
TArray<int32> UDynamicMeshComponent::FastNotifyVerticesUpdated::__anon8a8e6df60b02()
```

Лямбда AST · строки 713–743

```
712 Захват лямбды — [this, &Vertices]
714 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdate_FindSets)
716 Объявляет — TArray<int32> UpdatedBuffers;
717 Объявляет — int32 NumBuffers = Decomposition->Num();
718 Объявляет — TArray<std::atomic<bool>> BufferFlags;
719 Вызывает BufferFlags.SetNum(NumBuffers)
720 Цикл — for (int32 k = 0; k < NumBuffers; ++k)
722   Записывает в BufferFlags[k] значение false
724 Объявляет — const FDynamicMesh3* Mesh = GetMesh();
725 Вызывает check(Mesh)
726 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VID = Vertices[k]; Mesh->EnumerateVertexTriangles(VID, [this, &BufferFlags](int32 TID) { int32 SetID = Decomposition->GetGroupForTriangle(TID); BufferFlags[SetID].store(true, std::memory_order_relaxed); }); })
735 Цикл — for (int32 k = 0; k < NumBuffers; ++k)
737   Если (BufferFlags[k])
739     Вызывает UpdatedBuffers.Add(k)
742 Возвращает UpdatedBuffers
```

<a id="sym-1439923"></a>

## UDynamicMeshComponent::FastNotifyVerticesUpdated::__anon8a8e6df60b02::__anon8a8e6df60c02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 727 · function

```
UDynamicMeshComponent::FastNotifyVerticesUpdated::__anon8a8e6df60b02::__anon8a8e6df60c02(int32 k)
```

Лямбда AST · строки 727–734

```
726 Захват лямбды — [&]
728 Объявляет — int32 VID = Vertices[k];
729 Вызывает Mesh->EnumerateVertexTriangles(VID, [this, &BufferFlags](int32 TID) { int32 SetID = Decomposition->GetGroupForTriangle(TID); BufferFlags[SetID].store(true, std::memory_order_relaxed); })
```

<a id="sym-1439924"></a>

## UDynamicMeshComponent::FastNotifyVerticesUpdated::__anon8a8e6df60b02::__anon8a8e6df60c02::__anon8a8e6df60d02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 730 · function

```
UDynamicMeshComponent::FastNotifyVerticesUpdated::__anon8a8e6df60b02::__anon8a8e6df60c02::__anon8a8e6df60d02(int32 TID)
```

Лямбда AST · строки 730–733

```
729 Захват лямбды — [this, &BufferFlags]
731 Объявляет — int32 SetID = Decomposition->GetGroupForTriangle(TID);
732 Вызывает BufferFlags[SetID].store(true, std::memory_order_relaxed)
```

<a id="sym-1439925"></a>

## UDynamicMeshComponent::FastNotifyDecompositionSetsUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 746 · function

```
void UDynamicMeshComponent::FastNotifyDecompositionSetsUpdated(TFunctionRef<TArray<int32> (void)> GetUpdatedDecompositionIndices,EMeshRenderAttributeFlags UpdatedAttributes)
```

AST · строки 746–821

```
748 Если (!ensure(MeshObject))
750   Завершает вызов без значения
754 Если (ensure(!RenderMeshPostProcessor) == false)
756   Вызывает RenderMeshPostProcessor->ProcessMesh(*GetMesh(), *RenderMesh)
757   Вызывает ResetProxy()
758   Завершает вызов без значения
761 Объявляет — bool bUpdateSecondarySort = (SecondaryTriFilterFunc) && ((UpdatedAttributes & EMeshRenderAttributeFlags::SecondaryIndexBuffers) != EMeshRenderAttributeFlags::None);
764 Объявляет — FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy();
765 Если (!Proxy || !AllowFastUpdate())
767   Вызывает ResetProxy()
769 Иначе
769   Если (!Decomposition)
771     Вызывает FastNotifyVertexAttributesUpdated(UpdatedAttributes)
772     Если (bUpdateSecondarySort)
774       Вызывает Proxy->FastUpdateAllIndexBuffers()
776     Вызывает GetDynamicMesh()->PostRealtimeUpdate()
778   Иначе
781     Объявляет — TArray<int32> UpdatedSets = GetUpdatedDecompositionIndices();
783     Объявляет — bool bPositions = (UpdatedAttributes & EMeshRenderAttributeFlags::Positions) != EMeshRenderAttributeFlags::None;
786     Объявляет — TFuture<void> UpdateBoundsCalc;
787     Если (bPositions)
789       Записывает в UpdateBoundsCalc значение Async(DynamicMeshComponentAsyncExecTarget, [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastROIUpdate_AsyncBoundsUpdate); UpdateLocalBounds(); })
798     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastROIUpdate_ApplyUpdate)
799     Вызывает Proxy->FastUpdateVertices(UpdatedSets, bPositions, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexNormals) != EMeshRenderAttributeFlags::None, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexColors) != EMeshRenderAttributeFlags::None, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexUVs) != EMeshRenderAttributeFlags::None)
805     Если (bUpdateSecondarySort)
807       Вызывает Proxy->FastUpdateIndexBuffers(UpdatedSets)
811     Если (bPositions)
813       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastROIUpdate_FinalPositionsUpdate)
814       Вызывает MarkRenderTransformDirty()
815       Вызывает UpdateBoundsCalc.Wait()
816       Вызывает UpdateBounds()
819     Вызывает GetDynamicMesh()->PostRealtimeUpdate()
```

<a id="sym-1439926"></a>

## UDynamicMeshComponent::FastNotifyDecompositionSetsUpdated::__anon8a8e6df60e02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 790 · function

```
UDynamicMeshComponent::FastNotifyDecompositionSetsUpdated::__anon8a8e6df60e02()
```

Лямбда AST · строки 790–793

```
789 Захват лямбды — [this]
791 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastROIUpdate_AsyncBoundsUpdate)
792 Вызывает UpdateLocalBounds()
```

<a id="sym-1439927"></a>

## ParallelComputeROIBounds

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 831 · function

```
FAxisAlignedBox3d ParallelComputeROIBounds(const FDynamicMesh3 & Mesh,const TArray<int32> & Triangles)
```

AST · строки 831–858

```
833 Объявляет — FAxisAlignedBox3d FinalBounds = FAxisAlignedBox3d::Empty();
834 Объявляет — FCriticalSection FinalBoundsLock;
835 Объявляет — int32 N = Triangles.Num();
836 Объявляет — constexpr int32 BlockSize = 4096;
837 Объявляет — int32 Blocks = (N / BlockSize) + 1;
838 Вызывает ParallelFor(Blocks, [&](int bi) { FAxisAlignedBox3d BlockBounds = FAxisAlignedBox3d::Empty(); for (int32 k = 0; k < BlockSize; ++k) { int32 i = bi * BlockSize + k; if (i < N) { int32 tid = Triangles[i]; const FIndex3i& TriV = Mesh.GetTriangleRef(tid); BlockBounds.Contain(Mesh.GetVertexRef(TriV.A)); BlockBounds.Contain(Mesh.GetVertexRef(TriV.B)); BlockBounds.Contain(Mesh.GetVertexRef(TriV.C)); } } FinalBoundsLock.Lock(); FinalBounds.Contain(BlockBounds); FinalBoundsLock.Unlock(); })
857 Возвращает FinalBounds
```

<a id="sym-1439928"></a>

## ParallelComputeROIBounds::__anon8a8e6df60f02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 839 · function

```
ParallelComputeROIBounds::__anon8a8e6df60f02(int bi)
```

Лямбда AST · строки 839–856

```
838 Захват лямбды — [&]
840 Объявляет — FAxisAlignedBox3d BlockBounds = FAxisAlignedBox3d::Empty();
841 Цикл — for (int32 k = 0; k < BlockSize; ++k)
843   Объявляет — int32 i = bi * BlockSize + k;
844   Если (i < N)
846     Объявляет — int32 tid = Triangles[i];
847     Объявляет — const FIndex3i& TriV = Mesh.GetTriangleRef(tid);
848     Вызывает BlockBounds.Contain(Mesh.GetVertexRef(TriV.A))
849     Вызывает BlockBounds.Contain(Mesh.GetVertexRef(TriV.B))
850     Вызывает BlockBounds.Contain(Mesh.GetVertexRef(TriV.C))
853 Вызывает FinalBoundsLock.Lock()
854 Вызывает FinalBounds.Contain(BlockBounds)
855 Вызывает FinalBoundsLock.Unlock()
```

<a id="sym-1439929"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 862 · function

```
TFuture<bool> UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute(const TArray<int32> & Triangles,TArray<int32> & UpdateSetsOut,FAxisAlignedBox3d & BoundsOut)
```

AST · строки 862–912

```
867 Если (!ensure(MeshObject) || (!!RenderMeshPostProcessor) || (GetCurrentSceneProxy() == nullptr) || (!Decomposition) || !AllowFastUpdate())
870   Возвращает Async(DynamicMeshComponentAsyncExecTarget, []() { return false; })
873 Возвращает Async(DynamicMeshComponentAsyncExecTarget, [this, &Triangles, &UpdateSetsOut, &BoundsOut]() { TFuture<void> ComputeBounds = Async(DynamicMeshComponentAsyncExecTarget, [this, &BoundsOut, &Triangles]() { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdatePrecomp_CalcBounds); BoundsOut = ParallelComputeROIBounds(*GetMesh(), Triangles); }); TFuture<void> ComputeSets = Async(DynamicMeshComponentAsyncExecTarget, [this, &UpdateSetsOut, &Triangles]() { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdatePrecomp_FindSets); int32 NumBuffers = Decomposition->Num(); TArray<std::atomic<bool>> BufferFlags; BufferFlags.SetNum(NumBuffers); for (int32 k = 0; k < NumBuffers; ++k) { BufferFlags[k] = false; } ParallelFor(Triangles.Num(), [&](int32 k) { int32 SetID = Decomposition->GetGroupForTriangle(Triangles[k]); BufferFlags[SetID] = true; }); UpdateSetsOut.Reset(); for (int32 k = 0; k < NumBuffers; ++k) { if (BufferFlags[k]) { UpdateSetsOut.Add(k); } } }); ComputeSets.Wait(); ComputeBounds.Wait(); return true; })
```

<a id="sym-1439930"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61002

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 870 · function

```
UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61002()
```

Лямбда AST · строки 870–870

```
870 Захват лямбды — []
870 Возвращает false
```

<a id="sym-1439931"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 874 · function

```
UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102()
```

Лямбда AST · строки 874–911

```
873 Захват лямбды — [this, &Triangles, &UpdateSetsOut, &BoundsOut]
875 Объявляет — TFuture<void> ComputeBounds = Async(DynamicMeshComponentAsyncExecTarget, [this, &BoundsOut, &Triangles]() { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdatePrecomp_CalcBounds); BoundsOut = ParallelComputeROIBounds(*GetMesh(), Triangles); });
881 Объявляет — TFuture<void> ComputeSets = Async(DynamicMeshComponentAsyncExecTarget, [this, &UpdateSetsOut, &Triangles]() { TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdatePrecomp_FindSets); int32 NumBuffers = Decomposition->Num(); TArray<std::atomic<bool>> BufferFlags; BufferFlags.SetNum(NumBuffers); for (int32 k = 0; k < NumBuffers; ++k) { BufferFlags[k] = false; } ParallelFor(Triangles.Num(), [&](int32 k) { int32 SetID = Decomposition->GetGroupForTriangle(Triangles[k]); BufferFlags[SetID] = true; }); UpdateSetsOut.Reset(); for (int32 k = 0; k < NumBuffers; ++k) { if (BufferFlags[k]) { UpdateSetsOut.Add(k); } } });
907 Вызывает ComputeSets.Wait()
908 Вызывает ComputeBounds.Wait()
910 Возвращает true
```

<a id="sym-1439932"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102::__anon8a8e6df61202

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 876 · function

```
UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102::__anon8a8e6df61202()
```

Лямбда AST · строки 876–879

```
875 Захват лямбды — [this, &BoundsOut, &Triangles]
877 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdatePrecomp_CalcBounds)
878 Записывает в BoundsOut значение ParallelComputeROIBounds(*GetMesh(), Triangles)
```

<a id="sym-1439933"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102::__anon8a8e6df61302

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 882 · function

```
UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102::__anon8a8e6df61302()
```

Лямбда AST · строки 882–905

```
881 Захват лямбды — [this, &UpdateSetsOut, &Triangles]
883 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdatePrecomp_FindSets)
884 Объявляет — int32 NumBuffers = Decomposition->Num();
885 Объявляет — TArray<std::atomic<bool>> BufferFlags;
886 Вызывает BufferFlags.SetNum(NumBuffers)
887 Цикл — for (int32 k = 0; k < NumBuffers; ++k)
889   Записывает в BufferFlags[k] значение false
891 Вызывает ParallelFor(Triangles.Num(), [&](int32 k) { int32 SetID = Decomposition->GetGroupForTriangle(Triangles[k]); BufferFlags[SetID] = true; })
896 Вызывает UpdateSetsOut.Reset()
897 Цикл — for (int32 k = 0; k < NumBuffers; ++k)
899   Если (BufferFlags[k])
901     Вызывает UpdateSetsOut.Add(k)
```

<a id="sym-1439934"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102::__anon8a8e6df61302::__anon8a8e6df61402

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 892 · function

```
UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_TryPrecompute::__anon8a8e6df61102::__anon8a8e6df61302::__anon8a8e6df61402(int32 k)
```

Лямбда AST · строки 892–895

```
891 Захват лямбды — [&]
893 Объявляет — int32 SetID = Decomposition->GetGroupForTriangle(Triangles[k]);
894 Записывает в BufferFlags[SetID] значение true
```

<a id="sym-1439935"></a>

## UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_ApplyPrecompute

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 915 · function

```
void UDynamicMeshComponent::FastNotifyTriangleVerticesUpdated_ApplyPrecompute(const TArray<int32> & Triangles,EMeshRenderAttributeFlags UpdatedAttributes,TFuture<bool> & Precompute,const TArray<int32> & UpdateSets,const FAxisAlignedBox3d & UpdateSetBounds)
```

AST · строки 915–961

```
922 Вызывает Precompute.Wait()
924 Объявляет — bool bPrecomputeOK = Precompute.Get();
925 Если (bPrecomputeOK == false || GetCurrentSceneProxy() == nullptr || !AllowFastUpdate())
927   Вызывает FastNotifyTriangleVerticesUpdated(Triangles, UpdatedAttributes)
928   Завершает вызов без значения
931 Объявляет — FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy();
932 Объявляет — bool bPositions = (UpdatedAttributes & EMeshRenderAttributeFlags::Positions) != EMeshRenderAttributeFlags::None;
933 Объявляет — bool bUpdateSecondarySort = (SecondaryTriFilterFunc) && ((UpdatedAttributes & EMeshRenderAttributeFlags::SecondaryIndexBuffers) != EMeshRenderAttributeFlags::None);
937 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdate_ApplyUpdate)
938 Вызывает Proxy->FastUpdateVertices(UpdateSets, bPositions, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexNormals) != EMeshRenderAttributeFlags::None, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexColors) != EMeshRenderAttributeFlags::None, (UpdatedAttributes & EMeshRenderAttributeFlags::VertexUVs) != EMeshRenderAttributeFlags::None)
945 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdate_UpdateIndexBuffers)
946 Если (bUpdateSecondarySort)
948   Вызывает Proxy->FastUpdateIndexBuffers(UpdateSets)
952 Если (bPositions)
954   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SimpleDynamicMeshComponent_FastVertexUpdate_FinalPositionsUpdate)
955   Вызывает MarkRenderTransformDirty()
956   Вызывает LocalBounds.Contain(UpdateSetBounds)
957   Вызывает UpdateBounds()
960 Вызывает GetDynamicMesh()->PostRealtimeUpdate()
```

<a id="sym-1439936"></a>

## UDynamicMeshComponent::CreateSceneProxy

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 967 · function

```
FPrimitiveSceneProxy * UDynamicMeshComponent::CreateSceneProxy()
```

AST · строки 967–1017

```
970 Вызывает ensure(GetCurrentSceneProxy() == nullptr)
972 Объявляет — FDynamicMeshSceneProxy* NewProxy = nullptr;
973 Если (MeshObject && GetMesh()->TriangleCount() > 0)
975   Записывает в NewProxy значение new FDynamicMeshSceneProxy(this)
977   Если (TriangleColorFunc)
979     Записывает в NewProxy->MeshRenderBufferSetConverter.bUsePerTriangleColor значение true
980     Записывает в NewProxy->MeshRenderBufferSetConverter.PerTriangleColorFunc значение [this](const FDynamicMesh3* MeshIn, int TriangleID) { return GetTriangleColor(MeshIn, TriangleID); }
982   Иначе
982     Если ( GetColorOverrideMode() == EDynamicMeshComponentColorOverrideMode::Polygroups )
984       Записывает в NewProxy->MeshRenderBufferSetConverter.bUsePerTriangleColor значение true
985       Записывает в NewProxy->MeshRenderBufferSetConverter.PerTriangleColorFunc значение [this](const FDynamicMesh3* MeshIn, int TriangleID) { return GetGroupColor(MeshIn, TriangleID); }
988   Если (HasVertexColorRemappingFunction())
990     Записывает в NewProxy->MeshRenderBufferSetConverter.bApplyVertexColorRemapping значение true
991     Записывает в NewProxy->MeshRenderBufferSetConverter.VertexColorRemappingFunc значение [this](FVector4f& Color) { RemapVertexColor(Color); }
994   Если (SecondaryTriFilterFunc)
996     Записывает в NewProxy->MeshRenderBufferSetConverter.bUseSecondaryTriBuffers значение true
997     Записывает в NewProxy->MeshRenderBufferSetConverter.SecondaryTriFilterFunc значение [this](const FDynamicMesh3* MeshIn, int32 TriangleID) { return (SecondaryTriFilterFunc) ? SecondaryTriFilterFunc(MeshIn, TriangleID) : false; }
1003   Если (Decomposition)
1005     Вызывает NewProxy->InitializeFromDecomposition(Decomposition)
1007   Иначе
1009     Вызывает NewProxy->Initialize()
1012   Вызывает NewProxy->SetVerifyUsedMaterials(bProxyVerifyUsedMaterials)
1015 Записывает в bProxyValid значение true
1016 Возвращает NewProxy
```

<a id="sym-1439937"></a>

## UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61502

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 980 · function

```
UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61502(const FDynamicMesh3* MeshIn, int TriangleID)
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — [this]
980 Возвращает GetTriangleColor(MeshIn, TriangleID)
```

<a id="sym-1439938"></a>

## UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61602

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 985 · function

```
UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61602(const FDynamicMesh3* MeshIn, int TriangleID)
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — [this]
985 Возвращает GetGroupColor(MeshIn, TriangleID)
```

<a id="sym-1439939"></a>

## UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61702

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 991 · function

```
UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61702(FVector4f& Color)
```

Лямбда AST · строки 991–991

```
991 Захват лямбды — [this]
991 Вызывает RemapVertexColor(Color)
```

<a id="sym-1439940"></a>

## UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61802

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 998 · function

```
UDynamicMeshComponent::CreateSceneProxy::__anon8a8e6df61802(const FDynamicMesh3* MeshIn, int32 TriangleID)
```

Лямбда AST · строки 998–1000

```
997 Захват лямбды — [this]
999 Возвращает (SecondaryTriFilterFunc) ? SecondaryTriFilterFunc(MeshIn, TriangleID) : false
```

<a id="sym-1439941"></a>

## UDynamicMeshComponent::NotifyMaterialSetUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1021 · function

```
void UDynamicMeshComponent::NotifyMaterialSetUpdated()
```

AST · строки 1021–1027

```
1023 Если (GetCurrentSceneProxy() != nullptr)
1025   Вызывает GetCurrentSceneProxy()->UpdatedReferencedMaterials()
```

<a id="sym-1439942"></a>

## UDynamicMeshComponent::SetTriangleColorFunction

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1035 · function

```
void UDynamicMeshComponent::SetTriangleColorFunction(TUniqueFunction<FColor (const FDynamicMesh3 *,int)> TriangleColorFuncIn,EDynamicMeshComponentRenderUpdateMode UpdateMode)
```

AST · строки 1035–1049

```
1039 Записывает в TriangleColorFunc значение MoveTemp(TriangleColorFuncIn)
1041 Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FastUpdate)
1043   Вызывает FastNotifyColorsUpdated()
1045 Иначе
1045   Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FullUpdate)
1047     Вызывает NotifyMeshUpdated()
```

<a id="sym-1439943"></a>

## UDynamicMeshComponent::ClearTriangleColorFunction

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1051 · function

```
void UDynamicMeshComponent::ClearTriangleColorFunction(EDynamicMeshComponentRenderUpdateMode UpdateMode)
```

AST · строки 1051–1066

```
1053 Если (TriangleColorFunc)
1055   Записывает в TriangleColorFunc значение nullptr
1057   Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FastUpdate)
1059     Вызывает FastNotifyColorsUpdated()
1061   Иначе
1061     Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FullUpdate)
1063       Вызывает NotifyMeshUpdated()
```

<a id="sym-1439944"></a>

## UDynamicMeshComponent::HasTriangleColorFunction

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1068 · function

```
bool UDynamicMeshComponent::HasTriangleColorFunction()
```

AST · строки 1068–1071

```
1070 Возвращает !!TriangleColorFunc
```

<a id="sym-1439945"></a>

## UDynamicMeshComponent::SetVertexColorRemappingFunction

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1075 · function

```
void UDynamicMeshComponent::SetVertexColorRemappingFunction(TUniqueFunction<void (FVector4f &)> ColorMapFuncIn,EDynamicMeshComponentRenderUpdateMode UpdateMode)
```

AST · строки 1075–1089

```
1079 Записывает в VertexColorMappingFunc значение MoveTemp(ColorMapFuncIn)
1081 Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FastUpdate)
1083   Вызывает FastNotifyColorsUpdated()
1085 Иначе
1085   Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FullUpdate)
1087     Вызывает NotifyMeshUpdated()
```

<a id="sym-1439946"></a>

## UDynamicMeshComponent::ClearVertexColorRemappingFunction

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1091 · function

```
void UDynamicMeshComponent::ClearVertexColorRemappingFunction(EDynamicMeshComponentRenderUpdateMode UpdateMode)
```

AST · строки 1091–1106

```
1093 Если (VertexColorMappingFunc)
1095   Записывает в VertexColorMappingFunc значение nullptr
1097   Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FastUpdate)
1099     Вызывает FastNotifyColorsUpdated()
1101   Иначе
1101     Если (UpdateMode == EDynamicMeshComponentRenderUpdateMode::FullUpdate)
1103       Вызывает NotifyMeshUpdated()
```

<a id="sym-1439947"></a>

## UDynamicMeshComponent::HasVertexColorRemappingFunction

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1108 · function

```
bool UDynamicMeshComponent::HasVertexColorRemappingFunction()
```

AST · строки 1108–1111

```
1110 Возвращает !!VertexColorMappingFunc
```

<a id="sym-1439948"></a>

## UDynamicMeshComponent::RemapVertexColor

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1114 · function

```
void UDynamicMeshComponent::RemapVertexColor(FVector4f & VertexColorInOut)
```

AST · строки 1114–1120

```
1116 Если (VertexColorMappingFunc)
1118   Вызывает VertexColorMappingFunc(VertexColorInOut)
```

<a id="sym-1439949"></a>

## UDynamicMeshComponent::EnableSecondaryTriangleBuffers

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1124 · function

```
void UDynamicMeshComponent::EnableSecondaryTriangleBuffers(TUniqueFunction<bool (const FDynamicMesh3 *,int32)> SecondaryTriFilterFuncIn)
```

AST · строки 1124–1128

```
1126 Записывает в SecondaryTriFilterFunc значение MoveTemp(SecondaryTriFilterFuncIn)
1127 Вызывает NotifyMeshUpdated()
```

<a id="sym-1439950"></a>

## UDynamicMeshComponent::DisableSecondaryTriangleBuffers

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1130 · function

```
void UDynamicMeshComponent::DisableSecondaryTriangleBuffers()
```

AST · строки 1130–1134

```
1132 Записывает в SecondaryTriFilterFunc значение nullptr
1133 Вызывает NotifyMeshUpdated()
```

<a id="sym-1439951"></a>

## UDynamicMeshComponent::SetExternalDecomposition

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1137 · function

```
void UDynamicMeshComponent::SetExternalDecomposition(TUniquePtr<FMeshRenderDecomposition> DecompositionIn)
```

AST · строки 1137–1142

```
1139 Вызывает ensure(DecompositionIn->Num() > 0)
1140 Записывает в Decomposition значение MoveTemp(DecompositionIn)
1141 Вызывает NotifyMeshUpdated()
```

<a id="sym-1439952"></a>

## UDynamicMeshComponent::GetTriangleColor

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1146 · function

```
FColor UDynamicMeshComponent::GetTriangleColor(const FDynamicMesh3 * MeshIn,int TriangleID)
```

AST · строки 1146–1156

```
1148 Если (TriangleColorFunc)
1150   Возвращает TriangleColorFunc(MeshIn, TriangleID)
1152 Иначе
1154   Возвращает (TriangleID % 2 == 0) ? FColor::Red : FColor::White
```

<a id="sym-1439953"></a>

## UDynamicMeshComponent::GetGroupColor

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1159 · function

```
FColor UDynamicMeshComponent::GetGroupColor(const FDynamicMesh3 * Mesh,int TriangleID) const
```

AST · строки 1159–1163

```
1161 Объявляет — int32 GroupID = Mesh->HasTriangleGroups() ? Mesh->GetTriangleGroup(TriangleID) : 0;
1162 Возвращает UE::Geometry::LinearColors::SelectFColor(GroupID)
```

<a id="sym-1439954"></a>

## UDynamicMeshComponent::CalcBounds

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1166 · function

```
FBoxSphereBounds UDynamicMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 1166–1174

```
1169 Объявляет — FBox LocalBoundingBox = (FBox)LocalBounds;
1170 Объявляет — FBoxSphereBounds Ret(LocalBoundingBox.TransformBy(LocalToWorld));
1171 Обновляет Ret.BoxExtent операцией *= с BoundsScale
1172 Обновляет Ret.SphereRadius операцией *= с BoundsScale
1173 Возвращает Ret
```

<a id="sym-1439955"></a>

## UDynamicMeshComponent::SetInvalidateProxyOnChangeEnabled

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1179 · function

```
void UDynamicMeshComponent::SetInvalidateProxyOnChangeEnabled(bool bEnabled)
```

Выполняет присваивание bInvalidateProxyOnChange из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1179–1182

```
1181 Записывает в bInvalidateProxyOnChange значение bEnabled
```

<a id="sym-1439956"></a>

## UDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1185 · function

```
void UDynamicMeshComponent::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

AST · строки 1185–1192

```
1188 Если (ensure(MeshObject))
1190   Вызывает MeshObject->ApplyChange(Change, bRevert)
```

<a id="sym-1439957"></a>

## UDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1194 · function

```
void UDynamicMeshComponent::ApplyChange(const FMeshChange * Change,bool bRevert)
```

AST · строки 1194–1201

```
1197 Если (ensure(MeshObject))
1199   Вызывает MeshObject->ApplyChange(Change, bRevert)
```

<a id="sym-1439958"></a>

## UDynamicMeshComponent::ApplyChange

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1203 · function

```
void UDynamicMeshComponent::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

AST · строки 1203–1210

```
1206 Если (ensure(MeshObject))
1208   Вызывает MeshObject->ApplyChange(Change, bRevert)
```

<a id="sym-1439959"></a>

## UDynamicMeshComponent::OnMeshObjectChanged

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1212 · function

```
void UDynamicMeshComponent::OnMeshObjectChanged(UDynamicMesh * ChangedMeshObject,FDynamicMeshChangeInfo ChangeInfo)
```

AST · строки 1212–1253

```
1214 Объявляет — bool bIsFChange = ( ChangeInfo.Type == EDynamicMeshChangeType::MeshChange || ChangeInfo.Type == EDynamicMeshChangeType::MeshVertexChange || ChangeInfo.Type == EDynamicMeshChangeType::MeshReplacementChange);
1219 Если (bIsFChange)
1221   Если (bInvalidateProxyOnChange)
1223     Вызывает NotifyMeshUpdated()
1226   Вызывает OnMeshChanged.Broadcast()
1227   Вызывает BroadcastMeshPropertyChangeEvent()
1229   Если (ChangeInfo.Type == EDynamicMeshChangeType::MeshVertexChange)
1231     Вызывает OnMeshVerticesChanged.Broadcast(this, ChangeInfo.VertexChange, ChangeInfo.bIsRevertChange)
1233   Вызывает OnMeshRegionChanged.Broadcast(this, ChangeInfo.GetChange(), ChangeInfo.bIsRevertChange)
1235 Иначе
1237   Если (ChangeInfo.Type == EDynamicMeshChangeType::DeformationEdit)
1241     Объявляет — EMeshRenderAttributeFlags UpdateFlags = UELocal::ConvertChangeFlagsToUpdateFlags(ChangeInfo.Flags);
1242     Вызывает FastNotifyVertexAttributesUpdated(UpdateFlags)
1244   Иначе
1246     Вызывает NotifyMeshUpdated()
1248   Вызывает OnMeshChanged.Broadcast()
1249   Вызывает BroadcastMeshPropertyChangeEvent()
1252 Вызывает InternalOnMeshUpdated()
```

<a id="sym-1439960"></a>

## UDynamicMeshComponent::BroadcastMeshPropertyChangeEvent

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1256 · function

```
void UDynamicMeshComponent::BroadcastMeshPropertyChangeEvent()
```

AST · строки 1256–1265

```
1258 Ветка препроцессора — #if WITH_EDITOR
1259   Если (FProperty* MeshProperty = UDynamicMeshComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDynamicMeshComponent, MeshObject)))
1261     Объявляет — FPropertyChangedEvent MeshChangedEvent(MeshProperty);
1262     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, MeshChangedEvent)
```

<a id="sym-1439961"></a>

## UDynamicMeshComponent::SetDynamicMesh

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1268 · function

```
void UDynamicMeshComponent::SetDynamicMesh(UDynamicMesh * NewMesh)
```

AST · строки 1268–1291

```
1270 Если (ensure(NewMesh) == false)
1272   Завершает вызов без значения
1275 Если (ensure(MeshObject))
1277   Вызывает MeshObject->OnMeshChanged().Remove(MeshObjectChangedHandle)
1282 Вызывает NewMesh->Rename( nullptr, this, REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
1283 Записывает в MeshObject значение NewMesh
1284 Записывает в MeshObjectChangedHandle значение MeshObject->OnMeshChanged().AddUObject(this, &UDynamicMeshComponent::OnMeshObjectChanged)
1286 Вызывает NotifyMeshUpdated()
1287 Вызывает OnMeshChanged.Broadcast()
1288 Вызывает BroadcastMeshPropertyChangeEvent()
1290 Вызывает InternalOnMeshUpdated()
```

<a id="sym-1439962"></a>

## UDynamicMeshComponent::OnChildAttached

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1295 · function

```
void UDynamicMeshComponent::OnChildAttached(USceneComponent * ChildComponent)
```

AST · строки 1295–1299

```
1297 Вызывает Super::OnChildAttached(ChildComponent)
1298 Вызывает OnChildAttachmentModified.Broadcast(ChildComponent, true)
```

<a id="sym-1439963"></a>

## UDynamicMeshComponent::OnChildDetached

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1300 · function

```
void UDynamicMeshComponent::OnChildDetached(USceneComponent * ChildComponent)
```

AST · строки 1300–1304

```
1302 Вызывает Super::OnChildDetached(ChildComponent)
1303 Вызывает OnChildAttachmentModified.Broadcast(ChildComponent, false)
```

<a id="sym-1439964"></a>

## UDynamicMeshComponent::InternalOnMeshUpdated

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1306 · function

```
void UDynamicMeshComponent::InternalOnMeshUpdated()
```

AST · строки 1306–1317

```
1309 Если (bDeferCollisionUpdates || bTransientDeferCollisionUpdates)
1311   Вызывает InvalidatePhysicsData()
1313 Иначе
1315   Вызывает RebuildPhysicsData()
```

<a id="sym-1439965"></a>

## UDynamicMeshComponent::GetTriMeshSizeEstimates

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1319 · function

```
bool UDynamicMeshComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

AST · строки 1319–1336

```
1321 Вызывает ProcessMesh([&](const FDynamicMesh3& Mesh) { bool bCopyUVs = UPhysicsSettings::Get()->bSupportUVFromHitResults && Mesh.HasAttributes() && Mesh.Attributes()->NumUVLayers() > 0 && !bDisableMeshUVHitResults; if (bCopyUVs) { // conservative estimate OutTriMeshEstimates.VerticeCount = Mesh.TriangleCount() * 3; } else { OutTriMeshEstimates.VerticeCount = Mesh.VertexCount(); } } )
1335 Возвращает true
```

<a id="sym-1439966"></a>

## UDynamicMeshComponent::GetTriMeshSizeEstimates::__anon8a8e6df61902

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1322 · function

```
UDynamicMeshComponent::GetTriMeshSizeEstimates::__anon8a8e6df61902(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1322–1333

```
1321 Захват лямбды — [&]
1323 Объявляет — bool bCopyUVs = UPhysicsSettings::Get()->bSupportUVFromHitResults && Mesh.HasAttributes() && Mesh.Attributes()->NumUVLayers() > 0 && !bDisableMeshUVHitResults;
1324 Если (bCopyUVs)
1327   Записывает в OutTriMeshEstimates.VerticeCount значение Mesh.TriangleCount() * 3
1329 Иначе
1331   Записывает в OutTriMeshEstimates.VerticeCount значение Mesh.VertexCount()
```

<a id="sym-1439967"></a>

## UDynamicMeshComponent::GetPhysicsTriMeshData

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1338 · function

```
bool UDynamicMeshComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

AST · строки 1338–1496

```
1341 Вызывает ensure(bEnableComplexCollision)
1343 Вызывает ProcessMesh([&](const FDynamicMesh3& Mesh) { // See if we should copy UVs const bool bCopyUVs = UPhysicsSettings::Get()->bSupportUVFromHitResults && Mesh.HasAttributes() && Mesh.Attributes()->NumUVLayers() > 0 && !bDisableMeshUVHitResults; if (bCopyUVs) { CollisionData->UVs.SetNum(Mesh.Attributes()->NumUVLayers()); } const FDynamicMeshMaterialAttribute* MaterialAttrib = Mesh.HasAttributes() && Mesh.Attributes()->HasMaterialID() ? Mesh.Attributes()->GetMaterialID() : nullptr; TArray<int32> VertexMap; const bool bIsSparseV = !Mesh.IsCompactV(); // copy vertices if (!bCopyUVs) { if (bIsSparseV) { VertexMap.SetNum(Mesh.MaxVertexID()); } CollisionData->Vertices.Reserve(Mesh.VertexCount()); for (int32 vid : Mesh.VertexIndicesItr()) { int32 Index = CollisionData->Vertices.Add((FVector3f)Mesh.GetVertex(vid)); if (bIsSparseV) { VertexMap[vid] = Index; } else { check(vid == Index); } } } else { // map vertices per wedge VertexMap.SetNumZeroed(Mesh.MaxTriangleID() * 3); // temp array to store the UVs on a vertex (per triangle) TArray<FVector2D> VertUVs; const FDynamicMeshAttributeSet* Attribs = Mesh.Attributes(); const int32 NumUVLayers = Attribs->NumUVLayers(); for (int32 VID : Mesh.VertexIndicesItr()) { FVector3f Pos = (FVector3f)Mesh.GetVertex(VID); int32 VertStart = CollisionData->Vertices.Num(); Mesh.EnumerateVertexTriangles(VID, [&](int32 TID) { FIndex3i Tri = Mesh.GetTriangle(TID); int32 VSubIdx = Tri.IndexOf(VID); // Get the UVs on this wedge VertUVs.Reset(8); for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx) { const FDynamicMeshUVOverlay* Overlay = Attribs->GetUVLayer(UVIdx); FIndex3i UVTri = Overlay->GetTriangle(TID); int32 ElID = UVTri[VSubIdx]; FVector2D UV(0, 0); if (ElID >= 0) { UV = (FVector2D)Overlay->GetElement(ElID); } VertUVs.Add(UV); } // Check if we've already added these UVs via an earlier wedge int32 OutputVIdx = INDEX_NONE; for (int32 VIdx = VertStart; VIdx < CollisionData->Vertices.Num(); ++VIdx) { bool bFound = true; for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx) { if (CollisionData->UVs[UVIdx][VIdx] != VertUVs[UVIdx]) { bFound = false; break; } } if (bFound) { OutputVIdx = VIdx; break; } } // If not, add the vertex w/ the UVs if (OutputVIdx == INDEX_NONE) { OutputVIdx = CollisionData->Vertices.Add(Pos); for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx) { CollisionData->UVs[UVIdx].Add(VertUVs[UVIdx]); } } // Map the wedge to the output vertex VertexMap[TID * 3 + VSubIdx] = OutputVIdx; }); } } // copy triangles CollisionData->Indices.Reserve(Mesh.TriangleCount()); CollisionData->MaterialIndices.Reserve(Mesh.TriangleCount()); for (int32 tid : Mesh.TriangleIndicesItr()) { FIndex3i Tri = Mesh.GetTriangle(tid); FTriIndices Triangle; if (bCopyUVs) { // UVs need a wedge-based map Triangle.v0 = VertexMap[tid * 3 + 0]; Triangle.v1 = VertexMap[tid * 3 + 1]; Triangle.v2 = VertexMap[tid * 3 + 2]; } else if (bIsSparseV) { Triangle.v0 = VertexMap[Tri.A]; Triangle.v1 = VertexMap[Tri.B]; Triangle.v2 = VertexMap[Tri.C]; } else { Triangle.v0 = Tri.A; Triangle.v1 = Tri.B; Triangle.v2 = Tri.C; } // Filter out triangles which will cause physics system to emit degenerate-geometry warnings. // These checks reproduce tests in Chaos::CleanTrimesh const FVector3f& A = CollisionData->Vertices[Triangle.v0]; const FVector3f& B = CollisionData->Vertices[Triangle.v1]; const FVector3f& C = CollisionData->Vertices[Triangle.v2]; if (A == B || A == C || B == C) { continue; } // anything that fails the first check should also fail this, but Chaos does both so doing the same here... const float SquaredArea = FVector3f::CrossProduct(A - B, A - C).SizeSquared(); if (SquaredArea < UE_SMALL_NUMBER) { continue; } CollisionData->Indices.Add(Triangle); int32 MaterialID = MaterialAttrib ? MaterialAttrib->GetValue(tid) : 0; CollisionData->MaterialIndices.Add(MaterialID); } CollisionData->bFlipNormals = true; CollisionData->bDeformableMesh = true; CollisionData->bFastCook = true; })
1495 Возвращает true
```

<a id="sym-1439968"></a>

## UDynamicMeshComponent::GetPhysicsTriMeshData::__anon8a8e6df61a02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1344 · function

```
UDynamicMeshComponent::GetPhysicsTriMeshData::__anon8a8e6df61a02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1344–1493

```
1343 Захват лямбды — [&]
1346 Объявляет — const bool bCopyUVs = UPhysicsSettings::Get()->bSupportUVFromHitResults && Mesh.HasAttributes() && Mesh.Attributes()->NumUVLayers() > 0 && !bDisableMeshUVHitResults;
1347 Если (bCopyUVs)
1349   Вызывает CollisionData->UVs.SetNum(Mesh.Attributes()->NumUVLayers())
1351 Объявляет — const FDynamicMeshMaterialAttribute* MaterialAttrib = Mesh.HasAttributes() && Mesh.Attributes()->HasMaterialID() ? Mesh.Attributes()->GetMaterialID() : nullptr;
1353 Объявляет — TArray<int32> VertexMap;
1354 Объявляет — const bool bIsSparseV = !Mesh.IsCompactV();
1357 Если (!bCopyUVs)
1359   Если (bIsSparseV)
1361     Вызывает VertexMap.SetNum(Mesh.MaxVertexID())
1363   Вызывает CollisionData->Vertices.Reserve(Mesh.VertexCount())
1364   Перебор — for (int32 vid : Mesh.VertexIndicesItr())
1366     Объявляет — int32 Index = CollisionData->Vertices.Add((FVector3f)Mesh.GetVertex(vid));
1367     Если (bIsSparseV)
1369       Записывает в VertexMap[vid] значение Index
1371     Иначе
1373       Вызывает check(vid == Index)
1377 Иначе
1380   Вызывает VertexMap.SetNumZeroed(Mesh.MaxTriangleID() * 3)
1382   Объявляет — TArray<FVector2D> VertUVs;
1383   Объявляет — const FDynamicMeshAttributeSet* Attribs = Mesh.Attributes();
1384   Объявляет — const int32 NumUVLayers = Attribs->NumUVLayers();
1385   Перебор — for (int32 VID : Mesh.VertexIndicesItr())
1387     Объявляет — FVector3f Pos = (FVector3f)Mesh.GetVertex(VID);
1388     Объявляет — int32 VertStart = CollisionData->Vertices.Num();
1389     Вызывает Mesh.EnumerateVertexTriangles(VID, [&](int32 TID) { FIndex3i Tri = Mesh.GetTriangle(TID); int32 VSubIdx = Tri.IndexOf(VID); // Get the UVs on this wedge VertUVs.Reset(8); for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx) { const FDynamicMeshUVOverlay* Overlay = Attribs->GetUVLayer(UVIdx); FIndex3i UVTri = Overlay->GetTriangle(TID); int32 ElID = UVTri[VSubIdx]; FVector2D UV(0, 0); if (ElID >= 0) { UV = (FVector2D)Overlay->GetElement(ElID); } VertUVs.Add(UV); } // Check if we've already added these UVs via an earlier wedge int32 OutputVIdx = INDEX_NONE; for (int32 VIdx = VertStart; VIdx < CollisionData->Vertices.Num(); ++VIdx) { bool bFound = true; for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx) { if (CollisionData->UVs[UVIdx][VIdx] != VertUVs[UVIdx]) { bFound = false; break; } } if (bFound) { OutputVIdx = VIdx; break; } } // If not, add the vertex w/ the UVs if (OutputVIdx == INDEX_NONE) { OutputVIdx = CollisionData->Vertices.Add(Pos); for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx) { CollisionData->UVs[UVIdx].Add(VertUVs[UVIdx]); } } // Map the wedge to the output vertex VertexMap[TID * 3 + VSubIdx] = OutputVIdx; })
1442 Вызывает CollisionData->Indices.Reserve(Mesh.TriangleCount())
1443 Вызывает CollisionData->MaterialIndices.Reserve(Mesh.TriangleCount())
1444 Перебор — for (int32 tid : Mesh.TriangleIndicesItr())
1446   Объявляет — FIndex3i Tri = Mesh.GetTriangle(tid);
1447   Объявляет — FTriIndices Triangle;
1448   Если (bCopyUVs)
1451     Записывает в Triangle.v0 значение VertexMap[tid * 3 + 0]
1452     Записывает в Triangle.v1 значение VertexMap[tid * 3 + 1]
1453     Записывает в Triangle.v2 значение VertexMap[tid * 3 + 2]
1455   Иначе
1455     Если (bIsSparseV)
1457       Записывает в Triangle.v0 значение VertexMap[Tri.A]
1458       Записывает в Triangle.v1 значение VertexMap[Tri.B]
1459       Записывает в Triangle.v2 значение VertexMap[Tri.C]
1461     Иначе
1463       Записывает в Triangle.v0 значение Tri.A
1464       Записывает в Triangle.v1 значение Tri.B
1465       Записывает в Triangle.v2 значение Tri.C
1470   Объявляет — const FVector3f& A = CollisionData->Vertices[Triangle.v0];
1471   Объявляет — const FVector3f& B = CollisionData->Vertices[Triangle.v1];
1472   Объявляет — const FVector3f& C = CollisionData->Vertices[Triangle.v2];
1473   Если (A == B || A == C || B == C)
1475     Переходит к следующей итерации — continue;
1478   Объявляет — const float SquaredArea = FVector3f::CrossProduct(A - B, A - C).SizeSquared();
1479   Если (SquaredArea < UE_SMALL_NUMBER)
1481     Переходит к следующей итерации — continue;
1484   Вызывает CollisionData->Indices.Add(Triangle)
1486   Объявляет — int32 MaterialID = MaterialAttrib ? MaterialAttrib->GetValue(tid) : 0;
1487   Вызывает CollisionData->MaterialIndices.Add(MaterialID)
1490 Записывает в CollisionData->bFlipNormals значение true
1491 Записывает в CollisionData->bDeformableMesh значение true
1492 Записывает в CollisionData->bFastCook значение true
```

<a id="sym-1439969"></a>

## UDynamicMeshComponent::GetPhysicsTriMeshData::__anon8a8e6df61a02::__anon8a8e6df61b02

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1390 · function

```
UDynamicMeshComponent::GetPhysicsTriMeshData::__anon8a8e6df61a02::__anon8a8e6df61b02(int32 TID)
```

Лямбда AST · строки 1390–1437

```
1389 Захват лямбды — [&]
1391 Объявляет — FIndex3i Tri = Mesh.GetTriangle(TID);
1392 Объявляет — int32 VSubIdx = Tri.IndexOf(VID);
1394 Вызывает VertUVs.Reset(8)
1395 Цикл — for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx)
1397   Объявляет — const FDynamicMeshUVOverlay* Overlay = Attribs->GetUVLayer(UVIdx);
1398   Объявляет — FIndex3i UVTri = Overlay->GetTriangle(TID);
1399   Объявляет — int32 ElID = UVTri[VSubIdx];
1400   Объявляет — FVector2D UV(0, 0);
1401   Если (ElID >= 0)
1403     Записывает в UV значение (FVector2D)Overlay->GetElement(ElID)
1405   Вызывает VertUVs.Add(UV)
1408 Объявляет — int32 OutputVIdx = INDEX_NONE;
1409 Цикл — for (int32 VIdx = VertStart; VIdx < CollisionData->Vertices.Num(); ++VIdx)
1411   Объявляет — bool bFound = true;
1412   Цикл — for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx)
1414     Если (CollisionData->UVs[UVIdx][VIdx] != VertUVs[UVIdx])
1416       Записывает в bFound значение false
1417       Выходит из ближайшего цикла или switch — break;
1420   Если (bFound)
1422     Записывает в OutputVIdx значение VIdx
1423     Выходит из ближайшего цикла или switch — break;
1427 Если (OutputVIdx == INDEX_NONE)
1429   Записывает в OutputVIdx значение CollisionData->Vertices.Add(Pos)
1430   Цикл — for (int32 UVIdx = 0; UVIdx < NumUVLayers; ++UVIdx)
1432     Вызывает CollisionData->UVs[UVIdx].Add(VertUVs[UVIdx])
1436 Записывает в VertexMap[TID * 3 + VSubIdx] значение OutputVIdx
```

<a id="sym-1439970"></a>

## UDynamicMeshComponent::ContainsPhysicsTriMeshData

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1498 · function

```
bool UDynamicMeshComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

AST · строки 1498–1522

```
1500 Если (bEnableComplexCollision && (MeshObject != nullptr))
1502   Объявляет — int32 TriangleCount = MeshObject->GetTriangleCount();
1505   Объявляет — int32 MaxComplexCollisionTriCount = CVarDynamicMeshComponent_MaxComplexCollisionTriCount.GetValueOnAnyThread();
1506   Если (MaxComplexCollisionTriCount >= 0 && TriangleCount > MaxComplexCollisionTriCount)
1508     Объявляет — static bool bHavePrintedWarningMessage = false;
1509     Если (!bHavePrintedWarningMessage)
1511       Вызывает UE_LOGF(LogGeometry, Warning, "Ignoring attempt to build Complex Collision for a DynamicMeshComponent with triangle count larger than %d. Increase the geometry.DynamicMesh.MaxComplexCollisionTriCount value if you are certain you want to build Complex Collision for very large meshes.", MaxComplexCollisionTriCount)
1512       Записывает в bHavePrintedWarningMessage значение true
1514     Возвращает false
1516   Если (TriangleCount > 0)
1518     Возвращает true
1521 Возвращает false
```

<a id="sym-1439971"></a>

## UDynamicMeshComponent::WantsNegXTriMesh

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1524 · function

```
bool UDynamicMeshComponent::WantsNegXTriMesh()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1524–1527

```
1526 Возвращает true
```

<a id="sym-1439972"></a>

## UDynamicMeshComponent::CreateBodySetupHelper

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1529 · function

```
UBodySetup * UDynamicMeshComponent::CreateBodySetupHelper()
```

AST · строки 1529–1549

```
1531 Объявляет — UBodySetup* NewBodySetup = nullptr;
1533 Объявляет — FGCScopeGuard Scope;
1538 Записывает в NewBodySetup значение NewObject<UBodySetup>(this, NAME_None, (IsTemplate() ? RF_Public | RF_ArchetypeObject : RF_NoFlags))
1540 Записывает в NewBodySetup->BodySetupGuid значение FGuid::NewGuid()
1542 Записывает в NewBodySetup->bGenerateMirroredCollision значение false
1543 Записывает в NewBodySetup->CollisionTraceFlag значение this->CollisionType
1545 Вызывает NewBodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
1546 Записывает в NewBodySetup->bSupportUVsAndFaceRemap значение false
1548 Возвращает NewBodySetup
```

<a id="sym-1439973"></a>

## UDynamicMeshComponent::GetBodySetup

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1551 · function

```
UBodySetup * UDynamicMeshComponent::GetBodySetup()
```

AST · строки 1551–1561

```
1553 Если (MeshBodySetup == nullptr)
1555   Объявляет — UBodySetup* NewBodySetup = CreateBodySetupHelper();
1557   Вызывает SetBodySetup(NewBodySetup)
1560 Возвращает MeshBodySetup
```

<a id="sym-1439974"></a>

## UDynamicMeshComponent::SetBodySetup

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1563 · function

```
void UDynamicMeshComponent::SetBodySetup(UBodySetup * NewSetup)
```

AST · строки 1563–1569

```
1565 Если (ensure(NewSetup))
1567   Записывает в MeshBodySetup значение NewSetup
```

<a id="sym-1439975"></a>

## UDynamicMeshComponent::SetSimpleCollisionShapes

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1571 · function

```
void UDynamicMeshComponent::SetSimpleCollisionShapes(const struct FKAggregateGeom & AggGeomIn,bool bUpdateCollision)
```

AST · строки 1571–1578

```
1573 Записывает в AggGeom значение AggGeomIn
1574 Если (bUpdateCollision)
1576   Вызывает UpdateCollision(false)
```

<a id="sym-1439976"></a>

## UDynamicMeshComponent::ClearSimpleCollisionShapes

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1580 · function

```
void UDynamicMeshComponent::ClearSimpleCollisionShapes(bool bUpdateCollision)
```

AST · строки 1580–1587

```
1582 Вызывает AggGeom.EmptyElements()
1583 Если (bUpdateCollision)
1585   Вызывает UpdateCollision(false)
```

<a id="sym-1439977"></a>

## UDynamicMeshComponent::InvalidatePhysicsData

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1589 · function

```
void UDynamicMeshComponent::InvalidatePhysicsData()
```

AST · строки 1589–1596

```
1591 Если (GetBodySetup())
1593   Вызывает GetBodySetup()->InvalidatePhysicsData()
1594   Записывает в bCollisionUpdatePending значение true
```

<a id="sym-1439978"></a>

## UDynamicMeshComponent::RebuildPhysicsData

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1598 · function

```
void UDynamicMeshComponent::RebuildPhysicsData()
```

AST · строки 1598–1667

```
1600 Объявляет — UWorld* World = GetWorld();
1601 Объявляет — const bool bUseAsyncCook = bUseAsyncCooking // It's uncertain whether these checks are actually needed. UProceduralMeshComponent checked for a game,
		//  not editor, world. It's possible that at the time the editor was not ticked in a way that caused // physics builds to complete. // We experimentally allow asynchronous builds in editor via a cvar, to support cases where in-editor dynamic meshes // may otherwise hitch during editing. && World && (World->IsGameWorld() || (World->IsEditorWorld() && CVarDynamicMeshComponent_AllowCollisionAsyncBuildInEditor.GetValueOnAnyThread()) );
1611 Объявляет — UBodySetup* BodySetup = nullptr;
1612 Если (bUseAsyncCook)
1615   Перебор — for (UBodySetup* OldBody : AsyncBodySetupQueue)
1617     Если (OldBody)
1619       Вызывает OldBody->AbortPhysicsMeshAsyncCreation()
1623   Записывает в BodySetup значение CreateBodySetupHelper()
1624   Если (BodySetup)
1626     Вызывает AsyncBodySetupQueue.Add(BodySetup)
1629 Иначе
1631   Вызывает AsyncBodySetupQueue.Empty()
1632   Записывает в BodySetup значение GetBodySetup()
1635 Если (!BodySetup)
1637   Завершает вызов без значения
1640 Записывает в BodySetup->CollisionTraceFlag значение this->CollisionType
1643 Вызывает BodySetup->RemoveSimpleCollision()
1644 Вызывает BodySetup->AddCollisionFrom(this->AggGeom)
1646 Если (bUseAsyncCook)
1648   Вызывает BodySetup->CreatePhysicsMeshesAsync(FOnAsyncPhysicsCookFinished::CreateUObject(this, &UDynamicMeshComponent::FinishPhysicsAsyncCook, BodySetup))
1650 Иначе
1653   Записывает в BodySetup->BodySetupGuid значение FGuid::NewGuid()
1655   Записывает в BodySetup->bHasCookedCollisionData значение true
1656   Вызывает BodySetup->InvalidatePhysicsData()
1657   Вызывает BodySetup->CreatePhysicsMeshes()
1658   Вызывает RecreatePhysicsState()
1660   Записывает в bCollisionUpdatePending значение false
1663 Если (FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy())
1665   Вызывает Proxy->SetCollisionData()
```

<a id="sym-1439979"></a>

## UDynamicMeshComponent::FinishPhysicsAsyncCook

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1669 · function

```
void UDynamicMeshComponent::FinishPhysicsAsyncCook(bool bSuccess,UBodySetup * FinishedBodySetup)
```

AST · строки 1669–1707

```
1671 Объявляет — TArray<UBodySetup*> NewQueue;
1672 Вызывает NewQueue.Reserve(AsyncBodySetupQueue.Num())
1674 Объявляет — int32 FoundIdx;
1675 Если (AsyncBodySetupQueue.Find(FinishedBodySetup, FoundIdx))
1681   Объявляет — const ECollisionTraceFlag BodyCollisionType = FinishedBodySetup->GetCollisionTraceFlag();
1682   Объявляет — const bool bEmptySimpleCollision = FinishedBodySetup->AggGeom.ConvexElems.Num() == 0;
1683   Объявляет — const bool bEmptyComplexCollision = !ContainsPhysicsTriMeshData(false);
1684   Объявляет — const bool bNoCookNeeded = (BodyCollisionType == CTF_UseSimpleAsComplex && bEmptySimpleCollision) || (BodyCollisionType == CTF_UseComplexAsSimple && bEmptyComplexCollision) || (BodyCollisionType == CTF_UseSimpleAndComplex && bEmptySimpleCollision && bEmptyComplexCollision);
1688   Если (bSuccess || bNoCookNeeded)
1691     Записывает в MeshBodySetup значение FinishedBodySetup
1692     Вызывает RecreatePhysicsState()
1695     Цикл — for (int32 AsyncIdx = FoundIdx + 1; AsyncIdx < AsyncBodySetupQueue.Num(); ++AsyncIdx)
1697       Вызывает NewQueue.Add(AsyncBodySetupQueue[AsyncIdx])
1700     Записывает в AsyncBodySetupQueue значение NewQueue
1702   Иначе
1704     Вызывает AsyncBodySetupQueue.RemoveAt(FoundIdx)
```

<a id="sym-1439980"></a>

## UDynamicMeshComponent::UpdateCollision

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1709 · function

```
void UDynamicMeshComponent::UpdateCollision(bool bOnlyIfPending)
```

AST · строки 1709–1715

```
1711 Если (bOnlyIfPending == false || bCollisionUpdatePending)
1713   Вызывает RebuildPhysicsData()
```

<a id="sym-1439981"></a>

## UDynamicMeshComponent::BeginDestroy

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1717 · function

```
void UDynamicMeshComponent::BeginDestroy()
```

AST · строки 1717–1722

```
1719 Вызывает Super::BeginDestroy()
1721 Вызывает AggGeom.FreeRenderInfo()
```

<a id="sym-1439982"></a>

## UDynamicMeshComponent::EnableComplexAsSimpleCollision

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1724 · function

```
void UDynamicMeshComponent::EnableComplexAsSimpleCollision()
```

Передаёт управление SetComplexAsSimpleCollisionEnabled с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 1724–1727

```
1726 Вызывает SetComplexAsSimpleCollisionEnabled(true, true)
```

<a id="sym-1439983"></a>

## UDynamicMeshComponent::SetComplexAsSimpleCollisionEnabled

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1729 · function

```
void UDynamicMeshComponent::SetComplexAsSimpleCollisionEnabled(bool bEnabled,bool bImmediateUpdate)
```

AST · строки 1729–1766

```
1731 Объявляет — bool bModified = false;
1732 Если (bEnabled)
1734   Если (bEnableComplexCollision == false)
1736     Записывает в bEnableComplexCollision значение true
1737     Записывает в bModified значение true
1739   Если (CollisionType != ECollisionTraceFlag::CTF_UseComplexAsSimple)
1741     Записывает в CollisionType значение ECollisionTraceFlag::CTF_UseComplexAsSimple
1742     Записывает в bModified значение true
1745 Иначе
1747   Если (bEnableComplexCollision == true)
1749     Записывает в bEnableComplexCollision значение false
1750     Записывает в bModified значение true
1752   Если (CollisionType == ECollisionTraceFlag::CTF_UseComplexAsSimple)
1754     Записывает в CollisionType значение ECollisionTraceFlag::CTF_UseDefault
1755     Записывает в bModified значение true
1758 Если (bModified)
1760   Вызывает InvalidatePhysicsData()
1762 Если (bImmediateUpdate)
1764   Вызывает UpdateCollision(true)
```

<a id="sym-1439984"></a>

## UDynamicMeshComponent::SetDeferredCollisionUpdatesEnabled

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1769 · function

```
void UDynamicMeshComponent::SetDeferredCollisionUpdatesEnabled(bool bEnabled,bool bImmediateUpdate)
```

AST · строки 1769–1779

```
1771 Если (bDeferCollisionUpdates != bEnabled)
1773   Записывает в bDeferCollisionUpdates значение bEnabled
1774   Если (bEnabled == false && bImmediateUpdate)
1776     Вызывает UpdateCollision(true)
```

<a id="sym-1439985"></a>

## UDynamicMeshComponent::SetTransientDeferCollisionUpdates

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1781 · function

```
void UDynamicMeshComponent::SetTransientDeferCollisionUpdates(bool bEnabled)
```

Выполняет присваивание bTransientDeferCollisionUpdates из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1781–1784

```
1783 Записывает в bTransientDeferCollisionUpdates значение bEnabled
```

<a id="sym-1439986"></a>

## UDynamicMeshComponent::SetSceneProxyVerifyUsedMaterials

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshComponent.cpp, строка 1786 · function

```
void UDynamicMeshComponent::SetSceneProxyVerifyUsedMaterials(bool bState)
```

AST · строки 1786–1793

```
1788 Записывает в bProxyVerifyUsedMaterials значение bState
1789 Если (FDynamicMeshSceneProxy* Proxy = GetCurrentSceneProxy())
1791   Вызывает Proxy->SetVerifyUsedMaterials(bState)
```

<a id="sym-1439987"></a>

## FDynamicMeshSceneProxy::FDynamicMeshSceneProxy

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 40 · function

```
FDynamicMeshSceneProxy::FDynamicMeshSceneProxy(UDynamicMeshComponent * Component)
```

AST · строки 40–45

```
41 Инициализирует — : FBaseDynamicMeshSceneProxy(Component) , MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform()))
44 Записывает в ParentComponent значение Component
```

<a id="sym-1439988"></a>

## FDynamicMeshSceneProxy::GetActiveRenderBufferSets

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 48 · function

```
void FDynamicMeshSceneProxy::GetActiveRenderBufferSets(TArray<FMeshRenderBufferSet * > & Buffers) const
```

Выполняет присваивание Buffers из RenderBufferSets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в Buffers значение RenderBufferSets
```

<a id="sym-1439989"></a>

## FDynamicMeshSceneProxy::Initialize

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 55 · function

```
void FDynamicMeshSceneProxy::Initialize()
```

AST · строки 55–92

```
58 Вызывает ensure(RenderBufferSets.Num() == 0)
59 Объявляет — int32 NumMaterials = GetNumMaterials();
60 Если (NumMaterials == 0)
62   Вызывает RenderBufferSets.SetNum(1)
63   Записывает в RenderBufferSets[0] значение AllocateNewRenderBufferSet()
64   Записывает в RenderBufferSets[0]->Material значение UMaterial::GetDefaultMaterial(MD_Surface)
66 Иначе
68   Вызывает RenderBufferSets.SetNum(NumMaterials)
69   Цикл — for (int32 k = 0; k < NumMaterials; ++k)
71     Записывает в RenderBufferSets[k] значение AllocateNewRenderBufferSet()
72     Записывает в RenderBufferSets[k]->Material значение GetMaterial(k)
77 Объявляет — FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
78 Если (Mesh->HasAttributes() && Mesh->Attributes()->HasMaterialID() && NumMaterials > 1)
80   Записывает в bIsSingleBuffer значение false
81   Вызывает InitializeByMaterial(RenderBufferSets)
83 Иначе
85   Записывает в bIsSingleBuffer значение true
86   Вызывает InitializeSingleBufferSet(RenderBufferSets[0])
91 Вызывает UpdateLumenCardsFromBounds()
```

<a id="sym-1439990"></a>

## FDynamicMeshSceneProxy::MakeTangentsFunc

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 96 · function

```
TUniqueFunction<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> FDynamicMeshSceneProxy::MakeTangentsFunc(bool bSkipAutoCompute=false)
```

AST · строки 96–129

```
98 Объявляет — EDynamicMeshComponentTangentsMode TangentsType = ParentComponent->GetTangentsType();
99 Если (TangentsType == EDynamicMeshComponentTangentsMode::ExternallyProvided)
101   Объявляет — UE::Geometry::FDynamicMesh3* RenderMesh = ParentComponent->GetRenderMesh();
103   Если (RenderMesh && RenderMesh->HasAttributes() && RenderMesh->Attributes()->HasTangentSpace())
105     Объявляет — UE::Geometry::FDynamicMeshTangents Tangents(RenderMesh);
106     Возвращает [Tangents](int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY) -> void { Tangents.GetTangentVectors(TriangleID, TriVtxIdx, Normal, TangentX, TangentY); }
112 Иначе
112   Если (TangentsType == EDynamicMeshComponentTangentsMode::AutoCalculated && bSkipAutoCompute == false)
114     Объявляет — const UE::Geometry::FMeshTangentsf* Tangents = ParentComponent->GetAutoCalculatedTangents();
115     Если (Tangents != nullptr )
117       Возвращает [Tangents](int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY) -> void { Tangents->GetTriangleVertexTangentVectors(TriangleID, TriVtxIdx, TangentX, TangentY); }
125 Возвращает [](int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY) -> void { UE::Geometry::VectorUtil::MakePerpVectors(Normal, TangentX, TangentY); }
```

<a id="sym-1439991"></a>

## FDynamicMeshSceneProxy::MakeTangentsFunc::__anon2c26e3b80102

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 107 · function

```
void FDynamicMeshSceneProxy::MakeTangentsFunc::__anon2c26e3b80102(int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [Tangents]
108 Вызывает Tangents.GetTangentVectors(TriangleID, TriVtxIdx, Normal, TangentX, TangentY)
```

<a id="sym-1439992"></a>

## FDynamicMeshSceneProxy::MakeTangentsFunc::__anon2c26e3b80202

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 118 · function

```
void FDynamicMeshSceneProxy::MakeTangentsFunc::__anon2c26e3b80202(int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [Tangents]
119 Вызывает Tangents->GetTriangleVertexTangentVectors(TriangleID, TriVtxIdx, TangentX, TangentY)
```

<a id="sym-1439993"></a>

## FDynamicMeshSceneProxy::MakeTangentsFunc::__anon2c26e3b80302

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 126 · function

```
void FDynamicMeshSceneProxy::MakeTangentsFunc::__anon2c26e3b80302(int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — []
127 Вызывает UE::Geometry::VectorUtil::MakePerpVectors(Normal, TangentX, TangentY)
```

<a id="sym-1439994"></a>

## FDynamicMeshSceneProxy::InitializeFromDecomposition

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 135 · function

```
void FDynamicMeshSceneProxy::InitializeFromDecomposition(TUniquePtr<FMeshRenderDecomposition> & Decomposition)
```

AST · строки 135–186

```
137 Вызывает ensure(RenderBufferSets.Num() == 0)
138 Объявляет — int32 NumSets = Decomposition->Num();
139 Вызывает RenderBufferSets.SetNum(NumSets)
140 Цикл — for (int32 k = 0; k < NumSets; ++k)
142   Записывает в RenderBufferSets[k] значение AllocateNewRenderBufferSet()
143   Записывает в RenderBufferSets[k]->Material значение Decomposition->GetGroup(k).Material
144   Если (RenderBufferSets[k]->Material == nullptr)
146     Записывает в RenderBufferSets[k]->Material значение UMaterial::GetDefaultMaterial(MD_Surface)
150 Записывает в bIsSingleBuffer значение false
152 Объявляет — const FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
153 Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
156 Объявляет — TArray<const FDynamicMeshUVOverlay*, TInlineAllocator<8>> UVOverlays;
157 Вызывает UVOverlays.SetNum(Attributes->NumUVLayers())
158 Цикл — for (int32 k = 0; k < UVOverlays.Num(); ++k)
160   Записывает в UVOverlays[k] значение Attributes->GetUVLayer(k)
162 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = Attributes->PrimaryNormals();
163 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = Attributes->PrimaryColors();
164 Объявляет — TUniqueFunction<void(int, int, int, const FVector3f&, FVector3f&, FVector3f&)> TangentsFunc = MakeTangentsFunc();
167 Вызывает ParallelFor(NumSets, [&](int32 SetIndex) { const FMeshRenderDecomposition::FGroup& Group = Decomposition->GetGroup(SetIndex); const TArray<int32>& Triangles = Group.Triangles; if (Triangles.Num() > 0) { FMeshRenderBufferSet* RenderBuffers = RenderBufferSets[SetIndex]; RenderBuffers->Triangles = Triangles; InitializeBuffersFromOverlays(RenderBuffers, Mesh, Triangles.Num(), Triangles, UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc); ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyInitializeFromDecomposition)( [RenderBuffers](FRHICommandListImmediate& RHICmdList) { RenderBuffers->Upload(); }); } })
```

<a id="sym-1439995"></a>

## FDynamicMeshSceneProxy::InitializeFromDecomposition::__anon2c26e3b80402

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 168 · function

```
FDynamicMeshSceneProxy::InitializeFromDecomposition::__anon2c26e3b80402(int32 SetIndex)
```

Лямбда AST · строки 168–185

```
167 Захват лямбды — [&]
169 Объявляет — const FMeshRenderDecomposition::FGroup& Group = Decomposition->GetGroup(SetIndex);
170 Объявляет — const TArray<int32>& Triangles = Group.Triangles;
171 Если (Triangles.Num() > 0)
173   Объявляет — FMeshRenderBufferSet* RenderBuffers = RenderBufferSets[SetIndex];
174   Записывает в RenderBuffers->Triangles значение Triangles
175   Вызывает InitializeBuffersFromOverlays(RenderBuffers, Mesh, Triangles.Num(), Triangles, UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc)
179   Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyInitializeFromDecomposition)( [RenderBuffers](FRHICommandListImmediate& RHICmdList) { RenderBuffers->Upload(); })
```

<a id="sym-1439996"></a>

## FDynamicMeshSceneProxy::InitializeFromDecomposition::__anon2c26e3b80402::__anon2c26e3b80502

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 181 · function

```
FDynamicMeshSceneProxy::InitializeFromDecomposition::__anon2c26e3b80402::__anon2c26e3b80502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [RenderBuffers]
182 Вызывает RenderBuffers->Upload()
```

<a id="sym-1439997"></a>

## FDynamicMeshSceneProxy::InitializeSingleBufferSet

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 198 · function

```
void FDynamicMeshSceneProxy::InitializeSingleBufferSet(FMeshRenderBufferSet * RenderBuffers)
```

AST · строки 198–231

```
200 Объявляет — const FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
203 Объявляет — TArray<const FDynamicMeshUVOverlay*, TInlineAllocator<8>> UVOverlays;
204 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
205 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = nullptr;
206 Если (Mesh->HasAttributes())
208   Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
209   Записывает в NormalOverlay значение Attributes->PrimaryNormals()
210   Вызывает UVOverlays.SetNum(Attributes->NumUVLayers())
211   Цикл — for (int32 k = 0; k < UVOverlays.Num(); ++k)
213     Записывает в UVOverlays[k] значение Attributes->GetUVLayer(k)
215   Записывает в ColorOverlay значение Attributes->PrimaryColors()
217 Объявляет — TUniqueFunction<void(int, int, int, const FVector3f&, FVector3f&, FVector3f&)> TangentsFunc = MakeTangentsFunc();
219 Объявляет — const bool bTrackTriangles = false;
220 Объявляет — const bool bParallel = true;
221 Вызывает InitializeBuffersFromOverlays(RenderBuffers, Mesh, Mesh->TriangleCount(), Mesh->TriangleIndicesItr(), UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel)
226 Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyInitializeSingle)( [RenderBuffers](FRHICommandListImmediate& RHICmdList) { RenderBuffers->Upload(); })
```

<a id="sym-1439998"></a>

## FDynamicMeshSceneProxy::InitializeSingleBufferSet::__anon2c26e3b80602

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 228 · function

```
FDynamicMeshSceneProxy::InitializeSingleBufferSet::__anon2c26e3b80602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [RenderBuffers]
229 Вызывает RenderBuffers->Upload()
```

<a id="sym-1439999"></a>

## FDynamicMeshSceneProxy::InitializeByMaterial

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 238 · function

```
void FDynamicMeshSceneProxy::InitializeByMaterial(TArray<FMeshRenderBufferSet * > & BufferSets)
```

AST · строки 238–328

```
240 Объявляет — const FDynamicMesh3* Mesh = ParentComponent->GetRenderMesh();
241 Если (ensure(Mesh->HasAttributes() && Mesh->Attributes()->HasMaterialID()) == false)
243   Завершает вызов без значения
246 Объявляет — const FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
249 Объявляет — const FDynamicMeshMaterialAttribute* MaterialID = Attributes->GetMaterialID();
250 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = Mesh->Attributes()->PrimaryNormals();
251 Объявляет — const FDynamicMeshColorOverlay* ColorOverlay = Mesh->Attributes()->PrimaryColors();
253 Объявляет — TArray<const FDynamicMeshUVOverlay*, TInlineAllocator<8>> UVOverlays;
254 Вызывает UVOverlays.SetNum(Attributes->NumUVLayers())
255 Цикл — for (int32 k = 0; k < UVOverlays.Num(); ++k)
257   Записывает в UVOverlays[k] значение Attributes->GetUVLayer(k)
260 Объявляет — TUniqueFunction<void(int, int, int, const FVector3f&, FVector3f&, FVector3f&)> TangentsFunc = MakeTangentsFunc();
263 Объявляет — int NumMaterials = BufferSets.Num();
264 Объявляет — TArray<FThreadSafeCounter> Counts;
265 Вызывает Counts.SetNum(NumMaterials)
266 Цикл — for (int k = 0; k < NumMaterials; ++k)
268   Вызывает Counts[k].Reset()
270 Вызывает ParallelFor(Mesh->MaxTriangleID(), [&](int tid) { if (!Mesh->IsTriangle(tid)) { return; } int MatIdx; MaterialID->GetValue(tid, &MatIdx); if (MatIdx >= 0 && MatIdx < NumMaterials) { Counts[MatIdx].Increment(); } })
285 Объявляет — int32 MaxCount = 0;
286 Перебор — for (FThreadSafeCounter& Count : Counts)
288   Записывает в MaxCount значение FMath::Max(Count.GetValue(), MaxCount)
293 Объявляет — TArray<int> Triangles;
294 Вызывает Triangles.Reserve(MaxCount)
295 Цикл — for (int k = 0; k < NumMaterials; ++k)
297   Если (Counts[k].GetValue() > 0)
299     Объявляет — FMeshRenderBufferSet* RenderBuffers = BufferSets[k];
301     Вызывает Triangles.Reset()
302     Перебор — for (int tid : Mesh->TriangleIndicesItr())
304       Объявляет — int MatIdx;
305       Вызывает MaterialID->GetValue(tid, &MatIdx)
306       Если (MatIdx == k)
308         Вызывает Triangles.Add(tid)
312     Объявляет — const bool bTrackTriangles = false;
313     Объявляет — const bool bParallel = true;
314     Вызывает InitializeBuffersFromOverlays(RenderBuffers, Mesh, Triangles.Num(), Triangles, UVOverlays, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel)
319     Записывает в RenderBuffers->Triangles значение Triangles
321     Вызывает ENQUEUE_RENDER_COMMAND(FDynamicMeshSceneProxyInitializeByMaterial)( [RenderBuffers](FRHICommandListImmediate& RHICmdList) { RenderBuffers->Upload(); })
```

<a id="sym-1440000"></a>

## FDynamicMeshSceneProxy::InitializeByMaterial::__anon2c26e3b80702

Source/Runtime/GeometryFramework/Private/Components/DynamicMeshSceneProxy.h, строка 271 · function

```
FDynamicMeshSceneProxy::InitializeByMaterial::__anon2c26e3b80702(int tid)
```

Лямбда AST · строки 271–282

```
270 Захват лямбды — [&]
272 Если (!Mesh->IsTriangle(tid))
274   Завершает вызов без значения
276 Объявляет — int MatIdx;
277 Вызывает MaterialID->GetValue(tid, &MatIdx)
278 Если (MatIdx >= 0 && MatIdx < NumMaterials)
280   Вызывает Counts[MatIdx].Increment()
```

